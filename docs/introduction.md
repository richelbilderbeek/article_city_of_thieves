# Introduction

> The one true way involves a minimum of risk and any player, 
> no matter how weak on initial dice rolls,
> should be able to get through fairly easily. 
>
> Ian Livingstone, in the 'Hints' section (page 16) of 'City of Thieves'
> `[Livingstone, 1983]`

## Terms

Table I1 shows the terms that are used in this paper.

Term             |Meaning                                                                    |Also called
-----------------|---------------------------------------------------------------------------|-----------
Adventure book   |A book in which the reader decides how the story continues                  |Gamebook, text adventure
Game             |The adventure of the book 'City of Thieves', also when played on a computer |.
Player           |The one that plays the game and makes the choices                           |Reader
Chapter          |A numbered piece of the story, after which another chapter follows          |.
Choice           |One of the options that the player can pick from                            |Action
Condition        |How much damage a character can still take                                  |Health
Skill            |How good a character is in fighting and in difficult actions                |.
Luck             |How likely a character is to be lucky                                       |.
Statistic        |Condition, skill or luck                                                   |Characteristic
Character        |The person that is played, defined by its initial statistics and potion     |.
Provision        |A meal that restores condition                                             |Food
Monster          |Anyone the player fights, including humans                                 |Opponent
Fight            |One or more rounds in which the player and a monster try to hit each other |Combat, battle
Junction         |A chapter in which the player picks a street                               |.
Route            |A sequence of chapters                                                     |Path
Essential item   |An item without which the game cannot be won                               |Key item
Zanbar Bone      |The antagonist, who must be defeated to win the game                       |.
Tower            |The place where Zanbar Bone lives, which is the last part of the game      |Castle, keep
Situation        |All that determines what can still happen in the game (see 'Methods')       |.
Strategy         |A set of choices that are decided at the start of the game (see 'Methods')  |.
Persona          |A collection of strategies (see 'Methods')                                  |.
Optimal strategy |The strategies of the persona with the highest chance to win                 |Best persona

> Table I1: the terms that are used in this paper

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
The provisions allow a player to increase his/her health:
each provision that is eaten restores 4 points.
Provisions can be eaten at the start of a chapter, but not during a fight.

### Limits

The three statistics cannot become higher than their initial values,
except when drinking the potion of luck.
Equipment is an exception too: for example, a better sword adds
to the skill of the player for as long as he/she has that sword.

## Types of chapters

Within the actual game, there are multiple kinds of chapters.
The most common type of chapter is to pick one of multiple
actions. Sometimes some actions can only be picked after having
acquired a certain item, for example throwing a lantern at a hostile mummy. 
The other types of chapters
are fighting chapters, logical chapters, luck chapters and skill chapters.

### Fighting chapter

In a fighting chapter, the player fights one, two or three monsters.
All monsters have known values for their condition and skill,
that are similar to those of the player.
The goal of the player is to bring down the condition of the monsters to zero.
Likewise, a condition of zero ends the game for the player.
When there are multiple monsters, these are usually fought one by one.

A fight consists of rounds. In each round:

 1. Both the player and the monster roll two dice and add their skill.
    This sum is called the attack strength
 2. The one with the highest attack strength hits the other.
    If these are equal, nothing happens
 3. A monster that is hit loses 2 condition. A player that is hit
    usually loses 2 condition too, where some monsters do more damage
 4. The player may test his/her luck (see below) to change this damage,
    as shown in Table I2

What happens        |No luck used|Lucky|Unlucky
--------------------|------------|-----|-------
The monster is hit  |2           |4    |1
The player is hit   |2           |1    |3
The player escapes  |2           |1    |3

> Table I2: the condition that is lost by the one that is hit,
> for a monster that does the usual amount of damage

For example, when the player and the monster have the same skill,
each has a chance of 44.4% to hit the other in a round.
When the skill of the player is 3 points higher,
the player has a chance of 76.1% to hit and of 15.9% to be hit.

In some fights, the player can escape after a certain number of rounds.
The monster then wounds the player, who can use luck here too.
Some fights have additional rules, such as two monsters
that attack at the same time, or a monster that must be defeated in time.

### Logical chapter

A logical chapter is simply a conditional statement
regarding the possession of an item. For example, when the
player leaves the city, he/she needs to possess some key items,
else the game is over.

### Luck and skill chapters

Luck and skill chapters are similar: a player needs to roll the dice
to test his/her skill or luck, after which a different chapter follows
depending on the success of this.
In both tests, the player rolls two dice.
The test succeeds if the sum of the dice is equal to or lower than
the luck or skill of the player.
For example, with a luck of 7, the chance to be lucky is 58.3%.

An example of a skill chapter is a game where the player plays a game
of pricking a dagger between his/her fingers as quickly as possible.
An example of a luck chapter is when a snake tries to bite the player.
The only difference is that each test of luck decreases luck by 1,
both when lucky and unlucky, where a test of skill does not change skill.
Hence, each use of luck decreases the chance to be lucky the next time.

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
The step between the chapters, however, is informative: going from that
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

