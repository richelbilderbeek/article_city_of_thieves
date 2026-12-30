# Simplified tower

This is the last part of the game, starting at chapter 201,
simplified as described in [the methods](methods.md#simplifying-the-problem).
No chance to win is calculated here.

> Warning: this page gives away how to win the game

## Question

The question was asked in a chat, after the author and the AI agent had agreed upon
[the rules in the methods](https://github.com/richelbilderbeek/article_city_of_thieves/blob/597f12fafe760a4f725d64b6626ba0aec443fe23/docs/methods.md#simplifying-the-problem):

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

The tower has 70 choices. Of these, 42 can be ignored and 28 are kept,
some of these only under a condition.
Questions about what the player has are not choices, hence these are not counted.
This reduces the number of chapters from 66 to 41.
Figure T1 shows the viable and useful routes that remain.
Table T2 shows the reason for 22 of the choices that are ignored.
The other 20 are shown in Table T3:
these can only be reached after a choice that is already ignored.
Table T4 shows the reason for each choice that is kept.

![Graph of the simplified tower](simplified_tower.png)

> Figure T1: the simplified tower.
> Each box is a chapter, each arrow is a step to a next chapter.
> The text at an arrow is the condition for which that choice is kept.
> Colors: yellow is a fight, green is winning the game, orange is losing the game.
> The player can also lose the game in each fight.

### Strategies

Most of the choices that are kept are the only sensible one at that place.
The other ones are strategies: ways to go through the tower,
where it depends on the player and the dice which one is best.
Table T1 shows these strategies:

Strategy                    |Condition                              |Why pursue it?
----------------------------|---------------------------------------|----------------------------
Get the unicorn shield      |Without skeleton key                   |For 2 condition, the player gets the best shield of the game, which adds 3 skill (instead of the 1 skill of the initial shield) and 1 attack strength
Skip the unicorn shield     |Without skeleton key                   |The player keeps those 2 condition
Fight the hawks first       |.                                      |After defeating the two death hawks, the player regains 6 condition, which can be used in the fight with the mummy
Fight the hawks later       |.                                      |As above, but regaining 6 condition is more useful after having lost condition in the fight with the mummy
Skip the hawks              |.                                      |The player avoids a fight that can cost more than the 6 condition that is regained
Fight the zombies           |With silver scorpion brooch            |That brooch restores 1 condition after each battle
Fight the mummy             |With silver scorpion brooch and lantern, without ring of fire|As above. Without that brooch, throwing the lantern is always better

> Table T1: the strategies in the tower.
> The condition is what is needed to have that choice, or for it to be useful

With a skeleton key, the player gets the unicorn shield for free.

A choice is ignored for all players, or kept when a condition is met.
The condition only depends on what the player has and has done, not on the dice.

### Choices that are ignored

Chapter|To|Effect|Reason
---|---|---|---
21: In bedroom|288: Killed in your sleep|Leads to losing|Everybody that sleeps in the tower dies (288)
35: Deal with spirit stalker|305: Stalker is unaffected|Always worse|The mirror costs 2 extra condition, after which the arrow is still needed
35: Deal with spirit stalker|382: Ring of ice was useless|No effect|The ring of ice does not help, after which the arrow is still needed
77: Second floor|292: May use garlic|Only negative effects|The vampire kills the player (210), or does nothing when the player has garlic (254)
106: Mummy is dead|231: Outside landing fourth floor|Leads to losing|The player cannot return for the ring of the golden eye
122: Two men with sticks|277: Run away|No effect|The player leaves without having fought the zombies
189: Defeated stalker|21: In bedroom|Always worse|The same route, without the shield with the unicorn crest
189: Defeated stalker|125: The shield is cursed|Always worse|The shield with the tower crest is cursed
197: Fifth floor|65: Fourth floor|No effect|The player walks back without having done anything
197: Fifth floor|301: Find battle axe in armour|Only negative effects|Pushing the suit of armour does nothing (185). Taking its axe costs a test of luck and possibly 2 condition (214)
228: Beautiful hallway|21: In bedroom|Always worse|The same route, without the shield with the unicorn crest
228: Beautiful hallway|125: The shield is cursed|Always worse|The shield with the tower crest is cursed
244: Choose compound|9: Game over|Leads to losing|The wrong compound
244: Choose compound|129: Wrong choice|Leads to losing|The wrong compound
259: Outside tower|365: Meet servant|Always worse|Leads to the same choices as pulling the cord, but costs 1 skill
281: Before dark room|391: Enter the dark room|Only negative effects|Costs a test of luck, without which the player dies (142). There is nothing in this room
301: Find battle axe in armour|185: Armour is harmless|No effect|The suit of armour breaks and nothing is found
301: Find battle axe in armour|214: Take the battle axe|Only negative effects|Costs a test of luck and possibly 2 condition
310: Third floor|263: May use Golden Owl|Only negative effects|There is nothing in this dark room, except for a trap
314: Free little man|234: Advice and find Zanbar Bone|Always worse|The player gets this answer too when asking to be healed
319: See sarcophagus|231: Outside landing fourth floor|No effect|The player walks back without having done anything
339: First floor|288: Killed in your sleep|Leads to losing|Everybody that sleeps in the tower dies (288)

> Table T2: the choices in the tower that are ignored

Chapter|To|Effect|Reason
---|---|---|---
158: Escape the armour|65: Fourth floor|No effect|Can only be reached by a choice that is ignored (301)
158: Escape the armour|122: Two men with sticks|No effect|Can only be reached by a choice that is ignored (301)
158: Escape the armour|207: Fight two death hawks|No effect|Can only be reached by a choice that is ignored (301)
185: Armour is harmless|65: Fourth floor|No effect|Can only be reached by a choice that is ignored (301)
185: Armour is harmless|122: Two men with sticks|No effect|Can only be reached by a choice that is ignored (301)
185: Armour is harmless|207: Fight two death hawks|No effect|Can only be reached by a choice that is ignored (301)
277: Run away|65: Fourth floor|No effect|Can only be reached by a choice that is ignored (122)
277: Run away|207: Fight two death hawks|No effect|Can only be reached by a choice that is ignored (122)
281: Before dark room|65: Fourth floor|No effect|Can only be reached by a choice that is ignored (310)
305: Stalker is unaffected|189: Defeated stalker|Always worse|Can only be reached by a choice that is ignored (35)
305: Stalker is unaffected|435: Ring of ice was useless too|No effect|Can only be reached by a choice that is ignored (35)
365: Meet servant|35: Deal with spirit stalker|Always worse|Can only be reached by a choice that is ignored (259)
365: Meet servant|339: First floor|Always worse|Can only be reached by a choice that is ignored (259)
379: Hurt and armour approaching|65: Fourth floor|No effect|Can only be reached by a choice that is ignored (301)
379: Hurt and armour approaching|122: Two men with sticks|No effect|Can only be reached by a choice that is ignored (301)
379: Hurt and armour approaching|207: Fight two death hawks|No effect|Can only be reached by a choice that is ignored (301)
382: Ring of ice was useless|189: Defeated stalker|No effect|Can only be reached by a choice that is ignored (35)
382: Ring of ice was useless|436: Stalker is still unaffected|Always worse|Can only be reached by a choice that is ignored (35)
435: Ring of ice was useless too|189: Defeated stalker|No effect|Can only be reached by a choice that is ignored (35)
436: Stalker is still unaffected|189: Defeated stalker|Always worse|Can only be reached by a choice that is ignored (35)

> Table T3: the choices that can only be reached after a choice of Table T2,
> hence these are ignored too

### Choices that are kept

Chapter|To|Condition|Effect|Reason
---|---|---|---|---
4: Servant|35: Deal with spirit stalker||Both positive and negative effects|Costs 2 condition, after which the player can take the shield with the unicorn crest
4: Servant|339: First floor||Both positive and negative effects|Costs nothing, but the player does not get to the shields
21: In bedroom|77: Second floor||Needed to win|The only other choice is to sleep
35: Deal with spirit stalker|189: Defeated stalker||Needed to win|The silver arrow defeats the spirit stalker and is retrieved
65: Fourth floor|96: Room behind black door|With ring of the golden eye|Needed to win|Without that ring, the player can only walk back or lose (70)
65: Fourth floor|197: Fifth floor|Hawks not fought|Both positive and negative effects|Costs a fight with two death hawks, after which 6 condition can be gained
65: Fourth floor|319: See sarcophagus|Mummy not seen|Needed to win|The ring of the golden eye is in this room
77: Second floor|310: Third floor||Needed to win|The only other choice is the vampire
96: Room behind black door|197: Fifth floor|With silver brooch, hawks fought, zombies not fought|Both positive and negative effects|Only to fight the zombies. Before fighting the hawks, the player can take the stairs at an earlier chapter
96: Room behind black door|257: May use Ring of the Golden Eye|With ring of the golden eye|Needed to win|Without that ring, the player loses (70)
96: Room behind black door|319: See sarcophagus|Mummy not seen|Needed to win|The ring of the golden eye is in this room
106: Mummy is dead|163: Got Ring of the Golden Eye||Needed to win|The ring of the golden eye is in the sarcophagus
122: Two men with sticks|361: Fight two zombies||Both positive and negative effects|The zombies have nothing useful, but each battle won restores 1 condition
189: Defeated stalker|374: Get shield with unicorn crest||Always better|The shield with the unicorn crest is the best shield in the game
197: Fifth floor|122: Two men with sticks|With silver brooch, zombies not fought|Both positive and negative effects|The zombies have nothing useful, but each battle won restores 1 condition
197: Fifth floor|207: Fight two death hawks|Hawks not fought|Both positive and negative effects|Costs a fight with two death hawks, after which 6 condition can be gained
228: Beautiful hallway|374: Get shield with unicorn crest||Always better|The shield with the unicorn crest is the best shield in the game
231: Outside landing fourth floor|96: Room behind black door||Needed to win|The chest with the golden skull is in this room
231: Outside landing fourth floor|197: Fifth floor|Hawks not fought, or with silver brooch and zombies not fought|Both positive and negative effects|To fight the hawks, after which 6 condition can be gained, or to fight the zombies
244: Choose compound|337: The right choice||Needed to win|The right compound
259: Outside tower|4: Servant|Without skeleton key|Needed to win|With the skeleton key, this is always worse than using that key
259: Outside tower|228: Beautiful hallway|With skeleton key|Always better|Leads to the shields without losing condition
310: Third floor|65: Fourth floor||Needed to win|The only other choice is the dark room
314: Free little man|94: Receive healing||Always better|Gives 6 condition and the same answer
319: See sarcophagus|352: Encounter mummy and may use lantern||Needed to win|The ring of the golden eye is in the sarcophagus
339: First floor|77: Second floor||Needed to win|The only other choice is to sleep
352: Encounter mummy and may use lantern|106: Mummy is dead|With lantern, without ring of fire|Needed to win|Kills the mummy without a fight. With the ring of fire, the result is the same
352: Encounter mummy and may use lantern|193: May use ring of fire|Without lantern, or with ring of fire, or with silver brooch|Needed to win|The ring of fire kills the mummy without a fight. Else, there is a fight, after which the silver brooch restores 1 condition

> Table T4: the choices in the tower that are kept.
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
This is checked by the author, using Table T2.

Status of the check by the author: not done yet
