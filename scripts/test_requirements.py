#!/usr/bin/env python3
"""Tests the requirements of the paper, which are in docs/requirements.md.

Each requirement that is done has one test here,
which starts with 'Tests R1.2: ' and the text of that requirement.
A test of a requirement on the text of the paper checks that the quotes,
that prove the requirement, are still in the paper.

Usage, from any folder: python3 scripts/test_requirements.py
"""

import inspect
import re
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
URL = "https://github.com/richelbilderbeek/article_city_of_thieves/"
QUOTE = re.compile(
    r"\['(.*?)'\]\(" + re.escape(URL) + r"blob/([0-9a-f]+)/([^?#)]+)\?plain=1#L(\d+)(?:-L(\d+))?\)"
)


def read(filename):
    """Read a file of this repository."""
    return (ROOT / filename).read_text(encoding="utf-8")


def git(*args):
    """Get the output of a git command."""
    return subprocess.run(
        ["git", "-C", str(ROOT), *args], capture_output=True, text=True, check=True
    ).stdout


def on_one_line(text):
    """Remove the line breaks and the Markdown at the start of lines."""
    text = re.sub(r"(?m)^\s*(?:[-*>]|#+|\d+\.)\s+", "", text)
    return re.sub(r"\s+", " ", text)


def get_lines():
    """Get the lines of the page with requirements."""
    return read("docs/requirements.md").splitlines()


def get_headings():
    """Get the headings of the sections, such as '1. Requirements'."""
    return [line[3:] for line in get_lines() if line.startswith("## ")]


def get_anchor(heading):
    """Get the link to a heading, e.g. '#1-requirements' for '1. Requirements'."""
    return "#" + re.sub(r"[^a-z0-9 -]", "", heading.lower()).replace(" ", "-")


def get_requirements():
    """Get the ID, text, status and proof of each requirement."""
    return [
        [cell.strip() for cell in line.strip("| ").split(" | ")]
        for line in get_lines()
        if re.match(r"\| R\d", line)
    ]


def get_done():
    """Get the requirements that are done."""
    return [row for row in get_requirements() if row[2] == "Done"]


def get_tests():
    """Get the documentation and line number of each test."""
    return [
        (test.__doc__, inspect.getsourcelines(test)[1])
        for name, test in inspect.getmembers(TestRequirements, inspect.isfunction)
        if name.startswith("test_")
    ]


