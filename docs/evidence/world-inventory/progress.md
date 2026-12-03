# World inventory: experience, levels, skill points, faction and title progress

Group: what a character, a party and an account earn while a map runs - experience and levels,
skill points, faction, promotion and reputation points, title points, and skills captured from
bosses - read from the Guild Wars Wiki scrape (`frenkey-derp/scraped_wiki`, `pages/`) on
2026-12-02, and checked against `docs/game-rules.md`. Facts only; nothing here is a design or a
recommendation. Where a field says "the page does not say", the pages read do not say it.

Conventions. Numbers and formulas are quoted as the pages give them. The scrape strips the gold,
platinum and other currency icons, so an amount written "500 [gold icon stripped]" is the page's
number with the icon lost. A footnote number glued to a value in the scrape (for example "1004"
for 100 with footnote 4) is written apart here and the footnote given.

---

# Part 1: the inventory

## A. Experience and levels

### A1. Experience

- **Pages read:** `Experience.html` (also served as `Experience_point.html`, `Experience_points.html`).
- **What it is:** "Experience is a measure of a character's prowess; it is awarded for killing most
  foes, completing missions and quests, capturing elite skills, and turning in storybooks. Once
  gained, experience cannot be lost."
- **What starts it:** a foe is killed (A3); a mission is completed (A7); a quest is completed (A6);
  an elite skill is captured (E1); a storybook is turned in (A9); a vanquish is completed (A8).
- **What it reads:** the source event; for kills, see A3.
- **What it changes:** the character's experience total; levels follow it: "Characters gain levels
  (up to a maximum level of 20) based on their experience, so experience indirectly affects the
  number of attribute points available to them. After reaching the maximum level, characters can
  continue to accrue experience, but the only benefit is earning additional skill points."
  - "The basic formula for gaining a level is: 1400 + 600 * Current level. After reaching 182,600
    experience points, the threshold is capped at 15,000."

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
  | 23+ (section mark) | 182,600 +(level - 23) * 15,000 | 15,000 |

  Section mark: "Although characters cannot gain more than 19 levels, they continue to gain skill
  points. It takes only 13,400 xp to gain the first skill point after maxing levels, incrementing by
  600 xp until reaching the maximum 15,000 for each subsequent skill point."
- **Who it belongs to:** one character. Heroes and NPCs also have experience and levels (A10).
- **How long it lasts:** never lost ("Once gained, experience cannot be lost").
- **Interactions:** "Should you have accrued any, you will lose 1% of your Death Penalty for every 75
  XP gained" (A13). Experience past level 20 gives skill points (A11). The Survivor title counts
  experience gained between deaths (D9). Legendary Defender of Ascalon counts level reached in
  pre-Searing (D10).
- **Exceptions and anomalies:** "Before the April 8, 2024 update, if a character gained more than
  4,294,967,294 experience, the game client would crash and the character would be unplayable. Now,
  instead, they no longer gain XP." The page says 19 levels can be gained ("cannot gain more than 19
  levels") while the cap is level 20 (start at 1).
- **The owner's ledger:** E10 (agrees: sources, never lost, cap 20, `1400 + 600 * level`, 15,000
  after 182,600). R48 (agrees: experience and skill points keep accruing after 20).

### A2. Level

- **Pages read:** `Level.html`; `Experience_bar.html` (served as the User interface page,
  "Experience bar" section); `Hero_panel.html`.
- **What it is:** "a numerical indicator of how powerful a creature, player character or non-player
  character (NPC), is. All roleplaying characters begin at level 1 and, through the acquisition of
  experience points, can gradually gain levels up to a maximum level of 20."
- **What starts it:** the experience total crossing a threshold (A1).
- **What it reads:** the experience total.
- **What it changes:** "The level increases the base health, the number of available attribute
  points (for a player character) and the damage multiplier of armor-respecting skills." "When a
  creature levels up or gains a skill point through experience, a graphical golden light and sound
  indications will play." After 20: "they will gain one skill point for every level cycle". "The base
  damage multiplier increases by about 5.3% for each level."

  | Level | Base health | NPC Hard mode bonus health | NPC base armor | Damage multiplier (1) | Total XP (2) | Additional XP needed (3) | Character cumulative attribute points |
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

  Footnotes, quoted: (1) "Two exceptions to this are martial weapons, which also incorporate a
  weapon-specific multiplier, and armor-ignoring effects, which always use a multiplier of 1. This
  multiplier applies for a level 20 target." (2) "For each new level, you would need an additional
  (2,000 + 600[X - 1]) experience points, where X is your current level." (3) "At any given level, a
  character will have between (2,000[X - 1] + 300[X - 1][X - 2]) and (2,000X + 300X[X - 1] - 1)
  experience points." (4) "In Pre-Searing, most level 1 foes have a lower 80 health instead.
  Exception to this are River Skale with 70 and Bandit Firestarters with 100" (5) "An experience
  level cap of 20 is imposed on any entity. NPCs, however, may have a set level as they spawn that is
  higher than this." (6) "Total Attribute points by level 20 without attribute point quests." (7)
  "Each further cycle consists of 15,000 experience points." (8) "There are no NPCs in the game with
  an odd level higher than 33."
- **Who it belongs to:** one character (and each hero, henchman level is set by location - A10).
- **How long it lasts:** permanent; never reduced (experience is never lost).
- **Interactions:** "PvP-only characters are level 20 by default." "NPCs can spawn at a higher or
  lower level, ranging from 0 to 42. Much like player characters, NPCs can gain experience and level
  up, but not higher than 20." The Experience bar "shows the percentage of experience needed until
  the next level ... If a player has reached the maximum level, 20, the bar instead indicates the
  character's progress towards their next skill point." The Hero panel shows "Skill Points ...
  Mousing over this will show you the amount you have spent and the total amount gained", "Level"
  and the "Experience green bar". Hard mode requires level 20 (`Hard_mode.html`: "Any level 20 character on
  that account can choose ...").
- **Exceptions:** "Exceptions to this are spirits, bosses, and boss-like foes" (for NPC values tied
  to level).
- **The owner's ledger:** E14 (attribute points by level: agrees with the cumulative column, 45 at
  10, 95 at 15, 170 at 20). R51 (attribute points from level-ups: agrees). R46 (pre-Searing level 10
  is convention, not a cap: agrees - the Level page sets no area cap; D10 needs level 20 in
  pre-Searing).

### A3. Kill experience (experience per foe)

- **Pages read:** `Experience.html`, `Kill.html`, `Boss.html`, `Henchman.html`.
- **What it is:** the experience a character gets when a foe dies.
- **What starts it:** a foe dies. `Kill.html`: "To kill is to cause a target to die through the use
  of damage, health degeneration, life stealing or other effects. For PvE, it will result in the
  party gaining experience and/or loot. For PvP, it will result in the party gaining experience
  and/or Balthazar faction."
- **What it reads:** "The amount of experience gained from killing creatures depends on three
  factors: The character's level relative to that of the foe killed. The number of nearby party
  members. Under certain circumstances, nearby NPCs can also share. Various experience multipliers
  (e.g. foes generate 50% more experience in Hard mode)." Eligibility (below). Whether the foe is a
  boss, summoned, or resurrected.
- **What it changes:** the experience total. "In addition, experience gain is capped at 280 points
  per foe before applying any multipliers."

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

  "If the slain creature was level 0:"

  | Character level | Experience gained |
  |---|---|
  | 5 | 5 |
  | 4 | 10 |
  | 3 | 15 |
  | 2 | 20 |
  | 1 | 25 |

- **Who it belongs to:** each eligible character; shared among "nearby party members". The page
  gives only the one-member and two-member columns; it does not state the rule for three or more
  members, nor the distance that makes a member "nearby". `Henchman.html` (Tablet of Wisdom quote):
  "henchman [sic] take their share of the spoils of each mission, including experience points and
  loot."
- **How long it lasts:** permanent (experience is never lost).
- **Eligibility, quoted:** "To gain experience for a kill, you typically need to aggro that foe or
  any other member of its group if it is in one. This can be done with various ways: having it within
  aggro radius at some point. Note that the foe needs to be hostile. Passive foes will not count.
  attacking from a distance using a ranged weapon such as a longbow and hitting (obstructed line of
  sight will not count) using a spell (even if it is a projectile spell and the line of sight is
  obstructed). using a skill targeting a team member that is already considered as taking part in the
  fight at the moment the skill is used. Allies such as the Fire Imp will not work. Skills having an
  effect during the fight but used before the fight such as Retribution will not make you eligible for
  experience gain. having a summoned ally attack that foe."
- **Interactions:** "You do not gain experience for killing summoned allies (such as minions or
  spirits) nor PvE foes that have been resurrected (such as Roaring Ethers)." Multipliers (A4).
  Death Penalty is removed by the experience (A13). Boss kills also give the party a +2% Morale Boost
  and recharge all skills (`Boss.html`, A14).
- **Exceptions and unsure wording:** "typically need to aggro"; "Under certain circumstances, nearby
  NPCs can also share" (the circumstances are not given). The share for parties above two is not
  given.
- **The owner's ledger:** E10 ("Per-foe XP depends on three factors (character and foe level among
  them)": agrees). R43/E11 (aggro bubble): the wiki ties kill experience to having aggroed the foe or
  its group - same bubble, no conflict.

### A4. Experience multipliers

- **Pages read:** `Experience.html`, `Scroll.html`, `Hard_mode.html`, `Bounty.html`,
  `Boss.html`, the scroll pages (A5).
- **What it is:** factors applied to kill experience.
- **What starts it:** a kill under the factor.
- **What it reads:** boss or not, hard mode or not, active party bonus, active Nightfall bounty for the
  foe's type.
- **What it changes:** "The following factors increase the amount of experience gained according to
  the tables above: Boss kills double the experience gain. Hard mode kills grant 1.5 times the
  experience. Kills while under the influence of experience scrolls increase the experience gained by
  1.5 to 3 times. Nightfall bounties double the experience gained from killing foes. These bonuses
  stack multiplicatively and are capped at 3.5x." `Scroll.html`: "Scrolls stack multiplicatively with
  Nightfall bounties and the hard mode experience bonus; however, the experience multiplier is capped
  at 350%." `Hard_mode.html`, Buffs: "Party members are automatically granted a buff that boosts
  earned experience by 50%." `Bounty.html`: bounties "supply you with double experience (in normal
  mode)". `Boss.html`: "Killing a boss yields twice the experience compared to non-bosses of the same
  level." The cap of 280 per foe applies "before applying any multipliers" (A3).
- **Who it belongs to:** hard mode buff: each party member; scroll: the party; bounty: the character
  who took it (A5, B5).
- **How long it lasts:** per its source (A5, B5); hard mode buff for the hard mode run.
- **Interactions:** the boss bonus also feeds scroll endings (Hunter's/Slayer's end if the party fails
  to kill a boss for 5 minutes).
- **Exceptions:** the bounty pages state "double XP" only in their normal mode text (B5). The
  Death leveling table (A10) gives 560 experience per death to a monster, above the 280 cap; the page
  does not say why.
- **The owner's ledger:** no R or E line on multipliers.

### A5. Party bonus and experience scrolls

- **Pages read:** `Party_Bonus.html`, `Scroll.html`, `Scroll_of_Adventurer's_Insight.html`,
  `Scroll_of_Berserker's_Insight.html`, `Scroll_of_Hero's_Insight.html`,
  `Scroll_of_Hunter's_Insight.html`, `Scroll_of_Rampager's_Insight.html`,
  `Scroll_of_Slayer's_Insight.html`, `Scroll_of_the_Lightbringer.html`,
  `Adventurer's_Insight.html`, `Berserker's_Insight.html`, `Hunter's_Insight.html`.
- **What it is:** "Party Bonus ... Skill type. This type of skill is activated for the entire party
  by one member using the relevant consumable, with two exceptions (Party Mode and Party Time!). This
  is one of the skill types where only one skill of the type can affect a creature at once. Should a
  new skill of the type be applied, the old is lost. These skills have no other traits and effects
  from them cannot be removed." "Experience scrolls are items which increase the experience the party
  gains from kills."
