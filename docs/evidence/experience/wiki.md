# Experience in Guild Wars - what the wiki says

Research record, read from the official wiki (https://wiki.guildwars.com) on 2026-12-04 through
its raw page source (`index.php?title=<page>&action=raw`). Every fact names the page it came
from. Tables are copied row for row; numbers are as the wiki gives them. Statements taken from a
wiki *talk* page (player discussion, not the article) are marked "(talk page)" - they are evidence
of what players observed, not the article's statement.

Pages read: Experience, Talk:Experience, Level, Talk:Level, Attribute point, Skill point, Hero
skill point, Star of Transference, Legionnaire Summoning Crystal, Hard mode, Death Penalty, Morale
Boost (Morale redirects there), Death, Boss, Bounty, Bounty-like blessing, Scroll, every
experience scroll and its Insight effect page, Reforged Mode, Reforged Mode (effect), Effect
stacking, Signet of Capture, Talk:Signet of Capture, Elite skill, Cooperative Mission, Quest,
Quest reward, Storybook and every storybook with an experience table, Vanquisher, Zaishen Challenge
Quest and its /Bounty, /Mission, /Vanquish tables, Zaishen Bounty, Zaishen Mission, Zaishen
Vanquish, Zaishen Combat, Lieutenant Langmar, Kilroy Stonekin's Punch-Out Extravaganza!, Ascalon
(pre-Searing), Defender of Ascalon, Guide to Legendary Defender of Ascalon, Death leveling,
Survivor, Special command, User interface (Experience bar redirects there), Game updates/20061025,
Game mechanics, Weekend events, Weekly bonuses, Wayfarer's Reverie, Hero, Talk:Hero, Guide to Hero
Basics and Optimization, Henchman, Talk:Henchman, Tablet of Wisdom, Animal companion, Minion,
Spirit, Ally, PvP-only character, Codex Arena, Power leveling, Foe, Party, Talk:Scroll,
Talk:Death Penalty.

---

## 1. Level table

### 1.1 The formula and the cap

- "The basic formula for gaining a level is: `1400 + 600 * Current level`. After reaching 182,600
  experience points, the threshold is capped at 15,000." -
  https://wiki.guildwars.com/wiki/Experience
- Footnote form of the same rule: "For each new level, you would need an additional
  (2,000 + 600[X - 1]) experience points, where X is your current level." -
  https://wiki.guildwars.com/wiki/Level
- "At any given level, a character will have between (2,000[X - 1] + 300[X - 1][X - 2]) and
  (2,000X + 300X[X - 1] - 1) experience points." - https://wiki.guildwars.com/wiki/Level
- Level cap: characters gain levels "up to a maximum level of 20" -
  https://wiki.guildwars.com/wiki/Experience ; "An experience level cap of 20 is imposed on any
  entity. NPCs, however, may have a set level as they spawn that is higher than this." -
  https://wiki.guildwars.com/wiki/Level
- "Once gained, experience cannot be lost." - https://wiki.guildwars.com/wiki/Experience
- All roleplaying characters begin at level 1. - https://wiki.guildwars.com/wiki/Level
- Integer ceiling: "Before the April 8, 2024 update, if a character gained more than
  4,294,967,294 experience, the game client would crash and the character would be unplayable.
  Now, instead, they no longer gain XP." - https://wiki.guildwars.com/wiki/Experience . The talk
  page quotes the old client assertion: `Assertion: experience <= levelTerm`,
  `p:\code\gw\ui\game\gmlevelprogress.cpp(132)`, Build 37308 (talk page) -
  https://wiki.guildwars.com/wiki/Talk:Experience

### 1.2 The table (Experience page, copied whole)

Source: https://wiki.guildwars.com/wiki/Experience , section "Level thresholds".

| Level | Total XP | XP required for next level |
|---|---|---|
| 1 | 0 | 2,000 |
| 2 | 2,000 | 2,600 |
| 3 | 4,600 | 3,200 |
| 4 | 7,800 | 3,800 |
| 5 | 11,600 | 4,400 |
| 6 | 16,000 | 5,000 |
| 7 | 21,000 | 5,600 |
| 8 | 26,600 | 6,200 |
| 9 | 32,800 | 6,800 |
| 10 | 39,600 | 7,400 |
| 11 | 47,000 | 8,000 |
| 12 | 55,000 | 8,600 |
| 13 | 63,600 | 9,200 |
| 14 | 72,800 | 9,800 |
| 15 | 82,600 | 10,400 |
| 16 | 93,000 | 11,000 |
| 17 | 104,000 | 11,600 |
| 18 | 115,600 | 12,200 |
| 19 | 127,800 | 12,800 |
| 20 | 140,600 | 13,400 |
| 21 (section mark) | 154,000 | 14,000 |
| 22 (section mark) | 168,000 | 14,600 |
| 23+ (section mark) | 182,600 + (level - 23) * 15,000 | 15,000 |

The page's footnote to the section-marked rows: "Although characters cannot gain more than 19
levels, they continue to gain skill points. It takes only 13,400 xp to gain the first skill point
after maxing levels, incrementing by 600 xp until reaching the maximum 15,000 for each subsequent
skill point." - https://wiki.guildwars.com/wiki/Experience

### 1.3 Formulas players wrote on the talk page (talk page)

- "Let L be level. Minimum experience = `300L^2 + 1100L - 1400`; Maximum experience =
  `300L^2 + 1700L - 1`" - https://wiki.guildwars.com/wiki/Talk:Level
- "Level = 23 + [ (xp - 182600) / 15000]" (for xp past 182,600) -
  https://wiki.guildwars.com/wiki/Talk:Level

---

## 2. What a level gives

### 2.1 The Level page's table (copied whole)

Source: https://wiki.guildwars.com/wiki/Level , section "Effects of level". It covers levels 0-42
because NPC levels run that far ("NPCs can spawn at a higher or lower level, ranging from 0 to 42.
Much like player characters, NPCs can gain experience and level up, but not higher than 20.").

| Level | Base health | NPC Hard mode bonus health | NPC base armor | Damage multiplier (1) | Total XP (2) | Additional XP needed (3) | Character cumulative Attribute Points |
|---|---|---|---|---|---|---|---|
| 0 | - | - | 0 | 0.354 | - | - | 0 |
| 1 | 100 (4) | - | 3 | 0.372 | 0 | 2,000 | 0 |
| 2 | 120 | - | 6 | 0.392 | 2,000 | 2,600 | 5 |
| 3 | 140 | - | 9 | 0.413 | 4,600 | 3,200 | 10 |
| 4 | 160 | - | 12 | 0.435 | 7,800 | 3,800 | 15 |
| 5 | 180 | - | 15 | 0.459 | 11,600 | 4,400 | 20 |
| 6 | 200 | - | 18 | 0.483 | 16,000 | 5,000 | 25 |
| 7 | 220 | - | 21 | 0.509 | 21,000 | 5,600 | 30 |
| 8 | 240 | - | 24 | 0.536 | 26,600 | 6,200 | 35 |
| 9 | 260 | - | 27 | 0.564 | 32,800 | 6,800 | 40 |
| 10 | 280 | - | 30 | 0.595 | 39,600 | 7,400 | 45 |
| 11 | 300 | - | 33 | 0.626 | 47,000 | 8,000 | 55 |
| 12 | 320 | - | 36 | 0.660 | 55,000 | 8,600 | 65 |
| 13 | 340 | - | 39 | 0.695 | 63,600 | 9,200 | 75 |
| 14 | 360 | - | 42 | 0.732 | 72,800 | 9,800 | 85 |
| 15 | 380 | - | 45 | 0.771 | 82,600 | 10,400 | 95 |
| 16 | 400 | - | 48 | 0.812 | 93,000 | 11,000 | 110 |
| 17 | 420 | - | 51 | 0.856 | 104,000 | 11,600 | 125 |
| 18 | 440 | - | 54 | 0.901 | 115,600 | 12,200 | 140 |
| 19 | 460 | - | 57 | 0.949 | 127,800 | 12,800 | 155 |
| 20 (5) | 480 | - | 60 | 1.000 | 140,600 | 13,400 | 170 (6) |
| 21 | 500 | +20 | 63 | 1.053 | - | 14,000 | - |
| 22 | 520 | +40 | 66 | 1.110 | - | 14,600 | - |
| 23 | 540 | +60 | 69 | 1.169 | - | 15,000 (7) | - |
| 24 | 560 | +80 | 72 | 1.230 | - | - | - |
| 25 | 580 | +100 | 75 | 1.300 | - | - | - |
| 26 | 600 | +120 | 78 | 1.366 | - | - | - |
| 27 | 620 | +140 | 81 | 1.439 | - | - | - |
| 28 | 640 | +160 | 84 | 1.516 | - | - | - |
| 29 | 660 | +180 | 87 | 1.597 | - | - | - |
| 30 | 680 | +200 | 90 | 1.682 | - | - | - |
| 31 | 700 | +220 | 93 | 1.772 | - | - | - |
| 32 | 720 | +240 | 96 | 1.866 | - | - | - |
| 33 (8) | 740 | +260 | 99 | 1.966 | - | - | - |
| 34 | 760 | +280 | 102 | 2.071 | - | - | - |
| 36 | 800 | +320 | 108 | 2.297 | - | - | - |
| 38 | 840 | +360 | 114 | 2.549 | - | - | - |
| 40 | 880 | +400 | 120 | 2.828 | - | - | - |
| 42 | 920 | +440 | 126 | 3.138 | - | - | - |

Footnotes, copied (https://wiki.guildwars.com/wiki/Level):
1. "Two exceptions to this are martial weapons, which also incorporate a weapon-specific
   multiplier, and armor-ignoring effects, which always use a multiplier of 1. This multiplier
   applies for a level 20 target."
2. "For each new level, you would need an additional (2,000 + 600[X - 1]) experience points, where
   X is your current level."
3. "At any given level, a character will have between (2,000[X - 1] + 300[X - 1][X - 2]) and
   (2,000X + 300X[X - 1] - 1) experience points."
4. "In Pre-Searing, most level 1 foes have a lower 80 health instead. Exception to this are River
   Skale with 70 and Bandit Firestarters with 100"
5. "An experience level cap of 20 is imposed on any entity. NPCs, however, may have a set level as
   they spawn that is higher than this."
6. "Total Attribute points by level 20 without attribute point quests."
7. "Each further cycle consists of 15,000 experience points."
8. "There are no NPCs in the game with an odd level higher than 33."

Further facts from the same page (https://wiki.guildwars.com/wiki/Level):
- "The level increases the base health, the number of available attribute points (for a player
  character) and the damage multiplier of armor-respecting skills."
- "The base damage multiplier increases by about 5.3% for each level."
- For most NPCs, base health, hard mode bonus health, armor, damage multiplier and experience
  needed to next level are linked to level; "Exceptions to this are spirits, bosses, and boss-like
  foes."
- "When a creature levels up or gains a skill point through experience, a graphical golden light
  and sound indications will play."
- "PvP-only characters are level 20 by default."

### 2.2 Attribute points per level (copied whole)

Source: https://wiki.guildwars.com/wiki/Attribute_point , section "Level progression":
"Attribute points increase each time you go up a level in PvE."

| Character level | Points + | Total |
|---|---|---|
| 1 | 0 | 0 |
| 2 | 5 | 5 |
| 3 | 5 | 10 |
| 4 | 5 | 15 |
| 5 | 5 | 20 |
| 6 | 5 | 25 |
| 7 | 5 | 30 |
| 8 | 5 | 35 |
| 9 | 5 | 40 |
| 10 | 5 | 45 |
| 11 | 10 | 55 |
| 12 | 10 | 65 |
| 13 | 10 | 75 |
| 14 | 10 | 85 |
| 15 | 10 | 95 |
| 16 | 15 | 110 |
| 17 | 15 | 125 |
| 18 | 15 | 140 |
| 19 | 15 | 155 |
| 20 | 15 | 170 |

- "The maximum is a total of 200 after reaching level 20 and completing both of the quests that
  reward 15 attribute points each." - https://wiki.guildwars.com/wiki/Attribute_point
- Attribute quests, two per campaign, "limited to characters native to the campaign": Prophecies -
  Forgotten Wisdom (Sariss Yassith), The Hero's Challenge (Vanyi); Factions - Lost Treasure
  (Raitahn Nem), An Unwelcome Guest (Zunraa); Nightfall - Rising in the Ranks: Master Sergeant
  (Runduk), Rising in the Ranks: First Spear (Runduk). -
  https://wiki.guildwars.com/wiki/Attribute_point
- Heroes: "Heroes gain attribute points at the same rate as a player character, except they
  receive 15 additional points at level 10 and at level 15." - https://wiki.guildwars.com/wiki/Hero

### 2.3 Health per level

- Base health 100 at level 1, +20 per level, 480 at level 20 (table 2.1). -
  https://wiki.guildwars.com/wiki/Level

### 2.4 Skill points from levels

- "One skill point each time a character levels up; after reaching Level 20, they are awarded for
  every 15,000 experience points gained." - https://wiki.guildwars.com/wiki/Skill_point
  (The Experience page refines the first three after 20: 13,400, 14,000, 14,600, then 15,000 - see
  1.2 and section 6.)
- "Characters gain levels (up to a maximum level of 20) based on their experience, so experience
  indirectly affects the number of attribute points available to them. After reaching the maximum
  level, characters can continue to accrue experience, but the only benefit is earning additional
  skill points." - https://wiki.guildwars.com/wiki/Experience
- Other skill point sources (not from experience): one per Cooperative Mission completion (plus
  bonus/Expert/Master points as listed in section 4.2); a Star of Transference ("Double-click to
  gain a skill point", crafted for 250 gold, 25 wood, 25 fiber, 1 skill point -
  https://wiki.guildwars.com/wiki/Star_of_Transference ); quests: "18 skill points for Prophecies
  characters, 19 skill points for Factions characters or 17 skill points for Nightfall characters
  can be acquired by completing quests" (list on the page). - https://wiki.guildwars.com/wiki/Skill_point
- "PvP-only characters can earn skill points, but their only means of spending them is when
  crafting Envoy weapons." - https://wiki.guildwars.com/wiki/Skill_point
- Hero skill points are a separate pool ("up to 33 hero skill points in Nightfall and 40 in Eye of
  the North"), and "You can also buy a hero skill point from any hero skill trainer for 1000 gold
  and 1 (character) skill point." - https://wiki.guildwars.com/wiki/Hero_skill_point

---

## 3. Experience from killing foes

### 3.1 The three factors and the 280 cap

Source: https://wiki.guildwars.com/wiki/Experience , section "Experience per foe", copied:

"The amount of experience gained from killing creatures depends on three factors:
1. The character's level relative to that of the foe killed.
2. The number of nearby party members. Under certain circumstances, nearby NPCs can also share.
3. Various experience multipliers (e.g. foes generate 50% more experience in Hard mode).

In addition, experience gain is capped at 280 points per foe *before* applying any multipliers."

### 3.2 Level-difference table (copied whole)

Source: https://wiki.guildwars.com/wiki/Experience

| Monster level minus character level | Experience gained | Divided between two party members |
|---|---|---|
| +11 or more | 280 | 140 |
| +10 | 264 | 132 |
| +9 | 248 | 124 |
| +8 | 232 | 116 |
| +7 | 216 | 108 |
| +6 | 200 | 100 |
| +5 | 184 | 92 |
| +4 | 168 | 84 |
| +3 | 152 | 76 |
| +2 | 136 | 68 |
| +1 | 120 | 60 |
| Same level | 100 | 50 |
| -1 | 80 | 40 |
| -2 | 64 | 32 |
| -3 | 48 | 24 |
| -4 | 32 | 16 |
| -5 | 16 | 8 |
| -6 or more | 0 | 0 |

Read from the table (arithmetic on the copied rows, not a wiki sentence): above the same level each
step adds 16 (120 -> 280 from +1 to +10 and capped at 280 from +11); below, -1 is 80 and each
further step subtracts 16 to 0 at -6.

### 3.3 Level 0 foes (copied whole)

Source: https://wiki.guildwars.com/wiki/Experience - "If the slain creature was level 0:"

| Character level | Experience gained |
|---|---|
| 5 | 5 |
| 4 | 10 |
| 3 | 15 |
| 2 | 20 |
| 1 | 25 |

### 3.4 Party split, who shares, range

- The table's third column halves the amount for two party members; factor 2 is "The number of
  nearby party members. Under certain circumstances, nearby NPCs can also share." -
  https://wiki.guildwars.com/wiki/Experience
- Henchmen take a share: "Remember that henchman take their share of the spoils of each mission,
  including experience points and loot." (in-game Tablet of Wisdom text, quoted on both pages) -
  https://wiki.guildwars.com/wiki/Henchman , https://wiki.guildwars.com/wiki/Tablet_of_Wisdom
- Heroes gain experience: "Some heroes obtained in PvE may not start off at the maximum level and
  need to be included in a party and gain experience just like a player character. Heroes will
  also gain experience if they are in the party when experience is rewarded for completing a
  quest." - https://wiki.guildwars.com/wiki/Guide_to_Hero_Basics_and_Optimization
- Heroes level faster: "Heroes and summoned allies seem to get increased experience gain. The Fire
  Imp summon, for instance, seems to level up twice as fast as the player. A freshly obtained level
  5 Devona accompanying a level 15 player will reach level 6 after killing only seven level 11
  foes, meaning 601~700xp instead of the expected 4400xp." - https://wiki.guildwars.com/wiki/Experience
- A worked example of the split with heroes, each member computed on its own level (talk page):
  "if, for example, you as a level 20 player and your level 16 Koss kill a level 20 foe, you
  should gain 50 exp and Koss should gain 84. If you also had a level 14 Acolyte Sousuke with you,
  you should gain 33 exp, Koss should gain 56, and Sousuke 67." -
  https://wiki.guildwars.com/wiki/Talk:Hero (2026-04-30)
- Talk-page description of the split (talk page): "first use the table, that tells you should
  have, say 240xp, and then you divide it by the number of players withing range of the killed
  foe. so, if you have 2 teammates, no matter level, who are also close enough to the foe, you'll
  only get 80xp." Range asked for, answered: "in range to get xp obviously, wich is within earshot
  range". - https://wiki.guildwars.com/wiki/Talk:Experience
- Dead members: "Dead characters do not gain their share of party experience." -
  https://wiki.guildwars.com/wiki/Death
- Pre-Searing guide: "Experience is also shared between party members, so playing solo yields more
  experience than playing in a team." - https://wiki.guildwars.com/wiki/Guide_to_Legendary_Defender_of_Ascalon

### 3.5 Who is eligible for a kill (kill credit)

Copied from https://wiki.guildwars.com/wiki/Experience , "Notes":

"To gain experience for a kill, you typically need to aggro that foe or any other member of its
group if it is in one. This can be done in various ways:
- having it within aggro radius at some point.
  - Note that the foe needs to be hostile. Passive foes will not count.
- attacking from a distance using a ranged weapon such as a longbow *and hitting* (obstructed line
  of sight will not count).
- using a spell (even if it is a projectile spell and the line of sight is obstructed).
- using a skill targeting a team member that is already considered as taking part in the fight at
  the moment the skill is used. Allies such as the Fire Imp will not work.
  - Skills having an effect during the fight but used before the fight such as Retribution will
    not make you eligible for experience gain.
- having a summoned ally attack that foe."

- "You do not gain experience for killing summoned allies (such as minions or spirits) nor PvE foes
  that have been resurrected (such as Roaring Ethers)." - https://wiki.guildwars.com/wiki/Experience
- Talk-page observations (talk page), https://wiki.guildwars.com/wiki/Talk:Experience :
  - "Damage doesn't affect your exp. You have to actively target an enemy or ally after aggroing in
    order to get experience." ... "Anything they had aggroed before I cast it would then give me exp
    (no matter how far you run)."
  - creatures summoned by Call to the Torment give no XP; "hidden creatures like Oni, which emerge
    without summoning, give exp as usual."
  - "I'm standing out of earshot of my party, contributing nothing whatsoever (:D) and I'm getting
    full xp for their kills. I have a summoned creature attacking though. ... It's dead now and I
    stopped getting exp."
  - A bonder standing "about 1 and a half aggro circle out of range" got zero XP.
- Kills by your own pet or minion: the wiki states the *pet's own* experience rules (3.6) and that
  a summoned ally attacking the foe makes you eligible; it does not state a separate rule that a
  kill landed by your pet or minion is credited to you - credit depends on eligibility above, not on
  who lands the blow ("Damage doesn't affect your exp", talk page). See section 8.
- "If Kilroy does more damage to an enemy, you will gain experience, but any experience scroll
  effects will not be renewed." - https://wiki.guildwars.com/wiki/Kilroy_Stonekin%27s_Punch-Out_Extravaganza!
- Pre-Searing guide restatement: "To earn experience, you need to aggro the group. This can be done
  by having one foe of a group in detection range at some point, landing an attack or using a spell
  on a foe. Alternatively, experience gain is also given if using a skill on an ally (e.g. Orison of
  Healing) if that ally is fighting at the moment the skill is cast." -
  https://wiki.guildwars.com/wiki/Guide_to_Legendary_Defender_of_Ascalon

### 3.6 Experience of pets, minions, allies and monsters

- Animal companions, copied from https://wiki.guildwars.com/wiki/Animal_companion ("Experience"):
  - "Animal companions earn experience during combat, even while dead and out of range of the
    party."
  - "Like player characters, their level is capped at level 20."
  - "Newly charmed wild animals appear to begin approximately halfway through the experience
    interval for their current level."
  - "Combat experience is calculated according to the pet's own level relative to the defeated
    foe, rather than from the amount of experience awarded to its master."
  - "If the pet's displayed level is lower than its master's displayed level when the pet's
    experience is awarded, the pet receives twice the normal experience for that foe. If the pet's
    level is equal to or greater than its master's level, it receives the normal amount."
  - "When a kill causes the master to gain a level, the pet's catch-up check uses the master's new
    level. Consequently, a pet can receive the doubled catch-up experience on the same kill that
    causes its master to gain a level."
  - "The catch-up bonus activates immediately and does not require changing zones."
  - "A pet can gain experience from a foe even when its master receives no experience from that
    foe."
  - "Death does not prevent a pet from receiving combat experience or the catch-up bonus where
    applicable."
  - "Pets do not receive experience awarded directly to their master from mission or quest
    rewards."
  - "The effects of experience scrolls on animal companions require further verification." and
    "The effects of party size and multiple animal companions on pet experience sharing require
    further testing." (both marked {{verify}} on the page)
  - "Dead pets will still gain XP even when out of compass range, provided they are less than 6
    levels higher than the foes."
  - "A pet can gain experience even while its owner is dead, and thus achieve a higher level than
    its owner".
- Talk page on pets sharing (talk page): "As far as I can remember, you don't share xp with your
  pet." - https://wiki.guildwars.com/wiki/Talk:Experience
- Minions: "They can gain experience and level up." - https://wiki.guildwars.com/wiki/Minion
- NPC levels: "Much like player characters, NPCs can gain experience and level up, but not higher
  than 20." - https://wiki.guildwars.com/wiki/Level
- Monsters gain experience from killing players (death leveling): "Every time you die, the animal
  will gain XP according to the level difference between it and you." -
  https://wiki.guildwars.com/wiki/Death_leveling . The page's table for a level 20 player (copied
  whole):

| Monster level | Exp to next level | Exp gained per death | Player deaths to next level | Total deaths since level 5 (charmable animal) |
|---|---|---|---|---|
| 5 | 4400 | 560 | 7.86 | 0 |
| 6 | 5000 | 560 | 8.93 | 7.86 |
| 7 | 5600 | 560 | 10 | 16.79 |
| 8 | 6200 | 560 | 11.07 | 26.79 |
| 9 | 6800 | 560 | 12.14 | 37.86 |
| 10 | 7400 | 528 | 14.02 | 50 |
| 11 | 8000 | 496 | 16.13 | 64.02 |
| 12 | 8600 | 464 | 18.53 | 80.15 |
| 13 | 9200 | 432 | 21.30 | 98.68 |
| 14 | 9800 | 400 | 24.5 | 119.98 |
| 15 | 10400 | 368 | 28.26 | 144.48 |
| 16 | 11000 | 336 | 32.74 | 172.74 |
| 17 | 11600 | 304 | 38.16 | 205.48 |
| 18 | 12200 | 272 | 44.85 | 243.64 |
| 19 | 12800 | 240 | 53.33 | 288.49 |
| 20 | 0 | 0 | 0 | 341.82 |

  The same page has a second table for a level 15 player killed by pre-Searing Striders and Charr
  (monster levels 1-14, per-death 560 down to 240, with the player's own XP per kill); it is a
  death-leveling efficiency table and is not copied here - https://wiki.guildwars.com/wiki/Death_leveling
  "In-depth analysis". Its note: "For Charr groups ... For Groups with multiple Charrs, multiply
  these numbers by the number of members in that group" (the monster group splits the XP).
- Talk page on monster XP (talk page): "mobs are treated similarly to human parties in that the XP
  earned from killing a creature is evenly divided between all players in the group/party/mob" and
  "its been observed by the pre searing community that the amount of kills it takes to level up
  Charr would suggest that you are a 'boss' character to them and they receive double XP from
  killing you." - https://wiki.guildwars.com/wiki/Talk:Experience (the 560 per death above is
  2 x 280.)

### 3.7 Bosses and foe levels

- "Killing a boss yields twice the experience compared to non-bosses of the same level." -
  https://wiki.guildwars.com/wiki/Boss ; "Boss kills double the experience gain." -
  https://wiki.guildwars.com/wiki/Experience
- A boss death also gives every party member a 2% Morale Boost that recharges skills -
  https://wiki.guildwars.com/wiki/Morale_Boost
- Foe levels run 0 to 42; highest foes: normal mode 34 (Alpha Tyrannus), hard mode 42 (Armageddon
  Lords, Arms of the Titans, Fists of the Titans). - https://wiki.guildwars.com/wiki/Level
- "Passive monsters (usually levels 0-2 in explorable areas) won't attack your party unless an
  offensive action is taken upon them first." - https://wiki.guildwars.com/wiki/Foe
- Hard mode NPC levels, copied whole from https://wiki.guildwars.com/wiki/Hard_mode ("NPC levels"
  generally conform to this pattern; "there are a number of exceptions. Charmable animal levels are
  not affected by hard mode."):

Allies:

| Normal mode | Hard mode |
|---|---|
| 0...20 | 20 |
| 20...30 | No change |

Non-boss foes:

| Normal mode | Hard mode |
|---|---|
| 0 | 20 |
| 0...4 | 22 |
| 3...9 | 23 |
| 10...14 | 24 |
| 15...19 | 25 |
| 20...24 | 26 |
| 26 | 29 |
| 26...28 | 30 |
| 29...30 | 32 |
| 31 | 33 |
| 34 | 36...40 |

Bosses:

| Normal mode | Hard mode |
|---|---|
| 5...8 | 26 |
| 9...15 | 27 |
| 14...18 | 28 |
| 19...22 | 29 |
| 24...28 | 30 |
| 30 | 32 |
| 34 | 36 |
| 38 | 40 |

### 3.8 Examples of whole calculations

- The maximum single kill (talk page, measured): a level 20 character killing a level 30 boss in
  hard mode with a Scroll of the Lightbringer: predicted 1.5 * 3 * 264 * 2 = 2376, "Turns out, it's
  1848." - https://wiki.guildwars.com/wiki/Talk:Experience . (1848 = 264 * 2 * 3.5, the 3.5x
  multiplier cap of 5.2 - arithmetic, not a wiki sentence.)
- Scroll stacking observations (talk page), https://wiki.guildwars.com/wiki/Talk:Scroll :
  hard mode, level 26 foes, 200 base: Adventurer's Insight 450 ("(200 * 1.5) * 1.5"), Hero's Insight
  600 ("(200 * 2) * 1.5"), Lightbringer 700 (the cap: 200 * 3.5). With a Sunspear bounty (double)
  and 16 base: Adventurer's 48, Hero's 56, Berserker's 56 - i.e. capped at 3.5 x 16 = 56.
- Vanguard foes in pre-Searing: "The amount of experience a player can get from a vanguard foe is
  between 16xp and 200xp (halved with a partner)". -
  https://wiki.guildwars.com/wiki/Guide_to_Legendary_Defender_of_Ascalon
- Pre-Searing levelling table rows: "level 8 = 16xp/kill, level 9 = 0 xp/kill" against level 1-3
  foes - same page.

---

## 4. Every other source of experience

### 4.1 Summary of sources

- "Experience ... is awarded for killing most foes, completing missions and quests, capturing elite
  skills, and turning in storybooks." - https://wiki.guildwars.com/wiki/Experience
- "Experience is awarded for defeating a foe in combat or as a reward upon completion of a quest or
  mission." - https://wiki.guildwars.com/wiki/Game_mechanics
- Death Penalty page adds vanquish: "killing enemies (bosses give double XP plus a 2% morale
  boost), completing a vanquish or quest all count." - https://wiki.guildwars.com/wiki/Death_Penalty

### 4.2 Missions (Cooperative Mission rewards, copied whole)

Source: https://wiki.guildwars.com/wiki/Cooperative_Mission , "Mission rewards".
"Completion of a mission and its bonus objective(s) will reward a skill point, a certain amount of
experience, gold (except normal mode Prophecies missions) per objective completed (exact amounts
listed below). With the exception of skill points, the rewards are doubled in hard mode." "Rewards
in Prophecies, Factions and Nightfall are given once per character. Eye of the North missions have
no bonus objectives, but can be repeated for a reduced reward." "Since missions are repeatable, the
player does not have to attain the bonus objectives or Master's reward on the first attempt."

Prophecies:
- Normal mode: Mission completion: 1,000 XP and 1 skill point. Bonus completion: 1,000 XP.
- Hard mode: Mission completion: 2,000 XP, 500 gold and 1 skill point. Bonus completion: 2,000 XP,
  500 gold and 1 skill point.
- Reforged Mode: Mission completion: 2,000 XP, 200 gold and 1 skill point. Bonus completion:
  1,500 XP, 150 gold and 1 skill point. Hard mode completion: 3,000 XP, 500 gold and 1 skill point.
  Hard mode bonus completion is unchanged.

Factions ("Most missions are timed."):
- Normal mode: Mission completion: 1,000 XP, 100 gold and 1 skill point. Expert's reward: 1,500
  XP, 150 gold and 1 skill point. Master's reward: 2,000 XP, 200 gold and 1 skill point.
- Hard mode: Mission completion: 1,000 XP, 200 gold and 1 skill point. Expert's reward: 2,000 XP,
  300 gold and 1 skill point. Master's reward: 3,000 XP, 500 gold and 1 skill point.

Nightfall:
- Normal mode: Mission completion: 1,000 XP, 100 gold and 1 skill point. Expert's reward: 1,500
  XP, 150 gold and 1 skill point. Master's reward: 2,000 XP, 200 gold and 1 skill point.
- Hard mode: Standard reward: 1,000 XP, 200 gold and 1 skill point. Expert's reward: 2,000 XP,
  300 gold and 1 skill point. Master's reward: 3,000 XP, 500 gold and 1 skill point.

Eye of the North ("No bonus goals."):
- Normal mode: First time completion: 2,500 XP, 1,000-5,000 reputation points with the associated
  group. Repeated completion: 2,500 XP, 100-300 reputation points.
- Hard mode: First time completion: 2,500 XP, 1,500-7,500 reputation points (1.5 times the Normal
  mode rewards). Repeated completion: 2,500 XP, 150-450 reputation points (1.5 times the Normal
  mode rewards).

Note: the page's general sentence ("rewards are doubled in hard mode") and its Factions/Nightfall
hard-mode lists (1,000 / 2,000 / 3,000) do not agree; both are copied as given. The Reforged Mode
page confirms the Prophecies Reforged values: "The mission completion reward has been increased
from 1,000 XP and 1 skill point to 2,000 XP, 200 gold, and 1 skill point. The bonus objective
reward has been increased from 1,000 XP to 1,500 XP, 150 gold, and 1 skill point. The hard mode
mission completion reward has been increased from 2,000 XP, 500 gold, and 1 skill point to 3,000
XP, 500 gold, and 1 skill point." - https://wiki.guildwars.com/wiki/Reforged_Mode

### 4.3 Quests

- "Most quests reward a standard amount of gold and experience, depending on the campaign and the
  location. For example, almost all the quests in Factions given outside Shing Jea Island yield
  3,000 experience and roughly 200 gold." - https://wiki.guildwars.com/wiki/Quest_reward
- "Gold and experience are the most common rewards." - https://wiki.guildwars.com/wiki/Quest
- Heroes in the party take quest experience: "Heroes will also gain experience if they are in the
  party when experience is rewarded for completing a quest." and "Add the heroes you wish to level
  up into your party before accepting quest rewards." -
  https://wiki.guildwars.com/wiki/Guide_to_Hero_Basics_and_Optimization ; "You can repeat this
  quest to level up heroes if you add them into your party before accepting the quest reward." -
  https://wiki.guildwars.com/wiki/Kilroy_Stonekin%27s_Punch-Out_Extravaganza!
- Pets do not: "Pets do not receive experience awarded directly to their master from mission or
  quest rewards." - https://wiki.guildwars.com/wiki/Animal_companion
- Named amounts read:
  - Vanguard quests (pre-Searing, Lieutenant Langmar, level 10+): "Each quest awards 1,000
    experience and 50 gold." Vanguard foes' "level is determined by the party member with the
    lowest level. If a party member is lower than level 10, they do not spawn at all." -
    https://wiki.guildwars.com/wiki/Lieutenant_Langmar
  - Pre-Searing quests: "Quest in pre-Searings give between 9,650 and 10,400 XP" -
    https://wiki.guildwars.com/wiki/Guide_to_Legendary_Defender_of_Ascalon (that page cites
    outside sites for the number; it is the wiki's statement, sourced off-wiki)
  - Kilroy Stonekin's Punch-Out Extravaganza!: reward "2,500 Experience"; "each run earns about
    8,468 experience without scrolls"; "29 runs in hard mode using Scrolls of Slayer's Insight
    (42,000 xp/run)"; "You can reduce the number of normal mode runs to 104 runs using Scrolls of
    Adventurer's Insight." - https://wiki.guildwars.com/wiki/Kilroy_Stonekin%27s_Punch-Out_Extravaganza!
  - Genius Operated Living Enchanted Manifestation: "2,500 Experience" -
    https://wiki.guildwars.com/wiki/Genius_Operated_Living_Enchanted_Manifestation
  - Wayfarer's Reverie quests: "The rewards for completing each of the four Wayfarer's Reverie
    quests are the campaign's/expansion's year of release in experience" -
    https://wiki.guildwars.com/wiki/Wayfarer%27s_Reverie
  - Every individual quest page carries its own reward line; the per-quest amounts are not
    collected here (see section 8).

### 4.4 Signet of Capture (elite capture)

- Skill description: "Choose one skill from a nearby dead Boss of your profession. Signet of
  Capture is permanently replaced by that skill. If that skill was elite, gain 250 XP for every
  level you have earned." - https://wiki.guildwars.com/wiki/Signet_of_Capture
- At level 20 this is 5,000 (talk page): "Isn't the amount of experience based on character level
  and scaling up to 5,000 at 20?"; "they grant you +5000 exp @ level 20"; "gain the 5 kXP (or
  10 kXP during bonus weekend)"; "elite captures are worth 10,000 exp (for level 20s)" during the
  double-XP weekend. - https://wiki.guildwars.com/wiki/Talk:Signet_of_Capture
- Scroll multipliers do not apply (talk page): "according to the ingame description (... 'you gain
  +...% XP from combat' ...): no." - https://wiki.guildwars.com/wiki/Talk:Scroll
- Whether heroes get capture XP is asked and not answered (talk page) -
  https://wiki.guildwars.com/wiki/Talk:Signet_of_Capture "Do heroes get the XP for capturing an
  elite?"

### 4.5 Storybooks (every experience table, copied whole)

- "Heroes in your party don't receive any experience from turned in books." and "The seven
  campaign storybooks yield at least 495,000 experience, 517,500 if Young Heroes of Tyria is given
  to Gordon Ecker. The four Eye of the North books contributes another 300,000 experience." -
  https://wiki.guildwars.com/wiki/Storybook

The Flameseeker Prophecies - https://wiki.guildwars.com/wiki/The_Flameseeker_Prophecies (turned in
to Gordon Ecker in Lion's Arch)

| Pages | Experience (Normal) | Gold (Normal) | Experience (Hard) | Gold (Hard) |
|---|---|---|---|---|
| 9 | 8,000 | 800 | 12,000 | 1,200 |
| 10 | 12,000 | 1,200 | 18,000 | 1,800 |
| 11 | 16,000 | 1,600 | 24,000 | 2,400 |
| 12 | 24,000 | 2,400 | 36,000 | 3,600 |
| 13 | 32,000 | 3,200 | 48,000 | 4,800 |
| 14 | 40,000 | 4,000 | 60,000 | 6,000 |
| 15 | 48,000 | 4,800 | 72,000 | 7,200 |
| 16 | 56,000 | 5,600 | 84,000 | 8,400 |
| 17 | 68,000 | 6,800 | 102,000 | 10,200 |
| 18 | 80,000 | 8,000 | 120,000 | 12,000 |

Shiro's Return - https://wiki.guildwars.com/wiki/Shiro%27s_Return

| Pages | Allegiance title points (Normal) | Experience (Normal) | Gold (Normal) | Allegiance title points (Hard) | Experience (Hard) | Gold (Hard) |
|---|---|---|---|---|---|---|
| 6 | 10,000 | 10,000 | 1,000 | 30,000 | 15,000 | 1,500 |
| 7 | 12,000 | 12,000 | 1,200 | 36,000 | 18,000 | 1,800 |
| 8 | 16,000 | 16,000 | 1,600 | 48,000 | 24,000 | 2,400 |
| 9 | 22,000 | 22,000 | 2,200 | 66,000 | 33,000 | 3,300 |
| 10 | 30,000 | 30,000 | 3,000 | 90,000 | 45,000 | 4,500 |
| 11 | 40,000 | 40,000 | 4,000 | 120,000 | 60,000 | 6,000 |

Night Falls - https://wiki.guildwars.com/wiki/Night_Falls

| Pages | Promotion points (Normal) | Experience (Normal) | Gold (Normal) | Promotion points (Hard) | Experience (Hard) | Gold (Hard) |
|---|---|---|---|---|---|---|
| 9 | 900 | 9,000 | 900 | 1,350 | 13,500 | 1,350 |
| 10 | 1,100 | 11,000 | 1,100 | 1,650 | 16,500 | 1,650 |
| 11 | 1,400 | 14,000 | 1,400 | 2,100 | 21,000 | 2,100 |
| 12 | 1,800 | 18,000 | 1,800 | 2,700 | 27,000 | 2,700 |
| 13 | 2,300 | 23,000 | 2,300 | 3,450 | 34,500 | 3,450 |
| 14 | 2,900 | 29,000 | 2,900 | 4,350 | 43,500 | 4,350 |
| 15 | 3,600 | 36,000 | 3,600 | 5,400 | 54,000 | 5,400 |
| 16 | 4,500 | 45,000 | 4,500 | 6,750 | 67,500 | 6,750 |
| 17 | 6,000 | 60,000 | 6,000 | 9,000 | 90,000 | 9,000 |

Young Heroes of Tyria - https://wiki.guildwars.com/wiki/Young_Heroes_of_Tyria (the reward depends
on which NPC takes the book: "Anja, Captain Ahkenchu, Gorani, Source of Whispers" or "Gordon
Ecker")

| Pages | Allegiance points (Anja, Gorani) | Promotion points (Captain Ahkenchu, Source of Whispers) | Experience (Anja, Captain Ahkenchu, Gorani, Source of Whispers) | Experience (Gordon Ecker) | Gold (Anja, Captain Ahkenchu, Gorani, Source of Whispers) | Gold (Gordon Ecker) |
|---|---|---|---|---|---|---|
| 7 | 16,000 | 800 | 8,000 | 12,000 | 800 | 1,200 |
| 8 | 20,000 | 1,000 | 10,000 | 15,000 | 1,000 | 1,500 |
| 9 | 24,000 | 1,200 | 12,000 | 18,000 | 1,200 | 1,800 |
| 10 | 30,000 | 1,500 | 15,000 | 22,500 | 1,500 | 2,250 |
| 11 | 40,000 | 2,000 | 20,000 | 30,000 | 2,000 | 3,000 |
| 12 | 60,000 | 3,000 | 30,000 | 45,000 | 3,000 | 4,500 |
| 13 | 90,000 | 4,500 | 45,000 | 67,500 | 4,500 | 6,750 |

Hero's Handbook - https://wiki.guildwars.com/wiki/Hero%27s_Handbook

| Pages | Reputation points (Normal) | Experience (Normal) | Gold (Normal) | Reputation points (Hard) | Experience (Hard) | Gold (Hard) |
|---|---|---|---|---|---|---|
| 8 | 2,000 | 4,000 | 400 | 3,000 | 6,000 | 600 |
| 9 | 3,000 | 6,000 | 600 | 4,500 | 9,000 | 900 |
| 10 | 4,000 | 8,000 | 800 | 6,000 | 12,000 | 1,200 |
| 11 | 6,000 | 12,000 | 1,200 | 9,000 | 18,000 | 1,800 |
| 12 | 8,000 | 16,000 | 1,600 | 12,000 | 24,000 | 2,400 |
| 13 | 10,000 | 20,000 | 2,000 | 15,000 | 30,000 | 3,000 |
| 14 | 12,000 | 24,000 | 2,400 | 18,000 | 36,000 | 3,600 |
| 15 | 15,000 | 30,000 | 3,000 | 22,500 | 45,000 | 4,500 |
| 16 | 20,000 | 40,000 | 4,000 | 30,000 | 60,000 | 6,000 |

Master Dungeon Guide - https://wiki.guildwars.com/wiki/Master_Dungeon_Guide

| Pages | Reputation points (Normal) | Experience (Normal) | Gold (Normal) | Reputation points (Hard) | Experience (Hard) | Gold (Hard) |
|---|---|---|---|---|---|---|
| 9 | 11,000 | 22,000 | 2,200 | 16,500 | 33,000 | 3,300 |
| 10 | 12,000 | 24,000 | 2,400 | 18,000 | 36,000 | 3,600 |
| 11 | 13,000 | 26,000 | 2,600 | 19,500 | 39,000 | 3,900 |
| 12 | 14,000 | 28,000 | 2,800 | 21,000 | 42,000 | 4,200 |
| 13 | 16,000 | 32,000 | 3,200 | 24,000 | 48,000 | 4,800 |
| 14 | 18,000 | 36,000 | 3,600 | 27,000 | 54,000 | 5,400 |
| 15 | 21,000 | 42,000 | 4,200 | 31,500 | 63,000 | 6,300 |
| 16 | 25,000 | 50,000 | 5,000 | 37,500 | 75,000 | 7,500 |
| 17 | 30,000 | 60,000 | 6,000 | 45,000 | 90,000 | 9,000 |
| 18 | 40,000 | 80,000 | 8,000 | 60,000 | 120,000 | 12,000 |

The Bonus Mission Pack books (Gwen's Story, Saul's Story, Togo's Story, Turai's Story), Zho's
Journal, the Golem User Manual and Tydus's Tips (5th edition) carry no experience table on their
pages (searched for "experience" and "XP"). - https://wiki.guildwars.com/wiki/Gwen%27s_Story ,
https://wiki.guildwars.com/wiki/Saul%27s_Story , https://wiki.guildwars.com/wiki/Togo%27s_Story ,
https://wiki.guildwars.com/wiki/Turai%27s_Story , https://wiki.guildwars.com/wiki/Zho%27s_Journal ,
https://wiki.guildwars.com/wiki/Golem_User_Manual ,
https://wiki.guildwars.com/wiki/Tydus%27s_Tips_(5th_edition)

### 4.6 Vanquishing

- "You will be rewarded with both experience and gold equal to 5 times the number of foes defeated
  in the area." "An area can be vanquished multiple times, allowing you to repeat an area to gain
  the rewards." "Specific weekly bonuses can increase these rewards." -
  https://wiki.guildwars.com/wiki/Vanquisher
- Vanquishing is a hard mode activity ("Vanquisher for defeating all of the monsters in most of a
  campaign's explorable areas") - https://wiki.guildwars.com/wiki/Hard_mode

### 4.7 Zaishen Challenge Quests

- "There are four different types of quests available: Mission, Bounty, Vanquish, and Combat; and
  all quests give rewards that include Zaishen Coins, Experience, Gold, and Faction rewards."
  "given out daily at 16:00 UTC" at Embark Beach or Great Temple of Balthazar; "The listed rewards
  are those you will get when you do the quests once with all bonus objectives." -
  https://wiki.guildwars.com/wiki/Zaishen_Challenge_Quest
- Zaishen Combat (PvP) quests' table lists Gold, Faction and Copper Zaishen Coins but no
  experience column, although the Zaishen Combat signpost page says it offers "gold, faction,
  experience, and Copper Zaishen Coins". - https://wiki.guildwars.com/wiki/Zaishen_Challenge_Quest ,
  https://wiki.guildwars.com/wiki/Zaishen_Combat
- Distribution of the Experience column (counted from the tables in Appendix A): Bounty - 24 x
  1,000, 11 x 5,000, 24 x 10,000, 7 x 15,000 (66 quests); Mission - 14 x 1,000, 25 x 3,000, 30 x
  5,000 (69 quests); Vanquish - 24 x 5,000, 81 x 10,000, 31 x 15,000 (136 quests). The full
  per-quest lists are Appendix A.

### 4.8 PvP

- PvP-only characters start at level 20 and "do not need to ... level up" -
  https://wiki.guildwars.com/wiki/PvP-only_character
- In Codex Arena, "Players however will still receive credit during the game for kills in form of
  Balthazar faction and experience." and the bug note "Kills in Codex Arena award double Balthazar
  faction and XP during Random Arenas bonus weeks." - https://wiki.guildwars.com/wiki/Codex_Arena
- The Dishonorable Combatant System punishes players "for leeching experience or faction" in PvP. -
  https://wiki.guildwars.com/wiki/Player_versus_Player
- Experience scrolls "cannot be used in PvP" ("This item cannot be used in competitive missions"). -
  https://wiki.guildwars.com/wiki/Scroll

### 4.9 Pre-Searing

- "The highest level of non-quest related foes is 10. If the character is above level 16, only four
  ways to earn experience still exist: quest rewards, death leveling, (since the March 3rd, 2011
  update) killing foes which spawn during the daily vanguard quests, and (since the April 1st, 2026
  update) killing foes in the Forsaken Tunnels in Reforged Mode." "There is no hard mode and no
  death penalty" in pre-Searing. - https://wiki.guildwars.com/wiki/Ascalon_(pre-Searing)
- "Reaching level 20 requires a total of 140,600 experience points (XP)." for the Legendary
  Defender of Ascalon title (level 20 in pre-Searing). -
  https://wiki.guildwars.com/wiki/Defender_of_Ascalon
- Scrolls are "not available in pre-searing". - https://wiki.guildwars.com/wiki/Power_leveling

---

## 5. Multipliers and bonuses

### 5.1 The list and the cap

Copied from https://wiki.guildwars.com/wiki/Experience , "Notes":

"The following factors increase the amount of experience gained according to the tables above:
- Boss kills double the experience gain.
- Hard mode kills grant 1.5 times the experience.
- Kills while under the influence of experience scrolls increase the experience gained by 1.5 to 3
  times.
- Nightfall bounties double the experience gained from killing foes.
- Reforged Mode grants +5% XP (normal mode only).
- These bonuses stack multiplicatively and are capped at 3.5x."

- Effect stacking table: "Combat experience | 350% | (no minimum)" - maximum 350%. -
  https://wiki.guildwars.com/wiki/Effect_stacking
- "Scrolls stack multiplicatively with Nightfall bounties and the hard mode experience bonus;
  however, the experience multiplier is capped at 350%." - https://wiki.guildwars.com/wiki/Scroll
- The base value is capped at 280 *before* multipliers (3.1). - https://wiki.guildwars.com/wiki/Experience
- Disagreement on the wiki: the Kilroy page says "Since experience gain is capped at 300% in hard
  mode, there is no additional value in paying for scrolls offering more than a 250% XP bonus from
  kills." - https://wiki.guildwars.com/wiki/Kilroy_Stonekin%27s_Punch-Out_Extravaganza! . With 1.5 x
  the hard mode bonus, any scroll of 2.5x or more reaches the 3.5x cap, which is what the cap
  pages say; the "300%" wording is the Kilroy page's own and is recorded here as found.
- Talk-page measurements consistent with the 3.5x cap are in 3.8.

### 5.2 Hard mode

- "Party members are automatically granted a buff that boosts earned experience by 50%." -
  https://wiki.guildwars.com/wiki/Hard_mode
- Hard mode is "available to every level 20 character on the same account" once the campaign is
  unlocked. - https://wiki.guildwars.com/wiki/Hard_mode
- Mission and storybook rewards have their own hard mode values (4.2, 4.5).

### 5.3 Experience scrolls (party bonuses)

General rules, https://wiki.guildwars.com/wiki/Scroll :
- "Experience scrolls are items which increase the experience the party gains from kills. The
  effect remains active until the duration expires, a new scroll is activated, or the party
  changes zones."
- They "cannot be used in PvP".
- "You cannot use more than one scroll at a time." -
  https://wiki.guildwars.com/wiki/Kilroy_Stonekin%27s_Punch-Out_Extravaganza! ; talk page: "experience
  scrolls effects do not stack and replace each other if you use them" (talk page) -
  https://wiki.guildwars.com/wiki/Talk:Scroll
- Each effect page: "This bonus can only be gained when a party member uses a Scroll of ..." (the
  effect is party-wide). The scrolls affect "XP from combat" only.

| Scroll | Effect (skill id) | Effect type | In-game text | Multiplier | Ends | Value | Source |
|---|---|---|---|---|---|---|---|
| Scroll of Adventurer's Insight | Adventurer's Insight (857) | Party Bonus | "For 10 minutes your party gains +50% XP from combat." | 1.5x | 10 minutes | 100 gold | https://wiki.guildwars.com/wiki/Scroll_of_Adventurer%27s_Insight , https://wiki.guildwars.com/wiki/Adventurer%27s_Insight |
| Scroll of Hunter's Insight | Hunter's Insight (895) | Party Bonus | "Your party gains 175% XP from combat. Hunter's Insight ends if your party fails to kill a boss for 5 minutes." | 1.75x | party fails to kill a boss for 5 minutes | 150 gold | https://wiki.guildwars.com/wiki/Scroll_of_Hunter%27s_Insight , https://wiki.guildwars.com/wiki/Hunter%27s_Insight |
| Scroll of Rampager's Insight | Rampager's Insight (894) | Party Bonus | "Your party gains double XP from combat. Rampager's Insight ends if your party fails to kill a foe for 30 seconds." | 2x | party fails to kill a foe for 30 seconds | 125 gold | https://wiki.guildwars.com/wiki/Scroll_of_Rampager%27s_Insight , https://wiki.guildwars.com/wiki/Rampager%27s_Insight |
| Scroll of Hero's Insight | Hero's Insight (765) | Party Bonus | "For 10 minutes your party gains double XP from combat." | 2x | 10 minutes | 400 gold | https://wiki.guildwars.com/wiki/Scroll_of_Hero%27s_Insight , https://wiki.guildwars.com/wiki/Hero%27s_Insight |
| Scroll of Slayer's Insight | Slayer's Insight (768) | Party Bonus | "Your party gains 250% XP from combat. Slayer's Insight ends if your party fails to kill a boss for 5 minutes." | 2.5x | party fails to kill a boss for 5 minutes | 400 gold | https://wiki.guildwars.com/wiki/Scroll_of_Slayer%27s_Insight , https://wiki.guildwars.com/wiki/Slayer%27s_Insight |
| Scroll of Berserker's Insight | Berserker's Insight (767) | Party Bonus | "Your party gains triple XP from combat. Berserker's Insight ends if your party fails to kill a foe for 30 seconds." | 3x | party fails to kill a foe for 30 seconds | 400 gold | https://wiki.guildwars.com/wiki/Scroll_of_Berserker%27s_Insight , https://wiki.guildwars.com/wiki/Berserker%27s_Insight |
| Scroll of the Lightbringer | Lightbringer's Insight (1887, Nightfall) | Party Bonus | "For 10 minutes your party gains triple XP from combat." | 3x | 10 minutes | 800 gold | https://wiki.guildwars.com/wiki/Scroll_of_the_Lightbringer , https://wiki.guildwars.com/wiki/Lightbringer%27s_Insight |

- Classes: common (blue) - Adventurer's, Hunter's, Rampager's, "available as loot from bosses and
  (in the later parts of each campaign) from merchants"; rare (gold) - Hero's, Slayer's,
  Berserker's, "available as loot from bosses, from certain collectors, and from rare scroll
  traders"; Lightbringer from "a Coffer of Whispers or from rare scroll traders". -
  https://wiki.guildwars.com/wiki/Scroll
- Merchant prices: Adventurer's 200 gold (discount 160), Hunter's 300 (240), Rampager's 250
  (200). - the three scroll pages above.
- Bosses drop experience scrolls "(excluding Scroll of the Lightbringer)". -
  https://wiki.guildwars.com/wiki/Boss
- Berserker's, Slayer's and Lightbringer pages: "While in hard mode, this scroll will stack
  multiplicatively with the inherent 150% experience bonus. However, the total experience increase
  is capped at 350%."
- Not experience scrolls: Passage Scrolls (to the Fissure of Woe, the Underworld, the Deep,
  Urgoz's Warren) and the Scroll of Resurrection ("not technically a scroll"). -
  https://wiki.guildwars.com/wiki/Scroll

### 5.4 Nightfall bounties and blessings

- Bounties "supply you with double experience (in normal mode) and a certain amount of title points
  ... per kill of a special type of creature in the area." "you still gain title points even if the
  enemies do not give you experience" - https://wiki.guildwars.com/wiki/Bounty
- The Experience page lists "Nightfall bounties double the experience gained from killing foes"
  without the "(in normal mode)" restriction - https://wiki.guildwars.com/wiki/Experience (the two
  pages differ; both copied).
- Bounty-like blessings (Factions, Eye of the North) "do not grant additional experience." -
  https://wiki.guildwars.com/wiki/Bounty-like_blessing
- Talk page: "Dont forget shrine bonusses which dont just give you points, but bonus xp as well."
  (talk page) - https://wiki.guildwars.com/wiki/Talk:Experience

### 5.5 Reforged Mode

- Effect "Reforged Mode" (id 3434, Environment effect): "Your party gains +5% gold from drops and
  +5% XP from killing enemies in explorable areas while in Reforged mode." "This effect is present
  in normal mode in every explorable area in Prophecies if every character in the party is opted in
  to Reforged Mode." - https://wiki.guildwars.com/wiki/Reforged_Mode_(effect)
- "While you explore areas in normal mode, you will be under the effects of Reforged Mode, a
  permanent buff that grants a 5% bonus to gold dropped and experience gained from killing
  enemies." - https://wiki.guildwars.com/wiki/Reforged_Mode

### 5.6 Events

- Weekend event "Double XP for elite captures and double green item drop rate": "Double experience
  for elite skill captures and double unique item drop rate from bosses" (3 occurrences in 2011). -
  https://wiki.guildwars.com/wiki/Weekend_events
- Weekend event "Double Gold, Scrolls and XP for Vanquishing": "Double vanquishing rewards and
  double experience scroll duration and drop rate" (2 occurrences in 2011). -
  https://wiki.guildwars.com/wiki/Weekend_events
- "A weekend event lasts two and a half days" - https://wiki.guildwars.com/wiki/Weekend_events
- Wayfarer's Reverie (2012) ran all weekend bonuses including the two above. -
  https://wiki.guildwars.com/wiki/Wayfarer%27s_Reverie
- The current weekly bonus rotation (PvE: Extra Luck, Elonian Support, Zaishen Bounty, Factions
  Elite, Northern Support, Zaishen Mission, Pantheon, Faction Support, Zaishen Vanquishing; PvP:
  Random Arenas, Guild Versus Guild, Competitive Mission, Heroes' Ascent, Codex Arena, Alliance
  Battle) contains no experience bonus. - https://wiki.guildwars.com/wiki/Weekly_bonuses
- Codex Arena bug: "Kills in Codex Arena award double Balthazar faction and XP during Random Arenas
  bonus weeks." - https://wiki.guildwars.com/wiki/Codex_Arena

### 5.7 Experience and Death Penalty / Morale

- "Should you have accrued any, you will lose 1% of your Death Penalty for every 75 XP gained." -
  https://wiki.guildwars.com/wiki/Experience
- "In PvE, gaining 75 experience will remove 1% DP: killing enemies (bosses give double XP plus a
  2% morale boost), completing a vanquish or quest all count." "In PvP, killing an enemy player
  removes 2% DP for each living teammate." "Gaining experience and certain consumables will remove
  Death Penalty, but will not provide or increase your Morale Boost." Each death is 15%, max 60%;
  none in pre-Searing. - https://wiki.guildwars.com/wiki/Death_Penalty
- Talk page arithmetic: "It takes 4,500 experience to eliminate 60% DP." (talk page) -
  https://wiki.guildwars.com/wiki/Talk:Death_Penalty
- Morale Boost (https://wiki.guildwars.com/wiki/Morale_Boost) has no experience rule; it is granted
  by boss deaths (2%), blessings and consumables, capped at +10%.

---

## 6. After level 20

- "When characters reach that point, they can still accumulate experience points through normal
  means but will no longer 'level up' with the completion of each level cycle as they once did.
  Instead, they will gain one skill point for every level cycle" - https://wiki.guildwars.com/wiki/Level
- Cycle sizes after 20: 13,400 (to 154,000), 14,000 (to 168,000), 14,600 (to 182,600), then 15,000
  each; "It takes only 13,400 xp to gain the first skill point after maxing levels, incrementing by
  600 xp until reaching the maximum 15,000 for each subsequent skill point." -
  https://wiki.guildwars.com/wiki/Experience
- "after reaching Level 20, they are awarded for every 15,000 experience points gained." -
  https://wiki.guildwars.com/wiki/Skill_point
- Survivor title arithmetic: "You will earn 98 skill points over the course of maximizing this
  title, starting from character creation, without deaths along the way. Divided into 22 skill
  points for reaching the leveling cap threshold, and another 76 skill points to reach 1,337,500
  experience." "For survivors since character creation, the amount 1,337,500 will come 100xp short
  of the last experience bar to the 99th skill point." - https://wiki.guildwars.com/wiki/Survivor
- Survivor tiers (copied whole), "Experience gained between deaths": 1 Survivor 140,600; 2
  Indomitable Survivor 587,500; 3 Legendary Survivor 1,337,500. - https://wiki.guildwars.com/wiki/Survivor
- Upper bound: 4,294,967,294 (1.1). - https://wiki.guildwars.com/wiki/Experience

---

## 7. How the player sees it

- Experience bar: "The experience bar is a green bar that shows the percentage of experience needed
  until the next level. It also has the level of the character listed if the bar is long enough. If
  a player has reached the maximum level, 20, the bar instead indicates the character's progress
  towards their next skill point." - https://wiki.guildwars.com/wiki/User_interface ("Experience
  bar"; the page "Experience bar" redirects there)
- Level is also shown at the top of the Hero panel (default key H) and on the character selection
  screen. - https://wiki.guildwars.com/wiki/Level
- Level-up and skill-point-after-20 feedback: "a graphical golden light and sound indications will
  play." - https://wiki.guildwars.com/wiki/Level
- Floating numbers: "The numbers that float above characters' heads are now bigger, and use
  different animations to help distinguish between damage, healing, and experience." (25 October
  2006 update) - https://wiki.guildwars.com/wiki/Game_updates/20061025
- A talk-page report that with ~30 simultaneous kills "it didn't show any xp gain above my head ...
  and my xp bar didn't move" while the Hero panel showed the gain (talk page) -
  https://wiki.guildwars.com/wiki/Talk:Experience
- Chat: "/deaths displays the following message in your chat window: 'You have died <number>
  time[s] and have gained <number> experience since death.'" - https://wiki.guildwars.com/wiki/Special_command
- Hero panel "shows the greatest continuous amount of experience gained without dying." -
  https://wiki.guildwars.com/wiki/Survivor
- Unredeemed skill points are shown in the Hero panel. - https://wiki.guildwars.com/wiki/Skill_point
- Vanquish completion: "a message will appear to notify you of your success." -
  https://wiki.guildwars.com/wiki/Vanquisher
- Defender of Ascalon progress "is displayed on the Titles tab of the Hero panel after the character
  reaches level 12." - https://wiki.guildwars.com/wiki/Defender_of_Ascalon

---

## 8. Open points

Only what the wiki pages read did not settle.

1. **Sharing range.** The article says "nearby party members" and "nearby NPCs" without a distance.
   The only distance given is a talk-page answer, "within earshot range" (talk page). Tried:
   https://wiki.guildwars.com/wiki/Experience , https://wiki.guildwars.com/wiki/Talk:Experience ,
   https://wiki.guildwars.com/wiki/Party , https://wiki.guildwars.com/wiki/Talk:Party ,
   https://wiki.guildwars.com/wiki/Aggro , searches `index.php?search=` "experience range party",
   "earshot experience", "experience split party".
2. **"Under certain circumstances, nearby NPCs can also share."** Which circumstances is not
   stated. Tried: https://wiki.guildwars.com/wiki/Experience , https://wiki.guildwars.com/wiki/Ally ,
   https://wiki.guildwars.com/wiki/Henchman , https://wiki.guildwars.com/wiki/Hero , searches
   "allies share experience", "NPC share experience", "summon experience share".
3. **Exact rounding/division of a split** (e.g. 100 / 3). The wiki copies only the two-member
   column; the Talk:Hero example gives 33 for 100/3 and 67 for 200/3 - integers, truncation vs
   rounding not stated. Tried: https://wiki.guildwars.com/wiki/Experience ,
   https://wiki.guildwars.com/wiki/Talk:Experience , https://wiki.guildwars.com/wiki/Talk:Hero .
4. **Heroes' faster levelling.** The Experience page says heroes and summoned allies "seem to get
   increased experience gain" with the Devona example; no formula (the pet page states a 2x
   catch-up rule for pets only). Tried: https://wiki.guildwars.com/wiki/Hero ,
   https://wiki.guildwars.com/wiki/Talk:Hero , https://wiki.guildwars.com/wiki/Guide_to_Hero_Basics_and_Optimization .
5. **Whether a kill made by your pet or minion credits you when you have not otherwise aggroed.**
   The article lists "having a summoned ally attack that foe" as making you eligible; it says
   nothing about pets/minions specifically. Tried: https://wiki.guildwars.com/wiki/Experience ,
   https://wiki.guildwars.com/wiki/Animal_companion , https://wiki.guildwars.com/wiki/Minion ,
   https://wiki.guildwars.com/wiki/Talk:Experience .
6. **Hard mode mission rewards, Factions/Nightfall.** The Cooperative Mission page says rewards are
   doubled in hard mode but lists 1,000/2,000/3,000; recorded as found (4.2).
7. **Bounty doubling in hard mode.** Bounty page says "(in normal mode)"; Experience page does not.
   Recorded as found (5.4).
8. **Hard mode cap 300% (Kilroy page) vs 350% (Experience, Scroll, Effect stacking).** Recorded as
   found (5.1).
9. **Signet of Capture "250 XP for every level you have earned"** - whether "levels earned" is the
   current level or level minus 1 is not stated; the talk page gives 5,000 at level 20 (= 250 x 20).
   Tried: https://wiki.guildwars.com/wiki/Signet_of_Capture ,
   https://wiki.guildwars.com/wiki/Talk:Signet_of_Capture , https://wiki.guildwars.com/wiki/Elite_skill .
10. **Per-quest experience amounts.** Each of the game's quests has its own page with its reward;
    they were not collected (only the general rule and the named examples in 4.3). The source is
    each quest page, reachable from https://wiki.guildwars.com/wiki/Quest .
11. **The Zaishen Combat experience reward** has no amount in its table. Tried:
    https://wiki.guildwars.com/wiki/Zaishen_Challenge_Quest , https://wiki.guildwars.com/wiki/Zaishen_Combat .
12. Pages that do not exist under the names tried (no page, empty raw): "Experience scroll",
    "Experience scrolls", "Scroll of Heroic Insight" (the scroll is "Scroll of Hero's Insight"),
    "Scroll of the Deep Wisdom" (no such scroll; "Passage Scroll to the Deep" is a passage scroll),
    "Monster level", "Kill credit", "Summoned ally", "Floating text", "Hero experience", "Bonus
    experience", "Double experience", "Mission reward", "Nightfall bounty", "Zaishen Vanquishing"
    (the page is "Zaishen Vanquish"). Their content was found under the pages cited above.

---

## Appendix A. Zaishen Challenge Quest experience, every quest

Copied from the wiki tables (name, the Experience column, and the campaign column; gold, faction and coin columns omitted). "The listed rewards are those you will get when you do the quests once with all bonus objectives." - https://wiki.guildwars.com/wiki/Zaishen_Challenge_Quest

### A.1 Zaishen Bounty (66 quests) - https://wiki.guildwars.com/wiki/Zaishen_Challenge_Quest/Bounty

| Name | Experience | Campaign / Expansion |
|---|---|---|
| Admiral Kantoh | 1,000 | Nightfall |
| Arachni | 10,000 | Eye of the North |
| Arbor Earthcall | 1,000 | Factions |
| Baubao Wavewrath | 1,000 | Factions |
| Borrguus Blisterbark | 1,000 | Eye of the North |
| Charged Blackness | 10,000 | Core |
| Chung, the Attuned | 1,000 | Factions |
| Commander Wahli | 1,000 | Nightfall |
| Dragon Lich | 5,000 | Core |
| Droajam, Mage of the Sands | 1,000 | Nightfall |
| Duncan the Black | 15,000 | Eye of the North |
| Eldritch Ettin | 10,000 | Eye of the North |
| Fendi Nin | 10,000 | Eye of the North |
| Fenrir | 1,000 | Eye of the North |
| Forgewight | 10,000 | Eye of the North |
| Fozzy Yeoryios | 5,000 | Eye of the North |
| Fronis Irontoe | 1,000 | Eye of the North |
| Frostmaw the Kinslayer | 10,000 | Eye of the North |
| Ghial the Bone Dancer | 1,000 | Factions |
| Harn and Maxine Coldstone | 1,000 | Prophecies |
| Havok Soulwail | 10,000 | Eye of the North |
| Ilsundur, Lord of Fire | 10,000 | Eye of the North |
| Jarimiya the Unmerciful | 1,000 | Nightfall |
| Jedeh the Mighty | 1,000 | Nightfall |
| Joffs the Mitigator | 1,000 | Eye of the North |
| Justiciar Thommis | 10,000 | Eye of the North |
| Kanaxai | 15,000 | Factions |
| Kepkhet Marrowfeast | 1,000 | Prophecies |
| Khabuus | 10,000 | Eye of the North |
| Korshek the Immolated | 1,000 | Nightfall |
| Kunvie Firewing | 1,000 | Factions |
| Lord Jadoth | 15,000 | Nightfall |
| Lord Khobay | 10,000 | Core |
| Magmus | 10,000 | Eye of the North |
| Mohby Windbeak | 1,000 | Factions |
| Molotov Rocktail | 5,000 | Eye of the North |
| Mobrin, Lord of the Marsh | 5,000 | Eye of the North |
| Mungri Magicbox | 1,000 | Factions |
| Murakai, Lady of the Night | 10,000 | Eye of the North |
| Myish, Lady of the Lake | 1,000 | Eye of the North |
| Nulfastu, Earthbound | 5,000 | Eye of the North |
| Plague of Destruction | 10,000 | Eye of the North |
| Priest of Menzies | 5,000 | Core |
| Prismatic Ooze | 1,000 | Eye of the North |
| Pywatt the Swift | 1,000 | Eye of the North |
| Quansong Spiritspeak | 5,000 | Factions |
| Rand Stormweaver | 10,000 | Eye of the North |
| Remnant of Antiquities | 10,000 | Eye of the North |
| Rotscale | 5,000 | Prophecies |
| Royen Beastkeeper | 5,000 | Factions |
| Rragar Maneater | 10,000 | Eye of the North |
| Selvetarm | 10,000 | Eye of the North |
| Ssuns, Blessed of Dwayna | 1,000 | Factions |
| The Black Beast of Arrgh | 15,000 | Nightfall |
| The Darknesses | 10,000 | Prophecies |
| The Four Horsemen | 15,000 | Core |
| The Greater Darkness | 15,000 | Nightfall |
| The Iron Forgeman | 5,000 | Prophecies |
| The Stygian Lords | 10,000 | Nightfall |
| The Stygian Underlords | 5,000 | Nightfall |
| TPS Regulator Golem | 10,000 | Eye of the North |
| Urgoz | 15,000 | Factions |
| Vengeful Aatxe | 10,000 | Core |
| Verata | 1,000 | Prophecies |
| Z'him Monns | 10,000 | Eye of the North |
| Zoldark the Unholy | 10,000 | Eye of the North |

### A.2 Zaishen Mission (69 quests) - https://wiki.guildwars.com/wiki/Zaishen_Challenge_Quest/Mission

| Name | Experience | Campaign / Expansion |
|---|---|---|
| A Gate Too Far | 5,000 | Eye of the North |
| A Time for Heroes | 5,000 | Eye of the North |
| Abaddon's Gate | 5,000 | Nightfall |
| Abaddon's Mouth | 5,000 | Prophecies |
| Against the Charr | 3,000 | Eye of the North |
| Arborstone | 5,000 | Factions |
| Assault on the Stronghold | 5,000 | Eye of the North |
| Augury Rock | 3,000 | Prophecies |
| Aurora Glade | 3,000 | Prophecies |
| Blacktide Den | 1,000 | Nightfall |
| Blood Washes Blood | 3,000 | Eye of the North |
| Bloodstone Fen | 3,000 | Prophecies |
| Boreas Seabed | 5,000 | Factions |
| Borlis Pass | 1,000 | Prophecies |
| Chahbek Village | 1,000 | Nightfall |
| Consulate Docks | 1,000 | Nightfall |
| Curse of the Nornbear | 3,000 | Eye of the North |
| D'Alessio Seaboard | 3,000 | Prophecies |
| Dasha Vestibule | 5,000 | Nightfall |
| Destruction's Depths | 5,000 | Eye of the North |
| Divinity Coast | 3,000 | Prophecies |
| Dunes of Despair | 3,000 | Prophecies |
| Dzagonur Bastion | 5,000 | Nightfall |
| Elona Reach | 3,000 | Prophecies |
| Finding the Bloodstone | 3,000 | Eye of the North |
| Fort Ranik | 1,000 | Prophecies |
| G.O.L.E.M. | 5,000 | Eye of the North |
| Gate of Desolation | 5,000 | Nightfall |
| Gate of Madness | 5,000 | Nightfall |
| Gate of Pain | 5,000 | Nightfall |
| Gates of Kryta | 1,000 | Prophecies |
| Grand Court of Sebelkeh | 5,000 | Nightfall |
| Gyala Hatchery | 5,000 | Factions |
| Hell's Precipice | 5,000 | Prophecies |
| Ice Caves of Sorrow | 5,000 | Prophecies |
| Imperial Sanctum | 5,000 | Factions |
| Iron Mines of Moladune | 5,000 | Prophecies |
| Jennur's Horde | 5,000 | Nightfall |
| Jokanur Diggings | 1,000 | Nightfall |
| Kodonur Crossroads | 3,000 | Nightfall |
| Minister Cho's Estate | 1,000 | Factions |
| Moddok Crevice | 3,000 | Nightfall |
| Nahpui Quarter | 3,000 | Factions |
| Nolani Academy | 1,000 | Prophecies |
| Nundu Bay | 5,000 | Nightfall |
| Pogahn Passage | 5,000 | Nightfall |
| Raisu Palace | 5,000 | Factions |
| Rilohn Refuge | 3,000 | Nightfall |
| Ring of Fire | 5,000 | Prophecies |
| Riverside Province | 3,000 | Prophecies |
| Ruins of Morah | 5,000 | Nightfall |
| Ruins of Surmia | 1,000 | Prophecies |
| Sanctum Cay | 3,000 | Prophecies |
| Sunjiang District | 5,000 | Factions |
| Tahnnakai Temple | 3,000 | Factions |
| The Dragon's Lair | 3,000 | Prophecies |
| The Elusive Golemancer | 3,000 | Eye of the North |
| The Eternal Grove | 5,000 | Factions |
| The Frost Gate | 1,000 | Prophecies |
| The Great Northern Wall | 1,000 | Prophecies |
| The Wilds | 3,000 | Prophecies |
| Thirsty River | 3,000 | Prophecies |
| Thunderhead Keep | 5,000 | Prophecies |
| Tihark Orchard | 1,000 | Nightfall |
| Unwaking Waters | 5,000 | Factions |
| Venta Cemetery | 3,000 | Nightfall |
| Vizunah Square | 3,000 | Factions |
| Warband of Brothers | 3,000 | Eye of the North |
| Zen Daijun | 1,000 | Factions |

### A.3 Zaishen Vanquish (136 quests) - https://wiki.guildwars.com/wiki/Zaishen_Challenge_Quest/Vanquish

| Name | Experience | Campaign / Expansion |
|---|---|---|
| Jaya Bluffs | 10,000 | Factions |
| Holdings of Chokhin | 10,000 | Nightfall |
| Ice Cliff Chasms | 10,000 | Eye of the North |
| Griffon's Mouth | 5,000 | Prophecies |
| Kinya Province | 5,000 | Factions |
| Issnur Isles | 10,000 | Nightfall |
| Jaga Moraine | 15,000 | Eye of the North |
| Ice Floe | 10,000 | Prophecies |
| Maishang Hills | 10,000 | Factions |
| Jahai Bluffs | 15,000 | Nightfall |
| Riven Earth | 15,000 | Eye of the North |
| Icedome | 15,000 | Prophecies |
| Minister Cho's Estate | 5,000 | Factions |
| Mehtani Keys | 10,000 | Nightfall |
| Sacnoth Valley | 15,000 | Eye of the North |
| Iron Horse Mine | 10,000 | Prophecies |
| Morostav Trail | 15,000 | Factions |
| Plains of Jarin | 10,000 | Nightfall |
| Sparkfly Swamp | 15,000 | Eye of the North |
| Kessex Peak | 10,000 | Prophecies |
| Mourning Veil Falls | 10,000 | Factions |
| The Alkali Pan | 15,000 | Nightfall |
| Varajar Fells | 15,000 | Eye of the North |
| Lornar's Pass | 15,000 | Prophecies |
| Pongmei Valley | 10,000 | Factions |
| The Floodplain of Mahnkelon | 10,000 | Nightfall |
| Verdant Cascades | 10,000 | Eye of the North |
| Majesty's Rest | 10,000 | Prophecies |
| Raisu Palace | 10,000 | Factions |
| The Hidden City of Ahdashim | 10,000 | Nightfall |
| Rhea's Crater | 10,000 | Factions |
| Mamnoon Lagoon | 5,000 | Prophecies |
| Shadow's Passage | 5,000 | Factions |
| The Mirror of Lyss | 10,000 | Nightfall |
| Saoshang Trail | 5,000 | Factions |
| Nebo Terrace | 10,000 | Prophecies |
| Shenzun Tunnels | 10,000 | Factions |
| The Ruptured Heart | 10,000 | Nightfall |
| Salt Flats | 10,000 | Prophecies |
| North Kryta Province | 10,000 | Prophecies |
| Silent Surf | 10,000 | Factions |
| The Shattered Ravines | 15,000 | Nightfall |
| Scoundrel's Rise | 5,000 | Prophecies |
| Old Ascalon | 10,000 | Prophecies |
| Sunjiang District | 10,000 | Factions |
| The Sulfurous Wastes | 15,000 | Nightfall |
| Magus Stones | 15,000 | Eye of the North |
| Perdition Rock | 15,000 | Prophecies |
| Sunqua Vale | 5,000 | Factions |
| Turai's Procession | 15,000 | Nightfall |
| Norrhart Domains | 10,000 | Eye of the North |
| Pockmark Flats | 5,000 | Prophecies |
| Tahnnakai Temple | 10,000 | Factions |
| Vehjin Mines | 10,000 | Nightfall |
| Poisoned Outcrops | 15,000 | Nightfall |
| Prophet's Path | 15,000 | Prophecies |
| The Eternal Grove | 10,000 | Factions |
| Tasca's Demise | 5,000 | Prophecies |
| Resplendent Makuun | 10,000 | Nightfall |
| Reed Bog | 5,000 | Prophecies |
| Unwaking Waters | 10,000 | Factions |
| Stingray Strand | 10,000 | Prophecies |
| Sunward Marches | 10,000 | Nightfall |
| Regent Valley | 5,000 | Prophecies |
| Wajjun Bazaar | 10,000 | Factions |
| Yatendi Canyons | 10,000 | Nightfall |
| Twin Serpent Lakes | 10,000 | Prophecies |
| Sage Lands | 10,000 | Prophecies |
| Xaquang Skyway | 10,000 | Factions |
| Zahlon Reach | 5,000 | Nightfall |
| Tangle Root | 10,000 | Prophecies |
| Silverwood | 10,000 | Prophecies |
| Zen Daijun | 10,000 | Factions |
| The Arid Sea | 10,000 | Prophecies |
| Nahpui Quarter | 10,000 | Factions |
| Skyward Reach | 10,000 | Prophecies |
| The Scar | 15,000 | Prophecies |
| The Black Curtain | 10,000 | Prophecies |
| Panjiang Peninsula | 10,000 | Factions |
| Snake Dance | 15,000 | Prophecies |
| Traveler's Vale | 10,000 | Prophecies |
| The Breach | 10,000 | Prophecies |
| Lahtenda Bog | 15,000 | Nightfall |
| Spearhead Peak | 10,000 | Prophecies |
| Mount Qinkai | 10,000 | Factions |
| Marga Coast | 15,000 | Nightfall |
| Melandru's Hope | 10,000 | Factions |
| The Falls | 15,000 | Prophecies |
| Joko's Domain | 15,000 | Nightfall |
| Vulture Drifts | 10,000 | Prophecies |
| Wilderness of Bahdza | 10,000 | Nightfall |
| Talmark Wilderness | 10,000 | Prophecies |
| Vehtendi Valley | 10,000 | Nightfall |
| Talus Chute | 15,000 | Prophecies |
| Mineral Springs | 15,000 | Prophecies |
| Anvil Rock | 10,000 | Prophecies |
| Arborstone | 10,000 | Factions |
| Witman's Folly | 10,000 | Prophecies |
| Arkjok Ward | 10,000 | Nightfall |
| Ascalon Foothills | 5,000 | Prophecies |
| Bahdok Caverns | 10,000 | Nightfall |
| Cursed Lands | 5,000 | Prophecies |
| Alcazia Tangle | 10,000 | Eye of the North |
| Archipelagos | 10,000 | Factions |
| Eastern Frontier | 10,000 | Prophecies |
| Dejarin Estate | 10,000 | Nightfall |
| Watchtower Coast | 5,000 | Prophecies |
| Arbor Bay | 15,000 | Eye of the North |
| Barbarous Shore | 10,000 | Nightfall |
| Deldrimor Bowl | 10,000 | Prophecies |
| Boreas Seabed | 10,000 | Factions |
| Cliffs of Dohjok | 5,000 | Nightfall |
| Diessa Lowlands | 10,000 | Prophecies |
| Bukdek Byway | 10,000 | Factions |
| Bjora Marches | 10,000 | Eye of the North |
| Crystal Overlook | 10,000 | Nightfall |
| Diviner's Ascent | 5,000 | Prophecies |
| Dalada Uplands | 15,000 | Eye of the North |
| Drazach Thicket | 10,000 | Factions |
| Fahranur, the First City | 5,000 | Nightfall |
| Dragon's Gullet | 15,000 | Prophecies |
| Ferndale | 15,000 | Factions |
| Forum Highlands | 10,000 | Nightfall |
| Dreadnought's Drift | 15,000 | Prophecies |
| Drakkar Lake | 15,000 | Eye of the North |
| Dry Top | 5,000 | Prophecies |
| Tears of the Fallen | 5,000 | Prophecies |
| Gyala Hatchery | 10,000 | Factions |
| Ettin's Back | 5,000 | Prophecies |
| Gandara, the Moon Fortress | 5,000 | Nightfall |
| Grothmar Wardowns | 10,000 | Eye of the North |
| Flame Temple Corridor | 5,000 | Prophecies |
| Haiju Lagoon | 10,000 | Factions |
| Frozen Forest | 10,000 | Prophecies |
| Garden of Seborhin | 10,000 | Nightfall |
| Grenth's Footprint | 10,000 | Prophecies |
