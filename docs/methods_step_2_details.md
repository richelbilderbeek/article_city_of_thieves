# Step 2 in detail

A route is removed by ignoring a choice, in two cases:

- **The choice is not viable**: after it, the player cannot get
  an essential item anymore, hence the game cannot be won
- **The choice is not useful**: it only has negative effects

To decide which choices these are, two published sources are used:

- [A solution of the game](https://richelbilderbeek.github.io/city_of_thieves/misc/solution/),
  which is a route of around 100 steps. It is also used to test the code of the game
- [The importance of each item](https://richelbilderbeek.github.io/city_of_thieves/misc/items/),
  which shows that there are six essential items

In less clear cases, these rules decide if a choice is ignored:

- A choice without any effect is ignored
- A choice that is always worse than another choice at the same place is ignored
- A choice with both positive and negative effects is kept,
  for example, a fight after which a useful item is found.
  It is also kept when it is only useful for some characters,
  or only with certain items
- When in doubt, a choice is kept
- The choices of when to eat provisions, when to drink the potion
  and when to use luck are not ignored: there is a [strategy](methods.md#step-3-establishing-personas) for each of these

Due to these rules, a player that makes the best choices
has the same chance to win with and without the choices that are ignored.
