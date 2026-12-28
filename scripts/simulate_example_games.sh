#!/bin/bash
#
# Let the computer game play the example games and the test games,
# using the choices that are calculated to be the best.
#
# The results are saved in 'calculation/results/[name of the game]/simulation.csv',
# the calculated chances to win of the same characters in 'chances.csv' in that folder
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

for game_folder in calculation/example_games/* calculation/test_games/*; do
  game="$(basename "$game_folder")"
  echo "Simulating $game: $n_games games per character"
  temp_folder="$(mktemp -d)"
  # The test games have more situations, hence only one in eleven parts is done,
  # which is 108 characters
  step=1
  if [[ "$game_folder" == calculation/test_games/* ]]; then
    step=11
  fi
  parts="$(seq 1 "$step" "$n_parts")"
  echo "$parts" | xargs --max-procs="$(nproc)" -I {} \
    bash -c 'simulate_part "$@"' _ "$game_folder" {} "$temp_folder"

  mkdir -p "calculation/results/$game"
  for name in results chances; do
    output="calculation/results/$game/${name/results/simulation}.csv"
    head -n 1 "$temp_folder/1/$name.csv" > "$output"
    for part in $parts; do
      tail -n +2 "$temp_folder/$part/$name.csv" >> "$output"
    done
  done
  rm -r "$temp_folder"
done
