# Supplementary materials

## AI policy

AI agents are used in all parts of this paper in a transparent way,
as the `git` commit history shows the author of each commit.

AI agents are used:

- To check if the requirements are fulfilled
- To fix the spelling and/or grammar of the text
- To point out inconsistencies in the text and, after asking the author, to make the text consistent
- To add small clarifications, after asking the author
- To search for earlier work and for sources of claims, upon request of the author
- To suggest the calculation and the example games of an earlier version of the methods,
  which were accepted by the author
- To write and test the program that does the calculation,
  and the scripts that create the figures and tables, upon request of the author
- To rewrite the methods, results, discussion and supplementary materials to this calculation,
  upon request of the author
- To reason which choices in the game can be ignored, as described in
  [the methods](methods.md#step-2-simplify-the-problem-to-work-on), which is checked by the author

## Data and license

All data are public:

- The chapters of the actual game are in the folder `Files` of
  the computer game, version 1.11 `[Bilderbeek, 2026]`
- The outcomes of the encounters are in the folder
  `calculation/results/encounters`, as comma-separated files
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

## First junction

Figure S1 shows part of the graph's section where the initial junction is.

![Graph of the game at the first junction](fig_s1.png)

> [Example] Figure S1: graph of the game at the first junction,
> in which the nodes are the chapters,
> and edges denote the possible actions. The number within the node
> denotes the chapter number as used in the book. 
> Node 1 is the starting chapter,
> where node 74 is the focal junction. The transitions between nodes 1 and
> 74 are summarized by a grey rectangle. Target nodes are Clock Street (17), 
> Market Street (116) and Key Street (95).

`H_3` investigates if picking a different street matters, when each street
is played optimally.

## Getting into the city

![Graph of the chapters to get into the city](city_gate.png)

> Figure S2: graph of the chapters to get into the city.
> Chapter 1 is the starting chapter.
> Chapter 74 is the chapter of the first junction.
> Orange rectangles denote a fighting chapter.
> Blue diamonds denote a luck chapter.
> Yellow hexagons denote a skill chapter.

The first part of the game consists of the player
getting into the city, by passing the city gate 
and arriving at the first junction.
As can be seen in Figure S2, 
there is only a modest number of ways to reach the first junction.

The ideal route is a route without fighting, skill and luck chapters,
as these are perfectly deterministic (note that no fight in these
chapters gives a better reward than chapter 306), leaving open a dozen routes.
Chapter 306, however, is the only chapter that gives a reward (a merchant
pass and 2 gold pieces) without the need for any fights. 
Three fights give the same reward.
Before one of these, chapter 230 adds one luck point.
This has no use, as the player still has the initial luck at that chapter,
which luck cannot exceed.
All actions leading to chapter 306 should hence give a higher chance to win the game.

## Example game with two fights

[To be written by the author]

This game is described in
[an earlier version of the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f20fca8d5a84cb7764b2ea16313fc37f58b4d63f/docs/methods.md#example-games).

## Appendix A: outcome of the fight against the two moon dogs

Figure A1 shows the outcome of the fight against the two moon dogs, at chapter 217.

![The outcome of the fight against the two moon dogs](encounters/9_9_2_10_7_2.png)

> Figure A1: the chance of each condition at the end of the fight
> against the two moon dogs, for each skill (panels) and condition (x axis)
> of the player at the start.
> 'Lost' means that the player has a condition of 0.
> An outcome that cannot happen is white.
> The skill at the end is the same as at the start

These results are created by
[`calculate_outcome.rs`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/src/bin/calculate_outcome.rs)
and are in the file
[`9_9_2_10_7_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/9_9_2_10_7_2.csv).

## Appendix B: outcome of the fight of the best player against the mummy

Figure B1 shows the outcome of the fight against the mummy, at chapter 425,
for a player with the maximum initial statistics:
a skill of 12, i.e. 9 from the best dice roll and 3 from the initial sword and shield,
and a condition of 24.
The mummy has a skill of 7, a condition of 12 and does 2 damage.

![The outcome of the fight of the best player against the mummy](encounters/7_12_2_for_12_24.png)

> Figure B1: the chance of each condition at the end of the fight against the mummy,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

Each bar is one way in which the fight can end, hence all bars together are 100%.
The bar at the right is a player that is never hit:
this happens in 70.6% of the fights.
Each bar further to the left is a player that is hit once more.
As the mummy does 2 damage per hit, only even values are possible.
For example, the player is hit exactly once in 23.9% of the fights
and then has a condition of 22.

The player nearly always wins: the chance to lose is around 1 in 200 billion.
This is because the skill of the player is 5 higher than that of the mummy.
To win, the player must hit the mummy 6 times, as each hit costs the mummy 2 condition.
To lose, the player must be hit 12 times before that.

A player with better equipment has an even higher skill.
With a skill of 19, the highest that is possible, the player is never hit by the mummy.

These results are in the file
[`7_12_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/7_12_2.csv),
which has the results for all other players too.

## Appendix C: outcome of the random encounter of the best player

Figure C1 shows the outcome of the fight against the random monster,
at [chapter 431](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/431.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
There is one monster, which is an orc, a giant snake, a wolf, a pygmy, an ape man or a cave troll.
Each of these is equally likely.

![The outcome of the random encounter of the best player](encounters/chapter_431_for_12_24.png)

> Figure C1: the chance of each condition at the end of the fight against the random monster,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

Each bar is the average of that bar in the figures of the six monsters,
which are Figures D1, E1, F1, G1, H1 and J1.
On average, the player is never hit in 90.5% of the fights
and is hit exactly once in 7.7% of the fights.
The chance to lose is around 1 in 12 billion.
The cave troll is the most dangerous of the six:
the player is hit by it in 35.4% of the fights, where this is only 0.2% for the orc.

## Appendix D: outcome of the fight of the best player against an orc

Figure D1 shows the outcome of the fight against an orc, at [chapter 431](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/431.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The orc has a skill of 3, a condition of 3 and does 2 damage.
It is one of the six monsters of the random encounter of Figure C1.

![The outcome of the fight of the best player against an orc](encounters/3_3_2_for_12_24.png)

> Figure D1: the chance of each condition at the end of the fight against an orc,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 99.8% of the fights, which is the bar at the right.
The player is hit exactly once in 0.2% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
The skill of the player is 9 higher than that of the orc.
To win, the player must hit the orc 2 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`3_3_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/3_3_2.csv).

## Appendix E: outcome of the fight of the best player against a giant snake

Figure E1 shows the outcome of the fight against a giant snake, at [chapter 431](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/431.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The giant snake has a skill of 4, a condition of 6 and does 2 damage.
It is one of the six monsters of the random encounter of Figure C1.

![The outcome of the fight of the best player against a giant snake](encounters/4_6_2_for_12_24.png)

> Figure E1: the chance of each condition at the end of the fight against a giant snake,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 98.8% of the fights, which is the bar at the right.
The player is hit exactly once in 1.2% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
The skill of the player is 8 higher than that of the giant snake.
To win, the player must hit the giant snake 3 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`4_6_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/4_6_2.csv).

## Appendix F: outcome of the fight of the best player against a wolf

Figure F1 shows the outcome of the fight against a wolf, at [chapter 431](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/431.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The wolf has a skill of 5, a condition of 5 and does 2 damage.
It is one of the six monsters of the random encounter of Figure C1.

![The outcome of the fight of the best player against a wolf](encounters/5_5_2_for_12_24.png)

> Figure F1: the chance of each condition at the end of the fight against a wolf,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 96.5% of the fights, which is the bar at the right.
The player is hit exactly once in 3.4% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
The skill of the player is 7 higher than that of the wolf.
To win, the player must hit the wolf 3 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`5_5_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/5_5_2.csv).

## Appendix G: outcome of the fight of the best player against a pygmy

Figure G1 shows the outcome of the fight against a pygmy, at [chapter 431](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/431.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The pygmy has a skill of 4, a condition of 4 and does 2 damage.
It is one of the six monsters of the random encounter of Figure C1.

![The outcome of the fight of the best player against a pygmy](encounters/4_4_2_for_12_24.png)

> Figure G1: the chance of each condition at the end of the fight against a pygmy,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 99.2% of the fights, which is the bar at the right.
The player is hit exactly once in 0.8% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
The skill of the player is 8 higher than that of the pygmy.
To win, the player must hit the pygmy 2 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`4_4_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/4_4_2.csv).

## Appendix H: outcome of the fight of the best player against an ape man

Figure H1 shows the outcome of the fight against an ape man, at [chapter 431](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/431.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The ape man has a skill of 7, a condition of 6 and does 2 damage.
It is one of the six monsters of the random encounter of Figure C1.

![The outcome of the fight of the best player against an ape man](encounters/7_6_2_for_12_24.png)

> Figure H1: the chance of each condition at the end of the fight against an ape man,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 84.0% of the fights, which is the bar at the right.
The player is hit exactly once in 14.2% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
The skill of the player is 5 higher than that of the ape man.
To win, the player must hit the ape man 3 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`7_6_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/7_6_2.csv).

## Appendix J: outcome of the fight of the best player against a cave troll

Figure J1 shows the outcome of the fight against a cave troll, at [chapter 431](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/431.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The cave troll has a skill of 8, a condition of 7 and does 2 damage.
It is one of the six monsters of the random encounter of Figure C1.

![The outcome of the fight of the best player against a cave troll](encounters/8_7_2_for_12_24.png)

> Figure J1: the chance of each condition at the end of the fight against a cave troll,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 64.6% of the fights, which is the bar at the right.
The player is hit exactly once in 26.8% of the fights and then has a condition of 22.
The chance to lose is around 1 in 1.9 billion.
The skill of the player is 4 higher than that of the cave troll.
To win, the player must hit the cave troll 4 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`8_7_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/8_7_2.csv).

## Appendix K: outcome of the fight of the best player against the first moon dog

Figure K1 shows the outcome of the fight against the first moon dog, at [chapter 217](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/217.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The first moon dog has a skill of 9, a condition of 9 and does 2 damage.

![The outcome of the fight of the best player against the first moon dog](encounters/9_9_2_for_12_24.png)

> Figure K1: the chance of each condition at the end of the fight against the first moon dog,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 38.7% of the fights, which is the bar at the right.
The player is hit exactly once in 33.5% of the fights and then has a condition of 22.
The chance to lose is around 1 in 1.5 million.
The skill of the player is 3 higher than that of the first moon dog.
To win, the player must hit the first moon dog 5 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`9_9_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/9_9_2.csv).

## Appendix L: outcome of the fight of the best player against the second moon dog

Figure L1 shows the outcome of the fight against the second moon dog, at [chapter 217](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/217.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The second moon dog has a skill of 10, a condition of 7 and does 2 damage.
This monster is fought directly after the first moon dog.
To compare the monsters, the figure shows a player that has not been hurt by that first one.

![The outcome of the fight of the best player against the second moon dog](encounters/10_7_2_for_12_24.png)

> Figure L1: the chance of each condition at the end of the fight against the second moon dog,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 29.2% of the fights, which is the bar at the right.
The player is hit exactly once in 30.9% of the fights and then has a condition of 22.
Hence, being hit once is more likely than not being hit at all.
The chance to lose is around 1 in 43,000.
The skill of the player is 2 higher than that of the second moon dog.
To win, the player must hit the second moon dog 4 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`10_7_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/10_7_2.csv).

## Appendix M: outcome of the fight of the best player against the first death hawk

Figure M1 shows the outcome of the fight against the first death hawk, at [chapter 207](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/207.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The first death hawk has a skill of 4, a condition of 5 and does 2 damage.

![The outcome of the fight of the best player against the first death hawk](encounters/4_5_2_for_12_24.png)

> Figure M1: the chance of each condition at the end of the fight against the first death hawk,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 98.8% of the fights, which is the bar at the right.
The player is hit exactly once in 1.2% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
The skill of the player is 8 higher than that of the first death hawk.
To win, the player must hit the first death hawk 3 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`4_5_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/4_5_2.csv).

## Appendix N: outcome of the fight of the best player against the second death hawk

Figure N1 shows the outcome of the fight against the second death hawk, at [chapter 207](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/207.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The second death hawk has a skill of 5, a condition of 4 and does 2 damage.
This monster is fought directly after the first death hawk.
To compare the monsters, the figure shows a player that has not been hurt by that first one.

![The outcome of the fight of the best player against the second death hawk](encounters/5_4_2_for_12_24.png)

> Figure N1: the chance of each condition at the end of the fight against the second death hawk,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 97.7% of the fights, which is the bar at the right.
The player is hit exactly once in 2.3% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
The skill of the player is 7 higher than that of the second death hawk.
To win, the player must hit the second death hawk 2 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`5_4_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/5_4_2.csv).

## Appendix O: outcome of the fight of the best player against the first zombie

Figure O1 shows the outcome of the fight against the first zombie, at [chapter 361](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/361.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The first zombie has a skill of 6, a condition of 6 and does 2 damage.

![The outcome of the fight of the best player against the first zombie](encounters/6_6_2_for_12_24.png)

> Figure O1: the chance of each condition at the end of the fight against the first zombie,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 91.9% of the fights, which is the bar at the right.
The player is hit exactly once in 7.7% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
The skill of the player is 6 higher than that of the first zombie.
To win, the player must hit the first zombie 3 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`6_6_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/6_6_2.csv).

## Appendix P: outcome of the fight of the best player against the second zombie

Figure P1 shows the outcome of the fight against the second zombie, at [chapter 361](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/361.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The second zombie has a skill of 6, a condition of 7 and does 2 damage.
This monster is fought directly after the first zombie.
To compare the monsters, the figure shows a player that has not been hurt by that first one.

![The outcome of the fight of the best player against the second zombie](encounters/6_7_2_for_12_24.png)

> Figure P1: the chance of each condition at the end of the fight against the second zombie,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 89.4% of the fights, which is the bar at the right.
The player is hit exactly once in 9.9% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
The skill of the player is 6 higher than that of the second zombie.
To win, the player must hit the second zombie 4 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`6_7_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/6_7_2.csv).

## Appendix Q: outcome of the fight of the best player against a skeleton

Figure Q1 shows the outcome of the fight against a skeleton, at [chapter 385](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/385.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-of-the-best-player-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
The skeleton has a skill of 7, a condition of 7 and does 2 damage.
There are three of these skeletons, with the same statistics, that are fought one by one.
The figure shows the fight against one of these, when the player has not been hurt yet.

![The outcome of the fight of the best player against a skeleton](encounters/7_7_2_for_12_24.png)

> Figure Q1: the chance of each condition at the end of the fight against a skeleton,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

The player is never hit in 79.3% of the fights, which is the bar at the right.
The player is hit exactly once in 17.9% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
The skill of the player is 5 higher than that of the skeleton.
To win, the player must hit the skeleton 4 times,
where the player only loses when being hit 12 times before that.

These results, and those for all other players, are in the file
[`7_7_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/7_7_2.csv).
