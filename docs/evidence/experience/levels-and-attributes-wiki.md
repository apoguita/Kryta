# Levels and attributes - what the official wiki says

Research only. Source: the official Guild Wars wiki, https://wiki.guildwars.com, read as raw wikitext
(`index.php?title=<page>&action=raw`) on 2026-12-04. Every fact below cites the page it came from.
Tables are copied whole, row for row. Where a page renders a table from a template, the template's
formula is given and the values it produces are marked "computed from the template".

Experience itself (XP per level, XP from kills, quests and other sources) is not covered here: see
`docs/evidence/experience/wiki.md`. Where the Level page's table carries XP columns they are copied
because they are part of the table, not as the XP reference.

Page short names used below:

| short | URL |
|---|---|
| Level | https://wiki.guildwars.com/wiki/Level |
| Attribute | https://wiki.guildwars.com/wiki/Attribute |
| Attribute point | https://wiki.guildwars.com/wiki/Attribute_point |
| Primary attribute | https://wiki.guildwars.com/wiki/Primary_attribute |
| Secondary attribute | https://wiki.guildwars.com/wiki/Secondary_attribute |
| Rune | https://wiki.guildwars.com/wiki/Rune |
| Attribute bonus | https://wiki.guildwars.com/wiki/Attribute_bonus |
| Of Attribute | https://wiki.guildwars.com/wiki/Of_Attribute |
| Of Mastery | https://wiki.guildwars.com/wiki/Of_Mastery |
| Of the (Profession) | https://wiki.guildwars.com/wiki/Of_the_(Profession) |
| Inscription | https://wiki.guildwars.com/wiki/Inscription |
| Requirement | https://wiki.guildwars.com/wiki/Requirement |
| Damage calculation | https://wiki.guildwars.com/wiki/Damage_calculation |
| Template:Skill progression | https://wiki.guildwars.com/wiki/Template:Skill_progression |
| Template:Skill progression limit | https://wiki.guildwars.com/wiki/Template:Skill_progression_limit |
| Template:Gr | https://wiki.guildwars.com/wiki/Template:Gr |
| Template:Gr2 | https://wiki.guildwars.com/wiki/Template:Gr2 |
| Skills and Attributes Panel | https://wiki.guildwars.com/wiki/Skills_and_Attributes_Panel |
| Hero panel | https://wiki.guildwars.com/wiki/Hero_panel |
| User interface | https://wiki.guildwars.com/wiki/User_interface |
| Profession | https://wiki.guildwars.com/wiki/Profession |
| Profession changer | https://wiki.guildwars.com/wiki/Profession_changer |
| Template | https://wiki.guildwars.com/wiki/Template |
| Attribute Refunds | https://wiki.guildwars.com/wiki/Attribute_Refunds |
| GU 2005-09-07 | https://wiki.guildwars.com/wiki/Game_updates/20050907 |
| GU 2006-10-25 | https://wiki.guildwars.com/wiki/Game_updates/20061025 |
| Health | https://wiki.guildwars.com/wiki/Health |
| Energy | https://wiki.guildwars.com/wiki/Energy |
| Creature | https://wiki.guildwars.com/wiki/Creature |
| Hard mode | https://wiki.guildwars.com/wiki/Hard_mode |
| Skill point | https://wiki.guildwars.com/wiki/Skill_point |
| PvP-only character | https://wiki.guildwars.com/wiki/PvP-only_character |
| Roleplaying character | https://wiki.guildwars.com/wiki/Roleplaying_character |
| Pre-Searing | https://wiki.guildwars.com/wiki/Ascalon_(pre-Searing) |
| Journey to the North | https://wiki.guildwars.com/wiki/Journey_to_the_North |
| Hero | https://wiki.guildwars.com/wiki/Hero |
| Mercenary Hero | https://wiki.guildwars.com/wiki/Mercenary_Hero |
| Breakpoint | https://wiki.guildwars.com/wiki/Breakpoint |
| Title skill | https://wiki.guildwars.com/wiki/Title_skill |
| Game mechanics | https://wiki.guildwars.com/wiki/Game_mechanics |
| Character | https://wiki.guildwars.com/wiki/Character |

---

## 1. Level

### 1.1 What level is, the cap

- "Level is a numerical indicator of how powerful a creature, player character or non-player
  character (NPC), is. All roleplaying characters begin at level 1 and, through the acquisition of
  experience points, can gradually gain levels up to a maximum level of 20." (Level)
- After 20: "they can still accumulate experience points through normal means but will no longer
  "level up" ... Instead, they will gain one skill point for every level cycle" (Level). Same on
  Game mechanics: "The maximum character level is 20 ... Beyond level 20, experience gained will only
  serve in obtaining additional skill points." (Game mechanics)
- "PvP-only characters are level 20 by default." (Level)
- "NPCs can spawn at a higher or lower level, ranging from 0 to 42. Much like player characters, NPCs
  can gain experience and level up, but not higher than 20." (Level)
- Footnote 5 of the Level table: "An experience level cap of 20 is imposed on any entity. NPCs,
  however, may have a set level as they spawn that is higher than this." (Level)
- Footnote 8: "There are no NPCs in the game with an odd level higher than 33." (Level)
- "When a creature levels up or gains a skill point through experience, a graphical golden light and
  sound indications will play." (Level)

### 1.2 What level affects

- "The level increases the base health, the number of available attribute points (for a player
  character) and the damage multiplier of armor-respecting skills." (Level)
- "A character's base health, damage multiplier, experience total, experience needed to next level,
  and character's base attribute points are directly linked to their current level." (Level)
- "For most NPCs their base health, hard mode bonus health, armor, damage multiplier, and experience
  needed to next level (in cases where the NPC is lower than level 20) are also directly linked to
  their current level. Exceptions to this are spirits, bosses, and boss-like foes." (Level)
- "The base damage multiplier increases by about 5.3% for each level." (Level)
- Player armor is not level-driven on the Level page; the "NPC base armor" column is for NPCs. Creature
  armor formula: "3 * creature level + armor bonus" with armor bonus by profession W 20, R 10, Mo 0,
  N 0, Me 0, E 0, A 10, Rt 0, P 20, D 10; "Most warrior creatures have an additional 20 armor against
  physical damage and most ranger creatures have an additional 30 against elemental damage." (Creature)
- Creature health: "Most creatures' maximum health follows the simple formula level*20+80. In Hard
  mode, foes have an extra 20 health for each level above 20. Unlike Dervish players, NPC Dervishes in
  PvE do not have an additional 25 health." (Creature)
- Hero armor: "set at an armor rating suitable for the hero's level and automatically increases in
  armor rating as the hero levels up." (Hero)
- Level also enters the weapon attribute threshold and critical-hit chance (section 5.3) and the skill
  damage multiplier (section 5.4). (Damage calculation)
