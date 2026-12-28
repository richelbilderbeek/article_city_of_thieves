//! Writes down the best choices, so that the computer game can play with these.
//!
//! The format of the files is that of the simulation by the computer game,
//! <https://richelbilderbeek.github.io/city_of_thieves/misc/simulation/#files>.
//! Only the situations that can happen when making the best choices are written.

use std::io::{self, Write};

use crate::calculation::{
    BestChoice, Calculation, Choice, GivenUp, LuckInFights, Question, name_potion,
};
use crate::character::Character;
use crate::game::{DEFEATED, Game, POTIONS};
use crate::situation::NONE;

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
/// Characters can get into the same situations, which are written only once.
pub struct StrategyWriter<'a, W: Write> {
    game: &'a Game,
    calculation: Calculation<'a>,
    output: W,
}

impl<'a, W: Write> StrategyWriter<'a, W> {
    pub fn new(
        game: &'a Game,
        junction: usize,
        luck_in_fights: LuckInFights,
        mut output: W,
    ) -> io::Result<Self> {
        writeln!(output, "{STRATEGY_HEADER}")?;
        Ok(StrategyWriter {
            game,
            calculation: Calculation::new(game, junction, luck_in_fights),
            output,
        })
    }

    /// Write the best choices of a character. Returns its chance to win with these choices.
    pub fn write(&mut self, character: &Character) -> io::Result<f64> {
        self.calculation.forget_situations();
        for best_choice in self.calculation.record(character) {
            self.write_choice(&best_choice)?;
        }
        Ok(self.calculation.chance_to_win(character, None))
    }

    fn write_choice(&mut self, best_choice: &BestChoice) -> io::Result<()> {
        let s = &best_choice.situation;
        write!(
            self.output,
            "{},{}",
            name_question(best_choice.question),
            s.chapter
        )?;
        for value in [
            s.monster_index,
            s.monster_condition,
            s.other_monster_condition,
            s.n_rounds_until_escape,
            s.n_rounds_left_in_time,
            s.n_dice_rounds_left,
        ] {
            if value == NONE {
                write!(self.output, ",")?;
            } else {
                write!(self.output, ",{value}")?;
            }
        }
        write!(
            self.output,
            ",{},{},{},{},{},{},{},{},{},{},",
            s.condition,
            s.initial_condition,
            s.skill,
            s.initial_skill,
            s.luck,
            s.initial_luck,
            s.gold,
            s.provisions,
            s.arrows,
            name_potion(s.items),
        )?;
        let names = || {
            (0..self.game.items.len())
                .filter(|index| s.items & !POTIONS & (1 << index) != 0)
                .map(|index| self.game.items[index].as_str())
        };
        let items: Vec<&str> = names().filter(|n| !n.starts_with(DEFEATED)).collect();
        let monsters: Vec<&str> = names().filter_map(|n| n.strip_prefix(DEFEATED)).collect();
        write!(self.output, "{},{},", items.join(" "), monsters.join(" "))?;
        match best_choice.choice {
            Choice::Yes => writeln!(self.output, "yes"),
            Choice::No => writeln!(self.output, "no"),
            Choice::Eat => writeln!(self.output, "eat"),
            Choice::Drink => writeln!(self.output, "drink"),
            Choice::GoOn => writeln!(self.output, "go_on"),
            Choice::LeaveShop => writeln!(self.output, "leave"),
            Choice::Trade(item) => writeln!(self.output, "{}", self.game.items[item]),
            Choice::Option(chapter, None) => writeln!(self.output, "{chapter}"),
            Choice::Option(chapter, Some(GivenUp::Provisions)) => {
                writeln!(self.output, "{chapter} provisions")
            }
            Choice::Option(chapter, Some(GivenUp::Item(item))) => {
                writeln!(self.output, "{chapter} {}", self.game.items[item])
            }
        }
    }
}

fn name_question(question: Question) -> &'static str {
    match question {
        Question::Chapter => "chapter",
        Question::UseLuckAfterHit => "use_luck_after_hit",
        Question::UseLuckAfterBeingHit => "use_luck_after_being_hit",
        Question::Escape => "escape",
        Question::UseLuckWhenEscaping => "use_luck_when_escaping",
        Question::Shop => "shop",
        Question::PawnShop => "pawn_shop",
        Question::DiceGame => "dice_game",
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::character::Potion;
    use crate::game::tests::parse;

    fn write_strategy(chapters: &[(usize, &str)], characters: &[Character]) -> Vec<String> {
        let game = parse(chapters).unwrap();
        let mut output = Vec::new();
        let mut writer = StrategyWriter::new(&game, 0, LuckInFights::Allowed, &mut output).unwrap();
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
