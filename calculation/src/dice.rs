//! The chances that follow from throwing dice.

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

/// The chance that the player hits the monster in a round of a fight,
/// given that one hits the other. Rounds in which nothing happens
/// do not change the situation, hence these can be ignored.
pub fn chance_to_hit(player_skill: i32, monster_skill: i32) -> f64 {
    let mut hit = 0;
    let mut be_hit = 0;
    for player_dice in 2..=12 {
        for monster_dice in 2..=12 {
            let ways = count_ways_to_throw(player_dice) * count_ways_to_throw(monster_dice);
            let player_attack = player_skill + player_dice;
            let monster_attack = monster_skill + monster_dice;
            if player_attack > monster_attack {
                hit += ways;
            } else if player_attack < monster_attack {
                be_hit += ways;
            }
        }
    }
    f64::from(hit) / f64::from(hit + be_hit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_dice_have_36_outcomes() {
        let ways: u32 = (2..=12).map(count_ways_to_throw).sum();
        assert_eq!(ways, 36);
        assert_eq!(count_ways_to_throw(1), 0);
        assert_eq!(count_ways_to_throw(7), 6);
        assert_eq!(count_ways_to_throw(13), 0);
    }

    #[test]
    fn a_throw_equal_to_the_value_succeeds() {
        assert_eq!(chance_to_throw_at_most(1), 0.0);
        assert_eq!(chance_to_throw_at_most(2), 1.0 / 36.0);
        assert_eq!(chance_to_throw_at_most(7), 21.0 / 36.0);
        assert_eq!(chance_to_throw_at_most(8), 26.0 / 36.0);
        assert_eq!(chance_to_throw_at_most(12), 1.0);
        assert_eq!(chance_to_throw_at_most(13), 1.0);
    }

    #[test]
    fn equal_skills_give_equal_chances() {
        assert_eq!(chance_to_hit(8, 8), 0.5);
        assert!(chance_to_hit(9, 8) > 0.5);
        assert!(chance_to_hit(7, 8) < 0.5);
        assert_eq!(chance_to_hit(20, 8), 1.0);
        let sum = chance_to_hit(9, 7) + chance_to_hit(7, 9);
        assert!((sum - 1.0).abs() < 1e-12);
    }
}
