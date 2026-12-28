//! All information that determines what can still happen in the game,
//! and the rules that change it without throwing dice.

use crate::character::{Character, Potion};
use crate::game::{
    CARRALIFS_SWORD, CHAINMAIL_COAT, COPPER_BROOCH, CURSED_GLOVE, CURSED_SHIELD, ELVEN_BOOTS,
    GOLDEN_BROOCH, HEALTH_POTION, HELMET, Items, LUCK_POTION, MAGNIFICENT_SHIELD, ORDINARY_SWORD,
    POTIONS, Requirement, SHIELD, SILVER_BROOCH, SKILL_POTION, UNICORN_SHIELD,
};

/// The condition points gained by eating a provision
const CONDITION_PER_PROVISION: i8 = 4;

/// The condition points lost per arrow that hits the player, and gained when it is removed
const DAMAGE_PER_ARROW: i8 = 3;
const CONDITION_PER_REMOVED_ARROW: i8 = 2;

/// What is not in use, such as the condition of a monster outside a fight
pub const NONE: i8 = -1;

/// The part of a chapter
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    /// The start of a chapter, at which the player can rest
    Start,
    /// The start of a round of a fight
    Fight,
    Shop,
    PawnShop,
    DiceGame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Situation {
    pub items: Items,
    pub chapter: u16,
    /// The chapter that must be picked at the junction, if this can still be reached, else 0
    pub street: u16,
    pub gold: i16,
    pub phase: Phase,
    pub condition: i8,
    pub initial_condition: i8,
    /// The skill without that of the equipment
    pub skill: i8,
    pub initial_skill: i8,
    /// The luck without that of the brooches
    pub luck: i8,
    pub initial_luck: i8,
    pub provisions: i8,
    /// The number of arrows that stick in the player
    pub arrows: i8,
    /// The index and condition of the monster that is fought
    pub monster_index: i8,
    pub monster_condition: i8,
    /// When fighting two monsters at the same time: the condition of the other one
    pub other_monster_condition: i8,
    /// The number of rounds until the player can escape, at the end of this round
    pub n_rounds_until_escape: i8,
    /// The number of rounds, including this one, in which the player can still win in time
    pub n_rounds_left_in_time: i8,
    /// The number of rounds of the dice game that can still be played
    pub n_dice_rounds_left: i8,
}

impl Situation {
    pub fn at_start(character: &Character) -> Situation {
        let potion = match character.potion {
            Potion::Health => HEALTH_POTION,
            Potion::Skill => SKILL_POTION,
            Potion::Luck => LUCK_POTION,
        };
        let to_i8 = |value: i32| i8::try_from(value).expect("a statistic must be small");
        Situation {
            items: SHIELD | CARRALIFS_SWORD | potion,
            chapter: 1,
            street: 0,
            gold: 30,
            phase: Phase::Start,
            condition: to_i8(character.condition),
            initial_condition: to_i8(character.condition),
            skill: to_i8(character.skill),
            initial_skill: to_i8(character.skill),
            luck: to_i8(character.luck),
            initial_luck: to_i8(character.luck),
            provisions: 10,
            arrows: 0,
            monster_index: NONE,
            monster_condition: NONE,
            other_monster_condition: NONE,
            n_rounds_until_escape: NONE,
            n_rounds_left_in_time: NONE,
            n_dice_rounds_left: NONE,
        }
    }

    pub fn has(&self, items: Items) -> bool {
        self.items & items == items
    }

    pub fn is_dead(&self) -> bool {
        self.condition <= 0
    }

    /// The skill, including that of the equipment.
    /// Only the best shield and sword count, unless a shield is cursed.
    pub fn total_skill(&self) -> i32 {
        let mut skill = i32::from(self.skill);
        if self.has(CURSED_SHIELD) {
            // The cursed shield is used, which adds nothing
        } else if self.has(UNICORN_SHIELD) {
            skill += 3;
        } else if self.has(MAGNIFICENT_SHIELD) {
            skill += 2;
        } else if self.has(SHIELD) {
            skill += 1;
        }
        if self.has(CARRALIFS_SWORD) {
            skill += 2;
        } else if self.has(ORDINARY_SWORD) {
            skill += 1;
        }
        if self.has(CHAINMAIL_COAT) {
            skill += 2;
        }
        if self.has(ELVEN_BOOTS) {
            skill += 1;
        }
        if self.has(CURSED_GLOVE) {
            skill -= 2;
        }
        skill
    }

