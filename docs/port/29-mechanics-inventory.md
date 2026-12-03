# The game's mechanics: an inventory

**Status (2026-12-01):** research, and the first step toward the mechanics model
(`docs/port/20-open-issues.md`, issue 64). It lists what the game's mechanics are, what each reads
and changes, and how they act on each other, so that the model is designed against all of them at
once and not against the first few. **It designs nothing and recommends nothing**, and nothing here
is built.

The owner's reason for it, 2026-12-01: "we cannot just patch in the mechanics of the game as they
come, because they interact amosngs eachother, and ewe could even want to add our own ones".

## The source, and how far it was read

One source: the Guild Wars Wiki, from the scrape of the whole wiki read on GitHub
(`docs/research-sources.md`, "A scrape of the whole Guild Wars Wiki", commit `3991eaee3c83`). A
wiki page says what a player observes. It is not a recording and not server code, and where a page
calls itself unofficial, theorized or unverified this inventory says so.

Four readers each took one group of pages on 2026-12-01 and wrote every mechanic of the group as an
entry - what it is, what it reads, what it changes, how long it lasts, how it stacks, what triggers
it, its caps, its interactions, its anomalies, and where the wiki is unsure - quoting numbers and
formulas as the page has them. Their files are the inventory itself; this page is the way in.

| group | file | entries |
|---|---|---|
| what a body holds | `docs/evidence/mechanics-inventory/body-values.md` | 55 |
| effects on a body | `docs/evidence/mechanics-inventory/effects.md` | about 50 |
| things that happen | `docs/evidence/mechanics-inventory/events.md` | 49 |
| rules of timing, order and skill use | `docs/evidence/mechanics-inventory/timing-and-rules.md` | 61 |

Each file ends with its cross-cutting rules, the pages it met and did not read, and the pages it
was given that the scrape does not hold. The instructions the readers were given are
`docs/evidence/mechanics-inventory/BRIEF.md`.

What was read in full: the prose, rules, notes, bug and anomaly sections of every page named in the
files. What was not: the long tables that list skills one by one on those pages, the page of each
single skill, and the pages listed under "What was not read", below.

**How this page was written.** It was put together from each reader's summary and from the
cross-cutting rules at the end of three of the four files, not from a second reading of all 9,000
lines. Where this page and a file differ, the file is the record. One reader fetched nine formula
pictures from the live wiki, because the scrape has no copy of them, and wrote them out by eye.

## What the inventory shows

This is the part the design starts from. Each line is a statement of the wiki's, with the file that
holds its entry.

### A body's values are not all one shape

| value | its shape, as the wiki states it | file |
|---|---|---|
| health | a number and its maximum. A player has 100 at level 1 and 20 more a level; most creatures `level x 20 + 80`. A change of the maximum moves the current value by the same amount, never below 1 | body-values |
| health regeneration and degeneration | one signed scale in pips, 2 health a second a pip. Every source adds; the sum is capped at +10 and -10 "after all calculations". Neither is healing or damage | body-values |
| energy | 20 and 2 pips for every profession, 1 energy in 3 seconds a pip; equipment adds. The current value can go below zero when the maximum drops | body-values |
| overcast | lowers maximum energy by 3, 5 or 10, adds up, recovers 1 in 3 seconds; "not a condition" | body-values, timing |
| adrenaline | **one pool for each adrenal skill**, not one for the body: 25 units a hit, 1 unit for each 1% of maximum health lost. Using one adrenal skill takes a strike from every other pool. Lost on death and after 25 seconds without combat | body-values, timing |
| attributes | 0 to 20. Rune bonuses take the highest only; their health penalties all add | body-values |
| armour | **not one number**: it depends on the damage's type and, for a player or hero, on the piece that was hit (chest 3 in 8, legs 2 in 8, feet, hands and head 1 in 8 each). 60 is the baseline, and every 40 points halves or doubles the damage | body-values, events |
| movement and attack speed | changes multiply; capped at +34% and -50% for movement, +33% and -50% for attack speed | body-values |
| morale and death penalty | one scale, +10% to -60%, applied to **base** health, base energy and one attribute's bonus only, kept until an outpost | body-values, timing |
| what kind of creature it is | fleshy or not, spirit, minion, pet, boss, its level, its type: each changes what can affect it and what its values are | effects, timing |

### Attributes, and the points that buy them

From `pages/Attribute_point.html` of the scrape, read on 2026-12-01 at the owner's word, and from
the entries for Attribute and the ten primary attributes in `body-values.md`.

