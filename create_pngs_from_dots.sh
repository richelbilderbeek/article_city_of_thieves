#!/bin/bash
dot -Tpng example.dot -o docs/example.png
dot -Tpng simplified_example.dot -o docs/simplified_example.png
mogrify -resize 25% docs/example.png
mogrify -resize 25% docs/simplified_example.png

dot -Tpng -Gdpi=80 example_games.dot -o docs/example_games.png
dot -Tpng -Gdpi=80 city_gate.dot -o docs/city_gate.png
