#!/bin/bash
#
# Create the article as a PDF from the pages of the website.
#
# Usage:
#
#   ./create_pdf.sh

cd docs || exit 42

pandoc \
  --from markdown-implicit_figures \
  README.md \
  introduction.md \
  hypotheses.md \
  methods.md \
  results.md \
  discussion.md \
  acknowledgements.md \
  references.md \
  supplementary_materials.md \
  example_games_results.md \
  methods_step_2_details.md \
  simplified_tower.md \
  solution.md \
  -o article.pdf