**An attribute is a rank from 0 to 20.** Points buy it up to 12; everything above comes from
equipment and effects. A skill's numbers are read at the rank of its attribute ("How the wiki
writes a number that grows", below).

**Points come with level, and from two quests.**

| level | points gained at each | total |
|---|---|---|
| 2 to 10 | 5 | 45 at level 10 |
| 11 to 15 | 10 | 95 at level 15 |
| 16 to 20 | 15 | 170 at level 20 |
| two quests in each campaign | 15 each | 200 |

**A rank costs more the higher it is.**

| rank | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| cost of this rank | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 9 | 11 | 13 | 16 | 20 |
| total to reach it | 1 | 3 | 6 | 10 | 15 | 21 | 28 | 37 | 48 | 61 | 77 | 97 |

**What 200 points reach** ("Point distributions compared" on the page):

| strategy | ranks | points left |
|---|---|---|
| two maxed attributes | 12 + 12 + 3 | 0 |
| one maxed, two high | 12 + 9 + 9 | 7 |
| one maxed, two high, second form | 12 + 10 + 8 | 5 |
| one maxed, one high, one medium | 12 + 11 + 6 | 5 |
| one maxed, three high | 12 + 8 + 8 + 7 | 1 |
| three high attributes | 11 + 10 + 10 | 1 |
| four high attributes | 9 + 9 + 9 + 9 | 8 |
| four high attributes, second form | 11 + 9 + 8 + 8 | 1 |

The page's other table gives the most attributes that can each hold one rank: two at 12 (6 points
left), two at 11 (46 left, enough for a third at 8), three at 10, four at 9, five at 8, seven at 7,
nine at 6.

**When points may be moved.** "In an outpost or town, attribute points can be freely re-assigned at
any time. Outside of an outpost or town, you can assign any unused points (except during PvP
matches), but you cannot lower the rank for any attribute."

**What raises a rank past 12, and how the sources combine** (`body-values.md`, the Attribute entry):

| source | rule |
|---|---|
| runes | 1 to 3 ranks; "Only the most powerful rune on the character is considered for each attribute - the bonuses do not stack, but the health penalties do" (35 for a major, 75 for a superior); only the primary profession's attributes |
| headgear | +1 to one attribute; "Headgear attribute bonuses always stack" |
| a weapon's chance | +1 with a 10 to 20% chance while using skills, which is how 21 is reached; it counts "only for the purposes of a skill's green numbers", and a primary attribute's own effect does not gain from it |
| a weapon "of the profession" | raises one primary attribute to 4 or 5 where it is lower |
| effects | blessings, consumables, skills; and conditions and hexes that lower a rank - Weakness takes 1 from every attribute |

**What a rank does besides scaling skills.** It is what a weapon's, shield's or focus item's
requirement is checked against, and a rank that drops below it makes the item behave as unmet
"until the condition or hex expires". Each profession's primary attribute has an effect of its
own, all ten tabled in `body-values.md`. Dagger Mastery raises the rate of double strikes, and
Death Magic the number of minions a body may keep.

### An effect is one idea with many kinds, and the kinds differ by rule

| rule | the wiki's words | file |
|---|---|---|
| removal is newest first | "the most recently applied effect is always the first one to be removed"; removing "all" is a run of single removals, each able to trigger what is still there | effects |
| calculation is oldest first, usually | "the effect that was first placed on the target in question is usually the first effect to be calculated", with named exceptions | effects |
| a renewal is not an end | a renewed effect "does not end" and "becomes the newest effect"; end effects "usually trigger on all ends except renewal", with named exceptions | effects |
| reapplying keeps the better | "the most recent or the most powerful application takes precedence"; the rule is worded differently for an enchantment and for a condition | effects |
| some kinds hold one at a time | "one stance, one preparation, one party bonus, one glyph, one weapon spell, and one form at a time", each with its own stated order of replacement | effects |
| kinds differ in who can remove them | a foe can remove conditions, hexes, enchantments and stances; not weapon spells, echoes, preparations, glyphs, wards, blessings | effects |
| kinds are nested | "subtypes will be affected by skills that affect skills with a skill type higher up in the hierarchy" | effects |
| a condition is fixed, a hex scales | conditions "always have the same effect regardless of how they were applied": Bleeding 3, Burning 7, Disease 4, Poison 4 pips; Deep Wound 20% of maximum health, at most 100 | effects |
| a maintained enchantment costs upkeep | 1 pip of energy regeneration each; dropped newest first at zero energy, past 10 pips of degeneration, on the caster's death or beyond compass range | effects |
| an effect can end with someone else | maintained enchantments and some hexes end when their caster dies; every effect ends when its wearer dies, except blessings | effects |
| "all effects are internally implemented as skills" | with the possible exception of the hard-mode icon | effects, timing |

