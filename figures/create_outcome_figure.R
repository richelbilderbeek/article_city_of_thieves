#!/usr/bin/env Rscript
#
# Create a figure of the outcome of an encounter,
# from a file that is created by calculation/src/bin/calculate_outcome.rs
#
# Usage, from the main folder, for all players:
#
#   Rscript figures/create_outcome_figure.R \
#     calculation/results/encounters/9_9_2_10_7_2.csv docs/encounters/9_9_2_10_7_2.png
#
# Or for a player with a certain skill and condition at the start, here 12 and 24:
#
#   Rscript figures/create_outcome_figure.R \
#     calculation/results/encounters/7_12_2.csv docs/encounters/7_12_2_for_12_24.png 12 24
#
# When there are multiple .csv files, the encounter is with one of these monsters,
# where each is equally likely: the figure shows the average

source("figures/functions.R")

arguments <- commandArgs(trailingOnly = TRUE)
is_results <- grepl("\\.csv$", arguments)
others <- arguments[!is_results]
if (!any(is_results) || !length(others) %in% c(1, 3)) {
  stop(
    "give the name of one or more .csv files and of the figure to create, ",
    "and optionally the skill and condition of the player"
  )
}
outcome <- average_outcomes(lapply(arguments[is_results], read.csv))
if (length(others) == 1) {
  ggsave(others[1], plot_outcome(outcome), width = 9, height = 9, dpi = 100)
} else {
  statistics <- as.numeric(others[2:3])
  ggsave(
    others[1], plot_outcome_of_player(outcome, statistics[1], statistics[2]),
    width = 9, height = 5, dpi = 100
  )
}
