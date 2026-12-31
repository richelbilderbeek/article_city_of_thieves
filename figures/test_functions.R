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

test_that("the outcomes of equally likely monsters are averaged", {
  to_outcome <- function(end_condition, p) {
    data.frame(start_skill = 9, start_condition = 2, p, end_skill = 9, end_condition)
  }
  average <- average_outcomes(list(to_outcome(c(0, 2), c(0.4, 0.6)), to_outcome(2, 1)))
  expect_equal(average$end_condition, c(0, 2))
  expect_equal(average$p, c(0.2, 0.8))
})

test_that("no outcome is shown in grey, as a chance that is unknown", {
  outcome <- read.csv("calculation/results/encounters/7_7_2_7_7_2_7_7_2.csv")
  expect_true(any(outcome$p > 1))
  expect_false("grey50" %in% ggplot2::layer_data(plot_outcome(outcome))$fill)
})
