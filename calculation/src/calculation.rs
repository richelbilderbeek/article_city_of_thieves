//! Calculates the chance to win a game, when each choice made is the best one.
//!
//! This is dynamic programming: the value of a situation follows from
//! the values of the situations that can come next.
//! Each situation is calculated only once, except for those in a loop.
//!
//! The same rules are used to write down the best choices, see `record`.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

use crate::character::Character;
use crate::dice::{
    CHANCE_TO_WIN_BALL_GAME, chance_to_throw_at_most, dice_game_chances, round_chances,
};
use crate::game::{
    Arrows, Consequence, Fight, Game, GameOption, Items, Kind, Loss, POTIONS, Relevance,
};
use crate::situation::{NONE, Phase, Situation};

/// The value of a situation is the chance to win, plus a tiny value for reaching the end of
/// the game without winning. Without it, all choices are equally good when the
/// game cannot be won anymore, so that the player could walk in circles forever.
const VALUE_OF_WINNING: f64 = 1.0;
const VALUE_OF_LOSING: f64 = 1e-9;

/// Each step within a loop has a tiny disadvantage, for the same reason:
/// without it, going back is as good as going on.
const VALUE_AFTER_STEP_IN_LOOP: f64 = 1.0 - 1e-12;

/// The values in a loop are calculated repeatedly,
/// until none of these changes relatively more than this.
const MAX_CHANGE_IN_LOOP: f64 = 1e-14;
const MAX_SWEEPS: u32 = 100_000;

/// The condition points a monster loses when it is hit,
/// without using luck, when lucky and when unlucky
const DAMAGE: i8 = 2;
const DAMAGE_WHEN_LUCKY: i8 = 4;
const DAMAGE_WHEN_UNLUCKY: i8 = 1;

/// The condition points the player loses when escaping,
/// without using luck, when lucky and when unlucky
const DAMAGE_OF_ESCAPE: i8 = 2;
const DAMAGE_OF_ESCAPE_WHEN_LUCKY: i8 = 1;
const DAMAGE_OF_ESCAPE_WHEN_UNLUCKY: i8 = 3;

/// The gold that is won or lost with the games
const GOLD_OF_BALL_GAME: i16 = 5;
const GOLD_WHEN_WINNING_DICE_GAME: i16 = 6;
const GOLD_WHEN_LOSING_DICE_GAME: i16 = -2;
const GOLD_TO_PLAY_DICE_GAME: i16 = 2;
const N_ROUNDS_OF_DICE_GAME: i8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Question {
    Chapter,
    UseLuckAfterHit,
    UseLuckAfterBeingHit,
    Escape,
    UseLuckWhenEscaping,
    Shop,
    PawnShop,
    DiceGame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GivenUp {
    Provisions,
    Item(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Yes,
    No,
    Eat,
    Drink,
    GoOn,
    /// Pick the option that goes to a chapter. What is given up is only there
    /// if more than one option goes to that chapter.
    Option(usize, Option<GivenUp>),
    LeaveShop,
    /// Buy or sell the item with this index
    Trade(usize),
}

const NO_OR_YES: [Choice; 2] = [Choice::No, Choice::Yes];

/// The attack strength of the player without the dice, including what the story adds to it.
fn strength_in_fight(situation: &Situation, fight: &Fight) -> i32 {
    situation.strength() + i32::from(fight.attack_strength)
}

/// If the player can use luck in fights, which includes escaping from these.
/// Without it, there are fewer situations. This is the fallback of the stopping rule in the paper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuckInFights {
    Allowed,
    NeverUsed,
}

/// Without any chance to be lucky, using luck always has a worse outcome.
/// Hence, this is not considered.
fn choices_to_use_luck(situation: &Situation) -> &'static [Choice] {
    if chance_to_throw_at_most(situation.total_luck()) > 0.0 {
        &NO_OR_YES
    } else {
        &NO_OR_YES[..1]
    }
}

/// A situation in which the player makes a choice, with the best choice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BestChoice {
    pub question: Question,
    pub situation: Situation,
    pub choice: Choice,
}

/// The index of a situation, when its value is final
const FINAL: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
struct Value {
    value: f64,
    /// The order in which the situations are found, or `FINAL`
    index: u32,
}

/// The situations that are being calculated, to find those that can return to themselves.
/// This is the algorithm of Tarjan to find strongly connected components.
#[derive(Default)]
struct Unfinished {
    situations: Vec<Situation>,
    n_found: u32,
    /// The lowest index that can be reached from the current situation
    lowest_index: u32,
    /// Has the value of an unfinished situation been used for the current situation?
    is_used: bool,
}

/// What is written down already, also for earlier characters.
#[derive(Default)]
struct Recorded {
    situations: HashSet<Situation, BuildHasherDefault<FastHasher>>,
    /// A question can be asked again in the same situation, for example,
    /// after a round in which luck was used or not
    questions: HashSet<(Question, Situation), BuildHasherDefault<FastHasher>>,
}

/// Follows the best choices, to write these down. It is only there when doing so.
#[derive(Default)]
struct Recorder {
    recorded: Recorded,
    choices: Vec<BestChoice>,
    /// False when comparing the values of the choices
    is_active: bool,
}

/// Calculates the chances to win a game.
pub struct Calculation<'a> {
    game: &'a Game,
    /// The chapter where a street is picked
    junction: usize,
    luck_in_fights: LuckInFights,
    chapters_before_junction: HashSet<usize>,
    values: HashMap<Situation, Value, BuildHasherDefault<FastHasher>>,
    unfinished: Unfinished,
    recorder: Option<Recorder>,
    recorded: Recorded,
}

/// Where a round of a fight started, to detect that nothing has changed.
type Origin = Situation;

