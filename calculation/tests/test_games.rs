//! Test the calculation on made-up games that have all features of the actual game.

use std::path::Path;

use calculation::calculation::{Calculation, Choice, LuckInFights, Question};
use calculation::character::{Character, Potion};
use calculation::game::Game;

const NO_JUNCTION: usize = 0;

fn read_test_game(name: &str) -> Game {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_games")
        .join(name);
    Game::read(&folder).unwrap()
}

/// The chance to win of the first character: that with the worst dice rolls and a health potion
fn chance_to_win(name: &str) -> f64 {
    let game = read_test_game(name);
    let character = Character {
        condition: 14,
        skill: 4,
        luck: 7,
        potion: Potion::Health,
    };
    Calculation::new(&game, NO_JUNCTION, LuckInFights::Allowed).chance_to_win(&character, None)
}

/// The expected chances to win are calculated by a separate script of the computer game,
/// scripts/calculate_made_up_games.py, that has its own description of these games
#[test]
fn the_games_of_the_computer_game_match_its_own_calculation() {
    for (name, expected) in [
        ("fights", 0.454_695_449_598),
        ("shops_and_games", 0.478_161_800_915),
    ] {
        let chance = chance_to_win(name);
        assert!((chance - expected).abs() < 1e-9, "{name}: {chance}");
    }
}

#[test]
fn without_luck_in_fights_luck_is_never_used_and_there_are_fewer_situations() {
    let game = read_test_game("fights");
    let character = Character {
        condition: 14,
        skill: 4,
        luck: 7,
        potion: Potion::Health,
    };
    let calculate = |luck_in_fights| {
        let mut calculation = Calculation::new(&game, NO_JUNCTION, luck_in_fights);
        let choices = calculation.record(&character);
        let n_yes = choices
            .iter()
            .filter(|c| c.choice == Choice::Yes && c.question != Question::Escape)
            .count();
        let chance = calculation.chance_to_win(&character, None);
        (n_yes, chance, calculation.count_situations())
    };
    let with_luck = calculate(LuckInFights::Allowed);
    let without_luck = calculate(LuckInFights::NeverUsed);
    assert!(with_luck.0 > 0);
    assert_eq!(without_luck.0, 0);
    assert!(without_luck.1 < with_luck.1);
    assert!(without_luck.2 < with_luck.2);
}
