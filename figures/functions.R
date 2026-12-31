# Functions to create the figures from the results of the calculation

library(ggplot2)

# Never show a chance as 0% when it is not
format_chance <- function(chance) {
  ifelse(chance > 0 & chance < 0.0005, "<0.1%", sprintf("%.1f%%", 100 * chance))
}

# Show the outcome of an encounter, as calculated by calculate_outcome.rs:
# all columns are shown, as the skill at the end equals the skill at the start
plot_outcome <- function(outcome) {
  stopifnot(outcome$start_skill == outcome$end_skill)
  # A chance can be slightly more than 1 due to rounding
  outcome$p <- pmin(outcome$p, 1)
  outcome$skill_label <- factor(
    paste("skill", outcome$start_skill),
    levels = paste("skill", sort(unique(outcome$start_skill)))
  )
  ggplot(outcome, aes(x = start_condition, y = end_condition, fill = p)) +
    geom_tile() +
    facet_wrap(~ skill_label, ncol = 5) +
    scale_x_continuous("Condition at the start", breaks = seq(4, 24, 4), expand = c(0, 0)) +
    scale_y_continuous(
      "Condition at the end", breaks = seq(0, 24, 4),
      labels = c("Lost", seq(4, 24, 4)), expand = c(0, 0)
    ) +
    scale_fill_viridis_c("Chance", limits = c(0, 1), labels = scales::percent) +
    guides(fill = guide_colorbar(barwidth = 15)) +
    theme_bw(base_size = 12) +
    theme(panel.grid = element_blank(), legend.position = "bottom")
}

# Show the outcome of an encounter for a player with a certain skill and condition at the start.
# The y axis is always the same, so that figures can be compared
plot_outcome_of_player <- function(outcome, skill, condition) {
  outcome <- outcome[
    outcome$start_skill == skill & outcome$start_condition == condition,
  ]
  stopifnot(nrow(outcome) > 0)
  ggplot(outcome, aes(x = end_condition, y = p)) +
    geom_col(aes(fill = end_condition == 0), width = 1.6, show.legend = FALSE) +
    geom_text(aes(label = format_chance(p)), vjust = -0.5, size = 3) +
    scale_fill_manual(values = c("FALSE" = "#0072B2", "TRUE" = "#D55E00")) +
    scale_x_continuous(
      "Condition at the end", breaks = outcome$end_condition,
      labels = ifelse(outcome$end_condition == 0, "Lost", outcome$end_condition)
    ) +
    scale_y_continuous(
      "Chance", labels = scales::percent, limits = c(0, 1.05),
      breaks = seq(0, 1, 0.25), expand = c(0, 0)
    ) +
    theme_bw(base_size = 12) +
    theme(panel.grid.major.x = element_blank(), panel.grid.minor = element_blank())
}

# The outcome of an encounter with one of multiple monsters, that are equally likely
average_outcomes <- function(outcomes) {
  sums <- aggregate(
    p ~ start_skill + start_condition + end_skill + end_condition,
    data = do.call(rbind, outcomes), FUN = sum
  )
  sums$p <- sums$p / length(outcomes)
  sums[order(sums$start_skill, sums$start_condition, sums$end_condition), ]
}
