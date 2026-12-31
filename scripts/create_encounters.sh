#!/bin/bash
#
# Calculate the outcomes of the encounters from chapter 201,
# and create the figures of these in the appendices.
#
# Usage:
#
#   ./scripts/create_encounters.sh
#
# This needs Rust, and R with ggplot2

set -e

cd "$(dirname "$0")/../calculation/results/encounters"

calculate_outcome() {
  cargo run --release --locked --quiet --manifest-path ../../Cargo.toml --bin calculate_outcome -- "$@"
}

# Each monster has a skill, condition and attack damage
calculate_outcome 9 9 2 10 7 2 # Two moon dogs, at chapter 217
calculate_outcome 7 12 2 # Mummy, at chapter 425
calculate_outcome 4 5 2 5 4 2 # Two death hawks, at chapter 207
calculate_outcome 6 6 2 6 7 2 # Two zombies, at chapter 361
calculate_outcome 7 7 2 7 7 2 7 7 2 # Three skeletons, at chapter 385

# The random encounter at chapter 431 is with one of these
calculate_outcome 3 3 2 # Orc
calculate_outcome 4 6 2 # Giant snake
calculate_outcome 5 5 2 # Wolf
calculate_outcome 4 4 2 # Pygmy
calculate_outcome 7 6 2 # Ape man
calculate_outcome 8 7 2 # Cave troll

cd ../../..
Rscript figures/create_appendix_figures.R
