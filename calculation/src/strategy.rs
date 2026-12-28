//! Writes down the best choices, so that the computer game can play with these.
//!
//! The format of the files is that of the simulation by the computer game,
//! <https://richelbilderbeek.github.io/city_of_thieves/misc/simulation/#files>.
//! Only the situations that can happen when making the best choices are written.

use std::collections::HashSet;
use std::io::{self, Write};

use crate::calculation::{
    Calculation, DAMAGE, DAMAGE_WHEN_LUCKY, DAMAGE_WHEN_UNLUCKY, Situation, damage_when_lucky,
    damage_when_unlucky,
};
use crate::character::Character;
use crate::dice::{chance_to_hit, chance_to_throw_at_most};
use crate::game::{Chapter, Consequence, Game, GameOption, Requirement};

pub const CHARACTERS_HEADER: &str = "condition,skill,luck,potion,seed";

pub const STRATEGY_HEADER: &str = "question,chapter,monster_index,monster_condition,\
    other_monster_condition,n_rounds_until_escape,n_rounds_left_in_time,n_dice_rounds_left,\
    condition,initial_condition,skill,initial_skill,luck,initial_luck,\
    gold,provisions,n_arrows,potion,items,monsters_fought,choice";

/// Write the characters, with the seed of the random number generator of each.
pub fn write_characters(
    characters: &[(usize, Character)],
    output: &mut impl Write,
) -> io::Result<()> {
    writeln!(output, "{CHARACTERS_HEADER}")?;
    for (seed, c) in characters {
        writeln!(
            output,
            "{},{},{},{},{seed}",
            c.condition,
            c.skill,
            c.luck,
            c.potion.name()
        )?;
    }
    Ok(())
}

/// Writes the best choices of one or more characters to one file.
pub struct StrategyWriter<'a, W: Write> {
    calculation: Calculation<'a>,
    output: W,
    /// Characters can get into the same situations, which are written only once
    done: HashSet<Situation>,
    to_do: Vec<Situation>,
}

impl<'a, W: Write> StrategyWriter<'a, W> {
    pub fn new(game: &'a Game, junction: usize, mut output: W) -> io::Result<Self> {
        writeln!(output, "{STRATEGY_HEADER}")?;
        Ok(StrategyWriter {
            calculation: Calculation::new(game, junction),
            output,
            done: HashSet::new(),
            to_do: Vec::new(),
        })
    }

    pub fn write(&mut self, character: &Character) -> io::Result<()> {
        self.calculation.forget_situations();
        self.to_do.push(Situation::at_start(character));
        while let Some(situation) = self.to_do.pop() {
            if situation.condition > 0 && self.done.insert(situation) {
                if situation.fight.is_some() {
                    self.fight(situation)?;
                } else {
                    self.do_chapter(situation)?;
                }
            }
        }
        Ok(())
    }

    fn do_chapter(&mut self, situation: Situation) -> io::Result<()> {
        let game = self.calculation.game;
        let chapter = &game.chapters[&situation.chapter];
        if matches!(chapter, Chapter::Won | Chapter::Lost) {
            return Ok(());
        }
        let mut best = self.calculation.chance_when_going_on(situation, chapter);
        let mut rest = None;
        if situation.can_eat() {
            let chance = self.calculation.chance(situation.eat());
            if chance > best {
                best = chance;
                rest = Some(("eat", situation.eat()));
            }
        }
        if situation.can_use_potion() {
            let chance = self.calculation.chance(situation.drink());
            if chance > best {
                rest = Some(("drink", situation.drink()));
            }
        }
        if let Some((choice, next)) = rest {
            self.write_choice("chapter", &situation, choice)?;
            self.to_do.push(next);
            return Ok(());
        }
        if let Chapter::Options(options, consequence) = chapter {
            return self.pick_option(situation, options, consequence);
        }
        // The game only asks this if resting has a use
        if situation.can_eat() || situation.can_use_potion() {
            self.write_choice("chapter", &situation, "go_on")?;
        }
        match chapter {
            Chapter::Normal(consequence) => self.to_do.push(situation.apply(consequence)),
            Chapter::TestLuck(yes, no) => {
                let chance = chance_to_throw_at_most(situation.luck);
                let after_test = situation.use_luck();
                self.add_outcomes(chance, after_test.apply(yes), after_test.apply(no));
            }
            Chapter::TestSkill(yes, no) => {
                let chance = chance_to_throw_at_most(situation.total_skill());
                self.add_outcomes(chance, situation.apply(yes), situation.apply(no));
            }
            Chapter::Fight(monsters, _) => self.to_do.push(situation.start_fight(monsters)),
            Chapter::Won | Chapter::Lost | Chapter::Options(..) => unreachable!(),
        }
        Ok(())
    }

