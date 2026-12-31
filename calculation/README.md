# Calculation

A Rust program that calculates the chance to win a text adventure,
when played optimally. The method is described in
[an earlier version of the methods of the article](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f20fca8d5a84cb7764b2ea16313fc37f58b4d63f/docs/methods.md).

It has no dependencies and does not use the code of
[the computer game](https://github.com/richelbilderbeek/city_of_thieves).

## Usage

Run the tests:

```bash
cargo test --release
```

Calculate the results of all example games, let the computer game play these and the test games,
and create the page with these results, from the folder above this one.
This needs R, ggplot2 and what [the script that builds the computer game](../scripts/build_computer_game.sh)
needs, and takes around 45 minutes on two processors:

```bash
./scripts/run_example_games.sh
```

The results are saved in [`calculation/results`](results), with one folder per game:

Filename        |Description
----------------|------------------------------------------------------------------------------
`characters.csv`|Per character: the chance to win, also per first street
`potions.csv`   |Per potion: the lowest, highest and average chance to win, and the verdicts
`streets.csv`   |Per first street: the average chance to win, and the verdict
`chances.csv`   |Per simulated character: the calculated chance to win
`simulation.csv`|Per simulated character: the number of games played and won by the computer game

The columns `condition`, `skill`, `luck` and `potion` are the initial values of a character,
`p_win` is the chance to win.
The test games only have the last two files.
Folders that end with `without_luck_in_fights` have the results
when luck is never used in fights.

## License

The code, the example games, the test games and the results have
[the GNU General Public License, version 3](../LICENSE).

Save the best choices for the computer game, for example for the first of 99 parts
of the characters, from this folder:

```bash
cargo run --release -- --strategy example_games/two_fights strategy_folder 1 99
```

This creates the files `characters.csv` and `strategy.csv`,
in [the format of the computer game](https://richelbilderbeek.github.io/city_of_thieves/misc/simulation/#files),
and the file `chances.csv` with the chance to win of each of these characters.

If a calculation takes too long or needs too much memory, it can be done
without the use of luck in fights, as described in
[the stopping rule of that version](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f20fca8d5a84cb7764b2ea16313fc37f58b4d63f/docs/methods.md#stopping-rule):

```bash
cargo run --release -- --without-luck-in-fights example_games/two_fights results/two_fights_without_luck_in_fights
```

## Outcome of an encounter

[`calculate_outcome.rs`](src/bin/calculate_outcome.rs) calculates the outcome of an encounter
with 1, 2 or 3 monsters, that are fought one by one.
For example, for the two moon dogs of chapter 217:

```bash
cargo run --release --bin calculate_outcome -- 9 9 2 10 7 2
```

This creates the file `9_9_2_10_7_2.csv` in the current folder, with these columns:

Column           |Description
-----------------|----------------------------------------------------------------------
`start_skill`    |Skill of the player at the start, including that of the equipment
`start_condition`|Condition of the player at the start
`p`              |Chance to have this skill and condition at the end
`end_skill`      |Skill of the player at the end, which is the same as at the start
`end_condition`  |Condition of the player at the end, which is 0 for a player that has lost

Create the figure of these results, from the folder above this one:

```bash
Rscript figures/create_outcome_figure.R calculation/results/encounters/9_9_2_10_7_2.csv docs/encounters/9_9_2_10_7_2.png
```

## Actual game

The program refuses to run on the actual game
until `IS_PAPER_READY` in [`src/main.rs`](src/main.rs) is `true`.

Before that, it can only check if all chapters of the actual game can be read,
which calculates nothing:

```bash
cargo run --release -- --check ../../city_of_thieves/Files
```
