#!/usr/bin/env python3
"""Calculate the expected results of the example games in the methods.

This is a separate and simple calculation for the example games only,
to compare the results of the actual program with.
It does not calculate anything about the actual game.

Usage:

  ./scripts/calculate_example_games.py
"""

from functools import lru_cache
from itertools import product

MONSTER_SKILL = 8
MONSTER_CONDITION = 10
EQUIPMENT_SKILL = 3  # Of the initial sword and shield
POTIONS = ("health", "skill", "luck")

# The number of ways to throw a sum with two dice
WAYS = {}
for first, second in product(range(1, 7), repeat=2):
    WAYS[first + second] = WAYS.get(first + second, 0) + 1

CHARACTERS = list(product(range(14, 25), range(4, 10), range(7, 13)))


def chance_to_be_lucky(luck):
    return sum(ways for dice, ways in WAYS.items() if dice <= luck) / 36


def chance_of_character(condition):
    """Chance of the dice rolls: skill and luck values are equally likely"""
    return WAYS[condition - 12] / 36 / 6 / 6


def chance_to_hit(skill):
    """Chance to hit instead of being hit, ignoring rounds without damage"""
    hit = be_hit = 0
    for (player, a), (monster, b) in product(WAYS.items(), repeat=2):
        difference = skill + EQUIPMENT_SKILL + player - MONSTER_SKILL - monster
        hit += a * b * (difference > 0)
        be_hit += a * b * (difference < 0)
    return hit / (hit + be_hit)


def luck_test(condition, skill, luck, potion):
    return chance_to_be_lucky(luck + (potion == "luck"))


def two_fights(initial_condition, skill, initial_luck, potion, uses_luck=True):
    """Two fights, with a rest in between to eat and drink.

    The 10 provisions always suffice to restore the condition fully."""
    hit = chance_to_hit(skill)

    def start_fight(n_fights, luck, has_luck_potion):
        chance = fight(n_fights, initial_condition, MONSTER_CONDITION,
                       luck, has_luck_potion)
        if has_luck_potion:  # Drink it now
            chance = max(chance, fight(n_fights, initial_condition,
                                       MONSTER_CONDITION, initial_luck + 1, False))
        return chance

    @lru_cache(None)
    def fight(n_fights, condition, monster, luck, has_luck_potion):
        if condition <= 0:
            return 0.0
        if monster <= 0:
            if n_fights == 1:
                return 1.0
            return start_fight(n_fights - 1, luck, has_luck_potion)

        def after(new_condition, new_monster, new_luck):
            return fight(n_fights, new_condition, new_monster, new_luck, has_luck_potion)

        if not uses_luck:
            return (hit * after(condition, monster - 2, luck)
                    + (1 - hit) * after(condition - 2, monster, luck))
        lucky = chance_to_be_lucky(luck)
        less_luck = max(luck - 1, 0)
        after_hit = max(
            after(condition, monster - 2, luck),
            lucky * after(condition, monster - 4, less_luck)
            + (1 - lucky) * after(condition, monster - 1, less_luck))
        after_be_hit = max(
            after(condition - 2, monster, luck),
            lucky * after(condition - 1, monster, less_luck)
            + (1 - lucky) * after(condition - 3, monster, less_luck))
        return hit * after_hit + (1 - hit) * after_be_hit

    return start_fight(2, initial_luck, potion == "luck")


def two_fights_without_luck(*character):
    """The fallback of the stopping rule: never use luck in fights"""
    return two_fights(*character, uses_luck=False)


for name, game in (("Luck test", luck_test), ("Two fights", two_fights),
                   ("Two fights, without using luck", two_fights_without_luck)):
    print(name)
    for potion in POTIONS:
        chances = [game(*character, potion) for character in CHARACTERS]
        average = sum(chance_of_character(character[0]) * chance
                      for character, chance in zip(CHARACTERS, chances))
        print(f"  {potion}: lowest {min(chances):.4%}, highest {max(chances):.4%}, "
              f"average {average:.4%}")
