# Conclusions and discussion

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
consequence on our conclusions.

For both approaches, the simulated player does not use luck in battles.
This simplifies the problem quite drastically, as a player's 
luck is only tested rarely in optimal runs.

## Knowledge of the data

The author is familiar with the book,
as he played the book as a kid, 
and played the game as an adult.

There has been an informal attempt to solve the game for an optimal character
(yet, without a potion) using approach 1.

![Payoffs determined by an earlier attempt](final_payoffs.png)

> Figure 5: Payoffs as determined by an earlier attempt.

This was done, however, with an algorithm that is probably incorrect,
and for sure has not run long enough.
This can be concluded in Figure 5, which shows the graph of the final fight.
In chapter 244 the player is asked to make one choice out of three,
where one will win the game, and two result in game over.
In a well-trained algorithm the payoff should be high for the correct
choice and zero for the bad choices.
In Figure 5 one can see that the payoffs for the bad choices are 1.0.
This means that these have never explored.

This research will fix or rewrite that algorithm.
