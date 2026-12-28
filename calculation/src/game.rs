//! Reads a game from chapter files.
//!
//! The chapter files have the same format as those of the computer game.
//! Only a part of that format is supported yet.
//! Reading a chapter that uses something else gives an error,
//! so that nothing is ignored silently.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

/// The items a player starts with, with the skill these add.
pub const INITIAL_EQUIPMENT: [(&str, i32); 2] = [("shield", 1), ("carralifs_sword", 2)];

/// Items that change a fight or a statistic in a way that is not supported yet.
const UNSUPPORTED_ITEMS: [&str; 20] = [
    "all_gold",
    "all_needed_to_slay_zanbar_bone",
    "all_provisions",
    "all_silver_items",
    "any_scorpion_brooch",
    "chainmail_coat",
    "copper_scorpion_brooch",
    "cursed_white_silk_glove",
    "dexterity_potion",
    "luck_potion",
    "magic_elven_boots",
    "magic_helmet",
    "magnificent_shield",
    "ordinary_sword",
    "random_item_or_one_gold",
    "shield_with_tower_crest",
    "shield_with_unicorn_crest",
    "silver_scorpion_brooch",
    "stamina_potion",
    "two_random_items",
];

/// What happens to the player, before going to the next chapter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Consequence {
    pub condition: i32,
    pub skill: i32,
    pub luck: i32,
    pub gold: i32,
    pub provisions: i32,
    /// Each bit is an item
    pub items_to_add: u64,
    /// Each bit is an item
    pub items_to_remove: u64,
    pub next_chapter: usize,
}

