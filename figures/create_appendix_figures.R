#!/usr/bin/env Rscript
#
# Create the figures of the appendices,
# from the files that are created by scripts/create_encounters.sh
#
# Usage, from the main folder:
#
#   Rscript figures/create_appendix_figures.R

source("figures/functions.R")

results_folder <- "calculation/results/encounters"
figures_folder <- "docs/encounters"

# The best and worst player have the best and worst dice rolls, and the initial sword and shield
best_player <- c(skill = 12, condition = 24)
worst_player <- c(skill = 7, condition = 14)

read_outcome <- function(name) {
  read.csv(file.path(results_folder, paste0(name, ".csv")))
}

save_figures <- function(outcome, name) {
  for (player in list(best_player, worst_player)) {
    filename <- paste0(name, "_for_", paste(player, collapse = "_"), ".png")
    ggsave(
      file.path(figures_folder, filename),
      plot_outcome_of_player(outcome, player[["skill"]], player[["condition"]]),
      width = 9, height = 5, dpi = 100
    )
  }
  # For all players
  ggsave(
    file.path(figures_folder, paste0(name, ".png")),
    plot_outcome(outcome),
    width = 9, height = 9, dpi = 100
  )
}

# Two moon dogs, mummy, two death hawks, two zombies and three skeletons
encounters <- c(
  "9_9_2_10_7_2", "7_12_2", "4_5_2_5_4_2", "6_6_2_6_7_2", "7_7_2_7_7_2_7_7_2"
)
for (name in encounters) save_figures(read_outcome(name), name)

# The orc, giant snake, wolf, pygmy, ape man and cave troll
random_monsters <- c("3_3_2", "4_6_2", "5_5_2", "4_4_2", "7_6_2", "8_7_2")
save_figures(average_outcomes(lapply(random_monsters, read_outcome)), "chapter_431")
