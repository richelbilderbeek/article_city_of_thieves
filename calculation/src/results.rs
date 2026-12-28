//! The measurements per character, and the verdicts on the hypotheses.

use std::fmt::Write;

use crate::calculation::{Calculation, LuckInFights};
use crate::character::{Character, Potion, create_all_characters};
use crate::game::Game;

/// The chapter of the first junction, as in the actual game.
pub const JUNCTION: usize = 74;

/// The streets at the first junction, with their chapters as in the actual game.
pub const STREETS: [(&str, usize); 3] = [
    ("clock_street", 17),
    ("key_street", 95),
    ("market_street", 116),
];

/// Two chances are called equal if these differ by less than this value.
pub const TOLERANCE: f64 = 1e-6;

#[derive(Clone, Debug)]
pub struct Measurement {
    pub character: Character,
    pub p_win: f64,
    /// The chance to win per street, in the order of the streets
    pub p_streets: [f64; 3],
}

/// Do the measurements for all characters.
pub fn measure(game: &Game, luck_in_fights: LuckInFights) -> Vec<Measurement> {
    let mut calculation = Calculation::new(game, JUNCTION, luck_in_fights);
    create_all_characters()
        .into_iter()
        .map(|character| {
            calculation.forget_situations();
            Measurement {
                character,
                p_win: calculation.chance_to_win(&character, None),
                p_streets: STREETS
                    .map(|(_, street)| calculation.chance_to_win(&character, Some(street))),
            }
        })
        .collect()
}

fn lowest(values: impl IntoIterator<Item = f64>) -> f64 {
    values.into_iter().fold(f64::INFINITY, f64::min)
}

fn highest(values: impl IntoIterator<Item = f64>) -> f64 {
    values.into_iter().fold(f64::NEG_INFINITY, f64::max)
}

fn are_equal(values: &[f64]) -> bool {
    highest(values.iter().copied()) - lowest(values.iter().copied()) < TOLERANCE
}

/// The results for one potion.
#[derive(Clone, Copy, Debug)]
pub struct PotionResult {
    pub potion: Potion,
    pub lowest: f64,
    pub highest: f64,
    /// Weighted by the chance of each result of the dice rolls
    pub average: f64,
    pub is_h_1_accepted: bool,
}

pub fn summarize_potions(measurements: &[Measurement]) -> [PotionResult; 3] {
    Potion::ALL.map(|potion| {
        let of_potion: Vec<&Measurement> = measurements
            .iter()
            .filter(|m| m.character.potion == potion)
            .collect();
        let chances: Vec<f64> = of_potion.iter().map(|m| m.p_win).collect();
        PotionResult {
            potion,
            lowest: lowest(chances.iter().copied()),
            highest: highest(chances.iter().copied()),
            average: of_potion
                .iter()
                .map(|m| m.character.chance_of_dice_rolls() * m.p_win)
                .sum(),
            is_h_1_accepted: are_equal(&chances),
        }
    })
}

/// The groups of three characters with the same dice rolls.
fn groups_with_same_dice(measurements: &[Measurement]) -> impl Iterator<Item = &[Measurement]> {
    measurements.chunks(Potion::ALL.len())
}

/// `H_2`: the potion does not influence the chance to win.
pub fn is_h_2_accepted(measurements: &[Measurement]) -> bool {
    groups_with_same_dice(measurements)
        .all(|group| are_equal(&group.iter().map(|m| m.p_win).collect::<Vec<f64>>()))
}

/// `H_3`: the street does not influence the chance to win.
pub fn is_h_3_accepted(measurements: &[Measurement]) -> bool {
    measurements.iter().all(|m| are_equal(&m.p_streets))
}

/// The average chance to win per street, when picking the best potion,
/// weighted by the chance of each result of the dice rolls.
pub fn average_per_street(measurements: &[Measurement]) -> [f64; 3] {
    std::array::from_fn(|street| {
        groups_with_same_dice(measurements)
            .map(|group| {
                let best = highest(group.iter().map(|m| m.p_streets[street]));
                group[0].character.chance_of_dice_rolls() * best
            })
            .sum()
    })
}

/// The measurements as a comma-separated file.
pub fn create_characters_csv(measurements: &[Measurement]) -> String {
    let mut csv = String::from("condition,skill,luck,potion,p_win");
    for (street, _) in STREETS {
        write!(csv, ",p_{street}").unwrap();
    }
    csv.push('\n');
    for m in measurements {
        let c = &m.character;
        write!(
            csv,
            "{},{},{},{},{:.12}",
            c.condition,
            c.skill,
            c.luck,
            c.potion.name(),
            m.p_win
        )
        .unwrap();
        for p in m.p_streets {
            write!(csv, ",{p:.12}").unwrap();
        }
        csv.push('\n');
    }
    csv
}

fn verdict(is_accepted: bool) -> &'static str {
    if is_accepted { "accepted" } else { "rejected" }
}

/// The results per potion as a comma-separated file, with verdicts on `H_1` and `H_2`.
pub fn create_potions_csv(measurements: &[Measurement]) -> String {
    let mut csv = String::from("potion,lowest_p_win,highest_p_win,average_p_win,h_1,h_2\n");
    let h_2 = verdict(is_h_2_accepted(measurements));
    for result in summarize_potions(measurements) {
        writeln!(
            csv,
            "{},{:.12},{:.12},{:.12},{},{h_2}",
            result.potion.name(),
            result.lowest,
            result.highest,
            result.average,
            verdict(result.is_h_1_accepted)
        )
        .unwrap();
    }
    csv
}

/// The results per street as a comma-separated file, with the verdict on `H_3`.
pub fn create_streets_csv(measurements: &[Measurement]) -> String {
    let mut csv = String::from("street,average_p_win,h_3\n");
    let h_3 = verdict(is_h_3_accepted(measurements));
    for ((street, _), average) in STREETS.iter().zip(average_per_street(measurements)) {
        writeln!(csv, "{street},{average:.12},{h_3}").unwrap();
    }
    csv
}