### Things that happen are kept apart by exact words

| rule | the wiki's words | file |
|---|---|---|
| damage is not every loss of health | "Damage does not include: health degeneration, life stealing, sacrifice, Pure health loss" | events |
| healing is not every gain of health | healing and health gain are different; life stealing is neither damage nor healing | events |
| one number is one packet | "The term damage source or damage packet refers to each minus number"; an attack skill's bonus joins the attack's packet | events |
| armour-ignoring is a property, not a type | "This property is independent of damage type"; holy damage ignores armour from a skill and not from a weapon | events |
| a subtype triggers its parent | blunt, piercing and slashing trigger what checks for physical; fire, cold, lightning and earth what checks for elemental | events |
| an attack can fail to land in several distinct ways | miss, block, fail, and the three line-of-sight outcomes (obstructed, stray, dodge); a blocked, missed or failed attack "is still considered attack" | events |
| an action can stop in several distinct ways | interrupt, knock down, failure, disable, cancel, death: "Knock downs, death, skill failure, and skill disabling ... are not considered interrupts" | events, timing |
| the state at arrival counts | a projectile misses from Blind applied in flight; an area spell lands "where the foe was when casting finished" | events |
| ally or foe is the only split | "Any creature that is not a foe is treated by the game as an ally"; a party member is a narrower set than an ally | events |

### How values combine is stated case by case

| what | how | file |
|---|---|---|
| regeneration | sources add, then the cap | body-values |
| chances - miss, block, critical | multiply: "two 50% miss chances equal a 75% chance to miss" | events |
| percentage changes | "Percentage modifiers stacking multiplicatively tend to be the rule rather than the exception" | effects |
| damage reduction | three kinds: an amount taken off, a percentage (multiplying), and a threshold | events |
| recharge | reductions multiply and cap at 50%; added recharge and disable time are added after the reduction ("2/3*60s+30s=70s") | timing |
| activation time | capped at -25% and +150%; Fast Casting is outside the cap | timing |
| armour | four ordered steps: core, bonus (net, capped at +25 or the single highest effect, with a floor), penetration as a percentage, special | body-values |
| armour penetration | base: the highest only; bonus: summed and added to the highest base | body-values |
| equipment bonuses that do not stack | "The strongest non-stacking bonus takes precedence over the others, but all the penalties are applied" | effects |
| caps | "applied after all calculations"; a single source can exceed most caps, and the table says which it cannot | effects |

The wiki's one table of caps is quoted whole in `effects.md` and in `timing-and-rules.md`.

### Time, and the life of a skill use

- **The units:** a health pip is 2 health a second; an energy pip is 1 energy in 3 seconds; overcast
  recovers 1 in 3 seconds. No page that was read names a server tick.
- **Each cost is paid at its own moment.** Energy "is spent when the skill starts activation";
  overcast is triggered at the start; sacrifice is taken "after successfully activating"; an adrenal
  skill's pool is reset on activation "whether or not the skill is interrupted or it fails".
- **The stages:** activation, then the skill executes, then an aftercast of three quarters of a
  second where it applies; the recharge "begins recharging at the exact moment the skill is
  completed or prevented". The queue holds one skill.
- **Four endings with different results:**

  | ending | cost | recharge |
  |---|---|---|
  | cancelled | paid, the sacrifice "normally not" | none, and no aftercast |
  | interrupted | paid | runs |
  | failed | lost | "recharges instantly" |
  | knocked down | paid | runs; not an interrupt |

- **An attack skill lands half-way** through the weapon's interval; the intervals are tabled.
- **Natural regeneration** starts 5 seconds after its own listed conditions stop and rises to 7 pips
  at 17 seconds.
- **There is no one "in combat" state.** The wiki has no page for it; natural regeneration, the
  loss of adrenaline and other rules each state their own condition.

### Order

- "In general, the order in which an event occurs directly relates to the order it resolves"
  (`Event_stack.html`, a page the wiki marks incomplete). Its examples: Fragility's damage comes
  after conditions are applied and removed; Spirit Bond reads the damage before Protective Spirit
  reduces it; Lightning Orb cracks armour before it deals its damage.
