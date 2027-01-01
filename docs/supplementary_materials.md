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

Figure A1 shows the outcome of the fight against the two moon dogs,
at [chapter 217](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/217.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.

![The outcome of the fight of the best player against the two moon dogs](encounters/9_9_2_10_7_2_for_12_24.png)

> Figure A1: the chance of each condition at the end of the fight against the two moon dogs,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

These monsters are fought one by one, in the same chapter.
The player cannot eat or drink a potion between these fights,
hence this is one encounter.
The first moon dog has a skill of 9 and a condition of 9,
the second has a skill of 10 and a condition of 7. Both do 2 damage.

The player is never hit in 11.3% of the fights, which is the bar at the right.
The player is hit exactly once in 21.8% of the fights and then has a condition of 22.
The most likely outcome is a condition of 20, which happens in 23.4% of the fights.
The chance to lose is around 1 in 3,700.
To win, the player must hit the moon dogs 9 times in total,
where the player only loses when being hit 12 times before that.

Figure A2 shows the outcome of the same fight for the worst player,
i.e. with the minimum initial statistics:
a skill of 7, i.e. 4 from the worst dice roll and 3 from the initial sword and shield,
and a condition of 14.

![The outcome of the fight of the worst player against the two moon dogs](encounters/9_9_2_10_7_2_for_7_14.png)

> Figure A2: the chance of each condition at the end of the fight against the two moon dogs,
> for a player that starts with a skill of 7 and a condition of 14.
> 'Lost' means that the player has a condition of 0

The worst player loses in 99.8% of the fights,
and is never hit in less than 0.1% of the fights.

Figure A3 shows the outcome of the same fight for all players:

![The outcome of the fight against the two moon dogs for all players](encounters/9_9_2_10_7_2.png)

> Figure A3: the chance of each condition at the end of the fight
> against the two moon dogs, for each skill (panels) and condition (x axis)
> of the player at the start.
> 'Lost' means that the player has a condition of 0.
> An outcome that cannot happen is white.
> The skill at the end is the same as at the start

The results of Figures A1 to A3 are created by
[`calculate_outcome.rs`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/src/bin/calculate_outcome.rs)
and are in the file
[`9_9_2_10_7_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/9_9_2_10_7_2.csv).

These commands, from the main folder of the repository, create these results and Figures A1 to A3:

```bash
cd calculation/results/encounters
cargo run --release --manifest-path ../../Cargo.toml \
  --bin calculate_outcome -- 9 9 2 10 7 2
cd ../../..
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/9_9_2_10_7_2.csv \
  docs/encounters/9_9_2_10_7_2_for_12_24.png 12 24
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/9_9_2_10_7_2.csv \
  docs/encounters/9_9_2_10_7_2_for_7_14.png 7 14
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/9_9_2_10_7_2.csv \
  docs/encounters/9_9_2_10_7_2.png
```

The results and figures of all appendices are created by `./scripts/create_encounters.sh`.

## Appendix B: outcome of the fight against the mummy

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

Figure B2 shows the outcome of the same fight for the worst player,
i.e. with the minimum initial statistics:
a skill of 7, i.e. 4 from the worst dice roll and 3 from the initial sword and shield,
and a condition of 14.

![The outcome of the fight of the worst player against the mummy](encounters/7_12_2_for_7_14.png)

> Figure B2: the chance of each condition at the end of the fight against the mummy,
> for a player that starts with a skill of 7 and a condition of 14.
> 'Lost' means that the player has a condition of 0

The worst player loses in 38.7% of the fights,
and is never hit in 1.6% of the fights.

Figure B3 shows the outcome of the same fight for all players:

![The outcome of the fight against the mummy for all players](encounters/7_12_2.png)

> Figure B3: the chance of each condition at the end of the fight
> against the mummy, for each skill (panels) and condition (x axis)
> of the player at the start.
> 'Lost' means that the player has a condition of 0.
> An outcome that cannot happen is white.
> The skill at the end is the same as at the start

These results are in the file
[`7_12_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/7_12_2.csv),
which has the results for all other players too.

These commands, from the main folder of the repository, create these results and Figures B1 to B3:

```bash
cd calculation/results/encounters
cargo run --release --manifest-path ../../Cargo.toml \
  --bin calculate_outcome -- 7 12 2
cd ../../..
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/7_12_2.csv \
  docs/encounters/7_12_2_for_12_24.png 12 24
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/7_12_2.csv \
  docs/encounters/7_12_2_for_7_14.png 7 14
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/7_12_2.csv \
  docs/encounters/7_12_2.png
```

## Appendix C: outcome of the random encounter

Figure C1 shows the outcome of the fight against the random monster,
at [chapter 431](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/431.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.
There is one monster, which is picked at random from the six of Table C1.
Each of these is equally likely.

![The outcome of the random encounter of the best player](encounters/chapter_431_for_12_24.png)

> Figure C1: the chance of each condition at the end of the fight against the random monster,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

Each bar is the average over the six monsters.
The player is never hit in 90.5% of the fights
and is hit exactly once in 7.7% of the fights.
The chance to lose is around 1 in 12 billion.
Table C1 shows how this differs per monster:

Monster    |Skill|Condition|Damage|Chance to never be hit
-----------|-----|---------|------|----------------------
Orc        |3    |3        |2     |99.8%
Giant snake|4    |6        |2     |98.8%
Wolf       |5    |5        |2     |96.5%
Pygmy      |4    |4        |2     |99.2%
Ape man    |7    |6        |2     |84.0%
Cave troll |8    |7        |2     |64.6%

> Table C1: the monsters of the random encounter,
> with the chance that the player of Figure C1 is never hit by that monster

Figure C2 shows the outcome of the same fight for the worst player,
i.e. with the minimum initial statistics:
a skill of 7, i.e. 4 from the worst dice roll and 3 from the initial sword and shield,
and a condition of 14.

![The outcome of the fight of the worst player against the random monster](encounters/chapter_431_for_7_14.png)

> Figure C2: the chance of each condition at the end of the fight against the random monster,
> for a player that starts with a skill of 7 and a condition of 14.
> 'Lost' means that the player has a condition of 0

The worst player loses in 8.9% of the fights,
and is never hit in 43.3% of the fights.

Figure C3 shows the outcome of the same fight for all players:

![The outcome of the fight against the random monster for all players](encounters/chapter_431.png)

> Figure C3: the chance of each condition at the end of the fight
> against the random monster, for each skill (panels) and condition (x axis)
> of the player at the start.
> 'Lost' means that the player has a condition of 0.
> An outcome that cannot happen is white.
> The skill at the end is the same as at the start

These results, and those for all other players, are in one file per monster in the folder
[`calculation/results/encounters`](https://github.com/richelbilderbeek/article_city_of_thieves/tree/main/calculation/results/encounters),
such as `8_7_2.csv` for the cave troll.

These commands, from the main folder of the repository, create the results of the six monsters and Figures C1 to C3:

```bash
cd calculation/results/encounters
cargo run --release --manifest-path ../../Cargo.toml \
  --bin calculate_outcome -- 3 3 2
cargo run --release --manifest-path ../../Cargo.toml \
  --bin calculate_outcome -- 4 6 2
cargo run --release --manifest-path ../../Cargo.toml \
  --bin calculate_outcome -- 5 5 2
cargo run --release --manifest-path ../../Cargo.toml \
  --bin calculate_outcome -- 4 4 2
cargo run --release --manifest-path ../../Cargo.toml \
  --bin calculate_outcome -- 7 6 2
cargo run --release --manifest-path ../../Cargo.toml \
  --bin calculate_outcome -- 8 7 2
cd ../../..
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/{3_3_2,4_6_2,5_5_2,4_4_2,7_6_2,8_7_2}.csv \
  docs/encounters/chapter_431_for_12_24.png 12 24
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/{3_3_2,4_6_2,5_5_2,4_4_2,7_6_2,8_7_2}.csv \
  docs/encounters/chapter_431_for_7_14.png 7 14
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/{3_3_2,4_6_2,5_5_2,4_4_2,7_6_2,8_7_2}.csv \
  docs/encounters/chapter_431.png
```

## Appendix D: outcome of the fight against the two death hawks

Figure D1 shows the outcome of the fight against the two death hawks,
at [chapter 207](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/207.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.

![The outcome of the fight of the best player against the two death hawks](encounters/4_5_2_5_4_2_for_12_24.png)

> Figure D1: the chance of each condition at the end of the fight against the two death hawks,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

These monsters are fought one by one, in the same chapter.
The player cannot eat or drink a potion between these fights,
hence this is one encounter.
The first death hawk has a skill of 4 and a condition of 5,
the second has a skill of 5 and a condition of 4. Both do 2 damage.

The player is never hit in 96.5% of the fights, which is the bar at the right.
The player is hit exactly once in 3.4% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
To win, the player must hit the death hawks 5 times in total,
where the player only loses when being hit 12 times before that.

Figure D2 shows the outcome of the same fight for the worst player,
i.e. with the minimum initial statistics:
a skill of 7, i.e. 4 from the worst dice roll and 3 from the initial sword and shield,
and a condition of 14.

![The outcome of the fight of the worst player against the two death hawks](encounters/4_5_2_5_4_2_for_7_14.png)

> Figure D2: the chance of each condition at the end of the fight against the two death hawks,
> for a player that starts with a skill of 7 and a condition of 14.
> 'Lost' means that the player has a condition of 0

The worst player loses in 0.3% of the fights,
and is never hit in 30.6% of the fights.

Figure D3 shows the outcome of the same fight for all players:

![The outcome of the fight against the two death hawks for all players](encounters/4_5_2_5_4_2.png)

> Figure D3: the chance of each condition at the end of the fight
> against the two death hawks, for each skill (panels) and condition (x axis)
> of the player at the start.
> 'Lost' means that the player has a condition of 0.
> An outcome that cannot happen is white.
> The skill at the end is the same as at the start

These results, and those for all other players, are in the file
[`4_5_2_5_4_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/4_5_2_5_4_2.csv).

These commands, from the main folder of the repository, create these results and Figures D1 to D3:

```bash
cd calculation/results/encounters
cargo run --release --manifest-path ../../Cargo.toml \
  --bin calculate_outcome -- 4 5 2 5 4 2
cd ../../..
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/4_5_2_5_4_2.csv \
  docs/encounters/4_5_2_5_4_2_for_12_24.png 12 24
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/4_5_2_5_4_2.csv \
  docs/encounters/4_5_2_5_4_2_for_7_14.png 7 14
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/4_5_2_5_4_2.csv \
  docs/encounters/4_5_2_5_4_2.png
```

## Appendix E: outcome of the fight against the two zombies

Figure E1 shows the outcome of the fight against the two zombies,
at [chapter 361](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/361.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.

![The outcome of the fight of the best player against the two zombies](encounters/6_6_2_6_7_2_for_12_24.png)

> Figure E1: the chance of each condition at the end of the fight against the two zombies,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

These monsters are fought one by one, in the same chapter.
The player cannot eat or drink a potion between these fights,
hence this is one encounter.
The first zombie has a skill of 6 and a condition of 6,
the second has a skill of 6 and a condition of 7. Both do 2 damage.

The player is never hit in 82.1% of the fights, which is the bar at the right.
The player is hit exactly once in 16.0% of the fights and then has a condition of 22.
The chance to lose is less than 1 in 1,000 billion.
To win, the player must hit the zombies 7 times in total,
where the player only loses when being hit 12 times before that.

Figure E2 shows the outcome of the same fight for the worst player,
i.e. with the minimum initial statistics:
a skill of 7, i.e. 4 from the worst dice roll and 3 from the initial sword and shield,
and a condition of 14.

![The outcome of the fight of the worst player against the two zombies](encounters/6_6_2_6_7_2_for_7_14.png)

> Figure E2: the chance of each condition at the end of the fight against the two zombies,
> for a player that starts with a skill of 7 and a condition of 14.
> 'Lost' means that the player has a condition of 0

The worst player loses in 17.8% of the fights,
and is never hit in 3.7% of the fights.

Figure E3 shows the outcome of the same fight for all players:

![The outcome of the fight against the two zombies for all players](encounters/6_6_2_6_7_2.png)

> Figure E3: the chance of each condition at the end of the fight
> against the two zombies, for each skill (panels) and condition (x axis)
> of the player at the start.
> 'Lost' means that the player has a condition of 0.
> An outcome that cannot happen is white.
> The skill at the end is the same as at the start

These results, and those for all other players, are in the file
[`6_6_2_6_7_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/6_6_2_6_7_2.csv).

These commands, from the main folder of the repository, create these results and Figures E1 to E3:

```bash
cd calculation/results/encounters
cargo run --release --manifest-path ../../Cargo.toml \
  --bin calculate_outcome -- 6 6 2 6 7 2
cd ../../..
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/6_6_2_6_7_2.csv \
  docs/encounters/6_6_2_6_7_2_for_12_24.png 12 24
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/6_6_2_6_7_2.csv \
  docs/encounters/6_6_2_6_7_2_for_7_14.png 7 14
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/6_6_2_6_7_2.csv \
  docs/encounters/6_6_2_6_7_2.png
```

## Appendix F: outcome of the fight against the three skeletons

Figure F1 shows the outcome of the fight against the three skeletons,
at [chapter 385](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/385.txt),
for the same player as in [Appendix B](#appendix-b-outcome-of-the-fight-against-the-mummy),
i.e. with a skill of 12 and a condition of 24.

![The outcome of the fight of the best player against the three skeletons](encounters/7_7_2_7_7_2_7_7_2_for_12_24.png)

> Figure F1: the chance of each condition at the end of the fight against the three skeletons,
> for a player that starts with a skill of 12 and a condition of 24.
> 'Lost' means that the player has a condition of 0

These monsters are fought one by one, in the same chapter.
The player cannot eat or drink a potion between these fights,
hence this is one encounter.
Each skeleton has a skill of 7, a condition of 7 and does 2 damage.

The player is never hit in 49.8% of the fights, which is the bar at the right.
The player is hit exactly once in 33.7% of the fights and then has a condition of 22.
The chance to lose is around 1 in 1.3 billion.
To win, the player must hit the skeletons 12 times in total,
where the player only loses when being hit 12 times before that.

Figure F2 shows the outcome of the same fight for the worst player,
i.e. with the minimum initial statistics:
a skill of 7, i.e. 4 from the worst dice roll and 3 from the initial sword and shield,
and a condition of 14.

![The outcome of the fight of the worst player against the three skeletons](encounters/7_7_2_7_7_2_7_7_2_for_7_14.png)

> Figure F2: the chance of each condition at the end of the fight against the three skeletons,
> for a player that starts with a skill of 7 and a condition of 14.
> 'Lost' means that the player has a condition of 0

The worst player loses in 88.1% of the fights,
and is never hit in less than 0.1% of the fights.

Figure F3 shows the outcome of the same fight for all players:

![The outcome of the fight against the three skeletons for all players](encounters/7_7_2_7_7_2_7_7_2.png)

> Figure F3: the chance of each condition at the end of the fight
> against the three skeletons, for each skill (panels) and condition (x axis)
> of the player at the start.
> 'Lost' means that the player has a condition of 0.
> An outcome that cannot happen is white.
> The skill at the end is the same as at the start

These results, and those for all other players, are in the file
[`7_7_2_7_7_2_7_7_2.csv`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/calculation/results/encounters/7_7_2_7_7_2_7_7_2.csv).

These commands, from the main folder of the repository, create these results and Figures F1 to F3:

```bash
cd calculation/results/encounters
cargo run --release --manifest-path ../../Cargo.toml \
  --bin calculate_outcome -- 7 7 2 7 7 2 7 7 2
cd ../../..
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/7_7_2_7_7_2_7_7_2.csv \
  docs/encounters/7_7_2_7_7_2_7_7_2_for_12_24.png 12 24
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/7_7_2_7_7_2_7_7_2.csv \
  docs/encounters/7_7_2_7_7_2_7_7_2_for_7_14.png 7 14
Rscript figures/create_outcome_figure.R \
  calculation/results/encounters/7_7_2_7_7_2_7_7_2.csv \
  docs/encounters/7_7_2_7_7_2_7_7_2.png
```

## Appendix G: personas for the subset of the game

Table G1 shows all 48 personas that are relevant for the subset of the game that starts at chapter 201.
Each is a combination of 3 shield strategies, 8 hawk strategies and 2 mummy strategies,
which are explained in [the simplified tower](simplified_tower.md#strategies):

- Shield strategy: how to get the unicorn shield, if at all
- Hawk strategy: which of the two death hawks, the mummy and the two zombies
  the player goes to, and in which order
- Mummy strategy: how to defeat the mummy, which each player must do

The strategies for eating, the potion and luck are the same for all personas,
hence these are not shown.
The same is true for the encounters that each player has:
the random encounter, the two moon dogs, the three skeletons and the last test of luck.

Persona|Shield strategy|Hawk strategy|Mummy strategy|First street
---|---|---|---|---
1|Get the skeleton key|Hawks, mummy|Use fire|Key Street
2|Get the skeleton key|Hawks, mummy|Fight the mummy|Key Street
3|Get the skeleton key|Mummy, hawks|Use fire|Key Street
4|Get the skeleton key|Mummy, hawks|Fight the mummy|Key Street
5|Get the skeleton key|Mummy|Use fire|Key Street
6|Get the skeleton key|Mummy|Fight the mummy|Key Street
7|Get the skeleton key|Zombies, hawks, mummy|Use fire|Key Street
8|Get the skeleton key|Zombies, hawks, mummy|Fight the mummy|Key Street
9|Get the skeleton key|Hawks, zombies, mummy|Use fire|Key Street
10|Get the skeleton key|Hawks, zombies, mummy|Fight the mummy|Key Street
11|Get the skeleton key|Hawks, mummy, zombies|Use fire|Key Street
12|Get the skeleton key|Hawks, mummy, zombies|Fight the mummy|Key Street
13|Get the skeleton key|Mummy, zombies, hawks|Use fire|Key Street
14|Get the skeleton key|Mummy, zombies, hawks|Fight the mummy|Key Street
15|Get the skeleton key|Mummy, hawks, zombies|Use fire|Key Street
16|Get the skeleton key|Mummy, hawks, zombies|Fight the mummy|Key Street
17|Attack the servant|Hawks, mummy|Use fire|Any
18|Attack the servant|Hawks, mummy|Fight the mummy|Any
19|Attack the servant|Mummy, hawks|Use fire|Any
20|Attack the servant|Mummy, hawks|Fight the mummy|Any
21|Attack the servant|Mummy|Use fire|Any
22|Attack the servant|Mummy|Fight the mummy|Any
23|Attack the servant|Zombies, hawks, mummy|Use fire|Key Street
24|Attack the servant|Zombies, hawks, mummy|Fight the mummy|Key Street
25|Attack the servant|Hawks, zombies, mummy|Use fire|Key Street
26|Attack the servant|Hawks, zombies, mummy|Fight the mummy|Key Street
27|Attack the servant|Hawks, mummy, zombies|Use fire|Key Street
28|Attack the servant|Hawks, mummy, zombies|Fight the mummy|Key Street
29|Attack the servant|Mummy, zombies, hawks|Use fire|Key Street
30|Attack the servant|Mummy, zombies, hawks|Fight the mummy|Key Street
31|Attack the servant|Mummy, hawks, zombies|Use fire|Key Street
32|Attack the servant|Mummy, hawks, zombies|Fight the mummy|Key Street
33|Skip the unicorn shield|Hawks, mummy|Use fire|Any
34|Skip the unicorn shield|Hawks, mummy|Fight the mummy|Any
35|Skip the unicorn shield|Mummy, hawks|Use fire|Any
36|Skip the unicorn shield|Mummy, hawks|Fight the mummy|Any
37|Skip the unicorn shield|Mummy|Use fire|Any
38|Skip the unicorn shield|Mummy|Fight the mummy|Any
39|Skip the unicorn shield|Zombies, hawks, mummy|Use fire|Key Street
40|Skip the unicorn shield|Zombies, hawks, mummy|Fight the mummy|Key Street
41|Skip the unicorn shield|Hawks, zombies, mummy|Use fire|Key Street
42|Skip the unicorn shield|Hawks, zombies, mummy|Fight the mummy|Key Street
43|Skip the unicorn shield|Hawks, mummy, zombies|Use fire|Key Street
44|Skip the unicorn shield|Hawks, mummy, zombies|Fight the mummy|Key Street
45|Skip the unicorn shield|Mummy, zombies, hawks|Use fire|Key Street
46|Skip the unicorn shield|Mummy, zombies, hawks|Fight the mummy|Key Street
47|Skip the unicorn shield|Mummy, hawks, zombies|Use fire|Key Street
48|Skip the unicorn shield|Mummy, hawks, zombies|Fight the mummy|Key Street

> Table G1: all personas for the subset of the game.
> The hawk strategy shows the order in which the player goes to the hawks, the mummy and the zombies.
> The first street is the street that is needed for that persona,
> where 'Any' is Key Street, Market Street or Clock Street