impl<'a> Calculation<'a> {
    pub fn new(game: &'a Game, junction: usize, luck_in_fights: LuckInFights) -> Calculation<'a> {
        Calculation {
            game,
            junction,
            luck_in_fights,
            chapters_before_junction: game.chapters_that_can_reach(junction),
            values: HashMap::default(),
            unfinished: Unfinished::default(),
            recorder: None,
            recorded: Recorded::default(),
        }
    }

    /// The number of situations of which the value is stored.
    pub fn count_situations(&self) -> usize {
        self.values.len()
    }

    /// Different characters share few situations. Hence, memory is saved by
    /// forgetting the values after each character.
    pub fn forget_situations(&mut self) {
        self.values.clear();
        self.unfinished = Unfinished::default();
    }

    /// The chance to win the game for a character.
    /// If a street is given, the other streets cannot be picked.
    pub fn chance_to_win(&mut self, character: &Character, street: Option<usize>) -> f64 {
        let mut situation = Situation::at_start(character);
        situation.street = street.map_or(0, |chapter| chapter as u16);
        self.chance(situation)
    }

    /// The chance to win the game from a situation.
    pub fn chance(&mut self, situation: Situation) -> f64 {
        let value = self.value(situation);
        ((value - VALUE_OF_LOSING) / (VALUE_OF_WINNING - VALUE_OF_LOSING)).clamp(0.0, 1.0)
    }

    /// The best choice in each situation that can happen when making the best choices.
    /// Situations that were recorded before are not repeated.
    pub fn record(&mut self, character: &Character) -> Vec<BestChoice> {
        let start = Situation::at_start(character);
        self.value(start);
        self.recorder = Some(Recorder {
            recorded: std::mem::take(&mut self.recorded),
            choices: Vec::new(),
            is_active: true,
        });
        self.value(start);
        let recorder = self.recorder.take().expect("the recorder is there");
        self.recorded = recorder.recorded;
        recorder.choices
    }

    fn is_recording(&self) -> bool {
        self.recorder.as_ref().is_some_and(|r| r.is_active)
    }

    fn set_recording(&mut self, is_active: bool) {
        if let Some(recorder) = &mut self.recorder {
            recorder.is_active = is_active;
        }
    }

    /// Remove what does not matter anymore.
    fn simplify(&self, mut situation: Situation) -> Situation {
        let chapter = usize::from(situation.chapter);
        let Relevance {
            items,
            gold,
            arrows,
            has_luck_test,
            ..
        } = self.game.relevances[&chapter];
        let lowest_luck = self.game.relevances[&chapter].lowest_luck();
        situation.luck = situation.luck.max(lowest_luck);
        if self.luck_in_fights == LuckInFights::NeverUsed && !has_luck_test {
            situation.luck = 0;
            situation.initial_luck = 0;
        }
        situation.items &= items;
        if !gold {
            situation.gold = 0;
        }
        if !arrows {
            situation.arrows = 0;
        }
        if !self.chapters_before_junction.contains(&chapter) {
            situation.street = 0;
        }
        situation
    }

    fn value(&mut self, situation: Situation) -> f64 {
        if situation.is_dead() {
            return VALUE_OF_LOSING;
        }
        if self.is_recording() {
            let recorder = self.recorder.as_mut().expect("is recording");
            if recorder.recorded.situations.insert(situation) {
                self.calculate(situation);
            }
            return self.values[&self.simplify(situation)].value;
        }
        let situation = self.simplify(situation);
        match self.values.get(&situation).copied() {
            Some(stored) if stored.index == FINAL => stored.value,
            Some(stored) => {
                let lowest_index = &mut self.unfinished.lowest_index;
                *lowest_index = stored.index.min(*lowest_index);
                self.unfinished.is_used = true;
                stored.value
            }
            None => self.value_of_new_situation(situation),
        }
    }

    fn value_of_new_situation(&mut self, situation: Situation) -> f64 {
        let index = self.unfinished.n_found;
        self.unfinished.n_found += 1;
        let position = self.unfinished.situations.len();
        self.unfinished.situations.push(situation);
        self.values.insert(situation, Value { value: 0.0, index });

        let outer_lowest_index = std::mem::replace(&mut self.unfinished.lowest_index, index);
        let outer_is_used = std::mem::replace(&mut self.unfinished.is_used, false);
        let value = self.calculate(situation);
        let lowest_index = self.unfinished.lowest_index;
        let is_used = self.unfinished.is_used;
        self.unfinished.lowest_index = outer_lowest_index.min(lowest_index);
        self.unfinished.is_used = outer_is_used || lowest_index < index;

        self.values.insert(situation, Value { value, index });
        if lowest_index < index {
            // An earlier situation can be reached, hence this situation is finished with that one
            return value;
        }
        let situations = self.unfinished.situations.split_off(position);
        if is_used {
            self.calculate_until_no_change(&situations);
        }
        for situation in &situations {
            let stored = self.values.get_mut(situation).expect("must be stored");
            stored.index = FINAL;
        }
        self.values[&situation].value
    }

    /// Each of these situations can return to itself via the others.
    /// Hence, there is no last situation to start the calculation from.
    /// Instead, the values are calculated repeatedly until these do not change anymore.
    fn calculate_until_no_change(&mut self, situations: &[Situation]) {
        let lowest_index = self.unfinished.lowest_index;
        let is_used = self.unfinished.is_used;
        for _ in 0..MAX_SWEEPS {
            let mut has_changed = false;
            // The situations that are found last, are calculated first
            for situation in situations.iter().rev() {
                let value = self.calculate(*situation);
                let stored = self.values.get_mut(situation).expect("must be stored");
                has_changed |= (value - stored.value).abs() > MAX_CHANGE_IN_LOOP * value;
                stored.value = value;
            }
            if !has_changed {
                self.unfinished.lowest_index = lowest_index;
                self.unfinished.is_used = is_used;
                return;
            }
        }
        panic!("the values in a loop keep changing");
    }

    /// The value of the best choice. The first choice is preferred if choices are equally good.
    fn choose(
        &mut self,
        question: Question,
        situation: &Situation,
        choices: &[Choice],
        get_value: &dyn Fn(&mut Self, Choice) -> f64,
    ) -> f64 {
        let is_recording = self.is_recording();
        self.set_recording(false);
        let mut best = choices[0];
        let mut highest = get_value(self, best);
        for &choice in &choices[1..] {
            let value = get_value(self, choice);
            if value > highest {
                highest = value;
                best = choice;
            }
        }
        if is_recording {
            self.set_recording(true);
            let recorder = self.recorder.as_mut().expect("is recording");
            if recorder.recorded.questions.insert((question, *situation)) {
                recorder.choices.push(BestChoice {
                    question,
                    situation: *situation,
                    choice: best,
                });
            }
            get_value(self, best);
        }
        highest
    }

    /// The choices when the player has lost condition in a fight, or when escaping.
    fn choices_to_use_luck_after_damage(&self, situation: &Situation) -> &'static [Choice] {
        match self.luck_in_fights {
            LuckInFights::Allowed => choices_to_use_luck(situation),
            LuckInFights::NeverUsed => &NO_OR_YES[..1],
        }
    }

