//! Calculates the outcome of an encounter with 1, 2 or 3 monsters, that are fought one by one.
//!
//! Usage, for example for the first death hawk of chapter 207:
//!
//!   cargo run --release --bin calculate_outcome -- 4 5 2
//!
//! Each monster has 3 arguments: its skill, condition and attack damage.
//! This creates the file `4_5_2.csv` in the current folder.
//! Per skill and condition of the player at the start,
//! it has the chance `p` of each skill and condition at the end.
//! A player that has lost has a condition of 0 at the end.
//!
//! The player never uses luck. A fight does not change the skill of the player.
//! Here, the skill includes all that is added to it, such as by a sword.
//! What only adds to the attack strength does the same in a fight as skill:
//! for a player with 1 additional attack strength, use the skill that is 1 higher

use calculation::dice::round_chances;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The highest skill of a player: 9 from the dice, 2 for the sword, 3 for the unicorn shield,
/// 2 for the chainmail coat and 1 for the elven boots.
/// The unicorn shield and the helmet each add 1 attack strength
const HIGHEST_SKILL: i32 = 9 + 2 + 3 + 2 + 1 + 1 + 1;

/// The highest condition of a player: 12 and the sum of two dice
const HIGHEST_CONDITION: usize = 12 + 12;

/// The condition that a monster loses when it is hit
const DAMAGE_TO_MONSTER: usize = 2;

const COLUMN_NAMES: &str = "start_skill,start_condition,p,end_skill,end_condition";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Monster {
    skill: i32,
    condition: usize,
    damage: usize,
}

/// The chance of each condition of the player, where the index is the condition
type Chances = [f64; HIGHEST_CONDITION + 1];

/// Read the monsters from the arguments.
fn parse_monsters(arguments: &[String]) -> Result<Vec<Monster>, String> {
    if ![3, 6, 9].contains(&arguments.len()) {
        return Err(
            "give 3, 6 or 9 numbers: the skill, condition and attack damage per monster".into(),
        );
    }
    let mut numbers = Vec::new();
    for argument in arguments {
        match argument.parse::<u8>() {
            Ok(number) if number > 0 => numbers.push(number),
            _ => return Err(format!("'{argument}' is not a number from 1 to 255")),
        }
    }
    let to_monster = |values: &[u8]| Monster {
        skill: i32::from(values[0]),
        condition: usize::from(values[1]),
        damage: usize::from(values[2]),
    };
    Ok(numbers.chunks(3).map(to_monster).collect())
}

/// Fight one monster until the player or the monster has a condition of zero.
fn fight(skill: i32, start: &Chances, monster: Monster) -> Chances {
    let round = round_chances(skill, monster.skill);
    // Rounds in which nothing happens do not matter: only who is the next to hit does
    let hit = round.hit / (round.hit + round.be_hit);
    let be_hit = round.be_hit / (round.hit + round.be_hit);

    let mut end = [0.0; HIGHEST_CONDITION + 1];
    end[0] = start[0];
    let mut fighting = *start;
    for _ in 0..monster.condition.div_ceil(DAMAGE_TO_MONSTER) {
        // The chances of each condition directly after the player has hit the monster
        let mut after_hit = [0.0; HIGHEST_CONDITION + 1];
        for condition in (1..=HIGHEST_CONDITION).rev() {
            after_hit[condition] = fighting[condition] * hit;
            let is_wounded = fighting[condition] * be_hit;
            let condition_left = condition.saturating_sub(monster.damage);
            if condition_left == 0 {
                end[0] += is_wounded;
            } else {
                fighting[condition_left] += is_wounded;
            }
        }
        fighting = after_hit;
    }
    end[1..].copy_from_slice(&fighting[1..]);
    end
}

/// Get the chance of each condition at the end, for a player with a certain skill and condition.
fn calculate_outcome(skill: i32, condition: usize, monsters: &[Monster]) -> Chances {
    let mut start = [0.0; HIGHEST_CONDITION + 1];
    start[condition] = 1.0;
    monsters
        .iter()
        .fold(start, |chances, &monster| fight(skill, &chances, monster))
}

/// Create the content of the output file. Outcomes that cannot happen are not in there.
fn create_table(monsters: &[Monster]) -> String {
    let mut lines = vec![COLUMN_NAMES.to_string()];
    for skill in 1..=HIGHEST_SKILL {
        for condition in 1..=HIGHEST_CONDITION {
            let outcome = calculate_outcome(skill, condition, monsters);
            for (end_condition, p) in outcome.iter().enumerate().filter(|(_, p)| **p > 0.0) {
                lines.push(format!("{skill},{condition},{p:?},{skill},{end_condition}"));
            }
        }
    }
    lines.join("\n") + "\n"
}

