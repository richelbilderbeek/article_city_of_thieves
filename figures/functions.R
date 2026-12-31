# Functions to create the figures and tables from the results of the calculation

library(ggplot2)

# Two chances are called equal if these differ by less than this value,
# as described in the methods
tolerance <- 1e-6

street_names <- c(
  clock_street = "Clock Street",
  key_street = "Key Street",
  market_street = "Market Street"
)

# From the Okabe-Ito palette, which can be read by the colorblind
best_street_colors <- c(
  "Clock Street" = "#E69F00",
  "Key Street" = "#56B4E9",
  "Market Street" = "#009E73",
  "Two streets are equally good" = "#CC79A7",
  "All streets are equally good" = "#999999"
)

read_characters <- function(filename) {
  characters <- read.csv(filename)
  stopifnot(nrow(characters) == 1188)
  characters$best_street <- factor(
    apply(
      characters[, paste0("p_", names(street_names))], 1, get_best_street
    ),
    levels = names(best_street_colors)
  )
  characters$potion_label <- factor(
    paste(characters$potion, "potion"),
    levels = paste(c("health", "skill", "luck"), "potion")
  )
  characters$luck_label <- factor(
    paste("luck", characters$luck),
    levels = paste("luck", sort(unique(characters$luck)))
  )
  characters
}

# The name of the best street, from the chances to win of the three streets,
# in the order of the street names
get_best_street <- function(chances) {
  is_best <- max(chances) - chances < tolerance
  if (sum(is_best) == 3) return("All streets are equally good")
  if (sum(is_best) == 2) return("Two streets are equally good")
  unname(street_names[is_best])
}

# Show a value per character, as used by both figures
plot_characters <- function(characters, value_name) {
  ggplot(characters, aes(x = condition, y = skill, fill = .data[[value_name]])) +
    geom_tile(color = "white", linewidth = 0.2) +
    facet_grid(luck_label ~ potion_label) +
    scale_x_continuous("Initial condition", breaks = seq(14, 24, 2), expand = c(0, 0)) +
    scale_y_continuous("Initial skill", breaks = c(4, 6, 8), expand = c(0, 0)) +
    theme_bw(base_size = 12) +
    theme(panel.grid = element_blank(), legend.position = "bottom")
}

# As Figure 1 in the results
plot_chance_to_win <- function(characters) {
  plot_characters(characters, "p_win") +
    scale_fill_viridis_c(
      "Chance to win", limits = c(0, 1), labels = scales::percent
    ) +
    guides(fill = guide_colorbar(barwidth = 15))
}

# As Figure 2 in the results
plot_best_street <- function(characters) {
  plot_characters(characters, "best_street") +
    scale_fill_manual("Best street", values = best_street_colors)
}

# Show the outcome of an encounter, as calculated by calculate_outcome.rs:
# all columns are shown, as the skill at the end equals the skill at the start
plot_outcome <- function(outcome) {
  stopifnot(outcome$start_skill == outcome$end_skill)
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

save_figure <- function(plot, filename) {
  ggsave(filename, plot, width = 7, height = 7, dpi = 100)
}

# Never round a chance to 0% or 100% when it is not
format_chance <- function(chance) {
  text <- sprintf("%.1f%%", 100 * chance)
  text[chance < 1 - 1e-9 & text == "100.0%"] <- "Nearly 100%"
  text[chance > 1e-9 & text == "0.0%"] <- "Nearly 0%"
  text[chance >= 1 - 1e-9] <- "100%"
  text[chance <= 1e-9] <- "0%"
  text
}

to_sentence_case <- function(text) {
  paste0(toupper(substring(text, 1, 1)), substring(text, 2))
}

create_markdown_table <- function(table) {
  c(
    paste(colnames(table), collapse = "|"),
    paste(rep("---", ncol(table)), collapse = "|"),
    apply(table, 1, paste, collapse = "|")
  )
}

# As Tables 1 and 2 in the results
create_potions_table <- function(potions) {
  create_markdown_table(data.frame(
    Potion = to_sentence_case(potions$potion),
    Lowest = format_chance(potions$lowest_p_win),
    Highest = format_chance(potions$highest_p_win),
    Average = format_chance(potions$average_p_win),
    `\`H_1\`` = to_sentence_case(potions$h_1),
    `\`H_2\`` = to_sentence_case(potions$h_2),
    check.names = FALSE
  ))
}

# As Table 3 in the results
create_streets_table <- function(streets) {
  create_markdown_table(data.frame(
    Street = unname(street_names[streets$street]),
    Average = format_chance(streets$average_p_win),
    `\`H_3\`` = to_sentence_case(streets$h_3),
    check.names = FALSE
  ))
}

# Compare the simulation to the calculation, as described in the methods.
# Per character, an exact binomial test determines if the fraction of games won
# differs from the calculated chance to win.
compare_simulation <- function(characters, simulation) {
  statistics <- c("condition", "skill", "luck", "potion")
  stopifnot(all(characters[, statistics] == simulation[, statistics]))
  # A chance can be slightly more than 1 due to rounding
  p_win <- pmin(pmax(characters$p_win, 0), 1)
  p_value <- mapply(
    function(n_games_won, n_games, p) binom.test(n_games_won, n_games, p)$p.value,
    simulation$n_games_won, simulation$n_games, p_win
  )
  data.frame(
    simulation[, statistics],
    p_win = p_win,
    simulated_p_win = simulation$n_games_won / simulation$n_games,
    n_games = simulation$n_games,
    p_value = p_value
  )
}

# The type 1 error level, with a Bonferroni correction
get_corrected_alpha <- function(n_characters) 0.01 / n_characters

# One row of the table that shows if the simulation matches the calculation
summarize_simulation <- function(comparison) {
  corrected_alpha <- get_corrected_alpha(nrow(comparison))
  data.frame(
    n_characters = nrow(comparison),
    n_games = unique(comparison$n_games),
    biggest_difference = max(abs(comparison$p_win - comparison$simulated_p_win)),
    lowest_p_value = min(comparison$p_value),
    n_different = sum(comparison$p_value < corrected_alpha),
    verdict = ifelse(any(comparison$p_value < corrected_alpha), "Failed", "Passed")
  )
}

create_simulation_table <- function(summaries) {
  create_markdown_table(data.frame(
    Game = summaries$game,
    `Games per character` = format(summaries$n_games, big.mark = ",", trim = TRUE, scientific = FALSE),
    `Biggest difference` = sprintf("%.2f%%", 100 * summaries$biggest_difference),
    `Lowest p value` = format_p_value(summaries$lowest_p_value),
    `Characters that differ` = summaries$n_different,
    Verdict = summaries$verdict,
    check.names = FALSE
  ))
}

# Never show a p value as 0
format_p_value <- function(p_value) {
  ifelse(p_value < 1e-7, "< 0.0000001", format_number(p_value))
}

format_number <- function(x) {
  vapply(x, function(value) format(signif(value, 2), scientific = FALSE), "")
}