    /// The average of two values, weighted by the chance on the first.
    /// What cannot happen is not calculated.
    fn average(
        &mut self,
        chance: f64,
        first: &dyn Fn(&mut Self) -> f64,
        second: &dyn Fn(&mut Self) -> f64,
    ) -> f64 {
        let mut sum = 0.0;
        if chance > 0.0 {
            sum += chance * first(self);
        }
        if chance < 1.0 {
            sum += (1.0 - chance) * second(self);
        }
        sum
    }

    /// Test your luck: the value after being lucky or unlucky.
    fn test_luck(
        &mut self,
        situation: Situation,
        lucky: &dyn Fn(&mut Self, Situation) -> f64,
        unlucky: &dyn Fn(&mut Self, Situation) -> f64,
    ) -> f64 {
        let after = situation.after_luck_test();
        self.average(
            chance_to_throw_at_most(situation.total_luck()),
            &|c| lucky(c, after),
            &|c| unlucky(c, after),
        )
    }

    fn calculate(&mut self, situation: Situation) -> f64 {
        match situation.phase {
            Phase::Start => self.start_chapter(situation),
            Phase::Fight => self.fight_round(situation),
            Phase::Shop => self.shop(situation),
            Phase::PawnShop => self.pawn_shop(situation),
            Phase::DiceGame => self.dice_game(situation),
        }
    }

    // Chapters

    /// At the start of a chapter, the player can eat and drink.
    fn start_chapter(&mut self, situation: Situation) -> f64 {
        let game = self.game;
        let chapter = &game.chapters[&usize::from(situation.chapter)];
        let mut choices = Vec::new();
        match &chapter.kind {
            Kind::Won => return VALUE_OF_WINNING,
            Kind::Lost => return VALUE_OF_LOSING,
            Kind::Options(options) => choices.extend(
                self.valid_options(&situation, options)
                    .map(|option| name_option(&situation, options, option)),
            ),
            _ if !situation.can_eat() && !situation.can_use_potion() => {
                return self.go_on(situation);
            }
            _ => choices.push(Choice::GoOn),
        }
        assert!(
            !choices.is_empty(),
            "no option can be picked: {situation:?}"
        );
        if situation.can_eat() {
            choices.push(Choice::Eat);
        }
        if situation.can_use_potion() {
            choices.push(Choice::Drink);
        }
        self.choose(
            Question::Chapter,
            &situation,
            &choices,
            &|c, choice| match choice {
                Choice::Eat => c.value(situation.eat()),
                Choice::Drink => c.value(situation.drink()),
                Choice::Option(..) => c.pick_option(situation, choice),
                _ => c.go_on(situation),
            },
        )
    }

