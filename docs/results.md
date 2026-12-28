# Results

> This is a preregistration: all results marked with '[Example]'
> or '[Example reasoning]' are examples, not actual results.

## Results: Approach 1

![Example of the chance to win the game per character](test_fig_1.png)

> [Example] Figure 1: the chance to win the game when played optimally,
> for the different initial statistics
> (x axis: condition, y axis: skill, rows = luck)
> and initial potion (column).
> Colors denote this chance, from red (0%) to green (100%).
> Values are determined using Approach 1

Hypothesis                                                                |Verdict
--------------------------------------------------------------------------|-------
`H_1_H`: When picking a health potion, the initial dice roll is irrelevant|Rejected
`H_1_S`: When picking a skill potion, the initial dice roll is irrelevant |Rejected
`H_1_L`: When picking a luck potion, the initial dice roll is irrelevant  |Rejected

> [Example] Table 1: results of statistical tests regarding hypothesis `H_1`

Hypothesis                                                                |Verdict
--------------------------------------------------------------------------|-------
`H_2_HS`: Picking a health or skill potion is irrelevant                  |Accepted
`H_2_SL`: Picking a skill or luck potion is irrelevant                    |Accepted
`H_2_LH`: Picking a luck or health potion is irrelevant                   |Accepted

> [Example] Table 2: results of statistical tests regarding hypothesis `H_2`

[Example reasoning] As can be seen in figure 1, there are different probabilities to win
the game regarding the initial dice rolls. This suggests that `H_1` can
be rejected. 
Table 1 shows that this is statistically true.

[Example reasoning] As can be seen in figure 1, there are different probabilities to win
the game regarding the initial choice of potion. 
This suggests that `H_2` can be rejected.
Instead, picking a [some] potion gives the highest chance of success.
Table 2 shows that this is statistically true and the [some] 
potion results in the best chance to win the game.

![Example of the best street choice per character](test_fig_2.png)

> [Example] Figure 2: the best street choice at the initial junction,
> when played optimally, 
> for the different initial statistics
> (x axis: condition, y axis: skill, rows = luck)
> and initial potion (column).
> Colors indicate the best street choice.
> Values are determined using Approach 1

Hypothesis                                                                |Verdict
--------------------------------------------------------------------------|-------
`H_2_CK`: Picking the Clock or Key Street is irrelevant                   |Accepted
`H_2_KM`: Picking the Key or Market Street is irrelevant                  |Accepted
`H_2_MC`: Picking the Market or Clock Street is irrelevant                |Accepted

> [Example] Table 3: results of statistical tests regarding hypothesis `H_3`

[Example reasoning] As can be seen in figure 2, 
the best choice is usually Key Street. 
In only one case, the best street to pick is Market Street.


## Results: Approach 2

![Example of the chance to win the game per character](test_fig_1.png)

> [Example] Figure 3: the chance to win the game when played optimally,
> for the different initial statistics
> (x axis: condition, y axis: skill, rows = luck)
> and initial potion (column).
> Colors denote this chance, from red (0%) to green (100%).
> Values are determined using Approach 2

[Example reasoning] As can be seen in figure 3, there are different probabilities to win
the game regarding the initial dice rolls. This suggests that `H_1` can
be rejected. 

[Example reasoning] As can be seen in figure 3, there are different probabilities to win
the game regarding the initial choice of potion. 
This suggests that `H_2` can be rejected.
Instead, picking a [some] potion gives the highest chance of success.

![Example of the best street choice per character](test_fig_2.png)

> [Example] Figure 4: the best street choice at the initial junction,
> when played optimally, 
> for the different initial statistics
> (x axis: condition, y axis: skill, rows = luck)
> and initial potion (column).
> Colors indicate the best street choice.
> Values are determined using Approach 2

[Example reasoning] As can be seen in figure 4, 
the best choice is usually Key Street. 
In only one case, the best street to pick is Market Street.
