# Inventory: things that happen (events and actions that change a body at a moment)

Source: the scrape `frenkey-derp/scraped_wiki`, folder `pages/`, read page by page. Every entry names
the page file(s) it rests on. Nothing here is from memory. Where a page does not say, the entry says
"the page does not say".

Notes on how this was read:

- Page text was read with the HTML tags stripped. Characters outside ASCII were rewritten: an arrow
  as `->`, the square-root sign as `sqrt`, a multiplication sign as `x`, a bullet as `*`.
- FORMULA IMAGES. The formulas of `Damage_calculation.html` and one of `Armor_calculation.html` are
  not text: the page shows them as PNG images (`Damage_calculation_1.png`,
  `Damage_calculation_formulaNN.png`). The scrape's `images/` folder does not hold them. They were
  read from the image files the scraped page itself links to (`wiki.guildwars.com/images/...`), one
  by one, and transcribed by eye into ASCII. Each transcription below names its image file. This is
  the only thing in this file not taken from the scrape's own bytes.
- Many titles in the scrape are redirects that hold the text of another page. They are listed at the
  end under "Pages that are copies of another page".
- Most pages carry long tables of skills. The tables were read where they carry a rule; the skill
  rows themselves are quoted only where they show a rule. Skill pages were not opened one by one.

Field names used in every entry: Pages / What it is / Kind / Reads / Changes / Lasts and ends /
Stacks / Triggers / Limits / Interactions / Exceptions / Unsure.

---

## A. Damage

### A1. Damage

- Pages: `Damage.html`
- What it is: "Damage results from actions taken by attackers that subtract a portion of a target's
  health. This includes many attacks or skills (including spells)."
- Kind: something that happens (an event), carrying an amount and a type.
- Reads (the page's list, "When an attacker attempts to damage a target, the following is factored
  in"):
  1. "The damage type, such as fire or blunt."
  2. "The amount of damage done, which may vary due to the target's armor rating granting potential
     resistance or weakness to that specific damage type. In the case of a skill, this may also vary
     due to the skill user's level."
  3. "The attacker's ability to inflict the damage (such as being blinded or affected by a hex with a
     chance of missing, when the target is kiting or out of line of sight)"
  4. "The target's ability to resist this damage (such as using effects that block attacks)."
  5. "Damage modifiers on both sides. An attacker may have bonuses that augment the damage and the
     target may have bonuses that reduce the damage."
- Changes: the target's health, downward.
- Lasts and ends: instantaneous; the page does not say more.
- Stacks: the page does not say.
- Triggers: the page does not say (see the damage-type entries for what watches damage).
- Limits: the page does not say.
- Interactions:
  - "Damage does not include: health degeneration, life stealing, sacrifice, Pure health loss caused
    by skills such as Infuse Health, Spoil Victor or Illusion of Weakness."
  - "Skills dealing shadow damage, holy damage and damage without a specified type (skills with
    descriptions that state "<number> damage" or "+<number> damage"), ignore the target's armor and
    the skill deals exactly its stated amount of damage."
  - ""+<number> damage" always comes in addition to regular, armor-respecting, damage, making this
    more difficult to see."
  - "Frenzied Defense, Frenzy, and Primal Rage double all damage dealt to the user."
  - "Except for prophecies, Bosses deal double damage."
- Exceptions: none listed.
- Term defined: "The term damage source or damage packet refers to each minus number that pops up
  when you take or deal damage."
- Unsure: nothing marked.

### A2. Damage calculation

- Pages: `Damage_calculation.html` (formulas from its images, see the note at the top)
- Status the page gives itself: "It has been suggested that this article should be rewritten" and
  "This info is a temporary placemarker in place of official information. Use at your own
  discretion. Caveat lector." Also: "While no official formula has been given, the following
  formulae have been theorized by players."
- What it is: how the amount of armor-respecting damage is worked out. "When damage is not
  armor-ignoring damage, its value may vary depending on several parameters."
- Kind: a rule about order and arithmetic.

**Every formula on the page**

1. Main formula (`Damage_calculation_1.png`):
   `[ActualDamage] = [BaseDamage] x 2^( ([StrikeLevel] - [ArmorLevel]) / 40 )`
   The page's "Where:"
   - "Base Damage is the damage stated on the skill or a random value in the weapon's range
     (critical hits always use the maximum damage)."
   - "Armor level is the final armor rating obtained after Armor calculation."
   - "Strike Level is:" (`Damage_calculation_formula26.png`)
     `[StrikeLevel] = 5 x [AttributeLevel]  (for weapons)`
     `[StrikeLevel] = 3 x [CharacterLevel]  (for skills)`
   - "Attribute level is the effective rank in the Mastery attribute of the weapon."
   - "Without any other damage modifiers, characters with rank 12 in their weapon attribute or level
     20 are therefore expected to deal the stated damage against foes with 60 armor rating."
   - "In the event of an attack skill dealing +X bonus damage, such as Executioner's Strike, the
     armor-ignoring bonus damage from the skill is added to the base damage of the regular attack.
     Only one damage packet is inflicted."
2. Attribute threshold (`Damage_calculation_formula4.png`):
   `[AttributeThreshold] = ([CharacterLevel] + 4) / 2`
3. Weapon damage including the threshold (`Damage_calculation_formula5.png`):
   `[EffectiveDamage] = [WeaponDamage] x 2^( (5 x [AttributeLevelsUnderThreshold] + 2 x [AttributeLevelsOverThreshold] - 60) / 40 )`
4. Critical hit damage (`Damage_calculation_formula15.png`):
   `[EffectiveDamage] = [MaxWeaponDamage] x 2^( (5 x [AttributeLevel] - 40) / 40 )`
5. Critical hit chance (`Damage_calculation_formula43.png`), introduced by "The exact formula for
   landing a critical chance is as follows:"
   `( 0.05 x 2^( (8 x [LevelA] + 4 x [WeaponSkill] + 6 x min([WeaponSkill], ([LevelA] + 4) / 2) - 15 x [LevelD] - 100) / 40 ) x (1 - [WeaponSkill] x 0.01) ) + [WeaponSkill] x 0.01 - [WeaponCritChance]`
   The page does not define LevelA, LevelD, WeaponSkill or WeaponCritChance. The image is small; the
   sign before `[WeaponCritChance]` was read as a minus and should be checked against the image
   before it is relied on.
6. Skill damage by character level (`Damage_calculation_formula10.png`):
   `[EffectiveDamage] = [SkillDamage] x 2^( (3 x [CharacterLevel] - 60) / 40 )`
7. Closing formula (`Damage_calculation_formula1.png`), under "The following analysis is based on
   level 20 characters with max basic armor and maxed attribute ranks (attribute levels).":
   `[ActualizedDamage] = [EffectiveDamage] x [DefensiveAdjustment]`
   The page does not define DefensiveAdjustment.
8. Armor penetration (on `Armor_calculation.html`, image `Damage_calculation_formula22.png`):
   `[Armor Rating] = [Armor Level] x (1 - [Armor Penetration] / 100)`

**Every listed modifier, in the page's order of sections**

- Hit locations. "Each player and hero can wear up to five pieces of armor - a chest piece,
  leggings, boots, gloves, and a headpiece. Any given attack on a player will hit one of these five
  locations, and only the armor rating of this location is considered." "In most circumstances, the
  chest piece and leggings have a higher probability to be hit, with respectively 3/8 and 2/8 while
  the other pieces each have 1/8." "However as far as melee attacks are concerned, the visual height
  of an attacking monster actually has an influence on the probability: small monsters or those close
  to the ground have higher chances to hit the legs or feet, while very tall or flying monsters have
  higher chances to hit the head or chest."

  | Hit location | Low attack | Normal or ranged attack | High attack |
  |---|---|---|---|
  | Head | 0% | 12.5% | 27.3% |
  | Chest | 18.2% | 37.5% | 40.9% |
  | Hands | 13.6% | 12.5% | 13.6% |
  | Legs | 40.9% | 25% | 18.2% |
  | Feet | 27.3% | 12.5% | 0% |

