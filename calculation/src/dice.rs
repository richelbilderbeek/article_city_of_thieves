//! The chances that follow from throwing dice.

use std::sync::LazyLock;

/// The number of ways to throw a sum with two dice, of the 36 outcomes.
pub fn count_ways_to_throw(sum: i32) -> u32 {
    match sum {
        2..=7 => (sum - 1) as u32,
        8..=12 => (13 - sum) as u32,
        _ => 0,
    }
}

/// The chance that the sum of two dice is equal to or less than a value.
/// This is the chance to be lucky, as well as the chance to pass a skill test.
pub fn chance_to_throw_at_most(value: i32) -> f64 {
    let ways: u32 = (2..=12)
        .filter(|&sum| sum <= value)
        .map(count_ways_to_throw)
        .sum();
    f64::from(ways) / 36.0
}

/// The chances in a round of a fight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundChances {
    /// The player hits the monster
    pub hit: f64,
    /// The monster hits the player
    pub be_hit: f64,
    /// Nobody hits the other
    pub nothing: f64,
}

/// Bigger differences in strength have the same chances
const MAX_DIFFERENCE: i32 = 11;

static ROUND_CHANCES: LazyLock<Vec<RoundChances>> = LazyLock::new(|| {
    (-MAX_DIFFERENCE..=MAX_DIFFERENCE)
        .map(calculate_round_chances)
        .collect()
});

/// The chances in a round, from the skill of the player (including all that adds to
/// the attack strength) and that of the monster.
pub fn round_chances(player_strength: i32, monster_strength: i32) -> RoundChances {
    let difference = (player_strength - monster_strength).clamp(-MAX_DIFFERENCE, MAX_DIFFERENCE);
    ROUND_CHANCES[(difference + MAX_DIFFERENCE) as usize]
}

fn calculate_round_chances(difference: i32) -> RoundChances {
    let mut hit = 0;
    let mut be_hit = 0;
    let mut nothing = 0;
    for player_dice in 2..=12 {
        for monster_dice in 2..=12 {
            let ways = count_ways_to_throw(player_dice) * count_ways_to_throw(monster_dice);
            match (difference + player_dice).cmp(&monster_dice) {
                std::cmp::Ordering::Greater => hit += ways,
                std::cmp::Ordering::Less => be_hit += ways,
                std::cmp::Ordering::Equal => nothing += ways,
            }
        }
    }
    let n = f64::from(36 * 36);
    RoundChances {
        hit: f64::from(hit) / n,
        be_hit: f64::from(be_hit) / n,
        nothing: f64::from(nothing) / n,
    }
}

/// The chances to win and lose a round of the dice game.
/// The player and three dwarves each throw two dice. The player wins with the highest sum,
/// loses if anyone has a higher sum, and nothing happens otherwise.
pub fn dice_game_chances() -> (f64, f64) {
    static CHANCES: LazyLock<(f64, f64)> = LazyLock::new(|| {
        let mut win = 0.0;
        let mut no_loss = 0.0;
        for sum in 2..=12 {
            let chance = f64::from(count_ways_to_throw(sum)) / 36.0;
            win += chance * chance_to_throw_at_most(sum - 1).powi(3);
            no_loss += chance * chance_to_throw_at_most(sum).powi(3);
        }
        (win, 1.0 - no_loss)
    });
    *CHANCES
}

/// The chance to win the ball game. The player and a man throw a ball to each other,
/// where each drops the ball with a chance of 1/6 and the player is the first to catch.
pub const CHANCE_TO_WIN_BALL_GAME: f64 = 5.0 / 11.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_dice_have_36_outcomes() {
        assert_eq!((0..=20).map(count_ways_to_throw).sum::<u32>(), 36);
    }

    #[test]
    fn a_throw_equal_to_the_value_succeeds() {
        assert_eq!(chance_to_throw_at_most(1), 0.0);
        assert_eq!(chance_to_throw_at_most(2), 1.0 / 36.0);
        assert_eq!(chance_to_throw_at_most(7), 21.0 / 36.0);
        assert_eq!(chance_to_throw_at_most(12), 1.0);
        assert_eq!(chance_to_throw_at_most(13), 1.0);
    }

    #[test]
    fn the_chances_in_a_round_sum_to_one() {
        for skill in 0..=30 {
            let chances = round_chances(skill, 9);
            assert!((chances.hit + chances.be_hit + chances.nothing - 1.0).abs() < 1e-12);
        }
        let equal = round_chances(9, 9);
        assert_eq!(equal.hit, equal.be_hit);
        assert_eq!(equal.nothing, 146.0 / 1296.0);
        assert_eq!(round_chances(20, 9).hit, 1.0);
        assert_eq!(round_chances(9, 20).be_hit, 1.0);
        assert!(round_chances(19, 9).hit < 1.0);
    }

    #[test]
    fn the_ball_game_is_won_if_the_man_is_the_first_to_drop_the_ball() {
        // The player catches, then the man drops, or both catch and it starts again
        let p = CHANCE_TO_WIN_BALL_GAME;
        assert!((p - (5.0 / 6.0 * 1.0 / 6.0 + 25.0 / 36.0 * p)).abs() < 1e-12);
    }

    #[test]
    fn the_dice_game_matches_a_count_of_all_outcomes() {
        let mut n_win = 0_u64;
        let mut n_lose = 0_u64;
        let ways = |sum: i32| u64::from(count_ways_to_throw(sum));
        for player in 2..=12 {
            for a in 2..=12 {
                for b in 2..=12 {
                    for c in 2..=12 {
                        let n = ways(player) * ways(a) * ways(b) * ways(c);
                        let highest = a.max(b).max(c);
                        if player > highest {
                            n_win += n;
                        } else if player < highest {
                            n_lose += n;
                        }
                    }
                }
            }
        }
        let n = 36_f64.powi(4);
        let (win, lose) = dice_game_chances();
        assert!((win - n_win as f64 / n).abs() < 1e-12);
        assert!((lose - n_lose as f64 / n).abs() < 1e-12);
    }
}