    fn valid_options<'b>(
        &self,
        situation: &Situation,
        options: &'b [GameOption],
    ) -> impl Iterator<Item = &'b GameOption> {
        let situation = *situation;
        let street = if usize::from(situation.chapter) == self.junction {
            usize::from(situation.street)
        } else {
            0
        };
        options.iter().filter(move |option| {
            situation.satisfies(option.requirement)
                && (street == 0 || street == option.consequence.next_chapter)
        })
    }

    fn pick_option(&mut self, situation: Situation, choice: Choice) -> f64 {
        let game = self.game;
        let chapter = &game.chapters[&usize::from(situation.chapter)];
        let Kind::Options(options) = &chapter.kind else {
            panic!("must have options: {situation:?}");
        };
        let option = self
            .valid_options(&situation, options)
            .find(|option| name_option(&situation, options, option) == choice)
            .expect("the option can be picked");
        self.apply(situation, &option.consequence, &|c, after| {
            c.apply(after, &chapter.consequence, &|c, after| {
                c.enter(situation.chapter, after)
            })
        })
    }

    fn go_on(&mut self, situation: Situation) -> f64 {
        let game = self.game;
        let chapter = &game.chapters[&usize::from(situation.chapter)];
        match &chapter.kind {
            Kind::Normal => self.end_chapter(situation),
            Kind::TestLuck(yes, no) => self.test_luck(
                situation,
                &|c, after| c.apply_and_enter(after, yes),
                &|c, after| c.apply_and_enter(after, no),
            ),
            Kind::TestSkill(yes, no) => self.average(
                chance_to_throw_at_most(situation.total_skill()),
                &|c| c.apply_and_enter(situation, yes),
                &|c| c.apply_and_enter(situation, no),
            ),
            Kind::Fight(fight) if fight.is_random_monster => {
                let n = fight.monsters.len();
                (0..n)
                    .map(|index| self.value(start_fight(situation, fight, index)))
                    .sum::<f64>()
                    / n as f64
            }
            Kind::Fight(fight) => self.value(start_fight(situation, fight, 0)),
            Kind::Shop(_) => self.value(Situation {
                phase: Phase::Shop,
                ..situation
            }),
            Kind::PawnShop(_) => self.value(Situation {
                phase: Phase::PawnShop,
                ..situation
            }),
            Kind::BallGame => {
                let after = |change: i16| {
                    let mut after = situation;
                    after.change_gold(change);
                    after
                };
                self.average(
                    CHANCE_TO_WIN_BALL_GAME,
                    &|c| c.end_chapter(after(GOLD_OF_BALL_GAME)),
                    &|c| c.end_chapter(after(-GOLD_OF_BALL_GAME)),
                )
            }
            Kind::DiceGame if situation.gold < GOLD_TO_PLAY_DICE_GAME => {
                self.end_chapter(situation)
            }
            Kind::DiceGame => self.value(Situation {
                phase: Phase::DiceGame,
                n_dice_rounds_left: N_ROUNDS_OF_DICE_GAME,
                ..situation
            }),
            // One of the six pills is poisonous
            Kind::PillGame => self.average(1.0 / 6.0, &|_| VALUE_OF_LOSING, &|c| {
                c.end_chapter(situation)
            }),
            Kind::Won | Kind::Lost | Kind::Options(_) => unreachable!(),
        }
    }

    /// Apply the consequence of the chapter itself and go to the next one.
    fn end_chapter(&mut self, situation: Situation) -> f64 {
        let game = self.game;
        let chapter = &game.chapters[&usize::from(situation.chapter)];
        self.apply_and_enter(situation, &chapter.consequence)
    }

    fn apply_and_enter(&mut self, situation: Situation, consequence: &Consequence) -> f64 {
        self.apply(situation, consequence, &|c, after| {
            c.enter(situation.chapter, after)
        })
    }

    /// The value of a chapter that is entered, coming from another one.
    fn enter(&mut self, from: u16, situation: Situation) -> f64 {
        let loops = &self.game.loops;
        let from = loops.get(&usize::from(from));
        let to = loops.get(&usize::from(situation.chapter));
        let value = self.value(situation);
        if from.is_some() && from == to {
            value * VALUE_AFTER_STEP_IN_LOOP
        } else {
            value
        }
    }

    // Consequences

    /// Apply a consequence. If it has random parts, the average value is taken.
    fn apply(
        &mut self,
        situation: Situation,
        consequence: &Consequence,
        then: &dyn Fn(&mut Self, Situation) -> f64,
    ) -> f64 {
        if self.is_recording() {
            // The computer game does not allow this either
            assert_eq!(
                situation.items & consequence.items_to_add,
                0,
                "an item is obtained twice: {situation:?}"
            );
        }
        if !consequence.is_random() {
            let mut after = situation;
            apply_before_condition(&mut after, consequence, 0);
            after.change_condition(consequence.condition);
            apply_items(&mut after, consequence);
            for loss in &consequence.losses {
                apply_certain_loss(&mut after, *loss);
            }
            return then(self, after);
        }
        let mut outcomes = vec![(1.0, situation)];
        if consequence.arrows == Arrows::Random {
            throw_die(&mut outcomes, |s, n| {
                apply_before_condition(s, consequence, n)
            });
        } else {
            for (_, s) in &mut outcomes {
                apply_before_condition(s, consequence, 0);
            }
        }
        if consequence.is_condition_random {
            throw_die(&mut outcomes, |s, n| {
                s.change_condition(consequence.condition + n);
            });
        } else {
            for (_, s) in &mut outcomes {
                s.change_condition(consequence.condition);
            }
        }
        for (_, s) in &mut outcomes {
            apply_items(s, consequence);
        }
        for loss in &consequence.losses {
            outcomes = outcomes
                .into_iter()
                .flat_map(|(chance, s)| {
                    self.lose(s, *loss)
                        .into_iter()
                        .map(move |(p, after)| (chance * p, after))
                })
                .collect();
        }
        outcomes
            .into_iter()
            .map(|(chance, after)| chance * then(self, after))
            .sum()
    }

    /// The outcomes of a loss, with the chance of each.
    fn lose(&self, situation: Situation, loss: Loss) -> Vec<(f64, Situation)> {
        match loss {
            Loss::RandomItemOrOneGold => {
                let mut lose_gold = situation;
                lose_gold.change_gold(-1);
                let items = self.objects(&situation);
                if items.is_empty() {
                    return vec![(1.0, lose_gold)];
                }
                let mut outcomes = vec![(0.5, lose_gold)];
                let chance = 0.5 / items.len() as f64;
                outcomes.extend(items.iter().map(|&item| (chance, remove(situation, item))));
                outcomes
            }
            Loss::TwoRandomItems => self
                .lose_random_item(situation)
                .into_iter()
                .flat_map(|(p, s)| {
                    self.lose_random_item(s)
                        .into_iter()
                        .map(move |(q, after)| (p * q, after))
                })
                .collect(),
            Loss::AllGold | Loss::AllProvisions => {
                let mut after = situation;
                apply_certain_loss(&mut after, loss);
                vec![(1.0, after)]
            }
        }
    }

    fn lose_random_item(&self, situation: Situation) -> Vec<(f64, Situation)> {
        let items = self.objects(&situation);
        if items.is_empty() {
            return vec![(1.0, situation)];
        }
        let chance = 1.0 / items.len() as f64;
        items
            .iter()
            .map(|&item| (chance, remove(situation, item)))
            .collect()
    }

    /// The items that can be lost.
    fn objects(&self, situation: &Situation) -> Vec<Items> {
        (0..self.game.items.len())
            .filter(|&index| situation.has(1 << index) && self.game.is_object(index))
            .map(|index| 1 << index)
            .collect()
    }

    // Shops and the dice game

    fn shop(&mut self, situation: Situation) -> f64 {
        let game = self.game;
        let Kind::Shop(goods) = &game.chapters[&usize::from(situation.chapter)].kind else {
            panic!("must be a shop: {situation:?}");
        };
        let mut choices = vec![Choice::LeaveShop];
        choices.extend(
            goods
                .iter()
                .filter(|(item, price)| *price <= situation.gold && !situation.has(1 << item))
                .map(|&(item, _)| Choice::Trade(item)),
        );
        self.trade(Question::Shop, situation, &choices, &|item| {
            let mut after = situation;
            after.items |= 1 << item;
            after.change_gold(-find_price(goods, item));
            after
        })
    }

    fn pawn_shop(&mut self, situation: Situation) -> f64 {
        let game = self.game;
        let Kind::PawnShop(goods) = &game.chapters[&usize::from(situation.chapter)].kind else {
            panic!("must be a pawn shop: {situation:?}");
        };
        let mut choices = vec![Choice::LeaveShop];
        choices.extend(
            goods
                .iter()
                .filter(|(item, _)| situation.has(1 << item))
                .map(|&(item, _)| Choice::Trade(item)),
        );
        self.trade(Question::PawnShop, situation, &choices, &|item| {
            let mut after = situation;
            after.items &= !(1 << item);
            after.change_gold(find_price(goods, item));
            after
        })
    }

    fn trade(
        &mut self,
        question: Question,
        situation: Situation,
        choices: &[Choice],
        after_trade: &dyn Fn(usize) -> Situation,
    ) -> f64 {
        if choices.len() == 1 {
            return self.end_chapter(situation);
        }
        self.choose(question, &situation, choices, &|c, choice| match choice {
            Choice::Trade(item) => c.value(after_trade(item)),
            _ => c.end_chapter(situation),
        })
    }

    /// Before each round, the player can stop.
    fn dice_game(&mut self, situation: Situation) -> f64 {
        self.choose(
            Question::DiceGame,
            &situation,
            &NO_OR_YES,
            &|c, choice| match choice {
                Choice::Yes => {
                    let (win, lose) = dice_game_chances();
                    win * c.after_dice_round(situation, GOLD_WHEN_WINNING_DICE_GAME)
                        + lose * c.after_dice_round(situation, GOLD_WHEN_LOSING_DICE_GAME)
                        + (1.0 - win - lose) * c.after_dice_round(situation, 0)
                }
                _ => c.end_chapter(situation),
            },
        )
    }

    fn after_dice_round(&mut self, mut situation: Situation, gold: i16) -> f64 {
        situation.change_gold(gold);
        situation.n_dice_rounds_left -= 1;
        if situation.gold < GOLD_TO_PLAY_DICE_GAME || situation.n_dice_rounds_left == 0 {
            self.end_chapter(situation)
        } else {
            self.value(situation)
        }
    }

    // Fights

    fn fight_round(&mut self, situation: Situation) -> f64 {
        let game = self.game;
        let Kind::Fight(fight) = &game.chapters[&usize::from(situation.chapter)].kind else {
            panic!("must be a fight: {situation:?}");
        };
        let monster = &fight.monsters[situation.monster_index as usize];
        let chances = round_chances(
            strength_in_fight(&situation, fight),
            i32::from(monster.skill),
        );
        let attack = |c: &mut Self| {
            let mut value = 0.0;
            if chances.hit > 0.0 {
                value += chances.hit * c.hit_monster(situation, fight);
            }
            if chances.be_hit > 0.0 {
                value += chances.be_hit
                    * c.be_hit(situation, monster.damage, &situation, &|c, after| {
                        c.after_attack(situation, fight, after)
                    });
            }
            if chances.nothing > 0.0 {
                value += chances.nothing * c.after_attack(situation, fight, situation);
            }
            value
        };
        let value = attack(self);
        if self.recorder.is_some() {
            return value;
        }

        // A round in which nothing changes leads to the same situation. If V is its value,
        // then V = rest + chance * V, or V = rest + chance * (value of escaping).
        // Above, the V at the right hand side is taken to be 0
        let chance = chance_of_no_change(&situation, fight, chances.nothing);
        if chance == 0.0 {
            return value;
        }
        let value_of_escape = if can_escape(&situation) {
            self.escape(situation, fight, &situation)
        } else {
            0.0
        };
        let rest = value - chance * value_of_escape;
        value.max(rest / (1.0 - chance))
    }

    /// The player hits the monster and can use luck to do more damage.
    fn hit_monster(&mut self, situation: Situation, fight: &Fight) -> f64 {
        let hit = |c: &mut Self, mut after: Situation, damage: i8| {
            after.monster_condition = (after.monster_condition - damage).max(0);
            c.after_attack(situation, fight, after)
        };
        // Using luck has no use when the monster dies anyway
        if situation.monster_condition <= DAMAGE {
            return hit(self, situation, DAMAGE);
        }
        self.choose(
            Question::UseLuckAfterHit,
            &situation,
            // Hitting a monster less hard could be useful, to escape or to win later
            if self.luck_in_fights == LuckInFights::NeverUsed {
                &NO_OR_YES[..1]
            } else if fight.escape.is_some() || fight.max_rounds.is_some() {
                &NO_OR_YES
            } else {
                choices_to_use_luck(&situation)
            },
            &|c, choice| match choice {
                Choice::Yes => c.test_luck(
                    situation,
                    &|c, after| hit(c, after, DAMAGE_WHEN_LUCKY),
                    &|c, after| hit(c, after, DAMAGE_WHEN_UNLUCKY),
                ),
                _ => hit(c, situation, DAMAGE),
            },
        )
    }

    /// The player is hit and can use luck to get less damage.
    /// The question is asked in a situation that can show the monsters differently.
    fn be_hit(
        &mut self,
        situation: Situation,
        damage: i8,
        asked_in: &Situation,
        then: &dyn Fn(&mut Self, Situation) -> f64,
    ) -> f64 {
        let half = damage / 2;
        // Using luck has no use when the player dies anyway
        if situation.condition <= damage - half {
            return VALUE_OF_LOSING;
        }
        self.choose(
            Question::UseLuckAfterBeingHit,
            asked_in,
            self.choices_to_use_luck_after_damage(&situation),
            &|c, choice| match choice {
                Choice::Yes => c.test_luck(
                    situation,
                    &|c, after| then(c, after.lose_condition(damage - half)),
                    &|c, after| then(c, after.lose_condition(damage + half)),
                ),
                _ => then(c, situation.lose_condition(damage)),
            },
        )
    }

    /// The player and the (first) monster have attacked each other.
    fn after_attack(&mut self, origin: Origin, fight: &Fight, situation: Situation) -> f64 {
        if situation.is_dead() {
            return VALUE_OF_LOSING;
        }
        if situation.other_monster_condition != NONE {
            return self.be_attacked_by_other(origin, fight, situation);
        }
        if situation.monster_condition == 0 {
            return self.defeat_monster(situation, fight);
        }
        let monster = &fight.monsters[situation.monster_index as usize];
        if !monster.has_fire_breath {
            return self.end_round(origin, fight, situation);
        }
        self.average(
            0.5,
            &|c| c.end_round(origin, fight, situation.lose_condition(2)),
            &|c| c.end_round(origin, fight, situation),
        )
    }

    /// The second monster attacks at the same time and cannot be hit.
    fn be_attacked_by_other(&mut self, origin: Origin, fight: &Fight, situation: Situation) -> f64 {
        let other = &fight.monsters[1];
        let chances = round_chances(strength_in_fight(&situation, fight), i32::from(other.skill));
        let asked_in = Situation {
            monster_index: 1,
            monster_condition: situation.other_monster_condition,
            other_monster_condition: situation.monster_condition,
            ..situation
        };
        self.average(
            chances.be_hit,
            &|c| {
                c.be_hit(situation, other.damage, &asked_in, &|c, after| {
                    c.end_round(origin, fight, after)
                })
            },
            &|c| c.end_round(origin, fight, situation),
        )
    }

    /// At the end of a round, the player can escape if the story allows this.
    fn end_round(&mut self, origin: Origin, fight: &Fight, situation: Situation) -> f64 {
        if situation.is_dead() {
            return VALUE_OF_LOSING;
        }
        if !can_escape(&situation) {
            return self.next_round(origin, fight, situation);
        }
        self.choose(
            Question::Escape,
            &situation,
            &NO_OR_YES,
            &|c, choice| match choice {
                Choice::Yes => c.escape(situation, fight, &situation),
                _ => c.next_round(origin, fight, situation),
            },
        )
    }

    /// The player is wounded when escaping and can use luck to get less damage.
    fn escape(&mut self, situation: Situation, fight: &Fight, asked_in: &Situation) -> f64 {
        let (_, chapter) = fight.escape.expect("the player can escape");
        let flee = |c: &mut Self, after: Situation, damage: i8| {
            let after = after.lose_condition(damage).after_battle().go_to(chapter);
            c.enter(situation.chapter, after)
        };
        self.choose(
            Question::UseLuckWhenEscaping,
            asked_in,
            self.choices_to_use_luck_after_damage(&situation),
            &|c, choice| match choice {
                Choice::Yes => c.test_luck(
                    situation,
                    &|c, after| flee(c, after, DAMAGE_OF_ESCAPE_WHEN_LUCKY),
                    &|c, after| flee(c, after, DAMAGE_OF_ESCAPE_WHEN_UNLUCKY),
                ),
                _ => flee(c, situation, DAMAGE_OF_ESCAPE),
            },
        )
    }

    fn next_round(&mut self, origin: Origin, fight: &Fight, mut situation: Situation) -> f64 {
        if situation.monster_condition == 0 {
            // The first of two monsters is defeated: the other one is fought like any other
            let after = Situation {
                items: situation.items | fight.monsters[0].defeated,
                ..situation
            };
            return self.value(fight_monster(after, fight, 1));
        }
        for n_rounds in [
            &mut situation.n_rounds_until_escape,
            &mut situation.n_rounds_left_in_time,
        ] {
            if *n_rounds > 0 {
                *n_rounds -= 1;
            }
        }
        if self.recorder.is_none() && situation == origin {
            // Nothing has changed, see `fight_round`
            return 0.0;
        }
        self.value(situation)
    }

    fn defeat_monster(&mut self, mut situation: Situation, fight: &Fight) -> f64 {
        let index = situation.monster_index as usize;
        situation.items |= fight.monsters[index].defeated;
        if situation.n_rounds_left_in_time == 0 {
            let (_, chapter) = fight.max_rounds.expect("there is a maximum");
            return self.enter(situation.chapter, situation.after_battle().go_to(chapter));
        }
        if !fight.is_random_monster && index + 1 < fight.monsters.len() {
            return self.value(fight_monster(situation, fight, index + 1));
        }
        self.end_chapter(situation.after_battle())
    }
}

