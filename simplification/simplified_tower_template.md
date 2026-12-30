# Simplified tower

This is the last part of the game, starting at chapter 201,
simplified as described in [the methods](methods.md#simplifying-the-problem).
No chance to win is calculated here.

> Warning: this page gives away how to win the game

## Question

The question was asked in a chat, after the author and the AI agent had agreed upon
[the rules in the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/597f12f/docs/methods.md#simplifying-the-problem):

- AI agent: 'Want me to simplify the tower now, in this chat, and publish the question,
  the answer and the graph in the paper's repository?'
- Author: 'Yes.'

The AI agent is Claude Opus 5.6 (`claude-opus-5-6`) by Anthropic, on December 30th, 2026.
It used these sources:

- The chapters of version 1.11 of the computer game `[Bilderbeek, 2026]`
- The [solution](https://richelbilderbeek.github.io/city_of_thieves/misc/solution/)
  and [items](https://richelbilderbeek.github.io/city_of_thieves/misc/items/)
  that are published on the website of the game

## Answer

The tower has {n_choices} choices. Of these, {n_ignored} can be ignored and {n_kept} are kept,
some of these only under a condition.
Questions about what the player has are not choices, hence these are not counted.
This reduces the number of chapters from {n_chapters_before} to {n_chapters_after}.
Figure T1 shows the viable and useful routes that remain.
Table T1 shows the reason for each choice that is ignored
and Table T2 shows this for each choice that is kept.

![Graph of the simplified tower](simplified_tower.png)

> Figure T1: the simplified tower.
> Each box is a chapter, each arrow is a step to a next chapter.
> The text at an arrow is the condition for which that choice is kept.
> Colors: yellow is a fight, green is winning the game, orange is losing the game.
> The player can also lose the game in each fight.

These are the choices that remain in the tower:

- **The shield**: without a skeleton key, the player can lose 2 condition
  to get the shield with the unicorn crest
- **The death hawks**: the player can fight two death hawks to gain 6 condition,
  either before or after getting the ring of the golden eye from the mummy
- **The zombies**: only with the silver scorpion brooch, which restores 1 condition after
  each battle, it can be useful to fight the zombies
- **The mummy**: only with both a lantern and that same brooch,
  it can be useful to fight the mummy instead of throwing the lantern

A choice is ignored for all players, or kept when a condition is met.
The condition only depends on what the player has and has done, not on the dice.

### Choices that are ignored

{ignored_table}

> Table T1: the choices in the tower that are ignored

### Choices that are kept

{kept_table}

> Table T2: the choices in the tower that are kept.
> The condition is what is needed to keep that choice

## Checks

[A script](https://github.com/richelbilderbeek/article_city_of_thieves/blob/main/simplification/simplify_tower.py)
compares the answer to the chapters of the computer game,
for all 256 combinations of eight items that matter in the tower.
It only follows routes, without any dice. It has found that:

- Each choice in the tower has an answer
- After each choice that is kept, the game can still be won
- After each choice that is ignored because it leads to losing, the game cannot be won
- There is always at least one choice left
- The player cannot walk in circles anymore

The script cannot check if a choice is truly useless.
This is checked by the author, using Table T1.

Status of the check by the author: not done yet
