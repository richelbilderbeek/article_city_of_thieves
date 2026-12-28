#!/bin/bash
#
# Calculate the results of all example games, let the computer game play these
# and the test games with the choices that are calculated to be the best,
# and create the page with these results, with its figures and tables.
#
# The results are saved in 'calculation/results/[name of the game]'
# and the page in 'docs/example_games_results.md'
#
# Usage:
#
#   ./scripts/run_example_games.sh
#
# This needs Rust, R with ggplot2, and what 'scripts/build_computer_game.sh' needs.

set -e

cd "$(dirname "$0")/../calculation"

for game_folder in example_games/*; do
  game="$(basename "$game_folder")"
  echo "$game"
  cargo run --release --locked --quiet -- "$game_folder" "results/$game"
  cat "results/$game/potions.csv" "results/$game/streets.csv"
done

cd ..
./scripts/build_computer_game.sh
# Only check if the chapters of the actual game can be read: this calculates nothing
./calculation/target/release/calculation --check computer_game/Files
./scripts/simulate_example_games.sh
Rscript figures/create_example_games_page.R
