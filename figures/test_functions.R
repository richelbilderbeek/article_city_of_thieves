#!/usr/bin/env Rscript
#
# Test the functions that create the figures and tables.
#
# Usage, from the main folder:
#
#   Rscript figures/test_functions.R

library(testthat)
source("figures/functions.R")

test_that("chances are never rounded to 0%", {
  expect_equal(format_chance(c(0, 1e-5, 0.58333, 1)), c("0.0%", "<0.1%", "58.3%", "100.0%"))
})

test_that("all outcomes of an encounter are shown", {
  outcome <- read.csv("calculation/results/encounters/9_9_2_10_7_2.csv")
  plot <- plot_outcome(outcome)
  expect_equal(nrow(ggplot2::layer_data(plot)), nrow(outcome))
  expect_equal(nlevels(plot$data$skill_label), 19)
})

test_that("only the outcomes of the player with that skill and condition are shown", {
  outcome <- read.csv("calculation/results/encounters/7_12_2.csv")
  plot <- plot_outcome_of_player(outcome, skill = 12, condition = 24)
  expect_equal(plot$data$end_condition, seq(0, 24, 2))
  expect_equal(sum(plot$data$p), 1)
  expect_error(plot_outcome_of_player(outcome, skill = 12, condition = 25))
})
