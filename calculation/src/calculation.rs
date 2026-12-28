//! Calculates the chance to win a game, when each choice made is the best one.
//!
//! This is dynamic programming: the chance to win in a situation follows from
//! the chances to win in the situations that can come next.
//! Each situation is calculated only once.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

use crate::character::{Character, Potion};
use crate::dice::{chance_to_hit, chance_to_throw_at_most};
use crate::game::{Chapter, Consequence, Game, INITIAL_EQUIPMENT, Monster, Requirement};

/// The condition points gained by eating a provision
const CONDITION_PER_PROVISION: i32 = 4;

/// The condition points a monster loses when it is hit,
/// without using luck, when lucky and when unlucky
pub(crate) const DAMAGE: i32 = 2;
pub(crate) const DAMAGE_WHEN_LUCKY: i32 = 4;
pub(crate) const DAMAGE_WHEN_UNLUCKY: i32 = 1;

/// The condition points the player loses when hit, when lucky
pub(crate) fn damage_when_lucky(damage: i32) -> i32 {
    damage - damage / 2
}

/// The condition points the player loses when hit, when unlucky
pub(crate) fn damage_when_unlucky(damage: i32) -> i32 {
    damage + damage / 2
}

/// All information that determines what can still happen in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Situation {
    pub chapter: usize,
    /// The index of the monster being fought and its condition, if any
    pub fight: Option<(usize, i32)>,
    pub condition: i32,
    pub initial_condition: i32,
    pub skill: i32,
    pub initial_skill: i32,
    pub luck: i32,
    pub initial_luck: i32,
    pub gold: i32,
    pub provisions: i32,
    pub potion: Option<Potion>,
    /// Each bit is an item
    pub items: u64,
    /// The chapter that must be picked at the junction, if this can still be reached
    pub street: Option<usize>,
}

impl Situation {
    pub fn at_start(character: &Character) -> Situation {
        Situation {
            chapter: 1,
            fight: None,
            condition: character.condition,
            initial_condition: character.condition,
            skill: character.skill,
            initial_skill: character.skill,
            luck: character.luck,
            initial_luck: character.luck,
            gold: 30,
            provisions: 10,
            potion: Some(character.potion),
            items: (1 << INITIAL_EQUIPMENT.len()) - 1,
            street: None,
        }
    }

    /// The skill, including that of the equipment.
    pub(crate) fn total_skill(&self) -> i32 {
        let equipment: i32 = INITIAL_EQUIPMENT
            .iter()
            .enumerate()
            .filter(|(index, _)| self.items & (1 << index) != 0)
            .map(|(_, (_, skill))| skill)
            .sum();
        self.skill + equipment
    }

    pub(crate) fn can_eat(&self) -> bool {
        self.provisions > 0 && self.condition < self.initial_condition
    }

    pub(crate) fn eat(mut self) -> Situation {
        self.provisions -= 1;
        self.change_condition(CONDITION_PER_PROVISION);
        self
    }

    /// Does drinking the potion restore or increase anything?
    pub(crate) fn can_use_potion(&self) -> bool {
        match self.potion {
            Some(Potion::Health) => self.condition < self.initial_condition,
            Some(Potion::Skill) => self.skill < self.initial_skill,
            Some(Potion::Luck) => true,
            None => false,
        }
    }

    pub(crate) fn drink(mut self) -> Situation {
        match self.potion.take().expect("must have a potion") {
            Potion::Health => self.condition = self.initial_condition,
            Potion::Skill => self.skill = self.initial_skill,
            Potion::Luck => {
                self.initial_luck += 1;
                self.luck = self.initial_luck;
            }
        }
        self
    }

    fn change_condition(&mut self, change: i32) {
        self.condition = (self.condition + change).min(self.initial_condition);
    }

    pub(crate) fn apply(mut self, consequence: &Consequence) -> Situation {
        self.fight = None;
        self.change_condition(consequence.condition);
        self.skill = (self.skill + consequence.skill).min(self.initial_skill);
        self.luck = (self.luck + consequence.luck).min(self.initial_luck);
        self.gold = (self.gold + consequence.gold).max(0);
        self.provisions = (self.provisions + consequence.provisions).max(0);
        self.items = (self.items | consequence.items_to_add) & !consequence.items_to_remove;
        if consequence.next_chapter != 0 {
            self.chapter = consequence.next_chapter;
        }
        self
    }

    pub(crate) fn satisfies(&self, requirement: Requirement) -> bool {
        match requirement {
            Requirement::None => true,
            Requirement::Has(item) => self.items & item != 0,
            Requirement::HasNot(item) => self.items & item == 0,
            Requirement::Gold(gold) => self.gold >= gold,
            Requirement::Provisions(provisions) => self.provisions >= provisions,
        }
    }

