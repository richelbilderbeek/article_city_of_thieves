#!/bin/bash
#
# Calculate the results of all example games,
# and create the page with these results, with its figures and tables.
#
# The results are saved in 'calculation/results/[name of the game]'
# and the page in 'docs/example_games_results.md'
#
# Usage:
#
#   ./scripts/run_example_games.sh

set -e

cd "$(dirname "$0")/../calculation"

for game_folder in example_games/*; do
  game="$(basename "$game_folder")"
  echo "$game"
  cargo run --release --locked --quiet -- "$game_folder" "results/$game"
  cat "results/$game/potions.csv" "results/$game/streets.csv"
done

cd ..
Rscript figures/create_example_games_page.R