- **What starts it:** a party member uses the scroll ("This bonus can only be gained when a party
  member uses a Scroll of ...").
- **What it reads:** kills by the party (for the kill-based endings).
- **What it changes:** combat experience, per the list (every row):

  | Party Bonus | Description (in-game) | Campaign |
  |---|---|---|
  | Adventurer's Insight | "Party Bonus. (10 minutes.) Your party gains +50% XP from combat." | Core |
  | Berserker's Insight | "Party Bonus. Your party gains triple XP from combat. Ends if your party fails to kill a foe for 30 seconds." | Core |
  | Hero's Insight | "Party Bonus. (10 minutes.) Your party gains double XP from combat." | Core |
  | Hunter's Insight | "Party Bonus. Your party gains 175% XP from combat. Ends if your party fails to kill a boss for 5 minutes." | Core |
  | Lightbringer's Insight | "Party Bonus. (10 minutes.) Your party gains triple XP from combat." | Nightfall |
  | Party Mode | "Party Bonus. Ain't no time like party time." | Core |
  | Party Time! | "Party Bonus. (3 minutes.) Excellent! You gain double points towards the Party Animal title track when using festive items." | Core |
  | Rampager's Insight | "Party Bonus. Your party gains double XP from combat. Ends if your party fails to kill a foe for 30 seconds." | Core |
  | Slayer's Insight | "Party Bonus. Your party gains 250% XP from combat. Ends if your party fails to kill a boss for 5 minutes." | Core |

  `Scroll.html` restates: Adventurer's "1.5x experience gain for 10 minutes"; Hunter's "1.75x
  experience gain, lasts until party fails to kill a boss for 5 minutes"; Rampager's "2x experience
  gain, lasts until party fails to kill an enemy for 30 seconds"; Hero's "2x experience gain for 10
  minutes"; Slayer's "2.5x experience gain, lasts until party fails to kill a boss for 5 minutes";
  Berserker's "3x experience gain, lasts until party fails to kill an enemy for 30 seconds";
  Lightbringer "3x experience gain for 10 minutes".
- **Who it belongs to:** the party.
- **How long it lasts, what ends it:** "The effect remains active until the duration expires, a new
  scroll is activated, or the party changes zones." Plus the per-scroll kill endings above.
- **Interactions:** "stack multiplicatively with Nightfall bounties and the hard mode experience
  bonus; however, the experience multiplier is capped at 350%" (the rare scroll pages: "While in hard
  mode, this scroll will stack multiplicatively with the inherent 150% experience bonus. However, the
  total experience increase is capped at 350%."). Bosses drop scrolls ("bosses drop experience
  scrolls (excluding Scroll of the Lightbringer)" - `Boss.html`).
- **Exceptions:** "These scrolls cannot be used in PvP; when you attempt to use them, you receive the
  message "This item cannot be used in competitive missions"." The Adventurer's scroll page: "This
  type of scroll is often used in power leveling, where a level 20 character kills high level foes
  while in the same party as a low level character".
- **The owner's ledger:** none.

### A6. Quest experience and quest rewards

- **Pages read:** `Quest_reward.html`; the quest tables of `Kurzick_faction.html` and
  `Luxon_Faction.html`.
- **What it is:** what completing a quest gives.
- **What starts it:** a quest is completed (the reward is given by the NPC; the page does not state
  the trigger more exactly).
- **What it reads:** the quest's reward; the character's campaign for attribute quests.
- **What it changes:** "Most quests reward a standard amount of gold and experience, depending on the
  campaign and the location. For example, almost all the quests in Factions given outside Shing Jea
  Island yield 3,000 experience and roughly 200 gold." "A small number of quests reward a skill
  point." "Allegiance rank points: quests in Factions might provide Luxon or Kurzick allegiance
  points. Promotion rank points: quests in Nightfall might provide Sunspear or Lightbringer promotion
  points. Reputation rank points: quests in Eye of the North might provide Asura, Deldrimor, Ebon
  Vanguard, or Norn reputation points." "Each campaign offers two quests which provide 15 attribute
  points each. These quests are only available to characters native to the campaign, so each
  character can earn only 30 attribute points (in addition to those earned by increasing level)."
  Skills, items, weapons, reward trophies and heroes are also listed as rewards. The faction quest
  tables (every row) are in B1.
- **Who it belongs to:** the character completing the quest (the page does not speak of party
  sharing).
- **How long it lasts:** permanent.
- **Interactions:** quest experience removes Death Penalty ("completing a vanquish or quest all
  count" - `Death_Penalty.html`). Weekly bonuses double some affiliation quest rewards (D24).
- **Exceptions:** "A few offer rare items, which can be identified to raise their merchant value, but
  will not contribute towards the Wisdom title."
- **The owner's ledger:** R55 (a quest affects only the quest log - never travels the character):
  the reward page speaks only of rewards; no conflict. E13 (skill-point quests): see A11.

### A7. Mission completion rewards

- **Pages read:** `Master's_Reward.html` (serves the Cooperative Mission page).
- **What it is:** the reward for meeting a cooperative mission's primary and bonus objectives.
- **What starts it:** the mission's primary objective is met (and each bonus objective level).
- **What it reads:** campaign, mode (normal/hard), which objective levels were met, first completion.
- **What it changes:** "Completion of a mission and its bonus objective(s) will reward a skill point,
  a certain amount of experience, gold (except normal mode Prophecies missions) per objective
  completed (exact amounts listed below). With the exception of skill points, the rewards are doubled
  in hard mode. Certain missions will also reward affiliation points - in Factions and Nightfall,
  these rewards are only given on the first completion. Along with this, completion of all primary and
  bonus objectives advances the Protector and Guardian titles."
  - Prophecies, normal mode: "Mission completion: 1,000 XP and 1 skill point. Bonus completion: 1,000
    XP." Hard mode: "Mission completion: 2,000 XP, 500 [gold icon stripped] and 1 skill point. Bonus
    completion: 2,000 XP, 500 [gold icon stripped] and 1 skill point."
  - Factions ("Most missions are timed. Some missions reward Kurzick or Luxon points."), normal mode:
    "Mission completion: 1,000 XP, 100 and 1 skill point. Expert's reward: 1,500 XP, 150 and 1 skill
    point. Master's reward: 2,000 XP, 200 and 1 skill point." Hard mode: "Mission completion: 1,000
    XP, 200 and 1 skill point. Expert's reward: 2,000 XP, 300 and 1 skill point. Master's reward:
    3,000 XP, 500 and 1 skill point." (the plain numbers are gold, icon stripped)
  - Nightfall ("A number of Sunspear or Lightbringer points are awarded depending on the region and
    difficulty of the mission for each level of completion."), normal mode: "Mission completion: 1,000
    XP, 100 and 1 skill point. Expert's reward: 1,500 XP, 150 and 1 skill point. Master's reward:
    2,000 XP, 200 and 1 skill point." Hard mode: "Standard reward: 1,000 XP, 200 and 1 skill point.
    Expert's reward: 2,000 XP, 300 and 1 skill point. Master's reward: 3,000 XP, 500 and 1 skill
    point."
  - Eye of the North ("No bonus goals."), normal mode: "First time completion: 2,500 XP, 1,000-5,000
    reputation points with the associated group. Repeated completion: 2,500 XP, 100-300 reputation
    points." Hard mode: "First time completion: 2,500 XP, 1,500-7,500 reputation points (1.5 times the
    Normal mode rewards). Repeated completion: 2,500 XP, 150-450 reputation points (1.5 times the
    Normal mode rewards)."
- **Who it belongs to:** each character: "Rewards in Prophecies, Factions and Nightfall are given once
  per character. Eye of the North missions have no bonus objectives, but can be repeated for a reduced
  reward."
- **How long it lasts:** permanent; the once-per-character record is kept with the character.
- **Interactions:** Protector (D5) and Guardian (D6) titles; Sunspear/Lightbringer points (C2, C3);
  EotN reputation (C4); skill points (A11). "Since missions are repeatable, the player does not have
  to attain the bonus objectives or Master's reward on the first attempt."
- **Exceptions:** the page's own text contradicts itself: "the rewards are doubled in hard mode", yet
  its Factions hard mode "Mission completion" lists 1,000 XP as in normal mode and its EotN rows give
  2,500 XP in both modes. "The November 13, 2008 update added Sunspear and Lightbringer title points
  as part of the rewards for completion of Nightfall missions."
- **The owner's ledger:** E13 ("One per Cooperative Mission completion (bonus objectives add more in
  Factions/Nightfall)": agrees; the wiki also gives a skill point for the hard mode Prophecies bonus).
  E15/R52 (missions): no conflict.

### A8. Vanquish reward

- **Pages read:** `Vanquisher.html` (also served as `Vanquish.html`).
- **What it is:** the reward when every counted foe of a hard mode explorable area is dead.
- **What starts it:** the last counted foe of the area dies in hard mode (D3).
- **What it reads:** the number of foes defeated; the region.
- **What it changes:** "You will then be rewarded with both experience and gold equal to 5 times the
  number of foes defeated in the area. In some regions, you will earn additional reputation with the
  local population: Guild Wars Factions: Kurzick or Luxon faction equal to 50 times the number of
  foes killed are awarded in areas in the Echovald Forest or the Jade Sea respectively, regardless of
  which nation controls the area at the time. Guild Wars Nightfall: Sunspear or Lightbringer points
  equal to 5 times the number of foes are awarded in areas in Istan/Kourna and Vabbi/the Desolation
  respectively. Guild Wars Eye of the North: reputation rewards are equal to 5 times the number of
  foes - Norn points are awarded in the Far Shiverpeaks, Vanguard in the Charr Homelands, and Asura on
  the Tarnished Coast. (There are no vanquishing rewards that progress the Deldrimor rank.)"
- **Who it belongs to:** the page does not say whether each party member or the party receives it;
  it says "you".
- **How long it lasts:** permanent. "Specific weekly bonuses can increase these rewards. An area can
  be vanquished multiple times, allowing you to repeat an area to gain the rewards."
- **Interactions:** Vanquisher title (D3); Death Penalty removal by the experience; "Faction or
  reputation points are awarded for vanquishing since the November 13, 2008 update."
- **The owner's ledger:** E174 (Vanquisher): no conflict.

### A9. Storybook experience

- **Pages read:** `Storybook.html`.
- **What it is:** a per-character book item whose pages fill as tasks are done; "Most storybooks can
  be submitted to a historian or scribe in exchange for rewards."
- **What starts it:** the book is turned in to its NPC (in an outpost or town; the page names no
  place).
- **What it reads:** the pages filled. "Only the primary mission is required to add a page in each of
  the seven campaign-oriented books". "If there are more than one of the same book in a player's
  inventory, only the one in the most lead spot will be filled out."
- **What it changes:** experience and other rewards: "The seven campaign storybooks yield at least
  495,000 experience, 517,500 if Young Heroes of Tyria is given to Gordon Ecker. The four Eye of the
  North books contributes another 300,000 experience."
- **Who it belongs to:** one character: "Storybooks are automatically customized; only the named
  character can fill them out and receive credit for handing them in." "Heroes in your party don't
  receive any experience from turned in books."
- **How long it lasts:** pages stay filled on the item; retroactive credit: "Visit the relevant NPC
  within 30 days and pay them 100 per task. You can extend that grace period by another 30 days if you
  complete another mission/dungeon from the same book (in Normal or Hard mode)."
- **Interactions:** Survivor (D9): "You can add nearly 60% progress towards completion of the Survivor
  title ... by saving all the primary books and turning them in at once". Sunspear/Lightbringer
  points (C2, C3), allegiance title points (B3), EotN reputation (C5).
- **The owner's ledger:** E10 lists storybooks as an experience source: agrees.

### A10. Experience and levels of NPCs, heroes and henchmen

- **Pages read:** `Level.html`, `Death_leveling.html`, `Henchman.html`, `Hero.html`,
  `Legendary_Defender_of_Ascalon.html`.
- **What it is:** non-player creatures also gain experience and level.
- **What starts it:** a creature kills a character ("Every time you die, the animal will gain XP
  according to the level difference between it and you").
- **What it reads:** the level difference.
- **What it changes:** the creature's level: "Much like player characters, NPCs can gain experience
  and level up, but not higher than 20." Death leveling table (every row; "assuming the player is
  level 20"):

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

  Heroes: "A hero can level up." "Heroes gain attribute points at the same rate as a player character,
  except they receive 15 additional points at level 10 and at level 15." Hero armour "automatically
  increases in armor rating with the hero level." Henchmen: "The level of a "henchie" depends on your
  current location. When you map travel to another town or outpost, henchmen who aren't available in
  that location drop from your team. The ones who remain will have the same level they normally would
  if you recruited them from the new location."
- **Who it belongs to:** the creature (a foe's level lives with the spawned body); a hero's level
  with the hero (account-owned).
- **How long it lasts:** for a foe, the page does not say beyond the copy; the Death leveling page
  says to "re-enter the area and hope for a better spawn", so a re-entered area spawns anew. For a
  hero, permanent.
- **Exceptions:** the "Exp gained per death" column is 560 for monster levels 5 to 9 and steps by 32;
  it is twice the 280 cap of A3 and the page does not explain the doubling. The pre-Searing method
  is marked obsolete ("Use the Vanguard Quests instead").
- **The owner's ledger:** none.

### A11. Skill points

- **Pages read:** `Skill_point.html`, `Star_of_Transference.html`, `Experience.html`.
- **What it is:** "a resource earned by gaining experience and used to purchase skills, craft certain
  consumables, acquire Envoy weapons, and activate Legionnaire Summoning Crystal. The number of
  unredeemed skill points can be viewed using the Hero panel."
- **What starts it:** a level-up; each 15,000 XP after level 20 (the first after 20 at 13,400, then
  +600 per point to 15,000 - A1); a cooperative mission completion (and Expert's and Master's in
  Factions and Nightfall); using a Star of Transference; certain quests.
- **What it changes:** "One skill point each time a character levels up; after reaching Level 20, they
  are awarded for every 15,000 experience points gained. One skill point for completion of a
  Cooperative Mission. In Factions and Nightfall, one additional skill point is awarded each for
  Expert's and Master's completion. Using a Star of Transference (consumable item). 14 skill points
  for Prophecies characters, 15 skill points for Factions characters or 13 skill points for Nightfall
  characters can be acquired by completing quests". The quest list as scraped: Prophecies - Ascalon
  (pre-Searing): "Tithe for Ashford Abbey (Prophecies characters only)"; Factions - Shing Jea Island:
  "A Formal Introduction and To Zen Daijun (Factions characters only)"; Kaineng City: "Welcome to
  Cantha (Prophecies or Nightfall characters only)", "Mayhem in the Market (Factions characters
  only)", "Battle in the Sewers, Closer to the Stars, Journey to Cavalon, Journey to House zu Heltzer,
  The Count's Daughter, To Tahnnakai Temple"; Echovald Forest: "The Convocation, The Defenders of the
  Forest, Into the Whirlpool"; Jade Sea: "Stolen Eggs, Journey to the Whirlpool, Taking Back the
  Palace". Star of Transference: "Uses remaining: 1 Double-click to gain a skill point." It is crafted
  for "250, 25, 25, 1" (icons stripped) by four NPCs with title requirements (Edwin - Stealth Agent;
  Kwat - Not Too Clumsy; Eyja - Slayer of Nightmares; Alcus Nailbiter - Gutsy Delver); "As this item
  requires a skill point to craft, its intended use is to transfer skill points between characters."
- **Who it belongs to:** one character.
- **How long it lasts:** until spent.
- **Interactions:** "PvP-only characters can earn skill points, but their only means of spending them
  is when crafting Envoy weapons." Hero skill points are separate (A12).
- **Exceptions:** the scraped quest list does not show the Prophecies-after-pre-Searing or Nightfall
  quests that make up 14 and 13 (the page's table lost them or does not list them).
- **The owner's ledger:** E13 (agrees on every number). R48 (agrees).

### A12. Hero skill points

- **Pages read:** `Hero_skill_point.html`.
- **What it is:** points spent at a hero skill trainer for skills of any profession, without gold or
  skill points; "Once a skill is purchased that way, it becomes unlocked for the account and learned
  by that character."
- **What starts it:** a rank gained in Sunspear, Lightbringer, Asura, Deldrimor, Ebon Vanguard or
  Norn; or a purchase.
- **What it changes:** "Each character can earn up to 33 hero skill points in Nightfall and 40 in Eye
  of the North; these can be used in either campaign. Nightfall: Two points for each Sunspear rank
  (the first two ranks earn one point each). Two points for each Lightbringer rank (the first rank
  earns only one point). Eye of the North: One point for each rank earned in the Asura, Deldrimor, Ebon
  Vanguard, and Norn title tracks. Nightfall and Eye of the North: You can also buy a hero skill point
  from any hero skill trainer for 1 and 1 (character) skill point. Trainers only offer this option if a
  character has no remaining hero skill points."
- **Who it belongs to:** one character.
- **How long it lasts:** until spent. "The only way to see how many hero skill points you have is to
  visit a hero skill trainer." "There is no limit to the number of points that can be purchased."
- **The owner's ledger:** none.

### A13. Death Penalty and its removal by experience

- **Pages read:** `Death_Penalty.html`, `Resign.html`, `Experience.html`.
- **What it is:** "an effect that decreases a character's maximum health and energy by 1-60%. It is
  acquired by dying and can be reduced by gaining experience in PvE and killing enemies in PvP,
  countered by Morale Boosts, or removed by consumables."
- **What starts it:** a character dies. "Each time a character dies they suffer a 15% DP in
  post-Searing PvE and many PvP areas. Consecutive deaths stack, up to a maximum of 60%. Pets in PvP
  suffer DP, but not those in PvE. The monster skill Touch of Dhuum inflicts 15% Death Penalty."
- **What it reads:** the area (pre-Searing, town during event, listed PvP maps), the cause of death,
  the time since the last resurrection.
- **What it changes:** maximum Health and Energy. Removal: "In PvP, killing an enemy player removes 2%
  DP for each living teammate. In PvE, gaining 75 experience will remove 1% DP: killing enemies
  (bosses give double XP plus a 2% morale boost), completing a vanquish or quest all count." Consumables
  (every row): "15%: Refined Jelly, Shining Blade Rations, Wintergreen Candy Cane"; "All DP: Peppermint
  Candy Cane"; party-wide: "5-15%: Four-Leaf Clover (amount is random and applies to the entire
  party)", "15%: Oath of Purity", "All DP, adds 10% Morale Boost: Powerstone of Courage". Skills:
  "Asuran Scan can remove 5% Death Penalty from the caster if its target dies while hexed with the
  skill." "During The Nightman Cometh, players in Spirit Form can use Reversal of Death to remove 5%
  Death Penalty from another party member."
- **Who it belongs to:** one character (and its pets in PvP).
- **How long it lasts, what ends it:** "Death Penalty is reset when the party enters an outpost. when
  the party resigns, even if the resign doesn't move the party to an outpost. between PvP matches."
  `Resign.html`: "In PvE, party members (including heroes) will appear to die. However, there is no
  associated Death Penalty and resignation never affects progress towards the Survivor title. While in
  an Eye of the North mission which starts from an explorable area, resigning will place the party back
  in the explorable area ... and remove all Death Penalty."
- **Interactions:** "In Hard mode, Resurrection Shrines will not work if every party member has 60%
  Death Penalty; a wipe will return your team to the last town or outpost." Vanquishing: "Should every
  member of your party reach 60% Death Penalty before completely vanquishing the area, your party will
  be defeated". "Gaining experience and certain consumables will remove Death Penalty, but will not
  provide or increase your Morale Boost." Lucky: a Four-Leaf Clover that removes the full 15% adds 4
  Lucky points (D14). Sweet Tooth: some sweets usable only with Death Penalty or under 10% Morale Boost
  (D12).
- **Exceptions:** "Certain types of death never result in DP: Deaths in towns during Special events.
  Non-damage based PvE deaths due to game mechanics, e.g. due to Sulfurous Haze, crushing machines
  (e.g. in Sorrow's Furnace), or being hit by Boulders. Deaths in pre-Searing Ascalon. Deaths due to
  the effects of Vengeance, Unyielding Aura (PvP), "By Ural's Hammer!", or Death Pact Signet. Dying
  shortly after resurrection (5 seconds in PvP, 14 in PvE). Deaths in these PvP arenas or missions:
  The Crag, Alliance Battles, the Jade Quarry, and Fort Aspenwood." "Death Penalty does not affect PvE
  enemies, minions, spirits, or pets (with some exceptions), though pets can accumulate Death Penalty
  in PvP."
- **The owner's ledger:** R44, E12, E99, E100 (all agree). E96-E98, E101 (the arithmetic, measured):
  no conflict with the page.

### A14. Morale Boost (as earned by progress events)

- **Pages read:** `Morale_boost.html` (serves `Morale_Boost`), `Boss.html`.
- **What it is:** "an effect that increases your base Energy and Health by one to ten percent. It is
  not applied to energy or health from equipped armor or weapon sets, but is applied to the bonus
  energy from Energy storage."
- **What starts it:** "The following grants a Morale Boost to all party members unless otherwise
  noted." PvE, skill-recharging: "2%, whenever any boss dies. 2%, receiving the Favor of the Gods
  (character that paid) or "To courage" blessing from an avatar of a god. 2-5%, certain events during
  missions (e.g. slaying a Stone Summit Engineer). 10%, Seal of the Dragon Empire (user only). Removes
  all Death Penalty; adds 10% boost: Powerstone of Courage." PvE, not recharging: "5%: Rainbow Candy
  Cane, Honeycomb. 10%: Pumpkin Cookie (user only), Elixir of Valor." PvP: "Holding the Tower Flag
  Stand in GvG for 2 minutes gives a 10% Morale Boost. The Morale Boost also grants the team's Guild
  Lord an additional +300 maximum Health for the rest of the match." "Morale Boost based on time spent
  killing all foes in The Elite Zaishen Battle arena. In the other Heroes' Ascent arenas, killing the
  enemy Ghostly Hero will give a Morale Boost."
- **What it changes:** base Health and Energy; for the first list, also "These sources of Morale
  Boosts also recharge skills". `Boss.html`: "The party receives a +2% Morale Boost and all skills are
  instantly recharged."
- **Who it belongs to:** each party member (unless "user only").
- **How long it lasts:** "Both Morale Boosts and Death Penalties remain until the party enters an
  outpost." Capped: "Morale Boosts are capped at +10%; Death Penalty at -60%."
- **Interactions:** "Morale boosts will counter the amount of Death Penalty. If the boost amount is
  greater than the penalty, the difference is added as a Morale Boost." "Resurrection Signet, Sunspear
  Rebirth Signet, and Celestial skills require a Morale Boost to recharge." Boss allies: "When they
  die, the party receives a standard morale boost and you can capture their skills." In a form or
  disguise "the Morale Boost does not increase the health and energy, only the skills will be
  recharged."
- **The owner's ledger:** E109 ("A boss's death is a +2 morale boost to every party member and the
  only thing that recharges Resurrection Signet short of a zone"): **disagrees in part** - the wiki
  lists other skill-recharging morale boosts (avatar blessing, mission events, Seal of the Dragon
  Empire, Powerstone of Courage). E107 (Resurrection Signet recharges on a morale boost): agrees.
  E100 (boosts capped at +10, remain until outpost): agrees. E111 (102 at a boss kill, 104 at an
  objective): agrees with 2% boss and "2-5%" mission events.

## B. Faction

### B1. Kurzick faction and Luxon faction

- **Pages read:** `Kurzick_faction.html`, `Luxon_Faction.html`, `Faction.html`,
  `Faction_reward.html`, `Allegiance.html`.
- **What it is:** "a representation of the efforts you have made in support of the Kurzicks [Luxons],
  and by extent your reputation with the Kurzicks [the Luxon Armada]. Your current amount of ...
  faction can be seen on the faction tab of the Hero panel."
- **What starts it (seven ways, Kurzick; Luxon mirrored):** "Completing quests in the Echovald Forest
  region [Jade Sea]. Completing the Arborstone, Eternal Grove, and Unwaking Waters missions [Boreas
  Seabed, Gyala Hatchery, and Unwaking Waters] the first time per character. Playing in the Kurzick
  challenge missions (Altrumm Ruins and Amatz Basin) [Zos Shivros Channel and The Aurios Mines].
  Killing foes in Urgoz's Warren [The Deep]. Obtaining Blessing of the Kurzicks [Luxons] from a ...
  Priest outside of most cities or outposts controlled by Kurzick [Luxon], and then killing foes while
  in the explorable area the blessing was obtained. Price is 100 if you are Kurzick, and 150 if you are
  Luxon (50 for a bribe, 100 for the blessing; you also gain Kurzick faction for the bribe), and the
  blessing will disappear if you change zones. Vanquishing explorable areas in the Echovald Forest [Jade
  Sea]. Trading in Imperial faction."
- **What it changes:** the unspent faction total. Quest tables (every row; Faction, Experience, Gold):

  Kurzick, around House zu Heltzer:

  | Quest | Faction | Experience | Gold | Given by | Location |
  |---|---|---|---|---|---|
  | Artistic Endeavors | 750 | 3000 | 250 | Jun | House zu Heltzer |
  | The Beak of Darkness | 750 | 3500 | 275 | Rutger zu Heltzer | House zu Heltzer |
  | The Ancient Forest | 750 | 3000 | 250 | Scholar Andrej | House zu Heltzer |
  | -> The Experimental Weaponsmith | 750 | 3000 | 250 | Scholar Andrej | House zu Heltzer |
  | Melodic Gaki Flute | 750 | 3000 | 250 | Vasili Lutgardis | House zu Heltzer |
  | -> Discord Wallow Lyre | 750 | 3000 | 250 | Vasili Lutgardis | House zu Heltzer |
  | -> Rhythm Drinker Drum | 750 | 3000 | 250 | Vasili Lutgardis | House zu Heltzer |
  | Song and Stone | 1000 | 5000 | 350 | Count zu Heltzer | House zu Heltzer |
  | Wardens On the March | 750 | 3000 | 250 | Rutger zu Heltzer | House zu Heltzer |
  | Envoy of the Dredge | 750 | 3000 | 250 | Moleneaux | Ferndale |
  | -> Temple of the Dredge | 750 | 3000 | 250 | Moleneaux | Ferndale |
  | -> Revolt of the Dredge | 750 | 3000 | 250 | Moleneaux | Ferndale |
  | Kurzick Supply Lines | 400 | 2000 | 150 | Supplymaster Konrad | Ferndale |
  | Scouting Ferndale | 400 | 2000 | 150 | Forestmaster Vasha | Ferndale |
  | Total | 10050 | 47500 | 3625 | | |

  Luxon, around Cavalon:

  | Quest | Faction | Experience | Gold | Given by | Location |
  |---|---|---|---|---|---|
  | Challenge of Strength | 750 | 3000 | 250 | Captain Elora | Cavalon |
  | The Halcyon Job | 1000 | 5000 | 250 | Captain Lexis | Cavalon |
  | -> Protect the Halcyon | 750 | 3000 | 250 | Captain Lexis | Cavalon |
  | Attack the Kurzicks! | 750 | 3000 | 250 | Captain Juno | Cavalon |
  | Night Raiders | 750 | 3000 | 250 | Captain Juno | Cavalon |
  | Luxon Supply Lines | 400 | 2000 | 150 | Supplymaster Keleos | Archipelagos |
  | The Jade Arena | 400 | 2000 | 150 | Arena Master Portus | Archipelagos |
  | Scouting Maishang Hills | 400 | 2000 | 150 | Scoutmaster Theron | Maishang Hills |
  | Charting the Jade Sea | 500 | 5000 | 200 | Sekai the Mapmaker | Maatu Keep |
  | Total | 5700 | 28000 | 1900 | | |

  Spending (to a Kurzick Bureaucrat / Luxon Scavenger):

  | Method | Faction spent | Title points gained | Notes |
  |---|---|---|---|
  | Donate faction points to your guild ("Raise Alliance reputation") | 5,000 | 10,000 | "You must belong to a Kurzick-allied [Luxon-allied] guild. A character can create their own guild for this purpose." |
  | Exchange faction points for Amber Chunks [Jadeite Shards] | 5,000 | 5,000 | |
  | Exchange faction points for Passage Scrolls to Urgoz's Warren [the Deep] | 1,000 | 1,000 | |
  | Exchange faction points for Kurzick [Luxon] skills | 3,000 | 6,000 | "Your character must be a level 20 roleplaying character that is a Kurzick [Luxon] Supporter (rank 1)" |

  "Spending points for one faction causes an equal number of points to be deducted from both
  factions. There is no way to simultaneously farm both titles."

  Faction cap: "The faction cap is initially 10,000, and can be raised as high as 70,000 by completing
  various achievements."

  | Achievement | Faction cap increase |
  |---|---|
  | Complete Befriending the Kurzicks [Luxons] for the first time | 10,000 |
  | Complete Unwaking Waters from the Kurzick [Luxon] side for the first time (1) | 7,000 |
  | Defeat Urgoz [Kanaxai] for the first time | 10,000 |
  | Score 100 points in Altrumm Ruins [Zos Shivros Channel] for the first time | 1,000 |
  | Score 100 points in Amatz Basin [The Aurios Mines] for the first time | 1,000 |
  | Win a match for the Kurzicks [Luxons] in Fort Aspenwood for the first time | 5,000 |
  | Win a match for the Kurzicks [Luxons] in Jade Quarry for the first time | 5,000 |
  | Win an Alliance Battle for the Kurzicks [Luxons] for the first time | 5,000 |
  | Achieve rank 1 in the Friend of the Kurzicks [Luxons] title track | 5,000 |
  | Each additional rank in the Friend of the Kurzicks [Luxons] title track | 1,000 |

  (1) "One needs to also complete Arborstone and Eternal Grove [Boreas Seabed and Gyala Hatchery]."
- **Who it belongs to:** the account ("Each character can earn account-based faction points" -
  `Faction_reward.html`; "You have a maximum initial capacity of 10,000 unspent faction ... on your
  account" - `Kurzick_title.html`).
- **How long it lasts:** until spent; "Any further faction you earn after reaching the cap is wasted".
- **Interactions:** story gates: "To finish the Protector of Cantha title, you must do both: Get 10,000
  Luxon faction to complete Befriending the Luxons ... Get 10,000 Kurzick faction to complete
  Befriending the Kurzicks". Guild/alliance faction: "Your alliance's Kurzick or Luxon faction will
  decrease by 10% at midnight (UTC) each night". Allegiance of a guild is sworn by its leader at a
  faction ambassador (`Allegiance.html`). Colours: "Balthazar = Yellow, Kurzick = Blue, Luxon = Red,
  Imperial = Lavender".
- **The owner's ledger:** none.

### B2. Blessing of the Kurzicks / Blessing of the Luxons (kill faction)

- **Pages read:** `Bounty-like_blessing.html`, `Blessing_of_the_Kurzicks.html`.
- **What it is:** a bounty-like blessing bought from a priest at a resurrection shrine.
- **What starts it:** the priest is paid; then each qualifying kill.
- **What it reads:** "You gain faction for each level 20+ creature killed" ("Level 20+ creatures
  (excluding animals and summoned creatures)"); mode; for bosses, the number of foes killed.
- **What it changes:** "10 in normal mode and 20 in hard mode" per kill. "Bosses yield 125 faction in
  normal mode and 250 in hard mode after killing at least 13 foes (including the boss). Otherwise,
  Bosses killed in normal mode yield ten times the number of foes killed (e.g. if the boss is the fifth
  to die, you receive 50 points). In hard mode, this increases to a factor of 20."

  | Region | Offered by | Normal: Faction | Normal: Boss bonus cap | Hard: Faction | Hard: Boss bonus cap |
  |---|---|---|---|---|---|
  | Kaineng City (only in Pongmei Valley) | Kurzick Priests, Luxon Priests | 10 | 125 | 20 | 250 |
  | Echovald Forest | Kurzick Priests | (same row values) | | | |
  | The Jade Sea | Luxon Priests | (same row values) | | | |

  Health: the skill page: "Blessing. You have +25 maximum Health and +3 Health regeneration. You gain
  Kurzick faction for hunting in the area. Boss creatures provide bonus faction."
- **Who it belongs to:** the character who took it; faction goes to the account (B1).
- **How long it lasts:** "the blessing will disappear if you change zones" (B1).
- **Interactions:** "Kurzick foe deaths also count, e.g. during In the Army (Luxon)." "This blessing
  stacks with the Blessing of the Luxons, if available. You will gain a total of +50 health and +6
  health regeneration. You will also earn both Kurzick and Luxon faction, although you will have no way
  to take advantage of it (since opposing faction is lost when you donate)." Unlike Nightfall bounties
  "the benefits do not depend on the type of creature and do not grant additional experience".
- **Exceptions and unsure:** the two pages disagree on the health: `Bounty-like_blessing.html` says
  "a bonus of 100 health and one pip of health regeneration", the skill page "+25 maximum Health and
  +3 Health regeneration". Anomalies: priests offer the blessing again and take 100 for no benefit;
  experience and faction numbers sometimes display layered.
- **The owner's ledger:** none.

### B3. Allegiance rank (Friend of the Kurzicks / Friend of the Luxons titles)

- **Pages read:** `Kurzick_title.html` (also `Luxon_title.html`, `Allegiance_rank.html`).
- **What it is:** "a pair of title tracks ... earned for your account through the transfer of Kurzick
  faction or Luxon faction."
- **What starts it:** faction is transferred (spent) at a Kurzick Bureaucrat or Luxon Scavenger, or a
  storybook is turned in.
- **What it changes:**

  | Tier | Rank names | Faction transferred | Faction cap increase |
  |---|---|---|---|
  | 1 | Kurzick/Luxon Supporter (1) | 100,000 | 5,000 |
  | 2 | Friend of the Kurzicks/Luxons (2) | 250,000 | 6,000 |
  | 3 | Companion of the Kurzicks/Luxons (3) | 400,000 | 7,000 |
  | 4 | Ally of the Kurzicks/Luxons (4) | 550,000 | 8,000 |
  | 5 | Sentinel of the Kurzicks/Luxons (5) | 875,000 | 9,000 |
  | 6 | Steward of the Kurzicks/Luxons (6) | 1,200,000 | 10,000 |
  | 7 | Defender of the Kurzicks/Luxons (7) | 1,850,000 | 11,000 |
  | 8 | Warden of the Kurzicks/Luxons (8) | 2,500,000 | 12,000 |
  | 9 | Bastion of the Kurzicks/Luxons (9) | 3,750,000 | 13,000 |
  | 10 | Champion of the Kurzicks/Luxons (10) | 5,000,000 | 14,000 |
  | 11 | Hero of the Kurzicks/Luxons (11) | 7,500,000 | 15,000 |
  | 12 | Savior of the Kurzicks/Luxons (12) | 10,000,000 | 16,000 |

  (The tier table's cap column and the page's sentence differ: "The first rank increases the faction
  cap by 5,000, each subsequent rank increases it by 1,000", and B1's cap table says the same; the
  tier table's increasing column 5,000 ... 16,000 reads as cumulative.)

  | Method | Faction points spent | Title points gained |
  |---|---|---|
  | Donate faction points to your guild (1) ("Raise Alliance reputation") | 5,000 | 10,000 |
  | Exchange faction points for Amber Chunks or Jadeite Shards | 5,000 | 5,000 |
  | Exchange faction points for Passage Scrolls to either Urgoz's Warren or The Deep | 1,000 | 1,000 |
  | Exchange faction points for Kurzick or Luxon skills (2) | 3,000 | 6,000 |
  | Turning in Shiro's Return | None | 10,000-120,000 depending on mode and pages filled |
  | Turning in Young Heroes of Tyria | None | 16,000-90,000 depending on pages filled |

  (1) "You must be in a guild with allegiance to the appropriate faction". (2) "You must have at least
  rank 1 with the appropriate faction and be level 20".

  Effective attribute rank for allegiance skills:

  | Allegiance rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|---|
  | Effective attribute rank | 0 | 2 | 5 | 7 | 10 | 12 | 15 | 15 | 15 | 15 | 15 | 15 | 15 |
- **Who it belongs to:** the account ("Title type: Account").
- **How long it lasts:** permanent.
- **Interactions:** "Unlike other reputation titles, faction points you earn don't count directly to
  the title. You must earn the faction points, and then transfer them." Faction Support weekly bonus:
  "causes faction standing that is spent to be converted to twice as much title progress". Imperial
  faction 1:1 (B4). Kurzick and Luxon skills: "you cannot simultaneously equip both a Kurzick skill
  and a Luxon skill."
- **The owner's ledger:** E173 (account titles shared across characters): agrees.

### B4. Imperial faction

- **Pages read:** `Imperial_faction.html`.
- **What it is:** "a representation of the efforts you have made in support of the Dragon Empire".
- **What starts it:** "Alliance Battles, Competitive Missions, Fort Aspenwood, Jade Quarry".
- **What it changes:** the Imperial total. "There is a 100,000 Imperial faction limit per day, which
  is reset at 15:00 UTC (7:00 AM PST). The limit is doubled in Alliance Battles and Competitive
  Missions during their respective weekly bonuses." Exchange at Hei Tsu: "1:1 for Kurzick or Luxon
  faction; 3:1 for Balthazar faction". Cap: "the sum of the Kurzick and Luxon faction caps, allowing
  for a total cap of 140,000 faction."
- **Who it belongs to:** the page does not say character or account; it is shown on the Hero panel
  faction tab.
- **How long it lasts:** until exchanged; "Hei Tsu will take any Imperial faction you have, but will
  only reward up to relevant cap ... you will lose any faction over that cap." "The amount of
  Balthazar faction will be rounded down."
- **The owner's ledger:** none.

### B5. Balthazar faction (PvP)

- **Pages read:** `Balthazar_faction.html`, `Faction_reward.html`, `Unlock.html`.
- **What it is:** "reward points awarded to players in PvP battles. Faction is spent at a Priest of
  Balthazar who unlocks skills, weapon upgrades and runes to be used by PvP-only characters on the
  account."
- **What starts it:** a unique kill, a victory, a flawless victory or a streak in a PvP type; using a
  Flame item.
- **What it changes:**

  | PvP Arena | Unique kill | Victory | Flawless victory | 5 consecutive | Notes |
  |---|---|---|---|---|---|
  | Ascalon Arena, Shing Jea Arena, Sunspear Arena | 10 | 10 | 10 | 10 | "Your character must be between levels 1 and 10 to enter." |
  | Shiverpeak Arena | 20 | 20 | 20 | 20 | "Your character must be between levels 1 and 15 to enter." |
  | Random Arenas, Codex Arena | 40 | 50 | 50 | 50 | "Your character must be level 20 to enter." |
  | Heroes' Ascent | 40 | 200 to 800 | 200 | - | "Reward depends on the map, early maps award 200 faction, later maps (the so called "Gold Maps") 400, and the Hall of Heroes awards 800 faction for victory." |
  | Guild versus Guild | 40 | 1,000 to 4,000 | 200 to 800 | - | "Actual reward depends on guild rating, the minimum given at rating 1,000, the maximum at rating 1,600." |
  | Competitive Mission | 10 | - | - | - | "Faction is given per kill not unique kill. You can also exchange 3 Imperial faction for 1 Balthazar." |
  | Alliance battle | 20 | - | - | - | same note |
  | Training Arena, Zaishen Challenge, Zaishen Elite | 40 | 50 | 50 | 50 (only possible in Zaishen Elite) | "only 2,000 faction may be earned from the Training Arenas and/or Zaishen Challenge combined, and only 6,000 faction (only 4,000 if 2,000 has already been earned from Training Arenas and/or Zaishen Challenge) from the Zaishen Elite each 24 hours." |
  | Dragon Arena | 40 | 50 | 50 | 50 | "Only during the Anniversary Celebration, Canthan New Year, and Dragon Festival." |
  | Rollerbeetle Racing | - | 50 | 50 | 50 | same events; "First place counts as a flawless victory, second place or worse counts as a loss." |
  | Costume Brawl | 40 | 5 per point | - | ? | "Halloween only. Both teams are also awarded 20 faction per point scored." |
  | Dwayna Vs Grenth | 100 | 50 | 50 | 50 | "Wintersday and Wintersday in July only." |
  | Dwayna Vs Grenth (automated tournament) | 40 | 1,000 to 4,000 | 200 to 800 | - | "Wintersday only." |

  Items: "Flame of Balthazar: 1,000 faction; Golden Flame of Balthazar: 3,000 faction". Spending:
  "Tournament Token: 1,000 faction each; Zaishen Key: 5,000 faction each"; unlocks (E3).
- **Who it belongs to:** the account: "Faction is recorded per account and can only be kept up to a
  limited cap, initially 10,000 faction. Once the cap is met the account stops earning faction. The
  cap may be increased by gaining ranks in the Gladiator, Hero, Champion, Commander or Codex title
  tracks. Maximum faction cap is 250,000 = 10,000 (initial) + 60,000 (max Gladiator) + 60,000 (max
  Hero) + 60,000 (max Champion) + 60,000 (max Commander or max Codex)."
- **How long it lasts:** until spent. "You have reached perfection in the eyes of Balthazar" at the
  cap; "You do not receive any message for reaching the daily cap".
- **Interactions:** Imperial 3:1 (B4); PvP weekly bonuses double it (D24).
- **The owner's ledger:** none (R41: PvP is last; no conflict).

## C. Promotion and reputation (character titles earned by kills, quests and missions)

### C1. Nightfall bounties

- **Pages read:** `Bounty.html`, `Insect_Hunt.html`, `Corsair_Bounty.html`.
- **What it is:** "blessings that you can get in Guild Wars Nightfall from certain NPCs found at most
  resurrection shrines in the campaign. They supply you with double experience (in normal mode) and a
  certain amount of title points (for Sunspear/Lightbringer titles) per kill of a special type of
  creature in the area."
- **What starts it:** the NPC is spoken to; then each kill of the bounty's type.
- **What it reads:** the creature's family or army; first kill or not; mode; region; the character's
  rank (cap).
- **What it changes:** experience x2 for that type (normal mode) and promotion points. Skill text
  (Insect Hunt): normal "You gain double XP from insects and earn 1..7 Sunspear promotion points for
  each insect you slay." hard "You earn 4..8 Sunspear promotion points for each insect you slay. When
  you slay a insect boss, you gain 4..8 additional Sunspear promotion points (maximum 100..200) for
  each insect slain while under the effects of this bounty."

  Sunspear bounty points:

  | Region | Offered by | Normal: Points | Normal: Rank cap (1) | Hard: Points | Hard: Boss bonus cap (2) |
  |---|---|---|---|---|---|
  | Istan | Sunspear Scouts | 1 (3) | Sunspear Commander (6) | 4 | 100 |
  | Kourna | Wandering Priests | 4 | Sunspear Castellan (8) | 4 | 100 |
  | Vabbi | Sunspear Scouts, Vabbian Scouts | 7 | Sunspear Castellan (8) | 8 | 200 |
  | The Desolation | Ghostly Scouts | 7 | Sunspear Castellan (8) | 8 | 200 |

  (1) "In normal mode, bounties in that region are no longer available once your character achieves
  the listed rank." (2) "The maximum bonus points your character will receive from killing bosses."
  (3) "4 points during A Land of Heroes." (The scrape prints the Istan value "13"; the bounty skill
  pages give "Istan 1 (4/100)", so it is 1 with footnote 3.)

  Sunspear bounty by type: Corsair Bounty - Army: Corsairs; Giant Hunt - Family: Giants; Harpy Bounty
  - Family: Harpies; Heket Hunt - Family: Heket; Insect Hunt - Family: Insects and Family: Arachnids;
  Kournan Bounty - Army: Kournan military; Mandragor Hunt - Family: Mandragors; Minotaur Hunt -
  Family: Minotaurs; Monster Hunt - Family: Great beasts and Family: Behemoths; Plant Hunt - Family:
  Plants; Skale Hunt - Family: Skales; Skree Battle - Family: Harpies; Undead Hunt - Army: Undead.

  Lightbringer bounty points:

  | Region | Offered by | Normal | Hard | Boss bonus cap (1) |
  |---|---|---|---|---|
  | Kourna | Whispers Informants | 1 | 4 | 100 |
  | Vabbi | Whispers Informants | 2 | 6 | 150 |
  | The Desolation | Ghostly Priests | 2 | 6 | 150 |
  | Realm of Torment | Forgotten Wardens (2) | 2 | 6 | 150 |
  | Domain of Anguish | Whispers Informants | 2 | 8 | - |

  (1) "The maximum bonus points your character will receive from killing bosses." (2) "Whispers
  Informants in the Nightfallen Garden."

  Lightbringer bounty by type: Anguish Hunt - Army: Domain of Anguish creatures; Demon Hunt - Family:
  Demons; Dhuum Battle - Family: Dryders; Elemental Hunt - Family: Elementals; Margonite Battle -
  Army: Margonites; Menzies Battle - Family: Shadow Army; Monolith Hunt - Family: Graven Monoliths;
  Monster Hunt - Army: Torment creatures; Titan Hunt - Army: Nightfall / Realm of Torment Titans.
- **Who it belongs to:** the character who took the bounty.
- **How long it lasts:** the page does not say; the blessing pages of Factions say blessings disappear
  on zoning (B1), the bounty page does not.
- **Interactions:** "You only get title points for the first time you kill each enemy. If an enemy you
  already killed becomes resurrected, you will not gain title points for killing it again. However,
  you still gain title points even if the enemies do not give you experience (you must still be under
  the rank cap, see below)." "Most bounties in Istan become unavailable above a certain level, based on
  the level of the enemies in the zone." Hard mode: "Bounties and blessings in Factions, Nightfall,
  and Eye of the North give more points to their respective title" and allow ranks capped in normal
  mode (`Hard_mode.html`).
- **Exceptions:** "Lightbringer Bounty is not available after having achieved Lightbringer rank 1
  until you talk to the Seeker of Whispers in Chantry of Secrets." "The amount of Sunspear Points you
  gain per kill is different. The further you are in the game, the more Sunspear Points you get (it
  maxes at 7 points per kill in normal mode and 8 points per kill in hard mode)."
- **The owner's ledger:** none.

### C2. Sunspear rank

- **Pages read:** `Sunspear_title.html`.
- **What it is:** "Sunspear rank is gained per character by earning Sunspear promotion points."
- **What starts it:** "Completing quests that award Sunspear points. By killing specific creature types
  while under the effects of a bounty ... Turning in normal or hard mode copies of the Night Falls
  storybook to Captain Ahkenchu, with at least 9 pages filled. Turning in copies of the Young Heroes of
  Tyria storybook to Captain Ahkenchu, with at least 7 pages filled. Missions from Chahbek Village to
  Dasha Vestibule award Sunspear promotion points for each level of completion in both normal and hard
  modes. Getting the master's reward in all those missions in normal mode grants 585 Sunspear points.
  Getting the master's reward in all those missions in hard mode grants 2,340 Sunspear points.
  Defeating Corsair Guild Lords in the Dajkah Inlet Challenge Mission awards 50 Sunspear points each.
  Successfully vanquishing explorable areas in Istan or Kourna."
- **What it changes:**

  | Tier | Title | Promotion points |
  |---|---|---|
  | 1 | Sunspear Sergeant (1) | 50 |
  | 2 | Sunspear Master Sergeant (2) | 100 |
  | 3 | Second Spear (3) | 175 |
  | 4 | First Spear (4) | 300 |
  | 5 | Sunspear Captain (5) | 500 |
  | 6 | Sunspear Commander (6) | 1,000 |
  | 7 | Sunspear General (7) | 2,500 |
  | 8 | Sunspear Castellan (8) | 7,500 |
  | 9 | Spearmarshal (9) | 15,000 |
  | 10 | Legendary Spearmarshal (10) | 50,000 |

  "One hero skill point is awarded for attaining each of the first two ranks and two points for each of
  the other ranks, for a total of 18 points per character." PvE-only Sunspear skills become learnable;
  rank to effective attribute rank:

  | Sunspear rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
  |---|---|---|---|---|---|---|---|---|---|---|---|
  | Effective attribute rank | 0 | 3 | 6 | 9 | 12 | 15 | 15 | 15 | 15 | 15 | 15 |
- **Who it belongs to:** one character.
- **How long it lasts:** permanent.
- **Interactions:** "Upon attaining the rank of Sunspear Commander (rank 6), your character can no
  longer obtain Sunspear bounties in Istan without entering hard mode. Upon attaining the rank of
  Sunspear Castellan (rank 8), your character can no longer obtain Sunspear bounties offered in normal
  mode or turn in the normal mode Night Falls storybook." Story gate: "And a Hero Shall Lead Them"
  needs Sunspear General for Elonian characters. Elonian Support weekly bonus doubles points (D24).
- **Exceptions:** "Warning: This key section of the article is incomplete" (Acquisition). "The earlier
  missions (up to Dasha Vestibule) did not award Sunspear points until the 13 November 2008 update."
- **The owner's ledger:** none.

### C3. Lightbringer rank

- **Pages read:** `Lightbringer_rank.html`, `Lightbringer.html`.
- **What it is:** "The Lightbringer rank is gained per character by earning Lightbringer promotion
  points."
- **What starts it:** "Completing quests that award Lightbringer points. Killing specific creature
  types while under the effects of a bounty ... Turning in normal or hard mode copies of the Night Falls
  storybook to Source of Whispers, with at least 9 pages filled. Turning in a Young Heroes of Tyria
  storybook to Source of Whispers, with at least 7 pages filled. Completing missions for the first
  time; from the Grand Court of Sebelkeh onwards, you earn points for each level of completion, in both
  normal and hard modes. Obtaining the master's reward in all those missions in normal mode grants 855
  Lightbringer points. Obtaining the master's reward in all those missions in hard mode grants 2,025
  Lightbringer points. Vanquishing explorable areas in Vabbi or the Desolation."
- **What it changes:**

  | Tier | Title | Promotion points |
  |---|---|---|
  | 1 | Lightbringer (1) | 100 |
  | 2 | Adept Lightbringer (2) | 300 |
  | 3 | Brave Lightbringer (3) | 1,000 |
  | 4 | Mighty Lightbringer (4) | 2,500 |
  | 5 | Conquering Lightbringer (5) | 7,500 |
  | 6 | Vanquishing Lightbringer (6) | 15,000 |
  | 7 | Revered Lightbringer (7) | 25,000 |
  | 8 | Holy Lightbringer (8) | 50,000 |

  "One hero skill point is awarded for attaining rank 1 and two points for each of the other ranks,
  for a total of 15 points per character." Skills from the Seeker of Whispers: Lightbringer title
  effect (rank 1), Lightbringer's Gaze (rank 2), Lightbringer Signet (rank 3). Title effect
  progression (Lightbringer rank / damage reduction / + damage %): 1/1/5, 2/2/10, 3/3/15, 4/4/20,
  5/5/25, 6/6/30, 7/7/35, 8/8/40.
- **Who it belongs to:** one character.
- **How long it lasts:** permanent.
- **Interactions:** "There are no bounties for Lightbringer points in Istan." "You will not be able to
  obtain Lightbringer bounties after gaining the first rank in the title until you return to the
  Chantry of Secrets and speak to the Seeker of Whispers." "Once you have achieved rank 5 ... you may
  no longer turn in normal mode books to the Lightbringer Scrivener".
- **The owner's ledger:** none.

### C4. Eye of the North reputation blessings (Asuran Bodyguard, Dwarven Raider, Vanguard Patrol, Norn Hunting Party)

- **Pages read:** `Bounty-like_blessing.html`, `Asuran_Bodyguard.html`, `Norn_Hunting_Party.html`,
  `Boss_Bounty.html`.
- **What it is:** "Blessing. Earn [1...2] Asura [Norn] reputation point[s] for each creature your
  party slays in this area. After every 25 kills, you receive a random bonus."
- **What starts it:** an NPC at a resurrection shrine gives it ("Norn at Resurrection Shrines (after
  you beat them)"; "You must defeat each individual Norn once before they will give you the blessing or
  any shrine bonuses."); then each kill by the party.
- **What it reads:** kills by the party; the blessing rank; the mode; the total kill count (for boss and
  shrine bonuses); the creature level ("Level 15+ creatures").

  Blessing points (`Bounty-like_blessing.html`): Charr Homelands - Vanguard Patrol - Ascalonian
  Refugees, Ebon Vanguard Scouts; Depths of Tyria - Dwarven Raider - Beacons of Droknar; Far
  Shiverpeaks - Norn Hunting Party - Norn; Tarnished Coast - Asuran Bodyguard - Asura krewe members.
  "Reputation points per kill" (depends on blessing rank 1, 2, 3 or 4): normal "1 3 4 5", hard "2 4 5
  6"; "Boss bonus" (depends on kills): normal "50 100 200 250 300", hard "75 150 225 300 375 450";
  Targets "Level 15+ creatures".

  Points for bosses:

  | Total number of kills (including bosses) | Reputation points (Normal mode) | Reputation points (Hard mode) |
  |---|---|---|
  | 0-49 | 50 | 75 |
  | 50-99 | 100 | 150 |
  | 100-149 | 150 | 225 |
  | 150-199 | 200 | 300 |
  | 200-249 | 250 | 375 |
  | 250+ | 300 | 450 |

- **What it changes:** reputation points; blessing ranks: "Rank 2 ... an additional +2 reputation
  points per kill", "Rank 3 ... +3", "Rank 4 ... +4". Random bonuses (Asuran Bodyguard; hard mode in
  brackets): "You gain 10-80 Asura reputation points"; "Boss Bounty: For 5 minutes, you earn +200
  reputation points for the next boss you kill. (For 10 minutes, ... +300 ...)"; "Energy Channel: For
  60 seconds, you gain 5 Energy every time you kill a foe."; "Hunt Rampage: You earn double reputation
  points for each kill. This bonus ends if your party fails to kill an enemy for 45 seconds. (60
  seconds)"; "Hunt Point Bonus: For 60 seconds, you earn +4 / +6 / +10 reputation points per kill.";
  "Time Attack: If your party gets 10 kills in the next 150 seconds, you earn +200 reputation points.
  (... 200 seconds ... +300 ...)"; "Hunt Rank Up". Norn Hunting Party differs: "Hunt Point Bonus ...
  +5, +10, +15, +20"; "Strength of the Norn: For 60 seconds, you have +100 maximum Health. When Strength
  of the Norn ends, you gain 100 Health."; "You gain 10-120 Norn reputation points (20-180 in Hard
  Mode)". Boss Bounty page: "Boss Bounty is a Blessing that has a chance to be granted after every 25
  kills ... there is a chance to get it even when there are no bosses left in an area."

  Shrine bonuses (Asuran Bodyguard):

  | Kills | Reputation Normal | Reputation Hard | Maximum rank increase |
  |---|---|---|---|
  | 25-49 | 20 | 30 | 1 |
  | 50-74 | 40 | 55 | 2 |
  | 75-99 | 40 | 60, 90 | 3 |
  | 100-124 | 60 | 90 | 4 |
  | 125-149 | 60 | 90 | 4 |
  | 150+ | 100 | ? | 4 |
  | 175+ | ? | 150 | 4 |

  Shrine bonuses (Norn Hunting Party): 25-49: 20/30/1; 50-74: 40/60/2; 75-99: 40/60/3; 100-124:
  60/90/4; 125-149: 80/90/4; 150+: 100/150/4.

  Kill bonuses: both pages carry a "Kill bonuses" table (kills 25 to 425 in steps of 25, reputation
  normal and hard, maximum rank, and which random bonus values were seen); its cells are partly "?"
  and the scrape loses the column alignment, so it is recorded here as the page's own observation
  table and not re-typed: Asuran Bodyguard first rows "25 | 10, 15, 20 | 20, 25, 30 | 1", "50 | 30,
  35, 40 | ? | 2 | +2", "75 | 30, 35, 40 | 55 | 3 | +2"; Norn first rows "25 | 10, 15, 20 | 20, 25,
  30 | 1", "50 | 35, 40 | 50, 55, 60 | 2", "75 | 35, 40 | 50 | 3".

  Veteran blessing: "After every 25 kills, you receive the Energy Channel bonus. Received in Normal
  Mode by characters with an Asura rank of 8 or higher. Received in Hard Mode by characters with an
  Asura rank of 10."
- **Who it belongs to:** each character holding it; kills counted are the party's ("for each creature
  your party slays").
- **How long it lasts:** the page does not say what ends the base blessing; timed bonuses as quoted.
- **Exceptions:** "Bug. When you get the Hunt Rank Up bonus while you are dead, you will not get the
  next rank and the actual rank is removed." Norn: "If your party is granted a Hunting Party rank
  increase while you are dead, your own rank is reduced back to 1." "Tip: Do not rush to get bonuses
  from shrines. Collect them after killing each and every mob in the area." Like bounties: "do not
  grant additional experience".
- **The owner's ledger:** none.

### C5. Asura, Deldrimor, Ebon Vanguard and Norn ranks

- **Pages read:** `Asura_title.html`, `Deldrimor_Title_Track.html`, `Ebon_Vanguard_Title_Track.html`,
  `Norn_title.html`, `Reputation.html`, `Affiliation_rank.html`, `Title_effect.html`.
- **What it is:** per-character title tracks fed by reputation points ("Asura rank is gained per
  character by earning Asuran reputation points").
- **What starts it:** Asura: "Killing foes and obtaining shrine bonuses while under the effects of
  Asuran Bodyguard. Completing certain quests and dungeons. Winning in Polymock. Vanquishing areas in
  the Tarnished Coast. Turning in an at least half-completed Hero's Handbook or Master Dungeon Guide to
  Lexx. Giving Oggy Red Iris Flowers." Deldrimor: "Killing foes and obtaining shrine bonuses while
  under the effects of Dwarven Raider. Completing certain quests and dungeons. Completing the Kilroy
  Stonekin minigame. Turning in an at least half-completed Hero's Handbook or Master Dungeon Guide to
  Kodan." Ebon Vanguard: "Killing foes and obtaining shrine bonuses while under the effects of Vanguard
  Patrol. Completing certain quests. Repeating Hearts of the North quests will award 1,250 points each
  ... Wintersday only: Snowball Dominance awards 500 points. Repeating April Fools' Day only quests:
  Annihilator and Annihilator 2: Searing Day respectively award 1984 and 1995 points. Completing
  certain dungeons. Vanquishing areas in the Charr Homelands. Turning in an at least half-completed
  Hero's Handbook or Master Dungeon Guide to Gedrel of Ascalon." Norn: "Fighting Norn Resurrection
  Shrine NPCs to earn their respect. Killing foes and obtaining shrine bonuses while under the effects
  of Norn Hunting Party. Completing certain quests and dungeons. Winning in The Norn Fighting
  Tournament. Winning in The Leadfoot Race. Vanquishing areas in the Far Shiverpeaks. Turning in an at
  least half-completed Hero's Handbook or Master Dungeon Guide to Tyr the Skaald." EotN missions (A7).
- **What it changes:** all four share the thresholds 1,000 / 4,000 / 8,000 / 16,000 / 26,000 / 40,000
  / 56,000 / 80,000 / 110,000 / 160,000 for tiers 1 to 10:

  | Tier | Asura rank (max energy) | Deldrimor rank (bonus damage and health gain against a Destroyer) | Ebon Vanguard rank (armor rating / adrenaline gain) | Norn rank (max health) |
  |---|---|---|---|---|
  | 1 | Not Too Smelly (+7) | Delver (7) | Agent (+6 / +40%) | Slayer of Imps (+60) |
  | 2 | Not Too Dopey (+9) | Stout Delver (9) | Covert Agent (+7 / +55%) | Slayer of Beasts (+70) |
  | 3 | Not Too Clumsy (+11) | Gutsy Delver (11) | Stealth Agent (+8 / +70%) | Slayer of Nightmares (+80) |
  | 4 | Not Too Boring (+13) | Risky Delver (13) | Mysterious Agent (+9 / +85%) | Slayer of Giants (+90) |
  | 5 | Not Too Annoying (+15) | Bold Delver (15) | Shadow Agent (+10 / +100%) | Slayer of Wurms (+100) |
  | 6 | Not Too Grumpy (+15) | Daring Delver (15) | Underground Agent (+10 / +100%) | Slayer of Demons (+100) |
  | 7 | Not Too Silly (+15) | Adventurous Delver (15) | Special Agent (+10 / +100%) | Slayer of Heroes (+100) |
  | 8 | Not Too Lazy (+15) | Courageous Delver (15) | Valued Agent (+10 / +100%) | Slayer of Champions (+100) |
  | 9 | Not Too Foolish (+15) | Epic Delver (15) | Superior Agent (+10 / +100%) | Slayer of Hordes (+100) |
  | 10 | Not Too Shabby (+15) | Legendary Delver (15) | Secret Agent (+10 / +100%) | Slayer of All (+100) |

  "One hero skill point is awarded for attaining each rank. Used as the attribute for [the group's]
  skills." Rank 1 gives a title effect from an NPC (Edification, Stout-Hearted, Rebel Yell, Heart of the
  Norn). NPC services at ranks 3, 4, 5. Effective attribute rank (all four): rank 0..10 -> 0, 3, 6, 9,
  12, 15, 15, 15, 15, 15, 15.
- **Who it belongs to:** one character.
- **How long it lasts:** permanent.
- **Interactions:** "Characters who have reached rank 8 in the title ... can no longer accumulate ...
  reputation points in Normal mode except through quest rewards and receive Veteran [blessing] instead
  ... To achieve ranks 9 and 10, the points must be earned in Hard mode or through quests." Northern
  Support weekly bonus doubles points "excluding completed books" (D24). Deldrimor: "There are no
  vanquishing rewards that progress the Deldrimor rank" (A8).
- **Exceptions:** EV: "When originally introduced, displaying this title offered a stronger armor
  bonus, but only versus fire damage while in the Charr Homelands."
- **The owner's ledger:** none.

## D. Titles

### D1. Title (the general mechanism)

- **Pages read:** `Title.html` (also `Title_track.html`), `Hero_panel.html`.
- **What it is:** "A title is a text string that can be displayed under the name of a player's
  character in staging areas (i.e. guild halls, outposts, and towns). Titles represent achievements
  that you have made in the game."
- **What starts it:** the event of each track (D2 onward). "Title progress is recorded automatically;
  the player is not required to manually acknowledge or accept the progress. Progress is accumulated
  simultaneously for all applicable titles. There is no restriction on how many titles can be worked
  on at any one time. Title progress is not generally retroactive".
- **What it changes:** points and rank. "A title is divided into ranks (although some titles have only a
  single rank)." "Titles can be displayed by a character once a certain rank is reached. The minimum
  rank for this differs depending on the title. When a title is eligible for display, a checkbox
  appears to the left of the title progress bar on the Hero Panel. Checking it will display the name
  of the title's rank below the name of the character. In a staging area, anyone who hovers the mouse
  cursor over the character or targets the character will see the title. Only one title can be
  displayed at any one time."
- **Who it belongs to:** "There are two types of titles: character-based and account-based.
  Character-based titles are tied to one character only, while account-based titles can be seen on
  the lists of all characters in that account." Lists: character titles - Core: Cartographer (1),
  Drunkard, Guardian (1), Maxed Titles, Party Animal, Protector (1), Skill Hunter (1), Survivor, Sweet
  Tooth, Vanquisher (1); Prophecies: Legendary Defender of Ascalon; Nightfall: Lightbringer,
  Sunspear; Eye of the North: Asura, Deldrimor, Ebon Vanguard, Master of the North (2), Norn; All
  campaigns (3): Legendary Cartographer, Legendary Guardian, Legendary Skill Hunter, Legendary
  Vanquisher. Account titles (4) - Core: Champion, Codex, Gamer, Gladiator, Hero, Lucky, Treasure
  Hunter (5), Unlucky, Wisdom (5), Zaishen; Factions: Kurzick, Luxon; Nightfall, Eye of the North:
  Commander (6). Footnotes: (1) "There is a separate title track for each campaign"; (2) "For Eye of
  the North, the equivalents of Protector, Guardian, Cartographer and Vanquisher are all merged in this
  single title."; (3) "The account must have access to Prophecies, Factions and Nightfall"; (4)
  "Account titles except for 5 can be shown in the monument of "Honor" before being maxed."; (5)
  "Treasure Hunter and Wisdom title tracks were changed to account-wide titles in the 13 November 2008
  update."; (6) "Progress on this title is no longer possible."
- **How long it lasts:** permanent; Survivor is the one track whose progress restarts (D9).
- **Interactions:** "some titles also confer in-game effects or bonuses, either passively (i.e. the
  bonus is effective whether or not the title is displayed: Lucky and Unlucky, Treasure Hunter, and
  Wisdom) or actively (i.e. it has to be displayed for the bonus to take effect). Benefits from actively
  displayed titles also apply to heroes in your party. Some PvE-only skills scale with certain titles."
  Hero panel: "Titles tab tracks the progress of your character's titles. Check the adjacent box to
  display a title and enable any possible benefits it provides." Panel ordering: "grouped into three
  groupings: maxed titles, non-maxed titles that can be displayed (the first two ranks of the hero
  title are shown here even though they cannot be displayed), and titles that cannot yet be displayed.
  Each grouping is sorted by rank, then by percentage of completion to the next rank." Visibility:
  "the tracks appear only after earning points towards the title ... There are two exceptions: the
  Legendary Defender of Ascalon track only appears after attaining level 12 and Survivor after
  attaining level 5."
- **The owner's ledger:** R128 (one title displayed at a time: agrees). R129 ("Everyone can see a
  displayed title"): agrees, and the wiki narrows it to staging areas. E171, E172, E173 (agree). E23,
  E156-E161, E169 (the record and messages): no conflict. The ledger's "Still missing" row on Titles
  ("how points are earned per track, and the earning rates, are not") is answered by D2-D23 from the
  wiki.

### D2. Title effects (displayed titles that act)

- **Pages read:** `Title_effect.html`, `Lightbringer.html`.
- **What it is:** "Skill type. This type of skill is unique in that they are activated not from the
  skill bar, but by selecting the corresponding title to be displayed. Once selected, they grant a
  passive effect that cannot be removed. Only one can be active at a time ... they will not only
  affect its activator but also all their heroes."
- **What starts it:** the title is displayed.
- **What it changes (every row):** Edification - "Title. You have +5...15 maximum Energy in Asura
  territory." (Asura rank); Heart of the Norn - "+50...100 maximum Health in Norn territory." (Norn
  rank); Lightbringer - "For each rank of Lightbringer, you deal 5% more damage to and have +1 damage
  reduction against Abaddon and his demonic servants." (Lightbringer rank); Rebel Yell - "+5...10
  armor against Charr. You gain +25...100% adrenaline when you hit a Charr. You gain 2 Energy when you
  kill a Charr." (Ebon Vanguard rank); Stout-Hearted - "Whenever you use a skill against a Destroyer,
  it takes 5...15 damage and you gain 5...15 Health." (Deldrimor rank).
- **Who it belongs to:** the character and its heroes.
- **How long it lasts:** while displayed.
- **The owner's ledger:** none. (This entry is the mechanics model's; listed because titles feed it.)

### D3. Vanquisher and Legendary Vanquisher (and vanquishing an area)

- **Pages read:** `Vanquisher.html`, `Legendary_Vanquisher.html` (same page), `Hard_mode.html`.
- **What it is:** "The Vanquisher title tracks are granted to a character who clears all explorable
  areas of foes in hard mode. There is one single-tiered title track for each campaign."
- **What starts it:** an area is vanquished for the first time.
- **What it reads:** "To vanquish an area, you must defeat every primary foe that spawns in hard mode,
  which means you do not have to kill any of the following (and killing them does not add to the kill
  count unless noted): Summoned creatures (such as spirits or minions). Includes summoned animal
  companions (e.g. Drakes summoned by Charm Drake). Passive charmable animals, unless they become
  hostile (e.g. animal companions that are charmed by foes), which will add to the kill count. ...
  Popups or other types of hidden foes, unless you trigger them, which will add to the kill count.
  Resurrected foes." "Only areas marked on the World Map with a small helmet (that appears while the
  hard mode option has been selected in the Party Formation panel) can be vanquished."
- **What it changes:**

  | Title (1) | Campaign | Areas vanquished |
  |---|---|---|
  | Tyrian Vanquisher | Prophecies | 54 |
  | Canthan Vanquisher | Factions | 33 |
  | Elonian Vanquisher | Nightfall | 34 |

  (1) "These titles are distinct single-level tracks; each one counts towards the Kind of a Big Deal
  title track." Legendary Vanquisher: "Total maxed vanquisher 3". "If this is the first time you
  vanquished that area, your title track progresses and the hard mode map icon for the vanquished area
  will change from a red color to a gold color." Rewards: A8.
- **The kill counter (copy state):** "You can track your progress via the hard mode indicator icon,
  which appears in your effects monitor whenever you enter an explorable area in hard mode. In hard
  mode explorable areas that can be vanquished, the red bar stretches to reflect the fraction of
  already-spawned total; the number indicates the total killed so far; since the number you must kill
  is not fixed, the red bar can shrink even as the number killed increases." "Unlike bounties, the
  Vanquisher kill counter will include all enemy deaths, even those not caused by the player's party.
  This can happen when multiple groups of foes engage each other." Calling the counter: ""We have
  vanquished 0 foe[s]!" appears in team chat if you call the Vanquisher kill counter before the area
  has been vanquished. "We have vanquished every foe in the area!" appears in team chat if you call
  the Vanquisher kill counter after the area has been vanquished."
- **Who it belongs to:** the character (title, per-area first-vanquish record); the counter belongs to
  the copy of the map.
- **How long it lasts, what ends it:** the title: permanent. The counter: the run of the copy; failure:
  "Should every member of your party reach 60% Death Penalty before completely vanquishing the area,
  your party will be defeated and be returned to its originating outpost. In contrast, if you complete
  a vanquish and then trigger new spawns (e.g. from a quest), those foes are not counted as part of
  your total; you still get credit at the original number."
- **Interactions:** cartography, allegiance and promotion titles are earned alongside (tips).
  "Quests often change the type and quantities of enemies in any given area". "Unspawned popup foes do
  not need to be killed to vanquish the area, but they must be killed once they have spawned. However,
  if a Wurm has been spawned but it is underground at the time when the last foe has been killed
  (except for the Wurm), you will have vanquished the area even though the Wurm will pop back up."
  Party size per area depends on the outpost left from ("caravan vanquishing"); tables quoted below.
  Master of the North counts EotN vanquishes (D8).
- **Exceptions:** "Bug. The hard mode version of the World Map will mark all explorable areas in Tyria
  as if each is available for vanquishing, even if your character has only started either Prophecies
  or Eye of the North." "Anomaly. There is at least one area in which the kill counter might not
  properly reflect progress under some narrow conditions. For details, see the Wajjun Bazaar
  article." The Eye of the North table is marked: "Warning: This key section of the article is
  incomplete."
- **Explorable area kill counts** (every row of the page's tables):

  | campaign section | region | explorable area | average | min kills | max kills | notes |
  | Prophecies | Southern Shiverpeaks | Grenth's Footprint | 241 | 238 | 243 |  |
  | Prophecies | Ring of Fire Islands | Perdition Rock | 230 | 215 | 246 |  |
  | Prophecies | Crystal Desert | Diviner's Ascent | 135 | 108 | 159 |  |
  | Prophecies | Crystal Desert | Prophet's Path | 300 | 214 | 317 |  |
  | Prophecies | Crystal Desert | Salt Flats | 200 | 146 | 255 |  |
  | Prophecies | Crystal Desert | Skyward Reach | 162 | 162 | 178 |  |
  | Prophecies | Crystal Desert | The Arid Sea | 110 | 87 | 137 |  |
  | Prophecies | Crystal Desert | The Scar | 250 | 233 | 274 |  |
  | Prophecies | Crystal Desert | Vulture Drifts | 230 | 207 | 261 |  |
  | Prophecies | Southern Shiverpeaks | Dreadnought's Drift | 115 | 111 | 124 |  |
  | Prophecies | Southern Shiverpeaks | Frozen Forest | 310 | 304 | 323 |  |
  | Prophecies | Southern Shiverpeaks | Ice Floe | 207 | 187 | 233 |  |
  | Prophecies | Southern Shiverpeaks | Icedome | 130 | 120 | 141 |  |
  | Prophecies | Southern Shiverpeaks | Lornar's Pass | 286 | 270 | 301 |  |
  | Prophecies | Southern Shiverpeaks | Mineral Springs | 195 | 182 | 208 | There are hidden Azure Shadows in the cave leading towards the Ancient Seer, hidden Frost Wurms at Maw the Mountain Heart's spawn point, and an occasional hidden Juniper Bark near Pinesouls. |
  | Prophecies | Southern Shiverpeaks | Snake Dance | 350 | 300 | 418 |  |
  | Prophecies | Southern Shiverpeaks | Spearhead Peak | 215 | 208 | 234 |  |
  | Prophecies | Southern Shiverpeaks | Talus Chute | 395 | 375 | 420 |  |
  | Prophecies | Southern Shiverpeaks | Tasca's Demise | 93 | 78 | 109 |  |
  | Prophecies | Southern Shiverpeaks | Witman's Folly | 100 | 88 | 112 |  |
  | Prophecies | Maguuma Jungle | Dry Top | 55 | 50 | 62 |  |
  | Prophecies | Maguuma Jungle | Ettin's Back | 195 | 166 | 220 |  |
  | Prophecies | Kryta | Majesty's Rest | 65 | 44 | 85 | All the visible enemies are concentrated in the eastern half, so it is recommended to start from Temple of the Ages and approach from Talmark Wilderness. |
  | Prophecies | Maguuma Jungle | The Falls | 300 | 279 | 327 |  |
  | Prophecies | Maguuma Jungle | Tangle Root | 210 | 191 | 239 |  |
  | Prophecies | Maguuma Jungle | Sage Lands | 240 | 176 | 296 |  |
  | Prophecies | Maguuma Jungle | Silverwood | 210 | 185 | 221 |  |
  | Prophecies | Maguuma Jungle | Mamnoon Lagoon | 58 | 55 | 60 |  |
  | Prophecies | Maguuma Jungle | Reed Bog | 85 | 64 | 107 |  |
  | Prophecies | Kryta | Cursed Lands | 76 | 72 | 83 | There are a lot of hidden Grasping Ghouls. |
  | Prophecies | Kryta | Kessex Peak | 190 | 156 | 205 | Has hidden foes. |
  | Prophecies | Kryta | Nebo Terrace | 150 | 138 | 226 | There are hidden Spined Aloes in the northwestern area. |
  | Prophecies | Kryta | North Kryta Province | 185 | 126 | 241 | Has hidden foes. |
  | Prophecies | Kryta | Scoundrel's Rise | 68 | 63 | 105 |  |
  | Prophecies | Kryta | Watchtower Coast | 160 | 135 | 176 | There are usually a few hidden Spined Aloes near the Oakhearts. |
  | Prophecies | Kryta | Stingray Strand | 150 | 150 | 170 | Has hidden Large Spined Aloes throughout the area. |
  | Prophecies | Kryta | Tears of the Fallen | 64 | 64 | 72 | A group of Bog Skale Icetooths may be difficult to spot in the southwestern corner, across a gap from Arris Weston. |
  | Prophecies | Kryta | The Black Curtain | 230 | 207 | 306 | Has many hidden foes. |
  | Prophecies | Kryta | Twin Serpent Lakes | 185 | 171 | 194 | A Spined Aloe is hidden between Ancient Oakhearts. |
  | Prophecies | Northern Shiverpeaks | Anvil Rock | 233 | 209 | 252 |  |
  | Prophecies | Northern Shiverpeaks | Griffon's Mouth | 45 | 42 | 53 |  |
  | Prophecies | Northern Shiverpeaks | Iron Horse Mine | 180 | 160 | 194 |  |
  | Prophecies | Northern Shiverpeaks | Traveler's Vale | 196 | 163 | 191 | There are hidden Juniper Barks throughout the area. |
  | Prophecies | Northern Shiverpeaks | Deldrimor Bowl | 185 | 150 | 210 |  |
  | Prophecies | Ascalon | Ascalon Foothills | 55 | 51 | 59 |  |
  | Prophecies | Ascalon | Diessa Lowlands | 350 | 271 | 393 | There are many hidden groups of devourers on the eastern half of the map, with a large number of them closely-packed in the tar-filled northeastern end. As such, it is recommended to clear the rest of the map before venturing to the northeastern corner. |
  | Prophecies | Ascalon | Dragon's Gullet | 130 | 117 | 176 | Has hidden Devourers. |
  | Prophecies | Ascalon | Eastern Frontier | 190 | 180 | 216 | There are many hidden Devourer groups in this area, concentrated mostly in the southern half. |
  | Prophecies | Ascalon | Flame Temple Corridor | 100 | 96 | 122 | Has hidden Devourers. |
  | Prophecies | Ascalon | Old Ascalon | 245 | 200 | 304 | The Eastern portion has numerous Devourer and Crown of Thorns pop-ups. |
  | Prophecies | Ascalon | Regent Valley | 150 | 129 | 178 | There are many hidden Devourers in this area. |
  | Prophecies | Ascalon | Pockmark Flats | 170 | 135 | 234 | There are numerous Devourer pop-ups throughout the zone, with a large number in the northern valley surrounding the Searing Crystal. |
  | Prophecies | Ascalon | The Breach | 130 | 100 | 134 | Has hidden Devourers and Crown of Thorns. |
  | Prophecies | Kryta | Talmark Wilderness | 225 | 185 | 244 | There are hidden Fog Nightmares throughout the area, encountered either alone or in pairs. |
  | Prophecies (Beyond) | Kryta | Cursed Lands (War in Kryta) | 86 | 78 | 89 |  |
  | Prophecies (Beyond) | Kryta | Kessex Peak (War in Kryta) | (the page gives two numbers: 154, 186) | | | |
  | Prophecies (Beyond) | Kryta | Nebo Terrace (War in Kryta) | 240 | 205 | 272 |  |
  | Prophecies (Beyond) | Kryta | North Kryta Province (War in Kryta) | 190 | 166 | 213 |  |
  | Prophecies (Beyond) | Kryta | Scoundrel's Rise (War in Kryta) | 66-67 | 65 | 70 |  |
  | Prophecies (Beyond) | Kryta | Talmark Wilderness (War in Kryta) | 195 | 183 | 212 |  |
  | Prophecies (Beyond) | Kryta | The Black Curtain (War in Kryta) | 290 | 263 | 309 | There are a lot of hidden creatures in this area. |
  | Prophecies (Beyond) | Kryta | Twin Serpent Lakes (War in Kryta) | 135 | 121 | 150 |  |
  | Prophecies (Beyond) | Kryta | Watchtower Coast (War in Kryta) | 155 | 120 | 234 | Has hidden Peacekeepers and Spined Aloes. |
  | Factions | Kaineng City | Bukdek Byway | 135 | 63 | 228 |  |
  | Factions | Shing Jea Island | Zen Daijun (explorable area) | 163 | 160 | 166 |  |
  | Factions | Shing Jea Island | Sunqua Vale | 135 | 98 | 152 |  |
  | Factions | Shing Jea Island | Kinya Province | 115 | 83 | 146 |  |
  | Factions | Shing Jea Island | Minister Cho's Estate (explorable area) | 210 | 183 | 220 |  |
  | Factions | Shing Jea Island | Saoshang Trail | 33 | 28 | 37 |  |
  | Factions | Shing Jea Island | Panjiang Peninsula | 183 | 131 | 235 |  |
  | Factions | Shing Jea Island | Jaya Bluffs | 195 | 163 | 202 |  |
  | Factions | Shing Jea Island | Haiju Lagoon | 160 | 158 | 205 |  |
  | Factions | The Jade Sea | Boreas Seabed (explorable area) | 200 | 147 | 237 |  |
  | Factions | The Jade Sea | Unwaking Waters (explorable area) | 146 | 134 | 158 |  |
  | Factions | The Jade Sea | Gyala Hatchery (explorable area) | 195 | 183 | 209 |  |
  | Factions | The Jade Sea | Maishang Hills | 185 | 150 | 274 |  |
  | Factions | The Jade Sea | Archipelagos | 197 | 156 | 238 |  |
  | Factions | The Jade Sea | Mount Qinkai | 140 | 110 | 190 |  |
  | Factions | The Jade Sea | Rhea's Crater | 240 | 224 | 271 |  |
  | Factions | The Jade Sea | Silent Surf | 259 | 235 | 283 |  |
  | Factions | Echovald Forest | Arborstone (explorable area) | 309 | 245 | 372 |  |
  | Factions | Echovald Forest | The Eternal Grove (explorable area) | 241 | 226 | 256 |  |
  | Factions | Echovald Forest | Drazach Thicket | 225 | 207 | 281 |  |
  | Factions | Echovald Forest | Mourning Veil Falls | 215 | 200 | 227 |  |
  | Factions | Echovald Forest | Ferndale | 245 | 225 | 346 |  |
  | Factions | Echovald Forest | Melandru's Hope | 177 | 157 | 228 |  |
  | Factions | Echovald Forest | Morostav Trail | 297 | 269 | 318 |  |
  | Factions | Kaineng City | Pongmei Valley | 146 | 127 | 175 |  |
  | Factions | Kaineng City | Xaquang Skyway | 161 | 153 | 168 |  |
  | Factions | Kaineng City | Nahpui Quarter (explorable area) | 110 | 96 | 112 | Has hidden groups of Jade Brotherhood. |
  | Factions | Kaineng City | Raisu Palace (explorable area) | 255 | 242 | 264 |  |
  | Factions | Kaineng City | Shadow's Passage | 14 | 6 | 39 |  |
  | Factions | Kaineng City | Wajjun Bazaar | 220 | 70 | 271 |  |
  | Factions | Kaineng City | Shenzun Tunnels | 240 | 180 | 256 |  |
  | Factions | Kaineng City | Sunjiang District (explorable area) | 205 | 195 | 210 |  |
  | Factions | Kaineng City | Tahnnakai Temple (explorable area) | 125 | 121 | 134 |  |
  | Factions (Beyond) | Kaineng City | Bukdek Byway (Winds of Change) | 132 | 132 | 132 |  |
  | Factions (Beyond) | Shing Jea Island | Haiju Lagoon (Winds of Change) | 75 | 56 | 94 |  |
  | Factions (Beyond) | Shing Jea Island | Minister Cho's Estate (Winds of Change) | 200 | 182 | 243 |  |
  | Factions (Beyond) | Echovald Forest | Morostav Trail (Winds of Change) | 272 | 268 | 275 |  |
  | Factions (Beyond) | Kaineng City | Pongmei Valley (Winds of Change) | 124 | 120 | 127 |  |
  | Factions (Beyond) | The Jade Sea | Rhea's Crater (Winds of Change) | 207 | 207 | 207 |  |
  | Factions (Beyond) | Kaineng City | Shadow's Passage (Winds of Change) | 31 | 22 | 39 |  |
  | Factions (Beyond) | Kaineng City | Shenzun Tunnels (Winds of Change) | 218 | 216 | 220 |  |
  | Factions (Beyond) | The Jade Sea | Silent Surf (Winds of Change) | 225 | 225 | 225 |  |
  | Factions (Beyond) | Kaineng City | Sunjiang District (Winds of Change) | 168 | 140 | 195 |  |
  | Factions (Beyond) | Shing Jea Island | Zen Daijun (Winds of Change) | 297 | 254 | 339 |  |
  | Nightfall | Istan | Plains of Jarin | 209 | 188 | 229 |  |
  | Nightfall | Istan | Cliffs of Dohjok | 121 | 113 | 201 |  |
  | Nightfall | Istan | Zehlon Reach | 243 | 222 | 264 |  |
  | Nightfall | Istan | Fahranur, The First City | 220 | 196 | 244 |  |
  | Nightfall | Istan | Lahtenda Bog | 401 | 356 | 611 |  |
  | Nightfall | Istan | Issnur Isles | 350 | 339 | 361 |  |
  | Nightfall | Istan | Mehtani Keys | 246 | 210 | 281 |  |
  | Nightfall | Kourna | Bahdok Caverns | 281 | 258 | 304 |  |
  | Nightfall | Kourna | Barbarous Shore | 177 | 153 | 201 |  |
  | Nightfall | Kourna | Arkjok Ward | 324 | 279 | 368 |  |
  | Nightfall | Kourna | Dejarin Estate | 249 | 230 | 268 |  |
  | Nightfall | Kourna | The Floodplain of Mahnkelon | 232 | 200 | 281 |  |
  | Nightfall | Kourna | Gandara, the Moon Fortress | 94 | 64 | 124 |  |
  | Nightfall | Kourna | Jahai Bluffs | 281 | 251 | 310 |  |
  | Nightfall | Kourna | Marga Coast | 292 | 254 | 330 |  |
  | Nightfall | Kourna | Sunward Marches | 297 | 267 | 327 |  |
  | Nightfall | Kourna | Turai's Procession | 195 | 163 | 219 |  |
  | Nightfall | Vabbi | Garden of Seborhin | 261 | 214 | 307 |  |
  | Nightfall | Vabbi | Holdings of Chokhin | 234 | 220 | 248 |  |
  | Nightfall | Vabbi | Resplendent Makuun | 182 | 150 | 206 |  |
  | Nightfall | Vabbi | The Hidden City of Ahdashim | 231 | 205 | 257 |  |
  | Nightfall | Vabbi | The Mirror of Lyss | 204 | 158 | 261 |  |
  | Nightfall | Vabbi | Forum Highlands | 289 | 243 | 334 |  |
  | Nightfall | Vabbi | Vehjin Mines | 173 | 139 | 212 |  |
  | Nightfall | Vabbi | Vehtendi Valley | 242 | 225 | 259 |  |
  | Nightfall | Vabbi | Yatendi Canyons | 212 | 191 | 232 |  |
  | Nightfall | Vabbi | Wilderness of Bahdza | 168 | 159 | 176 |  |
  | Nightfall | The Desolation | Crystal Overlook | 196 | 190 | 201 |  |
  | Nightfall | The Desolation | Joko's Domain | 382 | 326 | 438 |  |
  | Nightfall | The Desolation | The Shattered Ravines | 310 | 278 | 341 |  |
  | Nightfall | The Desolation | The Alkali Pan | 300 | 281 | 326 |  |
  | Nightfall | The Desolation | The Sulfurous Wastes | 329 | 237 | 421 |  |
  | Nightfall | The Desolation | Poisoned Outcrops | 227 | 176 | 277 |  |
  | Nightfall | The Desolation | The Ruptured Heart | 240 | 236 | 243 |  |
  | Eye of the North | Far Shiverpeaks | Varajar Fells | 502 | 463 | 541 |  |
  | Eye of the North | Far Shiverpeaks | Jaga Moraine | 271 | 251 | 290 |  |
  | Eye of the North | Far Shiverpeaks | Ice Cliff Chasms | 152 | 141 | 163 |  |
  | Eye of the North | Far Shiverpeaks | Norrhart Domains | 258 | 229 | 286 |  |
  | Eye of the North | Far Shiverpeaks | Bjora Marches | 236 | 220 | 252 |  |
  | Eye of the North | Far Shiverpeaks | Drakkar Lake | 429 | 330 | 527 |  |
  | Eye of the North | Tarnished Coast | Verdant Cascades | 288 | 268 | 308 |  |
  | Eye of the North | Tarnished Coast | Sparkfly Swamp | 332 | 310 | 353 |  |
  | Eye of the North | Charr Homelands | Sacnoth Valley | 429 | 390 | 468 |  |
  | Eye of the North | Tarnished Coast | Magus Stones | 389 | 367 | 409 |  |
  | Eye of the North | Charr Homelands | Grothmar Wardowns | 217 | 189 | 240 |  |
  | Eye of the North | Charr Homelands | Dalada Uplands | 292 | 278 | 306 |  |
  | Eye of the North | Tarnished Coast | Arbor Bay | 469 | 375 | 563 |  |
  | Eye of the North | Tarnished Coast | Riven Earth | 280 | 260 | 299 |  |
  | Eye of the North | Tarnished Coast | Alcazia Tangle | 229 | 220 | 237 |  |

  Text between the tables, quoted: Prophecies - "Total gold reward accumulated from vanquishing these
  areas averages to about 49." "The War in Kryta versions of explorable areas contain significantly
  harder foes than their regular counterparts." "All areas in Prophecies other than Watchtower Coast
  can be vanquished with a full party of 8 players." Factions - "about 30"; "The Winds of Change
  versions ... significantly harder foes"; "The areas on the Western and Eastern halves of Shing Jea
  Island can only be vanquished with a maximum party size of 4 or 6 respectively." Nightfall - "about
  42"; "Vanquishing all areas will grant approximately 21k Sunspear points and 20k Lightbringer points
  in addition to any bounties taken." "All areas in Istan can be vanquished with a full party of 8
  players." Eye of the North - "about 24".

  Larger party sizes, Prophecies: Yak's Bend - 6 - "all Ascalon areas."; Temple of the Ages - 8 -
  "WEST: all western Kryta areas and Maguuma Jungle areas. EAST: all eastern Kryta areas (except
  Watchtower Coast), Northern Shiverpeaks areas and Ascalon areas."; Camp Rankor or Deldrimor War Camp -
  8 - "Dreadnought's Drift and Lornar's Pass."; Mouth of Torment (requires Nightfall) - 8 - "all Crystal
  Desert areas, using the teleporter in Crystal Overlook to enter the Arid Sea." Nightfall: Beknur
  Harbor or Blacktide Den - 8 - "Zehlon Reach."; Dajkah Inlet - 8 - "Plains of Jarin." ("Dockmaster
  Dimedeh will teleport the party to Kamadan: all players, any henchmen available in Kamadan, and up
  to three heroes per player (maximum of six, for two players)."). Post-mission caravans: Blacktide
  Den - Sunspear Great Hall - "Same as Dajkah Inlet above (players, henchmen available in the hall, and
  up to three heroes per player)."; Venta Cemetery - Kamadan - "Same as Dajkah Inlet above (players,
  local henchmen, up to three heroes per player)."; Abaddon's Gate - Kamadan - "Players only (speak to
  Volatiss in the Throne of Secrets to be transported back to Istan)."
- **The owner's ledger:** E174 (agrees: 54 / 33 / 34, Legendary at three). E170 (Tyrian Vanquisher 54
  areas: agrees).

### D4. Cartographer and Legendary Cartographer

- **Pages read:** `Cartographer.html`, `Legendary_Cartographer.html` (same page).
- **What it is:** "a title awarded to a character who explores 100% of each continent's map. There are
  separate title tracks for each campaign".
- **What starts it:** map fog is uncovered by the character's position ("push" against the edges;
  "smaller remote pieces requires to stand in a specific spot, sometimes looking toward a specific
  direction or waiting a few moments").
- **What it changes:**

  | Tier | Prophecies title | Factions title | Nightfall title | Exploration of continent |
  |---|---|---|---|---|
  | 1 | Tyrian Explorer | Canthan Explorer | Elonian Explorer | 60% |
  | 2 | Tyrian Pathfinder | Canthan Pathfinder | Elonian Pathfinder | 70% |
  | 3 | Tyrian Trailblazer | Canthan Trailblazer | Elonian Trailblazer | 80% |
  | 4 | Tyrian Cartographer | Canthan Cartographer | Elonian Cartographer | 90% |
  | 5 | Tyrian Master Cartographer | Canthan Master Cartographer | Elonian Master Cartographer | 95% |
  | 6 | Tyrian Grandmaster Cartographer | Canthan Grandmaster Cartographer | Elonian Grandmaster Cartographer | 100% |

  Legendary Cartographer: "Total maxed cartographer 3"; "obtains the title Legendary Cartographer
  automatically once all three continent-specific cartography titles are obtained."
- **Who it belongs to:** one character.
- **How long it lasts:** permanent.
- **Interactions:** "There is some leeway built into the three titles: uncovering the entire map would
  add up to more than 100% on each continent." "Watching the Fort Aspenwood ... and the Jade Quarry
  ... cinematics unfogs areas". Master of the North counts EotN map percent (D8).
- **Exceptions:** "If you're struggling to uncover a spot ... give a spin to your camera, it sometimes
  triggers the uncovering." "Minor known portal jump and gate glitch locations provide additional
  small bonus points".
- **The owner's ledger:** E170 (Cartographer 600/700/800/900/950/1000 per-mille: agrees with
  60...100%).

### D5. Protector

- **Pages read:** `Protector.html`.
- **What it is:** "an indication of a character's completion of all primary and secondary objectives
  of all missions in a campaign ... The missions must be completed in normal mode."
- **What starts it:** a mission completed at the required reward level in normal mode.
- **What it changes:**

  | Title | Campaign | Missions completed | Required reward level |
  |---|---|---|---|
  | Protector of Tyria | Prophecies | 25 | Primary objectives and bonus |
  | Protector of Cantha | Factions | 13 | Master's reward |
  | Protector of Elona | Nightfall | 20 | Master's reward |

  "Prophecies: complete all mission and bonus objectives in normal mode (you may complete the bonus
  objectives separately)."
- **Who it belongs to:** one character.
- **How long it lasts:** permanent.
- **Exceptions:** "Bug. The descriptions for these titles omits the fact that the objectives must be
  completed in Normal Mode."
- **The owner's ledger:** E170 (Protector of Tyria 25: agrees).

### D6. Guardian and Legendary Guardian

- **Pages read:** `Guardian_(title).html`, `Legendary_Guardian.html` (same page). (`Guardian.html`
  is the Monk skill.)
- **What it is:** "awarded to characters who complete each Cooperative Mission (including any
  secondary objectives) in hard mode."
