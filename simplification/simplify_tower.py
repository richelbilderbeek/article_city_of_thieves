#!/usr/bin/env python3
"""Check the simplified tower and create its page and graph.

This only follows routes: it rolls no dice and calculates no chance to win.

Usage, from the root of this repository, after having run scripts/build_computer_game.sh:

  ./simplification/simplify_tower.py
"""

import csv
import re
import subprocess
from collections import Counter
from functools import cache
from itertools import product
from pathlib import Path

CHAPTERS_FOLDER = Path("computer_game/Files")
FIRST_CHAPTER = 201
LAST_CHAPTER = 400
RING = "ring_of_the_golden_eye"
# These choices are yes/no questions about what the player has: there is nothing to choose
QUESTIONS = {138, 193, 257, 263, 292, 297}
# The items to enter the tower with, that change which choices there are or are useful
ITEMS = ["skeleton_key", "lantern", "ring_of_fire", "silver_scorpion_brooch",
         "garlic", "golden_owl", "mirror", "ring_of_ice"]
# The computer game has no titles for these chapters
TITLES = {214: "Take the battle axe", 391: "Enter the dark room", 203: "Shoot the silver arrow", 207: "Fight two death hawks", 217: "Fight two moon dogs",
          361: "Fight two zombies", 385: "Fight three skeletons", 425: "Fight the mummy",
          431: "Fight a random monster"}
# After this chapter, no items are found by chance anymore
CHAPTER_AFTER_RANDOM_FIGHT = 217
EVENTS = {35: "Get the shield", 339: "Skip the shield", 228: "Shield for free", 207: "Hawks", 361: "Zombies",
          425: "Fight the mummy", 106: "Throw the lantern", 286: "Use the ring of fire"}
MUMMY = {event: "Mummy" for event in ["Fight the mummy", "Throw the lantern", "Use the ring of fire"]}
ITEMS_FROM_KEY_STREET = {"skeleton_key", "silver_scorpion_brooch"}
# How the page calls the options of the shield strategy
SHIELD = {"Shield for free": "Get the skeleton key", "Get the shield": "Attack the servant",
          "Skip the shield": "Skip the unicorn shield"}
HAWK = ["Hawks, mummy", "Mummy, hawks", "Mummy", "Zombies, hawks, mummy", "Hawks, zombies, mummy",
        "Hawks, mummy, zombies", "Mummy, zombies, hawks", "Mummy, hawks, zombies"]
MONSTERS = ["first_zombie", "first_death_hawk", "ape_man"]


@cache
def read_mechanics(chapter):
    text = (CHAPTERS_FOLDER / f"{chapter}.txt").read_text(encoding="latin-1")
    return re.sub(r"\s+", " ", text.split("@", 1)[1])


@cache
def read_choices(chapter):
    """Get the choices of a chapter as (text, condition, next chapter)"""
    pattern = r"option (.*?)\s*@\s*(?:(if(?:not)? .*?) )?goto (\d+)"
    choices = re.findall(pattern, read_mechanics(chapter), re.I)
    return [(text, condition, int(goto)) for text, condition, goto in choices]


@cache
def read_next_chapters(chapter):
    return [int(c) for c in re.findall(r"goto (\d+)", read_mechanics(chapter), re.I)]


def is_true(condition, state):
    """Check a condition of the computer game, such as 'if has_not seen_mummy'"""
    if not condition:
        return True
    words = condition.lower().split()
    is_negated = words[0] == "ifnot"
    kind = words[1] if len(words) == 3 else "has"
    what = words[-1]
    known = ITEMS + MONSTERS + ["seen_mummy", RING, "has_inspected_suit_of_armor"]
    assert what in known, condition
    assert kind in ("has", "has_not", "has_fought", "has_not_fought", "fought", "not_fought"), kind
    return (what in state) != (is_negated or "not" in kind)


def is_allowed(condition, state):
    """Check a condition of the simplification, such as 'with lantern, hawks not fought'"""
    meanings = {
        "with skeleton key": "skeleton_key" in state,
        "without skeleton key": "skeleton_key" not in state,
        "with lantern": "lantern" in state,
        "without lantern": "lantern" not in state,
        "with ring of fire": "ring_of_fire" in state,
        "without ring of fire": "ring_of_fire" not in state,
        "with silver brooch": "silver_scorpion_brooch" in state,
        "with ring of the golden eye": RING in state,
        "mummy not seen": "seen_mummy" not in state,
        "hawks fought": "first_death_hawk" in state,
        "hawks not fought": "first_death_hawk" not in state,
        "zombies not fought": "first_zombie" not in state,
    }
    if not condition:
        return True
    return any(
        all(meanings[part] for part in re.split(r", (?!or )| and ", alternative))
        for alternative in condition.split(", or ")
    )


def enter(chapter, state):
    """What the player has after a chapter"""
    mechanics = read_mechanics(chapter).lower()
    state = set(state)
    state.update(re.findall(r"change add (\w+)", mechanics))
    state.difference_update(re.findall(r"change remove (\w+)", mechanics))
    if chapter != 431:  # A random monster: this is an ape man or not
        state.update(set(re.findall(r"monster (\w+)", mechanics)) & set(MONSTERS))
    return frozenset(state)


