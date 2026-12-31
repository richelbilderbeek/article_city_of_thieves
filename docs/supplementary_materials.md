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
- To suggest the calculation and the example games described in the methods,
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
- The chapters of the example games and the test games are in the folders
  `calculation/example_games` and `calculation/test_games`
- The results of the example games and the test games are in the folder
  `calculation/results`, as comma-separated files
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
