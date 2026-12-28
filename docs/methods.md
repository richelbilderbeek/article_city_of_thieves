# Methods

## Book to digital conversion

To allow the game to be solved by a computer, it has been converted
to a computer game. To get a global overview of the complexity
of the game, it has been converted into a directional graph.

## Approaches

There are two approaches to conclude how to play the game optimally:

  * Approach 1: Train a computer to do so
  * Approach 2: Simplify the problem manually, then solve mathematically

In both cases, the game needs to be simplified.
First, I will describe Approach 1, 
which is how to train a computer to solve the problem.
This ends with the conclusion that the problem is too complex.
Then I describe how to simplify the problem,
after which I describe Approach 2.

Note that each approach serves as a control for the other:
where Approach 1 estimates the chance to survive,
Approach 2 calculates this.

## Approach 1: Train a computer to do so

Per possible character (i.e. combination of health, skill, luck and initial potion),
a machine learning technique is employed to make a computer
learn to play the game optimally.

Here I describe the type of machine learning technique, 
its parameters, the variables being measured,
and its stopping rule. 

### Approach 1: Q learning

To conclude what the optimal strategy is,
an unsupervised reinforcement learning technique is used
called Q learning.
This technique assigns a value to each state-action combination,
where one action can be predicted to lead to success
and another as certain failure.
This allows for comparison between good and mediocre states and actions,
for example, as is needed for `H_3`.
Measuring the expected success of the initial state and the best action, 
the probability of winning the game is quantified.

### Approach 1: Q learning parameters

Symbol  |Description               |Value
--------|--------------------------|---------------------------------
`alpha` |Learning rate             | 0.5
`lambda`|Discount factor           | 0.9
`Q_0`   |Initial state-action value| 1.0

> Table 1: parameters used

The parameters for the Q-learning algorithm are shown in Table 1.

The learning rate, `alpha`, has range `0 < alpha < 1`, where
`alpha = 1` is optimal for fully deterministic environments.
As the game has stochasticity in it, 0.5 is picked,
as it is simply the average between the two extremes.

The discount factor, `lambda`, has range `0 < lambda < 1`, where
`lambda = 0` denotes an agent that always plays the action that gives
the highest immediate reward, where `lambda` approaching 1 
makes the agents take long-term effects into account.
In the game, some actions ensure the game is already lost,
with the negative payoff only given dozens of chapters ahead.
Due to this, a high `lambda` of 0.9 is picked.

The initial state-action value, `Q_0`, denotes the payoff
an agent expects for unexplored state-actions.
To encourage exploration, a value of 1.0 (i.e. a certain win) is used.

The final payoff of a trial is either 0.0 for dying 
or 1.0 for completing the game, 
without intermediate payoffs. The lack of intermediate payoffs may seem harsh, 
but the game 'only' has around 400 chapters with 
only a few (if any) choices per chapter.

### Approach 1: Variables being measured

Per agent, the initial characteristics (condition, skill, luck, type of potion)
are known.
When an agent finishes the game successfully, 
the epoch as well as the following estimated payoffs are stored:

Variable                  |Description
--------------------------|-------------------------------------------------------------
`p_start_1`               |Expected payoff for doing action 1 at the start
`p_start_2`               |Expected payoff for doing action 2 at the start
`p_start_3`               |Expected payoff for doing action 3 at the start
`p_clock_street`          |Expected payoff for taking Clock Street
`p_key_street`            |Expected payoff for taking Key Street
`p_market_street`         |Expected payoff for taking Market Street
`p_correct_final_choice_1`|Expected payoff for doing the correct choice at the end
`p_wrong_final_choice_1`  |Expected payoff for doing the first wrong choice at the end
`p_wrong_final_choice_2`  |Expected payoff for doing the second wrong choice at the end

The first three variables allow answering `H_1` and `H_2`,
yet also serve as a control: the optimal route to
go into the city is known. If the learner has learned correctly, 
it should prefer the best route. 
See Supplementary materials chapter 'Getting into the city' for this optimal route.

The second trio of variables allows answering `H_3`.

The third trio of variables determines when the learner 
has mastered the game (see next paragraph for this definition).
Additionally, these serve as a control: the right action should
still have a payoff of 1.0 (which is winning the game),
the other two payoffs should both approach zero gradually and equally.

### Approach 1: Stopping rule

Per possible character (i.e. combination of health, skill, luck and initial potion),
learning is stopped after the algorithm has mastered the game.

I define 'has mastered the game' as follows:
the final decision made by the player is to pick one out of three
options. One decision wins the game (hence, payoff is 1.0), where
each of the two others kills the player (with a payoff of 0.0).
As the agent is set to assign a payoff of 1.0 to unexplored states,
it will try out each of these three states multiple times,
hence lowering the estimated payoff.
The game is mastered when the estimated payoffs of the losing
actions are below 0.01 (see figure S1 for an example).

An alternative stopping rule is 10 days of run-time.

## The need to simplify the problem

It is known that Q learning will converge to the optimal
solution, given enough time. 
However, here I will show with some back-of-the-envelope calculations that
there is a need to simplify the problem.