- **What starts it:** "Characters earn one point of progress towards the campaign's Guardian title
  each time they complete a mission and its secondary bonus objectives in hard mode."
- **What it changes:** Guardian of Tyria - Prophecies - 25 - Primary objectives and bonus; Guardian of
  Cantha - Factions - 13 - Master's reward; Guardian of Elona - Nightfall - 20 - Master's reward.
  Legendary Guardian: "Total maxed Protector and Guardian 6".
- **Who it belongs to:** one character. **Lasts:** permanent.
- **The owner's ledger:** E170 (Guardian of Tyria 25: agrees).

### D7. Skill Hunter and Legendary Skill Hunter

- **Pages read:** `Skill_Hunter.html`, `Legendary_Skill_Hunter.html` (same page).
- **What it is:** "a character-based, campaign-specific title earned by acquiring all elite skills
  found in that campaign."
- **What starts it:** "Simply acquiring an elite skill will contribute to the appropriate title track"
  - by Signet of Capture or by an elite tome (E1, E2).
- **What it changes:**

  | Title (1) | Campaign | Elite skills (2, 3) |
  |---|---|---|
  | Tyrian Elite Skill Hunter | Prophecies | 90 |
  | Canthan Elite Skill Hunter | Factions | 120 |
  | Elonian Elite Skill Hunter | Nightfall | 140 |

  (1) "Each of the title tracks in the rows above are separate titles." (2) "There are 40 core elite
  skills which will count towards all three title tracks when captured." (3) "The 10 Anniversary
  skills count towards each title without raising the maximum count, giving Skill Hunter leeway.
  However, acquiring these skills is conditional." Legendary Skill Hunter: "Total maxed skill hunter
  3". "Campaign-specific elites count towards that continent's title only: Prophecies-only: 60
  (Tyria) Factions-only: 90 (Cantha) Nightfall-only: 110 (Elona)". "Among the PvE-only elites, the
  three norn blessings do not count for the title, but the anniversary skills do."
