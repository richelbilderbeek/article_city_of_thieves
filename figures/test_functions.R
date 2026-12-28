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