    /// The attack strength before throwing dice.
    pub fn strength(&self) -> i32 {
        let has_strong_shield = self.has(UNICORN_SHIELD) || self.has(MAGNIFICENT_SHIELD);
        self.total_skill()
            + i32::from(self.has(HELMET))
            + i32::from(has_strong_shield && !self.has(CURSED_SHIELD))
    }

    /// The luck, including that of the brooches.
    pub fn total_luck(&self) -> i32 {
        i32::from(self.luck) - i32::from(self.has(COPPER_BROOCH))
            + 2 * i32::from(self.has(GOLDEN_BROOCH))
    }

    pub fn satisfies(&self, requirement: Requirement) -> bool {
        match requirement {
            Requirement::None => true,
            Requirement::HasAll(items) => self.items & items == items,
            Requirement::NotAll(items) => self.items & items != items,
            Requirement::HasAny(items) => self.items & items != 0,
            Requirement::HasNone(items) => self.items & items == 0,
            Requirement::Gold(gold) => self.gold >= gold,
            Requirement::Provisions(provisions) => self.provisions >= provisions,
        }
    }

    pub fn can_eat(&self) -> bool {
        self.provisions > 0 && self.condition < self.initial_condition
    }

    pub fn eat(mut self) -> Situation {
        self.provisions -= 1;
        self.change_condition(CONDITION_PER_PROVISION);
        self
    }

    /// Does drinking the potion restore or increase anything?
    pub fn can_use_potion(&self) -> bool {
        (self.has(HEALTH_POTION) && self.condition < self.initial_condition)
            || (self.has(SKILL_POTION) && self.skill < self.initial_skill)
            || self.has(LUCK_POTION)
    }

    pub fn drink(mut self) -> Situation {
        if self.has(HEALTH_POTION) {
            self.condition = self.initial_condition;
        } else if self.has(SKILL_POTION) {
            self.skill = self.initial_skill;
        } else {
            self.initial_luck += 1;
            self.luck = self.initial_luck;
        }
        self.items &= !POTIONS;
        self
    }

    /// The condition never exceeds its initial value. A dead player has a condition of 0.
    pub fn change_condition(&mut self, change: i8) {
        self.condition = (self.condition + change).clamp(0, self.initial_condition);
    }

    pub fn change_skill(&mut self, change: i8) {
        self.skill = (self.skill + change).min(self.initial_skill);
    }

    pub fn change_luck(&mut self, change: i8) {
        self.luck = (self.luck + change).min(self.initial_luck);
    }

    pub fn change_gold(&mut self, change: i16) {
        self.gold = (self.gold + change).max(0);
    }

    pub fn change_provisions(&mut self, change: i8) {
        self.provisions = (self.provisions + change).max(0);
    }

    pub fn be_hit_by_arrows(&mut self, n_arrows: i8) {
        self.arrows += n_arrows;
        self.change_condition(-DAMAGE_PER_ARROW * n_arrows);
    }

    pub fn remove_arrows(&mut self) {
        self.change_condition(CONDITION_PER_REMOVED_ARROW * self.arrows);
        self.arrows = 0;
    }

    pub fn lose_condition(mut self, damage: i8) -> Situation {
        self.change_condition(-damage);
        self
    }

    /// Each test of luck costs one point of luck.
    pub fn after_luck_test(mut self) -> Situation {
        self.luck -= 1;
        self
    }

    /// The silver brooch restores one point of condition after each battle.
    pub fn after_battle(mut self) -> Situation {
        if self.has(SILVER_BROOCH) && !self.is_dead() {
            self.change_condition(1);
        }
        self
    }

