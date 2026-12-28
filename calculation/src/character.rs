//! The characters a player can start with.

use crate::dice::count_ways_to_throw;

/// The potion that is picked at the start of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Potion {
    /// Restores the condition, called 'stamina potion' in the computer game
    Health,
    /// Restores the skill, called 'dexterity potion' in the computer game
    Skill,
    /// Adds one point to the initial luck, then restores the luck
    Luck,
}

impl Potion {
    pub const ALL: [Potion; 3] = [Potion::Health, Potion::Skill, Potion::Luck];

    pub fn name(self) -> &'static str {
        match self {
            Potion::Health => "health",
            Potion::Skill => "skill",
            Potion::Luck => "luck",
        }
    }
}

/// A character at the start of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Character {
    pub condition: i32,
    /// The skill without that of the equipment
    pub skill: i32,
    pub luck: i32,
    pub potion: Potion,
}

impl Character {
    /// The chance to get this character from the dice rolls:
    /// two dice for the condition, one for the skill and one for the luck.
    pub fn chance_of_dice_rolls(&self) -> f64 {
        f64::from(count_ways_to_throw(self.condition - 12)) / 36.0 / 6.0 / 6.0
    }
}

/// All characters: each result of the dice rolls, for each potion.
/// Characters with the same dice rolls are next to each other,
/// in the order of the potions.
pub fn create_all_characters() -> Vec<Character> {
    let mut characters = Vec::new();
    for condition in 12 + 2..=12 + 12 {
        for skill in 3 + 1..=3 + 6 {
            for luck in 6 + 1..=6 + 6 {
                for potion in Potion::ALL {
                    characters.push(Character {
                        condition,
                        skill,
                        luck,
                        potion,
                    });
                }
            }
        }
    }
    characters
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_1188_characters() {
        assert_eq!(create_all_characters().len(), 1188);
    }

    #[test]
    fn the_chances_of_the_dice_rolls_sum_to_one_per_potion() {
        for potion in Potion::ALL {
            let sum: f64 = create_all_characters()
                .iter()
                .filter(|character| character.potion == potion)
                .map(Character::chance_of_dice_rolls)
                .sum();
            assert!((sum - 1.0).abs() < 1e-12);
        }
    }
}