- Weapon customization. "Weapon customization increases Base Damage by 20%, or a 1.20 multiplier."
- Inscription bonuses ("Base Damage can further be increased by one of the following inscription
  bonuses"): "Strength and Honor" Damage +10...15% while Health is above 50%; "Guided by Fate"
  +10...15% while Enchanted; "Dance with Death" +10...15% while in a Stance; "To the Pain!"
  +14...15%, Armor -10 while attacking; "Brawn over Brains" +14...15%, Energy -5; "Too Much
  Information" +10...15% vs. Hexed foes; "Vengeance is Mine" +10...20% while Health is below 50%;
  "Don't Fear the Reaper" +10...20% while Hexed; no inscription: Damage +10...15% with Energy
  regeneration -1 ("AKA Zealous strength"); Damage +10...15% with Health regeneration -1 ("AKA
  Vampiric strength").
- Slaying suffixes. "In the case of axes, bows, hammers, and swords and (oddly enough) staves, the
  suffix of <affiliation or creature type>slaying can be used to further increase Base Damage by
  +10-20% vs. a specific creature type or affilition": Charr, Demons, Dragons, Dwarves, Giants,
  Ogres, Plants (of Pruning), Tengu, Trolls, Undead (of Deathbane), Skeletons.
- Unreplicable modifiers: "All Decade martial weapons ... have an inherent 20% damage during festival
  events." Fixed extra damage against a creature type on some Prophecies weapons: 1 against Charr
  (Foehammer, Ascalon Longbow), 2 against Dwarves (Battle Axe from Hylas), 3 against undead (4 for
  the hammer), 3 against Giants (Long Sword crafted by Grahame), 9 against Ogres (Ogre-Slaying
  Knife).
- Weapon requirement. "As long as their requirement is met, two identical weapons with different
  requirements will deal the same damage at the same attribute rank." "If you do not meet the
  requirement of the weapon, the weapon will still keep all modifiers, including internal modifiers
  such as built-in additions to damage, but it will only deal 1/3 of its stated damage. For instance
  a sword that deals 11-22 will do 5-8 (11 on critical) if you don't meet the requirement."
- Weapon attribute rank threshold. "the rank in the corresponding "Mastery" attribute when
  applicable (i.e. not for staff or wand) usually increases your "Strike Level" by 5 for each rank.
  However, there is a threshold above which Strike level is only increased by 2 instead of 5 for each
  additional rank". "For level 20 characters, the threshold is rank 12. A level 20 warrior with a
  hammer for instance would have a strike level of 5x12=60 with 12 Hammer Mastery, but a strike
  level of 5x12+2x2= 64 with 14 Hammer Mastery (and not 5x14=70)."

  Table "Effect of Attributes on Weapon Damage (Normalized to level 20)":

  | Rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
  | Percent to rank 0 | 100.0% | 109.0% | 119.0% | 130.0% | 141.0% | 154.0% | 168.0% | 183.0% | 200.0% | 218.0% | 238.0% | 259.0% | 283.0% | 293.0% | 303.0% | 314.0% | 325.0% |
  | Percent to rank 12 | 35.6% | 38.6% | 42.0% | 45.9% | 50.0% | 54.5% | 59.5% | 64.8% | 70.7% | 77.1% | 84.1% | 91.7% | 100.0% | 103.5% | 107.2% | 111.0% | 114.9% |

- Caster weapons. "Wands and staves behave differently from martial weapons: the damage they deal
  only scales up with your character level, as there is no "Mastery" for these two weapon types. A
  level 20 player meeting the listed requirement will deal the listed base damage. Aside from this,
  they behave the same as any weapon."
- Critical hits. "Every attack with a weapon of any sort has a chance of landing a critical hit. Each
  critical hit strikes for maximum damage, with the additional bonus of hitting as though the target
  had their armor level reduced by 20, which is identical to increasing the Strike Level by 20, or a
  41% damage increase." "The frequency of critical hit is dependent upon several factors - both
  attacker and target's level, and if wielding a martial weapon the attribute rank of that weapon."
  "In rough terms, your chance of landing a critical hit against a foe of comparable level with a
  level 12 weapon mastery is roughly 12% - if you're a level 20 character beating up on level 1
  targets with a level 12 weapon mastery, your critical chance is close to 90%."
- Height advantage / disadvantage. "Attacking with a ranged weapon from a higher position increases
  your damage output, while attacking from a lower position lowers it. Height advantage effect is
  currently not well known, but testing has shown that damage increase can scale up to 200% of the
  initial damage on attacks with ranged weapons."
- Skills. "As a baseline, the amount of damage dealt by a skill is listed in that skill's
  description, rounded to the nearest integer. In actuality the damage dealt is rarely the same as in
  the description. Notably, the character's level plays a role in how much damage is actually dealt."

  Table "Effect of Character Level on Skill Damage (Normalized to level 20)":

  | Level | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
  |---|---|---|---|---|---|---|---|---|---|---|
  | Percent | 37.2% | 39.2% | 41.3% | 43.5% | 45.9% | 48.3% | 50.9% | 53.6% | 56.4% | 59.5% |

  | Level | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
  |---|---|---|---|---|---|---|---|---|---|---|
  | Percent | 62.6% | 66.0% | 69.5% | 73.2% | 77.1% | 81.2% | 85.6% | 90.1% | 94.9% | 100% |

- Damage modifiers (the page's own section, whole): "General damage modifiers (such as damage
  reduction from skills like Shielding Hands or increase such as from skills like Frenzy) are taken
  into account at the end of damage calculation for each packet of damage."

**The order the page says things apply in**

The page gives no numbered order. What it states about order, in its own words:

1. Base Damage is taken first ("the damage stated on the skill or a random value in the weapon's
   range"); customization (x1.20) and inscription/slaying percentages "increase Base Damage".
2. The exponent term `2^((StrikeLevel - ArmorLevel)/40)` is applied, with Armor level being "the
   final armor rating obtained after Armor calculation" (so armor penetration is inside the armor
   term; the examples multiply the armor by (1 - penetration) inside the exponent).
3. Armor-ignoring bonus damage of an attack skill "is added to the base damage of the regular
   attack. Only one damage packet is inflicted." In the worked examples the skill's bonus is added
   AFTER the armor term ("Since the skill also deals 21 bonus damage, which is armor ignoring, the
   attack will be dealing 29.1~36.1 damage").
4. "General damage modifiers ... are taken into account at the end of damage calculation for each
   packet of damage." In the worked examples the flat reductions (Knight's Insignia, Rune of
   Absorption, shield inscription) are subtracted after everything else.

The separate page `Order_of_damage_modifiers.html` gives a full ordered list; see A3.

**Every worked example (images transcribed)**

- "A level 15 Elementalist attacks a level 7 Charr (21 AL) with Fireball at rank 8 Fire Magic (69
  damage in the skill description). Each fireball deals:" `69 x 2^((3x15 - 21)/40) = 104.6 damage`
- "A Warrior with a rank 2 Hammer Mastery and a customized 5-10 Hammer attacks a level 2 Flash
  Gargoyle (6 AL) and hitting with a critical hit (+20 to strike level) will deal:"
  `10 x 1.20 x 2^((5x2 + 20 - 6)/40) = 18.2 damage`
- "A Ranger with a customized, 15-28 Half Moon Bow, and a rank 12 attribute to go with it, attacking
  a level 28 Rift Warden (118 AL) with Penetrating Attack (10% armor penetration) will deal:"
  `15 x 1.20 x 2^((5x12 - 118x.9)/40) = 8.1 minimum damage`,
  `28 x 1.20 x 2^((5x12 - 118x.9)/40) = 15.1 maximum damage`. "Since the skill also deals 21 bonus
  damage, which is armor ignoring, the attack will be dealing 29.1~36.1 damage."
- Customized 15-22 Fiery Dragon Sword, Swordsmanship 9:
  `15 x 1.20 x 2^((5x9 - 60)/40) = 13.88 minimum damage`, `22 x 1.20 x 2^((5x9 - 60)/40) = 20.36
  maximum damage`. With attribute 12: `15 x 1.20 x 2^((5x12 - 60)/40) = 18.0 minimum damage`,
  `22 x 1.20 x 2^((5x12 - 60)/40) = 26.4 maximum damage`.
- Level 6 Elementalist, Flare (35 damage at attribute 5): `35 x 2^((3x6 - 60)/40) = 16.90 damage`;
  one level later: `35 x 2^((3x7 - 60)/40) = 17.81 damage`.
- "take a level 30 Elementalist boss casting a level 12 Deep Freeze:"
  `70 x 2^((3x30 - 60)/40) = 117.73 damage`
- Customized 6-10 wand, level 10 character: `6 x 1.20 x 2^((3x10 - 60)/40) = 4.28 minimum damage`,
  `10 x 1.20 x 2^((3x10 - 60)/40) = 7.14 maximum damage`.
- "Every critical hit with a customized top (6-28) axe and a level 12 Axe Mastery will deal:"
  `28 x 1.20 x 2^((5x12 - 40)/40) = 47.5 damage per critical`
- "A 30 damage physical attack directed at a Warrior wearing armor without Knight's Insignia (80 AL,
  +20 AL vs. Physical) using a 16 AL shield, would deal:" `30 x 2^((60 - (80+20+16))/40) = 11.4
  damage`
- Same attack on an Elementalist "(45 AL + 10 AL vs. Elemental, +10AL vs. Fire)":
  `30 x 2^((60 - 45)/40) = 38.9 damage`. "Note that the Elementalist actually suffered more damage
  than what the attack would have naturally dealt. This is the case whenever a target has a net
  armor rating below 60."
- With Knight's insignias, a Rune of Absorption and a shield inscription "Run For Your Life!":
  `11.4 - 3 (Knights Insignia) - 3 (Absorption) - 2 (Shield Handle) = 3.4 damage`
- With "I Am Unstoppable!" or Vow of Piety: `30 x 2^((60 - (80+20+16+24))/40) - 3 - 3 - 2 = 0 damage`
- Armor penetration example: "With the 30 damage attack from the previous examples dealt 11.6 damage
  to a well-defended Warrior, that same attack with 50% armor penetration would deal:"
  `30 x 2^((60 - (80+20+15) x (1 - 50/100))/40) = 31.3 damage`
- Example 1 (two level 20 warriors, 12 Strength and 12 Axe Mastery, sundering axe 20%, +15% while in
  stance, against a warrior with Dreadnought Insignia of Superior Absorption and a shield 16AL with
  -2 damage while in stance). Cleave: "Strength grants 12% penetration, the axe grants 20%
  penetration (20% of the time), the axe has 20% increased damage from customization, the axe has 15%
  increased damage from the modifier and the skill does damage in addition to this attack."
  `116 x (1 - 0.12 - 0.2) = 78.88 AL`; `6 x 1.38 x 2^((60 - 78.88)/40) = 5.970`,
  `28 x 1.38 x 2^((60 - 78.88)/40) = 27.858`; "The skill damage is 26."; reduction
  `-3 (rune) + -2 (stance) = -5`; "the damage range for this attack is between 26.970 and 48.858 with
  an average of 37.914." Penetrating Blow: `116 x (1 - 0.2 - 0.2) = 69.6 AL`;
  `6 x 1.38 x 2^((60 - 69.6)/40) = 7.011`, `28 x 1.38 x 2^((60 - 69.6)/40) = 32.718`; "The skill
  damage is 17."; "between 19.011 and 44.718 with an average of 31.865".
- Example 2 (the same against a monk with 60 AL against physical). Cleave:
  `60 x (1 - 0.12 - 0.2) = 40.8 AL`; `6 x 1.38 x 2^((60 - 40.8)/40) = 11.548`,
  `28 x 1.38 x 2^((60 - 40.8)/40) = 53.893`; "between 37.548 and 79.893 with an average of 58.721."
  Penetrating Blow: `60 x (1 - 0.2 - 0.2) = 36 AL`; `6 x 1.38 x 2^((60 - 36)/40) = 12.550`,
  `28 x 1.38 x 2^((60 - 36)/40) = 58.567`; "between 29.550 and 75.567 with an average of 52.559".
  (In both examples customization 1.20 and the +15% modifier appear as one multiplier 1.38.)

- Reads: base damage, weapon range, customization, inscriptions, creature type, weapon requirement,
  attribute rank, character level, armor of the hit location, armor penetration, critical hit,
  height, general damage modifiers.
- Changes: the amount of one damage packet.
- Lasts and ends / Stacks / Triggers: the page does not say.
- Limits: skill damage in descriptions is "rounded to the nearest integer". No rounding rule for the
  result is stated; examples are printed to one, two or three decimals.
- Exceptions and anomalies visible in the page:
  - The two tables and the examples disagree with nothing stated, but the armor example's text gives
    "11.6 damage" where the image two examples earlier gives "11.4 damage", and the armor
    penetration image uses "(80+20+15)" where the earlier example used "(80+20+16)".
  - Example 1 treats Strength penetration and a skill's/weapon's penetration as a plain sum.
    `Armor_penetration.html` says base penetration does not stack (see A4).
- Unsure (the page's wording): "no official formula has been given, the following formulae have been
  theorized by players"; "Height advantage effect is currently not well known"; "(oddly enough)
  staves".

### A3. Order of damage modifiers

- Pages: `Order_of_damage_modifiers.html`, `Event_stack.html`
- Status the page gives itself: "Note: The information on this page has several errors."
- What it is: "Whenever a character deals damage to another character, various things such as armor,
  skill effects, and damage reduction can change the amount of damage that would be dealt."
- Kind: a rule about order.
- The list: "Things that modify damage happen in the following order, from top to bottom":
  1. "Life steal/Health loss *"
  2. "Base weapon damage"
  3. "Linear elemental damage buffs"
  4. Group: "Flurry", "Dual Shot (assumed)", "Triple Shot (assumed)"
  5. "Armor, armor penetration, character levels and other modifiers. See Damage calculation."
  6. "Attack Skill Damage and linear non-elemental damage buffs"
  7. Group: "Primal Rage", "Frenzy", "Frenzied Defense"
  8. "Xinrae's Weapon"
  9. "Defy Pain"
  10. "Shield Inscriptions"
  11. "Dark Escape"
  12. "Reverse Hex"
  13. "Shelter"
  14. "Protective Bond"
  15. "Group (In order of application)": "Life Barrier", "Life Bond", "Protective Spirit"
  16. "Lightbringer"
  17. ""They're on Fire!""
  18. Group: "Mantra of Flame", "Mantra of Frost (assumed)", "Mantra of Lightning (assumed)", "Mantra
      of Earth (assumed)"
  19. "Mark of Protection"
  20. "Union"
  21. "Group (in order of application)": "Stoneflesh Aura", "Shield of Absorption", "Shielding Hands"
  22. Group: "Reversal of Fortune", "Life Sheath"
  (The stripped text does not show the indentation of the page's nested list; the grouping above
  follows the word "Group" lines as they appear. Where one group ends and single items begin was
  read from the line order only.)
- Notes: "Life steal and health loss happen before all other damage, but life steal can be modified
  by some protective skills." "Entries with (assumed) indicate that they have not actually been
  tested, but that other nearly identical skills performed as such."
- Event stack (`Event_stack.html`, marked incomplete): "The event stack refers to the order in which
  events (skill activation, attack damage, health gain, etc.) resolve once triggered. In general,
  the order in which an event occurs directly relates to the order it resolves." Examples:
  "Fragility deals damage after the application and removal of conditions."; "Spirit Bond and
  Protective Spirit: Spirit Bond triggers on the original damage amount before Protective Spirit
  reduces the damage."; "Preparations are removed after the cast of a replacement preparation, but
  before the new preparation activates. For example, the +0...2...2 Wilderness Survival from
  Trapper's Focus will apply to a cast of Apply Poison."
- Unsure: the whole page ("several errors"); the "(assumed)" entries.

### A4. Armor penetration, and the armor steps the damage formula reads

- Pages: `Armor_penetration.html`, `Armor_calculation.html` (read because the damage formula's
  "Armor level" is defined by it; armor itself belongs to another group)
- What it is: "Armor penetration (often abbreviated as AP) is the amount of armor that an attack or
  spell ignores when calculating damage."
- Kind: a property of a skill or weapon, read by the damage calculation.
- Changes: "an Air Magic spell that grants 25% armor penetration treats a foe with an armor rating of
  80 as if it had only 60 armor, i.e. 80 - 25%*80. This would cause approximately ~41% more damage".
- Stacks: "There are two different types of armor penetration: base armor penetration and bonus armor
  penetration." Base: "the non-stackable, fixed amount of penetration listed in a skill's
  description ... If there is more than one source, only the highest value is used." Bonus: "an
  additional amount of armor penetration, such as "armor penetration +20%". These do stack (adding
  them together) and add to the largest base armor penetration."
- Base sources table: Strength "1% per rank", "When using attack skills"; Air Magic spells 25%, "Each
  one that deals lightning damage"; Penetrating Blow / Penetrating Chop 20%; Penetrating Attack /
  Sundering Attack 10%; Cruel Was Daoshen 10%; Destructive Was Glaive 20%; Destructive Was Glaive
  (PvP) 10% (these three "Affects only Ritualist skills and only while ashes are held"); Sundering
  Weapon 10%; Spear of Lightning 25%.
- Bonus sources: "Sundering weapon upgrades have a 10-20% chance to give attacks an additional 20%
  AP."; "Hornbows have an additional 10% AP on their attacks."; "Judge's Insight gives an additional
  20% to attacks."; "The blessing Warrior's Might grants an additional 10% AP to attacks."
- The armor steps (`Armor_calculation.html`): Step 1 "Add everything from the Core category." Step 2
  "Calculate your net Bonus armor by adding all bonuses and subtracting all penalties from this
  category, including the penalty from Cracked Armor. If the net Bonus is 26 or above, add 25 armor
  or the highest flat bonus provided by a single effect (if higher than 25). ... If the net Bonus is
  25 or lower, add that value. If the net Bonus is negative, it can only decrease your armor to 60,
  or to your Core armor, if that is lower than 60." Step 3 armor penetration (formula 8 in A2).
  Step 4 "Finally, add all the bonuses and subtract the penalties from the skills in the Special
  armor category. The result is your effective armor rating." Special armor: "Bonuses: "I Am
  Unstoppable!", Illusionary Weaponry and Mantra of Signets, and Penalties: Critical hits, Barbed
  Arrows, Healing Signet, Shadowy Burden and the Flux effect Massive Damage."
- Table "Effect of Armor Penetration" (armor level; 0% / 5% / 10% / 25% / 50% penetration):
  40: 141% / 146% / 152% / 168% / 200%. 50: 119% / 124% / 130% / 148% / 183%. 60: 100% / 105% /
  111% / 130% / 168%. 70: 84.1% / 89.3% / 94.9% / 114% / 154%. 80: 70.7% / 75.8% / 81.2% / 100% /
  141%. 90: 59.5% / 64.3% / 69.5% / 87.8% / 130%. 100: 50% / 54.5% / 59.5% / 77.1% / 119%.
- Limits: rounding in the examples: "81 x 0.75 = 60.75, rounded to 61"; "131 x 0.75 = 98.25, rounded
  to 98". "Special armor penalties (including the Flux effect) can lower your effective armor below
  0."
- Interactions: "The armor provided by "I Am Unstoppable!", Illusionary Weaponry and Mantra of
  Signets is not reduced by armor penetration: it is only applied at the end of the armor
  calculation. As such, it is not counted in the bonus armor cap of +25." The critical hit's -20
  armor sits in the Special category, so it is applied after penetration. "Lightning Orb inflicts
  Cracked Armor before doing its damage".
- Exceptions: the +25 rule "results in the bug where armor reduction effects will be ignored when a
  single effect higher than +25 exists and the net bonus is calculated to be 26 or above."
- Unsure: "Anomaly. Armor Penetration does not simply subtract the listed percentage of armor,
  sometimes it subtracts slightly more. The exact mechanics are unknown." "The actual effective armor
  rating after calculation may be one lower than expected if Armor Penetration is involved, because
  its exact mechanics are unknown."

### A5. Damage type (and typeless damage)

- Pages: `Damage_type.html` (`Typeless_damage.html` is a copy)
- What it is: "All damage has a specific type. This classification is used by many skills and armor
  insignia to determine when their effects come into play."
- Kind: a property carried by a damage event.
- The types: Elemental damage (Cold, Earth, Fire, Lightning); Physical damage (Blunt, Piercing,
  Slashing); and Chaos, Dark, Holy, Shadow.
- Reads / Changes: "Such effects are often in the form of extra or reduced armor and also give
  damage reduction against a particular damage type. Many monsters have unseen monster only skills
  that makes them vulnerable or resistant to certain damage."
- Typeless: "Some skills have no listed type. If a skill's description does not specify a damage
  type, it generally inflicts typeless damage."
- Interactions: "Some sources of damage ignore armor, including all skills which inflict shadow
  damage, most skills which inflict holy damage and many skills which inflict typeless damage."
- Lasts / Stacks / Limits / Exceptions: the page does not say.
- Unsure: "generally inflicts typeless damage".

### A6. Physical damage (blunt, piercing, slashing)

- Pages: `Physical_damage.html`, `Blunt_damage.html`, `Piercing_damage.html`, `Slashing_damage.html`
  (the three subtype pages: opening lines and section lists only), `Physical_attack.html`
- What it is: "Physical damage is a type of damage which includes three subtypes". Blunt "is usually
  dealt by hammers"; piercing "by bows, daggers, and spears"; slashing "by swords, axes, daggers, and
  scythes". Blunt is also dealt by "the majority of the necromancer's minions"; piercing and slashing
  by pets.
- Kind: a property carried by a damage event.
- Triggers: "Any source of damage from these types will trigger effects that check for physical
  damage."
- Interactions:
  - "In addition to blunt, piercing and slashing damage, a few skills, such as Ursan Rage, inflict
    generic physical damage without any subtype. Some skills (i.e. Splinter Weapon) also deal
    armor-ignoring damage, which is classified as physical damage by skills which benefit from
    physical damage."
  - Skills listed as benefiting from physical damage: Essence Bond, Order of Apostasy, Order of
    Pain, Order of the Vampire, Barbs, Mark of Pain, Winnowing, Well of Ruin.
  - Conversions: "Stone Striker - converts physical damage you take or deal to earth damage";
    "Greater Conflagration (elite) - converts physical damage into fire damage"; "Elemental
    Resistance - decreases armor rating against physical damage".
  - Protection listed: insignias (Stalwart, Knight's, Infiltrator's, Saboteur's, Vanguard's), basic
    Warrior armor, Rune of Absorption, inscriptions, "of Shelter" upgrades; skills Armor of Frost,
    Frigid Armor, "Obsidian Flesh (elite; due to a bug)", Avatar of Balthazar, Physical Resistance.
  - Physical ATTACK is a different thing: "A physical attack is an attack made with a martial
    weapon. An attack made with a martial weapon counts as a physical attack even if it inflicts a
    non-physical damage type."
- Lasts / Stacks / Limits: the pages do not say.

### A7. Elemental damage (fire, cold, lightning, earth)

- Pages: `Elemental_damage.html`, `Fire_damage.html`, `Cold_damage.html`, `Lightning_damage.html`,
  `Earth_damage.html`
- What it is: "Elemental damage is a grouping of four types of damage".
- Kind: a property carried by a damage event.
- Triggers: "Any source of damage from these types will trigger effects that check for elemental
  damage." "Any damage from the four elemental sources counts as elemental damage, and thus a skill
  like Elemental Resistance will protect against all four sources, while one such as Mantra of Frost
  will only defend against cold damage."
- Limits: "There are no sources of "pure" elemental damage without one of the four subtypes."
- Interactions, per page:
  - Elemental: "Ranger armor, for instance, has an inherent +30 armor rating against elemental
    damage". Benefit: Essence Bond, Intensity, Storm Chaser, Storm's Embrace, Ward of Weakness.
    Conversions: "Stone Striker - converts elemental damage you take or deal to earth damage";
    "Winter - converts elemental damage into cold damage"; "Physical Resistance - decreases armor
    rating against elemental damage"; "Shielding Branches - increases armor rating against elemental
    damage".
  - Fire: "Unlike in some games, fire damage has no inherent effects such as burning on hit.
    However, fire damage is often used to trigger (or triggered off of) burning." "Mantra of Flame -
    also provides energy whenever fire damage is taken"; "Conjure Flame - increases fire damage of a
    weapon that deals fire damage"; "Mark of Rodgort - causes burning whenever hexed foe is struck by
    fire damage"; "Conflagration - causes arrows to deal fire damage"; "Kindle Arrows - causes
    arrows to deal fire damage". Monsters: "particularly effective against plant-type monsters and
    many cold damage-based foes"; "less effective against stony or fire-based enemies".
  - Cold: "cold damage has no inherent effects such as slowing or shattering foes on hit." "Mantra
    of Frost - also provides energy whenever cold damage is taken"; "Conjure Frost"; "Grenth's
    Fingers - converts weapon damage to cold damage"; "Grenth's Grasp (elite) - attack skills
    executed with weapon that deals cold damage also cause crippled"; "Spinal Shivers/Shivers of
    Dread - interrupt foe whenever struck and caster loses energy".
  - Lightning: "Although lightning damage has no inherent effects, many Air Magic skills have 25%
    armor penetration." "Mantra of Lightning"; "Conjure Lightning"; "Destruction - armor-ignoring
    lightning damage".
  - Earth: "Earth damage has no inherent effects". "Mantra of Earth"; "Stone Striker - converts
    elemental and physical damage you take or deal to earth damage"; "Dust Cloak - converts weapon
    damage to earth damage"; "Ebon Dust Aura (elite) - increases earth damage of a melee weapon that
    deals earth damage"; "Staggering Force"; "Avatar of Melandru (elite) - converts weapon damage to
    earth damage"; "Dust Trap - armor-ignoring earth damage".
- Each element page also lists monsters resistant and vulnerable to it (not copied here).
- Lasts / Stacks: the pages do not say.

### A8. Holy damage

- Pages: `Holy_damage.html`
- What it is: "a damage type strongly associated with and inflicted by many Monk Smiting Prayers and
  Dervish Mysticism skills", and by wands and staves of the monk attributes.
- Kind: a property carried by a damage event.
- Interactions ("Game mechanics" section, whole):
  - "Holy damage received is increased by Tormentor's Insignia."
  - "Creatures that have Undead sensitivity to Light take twice the listed amount of damage. These
    are mostly undead and Necromancer minions."
  - "Most skills that directly deal holy damage are also armor ignoring."
  - "Holy damage from weapon attacks is not armor ignoring, though unlike physical or elemental
    damage there are no armor bonuses against it."
- The page splits its skills into "armor-ignoring holy damage" and "armor-respecting holy damage"
  and lists "Skills that cause attacks to deal holy damage" (for example Heart of Holy Flame: "Your
  attacks deal holy damage").
- Rules visible in the listed skill texts: "Deals double damage to summoned creatures" (Banish,
  Banishing Strike); Holy Wrath "Deals 66% of each attack's damage (maximum 5...41...50) back to
  source"; Retribution "33% of each attack's damage (maximum 5...17...20)"; Reversal of Damage
  "Negates the next damage and hits the source for that same amount (maximum 5...61...75)"; Judge's
  Intervention "Negates the next fatal damage"; Scourge Healing "Whenever target foe is healed, the
  healer takes 15...67...80 holy damage".
- Trivia: "Prior to the May 25th, 2007 update, wands and staves inflicted light damage rather than
  holy damage, which was functionally identical".
- Lasts / Stacks / Limits: the page does not say.

### A9. Shadow damage

- Pages: `Shadow_damage.html`
- What it is: "a damage type caused by many necromancer skills."
- Kind: a property carried by a damage event.
- Interactions: "Unlike chaos and dark damage, shadow damage ignores armor." "As with typeless
  damage, there are no known effects which interact specifically with shadow damage."
- Observed in the listed skills: most say only "damage" in their text (for example "Dark Pact.
  Spell. Deals 10...40...48 damage."); Demonic Flesh says "shadow damage".
- Everything else: the page does not say.

### A10. Chaos damage and dark damage

- Pages: `Chaos_damage.html`, `Dark_damage.html`
- What they are: weapon damage types. Chaos is "inflicted by all wands and staves linked to Mesmer
  attributes" and others; dark by wands and staves of Blood Magic, Soul Reaping and others.
- Kind: a property carried by a damage event.
- Interactions: "Chaos damage is not armor-ignoring; it is non-physical, non-elemental damage which
  uses the normal damage calculations." "Unlike shadow damage, dark damage is not armor-ignoring; it
  is non-physical, non-elemental damage which uses the normal damage calculations." "There's
  currently no skill that inflicts direct chaos damage." (the same sentence for dark). "Only one
  dervish form can change a weapon's damage type to chaos" (Avatar of Lyssa) / "to dark" (Avatar of
  Grenth).
- "According to the developers, nothing in the game currently checks for chaos damage, making chaos
  damage functionally identical to dark damage."
- Everything else: the pages do not say.

### A11. Armor-ignoring damage

- Pages: `Armor-ignoring_damage.html`
- What it is: "damage that is always the same amount regardless of the target's armor rating or
  level. This property is independent of damage type."
- Kind: a property of a damage event.
- Reads / Changes: "The damage is a fixed value always defined by a skill. That is, a skill that says
  it deals 50 damage to a foe will deal exactly 50 damage. As such the damage: Is always the same
  regardless of target's armor rating; Ignores character level, e.g. a level 1 character deals the
  same amount of armor-ignoring damage as a level 20 character; Does not benefit from base or bonus
  armor penetration;"
- Interactions: "The damage can still be affected by damage modifiers which affect all damage, i. e.
  damage reduction from skills such as Protective Spirit and Shielding Hands, and damage increase
  from skills such as Frenzy."
- Sources: "Typeless damage; Some typed damage from specific skills, specifically Dust Trap and
  several skills that deal physical damage. Shadow damage (but not Dark damage); Most Holy damage;
  However, holy damage from weapons does not ignore armor (e.g. from wands, staves, or any weapon
  enchanted to deal holy damage); Bonus damage from attack skills; Damage from skills that
  explicitly ignore armor, such as Obsidian Flame."
- Notes: "Skills that inflict direct health loss, life stealing, and health degeneration ignore
  armor, but obey damage reduction rules (e.g. from character level differences)."
- Rules visible in the listed skills: Intensity "The next time you deal elemental damage with a
  spell, other targets in the area take 60...70% of that damage"; Destruction "5...21...25 damage for
  each second the Spirit was alive (maximum 150 damage)"; Energy Blast "1...2...2 damage (maximum
  130) for each point of Energy you have"; Energy Surge "Causes 1...8...10 Energy loss. Deals 9
  damage to target and nearby foes for each point of Energy lost".
- Unsure: "This list or table is known or strongly suspected to be incomplete or missing data."

### A12. Bonus damage of attack skills

- Pages: `Bonus_damage.html` (a copy of `Attack_skill.html`), `Damage_calculation.html`
- What it is: "The + damage (also called bonus damage) from all attack skills ignore armor rating;
  however, the base damage of a weapon is still affected by armor rating. The damage type of the
  bonus damage is the same as the base damage."
- Kind: a property of a skill, folded into one damage event.
- Stacks / order: "the armor-ignoring bonus damage from the skill is added to the base damage of the
  regular attack. Only one damage packet is inflicted." (`Damage_calculation.html`)
- Everything else: see C2.

### A13. Damage reduction

- Pages: `Damage_reduction.html` (marked "Key elements of this terminology-related article are
  incomplete")
- What it is: "Damage reduction or damage mitigation refers to any of three methods of reducing
  incoming or outgoing damage."
- Kind: an effect that changes a damage event.
- The three methods:
  - "Subtractive (or Absorption) reduces or prevents damage by a fixed amount."
  - "Percentage (or Fixed Fraction) reduces damage by a percentage of the total incoming damage."
  - "Threshold (or Damage Cappers) prevents the damage from exceeding a percentage of a certain
    threshold, almost always the target's health."
- Stacks: percentage reduction "lowers damage by a fixed fraction of the original damage; it stacks
  multiplicatively." Runes of Absorption: "-1 (minor), -2 (major), -3 (superior); these do not
  stack." The page gives no stacking rule for the other subtractive sources.
- Limits: threshold reducers "prevent all damage above a certain threshold (generally a percentage
  of the target's maximum health), while having no effect on damage below that threshold."
- Subtractive, against all damage: Union; Life Sheath "only the next source of damage"; Mark of
  Protection "also heals the target for health equal to the amount which damage is reduced by";
  Reversal of Damage "only the next source of damage"; Reversal of Fortune "only the next source of
  damage, also heals the target for health equal to the amount which damage is reduced by"; Reverse
  Hex "only the next source of damage"; Shield of Absorption; Shielding Hands; Stoneflesh Aura; Armor
  of Unfeeling (PvP) "only while activating a Binding Ritual"; Armor of Sanctity "only from foes
  suffering from conditions"; Intimidating Aura "only from foes with less health than you"; Call of
  Protection "only affects your animal companions"; Shield Stance; Defy Pain; Armor of Salvation
  (item effect); Lightbringer title effect "only against demonic servants of Abaddon"; Phase Shield;
  Shielding Urn; Shield of Saint Viktor.
- Subtractive attack damage reduction: Distracting Blow / Distracting Strike "your attack does not
  deal damage"; Life Bond "redirects half of damage against target ally to the monk, redirected
  damage is then reduced"; Grenth's Aura "on self, convert damage into life stealing."; Calculated
  Risk "50% chance to reduce incoming damage to 0, 50% to increase it by 10 instead."; Empathy;
  Siphon Strength; Dulled Weapon; Spiritleech Aura "on your spirits, convert damage into life
  stealing."; Balanced Stance "extra damage from critical hits only"; Nightmare Weapon "on target's 3
  next attacks, convert damage into life stealing."
- Subtractive, against physical damage: Runes of Absorption (above); "Run for your Life!" -1...2
  while in a stance; "Sheltered by Faith!" -1...2 while under the effects of an enchantment; "Nothing
  to Fear" -1...3 while Hexed; "Luck of the Draw" -5 (11...20% chance); "Knight's Insignia: -3 (local
  protection only, i.e. to the specific area protected by the armor to which it is applied)".
- Percentage: Aura of Faith; Life Barrier; Mist Form; Veil of Thorns "only spell damage"; "There's
  Nothing to Fear!"; "They're on Fire!" "only against damage from burning foes"; Mantra of Earth /
  Flame / Frost / Lightning "only" that element; Dark Escape; Smoke Powder Defense; Ether Prism;
  Armor of Unfeeling "only affects your spirits within earshot"; Lieutenant's Insignia; Stone Spores.
- Percentage attack damage reduction: Dual Shot, Triple Shot, Lyssa's Assault, Twin Moon Sweep (PvP)
  "from self"; Life Attunement "from allies"; Flurry "from self"; the condition Weakness.
- Threshold: Shelter; Protective Spirit; Protective Bond "only attacks or spells"; Shadow Form "if
  your damage packet is too high"; Defiant Was Xinrae; Xinrae's Weapon.
- Order: "See also: Order of damage modifiers" (A3).
- Unsure: the page is marked incomplete.

### A14. Direct damage, damage over time, scatter

- Pages: `Direct_damage.html` (incomplete), `Damage_over_time.html`, `Scatter.html`,
  `Area_of_effect.html`
- Direct damage: "damage dealt directly to a target by attacks and/or skills, with few or no
  conditions attached." ""By Ural's Hammer!", Ebon Battle Standard of Honor, and Vengeance increases
  direct damage dealt by allies."
- Damage over time: "dealing sustained damage not at once but averaged over a given time period.
  Most damage over time skills deal damage over discrete time increments, however others deal damage
  only when a specific triggering condition is met. The term is also used to refer collectively to
  both true damage over time effects and health degeneration effects, which are similar, but
  technically a form of non-damage health loss." The page sorts skills into "Timed multiple damage
  packet", "Triggered multiple damage packet" and "Postponed timed and triggered single damage
  packet" (with "See also: End effect"). "With very short (but non nul) timings: Dancing Daggers;
  Dual attacks, they aren't instant (compared to Sun and Moon Slash); Dual Shot, Forked Arrow, Triple
  Shot". "Skills which reduce damage are very effective at countering DoT skills."
- Kind: a pattern of damage events in time.
- Scatter (what area damage over time triggers in AI bodies): "Scattering refers to groups of enemy
  targets breaking aggro and/or moving out of an area of effect". "As a rule of thumb, all AoE skills
  that cause damage over time also cause scatter (such as Savannah Heat). AoE skills with a single
  packet of damage do not cause scatter." "AoE skills that lack damage over time do not cause
  scatter, even if the effect could be reduced or avoided by scattering. Panic and Spiteful Spirit
  are prominent examples". "All targets in a group will scatter at the same time, cancelling their
  current action to do so." "Targets will run from the epicenter of the skill that causes scatter,
  unless they would run into another skill that causes scatter in that direction." "While foes in
  normal mode do not scatter easily, foes in hard mode are more prone to do so. Heroes and henchmen
  have the same scatter rate in both modes." "Whirling Defense ... As it does not cause damage over
  time, it will not cause scatter, regardless of how often it is triggered."
- Exceptions: "After skill updates it is a common sight to see new AoE skills fail to scatter foes."
- Unsure: "As a rule of thumb".

---

## B. Health and energy changing at a moment

### B1. Health loss

- Pages: `Health_loss.html` (marked incomplete)
- What it is: "Health loss is the decrease of health. Health loss can be caused by seven different
  mechanics: Damage; Health degeneration; Sacrifice; Life stealing and Life Draining; Health decrease
  due to a decrease in maximum Health; The loss of all health due to an instant death effect; Direct
  health loss which does not fit into any of the above categories".
- Kind: something that happens.
- The narrow meaning: "Often health loss is used to refer specifically to this final category of
  health loss. When a skill's description refers to health loss, this is the type of health loss it
  refers to."
- Changes (examples the page lists): Infuse Health, Flesh of My Flesh "lose half your current
  health"; Order of Undeath "lose 2% of your maximum health every time your minions hit"; Illusion of
  Weakness "health loss is regained when damage drops your health below 25% of your maximum"; Ether
  Prodigy "for each point of energy you have, when it ends"; Grenth's Balance "if you have more
  health than target foe" / "if target foe has more health than you"; Spoil Victor "whenever target
  foe attacks or casts a spell on a creature with less health"; Pain of Disenchantment "upon
  enchantment removal; possesses adjacent range"; Agony "affects all foes within earshot"; Dark Aura
  "whenever target ally sacrifices life"; Order of Apostasy, Rend Enchantments "for each Monk
  enchantment removed"; Signet of Binding "when activated". Binding rituals whose spirit causes
  health loss on itself: Agony, Earthbind, Rejuvenation, Shelter, Wanderlust.
- Interactions: not damage (`Damage.html`: damage does not include "Pure health loss"). "Skills that
  inflict direct health loss, life stealing, and health degeneration ignore armor, but obey damage
  reduction rules (e.g. from character level differences)." (`Armor-ignoring_damage.html`). "Life
  steal and health loss happen before all other damage" (`Order_of_damage_modifiers.html`).
- Lasts / Stacks / Limits: the page does not say.

### B2. Life stealing (and Life Draining)

- Pages: `Life_stealing.html` (marked incomplete; `Steal_health.html`, `Life_steal.html` are copies),
  `Life_Draining.html` (`Life_Stealing_(effect).html` is a copy)
- What it is: "Life stealing means transferring life from the target to the user."
- Kind: something that happens; moves health from one body to another.
- Reads: the target's remaining health (for the cap below).
- Changes: the target loses health, the user gains "exactly that much health".
- Limits: "If your character uses a skill or effect that would steal more Health than a foe actually
  has, the foe will lose all of its health plus 1, and your character will gain exactly that much
  health."
- Interactions:
  - "Life stealing does not count as damage or healing, therefore it ignores armor and bypasses most
    forms of protection."
  - "Skills that interact with life stealing" (the page's list): Life Sheath, Reversal of Fortune,
    Shielding Hands, Union, Vengeful Weapon, Weapon of Remedy.
  - "Life steal and health loss happen before all other damage, but life steal can be modified by
    some protective skills." (`Order_of_damage_modifiers.html`)
  - Damage can be turned into life stealing: Grenth's Aura, Spiritleech Aura, Nightmare Weapon
    (`Damage_reduction.html`).
  - Not healing: "Health regeneration, life stealing, life draining ... do not count as healing"
    (`Heal.html`).
- Life Draining (vampiric weapon effect): "You steal 1...5 Health each time you hit." "This effect is
  the result of being hit by a Vampiric weapon's attack." "Anomaly. Despite stating Life Stealing,
  this effect is not reduced by Shielding Hands, making it function more like Health loss and gain."
- Lasts / Stacks: the pages do not say.

### B3. Sacrifice

- Pages: `Sacrifice.html`, `Cancel.html`, `Fail.html`
- What it is: "Sacrifice cost is a resource cost required by a few skills, mostly from the
  necromancer profession. After successfully activating these skills, you forfeit a fraction of your
  maximum health, making it possible to sacrifice yourself to death."
- Kind: a cost of a skill, paid as an event on the user.
- Reads: the user's maximum health.
- Changes: the user's health, by the listed percentage of maximum health (for example Blood is Power
  33%, Blood Ritual 17%, Dark Pact 10%, Blood of the Master "5%+", Ritual Lord 2%, Holiday Blues 50%;
  monster skill Jade Brotherhood Bomb 100%).
- Limits: "Similar to Life Stealing, if a character uses a skill or effect that would sacrifice more
  Health than it actually has, it will lose all of its health plus 1."
- Interactions:
  - "Sacrifice counts as health loss and cannot be eliminated by any means, although you can reduce
    sacrifice costs by lowering your maximum health."
  - "Health sacrifice also ignores the short span after resurrection during which accumulating of
    Death Penalty would be prevented."
  - Paid "After successfully activating". On cancel: "Health Sacrifice costs are normally not
    incurred." (`Cancel.html`). On failure the cost "is lost": "the skill cost (i.e. adrenaline,
    energy, overcast and/or health sacrifice) used on its activation is lost" (`Fail.html`).
  - "Skills which interact with sacrifice": Awaken the Blood, Contagion, Dark Aura, Masochism,
    Scourge Sacrifice, Soul Taker.
  - Not damage (`Damage.html`).
- Exceptions: "Bug. Despite not stated, Verata's Gaze actually has a 0% health sacrifice cost."
- Trivia: in the beta "sacrifice skills applied a fixed health cost".
- Stacks: the page does not say.

### B4. Health gain

- Pages: `Health_gain.html` (marked incomplete)
- What it is: "Health gain is the increase of health. Health gain can be caused by six different
  mechanics: Healing; Health regeneration; Life stealing and Life Draining; Resurrection; Health
  increase due to an increase in maximum health; Direct health gain through skills or effects".
- Kind: something that happens.
- The narrow meaning: "Often, health gain is used to refer specifically to this final category of
  health gain. When a skill's description refers to health gain, this is the type of health gain it
  refers to."
- Interactions: "Direct health gain is not healing. It is unaffected by healing modifiers and does
  not trigger skills that trigger on healing (e.g. Scourge Healing). Unlike healing, skills that
  cause health gain can increase a spirit's health."
- Display: "An increase of your health or an increase of health caused by your skills is displayed as
  a blue number. This does not include health increases by regeneration or increases in maximum
  health."
- Lasts / Stacks / Limits: the page does not say.

### B5. Healing

- Pages: `Heal.html` (`Healing.html` is a copy)
- What it is: "Healing is both a general term for the act of gaining health and a specific mechanical
  term related to certain effects that grant health."
- Kind: something that happens.
- Reads: modifiers on the caster and modifiers on the healed.
  - On the caster ("Only specific sources of healing are modified"): "Unyielding Aura (elite) -
    increases healing of all monk spells"; "Healer's Boon (elite) - increases healing of Healing
    Prayers spells"; "Healer's Covenant (elite) - decreases healing of Healing Prayers spells";
    "Smiter's Boon - doubles the Divine Favor bonus for Smiting Prayers spells"; Stone Spores.
  - On the healed ("will affect any healing the target receives, including Divine Favor and any
    indirect effects, but not health gain"): increases: Life Attunement, Aura of Faith. Decreases:
    Predatory Season, Defile Flesh, Lingering Curse, Malign Intervention, Mark of Death, Deep Wound.
- Stacks / Limits: of the decreases: "These effects stack multiplicatively. Healing reduction from
  multiple sources is capped at -40%."
- Triggers: "Skills that punish healing": Scourge Healing, Soul Bind; "These skills are not
  triggered by all forms of healing."
- Which healing is affected by which modifier:
  - "Affected by all modifiers ... and they trigger both punishment hexes": "All skills with a direct,
    immediate healing effect. This includes immediate conditional healing (e.g. Dismiss Condition)
    and healing of multiple targets (e.g. Heal Party)." Plus "Some indirect healing": Healing Hands,
    Patient Spirit; "Blood Bond's healing when the foe dies"; Mantra of Signets; Mist Form; Avatar of
    Dwayna, Faithful Intervention; "There's Nothing to Fear!".
  - "Only affected by modifiers on the healed. They do not trigger the punishment hexes.": "The
    Divine Favor bonus and Healing Burst's AoE effect." and "All indirect healing dealt by effects
    unless specifically mentioned above. This includes healing dealt by enchantments, chants, glyphs
    etc."
- Interactions: "Health regeneration, life stealing, life draining and most effects described as
  causing the target to "gain health" rather than be "healed" do not count as healing; these are not
  modified by healing modifiers, nor do they trigger the hexes mentioned above." Spirits are immune
  to "All forms of healing, including Divine Favor" (`Spirit.html`).
- Display: "Blue numbers are shown even when no health are actually gained (usually because the
  character is at full health)."
- Exceptions: "Anomaly. Several skill descriptions, such as those of Healing Burst, Mantra of Signets
  and Mantra of Signets (PvP) use the wording "health gain", but actually cause healing."

### B6. Energy gain, energy loss, energy steal (and what the Energy page says of the pool)

- Pages: `Energy_gain.html` (this title holds the text of the Energy page),
  `Energy_management.html` (overview and "Direct energy gain" read; the rest is build advice),
  `Energy_denial.html`, `List_of_energy-related_skills.html` (headings and the "energy stealing"
  rows), `Energy_Drain_(effect).html`
- Pages that do not exist: `Energy_loss.html`, `Energy_drain.html` (see the end).
- What it is: the wiki has no page defining energy gain, loss or steal as mechanics. It lists them
  as kinds of skills: "Skills with energy gain modifiers (On self / On allies / On foes)", "Skills
  with energy loss modifiers (On anyone / Environment effects / On self / On foes)", "Skills with
  energy stealing".
- Kind: something that happens to the energy value.
- What the Energy page says the events act on: "Each pip of Energy regeneration generates 1 Energy
  every 3 seconds." "Anything that changes maximum energy will also have an effect on current energy
  - in this way, it is possible for characters to have negative energy, although the UI will still
  indicate 0 energy. Energy will continue to regenerate at the same rate while it is below 0. This
  mechanic can be used to avoid energy denial." "there is a regeneration/degeneration cap of 10 for
  energy ... if you are maintaining enchantments, having 11 or more pre-cap energy degeneration will
  cause you to lose maintained enchantments until your pre-cap degeneration is brought down to 10."
- Limits / rounding (Energy page notes): "Similar to duration effects, the percentage energy effects
  of Attuned Was Songkai are rounded up from 0.5." "Unlike duration effects, the percentage energy
  effects of Auspicious Incantation, Elemental Attunement, Master of Magic, and Quickening Zephyr are
  rounded down from 0.5." "The percentage of energy recovered through Elementalist attunements,
  except Elemental Attunement, are rounded half to even, e.g. 2 energy is recovered from a 5 energy
  spell, but 6 energy is recovered from a 15 energy spell and so on."
- Energy steal (`Energy_management.html`): "A few mesmer skills can steal energy from foes, usually
  this requires to either interrupt a chant or spell or cast a hex that will cause spells or attacks
  to fail." "A few skills mimick the energy stealing effect: Energy Tap, Energy Drain, Drain
  Delusions (requires a mesmer hex) will cause a minor energy loss on a foe and return you an amount
  of energy based on how much energy was lost that way." Rows under "Skills with energy stealing":
  "Steal 1 Energy from nearby foes when you lose a Dervish enchantment"; "Target foe's next spell
  fails and you steal 5...12...14 Energy"; "Interruption effect: steal 5...13...15 Energy whenever
  target foe casts a spell (10 seconds)"; "you steal 0...4...5 Energy from all foes in the area".
- Energy loss used as input to another amount (`Energy_denial.html`): "Energy Burn and Energy Surge
  inflict damage based on the energy loss."; "Energy Drain and Energy Tap causes the user to gain
  energy based on the energy loss."; "Ether Feast heals the user based on the energy loss."; "Drain
  Delusions if a hex is removed. Causes the user to gain energy based on the energy loss."
- Triggers named for energy loss on a foe (`Energy_denial.html`): "whenever the enchanted target is
  struck in melee" (Ancestor's Visage, Sympathetic Visage); "for each successful spell" (Arcane
  Languor, overcast); "for each second in adjacent range of the target's initial location" (Chaos
  Storm); "on each spell cast by the hexed foe" (Depravity); "if it ends prematurely" (Ether
  Phantom); "on interrupt" (Power Leak); "the next time the hexed foe uses an elite skill" (Price of
  Pride); "each time they use a skill or attack" (Quicksand); "whenever the hexed foe attacks"
  (Spirit Shackles).
- Triggers when energy reaches zero: "Malaise ends when the energy of target foe reaches 0"; the same
  for Mind Wrack and Wither; "All cause damage when the foes reaches 0 energy".
- Interactions with death: "Death also causes the loss of all energy and adrenaline ... and prevents
  energy regeneration." (`Death.html`)
- Energy gained when hit (`Energy_management.html`): "The mesmer mantras (earth, lightning, frost,
  flame) and the ranger stance Storm Chaser will give the user energy whenever hit by the appropriate
  elemental damage"; "Bonetti's Defense and Wary Stance ... refunding energy whenever blocking".
- Energy Drain (effect): "Environment Effect. While in the area, foes suffer from -4 Energy
  degeneration."
- Unsure: the pages do not say what happens when a steal or loss asks for more energy than the target
  has, nor whether a steal returns the amount asked or the amount lost, except the three "mimick"
  skills, which return "based on how much energy was lost".

---

## C. Attacks and what happens to them

### C1. Attack (and auto attack)

- Pages: `Attack.html` (marked incomplete), `Auto_attack.html`
- What it is: "An attack is performed whenever your weapon is swung or launched at a foe."
- Kind: an action.
- Triggers: "Hitting with attacks is the most common way to build adrenaline." "Brawler's and
  Nightstalker's Insignias increase armor rating while attacking."
- Auto attack: "When a character is ordered to attack or use an attack skill on a foe, the character
  will continue to attack automatically and indefinitely until the target dies or a different
  command is given." "Auto attacking can be cancelled by moving or using the "Action: Cancel Action"
  keybinding".
- Interactions: an attack is interruptible ("Actions that can be interrupted include any skill with
  an activation time and all attacks", `Interrupt.html`). "you cannot attack (and therefore cannot
  get energy nor adrenaline) while using skills with an activation time" (`Energy_management.html`).
- Everything else: the pages do not say (attack speed is on a page not read).

### C2. Attack skill, melee attack, ranged attack, bow attack, pet attack

- Pages: `Attack_skill.html` (`Bonus_damage.html` is a copy), `Melee_attack.html`,
  `Ranged_attack.html` (`Projectile_attack.html` is a copy), `Arrow.html` (holds the text of the Bow
  attack page), `Pet_attack.html`
- What it is: "An attack skill is defined as "an enhanced melee or projectile attack"." "When
  activated, they cause you to attack and provide a damage bonus or additional effect for that
  attack."
- Kind: a property of a skill / an action.
- Reads: the wielded weapon. "Subtypes of the type "attack skill" require the attacker to be wielding
  a specific kind of weapon (or have a living pet)."
- Timing: "If an attack skill does not specify an activation time, it takes as long to activate as it
  does to make an attack. If an attack skill does specify an activation time, the activation time is
  affected by any effect that alters attack speeds, and the attack occurs halfway through the
  activation." Also `Interrupt.html`: "their effects are triggered halfway into the casting time."
- Subtypes: Melee attack (Axe, Hammer, Sword, Dagger [Lead, Off-hand, Dual], Scythe, Pet attack);
  Ranged attack (Bow, Spear).
- Melee: "Melee attacks have the same damage type as the weapon used to perform them. Many skills
  will refer to "melee attacks" or "in melee". These skills will affect both normal attacks and
  attack skills." "A melee attack skill ... can often be executed with any melee weapon."
- Ranged: "Ranged attacks are attacks performed with ranged weapons - bows, spears, staves and
  wands." "The range of these attacks depends on the weapon used. Bows and spears are affected by
  height. Staves and Wands, are not affected by height." "Most ranged attack skills have the same
  damage type and range as the weapon used to perform them, with a few exceptions like half range
  attacks." "Attacking spirits from Binding rituals use ranged attack skills with the same range as
  longbows and flatbows, and are affected by height." "Bone Fiends use ranged attacks with half the
  range of a longbow or flatbow, and are also affected by height."
- Bow: "Bow attacks have the same damage type and flight characteristics as the bow used to perform
  them." "Many skills will refer to "bow attacks" or "arrows". These skills will affect both regular
  bow attacks and bow attack skills." "Expert Focus is the only skill that specifically affects bow
  attack skills."
- Pet attack: "A pet attack provides a buff on your animal companion, which activates on its next
  attack, unlike other attack skill types. The buff lasts ten seconds, which is not listed in skill
  descriptions." "You can only have one pet attack buff on your pet at a time." "It is not possible
  to interrupt a pet attack by interrupting the owner, one needs to interrupt the pet directly".
  "Successful Clumsiness will not remove the pet attack buff." "The buff effect applied by Pet
  attacks is not considered an attack skill, and as such Strength and skills such as Anthem of
  Weariness do not trigger. However, activating a pet attack is considered as using an attack skill
  for the purpose of Zealous Anthem and Anthem of Fury, and pet attacks are melee attacks on the
  skillbar for the purpose of skills such as Defensive Stance or Deadly Paradox."
- Exceptions: "Many monsters can ignore the weapon restrictions of their attack skills." "Bug. Even
  with a clear line of sight, all spirit (e.g. Anguish), bow, and spear attack skills have a chance
  of not activating when standing on a bridge or stairway and on some inclines or overpasses".
  "Anomaly. Using a pet attack while enchanted with Assassin's Remedy doesn't remove a condition."
  "Anomaly. Contrary to what the concise description suggests, Spear Swipe is not a melee attack, but
  a spear attack with touch range." (`Touch.html`)
- Related lists on the page (not copied): skills that increase the effectiveness of attack skills,
  counter them, recharge them, disable them, end if you use one.

### C3. Hit

- Pages: `Hit.html` (marked incomplete)
- What it is: "A hit is caused whenever an attack connects with the target. Any time an attack is
  blocked or misses, there is no hit."
- Kind: an event; one outcome of an attack.
- Triggers: "Results of hits: Causes damage. Builds adrenaline. Triggers effects that require a hit."
  "Some hits are critical hits."
- Interactions: "Skills that require an attack do not always require a hit." "Using dagger attacks
  out of sequence does not result in hits."
- Everything else: the page does not say.

### C4. Critical hit

- Pages: `Critical_hit.html`, `Damage_calculation.html`, `Kiting.html`
- What it is: "A critical hit is a successful attack that deals additional damage, by negating 20
  points of armor rating. In addition, player characters deal maximum damage with their weapons."
- Kind: an event; a kind of hit.
- Reads ("The chance of scoring a critical hit depends on these factors"): "The target's level
  compared to the attacker's level. For martial weapons, the attacker's rank in the weapon's
  attribute. For assassins, their rank in Critical Strikes. Skills and active effects can improve or
  reduce the likelihood. For animal companions, the owner's Beast Mastery rank is the only factor."
- Certain critical: "Moving targets always suffer critical hits when attacked from behind by a melee
  weapon." "This status is known as fleeing and results in drastically more critical hits against
  melee." (`Kiting.html`)
- Changes: "critical hits by players using weapons always deal maximum damage ... In addition,
  critical hits also do additional damage due to armor penetration. The exact formula is: [maximum
  damage] * 1.414". "Scythes do less damage (about [maximum damage] * 1.1)." "The bonus factor of
  1.414 is based on the square root of two, which is the amount of extra damage done by lowering
  armor by 20 points." The chance formula is formula 5 in A2.
- Stacks: "Critical hit chance is additive between skills, but multiplicative between the effects of
  base crit rate, Critical Strikes rank, and the combined effect of skills. The base crit rate
  depends on the weapon's mastery attribute and the levels of both the attacker and defender."
- Table, "Critical hit chance in % from Critical Strikes rank, Critical Eye, Way of the Assassin
  (WotA) and Way of the Master (WotM), ignoring base crit rate". Columns: rank; Critical Strikes;
  Critical Eye * CS; WotA * CS; (Critical Eye + WotA) * CS; WotM * CS; (Critical Eye + WotM) * CS.
  The scraped cells run together; the splits below are by eye and the first rows are unsure.
  rank 0: 0, 3, 5, 8, 3, 6. 1: 1, 5, 8, 11, 6, 9. 2: 2, 6, 10, 15, 8, 13. 3: 3, 8, 13, 18, 11, 16.
  4: 4, 10, 16, 21, 14, 19. 5: 5, 11, 18, 25, 16, 23. 6: 6, 13, 21, 28, 19, 26. 7: 7, 15, 24, 31,
  22, 29. 8: 8, 16, 26, 34, 24, 33. 9: 9, 18, 29, 38, 27, 36. 10: 10, 20, 32, 41, 30, 39. 11: 11,
  21, 34, 44, 32, 43. 12: 12, 23, 37, 48, 35, 46. 13: 13, 24, 39, 51, 38, 49. 14: 14, 26, 42, 54,
  40, 52. 15: 15, 28, 45, 58, 43, 56. 16: 16, 29, 47, 61, 46, 59. 17: 17, 31, 50, 64, 48, 62.
  18: 18, 33, 53, 67, 51, 66. 19: 19, 34, 55, 71, 54, 69. 20: 20, 36, 58, 74, 56, 72.
- Skills that increase the chance: ""Fear Me!" - (shout) +5...25...30% melee attacks on non-moving
  targets"; "Critical Eye - (skill) +3...13...15%"; "Siphon Strength - (hex) +33% on target"; "Way of
  the Assassin - (stance) +5...29...35%, if wielding daggers"; "Way of the Master - (enchant)
  +3...27...33%, if wielding a non-dagger weapon"; ""Go for the Eyes!" - (shout) +30...86...100%,
  (PvP) +30...66...75%".
- Skills that prevent critical hits: "Stoneflesh Aura - to user (does not prevent extra effects from
  'on critical hit' skills)"; "Stone Sheath - to user and target ally"; "Armor of Unfeeling - to
  controlled spirits"; "Dulled Weapon - from foe". "Balanced Stance - prevents extra damage from
  critical hits". "The Armor of Salvation consumable provides immunity to 50% of critical hits."
- Triggers (skills that benefit): Critical Chop "interrupt"; Disrupting Accuracy "interrupt, if using
  a bow"; Keen Arrow "+5...21...25 damage"; Critical Agility, Critical Defenses "reapplies itself";
  Critical Eye "gain 1 energy"; Dark Apostasy "remove enchantment"; Way of Perfection "gain
  10...34...40 health"; Vicious Attack "Deep Wound for 5...13...15 seconds"; "Stun on Critical Hit -
  Knock down" (a passive monster skill, `Stun_on_Critical_Hit.html`).
- Interactions: "Critical hits do not target any specific armor piece". "Critical hits are not
  affected by elevation. If the elevation bonus is higher than a critical can achieve, then that
  value is used instead." (`Flight_time.html`, the Bow page). The -20 armor is a Special armor
  penalty (A4).
- Exceptions: "Spirit attacks can cause critical hits, but they don't deal extra damage. This is
  relevant for skills like Turtle Shell." "Anomaly. Critical hits do not cause Animal companions and
  minions to hit for maximum damage, but they do get the same bonus factor (1.414...)." "The Holy
  Staff offered by the collector Saba Blackstone is the only weapon that decreases critical hit
  chance, by 5%."
- Unsure: pets' multiplier "is not known, but is suspected to be approximately sqrt(2) (~141%) before
  rounding" (`Pet.html`). "Isaiah Cartwright posted an excel formula for base critical hits on his
  talk page." (the talk page is not in the scrape's `pages/` as read).

### C5. Miss

- Pages: `Miss.html`
- What it is: "A miss is an attack that fails to hit its target because of direct interference."
- Kind: an event; one outcome of an attack.
- Reads: chance-to-miss effects on the attacker (Blind: "Blind creatures have a 90% chance to miss
  with all attacks."; hexes such as "25% chance to miss", "50% chance to miss").
- Stacks: "The chance to miss stacks multiplicatively (rather than additively). For example, two 50%
  miss chances equal a 75% chance to miss."
- Timing: "One can miss projectile attacks even if the effect (e.g. Blind) is applied after the
  attack but before the projectile reaches its target. For example, attacking before getting blinded
  does not guarantee a hit."
- Triggers (from the listed skills): "Target foe takes 1...37...46 damage whenever it fails to hit"
  (Price of Failure); "You gain 1...3...3 Energy whenever this foe misses".
- Interactions: "Blocking, failing, straying, being obstructed, and dodging are not the same as
  missing". No hit, so no hit results (C3). "projectiles from missed ranged attacks will fly off to
  the side of the target".
- Other rows: "attacks against you miss" (an enchantment on the target); "You cannot miss target
  foe"; a spirit giving "15% chance to miss with ranged attacks".
- Limits / Lasts: the page does not say.

### C6. Block (and unblockable, block effect, evade)

- Pages: `Block.html` (`Unblockable.html` is a copy), `Block_effect.html`, `Evade.html`,
  `Projectile.html`, `Dodge.html` (the Ranger skill)
- What it is: "Blocking is one of the game mechanics that prevents an attack from hitting. A blocked
  hit deals no damage, yields no adrenaline to the attacker nor the blocker".
- Kind: an event; one outcome of an attack.
- Reads: chance-to-block effects on the target.
- Stacks: "There is no cap on stackable blocking skills, but the effects are multiplicative. This
  means that two 50% chance to block skills do not add up to a 100% chance to block. Rather the first
  block skill applies, and any attack that bypasses that has to pass the second block skill for a
  total effective chance to block of 75%."
- Triggers: "many skills can punish a target for blocking, providing extra damage, knockdowns, or
  other penalties if the attack is blocked." "A block effect is the result of a successful block
  while under the influence of a skill. Typical effects can be beneficial to the user (e.g. removing
  conditions), negative for the foe (adding a condition or bonus damage), or come at a cost (e.g.
  damage to the spirit that help the user to block)." "Furious Axe (adrenaline gain if blocked)".
- Interactions:
  - "they do not prevent the damage from non-attack skills."
  - Unblockable: "Other skills bypass blocking or disallow the target to block." The page lists
    unblockable skills by profession; it gives no further rule for the property.
  - Projectiles: "When a skill refers to blocking projectiles, projectile spells (such as Disrupting
    Dagger) are not blocked; only arrow, spear, staff, and wand projectiles are." "Unlike projectile
    attacks, projectile spells cannot be blocked." (`Projectile_spell.html`). ""Projectiles" means
    ranged attacks from weapons, not projectile spells." (`Dodge.html`)
  - A blocked attack is still an attack: "Like block or miss, a failed attack skill is still
    considered attack (even if the target suffers no damage) and will still trigger effects from
    skills such as Empathy." (`Fail.html`)
- Evade: "As of the update on 1st of Feb. 2007, this mechanic has been permanently removed from the
  game. All instances of Evade have been replaced by Block." "This mechanic worked exactly like
  Block, causing attacks to deal no damage. The only difference was the trigger effect of some skills
  only activated on Evade but not on Block." "Promise of Death currently uses this term."
- Limits: "There is no cap".

### C7. Blind's effect on attacks

- Pages: `Blind.html`, `Miss.html`, `Projectile.html`, `Projectile_spell.html`
- What it is: "Condition. While suffering from this ailment, your melee and missile attacks have 90%
  chance to "miss." Your projectiles also have a greater chance to stray from their intended
  target." Concise: "Your projectile spells also have a greater chance to stray".
- Kind: an effect on a body, read by the attack outcome.
- Changes: 90% miss on attacks; "they only have a one in ten chance of hitting with attacks."
- Interactions: "Projectile spells will not automatically fail to hit if the caster is blinded, but
  they have a greater chance to stray from their intended target." "Your projectiles may stray
  slightly off course while blinded ... They sometimes lean to the left or right side of a target, if
  the target moves or stop moving this can cause "stray" or "dodge". Other misses will simply display
  as the word "miss"." Applied in flight counts (C5 timing).
- Lasts: "A Rune of Clarity and the inscription "I Can See Clearly Now" can be used to reduce Blind
  duration by 20% each."
- The amount of the "greater chance to stray": the page does not say.

### C8. Line of sight: obstructed, stray, dodge (and kiting)

- Pages: `Line_of_sight.html` (`Obstructed.html`, `Stray.html` are copies), `Kiting.html`,
  `Projectile.html`
- What it is: "Line of sight (LoS) is the straight line path from you to your target. Projectile
  spells and ranged attacks require a clear line of sight (i.e., no obstacles) so that the projectile
  can hit the target; otherwise, the projectile has no effect."
- Kind: an outcome of a projectile.
- The three outcomes: "Obstructed: if the target was behind a physical barrier when the projectile
  was fired. Stray: if the target is moving toward an obstructed location. Dodge: if the target kites
  (changes direction), causing the projectile to land in the place where the target would have
  been."
- Interactions: "Unlike blocking, failing, and missing, line of sight does not require skill-based
  interference." "Area of effect damage ... can be partially mitigated via team members kiting in
  different directions". "Projectiles can be blocked by in-game objects (such as walls, rocks, the
  undersides of bridges, etc.)."
- Exceptions: "Anomaly. Sometimes stray appears when the target appears to have dodged." "Bug. You
  can appear to have a visible line of sight and fail to hit a target. This is common when the target
  or the attacker is on a bridge." "Bug. You can hit a target even without a visible LoS, because the
  game mechanics ignore the vertical-axis (sometimes referred to as the Z-axis). For example, a melee
  attacker standing directly below an enemy behaves as if next to that foe." "Bug. Bows frequently
  fail to work properly on bridges, stairs and balustrades. It's possible to use a touch skill on an
  enemy, then attempt to shoot it with a bow, and get the "obstructed" message."

### C9. Projectile (and projectile spell, bow flight)

- Pages: `Projectile.html` (marked incomplete), `Projectile_spell.html`, `Flight_time.html` (holds
  the text of the Bow page)
- What it is: "A projectile in Guild Wars describes ranged weapons and spells that result in a
  visible object fired by the user, aiming towards their target."
- Kind: something that happens over a short time (launch, flight, arrival).
- Reads: "A projectile's trajectory is calculated based on the location and velocity of the target at
  the time of fire, automatically "leading" targets. Projectiles can be dodged by changing speed or
  direction after they are fired."
- Rules: "A projectile requires a clear line of sight; however, it does not require a clear flight
  path." "Some projectiles have a higher flight speed than others". "All projectile weapons have
  unlimited ammunition." "Bows and spears have increased range and damage when used against
  lower-elevated targets and decreased range and damage when used against higher-elevated targets."
- Projectile spell: "a spell which produces a magical projectile that has a flight time and arc
  size." "Similar to projectile attacks, projectile spells can fail to hit its target if there is no
  clear line of sight or the target dodges." "Glyph of Swiftness affects the movement speed of
  projectile spells."
- Bow table (type; attack speed; range in aggro-circle radii; flight time "at shortbow range"; arc):
  Flatbow 2.025 seconds, 1.48, 0.88 seconds, High. Longbow 2.475 seconds, 1.48, 0.59 seconds,
  Medium. Hornbow 2.700 seconds, 1.2, 0.59 seconds, Medium, "10% armor penetration". Recurve Bow
  2.475 seconds, 1.2, 0.40 seconds, Low. Shortbow 2.025 seconds, 1.0, 0.59 seconds, Medium.
- Elevation: "Projectile weapons inflict more damage against foes at lower elevation and less damage
  against foes at higher elevation. Testing has yielded attacks that can do up to 200% of the listed
  maximum damage (not including modifiers)". "Range is also affected by elevation: arrows fly further
  from higher elevations (relative to target) and shorter from lower elevations."
- Interactions: knockdown of the shooter: "Bug. If a creature is knocked down while their projectile
  attack is mid-flight, such as a bow projectile attack, the projectile will not hit its destination
  until that creature would no longer be stunned." (`Knockdown.html`). Effects applied during flight
  count (C5). Projectile interrupts "need time to travel to your target" (`Interrupt.html`).
- Unsure: "Range is approximate".

### C10. Skill failure and cancel

- Pages: `Fail.html` (marked incomplete), `Cancel.html`
- What it is: "A skill can fail if some of its requirements are not met or if failure is triggered by
  another skill's effect. When a skill fails, its activation is disrupted, it recharges instantly
  and the skill cost (i.e. adrenaline, energy, overcast and/or health sacrifice) used on its
  activation is lost."
- Kind: an outcome of a skill activation.
- When ("situations when a skill user does not meet the skill's requirements"): "The user having a
  low rank in a certain attribute. In this case, the skill usually still has a 50% chance of
  success." "The user activating a skill specifically requiring a previous Lead, Off-hand or Dual
  attack on the target, a Knockdowned or hexed foe or an enchanted user." "The target of the skill
  dying (or casting a spell targeting prevention skill) during the activation. Some AoE skills will
  still activate successfully because they actually consider the target's location and not the
  target itself".
- Interactions: "Like block or miss, a failed attack skill is still considered attack (even if the
  target suffers no damage) and will still trigger effects from skills such as Empathy." "The Loose
  Magic environment effect causes failure of all skills." "Unlike interruption and knock down, there
  are currently no effects which prevent skill failure." Failure is not an interrupt
  (`Interrupt.html`).
- Exceptions: "Despite Hex Breaker's description stating that the next hex against the user will
  fail, the hex is actually cast successfully (it is however not applied)." For dagger chains the
  rule differs: "Failed attacks do not cause the skill to recharge. Failed dual attacks still cause
  two attacks, but none will hit." (`Dagger_attack.html`) against "it recharges instantly" here.
- Cancel: "Cancelling has the following results: The cancelled skill does not activate. The skill's
  initial costs (e.g. energy, adrenaline and overcast) are still incurred. Health Sacrifice costs are
  normally not incurred. The skill does not need to recharge. The skill's aftercast delay will not
  activate." "Most quick attack skills cannot be canceled by use of the Cancel Action hotkey;
  however, it is still possible to cancel these skills by swapping weapons from within your
  inventory".

### C11. The assassin chain: dagger attack, lead, off-hand, dual; double strike

- Pages: `Dagger_attack.html`, `Lead_attack.html`, `Off-hand_attack.html`, `Dual_attack.html`,
  `Double_strike.html`, `Daggers.html`, `Skill_chain.html`
- Pages that do not exist: `Dual_wield.html` (no page by that name; `Two-handed.html` exists and is
  about weapons that take both hands).
- What it is: "Assassin attacks are designed to be used in the following order: Lead attack ->
  Off-hand attack -> Dual attack. This combination is referred to as an attack chain."
- Kind: a rule about order between skills; a state kept on the target for the attacker.
- State: "When a lead, off-hand or dual attack successfully hits a target, that target's target
  display health bar will display an icon corresponding to the lead, off-hand or dual attack, and is
  only visible to the player that initiated the attack chain on that target. This icon lasts for
  about 15s, after which it disappears, and the attack chain must be restarted. The icon also
  disappears if the user dies, and does not reappear if the user is resurrected."
- Rules:
  - Lead: "A lead attack is an attack performed with daggers requiring no prerequisite." "Lead
    attacks cannot double strike."
  - Off-hand: "requires a prerequisite to be completed. Prerequisites range from lead attacks to
    hexes and enchantments to knockdowns." "Off-hand attacks cannot double strike."
  - Dual: "A dual attack will always double strike and the listed skill effect is applied twice, once
    for each strike." "Dual attacks always double strike, hitting twice during their use, applying
    the skill effects each time, and rolling independently for each strike."
  - "All Off-hand attack and Dual attacks except Golden Skull Strike (and Palm Strike which is not an
    off-hand attack but counts as one) have a requirement to land, typically to be preceded with the
    successful strike of the previous attack type, and will fail if this requirement is not met,
    using up the energy cost of activation but causing the attack not to hit. Lead attacks can be
    used without such a requirement."
  - "Some skills require a lead, off-hand or dual attack, but do not count as one. Some skills that
    are not dagger attack count as lead attacks or off-hand attack." Rows seen: a half range spell
    "Three projectiles ... Counts as a lead attack"; a touch skill "Counts as a lead attack"; a melee
    attack "Inflicts Blindness (5...8 seconds). Counts as a lead attack"; a spell "This skill counts
    as an off-hand attack. Must follow a lead attack."
  - "Failed attacks do not cause the skill to recharge. Failed dual attacks still cause two attacks,
    but none will hit." "Using dagger attacks out of sequence does not result in hits."
    (`Hit.html`)
- Double strike: "A double strike is a form of attack made by assassins, in which both daggers strike
  at once. The chance of performing a double strike with a normal attack is increased by 2% with each
  rank in Dagger Mastery. Locust's Fury ... increases the chance of such a double strike by 50%."
  "Dual attacks automatically double strike, while all other attack skills are incapable of double
  striking." "All daggers have an inherent 2% chance of double strike that stacks with any chance
  granted by the Dagger Mastery attribute, so at 16 Dagger Mastery a pair of daggers have an average
  attack interval of 0.99 seconds." Daggers: "Maximum damage range: 7-17", "Attack speed: 1.33
  seconds" ("Excluding double strikes").
- Interactions: "Dagger chains are particularly vulnerable to being interrupted, disabled, or have
  their recharge time increased. If all lead attacks are unusable, most off-hand and dual attacks are
  unusable as well." Dual attacks are listed as damage over time "with very short (but non nul)
  timings ... they aren't instant (compared to Sun and Moon Slash)" (`Damage_over_time.html`).
- Unsure: "about 15s".

---

## D. Where an event reaches

### D1. Range and the named ranges

- Pages: `Range.html` (`Melee_range.html` is a copy), `Area_of_effect.html`, `Touch.html`
  (`Touch_skill.html`, `Touch_range.html` hold the same text), `Adjacent.html`, `Nearby.html`,
  `In_the_area.html`, `Earshot.html`, `Casting_range.html`, `Half_range.html`, `Spirit_range.html`,
  `Point_blank_area_of_effect.html`, `Danger_Zone.html`, `Compass.html` (range lines only)
- Page that does not exist: `Spellcasting_range.html`. The wiki's name is casting range / spell
  range (`Casting_range.html`, `Spell_range.html`).
- What it is: "Range is a property of many skills that defines the distance at which a skill can
  successfully connect to its target. It can be either distance between the user of a targeted skill
  or auto attack and the target; or size of an area of effect: the distance between the center and
  the border of the area."
- Kind: a property of a skill; a rule about which bodies an event reaches.
- Units: "In-game units of distance are internally measured in inches [citation needed], known to
  some players as "gwinches"".
- Targeting ranges (`Range.html`):
  - Touch and melee: "At 144 gwinches, this is the shortest unit of distance used in the game."
    "This is the targeting distance for touch and melee skills; it is the AoE range called adjacent
    to target." `Touch.html`: "Touch skills have slightly less range than adjacent... 86.746987951%
    to be exact."
  - Casting range: "1248 gwinches, just over 1.2 times the size of the Danger Zone. It is the default
    range for most skills, including generic skills, spells, signets, echoes, and targeted shouts. It
    is also the range of all caster weapons (i.e. staffs and wands)."
  - Projectile range: "depends on the weapon used and is affected by height: the range increases when
    the target is below the attacker and decreases when it is above." "Shortbows and spears can reach
    1004 gwinches"; "Hornbows and recurve Bows reach 1273 gwinches"; "Flatbows and longbows have a
    range of 1498 gwinches ... Attack spirits also use this range." "The range of Bone Fiends is half
    the range of a longbow." "Staffs, Wands, and projectile spells use spell range instead; they are
    not affected by height."
  - Half range: "require being 50% closer to the target compared to similar skills; any AoE effects
    operate at the indicated distance. For skills, signets and spells, this means half of spell
    range, i.e. 0.6 times the radius of the danger zone. For ranged attack skills, this means half
    projectile range, which still depends on the range of the weapon used, and is still affected by
    height." `Half_range.html`: "The actual range of half-range spells is closer to 62%."
- Area ranges (`Area_of_effect.html`, "Radii from smallest to largest"):
  - Adjacent: "166 gwinches, roughly 1/6 the size of the aggro bubble ... Skills that target oneself
    use this version of adjacent."
  - Adjacent to target: "The standard area of effect for melee attacks, touch skills, and scythe
    radius. Skills that target others and say "adjacent" usually use this range instead."
  - Nearby: "252 gwinches, roughly 1/4 the size of the aggro bubble or 1.5x adjacent." "Anomaly.
    Aftershock, Dragon's Stomp, Earthquake, Flame Burst, Frozen Burst, Gust, Healing Ribbon,
    Incendiary Bonds, Liquid Flame, Phoenix, Rodgort's Invocation, Shatterstone, Stone Sheath, Winds
    of Disenchantment, and Whirlwind have a slightly smaller radius of 240 gwinches."
  - In the Area: "322 gwinches, roughly 1/3 the size of the aggro bubble, slightly below 2x adjacent,
    and the largest area of effect that any offensive spell currently has (e.g. Deep Freeze). Ward
    and well spells have this area of effect."
  - Earshot: "1012 gwinches, exactly the size of the aggro bubble, and the largest standard area of
    effect." "Most shouts have this range ... Scrolls of Resurrection also have earshot range."
    "Anomaly. Some shouts have a slightly smaller radius of 1000 gwinches." "Targeted shouts use
    spell range instead."
  - Spirit range: "2512 gwinches, slightly less than 2.5x the aggro bubble and slightly more than
    half of party range." "Soul Reaping gathers energy from deaths within slightly less than spirit
    range, 2508 gwinches." "Four spirits affect a smaller area: Destruction and Preservation affect
    "in the area;" Agony and Rejuvenation affect "earshot"."
  - Party area / compass: "5020 gwinches, the largest in the game, and only for skills that affect
    the whole party (e.g. Heal Party). It is about 12% larger than the area visible on the compass."
    "This distance is also the visual range for creatures, bundles and objects; outside this range,
    they fade from sight and cannot be selected."
- Shapes: "Point blank on user", "Point blank on target", "Line: Skills that cause a long,
  linear-shaped effect on the ground (e.g Lightning Javelin)." "All skills with an area of effect
  greater than the target itself will apply to all targets in a circle within the mentioned
  proximity of the skill, regardless of any vertical height difference."
- Point blank: "a type of skill that creates a small area of effect from the location of the user or
  a target, which does not persist over time. Some skills can trigger PBAoE multiple times during
  their respective durations."
- Timing rules:
  - "Spells which target a foe with area damage over time at a location, such as Fire Storm, take
    place where the foe was when casting finished. The spell doesn't fail if the target dies before
    the casting finishes and continues as normal until the effect itself finishes."
  - "Spells which require a nearest target, such as Spirit Siphon or Well of Blood, also use casting
    range ... these skills will select the nearest appropriate target within casting range the moment
    they finish activating."
  - "Maintained enchantments will be automatically dropped if the target ends up beyond this
    [compass] range. There is a grace period of 5 seconds ... Recall is an exception ... the grace
    period is only 1 second."
  - "If the target is out of range when activating a skill, your character will path toward the
    target ... stopping to activate it shortly after entering range." "Characters attempting to use
    shouts outside the range will not attempt to close the distance". "Corpse-exploitation skills
    will not activate unless there is an exploitable corpse within spell range."
- Exceptions: "Cautery Signet and Mystic Healing are exceptions - they have unlimited range."
  "Skills with the same mentioned range may vary minutely in the actual activation distance."
  "Certain creatures have weapons that have a larger-than-normal range, e.g. Siege Turtles and
  Urgoz."
- Where the pages disagree with each other (all quoted, none resolved here):
  - Adjacent: "roughly 1/6 the size of the aggro bubble" (`Area_of_effect.html`) against "(1/9 of the
    aggro bubble)" (`Adjacent.html`).
  - In the area: "slightly below 2x adjacent" (`Area_of_effect.html`) against "exactly twice adjacent
    range" (`In_the_area.html`).
  - Spirit range: "2512 gwinches ... roughly 2.5 times" (`Range.html`) against "roughly 2.7 Danger
    Zone radii" (`Spirit.html`).
  - Attack spirit range: "1498 gwinches, about 1.5 times the Danger Zone" (`Range.html`) against
    "1.35 Danger Zone radii (the same range as Longbows)" (`Spirit.html`, `Spirit_range.html`) and
    1.48 (the bow table).
  - Touch at 144 gwinches against "86.746987951%" of adjacent (166 x 0.86746987951 = 144).
- Unsure: "[citation needed]" on the unit; the "Number of skills" section is marked incomplete.

### D2. Target, ally, foe, party

- Pages: `Target.html`, `Ally.html`, `Foe.html`, `Party.html`, `Spell_targeting_prevention.html`
- What it is: "Target, as a noun, refers to the creature, interactive object, bundle or item another
  creature has selected. The target will be the primary recipient of any attack or skill they use."
- Kind: a rule about what counts as what (who an event may be aimed at).
- Rules:
  - "Skills can only target creatures." Target restrictions: "Ally; Other ally. Cannot self-target;
    Animal companion; Party member; Other party member; Foe; Charmable animal (Only used by Charm
    Animal.); Summoned creature; Minion; Spirit; Allied Spirit; Fleshy creature (Only Malign
    Intervention ...); Corpse; Exploitable Corpse (mostly Necromancer skills); Dead party member
    (all Resurrection skills)".
  - Untargeted skills "work independently of the selected target" and "will work even when a specific
    game mechanic prevents targeting, e.g. Aegis can enchant someone inside a Well of the Profane and
    Inferno can be use against someone using spell targeting prevention."
  - Defaults: "Skills that target an ally, excluding skills that target other ally (cannot
    self-target), will automatically target the user. Skills that target allied minions, spirits or
    exploitable corpses will automatically be used on the closest fitting creature."
  - Ally: "From the player's point of view, an ally is any creature who may be target of
    non-offensive skills and can't be attacked." "All party members are allies. Each player is
    counted as their own ally". "Animal companions brought by party members are allies, but not
    party members." "Summons, such as minions and spirits, will be allied to the party of the
    summoner and hostile to their foes." "Allies who are not party members will not be affected by
    spells or skills that specify "party members" instead of "allies". For some skills this isn't
    true, but such cases are believed to be bugs in the skills' wording."
  - Foe: "A foe is any creature that can be the target of an attack or an offensive skill." "Any
    creature that is not a foe is treated by the game as an ally." "Foes can be hostile to each
    other."
  - "The foe/ally status is not definitely fixed. In some situations, foes may become allies and
    vice-versa." "Minions can be turned into allies (e.g. using Verata's Aura) or become hostile
    (e.g. if the owner dies)."
  - Passive foe: "They do not aggro unless they take damage or the party attacks or uses an offensive
    skill on them, which cause them to become hostile."
  - Party: "Pets and NPCs that appear in the Allies section are not considered party members". Party
    range: D1. "Spirits are allies, not party members; they are not affected by party skills such as
    "Watch Yourself!"." (`Spirit.html`)
  - Dead bodies: "A dead character is not a valid target for any skills except for resurrection
    skills and skills which specifically state that they target a corpse." (`Death.html`)
  - Spell targeting prevention: "some enchantments ... make it impossible to be targeted by hostile
    spells (all spells for Vow of Silence)." A target gaining it during an activation makes the skill
    fail (`Fail.html`). "Touch skills that are not spells or attacks will bypass targeting
    prevention" (`Touch.html`).
- Exceptions: "While they are passive and their names are colored green, charmable animals are
  considered foes for skills that target creatures and all Point blank area of effect skills that
  affect foes, but allies for the 'select nearest ally' key command and some point blank effects that
  affect allies." Water Buffalos "cannot be targeted, so they can only be damaged with some point
  blank area of effect skills."
- Unsure: "The mechanics that decide whether they are considered allies or foes by untargeted skills
  are currently unknown."
- Not copied: the Foe page's AI notes (target choice "weakest foes (by health and armor rating) and
  closest foes", Blind and Backfire use by AI), which belong to behaviour.

---

## E. Stopping a body's action

### E1. Knockdown

- Pages: `Knockdown.html` (`Knock_down.html` is a copy), `Stun_Immunity.html`,
  `Stun_on_Critical_Hit.html`, `Quarterknock.html`, `Knock-lock.html`
- What it is: "A knock down or KD causes a target to temporarily fall down. Knocked down characters
  cannot move, activate skills with an activation time or aftercast delay, or switch weapons."
- Kind: an event that starts a short state on a body.
- Lasts: "Unless otherwise stated, a knock down lasts 2 seconds; it can be extended to 3 seconds
  using Stonefist Insignias or certain skills. Junundu Tunnel and Reaper's Sweep can knock down for 3
  seconds; three other skills can knock down for 4 seconds (Choking Breath, Backbreaker, and Psychic
  Instability)."
- Stacks: "A knocked-down target cannot be knocked down again until they get up; however, they can be
  knocked down again the instant they begin to rise (see quarterknocking)."
- Limits: "Stonefist Insignia increases the duration of all knock downs inflicted by the Warrior by 1
  second. This upgrade cannot extend durations beyond 3 seconds." "The skill Earthbind sets a minimum
  duration of knock downs to 3 seconds. It also bypasses Stun Immunity, but has no effect on other
  skills that prevent knock downs."
- Interactions:
  - With interrupts: "Knock downs mostly function the same as standard interrupts; however, since
    they are technically different game mechanics, KDs can interrupt through skills such as Mantra of
    Concentration." "Knock downs, death, skill failure, and skill disabling ... are not considered
    interrupts; skills that prevent interrupts (such as Mantra of Resolve) are ineffective against
    these actions." (`Interrupt.html`)
  - Immunity: "Stun Immunity ... prevents them from being knocked down." ("Monster cannot be
    stunned."; "Earthbind is the only skill that bypasses this skill's effect.") "Characters inside a
    Siege Devourer or Desert Wurm are immune to knock downs." "Dhuum and Shiro cannot be knocked down
    ordinarily, unless the duration of the KD is extended (e.g. via a Stonefist Insignia)."
  - Critical hit: "Some foes carry Stun on Critical Hit, causing knock down to foes against whom they
    score a critical hit."
  - Minions "can be knockdowned"; spirits "Can be affected by knock down".
  - Skills gated on it: off-hand attacks may require a knocked-down foe; Holy Strike "more holy
    damage if target is knocked down".
  - "Lyssa's Haste, Fleeting Stability and Shield of Force can be used to prevent quarterknocking on
    oneself." Balanced Stance "can help prevent knockdowns" (`Kiting.html`).
- Exceptions: "Anomaly. When used on a foe during casting, they often keep casting for 1-2 seconds
  more, or until the cast finishes; then it spontaneously fails. This doesn't affect gameplay."
  "Anomaly. Shadow stepping while knocked down effectively removes the knocked down state, but adds a
  delay on the effects of skills activated afterwards until their animations "catches up"". "Bug. If
  a creature is knocked down while their projectile attack is mid-flight ... the projectile will not
  hit its destination until that creature would no longer be stunned." "Characters are knocked down
  when consuming Battle Isle Iced Tea."
- Trivia: "The game sometimes refers to knock down as stun".
- Quarterknock: "It is based off the time that a skill will start to activate if it was queued to be
  cast while the caster was knocked down."

### E2. Interrupt (and interrupt effects, easily interrupted)

- Pages: `Interrupt.html` (`Interruption.html` is a copy), `Interrupt_effect.html`,
  `Easily_interrupted.html`
- What it is: "an action that prevents a foe from completing their current action. An interrupt can
  be triggered by a skill or an effect."
- Kind: an event on a body that is mid-action.
- Reads: what the target is doing. "Actions that can be interrupted include any skill with an
  activation time and all attacks." "You cannot interrupt a character who is running, using an emote,
  or activating a skill without an activation time." "Some interrupts affect only spells or attack
  skills, while others will not interrupt unless certain prerequisites are met."
- Changes: "If you are interrupted: Your character staggers back for a split second ... Your current
  skill ends and it cannot be activated again until it has recharged. Any skills waiting to be
  activated will be un-queued."
- Triggers: "Interrupts will only trigger if they successfully interrupt a skill or action."
  "Interrupt effect is the term for game mechanics triggered by an interrupt."
- The rules for the added effect of an interrupting skill:
  - Spells and signets: "will trigger that additional effect so long as the condition for
    interruption is met and so long as that additional effect is not a knockdown." "if Power Spike is
    used on a target who is casting a spell or chant, and that spell or chant is not interrupted,
    that target will still take damage. However, skills such as Psychic Instability and Signet of
    Clumsiness will not knockdown a target who is not interrupted."
  - Attack skills: "will also cause its additional effects so long as the condition for interruption
    is met and so long as that additional effect is not an increased disable time." Exhausting
    Assault: "a target who is casting a spell yet is not interrupted will still suffer overcast."
    Distracting Shot: "a target who is using a skill yet is not interrupted will not have that skill
    become disabled." Savage Slash: "will still receive additional damage."
  - Hexes: "There are five hex skills which conditionally cause an interruption. Clumsiness and
    Wandering Eye are immune to all forms of interruption prevention ... Shivers of Dread and its
    duplicate cause energy loss regardless of interruption so long as the condition for interruption
    is met. Rust is technically a hex spell, yet ... causes a direct interruption".
- Interactions: "The dazed condition interrupts the target's spells on application, and a dazed
  target's spells are interrupted by any successful attacks." Easily interrupted: "a property of some
  skills that means that any successful attack will interrupt the skill during its activation. All
  traps are easily interruptible, unless the target is under the effects of Trapper's Focus."
  Knockdown, death, failure and disabling are not interrupts (E1). Attack skills: "their effects are
  triggered halfway into the casting time. For this reason it can be difficult to successfully
  interrupt them."
- Exceptions: "In the case of Frustration, damage will trigger even if the target is under an effect
  that prevents interruption." "In the case of Simple Thievery, if a skill is prevented from being
  interrupted ... that skill will not be disabled and Simple Thievery will not become a copy of that
  skill."
- Lasts / Stacks / Limits: the pages do not say.

### E3. Disable

- Pages: `Disable.html` (`Disabled.html` is a copy)
- What it is: "To disable a skill is to make that skill unavailable to use by adding recharge time to
  it."
- Kind: an event on a skill slot of a body.
- Causes: "Circumstances or location (you); Effects of a skill on a foe; Effects of a skill on your
  other skills; Effects of a skill on itself".
- Changes: "If the skill specifically mentions that it will disable a foe's skill for an "additional
  amount of time," then that time will be added to the normal recharge time of the disabled skill."
  "If an adrenal skill is disabled, that skill's adrenaline will be lost. While an adrenal skill is
  disabled, it cannot gain adrenaline until it has recharged."
- Interactions: "skills that decrease recharge time do not affect disabled skills." Self-disable
  (Dervish Avatars): "This differs from normal skill recharge in that it is not subject to reduction
  by other effects (e.g. Quickening Zephyr), but does not trigger if the skill does not successfully
  activate." Wrong weapon: "This is different than the normal "disable" mechanic, as such skills do
  not enter recharge and do not lose accumulated adrenaline." Pet death: "the owner's skills are
  disabled for a duration based on their Beast Mastery rank when their animal companion dies"
  ("10...4...3 seconds", `Pet.html`), "In PvE and in PvP-arenas where their owner suffers Death
  Penalty"; not when "the owner is not primary or secondary ranger". Disabling "can stop an action
  from completing" but is not an interrupt (`Interrupt.html`).
- "Disable is a specific term that differs from other similar terms (such as fail, interrupt, and the
  term cannot)."
- Unsure: the section "Skills that cannot be disabled" is marked incomplete.

### E4. Daze's effect on casting

- Pages: `Dazed.html`, `Interrupt.html`, `Easily_interrupted.html`, `Touch.html`
- What it is: "Condition. While Dazed, you take twice as long to cast spells, and all your spells are
  easily interrupted."
- Kind: an effect on a body, read by spell activation and by hits.
- Changes: spell activation time x2; spells become easily interruptible ("any successful attack will
  interrupt the skill during its activation").
- Triggers: "The dazed condition interrupts the target's spells on application". "Bug. Dazed will
  interrupt spells upon application, regardless of the source of the condition."
- Lasts: "Silencing upgrade components for weapons increase Dazed duration by 33%. A Rune of Recovery
  and the inscription "Soundness of Mind" can be used to reduce Dazed duration by 20%."
- Interactions: "Some touch skills are also spells, so they will be affected by daze". "To protect
  yourself against Dazed, you can use skills that cause attacks to either miss or be blocked."
- Stacks / Limits: the page does not say.

---

## F. Death and return

### F1. Death (and instant death, party wipe)

- Pages: `Death.html` (`Dead.html` is a copy), `Party_wipe.html`
- What it is: "Death occurs whenever a creature's health drops to zero."
- Kind: an event; begins the dead state.
- Changes: "In some modes of gameplay, whenever a character dies, they incur a -15% Death Penalty
  which reduces their maximum health and energy." "Death also causes the loss of all energy and
  adrenaline, removes most effects and prevents energy regeneration." "Upon death, characters will
  leave behind an exploitable corpse". "Upon death, all effects gained from skills or consumables are
  removed except for certain consumable effects" (Rock Candy Rush; consumable set effects; Lunar
  Fortune effects). "Dead characters do not gain their share of party experience."
- Triggers (the page's lists): effects that trigger "from damage that would cause death" (Divine
  Intervention, Judge's Intervention, Angelic Bond); "upon the death of" a non-spirit creature (Edge
  of Extinction, Pestilence), an ally (Dwayna's Sorrow, Death Nova, Death Pact Signet), an allied
  minion (Feast for the Dead, Jagged Bones, Putrid Flesh), a spirit (Gaze of Fury, Reclaim Essence,
  Spirit to Flesh, Feast of Souls, Rupture Soul), a foe (Blood Bond, Icy Veins, Malign Intervention,
  Putrid Bile, Reaper's Mark, Incendiary Bonds, Assassin's Promise, Asuran Scan), "the summoned
  creature the skill itself created" (Lacerate, Animate Shambling Horror, Destruction, Life,
  Restoration). Skills that "cause the death of an affected/target ally when it ends" (Unyielding
  Aura (PvP), Vengeance, "By Ural's Hammer!"). Soul Reaping gathers energy from deaths within 2508
  gwinches (`Range.html`).
- Interactions:
  - "Hexes that are automatically removed when the caster dies" (marked incomplete): Insidious
    Parasite, Life Siphon, Life Transfer, Parasitic Bond, Spinal Shivers/Shivers of Dread, Mind
    Wrack, Expose Defenses, Siphon Speed, Siphon Strength. "Maintained enchantments will end when the
    caster dies." (`End_effect.html`)
  - Minions: when the master dies they become masterless (G2). Pets: G3. Dagger chain icon is lost
    (C11).
  - A skill whose target dies mid-activation fails, except location-based area skills (C10, D1).
  - Death stops an action but is not an interrupt (`Interrupt.html`).
- Instant death: "A few effects can cause instant death, such as the expiration of Vengeance, or
  being hit by an automatically lethal hazard in PvE, such as a boulder. Additionally, there are many
  instant death effects which only affect minions, spirits, or summoned creatures in general, such as
  Putrid Flesh or Reclaim Essence."
- Limits: "There is a short grace period from Death Penalty after resurrection, dying quickly after
  being revived will grant no penalty. This period lasts 14 seconds in PvE and 5 seconds in PvP."
  Sacrifice ignores this span (B3). Hard Mode: "the entire party will be returned to the outpost if
  every member reaches the maximum of -60% Death Penalty."
- Party wipe: "A wipe occurs once all players are dead and no surviving heroes or henchmen have
  usable resurrection skills (excluding Lively Was Naomei and Restoration)." Explorable: "a timer
  until resurrection will begin. Once the timer reaches zero the entire party (both living and dead
  characters) will vanish and reappear at the nearest resurrection shrine. Henchmen and heroes who
  were still alive will retain their current health and energy levels". Mission: "the mission is
  failed". "In some cases, the resurrection timer (which counts down from 10 seconds) can be stopped
  and wipe cancelled if the surviving party members become able to resurrect others." "In missions
  and some quests, allowing an important NPC ... to die will cause a party wipe."
- Exceptions: "Upon leaving an explorable area and entering a mission area or another explorable area
  via a portal or NPC ... any dead party members and animal companions will be alive again". "Not all
  kinds of death increment the counter and break the title." Resign "will not be considered a death
  for the members killed this way; however, in some cases it might." (`Party.html`)
- Where pages disagree: resurrected characters "will come back to life with full health and energy"
  (`Death.html`) against "brought back to life at full health, but with the energy they had when they
  died" (`Resurrection.html`).

### F2. Corpse and exploiting a corpse

- Pages: `Corpse.html` (`Exploitable_corpse.html`, `Corpse_exploitation.html` are copies),
  `Corpse_control.html`, `Fleshy.html`
- Page that is empty in the scrape: `Exploit_corpse.html` (a stub with no article text).
- What it is: "Most fleshy creatures leave a corpse when they die." "A fresh corpse is also known as
  an exploitable corpse. A fresh corpse is the corpse of a fleshy creature which has not been
  exploited by a skill."
- Kind: a thing a death leaves behind; exploiting it is an action that uses it up.
- Rules: "Each fresh corpse may only be exploited once. Corpses that have been exploited will appear
  darker." "Skills that "exploit the nearest corpse" refer to the closest corpse to the caster within
  spell range." "If a fleshy creature is resurrected from an exploited corpse, then dies again, that
  creature will leave another exploitable corpse." "A player that has had their corpse exploited can
  still be resurrected".
- Lasts: "Non-fleshy non-boss creatures' corpses generally disappear within a few seconds, while
  fleshy non-boss NPCs' corpses last much longer (approximately 45 seconds), and player character,
  henchman, hero and boss corpses remain indefinitely, as do the corpses of NPCs who start dead".
- Interactions: "Skills that exploit corpses, like Animate Bone Fiend, require the corpse to be
  fresh. Other spells that require a corpse in some range, like Nibble [verification requested] or
  Signet of Sorrow, still work with an exploited corpse." "Corpses do not cause body blocking."
  Skills that trigger when a corpse is in an area: "I Will Avenge You!" (ally corpses only),
  "Retreat!" (ally corpses only), Signet of Sorrow, Lamentation, "Tango Down!". Corpse-exploitation
  skills "will not activate unless there is an exploitable corpse within spell range" (`Range.html`).
- Exceptions: "Players killed by Unyielding Aura (PvP), and pets leave pre-exploited corpses." "Some
  creatures, including most animates, constructs, ghosts, spirits and elementals, leave corpses that
  can never be exploited."
- The page lists the skills that exploit corpses (the Animate skills, wells, Consume Corpse, Necrotic
  Traversal, Putrid Explosion, Soul Feast, Aura of the Lich, Junundu Feast, Siege Devourer Feast).
- Unsure: "[verification requested]" on Nibble; "approximately 45 seconds".

### F3. Resurrection, resurrection shrine, Untouchable

- Pages: `Resurrection.html` (`Resurrection_skill.html` is a copy), `Resurrect.html` (the Monk
  skill), `Resurrection_Shrine.html`, `Shrine.html` (a disambiguation), `Untouchable.html`
- Page that does not exist under the asked name: `Resurrection_shrine.html`; the page is
  `Resurrection_Shrine.html`.
- What it is: "Resurrection refers to any mechanism that brings a being back into life after it
  dies."
- Kind: an event; ends the dead state.
- Changes: each skill states the health and energy returned (example: Resurrect, "Target party member
  is returned to life with 25% Health and zero Energy."). Shrine: "10 seconds after a party wipe, all
  members are teleported to the shrine and (if dead) brought back to life at full health, but with
  the energy they had when they died. In PvP, the timing depends on the arena."
- Kinds: "Hard resurrection ... refers to reusable skills. Soft resurrection ... refers to the two
  resurrection skills that cannot be reused until recharged by a morale boost or by zoning."
- Other causes: "Resurrection Shrine; In certain PvP arenas, base resurrection; Resurrection Orb (if
  carried and dropped); Event-driven resurrection ... After a cinematic; Success-driven resurrection:
  In PvP, the dead members of victorious teams are brought back to life. In PvE, after completing
  certain missions or quest objectives." "Scroll of Resurrection (Only works on all party members
  within earshot)".
- Limits: "Resurrection skills that return the target to 50% health (or less) will fail if the
  target's modified health is 1 point. For example, a 55 Monk with 60% Death Penalty cannot reliably
  be brought back to life by Light of Dwayna."
- Interactions: "In PvE, resurrected foes will not yield experience, loot, and will not count towards
  bounties." Targets are "Dead party member (all Resurrection skills)" (`Target.html`). Some
  resurrection skills move the body: "Rebirth (resurrected party member to user)", "Sunspear Rebirth
  Signet", "Unyielding Aura" (`Shadow_step.html`). After resurrection skill effects can be delayed
  "until their animations "catches up"" (`Knockdown.html`). The page lists skills that improve,
  suppress and worsen resurrection (tables not copied).
- Shrine: "Shrines are not active by default ... Further shrines can be activated by approaching
  them". "the nearest activated shrine will receive the wiped party". GvG: "Resurrects all team
  members that aren't at maximum Death Penalty every 2 minutes by the match clock." Alliance battles:
  "Resurrects players twenty seconds after death." "Shrines are generally inactive during missions."
  If no shrine is usable "you will be sent back to the last town or outpost you visited."
- Untouchable: "When resurrected, all shrines provide you with Untouchable." "Skill. You are
  invulnerable for 5 seconds after being resurrected by the Resurrection Shrine." "While under this
  effect, conditions inflicted and hex spells cast on you will not be applied on you, and you cannot
  lose health." "This does not show up in the effects monitor."
- Exceptions: "Bug. Resurrection skills can fail under a very narrow set of circumstances" (zoning
  lag and resign). "Bug. The teleportation effect of a hero maintaining Unyielding Aura will work
  after the party dies due to resignation."

---

## G. Bodies that are made

### G1. Summon and summoned creature (and anti-summon, Asura summons)

- Pages: `Summon.html`, `Summoned_creature.html`, `Anti-summon.html`, `Asura_summon.html`
- What it is: "A summoned creature is a creature trait of an NPC that is typically brought into being
  by a character or NPC, including: Minions animated by Necromancers. Spirits invoked by Ritualist
  binding rituals or Ranger nature rituals. The four Asura summons. The creatures summoned by two of
  the Celestial skills, Star Strike and Celestial Summoning."
- Kind: creating a body is an action; "summoned creature" is a trait the body holds.
- Rules: "These creatures are flagged (by the game's mechanics) with a separate trait, called
  summoned creature." "Skills that summon creatures can be identified by various keywords in their
  descriptions: animated, bound, controlled, created, linked, owned, and ritual." "The summoner can
  see the amount of damage the summoned creature is dealing to foes."
- Interactions: skills that "trigger by summoning creatures" (Spirit's Gift, Explosive Growth, Boon
  of Creation are named), skills that "do extra damage against summoned creatures" (for example
  "Deals double damage to summoned creatures"). Anti-summon: "counters to hostile summoned creatures,
  by dealing additional damage, recharging more quickly, moving spirits, or turning the summons
  against the enemy. About half of the skills work on any type of summons, while the remainder work
  only on minions or only on spirits."
- Exceptions ("Creatures with conflicting traits"): "Some creatures are flagged by the game mechanics
  as summoned, although they are present as part of the environment ... e.g. the spirits in Slavers'
  Exile." "The Assassin summoned by Ebon Vanguard Assassin Support is not considered by the game as a
  summoned creature. However, it will still trigger Spirit's Gift, Explosive Growth, and Boon of
  Creation." "Swap will not trigger and certain skills will not do extra damage when targeting Asura
  summons". "Signet of Creation will not generate energy in the presence of the Asuran Summons, the
  Ebon Vanguards, or any summoning stone creatures. These NPCs are considered linked rather than
  controlled by the summoner." "Anti-summons skills do not affect Asura summons".
- Asura summons: "Unlike minions or spirits, they are fleshy, do not appear on the minion UI panel,
  and stay linked to the caster, even if the caster dies." "Their death (or expiration) triggers the
  benefits of Soul Reaping." "They benefit from the caster's Spawning Power."
- Unsure: "perhaps because they are considered to be animated Polymock pieces".

### G2. Minion (and masterless minion)

- Pages: `Minion.html`, `Masterless_minion.html`
- Pages that are empty in the scrape: `Animate.html` (a stub with no article text).
- What it is: "A minion is an animated undead NPC created by a Necromancer skill, usually from an
  exploitable corpse." "Minions are considered summoned allies (not party members) bound to the
  Necromancer."
- Kind: a body made by an action; it holds its own values.
- Values: "They have an armor rating of 3.75 x level + 5, which would give them an armor rating of 80
  at level 20. Bone Fiends are an exception to this, which instead have an armor of 2.84 x level +
  3.1". "Melee minions attack once per 3.10 seconds and Bone Fiends attack once per 1.86 seconds."
  "The minion's auto-attack damage is based on some kind of attribute that is based on level."
  "Minions have energy, even though they don't use it."
- Lasts and ends: "They suffer increasing health degeneration that mimics decomposition, starting at
  1 pip at creation and increasing by 1 pip every 20 seconds. Although this is capped to 10 pips,
  their inherent degeneration appears to be able to increase indefinitely (nullifying attempts to use
  health regeneration after time). For example, at level 18, minions will live for 1 minute 24
  seconds before dying due to decomposition."
- Limits: "You can control two minions plus one additional minion for every two ranks of Death Magic
  you have." Table (Death Magic rank: maximum minions): 0:2, 1:2, 2:3, 3:3, 4:4, 5:4, 6:5, 7:5, 8:6,
  9:6, 10:7, 11:7, 12:8, 13:8, 14:9, 15:9, 16:10, 17:10, 18:11, 19:11, 20:12.
- Interactions: "Minions are undead summoned creatures: They take double damage from holy damage.
  They are affected by anti-summon skills." "Minions are not fleshy, except Flesh Golems." "They can
  be knockdowned." "They can gain experience and level up." "Minions do not consider skills, even
  offensive spells, as "attacks". They also will not attack when a target is called." "They do not
  flee from area of effect damage." "Wail of Doom reduces their damage by a large amount whereas
  Heroic Refrain increases their damage." "Necromancers can gain control of enemy minions via
  Verata's Aura or Verata's Gaze." "They will teleport with their master when using a teleporter".
  Order of Undeath: the master loses "2% of your maximum health every time your minions hit"
  (`Health_loss.html`). Most deal blunt damage (`Blunt_damage.html`).
- Masterless: "A minion becomes masterless when: The character that controlled the minion dies or, in
  the case of a player character, leaves the instance ... Verata's Aura ends on a character that is
  in control of minions. Verata's Gaze is used on a hostile minion. In addition, a masterless minion
  is created directly when any creature dies while hexed with Malign Intervention." It "is hostile to
  both allies and foes; it will attack anyone within its Danger Zone except other masterless
  minions." "These minions remain masterless even if the former master is resurrected."
- Exceptions: "Anomaly. Critical hits do not cause minions to hit for maximum damage. They do however
  get the bonus damage factor (1.414...)". "Anomaly. The minion control limit is only checked when a
  new minion is acquired." "Anomaly. Though Ebon Vanguard Assassin Support does not count towards the
  minion cap, summoning one will cause the game to check the players minion control limit." "Anomaly.
  A minion will regain full health and stop degenerating health for a couple of seconds if it is
  forced masterless. This may be a visual bug". "Anomaly. Minions who are enchanted before being
  turned masterless will keep their enchantments but the effects of the enchantment vary depending on
  the skill itself ... Minions who are hexed and become allied will keep their hexes and trigger the
  hex effects."
- Unsure: "some kind of attribute that is based on level"; "appears to be able to increase
  indefinitely"; "This may be a visual bug".

### G3. Pet (animal companion)

- Pages: `Pet.html` (`Animal_companion.html` is a copy), `Pet_attack.html`
- What it is: "An animal companion (colloquial: pet) is an ally that can follow and fight alongside a
  ranger in combat zones."
- Kind: a body bound to another body.
- Values: "Animals have base armor rating of level*3+20 and base health of level*20+80." Level 20
  health by evolution: Hearty 540, Playful 510, Elder 480, Aggressive 450, Dire 420. Damage table
  (12 Beast Mastery, level 20; "do not take into account the 33% damage boost in PvE"): damage range
  Hearty 15-35, Playful 17-?, Elder 17-41, Aggressive 18-?, Dire 20-46; non-critical range 15-25,
  17-27, 17-29, 18-30, 20-32; estimated critical range 21-35, 24-38, 24-41, 25-42, 28-46.
- Changes to events that touch it: "In PvE they take 33% less damage and deal 33% more damage
  compared to a regular ally. The damage increase applies to the pet's base damage, bonus damage from
  pet attacks, and other sources, such as Splinter Weapon."
- Death: "Dead pets do not leave exploitable corpses" (`Corpse.html`: pets "leave pre-exploited
  corpses"). "In PvP-arenas where their owner can suffer Death Penalty, the pet suffers 15% Death
  Penalty." "the owner's skills are disabled for 10...4...3 seconds based on their rank in Beast
  Mastery" (E3). "Dead pets can be resurrected using Comfort Animal, Revive Animal, or Heal as One;
  after a wipe, they also resurrect with the owner at resurrection shrines."
- Interactions: "Animal companions are treated as allies, so they are unaffected by skills that
  affect party members." "Pet attacks and shouts only work if the pet is in party range of the user."
  Critical hits: C4. "Animals are naturally infused against the Mursaat's Spectral Agony". "All pets
  move 25% faster than regular NPCs, except the Moss Spider, Racing Beetle and Tiger."
- Charming (an action that changes sides): "The animal will turn hostile and attempt to attack you
  ... If the pet is alive when the skill finishes activating, the animal becomes friendly and bound
  to the character".
- Exceptions: "Anomaly. When riding Junundu in the Desolation, pets immediately die upon entering the
  wurm and are resurrected at your location once you exit."
- Unsure: three "[verification requested]" marks on experience rules; the evolution section is
  "a temporary placemarker in place of official information"; "?" cells in the damage table.

### G4. Spirit (and spirit attacks)

- Pages: `Spirit.html`, `Spirit_range.html`, `Ranged_attack.html`, `Critical_hit.html`
- What it is: "Spirits are a type of summoned creature that are created by Rituals, certain monster
  skills, or that appear as a hostile creature".
- Kind: a body made by an action.
- Values: "All spirits created by rituals have 31 energy (hostile spirits in Hard mode have 41
  energy), independent of level and Spawning Power rank, and have four pips of energy regeneration.
  However, none of their attacks actually use energy." "In Normal mode, spirits have approximately
  level*20 health and approximately 2 + level*6 armor rating. In Hard mode, hostile spirits have 100
  armor, and the armor of friendly spirits is unknown."
- Spirit attacks: "Attacks deal armor-ignoring damage." "All attack spirit attacks are ranged attacks
  with no costs or recharge time, an activation time of 2 seconds, and a range of 1.35 Danger Zone
  radii (the same range as Longbows)." "Like bows, their range is affected by their height relative
  to their target." "They can cause critical hits, but they don't deal extra damage." "Jack Frost
  spirits use spell range, since their snowball attack is a spell."
- Immunities: "Enchantments, hexes, the passive effects of other spirits, weapon spells, wards, and
  all conditions-except burning." "Cannot be targeted by hex or enchantment spells, even if those
  spells have an initial effect separate to the Hex or Enchantment that would otherwise affect them".
  "All forms of healing, including Divine Favor." "Skills which cause the target to gain health will
  work on spirits". "Skills with a healing component cannot target spirits, with the exception of
  Dismiss Condition, Empathic Removal, and Ghostmirror Light." "Non-fleshy."
- Vulnerabilities: "Critical hits, since spirits tend to be lower level than their foes." "Can be
  affected by knock down." "Anti-summon skills; including Gaze of Fury and Signet of Binding."
- Stacks: "Two allied spirits of the same type cannot exist within each other's (passive spirit)
  range; if a second spirit is summoned by any ally within the spirit's range, it will destroy and
  replace the first spirit, triggering any end effects of those spirits." (`Spirit_range.html` adds
  "[verification requested]" to its own wording of this rule.) "The effects of different kinds of
  spirits, however, will stack together."
- Lasts and ends: "spirits die away after a period of time, dependent on the caster's skill. But be
  warned: some spirits cause effects when they die or are destroyed."
- Interactions: "Are affected by chant and shout skills unless they specifically state that "Does not
  affect Spirits."" "Spirits are allies, not party members". When a spell they are immune to is cast:
  "Spell failed. Spirits are not affected by this spell." "Spirits (including Binding rituals)
  receive +30% damage only from primary Rangers under the effects of There Can Be Only One ... which
  suggests that the game mechanics regards them as primary Rangers."
- Exceptions: "Jack Frost is a unique spirit in that it is fleshy, vulnerable to hexes, has more
  health than a typical level 5 spirit". "Spirits created outside of the player's range ... will not
  attack until they are viewed". "Anomaly. Foes are able to discover the current location of spirit
  creator ... and often run directly to them after spirit dies." "Anomaly. Spirits will sometimes
  lose aggro if they or the one who summoned them aren't attacked."
- Unsure: health and armor are "a temporary placemarker in place of official information";
  "approximately"; "unknown".

### G5. Fleshy

- Pages: `Fleshy.html`
- What it is: "Fleshy is a creature trait that indicates that they are susceptible to Bleeding,
  Disease, and Poison; it also means that they will leave exploitable corpses. Most creatures in the
  game are fleshy."
- Kind: a trait a body holds, read by condition application and by death.
- Non-fleshy types listed: Celestial creatures; Constructs; Elementals (excluding Roaring Ethers);
  Enchanted armors and weapons (with exceptions); Golems (Asuran); Ghosts; Jade constructs; Jellies;
  Minions (excluding Flesh Golems); Monoliths; Nightmares; Phantoms (excluding Krakens); Reed
  Stalkers; Skeletons (with exceptions); Siege Devourers; Spirits ("are also immune to hexes and all
  conditions except Burning"); Titans ("however, some Titans are Fleshy").
- Exceptions: named bosses that differ from their species (listed on the page).

---

## H. Moving a body at a moment

### H1. Shadow step and teleport

- Pages: `Shadow_step.html` (`Shadow_stepping.html` is a copy), `Teleport.html`
  (`Teleportation.html` is a copy)
- Page that does not exist under the asked name: `Shadow_Step.html`; the page is `Shadow_step.html`.
- What it is: "A shadow step is the name for a game mechanic that results in moving a character
  instantly from one place to another. The length of the step varies from nearby up to compass range,
  depending on the skill used." "only four of the skills move anything besides the caster."
- Kind: an action that changes a body's position at once.
- Reads: "You can determine the length of a step based on its description: Away from means nearby in
  the direction opposite your target. Targeted steps work within spell range. Recall works within
  compass range."
- Limits: "You cannot shadow step to a target unless you could walk to the target without leaving
  compass range. For example, you cannot shadow step past closed gates." "When the target is outside
  compass range or in a location inaccessible to the player, the user will shadow step into the
  closest obstruction (in the target's direction) instead of to the actual location."
- Changes besides position: "You always drop bundles when you shadow step." "Shadow stepping while
  activating a skill cancels the skill, e.g. if a stance such as Shadow Walk ends while casting.
  However, shadow stepping will not cancel emotes."
- Timing: "Shadow steps that move the user and cannot target a foe have no aftercast delay." "A party
  member maintaining Recall on an ally who goes outside of the compass area will shadow step to them
  involuntarily (but before other maintained enchantments are canceled)."
- Uses: "Provided you could also walk to it, shadow steps can be used to: Escape a body block. Jump
  between ground levels. Cross closed gates/walls." (The third line sits beside "you cannot shadow
  step past closed gates" on the same page.)
- Teleport: "Teleportation refers to the act of instantaneous travel between two points. It is
  similar to shadow stepping; however, teleportation ignores the restriction on pathing and any
  bundle being carried will not drop when teleporting." Used by "Map travel; Resurrection Shrines;
  Monster teleportation skills; Teleporters; Most cutscenes". "Since the February 21, 2013 update,
  player skills that cause teleportation have the same restrictions as shadow stepping": Consume
  Corpse (to corpse), Necrotic Traversal (to corpse), Rebirth, Sunspear Rebirth Signet, Unyielding
  Aura (resurrected party member to user).
- Interactions: knockdown ("Anomaly. Shadow stepping while knocked down effectively removes the
  knocked down state"); kiting ("Shadow stepping can immediately bring you to your intended target,
  with no chance of pre-kiting"); minions "will teleport with their master when using a teleporter,
  but they are not teleported during cinematics".
- Exceptions: "Anomaly. On rare occasions, an NPC attacking an assassin has moved with the assassin
  when shadow stepping away occurred with the attack."
- The page groups the skills: to foe, to ally, to summoned creature, away from target, to activation
  spot (return), steps that do not move the caster, special event steps (tables not copied).

---

## I. Stealing and transferring

### I1. Steal

- Pages: there is no page `Steal.html`. What the scrape holds about stealing: `Life_stealing.html`
  (`Steal_health.html`, `Life_steal.html`, `Lifesteal.html`, `Lifestealing.html` by title),
  `Energy_management.html`, `List_of_energy-related_skills.html` ("Skills with energy stealing"),
  `Energy_denial.html`.
- Health: B2.
- Energy: B6.
- Adrenaline: no page on stealing adrenaline was found. `List_of_adrenaline-related_skills.html` has
  sections "Skills that cause adrenaline gain", "increase the rate", "decrease the rate", "cause the
  loss of adrenaline", "Other"; no steal section. The rows were not read.
- Enchantments: no page on stealing enchantments was found by title. `List_of_enchantment_removal_
  skills.html` exists and was not read.
- Skills: one row seen in passing (`Energy_management.html`): "Smooth Criminal ... the possibility to
  randomly steal a foe's spell"; `Interrupt.html` mentions Simple Thievery becoming "a copy of that
  skill". No mechanic page for it was read.

### I2. Transfer (condition transfer)

- Pages: there is no page `Transfer.html`. Read: `List_of_condition_removal_skills.html`, section
  "Skills that transfer conditions".
- What it is: the page gives no definition; it lists skills that "remove (or transfer) one or
  multiple conditions from an ally or foe."
- Kind: something that happens: a condition leaves one body and is put on another.
- Rules visible in the listed skill texts:
  - From an ally to the user: "Transfers all conditions from target ally to yourself. Transfer effect:
    you gain 6...22...26 Health for each condition. Cannot self-target."; "You gain 0...36...45
    Health and 0...2...2 Energy for each condition transferred. Half recharge if you remove
    Disease."; "Transfer all conditions from all allies to you."
  - From the user to a foe: "Transfers 1...3...3 condition[s] from yourself to target foe." (touch);
    "Transfer 1...3...3 condition[s] and [its/their] remaining duration[s] from yourself to target
    foe and all adjacent foes."; "Transfers all conditions with 100...180...200% of their remaining
    durations from yourself to target foe. 50% failure chance unless Curses 5 or more."
  - On attack: "Inflicts Crippled condition ... with your attack skills and transfer 1 condition."
  - On end: "End effect: transfers 1...2...2 condition[s] to all nearby foes."
  - Foe to foe: "Transfer all conditions from foes in the area to target foe."
  - To and from minions: "Whenever you receive a condition, it transfers from you to your closest
    undead servant."; "Transfers all conditions from those servants to you."
  - On death, by a spirit: "When any creature in range dies, conditions on this creature spread to
    any creature in the area with a condition. Spirits are not affected."
- What a transfer carries: two rows state the remaining duration travels ("and [its/their] remaining
  duration[s]"; "with 100...180...200% of their remaining durations"). The other rows do not say.
- Everything else (which conditions go first when the count is limited, what happens when the
  receiver is immune): the page does not say.

---

## J. Timing words the event pages lean on

### J1. Initial effect, end effect, and the ways an effect ends

- Pages: `Initial_effect.html`, `End_effect.html` (both with sections marked incomplete)
- Initial effect: "a skill effect that takes place when a skill is activated and/or before a skill's
  primary duration effect triggers."
- End effect: "a type of effect triggered by the expiration of an existing effect, such as an
  enchantment, hex, or stance."
- Ways of ending. "Natural ending: Drop effect: dropping an item (deliberately or due to the ending of
  a skill's duration). The duration of the skill expires. Premature ending: Removed by a skill (e.g.
  enchantment removal, hex removal). The affected creature dies. Maintained enchantments will end
  when the caster dies. A small subset of hexes end when the caster dies (e.g. Life Transfer). When
  the skill is reapplied. This can cause a renewal effect, an end effect, or a removal effect,
  depending on the skill."
- "Not all of these causes will trigger the end effect; which causes do and don't is different with
  each skill. In some cases, it's mentioned in the skill description, in others it can only be
  deduced from the intended skill function."
- Exception: "Despite using the "removal effect" term in its concise description, Mend Ailment does
  not actually have an effect when it removes a condition."

---

## Cross-cutting rules

Rules met on the pages that are not about one mechanic. Each is quoted or tied to its page.

1. What is and is not damage. "Damage does not include: health degeneration, life stealing,
   sacrifice, Pure health loss" (`Damage.html`). Healing is not health gain; life stealing is neither
   damage nor healing (`Heal.html`, `Health_gain.html`, `Life_stealing.html`).
2. One number, one packet. "The term damage source or damage packet refers to each minus number".
   An attack skill's bonus damage joins the attack's packet: "Only one damage packet is inflicted."
   General damage modifiers apply "at the end of damage calculation for each packet of damage"
   (`Damage_calculation.html`).
3. Order of modifiers. The list in A3, on a page that says of itself it "has several errors". "Life
   steal and health loss happen before all other damage".
4. Order of events. "In general, the order in which an event occurs directly relates to the order it
   resolves." (`Event_stack.html`). Examples: Fragility's damage after condition application and
   removal; Spirit Bond reads the damage before Protective Spirit reduces it; "Lightning Orb inflicts
   Cracked Armor before doing its damage" (`Armor_calculation.html`); Recall's shadow step "before
   other maintained enchantments are canceled" (`Shadow_step.html`).
5. Chances multiply, they do not add. Miss: "two 50% miss chances equal a 75% chance to miss".
   Block: "the effects are multiplicative ... total effective chance to block of 75%". Percentage
   damage reduction "stacks multiplicatively". Healing reductions "stack multiplicatively", capped
   at -40%. Critical chance is "additive between skills, but multiplicative between the effects of
   base crit rate, Critical Strikes rank, and the combined effect of skills".
6. Same-kind sources that do not add. Base armor penetration: "only the highest value is used";
   bonus penetration adds. Runes of Absorption "do not stack". One pet attack buff at a time. One
   spirit of a type per range.
7. More than is there. Life stealing and sacrifice both take "all of its health plus 1" when the
   amount asked is more than the health held.
8. What still counts as an attack. "Like block or miss, a failed attack skill is still considered
   attack (even if the target suffers no damage)". A hit is needed for damage, adrenaline and
   on-hit effects; "Skills that require an attack do not always require a hit."
9. Five different ways an attack does not land, each its own thing: miss, block, fail, and the three
   line-of-sight outcomes (obstructed, stray, dodge). "Unlike blocking, failing, and missing, line of
   sight does not require skill-based interference."
10. Four different ways an action stops, each its own thing: interrupt, knockdown, failure, disable
    (plus death and cancel). "Knock downs, death, skill failure, and skill disabling ... are not
    considered interrupts; skills that prevent interrupts ... are ineffective against these
    actions." Their costs differ: interrupt puts the skill on recharge; failure "recharges
    instantly" and loses the cost; cancel keeps energy/adrenaline/overcast spent, does not recharge
    and "normally" does not take the sacrifice.
11. The state at arrival counts, not at launch. A projectile can miss from Blind applied in flight;
    a knocked-down shooter's projectile waits (bug); an area spell lands "where the foe was when
    casting finished"; nearest-target spells choose "the moment they finish activating".
12. Attack skill timing. Without a listed activation time an attack skill takes one attack; with one,
    "the attack occurs halfway through the activation".
13. Subtype triggers supertype. "Any source of damage from these types will trigger effects that
    check for physical damage" (and the same for elemental). Armor-ignoring damage can still be
    typed and still be "classified as physical damage by skills which benefit from physical damage".
14. Armor-ignoring is a property separate from type: "This property is independent of damage type."
    Holy is armor-ignoring from skills and armor-respecting from weapons.
15. Ally or foe is the only split: "Any creature that is not a foe is treated by the game as an
    ally." It can change during play. Party member is a narrower set than ally; pets, minions and
    spirits are allies and not party members.
16. Height is ignored for areas and counted for projectiles. Areas apply "regardless of any vertical
    height difference"; "the game mechanics ignore the vertical-axis" for line of sight (bug note);
    bows and spears change range and damage with elevation; staves, wands and projectile spells do
    not.
17. Rounding, where stated. Skill description numbers are "rounded to the nearest integer". Armor
    after penetration is shown rounded to the nearest whole (60.75 -> 61, 98.25 -> 98). Percentage
    energy effects: some "rounded up from 0.5", some "rounded down from 0.5", attunements "rounded
    half to even". The damage page states no rounding for the final amount.
18. Level scales armor-respecting skill damage (`3 x level`), not armor-ignoring damage: it "Ignores
    character level".
19. Scatter is tied to damage over time in an area, not to single packets.
20. Words in a skill text are exact terms: "Disable is a specific term that differs from other
    similar terms (such as fail, interrupt, and the term cannot)"; "health gain" against "healed";
    "party members" against "allies"; "bow attacks"/"arrows" cover plain attacks and attack skills.

---

## Mechanics found but not read

Pages that exist in the scrape, belong near this group, and were not opened (or only their headings
were seen):

- `Attack_speed.html`, `Activation_time.html`, `Aftercast.html`, `Recharge.html`, `Exhaustion.html`,
  `Overcast.html` (timing of actions; named by pages read)
- `Adrenaline.html`, `List_of_adrenaline-related_skills.html` (headings only)
- `Health_degeneration.html`, `Energy_regeneration.html`, `Energy_degeneration.html`
- `Death_Penalty.html`, `Soul_Reaping.html`
- `Armor.html`, `Armor_rating` (linked from `Armor_calculation.html`; not looked up),
  "List of armor effects by category", "Effect stacking" (linked; not looked up)
- `Aggro.html`, `Aggro_bubble.html`, `Bodyblock.html` (fetched, not read)
- `Compass.html`, `Compass_range.html` (only range lines of Compass seen), `Spell_range.html`
- `Stance.html`, `Cancel_stance.html`
- `Binding_ritual.html`, `Nature_ritual.html`, `Summoning_stone.html`, `Undead.html`,
  `Creature.html`, `NPC.html`
- `Enchantment_removal.html`, `List_of_enchantment_removal_skills.html`, `Hex_removal.html`,
  `List_of_hex_removal_skills.html`
- `List_of_interrupt_skills.html`, `List_of_skills_related_to_interrupt_skills.html`,
  `List_of_blocking_skills.html`, `List_of_blocking_punishment_skills.html`,
  `List_of_unblockable_skills.html`, `List_of_skills_which_bypass_blocking.html`,
  `List_of_minion_skills.html`
- `Skill_quick_reference.html` (headings only: areas, hexes that affect the caster, attack skills
  that cannot be blocked, skills that convert damage into healing, enchantments with an initial
  effect / end effect, and others)
- `Two-handed.html`, `Bow.html`, `Wand.html`, `Longbow.html`, `Daggers.html` beyond its properties
- `Damage_per_second.html`, `Damage_per_minute.html`, `Damage_dealer.html`, `Damage_rating.html`,
  `Damage_monitor.html`, "Area damage over time", "Spike", "Pressure" (terms of play, linked)
- `Resurrect_(monster_skill)`, `Resurrection_Orb.html`, `Resurrection_scroll.html`,
  `Resurrection_Shrine_(Alliance_Battle).html`
- `Guide_to_traveling_via_corpse_exploitation.html`
- `Energy_Drain.html`, `Energy_Burn.html`, `Life_Transfer.html` and every other single-skill page:
  skill pages were not opened one by one. The only skill pages read whole were `Dodge.html`,
  `Resurrect.html`, `Untouchable.html`, `Stun_Immunity.html`, `Stun_on_Critical_Hit.html`,
  `Life_Draining.html`, `Energy_Drain_(effect).html`.
- Tables inside pages that were read but whose rows were not copied: the skill lists of `Heal.html`,
  `Holy_damage.html` (armor-respecting half), `Damage_over_time.html`, `Fail.html`, `Miss.html`
  (partly), `Knockdown.html`, `Disable.html`, `Dazed.html`, `Blind.html`, `Resurrection.html`,
  `Shadow_step.html`, `Summoned_creature.html`, `Anti-summon.html`, `End_effect.html`,
  `Initial_effect.html`, `Block_effect.html`, `Attack.html`, `Attack_skill.html`, and the per-range
  skill lists of `Adjacent.html`, `Nearby.html`, `In_the_area.html`, `Earshot.html`,
  `Spirit_range.html`, `Half_range.html`, `Point_blank_area_of_effect.html`, `Ally.html`,
  `Party.html`.
- `Energy_management.html`: only the overview, "Direct energy gain", "Energy Steal", "Situational
  energy gain" and the last two sections were read; the per-profession advice was not.
- Talk pages the articles point to (the critical hit formula "on his talk page", the half-range talk
  page) were not looked for.

## Pages given that do not exist in the scrape, or hold no article

- `Energy_loss.html` - no such title. Nearest: `Energy_denial.html`,
  `List_of_energy-related_skills.html`.
- `Energy_drain.html` - no such title. `Energy_Drain.html` is the skill, `Energy_Drain_(effect).html`
  an environment effect.
- `Spellcasting_range.html` - no such title. The pages are `Casting_range.html` and
  `Spell_range.html`.
- `Resurrection_shrine.html` - no such title in that case; the page is `Resurrection_Shrine.html`.
- `Shadow_Step.html` - no such title in that case; the page is `Shadow_step.html`.
- `Steal.html` - no such title. See I1.
- `Transfer.html` - no such title. See I2.
- `Dual_wield.html` - no such title. See C11.
- `Exploit_corpse.html` - the title exists but the file is a 6,811-byte stub with no article text.
  The content is at `Corpse.html`.
- `Animate.html` - the same stub, 6,811 bytes, no article text.
- "Blind's effect on attacks", "Daze's effect on casting", "Spirit attacks": not page titles; taken
  from `Blind.html`, `Dazed.html`, `Spirit.html`.

## Pages that are copies of another page (redirect titles holding the same text)

`Healing` = `Heal`. `Typeless_damage` = `Damage_type`. `Bonus_damage` = `Attack_skill`.
`Steal_health`, `Life_steal` = `Life_stealing`. `Life_Stealing_(effect)` = `Life_Draining`.
`Energy_gain` holds the Energy page. `Arrow` holds the Bow attack page. `Flight_time` holds the Bow
page. `Unblockable` = `Block`. `Knock_down` = `Knockdown`. `Interruption` = `Interrupt`.
`Disabled` = `Disable`. `Dead` = `Death`. `Exploitable_corpse`, `Corpse_exploitation` = `Corpse`.
`Resurrection_skill` = `Resurrection`. `Animal_companion` = `Pet`. `Shadow_stepping` =
`Shadow_step`. `Teleportation` = `Teleport`. `Touch_skill`, `Touch_range` = `Touch`.
`Projectile_attack` = `Ranged_attack`. `Melee_range` = `Range`. `Obstructed`, `Stray` =
`Line_of_sight`. `Attack_Chain` = `Skill_chain`. `Evade` is its own page and says the mechanic was
removed.