fn can_escape(situation: &Situation) -> bool {
    // Escaping has no use when the player dies anyway
    situation.n_rounds_until_escape == 0 && situation.condition > DAMAGE_OF_ESCAPE_WHEN_LUCKY
}

/// The chance that a round changes nothing at all.
fn chance_of_no_change(situation: &Situation, fight: &Fight, chance_of_nothing: f64) -> f64 {
    if situation.n_rounds_until_escape > 0 || situation.n_rounds_left_in_time > 0 {
        return 0.0;
    }
    if situation.other_monster_condition != NONE {
        let other_skill = i32::from(fight.monsters[1].skill);
        return chance_of_nothing
            * (1.0 - round_chances(strength_in_fight(situation, fight), other_skill).be_hit);
    }
    let monster = &fight.monsters[situation.monster_index as usize];
    if monster.has_fire_breath {
        chance_of_nothing * 0.5
    } else {
        chance_of_nothing
    }
}

fn start_fight(situation: Situation, fight: &Fight, index: usize) -> Situation {
    let mut started = fight_monster(situation, fight, index);
    if fight.is_at_same_time {
        started.other_monster_condition = fight.monsters[1].condition;
    }
    started
}

/// The first round of the fight with a monster.
fn fight_monster(situation: Situation, fight: &Fight, index: usize) -> Situation {
    Situation {
        phase: Phase::Fight,
        monster_index: index as i8,
        monster_condition: fight.monsters[index].condition,
        other_monster_condition: NONE,
        n_rounds_until_escape: fight.escape.map_or(NONE, |(n, _)| (n - 1).max(0)),
        n_rounds_left_in_time: fight.max_rounds.map_or(NONE, |(n, _)| n),
        ..situation
    }
}

