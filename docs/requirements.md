# Requirements

These are the requirements of the paper.
This is a sketch, based on the content of this website
and on what is expected of a scientific paper in general.

The status of a requirement is 'Done' or 'To do'.
Its proof is a numbered list of quotes, that link to those lines in the paper,
or of links to the code or its version history.
The proof of a requirement that is still to do links to its GitHub issue,
and describes what is missing if a part of it is there already.
Add, change or remove requirements here.
Requirements that are no longer needed are removed.

## 1. Requirements

The requirements of these requirements.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R1.1 | All requirements are kept in [`docs/requirements.md`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/docs/requirements.md), in a table for each section | Done | 1: [A test](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/scripts/test_requirements.py#L92) |
| R1.1.1 | A table of requirements has the columns 'ID' (such as `R1.1`), 'Requirement' (its text), 'Status' and 'Proof' | Done | 1: [A test](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/scripts/test_requirements.py#L97) |
| R1.1.2 | The status of a requirement is 'Done' or 'To do' | Done | 1: [A test](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/scripts/test_requirements.py#L104) |
| R1.1.3 | The 'Proof' column links to one or more pieces of proof that the requirement is done: a quote from the paper, the code or its version history, a test in the code, a screenshot or a GitHub issue that has been closed with success | Done | 1: [A test](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/scripts/test_requirements.py#L108) |
| R1.1.4 | The pieces of proof are numbered, e.g. '1, 2, 3' | Done | 1: [A test](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/scripts/test_requirements.py#L120) |
| R1.1.5 | The proof for a requirement with the 'To do' status always links to a GitHub issue | Done | 1: [A test](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/scripts/test_requirements.py#L126) |
| R1.2 | Each requirement has a number, `Ra.b`, where `a` is its section and `b` its place in the section (and `Ra.b.c` for a part of a requirement) | Done | 1: [A test](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/scripts/test_requirements.py#L132) |
| R1.2.1 | Each requirement that is done is tested by one minimal test, of which the documentation says which requirement it tests, such as `Tests R1.2: ...` | Done | 1: [A test](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/scripts/test_requirements.py#L139) |
| R1.3 | The section headings are numbered successively, starting at 1, such as '1. Requirements'. The requirements of a section start with the number of their section, such as `R1.`, and are numbered successively, as are their parts | Done | 1: [A test](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/scripts/test_requirements.py#L144) |
| R1.4 | When a requirement mentions another section, such as [the abstract](#3-abstract) or [the badges](#16-badges), it links to that section | Done | 1: [A test](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/scripts/test_requirements.py#L159) |

## 2. Title and authors

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R2.1 | The paper has a title that describes its topic | Done | 1: ['City of Thieves solved'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L1) |
| R2.2 | The paper lists its authors, with their affiliations | Done | 1: ['Richèl J.C. Bilderbeek'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/16c107fd0a1495004e862f00fca06ab7de5bf7d8/docs/README.md?plain=1#L3)<br>2: ['Affiliation: NBIS (National Bioinformatics Infrastructure Sweden)'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/16c107fd0a1495004e862f00fca06ab7de5bf7d8/docs/README.md?plain=1#L5) |
| R2.3 | The paper mentions the corresponding author, with contact details | Done | 1: ['Corresponding author: Richèl J.C. Bilderbeek, <richel.bilderbeek@nbis.se>'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/16c107fd0a1495004e862f00fca06ab7de5bf7d8/docs/README.md?plain=1#L7) |
| R2.4 | The paper has keywords | Done | 1: ['Keywords: City of Thieves, dynamic programming, gamebook, optimal strategy, preregistration, text adventure'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/b1cbfd9eb94802639d46ed4a062fd94c73cd0f69/docs/README.md?plain=1#L17-L18) |

## 3. Abstract

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R3.1 | The abstract introduces the topic | Done | 1: ['City of Thieves is a text adventure in the form of a book.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L9) |
| R3.2 | The abstract describes the problem, i.e. what is unknown | Done | 1: ['The optimal strategy to beat this game is unknown'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L11) |
| R3.3 | The abstract describes the method in one or two sentences | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12) |
| R3.4 | The abstract describes the main result | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14). Missing: the main result, there is only a placeholder |
| R3.5 | The abstract describes the relevance of the main result | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R3.6 | The abstract can be understood without reading the rest of the paper | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |

## 4. Introduction

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R4.1 | The paper describes the goal of the research | Done | 1: ['Here I show the optimal strategy to beat this game for different amounts of luck involved.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L13-L14) |
| R4.2 | The paper describes why the research is relevant | Done | 1: ['answers all the questions a player of 'City of Thieves' may have, solving one more puzzle that has plagued humanity for decades.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/a52f95a6acc8b6e65dd86357d995438a8df5e51b/docs/introduction.md?plain=1#L183-L184) |
| R4.3 | The paper describes what is already known, with references to the literature | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12). Missing: a description of, and references to, related literature. The paper does describe that this is the first experiment |
| R4.4 | The paper describes the knowledge gap | Done | 1: ['It is an open question which potion is best to pick.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd/docs/introduction.md?plain=1#L89)<br>2: ['It is unknown which of these three streets results in the highest chance of success.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/introduction.md?plain=1#L173-L174) |
| R4.5 | The paper describes the claim by the author of the book that is challenged, with a reference | Done | 1: ['Ian Livingstone, in the 'Hints' section (page 16) of 'City of Thieves' `[Livingstone, 1983]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/introduction.md?plain=1#L7-L8) |
| R4.6 | The paper describes the rules of the game, in enough detail for a reader that does not know the book | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12). Missing: how a fight and a test of luck or skill are resolved |
| R4.7 | The paper defines each term before it is used, and describes which terms mean the same, such as 'health' and 'condition' | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12). Missing: definitions of terms such as 'epoch' and 'agent' |

## 5. Hypotheses

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R5.1 | The paper describes each research question as a testable hypothesis | Done | 1: ['`H_1`: the dice rolls at the start of the game do not influence the chance of winning the game, when the game is played optimally'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/hypotheses.md?plain=1#L3-L4)<br>2: ['`H_2`: the potion picked at the start of the game does not influence the chance of winning the game, when the game is played optimally'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/hypotheses.md?plain=1#L5-L6)<br>3: ['`H_3`: it does not matter which of the three streets is picked at the initial junction for the chance of winning the game, when the game is played optimally'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/hypotheses.md?plain=1#L7-L8) |
| R5.2 | The paper describes the reasoning behind each hypothesis | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12). Missing: the reasoning behind `H_2` and `H_3` |
| R5.3 | The paper describes, per hypothesis, which outcome accepts it and which outcome rejects it | Done | 1: ['If all values of `p_win` in a group are equal, `H_1` is accepted for that potion, else it is rejected.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L170-L171)<br>2: ['If the values of `p_win` are equal within each group, `H_2` is accepted, else it is rejected.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L177-L178)<br>3: ['If these three are equal for each character, `H_3` is accepted, else it is rejected.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L184-L185) |

## 6. Methods

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R6.1 | The methods are described in enough detail to be reproduced by others | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12). Missing: among others, the software used |
| R6.2 | The paper describes how the book is converted to a computer game and to a graph | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12). Missing: how this is done, the paper only describes that it is done |
| R6.3 | The paper describes all differences between the book and the computer game | Done | 1: ['There are some minor deviations from the book:'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/discussion.md?plain=1#L7) |
| R6.4 | The paper describes how the simulated player behaves automatically, i.e. when it eats provisions, drinks potions and uses luck | Done | 1: ['The player can also choose when to eat provisions, when to drink the potion and when to use luck in a fight, at all moments that the game allows this.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L69-L70) |
| R6.5 | The paper describes why its approach is used | Done | 1: ['I use a calculation, instead of training a computer by letting it play, as a calculation results in the true chance to win the game'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L19-L20) |
| R6.6 | The paper describes why and how the game is simplified | Done | 1: ['These are too many to try one by one.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L47)<br>2: ['an item is removed from a situation when it cannot be used anymore in any of the chapters that can still be reached.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L55-L56) |
| R6.7 | The paper describes the algorithm, with a reference | Done | 1: ['This calculation uses dynamic programming `[Bellman, 1957]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L27) |
| R6.8 | The paper describes the value of each parameter, and the reason for that value | Done | 1: ['This value is picked, as it is far smaller than any difference that matters to a player.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L96-L97)<br>2: ['This value is picked, as it is bigger than the error of the calculation and far smaller than any difference that matters to a player.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L163-L164)<br>3: ['as the standard error of the fraction of games won is then at most 0.0016.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L214) |
| R6.9 | The paper describes the variables that are measured, and which hypothesis each of these helps answer | Done | 1: ['The first variable is used to answer `H_1` and `H_2`.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L151)<br>2: ['The other three variables are used to answer `H_3`.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L152) |
| R6.10 | The paper describes the sample size, i.e. the number of characters and the number of runs per character | Done | 1: ['resulting in 1188 characters.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L140)<br>2: ['the computer game is played 100,000 times per character'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L209) |
| R6.11 | The paper describes the stopping rule | Done | 1: ['The calculation is done when all situations have a chance to win.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L234)<br>2: ['If the calculation takes more than 10 days of run-time, it is stopped'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L235-L236) |
| R6.12 | The paper describes the controls, and what is concluded if a control fails | Done | 1: ['There are four controls:'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L201)<br>2: ['In that case, no hypothesis is answered.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L228) |
| R6.13 | The paper describes how the chance to win the game is calculated mathematically | Done | 1: ['The chance to win the game is calculated for each situation:'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/bae15c26b6b837670183fea84651f662745bd140/docs/methods.md?plain=1#L61)<br>2: ['these are the chances to win of the game with different streets, calculated from the end to the start:'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/bae15c26b6b837670183fea84651f662745bd140/docs/methods.md?plain=1#L124-L125) |
| R6.14 | The paper describes the software used, with version numbers and references | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12). Missing: the version of the computer game. ['The calculation is done by a program written in Rust, version 1.100.1.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L304) and ['The figures and tables are created from these files by scripts written in R, version 4.3.3 `[R Core Team, 2024]`, using the package ggplot2, version 3.4.4 `[Wickham, 2016]`.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L326-L328) describe the rest |
| R6.15 | The paper describes the random number generator seeds used | Done | 1: ['Each character has its own random number generator seed, which is the index of that character, from 1 to and including 1188.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L215-L216) |
| R6.16 | The methods are not run on the actual game before the first phase of the paper is finished | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14). Missing: a finished first phase. The paper does [describe this rule](https://github.com/richelbilderbeek/article_city_of_thieves/blob/8e9a77d74c91021e5cc7a4620677c2e4cb987c7b/docs/discussion.md?plain=1#L64-L67) |
| R6.17 | The methods are tested on some simpler example games that follow identical rules, but are simple enough to reason about | Done | 1: [The tests on the four example games](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/tests/example_games.rs), which are run for each change of the code |
| R6.18 | The methods describe how the results of the simpler example games look like, which is done in the same way as for the full game | Done | 1: ['The results of the example games are shown in the same way as those of the actual game, i.e. with the same figures, tables and verdicts. This is what these look like:'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/methods.md?plain=1#L136-L138)<br>2: [the results of the example games](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/example_games_results.md) |

## 7. Statistics

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R7.1 | The paper describes one statistical test per hypothesis, or why no test is needed | Done | 1: ['Hence, no statistical tests are needed to answer the hypotheses.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L161) |
| R7.2 | The paper describes why each statistical test is suitable, including its assumptions | Done | 1: ['This test is suitable, as the games are independent and each of these has the same chance to be won.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L220-L221) |
| R7.3 | The paper describes the significance level, and the reason for that value | Done | 1: ['The type 1 error level (aka `alpha`) is 0.01, which is strict enough for a control.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L222) |
| R7.4 | The paper describes how multiple testing is corrected for | Done | 1: ['A Bonferroni correction is used to control for multiple testing, resulting in a corrected alpha value of 0.01 / 1188 = 0.0000084.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L223-L224) |
| R7.5 | The paper describes which data are excluded, if any, and why | Done | 1: ['No data is excluded.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L156) |
| R7.6 | The paper describes what is concluded if the calculation and the simulation disagree | Done | 1: ['If a control fails, for example when the calculation and the simulation disagree, there is an error in the calculation or in the computer game.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L226-L227) |

## 8. Results

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R8.1 | The paper describes the result of each hypothesis | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14). Missing: actual results |
| R8.2 | The paper describes the results of the controls | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R8.3 | The paper reports the test statistic, sample size, p value and effect size of each statistical test | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R8.4 | The paper reports the uncertainty of each estimate | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R8.5 | The results are described without interpretation, as this is done in the discussion | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R8.6 | The paper separates the preregistered analyses from exploratory analyses | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R8.7 | The paper has no example results left | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14). Missing: actual results, all current results are examples |

## 9. Figures and tables

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R9.1 | Each figure and table is numbered and is referred to in the text | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12). Missing: numbers for the tables in the methods |
| R9.2 | Each figure and table has a caption that can be understood without reading the text | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12) |
| R9.3 | Each figure has labelled axes and a legend | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12) |
| R9.4 | Each figure can be read by the colorblind | Done | 1: [The colors of the figures of the results](https://github.com/richelbilderbeek/article_city_of_thieves/blob/7355f5b6bf7a5a7dc1ab2a1438cc6bd9bc6ad713/figures/functions.R) are from the viridis and Okabe-Ito palettes<br>2: [The colors of Figure S2](https://github.com/richelbilderbeek/article_city_of_thieves/blob/7355f5b6bf7a5a7dc1ab2a1438cc6bd9bc6ad713/city_gate.dot) are from the Okabe-Ito palette, where each type of chapter also has a different shape. The other figures do not need color to be understood |
| R9.5 | A figure shows the chance to win the game, per combination of initial statistics and potion | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14). Missing: actual results, the current figures are examples |
| R9.6 | A figure shows the best street at the first junction, per combination of initial statistics and potion | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14). Missing: actual results, the current figures are examples |

## 10. Discussion and conclusions

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.1 | The paper answers each research question | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R10.2 | The conclusions are supported by the results | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R10.3 | The paper compares its results to the claim by the author of the book, and to the literature | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R10.4 | The paper describes the limitations of the research, and their consequences for the conclusions | Done | 1: ['Because the optimal strategy avoids this fight, I expect this has no consequence for our conclusions.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/discussion.md?plain=1#L18-L19) |
| R10.5 | The paper describes what is assumed about the provisions lasting the whole game | Done | 1: ['No assumption is made that the provisions last the whole game. Instead, the best moments to eat these are calculated, which takes into account that provisions can run out.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/discussion.md?plain=1#L21-L23) |
| R10.6 | The paper describes possible future research | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12) |

## 11. Open science

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.1 | The paper links to its preregistration | Done | 1: ['Preregistration at Open Science Foundation'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L3) |
| R11.2 | The paper describes what the authors knew about the data before the preregistration | Done | 1: ['The author is familiar with the book, as he played the book as a kid, and played the game as an adult.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/discussion.md?plain=1#L29-L31)<br>2: ['There has been an informal attempt to solve the game for an optimal character'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/discussion.md?plain=1#L33)<br>3: ['Hence, the author expects that `H_1` will be rejected. This was only one fight: the experiment itself has not been run.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/a10333ea424c1339bbd7446b64cf0dd762c54fe2/docs/discussion.md?plain=1#L60-L61) |
| R11.3 | The paper describes all deviations from the preregistration | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R11.4 | The paper describes where the code can be found, at a fixed version | To do | [#13](https://github.com/richelbilderbeek/article_city_of_thieves/issues/13) |
| R11.5 | The paper describes where the data can be found | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R11.6 | The code and data have a license that allows reuse | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14). Missing: the code and data, the repository itself does have a license |
| R11.7 | The experiment is not run before the first phase of the paper is finished. This assures that the author has no idea about the outcome | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14). Missing: a finished first phase. The experiment has not been run yet, although [something is known about the outcome of `H_1`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/a10333ea424c1339bbd7446b64cf0dd762c54fe2/docs/discussion.md?plain=1#L60) |
| R11.8 | The method must be fully reproducible | To do | [#13](https://github.com/richelbilderbeek/article_city_of_thieves/issues/13). Missing: the version of the computer game, and the parts of the program that the actual game needs |
| R11.9 | All scripts needed to run any code for this research are public | To do | [#13](https://github.com/richelbilderbeek/article_city_of_thieves/issues/13). Missing: the scripts for the simulation. [The Rust program](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/calculation), [the R scripts](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/figures) and [the scripts to run these](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/scripts) are public |

## 12. Statements

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.1 | The paper describes the contribution of each author | Done | 1: ['RJCB is the only author of the manuscript.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/b1cbfd9eb94802639d46ed4a062fd94c73cd0f69/docs/acknowledgements.md?plain=1#L3) |
| R12.2 | The paper acknowledges those that helped, but are not an author | Done | 1: ['together with Jeroen Niemandal, Carmen IJsebaart and Greg Fivash.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L5-L6)<br>2: ['RJCB would like to thank the publisher of City Of Thieves'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L8-L9) |
| R12.3 | The paper describes the permission by the publisher of the book to convert it to a game | Done | 1: ['allowed the conversion from book to game, as long as the game would be free, i.e. not commercial.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L9-L10) |
| R12.4 | The paper describes the funding, or that there was none | Done | 1: ['This work is not funded.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/b1cbfd9eb94802639d46ed4a062fd94c73cd0f69/docs/acknowledgements.md?plain=1#L14) |
| R12.5 | The paper describes the competing interests, or that there are none | Done | 1: ['The author declares that there are no competing interests.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/b1cbfd9eb94802639d46ed4a062fd94c73cd0f69/docs/acknowledgements.md?plain=1#L18) |
| R12.6 | The paper describes if and how artificial intelligence was used to write it | Done | 1: ['To check if the requirements are fulfilled'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L10)<br>2: ['To fix the spelling and/or grammar of the text'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L11)<br>3: ['To point out inconsistencies in the text and, after asking the author, to make the text consistent'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L12)<br>4: ['To add small clarifications, after asking the author'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L13)<br>5: ['To suggest the calculation and the example games described in the methods, which were accepted by the author'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/bae15c26b6b837670183fea84651f662745bd140/docs/supplementary_materials.md?plain=1#L14-L15)<br>6: ['To rewrite the methods, results, discussion and supplementary materials to this calculation, upon request of the author'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L15-L16)<br>7: ['To write and test the program that does the calculation, and the scripts that create the figures and tables, upon request of the author'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/supplementary_materials.md?plain=1#L16-L17) |

## 13. References

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.1 | Each claim that is not shown by the paper itself has a reference | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12). Missing: among others, a source for Q learning |
| R13.2 | Each reference is cited in the text, and each citation is in the list of references | Done | 1: ['`[Bellman, 1957]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L27)<br>2: ['`[R Core Team, 2024]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L327)<br>3: ['`[Wickham, 2016]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L328)<br>4: ['`[Livingstone, 1983]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/introduction.md?plain=1#L8)<br>5: [The list of references, which has these four](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/references.md) |
| R13.3 | Each reference has a DOI or URL, when available | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12). Missing: a DOI or URL for `[Bellman, 1957]` and `[Livingstone, 1983]` |
| R13.4 | The paper describes the source of each image made by others | Done | 1: ['Cover of the first edition, featuring art by Iain McCaig'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L14) |
| R13.5 | Sources are properly cited | Done | 1: ['`[Bellman, 1957]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L27)<br>2: ['`[R Core Team, 2024]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L327)<br>3: ['`[Wickham, 2016]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L328)<br>4: ['`[Livingstone, 1983]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/introduction.md?plain=1#L8) |
| R13.6 | Sources are cited using `[author(s), year]`, i.e. they are in `code case` | Done | 1: ['`[Bellman, 1957]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L27)<br>2: ['`[R Core Team, 2024]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L327)<br>3: ['`[Wickham, 2016]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/methods.md?plain=1#L328)<br>4: ['`[Livingstone, 1983]`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/introduction.md?plain=1#L8) |
| R13.7 | If a source is cited, the full citation can be found at the References page | Done | 1: [The list of references, which has all four cited sources](https://github.com/richelbilderbeek/article_city_of_thieves/blob/cb539957ad994086f7cb072ecb5c1d0f956507a9/docs/references.md) |

## 14. Language and form

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R14.1 | The paper is written in correct English, without spelling errors | Done | 1: [All spelling and grammar errors that were found are fixed](https://github.com/richelbilderbeek/article_city_of_thieves/commit/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd) |
| R14.2 | The paper follows the author guidelines of the journal it is submitted to | To do | [#12](https://github.com/richelbilderbeek/article_city_of_thieves/issues/12) |
| R14.3 | The supplementary materials contain the details that are not needed to follow the paper, and are referred to in the text | Done | 1: ['See Supplementary materials chapter 'Getting into the city' for this optimal route'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L207-L208) |

## 15. AI policy

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R15.1 | The paper is transparent in its AI usage | Done | 1: ['AI agents are used in all parts of this paper in a transparent way, as the `git` commit history shows the author of each commit.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/65058b9ddb2b83161db7009eac059b12e0e92161/docs/supplementary_materials.md?plain=1#L5-L6) |
| R15.2 | The version commit history is transparent in who/what authored a commit | Done | 1: [The commit history, which shows the author of each commit](https://github.com/richelbilderbeek/article_city_of_thieves/commits/07099118dfec9947842659a0a4236928c7be0ab2)<br>2: [A commit by the author of the paper](https://github.com/richelbilderbeek/article_city_of_thieves/commit/e169f01c803af63f2fbf22327f345a1b1de1a78e)<br>3: [A commit by a contributor](https://github.com/richelbilderbeek/article_city_of_thieves/commit/819637c64d6972e634635b0c9a86df9ef0f9f059)<br>4: [A commit by an AI agent](https://github.com/richelbilderbeek/article_city_of_thieves/commit/07099118dfec9947842659a0a4236928c7be0ab2) |
| R15.3 | The paper is mostly written by a human. An AI agent is mostly used to check if all requirements are fulfilled. AI agents are used for small modifications to the text, and for bigger ones only upon request of the author | Done | 1: [The AI policy, which describes what AI agents did](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L3-L18)<br>2: [The commit history, which shows who authored each change](https://github.com/richelbilderbeek/article_city_of_thieves/commits/133b10e7c90678dec34ab9a91a884686d3f1dcf2) |

## 16. Badges

These are the requirements to get
[the badges for open research practices](https://www.cos.io/blog/badges-for-open-research-practices-available-on-osf-registrations)
at the Open Science Foundation (OSF),
together with [the criteria for these badges](https://osf.io/tvyxz/wiki/1.%20view%20the%20badges).

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R16.1 | Badge 'Data': the data needed to reproduce the results is publicly available | To do | [#2](https://github.com/richelbilderbeek/article_city_of_thieves/issues/2). Missing: the data |
| R16.2 | Badge 'Analytic code': the code needed to reproduce the analysis is publicly available | To do | [#2](https://github.com/richelbilderbeek/article_city_of_thieves/issues/2). Missing: the code |
| R16.3 | Badge 'Materials': the parts of the methods needed to reproduce the procedure and analysis are publicly available, such as the game and the example games | To do | [#2](https://github.com/richelbilderbeek/article_city_of_thieves/issues/2). Missing: a DOI, the game and example games are public already |
| R16.4 | Badge 'Papers': the paper is publicly available, for example as a preprint | To do | [#2](https://github.com/richelbilderbeek/article_city_of_thieves/issues/2). Missing: a DOI, the paper is public already |
| R16.5 | Badge 'Supplements': the other resources of the study are publicly available, such as the requirements | To do | [#2](https://github.com/richelbilderbeek/article_city_of_thieves/issues/2). Missing: a DOI, the requirements are public already |
| R16.6 | Each of these resources is stored in a permanent way, i.e. it has a DOI, a time stamp and cannot be changed | To do | [#2](https://github.com/richelbilderbeek/article_city_of_thieves/issues/2) |
| R16.7 | Each of these resources is linked to the OSF registration of this paper, by its DOI | To do | [#2](https://github.com/richelbilderbeek/article_city_of_thieves/issues/2) |
| R16.8 | The data has a data dictionary, i.e. a description of each variable | To do | [#2](https://github.com/richelbilderbeek/article_city_of_thieves/issues/2). Missing: the data |

## 17. Code

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R17.1 | The calculation is written in Rust, as this is fast, safe and reproducible | Done | 1: [The Rust code](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/src) |
| R17.2 | The calculation does not use the code of the computer game, so that the simulation by the computer game is an independent control | Done | 1: [The program has no dependencies](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/Cargo.toml)<br>2: [The program has its own rules, such as those of a fight](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/src/calculation.rs) |
| R17.3 | The Rust code is in the same repository as the paper, so that one version holds the paper, code and results | Done | 1: [The folder with the Rust code](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation) |
| R17.4 | The versions of Rust and all its packages are fixed, using `rust-toolchain.toml` and `Cargo.lock` | Done | 1: [`rust-toolchain.toml`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/rust-toolchain.toml)<br>2: [`Cargo.lock`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/Cargo.lock) |
| R17.5 | The calculation reads the chapter files of the computer game, from a fixed version of the game | To do | [#13](https://github.com/richelbilderbeek/article_city_of_thieves/issues/13). Missing: the fixed version of the game, and support for all its chapters. The program does [read the same format](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/src/game.rs) |
| R17.6 | The simulation is done by the computer game itself, which is written in C++ | To do | [#13](https://github.com/richelbilderbeek/article_city_of_thieves/issues/13) |
| R17.7 | The figures and tables are made in R, from the `.csv` files that are created by the calculation and the simulation | To do | [#13](https://github.com/richelbilderbeek/article_city_of_thieves/issues/13). Missing: the results of the simulation. [The R scripts](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/figures/functions.R) do so for the calculation |
| R17.8 | One script runs everything: the calculation, the simulation and the creation of the figures and tables | To do | [#13](https://github.com/richelbilderbeek/article_city_of_thieves/issues/13). Missing: the simulation. There is [a script that runs the calculation and creates the figures and tables](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/scripts/run_example_games.sh) |
| R17.9 | GitHub Actions runs that script on the example games, for each change of the code. It does not run it on the actual game before the first phase of the paper is finished | To do | [#13](https://github.com/richelbilderbeek/article_city_of_thieves/issues/13). Missing: the simulation. [GitHub Actions runs that script](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/.github/workflows/check_calculation.yaml), and [the program refuses to run on the actual game](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/calculation/src/main.rs) |

## 18. Phases

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R18.1 | The paper has two phases. The first phase describes the experiment without looking at the data. The second phase describes the results and conclusion after having seen the data | Done | 1: ['This paper is written in two phases. In the first phase, the experiment is described without looking at the data.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/e919d22d16a1e372a8f78891150c17acfa6ccf7b/docs/methods.md?plain=1#L5-L6)<br>2: ['In the second phase, the results and conclusions are described, after having seen the data.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/e919d22d16a1e372a8f78891150c17acfa6ccf7b/docs/methods.md?plain=1#L10-L11) |
| R18.2 | The first phase is finished when all requirements are done, except those that need the actual results or a finished first phase, i.e. [R3.4 to R3.6](#3-abstract), [R6.16](#6-methods), [all results](#8-results), [R9.5 and R9.6](#9-figures-and-tables), [R10.1 to R10.3](#10-discussion-and-conclusions), [R11.3 and R11.5 to R11.7](#11-open-science), [all badges](#16-badges) and [all other requirements on the phases](#18-phases) | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.3 | The author decides when the first phase is finished. An AI agent never does so | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.4 | When the first phase of the paper is finished, the example games are run a final time, and all their results are as expected | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.5 | When the first phase of the paper is finished, the paper, the code and the computer game each get a fixed version | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.6 | When the first phase of the paper is finished, that version is registered at the Open Science Foundation, before the experiment is run | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.7 | When that version is registered, `IS_PAPER_READY` is set to `true` in the code, in a commit that changes nothing else | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.8 | When the code allows it, the full experiment is run once: the calculation and the simulation on the actual game, by the script that was also used for the example games | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.9 | When the experiment is run, its results are published unchanged, before these are interpreted | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.10 | When the results are published, the controls are checked first. The hypotheses are only answered when all controls passed | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.11 | If a control fails, the error is fixed, the experiment is run again and this is described in the paper. The results of the first run stay public | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.12 | In the second phase, the introduction, hypotheses and methods do not change, except for the deviations that are described as such | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.13 | In the second phase, all example results are replaced by actual results, and the abstract, discussion and conclusions are finished | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.14 | In the second phase, analyses that were not described in the first phase are called exploratory | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |
| R18.15 | When the second phase of the paper is finished, the paper, code and results get a fixed version with a DOI, and are linked to the registration to get the badges | To do | [#14](https://github.com/richelbilderbeek/article_city_of_thieves/issues/14) |

## 19. Release

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R19.1 | A new release is created when a version tag is pushed. This version tag triggers a CI script that builds the paper and attaches its files to a GitHub release | To do | [#15](https://github.com/richelbilderbeek/article_city_of_thieves/issues/15) |
| R19.2 | Changes between releases are written down and readable from the Zensical website | To do | [#15](https://github.com/richelbilderbeek/article_city_of_thieves/issues/15) |