- "Life steal and health loss happen before all other damage."
- The wiki's list of the order of damage modifiers has 22 steps and says of itself that it "has
  several errors". It is quoted whole in `events.md`.

## Where the wiki cannot answer

| what | state |
|---|---|
| the damage formula | `[ActualDamage] = [BaseDamage] x 2^(([StrikeLevel] - [ArmorLevel]) / 40)`. The page calls it "a temporary placemarker in place of official information" and theorized by players |
| formulas that are pictures on the wiki | eight on the damage page and one on the armour page. The scrape holds no copy of them; the reader of that group fetched the pictures from the live wiki and wrote them out by eye. The sign before the last term of the critical-hit formula is to be checked before it is relied on |
| the armour-penetration formula and the armour-to-damage equation | pictures; one reader had only their tables |
| how a skill's numbers grow with attribute rank | no page in the scrape states the formula or its rounding. This tree has it from Rurik, measured in the client (`game/src/Skills/Factory.rs`, `value_at_rank`); the wiki's notation for it is under "How the wiki writes a number that grows", below |
| base critical-hit chance | not on the page; it points to a developer's talk page, which was not read |
| what the wiki itself marks unknown | exact armour penetration ("exact mechanics are unknown"), the penalty for an unmet weapon requirement ("unconfirmed"), friendly spirit armour in hard mode |
| where two pages disagree | spirit range (2.7 or 2.5 radii); overcast's size ("5 or 10", "3, 5 or 10"); Divine Favor's rounding; Fast Casting on signets; bow attack intervals (2.025 and 2.475, or 2.0 and 2.4); hard-mode foe speed; energy after a shrine resurrection; when natural regeneration starts; four of the named ranges |

Every one of these is quoted in its file as open. None was settled here.

### How the wiki writes a number that grows

A skill's description writes a number that grows with its attribute as three values, `a...b...c`.
They are the number at **0 points, at 12 points and at 15 points** of the attribute. The number
table on a skill's own page gives the value at every rank from 0 to 21; the three in the
description are a summary of it.

The owner first gave the third as 16 points, then 15, then asked for it to be checked against the
tables (2026-12-01: "any other skill will give you its value at every level, see about it"). It
was, on the scrape of the whole wiki:

| skill | the description | the page's own table at 0, 12, 15, 16 |
|---|---|---|
| Flare | 20...56...65 | 20, 56, 65, 68 |
| Healing Signet | 82...154...172 | 82, 154, 172, 178 |
| Sever Artery | 5...21...25 | 5, 21, 25, 26 |

On all three the third number is the table's value at 15 points, and 16 points is a different
number. Six more descriptions were compared with the two ends their pages state - Healing Breeze
(4...8...9), Smite (10...46...55 and 10...30...35), Vampiric Gaze (18...52...60), Empathy
(5...13...15 and 10...46...55), Cry of Frustration (15...63...75) and Distracting Shot (1...13...16)
- and on every one the third number is the page's value at 15. Wastrel's Demise, from the page the
owner pasted, is the same: 1...8...10, and its table gives 10 at 15 and 11 at 16.

**The tables also agree with this tree's formula.** The client's record holds a number's two ends
at rank 0 and rank 15, and `value_at_rank` (`game/src/Skills/Factory.rs`) reads any rank between and
past them, rounding half up. Sever Artery is the test, because its steps are not whole: 5 and 25
give 6, 8, 9, 10, 12 at ranks 1 to 5, 20 at rank 11 and 26 at rank 16, which is the page's table
exactly. So the first and the third number of a description are the record's own two ends, the
second is the formula at 12, and the table past 15 is the formula carried on.

Two limits. The scrape is an old one: Orison of Healing reads 20...60...70 on it, where the owner's
client holds 30 and 80, so a skill changed since. And the page that defines the notation
(`Template:Gr`) was not read: the live wiki refuses automated requests.

## What a body wears and uses (2026-12-02)

The pages this inventory first left out - weapons, upgrades, inscriptions, armour, runes,
insignias, consumables, and the bodies that are not characters - were read on 2026-12-02 by five
readers, at the owner's word, after the mechanics model placed equipment in it
(`docs/port/31-mechanics-model.md`, decision 15). Each reader wrote the inventory of its group and
then, for each entry, the model's route it takes (flat, lasting or clause) and the terms of
`terms.json` that say it. Their instructions are
`docs/evidence/mechanics-inventory/BRIEF-equipment.md`.