- **Who it belongs to:** one character. **Lasts:** permanent.
- **Exceptions:** "Anomaly. To complete the Elonian Skill Hunter title, you must own Factions".
  "Lightbringer Signet was considered an elite until the August 7, 2008 update. Until it was fixed in
  the July 14, 2011 update, players who achieved the Elonian Skill Hunter used to show 141/140".
- **The owner's ledger:** E170 (Tyrian Elite Skill Hunter 90: agrees).

### D8. Master of the North

- **Pages read:** `Master_of_the_North.html`.
- **What it is:** "represents a character's quest and dungeon accomplishments in Guild Wars Eye of the
  North."
- **What starts it:** first completions, map uncovered, vanquishes in EotN.
- **What it changes:**

  | Tier | Title | Mastery points |
  |---|---|---|
  | 1 | Adventurer of the North | 100 |
  | 2 | Pioneer of the North | 200 |
  | 3 | Veteran of the North | 350 |
  | 4 | Conqueror of the North | 550 |
  | 5 | Master of the North | 750 |
  | 6 | Legendary Master of the North (Max rank) | 1,000 |

  | First time completion of... | Mode | Points | Count | Total |
  |---|---|---|---|---|
  | Each repeatable primary quest | Normal mode | 5 | 11 | 55 |
  | | Hard mode | 10 | 11 | 110 |
  | Each dungeon | Normal mode | 10 | 18 | 180 |
  | | Hard mode | 20 | 18 | 360 |
  | Uncovering each percent of the EotN map | (Either) | 1 | 100 (1) | 100 (1) |
  | Vanquishing each explorable area | Hard mode | 15 | 15 | 225 |
  | Total Possible | | | | 1031 (1) |

  (1) "It is possible to uncover more than 100% of the map, adding up to four additional points: one
  from thorough scraping and three more via portal jumping."
