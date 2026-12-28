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
R1.1|Not all requirements are followed yet, they provide an overview of what is expected|Done|The requirements below with status 'To do'
R1.2|The paper is mostly written by a human. An AI agent is mostly used to check if all requirements are fulfilled. AI agents are used for small modifications to the text|Done|The text of the paper is word for word the same as [the version from before an AI agent worked on this repository](https://github.com/richelbilderbeek/article_city_of_thieves/blob/e169f01c803af63f2fbf22327f345a1b1de1a78e/README.md), except for [small clarifications](https://github.com/richelbilderbeek/article_city_of_thieves/commit/9d8ae7c27a9b471050ba4b53451a87bbe9b14331), [spelling and grammar fixes](https://github.com/richelbilderbeek/article_city_of_thieves/commit/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd) and fixes of inconsistencies ([1](https://github.com/richelbilderbeek/article_city_of_thieves/commit/867c8c7790c23835dcd0901aad42dc6b5b3f57ac), [2](https://github.com/richelbilderbeek/article_city_of_thieves/commit/62437054fa5596d27a6236a5a4926e20d4dea12c), [3](https://github.com/richelbilderbeek/article_city_of_thieves/commit/9ecfd00a356faf18dee74fd9f716a2a597f7458b), [4](https://github.com/richelbilderbeek/article_city_of_thieves/commit/073c7a9ef051be5c1679ca31b7b64bd251af0bfd)) by an AI agent, and [the AI policy, written by the author](https://github.com/richelbilderbeek/article_city_of_thieves/blob/d6239ead2252d880f0bf3bc0dfbef0c02bae0fed/docs/supplementary_materials.md?plain=1#L3-L12)

## R2. Title and authors

ID|Requirement|Status|Proof
---|---|---|---
R2.1|The paper has a title that describes its topic|Done|['City of Thieves solved'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L1)
R2.2|The paper lists its authors, with their affiliations|To do|
R2.3|The paper mentions the corresponding author, with contact details|To do|
R2.4|The paper has keywords|To do|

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
R4.2|The paper describes why the research is relevant|Done|['This research answers all the questions a player of 'City of Thieves' may have, solving one more puzzle that has plagued humanity for decades.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/introduction.md?plain=1#L180-L181)
R4.3|The paper describes what is already known, with references to the literature|To do|Missing: references to the literature
R4.4|The paper describes the knowledge gap|Done|['It is an open question which potion is best to pick.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd/docs/introduction.md?plain=1#L89)<br>['It is unknown which of these three streets results in the highest chance of success.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/introduction.md?plain=1#L173-L174)
R4.5|The paper describes the claim by the author of the book that is challenged, with a reference|To do|Missing: the reference, the claim itself is there
R4.6|The paper describes the rules of the game, in enough detail for a reader that does not know the book|To do|Missing: how a fight and a test of luck or skill are resolved
R4.7|The paper defines each term before it is used, and describes which terms mean the same, such as 'health' and 'condition'|To do|Missing: definitions of terms such as 'epoch' and 'agent'

## R5. Hypotheses

ID|Requirement|Status|Proof
---|---|---|---
R5.1|The paper describes each research question as a testable hypothesis|Done|['`H_1`: the dice rolls at the start of the game do not influence the chance of winning the game, when the game is played optimally'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/hypotheses.md?plain=1#L3-L4)<br>['`H_2`: the potion picked at the start of the game does not influence the chance of winning the game, when the game is played optimally'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/hypotheses.md?plain=1#L5-L6)<br>['`H_3`: it does not matter which of the three streets is picked at the initial junction for the chance of winning the game, when the game is played optimally'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/hypotheses.md?plain=1#L7-L8)
R5.2|The paper describes the reasoning behind each hypothesis|To do|Missing: the reasoning behind `H_2` and `H_3`
R5.3|The paper describes, per hypothesis, which outcome accepts it and which outcome rejects it|Done|['If all chances are equal, `H_1` and `H_2` are accepted. If chances differ between the different statistics, `H_1` is rejected. If chances are all identical, yet differ per initial potion, `H_2` is rejected.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd/docs/methods.md?plain=1#L199-L202)<br>['If these payoffs are equal, `H_3` is accepted, else `H_3` is rejected.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/methods.md?plain=1#L206-L207)

## R6. Methods

ID|Requirement|Status|Proof
---|---|---|---
R6.1|The methods are described in enough detail to be reproduced by others|To do|Missing: among others, the simplified graph of Approach 2
R6.2|The paper describes how the book is converted to a computer game and to a graph|To do|Missing: how this is done, the paper only describes that it is done
R6.3|The paper describes all differences between the book and the computer game|Done|['There are some minor deviations from the book:'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/discussion.md?plain=1#L7)
R6.4|The paper describes how the simulated player behaves automatically, i.e. when it eats provisions, drinks potions and uses luck|To do|Missing: when it eats provisions and drinks potions, see [issue #4](https://github.com/richelbilderbeek/article_city_of_thieves/issues/4)
R6.5|The paper describes why two approaches are used|Done|['each approach serves as a control for the other: where Approach 1 estimates the chance to survive, Approach 2 calculates this.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd/docs/methods.md?plain=1#L23-L25)
R6.6|The paper describes why and how the game is simplified|Done|['This means that a naive learner has to explore 2 to the power of 100 possibilities'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd/docs/methods.md?plain=1#L145-L146)<br>['remove all actions that bypass an essential item.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/methods.md?plain=1#L165-L166)
R6.7|The paper describes the machine learning algorithm, with a reference|To do|Missing: the reference
R6.8|The paper describes the value of each parameter, and the reason for that value|Done|['0.5 is picked, as it is simply the average between the two extremes.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/methods.md?plain=1#L64-L65)<br>['Due to this, a high `lambda` of 0.9 is picked.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/methods.md?plain=1#L73)<br>['To encourage exploration, a value of 1.0 (i.e. a certain win) is used.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/methods.md?plain=1#L77)
R6.9|The paper describes the variables that are measured, and which hypothesis each of these helps answer|Done|['The first three variables allow answering `H_1` and `H_2`'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd/docs/methods.md?plain=1#L104)<br>['The second trio of variables allows answering `H_3`.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd/docs/methods.md?plain=1#L110)
R6.10|The paper describes the sample size, i.e. the number of characters and the number of runs per character|To do|Missing: the number of runs per character
R6.11|The paper describes the stopping rule|Done|['learning is stopped after the algorithm has mastered the game.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/methods.md?plain=1#L121)<br>['An alternative stopping rule is 10 days of run-time.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/methods.md?plain=1#L133)
R6.12|The paper describes the controls, and what is concluded if a control fails|To do|Missing: what is concluded if a control fails
R6.13|The paper describes how the chance to win the game is calculated mathematically|Done|['From this simplified graph, the probability to survive can be calculated.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd/docs/methods.md?plain=1#L224-L225)<br>['0.9 * 0.9 = 0.81'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/methods.md?plain=1#L279)
R6.14|The paper describes the software used, with version numbers and references|To do|
R6.15|The paper describes the random number generator seeds used|To do|

## R7. Statistics

ID|Requirement|Status|Proof
---|---|---|---
R7.1|The paper describes one statistical test per hypothesis, or why no test is needed|To do|Missing: a test, or why no test is needed, for `H_2` and `H_3`
R7.2|The paper describes why each statistical test is suitable, including its assumptions|To do|
R7.3|The paper describes the significance level, and the reason for that value|Done|['As this is a computational experiment, the courage is had to set the type 1 error level (aka `alpha`) to 0.01.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/methods.md?plain=1#L190-L191)
R7.4|The paper describes how multiple testing is corrected for|Done|['A Bonferroni correction is used to control for multiple testing, resulting in a corrected alpha value of (0.01 / 396) / 3 = 0.000008418'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/methods.md?plain=1#L192-L193)
R7.5|The paper describes which data are excluded, if any, and why|To do|Missing: why only the last ten percent of the estimates is used
R7.6|The paper describes what is concluded if both approaches disagree|To do|

## R8. Results

ID|Requirement|Status|Proof
---|---|---|---
R8.1|The paper describes the result of each hypothesis, for both approaches|To do|Missing: actual results
R8.2|The paper describes the results of the controls|To do|
R8.3|The paper reports the test statistic, sample size, p value and effect size of each statistical test|To do|
R8.4|The paper reports the uncertainty of each estimate|To do|
R8.5|The results are described without interpretation, as this is done in the discussion|To do|
R8.6|The paper separates the preregistered analyses from exploratory analyses|To do|
R8.7|The paper has no example results left|To do|Missing: actual results, all current results are examples

## R9. Figures and tables

ID|Requirement|Status|Proof
---|---|---|---
R9.1|Each figure and table is numbered and is referred to in the text|To do|Missing: references in the text to Figures -1 and 0
R9.2|Each figure and table has a caption that can be understood without reading the text|To do|
R9.3|Each figure has labelled axes and a legend|To do|
R9.4|Each figure can be read by the colorblind|To do|Missing: another color scale, as Figures 1 and 3 use a scale from red to green
R9.5|A figure shows the chance to win the game, per combination of initial statistics and potion|To do|Missing: actual results, the current figures are examples
R9.6|A figure shows the best street at the first junction, per combination of initial statistics and potion|To do|Missing: actual results, the current figures are examples

## R10. Discussion and conclusions

ID|Requirement|Status|Proof
---|---|---|---
R10.1|The paper answers each research question|To do|
R10.2|The conclusions are supported by the results|To do|
R10.3|The paper compares its results to the claim by the author of the book, and to the literature|To do|
R10.4|The paper describes the limitations of the research, and their consequences for the conclusions|Done|['Because the optimal strategy avoids this fight, I expect this has no consequence for our conclusions.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd/docs/discussion.md?plain=1#L18-L19)<br>['This simplifies the problem quite drastically, as a player's luck is only tested rarely in optimal runs.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/discussion.md?plain=1#L24-L25)
R10.5|The paper describes the assumption that the simulated player has enough provisions to last the whole game, and what happens if this is untrue|To do|Missing: the description of this assumption, see [issue #4](https://github.com/richelbilderbeek/article_city_of_thieves/issues/4)
R10.6|The paper describes possible future research|To do|

## R11. Open science

ID|Requirement|Status|Proof
---|---|---|---
R11.1|The paper links to its preregistration|Done|['Preregistration at Open Science Foundation'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/README.md?plain=1#L3)
R11.2|The paper describes what the authors knew about the data before the preregistration|Done|['The author is familiar with the book, as he played the book as a kid, and played the game as an adult.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/discussion.md?plain=1#L29-L31)<br>['There has been an informal attempt to solve the game for an optimal character'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/discussion.md?plain=1#L33)
R11.3|The paper describes all deviations from the preregistration|To do|
R11.4|The paper describes where the code can be found, at a fixed version|To do|
R11.5|The paper describes where the data can be found|To do|
R11.6|The code and data have a license that allows reuse|To do|Missing: the code and data, the repository itself does have a license

## R12. Statements

ID|Requirement|Status|Proof
---|---|---|---
R12.1|The paper describes the contribution of each author|Done|['RJCB was the main writer of the manuscript.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L3)
R12.2|The paper acknowledges those that helped, but are not an author|Done|['together with Jeroen Niemandal, Carmen IJsebaart and Greg Fivash.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L5-L6)<br>['RJCB would like to thank the publisher of City Of Thieves'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L8-L9)
R12.3|The paper describes the permission by the publisher of the book to convert it to a game|Done|['allowed the conversion from book to game, as long as the game would be free, i.e. not commercial.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L9-L10)
R12.4|The paper describes the funding, or that there was none|To do|
R12.5|The paper describes the competing interests, or that there are none|To do|
R12.6|The paper describes if and how artificial intelligence was used to write it|Done|['To check if the requirements are fulfilled'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/d6239ead2252d880f0bf3bc0dfbef0c02bae0fed/docs/supplementary_materials.md?plain=1#L10)<br>['To fix the spelling and/or grammar of the text'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/d6239ead2252d880f0bf3bc0dfbef0c02bae0fed/docs/supplementary_materials.md?plain=1#L11)<br>['To point out inconsistencies in the text and, after asking the author, to make the text consistent'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd/docs/supplementary_materials.md?plain=1#L12)

## R13. References

ID|Requirement|Status|Proof
---|---|---|---
R13.1|Each claim that is not shown by the paper itself has a reference|To do|
R13.2|Each reference is cited in the text, and each citation is in the list of references|To do|Missing: citations in the text
R13.3|Each reference has a DOI or URL, when available|To do|Missing: a DOI or URL
R13.4|The paper describes the source of each image made by others|Done|['Cover of the first edition, featuring art by Iain McCaig'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/acknowledgements.md?plain=1#L14)

## R14. Language and form

ID|Requirement|Status|Proof
---|---|---|---
R14.1|The paper is written in correct English, without spelling errors|Done|[All spelling and grammar errors that were found are fixed](https://github.com/richelbilderbeek/article_city_of_thieves/commit/2a79b36b2173550e85a4e8ebee3e657dcdf67bcd)
R14.2|The paper follows the author guidelines of the journal it is submitted to|To do|
R14.3|The supplementary materials contain the details that are not needed to follow the paper, and are referred to in the text|Done|['See Supplementary materials chapter 'Getting into the city' for this optimal route.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/686ab65f74e0e65806aa4d14fdb272a8a4e84c5c/docs/methods.md?plain=1#L108)

## R15. AI policy

ID|Requirement|Status|Proof
---|---|---|---
R15.1|The paper is transparent in its AI usage|Done|['AI agents are used in all parts of this paper in a transparent way, as the `git` commit history shows the author of each commit.'](https://github.com/richelbilderbeek/article_city_of_thieves/blob/65058b9ddb2b83161db7009eac059b12e0e92161/docs/supplementary_materials.md?plain=1#L5-L6)
R15.2|The version commit history is transparent in who/what authored a commit|Done|[The commit history](https://github.com/richelbilderbeek/article_city_of_thieves/commits/07099118dfec9947842659a0a4236928c7be0ab2) shows the author of each commit, such as [a commit by the author of the paper](https://github.com/richelbilderbeek/article_city_of_thieves/commit/e169f01c803af63f2fbf22327f345a1b1de1a78e), [a commit by a contributor](https://github.com/richelbilderbeek/article_city_of_thieves/commit/819637c64d6972e634635b0c9a86df9ef0f9f059) and [a commit by an AI agent](https://github.com/richelbilderbeek/article_city_of_thieves/commit/07099118dfec9947842659a0a4236928c7be0ab2)
