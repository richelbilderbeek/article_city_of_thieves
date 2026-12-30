# Results

> This is a preregistration: all results marked with '[Example]'
> or '[Example reasoning]' are examples, not actual results.

## Simplifying the problem

[To be written by the author]

The last part of the game has been [simplified](simplified_tower.md),
as shown in Figure T1.

## Controls

Control              |Expected                                      |Verdict
---------------------|----------------------------------------------|-------
Example games        |Results are those of Tables E1 and E2         |Passed
Final choice         |Chances to win are 1.0, 0.0 and 0.0           |Passed
Getting into the city|Best route gives a reward without a fight     |Passed
Simulation           |Fraction of games won equals the chance to win|Passed

> [Example] Table 1: results of the controls

[Example reasoning] Table 1 shows that all controls passed.
Hence, the hypotheses can be answered.

## Chance to win the game

![Example of the chance to win the game per character](example_games/two_fights_chance_to_win.png)

> [Example] Figure 1: the chance to win the game when played optimally,
> for the different initial statistics
> (x axis: condition, y axis: skill, rows = luck)
> and initial potion (column).
> Colors denote this chance, from dark blue (0%) to yellow (100%).
> This is the figure of the example game with two fights.

Hypothesis                                                                |Lowest  |Highest |Verdict
--------------------------------------------------------------------------|--------|--------|--------
`H_1_H`: When picking a health potion, the initial dice roll is irrelevant|[number]|[number]|Rejected
`H_1_S`: When picking a skill potion, the initial dice roll is irrelevant |[number]|[number]|Rejected
`H_1_L`: When picking a luck potion, the initial dice roll is irrelevant  |[number]|[number]|Rejected

> [Example] Table 2: verdicts on hypothesis `H_1`,
> with the lowest and highest chance to win the game per potion

[Example reasoning] As can be seen in Figure 1, there are different chances to win
the game regarding the initial dice rolls.
Table 2 shows that `H_1` is rejected for each of the three potions.
The lowest chance to win the game is [number], for a character with [statistics].

Potion|Average chance to win
------|---------------------
Health|[number]
Skill |[number]
Luck  |[number]

> [Example] Table 3: average chance to win the game per potion,
> weighted by the chance of each result of the dice rolls

[Example reasoning] As can be seen in Figure 1, there are different chances to win
the game regarding the initial choice of potion.
Hence, `H_2` is rejected.
Table 3 shows that picking a [some] potion gives the highest chance of success
on average.

## Best street

![Example of the best street choice per character](example_games/different_streets_best_street.png)

> [Example] Figure 2: the best street choice at the initial junction,
> when played optimally,
> for the different initial statistics
> (x axis: condition, y axis: skill, rows = luck)
> and initial potion (column).
> Colors indicate the best street choice.
> This is the figure of the example game with different streets.

Street       |Average chance to win
-------------|---------------------
Clock Street |[number]
Key Street   |[number]
Market Street|[number]

> [Example] Table 4: average chance to win the game per street,
> when picking the best potion,
> weighted by the chance of each result of the dice rolls

[Example reasoning] As can be seen in Figure 2,
the best choice is usually Clock Street.
For the strongest characters, two streets are equally good.
Hence, `H_3` is rejected.
Table 4 shows how much the choice of street matters on average.