| group | file | entries | flat | lasting | clause | none |
|---|---|---|---|---|---|---|
| weapons and off-hand items | `equipment-weapons.md` | 35 | 19 | 3 | 3 | 15 |
| weapon upgrades and inscriptions | `equipment-weapon-upgrades.md` | 106 | 4 | 72 | 21 | 9 |
| armour, runes, insignias, headgear | `equipment-armour.md` | 71 | 6 | 57 | 0 | 8 |
| consumables | `equipment-consumables.md` | 60 | 0 | 22 | 24 | 14 |
| pets, minions, spirits, summons, heroes, henchmen, creatures | `equipment-other-bodies.md` | 47 | 2 | 9 | 6 | 25 (and 9 a body of its own) |

The counts are each reader's; a row with two routes is counted under one or both, as its file says.

**Every entry fits one of the three routes or is a rule of the body.** The "none" entries are not
things worn: they are the body's own values and rules (armour by hit location, the 40-point rule,
the order of armour calculation, a creature's values by level, a pet's growth) or the item system
outside the body (slots, salvage, stacks of 250). No entry needed a fourth route.

**What the terms do not yet say.** Found by every group that read worn items:

- *while worn, and taken off or the weapon set swapped.* No term says an effect lasts as long as its
  item is worn; `when: while_equipped` means a skill on the bar. Every lasting entry of the
  weapon, upgrade and armour groups needs it, as the reference's item auras end with their item.
- *an item's lasting kind.* No `lasting_kind` is an upgrade, an inscription, a rune or an insignia;
  the nearest is `passive_effect`.
- *core and bonus armour.* An inscription's and an insignia's armour is core and uncapped; an
  inherent or other upgrade's is bonus, capped at +25 with the single highest effect above it.
- *by armour piece.* An insignia's or rune's armour counts on its own piece only, and Survivor,
  Radiant and Tormentor's differ by chest, legs and other pieces.
- *counts*: skills recharging, minions, spirits anywhere on the map, equipped signets.
- *base and bonus armour penetration*; *strike level*; *critical factor* (1.414, the scythe 1.09);
  *an unmet requirement* (a weapon at 1/3 of its damage, a shield's or focus's fixed values).
- *consumables*: "don't stack if used twice", the drunk level's five tiers, one summoned ally an
  instance, the morale and death-penalty scale, "cannot be used if it would do nothing".
- *bodies*: one pet, the minion cap checked only when a minion is made, a minion's decay, the
  level table of creatures, hard mode's changes.

Each file lists all of its own `no term` phrases. They are additions to the terms, written when
the mechanism that carries them is built, as every term's parameters are (decision 15 and "What is
not settled", `docs/port/31-mechanics-model.md`).

**Where the pages disagree**, each file quotes both and settles nothing: bow attack intervals and
ranges, the scythe's critical factor, a staff's energy, inscription lower bounds between
`Inscription` and `List_of_weapon_upgrades`, Zealous and Vampiric strength, "of Fortitude",
whether an unmet requirement affects inscriptions, Spiked Eggnog's tiers, the Birthday Cupcake's
sweet points, the experience a level needs, Runes of Holding on two bags. The damage and armour
formulas on the wiki are pictures the scrape does not hold.

## What was not read

- **Single skills.** No skill's own page was opened; a mechanic that exists only on one skill's
  page is not in the inventory. The skill files this tree ships hold each page whole
  (`config/flavors/Vanilla/World/skills/`), from the other scrape.
- **The rows of the skill tables** on the mechanics pages: which skills cause a condition, which
  remove a hex, and so on.
- **Pages met and not read**, among them: the talk pages the critical-hit and half-range notes
  point to; `Unexpected_hero_behavior`, the hero control pages and `Tanking`; `Target_Acquisition`,
  `Targeting` and `Called_target`; `Skill_chaining`, `Attack_Chain` and `Doublecast`;
  `Natural_Resistance`, `Quarterknocking`; `Dishonorable_Combatant_System`; half of
  `Game_mechanics`. Each file lists its own; the equipment files list theirs.
- **Pages the scrape does not hold** under the name asked for, listed in each file with the page
  that was read in its place.

## What comes next

The census of what each skill does is done (`docs/port/30-skill-census.md`), and the mechanics
model is designed against it and this inventory (`docs/port/31-mechanics-model.md`, issue 64). Next
is building it, mechanism by mechanism.
