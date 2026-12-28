# Requirements

These are the requirements of the paper.
This is a sketch, based on the content of this website
and on what is expected of a scientific paper in general.

The status of a requirement is 'Done' or 'To do'.
The 'Proof' column proves that a requirement is done, by quoting the paper,
where the quote links to those lines in the paper's Markdown file.
If a part of a requirement is there already,
the 'Proof' column describes what is missing.

## R1. Requirements

ID|Requirement|Status|Proof
---|---|---|---
R1.2|The paper is mostly written by a human. An AI agent is mostly used to check if all requirements are fulfilled. AI agents are used for small modifications to the text, and for bigger ones only upon request of the author|Done|The [AI policy](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L3-L18) describes what AI agents did, where [the commit history](https://github.com/richelbilderbeek/article_city_of_thieves/commits/133b10e7c90678dec34ab9a91a884686d3f1dcf2) shows who authored each change

## R2. Title and authors

ID|Requirement|Status|Proof
---|---|---|---
R2.1|The paper has a title that describes its topic|Done|['City of Thieves solved'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L1)
R2.2|The paper lists its authors, with their affiliations|To do|Missing: the affiliation. [The author](https://github.com/richelbilderbeek/article_city_of_thieves/blob/b1cbfd9eb94802639d46ed4a062fd94c73cd0f69/docs/README.md?plain=1#L3) is there
R2.3|The paper mentions the corresponding author, with contact details|To do|Missing: an email address. There is [an ORCID](https://github.com/richelbilderbeek/article_city_of_thieves/blob/b1cbfd9eb94802639d46ed4a062fd94c73cd0f69/docs/README.md?plain=1#L3)
R2.4|The paper has keywords|Done|['Keywords: City of Thieves, dynamic programming, gamebook, optimal strategy, preregistration, text adventure'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/b1cbfd9eb94802639d46ed4a062fd94c73cd0f69/docs/README.md?plain=1#L17-L18)

## R3. Abstract

ID|Requirement|Status|Proof
---|---|---|---
R3.1|The abstract introduces the topic|Done|['City of Thieves is a text adventure in the form of a book.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L9)
R3.2|The abstract describes the problem, i.e. what is unknown|Done|['The optimal strategy to beat this game is unknown'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L11)
R3.3|The abstract describes the method in one or two sentences|To do|
R3.4|The abstract describes the main result|To do|Missing: the main result, there is only a placeholder
R3.5|The abstract describes the relevance of the main result|To do|
R3.6|The abstract can be understood without reading the rest of the paper|To do|

## R4. Introduction

ID|Requirement|Status|Proof
---|---|---|---
R4.1|The paper describes the goal of the research|Done|['Here I show the optimal strategy to beat this game for different amounts of luck involved.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L13-L14)
R4.2|The paper describes why the research is relevant|Done|['answers all the questions a player of 'City of Thieves' may have, solving one more puzzle that has plagued humanity for decades.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/a52f95a6acc8b6e65dd86357d995438a8df5e51b/docs/introduction.md?plain=1#L183-L184)
R4.3|The paper describes what is already known, with references to the literature|To do|Missing: a description of, and references to, related literature. The paper does describe that this is the first experiment
R4.4|The paper describes the knowledge gap|Done|['It is an open question which potion is best to pick.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd/docs/introduction.md?plain=1#L89)<br>['It is unknown which of these three streets results in the highest chance of success.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/introduction.md?plain=1#L173-L174)
R4.5|The paper describes the claim by the author of the book that is challenged, with a reference|Done|['Ian Livingstone, in the 'Hints' section (page 16) of 'City of Thieves' `(Livingstone, 1983)`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/a52f95a6acc8b6e65dd86357d995438a8df5e51b/docs/introduction.md?plain=1#L7-L8)
R4.6|The paper describes the rules of the game, in enough detail for a reader that does not know the book|To do|Missing: how a fight and a test of luck or skill are resolved
R4.7|The paper defines each term before it is used, and describes which terms mean the same, such as 'health' and 'condition'|To do|Missing: definitions of terms such as 'epoch' and 'agent'

## R5. Hypotheses

ID|Requirement|Status|Proof
---|---|---|---
R5.1|The paper describes each research question as a testable hypothesis|Done|['`H_1`: the dice rolls at the start of the game do not influence the chance of winning the game, when the game is played optimally'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/hypotheses.md?plain=1#L3-L4)<br>['`H_2`: the potion picked at the start of the game does not influence the chance of winning the game, when the game is played optimally'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/hypotheses.md?plain=1#L5-L6)<br>['`H_3`: it does not matter which of the three streets is picked at the initial junction for the chance of winning the game, when the game is played optimally'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/hypotheses.md?plain=1#L7-L8)
R5.2|The paper describes the reasoning behind each hypothesis|To do|Missing: the reasoning behind `H_2` and `H_3`
R5.3|The paper describes, per hypothesis, which outcome accepts it and which outcome rejects it|Done|['If all values of `p_win` in a group are equal, `H_1` is accepted for that potion, else it is rejected.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L170-L171)<br>['If the values of `p_win` are equal within each group, `H_2` is accepted, else it is rejected.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L177-L178)<br>['If these three are equal for each character, `H_3` is accepted, else it is rejected.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L184-L185)

## R6. Methods

ID|Requirement|Status|Proof
---|---|---|---
R6.1|The methods are described in enough detail to be reproduced by others|To do|Missing: among others, the software used
R6.2|The paper describes how the book is converted to a computer game and to a graph|To do|Missing: how this is done, the paper only describes that it is done
R6.3|The paper describes all differences between the book and the computer game|Done|['There are some minor deviations from the book:'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/discussion.md?plain=1#L7)
R6.4|The paper describes how the simulated player behaves automatically, i.e. when it eats provisions, drinks potions and uses luck|Done|['The player can also choose when to eat provisions, when to drink the potion and when to use luck in a fight, at all moments that the game allows this.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L69-L70)
R6.5|The paper describes why its approach is used|Done|['I use a calculation, instead of training a computer by letting it play, as a calculation results in the true chance to win the game'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L19-L20)
R6.6|The paper describes why and how the game is simplified|Done|['These are too many to try one by one.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L47)<br>['an item is removed from a situation when it cannot be used anymore in any of the chapters that can still be reached.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L55-L56)
R6.7|The paper describes the algorithm, with a reference|Done|['This calculation uses dynamic programming `(Bellman, 1957)`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/a52f95a6acc8b6e65dd86357d995438a8df5e51b/docs/methods.md?plain=1#L15)
R6.8|The paper describes the value of each parameter, and the reason for that value|Done|['This value is picked, as it is far smaller than any difference that matters to a player.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L96-L97)<br>['This value is picked, as it is bigger than the error of the calculation and far smaller than any difference that matters to a player.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L163-L164)<br>['as the standard error of the fraction of games won is then at most 0.0016.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L214)
R6.9|The paper describes the variables that are measured, and which hypothesis each of these helps answer|Done|['The first variable is used to answer `H_1` and `H_2`.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L151)<br>['The other three variables are used to answer `H_3`.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L152)
R6.10|The paper describes the sample size, i.e. the number of characters and the number of runs per character|Done|['resulting in 1188 characters.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L140)<br>['the computer game is played 100,000 times per character'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L209)
R6.11|The paper describes the stopping rule|Done|['The calculation is done when all situations have a chance to win.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L234)<br>['If the calculation takes more than 10 days of run-time, it is stopped'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L235-L236)
R6.12|The paper describes the controls, and what is concluded if a control fails|Done|['There are four controls:'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L201)<br>['In that case, no hypothesis is answered.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L228)
R6.13|The paper describes how the chance to win the game is calculated mathematically|Done|['The chance to win the game is calculated for each situation:'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/bae15c26b6b837670183fea84651f662745bd140/docs/methods.md?plain=1#L61)<br>['these are the chances to win of the game with different streets, calculated from the end to the start:'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/bae15c26b6b837670183fea84651f662745bd140/docs/methods.md?plain=1#L124-L125)
R6.14|The paper describes the software used, with version numbers and references|To do|Missing: the version of the computer game. ['The calculation is done by a program written in Rust, version 1.100.1.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/methods.md?plain=1#L292) and ['The figures and tables are created from these files by scripts written in R, version 4.3.3 `[R Core Team, 2024]`, using the package ggplot2, version 3.4.4 `(Wickham, 2016)`.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/methods.md?plain=1#L314-L316) describe the rest
R6.15|The paper describes the random number generator seeds used|Done|['Each character has its own random number generator seed, which is the index of that character, from 1 to and including 1188.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L215-L216)
R6.16|The methods are not run on the actual game before the first phase of the paper is finished|To do|Missing: a finished first phase. The paper does [describe this rule](https://github.com/richelbilderbeek/article_city_of_thieves/blob/8e9a77d74c91021e5cc7a4620677c2e4cb987c7b/docs/discussion.md?plain=1#L64-L67)
R6.17|The methods are tested on some simpler example games that follow identical rules, but are simple enough to reason about|Done|[The tests on the four example games](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/tests/example_games.rs), which are run for each change of the code
R6.18|The methods describe how the results of the simpler example games look like, which is done in the same way as for the full game|Done|['The results of the example games are shown in the same way as those of the actual game, i.e. with the same figures, tables and verdicts. This is what these look like:'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/methods.md?plain=1#L136-L138), and [the results of the example games](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/example_games_results.md)

## R7. Statistics

ID|Requirement|Status|Proof
---|---|---|---
R7.1|The paper describes one statistical test per hypothesis, or why no test is needed|Done|['Hence, no statistical tests are needed to answer the hypotheses.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L161)
R7.2|The paper describes why each statistical test is suitable, including its assumptions|Done|['This test is suitable, as the games are independent and each of these has the same chance to be won.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L220-L221)
R7.3|The paper describes the significance level, and the reason for that value|Done|['The type 1 error level (aka `alpha`) is 0.01, which is strict enough for a control.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L222)
R7.4|The paper describes how multiple testing is corrected for|Done|['A Bonferroni correction is used to control for multiple testing, resulting in a corrected alpha value of 0.01 / 1188 = 0.0000084.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L223-L224)
R7.5|The paper describes which data are excluded, if any, and why|Done|['No data is excluded.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L156)
R7.6|The paper describes what is concluded if the calculation and the simulation disagree|Done|['If a control fails, for example when the calculation and the simulation disagree, there is an error in the calculation or in the computer game.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L226-L227)

## R8. Results

ID|Requirement|Status|Proof
---|---|---|---
R8.1|The paper describes the result of each hypothesis|To do|Missing: actual results
R8.2|The paper describes the results of the controls|To do|
R8.3|The paper reports the test statistic, sample size, p value and effect size of each statistical test|To do|
R8.4|The paper reports the uncertainty of each estimate|To do|
R8.5|The results are described without interpretation, as this is done in the discussion|To do|
R8.6|The paper separates the preregistered analyses from exploratory analyses|To do|
R8.7|The paper has no example results left|To do|Missing: actual results, all current results are examples

## R9. Figures and tables

ID|Requirement|Status|Proof
---|---|---|---
R9.1|Each figure and table is numbered and is referred to in the text|To do|Missing: numbers for the tables in the methods
R9.2|Each figure and table has a caption that can be understood without reading the text|To do|
R9.3|Each figure has labelled axes and a legend|To do|
R9.4|Each figure can be read by the colorblind|Done|[The colors of the figures of the results](https://github.com/richelbilderbeek/article_city_of_thieves/blob/7355f5b6bf7a5a7dc1ab2a1438cc6bd9bc6ad713/figures/functions.R) are from the viridis and Okabe-Ito palettes, as are [those of Figure S2](https://github.com/richelbilderbeek/article_city_of_thieves/blob/7355f5b6bf7a5a7dc1ab2a1438cc6bd9bc6ad713/city_gate.dot), which also uses a different shape per type of chapter. The other figures do not need color to be understood
R9.5|A figure shows the chance to win the game, per combination of initial statistics and potion|To do|Missing: actual results, the current figures are examples
R9.6|A figure shows the best street at the first junction, per combination of initial statistics and potion|To do|Missing: actual results, the current figures are examples

## R10. Discussion and conclusions

ID|Requirement|Status|Proof
---|---|---|---
R10.1|The paper answers each research question|To do|
R10.2|The conclusions are supported by the results|To do|
R10.3|The paper compares its results to the claim by the author of the book, and to the literature|To do|
R10.4|The paper describes the limitations of the research, and their consequences for the conclusions|Done|['Because the optimal strategy avoids this fight, I expect this has no consequence for our conclusions.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/discussion.md?plain=1#L18-L19)
R10.5|The paper describes what is assumed about the provisions lasting the whole game|Done|['No assumption is made that the provisions last the whole game. Instead, the best moments to eat these are calculated, which takes into account that provisions can run out.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/discussion.md?plain=1#L21-L23)
R10.6|The paper describes possible future research|To do|

## R11. Open science

ID|Requirement|Status|Proof
---|---|---|---
R11.1|The paper links to its preregistration|Done|['Preregistration at Open Science Foundation'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L3)
R11.2|The paper describes what the authors knew about the data before the preregistration|Done|['The author is familiar with the book, as he played the book as a kid, and played the game as an adult.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/discussion.md?plain=1#L29-L31)<br>['There has been an informal attempt to solve the game for an optimal character'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/discussion.md?plain=1#L33)<br>['Hence, the author expects that `H_1` will be rejected. This was only one fight: the experiment itself has not been run.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/a10333ea424c1339bbd7446b64cf0dd762c54fe2/docs/discussion.md?plain=1#L60-L61)
R11.3|The paper describes all deviations from the preregistration|To do|
R11.4|The paper describes where the code can be found, at a fixed version|To do|
R11.5|The paper describes where the data can be found|To do|
R11.6|The code and data have a license that allows reuse|To do|Missing: the code and data, the repository itself does have a license
R11.7|The experiment is not run before the first phase of the paper is finished. This assures that the author has no idea about the outcome|To do|Missing: a finished first phase. The experiment has not been run yet, although [something is known about the outcome of `H_1`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/a10333ea424c1339bbd7446b64cf0dd762c54fe2/docs/discussion.md?plain=1#L60)
R11.8|The method must be fully reproducible|To do|Missing: the version of the computer game, and the parts of the program that the actual game needs
R11.9|All scripts needed to run any code for this research are public|To do|Missing: the scripts for the simulation. [The Rust program](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/calculation), [the R scripts](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/figures) and [the scripts to run these](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/scripts) are public

## R12. Statements

ID|Requirement|Status|Proof
---|---|---|---
R12.1|The paper describes the contribution of each author|Done|['RJCB is the only author of the manuscript.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/b1cbfd9eb94802639d46ed4a062fd94c73cd0f69/docs/acknowledgements.md?plain=1#L3)
R12.2|The paper acknowledges those that helped, but are not an author|Done|['together with Jeroen Niemandal, Carmen IJsebaart and Greg Fivash.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L5-L6)<br>['RJCB would like to thank the publisher of City Of Thieves'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L8-L9)
R12.3|The paper describes the permission by the publisher of the book to convert it to a game|Done|['allowed the conversion from book to game, as long as the game would be free, i.e. not commercial.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L9-L10)
R12.4|The paper describes the funding, or that there was none|Done|['This work is not funded.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/b1cbfd9eb94802639d46ed4a062fd94c73cd0f69/docs/acknowledgements.md?plain=1#L14)
R12.5|The paper describes the competing interests, or that there are none|Done|['The author declares that there are no competing interests.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/b1cbfd9eb94802639d46ed4a062fd94c73cd0f69/docs/acknowledgements.md?plain=1#L18)
R12.6|The paper describes if and how artificial intelligence was used to write it|Done|['To check if the requirements are fulfilled'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L10)<br>['To fix the spelling and/or grammar of the text'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L11)<br>['To point out inconsistencies in the text and, after asking the author, to make the text consistent'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L12)<br>['To add small clarifications, after asking the author'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L13)<br>['To suggest the calculation and the example games described in the methods, which were accepted by the author'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/bae15c26b6b837670183fea84651f662745bd140/docs/supplementary_materials.md?plain=1#L14-L15)<br>['To rewrite the methods, results, discussion and supplementary materials to this calculation, upon request of the author'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/133b10e7c90678dec34ab9a91a884686d3f1dcf2/docs/supplementary_materials.md?plain=1#L15-L16)<br>['To write and test the program that does the calculation, and the scripts that create the figures and tables, upon request of the author'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/supplementary_materials.md?plain=1#L16-L17)

## R13. References

ID|Requirement|Status|Proof
---|---|---|---
R13.1|Each claim that is not shown by the paper itself has a reference|To do|Missing: among others, a source for Q learning
R13.2|Each reference is cited in the text, and each citation is in the list of references|Done|`[Bellman, 1957]`, `[R Core Team, 2024]` and `[Wickham, 2016]` are cited in [the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/methods.md), `[Livingstone, 1983]` in [the introduction](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/introduction.md?plain=1#L25). These four are [the list of references](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/references.md)
R13.3|Each reference has a DOI or URL, when available|To do|Missing: a DOI or URL for `[Bellman, 1957]` and `[Livingstone, 1983]`
R13.4|The paper describes the source of each image made by others|Done|['Cover of the first edition, featuring art by Iain McCaig'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L14)
R13.5|Sources are properly cited|Done|[`[Bellman, 1957]`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/04fafed4bc8482723dbc9c4dc7ad61a98d576d95/docs/methods.md?plain=1#L15), [`[Livingstone, 1983]`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/04fafed4bc8482723dbc9c4dc7ad61a98d576d95/docs/introduction.md?plain=1#L7) and [again](https://github.com/richelbilderbeek/article_city_of_thieves/blob/04fafed4bc8482723dbc9c4dc7ad61a98d576d95/docs/introduction.md?plain=1#L25)
R13.6|Sources are cited using `[author(s), year]`, i.e. they are in `code case`|Done|[`[Bellman, 1957]`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/04fafed4bc8482723dbc9c4dc7ad61a98d576d95/docs/methods.md?plain=1#L15), [`[Livingstone, 1983]`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/04fafed4bc8482723dbc9c4dc7ad61a98d576d95/docs/introduction.md?plain=1#L7) and [again](https://github.com/richelbilderbeek/article_city_of_thieves/blob/04fafed4bc8482723dbc9c4dc7ad61a98d576d95/docs/introduction.md?plain=1#L25)
R13.7|If a source is cited, the full citation can be found at the References page|Done|All four cited sources are in [the list of references](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/docs/references.md)

## R14. Language and form

ID|Requirement|Status|Proof
---|---|---|---
R14.1|The paper is written in correct English, without spelling errors|Done|[All spelling and grammar errors that were found are fixed](https://github.com/richelbilderbeek/article_city_of_thieves/commit/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd)
R14.2|The paper follows the author guidelines of the journal it is submitted to|To do|
R14.3|The supplementary materials contain the details that are not needed to follow the paper, and are referred to in the text|Done|['See Supplementary materials chapter 'Getting into the city' for this optimal route'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/f8ef21dba88dc28875f29fa359595cc766118731/docs/methods.md?plain=1#L207-L208)

## R15. AI policy

ID|Requirement|Status|Proof
---|---|---|---
R15.1|The paper is transparent in its AI usage|Done|['AI agents are used in all parts of this paper in a transparent way, as the `git` commit history shows the author of each commit.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/65058b9ddb2b83161db7009eac059b12e0e92161/docs/supplementary_materials.md?plain=1#L5-L6)
R15.2|The version commit history is transparent in who/what authored a commit|Done|[The commit history](https://github.com/richelbilderbeek/article_city_of_thieves/commits/07099118dfec9947842659a0a4236928c7be0ab2) shows the author of each commit, such as [a commit by the author of the paper](https://github.com/richelbilderbeek/article_city_of_thieves/commit/e169f01c803af63f2fbf22327f345a1b1de1a78e), [a commit by a contributor](https://github.com/richelbilderbeek/article_city_of_thieves/commit/819637c64d6972e634635b0c9a86df9ef0f9f059) and [a commit by an AI agent](https://github.com/richelbilderbeek/article_city_of_thieves/commit/07099118dfec9947842659a0a4236928c7be0ab2)

## R16. Badges

These are the requirements to get
[the badges for open research practices](https://www.cos.io/blog/badges-for-open-research-practices-available-on-osf-registrations)
at the Open Science Foundation (OSF),
together with [the criteria for these badges](https://osf.io/tvyxz/wiki/1.%20view%20the%20badges).

ID|Requirement|Status|Proof
---|---|---|---
R16.1|Badge 'Data': the data needed to reproduce the results is publicly available|To do|Missing: the data
R16.2|Badge 'Analytic code': the code needed to reproduce the analysis is publicly available|To do|Missing: the code
R16.3|Badge 'Materials': the parts of the methods needed to reproduce the procedure and analysis are publicly available, such as the game and the example games|To do|Missing: a DOI, the game and example games are public already
R16.4|Badge 'Papers': the paper is publicly available, for example as a preprint|To do|Missing: a DOI, the paper is public already
R16.5|Badge 'Supplements': the other resources of the study are publicly available, such as the requirements|To do|Missing: a DOI, the requirements are public already
R16.6|Each of these resources is stored in a permanent way, i.e. it has a DOI, a time stamp and cannot be changed|To do|
R16.7|Each of these resources is linked to the OSF registration of this paper, by its DOI|To do|
R16.8|The data has a data dictionary, i.e. a description of each variable|To do|Missing: the data

## R17. Code

ID|Requirement|Status|Proof
---|---|---|---
R17.1|The calculation is written in Rust, as this is fast, safe and reproducible|Done|[The Rust code](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/src)
R17.2|The calculation does not use the code of the computer game, so that the simulation by the computer game is an independent control|Done|[The program has no dependencies](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/Cargo.toml), and has its own rules, such as [those of a fight](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/src/calculation.rs)
R17.3|The Rust code is in the same repository as the paper, so that one version holds the paper, code and results|Done|[The folder with the Rust code](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation)
R17.4|The versions of Rust and all its packages are fixed, using `rust-toolchain.toml` and `Cargo.lock`|Done|[`rust-toolchain.toml`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/rust-toolchain.toml) and [`Cargo.lock`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/Cargo.lock)
R17.5|The calculation reads the chapter files of the computer game, from a fixed version of the game|To do|Missing: the fixed version of the game, and support for all its chapters. The program does [read the same format](https://github.com/richelbilderbeek/article_city_of_thieves/blob/486254714315a1051c6353ac225ba0fb8ffdfff6/calculation/src/game.rs)
R17.6|The simulation is done by the computer game itself, which is written in C++|To do|
R17.7|The figures and tables are made in R, from the `.csv` files that are created by the calculation and the simulation|To do|Missing: the results of the simulation. [The R scripts](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/figures/functions.R) do so for the calculation
R17.8|One script runs everything: the calculation, the simulation and the creation of the figures and tables|To do|Missing: the simulation. There is [a script that runs the calculation and creates the figures and tables](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/scripts/run_example_games.sh)
R17.9|GitHub Actions runs that script on the example games, for each change of the code. It does not run it on the actual game before the first phase of the paper is finished|To do|Missing: the simulation. [GitHub Actions runs that script](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/.github/workflows/check_calculation.yaml), and [the program refuses to run on the actual game](https://github.com/richelbilderbeek/article_city_of_thieves/blob/80ce193ef8ccb21e04852de7a17f4a71f66ae118/calculation/src/main.rs)

## R18. Phases

ID|Requirement|Status|Proof
---|---|---|---
R18.1|The paper has two phases. The first phase describes the experiment without looking at the data. The second phase describes the results and conclusion after having seen the data|Done|['This paper is written in two phases. In the first phase, the experiment is described without looking at the data.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/e919d22d16a1e372a8f78891150c17acfa6ccf7b/docs/methods.md?plain=1#L5-L6)<br>['In the second phase, the results and conclusions are described, after having seen the data.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/e919d22d16a1e372a8f78891150c17acfa6ccf7b/docs/methods.md?plain=1#L10-L11)
R18.2|The first phase is finished when all requirements are done, except those that need the actual results, i.e. R3.4 to R3.6, R8, R9.5, R9.6, R10.1 to R10.3, R11.3, R11.5 to R11.7, R16 and R18|To do|
R18.3|The author decides when the first phase is finished. An AI agent never does so|To do|
R18.4|When the first phase of the paper is finished, the example games are run a final time, and all their results are as expected|To do|
R18.5|When the first phase of the paper is finished, the paper, the code and the computer game each get a fixed version|To do|
R18.6|When the first phase of the paper is finished, that version is registered at the Open Science Foundation, before the experiment is run|To do|
R18.7|When that version is registered, `IS_PAPER_READY` is set to `true` in the code, in a commit that changes nothing else|To do|
R18.8|When the code allows it, the full experiment is run once: the calculation and the simulation on the actual game, by the script that was also used for the example games|To do|
R18.9|When the experiment is run, its results are published unchanged, before these are interpreted|To do|
R18.10|When the results are published, the controls are checked first. The hypotheses are only answered when all controls passed|To do|
R18.11|If a control fails, the error is fixed, the experiment is run again and this is described in the paper. The results of the first run stay public|To do|
R18.12|In the second phase, the introduction, hypotheses and methods do not change, except for the deviations that are described as such|To do|
R18.13|In the second phase, all example results are replaced by actual results, and the abstract, discussion and conclusions are finished|To do|
R18.14|In the second phase, analyses that were not described in the first phase are called exploratory|To do|
R18.15|When the second phase of the paper is finished, the paper, code and results get a fixed version with a DOI, and are linked to the registration to get the badges|To do|
