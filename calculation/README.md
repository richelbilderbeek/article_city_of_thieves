# Calculation

A Rust program that calculates the chance to win a text adventure,
when played optimally. The method is described in
[the methods of the article](../docs/methods.md).

It has no dependencies and does not use the code of
[the computer game](https://github.com/richelbilderbeek/city_of_thieves).

## Usage

Run the tests:

```bash
cargo test --release
```

Calculate the results of all example games, let the computer game play these
and create the page with these results, from the folder above this one.
This needs R, ggplot2 and what [the script that builds the computer game](../scripts/build_computer_game.sh)
needs, and takes around 15 minutes on two processors:

```bash
./scripts/run_example_games.sh
```

The results are saved in `calculation/results`.

Save the best choices for the computer game, for example for the first of 99 parts
of the characters, from this folder:

```bash
cargo run --release -- --strategy example_games/two_fights strategy_folder 1 99
```

This creates the files `characters.csv` and `strategy.csv`,
in [the format of the computer game](https://richelbilderbeek.github.io/city_of_thieves/misc/simulation/#files).

## Actual game

The program refuses to run on the actual game
until `IS_PAPER_READY` in [`src/main.rs`](src/main.rs) is `true`.

Before that, these features need to be added, as the actual game uses these:

- Loops between chapters
- Shops, the pawn shop, and the ball, dice and pill games
- Fighting two monsters at once, random monsters, fire breath and escaping
- Arrows, random changes and random loss of items
- Items that change skill or attack strength, or that are used in fights
- Options that depend on the monsters fought

Reading a chapter that uses any of these gives an error.
