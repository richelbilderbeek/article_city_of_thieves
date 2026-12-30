# Changes

These are the changes between
[the releases of this paper](https://github.com/richelbilderbeek/article_city_of_thieves/releases).

## Not released yet

- Abstract: describe the method
- All figures and tables have a number and are referred to
- Introduction: adventure books are not from before the era of computing
- Introduction: describe earlier work
- Introduction: define the terms, describe the rules of fights and of tests of luck and skill
- Introduction: replace the placeholders on places that can be visited multiple times
- Discussion: describe that an AI agent has seen results of players, the author has not
- Discussion: correct which equipment adds skill, remove a deviation from the book that is solved
- Discussion: describe that the author already knows a solution
- Discussion: describe what is assumed about when to eat provisions, drink the potion and use luck
- Methods: describe how the problem is simplified and what strategies and personas are
- Results: the last part of the game is simplified
- Methods: the computer game has played the example games, as a control
- Methods: the calculation supports all rules of the actual game,
  which is tested on four test games
- Methods: the stopping rule also describes what is done when there is too little memory
- Methods: the calculation without luck in fights, as used in the stopping rule, is tested
- Methods: version 1.11 of the computer game is used, which has a DOI
- Added the DOI
- References: added the source of Q learning, added links to books

## v1.1

2026-12-28

The paper is in its first phase:
the experiment has not been run yet and all results are examples.

- Methods: an exact calculation, using dynamic programming, replaces Q learning
- Methods: the calculation is tested on four example games
- Methods: the paper is written in two phases
- Results: the example figures and tables are those of the example games
- Discussion: describe all that was known about the outcome beforehand
- Added the affiliation and contact details of the author, keywords, funding
  and competing interests
- Added the AI policy
- Added a program, written in Rust, that does the calculation.
  It does not run on the actual game yet
- Added scripts, written in R, that create the figures and tables
- Added the requirements of the paper, with tests
- Added a website
- Fixed the year of the book, the initial condition, three routes in the solution,
  and spelling and grammar
- Each release is created by a script, which adds the paper as a PDF

## v1.0

2022-09-16

- First version, to be reviewed