    fn pick_option(
        &mut self,
        situation: Situation,
        options: &[GameOption],
        consequence: &Consequence,
    ) -> io::Result<()> {
        let mut best: Option<(f64, &GameOption, Situation)> = None;
        for option in options {
            if !situation.satisfies(option.requirement) {
                continue;
            }
            let next = situation.apply(&option.consequence).apply(consequence);
            let chance = self.calculation.chance(next);
            if best.is_none_or(|(highest, _, _)| chance > highest) {
                best = Some((chance, option, next));
            }
        }
        let (_, option, next) = best.expect("an option can be picked");
        let choice = self.name_option(&situation, options, option);
        self.write_choice("chapter", &situation, &choice)?;
        self.to_do.push(next);
        Ok(())
    }

    /// An option is named after its next chapter. If other options go to the same chapter,
    /// what is given up is added.
    fn name_option(
        &self,
        situation: &Situation,
        options: &[GameOption],
        picked: &GameOption,
    ) -> String {
        let next_chapter = picked.consequence.next_chapter;
        let n_options = options
            .iter()
            .filter(|option| {
                option.consequence.next_chapter == next_chapter
                    && situation.satisfies(option.requirement)
            })
            .count();
        if n_options == 1 {
            return next_chapter.to_string();
        }
        if picked.consequence.provisions < 0 {
            return format!("{next_chapter} provisions");
        }
        let given_up = picked.consequence.items_to_remove;
        assert!(
            given_up != 0 && matches!(picked.requirement, Requirement::Has(_)),
            "options that go to the same chapter must differ in what is given up"
        );
        let item = &self.calculation.game.items[given_up.trailing_zeros() as usize];
        format!("{next_chapter} {item}")
    }

    /// One round of a fight
    fn fight(&mut self, situation: Situation) -> io::Result<()> {
        let game = self.calculation.game;
        let Chapter::Fight(monsters, consequence) = &game.chapters[&situation.chapter] else {
            panic!("must be in a fighting chapter: {situation:?}");
        };
        let (index, condition) = situation.fight.expect("must be in a fight");
        let monster = &monsters[index];
        let chance_to_hit = chance_to_hit(situation.total_skill(), monster.skill);
        let chance_to_be_lucky = chance_to_throw_at_most(situation.luck);
        let after_test = situation.use_luck();

        if chance_to_hit > 0.0 {
            let after_hit = situation.hit(DAMAGE, monsters, consequence);
            // The game only asks to use luck if the monster survives a normal hit
            let is_asked = condition > DAMAGE;
            let use_luck = is_asked && {
                let with_luck = self.calculation.chance_when_hitting_with_luck(
                    situation,
                    monsters,
                    consequence,
                );
                with_luck > self.calculation.chance(after_hit)
            };
            if is_asked {
                self.write_choice("use_luck_after_hit", &situation, yes_or_no(use_luck))?;
            }
            if use_luck {
                self.add_outcomes(
                    chance_to_be_lucky,
                    after_test.hit(DAMAGE_WHEN_LUCKY, monsters, consequence),
                    after_test.hit(DAMAGE_WHEN_UNLUCKY, monsters, consequence),
                );
            } else {
                self.to_do.push(after_hit);
            }
        }
        if chance_to_hit < 1.0 {
            let after_hit = situation.be_hit(monster.damage);
            // The game only asks to use luck if this can save the player
            let is_asked = situation.condition > damage_when_lucky(monster.damage);
            let use_luck = is_asked && {
                let with_luck = self
                    .calculation
                    .chance_when_being_hit_with_luck(situation, monster.damage);
                with_luck > self.calculation.chance(after_hit)
            };
            if is_asked {
                self.write_choice("use_luck_after_being_hit", &situation, yes_or_no(use_luck))?;
            }
            if use_luck {
                self.add_outcomes(
                    chance_to_be_lucky,
                    after_test.be_hit(damage_when_lucky(monster.damage)),
                    after_test.be_hit(damage_when_unlucky(monster.damage)),
                );
            } else {
                self.to_do.push(after_hit);
            }
        }
        Ok(())
    }

    /// Add both situations that can come next, except those that cannot happen.
    fn add_outcomes(&mut self, chance: f64, first: Situation, second: Situation) {
        if chance > 0.0 {
            self.to_do.push(first);
        }
        if chance < 1.0 {
            self.to_do.push(second);
        }
    }

