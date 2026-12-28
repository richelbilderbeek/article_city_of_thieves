//! Reads the chapter files, in the same format as those of the computer game.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;

/// A set of items, in which each bit is an item.
/// Events in the story and defeated monsters are remembered as items too,
/// but these cannot be lost.
pub type Items = u128;

/// The items that influence a test or a fight, or that have more than one meaning.
/// The index in this list is the bit of that item.
const KNOWN_ITEMS: [&str; 16] = [
    "shield",
    "carralifs_sword",
    "ordinary_sword",
    "magnificent_shield",
    "shield_with_unicorn_crest",
    "shield_with_tower_crest",
    "chainmail_coat",
    "cursed_white_silk_glove",
    "magic_elven_boots",
    "magic_helmet",
    "copper_scorpion_brooch",
    "golden_scorpion_brooch",
    "silver_scorpion_brooch",
    "stamina_potion",
    "dexterity_potion",
    "luck_potion",
];

pub const SHIELD: Items = 1 << 0;
pub const CARRALIFS_SWORD: Items = 1 << 1;
pub const ORDINARY_SWORD: Items = 1 << 2;
pub const MAGNIFICENT_SHIELD: Items = 1 << 3;
pub const UNICORN_SHIELD: Items = 1 << 4;
pub const CURSED_SHIELD: Items = 1 << 5;
pub const CHAINMAIL_COAT: Items = 1 << 6;
pub const CURSED_GLOVE: Items = 1 << 7;
pub const ELVEN_BOOTS: Items = 1 << 8;
pub const HELMET: Items = 1 << 9;
pub const COPPER_BROOCH: Items = 1 << 10;
pub const GOLDEN_BROOCH: Items = 1 << 11;
pub const SILVER_BROOCH: Items = 1 << 12;
pub const HEALTH_POTION: Items = 1 << 13;
pub const SKILL_POTION: Items = 1 << 14;
pub const LUCK_POTION: Items = 1 << 15;

pub const POTIONS: Items = HEALTH_POTION | SKILL_POTION | LUCK_POTION;
const ANY_BROOCH: Items = COPPER_BROOCH | GOLDEN_BROOCH | SILVER_BROOCH;
const ITEMS_THAT_CHANGE_LUCK: Items = COPPER_BROOCH | GOLDEN_BROOCH;
const ITEMS_THAT_CHANGE_SKILL: Items = (1 << 9) - 1;

/// The items that are needed to win, in the condition 'all_needed_to_slay_zanbar_bone'
const ITEMS_TO_SLAY_ZANBAR_BONE: [&str; 5] = [
    "tattoo",
    "lotus_flower",
    "black_pearls",
    "hags_hair",
    "silver_arrow",
];

const SILVER_ITEMS: [&str; 8] = [
    "ivory_skull_on_a_silver_chain",
    "silver_arrow",
    "silver_chalice",
    "silver_flute",
    "silver_insect_bracelet",
    "silver_scorpion_brooch",
    "silver_spoon",
    "two_silver_goblets",
];

/// Events in the story, which are not objects that can be lost
const EVENTS: [&str; 11] = [
    "followed_sewer_north",
    "followed_sewer_south",
    "has_inspected_suit_of_armor",
    "lifted_goblet_a",
    "lifted_goblet_b",
    "lifted_goblet_c",
    "opened_pirate_captain_door",
    "opened_pirate_crew_door",
    "picked_up_golden_scorpion",
    "picked_up_silver_scorpion",
    "seen_mummy",
];

/// Before the name of a monster, to remember that it is defeated
pub const DEFEATED: &str = "defeated:";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Arrows {
    #[default]
    None,
    /// The player is hit by as many arrows as a die shows
    Random,
    RemoveAll,
}

/// Something that is lost, besides the items that are named in the story.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Loss {
    AllGold,
    AllProvisions,
    RandomItemOrOneGold,
    TwoRandomItems,
}

/// What happens to the player, before going to the next chapter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Consequence {
    pub arrows: Arrows,
    pub condition: i8,
    /// Increase the condition by what a die shows
    pub is_condition_random: bool,
    pub skill: i8,
    pub luck: i8,
    pub gold: i16,
    pub provisions: i8,
    pub items_to_add: Items,
    pub items_to_remove: Items,
    pub losses: Vec<Loss>,
    pub next_chapter: usize,
}

impl Consequence {
    pub fn is_random(&self) -> bool {
        self.arrows == Arrows::Random || self.is_condition_random || self.has_random_loss()
    }

