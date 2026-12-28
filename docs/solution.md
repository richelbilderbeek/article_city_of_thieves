# Solution

Table S9 shows the chapters that are always visited on a winning path.
Tables S10 to S25 show the routes between these chapters.
Tables S26 to S33 show the choices per location.

## Backbone

These are squares one always visits on a winning 
path (i.e. not skipping essential items).

Chapter|Description
-------|-------------------
1      |At the front gate
74     |First junction
148    |Market
287    |Food stall
413    |Musician
398    |Strong man
52     |Weapon stall
200    |Clairvoyant
117    |End of market
31     |On bridge
329    |Nicodemus
91     |Beggar
124    |Before alley
180    |Carriage
171    |Before ship
78     |Third junction, North Harbour street
216    |Small boy
317    |Outside candle-maker
280    |Outside silversmith
100    |Fourth junction
.      |.
321    |At the bottom of the ladder
356    |Unavoidable fight: `first_rat 4 4 2`,`second_rat 5 4 2`,`third_rat 5 5 2`,
265    |May use potion of Mind Control
205    |Eerie silence
.      |.
246    |Old man, Stable street
363    |Manhole cover, Stable street
76     |End of split
115    |Prisoner
222    |Before garden
133    |Junction with Mill Street
182    |Before tattooist
307    |Elite guards
201    |Outside
431    |Random monster
217    |Moon dogs
259    |Before the Tower
77     |Second floor
310    |Third floor
65     |Fourth floor
163    |Get Ring of the Golden Eye
197    |Fifth floor
96     |Black room
257    |Use Ring of the Golden Eye
385    |Fight 7 7 2, 7 7 2, 7 7 2
203    |Test Luck: Zanbar Bone attacks
244    |Big Choice
337    |The Right Choice
400    |Game won

> Table S9: the chapters that are always visited on a winning path

## Backbone subgraph

### 1 (at the gate) -> 74 (first junction)

Route                                    |Effect
-----------------------------------------|-----------------------
1 -> 202 -> 151 -> 29 -> 143 -> 306 -> 74|Merchant pass, +2 gold

> Table S10: routes from chapter 1 ('at the gate') to chapter 74 ('first junction')

### 74 (first junction) -> 148 (market)

Route                                    |Effect
-----------------------------------------|-----------------------
74 -> Clock Street -> [COMPLEX] -> 148   |.
74 -> Key Street -> [COMPLEX] -> 148     |.
74 -> Market Street -> [COMPLEX] -> 148  |.

> Table S11: routes from chapter 74 ('first junction') to chapter 148 ('market')


### 148 (market) -> 287 (Stalls)

Route                                    |Effect
-----------------------------------------|--------------------------------
148 -> 287                               |Remove one random item or 1 gold

> Table S12: routes from chapter 148 ('market') to chapter 287 ('Stalls')


### 287 (Stalls) -> 413 (Musician)

Route                                    |Effect
-----------------------------------------|--------------------------------
287 -> 413                               |Nothing
287 -> 412 -> 413                        |-1 gold, +2 condition

> Table S13: routes from chapter 287 ('Stalls') to chapter 413 ('Musician')

### 413 (Musician) -> 398 (Strong man)

Route                                    |Effect
-----------------------------------------|--------------------------------
413 -> 398                               |Nothing
413 -> 3 -> 37 -> 398                    |-3 gold, +2 luck

> Table S14: routes from chapter 413 ('Musician') to chapter 398 ('Strong man')

### 398 (Strong man) -> 52 (Weapon stall)

Route                                    |Effect
-----------------------------------------|--------------------------------
398 -> 52                                |Nothing
398 -> 378 -> 52                         |50% chance +5 gold, 50% chance -5 gold

> Table S15: routes from chapter 398 ('Strong man') to chapter 52 ('Weapon stall')

### 52 (Weapon stall) -> 200 (Clairvoyant)

AFAICS, buying the lantern is the only good idea:
it saves a fight with the unavoidable mummy

