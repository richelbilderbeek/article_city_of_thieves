#!/usr/bin/env Rscript
#
# Create the figure of the outcome of an encounter,
# from the file that is created by calculation/src/bin/calculate_outcome.rs
#
# Usage, from the main folder:
#
#   Rscript figures/create_outcome_figure.R \
#     calculation/results/encounters/9_9_2_10_7_2.csv docs/encounters/9_9_2_10_7_2.png

source("figures/functions.R")

filenames <- commandArgs(trailingOnly = TRUE)
if (length(filenames) != 2) {
  stop("give the name of the .csv file and of the figure to create")
}
ggsave(
  filenames[2], plot_outcome(read.csv(filenames[1])),
  width = 9, height = 9, dpi = 100
)
