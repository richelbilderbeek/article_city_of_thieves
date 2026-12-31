#!/usr/bin/env Rscript
#
# Test the functions that create the figures and tables.
#
# Usage, from the main folder:
#
#   Rscript figures/test_functions.R

library(testthat)
source("figures/functions.R")

test_that("the best street is found", {
  expect_equal(get_best_street(c(1.0, 0.9, 0.0)), "Clock Street")
  expect_equal(get_best_street(c(0.8, 0.9, 0.0)), "Key Street")
  expect_equal(get_best_street(c(0.8, 0.9, 0.95)), "Market Street")
  expect_equal(get_best_street(c(0.9, 0.9, 0.0)), "Two streets are equally good")
  expect_equal(get_best_street(c(0.9, 0.9, 0.9)), "All streets are equally good")
})

test_that("chances that differ less than the tolerance are equal", {
  expect_equal(get_best_street(c(0.9, 0.9 + 1e-7, 0.0)), "Two streets are equally good")
  expect_equal(get_best_street(c(0.9, 0.9 + 1e-5, 0.0)), "Key Street")
})

test_that("chances are never rounded to 0% or 100%", {
  expect_equal(
    format_chance(c(0, 1e-5, 0.58333, 0.99999, 1)),
    c("0%", "Nearly 0%", "58.3%", "Nearly 100%", "100%")
  )
})

test_that("a Markdown table is created", {
  expect_equal(
    create_markdown_table(data.frame(A = c("a", "b"), B = c("1", "2"))),
    c("A|B", "---|---", "a|1", "b|2")
  )
})

test_that("each kind of best street has a color", {
  expect_true(all(street_names %in% names(best_street_colors)))
  expect_equal(anyDuplicated(best_street_colors), 0)
})

test_that("the versions are those described in the methods", {
  expect_equal(as.character(getRversion()), "4.3.3")
  expect_equal(as.character(packageVersion("ggplot2")), "3.4.4")
})

create_characters <- function(p_win) {
  data.frame(condition = 14, skill = 4, luck = 7, potion = c("health", "skill"), p_win = p_win)
}

create_simulation <- function(n_games_won) {
  data.frame(
    condition = 14, skill = 4, luck = 7, potion = c("health", "skill"),
    n_games = 1000, n_games_won = n_games_won
  )
}

test_that("a simulation that matches the calculation passes", {
  comparison <- compare_simulation(create_characters(c(0.5, 1.0)), create_simulation(c(510, 1000)))
  expect_equal(comparison$p_value[1], binom.test(510, 1000, 0.5)$p.value)
  expect_equal(comparison$p_value[2], 1)
  summary <- summarize_simulation(comparison)
  expect_equal(summary$verdict, "Passed")
  expect_equal(summary$biggest_difference, 0.01)
})

test_that("a simulation that differs for one character fails", {
  comparison <- compare_simulation(create_characters(c(0.5, 0.5)), create_simulation(c(600, 500)))
  summary <- summarize_simulation(comparison)
  expect_equal(summary$verdict, "Failed")
  expect_equal(summary$n_different, 1)
})

test_that("losing one game fails when the chance to win is 100%", {
  comparison <- compare_simulation(create_characters(c(1.0, 1.0)), create_simulation(c(999, 1000)))
  expect_equal(summarize_simulation(comparison)$verdict, "Failed")
})

test_that("a rounding error does not matter", {
  comparison <- compare_simulation(
    create_characters(c(1 + 1e-15, 1.0)), create_simulation(c(1000, 1000))
  )
  expect_equal(summarize_simulation(comparison)$verdict, "Passed")
})

test_that("the characters must be the same", {
  simulation <- create_simulation(c(500, 500))
  simulation$luck <- 8
  expect_error(compare_simulation(create_characters(c(0.5, 0.5)), simulation))
})

test_that("the corrected alpha is that of the methods", {
  expect_equal(signif(get_corrected_alpha(1188), 2), 0.0000084)
})

test_that("a p value is never shown as 0", {
  expect_equal(format_p_value(c(0, 0.00123, 1)), c("< 0.0000001", "0.0012", "1"))
})

test_that("all outcomes of an encounter are shown", {
  outcome <- read.csv("calculation/results/encounters/9_9_2_10_7_2.csv")
  plot <- plot_outcome(outcome)
  expect_equal(nrow(ggplot2::layer_data(plot)), nrow(outcome))
  expect_equal(nlevels(plot$data$skill_label), 19)
})
