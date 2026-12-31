# Results of the example games

<!-- Do not edit: created by figures/create_example_games_page.R -->

These are the results of the four example games,
which are described in [an earlier version of the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f20fca8d5a84cb7764b2ea16313fc37f58b4d63f/docs/methods.md#example-games).
These are shown in the same way as the results of the actual game.

## No danger

Figure S3 and Table S1 show the chance to win,
Figure S4 and Table S2 show the best street.

![The chance to win per character for the example game 'No danger'](example_games/no_danger_chance_to_win.png)

> Figure S3: the chance to win the example game 'No danger',
> per initial condition, skill, luck and potion

Potion|Lowest|Highest|Average|`H_1`|`H_2`
---|---|---|---|---|---
Health|100%|100%|100%|Accepted|Accepted
Skill|100%|100%|100%|Accepted|Accepted
Luck|100%|100%|100%|Accepted|Accepted

> Table S1: the lowest, highest and average chance to win
> the example game 'No danger' per potion

![The best street per character for the example game 'No danger'](example_games/no_danger_best_street.png)

> Figure S4: the best street in the example game 'No danger',
> per initial condition, skill, luck and potion

Street|Average|`H_3`
---|---|---
Clock Street|100%|Accepted
Key Street|100%|Accepted
Market Street|100%|Accepted

> Table S2: the average chance to win
> the example game 'No danger' per street,
> when picking the best potion

## Luck test

Figure S5 and Table S3 show the chance to win,
Figure S6 and Table S4 show the best street.

![The chance to win per character for the example game 'Luck test'](example_games/luck_test_chance_to_win.png)

> Figure S5: the chance to win the example game 'Luck test',
> per initial condition, skill, luck and potion

Potion|Lowest|Highest|Average|`H_1`|`H_2`
---|---|---|---|---|---
Health|58.3%|100%|83.8%|Rejected|Rejected
Skill|58.3%|100%|83.8%|Rejected|Rejected
Luck|72.2%|100%|90.7%|Rejected|Rejected

> Table S3: the lowest, highest and average chance to win
> the example game 'Luck test' per potion

![The best street per character for the example game 'Luck test'](example_games/luck_test_best_street.png)

> Figure S6: the best street in the example game 'Luck test',
> per initial condition, skill, luck and potion

Street|Average|`H_3`
---|---|---
Clock Street|90.7%|Accepted
Key Street|90.7%|Accepted
Market Street|90.7%|Accepted

> Table S4: the average chance to win
> the example game 'Luck test' per street,
> when picking the best potion

## Two fights

Figure S7 and Table S5 show the chance to win,
Figure S8 and Table S6 show the best street.

![The chance to win per character for the example game 'Two fights'](example_games/two_fights_chance_to_win.png)

> Figure S7: the chance to win the example game 'Two fights',
> per initial condition, skill, luck and potion

Potion|Lowest|Highest|Average|`H_1`|`H_2`
---|---|---|---|---|---
Health|23.7%|100%|91.9%|Rejected|Rejected
Skill|23.7%|100%|91.9%|Rejected|Rejected
Luck|29.5%|100%|93.8%|Rejected|Rejected

> Table S5: the lowest, highest and average chance to win
> the example game 'Two fights' per potion

![The best street per character for the example game 'Two fights'](example_games/two_fights_best_street.png)

> Figure S8: the best street in the example game 'Two fights',
> per initial condition, skill, luck and potion

Street|Average|`H_3`
---|---|---
Clock Street|93.8%|Accepted
Key Street|93.8%|Accepted
Market Street|93.8%|Accepted

> Table S6: the average chance to win
> the example game 'Two fights' per street,
> when picking the best potion

## Different streets

Figure S9 and Table S7 show the chance to win,
Figure S10 and Table S8 show the best street.

![The chance to win per character for the example game 'Different streets'](example_games/different_streets_chance_to_win.png)

> Figure S9: the chance to win the example game 'Different streets',
> per initial condition, skill, luck and potion

Potion|Lowest|Highest|Average|`H_1`|`H_2`
---|---|---|---|---|---
Health|100%|100%|100%|Accepted|Accepted
Skill|100%|100%|100%|Accepted|Accepted
Luck|100%|100%|100%|Accepted|Accepted

> Table S7: the lowest, highest and average chance to win
> the example game 'Different streets' per potion

![The best street per character for the example game 'Different streets'](example_games/different_streets_best_street.png)

> Figure S10: the best street in the example game 'Different streets',
> per initial condition, skill, luck and potion

Street|Average|`H_3`
---|---|---
Clock Street|100%|Rejected
Key Street|93.8%|Rejected
Market Street|0%|Rejected

> Table S8: the average chance to win
> the example game 'Different streets' per street,
> when picking the best potion

## Simulation

The computer game has played these example games,
using the choices that were calculated to be the best.
Table E3 compares the fraction of games won to the calculated chance to win,
as described in [an earlier version of the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f20fca8d5a84cb7764b2ea16313fc37f58b4d63f/docs/methods.md#controls).
A character differs if its p value is below 0.0000084.

Game|Games per character|Biggest difference|Lowest p value|Characters that differ|Verdict
---|---|---|---|---|---
No danger|100,000|0.00%|1|0|Passed
Luck test|100,000|0.44%|0.0011|0|Passed
Two fights|100,000|0.39%|0.00025|0|Passed
Different streets|100,000|0.00%|1|0|Passed

> Table E3: the simulation of the example games compared to the calculation,
> with the biggest difference between the fraction of games won
> and the chance to win of all 1188 characters

## Test games

The computer game has also played four test games,
that have the rules that the example games do not have,
which are described in [an earlier version of the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f20fca8d5a84cb7764b2ea16313fc37f58b4d63f/docs/methods.md#test-games).
Table E4 shows this for 108 of the 1188 characters.
A character differs if its p value is below 0.000093.

Game|Games per character|Biggest difference|Lowest p value|Characters that differ|Verdict
---|---|---|---|---|---
Equipment|100,000|0.17%|0.023|0|Passed
Fights|100,000|0.30%|0.0046|0|Passed
Shops and games|100,000|0.36%|0.015|0|Passed
Walking back|100,000|0.34%|0.0071|0|Passed

> Table E4: the simulation of the test games compared to the calculation,
> with the biggest difference between the fraction of games won
> and the chance to win of 108 characters

## Without luck in fights

If the calculation takes too long or needs too much memory,
it is done again without the use of luck in fights,
as described in [an earlier version of the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f20fca8d5a84cb7764b2ea16313fc37f58b4d63f/docs/methods.md#stopping-rule).
Table E5 shows the simulation of this for the games with fights,
for the same characters as in Table E4.

Game|Games per character|Biggest difference|Lowest p value|Characters that differ|Verdict
---|---|---|---|---|---
Two fights|100,000|0.35%|0.019|0|Passed
Equipment|100,000|0.26%|0.012|0|Passed
Fights|100,000|0.34%|0.0024|0|Passed
Walking back|100,000|0.25%|0.016|0|Passed

> Table E5: as Table E4, for the games with fights,
> where the player never uses luck in a fight