/// An option is named after its next chapter. If other options go to the same chapter,
/// what is given up is added.
fn name_option(situation: &Situation, options: &[GameOption], option: &GameOption) -> Choice {
    let consequence = &option.consequence;
    let next_chapter = consequence.next_chapter;
    let n_options = options
        .iter()
        .filter(|other| {
            other.consequence.next_chapter == next_chapter && situation.satisfies(other.requirement)
        })
        .count();
    let given_up = if n_options == 1 {
        None
    } else if consequence.provisions < 0 {
        Some(GivenUp::Provisions)
    } else {
        assert!(
            consequence.items_to_remove != 0,
            "options that go to the same chapter must differ in what is given up"
        );
        let index = consequence.items_to_remove.trailing_zeros() as usize;
        Some(GivenUp::Item(index))
    };
    Choice::Option(next_chapter, given_up)
}

fn find_price(goods: &[(usize, i16)], item: usize) -> i16 {
    goods
        .iter()
        .find(|(index, _)| *index == item)
        .map(|&(_, price)| price)
        .expect("the item has a price")
}

fn remove(mut situation: Situation, items: Items) -> Situation {
    situation.items &= !items;
    situation
}

/// Do something for each outcome of a die.
fn throw_die(outcomes: &mut Vec<(f64, Situation)>, apply: impl Fn(&mut Situation, i8)) {
    *outcomes = outcomes
        .iter()
        .flat_map(|&(chance, situation)| {
            let apply = &apply;
            (1..=6).map(move |die| {
                let mut after = situation;
                apply(&mut after, die);
                (chance / 6.0, after)
            })
        })
        .collect();
}

