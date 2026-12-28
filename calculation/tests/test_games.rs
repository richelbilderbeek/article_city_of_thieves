//! Test the calculation on made-up games that have all features of the actual game.

use std::path::Path;

use calculation::calculation::Calculation;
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
    Calculation::new(&game, NO_JUNCTION).chance_to_win(&character, None)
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