- XP from foes depends on "The character's level relative to that of the foe killed" - see
  `docs/evidence/experience/wiki.md` (source page https://wiki.guildwars.com/wiki/Experience).

### 1.3 The Level table, whole (Level)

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

Footnotes, verbatim (Level):

1. "Two exceptions to this are martial weapons, which also incorporate a weapon-specific multiplier,
   and armor-ignoring effects, which always use a multiplier of 1. This multiplier applies for a level
   20 target."
2. "For each new level, you would need an additional (2,000 + 600[X - 1]) experience points, where X is
   your current level."
3. "At any given level, a character will have between (2,000[X - 1] + 300[X - 1][X - 2]) and
   (2,000X + 300X[X - 1] - 1) experience points."
4. "In Pre-Searing, most level 1 foes have a lower 80 health instead. Exception to this are River Skale
   with 70 and Bandit Firestarters with 100"
5. "An experience level cap of 20 is imposed on any entity. NPCs, however, may have a set level as they
   spawn that is higher than this."
6. "Total Attribute points by level 20 without attribute point quests."
7. "Each further cycle consists of 15,000 experience points."
8. "There are no NPCs in the game with an odd level higher than 33."

(Footnotes 2 and 3 are attached in the page to the "Total XP" and "Additional XP needed" headers in
the order shown; the text of 2 describes the additional amount and 3 the total range. Copied as the
page has them. XP detail belongs to `docs/evidence/experience/wiki.md`.)

### 1.4 What each level-up gives

- Health: "Roleplaying characters start at level 1 with 100 health. This increases at 20 health per
  level up to a maximum of 480 health at level 20." (Health)
- Attribute points: 5 per level for levels 2-10, 10 per level for 11-15, 15 per level for 16-20; full
  table in section 2.1. (Attribute point)
- Skill point: "One skill point each time a character levels up; after reaching Level 20, they are
  awarded for every 15,000 experience points gained." (Skill point)
- Skill points also come from cooperative missions, Star of Transference, and listed quests; the
  quest list per campaign is on Skill point (18 for Prophecies characters, 19 for Factions, 17 for
  Nightfall). (Skill point)
- "After leveling up, a new on-screen button provides a visual reminder to spend your new attribute
  points." (GU 2005-09-07)
- Heroes: "Heroes gain attribute points at the same rate as a player character, except they receive 15
  additional points at level 10 and at level 15." (Hero)

### 1.5 Health beyond level

"This total can be modified by equipment, runes, insignias, consumables, Morale Boosts, Death Penalty,
and skills. With maximum runes and insignias an additional 130 health can be gained, making the maximum
health for all professions other than Dervish 610; Dervish basic armor includes a 25 health bonus,
making the maximum 635. ... In hard mode, foes have 20 additional maximum health for every level above
20." "Major and superior attribute runes, and Deep Wound decrease maximum health." (Health)

### 1.6 Energy is not level-driven

"All professions, regardless of level, have an innate capacity of 20 energy, and 2 pips of energy
regeneration. This is increased by armor, weapons, and in the case of elementalists, attributes."
(Energy)

### 1.7 PvP-only characters

- "Once created, the character starts in the Great Temple of Balthazar at level 20 with a pre-made
  build." (PvP-only character)
- "they begin at the highest level and can compete in any PvP missions and arenas." "they do not need
  to buy equipment, level up, do attribute quests, or earn skills." (PvP-only character)
- "PvP-only characters can earn skill points, but their only means of spending them is when crafting
  Envoy weapons." (Skill point)
- Roleplaying characters "are created "from scratch" at level 1". (Roleplaying character)

### 1.8 Pre-Searing

- "Characters cannot ascend in pre-Searing. It is also not possible to get the last 30 attribute points
  there." (Pre-Searing)
- "The highest level of non-quest related foes is 10. If the character is above level 16, only four
  ways to earn experience still exist: quest rewards, death leveling, (since the March 3rd, 2011
  update) killing foes which spawn during the daily vanguard quests, and (since the April 1st, 2026
  update) killing foes in the Forsaken Tunnels in Reforged mode." "your character will earn the
  Defender of Ascalon title if they reach level 20 here." (Pre-Searing)
- Level 1 foes in pre-Searing have 80 health (Level footnote 4, above).
- So level 20 is reachable in pre-Searing; the level cap is the same 20. (Pre-Searing, Level)

### 1.9 Level shown for foes and players

- Player: "To check a character's current level, see the Experience bar or open the Hero panel (default
  key "H"). Your characters levels can also be seen at the Character selection screen." (Level)
- Hero panel: "Level shows your character's level." (Hero panel)
- Experience bar: "a green bar that shows the percentage of experience needed until the next level. It
  also has the level of the character listed if the bar is long enough. If a player has reached the
  maximum level, 20, the bar instead indicates the character's progress towards their next skill
  point." (User interface)
- Target display (foes and any creature): "If targeting a creature, it will also show sometimes
  profession(s) and always level of the target before the name". (User interface)

### 1.10 Foes above 20, hard mode levels

