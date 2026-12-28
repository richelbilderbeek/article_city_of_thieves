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

Calculate the results of all example games, and create the page with these results
(which needs R and ggplot2), from the folder above this one:

```bash
./scripts/run_example_games.sh
```

The results are saved in `calculation/results`.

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