class TestRequirements(unittest.TestCase):
    """One test per requirement that is done."""

    maxDiff = None

    def assert_in(self, filename, *quotes):
        """Check that a file has these quotes."""
        text = on_one_line(read(filename))
        for quote in quotes:
            self.assertIn(on_one_line(quote), text)

    def test_r1_1(self):
        """Tests R1.1: All requirements are kept in [`docs/requirements.md`](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/docs/requirements.md), in a table for each section"""
        self.assertEqual(len(get_headings()), read("docs/requirements.md").count("\n| ID |"))
        self.assertGreater(len(get_requirements()), 100)

    def test_r1_1_1(self):
        """Tests R1.1.1: A table of requirements has the columns 'ID' (such as `R1.1`), 'Requirement' (its text), 'Status' and 'Proof'"""
        headers = [line for line in get_lines() if line.startswith("| ID")]
        self.assertEqual({"| ID | Requirement | Status | Proof |"}, set(headers))
        for row in get_requirements():
            self.assertEqual(4, len(row), row)

    def test_r1_1_2(self):
        """Tests R1.1.2: The status of a requirement is 'Done' or 'To do'"""
        self.assertEqual({"Done", "To do"}, {row[2] for row in get_requirements()})

    def test_r1_1_3(self):
        """Tests R1.1.3: The 'Proof' column links to one or more pieces of proof that the requirement is done: a quote from the paper, the code or its version history, a test in the code, a screenshot or a GitHub issue that has been closed with success"""
        lines = {doc.split(":")[0]: line for doc, line in get_tests()}
        for id_, _, _, proof in get_done():
            self.assertIn("](https://", proof, id_)
            for quote, commit, filename, first, last in QUOTE.findall(proof):
                text = git("show", f"{commit}:{filename}").splitlines()
                text = "\n".join(text[int(first) - 1:int(last or first)])
                self.assertIn(on_one_line(quote), on_one_line(text), id_)
            for line in re.findall(r"test_requirements\.py#L(\d+)", proof):
                self.assertEqual(lines[f"Tests {id_}"], int(line), id_)

    def test_r1_1_4(self):
        """Tests R1.1.4: The pieces of proof are numbered, e.g. '1, 2, 3'"""
        for id_, _, _, proof in get_done():
            for number, piece in enumerate(proof.split("<br>"), 1):
                self.assertTrue(piece.startswith(f"{number}: "), id_)

    def test_r1_1_5(self):
        """Tests R1.1.5: The proof for a requirement with the 'To do' status always links to a GitHub issue"""
        for id_, _, status, proof in get_requirements():
            if status == "To do":
                self.assertRegex(proof, r"^\[#(\d+)\]\(" + URL + r"issues/\1\)", id_)

    def test_r1_2(self):
        """Tests R1.2: Each requirement has a number, `Ra.b`, where `a` is its section and `b` its place in the section (and `Ra.b.c` for a part of a requirement)"""
        ids = [row[0] for row in get_requirements()]
        for id_ in ids:
            self.assertRegex(id_, r"^R\d+\.\d+(\.\d+)?$")
        self.assertEqual(len(ids), len(set(ids)))

    def test_r1_2_1(self):
        """Tests R1.2.1: Each requirement that is done is tested by one minimal test, of which the documentation says which requirement it tests, such as `Tests R1.2: ...`"""
        expected = sorted(f"Tests {id_}: {text}" for id_, text, _, _ in get_done())
        self.assertEqual(expected, sorted(doc for doc, _ in get_tests()))

    def test_r1_3(self):
        """Tests R1.3: The section headings are numbered successively, starting at 1, such as '1. Requirements'. The requirements of a section start with the number of their section, such as `R1.`, and are numbered successively, as are their parts"""
        section, previous = 0, [0]
        for line in get_lines():
            if line.startswith("## "):
                section += 1
                self.assertTrue(line.startswith(f"## {section}. "), line)
                previous = [section, 0]
            elif re.match(r"\| R\d", line):
                current = [int(n) for n in line.split(" ")[1][1:].split(".")]
                following = [previous[:2] + [(previous + [0])[2] + 1]] if previous[1] else []
                following.append([section, previous[1] + 1])
                self.assertIn(current, following)
                previous = current

    def test_r1_4(self):
        """Tests R1.4: When a requirement mentions another section, such as [the abstract](#3-abstract) or [the phases](#17-phases), it links to that section"""
        anchors = [get_anchor(heading) for heading in get_headings()]
        for id_, text, _, _ in get_requirements():
            text = re.sub(r"`[^`]*`", "", text)
            for anchor in re.findall(r"\]\((#[^)]*)\)", text):
                self.assertIn(anchor, anchors, id_)
            for words, anchor in re.findall(r"\[([^]]*)\]\((#[^)]*)\)", text):
                for section in re.findall(r"\bR(\d+)", words):
                    self.assertTrue(anchor.startswith(f"#{section}-"), id_)
            self.assertNotRegex(re.sub(r"\[[^]]*\]\([^)]*\)", "", text), r"\bR\d", id_)

    def test_r2_1(self):
        """Tests R2.1: The paper has a title that describes its topic"""
        self.assert_in(
            "docs/README.md",
            "City of Thieves solved",
        )

    def test_r2_2(self):
        """Tests R2.2: The paper lists its authors, with their affiliations"""
        self.assert_in(
            "docs/README.md",
            "Richèl J.C. Bilderbeek",
            "Affiliation: NBIS (National Bioinformatics Infrastructure Sweden)",
        )

    def test_r2_3(self):
        """Tests R2.3: The paper mentions the corresponding author, with contact details"""
        self.assert_in(
            "docs/README.md",
            "Corresponding author: Richèl J.C. Bilderbeek, <richel.bilderbeek@nbis.se>",
        )

    def test_r2_4(self):
        """Tests R2.4: The paper has keywords"""
        self.assert_in(
            "docs/README.md",
            "Keywords: City of Thieves, gamebook, optimal strategy, persona, text adventure",
        )

    def test_r3_1(self):
        """Tests R3.1: The abstract introduces the topic"""
        self.assert_in(
            "docs/README.md",
            "City of Thieves is a text adventure in the form of a book.",
        )

    def test_r3_2(self):
        """Tests R3.2: The abstract describes the problem, i.e. what is unknown"""
        self.assert_in(
            "docs/README.md",
            "The optimal strategy to beat this game is unknown",
        )

    def test_r3_3(self):
        """Tests R3.3: The abstract describes the method in one or two sentences"""
        self.assert_in("docs/README.md", "For each persona and each of the 1188 possible characters, the chance to win the game is calculated exactly, by combining the chances of each outcome of each encounter.")

    def test_r4_1(self):
        """Tests R4.1: The paper describes the goal of the research"""
        self.assert_in(
            "docs/README.md",
            "Here I show the optimal strategy to beat this game for different amounts of luck involved.",
        )

    def test_r4_2(self):
        """Tests R4.2: The paper describes why the research is relevant"""
        self.assert_in(
            "docs/introduction.md",
            "answers all the questions a player of 'City of Thieves' may have, solving one more puzzle that has plagued humanity for decades.",
        )

    def test_r4_3(self):
        """Tests R4.3: The paper describes what is already known, with references to the literature"""
        self.assert_in("docs/introduction.md", "Earlier scientific research calculated the optimal use of luck in a single fight of the same series `[Johnston, 2022]`.")
        self.assert_in("docs/introduction.md", "a player has let a computer solve a complete adventure book of another series `[Hbtvl, 2022]`")
        self.assert_in("docs/introduction.md", "players have estimated the chance to win 'City of Thieves' by simulation `[Fighting Fantazine, 2024]`.")

    def test_r4_4(self):
        """Tests R4.4: The paper describes the knowledge gap"""
        self.assert_in(
            "docs/introduction.md",
            "It is an open question which potion is best to pick.",
            "It is unknown which of these three streets results in the highest chance of success.",
        )

    def test_r4_5(self):
        """Tests R4.5: The paper describes the claim by the author of the book that is challenged, with a reference"""
        self.assert_in(
            "docs/introduction.md",
            "Ian Livingstone, in the 'Hints' section (page 16) of 'City of Thieves' `[Livingstone, 1983]`",
        )

    def test_r4_6(self):
        """Tests R4.6: The paper describes the rules of the game, in enough detail for a reader that does not know the book"""
        self.assert_in(
            "docs/introduction.md",
            "To create a character, 4 dice are rolled.",
            "The one with the highest attack strength hits the other. If these are equal, nothing happens",
            "The test succeeds if the sum of the dice is equal to or lower than the luck or skill of the player.",
        )

    def test_r4_7(self):
        """Tests R4.7: The paper defines each term before it is used, and describes which terms mean the same, such as 'health' and 'condition'"""
        introduction = read("docs/introduction.md")
        self.assertLess(introduction.index("## Terms"), introduction.index("## Adventure books"))
        terms = re.findall(r"(?m)^([A-Z][A-Za-z ]+?) *\|.*\|(.*)$", introduction[:introduction.index("> Table I1:")])
        terms = {term: synonyms for term, synonyms in terms}
        self.assertEqual("Health", terms["Condition"])
        self.assertLessEqual({"Situation", "Junction", "Essential item", "Optimal strategy"}, set(terms))

    def test_r5_1(self):
        """Tests R5.1: The paper describes each research question as a testable hypothesis"""
        self.assert_in(
            "docs/hypotheses.md",
            "`H_1`: the dice rolls at the start of the game do not influence the chance of winning the game, when the game is played optimally",
            "`H_2`: the potion picked at the start of the game does not influence the chance of winning the game, when the game is played optimally",
            "`H_3`: it does not matter which of the three streets is picked at the initial junction for the chance of winning the game, when the game is played optimally",
        )
        self.assert_in(
            "docs/hypotheses.md",
            "`H_4`: if the player has the maximum initial statistics and follows a useful strategy, provisions do not matter",
        )
        self.assert_in(
            "docs/hypotheses.md",
            "`H_5`: if the player has the maximum initial statistics and follows a useful strategy, the choice of potion does not matter",
        )

    def test_r5_2(self):
        """Tests R5.2: The paper describes the reasoning behind each hypothesis"""
        self.assert_in(
            "docs/introduction.md",
            "according to the author, the adventure is constructed in such a way that these dice rolls are of less importance.",
            "In a game as complex as this one, the choice of a potion feels irrelevant.",
            "People (including the author) pick a street based on what feels best",
        )
        self.assert_in(
            "docs/hypotheses.md",
            "the initial 10 provisions are enough, even if the player nearly dies in all of these.",
            "The reasoning behind `H_5` follows from this: the health potion is only used when the provisions are finished",
        )

    def test_r5_3(self):
        """Tests R5.3: The paper describes, per hypothesis, which outcome accepts it and which outcome rejects it"""
        self.assert_in(
            "docs/methods.md",
            "If all values of `p_win` in a group are equal, `H_1` is accepted for that potion, else it is rejected.",
            "If the values of `p_win` are equal within each group, `H_2` is accepted, else it is rejected.",
            "If these three are equal for each character, `H_3` is accepted, else it is rejected.",
        )
        self.assert_in(
            "docs/methods.md",
            "If these two chances are equal for each of these, the player always has enough provisions and `H_4` is accepted, else it is rejected.",
        )
        self.assert_in(
            "docs/methods.md",
            "If these three are equal for each persona, `H_5` is accepted, else it is rejected.",
        )

    def test_r6_3(self):
        """Tests R6.3: The paper describes all differences between the book and the computer game"""
        self.assert_in(
            "docs/discussion.md",
            "There are some minor deviations from the book:",
        )

    def test_r6_4(self):
        """Tests R6.4: The paper describes how the simulated player behaves automatically, i.e. when it eats provisions, drinks potions and uses luck"""
        self.assert_in(
            "docs/methods.md",
            "The eating strategy has one option: keep full health.",
        )
        self.assert_in(
            "docs/methods.md",
            "The potion strategy has one option per potion, as each potion restores something else.",
        )
        self.assert_in(
            "docs/methods.md",
            "The luck strategy has one option: never use luck in fights.",
        )

    def test_r6_5(self):
        """Tests R6.5: The paper describes why its approach is used"""
        self.assert_in(
            "docs/methods.md",
            "makes it easier for a human to verify the results.",
        )
        self.assert_in(
            "docs/methods.md",
            "Personas are used, as these help to draw conclusions",
        )

    def test_r6_6(self):
        """Tests R6.6: The paper describes why and how the game is simplified"""
        self.assert_in(
            "docs/methods.md",
            "Before the chance to win is calculated, these routes are removed, so that a simpler problem remains.",
        )
        self.assert_in(
            "docs/methods.md",
            "The simplification of the graph is done by an AI, after which this is verified by a human.",
        )

    def test_r6_8(self):
        """Tests R6.8: The paper describes the value of each parameter, and the reason for that value"""
        self.assert_in(
            "docs/methods.md",
            "Two chances are called equal if these differ by less than 10^-6. This value is picked, as it is bigger than the error of the calculation and far smaller than any difference that matters to a player.",
        )

    def test_r6_9(self):
        """Tests R6.9: The paper describes the variables that are measured, and which hypothesis each of these helps answer"""
        self.assert_in(
            "docs/methods.md",
            "Per character, `p_win` is the chance to win the game of the best persona. It is used to answer `H_1` and `H_2`.",
            "For `H_3`, this is done per street",
        )
        self.assert_in(
            "docs/methods.md",
            "For `H_4` and `H_5`, the chance to win of each persona is used",
        )

    def test_r6_10(self):
        """Tests R6.10: The paper describes the sample size, i.e. the number of characters"""
        self.assert_in(
            "docs/methods.md",
            "resulting in 1188 characters.",
        )

    def test_r6_16(self):
        """Tests R6.16: A strategy is a set of choices that are decided at the start of the game. It can include visiting events with randomness, yet always has a backup strategy"""
        self.assert_in(
            "docs/methods.md",
            "A **strategy** is a set of (useful) choices that are decided at the start of the game.",
        )
        self.assert_in(
            "docs/methods.md",
            "A strategy can include visiting events with randomness. For each outcome after which an option cannot be followed anymore, it has a backup strategy, that is decided at the start of the game too.",
        )

    def test_r6_17(self):
        """Tests R6.17: Strategies are mutually exclusive"""
        self.assert_in(
            "docs/methods.md",
            "The options of a strategy are mutually exclusive: a player picks exactly one of these and sticks to it.",
        )

    def test_r6_18(self):
        """Tests R6.18: Due to an unavoidable random event at chapter 148, each strategy has a backup strategy, which can be decided upon at the start too, yet based on which item is stolen"""
        self.assert_in(
            "docs/methods.md",
            "each player loses either 1 gold or one random item. This event cannot be avoided",
        )
        self.assert_in("docs/simplified_tower.md", "**The skeleton key is lost**", "**The silver scorpion brooch is lost**")

    def test_r6_19(self):
        """Tests R6.19: A 'persona' is defined as a collection of strategies"""
        self.assert_in(
            "docs/methods.md",
            "A **persona** is a collection of strategies: it has one option for each strategy.",
        )

    def test_r6_20(self):
        """Tests R6.20: The page 'Simplified tower' shows all personas"""
        rows = re.findall(r"^(\d+)\|(.+)\|(.+)\|(.+)\|(?:Any|Key Street)$", read("docs/simplified_tower.md"), re.M)
        self.assertEqual([int(row[0]) for row in rows], list(range(1, 49)))
        self.assertEqual(len({row[1:] for row in rows}), 3 * 8 * 2)

    def test_r6_21(self):
        """Tests R6.21: All personas that are relevant to the sub-problem are shown in an appendix"""
        pattern = r"^\d+\|.+\|.+\|.+\|(?:Any|Key Street)$"
        appendix = read("docs/supplementary_materials.md").split("## Appendix G: personas")[1]
        personas = re.findall(pattern, appendix, re.M)
        self.assertEqual(3 * 8 * 2, len(personas))
        # These are the personas that the script found
        self.assertEqual(re.findall(pattern, read("docs/simplified_tower.md"), re.M), personas)

    def test_r7_1(self):
        """Tests R7.1: The paper describes one statistical test per hypothesis, or why no test is needed"""
        self.assert_in(
            "docs/methods.md",
            "Hence, no statistical tests are needed to answer the hypotheses.",
        )

    def test_r7_2(self):
        """Tests R7.2: The paper describes which data are excluded, if any, and why"""
        self.assert_in(
            "docs/methods.md",
            "No data is excluded.",
        )

    def test_r9_1(self):
        """Tests R9.1: Each figure and table is numbered and is referred to in the text"""
        names = ["README", "introduction", "hypotheses", "methods", "results", "discussion"]
        names += ["references", "supplementary_materials", "solution"]
        names += ["acknowledgements", "simplified_tower", "methods_step_2_details"]
        captions, words = [], ""
        for name in names:
            lines = read(f"docs/{name}.md").splitlines()
            for kind, start in [("Figure", r"!\["), ("Table", r":?-+:?(\|-+)+$")]:
                n_shown = len([line for line in lines if re.match(start, line)])
                found = [re.match(rf"> (?:\[Example\] )?({kind} [A-Z]?\d+):", line) for line in lines]
                found = [match[1] for match in found if match]
                self.assertEqual(n_shown, len(found), f"{kind}s without a caption in {name}")
                captions += found
            words += " ".join(line for line in lines if not line.startswith(">")) + " "
        self.assertEqual(len(captions), len(set(captions)))
        mentioned = set(re.findall(r"(?:Figure|Table) [A-Z]?\d+", words))
        for kind, letter, first, link, last in re.findall(
            r"(Figure|Table)s ([A-Z]?)(\d+) (and|to) [A-Z]?(\d+)", words
        ):
            mentioned |= {f"{kind} {letter}{n}" for n in range(int(first), int(last) + 1)}
        self.assertEqual(set(), set(captions) - mentioned)

    def test_r9_4(self):
        """Tests R9.4: Each figure can be read by the colorblind"""
        self.assert_in("figures/functions.R", "scale_fill_viridis_c(")
        okabe_ito = {"#E69F00", "#56B4E9", "#009E73", "#F0E442", "#0072B2", "#D55E00", "#CC79A7", "#999999"}
        for filename in ["figures/functions.R", "city_gate.dot"]:
            colors = re.findall(r'"(#[0-9A-Fa-f]{6})"', read(filename))
            self.assertLessEqual(set(colors), okabe_ito)

    def test_r10_5(self):
        """Tests R10.5: The paper describes what is assumed about the provisions lasting the whole game"""
        self.assert_in(
            "docs/discussion.md",
            "No assumption is made that the provisions last the whole game: the calculation takes into account that provisions can run out.",
            "It is assumed, however, that it is best to eat a provision as soon as no food is wasted",
        )

    def test_r11_1(self):
        """Tests R11.1: The paper is not a preregistration. Instead, it is transparent about what the author knew, what was done and when"""
        self.assert_in(
            "docs/methods.md",
            "This paper is not a preregistration. Instead, it intends to be transparent:",
        )
        self.assert_in(
            "docs/methods.md",
            "the version history shows when, and by whom, each part was written.",
        )

    def test_r11_2(self):
        """Tests R11.2: The paper describes what the authors knew about the data before running the full experiment"""
        self.assert_in(
            "docs/discussion.md",
            "The author is familiar with the book, as he played the book as a kid, and played the game as an adult.",
            "There has been an informal attempt to solve the game for an optimal character",
            "Hence, the author expects that `H_1` will be rejected. This was only one fight: the experiment itself has not been run.",
        )

    def test_r11_5(self):
        """Tests R11.5: The paper describes where the data can be found"""
        folders = ["calculation/results/encounters"]
        self.assert_in(
            "docs/supplementary_materials.md",
            "All data are public:",
            "Each release of this repository is archived at Zenodo",
            "`simplification/tower_choices.csv`",
            *[f"`{folder}`" for folder in folders],
        )
        files = git("ls-files").splitlines()
        self.assertIn("simplification/tower_choices.csv", files)
        for folder in folders:
            self.assertTrue(any(filename.startswith(folder + "/") for filename in files), folder)

    def test_r11_6(self):
        """Tests R11.6: The code and data have a license that allows reuse"""
        self.assert_in(
            "docs/supplementary_materials.md",
            "The code and data of this paper and the computer game have the GNU General Public License, version 3.",
        )
        self.assert_in("LICENSE", "GNU GENERAL PUBLIC LICENSE", "Version 3, 29 June 2007")

    def test_r11_7(self):
        """Tests R11.7: The paper describes that the author knows the results of the subset of the game, before the experiment is run on the full game"""
        self.assert_in(
            "docs/discussion.md",
            "Hence, the author will know those results before the experiment is run on the full game.",
        )

    def test_r11_9(self):
        """Tests R11.9: All scripts needed to run any code for this research are public"""
        files = git("ls-files").splitlines()
        for filename in [
            "calculation/src/bin/calculate_outcome.rs",
            "figures/create_outcome_figure.R",
            "scripts/build_computer_game.sh",
            "simplification/simplify_tower.py",
        ]:
            self.assertIn(filename, files)

    def test_r11_10(self):
        """Tests R11.10: Whenever the AI agent discovers initial knowledge by the author, this is always mentioned in the paper"""
        self.assert_in(
            "docs/discussion.md",
            "The character with the best dice rolls died in 8 of these 1000 runs, the character with the worst dice rolls died in 999 of these.",
            "an AI agent calculated the chance to survive the unavoidable fight against the three skeletons",
            "From these, the author found out how much the initial dice rolls matter.",
            "In the same phase, an AI agent found out which potions can be used from chapter 201",
        )

    def test_r12_1(self):
        """Tests R12.1: The paper describes the contribution of each author"""
        self.assert_in(
            "docs/acknowledgements.md",
            "RJCB is the only author of the manuscript.",
        )

    def test_r12_2(self):
        """Tests R12.2: The paper acknowledges those that helped, but are not an author"""
        self.assert_in(
            "docs/acknowledgements.md",
            "together with Jeroen Niemandal, Carmen IJsebaart and Greg Fivash.",
            "RJCB would like to thank the publisher of City Of Thieves",
        )

    def test_r12_3(self):
        """Tests R12.3: The paper describes the permission by the publisher of the book to convert it to a game"""
        self.assert_in(
            "docs/acknowledgements.md",
            "allowed the conversion from book to game, as long as the game would be free, i.e. not commercial.",
        )

    def test_r12_4(self):
        """Tests R12.4: The paper describes the funding, or that there was none"""
        self.assert_in(
            "docs/acknowledgements.md",
            "This work is not funded.",
        )

    def test_r12_5(self):
        """Tests R12.5: The paper describes the competing interests, or that there are none"""
        self.assert_in(
            "docs/acknowledgements.md",
            "The author declares that there are no competing interests.",
        )

    def test_r12_6(self):
        """Tests R12.6: The paper describes if and how artificial intelligence was used to write it"""
        self.assert_in(
            "docs/supplementary_materials.md",
            "To check if the requirements are fulfilled",
            "To fix the spelling and/or grammar of the text",
            "To point out inconsistencies in the text and, after asking the author, to make the text consistent",
            "To add small clarifications, after asking the author",
            "To suggest the calculation and the example games of an earlier version of the methods, which were accepted by the author",
            "To rewrite the methods, results, discussion and supplementary materials to this calculation, upon request of the author",
            "To write and test the program that does the calculation, and the scripts that create the figures and tables, upon request of the author",
        )

    def test_r13_1(self):
        """Tests R13.1: Each claim that is not shown by the paper itself has a reference"""
        self.assert_in("docs/introduction.md", "similar to fantasy role-playing games of that time `[Fine, 1983]`.")
        self.assert_in("docs/introduction.md", "In the 1980s, adventure books, such as 'City of Thieves' `[Livingstone, 1983]`")
        self.assert_in("docs/discussion.md", "a machine learning technique called Q learning `[Watkins & Dayan, 1992]`.")
        self.assert_in("docs/introduction.md", "A search on Google Scholar on 2026-12-28, for 'City of Thieves', gave no relevant results.")

    def test_r13_3(self):
        """Tests R13.3: Each reference has a DOI or URL, when available"""
        references = [line for line in read("docs/references.md").splitlines() if line.startswith(" * ")]
        self.assertGreater(len(references), 0)
        for reference in references:
            self.assertRegex(reference, r"<https://[^>]+>$")

    def test_r13_4(self):
        """Tests R13.4: The paper describes the source of each image made by others"""
        self.assert_in(
            "docs/acknowledgements.md",
            "Cover of the first edition, featuring art by Iain McCaig",
        )

    def test_r13_5(self):
        """Tests R13.5: Sources are properly cited"""
        self.assert_in(
            "docs/introduction.md",
            "`[Fighting Fantazine, 2024]`",
            "`[Fine, 1983]`",
            "`[Hbtvl, 2022]`",
            "`[Johnston, 2022]`",
            "`[Livingstone, 1983]`",
        )
        self.assert_in("docs/discussion.md", "`[Watkins & Dayan, 1992]`")
        self.assert_in("docs/supplementary_materials.md", "`[Bilderbeek, 2026]`")

    def test_r13_6(self):
        """Tests R13.6: Sources are cited using `[author(s), year]`, i.e. they are in `code case`"""
        for path in (ROOT / "docs").glob("*.md"):
            text = path.read_text(encoding="utf-8")
            self.assertNotRegex(text, r"\([A-Z][A-Za-z& ]+, \d{4}\)", path.name)
            self.assertNotRegex(text, r"(?<!`)\[[A-Z][A-Za-z& ]+, \d{4}\]", path.name)

    def test_r13_7(self):
        """Tests R13.7: If a source is cited, the full citation can be found at the References page"""
        references = read("docs/references.md")
        for reference in [
            "Bellman, 1957",
            "Bilderbeek, 2026",
            "Fighting Fantazine, 2024",
            "Fine, 1983",
            "Hbtvl, 2022",
            "Johnston, 2022",
            "Livingstone, 1983",
            "R Core Team, 2024",
            "Watkins & Dayan, 1992",
            "Wickham, 2016",
        ]:
            self.assertRegex(references, re.escape(f"`[{reference}]`") + r" .+\. .+\d{4}\.")

    def test_r14_1(self):
        """Tests R14.1: The paper is written in correct English, without spelling errors"""
        pages = [str(path) for path in (ROOT / "docs").glob("*.md")]
        result = subprocess.run(["codespell", *pages], capture_output=True, text=True, check=False)
        self.assertEqual("", result.stdout + result.stderr)

    def test_r14_3(self):
        """Tests R14.3: The supplementary materials contain the details that are not needed to follow the paper, and are referred to in the text"""
        self.assert_in(
            "docs/methods.md",
            "[Appendix A](supplementary_materials.md#appendix-a-",
            "(see the [supplementary materials](supplementary_materials.md#example-game-with-two-fights))",
        )
        self.assert_in("docs/supplementary_materials.md", "Appendix A: outcome of the fight against the two moon dogs")

    def test_r15_1(self):
        """Tests R15.1: The paper is transparent in its AI usage"""
        self.assert_in(
            "docs/supplementary_materials.md",
            "AI agents are used in all parts of this paper in a transparent way, as the `git` commit history shows the author of each commit.",
        )

    def test_r15_2(self):
        """Tests R15.2: The version commit history is transparent in who/what authored a commit"""
        authors = set(git("log", "--format=%an").splitlines())
        self.assertIn("Claude", authors)
        self.assertIn("richelbilderbeek", authors)

    def test_r15_3(self):
        """Tests R15.3: The paper is mostly written by a human. An AI agent is mostly used to check if all requirements are fulfilled. AI agents are used for small modifications to the text, and for bigger ones only upon request of the author"""
        self.assert_in(
            "docs/supplementary_materials.md",
            "To check if the requirements are fulfilled",
            "upon request of the author",
        )

    def test_r16_1(self):
        """Tests R16.1: The calculation is written in Rust, as this is fast, safe and reproducible"""
        self.assertTrue(list((ROOT / "calculation/src").glob("*.rs")))

    def test_r16_2(self):
        """Tests R16.2: The calculation does not use the code of the computer game"""
        self.assertRegex(read("calculation/Cargo.toml") + "\n[end]", r"^(?![\s\S]*\[dependencies\]\s*\w)")

    def test_r16_3(self):
        """Tests R16.3: The Rust code is in the same repository as the paper, so that one version holds the paper, code and results"""
        self.assertIn("calculation/src/bin/calculate_outcome.rs", git("ls-files").splitlines())

    def test_r16_4(self):
        """Tests R16.4: The versions of Rust and all its packages are fixed, using `rust-toolchain.toml` and `Cargo.lock`"""
        self.assertRegex(read("calculation/rust-toolchain.toml"), r'channel = "\d+\.\d+\.\d+"')
        self.assertIn("calculation/Cargo.lock", git("ls-files").splitlines())

    def test_r16_6(self):
        """Tests R16.6: The figures and tables are made in R, from the `.csv` files that are created by the calculation"""
        self.assert_in(
            "figures/create_outcome_figure.R",
            "read.csv",
            "ggsave(",
        )

    def test_r17_1(self):
        """Tests R17.1: The paper has two phases. In the first phase, the experiment is run on a subset of the full game. In the second phase, the experiment is run on the full game"""
        self.assert_in(
            "docs/methods.md",
            "In the first phase, the experiment is run on a subset of the full game",
        )
        self.assert_in(
            "docs/methods.md",
            "In the second phase, the experiment is prepared for the full game.",
        )

    def test_r18_1(self):
        """Tests R18.1: A new release is created when a version tag is pushed. This version tag triggers a CI script that builds the paper and attaches its files to a GitHub release"""
        script = read(".github/workflows/create_release.yaml")
        for text in ["tags:", "./create_pdf.sh", "gh release create", "docs/article.pdf"]:
            self.assertIn(text, script)
        self.assertIn("v1.1", git("tag").splitlines())

    def test_r18_2(self):
        """Tests R18.2: Changes between releases are written down and readable from the Zensical website"""
        self.assertIn('"changes.md"', read("zensical.toml"))
        for version in git("tag", "--list", "v*").splitlines():
            self.assertIn(f"## {version}", read("docs/changes.md").splitlines())

    def test_r19_1(self):
        """Tests R19.1: The calculation of the outcome of an encounter is done in Rust"""
        self.assert_in("calculation/src/bin/calculate_outcome.rs", "fn calculate_outcome(")

    def test_r19_2(self):
        """Tests R19.2: The script has the path `./calculation/src/bin/calculate_outcome.rs`"""
        self.assertIn("calculation/src/bin/calculate_outcome.rs", git("ls-files").splitlines())

    def test_r19_3(self):
        """Tests R19.3: The script takes 3, 6 or 9 input arguments, to calculate the outcome state for 1, 2 or 3 monsters. The three arguments per monster have the same order and meaning as how a monster is described, i.e. its skill, condition and attack damage. For example, `4 5 2` is the first Death Hawk, which has skill 4, condition 5 and does 2 attack damage"""
        self.assert_in("calculation/src/bin/calculate_outcome.rs", "[3, 6, 9].contains(", 'parse_monsters(&to_arguments("4 5 2")), Ok(vec![DEATH_HAWK])')

    def test_r19_4(self):
        """Tests R19.4: The script creates a file that is named after its input arguments, separated by underscores and with a `.csv` extension, e.g. `4_5_2.csv` for the first Death Hawk. The name of the monster is unimportant: other monsters with the same skill, condition and attack damage have the same outcome"""
        self.assert_in("calculation/tests/calculate_outcome.rs", 'run(&["4", "5", "2"]', 'folder.join("4_5_2.csv")')

    def test_r19_5(self):
        """Tests R19.5: The output file has the columns `start_skill`, `start_condition`, `p`, `end_skill` and `end_condition`. The first two describe the status of the player at the start, where `p` is the chance to have the status of the last two at the end"""
        for path in (ROOT / "calculation/results/encounters").glob("*.csv"):
            header = path.read_text(encoding="utf-8").splitlines()[0]
            self.assertEqual("start_skill,start_condition,p,end_skill,end_condition", header)

    def test_r19_6(self):
        """Tests R19.6: The script is tested with a code coverage of 100%"""
        self.assert_in(".github/workflows/check_outcome.yaml", "--fail-under-lines 100 --fail-under-functions 100")

    def test_r19_7(self):
        """Tests R19.7: The results of the script are shown in a figure that visualizes all information"""
        self.assert_in("docs/supplementary_materials.md", "](encounters/9_9_2_10_7_2.png)")
        self.assertTrue((ROOT / "docs/encounters/9_9_2_10_7_2.png").exists())

    def test_r19_8(self):
        """Tests R19.8: The appendix shows the results of the script for a player with the maximum statistics versus the mummy, including an explanation of that image"""
        self.assert_in("docs/supplementary_materials.md", "](encounters/7_12_2_for_12_24.png)", "Each bar is one way in which the fight can end, hence all bars together are 100%.")
        self.assertTrue((ROOT / "docs/encounters/7_12_2_for_12_24.png").exists())

    def test_r19_9(self):
        """Tests R19.9: For each encounter after chapter 201, there is an appendix"""
        text = read("docs/supplementary_materials.md")
        appendices = re.findall(r"(?ms)^## Appendix [A-Z]: outcome .*?(?=^## |\Z)", text)
        # The chapters with a fight that remain in the simplified tower
        chapters = {"207", "217", "361", "385", "425", "431"}
        found = [re.search(r"at \[?chapter (\d+)", appendix)[1] for appendix in appendices]
        self.assertEqual(sorted(chapters), sorted(found))

    def test_r19_9_1(self):
        """Tests R19.9.1: Each of these appendices shows the distribution of the outcomes of the encounter, for both the best and the worst player, i.e. a player with the maximum and a player with the minimum initial statistics"""
        text = read("docs/supplementary_materials.md")
        for letter in re.findall(r"(?m)^## Appendix ([A-Z]): outcome", text):
            for number, player in [(1, "12_24"), (2, "7_14")]:
                figure = re.search(rf"\]\((encounters/\w+_for_{player}\.png)\)\s+> Figure {letter}{number}:", text)
                self.assertTrue((ROOT / "docs" / figure[1]).exists())

    def test_r19_9_2(self):
        """Tests R19.9.2: Each of these appendices shows the distributions of the outcomes of the encounter, for a player with any statistics at the start"""
        text = read("docs/supplementary_materials.md")
        for letter in re.findall(r"(?m)^## Appendix ([A-Z]): outcome", text):
            figure = re.search(rf"\]\((encounters/\w+\.png)\)\s+> Figure {letter}3:", text)
            self.assertNotIn("_for_", figure[1])
            self.assertTrue((ROOT / "docs" / figure[1]).exists())

    def test_r19_9_3(self):
        """Tests R19.9.3: These appendices also show the commands to create those results and figures"""
        text = read("docs/supplementary_materials.md")
        for appendix in re.findall(r"(?ms)^## Appendix [A-Z]: outcome .*?(?=^## |\Z)", text):
            commands = re.search(r"(?s)```bash\n(.*?)```", appendix)[1]
            self.assertIn("--bin calculate_outcome -- ", commands)
            figures = re.findall(r"\]\((encounters/\w+\.png)\)", appendix)
            self.assertEqual(3, len(figures))
            for figure in figures:
                self.assertIn(f"docs/{figure}", commands)


if __name__ == "__main__":
    unittest.main()
