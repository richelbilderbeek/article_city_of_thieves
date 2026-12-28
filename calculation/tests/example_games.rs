//! Tests that the results of the example games are those
//! of Tables E1 and E2 in the methods of the article.

use std::path::Path;

use calculation::calculation::LuckInFights;
use calculation::character::Potion;
use calculation::game::Game;
use calculation::results::{
    Measurement, STREETS, average_per_street, create_characters_csv, create_potions_csv,
    create_streets_csv, is_h_2_accepted, is_h_3_accepted, measure, summarize_potions,
};

fn measure_example_game(name: &str) -> Vec<Measurement> {
    measure_with(name, LuckInFights::Allowed)
}

fn measure_with(name: &str, luck_in_fights: LuckInFights) -> Vec<Measurement> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("example_games");
    let game = Game::read(&folder.join(name)).unwrap();
    let measurements = measure(&game, luck_in_fights);
    assert_eq!(measurements.len(), 1188);
    measurements
}

/// Test percentages, up to the four decimals of the separate script
fn assert_percentages<const N: usize>(actual: [f64; N], expected: [f64; N]) {
    for (a, e) in actual.iter().zip(expected) {
        assert!(
            (100.0 * a - e).abs() < 0.00005001,
            "{actual:?} is not {expected:?}"
        );
    }
}

/// Expected are the lowest, highest and average percentage, in the order of the potions
fn assert_potions(measurements: &[Measurement], expected: [[f64; 3]; 3], is_h_1_accepted: bool) {
    for (result, percentages) in summarize_potions(measurements).iter().zip(expected) {
        assert_percentages([result.lowest, result.highest, result.average], percentages);
        assert_eq!(result.is_h_1_accepted, is_h_1_accepted);
    }
}

#[test]
fn no_danger() {
    let measurements = measure_example_game("no_danger");
    assert_potions(&measurements, [[100.0; 3]; 3], true);
    assert_percentages(average_per_street(&measurements), [100.0; 3]);
    assert!(is_h_2_accepted(&measurements));
    assert!(is_h_3_accepted(&measurements));
}

#[test]
fn luck_test() {
    let measurements = measure_example_game("luck_test");
    let without = [58.3333, 100.0, 83.7963];
    assert_potions(
        &measurements,
        [without, without, [72.2222, 100.0, 90.7407]],
        false,
    );
    assert_percentages(average_per_street(&measurements), [90.7407; 3]);
    assert!(!is_h_2_accepted(&measurements));
    assert!(is_h_3_accepted(&measurements));
}

#[test]
fn two_fights() {
    let measurements = measure_example_game("two_fights");
    let without = [23.7324, 100.0, 91.9232];
    assert_potions(
        &measurements,
        [without, without, [29.5349, 100.0, 93.7652]],
        false,
    );
    assert_percentages(average_per_street(&measurements), [93.7652; 3]);
    assert!(!is_h_2_accepted(&measurements));
    assert!(is_h_3_accepted(&measurements));
}

/// The fallback of the stopping rule
#[test]
fn two_fights_without_luck() {
    let measurements = measure_with("two_fights", LuckInFights::NeverUsed);
    assert_potions(&measurements, [[16.1674, 100.0, 86.0619]; 3], false);
    assert!(is_h_2_accepted(&measurements));
}

#[test]
fn a_test_of_luck_remains_without_luck_in_fights() {
    let with_luck = measure_with("luck_test", LuckInFights::Allowed);
    let without_luck = measure_with("luck_test", LuckInFights::NeverUsed);
    for (a, b) in with_luck.iter().zip(&without_luck) {
        assert!((a.p_win - b.p_win).abs() < 1e-12);
    }
}

#[test]
fn a_better_character_never_has_a_lower_chance_in_two_fights() {
    let measurements = measure_example_game("two_fights");
    for a in &measurements {
        for b in &measurements {
            let (x, y) = (&a.character, &b.character);
            if x.potion == y.potion
                && x.condition <= y.condition
                && x.skill <= y.skill
                && x.luck <= y.luck
            {
                assert!(a.p_win <= b.p_win + 1e-12, "{x:?} is better than {y:?}");
            }
        }
    }
}

#[test]
fn different_streets() {
    let measurements = measure_example_game("different_streets");
    assert_potions(&measurements, [[100.0; 3]; 3], true);
    assert_percentages(average_per_street(&measurements), [100.0, 93.7652, 0.0]);
    assert!(is_h_2_accepted(&measurements));
    assert!(!is_h_3_accepted(&measurements));
}

#[test]
fn key_street_has_the_same_fights_as_the_game_with_two_fights() {
    let two_fights = measure_example_game("two_fights");
    let different_streets = measure_example_game("different_streets");
    let key_street = STREETS
        .iter()
        .position(|(name, _)| *name == "key_street")
        .unwrap();
    for (a, b) in two_fights.iter().zip(&different_streets) {
        assert!((a.p_win - b.p_streets[key_street]).abs() < 1e-12);
    }
}

#[test]
fn creates_csv_files() {
    let measurements = measure_example_game("luck_test");
    let characters = create_characters_csv(&measurements);
    assert_eq!(characters.lines().count(), 1 + 1188);
    assert_eq!(
        characters.lines().next().unwrap(),
        "condition,skill,luck,potion,p_win,p_clock_street,p_key_street,p_market_street"
    );
    assert_eq!(
        characters.lines().nth(1).unwrap(),
        "14,4,7,health,0.583333333333,0.583333333333,0.583333333333,0.583333333333"
    );
    let potions = create_potions_csv(&measurements);
    assert_eq!(potions.lines().count(), 1 + Potion::ALL.len());
    assert!(
        potions.contains("luck,0.722222222222,1.000000000000,0.907407407407,rejected,rejected")
    );
    let streets = create_streets_csv(&measurements);
    assert!(streets.contains("key_street,0.907407407407,accepted"));
}
