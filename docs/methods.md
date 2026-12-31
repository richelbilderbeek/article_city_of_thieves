# Methods

## Two phases

This paper is written in two phases.
In the first phase, the experiment is run on a subset of the full game,
with the goal to establish confidence in the method.
The first phase finishes when confidence in the method
has been established.
In the second phase, the experiment is prepared for the full game.
In that phase, the introduction, hypotheses and methods do not change,
except for deviations that are described as such.

## Disabled parts

Some parts of these methods are disabled until further notice:
the author will first decide what needs to be calculated,
as he finds the current calculation too brute force.
Until then, no chances to win are calculated and no games are simulated.
Table D1 shows which parts are disabled:

Part                                                       |Status
-----------------------------------------------------------|--------------------------------------------
[Past approach](#past-approach), including the calculation |Disabled
[Example games](#example-games)                            |Disabled, the results so far are kept
[Test games](#test-games)                                  |Disabled, the results so far are kept
[Simplifying the problem](#simplifying-the-problem)        |In use, except for calculating chances to win
[Measurements](#measurements) and [Inference](#inference)  |Not used yet
[Controls](#controls), including the simulation            |Disabled
[Software](#software)                                      |Disabled
[Stopping rule](#stopping-rule)                            |Disabled

> Table D1: the parts of the methods that are disabled until further notice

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
To be able to determine if a chapter is viable and useful (see next step),
this subset has to include the final fight.
As a starting point, chapter 201 is chosen,
which is the moment when the player
has left the City of Thieves
and travels to the Tower of Zanbar Bone.

In the game's given solution, 23 out of 116 chapters are in this subset,
i.e. the problem is reduced to around 20% of the full game.

## Step 2: Simplify the problem to work on

The goal of this step is to simplify solving the game,
from a situation where all chapters and actions are considered,
to a situations where only viable and useful chapters
are considered. 

Simplifying the problem from 422 chapters to all viable and useful
chapters makes it easier for a human to verify the results.
At the start of the experiment, it is unknown how many
chapters are viable and useful.
A **viable chapter** is defined as a chapter that
has the *potential* of winning the game, where inviable chapter
means that there is no chance of winning the game (e.g. when just having
skipped taking an essential item).
A **useful chapter** is defined as a chapter that helps increase the chances
to win the game, where useless chapters only reduce this chance (e.g. going
into a house where only negative things occur).

The game has many routes that no sensible player would take.
Before the chance to win is calculated, these routes are removed,
so that a simpler problem remains. More details are described
at [Step 2 in detail](methods_step_2_details.md)

The solution given at the
game's website uses 116 chapters, which is the lower bound of the
number of viable and useful chapters.
I estimate the game to have 200 viable and useful chapters.

For the subset of this problem, these are 23
chapters, where I estimate it to have 30
viable and useful chapters.

The simplication of the graph is done by an AI,
after which this is verified by a human.
In this phase of the experiment,
this is performed on a subset of the problem.


## Step 3: Establishing personas

The goal of this step is to simplify solving the game,
from a Monte-Carlo problem in which a player takes random actions,
to a situations where individual events are solved numerically.
To do so, I establish a set of personas, which are players
that follow a (useful) strategy that is determined
before the game even start. 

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
never using luck decreases the average chance to win from at least 91.9% to 86.1%.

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

This part of the method asks as an AI to estiblish the set of personas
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

For example, for the event at chapter 217, this is the outcome:

```text
skill_start, condition_start, luck_start, chance, skill_end, condition_end, luck_end
[Entries here]
```

This results is created by running `calculate_outcome.py 9 9 2 10 7 2`.
`calculate_outcome.py` is a Python scripts that takes 3, 6 or 9 arguments,
for calculation the outcome of 1, 2 or 3 monsters. In this example,
the player fights a first moon dog with
skill 9, condition 9 and attack damage 2,
and then a second moon dog with
skill 10, condition 7 and attack damage 2.
The full results can be found in Appendix A.

With this algorithm, for any given state of the player,
we can calculate the
outcome state of fighting any monster. We can do that for each event.
We can then string together all events to get a distribution of outcomes.
In between event, there is the option to eat provisions or to use potions,
which is part of a persona.

STOP HERE.

## Step 5: Solve the problem for a subset of the game

DO NOT DO SO YET.

With all personas and solved events, we can now determine
the chance of each initial state (i.e. the starting skill and condition
and luck) to survice the game.

## Step 6: Write down those results and refine these

DO NOT DO SO YET.


## Step 7: Repeat for the full game

DO NOT DO SO YET.

## Past approach

> Disabled until further notice, see [Disabled parts](#disabled-parts)

To conclude how to play the game optimally,
I calculate the chance to win the game exactly,
when each choice made is the best one,
where these choices are decided at the start of the game as a [persona](#personas).

This calculation uses dynamic programming `[Bellman, 1957]`:
it starts at the end of the game,
where it is known if the game is won or lost,
and works backwards to the start of the game.
I use a calculation, instead of training a computer by letting it play,
as a calculation results in the true chance to win the game,
where training a computer results in an estimate.

As a control, a computer plays the game using the choices
that were calculated to be the best.
It should win the game as often as was calculated.

### Situations

A situation is all the information
that determines what can still happen in the game:

 * the chapter
 * the current and initial condition, skill and luck
 * the amount of gold
 * the number of provisions
 * the items, including the potion

The chapter alone is not enough. For example,
a player at the final fight can only win when having the essential items.

### Calculating the chance to win

The chance to win the game is calculated for each situation:

 * If the game is won, the chance to win is 1.0
 * If the player has died or has lost the game, the chance to win is 0.0
 * If the player has a choice, the chance to win is that of the best choice.
   When this choice is part of a [strategy](#strategies), it is decided at the start of the game
 * If dice are rolled, the chance to win is the average of the
   chances to win after each outcome, weighted by the chance of that outcome

The player can also choose when to eat provisions, when to drink the potion and
when to use luck in a fight, at all moments that the game allows this.
For the example games and test games, the best moments are calculated.
For the actual game, there is a [strategy](#strategies) for each of these.

Choices that make it impossible to win, such as skipping an essential item,
get a chance to win of 0.0. Hence, the results are the same when these are
[ignored beforehand](#simplifying-the-problem).

### Fights

A fight consists of rounds.
In each round, both the player and the monster roll two dice.
The one with the highest sum of dice and skill hits the other.
Because there are only 36 times 36 equally likely outcomes per round,
the chances to hit, to be hit and that nothing happens are known exactly.
After each round, there is a new situation,
for which the chance to win is calculated in the same way.

### Loops

The story nearly always goes forwards.
The graph of the game has six small groups of chapters
in which a player can return to an earlier chapter.
Within such a group, there is no last chapter to start the calculation from.
Instead, all chances to win within the group start at 0.0
and are calculated repeatedly,
until none of these changes by more than 10^-9.
This value is picked, as it is far smaller than
any difference that matters to a player.

### Example games

> Disabled until further notice, see [Disabled parts](#disabled-parts)

The methods are tested on four example games, before these are used on
the actual game. The example games are simple enough to reason about,
where they follow the same rules as the actual game:
these have the same 1188 characters, dice rolls, provisions, potions and
use of luck. Figure E1 shows these games:

![Graphs of the four example games](example_games.png)

> Figure E1: the four example games.
> Nodes denote the chapters, where red denotes a fight and blue denotes a luck test.
> Edges denote the actions.

 * No danger: each street results in winning the game
 * Luck test: each street results in the same luck test.
   The game is won when lucky and lost when unlucky
 * Two fights: each street results in the same two fights,
   each against a monster with a skill of 8 and a condition of 10.
   Between the fights, the player can eat provisions and drink the potion
 * Different streets: an essential item is needed to win the game.
   Clock Street gives this item for free,
   Key Street gives it, after which there are the same two fights as in the
   game above, and Market Street does not give it

As an illustration, Table M1 shows the chances to win of the game with different
streets, calculated from the end to the start:

Situation                           |Chance to win
------------------------------------|----------------------------------
Final choice, with essential item   |1.0
Final choice, without essential item|0.0
Clock Street                        |1.0
Key Street                          |The chance to win both fights
Market Street                       |0.0
First junction                      |That of the best street, i.e. 1.0

> Table M1: chance to win per situation of the example game with different streets

The results of the example games are shown in the same way as
those of the actual game, i.e. with the same figures, tables and verdicts.
Tables E1 and E2 show what these look like:

Game             |Potion         |Lowest|Highest    |Average|`H_1`   |`H_2`
-----------------|---------------|------|-----------|-------|--------|--------
No danger        |Each           |100%  |100%       |100%   |Accepted|Accepted
Luck test        |Health or skill|58.3% |100%       |83.8%  |Rejected|Rejected
Luck test        |Luck           |72.2% |100%       |90.7%  |Rejected|Rejected
Two fights       |Health or skill|23.7% |Nearly 100%|91.9%  |Rejected|Rejected
Two fights       |Luck           |29.5% |Nearly 100%|93.8%  |Rejected|Rejected
Different streets|Each           |100%  |100%       |100%   |Accepted|Accepted

> Table E1: the expected lowest, highest and average chance to win per potion,
> with the verdicts on `H_1` and `H_2`

Game             |Clock Street|Key Street|Market Street|`H_3`
-----------------|------------|----------|-------------|--------
No danger        |100%        |100%      |100%         |Accepted
Luck test        |90.7%       |90.7%     |90.7%        |Accepted
Two fights       |93.8%       |93.8%     |93.8%        |Accepted
Different streets|100%        |93.8%     |0%           |Rejected

> Table E2: the expected average chance to win per street,
> when picking the best potion, with the verdict on `H_3`

These results can be reasoned about:

 * Luck test: the character with the least luck has a luck of 7.
   Of the 36 outcomes of two dice, 21 are 7 or less,
   which results in a chance to win of 21 / 36 = 58.3%.
   The luck potion adds one point of luck: of the 36 outcomes, 26 are 8 or less,
   which results in a chance to win of 26 / 36 = 72.2%.
   Skill and condition do not matter
 * Two fights: a higher condition, skill or luck never decreases the chance to win.
   The health and skill potion result in the same chance to win:
   the health potion is not needed, as there are enough provisions to
   restore all condition between the fights,
   and the skill potion has no use, as no skill is lost
 * Different streets: Clock Street is always the best street.
   For the strongest characters, however, Key Street is called equally good:
   these characters win both fights so often, that the difference in chance
   is less than 10^-6

In the figure that shows the chance to win per character (as Figure 1),
all characters have the same color for the games with no danger and with
different streets, where there is a gradient for the other two.
In the figure that shows the best street per character (as Figure 2),
all streets are equally good, except for the game with different streets,
where characters have the color of Clock Street,
or that of two equally good streets for the strongest characters.
All these figures and tables are shown at
[the results of the example games](example_games_results.md).

The values in Tables E1 and E2 are calculated by a separate and simpler script,
`scripts/calculate_example_games.py`, that can only calculate these example games.

The computer game has also played these example games,
100,000 times per character, using the choices that were calculated to be the best.
As shown in [Table E3](example_games_results.md#simulation),
the fraction of games won matches the calculated chance to win
for each of the 1188 characters of each example game.

### Test games

> Disabled until further notice, see [Disabled parts](#disabled-parts)

The example games do not use all rules of the actual game.
These other rules are tested on four other made-up games,
that have between 9 and 15 chapters:

 * Equipment: a shop with items that change skill, luck or attack strength,
   giving away an item, losing items, a test of skill,
   escaping from two monsters and fighting three monsters one by one
 * Fights: a random monster, two monsters at the same time, fire breath,
   a lower attack strength and a fight that must be won in time
 * Shops and games: a shop, a pawn shop, the games of chance,
   arrows and the random loss of items
 * Walking back: chapters that can be visited multiple times,
   escaping from a monster and fighting it again later,
   and collecting the items to defeat a monster

The games 'Fights' and 'Shops and games' come with the computer game,
which has a separate script that calculates the chance to win of one character.
The program calculates the same chance to win for both games.

These games are too complex to reason about.
Hence, only the simulation is used as a control,
for 108 of the 1188 characters, as these games have many more situations.
As shown in [Table E4](example_games_results.md#test-games),
the fraction of games won matches the calculated chance to win
for each of these characters.

## Simplifying the problem


### Use of an AI

An AI is asked which choices can be ignored according to these rules.
Its answer is a graph with all routes that remain.

To test if the AI understands the rules, it is first asked to do so for
the last part of the game only: the tower, which starts at chapter 201.
This is done before the first phase of this paper is finished,
as it calculates no chance to win.
The result is [the simplified tower](simplified_tower.md).
The AI has not been asked to simplify the full game yet.

An AI can make mistakes. Therefore, there are two checks:

- The AI gives a reason for each choice that is ignored,
  and the author checks each of these reasons
- The example games and test games are simplified in the same way.
  Their chances to win must be the same with and without the simplification

An AI can also give a different answer each time.
Therefore, the name and version of the AI, the exact question and the full answer
are published, and the calculation uses the graph of that answer.

## Measurements

The calculation is done for each possible character,
i.e. each combination of condition, skill, luck and initial potion.
There are 11 different values for condition, 6 for skill, 6 for luck and
3 different potions, resulting in 1188 characters.

Per character, the variables in Table M2 are measured:

Variable         |Description
-----------------|--------------------------------------------------------
`p_win`          |Chance to win the game
`p_clock_street` |Chance to win the game when always taking Clock Street
`p_key_street`   |Chance to win the game when always taking Key Street
`p_market_street`|Chance to win the game when always taking Market Street

> Table M2: the variables that are measured per character

The first variable is used to answer `H_1` and `H_2`.
The other three variables are used to answer `H_3`.
For these, the other two streets are removed from the first junction,
after which all other choices are again the best ones.

No data is excluded.

## Inference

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

A rejected hypothesis does not tell if a difference matters to a player.
Therefore, the sizes of the differences are reported as well:

 * for `H_1`: the lowest and highest chance to win, and the characters with these
 * for `H_2`: per potion, the average chance to win,
   weighted by the chance of each result of the dice rolls
 * for `H_3`: per street, the average chance to win when picking the best potion,
   weighted by the chance of each result of the dice rolls

The lowest chance to win shows if any player, 'no matter how weak on
initial dice rolls', is indeed 'able to get through fairly easily'.

## Controls

> Disabled until further notice, see [Disabled parts](#disabled-parts)

There are four controls:

 * Example games: the results are those of Tables E1 and E2
 * Final choice: at the final choice of the game, the chance to win
   is 1.0 for the correct choice and 0.0 for both wrong choices
 * Getting into the city: the best route into the city is the one that
   gives a reward without a fight. See Supplementary materials chapter
   'Getting into the city' for this optimal route
 * Simulation: the computer game is played 100,000 times per character,
   using the choices that were calculated to be the best.
   The fraction of games won matches the calculated chance to win

For the simulation, 100,000 games are played,
as the standard error of the fraction of games won is then at most 0.0016.
Each character has its own random number generator seed,
which is the index of that character, from 1 to and including 1188.

Per character, an exact binomial test determines if the fraction of games won
differs from the calculated chance to win.
This test is suitable, as the games are independent
and each of these has the same chance to be won.
The type 1 error level (aka `alpha`) is 0.01, which is strict enough for a control.
A Bonferroni correction is used to control for multiple testing,
resulting in a corrected alpha value of 0.01 / 1188 = 0.0000084.
For the test games, which are played by 108 characters, this is 0.01 / 108 = 0.000093.

If a control fails, for example when the calculation and the simulation disagree,
there is an error in the calculation or in the computer game.
In that case, no hypothesis is answered.
Instead, the error is fixed, everything is calculated again and
the error is described in the article.

## Software

> Disabled until further notice, see [Disabled parts](#disabled-parts)

The calculation is done by a program written in Rust, version 1.100.1.
This language is picked, as it is fast and safe,
and as it allows the version of the language and all packages to be fixed.
The program uses no packages.
Its code is in the same repository as this paper, in the folder `calculation`.

The program does the following:

 * It reads the chapter files of a game. These have the same format as those
   of the computer game, so that the actual game and the example games are
   read in the same way.
   If a chapter uses something that the program does not support, it stops with an error
 * It calculates the chance to win for each of the 1188 characters:
   once without restrictions and once per street.
   It starts at the first chapter and, before it calculates the chance to win
   of a situation, it calculates those of all situations that can come next.
   Each chance to win is stored, so that each situation is calculated only once.
   In this way, only situations that can happen are calculated,
   where the results are the same as when working backwards from the end.
   Some situations can return to themselves, for example,
   when the player can walk back to an earlier chapter.
   The chances to win of these situations are calculated repeatedly,
   starting at zero, until these do not change anymore
 * It ignores what cannot matter anymore, such as an item that is not used
   in any of the chapters that can still be reached.
   This reduces the number of situations, without changing the results
 * It saves three comma-separated files: the measurements per character,
   the results per potion and the results per street, including the verdicts

The figures and tables are created from these files by scripts written in R,
version 4.3.3 `[R Core Team, 2024]`, using the package ggplot2,
version 3.4.4 `[Wickham, 2016]`. These are the versions that come with the
operating system Ubuntu 24.04. The scripts are in the folder `figures`.
The colors of the figures can be read by the colorblind.

The Rust program does not use any code of the computer game, which is written in C++.
If it did, an error in that code would be in both the
calculation and the simulation, and the simulation would not detect it.

For the simulation, the Rust program saves the best choice
for each situation that can happen when making the best choices.
The console version of the computer game plays the games using these choices.
If a situation is not in that file, it stops with an error, so that it never guesses.
The version of the computer game that is used is version 1.11 `[Bilderbeek, 2026]`,
which is commit `eb2cd94` of
<https://github.com/richelbilderbeek/city_of_thieves>.

Each rule of the game is tested by itself, such as eating provisions,
using luck in a fight and picking the best option.
Additionally, the program is tested on the four example games,
where its results are those of Tables E1 and E2, and on the four test games.
For the game with two fights, the chances to win of all 1188 characters
were compared to those of the separate script, which differed by less than 10^-8.
These tests, and those of the R scripts,
can be run by GitHub Actions, which only does so when started by hand.
The results of the example games and test games, including the figures and tables,
can be reproduced by running `scripts/run_example_games.sh`.

The Rust program and the simulation refuse to run on the actual game
until the first phase of this paper is finished.
Before that, the Rust program only checks if it can read all chapters
of the actual game, which calculates nothing.

## Data and license

All data are public:

- The chapters of the actual game are in the folder `Files` of
  the computer game, version 1.11 `[Bilderbeek, 2026]`
- The chapters of the example games and the test games are in the folders
  `calculation/example_games` and `calculation/test_games`
- The results of the example games and the test games are in the folder
  `calculation/results`, as comma-separated files
- The results of the actual game will be in the folder
  `calculation/results/city_of_thieves`, in the second phase of this paper
- The choices of the simplified last part of the game are in the file
  `simplification/tower_choices.csv`

Except for the chapters of the actual game, these are in the same repository as this paper,
which is <https://github.com/richelbilderbeek/article_city_of_thieves>.
Each release of this repository is archived at Zenodo,
at <https://doi.org/10.5281/zenodo.25723064>.

The code and data of this paper and the computer game have
the GNU General Public License, version 3.
This license allows anybody to use, change and share these,
as long as this is done under the same license.
This license does not cover the original book `[Livingstone, 1983]`.

## Stopping rule

> Disabled until further notice, see [Disabled parts](#disabled-parts)

The calculation is done when all situations have a chance to win.
If the calculation takes more than 10 days of run-time,
or if it needs more memory than the computer has,
it is stopped and done again without the use of luck in fights,
as this reduces the number of situations.
In that case, this is described as a limitation in the discussion.

Without the use of luck in fights, the player never uses luck
after hitting a monster, after being hit by it, or when escaping from it.
The player still tests its luck when the story asks for it.
The program can already do this calculation.
For the example game with two fights, its results are the same as
those of the separate script.
As shown in [Table E5](example_games_results.md#without-luck-in-fights),
the simulation also matches this calculation for the games with fights.