/// The first part of a consequence, in the same order as in the computer game.
fn apply_before_condition(situation: &mut Situation, consequence: &Consequence, n_arrows: i8) {
    if consequence.next_chapter != 0 {
        *situation = situation.go_to(consequence.next_chapter);
    }
    match consequence.arrows {
        Arrows::None => {}
        Arrows::Random => situation.be_hit_by_arrows(n_arrows),
        Arrows::RemoveAll => situation.remove_arrows(),
    }
    situation.change_skill(consequence.skill);
    situation.change_gold(consequence.gold);
    situation.change_luck(consequence.luck);
    situation.change_provisions(consequence.provisions);
}

fn apply_items(situation: &mut Situation, consequence: &Consequence) {
    situation.items |= consequence.items_to_add;
    situation.items &= !consequence.items_to_remove;
}

fn apply_certain_loss(situation: &mut Situation, loss: Loss) {
    match loss {
        Loss::AllGold => situation.gold = 0,
        Loss::AllProvisions => situation.provisions = 0,
        Loss::RandomItemOrOneGold | Loss::TwoRandomItems => {
            unreachable!("this loss is random")
        }
    }
}

/// The potion that a player has, if any.
pub fn name_potion(items: Items) -> &'static str {
    use crate::game::{HEALTH_POTION, SKILL_POTION};
    match items & POTIONS {
        0 => "none",
        HEALTH_POTION => "health",
        SKILL_POTION => "skill",
        _ => "luck",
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

    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write_u128(&mut self, value: u128) {
        self.write_u64(value as u64);
        self.write_u64((value >> 64) as u64);
    }

    fn write_u16(&mut self, value: u16) {
        self.write_u64(u64::from(value));
    }

    fn write_i16(&mut self, value: i16) {
        self.write_u64(value as u64);
    }

    fn write_i8(&mut self, value: i8) {
        self.write_u64(value as u64);
    }

    fn write_isize(&mut self, value: isize) {
        self.write_u64(value as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Potion;
    use crate::game::{CHAINMAIL_COAT, SILVER_BROOCH, tests::parse};

    const NO_JUNCTION: usize = 0;

    fn character(condition: i32, skill: i32, luck: i32, potion: Potion) -> Character {
        Character {
            condition,
            skill,
            luck,
            potion,
        }
    }

    fn start(potion: Potion) -> Situation {
        Situation::at_start(&character(20, 6, 7, potion))
    }

    /// Without provisions and potion
    fn start_without_rest() -> Situation {
        let mut situation = start(Potion::Health);
        situation.provisions = 0;
        situation.items &= !POTIONS;
        situation
    }

    fn chance_of(chapters: &[(usize, &str)], situation: Situation) -> f64 {
        let game = parse(chapters).unwrap();
        Calculation::new(&game, NO_JUNCTION, LuckInFights::Allowed).chance(situation)
    }

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-10, "{a} is not {b}");
    }

    const LOST: (usize, &str) = (8, "@ game_lost");
    const WON: (usize, &str) = (9, "@ game_won");

    #[test]
    fn the_best_option_is_picked() {
        let game = [
            (1, "@ normal option A @ goto 8 option B @ goto 9"),
            LOST,
            WON,
        ];
        assert_eq!(chance_of(&game, start(Potion::Health)), 1.0);
    }

    #[test]
    fn an_option_needs_its_requirement() {
        let game = [
            (
                1,
                "@ normal change gold -28 option A @ if gold 30 goto 2 option B @ if gold 31 goto 9",
            ),
            (2, "@ normal option A @ if gold 3 goto 9 option B @ goto 8"),
            LOST,
            WON,
        ];
        assert_eq!(chance_of(&game, start(Potion::Health)), 0.0);
    }

    #[test]
    fn each_luck_test_costs_one_luck() {
        let game = [
            (1, "@ test_your_luck luck A @ goto 2 no_luck B @ goto 8"),
            (2, "@ test_your_luck luck A @ goto 9 no_luck B @ goto 8"),
            LOST,
            WON,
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
            (1, "@ test_your_skill skill A @ goto 9 no_skill B @ goto 8"),
            LOST,
            WON,
        ];
        // Skill is 9, of which 30 out of 36 outcomes are equal or less
        assert_close(chance_of(&game, start(Potion::Health)), 30.0 / 36.0);
        let mut situation = start(Potion::Health);
        situation.items |= CHAINMAIL_COAT;
        assert_close(chance_of(&game, situation), 35.0 / 36.0);
    }

    #[test]
    fn a_fight_without_luck_that_takes_one_hit() {
        let game = [(1, "@ fight monster rat 9 2 2 goto 9"), WON];
        let mut situation = start_without_rest();
        situation.luck = 0;
        situation.condition = 2;
        // Equal skills: the first hit decides
        assert_close(chance_of(&game, situation), 0.5);
        // The player can be hit once
        situation.condition = 4;
        assert_close(chance_of(&game, situation), 0.75);
        // With two monsters, the player must hit both
        let game = [
            (1, "@ fight monster rat 9 2 2 monster rat 9 2 2 goto 9"),
            WON,
        ];
        situation.condition = 2;
        assert_close(chance_of(&game, situation), 0.25);
        // The silver brooch restores one condition after the battle, not between monsters
        situation.items |= SILVER_BROOCH;
        assert_close(chance_of(&game, situation), 0.25);
    }

    #[test]
    fn luck_helps_in_a_fight() {
        let game = [(1, "@ fight monster rat 9 4 2 goto 9"), WON];
        let mut situation = start_without_rest();
        situation.condition = 1;
        situation.luck = 0;
        assert_close(chance_of(&game, situation), 0.25);
        // Always lucky once: the first hit does 4 points of damage
        situation.luck = 12;
        assert_close(chance_of(&game, situation), 0.5);
        // With 2 condition, using luck saves the player from being hit once
        situation.condition = 2;
        assert!(chance_of(&game, situation) > 0.5);
    }

    #[test]
    fn a_fight_must_be_won_in_time() {
        let game = [
            (1, "@ fight monster rat 9 2 2 max_rounds 1 8 goto 9"),
            LOST,
            WON,
        ];
        let mut situation = start_without_rest();
        situation.luck = 0;
        // The monster must be hit in the first round
        assert_close(chance_of(&game, situation), round_chances(9, 9).hit);
    }

    #[test]
    fn escaping_costs_condition() {
        // This monster cannot be defeated
        let game = [
            (1, "@ fight monster dragon 30 2 2 escape 0 9 goto 8"),
            LOST,
            WON,
        ];
        let mut situation = start_without_rest();
        situation.luck = 0;
        // Each round costs 2, escaping too
        situation.condition = 5;
        assert_close(chance_of(&game, situation), 1.0);
        situation.condition = 4;
        assert_close(chance_of(&game, situation), 0.0);
        // Lucky when escaping: this costs 1
        situation.luck = 12;
        assert_close(chance_of(&game, situation), 1.0);
    }

    #[test]
    fn the_pill_is_poisonous_for_one_in_six() {
        let game = [(1, "@ play_pill goto 9"), WON];
        assert_close(chance_of(&game, start(Potion::Health)), 5.0 / 6.0);
    }

    #[test]
    fn a_random_item_is_lost() {
        let end = (
            2,
            "@ normal option A @ if has shield goto 9 option B @ goto 8",
        );
        // The player has a shield, a sword and a potion
        let game = [
            (1, "@ normal change remove two_random_items goto 2"),
            end,
            LOST,
            WON,
        ];
        assert_close(chance_of(&game, start(Potion::Health)), 1.0 / 3.0);
        let game = [
            (1, "@ normal change remove random_item_or_one_gold goto 2"),
            end,
            LOST,
            WON,
        ];
        assert_close(chance_of(&game, start(Potion::Health)), 5.0 / 6.0);
    }

    #[test]
    fn the_player_can_go_back_in_a_loop() {
        // The key is at the other end of the corridor
        let game = [
            (
                1,
                "@ normal option A @ goto 2 option B @ if has key goto 9 option C @ goto 8",
            ),
            (
                2,
                "@ normal option A @ goto 1 option B @ if has_not key change add key goto 2",
            ),
            LOST,
            WON,
        ];
        assert_close(chance_of(&game, start(Potion::Health)), 1.0);
    }

    #[test]
    fn a_loop_with_chances_is_calculated_until_it_does_not_change() {
        // Each round: 1/6 to win, 1/6 to lose, else try again
        let game = [
            (1, "@ play_pill goto 2"),
            (2, "@ normal option A @ goto 1 option B @ goto 3"),
            (3, "@ test_your_skill skill A @ goto 9 no_skill B @ goto 2"),
            WON,
        ];
        assert_close(chance_of(&game, start(Potion::Health)), 5.0 / 6.0);
    }

    #[test]
    fn the_best_choices_never_walk_in_circles() {
        // All is lost already. Hence, all choices are equally good
        let game = parse(&[
            (1, "@ normal option A @ goto 2 option B @ goto 3"),
            (2, "@ normal option A @ goto 1 option B @ goto 3"),
            (3, "@ normal option A @ goto 2 option B @ goto 8"),
            LOST,
        ])
        .unwrap();
        let mut calculation = Calculation::new(&game, NO_JUNCTION, LuckInFights::Allowed);
        let choices = calculation.record(&character(20, 6, 7, Potion::Health));
        let picked: Vec<Choice> = choices.iter().map(|c| c.choice).collect();
        assert_eq!(picked, [Choice::Option(3, None), Choice::Option(8, None)]);
    }

    #[test]
    fn a_street_can_be_enforced() {
        let game = parse(&[
            (1, "@ normal goto 74"),
            (74, "@ normal option A @ goto 8 option B @ goto 9"),
            LOST,
            WON,
        ])
        .unwrap();
        let mut calculation = Calculation::new(&game, 74, LuckInFights::Allowed);
        let character = character(20, 6, 7, Potion::Skill);
        assert_eq!(calculation.chance_to_win(&character, None), 1.0);
        assert_eq!(calculation.chance_to_win(&character, Some(8)), 0.0);
        assert_eq!(calculation.chance_to_win(&character, Some(9)), 1.0);
        assert!(calculation.count_situations() > 0);
        calculation.forget_situations();
        assert_eq!(calculation.count_situations(), 0);
    }
}