- **Who it belongs to:** one character. **Lasts:** permanent.
- **Exceptions:** "The game does not provide you a list that makes it easy to see which tasks remain
  for your character." "Like all PvE titles earned by individual accomplishments, only the maxed
  title can be added to the "Honor" monument."
- **The owner's ledger:** none.

### D9. Survivor (Indomitable, Legendary Survivor)

- **Pages read:** `Survivor.html` (also `Legendary_Survivor.html`), `Resign.html`.
- **What it is:** "a prestige title earned by avoiding death." "This title measures your greatest
  amount of consecutive experience gained without dying."
- **What starts it:** experience gained (A1); a counted death restarts the run.
- **What it changes:**

  | Tier | Title | Experience gained between deaths |
  |---|---|---|
  | 1 | Survivor | 140,600 |
  | 2 | Indomitable Survivor | 587,500 |
  | 3 | Legendary Survivor | 1,337,500 |

  "The special command "/deaths" shows the amount of experience since your last death. The Hero Panel
  ... shows the greatest continuous amount of experience gained without dying. If you die, the number
  in the hero panel will remain the same until your current progress surpasses the amount shown on the
  bar."
- **Who it belongs to:** one character. "PvP-only characters cannot progress in this title".
- **What resets it:** "Only deaths that increase the /deaths counter will halt progress". Deaths that
  do not reset: "Programmed deaths: Cinematic deaths. Triggered deaths during the Factions and
  Nightfall tutorial quests. Instant death mechanics (e.g. due to crushing traps, the Sulfurous Haze,
  boulders, and skill triggers like Death Pact Signet). Ending or exiting deaths: Deaths due to mission
  failure (i.e. due to loss of mission-critical NPCs or locations) Resignation (using /resign). Some
  special event deaths: Dying in towns and outposts (i.e. non-instanced areas) ... Dying in certain
  special event PvP contests, such as the Dragon Arena. Deaths which occur during festival quests
  offered by the Rift Warden and first 2 Halloween quests in The Underworld from Mad King's Steward.
  Special situations: Losing all health while brawling (however, you will die if you fail to STAND UP
  or resign before passing out). Deaths incurred during missions from the Bonus Mission Pack." Deaths
  that reset: "Losing all health due to damage, degeneration, or sacrifice; counts both in PvE and PvP.
  This includes deaths from damage caused by an interactive object ... This also includes dying during
  the PvP portion of Ascalon Academy ... The Junundu you are in loses all health. Deaths due to losing
  all health during certain mini-games and special events ... Snowball Dominance, Polymock (if you are
  using your last available Polymock piece), Brawling (if you fail to fill your energy bar for STAND
  UP! in time when knocked out), The Hearts of the North quests ..., Annihilator and Annihilator 2:
  Searing Day". Not playing: "Dying during certain mission cinematics, most notably the one at the end
  of Vizunah Square, during which time any party minions become unbound and then attack team members."
  "If your character experiences one of the deaths which reset the progress toward the Survivor title
  while you are in a state of disconnection (connection is lost, but you are still logged in), the
  death will still occur and reset the Survivor title."
