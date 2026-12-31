# Methods

## Two phases

This paper is written in two phases.
In the first phase, the experiment is run on a subset of the full game,
with the goal to establish confidence in the method.
The first phase finishes when the analysis is shown to produce
insightful figures and conclusions on a subset of the problem.
In the second phase, the experiment is prepared for the full game.
In that phase, the introduction, hypotheses and methods do not change,
except for deviations that are described as such.

This paper is not a preregistration. Instead, it intends to be transparent:
[the discussion](discussion.md#knowledge-of-the-data) describes
what the author knew beforehand,
and the version history shows when, and by whom, each part was written.

## Book to digital conversion

To allow the game to be solved by a computer, it has been converted
to a computer game that can be obtained from
[the 'City of Thieves' website](https://richelbilderbeek.github.io/city_of_thieves/).

The website of the game shows some helpful info:

- [a graph that shows how all chapters are connected](https://richelbilderbeek.github.io/city_of_thieves/misc/graph/),
  which gives a first impression on the complexity of the game
- [a solution of the game](https://richelbilderbeek.github.io/city_of_thieves/misc/solution/),
  which is only 'a solution', not the best solution.

## Approach

The approach is as follows:

- Step 1: Define the subset of the problem
- Step 2: Simplify the problem to work on
- Step 3: Establishing personas
- Step 4: Establish a mathematical notation for solving the problem
- Step 5: Solve the problem for a subset of the game
- Step 6: Write down those results and refine these
- Step 7: Repeat for the full game

## Step 1: Define the subset of the problem

Instead of using the full game,
a useful subset has to be chosen,
of sufficient complexity.
To be able to determine if a choice is viable and useful (see next step),
this subset has to include the final fight.
As a starting point, chapter 201 is chosen,
which is the moment when the player
has left the City of Thieves
and travels to the Tower of Zanbar Bone.

In the game's given solution, 23 out of 116 chapters are in this subset,
i.e. the problem is reduced to around 20% of the full game.

It is assumed that the player can have any starting condition at chapter 201,
i.e. each combination of condition, skill, luck and potion that a character can start the game with.
There are 11 different values for condition, 6 for skill, 6 for luck and
3 different potions, resulting in 1188 characters.
The condition, skill and luck are still at their initial values
and the potion has not been used yet.
The player has all the items that its persona (see step 3) has pursued.
The amount of gold is irrelevant, as gold is not used anymore from chapter 201.
The player has 10 provisions, which is the number at the start of the game.

With this subset, `H_1`, `H_2`, `H_4` and `H_5` can be tested.
`H_3` cannot, as the three streets come before chapter 201:
it can only be tested on the full game.

## Step 2: Simplify the problem to work on

The goal of this step is to simplify solving the game,
from a situation where all choices are considered,
to a situation where only viable and useful choices
are considered.

Simplifying the problem from 422 chapters to only those chapters
that are reached by viable and useful choices
makes it easier for a human to verify the results.
At the start of the experiment, it is unknown how many chapters these are.
A **viable choice** is defined as a choice after which
the game can still be won, where an inviable choice
means that there is no chance of winning the game anymore
(e.g. skipping an essential item).
A **useful choice** is defined as a choice that is needed to win the game,
or that can help increase the chance to win it,
where a useless choice only reduces this chance (e.g. going
into a house where only negative things occur) or has no effect.
For example, going to the mummy is a useful choice:
the player can die there, yet it is needed to win the game.

The game has many routes that no sensible player would take.
Before the chance to win is calculated, these routes are removed,
so that a simpler problem remains. More details are described
at [Step 2 in detail](methods_step_2_details.md)

The solution given at the game's website uses 116 chapters.
It is assumed that the persona of that solution only makes useful choices.
Hence, this is the lower bound of the number of chapters
that are reached by viable and useful choices.
I estimate this number to be 200 for the full game.

For the subset of this problem, the solution uses 23 chapters,
where I estimate this number to be 30.
I made this estimate before seeing the result, which is that
[41 chapters remain](simplified_tower.md).

The simplification of the graph is done by an AI,
after which this is verified by a human.
In this phase of the experiment,
this is performed on a subset of the problem.


## Step 3: Establishing personas

The goal of this step is to simplify solving the game,
from a Monte-Carlo problem in which a player takes random actions,
to a situation where individual events are solved numerically.
To do so, I establish a set of personas, which are players
that follow a (useful) strategy that is determined
before the game even starts.

A **strategy** is a set of (useful) choices
that are decided at the start of the game.
Each strategy is about one part of the game,
such as how to deal with a certain monster,
and has multiple options.
An example is to fight a monster for its (useful) loot or to skip it.
The options of a strategy are mutually exclusive:
a player picks exactly one of these
and sticks to it.
Due to this mutual exclusive nature of strategies, a strategy can include
multiple choices, e.g. a third way to deal with the monster by buying an
item. 
Strategies are independent: each option of one strategy
can be combined with each option of the other strategies.

There are also strategies for choices that return during the whole game:

- The eating strategy: when to eat provisions
- The potion strategy: when to drink the potion
- The luck strategy: when to use luck in fights

The eating strategy has one option: keep full health.
At the start of each chapter, the player eats a provision as soon as no food is wasted,
i.e. when at least 4 condition is lost, as a provision restores 4 condition.
The author assumes that this is the best option: a higher condition is never a disadvantage
and each provision still restores the full 4 condition.
There are two exceptions, in which eating later could be better.
First, when the player is healed in another way soon after,
part of that healing can be wasted, as the condition cannot exceed its initial value.
Second, at some places, provisions can be used as a payment.

The potion strategy has one option per potion, as each potion restores something else.
At the start of a chapter, the player drinks:

- The health potion: when the provisions are finished and the condition is 10 or less
- The skill potion: as soon as any skill is lost
- The luck potion: just before the last test of luck, at the end of the game
  ([chapter 203](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/203.txt)). It then restores all luck that was lost, plus 1,
  for the test for which the luck is saved

The author assumes that these are the best moments, as this is how he would play.
If these are not, a potion can seem worse than it is,
which influences the answer to `H_2`.

The luck strategy has one option: never use luck in fights.
Each use of luck decreases luck by 1, where the player needs to be lucky
at the end of the game ([chapter 203](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/203.txt)): when the player is unlucky,
Zanbar Bone wins. The author assumes that this is the best option.
A disadvantage is that using luck can prevent the player from dying in an earlier fight.
For example, in the example game with two fights, in which luck is not needed afterwards,
never using luck decreases the average chance to win from at least 91.9% to 86.1%
(see the [supplementary materials](supplementary_materials.md#example-game-with-two-fights)).

A strategy may include the use of a certain potion. For example,
with a luck potion, it may pay off to accept extra tests of luck.
The same for a health potion (e.g. accept an extra fight)
or a skill potion (e.g. accept one extra event that reduces skill).
All personas are calculated for all three potions.
Hence, an option that only pays off with a certain potion is found by itself.

A strategy can include visiting events with randomness.
For each outcome after which an option cannot be followed anymore,
it has a backup strategy, that is decided at the start of the game too.
This backup is another option of the same strategy.
There are three such events:

- In [chapter 148](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/148.txt), each player loses
  either 1 gold or one random item. This event cannot be avoided
- In [chapter 168](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/168.txt), a player can play a ball game.
  A player that wins it gets gold, condition and items.
  A player that loses it, loses two random items
- In [chapter 229](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/229.txt), a player can attack a silversmith.
  A lucky player can rob the shop. An unlucky player loses all silver items

A **persona** is a collection of strategies: it has one option for each strategy.
Hence, the number of personas is the product of the number of options per strategy.

The chance to win is calculated for each persona.
The best persona is the one with the highest chance to win.

As a persona sticks to its strategies, its chance to win can be lower than that of a player
that decides again at each place. For example, a persona that is badly hurt by one monster
cannot decide to skip the next one, when its strategy is to fight both.
Personas are used, as these help to draw conclusions:
a persona can be described in a few words,
where the best choice at each place depends on the exact situation.

This part of the method asks an AI to establish the set of personas
on part of the problem.

## Step 4: Establish a mathematical notation for solving the problem

The goal of this step is to establish a notation
to combine numerically solved events.

For each persona, it can be deduced which chance events occur,
which will be mostly monster fights.
For example, in the game's example solution, these are all
the chance events:

- 431: Fight a random monster
- 217: Two moon dogs
- 385: Three skeletons
- 203: Test luck

Each of these chance events has an outcome that can be numerically solved.

For example, for the event at chapter 217, this is the outcome
for a player with a skill of 9 and a condition of 20:

```text
start_skill,start_condition,p,end_skill,end_condition
9,20,0.6194902916861252,9,0
9,20,0.0795081330903975,9,2
9,20,0.07510612618589244,9,4
9,20,0.06708790208887683,9,6
9,20,0.055998961699158294,9,8
9,20,0.0429797124293617,9,10
9,20,0.029640305868020213,9,12
9,20,0.017737267112915175,9,14
9,20,0.008695079035500496,9,16
9,20,0.0031296419799224204,9,18
9,20,0.0006265788238292896,9,20
```

These results are created by running `calculate_outcome.rs 9 9 2 10 7 2`.
`calculate_outcome.rs` is a Rust program that takes 3, 6 or 9 arguments,
for calculating the outcome of 1, 2 or 3 monsters.
It calculates the chance `p` of each outcome, for each skill (from 1 to 19)
and condition (from 1 to 24) that a player can have.
A player that has lost has a condition of 0 at the end.
Luck is not shown, as it is never used in fights.
What adds to the attack strength only, does the same in a fight as skill:
for example, for the 1 additional attack strength of the unicorn shield,
the outcome is that of a player with 1 more skill.
In this example,
the player fights a first moon dog with
skill 9, condition 9 and attack damage 2,
and then a second moon dog with
skill 10, condition 7 and attack damage 2.
The full results can be found in
[Appendix A](supplementary_materials.md#appendix-a-outcome-of-the-fight-against-the-two-moon-dogs).

At chapter 431, the player fights one of six monsters, which is picked at random.
Hence, the outcome of that event is the average over the outcomes of these six fights.

With this algorithm, for any given state of the player,
we can calculate the
outcome state of fighting any monster. We can do that for each event.
We can then string together all events to get a distribution of outcomes.
In between events, there is the option to eat provisions or to use potions,
which is part of a persona.

STOP HERE.

## Step 5: Solve the problem for a subset of the game

DO NOT DO SO YET.

With all personas and solved events, we can now determine
the chance of each initial state (i.e. the starting skill and condition
and luck) to survive the game.

## Step 6: Write down those results and refine these

DO NOT DO SO YET.


## Step 7: Repeat for the full game

DO NOT DO SO YET.

## Inference

Per character, `p_win` is the chance to win the game of the best persona.
It is used to answer `H_1` and `H_2`.
For `H_3`, this is done per street: `p_clock_street`, `p_key_street` and `p_market_street`
are the chances to win of the best persona that takes that street.
For `H_4` and `H_5`, the chance to win of each persona is used,
for the 3 characters with the maximum initial statistics:
a condition of 24, a skill of 12 (including the sword and shield) and a luck of 12,
with each of the 3 potions.

No data is excluded.

All chances to win are calculated, instead of estimated from a sample.
Hence, no statistical tests are needed to answer the hypotheses.
Two chances are called equal if these differ by less than 10^-6.
This value is picked, as it is bigger than the error of the calculation
and far smaller than any difference that matters to a player.

For `H_1` (the dice rolls at the start of the game do not influence the
chance of winning the game, when the game is played optimally),
the characters are separated into 3 groups, 1 per initially chosen potion.
Each group has 396 characters.
If all values of `p_win` in a group are equal, `H_1` is accepted for that potion,
else it is rejected. This results in 3 verdicts.

For `H_2` (the potion picked at the start of the game does not influence the
chance of winning the game, when the game is played optimally),
the characters are separated into 396 groups, 1 per result of the dice rolls.
Each group has 3 characters, 1 per potion.
If the values of `p_win` are equal within each group, `H_2` is accepted,
else it is rejected.

For `H_3` (it does not matter which of the three streets is picked at the
initial junction for the chance of winning the game,
when the game is played optimally),
the values of `p_clock_street`, `p_key_street` and `p_market_street` are compared.
If these three are equal for each character, `H_3` is accepted,
else it is rejected.

For `H_4` (if the player has the maximum initial statistics
and follows a useful strategy, provisions do not matter),
the chance to win is calculated with the initial 10 provisions and with an unlimited number of these,
for each persona and each of these 3 characters.
If these two chances are equal for each of these, the player always has enough provisions
and `H_4` is accepted, else it is rejected.

For `H_5` (if the player has the maximum initial statistics
and follows a useful strategy, the choice of potion does not matter),
the chances to win of these 3 characters are compared.
If these three are equal for each persona, `H_5` is accepted,
else it is rejected.

A rejected hypothesis does not tell if a difference matters to a player.
Therefore, the sizes of the differences are reported as well:

 * for `H_1`: the lowest and highest chance to win, and the characters with these
 * for `H_2`: per potion, the average chance to win,
   weighted by the chance of each result of the dice rolls
 * for `H_3`: per street, the average chance to win when picking the best potion,
   weighted by the chance of each result of the dice rolls
 * for `H_4`: the biggest difference in the chance to win with 10 and with unlimited provisions
 * for `H_5`: the biggest difference in the chance to win between two potions

The lowest chance to win shows if any player, 'no matter how weak on
initial dice rolls', is indeed 'able to get through fairly easily'.
