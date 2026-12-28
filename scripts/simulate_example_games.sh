#!/bin/bash
#
# Let the computer game play the example games,
# using the choices that are calculated to be the best.
#
# The results are saved in 'calculation/results/[name of the game]/simulation.csv'
#
# Usage, after running 'scripts/build_computer_game.sh':
#
#   ./scripts/simulate_example_games.sh
#   ./scripts/simulate_example_games.sh [number of games per character]

set -e

cd "$(dirname "$0")/.."

n_games="${1:-100000}"
# The files with the choices are big. Hence, the 1188 characters are split up
# in this number of parts, of which the files are removed after use.
# This does not change the results, as each character has its own seed
n_parts=99

export n_games n_parts

# Simulate the characters of one part
simulate_part() {
  set -e
  game_folder="$1"
  part="$2"
  folder="$3/$part"
  ./calculation/target/release/calculation \
    --strategy "$game_folder" "$folder" "$part" "$n_parts"
  ./computer_game/Console/CityOfThievesConsole \
    --simulate "$game_folder" "$folder/characters.csv" "$folder/strategy.csv" \
    "$n_games" "$folder/results.csv"
  rm "$folder/strategy.csv"
}
export -f simulate_part

(cd calculation && cargo build --release --locked --quiet)

for game_folder in calculation/example_games/*; do
  game="$(basename "$game_folder")"
  echo "Simulating $game: $n_games games per character"
  temp_folder="$(mktemp -d)"
  seq "$n_parts" | xargs --max-procs="$(nproc)" -I {} \
    bash -c 'simulate_part "$@"' _ "$game_folder" {} "$temp_folder"

  mkdir -p "calculation/results/$game"
  results="calculation/results/$game/simulation.csv"
  head -n 1 "$temp_folder/1/results.csv" > "$results"
  for part in $(seq "$n_parts"); do
    tail -n +2 "$temp_folder/$part/results.csv" >> "$results"
  done
  rm -r "$temp_folder"
done