- **How long it lasts:** the best run is kept; the current run restarts from 0 at a counted death:
  "Prior to the March 3, 2011 update a character was required to accumulate all 1,337,500 experience
  points without any death from the time of character creation ... That update made it so that
  progress would merely be reset to 0 instead".
- **Interactions:** storybooks (A9). "Deaths and experience when adventuring with a Mercenary Hero with
  the same name as a Survivor candidate has no effect on the status of that character."
- **The owner's ledger:** E170 (Survivor id 9), E171 (Survivor appears at level 5): agree. R42
  (disconnection) - the wiki says a reset-type death while disconnected but still logged in still
  counts; no ledger line speaks of it.

### D10. Legendary Defender of Ascalon

- **Pages read:** `Legendary_Defender_of_Ascalon.html`.
- **What it is:** "a title which can only be obtained by reaching level 20 in Ascalon (pre-Searing)".
- **What starts it:** a level gained while in pre-Searing.
- **What it changes:** one tier: "Legendary Defender of Ascalon - Level in pre-Searing 20".
  "Reaching level 20 requires a total of 140,600 experience points (XP)."
- **What it reads:** "Players can only progress this title while in pre-Searing Ascalon. Characters
  from the Nightfall and Factions campaign cannot get the title. Characters from the Prophecies campaign
  cannot get the title if they leave Pre-Searing by starting the Ascalon Academy mission."
- **Who it belongs to:** one character. **Lasts:** permanent.
- **Interactions:** "The progress in this title is displayed on the Titles tab of the Hero panel after
  the character reaches level 12." Lieutenant Langmar's daily quests "become available to players once
  they reach level 10" and "scale both in difficulty and rewards relative to the level of the player".
- **Exceptions:** "This is the only title with any restrictions on completion."
- **The owner's ledger:** E170 (LDoA 20 levels: agrees), E175 (only Prophecies-only character title:
  agrees), R46 (pre-Searing level 10 a convention: agrees).

### D11. Drunkard

- **Pages read:** `Drunkard.html`.
- **What it is:** "A character's progress in the Drunkard title track is determined by the amount of
  alcohol they consume."
- **What starts it:** an alcoholic drink is consumed.
- **What it changes:** Tier 1 Drunkard 1,000; Tier 2 Incorrigible Ale-Hound 10,000. "You progress the
  title by consuming any of a variety of alcoholic beverages, each of which adds either 1 or 3 points
  to the title, with the exception of Battle Isle Iced Tea, which adds 50 points. (Drinks also cause the
  player to become Drunk ...)"
- **Who it belongs to:** one character. **Lasts:** permanent.
- **Exceptions:** before March 3, 2011 the points came from time spent drunk ("maxing out at 10,000
  minutes"); "People who are currently working on the title will have their progress converted".
- **The owner's ledger:** none.

### D12. Sweet Tooth

- **Pages read:** `Sweet_Tooth.html`.
- **What it is:** "a prestige title earned by consuming sweets".
- **What starts it:** a sweet is consumed.
- **What it changes:** Tier 1 Sweet Tooth 1,000; Tier 2 Connoisseur of Confectionaries 10,000. "You
  progress the title by consuming any of a variety sweets, almost all of which add 1 or 2 points."
  War Supplies "provide one point each". Red Bean Cakes give "two points".
- **What it reads:** "some sweets cannot be used unless you (or members of your party) have a Death
  Penalty or less than a 10% Morale Boost." "All sweets can be spammed to progress the title unless
  they reduce Death Penalty or provide a Morale Boost."
- **Who it belongs to:** one character. **Lasts:** permanent.
- **The owner's ledger:** none.

### D13. Party Animal

- **Pages read:** `Party_Animal.html`, `Party_Bonus.html`.
- **What it is:** "Points for the Party Animal title track are gained by using festive items, including
  various fireworks and tonics."
- **What starts it:** a festive item is used.
- **What it changes:** Tier 1 Party Animal 1,000; Tier 2 Life of the Party 10,000. The page does not
  give points per item.
- **Who it belongs to:** one character. **Lasts:** permanent.
- **Interactions:** "Using everlasting tonics or everlasting crates of fireworks does not add points
  towards this title." "The October 18, 2012 update introduced Tonic Tipsiness allowing players to spam
  their tonics once every five seconds." Party Time! party bonus: "double points towards the Party
  Animal title track when using festive items" (3 minutes).
- **The owner's ledger:** none.

### D14. Lucky and Unlucky

- **Pages read:** `Lucky_and_Unlucky.html` (also `Lucky.html`, `Unlucky.html`).
- **What it is:** "two account-wide title tracks that together measure a player's luck in games of
  chance or in using lockpicks to open chests."
- **What starts it:** "positive outcomes advance Lucky while negative ones advance Unlucky": winning or
  losing Nine Rings or Rings of Fortune; "Retaining or breaking Lockpicks when opening chests"; the
  Wintersday Finale ring game; "Using a Four-Leaf Clover and having it remove their full 15% Death
  Penalty adds 4 points to Lucky."
- **What it changes:**

  | Tier | Lucky title | Tickets won | Lockpick retention bonus |
  |---|---|---|---|
  | 1 | Charmed | 50,000 | 2% |
  | 2 | Lucky | 100,000 | 4% |
  | 3 | Favored | 250,000 | 6% |
  | 4 | Prosperous | 500,000 | 8% |
  | 5 | Golden | 1,000,000 | 10% |
  | 6 | Blessed by Fate | 2,500,000 | 12% |

  | Tier | Unlucky title | Games of chance lost |
  |---|---|---|
  | 1 | Hapless | 5,000 |
  | 2 | Unlucky | 10,000 |
  | 3 | Unfavored | 25,000 |
  | 4 | Tragic | 50,000 |
  | 5 | Wretched | 100,000 |
  | 6 | Jinxed | 250,000 |
  | 7 | Cursed by Fate | 500,000 |

  Lockpicks: "retained picks will earn 250 points of Lucky track progress; lost picks will give you
  2.5 points for every 1% chance of retention." "If your retention rate is RR, on average, one chest
  will reward 250*RR Lucky or 250 * RR * (1-RR) Unlucky at a cost of (1-RR) lockpicks." "During the
  Extra Luck weekly bonus, you earn double the points." Wintersday Finale: "During the 15 games of one
  finale, you can acquire a total of 0 to 75 Lucky and 0 to 15 Unlucky points". (The page's "Comparison
  of primary methods" tables are cost guides: Nine Rings corner/side/center: Lucky 723.7 hours and
  2,205,882 each; Unlucky 2,050.4 h / 6,250,000, 2,460.5 h / 7,500,000, 3,075.7 h / 9,375,000; Rings
  Of Fortune: Lucky 3,611.1 h / 2,500,000, Unlucky 2,407.4 h / 1,666,667; Lockpicks by retention rate
  10% / 25% / 50% / 75% / 90%: Lucky chests 100,000 / 40,000 / 20,000 / 13,333 / 11,111, gold
  112,500,000 / 37,500,000 / 12,500,000 / 4,166,667 / 1,388,889; Unlucky chests 22,222 / 10,667 /
  8,000 / 10,667 / 22,222, gold 25,000,000 / 10,000,000 / 5,000,000 / 3,333,333 / 2,777,778.)
- **Who it belongs to:** the account. **Lasts:** permanent.
- **Interactions:** passive effect: the Lucky rank raises lockpick retention whether displayed or not
  (D1); "The retention rate varies with the type of chest and is modified by a player's ranking in the
  Treasure Hunter and Lucky title tracks." Death Penalty (Four-Leaf Clover, A13).
- **The owner's ledger:** none.

### D15. Treasure Hunter

- **Pages read:** `Treasure_Hunter.html`.
- **What it is:** "an account-based title that is earned by opening high-end locked chests."
- **What starts it:** "You add one point to the title for each high-end chest opened by any character
  on your account. A chest is considered "high-end" if the key required to open it costs 600 or more;
  Locked Chests count for this title and can be found anywhere in Hard mode and throughout the Eye of
  the North." "Finding Golden Eggs: During the Sweet Treats Week, you earn one point towards the title
  for each Golden Egg that any of your characters picks up while it is still assigned to them."
