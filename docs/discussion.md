## Conclusions

## Discussions

There are some minor deviations from the book:

In the character generation, a player's skill equals the first dice roll value 
plus three, where in the book, one is allowed to add six to the dice roll 
instead. This difference is due to consistency and results in the
same behavior: the book ignores that the initial armor and sword of the
player are already accounting for three skill points. These values are
known because in chapter 408 the starting armor is lost (2 skill points)
and in chapter 126 the starting sword is lost (1 skill point). 

Chapter 130 has a fight that has a maximum number of rounds.
In the current implementation of the game, this fight has
an indefinite number of possible rounds, similar to any regular fight.
Because the optimal strategy avoids this fight, I expect this has no
consequence for our conclusions.

No assumption is made that the provisions last the whole game.
Instead, the best moments to eat these are calculated,
which takes into account that provisions can run out.

## Knowledge of the data

The author is familiar with the book,
as he played the book as a kid, 
and played the game as an adult.

There has been an informal attempt to solve the game for an optimal character
(yet, without a potion) using a machine learning technique called Q learning.

![Payoffs determined by an earlier attempt](final_payoffs.png)

> Figure 3: Payoffs (i.e. estimated chances to win the game) as determined by an earlier attempt.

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

Before the paper was fully written, an AI agent calculated
the chance to survive the unavoidable fight against the three skeletons,
just before the final choice.
For this, the character starts the fight with its initial condition,
and has no extra items and does not use luck.
With the rules of the computer game at that time,
where the condition was only the sum of two dice rolls,
this chance is 0.02% for the character with the worst dice rolls
and 99.98% for the character with the best dice rolls.
When adding 12 points to the condition of both characters, as the book does,
these chances are 12% and nearly 100%.
Hence, the author expects that `H_1` will be rejected.
This was only one fight: the experiment itself has not been run.

Until the paper is fully written,
nothing more is calculated about the outcome of the game.
The program that does the calculation can be written before that,
but it is only tested on the example adventure.