Route                                    |Effect
-----------------------------------------|--------------------------------
52 -> 200                                |Nothing
52 -> buy lantern -> 200                 |-3 gold, lantern (avoid mummy fight!)
52 -> buy climbing rope -> 200           |-2 gold, climbing rope (useless)
52 -> buy knife -> 200                   |-4 gold, throwing knife (useless, for avoidable fight)
52 -> buy meat hook -> 200               |-2 gold, meat hook (to give to witches) (little use)
52 -> buy iron spike -> 200              |-1 gold, iron spike (to give to witches) (little use)

> Table S16: routes from chapter 52 ('Weapon stall') to chapter 200 ('Clairvoyant')

### 200 (Clairvoyant) -> 117 (End of market)

Route                                    |Effect
-----------------------------------------|--------------------------------
200 -> 117                               |Nothing

> Table S17: routes from chapter 200 ('Clairvoyant') to chapter 117 ('End of market')

### 117 (End of market) -> 31 (On the bridge)

Route                                    |Effect
-----------------------------------------|--------------------------------
117 -> 31                                |Nothing

> Table S18: routes from chapter 117 ('End of market') to chapter 31 ('On the bridge')

### 31 (On the bridge) -> 329 (Nicodemus)

Route                                    |Effect
-----------------------------------------|--------------------------------
31 -> 329                                |Nothing

> Table S19: routes from chapter 31 ('On the bridge') to chapter 329 ('Nicodemus')

### 329 (Nicodemus) -> 91 (Beggar)

Route                                    |Effect
-----------------------------------------|--------------------------------
329 -> 91                                |Nothing
329 -> 238 -> [COMPLEX] -> 91            |Candle Street: complex!

> Table S20: routes from chapter 329 ('Nicodemus') to chapter 91 ('Beggar')

### 91 (Beggar) -> 124 (Before alley)

Route                                    |Effect
-----------------------------------------|--------------------------------
91 -> 124                                |Nothing
91 -> 332 -> 124                         |-1 gold, +1 luck

> Table S21: routes from chapter 91 ('Beggar') to chapter 124 ('Before alley')

### 124 (Before alley) -> 180 (Carriage)

It only makes sense to fight the dog when you have a gold flower, bought at Clock Street

Route                                    |Effect
-----------------------------------------|--------------------------------
124 -> 180                               |Nothing
124 -> 326 -> 184 -> 55 -> 180           |`fight_both` on `first_wild_dog` 4 4 2 and `second_wild_dog` 4 3 2, -gold_flower, +10 gold

> Table S22: routes from chapter 124 ('Before alley') to chapter 180 ('Carriage')

### 180 (Carriage) -> 171 (Before ship)

Route                                    |Effect
-----------------------------------------|--------------------------------
180 -> 34 -> 171                         |Nothing

> Table S23: routes from chapter 180 ('Carriage') to chapter 171 ('Before ship')

### 171 (Before ship) -> 78 (Third junction, North Harbour street)

You must board the ship for a vital item

Route                                          |Effect
-----------------------------------------------|---------------------------------------
171 -> 399 -> 87 -> 50 -> 271 -> 162 -> 7 -> 78|Test your luck: get pearls, +2 luck

> Table S24: routes from chapter 171 ('Before ship') to chapter 78 ('Third junction, North Harbour street')


### 78 (Third junction, North Harbour street) -> 216 (Small boy at Clog Street)

Route                                    |Effect
-----------------------------------------|--------------------------------
78 -> 216                                |Nothing

> Table S25: routes from chapter 78 ('Third junction, North Harbour street') to chapter 216 ('Small boy at Clog Street')

```cpp
solution[216] = 317; //Walk past ?goblin thief
solution[317] = 280; //Walk past candle shop
solution[280] = 213; //Enter Ben Borryman's shop
solution[213] = 248; //Talk to Ben Borryman
solution[248] =  85; //Pay in gold
solution[100] = 246; //Enter Stable street
```

## Passing the gate

Chapter|Option                                                                                             |Effect
-------|---------------------------------------------------------------------------------------------------|----------------
1      |Tell him you wish to be taken to Nicodemus?                                                        |.
202    |Allow yourself to be taken away                                                                    |.
151    |Ignore the old man                                                                                 |.
29     |Feign illness and throw the iron pail against the bars of the cell to attract the guards' attention|.
143    |Continue with your feigned illness and tell them that you think you've got the plague              |2 gold, merchant's pass

