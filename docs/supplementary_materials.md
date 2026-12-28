# Supplementary materials

## AI policy

AI agents are used in all parts of this paper in a transparent way,
as the `git` commit history shows the author of each commit.

AI agents are used:

- To check if the requirements are fulfilled
- To fix the spelling and/or grammar of the text
- Point out inconsistency in the text and, after asking the author, making the text consistent
- To add small clarifications, after asking the author

## Stopping rule

![Example of payoffs in time for the final decision](fig_s1.png)

> [This is an example] Figure S1: 
> payoffs for a possible character (i.e. combination of health, skill, luck and initial potion)
> in time for the final decion.
> The final decision is to pick one out of three options. 
> One decision wins the game (hence, payoff is 1.0), where
> each of the two others kill the player (with a payoff of 0.0).
> As the agent is set to assign a payoff of 1.0 to unexplored states,
> it will try out each of these three states multiple times,
> hence lowering the estimated payoff.
> The game is mastered when the estimated payoffs of the losing
> actions are both below 0.01.

## First junction

Figure S2 shows part of the graphs' section where the initial junction is.

![Graph of the game at the first junction](fig_s2.png)

> [Example] Figure S2: graph of the game at the first junction,
> in which the nodes are the chapters,
> and edges denotes the possible actions. The number within the node
> denotes the chapter number as used in the book. 
> Node 1 is the starting chapter,
> where node 74 is the focal junction. The transitions between nodes 1 and
> 74 are summarized by a grey rectangle. Target nodes are Clock Street (17), 
> Market Street (116) and Key Street (95).

`H_3` investigates if picking a different street matters, when each street
is played optimally.

As a control, I show the estimated payoffs for a best and a worst character.

![Example of payoffs of the three streets for the best character](fig_s3.png)

> [Example] Figure S3: estimated payoffs for the three streets that can be picked
> at the first junction 
> for a player with the best dice rolls and a luck potion.

![Example of payoffs of the three streets for the worst character](fig_s4.png)

> [Example] Figure S4: estimated payoffs for the three streets that can be picked
> at the first junction 
> for a player with the worst dice rolls and a condition potion.

[Example reasoning] As can bee seen in Figures S3 and S4, 
our algorithm assigned the same street as the best, which is Key Street.
Interestingly, the other 2 streets have a lower payoff when the character 
is worse. 

## Getting into the city

![Graph of the chapters to get into the city](city_gate.png)

> Figure S5: graph of the chapters to get into the city.
> Chapter 1 is the starting chapter.
> Chapter 74 is the chapter of the first junction.
> Red circles denote a fighting chapter.
> Blue circles denote a luck chapter.
> Green circles denote a skill chapter.

The first part of the game consists out of the player
getting into the city, by passing the city gate 
and arriving at the first junction.
As can be seen in figure S5, 
there is a only modest amount of ways to reach the first junction.

The ideal route is a route without fighting, skill and luck chapters,
as these are perfectly deterministic (note that all fights in these
chapters yield no reward), leaving open a dozen of routes.
Chapter 306, however, is the only chapter that gives a reward (a merchant
pass and 2 gold pieces) without the need for any fights. 
All actions leading to this chapter should hence give a higher payoff.