- **What it changes:**

  | Tier | Title | High-end chests opened | Salvage bonus (1) | Lockpick retention bonus (2) |
  |---|---|---|---|---|
  | 1 | Treasure Hunter | 100 | +3% | +3% |
  | 2 | Adept Treasure Hunter | 250 | +6% | +6% |
  | 3 | Advanced Treasure Hunter | 550 | +9% | +9% |
  | 4 | Expert Treasure Hunter | 1,200 | +12% | +12% |
  | 5 | Elite Treasure Hunter | 2,500 | +15% | +15% |
  | 6 | Master Treasure Hunter | 5,000 | +18% | +18% |
  | 7 | Grandmaster Treasure Hunter | 10,000 | +21% | +21% |

  (1) "The chances to preserve armor or weapons after salvaging upgrades increases by 3% per title rank;
  this applies to all characters on your account." (2) "Characters also increase the chance of
  retaining lockpicks by 3% per Treasure Hunter rank." Keys that count: Prophecies - Shiverpeak key
  (Southern Shiverpeaks), Darkstone key (Ring of Fire Islands), Miner's key (Sorrow's Furnace);
  Factions - Kurzick key (Echovald Forest), Luxon key (The Jade Sea), Forbidden key (Raisu Palace),
  Stoneroot key (Urgoz's Warren), Deep Jade key (The Deep); Nightfall - Vabbian key (Vabbi), Ancient
  Elonian key (Desolation), Margonite key (Realm of Torment), Demonic key (Domain of Anguish); Core -
  Obsidian key (The Fissure of Woe), Phantom key (The Underworld, Scarred Earth, The Courtyard, The Hall
  of Heroes); "Lockpicks on any Locked Chest or on chests in the zones above."
- **Who it belongs to:** the account. **Lasts:** permanent.
- **Exceptions:** "These types of chests do not count towards the title: Zaishen Chests, Treasures
  (Nightfall), Hidden Treasures (Eye of the North dungeons), and any Reward chests (after completing
  elite missions and Eye of the North dungeons)." "The salvage bonus from this title stacks with the
  similar bonus from the Wisdom title track."
- **The owner's ledger:** none.

### D16. Wisdom

- **Pages read:** `Wisdom.html`.
- **What it is:** "an account-based title indicating how many rare items a player has identified."
- **What starts it:** "One point is added to the title track after using an identification kit on an
  unidentified gold item."
- **What it changes:**

  | Tier | Title | Rare items identified | Salvage bonus |
  |---|---|---|---|
  | 1 | Seeker of Wisdom | 100 | +3% |
  | 2 | Collector of Wisdom | 250 | +6% |
  | 3 | Devotee of Wisdom | 550 | +9% |
  | 4 | Devourer of Wisdom | 1,200 | +12% |
  | 5 | Font of Wisdom | 2,500 | +15% |
  | 6 | Oracle of Wisdom | 5,000 | +18% |
  | 7 | Source of Wisdom | 10,000 | +21% |

  "The salvage bonus in the table above is added to base chance (50%) of retaining the base item when
  salvaging upgrades from it."
- **Who it belongs to:** the account. **Lasts:** permanent.
- **Exceptions:** "Superior runes that were salvaged from an identified salvage item are treated as
  being identified themselves ... this will not add a title point." "Items located in storage when
  identified will count towards this title." Quest reward rare items "will not contribute towards the
  Wisdom title" (A6).
- **The owner's ledger:** none.

### D17. Gladiator (PvP)

- **Pages read:** `Gladiator.html`.
- **What it is:** "an account-based title that is earned by members of a winning team in Random Arenas
  for every consecutive win."
- **What starts it:** a Random Arenas win in a streak.
- **What it changes:** tiers: 1 Gladiator 500; 2 Fierce Gladiator 1,000; 3 Mighty Gladiator 2,000; 4
  Deadly Gladiator 3,360; 5 Terrifying Gladiator 5,600; 6 Conquering Gladiator 9,320; 7 Subjugating
  Gladiator 15,500; 8 Vanquishing Gladiator 25,920; 9 King's Gladiator 43,200; 10 Emperor's Gladiator
  72,000; 11 Balthazar's Gladiator 120,000; 12 Legendary Gladiator 200,000. "Each rank in this title
  will increase the maximum cap of unspent Balthazar faction by 5,000." "Every consecutive win in
  Random Arenas (starting with the second) awards Gladiator points. After every five consecutive wins,
  the number of Gladiator points attained per win increases by one ... Additionally, players receive 3
  bonus points after winning 5, 10, 15 and 20 matches, and 10 bonus points after the maximum number of
  wins, 25."

  | Consecutive wins | 2-4 | 5-9 | 10-14 | 15-19 | 20-25 |
  |---|---|---|---|---|---|
  | Points earned for each win | 1 | 2 | 3 | 4 | 5 |

  "There is a 200 Gladiator points cap per day, which is reset at 15:00 UTC (7:00 AM PST). The cap is
  doubled during the Random Arenas weekly bonus." "25 consecutive wins awards exactly 100 points".
- **Who it belongs to:** the account. **Lasts:** permanent; the streak ends at a loss (the page
  implies it by "consecutive"; after 25 wins players "are returned to the Random Arena outpost").
- **The owner's ledger:** none.

### D18. Hero title and fame (PvP)

- **Pages read:** `Hero_(title).html` (also `Hero_title.html`, `Fame.html`).
- **What it is:** "reflects a player's success in Heroes' Ascent."
- **What starts it:** a Heroes' Ascent victory in a streak.
- **What it changes:** tiers (fame): 1 Hero 25; 2 Fierce Hero 75; 3 Mighty Hero 180; 4 Deadly Hero
  360; 5 Terrifying Hero 600; 6 Conquering Hero 1,000; 7 Subjugating Hero 1,680; 8 Vanquishing Hero
  2,800; 9 Renowned Hero 4,665; 10 Illustrious Hero 7,750; 11 Eminent Hero 12,960; 12 King's Hero
  21,600; 13 Emperor's Hero 36,000; 14 Balthazar's Hero 60,000; 15 Legendary Hero 100,000. "The maximum
  cap of unspent Balthazar faction increases by 2,000 for each of the first five tiers and 5,000 for
  each subsequent tier."

  | Consecutive wins | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
  | Fame earned | 1 | 2 | 3 | 4 | 6 | 8 | 12 | 16 | 20 | 24 | 28 | 32 | 36 | 40 | 40 | 28 (40) |
  | Total fame earned | 1 | 3 | 6 | 10 | 16 | 24 | 36 | 52 | 72 | 96 | 124 | 156 | 192 | 232 | 272 | 300 (max) |

  "There is a 300 fame cap per day, which is reset at 15:00 UTC (7:00 AM PST). The cap is doubled
  during the Heroes' Ascent weekly bonus." "Your character can display this title from rank 3 upwards."
- **Who it belongs to:** the account. **Lasts:** permanent.
- **The owner's ledger:** none.

### D19. Champion (PvP)

- **Pages read:** `Champion.html` (also `Champion_title.html`).
- **What it is:** "given to players who win high-end Guild versus Guild (GvG) matches."
- **What starts it:** a GvG victory where "both guilds involved in a GvG battle have ratings greater
  than 1,050" (in-game: "the guild ladder must not be frozen and a battle must be between two guilds
  that each possess a rating of 1,050 or higher").
- **What it changes:** tiers (victories): 1 Champion 25; 2 Fierce Champion 50; 3 Mighty Champion 100;
  4 Deadly Champion 168; 5 Terrifying Champion 280; 6 Conquering Champion 466; 7 Subjugating Champion
  775; 8 Vanquishing Champion 1,296; 9 King's Champion 2,160; 10 Emperor's Champion 3,600; 11
  Balthazar's Champion 6,000; 12 Legendary Champion 10,000. "Each rank in this title will increase the
  cap of Balthazar faction by 5,000." "There is a 10 Champion points cap per day, which is reset at
  15:00 UTC (7:00 AM PST). The cap is doubled during the Guild Versus Guild weekly bonus."
- **Who it belongs to:** the account. **Lasts:** permanent.
- **The owner's ledger:** none.

### D20. Codex (PvP) and Commander (retired)

- **Pages read:** `Codex_Title.html`, `Commander.html`.
- **Codex - what starts it:** a Codex Arena win in a streak. "For each victory after your first, you
  earn 1 point per win in Codex Arena. At every 5 game winning streak you receive bonus points, and the
  points per win are increased by 1 (Max [sic] 5)."

  | Consecutive wins | 2-4 | 5-9 | 10-14 | 15-19 | 20+ |
  |---|---|---|---|---|---|
  | Points earned for each win | 1 | 2 | 3 | 4 | 5 |
  | Bonus points | +3 for every fifth consecutive win | | | | |

  Tiers (Honor points): 1 Codex Initiate 500; 2 Codex Acolyte 1,000; 3 Codex Disciple 2,000; 4 Codex
  Zealot 3,360; 5 Codex Stalwart 5,600; 6 Codex Adept 9,320; 7 Codex Exemplar 15,500; 8 Codex Prodigy
  25,920; 9 Codex Champion 43,200; 10 Codex Paragon 72,000; 11 Codex Master 120,000; 12 Codex
  Grandmaster 200,000. "Each rank in this title (higher than your Commander title) increases the
  capacity of Balthazar faction by 5,000." "There is a 100 Honor points cap per day, which is reset at
  15:00 UTC (7:00 AM PST). The cap is doubled during the Codex Arena weekly bonus."
- **Commander:** "earned for your account by gaining Victory Points in Hero Battles"; tiers 125 / 250
  / 500 / 840 / 1,400 / 2,330 / 3,875 / 6,480 / 10,800 / 18,000 / 30,000 / 50,000 (Commander ...
  Legendary Commander); "Each additional rank in this title increased the account's Balthazar faction
  by 5000." "Progress in this title is no longer possible since the October 22, 2009 update."
- **Who it belongs to:** the account. **Lasts:** permanent.
- **The owner's ledger:** none.

### D21. Gamer (festival PvP and games)

- **Pages read:** `Gamer.html`.
- **What it is:** "given to players who win festival games".
- **What it changes:** tiers (Gamer points): 1 Skillz 1,000; 2 Pro Skillz 2,000; 3 Numchuck Skillz
  4,000; 4 Mad Skillz 7,000; 5 Uber Micro Skillz 12,000; 6 Gosu Skillz 20,000; 7 1337 Skillz 32,500; 8
  iddqd Skillz 50,000; 9 T3h Haxz0rz Skillz 70,000; 10 Pure Pwnage Skillz 90,000; 11 These skillz go to
  110,000; 12 Real Ultimate Power Skillz 135,000. Points: Dragon Arena "5 points per win"; Dragon Nest
  "1st place only: 1 point per defeated opponent"; Rollerbeetle Racing "1st place: 10 points 2nd place: 7
  points (if < 30 seconds after 1st place) 3rd place: 5 points (if < 30 seconds after 1st place) 4th
  place: 3 points (if < 30 seconds after 1st place) 5th place: 1 point (if < 30 seconds after 1st
  place) 6th place: 1 point (if < 30 seconds after 1st place)"; Dwayna Vs Grenth "15 points per win";
  Costume Brawl "30 points per win"; Scarred Psyche "(15 * score) / monthly best #1 score + 5"; Mad
  King's Fan "1 point for every correct response during a finale; 25 points if this hex is still active
  at the end of a finale"; The Great Snowball Fight of the Gods (PvP) "20 points per win". "Scarred
  Psyche and Mad King's Fan are the only non-PvP methods to get Gamer points."
- **Who it belongs to:** the account. **The owner's ledger:** none.

### D22. Zaishen rank

- **Pages read:** `Zaishen_title_track.html`.
- **What it is:** "an account-based title given to players who use Zaishen Keys to open the Zaishen
  Chest; five points are earned for each key used."
- **What starts it:** a Zaishen Key is used on the Zaishen Chest.
- **What it changes:**

  | Tier | Title | Zaishen reputation points | Total keys used | Emote |
  |---|---|---|---|---|
  | 1 | Zaishen Supporter | 250 | 50 | Copper Spear |
  | 2 | Friend of the Zaishen | 500 | 100 | Silver Spear |
  | 3 | Companion of the Zaishen | 1,000 | 200 | Golden Spear |
  | 4 | Ally of the Zaishen | 1,680 | 336 | Golden Spear + Copper Hammer |
  | 5 | Sentinel of the Zaishen | 2,800 | 560 | Golden Spear + Silver Hammer |
  | 6 | Steward of the Zaishen | 4,660 | 932 | Golden Spear + Golden Hammer |
  | 7 | Defender of the Zaishen | 7,750 | 1,550 | Golden Spear + Golden Hammer + Copper Axe |
  | 8 | Warden of the Zaishen | 12,960 | 2,592 | Golden Spear + Golden Hammer + Silver Axe |
  | 9 | Bastion of the Zaishen | 21,600 | 4,320 | Golden Spear + Golden Hammer + Golden Axe |
  | 10 | Champion of the Zaishen | 36,000 | 7,200 | Golden Spear + Golden Hammer + Golden Axe + Copper Sword |
  | 11 | Hero of the Zaishen | 60,000 | 12,000 | Golden Spear + Golden Hammer + Golden Axe + Silver Sword |
  | 12 | Legendary Hero of the Zaishen | 100,000 | 20,000 | Golden Spear + Golden Hammer + Golden Axe + Golden Sword |

  "Ranks in this title track do not raise your Balthazar Faction cap." "The emote can only be used once
  every 30 seconds."
- **Who it belongs to:** the account. **Lasts:** permanent. "This title is not retroactive, any keys
  used prior to the May 8th, 2008 update do not count toward the title."
- **The owner's ledger:** none.

### D23. Kind of a Big Deal (Maxed titles)

- **Pages read:** `Kind_of_a_Big_Deal.html` (also `Maxed_titles_rank.html`).
- **What it is:** "the title track that measures how many qualifying title tracks a character has
  completed."
- **What starts it:** another qualifying title is maxed: "Completing any of the 43 separate title
  tracks on the Hero Panel will contribute one point to your Maxed titles rank."
- **What it changes:** Rank 1 Kind Of A Big Deal 5; 2 People Know Me 10; 3 I'm Very Important 15; 4
  I Have Many Leather-Bound Books 20; 5 My Guild Hall Smells of Rich Mahogany 25; 6 God Walking Amongst
  Mere Mortals 30. Qualifying tracks listed: 2 experience-based (Legendary Defender of Ascalon,
  Legendary Survivor); 20 mission, exploration and skill hunter titles (3 Protector, 4 Guardian, 4
  Vanquisher, 4 Grandmaster Cartographer, 4 Skill Hunter, Legendary Master of the North); 8 affiliation
  ranks (Savior of the Kurzicks (account-wide), Savior of the Luxons (account-wide), Holy Lightbringer,
  Legendary Spearmarshal, Not Too Shabby, Legendary Delver, Secret Agent, Slayer of All); 8 activity
  titles (Incorrigible Ale-Hound, Life of the Party, Connoisseur of Confectioneries, Grand Master
  Treasure Hunter, Source of Wisdom, Blessed by Fate, Cursed by Fate, Legendary Hero of the Zaishen -
  the last five account-wide); 5 PvP titles (Legendary Champion, Codex Grandmaster or Legendary
  Commander, Legendary Gladiator, Legendary Hero, Real Ultimate Power Skillz).
- **Who it belongs to:** one character (counts the account titles maxed). **Lasts:** permanent.
- **Exceptions:** "God Walking Amongst Mere Mortals is a maxed title, but it does not add a point to
  itself once achieved." The page's own groups add to 43 (2 + 20 + 8 + 8 + 5).
- **The owner's ledger:** E170 (KoaBD id 10): agrees.

### D24. Weekly bonuses (multipliers on points)

- **Pages read:** `Weekly_bonuses.html`.
- **What it is:** a weekly rotation that doubles some rewards; "Weekly bonuses change on Mondays at
  15:00 GMT/UTC".
- **What it changes (every row):** PvE: 1 Extra Luck Bonus - "Keys and lockpicks drop at four times
  the usual rate and double Lucky and Unlucky title points"; 2 Elonian Support Bonus - "Double Sunspear
  and Lightbringer points"; 3 Zaishen Bounty Bonus - "Double copper Zaishen Coin rewards for Zaishen
  bounties"; 4 Factions Elite Bonus - "The Deep and Urgoz's Warren can be entered from Kaineng Center";
  5 Northern Support Bonus - "Double Asura, Deldrimor, Ebon Vanguard, or Norn reputation points"; 6
  Zaishen Mission Bonus - "Double copper Zaishen Coin rewards for Zaishen missions"; 7 Pantheon Bonus -
  "Free passage to the Underworld and the Fissure of Woe"; 8 Faction Support Bonus - "Double Kurzick and
  Luxon title track points for exchanging faction"; 9 Zaishen Vanquishing Bonus - "Double copper
  Zaishen Coin rewards for Zaishen vanquishes". PvP: 1 Random Arenas Bonus - "Double Balthazar faction
  and Gladiator title points in Random Arenas"; 2 Guild Versus Guild Bonus - "Double Balthazar faction
  and Champion title points in GvG"; 3 Competitive Mission Bonus - "Double Balthazar and Imperial
  faction in the Jade Quarry and Fort Aspenwood"; 4 Heroes' Ascent Bonus - "Double Balthazar faction and
  Hero title points in Heroes' Ascent"; 5 Codex Arena Bonus - "Double Balthazar faction and Codex title
  points in Codex Arena"; 6 Alliance Battle Bonus - "Double Balthazar and Imperial faction in Alliance
  Battles".
- **Who it belongs to:** the whole game (all players). **Lasts:** one week.
- **Exceptions:** "Bug. Despite the login screen announcements of Elonian Support and Northern Support
  Bonus stating that points are doubled "excluding completed books", turning in completed books during
  the corresponding bonus will sometimes award double points."
- **The owner's ledger:** none.

### D25. Favor of the Gods (titles maxed feed the world)

- **Pages read:** `Favor_of_the_Gods.html`.
- **What it is:** "When adventurers accomplish heroic deeds, favor of the gods is granted to their
  world."
- **What starts it:** "Favor is granted based on how often characters obtain the maximum rank in a
  qualifying title. Each time this happens, the game announces the achievement via the chat window in
  the three outposts that provide access to the Fissure of Woe and the Underworld ... and the four
  intercontinental ports. After twenty announcements, the gods will grant favor for 60 minutes. While
  the world has favor, each additional announcement extends the duration by three more minutes."
  Qualifying titles, with the count of each: character - Connoisseur of Confectionaries (2),
  Incorrigible Ale-Hound (2), Legendary Cartographer (1), Legendary Defender of Ascalon (1), Legendary
  Guardian (1), Legendary Master of the North (6), Legendary Skill Hunter (1), Legendary Survivor (3),
  Legendary Vanquisher (1), Life of the Party (2), God Walking Amongst Mere Mortals (6); account -
  Blessed by Fate (6), Cursed by Fate (7), Gamer (12), Grandmaster Treasure Hunter (7), Legendary
  Champion (12), Legendary Gladiator (12), Legendary Hero (15), Legendary Hero of the Zaishen (12),
  Savior of the Kurzicks (12), Savior of the Luxons (12), Source of Wisdom (7).
- **What it changes:** "statues to the gods are animated, the drop rate of rare items increases, and
  Silver Vaettir can spawn." "Favor is capped at 34,999 minutes (~24 days)".
- **Who it belongs to:** the game world (all players). The page does not say what the number in
  brackets after each title is.
- **The owner's ledger:** none.

## E. Skills learned from progress

### E1. Signet of Capture (skill capture from a boss)

- **Pages read:** `Signet_of_Capture.html` (also `Skill_Capture.html`), `Boss.html`.
- **What it is:** "Signet. Choose one skill from a nearby dead Boss of your profession. Signet of
  Capture is permanently replaced by that skill. If that skill was elite, gain 250 XP for every level
  you have earned."
- **What starts it:** the signet is activated near a dead boss: "Obtain the signet and add it to the
  character's skill bar. Kill an appropriate boss. Activate the signet (while in the boss' vicinity)
  From the skill-pick window, select one of the available skills and press the capture button. The
  Signet will be replaced with the new skill."
- **What it reads:** "The skill-pick window will show skills from all bosses within range that belong to
  the character's primary profession and current secondary. It will not show two types of skills:
  Those from the other eight professions. Monster skills. The capture button will be greyed out and
  prevent capturing two types of skills: Already known skills, i.e. you cannot re-capture a skill.
  Skills from campaigns not yet linked to the account."
- **What it changes:** the skill becomes known to the character and unlocked for the account (E3);
  "If that skill was elite, gain 250 XP for every level you have earned"; "Each time a character learns
  a new elite, they gain another point of progress in the relevant Skill Hunter title track." "When you
  return to an outpost, you will have one less capture signet available in the skills panel." Skill
  points: none (Skill Hunter page: capturing all 290 "will cost around 290 and 290 skill points" -
  the cost of buying the signets).
- **Who it belongs to:** the character (skill learned); the account (unlock).
- **How long it lasts:** permanent. Zoning: "Although this allows you to have multiple elites after
  capturing, when you zone, you will be left with only one elite. The game will drop any extra elites
  on the left side of the skill bar."
- **Interactions:** "Boss corpses persist indefinitely, although for some, such as Ghost and Nightmare
  bosses, the corpses will be invisible." "Non-fleshy bosses leave a spot on the ground rather than a
  visible corpse." Boss allies: "When they die ... you can capture their skills." "If you choose not
  unlock [sic] any of the skills from that particular boss, you can simply retain your Signet of
  Capture for a later time." "Unlike other skills, it is possible to obtain multiple copies ... You can
  equip up to three copies of this signet on your skill bar." "It cannot be equipped for PvP or by
  heroes." "This skill cannot be Echoed, unlocked, or learned by using a skill tome."
- **Exceptions:** "Anomaly. Signet of Capture's actual range is larger than earshot." Dialogue when
  none qualify: "No valid skills were found. You can only capture skills that correspond to your
  profession." The 250 XP "for every level you have earned": the page does not say whether level 1
  counts as earned.
- **The owner's ledger:** E19 (agrees: nearby dead Boss of your own profession, permanently replaced,
  250 XP per level earned; the wiki adds primary or current secondary). R50 (skills gained by quests,
  trainers or capture signet: agrees; the wiki adds tomes and hero skill trainers).

### E2. Elite skills and elite skill tomes

- **Pages read:** `Elite_skill.html`, `Elite_Skill_Tome.html`.
- **What it is:** "Elite skills are skill types that have been specially designated by the designers
  as being more significant than non-elites. Players may only include one elite skill in their build."
- **What starts it:** acquisition: "Unlock through a Priest of Balthazar. Learn and unlock by using a
  Signet of Capture while standing near a dead boss who has the skill. There are three permanent elite
  PvE-only skills that can only be learned via quests. Learn previously unlocked elite skills (via
  other characters, a Priest of Balthazar, or purchasing account upgrades via the Guild Wars Online
  Store) by using an appropriate elite skill tome."
- **What it changes:** a tome: "allows the character who reads it to learn one skill that is already
  unlocked on the account. PvE-only skills are never unlocked and thus cannot be learned." "Learning a
  skill that way will count towards the Skill Hunter title. Unlike Signet of Capture, this does not
  grant experience." "Skill tomes ... can only be used while in a town or outpost." "it does not cost
  money, skill points nor hero skill points". Tome drops: "Creatures (one tome per creature, Hard mode
  only): Non-boss foes of corresponding profession [tomes]; Bosses of the corresponding profession
  [elite tomes]"; chests: "Zaishen Chest, and Locked Chests in Hard mode".
- **Elite counts table** (every row as scraped; columns are the ten professions W, R, Mo, N, Me, E, A,
  Rt, P, D, then Common, then Total): Core "5 (1) | 5 (1) | 5 (1) | 5 (1) | 5 (1) | 5 (1) | (1) | (1) |
  (1) | (1) | 1 | 31 (10)"; Prophecies "11 (1) | 10 | 10 | 10 | 9 (2) | 10 | - | - | - | - | 1 | 61";
  Factions "10 | 10 | 10 | 10 | 10 | 10 | 15 | 15 | - | - | - | 90"; Nightfall "10 | 10 | 10 | 10 | 10
  | 10 | 10 | 10 | 15 | 15 | 2 | 112"; Eye of the North (3) "0 x10 | 3 | 3"; Bonus Mission Pack (4) "0
  x10 | 4 | 4"; Total "36 (1) | 35 (1) | 35 (1) | 35 (1) | 34 (1) | 35 (1) | 25 (1) | 25 (1) | 15 (1) |
  15 (1) | 11 | 301 (10)". Footnotes: (1) Warriors one extra (Hundred Blades); (2) Mesmers one less
  (Mantra of Celerity removed); (3) "There are no profession-specific elite skills unique to Eye of the
  North. In order to capture elites in Eye of the North regions, access to the campaign the skill
  originates from is required."; (4) "All available elite skills in the Bonus Mission Pack quests are temporary and limited to the
  quest they are found in."; (5) "This includes event-related skills and such found in the Bonus Mission
  Pack quests - see Notes for more information."; (6) "This includes the elite skills added for the 15
  year anniversary celebration in brackets."
- **Who it belongs to:** the character (known skills); the account (unlocks).
- **Exceptions:** "Elite skills cannot be learned or unlocked at skill trainers or through skill
  quests, except for certain elite PvE-only skills" (Junundu Siege; Ursan, Raven and Volfen Blessing).
  "After zoning, only the right-most elite skill will remain on the skill bar."
- **The owner's ledger:** R50 (agrees; tomes are an additional route).

### E3. Unlock (account)

- **Pages read:** `Unlock.html`.
- **What it is:** "the term unlock means to make available for all PvP-only characters and heroes on a
  game account to use. Skills, upgrade components, runes, heroes, and charmable animals can be
  unlocked."