From looking at the graph of the game, there are approximately
100 chapters the player will go through before the game is won.
Each chapter has approximately 2 choices on average.
This means that a naive learner has to explore 2 to the power of 100
possibilities, which equals 1.2*10^30 options (1.2 nonillion options).
A regular computer (i.e. mine) of 1.6 GHz can do (by definition)
1.6*10^9 machine-level calculations per second.
Let's assume something silly, 
which is that a learner needs 1 machine-level calculation to play the game and update its state.
That means that 1.2*10^30 / 1.6*10^9 = 7.5*10^20 seconds, which is
2.4*10^13 years, which is about 1,700 times as long as the age of the universe.

Hence, the problem needs to be simplified.

## How to simplify the problem

A way to simplify the problem is to remove actions that result in a certain
death. As an example, I use chapter 370, in which the character enters
a garden. Upon seeing potential danger, the player is given the option
to leave the garden. This, however, leads to a certain ultimate death,
as the garden contains an essential item. In this context,
the option to leave the garden is disabled.

The algorithm to do so is simple: remove all actions that bypass an essential
item. In that way, all routes have the potential of winning the game.
As a control, however, I will keep in the option to pick the 2 lethally
wrong options at the final fight, to ensure the machine learning algorithm
works correctly.

### Approach 1: Inference

To answer `H_1` and `H_2`, 
I measure the last ten percent of estimated chances to win the game,
per different character (i.e. initial statistics and potion),
resulting in 1188 distributions.
The estimated chance to win the game is defined as the
estimated payoff for the best action at the initial state.

For `H_1` (the dice rolls at the start of the game do not influence the
chance of winning the game, when the game is played optimally),
I separate the data into 3 groups, 1 per initially chosen potion,
resulting in 396 distributions of estimated chances to win the game.

To accept/reject `H_1`, 
I compare the distribution from the character with the best dice rolls (i.e. all sixes)
to each other distribution, 
using a Kolmogorov-Smirnov test,
resulting in 396 tests (the best character is compared to itself as a control).
As this is a computational experiment, 
the courage is had to set the type 1 error level (aka `alpha`) to 0.01.
A Bonferroni correction is used to control for multiple testing, 
resulting in a corrected alpha value of (0.01 / 396) / 3 = 0.000008418.
If at least 1 KS test shows that there is a significant difference between
the chance to win between the character with the best dice rolls and another, 
`H_1` is rejected. This is done for each of the three potions, resulting
in 3 verdicts.

If all chances
are equal, `H_1` and `H_2` are accepted. If chances differ between the
different statistics, `H_1` is rejected. If chances are all identical, yet
differ per initial potion, `H_2` is rejected.

To answer `H_3`, I measure the payoff the optimal strategy assigned to
arriving at each of the three streets. 
If these payoffs are equal, `H_3` is accepted,
else `H_3` is rejected.

## Approach 2: Simplify the problem manually, then solve mathematically

The second approach is to simplify the problem manually, 
then solve mathematically.
The book has 400 chapters of which approximately 100 will be traversed.
A commonly given option is to go inside a house/shop/etc. 
to explore if there are useful resources inside.
An experienced player will quickly learn which places to visit and
which ones to avoid.
Additionally, some fights give a useful reward, yet others have no
benefit at all.
For both explorations and (avoidable) fights, 
it is simple to find the optimal solution.
In this way, the game can be simplified into a simpler graph manually.
Nodes that will be preserved are fights, testing of condition/skill/luck
and getting rewards. From this simplified graph, 
the probability to survive can be calculated.

### Approach 2: example adventure

Here, I illustrate this method with an example adventure:

![Graph of an example adventure](example.png)

> Figure -1: an example adventure.
> Nodes denote the chapter.
> Edges denote the actions.

Note the 'Reward' state here. For this example to be interesting, assume
that this is a useful item to improve the chances at the final fight.

In this graph, there are 8 ways to traverse the graph.
Using the same simplification, this results in this graph:

![Simplified graph of an example adventure](simplified_example.png)

> Figure 0: an example adventure.
> Nodes denote the chapter.
> Edges denote the actions.

Now there are two strategies:

 * At 'First Junction' avoid the fight, to only fight the final boss
 * At 'First Junction', fight the monster, to get the reward to improve
   the chances at the final boss

Using Approach 1, with machine learning, the optimal solution will be
learned without supervision.

Using Approach 2, the problem simplifies to the following pseudonotation:

Route|Actions
-----|----------------
1    |1: Avoid monster
2    |2: Fight monster

It is possible to measure the chances to die at a fight. 
Let's assume the following chances:

Fight|Has reward|Chance to survive
-----|----------|-----------------
First|NA        |0.9
Final|No        |0.8
Final|Yes       |0.9

In this case, for both routes, the chance to survive can be determined:

Route|Chance to survive
-----|-----------------
1    |0.8
2    |0.9 * 0.9 = 0.81

In this way, it can be concluded that route 2 is the optimal route.

### Approach 2: Inference

To answer `H_1` and `H_2`, 
the chances to win the game
per different character (i.e. initial statistics and potion)
are calculated.

For `H_1` (the dice rolls at the start of the game do not influence the
chance of winning the game, when the game is played optimally),
the data is separated into 3 groups, 1 per initially chosen potion.
If all probabilities in a group are identical, `H_1` is accepted,
else it is rejected.

For `H_2` (the initial potion does not influence the
chance of winning the game, when the game is played optimally),
the probabilities to win the game are compared.
If these probabilities are identical per potion, `H_2` is accepted,
else it is rejected.

To answer `H_3`, the optimal route is determined for each of the three
streets. For each route, the probability to survive the game
is already known. 
The route with the highest chance to survive the game 
is concluded to be the best route.