    /// The situation after a test of luck, before its consequences.
    pub(crate) fn use_luck(mut self) -> Situation {
        self.luck -= 1;
        self
    }

    pub(crate) fn start_fight(mut self, monsters: &[Monster]) -> Situation {
        self.fight = Some((0, monsters[0].condition));
        self
    }

    /// The player hits the monster that is being fought.
    pub(crate) fn hit(
        mut self,
        damage: i32,
        monsters: &[Monster],
        consequence: &Consequence,
    ) -> Situation {
        let (index, condition) = self.fight.expect("must be in a fight");
        if condition > damage {
            self.fight = Some((index, condition - damage));
            self
        } else if let Some(next_monster) = monsters.get(index + 1) {
            self.fight = Some((index + 1, next_monster.condition));
            self
        } else {
            self.apply(consequence)
        }
    }

    /// The player is hit by a monster.
    pub(crate) fn be_hit(mut self, damage: i32) -> Situation {
        self.condition -= damage;
        self
    }
}

/// Calculates the chances to win a game.
pub struct Calculation<'a> {
    pub(crate) game: &'a Game,
    /// The chapter where a street is picked
    junction: usize,
    chapters_before_junction: HashSet<usize>,
    chances: HashMap<Situation, f64, BuildHasherDefault<FastHasher>>,
}