- **What starts it:** in PvE: "Learning skills through skill quests, skill trainers, hero skill
  trainers or using a Signet of Capture. Identifying items with upgrade components or runes. Obtaining
  a hero. Using Charm Animal on a charmable animal and bringing it to Emryd the Tamer." In PvP: spending
  Balthazar faction: non-elite skill 1,000; elite skill 3,000; insignia, common rune, minor rune,
  weapon upgrade, inscription 1,000 each; major rune 1,500; superior rune 2,000; heroes 3,000 (Acolyte
  Jin, Acolyte Sousuke, Anton, Dunkoro, General Morgahn, Gwen, Hayda, Jora, Kahmu, Koss, Livia,
  Melonni, Norgu, Olias, Ogden Stonehealer, Pyre Fierceshot, Vekk, Xandra, Zenmai), 6,000 (Goren,
  Margrid the Sly, Master of Whispers, Tahlkora, Razah, Zhed Shadowhoof), 7,777 (Keiran Thackeray).
  Animal unlock tiers (coins or Balthazar faction): 1->2 "1, 100" / 1,000; 2->3 "1, 100" / 1,000; 3->4
  "2, 100" / 1,500; 4->5 "2, 100" / 1,500; 5->6 "3, 100" / 2,000; 6->7 "3, 100" / 2,000; animals: each
  common animal "1, 100" / 1,000; White Moa, Racing Beetle "1, 100" / 10,000; Jingle Bear, White Jingle
  Moa "2, 100" / 20,000; Black Moa, Phoenix "3, 100" / 30,000; Black Widow, Moss Spider "5, 100" /
  50,000; Rainbow Phoenix, Panda "15, 100" / 80,000; Hound of Balthazar "20, 100" / 100,000 (coin icons
  stripped).
- **What it changes:** the account's unlock set. "Unlocked skills can be used by heroes ... Unlocked
  non-elite skills will become available from all skill trainers of the appropriate campaign (except
  Halbrik in pre-Searing) ... Unlocked skills can be learned by using a skill tome".
- **Who it belongs to:** the account. **Lasts:** permanent.
- **Exceptions:** "none of the PvE-only skills can be unlocked." "Superior and major runes can only be
  unlocked with faction after unlocking the lesser versions." "M.O.X., Miku and Zei Ri cannot be
  unlocked via Balthazar faction."
- **The owner's ledger:** E225 (a PvP character draws skills and equipment from the account's unlocks):
  agrees.

---

# Part 2: where it sits

Simulation parts: the container (a running copy of a map), the contract, scheduling, map content,
the enemy AI, the mechanics model; or outside the running map. Terms are `field:term` from
`config/flavors/Vanilla/World/skills/terms.json`.

| entry | part of the simulation, and why | events (terms) waited for or caused | what it keeps |
|---|---|---|---|
| A1 Experience | outside the running map for the total, fed from inside it: the total is a character value saved between maps, every grant is decided by an event in the copy | causes `do:gain_experience`; waits for `when:self_kills` / `when:party_kills`, `when:skill_captured`; no term: "mission completed", "quest completed", "storybook turned in" | saved with the character |
| A2 Level | outside the running map (a character value), changed when experience crosses a threshold inside a copy; base Health from level is the mechanics model's | `change:level`; no term: "levels up" | saved with the character |
| A3 Kill experience | the mechanics model (a body dies and the share is computed from bodies, levels and who aggroed) inside the container (who is "nearby", the copy's party list) | waits for `when:creature_dies` / `when:self_kills` / `when:party_kills`, `if:creature_died` ("XP received"), `if:creature_type` (boss, summoned), `if:is_alive`; causes `do:gain_experience`; `do:no_drops_or_experience` (summoned, resurrected foes); no term: "aggroed the foe or its group" | nothing in the copy; the grant is saved with the character |
| A4 Experience multipliers | the mechanics model: factors read at the moment of a kill from the bearer's effects and the copy's mode | `applies_to:combat_xp`, `change:experience`; no term: "hard mode" (a property of the copy) | nothing |
| A5 Party bonus / scrolls | the mechanics model (a lasting party effect) held by the container's party for the copy | `kind:party_bonus`, `lasting_kind:party_bonus`, `when:item_used` ("Scroll of Insight"), `applies_to:combat_xp`, `ends:party_fails_to_kill`, `ends:zoning`, `when:party_fails_to_kill` | state for the run of the copy (ends on zoning) |
| A6 Quest rewards | outside the running map for the grant (given by an NPC dialogue, often in an outpost); the quest's progress is map content | no term: "quest completed", "reward given"; causes `do:gain_experience`, `do:title_points`, `do:gain_faction` | saved with the character (and account for faction) |
| A7 Mission rewards | the container (the copy is the mission and decides objective levels) with map content (the objectives) | `do:objective_progress`; no term: "mission completed", "bonus objective completed", "hard mode"; causes `do:gain_experience`, `do:title_points`, `do:gain_faction` | saved with the character (once-per-character record) |
| A8 Vanquish reward | the container: a count of the copy's foes, decided when the last counted foe dies | waits for `when:creature_dies`; no term: "area vanquished"; causes `do:gain_experience`, `do:gain_faction`, `do:title_points` | copy state (count) then saved with the character |
| A9 Storybook | outside the running map (turned in to an NPC); pages filled by mission completions in copies | `when:item_used` (closest; the term is for use or identify); no term: "storybook turned in", "page filled" | saved with the item and character |
| A10 NPC/hero experience | the mechanics model (a foe body gains experience when it kills) in the container; hero level outside the running map | waits for `when:self_kills` (creature's own kill), `change:level`; no term: "creature levels up" | foe: state for the copy; hero: saved with the account's hero |
| A11 Skill points | outside the running map (character value); granted by experience and mission events inside the copy | no term: "skill point gained", "level up"; `if:creature_died` only via experience | saved with the character |
| A12 Hero skill points | outside the running map: granted by rank-ups of title tracks | no term: "title rank reached" (closest `if:level_or_rank`) | saved with the character |
| A13 Death Penalty | the mechanics model (a body's maximum Health and Energy) with the container deciding the reset (party enters an outpost, resign) | `when:self_dies`, `do:death_penalty`, `do:remove_death_penalty`, `change:death_consequences`, `change:modifiers_apply`; no term: "party enters an outpost", "party resigns", "75 experience gained" | state for the run of the copy (reset on outpost entry) |
| A14 Morale Boost | the mechanics model (base Health/Energy, skill recharge) fed by container events (boss dies, mission event) | `do:morale_boost`, `do:recharge_skill`, `when:creature_dies` + `if:creature_type` (boss); no term: "mission event" | state for the run of the copy (until outpost) |
| B1 Kurzick/Luxon faction | outside the running map (account value, spent at NPCs); earned by events inside copies | `do:gain_faction` (Kurzick, Luxon); no term: "faction spent", "faction cap" | saved with the account |
| B2 Kurzick/Luxon blessing | the mechanics model (a blessing effect with Health and regeneration) and the container (kills and kill count in the copy) | `kind:blessing`, `lasting_kind:blessing`, `when:party_kills` (level 20+ creature), `if:creature_type` (boss), `do:gain_faction`, `ends:zoning` | state for the run of the copy; faction saved with the account |
| B3 Allegiance rank | outside the running map (account title, raised at an NPC) | `do:title_points`; no term: "faction transferred" | saved with the account |
| B4 Imperial faction | outside the running map for the total; earned in PvP copies (Alliance Battles, Competitive Missions) | no term: "PvP match result", "daily limit" | saved (the page does not say character or account) |
| B5 Balthazar faction | outside the running map for the total; earned by PvP copy events (kill, victory, flawless, streak) | `when:self_kills` (victim player) for unique kills; no term: "match won", "flawless victory", "consecutive wins" | saved with the account |
| C1 Nightfall bounties | the mechanics model (a blessing effect on the character) and the container (first kills of a family in the copy) | `kind:blessing` (sub-kind bounty), `when:self_kills` (named creature family), `if:creature_type`, `do:gain_experience` (double), `do:title_points` (Sunspear, Lightbringer), `applies_to:bounties_and_blessings` | state for the run of the copy (killed-once set); points saved with the character |
| C2 Sunspear rank | outside the running map (character title) fed by bounty, mission, quest, vanquish events | `do:title_points` (Sunspear), `if:level_or_rank` (rank caps) | saved with the character |
| C3 Lightbringer rank | as C2 | `do:title_points` (Lightbringer), `if:level_or_rank` | saved with the character |
| C4 EotN reputation blessings | the mechanics model (blessing effects, timed bonuses) and the container (party kill counts per copy, shrine bonuses) | `kind:blessing` (sub-kind reputation), `when:party_kills` (count 25), `when:party_fails_to_kill`, `ends:party_fails_to_kill`, `do:title_points` (Asura, Dwarf, Norn, Vanguard), `if:creature_type` (boss) | state for the run of the copy (kill count, rank of blessing); points saved with the character |
| C5 Asura/Deldrimor/EV/Norn ranks | outside the running map (character titles) | `do:title_points`, `change:title_points`, `change:effective_title_rank`, `if:level_or_rank` | saved with the character |
| D1 Title (general) | outside the running map (titles live with character and account); display is read in staging areas | `kind:title` (scope character or account); no term: "title displayed", "title maxed" | saved with the character or account |
| D2 Title effects | the mechanics model (an effect on the bearer and heroes while displayed) | `kind:title`, `lasting_kind:title_effect`, `change:effective_title_rank` | nothing beyond the display choice |
| D3 Vanquisher | the container (the copy's kill counter over hard mode foes); the title outside the running map | `when:creature_dies` (all enemy deaths count), `if:creature_type` (summoned, resurrected excluded); no term: "area vanquished", "hard mode", "popup triggered" | copy state (counter); per-area record and title saved with the character |
| D4 Cartographer | the container (a character's position uncovers map fog while in a copy) | no term: "map area uncovered" | saved with the character |
| D5 Protector | outside the running map (title), fed by mission completion in a copy | no term: "mission completed with bonus/Master's in normal mode" | saved with the character |
| D6 Guardian | as D5, in hard mode | no term: "mission completed with bonus/Master's in hard mode" | saved with the character |
| D7 Skill Hunter | outside the running map (title), fed by a capture in a copy or a tome in an outpost | `when:skill_captured`, `do:capture_skill`, `if:capture_eligibility`; no term: "elite learned from tome" | saved with the character |
| D8 Master of the North | outside the running map (title) fed by first completions, map percent and vanquishes | no term: "quest completed", "dungeon completed", "map percent uncovered", "area vanquished" | saved with the character |
| D9 Survivor | outside the running map (best run, current run on the character), reset by a death in a copy | waits for `when:self_dies` with `change:death_consequences` ("counting as a death"); no term: "/deaths counter increases" | saved with the character (best and current run) |
| D10 Legendary Defender of Ascalon | outside the running map (title), read when a level is gained in pre-Searing | `change:level`; no term: "in pre-Searing", "left pre-Searing" | saved with the character |
| D11 Drunkard | the mechanics model (item use with a Drunk effect) | `when:item_used`, `if:drunk`; no term: "alcohol consumed" | saved with the character |
| D12 Sweet Tooth | the mechanics model (item use) | `when:item_used`, `kind:consumable`; no term: "sweet consumed" | saved with the character |
| D13 Party Animal | the mechanics model (item use; Party Time! a party bonus) | `when:item_used`, `kind:party_bonus` (Party Time!) | saved with the character |
| D14 Lucky / Unlucky | outside the running map for games of chance (Boardwalk outposts); the container for chests in an explorable copy | `when:item_used` (lockpick), `do:remove_death_penalty` (clover); no term: "chest opened", "lockpick retained/broken", "game of chance won/lost" | saved with the account |
| D15 Treasure Hunter | the container (a chest object opened in a copy) | `do:interact_object` is "knocked down, destroyed ... fired" - no fit; no term: "high-end chest opened", "Golden Egg picked up" | saved with the account |
| D16 Wisdom | outside the running map or inside (identifying is an inventory action anywhere) | `when:item_used` ("rare item"), `if:identification` | saved with the account |
| D17 Gladiator | outside the running map (title) fed by PvP match results | no term: "match won", "consecutive wins" | saved with the account (and a daily cap) |
| D18 Hero (fame) | as D17 | no term: "Heroes' Ascent victory" | saved with the account |
| D19 Champion | as D17 | no term: "GvG victory with both ratings over 1,050" | saved with the account |
| D20 Codex / Commander | as D17 | no term: "Codex Arena win" | saved with the account |
| D21 Gamer | as D17 (festival games) | no term: "festival game won" | saved with the account |
| D22 Zaishen rank | outside the running map (a chest in an outpost) | no term: "Zaishen Key used" | saved with the account |
| D23 Kind of a Big Deal | outside the running map (counts other maxed titles) | no term: "title maxed" | saved with the character |
| D24 Weekly bonuses | outside the running map (a world setting read by every grant) | no term: "weekly bonus active" | world state, by week |
| D25 Favor of the Gods | outside the running map (world state) | no term: "title maxed announcement" | world state, timed |
| E1 Signet of Capture | the mechanics model (a skill use whose effect replaces itself), reading the container (dead boss bodies in range) | `when:skill_captured`, `do:capture_skill` (a nearby dead boss), `if:capture_eligibility`, `do:gain_experience`, `do:replace_skill`, `rule:skill_bar_rule` | saved with the character (skill known) and account (unlock) |
| E2 Elite skills / tomes | outside the running map (tomes only in town or outpost); elites captured inside | `do:capture_skill` ("learned or made available"), `rule:elite`, `when:item_used` | saved with the character |
| E3 Unlock | outside the running map (account) | `rule:usable_without_unlock` (the PvP-only exception); no term: "unlocked for the account" | saved with the account |

Counts of entries by part (each entry counted once, under the first part named in its row): the
mechanics model 14 (A3, A4, A5, A10, A13, A14, B2, C1, C4, D2, D11, D12, D13, E1); the container 5
(A7, A8, D3, D4, D15); outside the running map 33 (A1, A2, A6, A9, A11, A12, B1, B3, B4, B5, C2, C3,
C5, D1, D5, D6, D7, D8, D9, D10, D14, D16, D17, D18, D19, D20, D21, D22, D23, D24, D25, E2, E3); map
content, scheduling, the enemy AI and the contract 0 as first part (map content is named second for
A6 and A7). Total 52 entries.

---

# Cross-cutting rules

- **Who shares what.** Kill experience is divided among "nearby party members" (the page gives the one
  and two member columns only); henchmen "take their share of the spoils ... including experience
  points and loot". Party bonuses belong to the party. Nightfall bounties and Factions/EotN blessings
  are held per character; EotN blessings count "each creature your party slays". Storybook experience
  is the turning character's alone; "Heroes in your party don't receive any experience from turned in
  books." Morale boosts go "to all party members unless otherwise noted". Displayed-title effects
  "also apply to heroes in your party".
- **Per character versus per account.** Character: experience, level, skill points, hero skill points,
  Death Penalty, Morale, Sunspear, Lightbringer, Asura, Deldrimor, Ebon Vanguard, Norn, Cartographer,
  Vanquisher, Protector, Guardian, Skill Hunter, Master of the North, Survivor, LDoA, Drunkard, Sweet
  Tooth, Party Animal, Kind of a Big Deal. Account: Kurzick/Luxon faction and allegiance ranks,
  Balthazar faction, Lucky, Unlucky, Treasure Hunter, Wisdom, Gladiator, Hero, Champion, Codex,
  Commander, Gamer, Zaishen, unlocks. Imperial faction: the page does not say.
- **Order at a kill.** The pages give no ordering between experience, bounty points, faction, the
  vanquish count and morale; one display anomaly shows them together: "as the experience gained from
  foe death is displayed, the related faction data is sometimes layered rather than side-by-side"
  (Blessing of the Kurzicks).
- **Multipliers.** Boss x2, hard mode x1.5, scrolls x1.5 to x3, Nightfall bounty x2; "These bonuses stack
  multiplicatively and are capped at 3.5x"; the 280 per-foe cap applies "before applying any
  multipliers". Weekly bonuses double point grants of named tracks; Faction Support doubles title
  progress from exchanged faction.
- **What zoning and the outpost reset.** "The party changes zones" ends a party bonus; a Factions
  blessing "will disappear if you change zones"; Death Penalty and Morale Boost reset "when the party
  enters an outpost"; extra captured elites are dropped "when you zone". A vanquish counter lives in
  the copy.
- **What death resets.** Death adds 15% DP (with the listed exceptions) and restarts Survivor's current
  run (with its own, different exception list). Experience, levels, faction and other titles are never
  lost. A blessing rank increase while dead is lost (Asuran Bodyguard / Norn Hunting Party bug).
- **First-time versus repeatable.** Mission rewards in Prophecies, Factions and Nightfall are once per
  character; EotN missions repeat at reduced reward. Vanquish rewards repeat; the title counts first
  vanquishes. Bounty title points count the first kill of each enemy only. Faction caps rise by
  first-time achievements.
- **Hard mode as a gate.** Vanquisher and Guardian need hard mode; Protector needs normal mode;
  Sunspear and EotN ranks past their normal-mode caps (Sunspear 8, EotN 8) need hard mode or quests;
  tomes drop only in hard mode; hard mode is unlocked per account per campaign and open to level 20
  characters.
- **Daily caps and resets.** Gladiator 200, fame 300, Champion 10, Codex 100, Imperial 100,000 per day,
  "reset at 15:00 UTC (7:00 AM PST)"; Balthazar from Training Arena / Zaishen Challenge 2,000 and
  Zaishen Elite 6,000 "each 24 hours"; doubled in the matching weekly bonus.
- **Title visibility rules.** Tracks appear on the Hero panel only after a point is earned, except LDoA
  (level 12) and Survivor (level 5); display is one title at a time, seen in staging areas.

# Pages met and not read

`Skill_quest.html` (933 lines; the list of skill quests - opened, not read past the size), `Hunt_Rampage.html`,
`Hunt_Rampage_(Asura).html`, `Dwarven_Raider` and `Vanguard_Patrol` blessing pages (their numbers are
read from `Bounty-like_blessing.html`), `Veteran_Asuran_Bodyguard`, `Faction_farm`, `Faction_rewards`,
`Random_Arenas`, `Heroes'_Ascent`, `Codex_Arena`, `Zaishen_Chest`, `Zaishen_Key`, `Lockpick`, `Locked_Chest`,
`Four-Leaf_Clover`, `Nine_Rings`, `Rings_of_Fortune`, `Drunk`, `Tonic_Tipsiness`, `Festive_item`,
`Sweet`, `Identification_Kit`, `Salvage`, `Hall_of_Monuments`, `Honor` monument, `Hard_mode#NPC levels`
(read only within `Hard_mode.html`), `Guide_to_hard_mode`, `Damage_calculation`, `Attribute_point`,
`Skill_trainer`, `Hero_skill_trainer`, `Priest_of_Balthazar`, `Skill_tome` (non-elite: only the part on
`Elite_Skill_Tome.html`), `Wajjun_Bazaar` (the vanquish counter anomaly), `Lieutenant_Langmar`,
`Vanguard_quests`, `Legendary_Survivor_of_Ascalon`, `Mission`, `Mission_rewards` (the per-mission
point amounts), `List_of_cooperative_missions`, `Shiro's_Return`, `Young_Heroes_of_Tyria`,
`Night_Falls`, `Hero's_Handbook`, `Master_Dungeon_Guide`, `Resurrection_Shrine`, `Aggro`, `Party_area`,
`Weekly_bonuses/Archive`, `Gamer_point`, `Gladiator_Points`, `Lightbringer_Promotion_Points`,
`Sunspear_Promotion_Points`, `Allegiance_Point`, `Death_level`, `Power_level`, `Mercenary_Hero`,
`Dishonorable_Combatant_System`, `Skill_Unlock_Pack`, `Hero` (read only for its level sentences).

# Pages asked for that could not be found

- **Leveling** - searched `pages/Leveling*`; not in the scrape under that name. `Level.html`,
  `Power_leveling.html` and `Death_leveling.html` were read instead.
- **Experience_scroll** - searched `pages/Experience_scroll*`; not under that name; the subject is
  `Scroll.html` (section "Experience scrolls") and the scroll and party bonus pages, read.
- **Quest experience** / **Kill experience** - no page by these names (`pages/Quest_experience*`,
  `pages/Kill_experience*`); answered by `Quest_reward.html` and `Experience.html`.
- **Skill unlock** - only `Skill_Unlock_Pack.html` matches; the subject is `Unlock.html`, read.
- **Luxon_faction** - the fetch of `Luxon_faction.html` failed; the page is `Luxon_Faction.html`
  (capital F), read.
- **Rampage** - `Rampage.html` is not in the scrape; the bonus is `Hunt_Rampage.html` (met, not read;
  its text is quoted from `Asuran_Bodyguard.html` and `Norn_Hunting_Party.html`).
- **Zaishen_title** - not under that name; `Zaishen_title_track.html` read.
- **Hero_(title)** - found; `Hero_title.html` serves the same page.
