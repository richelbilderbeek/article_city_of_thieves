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
calculate_outcome 9 9 2 10 7 2 # Two moon dogs
calculate_outcome 7 12 2 # Mummy
calculate_outcome 3 3 2 # Orc
calculate_outcome 4 6 2 # Giant snake
calculate_outcome 5 5 2 # Wolf
calculate_outcome 4 4 2 # Pygmy
calculate_outcome 7 6 2 # Ape man
calculate_outcome 8 7 2 # Cave troll
calculate_outcome 9 9 2 # First moon dog
calculate_outcome 10 7 2 # Second moon dog
calculate_outcome 4 5 2 # First death hawk
calculate_outcome 5 4 2 # Second death hawk
calculate_outcome 6 6 2 # First zombie
calculate_outcome 6 7 2 # Second zombie
calculate_outcome 7 7 2 # Each of the three skeletons

cd ../../..
Rscript figures/create_appendix_figures.R