impl<'a> Calculation<'a> {
    pub fn new(game: &'a Game, junction: usize) -> Calculation<'a> {
        Calculation {
            game,
            junction,
            chapters_before_junction: game.chapters_that_can_reach(junction),
            chances: HashMap::default(),
        }
    }

    /// The number of situations of which the chance to win is stored.
    pub fn count_situations(&self) -> usize {
        self.chances.len()
    }

    /// Different characters share few situations. Hence, memory is saved by
    /// forgetting the chances after each character.
    pub fn forget_situations(&mut self) {
        self.chances.clear();
    }

    /// The chance to win the game for a character.
    /// If a street is given, the other streets cannot be picked.
    pub fn chance_to_win(&mut self, character: &Character, street: Option<usize>) -> f64 {
        let mut situation = Situation::at_start(character);
        situation.street = street;
        self.chance(situation)
    }

    /// The chance to win the game from a situation.
    pub fn chance(&mut self, mut situation: Situation) -> f64 {
        if situation.condition <= 0 {
            return 0.0;
        }
        if !self.chapters_before_junction.contains(&situation.chapter) {
            situation.street = None;
        }
        if let Some(&chance) = self.chances.get(&situation) {
            return chance;
        }
        let chance = match situation.fight {
            Some((index, monster_condition)) => {
                self.chance_in_fight(situation, index, monster_condition)
            }
            None => self.chance_in_chapter(situation),
        };
        self.chances.insert(situation, chance);
        chance
    }

    /// The best of going on, eating and drinking the potion.
    fn chance_in_chapter(&mut self, situation: Situation) -> f64 {
        let game = self.game;
        let chapter = &game.chapters[&situation.chapter];
        match chapter {
            Chapter::Won => return 1.0,
            Chapter::Lost => return 0.0,
            _ => {}
        }
        let mut best = self.chance_when_going_on(situation, chapter);
        if situation.can_eat() {
            best = best.max(self.chance(situation.eat()));
        }
        if situation.potion.is_some() {
            best = best.max(self.chance(situation.drink()));
        }
        best
    }

    pub(crate) fn chance_when_going_on(&mut self, situation: Situation, chapter: &Chapter) -> f64 {
        match chapter {
            Chapter::Won => 1.0,
            Chapter::Lost => 0.0,
            Chapter::Normal(consequence) => self.chance(situation.apply(consequence)),
            Chapter::Options(options, consequence) => {
                let mut best: Option<f64> = None;
                for option in options {
                    let next_chapter = option.consequence.next_chapter;
                    let is_other_street = situation.chapter == self.junction
                        && situation
                            .street
                            .is_some_and(|street| street != next_chapter);
                    if is_other_street || !situation.satisfies(option.requirement) {
                        continue;
                    }
                    let next = situation.apply(&option.consequence).apply(consequence);
                    let chance = self.chance(next);
                    best = Some(best.map_or(chance, |b| b.max(chance)));
                }
                best.unwrap_or_else(|| panic!("no option can be picked: {situation:?}"))
            }
            Chapter::TestLuck(lucky, unlucky) => {
                let chance = chance_to_throw_at_most(situation.luck);
                let after_test = situation.use_luck();
                self.average(chance, after_test.apply(lucky), after_test.apply(unlucky))
            }
            Chapter::TestSkill(success, failure) => self.average(
                chance_to_throw_at_most(situation.total_skill()),
                situation.apply(success),
                situation.apply(failure),
            ),
            Chapter::Fight(monsters, _) => self.chance(situation.start_fight(monsters)),
        }
    }

    /// The average of two chances to win, weighted by the chance on the first situation.
    /// A situation that cannot happen is not calculated.
    fn average(&mut self, chance: f64, first: Situation, second: Situation) -> f64 {
        let mut sum = 0.0;
        if chance > 0.0 {
            sum += chance * self.chance(first);
        }
        if chance < 1.0 {
            sum += (1.0 - chance) * self.chance(second);
        }
        sum
    }

    fn chance_in_fight(&mut self, situation: Situation, index: usize, condition: i32) -> f64 {
        let game = self.game;
        let Chapter::Fight(monsters, consequence) = &game.chapters[&situation.chapter] else {
            panic!("must be in a fighting chapter: {situation:?}");
        };
        let chance_to_hit = chance_to_hit(situation.total_skill(), monsters[index].skill);
        let mut chance = 0.0;
        if chance_to_hit > 0.0 {
            let mut best = self.chance(situation.hit(DAMAGE, monsters, consequence));
            // Using luck has no use when the monster dies anyway
            if condition > DAMAGE {
                best =
                    best.max(self.chance_when_hitting_with_luck(situation, monsters, consequence));
            }
            chance += chance_to_hit * best;
        }
        if chance_to_hit < 1.0 {
            let damage = monsters[index].damage;
            let without_luck = self.chance(situation.be_hit(damage));
            let with_luck = self.chance_when_being_hit_with_luck(situation, damage);
            chance += (1.0 - chance_to_hit) * without_luck.max(with_luck);
        }
        chance
    }

    /// The player has hit the monster and uses luck to do more damage.
    pub(crate) fn chance_when_hitting_with_luck(
        &mut self,
        situation: Situation,
        monsters: &[Monster],
        consequence: &Consequence,
    ) -> f64 {
        let chance_to_be_lucky = chance_to_throw_at_most(situation.luck);
        if chance_to_be_lucky == 0.0 {
            return 0.0;
        }
        let after_test = situation.use_luck();
        self.average(
            chance_to_be_lucky,
            after_test.hit(DAMAGE_WHEN_LUCKY, monsters, consequence),
            after_test.hit(DAMAGE_WHEN_UNLUCKY, monsters, consequence),
        )
    }

    /// The player is hit by the monster and uses luck to get less damage.
    pub(crate) fn chance_when_being_hit_with_luck(
        &mut self,
        situation: Situation,
        damage: i32,
    ) -> f64 {
        let chance_to_be_lucky = chance_to_throw_at_most(situation.luck);
        if chance_to_be_lucky == 0.0 {
            return 0.0;
        }
        let after_test = situation.use_luck();
        self.average(
            chance_to_be_lucky,
            after_test.be_hit(damage_when_lucky(damage)),
            after_test.be_hit(damage_when_unlucky(damage)),
        )
    }
}

/// A fast way to convert a situation to a number, to find it back quickly.
/// It does not influence the results.
#[derive(Default)]
pub struct FastHasher(u64);

impl Hasher for FastHasher {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_u64(u64::from(byte));
        }
    }

    fn write_i32(&mut self, value: i32) {
        self.write_u64(value as u64);
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }

    fn write_isize(&mut self, value: isize) {
        self.write_u64(value as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::parse;

    const NO_JUNCTION: usize = 0;

    fn character(condition: i32, skill: i32, luck: i32, potion: Potion) -> Character {
        Character {
            condition,
            skill,
            luck,
            potion,
        }
    }

    fn chance_of(chapters: &[(usize, &str)], situation: Situation) -> f64 {
        let game = parse(chapters).unwrap();
        Calculation::new(&game, NO_JUNCTION).chance(situation)
    }

    fn start(potion: Potion) -> Situation {
        Situation::at_start(&character(20, 6, 7, potion))
    }

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-12, "{a} is not {b}");
    }

    #[test]
    fn the_initial_equipment_adds_three_skill() {
        let mut situation = start(Potion::Health);
        assert_eq!(situation.total_skill(), 6 + 3);
        situation.items = 0;
        assert_eq!(situation.total_skill(), 6);
    }

    #[test]
    fn eating_never_gives_more_than_the_initial_condition() {
        let mut situation = start(Potion::Health);
        situation.condition = 10;
        assert_eq!(situation.eat().condition, 14);
        assert_eq!(situation.eat().provisions, 9);
        situation.condition = 18;
        assert_eq!(situation.eat().condition, 20);
    }

    #[test]
    fn each_potion_restores_its_statistic() {
        for potion in Potion::ALL {
            let mut situation = start(potion);
            situation.condition = 1;
            situation.skill = 1;
            situation.luck = 1;
            let after = situation.drink();
            assert_eq!(after.potion, None);
            let expected = match potion {
                Potion::Health => (20, 1, 1),
                Potion::Skill => (1, 6, 1),
                Potion::Luck => (1, 1, 8),
            };
            assert_eq!((after.condition, after.skill, after.luck), expected);
        }
    }

    #[test]
    fn the_best_option_is_picked() {
        let game = [
            (1, "@ normal option A @ goto 2 option B @ goto 3"),
            (2, "@ game_lost"),
            (3, "@ game_won"),
        ];
        assert_eq!(chance_of(&game, start(Potion::Health)), 1.0);
    }

    #[test]
    fn an_option_needs_its_requirement() {
        let game = [
            (
                1,
                "@ normal change gold -28 option A @ if gold 30 goto 2 option B @ if gold 31 goto 4",
            ),
            (2, "@ normal option A @ if gold 3 goto 4 option B @ goto 3"),
            (3, "@ game_lost"),
            (4, "@ game_won"),
        ];
        assert_eq!(chance_of(&game, start(Potion::Health)), 0.0);
    }

    #[test]
    fn each_luck_test_costs_one_luck() {
        let game = [
            (1, "@ test_your_luck luck A @ goto 2 no_luck B @ goto 3"),
            (2, "@ test_your_luck luck A @ goto 4 no_luck B @ goto 3"),
            (3, "@ game_lost"),
            (4, "@ game_won"),
        ];
        let expected = 21.0 / 36.0 * 15.0 / 36.0;
        assert_close(chance_of(&game, start(Potion::Health)), expected);
        // Drink the luck potion after the first test or before it:
        // luck becomes 8 for both the first and the second test, or 7 and then 8
        let expected = f64::max(26.0 / 36.0 * 21.0 / 36.0, 21.0 / 36.0 * 26.0 / 36.0);
        assert_close(chance_of(&game, start(Potion::Luck)), expected);
    }

    #[test]
    fn a_skill_test_uses_the_skill_with_equipment() {
        let game = [
            (1, "@ test_your_skill skill A @ goto 3 no_skill B @ goto 2"),
            (2, "@ game_lost"),
            (3, "@ game_won"),
        ];
        // Skill is 9, of which 30 out of 36 outcomes are equal or less
        assert_close(chance_of(&game, start(Potion::Health)), 30.0 / 36.0);
    }

    #[test]
    fn a_fight_without_luck_that_takes_one_hit() {
        let game = [(1, "@ fight monster rat 9 2 2 goto 2"), (2, "@ game_won")];
        let mut situation = start(Potion::Health);
        situation.luck = 0;
        situation.condition = 2;
        situation.provisions = 0;
        situation.potion = None;
        // Equal skills: the first hit decides
        assert_close(chance_of(&game, situation), 0.5);
        // The player can be hit once
        situation.condition = 4;
        assert_close(chance_of(&game, situation), 0.75);
        // With two monsters, the player must hit both
        let game = [
            (1, "@ fight monster rat 9 2 2 monster rat 9 2 2 goto 2"),
            (2, "@ game_won"),
        ];
        situation.condition = 2;
        assert_close(chance_of(&game, situation), 0.25);
    }

    #[test]
    fn luck_helps_in_a_fight() {
        let game = [(1, "@ fight monster rat 9 4 2 goto 2"), (2, "@ game_won")];
        let mut situation = start(Potion::Health);
        situation.condition = 1;
        situation.initial_condition = 1;
        situation.luck = 0;
        assert_close(chance_of(&game, situation), 0.25);
        // Always lucky once: the first hit does 4 points of damage
        situation.luck = 12;
        assert_close(chance_of(&game, situation), 0.5);
        // With 2 condition, using luck saves the player from being hit once
        situation.condition = 2;
        situation.initial_condition = 2;
        assert!(chance_of(&game, situation) > 0.5);
    }

    #[test]
    fn a_street_can_be_enforced() {
        let game = parse(&[
            (1, "@ normal goto 74"),
            (74, "@ normal option A @ goto 2 option B @ goto 3"),
            (2, "@ game_lost"),
            (3, "@ game_won"),
        ])
        .unwrap();
        let mut calculation = Calculation::new(&game, 74);
        let character = character(20, 6, 7, Potion::Skill);
        assert_eq!(calculation.chance_to_win(&character, None), 1.0);
        assert_eq!(calculation.chance_to_win(&character, Some(2)), 0.0);
        assert_eq!(calculation.chance_to_win(&character, Some(3)), 1.0);
        assert!(calculation.count_situations() > 0);
        calculation.forget_situations();
        assert_eq!(calculation.count_situations(), 0);
    }
}
