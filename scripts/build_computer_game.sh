#!/bin/bash
#
# Download a fixed version of the computer game and build its console version,
# which can simulate games.
#
# This needs git, make, g++ and qmake. On Ubuntu:
#
#   sudo apt-get install git make g++ qtbase5-dev
#
# The computer game is put in the folder 'computer_game'.
#
# Usage:
#
#   ./scripts/build_computer_game.sh

set -e

# The version of the computer game that is used by the article
version=c6304c252fd3a26fdab46967c7746a5a95761fbe

cd "$(dirname "$0")/.."

if [[ ! -d computer_game ]]; then
  git clone --quiet https://github.com/richelbilderbeek/city_of_thieves computer_game
fi

cd computer_game
if [[ "$(git rev-parse HEAD)" != "$version" ]]; then
  git fetch --quiet origin
  git checkout --quiet "$version"
  git clean --quiet --force -d -x
fi
make --jobs="$(nproc)" console > build.log 2>&1 || { tail -n 50 build.log; exit 1; }
echo "The computer game is built, version $version"
