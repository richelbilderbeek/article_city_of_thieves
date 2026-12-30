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
  [the methods](methods.md#simplifying-the-problem), which is checked by the author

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