/// Create the output file in a folder.
fn create_file(arguments: &[String], folder: &Path) -> Result<PathBuf, String> {
    let monsters = parse_monsters(arguments)?;
    let path = folder.join(arguments.join("_") + ".csv");
    std::fs::write(&path, create_table(&monsters))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    Ok(path)
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match create_file(&arguments, Path::new("")) {
        Ok(path) => {
            println!("Created {}", path.display());
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("Error: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEATH_HAWK: Monster = Monster {
        skill: 4,
        condition: 5,
        damage: 2,
    };

    fn to_arguments(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-12, "{a} is not {b}");
    }

    #[test]
    fn each_monster_has_three_arguments() {
        assert_eq!(parse_monsters(&to_arguments("4 5 2")), Ok(vec![DEATH_HAWK]));
        let monsters = parse_monsters(&to_arguments("9 9 2 10 7 3")).unwrap();
        assert_eq!(monsters.len(), 2);
        assert_eq!(monsters[1].skill, 10);
        assert_eq!(monsters[1].condition, 7);
        assert_eq!(monsters[1].damage, 3);
        assert_eq!(
            parse_monsters(&to_arguments("7 7 2 7 7 2 7 7 2"))
                .unwrap()
                .len(),
            3
        );
    }

    #[test]
    fn other_arguments_are_refused() {
        for text in ["", "4", "4 5", "4 5 2 5", "1 1 1 1 1 1 1 1 1 1 1 1"] {
            assert!(
                parse_monsters(&to_arguments(text))
                    .unwrap_err()
                    .contains("3, 6 or 9")
            );
        }
        for text in ["4 five 2", "4 0 2", "4 -5 2", "4 5 256"] {
            assert!(
                parse_monsters(&to_arguments(text))
                    .unwrap_err()
                    .contains("is not a number")
            );
        }
    }

    /// With the same skill, the player and the monster are equally likely to be the next to hit
    #[test]
    fn an_equal_fight_can_be_calculated_by_hand() {
        let monster = Monster {
            skill: 9,
            condition: 2,
            damage: 2,
        };
        // One hit decides
        let outcome = calculate_outcome(9, 2, &[monster]);
        assert_close(outcome[2], 1.0 / 2.0);
        assert_close(outcome[0], 1.0 / 2.0);
        // The player can be hit once
        let outcome = calculate_outcome(9, 4, &[monster]);
        assert_close(outcome[4], 1.0 / 2.0);
        assert_close(outcome[2], 1.0 / 4.0);
        assert_close(outcome[0], 1.0 / 4.0);
        // Two of such monsters
        let outcome = calculate_outcome(9, 4, &[monster, monster]);
        assert_close(outcome[4], 1.0 / 4.0);
        assert_close(outcome[2], 1.0 / 8.0 + 1.0 / 8.0);
        assert_close(outcome[0], 1.0 / 4.0 + 1.0 / 8.0 + 1.0 / 8.0);
    }

    /// The player wins after n hits, where the player is hit k times before the last of these
    #[test]
    fn a_fight_matches_the_negative_binomial_distribution() {
        for skill in 1..=HIGHEST_SKILL {
            let round = round_chances(skill, DEATH_HAWK.skill);
            let hit = round.hit / (round.hit + round.be_hit);
            let outcome = calculate_outcome(skill, 24, &[DEATH_HAWK]);
            let mut p_win = 0.0;
            for k in 0..12_u8 {
                // The death hawk is defeated by 3 hits
                let n_orders = f64::from(k + 2) * f64::from(k + 1) / 2.0;
                let p = n_orders * hit.powi(3) * (1.0 - hit).powi(i32::from(k));
                assert_close(outcome[24 - 2 * usize::from(k)], p);
                p_win += p;
            }
            assert_close(outcome[0], 1.0 - p_win);
        }
    }

    #[test]
    fn more_damage_can_kill_a_player_at_once() {
        let monster = Monster {
            skill: 9,
            condition: 1,
            damage: 5,
        };
        let outcome = calculate_outcome(9, 4, &[monster]);
        assert_close(outcome[4], 1.0 / 2.0);
        assert_close(outcome[0], 1.0 / 2.0);
    }

    #[test]
    fn the_chances_sum_to_one_for_each_start() {
        let monsters = parse_monsters(&to_arguments("9 9 2 10 7 2 7 7 2")).unwrap();
        for skill in 1..=HIGHEST_SKILL {
            for condition in 1..=HIGHEST_CONDITION {
                let sum: f64 = calculate_outcome(skill, condition, &monsters).iter().sum();
                assert_close(sum, 1.0);
            }
        }
    }

    #[test]
    fn a_player_that_is_much_stronger_is_never_hit() {
        let outcome = calculate_outcome(15, 1, &[DEATH_HAWK]);
        assert_eq!(outcome[1], 1.0);
        assert_eq!(outcome[0], 0.0);
    }

    #[test]
    fn the_table_has_all_starts() {
        let table = create_table(&[DEATH_HAWK]);
        let mut lines = table.lines();
        assert_eq!(lines.next(), Some(COLUMN_NAMES));
        let mut starts = Vec::new();
        for line in lines {
            let values: Vec<&str> = line.split(',').collect();
            assert_eq!(values.len(), 5);
            assert_eq!(values[0], values[3]);
            starts.push((values[0].to_string(), values[1].to_string()));
        }
        starts.dedup();
        assert_eq!(starts.len(), 19 * 24);
    }

    #[test]
    fn a_file_is_only_created_with_valid_arguments_and_in_an_existing_folder() {
        assert!(create_file(&to_arguments("4 5"), Path::new("")).is_err());
        let error = create_file(&to_arguments("4 5 2"), Path::new("no/such/folder")).unwrap_err();
        assert!(error.contains("cannot write"));
        assert!(error.contains("4_5_2.csv"));
        let path = create_file(&to_arguments("4 5 2"), &std::env::temp_dir()).unwrap();
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            create_table(&[DEATH_HAWK])
        );
    }
}