    fn write_choice(&mut self, question: &str, s: &Situation, choice: &str) -> io::Result<()> {
        write!(self.output, "{question},{},", s.chapter)?;
        match s.fight {
            Some((index, condition)) => write!(self.output, "{index},{condition},,,,,")?,
            None => write!(self.output, ",,,,,,")?,
        }
        write!(
            self.output,
            "{},{},{},{},{},{},{},{},0,{},",
            s.condition,
            s.initial_condition,
            s.skill,
            s.initial_skill,
            s.luck,
            s.initial_luck,
            s.gold,
            s.provisions,
            s.potion.map_or("none", |potion| potion.name()),
        )?;
        let mut separator = "";
        for (index, item) in self.calculation.game.items.iter().enumerate() {
            if s.items & (1 << index) != 0 {
                write!(self.output, "{separator}{item}")?;
                separator = " ";
            }
        }
        writeln!(self.output, ",,{choice}")
    }
}

fn yes_or_no(is_yes: bool) -> &'static str {
    if is_yes { "yes" } else { "no" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Potion;
    use crate::game::tests::parse;

    fn write_strategy(chapters: &[(usize, &str)], characters: &[Character]) -> Vec<String> {
        let game = parse(chapters).unwrap();
        let mut output = Vec::new();
        let mut writer = StrategyWriter::new(&game, 0, &mut output).unwrap();
        for character in characters {
            writer.write(character).unwrap();
        }
        let text = String::from_utf8(output).unwrap();
        text.lines().map(str::to_string).collect()
    }

    fn character(potion: Potion) -> Character {
        Character {
            condition: 14,
            skill: 4,
            luck: 7,
            potion,
        }
    }

    #[test]
    fn the_characters_are_written_with_their_seed() {
        let mut output = Vec::new();
        write_characters(&[(3, character(Potion::Luck))], &mut output).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "condition,skill,luck,potion,seed\n14,4,7,luck,3\n"
        );
    }

    #[test]
    fn the_best_option_is_written() {
        let game = [
            (1, "@ normal option A @ goto 2 option B @ goto 3"),
            (2, "@ game_lost"),
            (3, "@ game_won"),
        ];
        let lines = write_strategy(&game, &[character(Potion::Health)]);
        assert_eq!(
            lines[1..],
            ["chapter,1,,,,,,,14,14,4,4,7,7,30,10,0,health,shield carralifs_sword,,3"]
        );
        let n_columns = |line: &str| line.split(',').count();
        assert_eq!(n_columns(&lines[0]), n_columns(&lines[1]));
    }

    #[test]
    fn going_on_is_only_written_if_the_game_asks_for_it() {
        let game = [(1, "@ normal goto 2"), (2, "@ game_won")];
        // There is nothing to restore
        assert_eq!(write_strategy(&game, &[character(Potion::Health)]).len(), 1);
        // A luck potion can always be used
        let lines = write_strategy(&game, &[character(Potion::Luck)]);
        assert!(lines[1].ends_with(",go_on"), "{}", lines[1]);
    }

    #[test]
    fn drinking_the_potion_is_written_if_it_helps() {
        let game = [
            (1, "@ test_your_luck luck A @ goto 3 no_luck B @ goto 2"),
            (2, "@ game_lost"),
            (3, "@ game_won"),
        ];
        let lines = write_strategy(&game, &[character(Potion::Luck)]);
        assert_eq!(lines.len(), 2);
        assert!(lines[1].ends_with(",drink"), "{}", lines[1]);
    }

    #[test]
    fn what_is_given_up_is_written_if_options_go_to_the_same_chapter() {
        let game = [
            (
                1,
                "@ normal \
                 option A @ if has shield change remove shield goto 2 \
                 option B @ if has carralifs_sword change remove carralifs_sword goto 2",
            ),
            (
                2,
                "@ normal option A @ if has shield goto 4 option B @ goto 3",
            ),
            (3, "@ game_lost"),
            (4, "@ game_won"),
        ];
        let lines = write_strategy(&game, &[character(Potion::Health)]);
        assert!(lines[1].ends_with(",2 carralifs_sword"), "{}", lines[1]);
    }

    #[test]
    fn each_situation_is_written_once() {
        let game = [(1, "@ fight monster rat 9 6 2 goto 2"), (2, "@ game_won")];
        let lines = write_strategy(&game, &Potion::ALL.map(character));
        let situations: HashSet<&str> = lines
            .iter()
            .map(|line| line.rsplit_once(',').unwrap().0)
            .collect();
        assert_eq!(situations.len(), lines.len());
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("use_luck_after_hit,1,0,6,"))
        );
        // The game does not ask this when the monster dies anyway
        assert!(
            !lines
                .iter()
                .any(|line| line.starts_with("use_luck_after_hit,1,0,2,"))
        );
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("use_luck_after_being_hit,1,0,2,"))
        );
    }
}
