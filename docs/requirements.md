# Requirements

These are the requirements of the research and its article.
This is a first sketch, extracted from the content of this website.
The 'Source' column links to where a requirement comes from.

Health and condition are the same statistic:
'condition' is the word used by the book.

## R1. Requirements

ID  |Requirement
----|------------------------------------------------------------------------------------------
R1.1|These requirements are not followed yet, they only provide an overview what is expected

## R2. Research questions

ID  |Requirement|Source
----|-----------|------
R2.1|The research determines the optimal strategy to beat the game, for different amounts of luck involved|[Abstract](README.md#abstract)
R2.2|The research concludes if the dice rolls at the start of the game influence the chance of winning the game, when played optimally (`H_1`)|[Hypotheses](hypotheses.md)
R2.3|The research concludes if the potion picked at the start of the game influences the chance of winning the game, when played optimally (`H_2`)|[Hypotheses](hypotheses.md)
R2.4|The research concludes if the street picked at the first junction influences the chance of winning the game, when played optimally (`H_3`)|[Hypotheses](hypotheses.md)
R2.5|The research uses two approaches that serve as controls for each other: Approach 1 estimates the chance to win the game, Approach 2 calculates it|[Methods](methods.md#approaches)

## R3. Game

ID   |Requirement|Source
-----|-----------|------
R3.1 |The book is converted to a computer game|[Methods](methods.md#book-to-digital-conversion)
R3.2 |The game is converted to a directional graph|[Methods](methods.md#book-to-digital-conversion)
R3.3 |A character has a skill of one dice roll plus three, a condition of the sum of two dice rolls and a luck of one dice roll plus six|[Introduction](introduction.md#three-statistics-initialization)
R3.4 |A character starts with one of three potions: health, skill or luck. A health or skill potion restores its statistic to the initial value, a luck potion does so and adds one point|[Introduction](introduction.md#potions)
R3.5 |A character starts with 3 items (including the potion), 30 gold coins and 10 provisions|[Introduction](introduction.md#initial-inventory)
R3.6 |The simulated player does not use luck in battles|[Discussion](discussion.md#discussions)
R3.7 |The fight in chapter 130 may have an indefinite number of rounds, unlike in the book|[Discussion](discussion.md#discussions)
R3.8 |The game is free, i.e. not commercial|[Acknowledgements](acknowledgements.md)
R3.9 |The simulated player eats provisions when needed, already when 1 health point is lost|[Issue #4](https://github.com/richelbilderbeek/article_city_of_thieves/issues/4)
R3.10|The simulated player drinks a potion whenever this is useful|[Issue #4](https://github.com/richelbilderbeek/article_city_of_thieves/issues/4)
R3.11|The article describes that the simulated player is assumed to have enough provisions to last the whole game, which may not be true|[Issue #4](https://github.com/richelbilderbeek/article_city_of_thieves/issues/4)

## R4. Simplification of the game

ID  |Requirement|Source
----|-----------|------
R4.1|All actions that bypass an essential item are removed, so that all routes have the potential of winning the game|[Methods](methods.md#how-to-simplify-the-problem)
R4.2|The two lethally wrong options at the final choice are kept, as a control|[Methods](methods.md#how-to-simplify-the-problem)

## R5. Approach 1: train a computer

ID   |Requirement|Source
-----|-----------|------
R5.1 |The computer learns to play the game optimally by Q learning|[Methods](methods.md#approach-1-q-learning)
R5.2 |Learning is done for each of the 1188 characters, i.e. each combination of health, skill, luck and initial potion|[Methods](methods.md#approach-1-inference)
R5.3 |The learning rate, `alpha`, is 0.5|[Methods](methods.md#approach-1-q-learning-parameters)
R5.4 |The discount factor, `lambda`, is 0.9|[Methods](methods.md#approach-1-q-learning-parameters)
R5.5 |The initial state-action value, `Q_0`, is 1.0|[Methods](methods.md#approach-1-q-learning-parameters)
R5.6 |The final payoff is 1.0 for completing the game and 0.0 for dying, without intermediate payoffs|[Methods](methods.md#approach-1-q-learning-parameters)
R5.7 |When an agent finishes the game successfully, the epoch and nine estimated payoffs are stored: three for the actions at the start, three for the streets at the first junction and three for the final choice|[Methods](methods.md#approach-1-variables-being-measured)
R5.8 |Learning is stopped when the game is mastered, i.e. when the estimated payoffs of both losing actions at the final choice are below 0.01|[Methods](methods.md#approach-1-stopping-rule)
R5.9 |Alternatively, learning is stopped after 10 days of run-time|[Methods](methods.md#approach-1-stopping-rule)
R5.10|As a control, the learner prefers the best route into the city, which goes through chapter 306|[Supplementary materials](supplementary_materials.md#getting-into-the-city)
R5.11|As a control, the correct final choice keeps a payoff of 1.0, where the payoffs of both wrong final choices approach zero|[Methods](methods.md#approach-1-variables-being-measured)
R5.12|The algorithm of the earlier, informal attempt is fixed or rewritten|[Discussion](discussion.md#knowledge-of-the-data)

## R6. Approach 1: inference

ID  |Requirement|Source
----|-----------|------
R6.1|The chance to win the game is the estimated payoff of the best action at the initial state|[Methods](methods.md#approach-1-inference)
R6.2|Per character, the last ten percent of the estimated chances to win the game is used|[Methods](methods.md#approach-1-inference)
R6.3|`H_1` is tested per potion, by comparing the character with the best dice rolls to each of the 396 characters, using a Kolmogorov-Smirnov test|[Methods](methods.md#approach-1-inference)
R6.4|The type 1 error level is 0.01, with a Bonferroni correction for multiple testing: (0.01 / 396) / 3 = 0.000008418|[Methods](methods.md#approach-1-inference)
R6.5|`H_1` is rejected for a potion if at least one test shows a significant difference|[Methods](methods.md#approach-1-inference)
R6.6|`H_2` is rejected if the chances to win the game differ per initial potion|[Methods](methods.md#approach-1-inference)
R6.7|`H_3` is accepted if the payoffs of the three streets are equal, else it is rejected|[Methods](methods.md#approach-1-inference)

## R7. Approach 2: solve mathematically

ID  |Requirement|Source
----|-----------|------
R7.1|The game is manually simplified to a graph with only the fights, the tests of condition, skill and luck, and the rewards|[Methods](methods.md#approach-2-simplify-the-problem-manually-then-solve-mathematically)
R7.2|The chance to win the game is calculated from the simplified graph, for each character|[Methods](methods.md#approach-2-inference)
R7.3|`H_1` is accepted for a potion if all chances to win the game are identical, else it is rejected|[Methods](methods.md#approach-2-inference)
R7.4|`H_2` is accepted if the chances to win the game are identical for each potion, else it is rejected|[Methods](methods.md#approach-2-inference)
R7.5|To answer `H_3`, the optimal route is determined for each of the three streets. The street with the highest chance to win the game is the best|[Methods](methods.md#approach-2-inference)

## R8. Article

ID  |Requirement|Source
----|-----------|------
R8.1|The research is preregistered|[Start](README.md)
R8.2|For both approaches, a figure shows the chance to win the game, per combination of initial statistics and potion|[Results](results.md)
R8.3|For both approaches, a figure shows the best street at the first junction, per combination of initial statistics and potion|[Results](results.md)
R8.4|For Approach 1, a table per hypothesis shows the results of the statistical tests|[Results](results.md#results-approach-1)
R8.5|All results marked with '[Example]' or '[Example reasoning]' are replaced by actual results|[Results](results.md)
R8.6|The abstract states the main result|[Abstract](README.md#abstract)
R8.7|The article has conclusions|[Conclusions](discussion.md#conclusions)