> Table S26: choices at 'Passing the gate'

## The first square

### Clock Street

Chapter|Action/description       |Result
-------|-------------------------|-------------------------------------------------------------------------
74     |Go east down Clock Street|.
17     |Talk to him              |Fight Madman 5 5/5, smash ball: attack strength +1, luck +1 
17     |Continue walking east    |.
161    |house with 4m high door  |Fight Ogre 8 9/9, two gems, 15 gold, do not wear glove
282    |small boy                |3 gp for 1 condition
247    |dwarf attack: test luck  |don't follow
396    |flower shop              |buy gold flower for 2 provisions
24     |jeweller's shop          |sell 2 gems for 9 gold pieces, buy ring of fire for 8 gold pieces, buy ring of ice for 7 gold pieces

> Table S27: choices at 'Clock Street'

### Key Street

### Market Street

## End of first split

Chapter|Action/description       |Result
-------|-------------------------|-------------------------------------------------------------------------
196    |End of split             |.
287    |Stall                    |1 gold piece for two condition points
413    |Musician                 |3 gold for 2 luck
398    |Cannonball man           |Chance 50% to get 5 gold pieces
52     |Stall                    |Buy iron spike for 1 gold piece
200    |Madame Star              |Ignore
117    |Derelict house           |Ignore
31     |Wooden bridge            |Climb down

> Table S28: choices at 'End of first split'

## Second junction

Go Candle Street

### Candle street

Chapter|Action/description       |Result
-------|-------------------------|-------------------------------------------------------------------------
238    |doorway with six skulls  |Ignore
139    |door to house            |Ignore: Give item for 4 condition points
375    |dead end                 |Climb over the wall
40     |boys' ball               |Ask to join in their game
359    |skill test was successful|8 gold pieces, 'Potion of Mind Control', a silver flute, a piece of chalk, an eye-patch. 2 condition points

> Table S29: choices at 'Candle street'

### Harbour street, before ship

The ship is essential, fighting the dogs is not

Chapter|Action/description       |Result
-------|-------------------------|-------------------------------------------------------------------------
91     |Beggar                   |1 gold coin for 1 luck
326    |Walk down the alleyway   |First dog 4 4/4, second dog 4 3/3, can use golden flower 
180    |Harbour Street, hide     |.
171    |Board the ship           |use rope ladder
87     |Ship deck                |Creep along the deck to the stairs, Open the door on the left
271    |Cut the pouch loose      |Use luck, 6 black pearls, add 2 luck

> Table S30: choices at 'Harbour street, before ship', part 1

### Harbour street, before ship

Chapter|Action/description       |Result
-------|-------------------------|-------------------------------------------------------------------------
216    |Small boy                |Goblin thief 5 4/4, 2 gold pieces, garlic, knucklebones
317    |Candlemaker              |1 gold piece for a colored candle
280    |Before Silversmith       |10 gold pieces or 2 magic items for a silver arrow

> Table S31: choices at 'Harbour street, before ship', part 2

## Another junction

Chapter|Action/description       |Result
-------|-------------------------|-------------------------------------------------------------------------
100    |Stable Street            |For vital item

> Table S32: choices at 'Another junction'

### Tower Street

Don't go in here! You will miss the hag's hair

Chapter|Action/description       |Result
-------|-------------------------|-------------------------------------------------------------------------
127    |Man is attacked          |Help, first robber 7 8/8, second robber 8 6/6, 5 condition points
348    |Small cloaked people     |Ignore
76     |Barn doors               |Go in, buy chainmail for ?gold coins
115    |Hand him over            |5 gold pieces
222    |Go into the gardens      |-1 gold piece
370    |Risk picking flower      |if no Ring Of Fire: leaf beasts 6 6/6
133    |Barrel boy               |1 gold piece for plums giving 1 condition point, 1 gold piece for bag of apples giving ???
307    |Risk walking past the trolls      |
219    |Answer 'No'                       |
393    |Let them throw you out of the city|

> Table S33: choices at 'Tower Street'
