#!/usr/bin/env Rscript
#
# Create the page with the results of the example games, with its figures.
#
# Usage, from the main folder, after the calculation and the simulation are run:
#
#   Rscript figures/create_example_games_page.R

source("figures/functions.R")

games <- c(
  no_danger = "No danger",
  luck_test = "Luck test",
  two_fights = "Two fights",
  different_streets = "Different streets"
)

# These have the rules that the example games do not have
test_games <- c(
  equipment = "Equipment",
  fights = "Fights",
  shops_and_games = "Shops and games",
  walking_back = "Walking back"
)

# The fallback of the stopping rule, for the games with fights
games_without_luck_in_fights <- c(
  two_fights_without_luck_in_fights = "Two fights",
  equipment_without_luck_in_fights = "Equipment",
  fights_without_luck_in_fights = "Fights",
  walking_back_without_luck_in_fights = "Walking back"
)

figures_folder <- "docs/example_games"
dir.create(figures_folder, showWarnings = FALSE)

# Figures S1 and S2 are in the supplementary materials
figure_index <- 2
table_index <- 0

page <- c(
  "# Results of the example games",
  "",
  "<!-- Do not edit: created by figures/create_example_games_page.R -->",
  "",
  "These are the results of the four example games,",
  "which are described in [an earlier version of the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f20fca8d5a84cb7764b2ea16313fc37f58b4d63f/docs/methods.md#example-games).",
  "These are shown in the same way as the results of the actual game."
)

for (game in names(games)) {
  results_folder <- file.path("calculation", "results", game)
  characters <- read_characters(file.path(results_folder, "characters.csv"))
  potions <- read.csv(file.path(results_folder, "potions.csv"))
  streets <- read.csv(file.path(results_folder, "streets.csv"))

  chance_filename <- paste0(game, "_chance_to_win.png")
  street_filename <- paste0(game, "_best_street.png")
  save_figure(plot_chance_to_win(characters), file.path(figures_folder, chance_filename))
  save_figure(plot_best_street(characters), file.path(figures_folder, street_filename))

  title <- games[[game]]
  description <- paste0("the example game '", title, "'")
  page <- c(
    page, "",
    paste("##", title), "",
    paste0("Figure S", figure_index + 1, " and Table S", table_index + 1,
           " show the chance to win,"),
    paste0("Figure S", figure_index + 2, " and Table S", table_index + 2,
           " show the best street."), "",
    paste0("![The chance to win per character for ", description, "](example_games/",
           chance_filename, ")"), "",
    paste0("> Figure S", figure_index + 1, ": the chance to win ", description, ","),
    "> per initial condition, skill, luck and potion", "",
    create_potions_table(potions), "",
    paste0("> Table S", table_index + 1, ": the lowest, highest and average chance to win"),
    paste0("> ", description, " per potion"), "",
    paste0("![The best street per character for ", description, "](example_games/",
           street_filename, ")"), "",
    paste0("> Figure S", figure_index + 2, ": the best street in ", description, ","),
    "> per initial condition, skill, luck and potion", "",
    create_streets_table(streets), "",
    paste0("> Table S", table_index + 2, ": the average chance to win"),
    paste0("> ", description, " per street,"),
    "> when picking the best potion"
  )
  figure_index <- figure_index + 2
  table_index <- table_index + 2
}

# One row per game. The calculated chances are in the file with that name
summarize_games <- function(game_names, chances_filename) {
  do.call(rbind, lapply(names(game_names), function(game) {
    results_folder <- file.path("calculation", "results", game)
    comparison <- compare_simulation(
      read.csv(file.path(results_folder, chances_filename)),
      read.csv(file.path(results_folder, "simulation.csv"))
    )
    cbind(game = game_names[[game]], summarize_simulation(comparison))
  }))
}

summaries <- summarize_games(games, "characters.csv")
test_summaries <- summarize_games(test_games, "chances.csv")
without_luck_summaries <- summarize_games(games_without_luck_in_fights, "chances.csv")
n_test_characters <- unique(c(test_summaries$n_characters, without_luck_summaries$n_characters))
stopifnot(all(summaries$n_characters == 1188), length(n_test_characters) == 1)

page <- c(
  page, "",
  "## Simulation", "",
  "The computer game has played these example games,",
  "using the choices that were calculated to be the best.",
  "Table E3 compares the fraction of games won to the calculated chance to win,",
  "as described in [an earlier version of the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f20fca8d5a84cb7764b2ea16313fc37f58b4d63f/docs/methods.md#controls).",
  paste0(
    "A character differs if its p value is below ",
    format_number(get_corrected_alpha(1188)), "."
  ), "",
  create_simulation_table(summaries), "",
  "> Table E3: the simulation of the example games compared to the calculation,",
  "> with the biggest difference between the fraction of games won",
  "> and the chance to win of all 1188 characters", "",
  "## Test games", "",
  "The computer game has also played four test games,",
  "that have the rules that the example games do not have,",
  "which are described in [an earlier version of the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f20fca8d5a84cb7764b2ea16313fc37f58b4d63f/docs/methods.md#test-games).",
  paste("Table E4 shows this for", n_test_characters, "of the 1188 characters."),
  paste0(
    "A character differs if its p value is below ",
    format_number(get_corrected_alpha(n_test_characters)), "."
  ), "",
  create_simulation_table(test_summaries), "",
  "> Table E4: the simulation of the test games compared to the calculation,",
  "> with the biggest difference between the fraction of games won",
  paste("> and the chance to win of", n_test_characters, "characters"), "",
  "## Without luck in fights", "",
  "If the calculation takes too long or needs too much memory,",
  "it is done again without the use of luck in fights,",
  "as described in [an earlier version of the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f20fca8d5a84cb7764b2ea16313fc37f58b4d63f/docs/methods.md#stopping-rule).",
  "Table E5 shows the simulation of this for the games with fights,",
  "for the same characters as in Table E4.", "",
  create_simulation_table(without_luck_summaries), "",
  "> Table E5: as Table E4, for the games with fights,",
  "> where the player never uses luck in a fight"
)

writeLines(page, "docs/example_games_results.md")

# The page is created first, as it shows what is wrong
verdicts <- c(summaries$verdict, test_summaries$verdict, without_luck_summaries$verdict)
if (any(verdicts != "Passed")) {
  stop("the simulation does not match the calculation, see docs/example_games_results.md")
}
