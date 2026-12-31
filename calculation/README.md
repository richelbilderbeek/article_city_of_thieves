# Calculation

Rust scripts that calculate the chances in the text adventure 'City of Thieves'.
The method is described in [the methods of the article](../docs/methods.md).

These have no dependencies and do not use the code of
[the computer game](https://github.com/richelbilderbeek/city_of_thieves).

Run the tests:

```bash
cargo test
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

Create all files and figures of the appendices, from the folder above this one:

```bash
./scripts/create_encounters.sh
```

## License

The code and the results have
[the GNU General Public License, version 3](../LICENSE).