    fn has_random_loss(&self) -> bool {
        self.losses
            .iter()
            .any(|loss| matches!(loss, Loss::RandomItemOrOneGold | Loss::TwoRandomItems))
    }
}

/// What is needed to pick an option.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Requirement {
    None,
    HasAll(Items),
    NotAll(Items),
    HasAny(Items),
    HasNone(Items),
    Gold(i16),
    Provisions(i8),
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameOption {
    pub requirement: Requirement,
    pub consequence: Consequence,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Monster {
    pub skill: i8,
    pub condition: i8,
    pub damage: i8,
    pub has_fire_breath: bool,
    /// The bit to remember that this monster is defeated, if an option depends on this
    pub defeated: Items,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fight {
    pub monsters: Vec<Monster>,
    /// Only one of the monsters is fought, a die shows which one
    pub is_random_monster: bool,
    /// The two monsters attack at the same time, where only the first can be hit
    pub is_at_same_time: bool,
    /// The number of rounds after which the player can escape, and to which chapter
    pub escape: Option<(i8, usize)>,
    /// The number of rounds to win in time, and the chapter when this takes longer
    pub max_rounds: Option<(i8, usize)>,
    /// What the story adds to the attack strength of the player
    pub attack_strength: i8,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Won,
    Lost,
    Normal,
    Options(Vec<GameOption>),
    /// The consequences when lucky and unlucky
    TestLuck(Consequence, Consequence),
    /// The consequences with success and without
    TestSkill(Consequence, Consequence),
    Fight(Fight),
    /// The index of each item for sale, with its price
    Shop(Vec<(usize, i16)>),
    /// The index of each item that can be sold, with its price
    PawnShop(Vec<(usize, i16)>),
    BallGame,
    DiceGame,
    PillGame,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    pub kind: Kind,
    /// What happens at the end of the chapter
    pub consequence: Consequence,
}

impl Chapter {
    pub fn next_chapters(&self) -> Vec<usize> {
        let mut next: Vec<usize> = self
            .consequences()
            .iter()
            .map(|consequence| consequence.next_chapter)
            .filter(|&chapter| chapter != 0)
            .collect();
        if let Kind::Fight(fight) = &self.kind {
            next.extend(fight.escape.map(|(_, chapter)| chapter));
            next.extend(fight.max_rounds.map(|(_, chapter)| chapter));
        }
        next
    }

    fn consequences(&self) -> Vec<&Consequence> {
        let mut all = vec![&self.consequence];
        match &self.kind {
            Kind::Options(options) => all.extend(options.iter().map(|o| &o.consequence)),
            Kind::TestLuck(yes, no) | Kind::TestSkill(yes, no) => all.extend([yes, no]),
            _ => {}
        }
        all
    }
}

/// What still matters in a chapter and in all chapters that can be reached from it.
/// What does not matter is removed, to reduce the number of situations.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Relevance {
    pub items: Items,
    pub gold: bool,
    pub arrows: bool,
    /// Can the story still ask to test your luck, outside of fights?
    pub has_luck_test: bool,
    /// All the luck that can still be gained, without that of a potion of luck,
    /// as that potion restores the luck to its initial value
    pub luck_gain: i8,
}

impl Relevance {
    /// With this luck or less, the player can never be lucky again without a potion of luck,
    /// not even with a golden brooch, which adds two points. Hence, all lower values are equal.
    pub fn lowest_luck(&self) -> i8 {
        -1 - self.luck_gain
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub chapters: BTreeMap<usize, Chapter>,
    /// The name of each item, where the index is the bit of that item
    pub items: Vec<String>,
    pub relevances: HashMap<usize, Relevance>,
    /// For each chapter in a loop: the first chapter of that loop
    pub loops: HashMap<usize, usize>,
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
            items: KNOWN_ITEMS.map(str::to_string).to_vec(),
            relevances: HashMap::new(),
            loops: HashMap::new(),
        };
        // Know which defeated monsters matter before reading the fights
        for text in texts.values() {
            let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
            for pair in words.windows(2) {
                if pair[0].ends_with("fought") {
                    game.item(&format!("{DEFEATED}{}", pair[1]))?;
                }
            }
        }
        for (&number, text) in texts {
            let chapter = game
                .parse_chapter(text)
                .map_err(|e| format!("chapter {number}: {e}"))?;
            game.chapters.insert(number, chapter);
        }
        game.check()?;
        game.find_loops();
        game.find_relevances();
        game.check_luck_gains()?;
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

    /// Is this an object, instead of an event in the story?
    pub fn is_object(&self, index: usize) -> bool {
        let name = self.items[index].as_str();
        !EVENTS.contains(&name) && !name.starts_with(DEFEATED)
    }

    /// The chapters that can be reached from a chapter, including itself.
    fn reachable_from(&self, start: usize) -> HashSet<usize> {
        let mut found = HashSet::new();
        let mut to_do = vec![start];
        while let Some(chapter) = to_do.pop() {
            if found.insert(chapter) {
                to_do.extend(self.chapters[&chapter].next_chapters());
            }
        }
        found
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
            }
        }
        Ok(())
    }

    /// Two chapters are in the same loop, if each can be reached from the other.
    fn find_loops(&mut self) {
        let reachable: BTreeMap<usize, HashSet<usize>> = self
            .chapters
            .keys()
            .map(|&chapter| (chapter, self.reachable_from(chapter)))
            .collect();
        for (&a, from_a) in &reachable {
            let is_own_next = self.chapters[&a].next_chapters().contains(&a);
            let first = reachable
                .iter()
                .filter(|(b, from_b)| from_a.contains(b) && from_b.contains(&a))
                .map(|(&b, _)| b)
                .collect::<Vec<usize>>();
            if first.len() > 1 || is_own_next {
                self.loops.insert(a, first[0]);
            }
        }
    }

    fn find_relevances(&mut self) {
        let own: HashMap<usize, Relevance> = self
            .chapters
            .iter()
            .map(|(&number, chapter)| (number, self.own_relevance(chapter)))
            .collect();
        for &number in self.chapters.keys() {
            let mut all = Relevance::default();
            for chapter in self.reachable_from(number) {
                all.items |= own[&chapter].items;
                all.gold |= own[&chapter].gold;
                all.arrows |= own[&chapter].arrows;
                all.has_luck_test |= own[&chapter].has_luck_test;
                all.luck_gain += own[&chapter].luck_gain;
            }
            self.relevances.insert(number, all);
        }
    }

    /// The lowest luck that matters can only be determined when each gain happens once at most.
    /// In a loop, this is the case when an item is found at the same time,
    /// that is not lost in that loop: the computer game never adds an item twice.
    fn check_luck_gains(&self) -> Result<(), String> {
        for (number, chapter) in &self.chapters {
            let Some(first) = self.loops.get(number) else {
                continue;
            };
            let in_loop: Vec<&Consequence> = self
                .chapters
                .iter()
                .filter(|(other, _)| self.loops.get(other) == Some(first))
                .flat_map(|(_, chapter)| chapter.consequences())
                .collect();
            let can_lose_any = in_loop.iter().any(|c| c.has_random_loss());
            let lost = in_loop.iter().fold(0, |all, c| all | c.items_to_remove);
            let is_repeatable = |consequence: &&Consequence| {
                let is_found_once = consequence.items_to_add & !lost != 0 && !can_lose_any;
                consequence.luck > 0 && !is_found_once
            };
            if chapter.consequences().iter().any(is_repeatable) {
                return Err(format!("chapter {number}: luck can be gained repeatedly"));
            }
        }
        Ok(())
    }

    /// What matters in a chapter itself.
    fn own_relevance(&self, chapter: &Chapter) -> Relevance {
        let mut relevance = Relevance::default();
        if matches!(chapter.kind, Kind::Won | Kind::Lost) {
            return relevance;
        }
        relevance.items = POTIONS;
        match &chapter.kind {
            Kind::Options(options) => {
                for option in options {
                    match option.requirement {
                        Requirement::HasAll(items)
                        | Requirement::NotAll(items)
                        | Requirement::HasAny(items)
                        | Requirement::HasNone(items) => relevance.items |= items,
                        Requirement::Gold(_) => relevance.gold = true,
                        Requirement::Provisions(_) | Requirement::None => {}
                    }
                }
            }
            Kind::TestLuck(..) => {
                relevance.items |= ITEMS_THAT_CHANGE_LUCK;
                relevance.has_luck_test = true;
            }
            Kind::TestSkill(..) => relevance.items |= ITEMS_THAT_CHANGE_SKILL,
            Kind::Fight(_) => {
                relevance.items |=
                    ITEMS_THAT_CHANGE_LUCK | ITEMS_THAT_CHANGE_SKILL | HELMET | SILVER_BROOCH;
            }
            Kind::Shop(items) => {
                relevance.gold = true;
                for (item, _) in items {
                    relevance.items |= 1 << item;
                }
            }
            Kind::PawnShop(items) => {
                for (item, _) in items {
                    relevance.items |= 1 << item;
                }
            }
            Kind::DiceGame => relevance.gold = true,
            Kind::BallGame | Kind::PillGame | Kind::Normal | Kind::Won | Kind::Lost => {}
        }
        for consequence in chapter.consequences() {
            relevance.arrows |= consequence.arrows == Arrows::RemoveAll;
            relevance.luck_gain += consequence.luck.max(0);
            if consequence.has_random_loss() {
                // Each object can be lost instead of another one
                for index in 0..self.items.len() {
                    if self.is_object(index) {
                        relevance.items |= 1 << index;
                    }
                }
            }
        }
        relevance
    }

    fn parse_chapter(&mut self, text: &str) -> Result<Chapter, String> {
        let mut words = Words::new(text);
        words.skip_text()?;
        let kind = words.next()?;
        let mut consequence = Consequence::default();
        let mut options = Vec::new();
        let mut fight = Fight::default();
        let mut goods = None;
        let mut success = None;
        let mut failure = None;
        while let Some(word) = words.next_if_any() {
            match word.as_str() {
                "bye" => words.skip_text()?,
                "change" => self.parse_change(&mut words, &mut consequence)?,
                "goto" | "next_chapter" => consequence.next_chapter = words.next_number()?,
                "option" => options.push(self.parse_option(&mut words)?),
                "monster" => fight.monsters.push(self.parse_monster(&mut words)?),
                "random_monsters" => {
                    fight.is_random_monster = true;
                    loop {
                        match words.next()?.as_str() {
                            "@" => break,
                            "monster" => fight.monsters.push(self.parse_monster(&mut words)?),
                            word => return Err(format!("expected 'monster', got '{word}'")),
                        }
                    }
                }
                "fight_both" => fight.is_at_same_time = true,
                "escape" => fight.escape = Some((words.next_integer()?, words.next_number()?)),
                "attack_strength" => fight.attack_strength = words.next_integer()?,
                "max_rounds" => {
                    fight.max_rounds = Some((words.next_integer()?, words.next_number()?));
                }
                "shop_items" | "sell_items" => goods = Some(self.parse_goods(&mut words)?),
                "luck" | "skill" => success = Some(self.parse_outcome(&mut words)?),
                "no_luck" | "no_skill" => failure = Some(self.parse_outcome(&mut words)?),
                _ => return Err(format!("'{word}' is not supported")),
            }
        }
        let has_next = consequence.next_chapter != 0;
        let has_fight = fight != Fight::default();
        let kind = match (kind.as_str(), success, failure, goods) {
            ("game_won", ..) => Kind::Won,
            ("game_lost", ..) => Kind::Lost,
            ("normal", None, None, None) if !options.is_empty() && !has_fight && !has_next => {
                Kind::Options(options)
            }
            ("normal" | "fight", None, None, None) if has_fight && has_next => {
                check_fight(&fight)?;
                Kind::Fight(fight)
            }
            ("normal", None, None, None) if has_next => Kind::Normal,
            ("test_your_luck", Some(yes), Some(no), None) => Kind::TestLuck(yes, no),
            ("test_your_skill", Some(yes), Some(no), None) => Kind::TestSkill(yes, no),
            ("shop", None, None, Some(goods)) if has_next => Kind::Shop(goods),
            ("pawn_shop", None, None, Some(goods)) if has_next => Kind::PawnShop(goods),
            ("play_ball", None, None, None) if has_next => Kind::BallGame,
            ("play_dice", None, None, None) if has_next => Kind::DiceGame,
            ("play_pill", None, None, None) if has_next => Kind::PillGame,
            (kind, ..) => {
                return Err(format!(
                    "this combination is not supported in a '{kind}' chapter"
                ));
            }
        };
        if matches!(kind, Kind::TestLuck(..) | Kind::TestSkill(..))
            && consequence != Consequence::default()
        {
            return Err("a test cannot have consequences that do not depend on it".to_string());
        }
        Ok(Chapter { kind, consequence })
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
            "if" => self.parse_requirement(words)?,
            "ifnot" => self.not_item(&words.next()?)?,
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

    /// Parse what comes after `if`.
    fn parse_requirement(&mut self, words: &mut Words) -> Result<Requirement, String> {
        let what = words.next()?;
        Ok(match what.as_str() {
            "has" => self.has_item(&words.next()?)?,
            "has_not" | "hasnot" => self.not_item(&words.next()?)?,
            "gold" => Requirement::Gold(words.next_integer()?),
            "provisions" | "provision" => Requirement::Provisions(words.next_integer()?),
            "fought" | "has_fought" => {
                Requirement::HasAll(self.item(&format!("{DEFEATED}{}", words.next()?))?)
            }
            "not_fought" | "has_not_fought" => {
                Requirement::HasNone(self.item(&format!("{DEFEATED}{}", words.next()?))?)
            }
            // The word 'has' can be omitted
            _ => self.has_item(&what)?,
        })
    }

    fn has_item(&mut self, name: &str) -> Result<Requirement, String> {
        Ok(match name {
            "any_scorpion_brooch" => Requirement::HasAny(ANY_BROOCH),
            "all_needed_to_slay_zanbar_bone" => {
                Requirement::HasAll(self.items_to_slay_zanbar_bone()?)
            }
            _ => Requirement::HasAll(self.item(name)?),
        })
    }

    fn not_item(&mut self, name: &str) -> Result<Requirement, String> {
        Ok(match name {
            "any_scorpion_brooch" => Requirement::HasNone(ANY_BROOCH),
            "all_needed_to_slay_zanbar_bone" => {
                Requirement::NotAll(self.items_to_slay_zanbar_bone()?)
            }
            _ => Requirement::HasNone(self.item(name)?),
        })
    }

    fn items_to_slay_zanbar_bone(&mut self) -> Result<Items, String> {
        self.all_items(&ITEMS_TO_SLAY_ZANBAR_BONE)
    }

    fn all_items(&mut self, names: &[&str]) -> Result<Items, String> {
        let mut items = 0;
        for name in names {
            items |= self.item(name)?;
        }
        Ok(items)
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
            "remove" => self.parse_loss(&words.next()?, consequence)?,
            "arrow" | "arrows" => {
                consequence.arrows = match words.next()?.as_str() {
                    "random[1-6]" => Arrows::Random,
                    "remove_all" => Arrows::RemoveAll,
                    value => return Err(format!("'change arrows {value}' is not supported")),
                }
            }
            "condition" | "stamina" => {
                let word = words.next()?;
                if word == "random[1-6]" {
                    consequence.is_condition_random = true;
                } else {
                    consequence.condition += parse_integer::<i8>(&word)?;
                }
            }
            "skill" | "dexterity" => consequence.skill += words.next_integer::<i8>()?,
            "luck" => consequence.luck += words.next_integer::<i8>()?,
            "gold" => consequence.gold += words.next_integer::<i16>()?,
            "provisions" | "provision" => {
                consequence.provisions += words.next_integer::<i8>()?;
            }
            _ => return Err(format!("'change {what}' is not supported")),
        }
        Ok(())
    }

    fn parse_loss(&mut self, name: &str, consequence: &mut Consequence) -> Result<(), String> {
        match name {
            "all_gold" => consequence.losses.push(Loss::AllGold),
            "all_provisions" => consequence.losses.push(Loss::AllProvisions),
            "all_silver_items" => consequence.items_to_remove |= self.all_items(&SILVER_ITEMS)?,
            "random_item_or_one_gold" => consequence.losses.push(Loss::RandomItemOrOneGold),
            "two_random_items" => consequence.losses.push(Loss::TwoRandomItems),
            _ => consequence.items_to_remove |= self.item(name)?,
        }
        Ok(())
    }

    fn parse_monster(&mut self, words: &mut Words) -> Result<Monster, String> {
        let name = format!("{DEFEATED}{}", words.next()?);
        let skill = words.next_integer()?;
        let condition = words.next_integer()?;
        let damage = words.next()?;
        let has_fire_breath = damage.ends_with("+fire");
        let monster = Monster {
            skill,
            condition,
            damage: parse_integer(damage.trim_end_matches("+fire"))?,
            has_fire_breath,
            defeated: self
                .items
                .iter()
                .position(|item| *item == name)
                .map_or(0, |index| 1 << index),
        };
        if monster.condition < 1 || monster.damage < 1 {
            return Err("a monster needs a condition and damage of at least 1".to_string());
        }
        Ok(monster)
    }

    /// Parse a list of items with their price, until an `@`.
    fn parse_goods(&mut self, words: &mut Words) -> Result<Vec<(usize, i16)>, String> {
        let mut goods = Vec::new();
        loop {
            let word = words.next()?;
            if word == "@" {
                return Ok(goods);
            }
            let index = self.item(&word)?.trailing_zeros() as usize;
            goods.push((index, words.next_integer()?));
        }
    }

    /// The bit of an item.
    fn item(&mut self, name: &str) -> Result<Items, String> {
        let index = match self.items.iter().position(|item| item == name) {
            Some(index) => index,
            None => {
                self.items.push(name.to_string());
                self.items.len() - 1
            }
        };
        if index >= Items::BITS as usize {
            return Err(format!("more than {} items are not supported", Items::BITS));
        }
        Ok(1 << index)
    }
}

