# Requirements

These are the requirements of the paper.
This is a sketch, based on the content of this website
and on what is expected of a scientific paper in general.

The 'Where' column links to where a requirement belongs in the paper,
or to its GitHub issue.
It is 'Not yet' if the paper has no such part yet.

## R1. Requirements

ID  |Requirement
----|------------------------------------------------------------------------------------------
R1.1|These requirements are not followed yet, they only provide an overview what is expected

## R2. Title and authors

ID|Requirement|Where
---|---|---
R2.1|The paper has a title that describes its topic|[Start](README.md)
R2.2|The paper lists its authors, with their affiliations|Not yet
R2.3|The paper mentions the corresponding author, with contact details|Not yet
R2.4|The paper has keywords|Not yet

## R3. Abstract

ID|Requirement|Where
---|---|---
R3.1|The abstract introduces the topic|[Abstract](README.md#abstract)
R3.2|The abstract describes the problem, i.e. what is unknown|[Abstract](README.md#abstract)
R3.3|The abstract describes the method in one or two sentences|[Abstract](README.md#abstract)
R3.4|The abstract describes the main result|[Abstract](README.md#abstract)
R3.5|The abstract describes the relevance of the main result|[Abstract](README.md#abstract)
R3.6|The abstract can be understood without reading the rest of the paper|[Abstract](README.md#abstract)

## R4. Introduction

ID|Requirement|Where
---|---|---
R4.1|The paper describes the goal of the research|[Introduction](introduction.md)
R4.2|The paper describes why the research is relevant|[Introduction](introduction.md)
R4.3|The paper describes what is already known, with references to the literature|[Introduction](introduction.md)
R4.4|The paper describes the knowledge gap|[Introduction](introduction.md)
R4.5|The paper describes the claim by the author of the book that is challenged, with a reference|[Introduction](introduction.md#premise)
R4.6|The paper describes the rules of the game, in enough detail for a reader that does not know the book|[Introduction](introduction.md#game-rules)
R4.7|The paper defines each term before it is used, and describes which terms mean the same, such as 'health' and 'condition'|[Introduction](introduction.md#three-statistics-description)

## R5. Hypotheses

ID|Requirement|Where
---|---|---
R5.1|The paper describes each research question as a testable hypothesis|[Hypotheses](hypotheses.md)
R5.2|The paper describes the reasoning behind each hypothesis|[Hypotheses](hypotheses.md)
R5.3|The paper describes, per hypothesis, which outcome accepts it and which outcome rejects it|[Methods](methods.md#approach-1-inference)

## R6. Methods

ID|Requirement|Where
---|---|---
R6.1|The methods are described in enough detail to be reproduced by others|[Methods](methods.md)
R6.2|The paper describes how the book is converted to a computer game and to a graph|[Methods](methods.md#book-to-digital-conversion)
R6.3|The paper describes all differences between the book and the computer game|[Discussion](discussion.md#discussions)
R6.4|The paper describes how the simulated player behaves automatically, i.e. when it eats provisions, drinks potions and uses luck|[Issue #4](https://github.com/richelbilderbeek/article_city_of_thieves/issues/4)
R6.5|The paper describes why two approaches are used|[Methods](methods.md#approaches)
R6.6|The paper describes why and how the game is simplified|[Methods](methods.md#how-to-simplify-the-problem)
R6.7|The paper describes the machine learning algorithm, with a reference|[Methods](methods.md#approach-1-q-learning)
R6.8|The paper describes the value of each parameter, and the reason for that value|[Methods](methods.md#approach-1-q-learning-parameters)
R6.9|The paper describes the variables that are measured, and which hypothesis each of these helps answer|[Methods](methods.md#approach-1-variables-being-measured)
R6.10|The paper describes the sample size, i.e. the number of characters and the number of runs per character|[Methods](methods.md#approach-1-inference)
R6.11|The paper describes the stopping rule|[Methods](methods.md#approach-1-stopping-rule)
R6.12|The paper describes the controls, and what is concluded if a control fails|[Methods](methods.md#approach-1-variables-being-measured)
R6.13|The paper describes how the chance to win the game is calculated mathematically|[Methods](methods.md#approach-2-inference)
R6.14|The paper describes the software used, with version numbers and references|Not yet
R6.15|The paper describes the random number generator seeds used|Not yet

## R7. Statistics

ID|Requirement|Where
---|---|---
R7.1|The paper describes one statistical test per hypothesis, or why no test is needed|[Methods](methods.md#approach-1-inference)
R7.2|The paper describes why each statistical test is suitable, including its assumptions|[Methods](methods.md#approach-1-inference)
R7.3|The paper describes the significance level, and the reason for that value|[Methods](methods.md#approach-1-inference)
R7.4|The paper describes how multiple testing is corrected for|[Methods](methods.md#approach-1-inference)
R7.5|The paper describes which data are excluded, if any, and why|Not yet
R7.6|The paper describes what is concluded if both approaches disagree|Not yet

## R8. Results

ID|Requirement|Where
---|---|---
R8.1|The paper describes the result of each hypothesis, for both approaches|[Results](results.md)
R8.2|The paper describes the results of the controls|[Results](results.md)
R8.3|The paper reports the test statistic, sample size, p value and effect size of each statistical test|[Results](results.md)
R8.4|The paper reports the uncertainty of each estimate|[Results](results.md)
R8.5|The results are described without interpretation, as this is done in the discussion|[Results](results.md)
R8.6|The paper separates the preregistered analyses from exploratory analyses|[Results](results.md)
R8.7|The paper has no example results left|[Results](results.md)

## R9. Figures and tables

ID|Requirement|Where
---|---|---
R9.1|Each figure and table is numbered and is referred to in the text|[Results](results.md)
R9.2|Each figure and table has a caption that can be understood without reading the text|[Results](results.md)
R9.3|Each figure has labelled axes and a legend|[Results](results.md)
R9.4|Each figure can be read by the colorblind|[Results](results.md)
R9.5|A figure shows the chance to win the game, per combination of initial statistics and potion|[Results](results.md)
R9.6|A figure shows the best street at the first junction, per combination of initial statistics and potion|[Results](results.md)

## R10. Discussion and conclusions

ID|Requirement|Where
---|---|---
R10.1|The paper answers each research question|[Conclusions](discussion.md#conclusions)
R10.2|The conclusions are supported by the results|[Conclusions](discussion.md#conclusions)
R10.3|The paper compares its results to the claim by the author of the book, and to the literature|[Discussion](discussion.md#discussions)
R10.4|The paper describes the limitations of the research, and their consequences for the conclusions|[Discussion](discussion.md#discussions)
R10.5|The paper describes the assumption that the simulated player has enough provisions to last the whole game, and what happens if this is untrue|[Issue #4](https://github.com/richelbilderbeek/article_city_of_thieves/issues/4)
R10.6|The paper describes possible future research|Not yet

## R11. Open science

ID|Requirement|Where
---|---|---
R11.1|The paper links to its preregistration|[Start](README.md)
R11.2|The paper describes what the authors knew about the data before the preregistration|[Knowledge of the data](discussion.md#knowledge-of-the-data)
R11.3|The paper describes all deviations from the preregistration|Not yet
R11.4|The paper describes where the code can be found, at a fixed version|Not yet
R11.5|The paper describes where the data can be found|Not yet
R11.6|The code and data have a license that allows reuse|[License](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/LICENSE)

## R12. Statements

ID|Requirement|Where
---|---|---
R12.1|The paper describes the contribution of each author|[Acknowledgements](acknowledgements.md)
R12.2|The paper acknowledges those that helped, but are not an author|[Acknowledgements](acknowledgements.md)
R12.3|The paper describes the permission by the publisher of the book to convert it to a game|[Acknowledgements](acknowledgements.md)
R12.4|The paper describes the funding, or that there was none|Not yet
R12.5|The paper describes the competing interests, or that there are none|Not yet
R12.6|The paper describes if and how artificial intelligence was used to write it|Not yet

## R13. References

ID|Requirement|Where
---|---|---
R13.1|Each claim that is not shown by the paper itself has a reference|[References](references.md)
R13.2|Each reference is cited in the text, and each citation is in the list of references|[References](references.md)
R13.3|Each reference has a DOI or URL, when available|[References](references.md)
R13.4|The paper describes the source of each image made by others|[Images](acknowledgements.md#images)

## R14. Language and form

ID|Requirement|Where
---|---|---
R14.1|The paper is written in correct English, without spelling errors|Whole paper
R14.2|The paper follows the author guidelines of the journal it is submitted to|Whole paper
R14.3|The supplementary materials contain the details that are not needed to follow the paper, and are referred to in the text|[Supplementary materials](supplementary_materials.md)