Highest NPC levels (Level, Trivia): normal-mode foes 34 (Alpha Tyrannus); hard-mode foes 42 (Armageddon
Lords, Arms of the Titans, Fists of the Titans); non-festival allies 30 (Captain Greywind, Evennia, King
Adelbern); festival allies 40 (KT29-Moahawk, April Fools' Day 2011).

Hard mode: "Every level gained translates to 20 more health and roughly 5% more skill damage"; "They do
not gain an armor rating bonus for their increased level: Foes that are below level 20 in normal mode
will have a base armor of 60 in hard mode. Foes that are above level 20 in normal mode will have the
same armor in both modes."; "Have 20 more maximum health for every level above 20, in addition to the
health bonus mentioned above."; "Have higher attributes." Hard mode is available to "every level 20
character on the same account". (Hard mode)

NPC levels in hard mode, "generally conform to the pattern below; however, there are a number of
exceptions. Charmable animal levels are not affected by hard mode." (Hard mode)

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

### 1.11 Eye of the North under level 20

"Journey to the North": "While in Eye of the North, you'll be treated as a level 20 character; however,
you will be unable to modify your attribute levels." It "grants characters a base health of 480 and
bonuses to their attributes, and replaces their current armor rating with the max armor rating for
that profession until they reach level 20." It "sets one attribute to rank 12 and three additional
attributes to rank 9 ... places 12 ranks in the attribute of the weapon the character is wielding, 9
ranks in that character's primary attribute, 9 ranks based on the attribute of the focus or shield the
character had equipped (if applicable), and 9 ranks based on the skills on the character's skill bar
until the character has three attributes with 9 ranks in them." "If the attribute of the weapon the
character is wielding isn't available to that character, no attribute will be set to 12 and instead you
will get four attributes with 9 ranks in each." "Upon reaching level 20, this buff goes away the next
time that character enters a new zone." Runes that boost attributes have no effect, "including any
potential penalty such as the -75 health for a superior rune"; attribute-boosting skills have no
effect; "Weakness does not reduce your attributes when you are buffed by this."; "You still gain
experience as if you were your actual, lower level."; "Summoning Stones use your actual level."
(Journey to the North)

---

## 2. Attribute points

### 2.1 Points per level (Attribute point, "Level progression")

"Attribute points increase each time you go up a level in PvE." (Attribute point)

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

(The Level table's last column agrees, level for level. Level 0 is listed there with 0.)

Heroes: same rate "except they receive 15 additional points at level 10 and at level 15." (Hero)
Level 20 heroes, including mercenaries, "Start out with 200 attribute points." (Mercenary Hero)

### 2.2 The 30 quest points, the 200 total

- "The maximum is a total of 200 after reaching level 20 and completing both of the quests that reward
  15 attribute points each." (Attribute point)
- "Each campaign has two special quests (sometimes referred to as attribute quests) that each reward a
  character with 15 additional attribute points beyond those awarded by reaching level 20. These 30
  points are included in the 200 point total given above. These quests, limited to characters native
  to the campaign, are listed below (the quest giver is listed in parentheses):" (Attribute point)

| Prophecies | Factions | Nightfall |
|---|---|---|
| Forgotten Wisdom (Sariss Yassith) | Lost Treasure (Raitahn Nem) | Rising in the Ranks: Master Sergeant (Runduk) |
| The Hero's Challenge (Vanyi) | An Unwelcome Guest (Zunraa) | Rising in the Ranks: First Spear (Runduk) |

- Each quest page lists "15 Attribute Points" as its reward:
  https://wiki.guildwars.com/wiki/Forgotten_Wisdom, https://wiki.guildwars.com/wiki/The_Hero%27s_Challenge,
  https://wiki.guildwars.com/wiki/Lost_Treasure, https://wiki.guildwars.com/wiki/An_Unwelcome_Guest,
  https://wiki.guildwars.com/wiki/Rising_in_the_Ranks:_Master_Sergeant,
  https://wiki.guildwars.com/wiki/Rising_in_the_Ranks:_First_Spear. These six are exactly the members
  of https://wiki.guildwars.com/wiki/Category:Rewards_attribute_points.
- Lost Treasure / An Unwelcome Guest: "Completion of these quests is necessary to gain the full 200
  attribute points for your character." (Lost Treasure, An Unwelcome Guest)
- The Nightfall two are tied to Sunspear rank: "Once you have earned enough Sunspear promotion points to
  gain the rank of a Sunspear Master Sergeant, you will earn 15 additional attribute points" / "... the
  rank of a First Spear you will earn 15 additional attribute points". (Rising in the Ranks pages)
- The Hero's Challenge requires completing the Augury Rock mission and having changed secondary
  profession at least once (via a profession changer and manual switching, or a "<Profession>'s Path"
  quest). (The Hero's Challenge)
- Not obtainable in pre-Searing (section 1.8).
- PvP-only characters: they "do not need to ... do attribute quests" (PvP-only character). See open
  point 8.1 for the explicit 200 figure.

### 2.3 Refunding / reallocating

- "In an outpost or town, attribute points can be freely re-assigned at any time. Outside of an
  outpost or town, you can assign any unused points (except during PvP matches), but you cannot lower
  the rank for any attribute." (Attribute point)
- "Prior to the September 26, 2013 update, you could assign any unused points to increase the rank for
  one or more attributes during PvP matches." (Attribute point, Trivia)
- "As a character attains a new level they also gain additional attribute points that they can
  distribute and redistribute at will, as long as they are in a town or outpost." (Game mechanics)
- Skills and Attributes Panel: "Customization can only occur in outposts and towns." (Skills and
  Attributes Panel). Note the Attribute point page allows spending unused points outside towns; the
  panel page states customization only in towns - recorded as written.
- History: before 2005-09-07 there were "Attribute Refunds": "Spending one refund allowed you to lower
  one attribute by one rank; increasing an attribute was still free. One refund was gained for each 250
  experience gained, and per mission completed (even after the first time). You could have a maximum
  of 24 attribute refunds at any time. Unlike today, you could redistribute your attribute points
  anywhere, even in explorable areas and missions, if you had refunds." (Attribute Refunds) The update
  note: "The concept of Attribute Refund Points has been removed from the game. You can now refund and
  reassign your attribute points as much as you like, whenever you are in a town or outpost."
  (GU 2005-09-07)

---

## 3. Attribute ranks

### 3.1 Cost per rank (Attribute point, "Points required to increase rank")

"Attribute rank 12 is the highest rank obtainable by spending points. You can exceed this only with
+attribute items." (Attribute point)

| Attribute rank | Cost | Total |
|---|---|---|
| 1 | 1 | 1 |
| 2 | 2 | 3 |
| 3 | 3 | 6 |
| 4 | 4 | 10 |
| 5 | 5 | 15 |
| 6 | 6 | 21 |
| 7 | 7 | 28 |
| 8 | 9 | 37 |
| 9 | 11 | 48 |
| 10 | 13 | 61 |
| 11 | 16 | 77 |
| 12 | 20 | 97 |

"Attribute rank: The rank of the attribute. Attribute point cost: The cost in attribute points to raise
the attribute by one rank from the previous rank. Total attribute points spent: The total cost of
attribute points used to reach this attribute rank." (Attribute point)

"An attribute can be raised to a maximum of 12 by spending progressively increasing numbers of
attribute points. Attribute points are the only way to permanently increase a secondary profession's
attribute." (Attribute) "Unmodified attribute ranks cannot be raised above twelve or lowered below
zero." (Skills and Attributes Panel)

### 3.2 Allocations possible with 200 (Attribute point, "Points required to reach each rank")

| Attribute rank | Cost | Number of attributes | Points remaining | Notes |
|---|---|---|---|---|
| 12 | 97 | 2 | 6 = 200 - (97 * 2) | |
| 11 | 77 | 2 | 46 = 200 - (77 * 2) | Allows raising a third attribute to rank 8 |
| 10 | 61 | 3 | 17 = 200 - (61 * 3) | |
| 9 | 48 | 4 | 8 = 200 - (48 * 4) | |
| 8 | 37 | 5 | 15 = 200 - (37 * 5) | Leaves room to raise one of the five attributes to 9. |
| 7 | 28 | 7 | 4 = 200 - (28 * 7) | Most profession combinations include only 7 attributes. |
| 6 | 21 | 9 | 11 = 200 - (21 * 9) | W/E and E/W combinations have 9 attributes. |

Point distributions compared (Attribute point):

| Point distribution strategy | Attribute ranks | Remaining points |
|---|---|---|
| Two maxed attributes | 12 + 12 + 3 | 0 |
| One maxed, two high | 12 + 9 + 9 | 7 |
| One maxed, two high v.2 | 12 + 10 + 8 | 5 |
| One maxed, one high, one medium | 12 + 11 + 6 | 5 |
| One maxed, three high | 12 + 8 + 8 + 7 | 1 |
| Three high attributes | 11 + 10 + 10 | 1 |
| Four high attributes v.1 | 9 + 9 + 9 + 9 | 8 |
| Four high attributes v.2 | 11 + 9 + 8 + 8 | 1 |

### 3.3 Runes (above 12)

- "Each attribute has a corresponding rune that can be used to add an attribute-increasing suffix to
  armor. Runes add 1-3 ranks to an attribute, though the 2 and 3 rank runes come with a cost in maximum
  health. Only the most powerful rune on the character is considered for each attribute - the bonuses
  do not stack, but the health penalties do. As runes are restricted to the armor of their profession,
  only a character's primary profession attributes can be boosted in this manner." (Attribute)
- Rune stats (Rune, "List of armor runes", profession-specific rows):

| Name | Rarity | Stats |
|---|---|---|
| <Profession> Rune of Minor <Attribute> | Minor / Blue | <Attribute> +1 (Non-stacking) |
| <Profession> Rune of Major <Attribute> | Major / Purple | <Attribute> +2 (Non-stacking), Health -35 |
| <Profession> Rune of Superior <Attribute> | Superior / Gold | <Attribute> +3 (Non-stacking), Health -75 |

- "Two Superior Communing runes would reduce the player's health by 150, whilst only providing +3
  Communing." "Attribute-enhancing runes stack with bonuses from headpieces but not with each other."
  "Runes are not included when a skill template is pinged, so the attributes are shown at their base
  level." (Rune)
- Secondary profession: "a character cannot use runes from their secondary profession, so their
  secondary attributes cannot normally increase beyond a rank of 12." (Profession)

### 3.4 Headgear +1

- "An attribute bonus is an armor function that provides an attribute +1 bonus. This bonus is only
  available on headgear. It is available on armor from all campaigns." It is "Inherent" ("Attribute
  +1") and "cannot salvaged or replaced". (Attribute bonus)
- "some headgear, labelled "item's attribute +1 (Stacking)", has a bonus of +1 to the attribute of
  whichever attribute rune is applied to them, or no attribute bonus if the headgear has no rune or a
  non-attribute rune. All hero and Eye of the North headgear possesses this bonus." (Attribute bonus)
  Same on Attribute: "Hero headgear, Eye of the North common headgear and the headgear offered by
  Professor Yakkington in pre-Searing will add to the attribute of whatever rune is applied to it, and
  will add nothing without a rune." (Attribute)
- Headgear is of the primary profession's armor, so the +1 is on a primary-profession attribute
  (Attribute: "Headgear can also provide a +1 bonus to one of its profession's attributes.").

### 3.5 Weapon / offhand chance mods

- Attribute, "Chance of increase": "Weapons can have upgrade components which give a chance to use a
  skill at a higher attribute rank each time a skill is used." "Master of My Domain" inscription or
  inherent mod: "Item's attribute +1 (Chance: 10...20%)"; "of <Attribute>" suffixes: "Attribute +1
  (10...20% chance while using skills)"; Staff Wrapping of Mastery: "Item's attribute +1 (10...20%
  chance while using skills)". (Attribute)
- "Master of My Domain" attaches to focus items or shields: "Item's attribute +1 (Chance: 10...20%)";
  "The benefit is only applied to the skill being used". (Inscription)
- Of Attribute: "a 10-20% chance of increasing a specific attribute by one when calculating the strength
  of a skill that is linked to that attribute. This bonus does not affect the inherent effects of the
  attribute in question, only the value of the "green" numbers in a skill's description." "The +1 bonus
  only applies to the skill being used; it will not boost the wielder's attribute for any other
  purposes. Specifically, it cannot raise the attribute to meet requirements and it will not raise any
  secondary effects of attributes (like Divine Favor's healing)." Versions for staves exist for all Mo,
  N, Me, E and Rt attributes "except for Soul Reaping, Fast Casting and Energy Storage". "Attribute
  increase from Of Attribute dagger handles have separate chances to trigger on multi-hits from Dual
  Attack skills." (Of Attribute)
- Of Mastery: "grants a 10-20% chance of increasing a specific attribute by one when calculating the
  strength of skills. The attribute affected by this bonus is the one that corresponds to the
  requirement of the weapon". Provided by Staff Wrapping; same restrictions as Of Attribute. (Of Mastery)
- The bonus of "Aptitude not Attitude", "Forget Me Not" and "Master of My Domain" "are affected by the
  requirement of the weapon it is on." (Requirement)
- Of the (Profession) (PvE only, rare weapons): "<Attribute>: 4...5 (if your rank is lower. No effect in
  PvP.)" - sets a primary attribute to 4 or 5 for any wielder; "Adding attribute points is still
  limited to the primary profession having that attribute, who will get the higher value between that
  of the mod and that determined by normal effects."; "Effects like Heroic Refrain will not increase it
  nor will Weakness, Wail of Doom or Atrophy reduce it, but items that grant a 10-20% chance of adding +1
  to a primary attribute still function normally, which enables reaching 6." Its effect per profession
  at rank 4-5 is tabled on that page. (Of the (Profession))

### 3.6 Caps

- "Attributes are capped at rank 20, the maximum that can be reached through runes and skill effects;
  however, items that offer a 20% chance of boosting skills by +1 can temporarily bypass this cap."
  (Attribute)
- Of Attribute, Of Mastery and "Master of My Domain" are "the only way to temporarily exceed the hard
  cap of 20 in attribute rank, while using skills." (Of Attribute)
- "Attributes cannot be reduced below 0." (Attribute)
- Points cap at 12, rune at +3, headgear +1: rank 16 from equipment on a primary-profession attribute
  is what these figures give; the wiki states the per-item numbers, not a single "16" sentence (see
  open point 8.3).

### 3.7 Temporary increases (Attribute, "Temporary increase")

Skills:
- R Trapper's Focus (preparation): +0...4 to Wilderness Survival for 12...36 seconds
- N Awaken the Blood (enchantment): +2 to Blood Magic and Curses for 20...44 seconds
- N Aura of the Lich (enchantment): +1 to Death Magic for 5...45 seconds
- E Armor of Frost (enchantment): +1 to Water Magic
- E Elemental Attunement (enchantment): +2 to all elemental attributes for 25...60 seconds
- E Glyph of Elemental Power (glyph): +2 to all elemental attributes for the next 10 spells for 25 seconds
- E Glyph of Energy (glyph): +1...2 to all elemental attributes for the next 1...3 spells
- E Master of Magic (enchantment): All elemental attributes set to 8...14 for 1...61 seconds
- Rt Ritual Lord (skill): +2...4 to all ritualist attributes for 5...35 seconds for one skill

Skills (PvE only): R Expert's Dexterity (stance): +2 to Marksmanship for 1...20 seconds; N Masochism
(enchantment): +2 to Death Magic and Soul Reaping for 10...40 seconds.

Skills (PvP only): R Expert's Dexterity (stance): +1 to Marksmanship for 1...20 seconds.

PvE only skills: A Shadow Theft: +1...5 to all attributes (except attributes provided by attribute
blessings or Seven Weapons Stance); E Elemental Lord (enchantment): +1 to all elemental attributes for
40...60 seconds; P Heroic Refrain (echo): +1...3 to all attributes (same exception), target any ally;
W Seven Weapons Stance (stance): +1...15 to all seven martial weapon mastery attributes, regardless of
active secondary profession.

(The "x...y" values are the wiki's {{gr}} green ranges: rank 0 ... rank 15; the template also prints
the rank 12 value between them - see section 5.1.)

PvE-only effects: attribute blessings from avatars of the gods ("All attribute blessings cost 150 gold
and last 20 minutes or until you zone. In Prophecies, the avatars do not offer blessings that include
attribute bonuses."). Primary-attribute +1 blessings: Warrior of Balthazar, Ranger of Melandru, Monk of
Dwayna, Necromancer of Grenth, Mesmer of Lyssa, Disciple of Energy, Assassin of Lyssa, Ritualist of
Grenth, Paragon of Leadership, Dervish of the Mystic - "can increase a certain primary attribute by 1,
even if your character's primary profession does not correspond to that blessing's profession."
(Primary attribute)

Consumables: "Five consumables increase all attributes by one, one consumable increases all attributes
by two (except attributes provided by attribute blessings or Seven Weapons Stance ...)": Golden Egg (30
minutes), Candy Corn (30 minutes), Empowering Feast (+2, 30 minutes, has other effects, does not stack
with Golden Egg or Candy Corn), Grail of Might (30 minutes, party wide, has other effects), Heroes'
Trifecta (30 minutes, party wide, has other effects, does not stack with Grail of Might), Lunar Blessing
(randomly gained, lasts in area until you zone). (Attribute)

### 3.8 Decreases (Attribute, "Decreasing attributes")

"There are several skills and effects that can temporarily lower a character's attribute rank.
Attributes cannot be reduced below 0."
- N Atrophy (hex): Sets the primary attribute to 0 for 3...7 seconds.
- N Wail of Doom (hex): Sets all attributes to 0 for 1...4 seconds.
- E Master of Magic (enchantment): Will decrease any high-rank elementalist attributes to 8...14 (e.g.
  from 15)
- A Shadow Theft (skill): -1...5 to all attributes.
- monster Paranoid Indignation (hex): Decreases all non-zero attributes by 2 for 20 seconds.
- monster Touch of Aaaaarrrrrrggghhh (skill): Sets all attributes to 0 for 20 seconds.
- Stone Spores (environment effect): Decreases all attributes by 2.
- Weakness (condition): Decreases all attributes by 1.
- Primary attribute set to 0 under: Desert Wurm disguise; Raven Blessing, Ursan Blessing, Volfen
  Blessing; Siege Devourer; Spirit of the Festival; Yuletide and Godly Yuletide.
- Journey to the North (section 1.11) overrides ranks and nullifies runes.

Requirement interaction: "Weakness, Atrophy and Wail of Doom have the ability to lower the target's
attributes and if this causes an item's requirement to no longer be met, the item will behave as such
until the condition or hex expires." (Requirement)

### 3.9 How rank is shown

- "The value of an attribute is known as "rank"." (Attribute)
- "Skills and Attributes Panel will show boosted attributes as blue numbers and reduced attributes as
  red numbers." (Attribute)
- "The Attributes section details how many unused attribute points you have remaining and the current
  rank invested into your attributes. The number indicated in the up arrow states how many attribute
  points are needed to advance to the next rank while the number indicated in the down arrows indicate
  how many attribute points will be returned to the unused attribute points "pool" should you decrease
  the rank. Blue numbers represent an increase of the rank through various factors such as skills,
  consumables, blessings and runes while red numbers represent a decrease of the rank through factors
  such as hexes, conditions and environmental effects." (Skills and Attributes Panel)

---

## 4. Attributes per profession

### 4.1 Primary and secondary

- "One attribute from each profession is designated as its primary attribute and is only available to
  a character who takes it as their primary profession. Primary attributes tend to have fewer linked
  skills than secondary attributes." "Secondary attributes are every other attribute. A character will
  have all secondary attributes of their primary and secondary professions." (Attribute)
- "although a character may lack the primary attribute of its secondary profession, skills from that
  attribute line may still be used, though their effectiveness will be reduced in most cases. For
  example, an Elementalist will not be able to increase the duration of Sprint, a Warrior skill from the
  Strength attribute line." (Primary attribute)
- "a character does not have access to their secondary profession's primary attribute, severely
  limiting the use of skills linked to that attribute (although characters may still obtain skills from
  the primary attribute of their secondary.)" (Profession)
- Example from https://wiki.guildwars.com/wiki/Guide_to_tutorial_areas: an E/N "can put attribute
  points in Energy Storage ... but not in Soul Reaping"; an N/E "can put attribute points in Soul
  Reaping but not in Energy Storage."
- Exceptions to "secondary attributes have no inherent effect": "Beast Mastery increasing the damage of
  animal companions and their chance to inflict a critical hit. Dagger Mastery increasing the rate of
  double striking with daggers. Death Magic increases the maximum number of minions allowed." (Attribute)

### 4.2 List of attributes (Attribute, "List of attributes")

| Profession | Primary | Inherent primary effect | Secondary |
|---|---|---|---|
| Warrior | Strength | Adds armor penetration to all attack skills | Axe Mastery, Hammer Mastery, Swordsmanship, Tactics |
| Ranger | Expertise | Reduces energy cost of ranger, attack, touch, and ritual skills | Beast Mastery, Marksmanship, Wilderness Survival |
| Monk | Divine Favor | Adds bonus healing when a monk spell is cast on an ally | Healing Prayers, Protection Prayers, Smiting Prayers |
| Necromancer | Soul Reaping | Gives energy every time a nearby creature dies | Blood Magic, Curses, Death Magic |
| Mesmer | Fast Casting | Decreases the activation time of all spells and signets; in PvE decrease the recharge time of Mesmer spells | Domination Magic, Illusion Magic, Inspiration Magic |
| Elementalist | Energy Storage | Adds to maximum energy | Air Magic, Earth Magic, Fire Magic, Water Magic |
| Assassin | Critical Strikes | Adds to critical hit chance and causes critical hits to give energy | Dagger Mastery, Deadly Arts, Shadow Arts |
| Ritualist | Spawning Power | Increases duration of weapon spells and the health of all summoned creatures | Channeling Magic, Communing, Restoration Magic |
| Paragon | Leadership | Gives energy on using shouts and chants dependent on the number of allies affected | Command, Motivation, Spear Mastery |
| Dervish | Mysticism | Reduces energy cost of dervish enchantments. Increases armor rating while enchanted in PvE. | Earth Prayers, Scythe Mastery, Wind Prayers |

Total: 10 professions, 10 primary + 32 secondary = 42 attributes (count of the table above).

"Elemental attributes" includes Air, Earth, Fire and Water Magic, "but does not include Energy Storage,
Earth Prayers nor Wind Prayers." (Attribute)

Secondary attribute inherent effects as the game states them (Secondary attribute):
- Axe Mastery / Hammer Mastery / Swordsmanship / Marksmanship / Spear Mastery / Scythe Mastery /
  Dagger Mastery: increase weapon damage and chance to critical hit with that weapon.
- Dagger Mastery also: "There is a 2% chance per rank of Dagger Mastery that attacks from your daggers
  will double strike".
- Beast Mastery: "increases the damage dealt by your animal companion and its chance to inflict a
  critical hit."
- Death Magic: "Without Death Magic, you can control no more than two undead servants. For every two
  ranks in Death Magic, you can control one additional undead servant."
- All others: "No inherent effect."

### 4.3 Primary attribute effects (Primary attribute table, verbatim)

| Profession | Primary | Inherent effect |
|---|---|---|
| Warrior | Strength | Attack skills that don't already have armor penetration will gain 1% armor penetration per rank. |
| Ranger | Expertise | Reduces energy cost of attack skills, rituals, touch skills and all Ranger skills by 4% per rank. |
| Monk | Divine Favor | Monk spells that target an ally heal the primary target for an additional 3.2 health per rank, rounded down. |
| Necromancer | Soul Reaping | Gain 1 energy per rank whenever a non-spirit creature dies within range (2.5~3 Danger Zone radii) triggering up to 3 times per 15 seconds. |
| Mesmer | Fast Casting | Divides casting time of spells by 2^(Fast Casting/15) (or multiplies casting time by roughly 0.955^(Fast Casting)), and decreases the activation time of signets by 3% per rank (except non-Mesmer spells/signets with an activation time less than two seconds). In PvE, decreases the recharge time of Mesmer spells by 3% per rank. |
| Elementalist | Energy Storage | Increases maximum energy by 3 per rank. |
| Assassin | Critical Strikes | Increases critical hit rate by 1% per rank. For each critical hit inflicted, 1 Energy is gained at ranks 3-7, 2 energy is gained at ranks 8-12, 3 energy is gained at ranks 13-17 and 4 energy is gained at ranks 18 and above. |
| Ritualist | Spawning Power | Increases the health of creatures you create (spirits and minions) by 4% per rank. Increases the duration of weapon spells by 4% per rank. |
| Paragon | Leadership | Gain 2 energy for each ally affected by your shouts and chants, up to a maximum of 1 energy per 2 ranks. |
| Dervish | Mysticism | Reduces the cost of your dervish enchantments by 4% per rank. Gain +1 armor rating per rank while enchanted in PvE. |

Per-attribute pages, with their tables:

**Strength** (https://wiki.guildwars.com/wiki/Strength). Game text: "When you use attack skills, each
point of Strength gives you 1% armor penetration." "Strength adds 1% of armor penetration for each rank
to attack skills that don't already have a higher amount of armor penetration."

| Attribute rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Armor penetration % | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |

Notes: "Penetrating Attack and Sundering Attack can still be affected with 11 or more Strength." "The
inherent effect does not apply to pet attacks." "Strength is one of the attributes that are used as
requirement for shields."

**Expertise** (https://wiki.guildwars.com/wiki/Expertise). Game text: "For each rank of Expertise, the
Energy cost of all of your attacks, Rituals, touch skills and Rangers skills are decreased by 4%."

| Attribute rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Energy cost | 100% | 96% | 92% | 88% | 84% | 80% | 76% | 72% | 68% | 64% | 60% | 56% | 52% | 48% | 44% | 40% | 36% | 32% | 28% | 24% | 20% |
| Base cost 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Base cost 5 | 5 | 5 | 5 | 4 | 4 | 4 | 4 | 4 | 3 | 3 | 3 | 3 | 3 | 2 | 2 | 2 | 2 | 2 | 1 | 1 | 1 |
| Base cost 10 | 10 | 10 | 9 | 9 | 8 | 8 | 8 | 7 | 7 | 6 | 6 | 6 | 5 | 5 | 4 | 4 | 4 | 3 | 3 | 2 | 2 |
| Base cost 15 | 15 | 14 | 14 | 13 | 13 | 12 | 11 | 11 | 10 | 10 | 9 | 8 | 8 | 7 | 7 | 6 | 5 | 5 | 4 | 4 | 3 |
| Base cost 25 | 25 | 24 | 23 | 22 | 21 | 20 | 19 | 18 | 17 | 16 | 15 | 14 | 13 | 12 | 11 | 10 | 9 | 8 | 7 | 6 | 5 |

Notes: "The effects of Expertise are calculated after the effects of some or all other cost modification
effects." Non-Ranger skills affected: attack skills, rituals (binding rituals and Winds), touch skills.

**Divine Favor** (https://wiki.guildwars.com/wiki/Divine_Favor). Game text: "For each rank of Divine
Favor, allies are healed for 3.2 whenever you cast Monk spells on them." Progression template: Healing
at0 = 0, at15 = 48. Computed from the template (at0 + r*(at15-at0)/15, round 0):

| Rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Healing (computed) | 0 | 3 | 6 | 10 | 13 | 16 | 19 | 22 | 26 | 29 | 32 | 35 | 38 | 42 | 45 | 48 | 51 | 54 | 58 | 61 | 64 |

Notes: "The Divine Favor heal effect takes place after the spell's triggered effect"; "Healing is rounded
to the nearest whole number." "If a spell affects multiple allies, Divine Favor only heals the target of
the spell." "Untargeted spells heal the caster." "Spells that remove Deep Wound and/or Weakness do so
before applying the Divine Favor heal." Disagreement: the Primary attribute page says "rounded down",
the Divine Favor page says "rounded to the nearest whole number"; the template rounds to nearest.

**Soul Reaping** (https://wiki.guildwars.com/wiki/Soul_Reaping). Game text: "For each point of Soul
Reaping, you gain 1 Energy whenever a non-Spirit creature near you dies. You may only gain Energy in this
way 3 times every 15 seconds." Progression template: Energy per death at0 = 0, at15 = 15; Maximum every
15 seconds at0 = 0, at15 = 45 (i.e. 1 per rank and 3 per rank, exact). Notes: "You only gain energy when
your energy is below maximum. Deaths while at maximum energy do not count towards the limit of 3
triggerings per 15 seconds." "You gain energy whenever a non-spirit creature dies within 2508 gwinches,
which is roughly equivalent to spirit range or 2.5 Danger Zone radii." History: before 2007-11-13
spirits also counted; before 2007-04-05 there was no frequency limit.

**Fast Casting** (https://wiki.guildwars.com/wiki/Fast_Casting). Game text: "Fast Casting decreases the
activation time of your Spells and Signets. (No effect for non-Mesmer skills with an activation time less
than 2 seconds.) In PvE, each rank of Fast Casting decreases the recharge time for your Mesmer Spells by
3%."

Spells and Signets:

| Fast Casting | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Casting time | 100% | 95% | 91% | 87% | 83% | 79% | 76% | 72% | 69% | 66% | 63% | 60% | 57% | 55% | 52% | 50% | 48% | 46% | 44% | 42% | 41% |
| Casting speed | 100% | 105% | 110% | 115% | 120% | 126% | 132% | 138% | 145% | 152% | 159% | 166% | 174% | 182% | 191% | 200% | 209% | 219% | 229% | 240% | 251% |

Mesmer Spells (in PvE):

| Fast Casting | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Recharge time | 100% | 97% | 94% | 91% | 88% | 85% | 82% | 79% | 76% | 73% | 70% | 67% | 64% | 61% | 58% | 55% | 52% | 49% | 46% | 43% | 40% |
| Base recharge 1s | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| Base recharge 2s | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| Base recharge 3s | 3 | 3 | 3 | 3 | 3 | 3 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 1 | 1 | 1 | 1 |
| Base recharge 5s | 5 | 5 | 5 | 5 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 3 | 3 | 3 | 3 | 3 | 3 | 2 | 2 | 2 | 2 |
| Base recharge 6s | 6 | 6 | 6 | 5 | 5 | 5 | 5 | 5 | 5 | 4 | 4 | 4 | 4 | 4 | 3 | 3 | 3 | 3 | 3 | 3 | 2 |
| Base recharge 7s | 7 | 7 | 7 | 6 | 6 | 6 | 6 | 6 | 5 | 5 | 5 | 5 | 4 | 4 | 4 | 4 | 4 | 3 | 3 | 3 | 3 |
| Base recharge 8s | 8 | 8 | 8 | 7 | 7 | 7 | 7 | 6 | 6 | 6 | 6 | 5 | 5 | 5 | 5 | 4 | 4 | 4 | 4 | 3 | 3 |
| Base recharge 10s | 10 | 10 | 9 | 9 | 9 | 9 | 8 | 8 | 8 | 7 | 7 | 7 | 6 | 6 | 6 | 6 | 5 | 5 | 5 | 4 | 4 |
| Base recharge 12s | 12 | 12 | 11 | 11 | 11 | 10 | 10 | 9 | 9 | 9 | 8 | 8 | 8 | 7 | 7 | 7 | 6 | 6 | 6 | 5 | 5 |
| Base recharge 15s | 15 | 15 | 14 | 14 | 13 | 13 | 12 | 12 | 11 | 11 | 11 | 10 | 10 | 9 | 9 | 8 | 8 | 7 | 7 | 6 | 6 |
| Base recharge 20s | 20 | 19 | 19 | 18 | 18 | 17 | 16 | 16 | 15 | 15 | 14 | 13 | 13 | 12 | 12 | 11 | 10 | 10 | 9 | 9 | 8 |
| Base recharge 25s | 25 | 24 | 24 | 23 | 22 | 21 | 21 | 20 | 19 | 18 | 18 | 17 | 16 | 15 | 15 | 14 | 13 | 12 | 12 | 11 | 10 |
| Base recharge 30s | 30 | 29 | 28 | 27 | 26 | 26 | 25 | 24 | 23 | 22 | 21 | 20 | 19 | 18 | 17 | 17 | 16 | 15 | 14 | 13 | 12 |

"Recharge times are rounded to the nearest second." Mechanics: "Fast Casting increases casting speed by
~4.73% per rank, increasing exponentially so that at rank 15, Mesmers take only half the time to cast
spells and signets as everyone else." "Spell and signet casting time is reduced to 0.955^Rank =
1/2^(Rank/15)." "The percentages used in the table above have been rounded to whole numbers; the game
mechanics uses full precision when calculating the casting times, rounding the results to the nearest
millisecond." "Items and skills that improve skill activation time cannot stack higher than 25% ...
(Fast Casting is not included in this cap.)" "Recharge time reduction rounds to the nearest decimal
number, e.g. at Rank 12, recharge time for a spell with a base 15 second Recharge becomes 9.6 which
rounds to 10, while at Rank 13, a base 15 second Recharge becomes 9.15 which rounds to 9." "Fast
Casting isn't taken into account in the 50% recharge time reduction cap." "as with all Of Mastery
effects, the +1 does not affect Fast Casting's inherent benefits." (Fast Casting) Note the Primary
attribute page says signets are reduced "by 3% per rank" while the Fast Casting page puts spells and
signets on the same 2^(-rank/15) curve - recorded as written.

**Energy Storage** (https://wiki.guildwars.com/wiki/Energy_Storage). Game text: "For each rank of Energy
Storage, your maximum Energy raises by 3." Progression template: Bonus to maximum energy at0 = 0, at15 =
45 (3 per rank, exact; rank 12 = 36). Notes: "energy regeneration is not based on maximum energy." "The
Of the Elementalist upgrade component increases Energy Storage by up to 5". Energy page: "Energy
Storage, the Elementalist's primary attribute, can also increase maximum Energy by 3 per attribute
rank." (Energy)

**Critical Strikes** (https://wiki.guildwars.com/wiki/Critical_Strikes). Game text: "For each rank of
Critical Strikes you have, you gain an additional 1% chance to critical hit. Whenever you critical hit,
you gain 1 energy at ranks 3 and above, 2 energy at ranks 8 and above, and 3 energy at 13 ranks above."

| Attribute rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Critical hit % | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
| Energy per critical hit | 0 | 0 | 0 | 1 | 1 | 1 | 1 | 1 | 2 | 2 | 2 | 2 | 2 | 3 | 3 | 3 | 3 | 3 | 4 | 4 | 4 |

"Critical Strikes affects any weapon, not just Daggers".

**Spawning Power** (https://wiki.guildwars.com/wiki/Spawning_Power). Game text: "For each rank of
Spawning Power you have, creatures you create (or animate) have 4% more Health, and weapon Spells you
cast last 4% longer." Progression template: Increased health and weapon spell duration (%) at0 = 0,
at15 = 60 (4 per rank, exact). "Weapon spell duration is rounded to the nearest second, duration values
ending in .5 are rounded down."

**Leadership** (https://wiki.guildwars.com/wiki/Leadership). Game text: "You gain 2 Energy for each ally
affected by one of your Shouts or Chants (maximum 1 Energy for every 2 ranks)."

| Leadership | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Maximum energy gained | 0 | 0 | 1 | 1 | 2 | 2 | 3 | 3 | 4 | 4 | 5 | 5 | 6 | 6 | 7 | 7 | 8 | 8 | 9 | 9 | 10 |

Notes: "Paragons gain energy instantly whenever they activate a chant or friendly shout. Animal
companions and summoned creatures also trigger the energy gain. In contrast, Miniatures have no effect".
"Leadership is one of the attributes that are used as requirement for shields."

**Mysticism** (https://wiki.guildwars.com/wiki/Mysticism). Game text: "Each rank in Mysticism reduces
the cost of your Dervish enchantments by 4%. In PvE, you have +1 armor per rank of Mysticism while you
are enchanted."

| Attribute | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Energy cost | 100% | 96% | 92% | 88% | 84% | 80% | 76% | 72% | 68% | 64% | 60% | 56% | 52% | 48% | 44% | 40% | 36% | 32% | 28% | 24% | 20% |
| Base cost 5 | 5 | 5 | 5 | 4 | 4 | 4 | 4 | 4 | 3 | 3 | 3 | 3 | 3 | 2 | 2 | 2 | 2 | 2 | 1 | 1 | 1 |
| Base cost 10 | 10 | 10 | 9 | 9 | 8 | 8 | 8 | 7 | 7 | 6 | 6 | 6 | 5 | 5 | 4 | 4 | 4 | 3 | 3 | 2 | 2 |
| Base cost 15 | 15 | 14 | 14 | 13 | 13 | 12 | 11 | 11 | 10 | 10 | 9 | 8 | 8 | 7 | 7 | 6 | 5 | 5 | 4 | 4 | 3 |
| + Armor | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |

"The armor bonus stacks; it does not count towards the armor cap."

### 4.4 Secondary profession rules

- Secondary gives "a second set of attributes and skills"; no access to its primary attribute; no runes
  of the secondary, so secondary attributes "cannot normally increase beyond a rank of 12". (Profession)
- Roleplaying characters obtain their first secondary by quest: Prophecies "A Second Profession" (Armin
  Saberlin), Factions "Choose Your Secondary Profession" (Master Togo), Nightfall "Choose Your Secondary
  Profession" (First Spear Dehvad). (Profession)
- Factions and Nightfall professions as primary: roleplaying characters only if created in Cantha /
  Elona respectively; any continent may take them as secondary once qualified; PvP characters may take
  them as long as the campaign is on the account. (Profession)

---

## 5. How attributes enter other numbers

### 5.1 Skill scaling by rank: the progression

- "A skill's effectiveness scales with the number of points the player puts into its linked attribute.
  Exceptions: most PvE-only skills are linked to a title track instead of an attribute, and some skills
  have no attribute." (https://wiki.guildwars.com/wiki/Skill)
- The wiki's progression table (Template:Skill progression) is driven by two numbers per variable, the
  value at rank 0 (`at0`) and at rank 15 (`at15`), and computes each rank r as
  `{{ #expr: at0 + r * (at15 - at0) / 15 round 0 }}` - linear, rounded to the nearest integer, for ranks
  0 through 22 in the template body. Template:Skill progression limit sets the number of rank columns:
  "Beast Mastery, Critical Strikes, Deadly Arts, Earth Prayers, Expertise, Shadow Arts, Wilderness
  Survival, Wind Prayers = 20", "#default = 21". A `varx` row allows explicit per-rank values for skills
  that do not follow the line. (Template:Skill progression, Template:Skill progression limit)
- The green numbers in skill descriptions (Template:Gr): "The output of this template will provide green
  numbers for attribute ranks 0, 12 & 15, each separated by ellipses." It prints
  `a...round(a + 12*(b - a)/15)...b` where a = rank 0 value and b = rank 15 value. "For skills which do
  not follow the 0...12...15 progression, such as Spectral Agony or Turtle Shell, use {{gr2}}."
  (Template:Gr) Template:Gr2 prints only two values, "intended to be used for skills which do not follow
  the standard 0...15 progression range". (Template:Gr2)
- Title skills: "Most title skills use the standard progression, with green numbers interpolated or
  extrapolated based on the rank 0 and rank 15 values, however title rank does not translate to effective
  attribute rank on a 1:1 basis. Instead the effective title rank for Asura, Deldrimor, Norn and Sunspear
  skills is equal to title rank * 1.5, rounded down, and the effective title rank for Kurzick and Luxon
  skills is equal to title rank * 1.25, rounded down." (Title skill)
- Breakpoints: "A breakpoint is a point at which a mathematical function jumps from one value to
  another. In Guild Wars, this is almost exclusively used to describe the attribute rank at which skill
  effects become substantially more useful." Example Shield of Absorption, Protection Prayers, Duration
  at0 = 3, at15 = 7: "Set the rank to 2, 6, 10, or 14 (for durations of 4, 5, 6, or 7 seconds,
  respectively)." (Breakpoint)

### 5.2 Weapon requirement

- "Most items that can be equipped have a specific attribute requirement to fully utilize that item.
  This includes weapons, shields, and focus items. Should the attribute requirement not be met, the base
  stats from the item is significantly diminished (bonuses from upgrade components and inherent modifiers
  are not affected by requirements)." (Requirement)
- Drawbacks if not met (Requirement):
  - "Base weapon damage is reduced by approximately two-thirds."
  - "Shield base armor rating is reduced to 8 if the shield was either: any randomly generated drop (8-16
    base armor), or if it is a 16 armor shield that is not randomly generated. You will gain only 5 armor
    if that shield was not a randomly generated drop and was below 16 base armor rating."
  - "The base energy from a focus item is reduced to +6 if the focus item was a randomly generated drop
    with +7 to +12 base energy. You will gain only +3 energy if that focus item was not a randomly
    generated drop (for example, it is a collector focus item, unique, PvP Equipment or bonus item)."
- Damage calculation: "If you do not meet the requirement of the weapon, the weapon will still keep all
  modifiers, including internal modifiers such as built-in additions to damage, but it will only deal
  1/3 of its stated damage. For instance a sword that deals 11-22 will do 5-8 (11 on critical) if you
  don't meet the requirement." "As long as their requirement is met, two identical weapons with
  different requirements will deal the same damage at the same attribute rank." (Damage calculation)
- Attribute page: "If the requirement is not met, the benefit tied to the attribute will be greatly
  reduced, though the exact penalty rules are unconfirmed. For example, Milius' Pillar would give the
  wielder +15 energy, +30 health, 10% HCT, and 20% HSR even at zero Earth Magic, but the damage would be
  greatly reduced." (Attribute)
- Requirements table (Requirement), maximum stats by requirement:

| Requirement | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
|---|---|---|---|---|---|---|---|---|---|---|
| Wand | 7-11 | 7-11 | 8-13 | 9-14 | 10-16 | 10-18 | 11-19 | 11-20 | 11-21 | 11-22 |
| Staff | 7-11 | 7-11 | 8-13 | 9-14 | 9-16 | 10-18 | 10-19 | 11-20 | 11-21 | 11-22 |
| Spear | 8-12 | 8-13 | 10-15 | 11-17 | 11-19 | 12-21 | 13-23 | 13-25 | 14-26 | 14-27 |
| Sword | 8-10 | 8-11 | 9-12 | 11-14 | 12-16 | 13-18 | 14-19 | 14-20 | 15-22 | 15-22 |
| Axe | 6-12 | 6-12 | 6-14 | 6-17 | 6-19 | 6-22 | 6-24 | 6-25 | 6-27 | 6-28 |
| Hammer | 11-15 | 11-16 | 12-19 | 14-22 | 15-24 | 16-28 | 17-30 | 18-32 | 18-34 | 19-35 |
| Bow | 9-13 | 9-14 | 10-16 | 11-18 | 12-20 | 13-22 | 14-24 | 14-25 | 14-27 | 15-28 |
| Daggers | 4-8 | 4-8 | 5-9 | 5-11 | 6-12 | 6-13 | 7-14 | 7-15 | 7-16 | 7-17 |
| Scythe | 8-17 | 8-17 | 9-21 | 10-24 | 10-27 | 10-32 | 10-35 | 9-37 | 9-40 | 9-41 |
| Shield | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 16 |
| Focus | 6 | 6 | 7 | 8 | 9 | 10 | 11 | 11 | 12 | 12 |

  Notes: "PvP Equipment always comes with an attribute requirement of 9." Perfect inscribable swords,
  shields and focus items can drop with requirement 8; at one time non-inscribable perfect items could be
  found with requirement 7. (Requirement)
- Focus energy: "+6 (unconditional), +12 (with attribute requirement)". (Energy)

### 5.3 Weapon mastery rank in damage (Damage calculation; page is marked unofficial: "While no official
formula has been given, the following formulae have been theorized by players.")

- Actual Damage = Base Damage * 2^((Strike Level - Armor Level) / 40); Strike Level = 5 * Attribute Rank
  (for weapons), 3 * Character Level (for skills). "characters with rank 12 in their weapon attribute or
  level 20 are therefore expected to deal the stated damage against foes with 60 armor rating."
- Threshold: "When attacking with a weapon, the rank in the corresponding "Mastery" attribute when
  applicable (i.e. not for staff or wand) usually increases your "Strike Level" by 5 for each rank.
  However, there is a threshold above which Strike level is only increased by 2 instead of 5 for each
  additional rank". Attribute Threshold = (Character Level + 4) / 2. "For level 20 characters, the
  threshold is rank 12. A level 20 warrior with a hammer for instance would have a strike level of
  5x12=60 with 12 Hammer Mastery, but a strike level of 5x12+2x2= 64 with 14 Hammer Mastery (and not
  5x14=70)." Damage = Weapon's Base Damage * 2^((5 * Ranks Under Threshold + 2 * Ranks Over Threshold
  - 60) / 40).
- Effect of Attributes on Weapon Damage (Normalized to level 20):

| Rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Percent to rank 0 | 100.0% | 109.0% | 119.0% | 130.0% | 141.0% | 154.0% | 168.0% | 183.0% | 200.0% | 218.0% | 238.0% | 259.0% | 283.0% | 293.0% | 303.0% | 314.0% | 325.0% |
| Percent to rank 12 | 35.6% | 38.6% | 42.0% | 45.9% | 50.0% | 54.5% | 59.5% | 64.8% | 70.7% | 77.1% | 84.1% | 91.7% | 100.0% | 103.5% | 107.2% | 111.0% | 114.9% |

- Caster weapons: "Wands and staves ... the damage they deal only scales up with your character level,
  as there is no "Mastery" for these two weapon types. A level 20 player meeting the listed requirement
  will deal the listed base damage."
- Critical chance, as given: (0.05 * 2^((8*LevelA + 4*WeaponSkill + 6*min(WeaponSkill, (LevelA+4)/2)
  - 15*LevelD - 100) / 40) * (1 - WeaponSkill*0.01)) + WeaponSkill*0.01 - WeaponCritChance. "your chance
  of landing a critical hit against a foe of comparable level with a level 12 weapon mastery is roughly
  12%".

### 5.4 Level in skill damage (Damage calculation)

Effective Damage = Skill Damage * 2^((3 * Character Level - 60) / 40). Effect of Character Level on
Skill Damage (Normalized to level 20):

| Level | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Percent of Skill Damage | 37.2% | 39.2% | 41.3% | 43.5% | 45.9% | 48.3% | 50.9% | 53.6% | 56.4% | 59.5% | 62.6% | 66.0% | 69.5% | 73.2% | 77.1% | 81.2% | 85.6% | 90.1% | 94.9% | 100% |

### 5.5 Energy and health

- Energy: innate 20 and 2 pips "regardless of level"; Energy Storage +3 max energy per rank. (Energy)
- Health: no attribute raises maximum health by itself in the pages read; major/superior attribute runes
  lower it by 35/75 each (Rune, Health). Spawning Power raises the health of created creatures by 4% per
  rank (Spawning Power). Mysticism gives armor, not health (Mysticism).

---

## 6. Changing attributes

- Where: in towns and outposts, freely; elsewhere only spending unused points, never lowering, and not
  in PvP matches (section 2.3). (Attribute point)
- The Skill page quotes the Tablet of Wisdom: "Every time you are in a town or outpost, you are allowed
  to change your attribute settings (press "H" to view your attributes) and your skills (press "K" to
  view your skill list) as much as you see fit". (https://wiki.guildwars.com/wiki/Skill)
- Eye of the North under level 20: attribute levels cannot be modified (section 1.11).
- Templates (Template): skill and attribute templates are saved/loaded from the floppy-disk icon of the
  Skills and Attributes panel (K).
  - "A character cannot load a template designed for a different primary profession."
  - "A character cannot load a template that is designed with a secondary profession that the character
    cannot switch to (all PvE pre-Ascended characters). A template is "designed" for a secondary
    profession when it contains any skill points or skills for that profession."
  - "A character's secondary profession can change when loading a template."
  - "A high level character loading a template saved by a lower level character will result in unspent
    attribute points."
  - "A low level character loading a template saved by a higher level character will have attribute
    points reduced proportionately." Update note: "If your character doesn't have as many attribute
    points as the character who saved the template, the attribute levels will automatically be adjusted
    down for you." (GU 2006-10-25)
  - "Preview of a selected template does not take into account any attribute-specific runes in
    character's armor, it shows the skill effects for the attributes stored in the template."
  - Equipment templates are PvP-character only.
  - The string format is on https://wiki.guildwars.com/wiki/Template_format (not read for this file).
- Secondary profession change (Profession changer, Profession):
  - "They will only offer to change your secondary profession once you have fulfilled a one-time
    requirement for each secondary you want to be able to switch to. In order to change secondary
    professions, you must be Ascended or Weh no Su, or must have completed the quest Hunted!, although
    the last option only works for Nightfall characters. Changing to each new secondary profession has a
    one-time fee of 500 gold; characters who want to change their secondary profession to any core
    profession also have the option of completing a quest in Prophecies. To be able to choose a non-core
    profession, you need to have the corresponding campaign on your account."
  - "Skills that your character can no longer access are not lost, they are simply hidden." Ranger pets
    are not lost.
  - "You are also able to change your secondary profession by using the drop-down menu on the Skills
    and Attributes Panel, which allows you to choose from all the secondary professions that your
    character has already unlocked." "Once a secondary profession has been unlocked, that character can
    freely switch between all the unlocked secondary professions via the Skills and Attributes Panel in
    any town or outpost". PvP characters "can switch to any secondary profession from any campaign linked
    to the player's account"; heroes "can switch to any secondary profession from any campaign, even if
    not linked to the account."
  - Profession changers: Core - Great Temple of Balthazar (Profession Changer); Prophecies - Destiny's
    Gorge (Agastos the Brave W, Eulenias Me), Heroes' Audience (Zratha Kor N, Cembrien E), Seeker's
    Passage (Telius R, Nausuan Mo); Factions - Senji's Corner (Senji); Nightfall - Command Post (Zuwarah,
    only after Building the Base: Prisoners of War).
  - Unlock quests for core professions: The Warrior's / Ranger's / Monk's / Necromancer's / Mesmer's /
    Elementalist's Path.
  - The skills granted on switching are listed per profession on Profession changer.
- Primary profession: the pages read describe no way to change a character's primary profession; it is
  chosen at creation ("Primary Profession: This will determine the character's primary attribute and
  starting skills." - Character). See open point 8.4 for the Zaishen key / Tomb question.

---

## 7. Other tracking facts

- Hero panel (H): "Skill Points shows the number of skill points your character have earned. Mousing over
  this will show you the amount you have spent and the total amount gained." "Level shows your
  character's level." "Experience green bar shows the amount of experience your character has gained and
  needs for the next level. Mousing over it will give you the exact amount needed for the next level."
  (Hero panel)
- Skills and Attributes panel (K): unused points pool, up-arrow cost, down-arrow refund, blue/red
  modified ranks (section 3.9). Customization of the player and heroes "can only occur in outposts and
  towns". Secondary-profession drop-down: roleplaying characters only their unlocked secondaries.
  (Skills and Attributes Panel)
- Unspent points reminder: "After leveling up, a new on-screen button provides a visual reminder to spend
  your new attribute points." (GU 2005-09-07) Bug note: "If you re-create a character with the same name
  as the predeceasing which had unspent attribute points and not clicked the message to spend them, a new
  message informing you have unspent attribute points will pop up although the new character cannot have
  any." (Character)
- Heroes with many unspent points speak in team chat: "for each hero in the party that has over half of
  their total attribute points unspent when adding those heroes to the party or zoning into an outpost or
  town: <Hero name>: "I have <number> unspent attribute points. Open the Skills and Attributes panel
  (<key assigned to "Panel: Open Skills and Attributes">) and select me to spend my attribute points and
  increase the effectiveness of my skills."" (Hero)
- Character selection screen shows each character's level. (Level)
- Experience cannot be lost ("Once gained, experience cannot be lost.") and so levels are never lost.
  (https://wiki.guildwars.com/wiki/Experience)

---

## 8. Open points

8.1 **PvP-only characters' attribute total stated as 200.** The wiki says PvP-only characters start at
level 20 with a pre-made build and "do not need to ... do attribute quests", and that level 20 heroes and
mercenaries "Start out with 200 attribute points", but no page read states the number 200 for a PvP-only
character in those words. Tried: https://wiki.guildwars.com/wiki/PvP-only_character,
https://wiki.guildwars.com/wiki/Pre-made_build, https://wiki.guildwars.com/wiki/Character,
https://wiki.guildwars.com/wiki/Guide_to_character_creation, https://wiki.guildwars.com/wiki/PvP_character,
https://wiki.guildwars.com/wiki/Great_Temple_of_Balthazar, and searches
`index.php?search="PvP characters" "attribute points"`, `"200 attribute points"`, `"full 200"`,
`PvP character attribute points maximum`.

8.2 **A general prose statement of the linear skill formula.** The wiki gives it only as the template
expression (section 5.1: at0 + r*(at15-at0)/15, rounded) and in the Title skill sentence
("interpolated or extrapolated based on the rank 0 and rank 15 values"); no article states it as a rule
for all skills, nor how the game itself rounds (the template rounds to nearest; Divine Favor and Spawning
Power pages give their own rounding). Tried: https://wiki.guildwars.com/wiki/Skill_progression (no page),
https://wiki.guildwars.com/wiki/Skill, https://wiki.guildwars.com/wiki/Skill_nomenclature,
https://wiki.guildwars.com/wiki/Breakpoint, https://wiki.guildwars.com/wiki/Help:Ask_a_wiki_question/Archive15
(a talk answer only: rank 12 shown because "It's the maximum attribute points you can get without using
runes"), searches `progression`, `skill progression`, `linear progression`, `interpolat`, `"at rank 15"`.

8.3 **A single sentence for the equipment maximum (12 + 3 rune + 1 headgear = 16).** The parts are each
stated (sections 3.1, 3.3, 3.4) and the absolute cap of 20 is stated, but no page read states "16" as the
equipment maximum. Tried: Attribute, Attribute point, Rune, Attribute bonus,
https://wiki.guildwars.com/wiki/Armor, search `headgear +1 attribute`.

8.4 **Changing the primary profession (Zaishen key / Tomb).** No page read describes changing a
character's primary profession; https://wiki.guildwars.com/wiki/Zaishen_Key was fetched and is an item
(key) page with no profession-change content. Profession, Profession changer and Character describe only
secondary changes and the choice at creation. If the caller meant a specific later feature (for example a
"Reforged mode" option, which the wiki mentions on Skill point and Pre-Searing), its page was not found
under the titles tried: Profession changer, Profession, Primary profession (redirect), Character, Zaishen
Key.

8.5 **Exact rounding and NPC attribute ranks.** The wiki says hard-mode foes "Have higher attributes"
(Hard mode) and creatures have tweakable attributes (Creature) but gives no table of NPC attribute ranks
by level. Tried: Hard mode, Creature, https://wiki.guildwars.com/wiki/Foe, https://wiki.guildwars.com/wiki/Boss.

Disagreements recorded, not resolved:
- Divine Favor rounding: "rounded down" (Primary attribute) vs "rounded to the nearest whole number"
  (Divine Favor).
- Signet activation under Fast Casting: "3% per rank" (Primary attribute) vs the 0.955^rank curve for
  "Spells and Signets" (Fast Casting).
- Soul Reaping range: "2.5~3 Danger Zone radii" (Primary attribute) vs "within 2508 gwinches ... roughly
  ... 2.5 Danger Zone radii" (Soul Reaping).
- Spending outside towns: allowed for unused points (Attribute point) vs "Customization can only occur in
  outposts and towns" (Skills and Attributes Panel).