def get_steps(node, verdicts=None):
    """The situations that can follow, using all choices or only those of the simplification"""
    chapter, state = node
    choices = read_choices(chapter)
    state = enter(chapter, state)
    if chapter == 431:
        return [(138, state), (138, state | {"ape_man"})]
    if not choices:
        return [(c, state) for c in read_next_chapters(chapter)]
    steps = []
    for _, condition, goto in choices:
        if not is_true(condition, state):
            continue
        if verdicts is not None and chapter not in QUESTIONS:
            verdict = verdicts[(chapter, goto)]
            if verdict["verdict"] == "Ignore" or not is_allowed(verdict["condition"], state):
                continue
        steps.append((goto, state))
    return steps


def explore(starts, verdicts=None):
    steps = {}
    to_do = list(starts)
    while to_do:
        node = to_do.pop()
        if node not in steps:
            steps[node] = get_steps(node, verdicts)
            to_do += steps[node]
    return steps


def get_winning(steps):
    """The situations from which the last chapter can still be reached"""
    previous = {node: [] for node in steps}
    for node, nexts in steps.items():
        for step in nexts:
            previous[step].append(node)
    winning = set()
    to_do = [node for node in steps if node[0] == LAST_CHAPTER]
    while to_do:
        node = to_do.pop()
        if node not in winning:
            winning.add(node)
            to_do += previous[node]
    return winning


def get_routes(node, steps, events=()):
    """Get the routes to the last chapter, as the order of the events that matter"""
    chapter = node[0]
    if chapter in EVENTS:
        events += (EVENTS[chapter],)
    if chapter == LAST_CHAPTER:
        yield events
    for step in steps.get(node, []):
        yield from get_routes(step, steps, events)


def get_plan(route):
    """Get the option per strategy from a route"""
    shield = next(event for event in route if "shield" in event.lower())
    mummy = "Fight" if "Fight the mummy" in route else "Use fire"
    order = tuple(MUMMY.get(event, event) for event in route if event != shield)
    return shield, order, mummy


def check_strategies(simplified, starts):
    """Check that each option of a strategy can be combined with each option of the others"""
    plans = {}
    for _, items in starts:
        routes = list(get_routes((CHAPTER_AFTER_RANDOM_FIGHT, items), simplified))
        assert routes and len(routes) == len(set(routes)), f"a double route with {set(items)}"
        plans[items] = {get_plan(route) for route in routes}

    def get_plans_without(stolen):
        return set().union(*(p for items, p in plans.items() if not items & stolen))

    for combinations, n_options in [
        (get_plans_without(set()), [3, 8, 2]),
        (get_plans_without(ITEMS_FROM_KEY_STREET), [2, 3, 2]),
        (get_plans_without({"skeleton_key"}), [2, 8, 2]),
        (get_plans_without({"silver_scorpion_brooch"}), [3, 3, 2]),
        (get_plans_without({"lantern", "ring_of_fire"}), [3, 8, 1]),
        (get_plans_without({"lantern", "ring_of_fire"} | ITEMS_FROM_KEY_STREET), [2, 3, 1]),
    ]:
        options = [set(option) for option in zip(*combinations)]
        assert [len(option) for option in options] == n_options, options
        assert combinations == set(product(*options)), "the strategies are not independent"
    return get_plans_without(set()), get_plans_without(ITEMS_FROM_KEY_STREET)


def check(verdicts):
    starts = [
        (FIRST_CHAPTER, frozenset(item for item, has in zip(ITEMS, has_items) if has))
        for has_items in product([False, True], repeat=len(ITEMS))
    ]
    everything = explore(starts)
    simplified = explore(starts, verdicts)

    choices = {
        (chapter, goto)
        for chapter in {node[0] for node in everything} - QUESTIONS
        for _, _, goto in read_choices(chapter)
    }
    assert choices == set(verdicts), choices ^ set(verdicts)

    can_win = get_winning(everything)
    for (chapter, state), nexts in simplified.items():
        if chapter == LAST_CHAPTER:
            continue
        # Each choice that is kept can still win. A test of luck can always be lost
        assert nexts or chapter == 411, f"no choices left at {chapter} with {set(state)}"
        if read_choices(chapter):
            for step in nexts:
                assert step in can_win, f"{chapter} to {step[0]} cannot win with {set(state)}"
    winning = get_winning(simplified)
    assert all(start in winning for start in starts)

    # After a choice that is called losing, the game can never be won
    winning_choices = {
        (node[0], step[0]) for node, nexts in everything.items() for step in nexts if step in can_win
    }
    losing = {choice for choice, v in verdicts.items() if v["effect"] == "Leads to losing"}
    assert not losing & winning_choices, losing & winning_choices

    # The player never walks in circles in the simplified tower
    done, active = set(), set()

    def visit(node):
        assert node not in active, f"a loop at {node[0]}"
        if node in done:
            return
        active.add(node)
        for step in simplified[node]:
            visit(step)
        active.remove(node)
        done.add(node)

    for start in starts:
        visit(start)

    return everything, simplified, check_strategies(simplified, starts)