/// What is needed to pick an option.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Requirement {
    None,
    Has(u64),
    HasNot(u64),
    Gold(i32),
    Provisions(i32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameOption {
    pub requirement: Requirement,
    pub consequence: Consequence,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Monster {
    pub skill: i32,
    pub condition: i32,
    pub damage: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Chapter {
    Won,
    Lost,
    Normal(Consequence),
    /// The options, and the consequence that applies to each of these
    Options(Vec<GameOption>, Consequence),
    /// The consequences when lucky and unlucky
    TestLuck(Consequence, Consequence),
    /// The consequences with success and without
    TestSkill(Consequence, Consequence),
    /// The monsters are fought one by one
    Fight(Vec<Monster>, Consequence),
}

impl Chapter {
    pub fn next_chapters(&self) -> Vec<usize> {
        match self {
            Chapter::Won | Chapter::Lost => vec![],
            Chapter::Normal(next) | Chapter::Fight(_, next) => vec![next.next_chapter],
            Chapter::Options(options, _) => options
                .iter()
                .map(|option| option.consequence.next_chapter)
                .collect(),
            Chapter::TestLuck(yes, no) | Chapter::TestSkill(yes, no) => {
                vec![yes.next_chapter, no.next_chapter]
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub chapters: BTreeMap<usize, Chapter>,
    /// The name of each item, where the index is the bit of that item
    pub items: Vec<String>,
}

impl Game {
    /// Read all chapter files in a folder, such as `1.txt`.
    pub fn read(folder: &Path) -> Result<Game, String> {
        let mut texts = BTreeMap::new();
        let files = fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for file in files {
            let path = file.map_err(|e| e.to_string())?.path();
            let is_text_file = path.extension().is_some_and(|extension| extension == "txt");
            let number = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .and_then(|stem| stem.parse::<usize>().ok());
            if let (true, Some(number)) = (is_text_file, number) {
                let text =
                    fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                texts.insert(number, text);
            }
        }
        Game::parse(&texts)
    }

    pub fn parse(texts: &BTreeMap<usize, String>) -> Result<Game, String> {
        let mut game = Game {
            chapters: BTreeMap::new(),
            items: INITIAL_EQUIPMENT
                .iter()
                .map(|(name, _)| name.to_string())
                .collect(),
        };
        for (&number, text) in texts {
            let chapter = game
                .parse_chapter(text)
                .map_err(|e| format!("chapter {number}: {e}"))?;
            game.chapters.insert(number, chapter);
        }
        game.check()?;
        Ok(game)
    }

    /// The chapters from which a chapter can be reached, including itself.
    pub fn chapters_that_can_reach(&self, target: usize) -> HashSet<usize> {
        let mut found = HashSet::from([target]);
        loop {
            let n_before = found.len();
            for (&number, chapter) in &self.chapters {
                if chapter.next_chapters().iter().any(|n| found.contains(n)) {
                    found.insert(number);
                }
            }
            if found.len() == n_before {
                return found;
            }
        }
    }

    fn check(&self) -> Result<(), String> {
        if !self.chapters.contains_key(&1) {
            return Err("there is no chapter 1".to_string());
        }
        for (number, chapter) in &self.chapters {
            for next in chapter.next_chapters() {
                if !self.chapters.contains_key(&next) {
                    return Err(format!("chapter {number}: chapter {next} does not exist"));
                }
                if self.chapters_that_can_reach(*number).contains(&next) {
                    return Err(format!(
                        "chapter {number}: is in a loop, which is not supported yet"
                    ));
                }
            }
        }
        Ok(())
    }

    fn parse_chapter(&mut self, text: &str) -> Result<Chapter, String> {
        let mut words = Words::new(text);
        words.skip_text()?;
        let kind = words.next()?;
        match kind.as_str() {
            "game_won" => return Ok(Chapter::Won),
            "game_lost" => return Ok(Chapter::Lost),
            "normal" | "fight" | "test_your_luck" | "test_your_skill" => {}
            _ => return Err(format!("chapter type '{kind}' is not supported yet")),
        }
        let mut consequence = Consequence::default();
        let mut options = Vec::new();
        let mut monsters = Vec::new();
        let mut success = None;
        let mut failure = None;
        while let Some(word) = words.next_if_any() {
            match word.as_str() {
                "bye" => words.skip_text()?,
                "change" => self.parse_change(&mut words, &mut consequence)?,
                "goto" => consequence.next_chapter = words.next_number()?,
                "option" => options.push(self.parse_option(&mut words)?),
                "monster" => monsters.push(parse_monster(&mut words)?),
                "luck" | "skill" => success = Some(self.parse_outcome(&mut words)?),
                "no_luck" | "no_skill" => failure = Some(self.parse_outcome(&mut words)?),
                _ => return Err(format!("'{word}' is not supported yet")),
            }
        }
        let has_next = consequence.next_chapter != 0;
        match (kind.as_str(), success, failure) {
            ("normal", None, None) if options.is_empty() && monsters.is_empty() && has_next => {
                Ok(Chapter::Normal(consequence))
            }
            ("normal", None, None) if monsters.is_empty() && !options.is_empty() && !has_next => {
                Ok(Chapter::Options(options, consequence))
            }
            ("fight", None, None) if options.is_empty() && !monsters.is_empty() && has_next => {
                Ok(Chapter::Fight(monsters, consequence))
            }
            ("test_your_luck", Some(yes), Some(no)) if consequence == Consequence::default() => {
                Ok(Chapter::TestLuck(yes, no))
            }
            ("test_your_skill", Some(yes), Some(no)) if consequence == Consequence::default() => {
                Ok(Chapter::TestSkill(yes, no))
            }
            _ => Err(format!(
                "this combination is not supported in a '{kind}' chapter"
            )),
        }
    }

    /// Parse what comes after `luck`: text, any changes and the next chapter.
    fn parse_outcome(&mut self, words: &mut Words) -> Result<Consequence, String> {
        words.skip_text()?;
        self.parse_changes_and_goto(words, None)
    }

    fn parse_option(&mut self, words: &mut Words) -> Result<GameOption, String> {
        words.skip_text()?;
        let word = words.next()?;
        let requirement = match word.as_str() {
            "if" => {
                let what = words.next()?;
                match what.as_str() {
                    "has" => Requirement::Has(self.item(&words.next()?)?),
                    "has_not" | "hasnot" => Requirement::HasNot(self.item(&words.next()?)?),
                    "gold" => Requirement::Gold(words.next_integer()?),
                    "provisions" | "provision" => Requirement::Provisions(words.next_integer()?),
                    _ => return Err(format!("'if {what}' is not supported yet")),
                }
            }
            "ifnot" => Requirement::HasNot(self.item(&words.next()?)?),
            _ => {
                let consequence = self.parse_changes_and_goto(words, Some(word))?;
                return Ok(GameOption {
                    requirement: Requirement::None,
                    consequence,
                });
            }
        };
        let consequence = self.parse_changes_and_goto(words, None)?;
        Ok(GameOption {
            requirement,
            consequence,
        })
    }

    fn parse_changes_and_goto(
        &mut self,
        words: &mut Words,
        first_word: Option<String>,
    ) -> Result<Consequence, String> {
        let mut consequence = Consequence::default();
        let mut word = match first_word {
            Some(word) => word,
            None => words.next()?,
        };
        while word == "change" {
            self.parse_change(words, &mut consequence)?;
            word = words.next()?;
        }
        if word != "goto" {
            return Err(format!("expected 'goto', got '{word}'"));
        }
        consequence.next_chapter = words.next_number()?;
        Ok(consequence)
    }

    fn parse_change(
        &mut self,
        words: &mut Words,
        consequence: &mut Consequence,
    ) -> Result<(), String> {
        let what = words.next()?;
        match what.as_str() {
            "add" => consequence.items_to_add |= self.item(&words.next()?)?,
            "remove" => consequence.items_to_remove |= self.item(&words.next()?)?,
            "condition" | "stamina" => consequence.condition += words.next_integer()?,
            "skill" | "dexterity" => consequence.skill += words.next_integer()?,
            "luck" => consequence.luck += words.next_integer()?,
            "gold" => consequence.gold += words.next_integer()?,
            "provisions" | "provision" => consequence.provisions += words.next_integer()?,
            _ => return Err(format!("'change {what}' is not supported yet")),
        }
        Ok(())
    }

    /// The bit of an item.
    fn item(&mut self, name: &str) -> Result<u64, String> {
        if UNSUPPORTED_ITEMS.contains(&name) {
            return Err(format!("item '{name}' is not supported yet"));
        }
        let index = match self.items.iter().position(|item| item == name) {
            Some(index) => index,
            None => {
                self.items.push(name.to_string());
                self.items.len() - 1
            }
        };
        if index >= 64 {
            return Err("more than 64 items are not supported yet".to_string());
        }
        Ok(1 << index)
    }
}

fn parse_monster(words: &mut Words) -> Result<Monster, String> {
    words.next()?; // The name
    let monster = Monster {
        skill: words.next_integer()?,
        condition: words.next_integer()?,
        damage: words.next_integer()?,
    };
    if monster.condition < 1 || monster.damage < 1 {
        return Err("a monster needs a condition and damage of at least 1".to_string());
    }
    Ok(monster)
}

/// Goes through a chapter text word by word.
struct Words<'a> {
    text: &'a str,
}

impl<'a> Words<'a> {
    fn new(text: &'a str) -> Words<'a> {
        Words { text }
    }

    /// Skip the text that is shown to the player, which ends with an `@`.
    fn skip_text(&mut self) -> Result<(), String> {
        let index = self
            .text
            .find('@')
            .ok_or("expected a text that ends with '@'")?;
        self.text = &self.text[index + 1..];
        Ok(())
    }

    fn next_if_any(&mut self) -> Option<String> {
        let text = self.text.trim_start();
        let end = text.find(char::is_whitespace).unwrap_or(text.len());
        let (word, rest) = text.split_at(end);
        self.text = rest;
        (!word.is_empty()).then(|| word.to_lowercase())
    }

    fn next(&mut self) -> Result<String, String> {
        self.next_if_any()
            .ok_or("unexpected end of the chapter".to_string())
    }

    fn next_integer(&mut self) -> Result<i32, String> {
        let word = self.next()?;
        word.parse()
            .map_err(|_| format!("'{word}' is not a supported number"))
    }

    fn next_number(&mut self) -> Result<usize, String> {
        let word = self.next()?;
        word.parse()
            .map_err(|_| format!("'{word}' is not a chapter number"))
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn parse(chapters: &[(usize, &str)]) -> Result<Game, String> {
        Game::parse(
            &chapters
                .iter()
                .map(|&(number, text)| (number, text.to_string()))
                .collect(),
        )
    }

    #[test]
    fn reads_a_normal_chapter() {
        let game = parse(&[
            (1, "Hi @ normal change gold -2 change add garlic goto 2"),
            (2, "Bye @ game_won"),
        ])
        .unwrap();
        assert_eq!(game.items[2], "garlic");
        let expected = Consequence {
            gold: -2,
            items_to_add: 1 << 2,
            next_chapter: 2,
            ..Consequence::default()
        };
        assert_eq!(game.chapters[&1], Chapter::Normal(expected));
        assert_eq!(game.chapters[&2], Chapter::Won);
    }

    #[test]
    fn reads_options_with_requirements() {
        let game = parse(&[
            (
                1,
                "Hi @ normal\noption A @ if has shield change remove shield goto 2\n\
                 option B @ ifnot garlic goto 3\noption C@ goto 3\noption D @ if gold 3 goto 3",
            ),
            (2, "@ game_won"),
            (3, "@ game_lost"),
        ])
        .unwrap();
        let Chapter::Options(options, _) = &game.chapters[&1] else {
            panic!("must have options");
        };
        let requirements: Vec<Requirement> = options.iter().map(|o| o.requirement).collect();
        assert_eq!(
            requirements,
            [
                Requirement::Has(1),
                Requirement::HasNot(1 << 2),
                Requirement::None,
                Requirement::Gold(3)
            ]
        );
        assert_eq!(options[0].consequence.items_to_remove, 1);
    }

    #[test]
    fn reads_a_luck_test_a_skill_test_and_a_fight() {
        let game = parse(&[
            (
                1,
                "@ test_your_luck no_luck Ouch @ change condition -2 goto 2 luck Yes @ goto 3",
            ),
            (2, "@ test_your_skill skill A @ goto 3 no_skill B @ goto 4"),
            (3, "@ fight monster rat 5 4 2 monster rat 5 4 2 goto 5"),
            (4, "@ game_lost"),
            (5, "@ game_won"),
        ])
        .unwrap();
        let Chapter::TestLuck(yes, no) = &game.chapters[&1] else {
            panic!("must be a luck test");
        };
        assert_eq!(
            (yes.next_chapter, no.next_chapter, no.condition),
            (3, 2, -2)
        );
        assert!(matches!(&game.chapters[&2], Chapter::TestSkill(..)));
        assert!(matches!(&game.chapters[&3], Chapter::Fight(m, _) if m.len() == 2));
        assert_eq!(game.chapters_that_can_reach(4), HashSet::from([1, 2, 4]));
    }

    #[test]
    fn what_is_not_supported_gives_an_error() {
        let won = (2, "@ game_won");
        for (text, message) in [
            ("@ shop goto 2", "chapter type 'shop'"),
            ("@ normal change arrows 1 goto 2", "'change arrows'"),
            ("@ normal change add magic_helmet goto 2", "'magic_helmet'"),
            ("@ normal escape 1 2 goto 2", "'escape'"),
            ("@ fight monster dragon 9 9 2+fire goto 2", "'2+fire'"),
            ("@ normal option A @ if fought rat goto 2", "'if fought'"),
            ("@ normal goto 1", "loop"),
            ("@ normal goto 3", "does not exist"),
            ("@ normal", "combination"),
            ("no at sign", "'@'"),
        ] {
            let error = parse(&[(1, text), won]).unwrap_err();
            assert!(error.contains(message), "{text}: {error}");
        }
    }
}
