# Introduction

> The one true way involves a minimum of risk and any player, 
> no matter how weak on initial dice rolls,
> should be able to get through fairly easily. 
>
> Ian Livingstone, in the 'Hints' section (page 16) of 'City of Thieves'
> `[Livingstone, 1983]`

## Adventure books

In the 1980s, adventure books, such as 'City of Thieves' `[Livingstone, 1983]`,
allowed the reader to partake in a fictional adventure without using a computer.
Adventure books consisted of hundreds of short chapters in
a random order. The reader starts at chapter 1 and is asked
to do one of multiple actions. Each action takes the player
to the next chapter. The player ultimately completes the game
or dies.

## City of Thieves

![Cover of the first edition of 'City of Thieves'](Ff5puffin.jpg)

> Figure I1: cover of the first edition of 'City of Thieves'

City of Thieves (see Figure I1) is an adventure book written by Ian Livingstone in 1983 `[Livingstone, 1983]`,
in which the player ventures to the castle of the antagonist,
after having visited a certain person in a medieval city,
the titular 'City of Thieves'. 

## Premise

In summary, in the game there are three characteristics
the fictional character can have,
which are determined from dice rolls.
According to the quote of the author at the start of the article,
a player should be able to succeed 'no matter how weak on initial dice rolls'.
This research challenges that statement,
as anecdotal evidence suggests otherwise.

## Game rules

### Three statistics description

A character has three statistics: health, skill and luck. 
Health is also called condition, as the book does: these are the same statistic.
More health allows a player to take more damage,
for example, taking hits in combat.
More skill allows a player to be better in combat,
as well as succeed in certain situations, 
for example, when forcing open a door with one's shoulder.
More luck helps a player in a situation that requires luck,
for example, when an arrow trap springs, luck may let the player 
avoid the (lethal!) arrow.

### Three statistics initialization

The game starts with a character generation session, 
similar to fantasy role-playing games of that time `[Fine, 1983]`.
To create a character, 4 dice are rolled.
In a pre-defined order, the dice values determine the
player's characteristics.
A player's skill equals the first dice roll value plus three (this 
deviates from the game, see 'Discussion'), the condition is 12 plus the sum of two dice rolls,
where luck is the last dice roll value plus six.
The player may re-roll as often as possible.
As stated earlier, according to the author, the adventure is constructed in such
a way that these dice rolls are of less importance. 
This research investigates the impact of these dice rolls (`H_1`).

### Three statistics dynamics

These three statistics can be modified within the game.
Health can be increased by certain items, such as food. 
Health decreases when taking damage, which is usually in combat,
but can also stem from other physical injuries, such as falling down a wall.
Skill can be increased by certain items, such as a better sword.
Skill can be decreased by other such items, such as cursed gloves that
decrease the dexterity of the wearer.
Luck can be increased by certain events or items, 
such as hearing a blessed song.
Luck decreases mostly by using it (see below) or by certain events, such as 
killing one of the key characters.

### Potions

After the character generation session, a player may pick
one of three potions, for one of the three statistics.
Where the health and skill potions refresh their respective values
to the initial values, a luck potion does so, as well as add one additional 
point. It is an open question which potion is best to pick.
In a game as complex as this one, the choice of a potion feels irrelevant.
To change 'feeling' into 'knowing', this research investigates the impact of picking each of these potions (`H_2`).

### Initial inventory

At the start of the game, the player starts with 3 items (including
the chosen potion), 30 gold coins and 10 provisions. 
These items may be lost or sold. 
The gold coins are used as a currency, to buy items or in other situations,
such as bribing a guard.
The provisions allow a player to increase his/her health.

## Types of chapters

Within the actual game, there are multiple kinds of chapters.
The most common type of chapter is to pick one of multiple
actions. Sometimes some actions can only be picked after having
acquired a certain item, for example throwing a lantern at a hostile mummy. 
The other types of chapters
are fighting chapters, logical chapters, luck chapters and skill chapters.

### Fighting chapter

In a fighting chapter, the player fights one, two or three opponents.
All opponents have known values for their health and skill, that
are similar to those of the player. The goal of the player is to 
succeed in combat, by bringing down the health of opponents to zero.
Likewise, when an opponent hits the player, its health goes down,
where a health of zero ends the game. 
A player can use luck to increase the damage dealt to the enemy,
or to decrease the damage dealt by that enemy. Using luck decreases its
value, decreasing the chance of a positive event in successive usages. 

### Logical chapter

A logical chapter is simply a conditional statement
regarding the possession of an item. For example, when the
player leaves the city, he/she needs to possess some key items,
else the game is over.

### Luck and skill chapters

Luck and skill chapters are similar: a player needs to roll the dice
to test his/her skill or luck, after which a different chapter follows
depending on the success of this. 
An example of a skill chapter is a game where the player plays a game 
of pricking a dagger between his/her fingers as quickly as possible.
An example of a luck chapter is when a snake tries to bite the player. 
The only additional difference is that using luck decreases that statistic.

## Progression

The adventure starts at the gates of the city, the first junction, 
a bridge at which a vital character lives, some more city streets,
after which the city is left. If the player has acquired some essential items,
the adventure goes through a forest, followed by the keep of the antagonist.
The story nearly always goes forwards: no street can be visited twice,
as the player cannot venture back.
In the castle of Zanbar Bone, however,
the 4th and 5th floor ([chapter 65](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/65.txt) and [chapter 197](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/197.txt))
can be visited multiple times, but doing so is either
neutral or detrimental.
Also in the sewers and on the pirate ship,
the player can return to the entrance or corridor.

### Cannot go back

Because the player cannot go back and the player needs to acquire some
essential items, some decisions cause the player to lose the game due to
this. For example, at the junction in [chapter 100](https://github.com/richelbilderbeek/city_of_thieves/blob/v1.11/Files/100.txt),
the player must go into Stable Street to acquire such a key item.
When going into Tower Street instead, the player cannot go back to get it,
although both streets lead to the same location
afterwards. Therefore, reaching the latter location by itself is uninformative:
only with the key item acquired the player has a chance of winning the game.
The state transition, however, is informative: going from that 
junction directly to the final destination (without getting the
key item) is a sure fail.

### The first junction

Upon passing the city gate, there is a junction, in which the player
has to choose one of three streets (see also Figure S1). 
None of these streets contain an
essential item and all converge back to the same 
location (the bridge that crosses the Catfish River). 
Yet, these three routes
vary in the items a player can find as well as the amount of danger.
It is unknown which of these three streets results in the
highest chance of success.
People (including the author) pick a street based on what feels best,
which is probably the street they could travel through without too
much trouble.
To turn this 'feeling' into 'knowing',
this research investigates which of these three roads gives the highest
probability of finishing the game (`H_3`).

## Conclusion

To the best of my knowledge, this is the first scientific research
that calculates the optimal strategy for a complete adventure book.
Earlier scientific research calculated the optimal use of luck
in a single fight of the same series `[Johnston, 2022]`.
Outside of the scientific literature,
a player has let a computer solve a complete adventure book
of another series `[Hbtvl, 2022]`, and players have estimated
the chance to win 'City of Thieves' by simulation `[Fighting Fantazine, 2024]`.
The author has not seen the results of those simulations (see 'Discussion').
A search on Google Scholar on 2026-12-28, for 'City of Thieves',
gave no relevant results.

This research
answers all the questions a player of 'City of Thieves'
may have, solving one more puzzle that has plagued humanity for decades.