def get_title(chapter):
    if chapter in TITLES:
        return TITLES[chapter]
    text = (CHAPTERS_FOLDER.parent / "Classes/chapter.cpp").read_text(encoding="latin-1")
    match = re.search(rf'case\s+{chapter}\s*: return "(.*?)";', text)
    return match.group(1) if match else ""


def create_graph(simplified, verdicts):
    edges = sorted({(node[0], step[0]) for node, steps in simplified.items() for step in steps})
    chapters = sorted({c for edge in edges for c in edge})
    lines = ["digraph tower {", '  node [shape=box, style="rounded,filled", fillcolor=white, fontname="sans-serif"];',
             '  edge [fontname="sans-serif", fontsize=10];']
    lost = {c for c in chapters if "game_lost" in read_mechanics(c)}
    for c in chapters:
        color = {LAST_CHAPTER: "#009E73"}.get(c, "#D55E00" if c in lost else
                 "#F0E442" if "monster " in read_mechanics(c).lower() else "white")
        lines.append(f'  {c} [label="{c}\\n{get_title(c)}", fillcolor="{color}"];')
    for a, b in edges:
        condition = verdicts.get((a, b), {}).get("condition", "")
        label = condition.replace(", ", ",\\n").replace(" and ", "\\nand ")
        lines.append(f'  {a} -> {b}' + (f' [label="{label}"]' if label else "") + ";")
    lines.append("}")
    dot = "\n".join(lines) + "\n"
    Path("simplification/tower.dot").write_text(dot)
    subprocess.run(["dot", "-Tpng", "-Gdpi=100", "simplification/tower.dot", "-o", "docs/simplified_tower.png"], check=True)
    return chapters, edges


def create_table(verdicts, verdict, unreachable=False):
    lines = ["Chapter|To|Condition|Effect|Reason", "---|---|---|---|---"]
    if verdict == "Ignore":
        lines = ["Chapter|To|Effect|Reason", "---|---|---|---"]
    for (chapter, goto), row in sorted(verdicts.items()):
        is_unreachable = row["reason"].startswith("Can only be reached")
        if row["verdict"] != verdict or is_unreachable != unreachable:
            continue
        cells = [f"{chapter}: {get_title(chapter)}", f"{goto}: {get_title(goto)}"]
        if verdict == "Keep":
            cells.append(row["condition"].capitalize())
        lines.append("|".join(cells + [row["effect"], row["reason"]]))
    return "\n".join(lines)


def create_personas_table(personas, personas_of_any_street):
    """Create a table with all personas, in the order in which the page describes the options"""
    def to_row(plan):
        shield, order, mummy = plan
        mummy = {"Fight": "Fight the mummy"}.get(mummy, mummy)
        return SHIELD[shield], ", ".join(order).capitalize(), mummy

    rows = {to_row(plan): "Any" if plan in personas_of_any_street else "Key Street" for plan in personas}
    ordered = [row for row in product(SHIELD.values(), HAWK, ["Use fire", "Fight the mummy"])]
    assert set(ordered) == set(rows) and len(ordered) == len(rows) == 48
    lines = ["Persona|Shield strategy|Hawk strategy|Mummy strategy|First street", "---|---|---|---|---"]
    return "\n".join(lines + ["|".join([str(i), *row, rows[row]]) for i, row in enumerate(ordered, 1)])


def create_page(verdicts, personas, n_chapters_before, n_chapters_after):
    count = Counter(row["verdict"] for row in verdicts.values())
    template = Path("simplification/simplified_tower_template.txt").read_text()
    n_unreachable = len([r for r in verdicts.values() if r["reason"].startswith("Can only be reached")])
    values = {"n_choices": len(verdicts), "n_unreachable": n_unreachable,
              "n_to_check": count["Ignore"] - n_unreachable, "n_ignored": count["Ignore"], "n_kept": count["Keep"],
              "n_chapters_before": n_chapters_before, "n_chapters_after": n_chapters_after,
              "ignored_table": create_table(verdicts, "Ignore"),
              "unreachable_table": create_table(verdicts, "Ignore", unreachable=True),
              "kept_table": create_table(verdicts, "Keep"),
              "personas_table": create_personas_table(*personas)}
    for name, value in values.items():
        template = template.replace("{" + name + "}", str(value))
    Path("docs/simplified_tower.md").write_text(template)


def main():
    with open("simplification/tower_choices.csv", newline="") as file:
        verdicts = {(int(r["chapter"]), int(r["next_chapter"])): r for r in csv.DictReader(file)}
    everything, simplified, personas = check(verdicts)
    chapters, edges = create_graph(simplified, verdicts)
    n_all = len({node[0] for node in everything})
    create_page(verdicts, personas, n_all, len(chapters))
    print(f"All checks passed: from {n_all} to {len(chapters)} chapters, with {len(edges)} steps")


if __name__ == "__main__":
    main()