    /// Go to the start of a chapter.
    pub fn go_to(mut self, chapter: usize) -> Situation {
        self.chapter = u16::try_from(chapter).expect("a chapter number must be small");
        self.phase = Phase::Start;
        self.monster_index = NONE;
        self.monster_condition = NONE;
        self.other_monster_condition = NONE;
        self.n_rounds_until_escape = NONE;
        self.n_rounds_left_in_time = NONE;
        self.n_dice_rounds_left = NONE;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(potion: Potion) -> Situation {
        Situation::at_start(&Character {
            condition: 20,
            skill: 6,
            luck: 7,
            potion,
        })
    }

    fn with_items(items: Items) -> Situation {
        Situation {
            items,
            ..start(Potion::Health)
        }
    }

    #[test]
    fn the_initial_equipment_adds_three_skill() {
        assert_eq!(start(Potion::Health).total_skill(), 6 + 3);
        assert_eq!(with_items(0).total_skill(), 6);
    }

    #[test]
    fn equipment_adds_skill() {
        for (items, skill) in [
            (CARRALIFS_SWORD, 2),
            (ORDINARY_SWORD, 1),
            (CARRALIFS_SWORD | ORDINARY_SWORD, 2),
            (SHIELD, 1),
            (SHIELD | MAGNIFICENT_SHIELD, 2),
            (SHIELD | MAGNIFICENT_SHIELD | UNICORN_SHIELD, 3),
            (SHIELD | UNICORN_SHIELD | CURSED_SHIELD, 0),
            (CHAINMAIL_COAT, 2),
            (ELVEN_BOOTS, 1),
            (CURSED_GLOVE, -2),
            (HELMET, 0),
        ] {
            assert_eq!(with_items(items).total_skill(), 6 + skill, "{items:b}");
        }
    }

    #[test]
    fn the_helmet_and_better_shields_add_attack_strength() {
        for (items, strength) in [
            (0, 0),
            (HELMET, 1),
            (SHIELD, 1),
            (MAGNIFICENT_SHIELD, 2 + 1),
            (UNICORN_SHIELD | MAGNIFICENT_SHIELD, 3 + 1),
            (UNICORN_SHIELD | CURSED_SHIELD, 0),
        ] {
            assert_eq!(with_items(items).strength(), 6 + strength, "{items:b}");
        }
    }

    #[test]
    fn brooches_change_luck_and_condition() {
        assert_eq!(with_items(COPPER_BROOCH).total_luck(), 6);
        assert_eq!(with_items(GOLDEN_BROOCH).total_luck(), 9);
        assert_eq!(with_items(GOLDEN_BROOCH | COPPER_BROOCH).total_luck(), 8);
        let hurt = with_items(SILVER_BROOCH).lose_condition(5);
        assert_eq!(hurt.after_battle().condition, 16);
        assert!(hurt.lose_condition(20).after_battle().is_dead());
    }

    #[test]
    fn eating_never_gives_more_than_the_initial_condition() {
        let hurt = start(Potion::Health).lose_condition(10);
        assert_eq!(hurt.eat().condition, 14);
        assert_eq!(hurt.eat().provisions, 9);
        assert_eq!(hurt.eat().eat().eat().condition, 20);
        assert!(hurt.can_eat() && !start(Potion::Health).can_eat());
    }

    #[test]
    fn each_potion_restores_its_statistic() {
        for potion in Potion::ALL {
            let mut situation = start(potion);
            assert_eq!(situation.can_use_potion(), potion == Potion::Luck);
            situation.condition = 1;
            situation.skill = 1;
            situation.luck = 1;
            assert!(situation.can_use_potion());
            let after = situation.drink();
            assert_eq!(after.items & POTIONS, 0);
            let expected = match potion {
                Potion::Health => (20, 1, 1),
                Potion::Skill => (1, 6, 1),
                Potion::Luck => (1, 1, 8),
            };
            assert_eq!((after.condition, after.skill, after.luck), expected);
        }
    }

    #[test]
    fn arrows_hurt_and_removing_them_heals_partially() {
        let mut situation = start(Potion::Health);
        situation.be_hit_by_arrows(2);
        assert_eq!((situation.arrows, situation.condition), (2, 14));
        situation.remove_arrows();
        assert_eq!((situation.arrows, situation.condition), (0, 18));
    }
}
