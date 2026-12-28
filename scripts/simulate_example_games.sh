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
  folder="$2/$3"
  ./calculation/target/release/calculation "${@:4}" \
    --strategy "$game_folder" "$folder" "$3" "$n_parts"
  ./computer_game/Console/CityOfThievesConsole \
    --simulate "$game_folder" "$folder/characters.csv" "$folder/strategy.csv" \
    "$n_games" "$folder/results.csv"
  rm "$folder/strategy.csv"
}
export -f simulate_part

# Simulate a game: the folder with chapters, the name of the results,
# one in how many parts to do and any options of the calculation
simulate_game() {
  game_folder="$1"
  game="$2"
  parts="$(seq 1 "$3" "$n_parts")"
  echo "Simulating $game: $n_games games per character"
  temp_folder="$(mktemp -d)"
  echo "$parts" | xargs --max-procs="$(nproc)" -I {} \
    bash -c 'simulate_part "$@"' _ "$game_folder" "$temp_folder" {} "${@:4}"

  mkdir -p "calculation/results/$game"
  for name in results chances; do
    output="calculation/results/$game/${name/results/simulation}.csv"
    head -n 1 "$temp_folder/1/$name.csv" > "$output"
    for part in $parts; do
      tail -n +2 "$temp_folder/$part/$name.csv" >> "$output"
    done
  done
  rm -r "$temp_folder"
}

(cd calculation && cargo build --release --locked --quiet)

for game_folder in calculation/example_games/*; do
  simulate_game "$game_folder" "$(basename "$game_folder")" 1
done

# The test games have more situations, hence only one in eleven parts is done,
# which is 108 characters
for game_folder in calculation/test_games/*; do
  simulate_game "$game_folder" "$(basename "$game_folder")" 11
done

# The fallback of the stopping rule, for the games with fights
for game_folder in calculation/example_games/two_fights \
  calculation/test_games/{equipment,fights,walking_back}; do
  simulate_game "$game_folder" "$(basename "$game_folder")_without_luck_in_fights" 11 \
    --without-luck-in-fights
done