fn check_fight(fight: &Fight) -> Result<(), String> {
    let n_monsters = fight.monsters.len();
    if n_monsters == 0 {
        return Err("a fight needs a monster".to_string());
    }
    if fight.is_random_monster && n_monsters != 6 {
        return Err("a die must pick one of 6 random monsters".to_string());
    }
    if fight.is_at_same_time && (n_monsters != 2 || fight.is_random_monster) {
        return Err("only two monsters can be fought at the same time".to_string());
    }
    if fight.is_at_same_time && fight.monsters.iter().any(|m| m.has_fire_breath) {
        return Err("fire breath is not supported for two monsters at the same time".to_string());
    }
    if fight.max_rounds.is_some() && n_monsters != 1 {
        return Err("a maximum number of rounds needs one monster".to_string());
    }
    Ok(())
}

fn parse_integer<T: std::str::FromStr>(word: &str) -> Result<T, String> {
    word.parse()
        .map_err(|_| format!("'{word}' is not a supported number"))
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

    fn next_integer<T: std::str::FromStr>(&mut self) -> Result<T, String> {
        parse_integer(&self.next()?)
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

    fn index_of(game: &Game, name: &str) -> usize {
        game.items.iter().position(|item| item == name).unwrap()
    }

    #[test]
    fn the_constants_are_the_bits_of_the_known_items() {
        for (items, name) in [
            (SHIELD, "shield"),
            (CARRALIFS_SWORD, "carralifs_sword"),
            (ORDINARY_SWORD, "ordinary_sword"),
            (MAGNIFICENT_SHIELD, "magnificent_shield"),
            (UNICORN_SHIELD, "shield_with_unicorn_crest"),
            (CURSED_SHIELD, "shield_with_tower_crest"),
            (CHAINMAIL_COAT, "chainmail_coat"),
            (CURSED_GLOVE, "cursed_white_silk_glove"),
            (ELVEN_BOOTS, "magic_elven_boots"),
            (HELMET, "magic_helmet"),
            (COPPER_BROOCH, "copper_scorpion_brooch"),
            (GOLDEN_BROOCH, "golden_scorpion_brooch"),
            (SILVER_BROOCH, "silver_scorpion_brooch"),
            (HEALTH_POTION, "stamina_potion"),
            (SKILL_POTION, "dexterity_potion"),
            (LUCK_POTION, "luck_potion"),
        ] {
            assert_eq!(KNOWN_ITEMS[items.trailing_zeros() as usize], name);
            assert_eq!(items.count_ones(), 1);
        }
        assert_eq!(ITEMS_THAT_CHANGE_SKILL & HELMET, 0);
        assert_eq!(ITEMS_THAT_CHANGE_SKILL & ELVEN_BOOTS, ELVEN_BOOTS);
    }

    #[test]
    fn reads_a_normal_chapter() {
        let game = parse(&[
            (1, "Hi @ normal change gold -2 change add garlic goto 2"),
            (2, "Bye @ game_won"),
        ])
        .unwrap();
        let expected = Consequence {
            gold: -2,
            items_to_add: 1 << index_of(&game, "garlic"),
            next_chapter: 2,
            ..Consequence::default()
        };
        assert_eq!(game.chapters[&1].kind, Kind::Normal);
        assert_eq!(game.chapters[&1].consequence, expected);
        assert_eq!(game.chapters[&2].kind, Kind::Won);
    }

    #[test]
    fn reads_options_with_requirements() {
        let game = parse(&[
            (
                1,
                "Hi @ normal\noption A @ if has shield change remove shield goto 2\n\
                 option B @ ifnot garlic goto 3\noption C@ goto 3\noption D @ if gold 3 goto 3\n\
                 option E @ if luck_potion goto 3 option F @ if fought Rat goto 3\n\
                 option G @ if has_not_fought rat goto 3 option H @ if any_scorpion_brooch goto 3\n\
                 option I @ ifnot all_needed_to_slay_zanbar_bone goto 3",
            ),
            (2, "@ game_won"),
            (3, "@ game_lost"),
        ])
        .unwrap();
        let Kind::Options(options) = &game.chapters[&1].kind else {
            panic!("must have options");
        };
        let requirements: Vec<Requirement> = options.iter().map(|o| o.requirement).collect();
        let rat = 1 << index_of(&game, "defeated:rat");
        assert_eq!(
            requirements[..8],
            [
                Requirement::HasAll(SHIELD),
                Requirement::HasNone(1 << index_of(&game, "garlic")),
                Requirement::None,
                Requirement::Gold(3),
                Requirement::HasAll(LUCK_POTION),
                Requirement::HasAll(rat),
                Requirement::HasNone(rat),
                Requirement::HasAny(ANY_BROOCH),
            ]
        );
        assert!(matches!(requirements[8], Requirement::NotAll(items) if items.count_ones() == 5));
        assert_eq!(options[0].consequence.items_to_remove, SHIELD);
    }

    #[test]
    fn reads_tests_of_luck_and_skill() {
        let game = parse(&[
            (
                1,
                "@ test_your_luck no_luck Ouch @ change condition -2 goto 2 luck Yes @ goto 3",
            ),
            (2, "@ test_your_skill skill A @ goto 3 no_skill B @ goto 4"),
            (3, "@ game_won"),
            (4, "@ game_lost"),
        ])
        .unwrap();
        let Kind::TestLuck(yes, no) = &game.chapters[&1].kind else {
            panic!("must be a luck test");
        };
        assert_eq!(
            (yes.next_chapter, no.next_chapter, no.condition),
            (3, 2, -2)
        );
        assert!(matches!(&game.chapters[&2].kind, Kind::TestSkill(..)));
        assert_eq!(game.chapters_that_can_reach(4), HashSet::from([1, 2, 4]));
    }

    #[test]
    fn reads_all_kinds_of_fights() {
        let game = parse(&[
            (
                1,
                "@ normal escape 2 6 fight_both monster a 5 4 2 monster b 6 3 4 goto 2",
            ),
            (
                2,
                "@ fight monster a 5 4 2+fire attack_strength -2 max_rounds 5 6 Next_chapter 3",
            ),
            (
                3,
                "@ fight random_monsters monster a 1 1 2 monster b 1 1 2 monster c 1 1 2 \
                 monster d 1 1 2 monster e 1 1 2 monster rat 1 1 2 @ goto 4",
            ),
            (
                4,
                "@ normal option A @ if fought rat goto 6 option B @ goto 6",
            ),
            (6, "@ game_won"),
        ])
        .unwrap();
        let fight = |chapter: usize| match &game.chapters[&chapter].kind {
            Kind::Fight(fight) => fight.clone(),
            _ => panic!("must be a fight"),
        };
        assert!(fight(1).is_at_same_time);
        assert_eq!(fight(1).escape, Some((2, 6)));
        assert_eq!(fight(2).max_rounds, Some((5, 6)));
        assert_eq!(fight(2).attack_strength, -2);
        assert!(fight(2).monsters[0].has_fire_breath);
        assert!(fight(3).is_random_monster);
        assert_eq!(fight(3).monsters[0].defeated, 0);
        assert_eq!(
            fight(3).monsters[5].defeated,
            1 << index_of(&game, "defeated:rat")
        );
    }

    #[test]
    fn reads_shops_games_and_losses() {
        let game = parse(&[
            (1, "@ shop shop_items lantern 3 mirror 5 @ goto 2"),
            (2, "@ pawn_shop sell_items mirror 8 @ bye Bye @ goto 3"),
            (3, "@ play_dice goto 4"),
            (4, "@ play_ball goto 5"),
            (5, "@ play_pill change gold 20 goto 6"),
            (
                6,
                "@ normal change remove all_gold change remove two_random_items \
                 change remove all_silver_items change arrows random[1-6] \
                 change condition random[1-6] goto 7",
            ),
            (7, "@ game_won"),
        ])
        .unwrap();
        let mirror = index_of(&game, "mirror");
        assert!(matches!(&game.chapters[&1].kind, Kind::Shop(goods) if goods[1] == (mirror, 5)));
        assert!(matches!(&game.chapters[&2].kind, Kind::PawnShop(goods) if goods.len() == 1));
        assert_eq!(game.chapters[&3].kind, Kind::DiceGame);
        assert_eq!(game.chapters[&4].kind, Kind::BallGame);
        assert_eq!(game.chapters[&5].kind, Kind::PillGame);
        let consequence = &game.chapters[&6].consequence;
        assert_eq!(consequence.losses, [Loss::AllGold, Loss::TwoRandomItems]);
        assert_eq!(consequence.items_to_remove.count_ones(), 8);
        assert_eq!(consequence.arrows, Arrows::Random);
        assert!(consequence.is_condition_random && consequence.is_random());
    }

    #[test]
    fn finds_the_loops() {
        let game = parse(&[
            (1, "@ normal option A @ goto 2 option B @ goto 4"),
            (2, "@ normal option A @ goto 3 option B @ goto 5"),
            (3, "@ normal goto 2"),
            (4, "@ normal option A @ goto 4 option B @ goto 5"),
            (5, "@ game_won"),
        ])
        .unwrap();
        assert_eq!(game.loops, HashMap::from([(2, 2), (3, 2), (4, 4)]));
    }

    #[test]
    fn finds_what_still_matters() {
        let game = parse(&[
            (1, "@ normal change remove random_item_or_one_gold goto 2"),
            (
                2,
                "@ normal option A @ if has garlic goto 3 option B @ if gold 3 goto 3",
            ),
            (3, "@ fight monster rat 1 1 2 goto 4"),
            (4, "@ normal change arrows remove_all goto 5"),
            (5, "@ game_won"),
        ])
        .unwrap();
        let garlic = 1 << index_of(&game, "garlic");
        // Each object matters, as it can be lost instead of the garlic
        assert_eq!(game.relevances[&1].items & garlic, garlic);
        assert_eq!(
            game.relevances[&1].items.count_ones() as usize,
            game.items.len()
        );
        assert!(game.relevances[&2].gold && !game.relevances[&3].gold);
        assert_eq!(game.relevances[&3].items & garlic, 0);
        assert_eq!(game.relevances[&3].items & HELMET, HELMET);
        assert_eq!(game.relevances[&4].items, POTIONS);
        assert!(game.relevances[&4].arrows && !game.relevances[&5].arrows);
        assert_eq!(game.relevances[&5], Relevance::default());
    }

    #[test]
    fn finds_the_lowest_luck_that_matters() {
        let game = parse(&[
            (1, "@ normal change luck 2 goto 2"),
            (
                2,
                "@ normal option A @ change luck 1 goto 3 option B @ goto 3",
            ),
            (3, "@ normal change luck -1 goto 4"),
            (4, "@ game_won"),
        ])
        .unwrap();
        assert_eq!(game.relevances[&1].lowest_luck(), -4);
        assert_eq!(game.relevances[&2].lowest_luck(), -2);
        assert_eq!(game.relevances[&3].lowest_luck(), -1);
    }

    #[test]
    fn luck_cannot_be_gained_repeatedly() {
        let parse_loop = |first, second| {
            parse(&[
                (1, first),
                (2, second),
                (3, "@ normal option A @ goto 1 option B @ goto 4"),
                (4, "@ game_won"),
            ])
        };
        let error = Err("chapter 1: luck can be gained repeatedly".to_string());
        let find_pearls = "@ normal change luck 1 change add black_pearls goto 2";
        assert_eq!(
            parse_loop("@ normal change luck 1 goto 2", "@ normal goto 3"),
            error
        );
        assert_eq!(
            parse_loop(find_pearls, "@ normal change remove black_pearls goto 3"),
            error
        );
        assert!(parse_loop(find_pearls, "@ normal goto 3").is_ok());
    }

    #[test]
    fn what_is_wrong_gives_an_error() {
        let won = (2, "@ game_won");
        for (text, message) in [
            ("@ party goto 2", "'party'"),
            ("@ normal change arrows 1 goto 2", "'change arrows 1'"),
            ("@ normal change wealth 1 goto 2", "'change wealth'"),
            ("@ normal dance goto 2", "'dance'"),
            ("@ fight fight_both monster a 1 1 2 goto 2", "two monsters"),
            (
                "@ fight monster a 1 1 2 monster a 1 1 2 max_rounds 1 2 goto 2",
                "one monster",
            ),
            ("@ fight monster a 1 0 2 goto 2", "at least 1"),
            ("@ normal goto 3", "does not exist"),
            ("@ normal", "combination"),
            ("no at sign", "'@'"),
        ] {
            let error = parse(&[(1, text), won]).unwrap_err();
            assert!(error.contains(message), "{text}: {error}");
        }
    }
}
