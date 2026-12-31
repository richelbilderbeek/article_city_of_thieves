## Conclusions

`H_1` is rejected: the dice rolls at the start of the game do influence the chance to win the game.
This was concluded in the first phase of this paper, on December 31st, 2026,
before running the experiment on the full game.

The reason is that there are two unavoidable encounters, that each player must win to win the game:
the two moon dogs (chapter 217) and the three skeletons (chapter 385).
With only the initial sword and shield,
a player with the worst dice rolls loses to the two moon dogs in 99.8% of the cases
and to the three skeletons in 88.1% of the cases,
where a player with the best dice rolls loses these in less than 0.1% of the cases
(see [the appendices](supplementary_materials.md#appendix-a-outcome-of-the-fight-against-the-two-moon-dogs)).

Better equipment makes this difference smaller, yet does not remove it.
With the best equipment, the player with the worst dice rolls still loses to the two moon dogs
in 7 out of 100,000 cases, where the player with the best dice rolls practically never does.
As both players can make the same choices, get the same equipment and pick the same potion,
the player with the best dice rolls always has a higher chance to win, for each of the three potions.

How big the difference is for the full game, is still to be calculated.

`H_2` is rejected for the subset of the game that starts at chapter 201:
there, the potion that is picked at the start of the game does influence the chance to win.
This too was concluded in the first phase of this paper, on December 31st, 2026,
before running the experiment on the full game.

The reason is an unavoidable test of luck at the end of the game (chapter 203),
where an unlucky player loses.
The luck potion increases the initial luck by one, also for a player that has not lost any luck.
For example, for a player with an initial luck of 7,
it increases the chance to be lucky from 58.3% to 72.2%.
The skill potion has no use in this subset,
as none of the choices that are kept costs any skill.
Hence, the luck potion is better than the skill potion,
except for a player with an initial luck of 12, who is always lucky at this test.

For the full game, `H_2` is not answered yet,
as the skill potion may be useful before chapter 201.
`H_3` is not answered yet either, as the three streets come before chapter 201.
`H_4` and `H_5` were added because of the findings in the first phase and are not answered yet.

## Discussions

There are some minor deviations from the book:

In the character generation, a player's skill equals the first dice roll value 
plus three, where in the book, one is allowed to add six to the dice roll 
instead. This difference is due to consistency and results in the
same behavior: the book ignores that the initial shield and sword of the
player are already accounting for three skill points.
Carralif's sword adds two skill points: without it,
the attack strength is 2 points lower (chapter 152),
and exchanging it for an ordinary sword costs 1 skill point (chapter 126).
The shield adds one skill point,
as replacing it by a cursed shield costs 1 skill point (chapter 125).

No assumption is made that the provisions last the whole game:
the calculation takes into account that provisions can run out.
It is assumed, however, that it is best to eat a provision
as soon as no food is wasted, to drink each potion at a certain moment
and to never use luck in fights (see 'Methods').

## Knowledge of the data

The author is familiar with the book,
as he played the book as a kid, 
and played the game as an adult.

By playing the game, the author has found
[a solution](https://richelbilderbeek.github.io/city_of_thieves/misc/solution/):
one route that can win the game.
The author does not know if this route is the best strategy,
nor what its chance to win is.

There has been an informal attempt to solve the game for an optimal character
(yet, without a potion) using a machine learning technique called Q learning `[Watkins & Dayan, 1992]`.

![Payoffs determined by an earlier attempt](final_payoffs.png)

> Figure 3: Payoffs as determined by an earlier attempt.

This was done, however, with an algorithm that is probably incorrect,
and for sure has not run long enough.
This can be concluded in Figure 3, which shows the graph of the final fight.
In chapter 244 the player is asked to make one choice out of three,
where one will win the game, and two result in game over.
In a well-trained algorithm the payoff should be high for the correct
choice and zero for the bad choices.
In Figure 3 one can see that the payoffs for the bad choices are 1.0.
This means that these have never been explored.

This research uses a calculation instead of that algorithm.

In October 2022, the author let the computer game play one fixed winning route
1000 times per character.
The character with the best dice rolls died in 8 of these 1000 runs,
the character with the worst dice rolls died in 999 of these.
These numbers were written down in
[the code of an earlier version of the experiment](https://github.com/richelbilderbeek/city_of_thieves_experiment/blob/a6935f5edf4bd037e2514939a12ef9985af7ee9e/src/main.cpp).
That route was not necessarily the optimal one,
and the rules of the computer game have changed since:
at that time, the condition was only the sum of two dice rolls.

Before the first phase of the paper was finished, an AI agent calculated
the chance to survive the unavoidable fight against the three skeletons,
just before the final choice.
For this, the character starts the fight with its initial condition,
and has no extra items and does not use luck.
With the rules of the computer game at that time,
where the condition was still only the sum of two dice rolls,
this chance is 0.02% for the character with the worst dice rolls
and 99.98% for the character with the best dice rolls.
When adding 12 points to the condition of both characters, as the book does,
these chances are 12% and nearly 100%.
Hence, the author expects that `H_1` will be rejected.
This was only one fight: the experiment itself has not been run.

Also before the first phase of the paper was finished,
an AI agent searched the internet for earlier work.
It found chances to win 'City of Thieves',
as estimated by players by simulation `[Fighting Fantazine, 2024]`.
The AI agent has seen these results, the author has not.
The hypotheses and methods were already written at that time.

In the first phase of this paper, after the hypotheses were written,
the outcomes of all encounters from chapter 201 were calculated
(see [the appendices](supplementary_materials.md#appendix-a-outcome-of-the-fight-against-the-two-moon-dogs)).
From these, the author found out how much the initial dice rolls matter.
For example, a player with the worst dice rolls and only the initial sword and shield
loses the fight against the two moon dogs in 99.8% of the cases
and that against the three skeletons in 88.1% of the cases,
when starting that fight with its full condition.
A player with the best dice rolls loses these in less than 0.1% of the cases.
A player cannot avoid these two encounters.
Hence, `H_1` was already rejected in the first phase of this paper,
before running the experiment on the full game (see [the conclusions](#conclusions)).

In the same phase, an AI agent found out which potions can be used from chapter 201,
from which followed that `H_2` is rejected for that subset of the game
(see [the conclusions](#conclusions)).

Also in the first phase of the paper, the experiment is run on the last part of the game,
starting at chapter 201.
Hence, the author will know those results before the experiment is run on the full game.
