# Equipment: weapons and off-hand items, the item itself

Group: weapons and off-hand items as items (not their upgrades). Read from the Guild Wars Wiki scrape
`github.com/frenkey-derp/scraped_wiki`, folder `pages/`, on 2026-12-02, per
`BRIEF-equipment.md`. Every fact below is quoted or closely restated from the page named in its entry.
Where the page does not say, the entry says "the page does not say". Nothing here is a design or a
recommendation.

Page files read (redirect pairs give identical text and are named together):
`Weapon.html` (= `Weapons.html`, `Two-handed.html`, `Off-hand.html`, `Martial_weapons.html`),
`Martial_weapon.html`, `Spellcasting_weapon.html` (= `Caster_weapon.html`, `Caster_sword.html`),
`Axe.html`, `Sword.html`, `Hammer.html`, `Dagger.html` (= `Daggers.html`), `Scythe.html`,
`Spear.html`, `Bow.html`, `Flatbow.html`, `Hornbow.html`, `Longbow.html`, `Recurve_Bow.html`,
`Shortbow.html`, `Flatbow_(weapon).html` (disambiguation only), `Staff.html`, `Wand.html`,
`Focus_item.html` (= `Focus.html`), `Shield.html`, `Xun_Rao's_Quill.html`,
`Attribute_requirement.html` (= `Requirement.html`), `Inherent_mod.html` (= `Inherent_modifier.html`),
`Item's_Attribute.html`, `Weapon_set.html`, `Weapon_swap.html` (= `Weapon_swapping.html`),
`Attack_speed.html`, `Customized_weapon.html` (= `Customization.html`, `Customize.html`,
`Customized.html`), `Collector_weapon.html`, `Green_item.html` (= `Unique_item.html`),
`Item_rarity.html` (= `Rarity.html`), `Max.html` (= `Perfect.html`), `Damage_type.html`,
`Physical_damage.html`, `Elemental_damage.html`, `Fiery.html`, `Ebon.html`, `Icy.html`,
`Shocking.html`, `Fiery_Dragon_Sword.html`, `Damage_calculation.html`, `Damage.html`,
`Critical_hit.html`, `Double_strike.html`, `Dagger_Mastery.html`, `Armor_penetration.html`,
`Projectile.html`, `Range.html`, `Danger_Zone.html`, `Damage_per_second.html`, `Wanding.html`,
`Attack.html`, `Weapon_bonus.html`, `Weapon_mod.html`, `Inscribable.html`, `PvP_reward.html`,
`Bonus_item.html`, `Swap.html` (a skill, not weapon swapping; not used).

Note on the scrape: `Damage_calculation.html` renders its formulas as images
(`Damage calculation formula1.png` ... `formula43.png`); the scrape holds no images for them, so the
formulas themselves are not in the text. Where an entry needs one, it says so.

---

# Part 1 - the inventory

## 1. Weapon (the equipable item class)

- **Pages**: `Weapon.html` (and its redirects `Weapons`, `Two-handed`, `Off-hand`, `Martial_weapons`).
- **What it is**: "a piece of equipment that can be equipped in a character's primary weapon or
  off-hand inventory slots". "In Guild Wars, shields and focus items are considered weapons, although
  they are technically not armaments." Footnote: "The official in-game terminology excludes offhand
  items when using the term "weapon", whereas "equipable item" is used to also refer to focus items and
  shields. As reference for this classification, see Inscription types."
- **What it reads**: the wielder's profession is not a gate (any character may equip any weapon; see
  Attribute requirement); the slot (primary or off-hand); one- or two-handedness.
- **What it changes**: what the body attacks with (damage range, attack interval, damage type, range),
  and, for off-hands, energy or armor. The page's classification table:

  | Weapon type | One-handed | Two-handed |
  |---|---|---|
  | Martial, melee | Axe, Sword | Daggers, Hammer, Scythe |
  | Martial, ranged | Spear | Bow |
  | Spellcasting, ranged | Wand | Staff |
  | Off-hand items | Focus item, Shield | - |

  Navbox (all weapon pages): "One-handed - Melee: Axe, Sword; Ranged: Spear, Wand. Two-handed -
  Melee: Daggers, Hammer, Scythe; Ranged: Bow, Staff. Off-hand only: Focus, Shield."

  **Melee weapon comparison** (verbatim rows):

  | Profession | Weapon | Hands | Damage range | Attack speed (seconds) | Standard damage type | Other properties |
  |---|---|---|---|---|---|---|
  | Warrior | Axe | One | 6-28 | 1.33 | Slashing (1) | |
  | Warrior | Hammer | Two | 19-35 | 1.75 | Blunt (1) | |
  | Warrior | Sword | One | 15-22 | 1.33 | Slashing (2) | |
  | Assassin | Daggers | Two | 7-17 | 1.333 (3) | Piercing or Slashing (4) | 2% double strike chance per rank of Dagger Mastery |
  | Dervish | Scythe | Two | 9-41 | 1.50 | Slashing | Hits up to 2 additional foes adjacent to target |

  Notes: "1 Some axes and hammers do piercing damage. 2 The Jitte deals blunt damage. 3 Excluding
  double strikes. 4 Daggers of Purity deal blunt damage."

  **Ranged weapon comparison** (verbatim rows):

  | Profession | Weapon | Hands | Damage range (1) | Attack speed (s) | Range (2) | Flight time (3) (s) | Arc size | Standard damage type | Other properties |
  |---|---|---|---|---|---|---|---|---|---|
  | Ranger | Flatbow | Two | 15-28 | 2.0 | 1.35 | 0.88 | High | Piercing | |
  | Ranger | Hornbow | Two | 15-28 | 2.7 | 1.20 | 0.59 | Medium | Piercing | 10% armor penetration |
  | Ranger | Longbow | Two | 15-28 | 2.4 | 1.35 | 0.59 | Medium | Piercing | |
  | Ranger | Recurve Bow | Two | 15-28 | 2.4 | 1.20 | 0.40 | Low | Piercing | |
  | Ranger | Shortbow | Two | 15-28 | 2.0 | 1.00 | 0.59 | Medium | Piercing | |
  | Paragon | Spear | One | 14-27 | 1.5 | 1.00 | 0.60 | Medium (4) | Piercing | |
  | Monk, Necromancer, Mesmer, Elementalist, Ritualist | Staff | Two | 11-22 | 1.75 | 1.20 | 0.56 | Medium (4) | by attribute | +5...10 energy, 10...20% HSR, Extremely low critical hit rate |
  | (same) | Wand | One | 11-22 | 1.75 | 1.20 | 0.56 | Medium (4) | by attribute | Extremely low critical hit rate |

  Notes: "1 Projectile weapons inflict more damage when fired at lower foes and less damage when fired
  at higher foes. 2 Range is approximate, and is measured in aggro circle / Danger Zone radii. 3 Flight
  time is at shortbow range. 4 Is slightly higher than the other medium arcs."

  **DPS comparison** - "All values assume a level 20 attacker with an uncustomized white weapon, regular
  attack speed, no damage buffs, an armor rating 60 target, and that axe, sword and dagger attack speeds
  are exactly 1 1/3 seconds. All values are rounded to the nearest hundredth, .5 is rounded up."

  | Weapon type | Non-critical DPS Mean @Rank 12 | Non-critical @Rank 16 | Critical DPS Mean @Rank 12 | Critical @Rank 16 |
  |---|---|---|---|---|
  | Axe | 12.75 | 14.66 | 29.70 | 34.15 |
  | Bow, Flat or Short | 10.75 | 12.36 | 19.80 | 22.77 |
  | Bow, Horn (1) | 8.84 | 10.16 | 16.27 | 18.71 |
  | Bow, Long or Recurve | 8.96 | 10.30 | 16.50 | 18.97 |
  | Daggers | 11.34 | 13.87 | 22.72 | 27.79 |
  | Hammer | 15.43 | 17.74 | 28.28 | 32.53 |
  | Scythe (2) [verification requested] | 14.29 | 16.43 | 33.13 | 38.10 |
  | Spear | 13.67 | 15.72 | 25.46 | 29.27 |
  | Staff / Wand (3) | 9.43 | 9.43 | 17.78 | 17.78 |
  | Sword | 13.88 | 15.96 | 23.33 | 26.83 |

  Notes: "(1) Armor penetration produces better relative damage against heavily armored targets, see
  Hornbow for a more in-depth analysis. (2) Per target. (3) Staves and wands have an extremely low base
  critical hit rate; their damage scales with attacker level, not weapon attribute."
- **When it applies and how it ends**: while equipped in the active weapon set. "Weapons are visible in
  your character's hands when the player is outside of a town or outpost". How it ends: the page does
  not say beyond unequipping (see Weapon set, Weapon swap).
- **How it stacks**: one primary and one off-hand; a two-handed weapon takes both (implied by "Two"
  hands; the page does not state the off-hand rule in words).
- **Limits and caps**: the page does not say.
- **Interactions**: "Xun Rao's Quill is the only off-hand classified as Parrying dagger, but functions
  identically to a shield." "Gwen's Broken Flute and Broken Flute can be equipped as an off-hand, but they
  have no stats of their own so it is impossible to tell whether they are considered as shield or
  focus."
- **Exceptions and unsure**: Scythe DPS row is marked "[verification requested]". The bow attack speeds
  and ranges in this table differ from `Bow.html` (see entry 9 and Cross-cutting rules).

## 2. Martial weapon

- **Pages**: `Martial_weapon.html` (stub: "Key elements of this article are incomplete").
- **What it is**: "any weapon or offhand that aids a martialist profession. Typical martial weapons are
  swords, axes, hammers, bows, daggers, spears and scythes. The only martial offhands in the game are
  shields, excluding Xun Rao's Quill which is described as a "parrying dagger" but functions identical
  to shields."
- **What it reads**: the page does not say beyond the weapon type.
- **What it changes**: the page does not give numbers of its own; it lists suggested upgrades (prefix
  Furious, Vampiric, Zealous, Ebon/Fiery/Icy/Shocking; suffix of Defense, of Fortitude; inscriptions
  "Strength and Honor", "Guided by Fate", "Dance with Death"; shield handle of Fortitude, of Endurance;
  shield inscriptions "Armor +10 vs. Blunt, Cold, Earth, Fire, Lightning, Piercing or Slashing Damage in
  PvP", "I Can See Clearly Now", "Swift as the Wind") - upgrades, outside this group.
- **When / how it ends**: equipped. The page does not say more.
- **How it stacks**: "Martials can also make use of Caster weapons (if they are properly modded) and
  focus items." "Players can carry up to 4 different weapon sets that can be swapped with F1-F4."
- **Limits**: the page does not say.
- **Interactions**: "Ebon, Fiery, Icy or Shocking (when attacking opponents susceptible to elemental
  damage (e.g. Warriors in GvG) or when using Conjure Flame, Conjure Frost or Conjure Lightning".
- **Exceptions**: the page is a stub.

## 3. Spellcasting weapon (caster weapon)

- **Pages**: `Spellcasting_weapon.html` (= `Caster_weapon.html`, `Caster_sword.html`).
- **What it is**: "any weapon or offhand that aids a spellcaster. Typical spellcasting weapons are
  staves, wands, and focus items. Casters can also make use of martial weapons (if they are properly
  modded) and shields."
- **What it reads**: the item's attribute requirement against the wielder's rank (see below).
- **What it changes**: the page describes combinations ("sets"); its rules of the item itself:
  - "Meeting a wand's requirement is only necessary for weapon damage, but meeting a focus item's
    requirement is necessary to receive the full energy bonus."
  - "Meeting a staff's attribute requirement is only necessary for weapon damage."
  - "Meeting a martial weapon's attribute requirement is only necessary for weapon damage, but meeting a
    shield's requirement is necessary to receive the full armor rating bonus."
  - Example items quoted: "Droknar's Fire Scepter Fire Dmg: 11-22 (Requires 9 Fire Magic) Halves casting
    time of Fire Magic spells (Chance: 20%) Halves skill recharge of Fire Magic spells (Chance: 20%)";
    "Droknar's Fire Focus Energy +12 (Requires 9 Fire Magic) Halves casting time of Fire Magic spells
    (Chance: 20%) Halves skill recharge of Fire Magic spells (Chance: 20%)".
  - Set totals: high energy set "Net energy: +30" (wand) "+27" (focus); "The highest energy combination
    is +42 in PvP and +57 in PvE." Low energy set: "Brawn over Brains" "Net energy: -5"; focus with
    "Ignorance is Bliss" unmet requirement "Minimum energy (Requires [unmet])" "Net energy: -2"; "The
    lowest energy combination is -7". Defensive set: "an unconditional +13 armor rating (+21 if
    requirement of the shield is met) and +30 health"; "The highest armor combination is an
    unconditional +21 armor and +33 versus a certain damage type". "casters can get armor rating +8
    from the shield itself plus the inscription bonus".
  - "Combine a weapon with a shield or focus item with two of Fortitude upgrades for an unconditional
    +60 health bonus."
- **When / how it ends**: while the set is equipped; "can immediately weapon swap after casting the
  spell" to avoid the "-2 energy regeneration".
- **How it stacks**: wand + focus bonuses add (40/40 set: "up to 36% HCT and HSR for a single
  attribute"; the page does not give the formula for 36%).
- **Limits**: the page does not say.
- **Interactions**: "Spellcasters wielding a martial weapon have the benefit (or drawback) of causing
  the AI of foes and allies to not activate certain skills that target them (e.g. Weapon spells,
  Backfire, etc.)." "Spellcaster heroes should not be equipped with caster melee weapons, since they will
  waste time by running up to within-range of foes (and chasing kiting foes) to attack them instead of
  casting spells." Low energy set "can be used ... to meet low-energy requirements of certain skills
  (e.g. Ether Signet)" and against "skills that use up all available energy (e.g. Rebirth, Purge Signet,
  or Ether Lord)".
- **Exceptions / unsure**: "It has been suggested that this article be split".

## 4. Axe

- **Pages**: `Axe.html`.
- **What it is**: "a one-handed melee weapon that can require investment in the Axe Mastery or Energy
  Storage (in case of the Anniversary Axe "Engrave") attribute and has a maximum damage range of 6-28
  slashing damage."
- **What it reads**: Axe Mastery rank (or Energy Storage for "Engrave") against the requirement.
- **What it changes**: "Equip: One-handed. Maximum damage range: 6-28. Damage type: Slashing damage.
  Attack speed: 1.33 seconds. Base: Unsalveagable inherent (from Prophecies or Factions) or salvageable
  inscription (Nightfall or Eye of the North). Modifiers: Axe Haft (name prefix) and Axe Grip (suffix)."
- **When / how it ends**: equipped.
- **How it stacks**: one-handed, so with an off-hand.
- **Limits**: "Axes with maximum damage have been observed with attribute requirements ranging from 7
  to 13. Max damage unique, collector and weaponsmith axes have an attribute requirement of 9."
- **Interactions**: damage type variants: "Battlepick, Piercing Axe, and Battle Axe (pick) inflict
  piercing damage. Fiery Blade Axe inflict fire damage. Icy Blade Axe and Anniversary Axe "Engrave"
  inflict cold damage." "Fiery Blade Axes inflict fire damage and will not accept prefix upgrades."
  "Icy Blade Axes inflict cold damage and will not accept prefix upgrades." "Candy Cane Axes and
  Wintergreen Axes have 10-10 damage and an attribute requirement of 0." "Anniversary Axe "Engrave"
  requires 9 Energy Storage and inflicts cold damage." "Decade Axes "Rival Skies" uses two other axe
  skins at the same time ... one in each hand (hiding any off-hand weapon)."
- **Exceptions**: model list (skins) is "completely independent of its stats and modifiers". Models
  (every name on the page): Core - Balthazar's Axe, Battle Axe (cleaver), Battle Axe (hatchet),
  Battlepick, Candy Cane Axe, Chaos Axe, Decade Axes "Rival Skies", Double-bladed Axe, Dwarven Axe, Envoy
  Axe, Fiery Blade Axe, Hand Axe, Sephis Axe, Serpent Axe, Sickle (Crescent), Sickle (doubleaxe), Spiked
  Axe, Stygian Reaver, Summit Axe, Tribal Axe, Wintergreen Axe, Anniversary Axe "Engrave"; Prophecies -
  Deldrimor Axe, White Reaver [verification requested]; Factions - Archaic Axe, Celestial Axe, Cleaver
  (Canthan), Crude Axe (Canthan), Dragoncrest Axe, Gemstone Axe, Gothic Axe, Gothic Dual Axe, Grinning
  Dragon Axe, Halo Axe, Hand Axe (Canthan), Jade Axe, Kaineng Axe, Mammoth Axe, Morning Star Axe,
  Plagueborn Axe, Runic Axe, Zodiac Axe; Nightfall - Ancient Axe, Avian Axe, Barbed Axe, Cracked Axe,
  Crescent Axe, Crude Axe (Elonian), Dual Winged Axe, Gemstone Axe, Heket Axe, Hooked Axe, Icy Blade Axe,
  Serpentine Reaver, Shadow Axe, Tormented Axe, Ungula Axe, Winged Axe; Eye of the North - Asuran Axe,
  Charr Axe, Charrslayer Axe, Destroyer Axe, Eaglecrest Axe, Greater Jagged Reaver, Greater Summit Axe,
  Jagged Reaver, Lesser Jagged Reaver, Norn Axe, Pyroclastic Axe; Beyond - Imperial Axe, Oppressor's
  Axe; Bonus Mission Pack - Charr Axe, Mursaat Axe, Tengu Axe, Undead Axe. "Dragoncrest Axes and Zodiac
  Axes are only available in Urgoz's Warren and The Deep." Footnote 6: "Axe is not available as a drop."

## 5. Sword

- **Pages**: `Sword.html`.
- **What it is**: "a one-handed melee weapon that can require investment in the Swordsmanship or
  Expertise (in case of the Anniversary Sword "Prominence") attribute, and has a maximum damage range of
  15-22 slashing damage (with critical hits reaching 31 damage)."
- **What it reads**: Swordsmanship rank (or Expertise for "Prominence").
- **What it changes**: "Equip: One-handed. Maximum damage range: 15-22. Damage type: Slashing damage.
  Attack speed: 1.33 seconds. Base: Unsalvageable inherent (from Prophecies or Factions) or salvageable
  inscription (Nightfall or Eye of the North). Modifiers: Sword Hilt (name prefix) and Sword Pommel
  (suffix)."
- **When / how it ends**: equipped.
- **How it stacks**: one-handed.
- **Limits**: "Swords with maximum damage have been observed with attribute requirements ranging from 7
  to 13. Max damage unique, collector and weaponsmith swords have an attribute requirement of 9, with the
  exception of Shiro's Sword, which has a requirement of 13."
- **Interactions**: "Jitte inflict blunt damage. Some swords come with an inherent Sword Hilt: Fiery
  Dragon Sword, Fiery Gladius, and Fiery Embersteel Blade always inflict fire damage, Icy Dragon Sword
  inflict cold damage." Footnotes: "1 Candy Cane Swords and Wintergreen Swords have 10-10 damage and an
  attribute requirement of 0. 2 Fiery Dragon Swords, Fiery Gladius, and Fiery Embersteel Blades inflict
  fire damage and will not accept prefix upgrades. 3 Icy Dragon Swords inflict cold damage and will not
  accept prefix upgrades. 4 Jitte inflict blunt damage. 5 Vampiric Dragon Swords come equipped with a
  Vampiric Sword Hilt and will not accept prefix upgrades. 6 Sword is not available as a drop. 7 Sword
  has no attribute requirement and is not maxed. 8 Anniversary Sword "Prominence" requires 9 Expertise."
  "Deadly Riposte, Hundred Blades, and Riposte are the only non-Sword attack skills that require a sword
  to be equipped." `Fiery_Dragon_Sword.html`: "Damage type(s) | Fire damage", "Attribute requirement(s)
  | Swordsmanship".
- **Exceptions**: model list (skins only) - Core: Balthazar's Sword, Brute Sword, Butterfly Sword, Candy
  Cane Sword, Canthan Machete, Crystalline Sword, Envoy Sword, Eternal Blade, Falchion, Fanged Sword,
  Fellblade, Fiery Dragon Sword, Flamberge, Forked Sword, Gladius, Kournan Sword, Legendary Sword, Long
  Sword, Obsidian Edge, PvP Sword, Runic Blade, Scimitar, Shadow Blade, Short Sword, Spatha, Starter
  Sword, Tribal Blade, Vampiric Dragon Sword, Wingblade Sword, Anniversary Sword "Prominence";
  Prophecies: Ascalon Razor, Deldrimor Sword, Icy Dragon Sword, Long Sword (crystalline), Long Sword
  (Short Sword), Oppressor's Sword, Plasma Blade, Rinblade, Wintergreen Sword; Factions: Broadsword,
  Celestial Sword, Crenellated Sword, Dadao Sword, Dusk Blade, Golden Phoenix Blade, Gothic Sword, Jade
  Sword, Jitte, Katana, Oni Blade, Plagueborn Sword, Platinum Blade, Shinobi Blade, Sunqua Blade, Wicked
  Blade, Vertebreaker, Zodiac Sword; Nightfall: Adamantine Falchion, Aerowind Blade, Bramble Blade, Briar
  Blade, Broadblade Scimitar, Colossal Scimitar, Crested Machete, Crude Scimitar, Dead Sword, Desolation
  Sword, Elemental Sword, Elonian Blade, Fiery Gladius, Gladius, Golden Machete, Igneous Blade, Istani
  Scimitar, Machete, Ornate Scimitar, Ripper Blade, Rusty Machete, Salient Sword, Steelblade Machete,
  Tattooed Blade, Tattooed Scimitar, Tormented Sword, Vabbian Scimitar, Wintergreen Sword; Eye of the
  North: Arced Blade, Asuran Sword, Aureate Blade, Bronze Edge, Charrslayer Sword, Cerulean Edge, Dark
  Scimitar, Destroyer Sword, Emerald Blade, Emerald Edge, Etched Sword, Fiery Embersteel Blade, Gilded
  Edge, Glacial Blade, Granite Edge, Greater Dark Scimitar, Greater Etched Sword, Greater Granite Edge,
  Greater Highlander Blade, Greater Sage Blade, Greater Stoneblade, Highlander Blade, Lesser Dark
  Scimitar, Lesser Etched Sword, Lesser Granite Edge, Lesser Highlander Blade, Lesser Sage Blade, Lesser
  Stoneblade, Mammoth Blade, Norn Sword, Notched Blade, Platinum Blade, Platinum Broadsword, Runic Blade,
  Sage Blade, Sephis Sword, Shining Gladius, Singing Blade, Steel Broadsword, Stoneblade, Wyvern Blade,
  Violet Edge; Beyond: Imperial Sword, Oppressor's Sword, Sword of Purity; Bonus Mission Pack: Charr
  Sword, Mursaat Sword, Tengu Sword, Turai's Sword, Undead Sword; Promotional: Glacial Blade.

## 6. Hammer

- **Pages**: `Hammer.html`.
- **What it is**: "a two-handed melee weapon that can require investment in the Hammer Mastery or Divine
  Favor (in case of the Anniversary Hammer "Verdict") attribute and has a maximum damage range of
  19-35."
- **What it reads**: Hammer Mastery rank (or Divine Favor for "Verdict").
- **What it changes**: "Equip: Two-handed. Maximum damage range: 19-35. Damage type: Blunt damage.
  Attack speed: 1.75 seconds. Base: Unsalvageable inherent (from Prophecies or Factions) or salvageable
  inscription (Nightfall or Eye of the North). Modifiers: Hammer Haft (name prefix) and Hammer Grip
  (suffix)."
- **When / how it ends**: equipped.
- **How it stacks**: two-handed.
- **Limits**: "Hammers with maximum damage have been observed with attribute requirements ranging from
  7 to 13. Max damage unique, collector and weaponsmith hammers have an attribute requirement of 9."
- **Interactions**: "Colossal Picks inflict piercing damage. Anniversary Hammer "Verdict" inflicts holy
  damage." "Candy Cane Hammers, Wintergreen Hammers, and Club of a Thousand Bears have 15-15 damage and
  no attribute requirement." "Anniversary Hammer "Verdict" requires 9 Divine Favor and inflicts holy
  damage." "Dwarven Battle Stance is the only non-Hammer attack skill that requires a hammer to be
  equipped." "Hammer Mastery skills make the hammer one of the best weapons for knocking down enemies".
- **Exceptions**: "Weapon models are independent of stats and modifiers unless indicated." Models: Core -
  Ball Hammer, Balthazar's Hammer, Bear's Sloth, Bonecrusher, Break Hammer, Candy Cane Hammer, Foehammer,
  PvP Hammer, Ram's Hammer, Rhino's Sloth, Righteous Maul, Runic Hammer, Starter Hammer, Twin Hammer, War
  Hammer, Anniversary Hammer "Verdict"; Prophecies - Ascalon Maul, Deldrimor Maul, Dwarven Hammer, Giant
  Slayers Hammer, Magmas Arm, Mursaat Hammer, Oppressor's Hammer, Shining Maul, Summit Hammer, Swamp Club,
  War Hammer (Trouble in the Woods), War Pick, Wintergreen Hammer; Factions - Bludgeoner, Celestial
  Hammer, Clouded Maul, Colossal Pick, Crab Claw Maul, Gavel of the Nephilim, Glowing Runic Maul, Golden
  Maul, Jade Hammer, Marble Hammer, Melon Hammer, Plagueborn Maul, Runic Maul, Spiked Club, Stone
  Crusher, Supreme Bludgeoner, Tetsubo Hammer, Wolf Hammer, Zodiac Hammer; Nightfall - Archaic Hammer,
  Avian Hammer, Barrel Hammer, Bronze Crusher, Copper Crusher, Desolation Maul, Giant Slayers Hammer,
  Granite Hammer, Hawkeye Hammer, Igneous Maul, Iron Hammer, Ivory Hammer, Ruby Maul, Stonehead Hammer,
  Tormented Maul, Wintergreen Hammer; Eye of the North - Archaic Maul, Asuran Maul, Charrslayer Maul, Club
  of a Thousand Bears, Destroyer Maul, Dwarven Hammer, Glyphic Maul, Golden Hammer, Greater Glyphic Maul,
  Lesser Glyphic Maul, Norn Maul, Piranha Hammer, Spiked Club, Stone Crusher, Summit Hammer, Wingcrest
  Maul; Beyond - Imperial Maul, Oppressor's Hammer, Hammer of Purity; Bonus Mission Pack - Charr Maul,
  Mursaat Maul, Tengu Maul, Undead Maul; Promotional - Bear's Sloth, Rhino's Charge, Rhino's Sloth,
  Bonecrusher, War Pick. "Gavels of the Nephilim and Zodiac Hammers can only be obtained in Urgoz's
  Warren and the Deep." "Igneous Mauls can be obtained in the Domain of Anguish and Eye of the North."

## 7. Daggers

- **Pages**: `Dagger.html` (= `Daggers.html`), `Double_strike.html`, `Dagger_Mastery.html`.
- **What it is**: "two-handed melee weapons that can require investment in the Dagger Mastery or
  Leadership (in case of the Anniversary Daggers "Vengeance") attribute and have a maximum damage range
  of 7-17."
- **What it reads**: Dagger Mastery rank (or Leadership for "Vengeance").
- **What it changes**: "Equip: Two-handed. Maximum damage range: 7-17. Damage type: Piercing damage or
  slashing damage. Attack speed: 1.33 seconds. (Excluding double strikes.) Base: Unsalvageable inherent
  (from Factions) or salvageable inscription (Nightfall or Eye of the North). Modifiers: Dagger Tang
  (name prefix) and Dagger Handle (suffix)." "Daggers of Purity deal blunt damage." Damage type is by
  model (columns "Piercing damage / Slashing damage / Blunt damage"): Core piercing - Peppermint Daggers;
  Core slashing - Balthazar's Daggers, Decade Daggers "High Noon", Anniversary Daggers "Vengeance";
  Prophecies slashing - Deldrimor Daggers, Wintergreen Daggers; Factions piercing - Aureate Daggers,
  Celestial Daggers, Ceremonial Daggers, Chromium Shards, Dirks, Dragon Fangs, Gilded Daggers, Golden
  Talons, Jade Daggers, Kris Daggers, Oni Daggers, Plagueborn Daggers, PvP Daggers, Sai, Starter Daggers,
  Stilletos, Zodiac Daggers; Factions slashing - Butterfly Knives, Dragon Kamas, Hooked Daggers, Kamas,
  Korambits, Kukris, Platinum Sickles, Salient Daggers, Split Chakrams; Nightfall piercing - Ancient
  Daggers, Bronze Daggers, Jeweled Daggers, Ruby Daggers, Steel Daggers, Wintergreen Daggers; Nightfall
  slashing - Elonian Daggers, Talon Daggers, Tormented Daggers; Eye of the North piercing - Arrowblade
  Daggers, Crude Daggers, Demon Fangs, Golden Talons, Storm Daggers; Eye of the North slashing - Asuran
  Daggers, Brass Knuckles, Charrslayer Daggers, Crescent Blades, Destroyer Daggers, Glacial Blades,
  Korambits, Norn Daggers, Savage Daggers, Thunderfist's Brass Knuckles; Beyond piercing - Oppressor's
  Daggers; Beyond slashing - Alari's Double Blades, Imperial Daggers; Beyond blunt - Daggers of Purity;
  Bonus Mission Pack piercing - Mursaat Daggers, Undead Daggers; slashing - Charr Daggers, Tengu Daggers;
  Promotional piercing - Dragon Fangs (promotional).
- **Double strike**: "All daggers have an inherent 2% chance of double strike that stacks with any
  chance granted by the Dagger Mastery attribute, so at 16 Dagger Mastery a pair of daggers have an
  average attack interval of 0.99 seconds." `Double_strike.html`: "A double strike is a form of attack
  made by assassins, in which both daggers strike at once. The chance of performing a double strike with
  a normal attack is increased by 2% with each rank in Dagger Mastery. Locust's Fury ... increases the
  chance of such a double strike by 50%. Dual attacks automatically double strike, while all other attack
  skills are incapable of double striking." `Dagger_Mastery.html` progression (rank: chance to double
  strike %): 0:0, 1:2, 2:4, 3:6, 4:8, 5:10, 6:12, 7:14, 8:16, 9:18, 10:20, 11:22, 12:24, 13:26, 14:28,
  15:30, 16:32, 17:34, 18:36, 19:38, 20:40, 21:42. "The double strike rate only affects regular attacks;
  Dual Attack skills always double strike, while other attack skills never double strike."
- **When / how it ends**: equipped.
- **How it stacks**: inherent 2% "stacks with any chance granted by the Dagger Mastery attribute"
  (additive is not stated in words; the 0.99 s example is the page's).
- **Limits**: the page does not say.
- **Interactions**: "Fox's Promise, Locust's Fury, Sharpen Daggers, and Way of the Assassin are the only
  non-dagger attack skills that require daggers." "Way of the Master is the only skill that requires a
  non-dagger weapon." "Daggers are not available as a drop." "Anniversary Daggers "Vengeance" require 9
  Leadership."
- **Exceptions**: `Dagger.html` says the inherent 2% is in addition to Dagger Mastery, while
  `Dagger_Mastery.html` gives 0% at rank 0 and does not mention an inherent 2%; `Attack_speed.html`
  says "each point of Dagger Mastery adds 2% to the chance". The pages disagree on whether rank 0 has
  2%.

## 8. Scythe

- **Pages**: `Scythe.html`.
- **What it is**: "a two-handed melee weapon that can require investment in the Scythe Mastery or Soul
  Reaping (in case of the Anniversary Scythe "Sufferer") attribute and has a maximum range of 9-41
  slashing damage."
- **What it reads**: Scythe Mastery rank (or Soul Reaping for "Sufferer"); foes adjacent to the target.
- **What it changes**: "Equip: Two-handed. Maximum damage range: 9-41. Damage type: Slashing damage.
  Attack speed: 1.5 seconds. Base: Salvageable inscription. Modifiers: Scythe Snathe (name prefix) and
  Scythe Grip (suffix)."
  - Critical factor: "They have a lower critical hit factor than other weapons. Maximum weapon damage is
    multiplied by 1.09 (2^0.125) instead of 1.41 (2^0.5 = sqrt 2)."
  - Multi-target: "They have an inherent ability to strike up to three enemies: up to two additional
    adjacent foes in touch range of the target. All bonuses (and penalties) will be calculated for each
    successful hit, including those from attack skills. For example, Vampiric scythes can steal up to 15
    health per swing. Some skills can cause different types of effects on each hit, e.g. Desperation Blow
    might cause different conditions on each foe."
- **When / how it ends**: equipped.
- **How it stacks**: per hit, every bonus applies to each target.
- **Limits**: "Scythes with a maximum less than 41 damage occasionally have a minimum of 10 damage."
  "Some scythes with low requirements can actually have a minimum damage higher than 9, the minimum
  damage usually attained by perfect scythes. Scythes are the only known weapon where this can occur."
- **Interactions**: "The range of the scythe is slightly larger than adjacent and is not the same as that
  used by Cyclone Axe or Ancestors' Rage." "Anniversary Scythe "Sufferer" inflicts dark damage, Banana
  Scythe inflicts blunt damage." "Grenth's Aura, Sand Shards, and Vow of Strength are the only non-scythe
  attack skills that require a scythe. Avatar of Grenth's life stealing and conversion to dark damage also
  require a scythe." Footnote 1: "These scythes have 10-10 damage and no attribute requirement"
  (Peppermint, Wintergreen, Banana). "Anniversary Scythe "Sufferer" requires 9 Soul Reaping".
- **Exceptions**: `Critical_hit.html` says "Scythes do less damage (about [maximum damage] * 1.1 )".
  Models: Core - Balthazar's Scythe, Dhuum's Soul Reaper, Envoy Scythe, Peppermint Scythe, Anniversary
  Scythe "Sufferer"; Prophecies - Deldrimor Scythe, Wintergreen Scythe; Factions - Draconic Scythe;
  Nightfall - Ancient Scythe, Banana Scythe, Briarwood Scythe, Bronze Scythe, Crenellated Scythe,
  Duskblade Scythe, Elegant Scythe, Embossed Scythe, Gazing Scythe, Grim Scythe, Hooked Scythe, Nightmare
  Scythe, Ornate Scythe, PvP Scythe, Razorclaw Scythe, Shadow Scythe, Soulbreaker, Starter Scythe,
  Suntouched Scythe, Tormented Scythe, Wintergreen Scythe; Eye of the North - Asuran Scythe, Bonecage
  Scythe, Charrslayer Scythe, Clockwork Scythe, Demon Tongue Scythe, Destroyer Scythe, Insectoid Scythe,
  Norn Scythe, Raven Scythe, Saurian Scythe, Steelhead Scythe, Tentacle Scythe; Beyond - Imperial Scythe,
  Oppressor's Scythe, Scythe of Purity; Promotional - Soulbreaker; Bonus Mission Pack - Charr Scythe,
  Mursaat Scythe, Tengu Scythe, Undead Scythe.

## 9. Spear

- **Pages**: `Spear.html`.
- **What it is**: "a one-handed projectile martial weapon that can require investment in the Spear
  Mastery or Strength (in case of the Anniversary Spear "Arbalest") attribute. It is the weapon preferred
  by Paragons. Primary paragon characters wield the spear differently than all other professions."
- **What it reads**: Spear Mastery rank (or Strength for "Arbalest"); height difference to target.
- **What it changes**: "Equip: One-handed. Maximum damage range: 14-27. Damage type: Piercing damage.
  Attack speed: 1.5 seconds. Range: 1.0 danger zone radius. (With no height differences.) Projectile
  flight time: 0.60 seconds. (At 1 Danger Zone radius.) Projectile arc size: Low. Base: Salvageable
  inscription. Modifiers: Spearhead (name prefix) and Spear Grip (suffix)." "A spear can reach about the
  range of a shortbow."
- **When / how it ends**: equipped.
- **How it stacks**: one-handed (with a shield in the Paragon case; the page does not say).
- **Limits**: "Peppermint and Wintergreen Spears have 10-10 damage and no attribute requirement."
- **Interactions**: "Anniversary Spear "Arbalest" requires 9 Strength." "Spear is not available as a
  drop."
- **Exceptions / unsure**: arc size here is "Low"; `Weapon.html` gives Spear arc "Medium (4)". What
  "wield the spear differently" means: the page does not say. Models: Core - Balthazar's Spear,
  Peppermint Spear, Anniversary Spear "Arbalest"; Prophecies - Deldrimor Spear, Wintergreen Spear;
  Factions - Ceremonial Spear; Nightfall - Banded Spear, Brass Spear, Broadhead Spear, Bronzehead Spear,
  Clouded Spear, Crenellated Spear, Nightmare Spear, Pronged Spear, PvP Spear, Skull Spear, Solemn Spear,
  Spiraling Spear, Sunburst Spear, Starter Spear, Suntouched Spear, Tormented Spear, Tribal Spear,
  Windblade Spear, Wintergreen Spear; Eye of the North - Asuran Spear, Crenellated Spear, Charrslayer
  Spear, Demoncrest Spear, Destroyer Spear, Draconic Spear, Forked Spear, Greater Guardian Spear, Guardian
  Spear, Lesser Guardian Spear, Norn Spear, Ornate Spear, Serrated Spear, Voltaic Spear; Beyond - Imperial
  Spear, Oppressor's Spear, Spear of Purity; Bonus Mission Pack - Charr Spear, Mursaat Spear, Tengu Spear,
  Undead Spear; Promotional - Sunspear.

## 10. Bow (and the five bow types)

- **Pages**: `Bow.html`, `Flatbow.html`, `Hornbow.html`, `Longbow.html`, `Recurve_Bow.html`,
  `Shortbow.html`.
- **What it is**: "a two-handed projectile weapon, preferred by Rangers, that requires a minimum
  Marksmanship, Spawning Power (in case of the Anniversary Flatbow "Oracle") or Critical Strikes (in case
  of the Anniversary Shortbow "Whisper") rank to deliver its maximum of 15-28 piercing damage. There are
  five primary types of bows".
- **What it reads**: Marksmanship rank (or the anniversary attributes); height difference; bow type.
- **What it changes**: "Equip: Two-handed. Maximum damage range: 15-28. Damage type: Piercing damage.
  Attack speed: Depends on bow type. Range: Depends on bow type. Projectile flight time and arc size:
  Depends on bow type. This influences how high the bow's arrows fly, determining accuracy on moving
  targets and for interrupts, as well as the steepness of hills that will obscure shots. Modifiers:
  Unsalvageable inherent in Prophecies, Factions and the Realms of the Gods or salvagable inscription in
  Nightfall, Eye of the North, the Bonus Mission pack and the Battle Isles. Bowstring (name prefix), Bow
  Grip (suffix)."

  Bow type table from `Bow.html` (verbatim):

  | Bow type | Attack speed | Range (3) | Flight time (4) | Arc size | Other properties | Advantages | Disadvantages |
  |---|---|---|---|---|---|---|---|
  | Flatbow | 2.025 seconds | 1.48 | 0.88 seconds | High | | Maximum attack speed and maximum attack range | Arrows easily dodged and slow to interrupt |
  | Longbow | 2.475 seconds | 1.48 | 0.59 seconds | Medium | | Maximum attack range | Lowest DPS against armor 70 or higher |
  | Hornbow | 2.700 seconds | 1.2 | 0.59 seconds | Medium | 10% armor penetration | More damage based on enemy's armor rating | Slow attack speed when not using bow attack skills with activation time |
  | Recurve Bow | 2.475 seconds | 1.2 | 0.40 seconds | Low | | Shortest flight time | Lowest DPS against armor 70 or higher |
  | Shortbow | 2.025 seconds | 1.0 | 0.59 seconds | Medium | | Maximum attack speed | Shortest attack range |

  Bow-type pages (each page's own row): Flatbow "2.0 seconds | 1.48 | 0.88 seconds | High"; Hornbow "2.7
  seconds | 1.2 | 0.59 seconds | Medium | 10% armor penetration"; Longbow "2.4 seconds | 1.48 | 0.59
  seconds | Medium"; Recurve Bow "2.4 seconds | 1.2 | 0.40 seconds | Low"; Shortbow "2.0 seconds | 1.0 |
  0.59 seconds | Medium". "Range is approximate and is measured in aggro circle / Danger Zone radii.
  Flight time is at shortbow range."

  **Hornbow damage comparison** (`Hornbow.html`, verbatim):

  | Target armor | DPS relative to flatbow / shortbow | DPS relative to longbow / recurve bow |
  |---|---|---|
  | 0 | 74.1% | 88.9% |
  | 10 | 75.4% | 90.4% |
  | 20 | 76.7% | 92.0% |
  | 30 | 78.0% | 93.6% |
  | 40 | 79.4% | 95.3% |
  | 50 | 80.8% | 96.9% |
  | 60 | 82.2% | 98.6% |
  | 70 | 83.6% | 100.4% |
  | 80 | 85.1% | 102.1% |
  | 90 | 86.6% | 103.9% |
  | 100 | 88.1% | 105.7% |
  | 110 | 89.6% | 107.6% |
  | 120 | 91.2% | 109.4% |
  | 130 | 92.8% | 111.4% |
  | 140 | 94.4% | 113.3% |
  | 150 | 96.1% | 115.3% |
  | 160 | 97.7% | 117.3% |
  | 170 | 99.5% | 119.3% |
  | 180 | 101.2% | 121.4% |
  | 190 | 103.0% | 123.5% |
  | 200 | 104.8% | 125.7% |

  "For armor ratings which are not multiples of 10, relative damage depends on how rounding is done for
  armor penetration."
- **When / how it ends**: equipped.
- **How it stacks**: Hornbow's 10% is bonus armor penetration (see entry 36).
- **Limits**: height: "Testing has yielded attacks that can do up to 200% of the listed maximum damage
  (not including modifiers)". "Critical hits are not affected by elevation. If the elevation bonus is
  higher than a critical can achieve, then that value is used instead." "Range is also affected by
  elevation: arrows fly further from higher elevations (relative to target) and shorter from lower
  elevations."
- **Interactions**: "Bow attack skills with specified activation times and Deft Strike can bypass the
  slow attack speed of the hornbow." "Read the Wind and Favorable Winds will significantly reduce the
  flight time and arc of arrows fired from flatbows." "In PvP, the high arc and long flight time of
  Flatbows renders them ineffective against player opponents, who can dodge the arrows." "Archer's Signet
  and Favorable Winds are the only non-bow attack or preparation skills that require a bow." "Bug. Bows
  frequently fail to work properly on bridges, stairs and balustrades. It's possible to use a touch skill
  on an enemy, then attempt to shoot it with a bow, and get the "obstructed" message." "Anniversary
  Shortbow "Whisper" requires 9 Critical Strikes. Anniversary Flatbow "Oracle" requires 9 Spawning Power."
  NPC quotes on the page (Tablet of Wisdom; Rakanja) describe the same five trade-offs in words.
- **Exceptions / unsure**: attack speeds disagree across pages: `Bow.html` and `Attack_speed.html`
  (2.025, 2.475, 2.7) vs `Weapon.html` and the bow-type pages (2.0, 2.4, 2.7). `Attack_speed.html` calls
  its values "the exact values used by the game". Ranges disagree: `Weapon.html` Flat/Long 1.35, Horn/
  Recurve 1.20; `Bow.html` and bow-type pages 1.48 and 1.2; `Range.html` gives gwinches (entry 37).
  "Although most bows in Guild Wars are named "(skin) (type)" ... many Core and Prophecies bows have names
  which do not specify their type." "Some bows have two separate skins". Model lists (skins) by campaign
  and type are on `Bow.html`: Core flatbow - Black Hawk's Lust, Balthazar's Flatbow, Flatbow, Scorpion
  Bow, Scorpion's Lust, Anniversary Flatbow "Oracle"; Core hornbow - Balthazar's Hornbow, Hornbow, Ivory
  Bow, Shadow Bow; Core longbow - Balthazar's Longbow, Candy Cane Bow, Feathered Longbow, Longbow, Storm
  Bow; Core recurve - Balthazar's Recurve Bow, Composite Bow, Dead Bow, Eternal Bow, Grinning Recurve Bow,
  Recurve Bow, Starter Bow; Core shortbow - Balthazar's Shortbow, Shortbow, Half Moon, Anniversary
  Shortbow "Whisper"; Prophecies flat - Ascalon Flatbow, Deldrimor Flatbow, Ithas Bow, Longbow (Across the
  Wall); horn - Ascalon Hornbow, Deldrimor Hornbow; long - Ascalon Longbow, Deldrimor Longbow, Wintergreen
  Bow; recurve - Ascalon Recurve Bow, Deldrimor Recurve Bow; short - Ascalon Shortbow, Deldrimor Shortbow,
  Longbow (The Hunter's Horn); Factions flat - Amber Bow, Bramble Flatbow, Ironwing Flatbow; horn -
  Bramble Hornbow, Plagueborn Hornbow; long - Amber Longbow, Bramble Longbow, Celestial Longbow, Jade
  Longbow, Platinum Longbow, Naga Longbow, Zodiac Longbow; recurve - Bramble Recurve Bow, Plagueborn
  Recurve Bow; short - Bramble Shortbow, Naga Shortbow; Nightfall flat - Ancient, Bramble, Feathered,
  Skull, Starter, Tormented, Vabbian Flatbow; horn - Ancient, Bramble, Dragon, Skull, Stoneshard,
  Tormented, Vabbian Hornbow; long - Aureate, Ancient, Bramble, Skull, Tormented, Vabbian, Wooden
  Longbow, Wintergreen Bow; recurve - Ancient, Azure, Bladed, Bramble, Skull, Spiked, Sturdy, Tormented,
  Vabbian Recurve Bow; short - Ancient, Azure, Bramble, Caged, Composite, Skull, Tormented, Vabbian
  Shortbow, Zehtuka's Shortbow; Eye of the North flat - Asuran, Charrslayer, Destroyer, Norn Flatbow; horn
  - Asuran, Charrslayer, Destroyer, Forked, Norn Hornbow; long - Asuran, Charrslayer, Darksteel,
  Destroyer, Maplewood, Norn, Turtle Shell Longbow; recurve - Asuran, Charrslayer, Destroyer, Norn, Oaken,
  Silverwing Recurve Bow, Dryad Bow; short - Asuran, Charrslayer, Destroyer, Norn Shortbow; Beyond -
  Imperial, Oppressor's, "of Purity" in each type; Promotional - Ithas Bow, Nevermore Flatbow, Darksteel
  Longbow, Black Hawk's Lust, Scorpion Bow, Scorpion's Lust; Bonus Mission Pack - Charr, Mursaat, Tengu,
  Undead in each type. "The Ironwing Flatbow is only available in Factions elite missions." "Zehtuka's
  Shortbow can be found lying on the ground in various explorable areas of the Desolation."

## 11. Staff

- **Pages**: `Staff.html`.
- **What it is**: "a two-handed projectile weapon that can be linked to any spellcaster attribute or
  Mysticism (in case of the Anniversary Staff "Unveil") and has a maximum damage range of 11-22."
- **What it reads**: the linked attribute (decides damage type; requirement decides damage), the
  wielder's level (damage scaling, see entry 21), height (damage only).
- **What it changes**: "Equip: Two-handed. Base: Maximum damage range: 11-22. Damage type: Chaos, Dark,
  Holy, Cold, Earth, Fire or Lightning, dependent on the linked attribute. Attack speed: 1.75 seconds.
  Range: 1.2 danger zone radius. Projectile flight time: 0.56 seconds. Projectile arc size: Medium.
  Energy +3...10. Halves skill recharge of spells (Chance: 10...20%)." Footnotes: "Affected by height.
  Like all ranged weapons, damage increases if the target is at a lower height than the attacker and
  decreases if the target is at a higher height." Range: "Same as normal spell range, not affected by
  height." Flight time: "When at danger zone range (Shortbow range)." Arc: "Is slightly higher than the
  other medium arcs." "Additional properties: In Prophecies, Factions and Realm of the Gods drops and some
  Nightfall collectors and crafters: One not salvageable inherent modifier. In Nightfall, Eye of the
  North, The Battle Isles and the Bonus Mission Pack items: One inscription upgrade slot. Name prefix:
  Staff Head upgrade slot. Name suffix: Staff Wrapping upgrade slot."

  **Damage type by attribute** ("Damage types of other staves", verbatim with merged cells written out):

  | Profession | Attribute | Randomly generated (L or D) | Not randomly generated (C, W or P) |
  |---|---|---|---|
  | Monk | Divine Favor | Fire | Fire |
  | Monk | Healing Prayers | Holy | Holy |
  | Monk | Protection Prayers | Holy | Holy |
  | Monk | Smiting Prayers | Holy | Holy |
  | Necromancer | Blood Magic | Dark | Dark |
  | Necromancer | Curses | Dark | Cold |
  | Necromancer | Death Magic | Cold | Cold |
  | Necromancer | Soul Reaping | Dark | Dark |
  | Mesmer | Domination Magic, Fast Casting, Illusion Magic, Inspiration Magic | Chaos | Chaos |
  | Elementalist | Air Magic | Lightning | Lightning |
  | Elementalist | Earth Magic | Earth | Earth |
  | Elementalist | Energy Storage | Cold, Earth, Fire or Lightning | Chaos (1) |
  | Elementalist | Fire Magic | Fire | Fire |
  | Elementalist | Water Magic | Cold | Cold |
  | Ritualist | Channeling Magic | Cold, Earth, Fire or Lightning (2) | Lightning |
  | Ritualist | Communing | Cold, Earth, Fire or Lightning (2) | Dark |
  | Ritualist | Restoration Magic | Cold, Earth, Fire or Lightning (2) | Dark |
  | Ritualist | Spawning Power | Cold, Earth, Fire or Lightning (2) | Lightning |

  "1 Elemental Envoy Staff requires Energy Storage but deals earth damage instead of chaos. 2 Restoration
  Magic Hourglass Staff deals holy damage. Spawning Power Hourglass Staff deals dark damage."
  Key: "L Available as loot, C Available from Collectors, W Available from Weaponsmiths, P Available from
  the PvP Equipment panel, D Available from specific Dungeon reward chests".

  **Profession staff rows** (Name | Attribute | Damage type | Campaign | Availability), every row:
  Monk - Holy Staff | Divine Favor | Fire | Core | L, C, W, P; Divine Staff | Divine Favor | Fire |
  Factions, Nightfall | L, C, W; Healing Staff | Divine Favor | Fire | Factions | C, W; Holy Branch |
  Divine Favor | Fire | Factions | L; Protective Staff | Divine Favor | Fire | Factions | C, W; Holy Staff
  | Healing Prayers | Holy | Core | P; Holy Branch | Healing Prayers | Holy | Nightfall | W; Divine Staff |
  Healing Prayers | Holy | Nightfall | L; Holy Staff | Protection Prayers | Holy | Core | P; Protective
  Staff | Protection Prayers | Holy | Nightfall | W; Smiting Staff | Smiting Prayers | Holy | Core | L, C,
  W, P; Winged Staff | Smiting Prayers | Holy | Factions, Nightfall | L, W.
  Necromancer - Blood Staff | Blood Magic | Dark | Core | P; Death's Head | Blood Magic | Dark | Core | L;
  Snake's Envy | Blood Magic | Dark | Core | L; Cruel Staff | Blood Magic | Dark | Prophecies | C; Dark
  Tendril Staff | Blood Magic | Dark | Factions | L; Evil Eye Staff | Blood Magic | Dark | Factions | C,
  W; Spinal Staff | Blood Magic | Dark | Nightfall | L, C, W; Accursed Staff | Curses | Dark | Core | L,
  P; Death's Head | Curses | Dark | Core | L; Snake's Envy | Curses | Dark | Core | L; Wicked Staff |
  Curses | Dark | Prophecies | C; Wicked Staff | Curses | Cold | Factions | C, W; Evil Eye Staff | Curses |
  Dark | Factions | L; Unholy Staff | Curses | Cold | Nightfall, Eye of the North | L, C, W; Bone Staff |
  Death Magic | Cold | Core | L, C, W, P; Death's Head | Death Magic | Cold | Core | L; Snake's Envy |
  Death Magic | Cold | Core | L; Wailing Staff | Death Magic | Cold | Factions, Nightfall | L; Crescent
  Staff | Death Magic | Cold | Eye of the North | L; Boneclaw Staff | Death Magic | Cold | Nightfall | L,
  C, W; Death's Head | Soul Reaping | Dark | Core | L; Snake's Envy | Soul Reaping | Dark | Core | L; Soul
  Spire | Soul Reaping | Dark | Core (1) | L, C, W, P. "1 Soul Spires are only available in Prophecies and
  Factions through the PvP Equipment panel."
  Mesmer - Inscribed Staff | Domination Magic | Chaos | Core | L, C, W, P; Clairvoyant Staff | Domination
  Magic | Chaos | Factions, Nightfall | L, C, W; Gemstone Staff | Domination Magic | Chaos | Factions | C;
  Ensorcelling Staff | Domination Magic | Chaos | Nightfall | L, C, W; Arcane Staff | Fast Casting | Chaos
  | Core (1) | L, C, W, P; Aureate Staff | Fast Casting | Chaos | Eye of the North | L; Jeweled Staff |
  Illusion Magic | Chaos | Core | L, C, W, P; Hypnotic Staff | Illusion Magic | Chaos | Factions | L, C,
  W; Illusory Staff | Illusion Magic | Chaos | Nightfall, Eye of the North | L, C, W; Fuchsia Staff |
  Illusion Magic | Chaos | Eye of the North | L; Dragon Spire Staff | Inspiration Magic | Chaos | Eye of
  the North | L; Scrying Glass Staff | Inspiration Magic | Chaos | Core (1) | L, C, W, P. "1 Arcane Staves
  and Scrying Glass Staves are only available in Prophecies and Factions through the PvP Equipment
  panel."
  Elementalist - Air Staff | Air Magic | Lightning | Core | L, C, W, P; Tempest Staff | Air Magic |
  Lightning | Nightfall | L, C, W; Earth Staff | Earth Magic | Earth | Core | L, C, W, P; Ether Staff |
  Energy Storage | Chaos | Core (1) | C, W, P; Goldtouched Staff | Energy Storage | Cold, Earth, Fire,
  Lightning | Eye of the North | L; Portal Staff | Energy Storage | Cold, Earth, Fire, Lightning |
  Nightfall | L; Dolyak Prod Staff | Air Magic | Lightning | Eye of the North | L; Fire Staff | Fire Magic
  | Fire | Core | L, C, W, P; Pyrewood Staff | Fire Magic | Fire | Nightfall | L, C, W; Water Staff |
  Water Magic | Cold | Core | L, C, W, P; Tidal Staff | Water Magic | Cold | Nightfall | L, C, W. "1 Ether
  Staves are only available in Prophecies and Factions through the PvP Equipment panel."
  Ritualist - Decade Staff "Underworld Pillar" (2) | Any Ritualist attribute | Dark | Core | C;
  Channeling Staff | Channeling Magic | Lightning | Factions, Nightfall | C, W, P; Channeling Staff |
  Channeling Magic | Cold, Earth, Fire, Lightning | Factions | L; Spiritbinder | Channeling Magic | Dark |
  Factions | L; Communing Staff | Communing | Dark | Factions, Nightfall | C, W, P; Eerie Staff |
  Communing | Cold, Earth, Fire, Lightning | Factions | L; Primitive Staff | Communing | Cold, Earth, Fire,
  Lightning | Eye of the North | L; Spiritbinder | Communing | Dark | Factions | L; Restoration Staff
  (curved) | Restoration Magic | Dark | Factions (1), Nightfall | C, W, P; Spiritbinder | Restoration Magic
  | Dark | Factions | L; Conjuring Staff | Spawning Power | Cold, Earth, Fire, Lightning | Factions | L;
  Red Asuraline Staff | Spawning Power | Lightning | Eye of the North | L; Restoration Staff (Conjuring) |
  Spawning Power | Lightning | Factions | W; Spawning Staff | Spawning Power | Lightning | Factions,
  Nightfall | C, W, P; Spiritbinder | Spawning Power | Dark | Factions | L. "1 Restoration Staves linked to
  Restoration Magic are only available in Factions through the PvP Equipment panel. 2 Unique staff with
  Elementalist staff skin."
  Dervish - Anniversary Staff "Unveil" | Mysticism | Holy | Core | C.
  Other staves - Balthazar's Staff | any spellcasting profession attribute | by attribute | Core | C;
  Candy Cane Staff (1) | none | Cold | Core | C; Envoy Staff | any spellcasting profession primary
  attribute | by attribute | Core | W; Ghostly Staff, Shadow Staff, Dead Staff | random (2, 3) | by
  attribute | Core | L; Dragon's Envy | random (4) | by attribute | Core | L; Deldrimor <attribute> Staff
  | any spellcasting profession attribute | by attribute | Prophecies | W; Wintergreen Staff (1) | none |
  Cold | Prophecies, Nightfall | -; Raven Staff | random (loot) (2), any spellcasting profession attribute
  | by attribute | Prophecies, Eye of the North | W (EotN), L (P); Amber, Bo, Celestial, Cockatrice,
  Dragon, Forbidden, Jade, Outcast, Plagueborn Staff | random (2) | by attribute | Factions | L; Lotus
  Staff | most spellcasting profession attributes (2) | by attribute | Factions | C; Platinum Staff |
  random (2, 3) | by attribute | Factions, Eye of the North | L; Zodiac Staff | random (2, 3) | by
  attribute | Factions | L; Tormented <attribute> Staff | any spellcasting profession attribute | by
  attribute | Nightfall | C; Ancient Moss, Astral, Chrysocola, Cobalt, Crystal Flame, Embercrest, Icicle,
  Insectoid, Moldavite, Onyx, Suntouched, Turquoise Staff | random (3) | by attribute | Eye of the North |
  D; Bone Dragon Staff | any spellcasting profession attribute | by attribute | Eye of the North | D;
  Hourglass Staff | any spellcasting profession attribute | by attribute | Eye of the North | L; Asuran,
  Charrslayer, Destroyer, Norn <attribute> Staff | any spellcasting profession attribute | by attribute |
  Eye of the North | W; Undead, Charr, Mursaat, Tengu <attribute> Staff | any spellcasting profession
  attribute | by attribute | Bonus Mission Pack | C; Imperial, Oppressor's <attribute> Staff, Staff of
  Purity | any spellcasting profession attribute | by attribute | Beyond | C. Footnotes: "1 Candy Cane
  Staves and Wintergreen Staves have 10-10 damage, no attribute requirement, no energy and no HSR bonus. 2
  Uninscribable. All spellcasting profession attributes except for Healing Prayers, Protection Prayers,
  Soul Reaping, Fast Casting, Inspiration Magic, Energy Storage and Restoration Magic have been observed.
  3 Inscribable. Spellcasting profession primary attributes except for Mesmer, where they are linked to
  Inspiration Magic. 4 Spellcasting profession primary attributes except for Ritualist, where they are
  linked to Communing."
- **When / how it ends**: equipped.
- **How it stacks**: two-handed. "Any profession can receive the benefit to energy from staves, since the
  attribute of staves is linked to their damage; unlike foci, whose attribute is linked to the energy
  bonus."
- **Limits**: perfect staff "11-22, HSR 20%, Energy +10" (`Max.html`).
- **Interactions**: `Inherent_mod.html`: "Most staves have an inherent HSR (Chance: 10...20%)"; universal
  bonus "the +10 energy available to any staff with maximum stats". `Critical_hit.html`: "The Holy Staff
  offered by the collector Saba Blackstone is the only weapon that decreases critical hit chance, by 5%."
- **Exceptions / unsure**: energy range differs: `Staff.html` "Energy +3...10", `Weapon.html` "+5...10
  energy". The Divine Favor staves are listed as Fire damage (the page's own data).

## 12. Wand

- **Pages**: `Wand.html`.
- **What it is**: "a one-handed projectile weapon. It may be linked to any of the attributes that are
  characteristic to spellcasters. Along with a focus, it is one of the two weapon sets preferred by
  casters. Wand and wanding are also used to refer to the act of attacking with a wand or staff."
- **What it reads**: linked attribute (damage type; requirement for damage), wielder level, height
  (damage only).
- **What it changes**: "Equip: One-handed. Maximum damage range: 11-22. Damage type: Chaos, Dark, Holy,
  Cold, Earth, Fire or Lightning, depending on linked attribute. Attack speed: 1.75 seconds. Range: 1.2
  danger zone radius. Projectile flight time: 0.56 seconds. Projectile arc size: Medium. Base:
  Unsalvageable inherent (from Prophecies or Factions) or salvageable inscription (Nightfall or Eye of the
  North). Modifier: Inherent (Prophecies or Factions) or, if dropped in Nightfall or Eye of the North,
  Wand Wrapping (name suffix)." Footnotes as for staff: "Affected by height ...", "Same as normal spell
  range, not affected by height.", "At a range of 1 danger zone radius.", "Is slightly higher than the
  other medium arcs."

  **Damage type by attribute** ("Damage types of other wands"): the same as the staff table above (Monk:
  Divine Favor Fire; Healing, Protection, Smiting Holy. Necromancer: Blood Magic Dark; Curses Dark
  (random) / Cold (not random); Death Magic Cold; Soul Reaping Dark. Mesmer: all four Chaos.
  Elementalist: Air Lightning; Earth Earth; Energy Storage Cold, Earth, Fire or Lightning (random) / Chaos
  (not random); Fire Fire; Water Cold. Ritualist: Channeling, Communing, Restoration, Spawning: Cold,
  Earth, Fire or Lightning (random) / Lightning, Dark, Dark, Lightning (not random)). The wand table has no
  footnotes of its own.

  **Profession wand rows** (Name | Attribute | Damage type | Campaign | Availability), every row:
  Monk - Decade Rod "Unicorn's Valor" | Any Monk attribute | Chaos | Core | C; Holy Rod | Divine Favor |
  Fire | Core | L, C, W, P; Protective Rod | Divine Favor | Fire | Core | C, W; Eternal Flame Wand |
  Divine Favor | Fire | Factions | L; Unicorn's Wrath | Divine Favor | Fire | Core | L, D; Holy Rod |
  Healing Prayers | Holy | Core | P; Eternal Flame Wand | Healing Prayers | Holy | Nightfall | L; Healing
  Rod | Healing Prayers | Holy | Nightfall | C, W; Holy Rod | Protection Prayers | Holy | Core | P;
  Protective Wand | Protection Prayers | Holy | Core | C, W; Smiting Rod | Smiting Prayers | Holy | Core |
  L, C, W, P; Baneful Scepter | Smiting Prayers | Holy | Factions | L.
  Necromancer - Decade Rod "Undying Service" (2) | Any Necromancer attribute | Dark | Core | C; Truncheon
  | Blood Magic | Dark | Core | L, P; Deadly Cesta (truncheon) | Blood Magic | Dark | Prophecies | C;
  Pronged Rod | Blood Magic | Dark | Factions, Nightfall | L, C, W; Blood Spore Scepter | Blood Magic |
  Dark | Nightfall | L; Accursed Rod | Curses | Cold | Core | P; Deadly Cesta | Curses | Dark | Prophecies
  | C; Spiral Rod | Curses | Dark | Factions, Nightfall | L, C, W; Truncheon | Curses | Dark | Factions |
  L, C; Wailing Wand | Curses | Cold | Factions, Nightfall | C, W; Blighted Rod | Curses | Dark |
  Nightfall | L; Deadly Cesta | Death Magic | Cold | Core | L, C, W, P; Bone Spiral Rod | Death Magic |
  Cold | Factions, Nightfall | C, W; Truncheon | Death Magic | Cold | Prophecies | C; Wailing Wand | Death
  Magic | Cold | Factions | L; Cyclopian Wand | Death Magic | Cold | Nightfall | L; Crimson Claw Scepter
  (1) | Soul Reaping | Dark | Core | L, C, W, P; Dead Scepter | Soul Reaping | Dark | Nightfall | L;
  Unicorn's Wrath | Soul Reaping | Dark | Core | L, D. "1 In Prophecies and Factions, Crimson Claw
  Scepters are only available through the PvP Equipment panel. 2 Unique wand with sword skin."
  Mesmer - Decade Rod "All the World" (3) | Any Mesmer attribute | Chaos | Core | C; Cane | Domination
  Magic | Chaos | Core | L, C, W, P; Gazing Scepter | Domination Magic | Chaos | Factions, Nightfall | L,
  C, W; Imposing Scepter | Domination Magic | Chaos | Nightfall | L; Peacock's Wrath | Domination Magic |
  Chaos | Core | L, D (listed twice); Luminescent Scepter | Domination Magic | Chaos | Prophecies (2) |
  See (2); Unicorn's Wrath | Domination Magic | Chaos | Core | L, D; Cane | Illusion Magic | Chaos | Core
  | L, C, W, P; Hypnotic Scepter | Illusion Magic | Chaos | Factions, Nightfall | L, C, W; Quicksilver,
  Peacock's Wrath, Unicorn's Wrath | Illusion Magic | Chaos | Core | L, D; Crystal Wand (1) | Inspiration
  Magic | Chaos | Core | L, C, W, P; Peacock's Wrath, Quicksilver, Unicorn's Wrath | Inspiration Magic |
  Chaos | Core | L, D; Arcane Scepter (1) | Fast Casting | Chaos | Core | L, C, W, P; Peacock's Wrath,
  Quicksilver, Unicorn's Wrath | Fast Casting | Chaos | Core | L, D. "1 In Prophecies and Factions,
  Arcane Scepters and Crystal Wands are only available through the PvP Equipment panel. 2 This wand is a
  bonus item only available with the /bonus command on the Game of the Year edition of Prophecies. 3
  Unique wand with sword skin."
  Elementalist - Decade Rod "Antipode Alloy" (2) | Any Elementalist attribute | Chaos | Core | C; Air
  Wand | Air Magic | Lightning | Core | L, C, W, P; Voltaic Wand | Air Magic | Lightning | Factions | L;
  Cloudburst Wand | Air Magic | Lightning | Nightfall | L; Earth Wand | Earth Magic | Earth | Core | L, C,
  W, P; Golden Pillar | Earth Magic | Earth | Factions | L; Guardian Branch | Earth Magic | Earth |
  Nightfall | L; Voltaic Wand | Energy Storage | Chaos | Core | C, W, P (1); Voltaic Wand | Energy Storage
  | Fire, Lightning | Factions, Nightfall | L; Unicorn's Wrath | Energy Storage | Cold, Earth, Fire,
  Lightning | Core | L, D; Fire Wand | Fire Magic | Fire | Core | L, C, W, P; Dragon's Breath Wand | Fire
  Magic | Fire | Factions, Nightfall, GW:EN | L, D; Blazing Wing Wand | Fire Magic | Fire | Nightfall | L;
  Pyrewood Scepter | Fire Magic | Fire | Nightfall | L; Water Wand | Water Magic | Cold | Core | L, C, W,
  P; Water Spirit Rod | Water Magic | Cold | Factions, Nightfall | L; Watercrest Wand | Water Magic | Cold
  | Nightfall | L; Whalekin Wand | Water Magic | Cold | Nightfall | L. "1 In Prophecies and Factions,
  Voltaic Wands which inflict Chaos Damage and are linked to Energy Storage are only available through the
  PvP Equipment panel. 2 Unique wand with sword skin."
  Ritualist - Channeling Rod | Channeling Magic | Cold, Earth, Fire | Factions | L; PvP Channeling
  Scepter | Channeling Magic | Lightning | Factions | P; Ritualist Cane | Channeling Magic | Lightning |
  Factions, Nightfall | C, W; Eerie Rod | Communing | Cold, Earth, Fire, Lightning | Factions | L;
  Harmonic Rod | Communing | Cold, Earth, Fire | Factions, Nightfall | L; PvP Communing Scepter |
  Communing | Dark | Factions | P; Ritualist Wand | Communing | Dark | Factions, Nightfall | C, W;
  Unicorn's Wrath | Communing | Cold, Earth, Fire, Lightning | Core | L, D; Restoration Scepter |
  Restoration Magic | Dark | Factions | P; Restoration Scepter | Restoration Magic | Dark | Nightfall, Eye
  of the North | C, W; Shamanic Wand | Restoration Magic | Cold, Fire | Eye of the North | L; Ritualist
  Scepter | Spawning Power | Lightning | Factions, Nightfall | C, W; Spawning Wand | Spawning Power |
  Lightning | Factions | P; Spawning Wand | Spawning Power | Cold, Earth, Fire, Lightning | Factions | L.
  Other wands - Balthazar's Rod | Any spellcasting profession attribute | by attribute | Core | C; Candy
  Cane Wand | none | Cold | Core | C; Deldrimor <attribute> Scepter | Any spellcasting profession
  attribute | by attribute | Prophecies | W; Wintergreen Wand | none | Cold | Prophecies, Nightfall | -;
  Amber Wand, Celestial Scepter, Jade Wand, Jellyfish Wand, Koi Scepter, Plagueborn Scepter | random (1) |
  by attribute | Factions | L; Platinum Wand | random (1, 2) | by attribute | Factions, Eye of the North |
  L, D; Serpentine Scepter | random (3) | by attribute | Factions | D; Wayward Wand, Zodiac Scepter |
  random (1, 3) | by attribute | Factions | L; Scepter of the Forgotten | random (2) | by attribute |
  Nightfall | L; Silver Boar Scepter | random (2) | by attribute | Nightfall, Eye of the North | L, D;
  Tormented <attribute> Scepter | Any spellcasting profession attribute | by attribute | Nightfall | C;
  Wooden Boar Scepter | random (2) | by attribute | Nightfall | L (4); Darkhorn Rod | random (2) | by
  attribute | Eye of the North | D; Frog Scepter | Any spellcasting profession attribute | by attribute |
  Eye of the North | D; Onyx Scepter, Topaz Scepter | random (2) | by attribute | Eye of the North | D;
  Asuran, Charrslayer, Norn, Destroyer <attribute> Scepter | Any spellcasting profession attribute | by
  attribute | Eye of the North | W; Undead, Charr, Mursaat, Tengu <attribute> Scepter | Any spellcasting
  profession attribute | by attribute | Bonus Mission Pack | C; Imperial, Oppressor's <attribute>
  Scepter, Fan of Purity | Any spellcasting profession attribute | by attribute | Beyond | C. Footnotes:
  "1 Uninscribable. All spellcasting profession attributes except for Healing Prayers, Protection
  Prayers, Soul Reaping, Fast Casting, Inspiration Magic, Energy Storage and Restoration Magic have been
  observed. 2 Inscribable. Spellcasting profession primary attributes except for Mesmer, where they are
  linked to Domination Magic. 3 Inscribable. Spellcasting profession primary attributes except for
  Mesmer, where they are linked to Inspiration Magic. 4 The only known source of Wooden Boar Scepters are
  treasure objects."
- **When / how it ends**: equipped.
- **How it stacks**: one-handed, with a focus or shield.
- **Limits**: perfect "11-22" (`Max.html`).
- **Interactions**: wands have "Extremely low critical hit rate" (`Weapon.html`).
- **Exceptions**: model list "is completely independent of its stats and modifiers ... if they share the
  same linked attribute, inscription and modifiers."

## 13. Focus item

- **Pages**: `Focus_item.html` (= `Focus.html`), `Attribute_requirement.html`.
- **What it is**: "an off-hand weapon that grants an energy bonus to the character wielding it."
- **What it reads**: the wielder's rank in the linked attribute against the item's requirement; the
  item's source (random drop or not).
- **What it changes**: "Equip: Off-hand. Linked attributes: Any Monk, Necromancer, Mesmer, Elementalist,
  or Ritualist attribute. Maximum energy: 12. Upgrade components: Focus Cores and inscriptions. Inherent
  bonuses: Focus items that drop in Prophecies or Factions can have an inherent bonus rather than an
  inscription; these include bonuses that are not available via inscriptions (e.g. +8 armor vs. Trolls)."
  **Energy based on requirement**: "Focus items only provide the full amount of energy to characters
  meeting the item's attribute requirement. If that prerequisite is not met, then the amount of energy
  provided depends on the source of the item:
  - +6: Any random drop that provides at least 6 energy. Unique items from quest rewards. Reward items
    from the Bonus Mission Pack. Nightfall and Eye of the North: unique items with maximum stats and those
    from collectors and weaponsmiths.
  - +3: PvP reward items. Non-green focus items from quest rewards. Unique items from end-game rewards
    (e.g. from the Amulet of the Mists). Prophecies and Factions: uniques and those from collectors and
    weaponsmiths. Nightfall and Eye of the North: non-max unique items."
  `Attribute_requirement.html`: "The base energy from a focus item is reduced to +6 if the focus item was
  a randomly generated drop with +7 to +12 base energy. You will gain only +3 energy if that focus item
  was not a randomly generated drop (for example, it is a collector focus item, unique, PvP Equipment or
  bonus item)." Focus row of the requirements table (requirement: energy): 0:6, 1:6, 2:7, 3:8, 4:9, 5:10,
  6:11, 7:11, 8:12, 9:12.
- **When / how it ends**: equipped in off-hand.
- **How it stacks**: with a one-handed weapon (wand or martial).
- **Limits**: "Maximum energy: 12".
- **Interactions**: the two pages disagree on which sources give +6 vs +3 when unmet (`Focus_item.html`
  puts NF/EotN max uniques, collector and weaponsmith items at +6; `Attribute_requirement.html` puts
  "collector focus item, unique" at +3). Low-energy combinations: "Ignorance is Bliss" on an unmet focus
  ("Minimum energy ... Net energy: -2", `Spellcasting_weapon.html`).
- **Exceptions**: models (skins) by profession and attribute: Monk - Core: Divine Symbol (Divine Favor),
  Healing Ankh (Healing), Protective Icon (Protection), Hallowed Idol (Smiting; "only available in
  Prophecies as PvP items"); Prophecies: Diessa Icon (Smiting; "Only available from collectors and / or
  weaponsmiths"); Factions: Divine Scroll (Divine Favor); Nightfall: Aureate Lamp, Blessed Chalice, Holy
  Vial (Divine Favor, Healing, Protection). Necromancer - Core: Grim Cesta (knife), Idol (hand), Idol
  (knife) (Blood); Accursed Icon (diamond), Accursed Icon (gorgon), Grim Cesta (diamond), Grim Cesta
  (gorgon) (Curses); Grim Cesta (claw), Grim Cesta (diamond), Grim Cesta (gauntlet) (Death); Bone Idol
  (Soul Reaping; "only available in Prophecies as PvP items"); Prophecies: Idol (gorgon) (Curses);
  Factions: Blood Knife (Blood), Bone Idol (Curses), Bleached Skull (Death), Bleached Skull (Soul Reaping);
  Nightfall: Spined Focus, Skull Brush, Bone Charm (Blood, Curses, Death). Mesmer - Core: Inscribed
  Chakram (metal), Inscribed Chakram (wooden) (Domination), Jeweled Chakram (Illusion), Jeweled Chalice
  (Inspiration), Gilded Artifact (Fast Casting; "only available in Prophecies as PvP items"); Prophecies:
  Inscribed Chakram (diamond) (Fast Casting); Factions: Ominous Eidolon (Domination); Nightfall: Majestic
  Focus, Wooden Chakram (Domination), Chimeric Eye, Stone Chakram (Illusion), Aureate Chalice, Butterfly
  Mirror (Inspiration); Eye of the North: Gwen's Flute, Starfish Focus (Inspiration), Rose Focus (Fast
  Casting). Elementalist - Core: Storm Artifact (Air), Earth Scroll (Earth), Golden Chalice (Energy
  Storage; "only available in Prophecies as PvP items"), Flame Artifact (Flame) (Fire), Frost Artifact
  (Water); Prophecies: Earth Scroll (Energy Storage); Factions: Paper Lantern (Fire); Nightfall: Air Prism,
  Earth Prism, Iridescent Prism, Fire Prism, Water Prism. Ritualist - Factions: Channeling Focus,
  Communing Focus, Eerie Focus (ornamented), Restoration Focus, Writhing Focus, Ceremonial Cauldron
  (Spawning); Nightfall: Channeling Focus, Communing Focus, Eerie Focus (ouroboros), Restoration Focus,
  Ceremonial Cauldron. Other - "Low energy, No attribute requirement": Gingerbread Focus (Core), Flute
  Focus (pre-Searing) (Prophecies); "Standard energy range, Various caster primary attributes": Jug,
  Paper Fan, Plagueborn Focus, Straw Effigy, Pronged Fan (Factions; "Available with Inspiration Magic
  requirement, but not Fast Casting" for the last two); "Maximum energy, Various caster attributes":
  Celestial Compass (Core), Deldrimor <attribute> Focus (Prophecies), Tormented <attribute> Focus
  (Nightfall), Destroyer, Asuran, Charrslayer, Norn <attribute> Focus (Eye of the North), Focus of Purity,
  Imperial Focus, Oppressor's Focus (Beyond), Charr, Mursaat, Tengu, Undead <attribute> Focus (Bonus
  Mission Pack).

## 14. Shield

- **Pages**: `Shield.html`, `Attribute_requirement.html`, `Xun_Rao's_Quill.html`.
- **What it is**: "an off-hand weapon that provides a bonus to a character's overall armor rating (AR).
  They can take up to two upgrades; in Nightfall and Eye of the North, these are provided via an
  inscription and a shield handle."
- **What it reads**: the wielder's rank in Strength, Tactics, Leadership, Command, Motivation or Fast
  Casting ("Curtain" only) against the requirement; the shield's source (random or not).
- **What it changes**: "Equip: Off-hand. Linked attributes: Strength, Tactics, Leadership, Command,
  Motivation, Fast Casting (Anniversary Shield "Curtain" only). Maximum armor rating: 16. Upgrade
  components: Shield Handles and inscriptions. Inherent bonuses: Shields that drop in the Prophecies or
  Factions campaigns can have an inherent bonus rather than an inscription; these include bonuses that are
  not available via inscriptions (e.g. +8 armor vs. Trolls)." "The maximum AR for a shield without any
  attribute requirement is 8; it can be as high as 16 with an appropriate rank". "The maximum AR of
  shields will always be eight more than the attribute requirement, up to a maximum of 16. For example,
  the maximum AR for requirement 5 shields is 13." Shield row of the requirements table (requirement: AR):
  0:8, 1:9, 2:10, 3:11, 4:12, 5:13, 6:14, 7:15, 8:16, 9:16.

  **Effective AR when the requirement is not met** (verbatim):

  | Effective AR | Source | Shield's AR | Notes |
  |---|---|---|---|
  | +8 | Drops | <= 16 | For example an Elementalist using an AR 16 Strength shield, whether requirement 8 or higher. |
  | +8 | Non-random | 16 | Reward shields; from weaponsmith or collectors. Unique shields. |
  | +5 | Non-random | <= 15 | " |
  | +6 | Longtooth's Shield | 12 | The only shield with a requirement that grants +6 AR if its requirement is not met. |

  "As a general rule, shields grant up to +8 AR for characters that do not meet the minimum requirements
  (shields without a requirement will always grant their stated AR)." `Attribute_requirement.html`:
  "Shield base armor rating is reduced to 8 if the shield was either: any randomly generated drop (8-16
  base armor), or if it is a 16 armor shield that is not randomly generated. You will gain only 5 armor if
  that shield was not a randomly generated drop and was below 16 base armor rating."
- **When / how it ends**: equipped in off-hand.
- **How it stacks**: "Shield mods always take effect, whether or not the wielder meets the shield's
  requirement."
- **Limits**: 16 AR.
- **Interactions**: "Burning Shield, Shield Bash, and Shield Stance are skills that require a shield to
  be equipped." "It is not possible for shields found as drops to grant "+X energy". Fytch the collector
  is the only non-random source of these shields, selling the Runic Shield". "The promotional version of
  the Chimeric Prism behaves similar to a shield when certain conditions are met. As well as behaving as a
  "+5 energy" shield item requiring Strength or Expertise, or as a "+8 energy" shield item requiring
  Divine Favor." "The promotional version of the Canthan Targe grants +2 Energy when certain requirement
  conditions are met". "Xun Rao's Quill is described as a Parrying Dagger ; however, for all practical
  purposes, it functions like a shield." Its stats (`Xun_Rao's_Quill.html`): "Armor: 16 (Requires 9
  Strength) Health +45 (while in a Stance) Received Physical damage -2 (while in a Stance) Parrying
  Dagger".
- **Exceptions / unsure**: "Bug. PvP Strength Shields offer +9 AR to characters that do not meet the
  requirements." "The rules that determine the bonus for characters that do not meet the minimum rank are
  complicated". Non-attribute shields: "Each of these shields offers an unconditional AR of 8" -
  Gingerbread Shield, Peppermint Shield (Core), Wintergreen Shield (Prophecies), Hassin's Shell,
  Wintergreen Shield (Nightfall). Model lists by attribute (skins): Strength - Core: Bronze Guardian,
  Defender, Draconic Aegis, Eternal Shield, Gloom Shield, Hog's Gluttony, Ominous Aegis, Ornate Buckler,
  PvP Strength Shield, Shadow Shield, Spider's Gluttony, Tower Shield; Prophecies: Canthan Targe,
  Deldrimor Shield, Emboldened Carapace Shield, Magmas Shield, Oppressor's Shield, Tower Shield; Factions:
  Amber Aegis, Bladed Shield, Bronze Shield, Canthan Targe, Celestial Shield, Diamond Aegis, Echovald
  Shield, Emblazoned Defender, Embossed Aegis, Exalted Aegis, Gothic Defender, Guardian of the Hunt,
  Iridescent Aegis, Japan 1st Anniversary Shield, Kappa Shield, Ornate Shield, Outcast Shield, Plagueborn
  Shield, Wooden Buckler, Zodiac Shield; Nightfall: Diamond Aegis, Forgotten Shield, Istani Shield, Kournan
  Defender, Lotus Shield, Shield of the Lion, Sun and Moon Shield, Tormented Shield, Woven Shield; Eye of
  the North: Asuran Shield, Charrslayer Shield, Darkwing Defender, Destroyer Shield, Diamond Aegis,
  Ebonhand Aegis, Militia Shield, Norn Shield, Oaken Aegis, Plated Shield, Reinforced Buckler, Shield of
  the Lion, Shield of the Wing; Beyond: Imperial Shield, Oppressor's Shield, Shield of Purity; Bonus
  Mission Pack: Charr, Mursaat, Tengu, Undead Shield. Notes: "Wooden Bucklers with a Strength requirement
  are only available from Canthan Collectors, all other Wooden Bucklers have Tactics requirements.
  Strength versions are only available from EotN collectors. Strength version only available from Hulen
  Hairyback." Tactics - Core: Aegis, Bronze Guardian, Draconic Aegis, Gloom Shield, Hog's Gluttony, Ominous
  Aegis, Ornate Buckler, PvP Tactics Shield, Reinforced Buckler, Round Shield, Shield of the Wing, Spider's
  Gluttony, Skeleton Shield, Tall Shield, Wooden Buckler; Prophecies: Ascalon Aegis, Bulwark of Balthazar,
  Canthan Targe, Crimson Carapace Shield, Crude Shield, Deldrimor Shield, Oppressor's Shield, Runic
  Shield, Skull Shield, Stalwart Carapace Shield, Stone Summit Shield, Summit Warlord Shield; Factions:
  Amber Aegis, Bladed Shield, Bronze Shield, Celestial Shield, Diamond Aegis, Echovald Shield, Emblazoned
  Defender, Embossed Aegis, Exalted Aegis, Gothic Defender, Guardian of the Hunt, Iridescent Aegis, Kappa
  Shield, Ornate Shield, Outcast Shield, Plagueborn Shield, Spiked Targe, Zodiac Shield; Nightfall:
  Adamantine Shield, Ancient Shield, Diamond Aegis, Forgotten Shield, Iridescent Aegis, Sea Purse Shield,
  Sharktooth Shield, Sun and Moon Shield, Tormented Shield, Tribal Shield (effigy), Woven Shield; Eye of
  the North: Amethyst Aegis, Asuran Shield, Charrslayer Shield, Darkwing Defender, Destroyer Shield,
  Diamond Aegis, Enameled Shield, Equine Aegis, Great Conch, Iridescent Aegis, Militia Shield, Norn
  Shield, Oaken Aegis, Spiked Targe, Stone Summit Shield, Summit Warlord Shield; Beyond and Bonus Mission
  Pack as for Strength. Command - Prophecies: PvP Command Shield, Eternal Shield, Shadow Shield, Skull
  Shield; Factions: Deldrimor Shield, Oppressor's Shield [column placement as scraped]; Exalted Aegis,
  Zodiac Shield; Nightfall: Ancient Shield, Aureate Aegis, Copperleaf Shield, Daedal Shield, Diamond Aegis,
  Eagle Defender, Forgotten Shield, Goldleaf Defender, Heraldic Shield, Iridescent Aegis, Ominous Aegis,
  Reinforced Defender, Scarabshell Aegis, Skull Shield, Suntouched Shield, Tormented Shield, Tribal Shield
  (crude), Vabbian Bastion, Vabbian Defender, Vabbian Tower Shield; Eye of the North: Amethyst Aegis,
  Asuran Shield, Charrslayer Shield, Destroyer Shield, Diamond Aegis, Draconic Aegis, Equine Aegis, Norn
  Shield, Shield of the Wing, Signet Shield; Beyond and Bonus Mission Pack as above. "Command version only
  available from Hulen Hairyback." Motivation - PvP Motivation Shield, Eternal Shield, Shadow Shield;
  Deldrimor Shield, Oppressor's Shield; Exalted Aegis, Zodiac Shield; Nightfall: Aureate Aegis,
  Copperleaf Defender, Copperleaf Shield, Daedal Shield, Diamond Aegis, Eagle Defender, Forgotten Shield,
  Goldleaf Defender, Heraldic Shield, Iridescent Aegis, Reinforced Defender, Scarabshell Aegis, Suntouched
  Shield, Tormented Shield, Tribal Shield (crude), Vabbian Bastion, Vabbian Defender, Vabbian Tower Shield;
  Eye of the North: Amethyst Aegis, Asuran Shield, Charrslayer Shield, Destroyer Shield, Diamond Aegis,
  Draconic Aegis, Norn Shield, Plated Shield, Shield of the Wing, Signet Shield; Beyond and Bonus Mission
  Pack as above. "Motivation version only available from Hulen Hairyback." Leadership - Core: Bronze
  Guardian, Hog's Gluttony, Ominous Aegis, Spider's Gluttony; Prophecies: Canthan Targe; Factions: Japan
  1st Anniversary Shield. Fast Casting - Core: Anniversary Shield "Curtain". Promotional - No Attribute:
  Japan 1st Anniversary Shield; Tactics: Bronze Guardian, Canthan Targe, Hog's Gluttony, Ominous Aegis,
  Serrated Shield. Unimplemented (unknown attribute): Shadow Web Shield, Howling Shield. In the Command
  and Motivation tables the scraped column placement of the Core/Prophecies cells is shifted by one; the
  names are given as scraped.

## 15. Attribute requirement

- **Pages**: `Attribute_requirement.html` (= `Requirement.html`), `Damage_calculation.html`,
  `Max.html`.
- **What it is**: "Most items that can be equipped have a specific attribute requirement to fully utilize
  that item. This includes weapons, shields, and focus items."
- **What it reads**: the wielder's current rank in the item's attribute, including temporary lowering:
  "Weakness, Atrophy and Wail of Doom have the ability to lower the target's attributes and if this causes
  an item's requirement to no longer be met, the item will behave as such until the condition or hex
  expires."
- **What it changes**: "Should the attribute requirement not be met, the base stats from the item is
  significantly diminished (bonuses from upgrade components and inherent modifiers are not affected by
  requirements). Some lower-end items have no requirement and thus can be used at full power regardless
  of attributes. Other items such as the promotional version of the Censor's Icon have multiple
  requirements, each providing some bonus if met." Drawbacks: "Base weapon damage is reduced by
  approximately two-thirds." Shield and focus: see entries 13 and 14. `Damage_calculation.html`: "If you
  do not meet the requirement of the weapon, the weapon will still keep all modifiers, including internal
  modifiers such as built-in additions to damage, but it will only deal 1/3 of its stated damage. For
  instance a sword that deals 11-22 will do 5-8 (11 on critical) if you don't meet the requirement." "As
  long as their requirement is met, two identical weapons with different requirements will deal the same
  damage at the same attribute rank."

  **Requirements table** (item requirement -> best stats at that requirement; verbatim):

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

- **When / how it ends**: re-evaluated with the current rank ("until the condition or hex expires").
- **How it stacks**: requirement penalty touches base stats only; upgrades keep their full value.
- **Limits**: "PvP Equipment always comes with an attribute requirement of 9." "In PvE when dropped as
  loot, it is possible to acquire perfect inscribable swords, shields, and focus items with only a
  requirement of 8." "At one time, perfect non-inscribable items could be found in Prophecies and
  Factions with a requirement as low as 7." `Max.html`: "On very rare occasions the requirement can be 8
  or as low as 7. However, such weapons will not output perfect damage with an attribute rank less than 9."
- **Interactions**: "The bonus provided by the "Aptitude not Attitude", "Forget Me Not", and "Master of My
  Domain" inscriptions are affected by the requirement of the weapon it is on." Caster sets
  (`Spellcasting_weapon.html`): wand, staff, martial requirement "only necessary for weapon damage";
  focus and shield requirement decide energy and armor.
- **Exceptions / unsure**: the statement "bonuses from upgrade components ... are not affected by
  requirements" sits beside the note that three inscriptions are affected by the requirement; the page
  gives both. "A rare req 7 max item (not obtainable anymore)" is an image caption. "approximately
  two-thirds" and "1/3 of its stated damage" are both on the pages.

## 16. Weapon damage scaling (strike level, attribute threshold, caster weapons)

- **Pages**: `Damage_calculation.html` ("This info is a temporary placemarker in place of official
  information. Use at your own discretion."; "While no official formula has been given, the following
  formulae have been theorized by players.").
- **What it is**: how weapon base damage is turned into dealt damage.
- **What it reads**: "Base Damage is the damage stated on the skill or a random value in the weapon's
  range (critical hits always use the maximum damage)." "Attribute level is the effective rank in the
  Mastery attribute of the weapon." Armor level of the target; Strike Level; attacker level.
- **What it changes**: the formula is an image not in the scrape (see note at top). Text: "Without any
  other damage modifiers, characters with rank 12 in their weapon attribute or level 20 are therefore
  expected to deal the stated damage against foes with 60 armor rating." "In the event of an attack skill
  dealing +X bonus damage, such as Executioner's Strike, the armor-ignoring bonus damage from the skill is
  added to the base damage of the regular attack. Only one damage packet is inflicted."
  Threshold: "When attacking with a weapon, the rank in the corresponding "Mastery" attribute when
  applicable (i.e. not for staff or wand) usually increases your "Strike Level" by 5 for each rank.
  However, there is a threshold above which Strike level is only increased by 2 instead of 5 for each
  additional rank ... For level 20 characters, the threshold is rank 12. A level 20 warrior with a hammer
  for instance would have a strike level of 5x12=60 with 12 Hammer Mastery, but a strike level of
  5x12+2x2= 64 with 14 Hammer Mastery (and not 5x14=70)." (The threshold-from-level formula is an image.)

  **Effect of Attributes on Weapon Damage (Normalized to level 20)** (verbatim):

  | Rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
  | Percent to rank 0 | 100.0% | 109.0% | 119.0% | 130.0% | 141.0% | 154.0% | 168.0% | 183.0% | 200.0% | 218.0% | 238.0% | 259.0% | 283.0% | 293.0% | 303.0% | 314.0% | 325.0% |
  | Percent to rank 12 | 35.6% | 38.6% | 42.0% | 45.9% | 50.0% | 54.5% | 59.5% | 64.8% | 70.7% | 77.1% | 84.1% | 91.7% | 100.0% | 103.5% | 107.2% | 111.0% | 114.9% |

  Caster weapons: "Wands and staves behave differently from martial weapons: the damage they deal only
  scales up with your character level, as there is no "Mastery" for these two weapon types. A level 20
  player meeting the listed requirement will deal the listed base damage. Aside from this, they behave the
  same as any weapon."
  Hit locations (the armor piece hit): "the chest piece and leggings have a higher probability to be
  hit, with respectively 3/8 and 2/8 while the other pieces each have 1/8." Table:

  | Hit Location | Low Attack | Normal or Ranged Attack | High Attack |
  |---|---|---|---|
  | Head | 0% | 12.5% | 27.3% |
  | Chest | 18.2% | 37.5% | 40.9% |
  | Hands | 13.6% | 12.5% | 13.6% |
  | Legs | 40.9% | 25% | 18.2% |
  | Feet | 27.3% | 12.5% | 0% |

  "the visual height of an attacking monster actually has an influence on the probability".
  Height: "Attacking with a ranged weapon from a higher position increases your damage output, while
  attacking from a lower position lowers it. Height advantage effect is currently not well known, but
  testing has shown that damage increase can scale up to 200% of the initial damage on attacks with ranged
  weapons."
  Order: "General damage modifiers (such as damage reduction from skills like Shielding Hands or increase
  such as from skills like Frenzy) are taken into account at the end of damage calculation for each packet
  of damage."
  Worked results quoted: Penetrating Attack example "the attack will be dealing 29.1~36.1 damage";
  Cleave "between 26.970 and 48.858 with an average of 37.914"; Penetrating Blow "between 19.011 and
  44.718 with an average of 31.865"; vs monk Cleave "between 37.548 and 79.893 with an average of 58.721";
  Penetrating Blow "between 29.550 and 75.567 with an average of 52.559". The intermediate formulas are
  images.
- **When / how it ends**: per attack.
- **How it stacks**: customization and inscription bonuses multiply Base Damage (entry 18).
- **Limits**: threshold rank 12 at level 20.
- **Interactions**: "Example for a wand or staff: Take a customized 6-10 wand ... when wielded by a level
  10 character" (result is an image).
- **Exceptions / unsure**: article flagged for rewrite and as theorized; formulas absent from the scrape.

## 17. Weapon damage type (and how it is set)

- **Pages**: `Damage_type.html`, `Physical_damage.html`, `Elemental_damage.html`, `Fiery.html`,
  `Ebon.html`, `Icy.html`, `Shocking.html`, `Weapon_bonus.html` (prefix table), the weapon pages,
  `Weapon_swap.html`.
- **What it is**: "All damage has a specific type. This classification is used by many skills and armor
  insignia to determine when their effects come into play." Types: "Elemental damage - Cold, Earth, Fire,
  Lightning; Physical damage - Blunt, Piercing, Slashing; Chaos damage, Dark damage, Holy damage, Shadow
  damage." "If a skill's description does not specify a damage type, it generally inflicts typeless
  damage." "Some sources of damage ignore armor, including all skills which inflict shadow damage, most
  skills which inflict holy damage and many skills which inflict typeless damage."
- **What it reads / how it is set**, from the pages:
  1. The weapon type's standard type (entry 1 tables): axe, sword, scythe slashing; hammer blunt;
     daggers piercing or slashing by model; bow, spear piercing.
  2. The model, for irregular weapons: Battlepick, Piercing Axe, Battle Axe (pick), Colossal Pick -
     piercing; Jitte, Daggers of Purity, Banana Scythe - blunt; Fiery Blade Axe, Fiery Dragon Sword, Fiery
     Gladius, Fiery Embersteel Blade - fire; Icy Blade Axe, Icy Dragon Sword, Anniversary Axe "Engrave" -
     cold; Anniversary Hammer "Verdict" - holy; Anniversary Scythe "Sufferer" - dark; Candy Cane /
     Wintergreen staves and wands - cold. "Some swords come with an inherent Sword Hilt".
  3. Staves and wands: by linked attribute (entries 11, 12).
  4. An elemental prefix upgrade: "Fiery is a weapon upgrade that changes the damage type of a weapon to
     fire damage." In-game: "(In place of Piercing damage: minimum-maximum , Slashing damage:
     minimum-maximum , or Blunt damage: minimum-maximum ): Fire Dmg: [minimum]-[maximum]". Ebon -> "Earth
     Dmg", Icy -> "Cold Dmg", Shocking -> "Lightning Dmg". Components: "Axe Haft, Sword Hilt, Hammer Haft,
     Dagger Tang, Scythe Snathe, Bow String, Spearhead". `Weapon_bonus.html` availability (Axe | Hammer |
     Sword | Daggers | Scythe | Bow | Spear | Staff): Ebon, Fiery, Icy, Shocking - Yes for all seven
     martial types, No for Staff.
- **What it changes**: which armor value applies ("Ranger armor ... has an inherent +30 armor rating
  against elemental damage"); which "vs. X damage" bonuses and triggers apply. "Any source of damage from
  these types will trigger effects that check for physical damage" (same for elemental).
- **When / how it ends**: while the weapon (and its prefix) is equipped.
- **How it stacks**: one damage type per weapon; a prefix replaces the physical type ("In place of").
  Weapons with an inherent elemental hilt "will not accept prefix upgrades".
- **Limits**: "There are no sources of "pure" elemental damage without one of the four subtypes."
  "a few skills, such as Ursan Rage, inflict generic physical damage without any subtype."
- **Interactions**: skills that convert: "Stone Striker - converts physical damage you take or deal to
  earth damage" (and elemental); "Greater Conflagration (elite) - converts physical damage into fire
  damage"; "Winter - converts elemental damage into cold damage"; Avatar of Grenth's "conversion to dark
  damage" (requires a scythe). Fiery "helps in triggering the effects of Mark of Rodgort and Conjure
  Flame"; Icy "Spinal Shivers, Shivers of Dread, and Conjure Frost"; Shocking "Conjure Lightning".
  `Weapon_swap.html`: "usage of Vampiric or Zealous mods causes the damage type of the weapon to become
  obvious to the opponent thus alternating between various combinations of irregular damage type weapons
  i.e. Piercing Axe/Battlepick, Colossal Pick and Jitte with standard weapons ... prevents the target from
  shield-swapping effectively." `Wanding.html`: "The foe is extremely vulnerable to the wand's damage type;
  for example, a Holy damage wand used against an undead foe".
- **Exceptions**: Ebon: "Earth is chosen because it is the rarest form of elemental damage". The rule for
  what an elemental prefix does on a weapon whose type is already elemental: the page does not say.

## 18. Customized weapon

- **Pages**: `Customized_weapon.html` (= `Customization.html`, `Customize.html`, `Customized.html`),
  `Damage_calculation.html`, `Bonus_item.html`, `PvP_reward.html`.
- **What it is**: "To customize something in Guild Wars means to attune an item to a specific character.
  This makes the item only usable by that specific character or their heroes. The process cannot be
  reversed."
- **What it reads**: the character the item is customized for; the wielder.
- **What it changes**: "When a weapon is customized for a character, it deals 20% more base damage."
  `Damage_calculation.html`: "Weapon customization increases Base Damage by 20%, or a 1.20 multiplier."
- **When / how it ends**: permanent. Off-hands: "Off-hand items (shields and focus items) cannot be
  customized by weaponsmiths." Some are customized on acquisition ("Zehtuka's Horn, bonus items, Bonus
  Mission Pack reward items and Anniversary Shield "Curtain""), and "Tormented, Destroyer, and Oppressor
  off-hands also become customized automatically when placed on the "Valor" monument ... These weapons
  suffer the same limits as primary hand weapons, but without any in-game advantages."
- **How it stacks**: multiplies Base Damage; inscription bonuses "can further" increase it (entry 16).
- **Limits**: "no other character (even for the same account, or a new character with the same name) will
  be able to use it." "Weapon customization always costs 10." (currency not given in the text).
- **Interactions**: "Weapons that have been customized for a character can be used by any hero bound to
  that character; that hero gains the 20% damage bonus. (To customize a hero's weapon, move it to your
  character's inventory before visiting the weaponsmith; it cannot be customized while the hero wields
  it.)" "Any weapon you create on a PvP-only character will be automatically customized giving the 20%
  more damage bonus." "PvP reward weapons are the sole exception to this rule: when equipped by PvP heroes,
  the customization will update to match the current PvP character." "Equipment Packs cannot store armor
  nor weapons that are customized for another character." Kinds: weapon, armor ("Any armor crafted in the
  game will be customized"), inherent ("storybooks and certain other quest-related items"), monument.
  Bonus items: "always customized to the currently logged-on character".
- **Exceptions**: "A customized item will have the phrase "Customized for <character name>" in its
  description".

## 19. Inherent modifier

- **Pages**: `Inherent_mod.html` (= `Inherent_modifier.html`), `Weapon_bonus.html`, `Damage_calculation.html`.
- **What it is**: "an item upgrade that cannot be changed or salvaged; they are part of the weapon itself.
  The term is used strictly to indicate a built-in inscription, but can also be used loosely to describe
  invariable modifiers (e.g. the prefix on a Fiery Gladius) or universal bonuses (e.g. the +10 energy
  available to any staff with maximum stats)."
- **What it reads**: whatever its condition names (same conditions as inscriptions).
- **What it changes**: modifier slots by source (verbatim):

  | Item source/type | Inherent | Inscription | Suffix |
  |---|---|---|---|
  | Prophecies / Factions weapon [1] | 1 | 0 | 1 |
  | Prophecies / Factions off-hand [1] | 2 | 0 | 0 |
  | Nightfall / Eye of the North weapon | 0 | 1 | 1 |
  | Nightfall / Eye of the North off-hand | 0 | 1 | 1 [2] |

  "[1] Exceptions may exist in post-Nightfall update content. Such items would have the same properties
  as Nightfall/EotN items. [2] Salvaged off-hand components can only be re-applied to inscribable items
  and therefore cannot be used with Prophecies/Factions items."
  Exclusively inherent modifiers: "Armor +5...10 vs. an affiliation or creature type (as with of slaying
  upgrades)"; "Halves casting time of an unlinked attribute's spells (Chance: 10...20%)"; "Halves skill
  recharge of an unlinked attribute's spells (Chance: 10...20%)"; "+1 to an unlinked attribute (10...20%
  chance while using skills)"; "Inherent staff inscriptions that reduce duration for a specific condition
  by 20%"; "Vampiric strength"; "Zealous strength"; "Most staves have an inherent HSR (Chance:
  10...20%)." `Weapon_bonus.html` rows with "No corresponding inscription": "Damage +10...15% Energy
  regeneration -1 ( AKA Zealous strength) - Martial weapons (Prophecies, Factions)"; "Damage +10...15%
  Health regeneration -1 ( AKA Vampiric strength)"; "Attribute +1 (Chance: 11...20%) - Focus items and
  shields (Prophecies, Factions)"; "Armor +5...10 (vs. <affiliation or creature type>) - Focus items and
  shields (Prophecies, Factions)". Example item: "Wooden Buckler Armor: 16 (Requires 13 Tactics) Health +43
  (while Enchanted) Illusion Magic +1 (19% chance while using skills) Value: 224 gold".
- **When / how it ends**: while the item is equipped; cannot be removed.
- **How it stacks**: "An important functional difference between inherent modifiers and inscriptions is
  that inscriptions providing armor are calculated as part of the core armor in the armor calculation,
  while inherent modifiers are calculated as part of the bonus armor, which is capped. For instance, ward
  against elements (+24 vs elemental damage) with an off-hand with the inscription "Leaf on the Wind" (+10
  armor vs cold damage) will provide +34 vs cold damage, however the same ward with an off-hand providing
  armor +10 vs cold damage inherently will only offer +25 armor vs cold damage (since both the +24 and +10
  are counted as bonus armor and bonus armor is capped at 25)."
- **Limits**: bonus armor cap 25 (as quoted).
- **Interactions**: "Inherent modifiers with attribute-specific bonuses can be found in items with a
  non-matching attribute, e.g. shields with a chance to boost rank in a spellcaster attribute." "Weapons
  using inherent modifiers are often referred to as old school". Requirement does not affect them
  (entry 15). Unreplicable fixed modifiers (`Damage_calculation.html`): "All Decade martial weapons ...
  have an inherent 20% damage during festival events." "The Foehammer and Ascalon Longbow crafted by
  Arthur Ayala (pre-Searing) and Hala (post-Searing) deal 1 damage against Charr. The Battle Axe from
  Hylas deal 2 damage against Dwarves. The Battle Axe from the collector Leighton Cranford, the axe, hammer
  and longbow crafted by Grahame deal 3 (4 for the hammer) damage against undead. The Long Sword crafted by
  Grahame deals 3 damage against Giants. The unique Ogre-Slaying Knife deals 9 damage against Ogres."
- **Exceptions**: "Anomaly. An extremely small number of weapons in circulation carry an inherent mod and
  an inscription slot. Currently, all known exploits or game bugs that produced them have been resolved."

## 20. Upgrade slots of an item (inscribable or not)

- **Pages**: `Weapon_mod.html`, `Inscribable.html`, the weapon pages ("Modifiers:" lines).
- **What it is**: which upgrade slots an item has.
- **What it reads**: item type and source.
- **What it changes**: slot table (verbatim):

  | Item type | Prefix | Suffix | Inscriptions |
  |---|---|---|---|
  | Armor | Insignia | Rune | - |
  | Axe | Axe Haft | Axe Grip | Equippable item, Weapon, Martial weapon |
  | Hammer | Hammer Haft | Hammer Grip | (same) |
  | Sword | Sword Hilt | Sword Pommel | (same) |
  | Daggers | Dagger Tang | Dagger Handle | (same) |
  | Scythe | Scythe Snathe | Scythe Grip | (same) |
  | Bow | Bow String | Bow Grip | (same) |
  | Spear | Spearhead | Spear Grip | (same) |
  | Staff | Staff Head | Staff Wrapping | Equippable item, Weapon, Spellcasting weapon |
  | Wand | - | Wand Wrapping | (same) |
  | Shield | - | Shield Handle | Equippable Item, Shield |
  | Focus item | - | Focus Core | Equippable Item, Focus item |

  "Green weapons from any campaign cannot be upgraded with mods at all (exception: Keiran's Bow)."
  "Noninscribable Wands, Foci and Shields from the Prophecies and Factions campaigns cannot be upgraded
  with any kinds of mods at all." "Weapons from Nightfall, Eye of the North, from the end-chests in elite
  missions in Factions and the Hall of Heroes chest, and all PvP weapons are inscribable." `Inscribable`:
  "The text "Inscription: None" or "Inscription: <Inscription name>" in the weapon description reveals
  that an item is inscribable." Naming: "Items dropped or upgraded with two components will display both
  names at once ... a Fiery Sword of Fortitude." "Only items with an item rarity of blue or greater drop
  with upgrade components".
- **When / how it ends**: the page does not say (application by double-click is user interface).
- **How it stacks**: one per slot (implied by the slot table; not stated in words).
- **Limits**: as above.
- **Interactions**: PvP: "When these items are identified, their upgrade components are unlocked for PvP
  on your account."
- **Exceptions**: the inscribable sources list on `Inscribable.html` adds Zaishen Chest, Underworld
  Chest and Chest of Woe.

## 21. Weapon set

- **Pages**: `Weapon_set.html`, `Martial_weapon.html`.
- **What it is**: "Weapon sets allow a player to swap a combination of weapons and focus items or shields
  via the F1, F2, F3, and F4 hotkeys by default."
- **What it reads**: which of up to four sets is active; which sets are enabled.
- **What it changes**: which weapon and off-hand are equipped. "By default, only one weapon set is active
  in the interface. To enable the other three slots, click the Weapon Sets button in the Inventory window
  and check the box". "When an item is equipped in weapon sets 2 through 4, the item will take up a slot
  in inventory and will have a small 4-pointed star symbol". "Players can carry up to 4 different weapon
  sets that can be swapped with F1-F4."
- **When / how it ends**: on swap to another set.
- **How it stacks**: one set active at a time.
- **Limits**: 4 sets.
- **Interactions**: "If you try to sell an item that is currently in a weapon set, a confirmation window
  will pop up".
- **Exceptions**: the page does not say whether a swap has a time cost (see entry 22).

## 22. Weapon swap

- **Pages**: `Weapon_swap.html` (= `Weapon_swapping.html`).
- **What it is**: "changing your current weapon set, usually by pressing F1 to F4."
- **What it reads**: the sets defined.
- **What it changes**: every equipped-item value changes at once (energy, armor, health, damage,
  chance bonuses). The page's examples: low energy set "will grant a total of -5 energy while equipped, and
  if your primary set has +10, +12, +15, or +17, you are able to hide up to 22 energy"; high energy set
  "up to 30 more energy for a price of -2 energy regeneration"; defensive swap "an additional 30 health and
  13 AL (or 60 health and 8 AL), even if you do not meet the requirement of the shield".
- **When / how it ends**: on the next swap.
- **How it stacks**: replaces the previous set's values.
- **Limits**: "To bypass the four weapon slot limitation, shields may be accessed by opening the more
  compact All Bags Panel".
- **Interactions**: "Energy that is hidden in this way cannot be destroyed by foes using skills like
  Energy Burn or Debilitating Shot or by using skills like Purge Signet. This can also be used to
  prematurely end hexes with an 'ends if target foe's energy reaches zero' clause such as Malaise."
  Enchanting swap: switch to an of Enchanting weapon "when it is time to cast a long lasting enchantment"
  (the duration bonus is taken at cast time; the page implies but does not state this rule). "Using a Wand
  and Focus each with a 20% chance of halved cast time can improve the cast time of spells like
  Resurrection Chant or Flesh of My Flesh, even if you do not meet the requirements". "switch to a weapon
  with Vampiric modifier, in order to die on purpose".
- **Exceptions**: "Weapon swaps are queued, like any other action; if you want the swap to take place
  sooner, press <escape> to clear the queue." "Bug. Sometimes after a swap, weapons do not return to their
  originally placed inventory slot. This happens frequently when interchanging two-handed sets with sets
  that include single-handed and/or off-hand weapon. (Developers have said that this is an unintended
  consequence of other design choices.)"

## 23. Attack speed (attack interval)

- **Pages**: `Attack_speed.html`, the weapon pages.
- **What it is**: "Attack speed depends on the type of weapon wielded or on a creature's type (for pets,
  minions, spirits, and foes that don't wield weapons)."
- **What it reads**: the weapon type (or creature type); IAS and DAS effects on the body.
- **What it changes**: the duration of each attack. "Some skills increase ("IAS") or decrease ("DAS") a
  character's attack speed. These skills actually modify the duration of each attack, not the rate of
  attacks per second". "A skill which states that a creature "attacks X% faster" reduces the duration of
  each of that creature's attacks by that percentage. ... If you "attack 33% faster", that 1.5 second
  duration is reduced by 33%. You now attack at a rate of one attack every 1.005 seconds".

  Stated vs actual: IAS +25% -> +33%; +33% -> +49%; DAS -30% -> -23%; -50% -> -33%.

  **Attack durations** ("All values are listed as seconds between attacks. These are the exact values used
  by the game."):

  | Weapon/creature | Normal | IAS +25% | IAS +33% | DAS -30% | DAS -50% |
  |---|---|---|---|---|---|
  | Axe, Daggers (1), Sword, Racing Beetle | 1.33 | 0.9975 | 0.8911 | 1.729 | 1.995 |
  | Scythe, Spear | 1.5 | 1.125 | 1.005 | 1.95 | 2.25 |
  | Hammer, Staff, Wand | 1.75 | 1.3125 | 1.1725 | 2.275 | 2.625 |
  | Bone Fiend | 1.86 | 1.395 | 1.2462 | 2.418 | 2.79 |
  | Attack spirit, Pet (2) | 2 | 1.5 | 1.34 | 2.6 | 3 |
  | Flatbow, Shortbow | 2.025 | 1.51875 | 1.35675 | 2.6325 | 3.0375 |
  | Longbow, Recurve Bow | 2.475 | 1.85625 | 1.65825 | 3.2175 | 3.7125 |
  | Hornbow | 2.7 | 2.025 | 1.809 | 3.51 | 4.05 |
  | Melee minion | 3.1 | 2.325 | 2.077 | 4.03 | 4.65 |

  "(1) Daggers end up with a faster effective attack speed due to double strikes. (2) All pets except the
  Racing Beetle."
- **When / how it ends**: while the weapon is held; IAS/DAS for the duration of their effects.
- **How it stacks**: "IAS and DAS are capped at +33% and -50% of the normal attack speed respectively."
  How several IAS combine: the page does not say beyond the cap.
- **Limits**: as above.
- **Interactions**: "Certain attack skills (such as Mystic Sweep and Jagged Strike) have an activation
  time and usually activate more quickly than the normal attack speed ... These skills are still affected
  by IAS and DAS. Some of them, notably ranged attacks (such as Ranger interrupts) have an aftercast delay
  ... Mighty Throw and Unblockable Throw take twice as long to activate as normal attacks." "Reckless Haste
  is the only skill that increases attack speed on foes." Environment ("Battle Cry shrine"), consumables
  ("Blue/Green/Red Rock Candy, Essence of Celerity, and Slice of Pumpkin Pie"), "The Battle Fervor
  blessing". "Monks have no skills that increase or decrease attack speed." Skill list on the page (name:
  stated change) - on allies: "I Will Avenge You!" 25% faster; Aggressive Refrain 25%; Berserker Stance
  33%; Bestial Fury 25%; Burst of Aggression 33%; Call of Haste (pet) 33%; Critical Agility 33%; Drunken
  Master 10...15% / 25...33% if drunk; Dwarven Battle Stance 33% ("No effect unless you have a hammer
  equipped"); Expert's Dexterity 33% (PvP 15%); Feral Aggression (pet) 33%; Flail 33%; Flurry 33%;
  Frenzy 33%; Heart of Fury 25% (and PvP); Heket's Rampage 33%; Lightning Reflexes 33% (and PvP); Never
  Rampage Alone 25%; Onslaught 25% (and PvP); Pious Fury 25% (and PvP); Predatory Bond (pet) 25%; Primal
  Rage 33%; Rampage as One 33%; Rapid Fire 33% "while wielding a bow"; Seven Weapons Stance 33%; Signet of
  Ghostly Might (spirits) 33%; Soldier's Fury 33%; Soldier's Stance 33% (and PvP); Tiger Stance 33%;
  Tiger's Fury 25%; Volfen Bloodlust 33%; Way of the Assassin 5...17...20% "While wielding daggers";
  Weapon of Aggression 25%. On foes: Crippling Anguish 50% slower; Faintheartedness 50% slower; Meekness
  50% slower; Reckless Haste 25% faster; Shadow of Fear 50% slower; Shared Burden 50% slower (PvP 33%); Sum
  of All Fears 33% slower; Teinai's Heat 33% slower (weakened foes); Tryptophan Signet 23...40% slower.
  Miscellaneous: "Tango Down!" +25% attack speed; "There's not enough time!!" 100% faster; Shadowy Soul
  Explosion 25% faster; Spectral Agony 80% slower.
- **Exceptions**: interval values differ from `Weapon.html` for bows (see entry 10).

## 24. Critical hit (weapon-dependent parts)

- **Pages**: `Critical_hit.html`, `Damage_calculation.html`, `Scythe.html`, `Weapon.html`.
- **What it is**: "a successful attack that deals additional damage, by negating 20 points of armor
  rating. In addition, player characters deal maximum damage with their weapons."
- **What it reads**: "The target's level compared to the attacker's level. For martial weapons, the
  attacker's rank in the weapon's attribute. For assassins, their rank in Critical Strikes. Skills and
  active effects can improve or reduce the likelihood. For animal companions, the owner's Beast Mastery
  rank is the only factor. Moving targets always suffer critical hits when attacked from behind by a melee
  weapon."
- **What it changes**: "critical hits by players using weapons always deal maximum damage ... The exact
  formula is: [maximum damage] * 1.414. Scythes do less damage (about [maximum damage] * 1.1 )."
  `Damage_calculation.html`: "hitting as though the target had their armor level reduced by 20, which is
  identical to increasing the Strike Level by 20, or a 41% damage increase." "In rough terms, your chance
  of landing a critical hit against a foe of comparable level with a level 12 weapon mastery is roughly 12%
  - if you're a level 20 character beating up on level 1 targets with a level 12 weapon mastery, your
  critical chance is close to 90%." (The exact chance formula is an image.) Staves and wands: "Extremely
  low critical hit rate" (`Weapon.html`).
- **When / how it ends**: per attack.
- **How it stacks**: "Critical hit chance is additive between skills, but multiplicative between the
  effects of base crit rate, Critical Strikes rank, and the combined effect of skills." Table "Critical
  hit chance in % from Critical Strikes rank, Critical Eye, Way of the Assassin (WotA) and Way of the
  Master (WotM), ignoring base crit rate" (columns as headed on the page: Critical Strikes | Critical Eye *
  Critical Strikes | WotA * Critical Strikes | (Critical Eye + WotA) * Critical Strikes | WotM * Critical
  Strikes | (Critical Eye + WotM) * Critical Strikes), rows as scraped: 0 3 5 8 3 6; 1 5 8 11 6 9; 2 6 10
  15 8 13; 3 8 13 18 11 16; 4 10 16 21 14 19; 5 11 18 25 16 23; 6 13 21 28 19 26; 7 15 24 31 22 29; 8 16
  26 34 24 33; 9 18 29 38 27 36; 10 20 32 41 30 39; 11 21 34 44 32 43; 12 23 37 48 35 46; 13 24 39 51 38
  49; 14 26 42 54 40 52; 15 28 45 58 43 56; 16 29 47 61 46 59; 17 31 50 64 48 62; 18 33 53 67 51 66; 19 34
  55 71 54 69; 20 36 58 74 56 72.
- **Limits**: elevation: "If the elevation bonus is higher than a critical can achieve, then that value
  is used instead." (`Bow.html`).
- **Interactions**: "The Holy Staff offered by the collector Saba Blackstone is the only weapon that
  decreases critical hit chance, by 5%." "Spirit attacks can cause critical hits, but they don't deal
  extra damage." "Critical hits do not target any specific armor piece". "The Armor of Salvation
  consumable provides immunity to 50% of critical hits." Skills that prevent (Stoneflesh Aura, Stone
  Sheath, Armor of Unfeeling, Dulled Weapon) and Balanced Stance ("prevents extra damage from critical
  hits"). Way of the Assassin needs daggers; Way of the Master "While holding a non-dagger weapon".
- **Exceptions**: "Anomaly. Critical hits do not cause Animal companions and minions to hit for maximum
  damage, but they do get the same bonus factor (1.414...)." Scythe factor: 1.09 (`Scythe.html`) vs
  "about 1.1" (`Critical_hit.html`). "Isaiah Cartwright posted an excel formula for base critical hits on
  his talk page" (not in the article text). The table's first column mixes rank and value in the scrape.

## 25. Armor penetration (weapon-borne)

- **Pages**: `Armor_penetration.html`, `Hornbow.html`, `Weapon_bonus.html`.
- **What it is**: "the amount of armor that an attack or spell ignores when calculating damage." Example:
  "25% armor penetration treats a foe with an armor rating of 80 as if it had only 60 armor, i.e. 80 -
  25%*80 . This would cause approximately ~41% more damage".
- **What it reads**: sources on the attack.
- **What it changes**: two kinds. "Base armor penetration is the non-stackable, fixed amount ... If there
  is more than one source, only the highest value is used." Base table: Strength 1% per rank "When using
  attack skills"; Air Magic spells 25%; Penetrating Blow, Penetrating Chop 20%; Penetrating Attack,
  Sundering Attack 10%; Cruel Was Daoshen 10%; Destructive Was Glaive 20% (PvP 10%); Sundering Weapon 10%;
  Spear of Lightning 25%. "Bonus armor penetration is an additional amount of armor penetration ...
  These do stack (adding them together) and add to the largest base armor penetration." Bonus sources:
  "Sundering weapon upgrades have a 10-20% chance to give attacks an additional 20% AP. Hornbows have an
  additional 10% AP on their attacks. Judge's Insight gives an additional 20% to attacks. The blessing
  Warrior's Might grants an additional 10% AP to attacks."
- **When / how it ends**: per attack while the bow is held.
- **How it stacks**: as quoted.
- **Limits**: the page does not give a cap.
- **Interactions**: "The armor provided by "I Am Unstoppable!", Illusionary Weaponry and Mantra of
  Signets is not reduced by armor penetration: it is only applied at the end of the armor calculation."
- **Exceptions**: "Anomaly. Armor Penetration does not simply subtract the listed percentage of armor,
  sometimes it subtracts slightly more. The exact mechanics are unknown."

## 26. Weapon range and projectile

- **Pages**: `Range.html`, `Projectile.html`, `Danger_Zone.html`, the weapon pages.
- **What it is**: the distance at which a weapon's attack can be made; for ranged weapons, a projectile.
- **What it reads**: weapon type; height difference (bows and spears only).
- **What it changes**: "Touch range and melee range: At 144 gwinches ... Both melee attacks and touch
  skills require the user to be right next to their target." "Casting range for most targeted skills is
  1248 gwinches ... It is also the range of all caster weapons (i.e. staffs and wands)." Projectile range:
  "Shortbows and spears can reach 1004 gwinches, very slightly smaller than the Danger Zone ... Hornbows
  and recurve Bows reach 1273 gwinches, approximately 1.25 times the radius of the Danger Zone. Flatbows and
  longbows have a range of 1498 gwinches, about 1.5 times the Danger Zone. Attack spirits also use this
  range. ... The range of Bone Fiends is half the range of a longbow. Staffs, Wands, and projectile spells
  use spell range instead; they are not affected by height. Certain creatures have weapons that have a
  larger-than-normal range, e.g. Siege Turtles and Urgoz." "Projectile range is a targeting range that
  depends on the weapon used and is affected by height: the range increases when the target is below the
  attacker and decreases when it is above." Half range: "For ranged attack skills, this means half
  projectile range, which still depends on the range of the weapon used". `Projectile.html`: "A projectile
  requires a clear line of sight; however, it does not require a clear flight path. A projectile's
  trajectory is calculated based on the location and velocity of the target at the time of fire,
  automatically "leading" targets. Projectiles can be dodged by changing speed or direction after they are
  fired. Some projectiles have a higher flight speed than others ... All projectile weapons have unlimited
  ammunition. Bows and spears have increased range and damage when used against lower-elevated targets and
  decreased range and damage when used against higher-elevated targets. When a skill refers to blocking
  projectiles, projectile spells (such as Disrupting Dagger) are not blocked; only arrow, spear, staff,
  and wand projectiles are." Danger Zone: "the "aggro bubble" ... it can be used to estimate bow, spear,
  wand, and shout ranges."
- **When / how it ends**: while held.
- **How it stacks**: the page does not say.
- **Limits**: as quoted.
- **Interactions**: "If the target is out of range when activating a skill, your character will path
  toward the target". Flight time and arc per weapon: entries 1, 9, 10, 11, 12.
- **Exceptions**: range figures across pages: `Weapon.html` (Flat/Long 1.35, Horn/Recurve 1.20, Short
  1.00, Spear 1.00, Staff/Wand 1.20 Danger Zone radii), `Bow.html` (1.48, 1.2, 1.0), `Range.html`
  (1498, 1273, 1004 gwinches; 1248 for caster weapons). "In-game units of distance are internally measured
  in inches [ citation needed ]".

## 27. Wanding (attacking with a caster weapon)

- **Pages**: `Wanding.html`.
- **What it is**: "attacking a foe with a wand or staff, usually on auto attack. Since wands and staffs
  have extremely low DPS ... wanding is not often a primary form of attack."
- **What it reads / changes**: the page lists uses; mechanics stated: "A hit to target foe will stop that
  foe's natural health regeneration." Uses include triggering "an elemental on-hit effect like Spinal
  Shivers or Mark of Rodgort", stripping "a hit-negating effect like Reversal of Fortune", interrupting "an
  easily interruptible skill or a dazed foe", a melee character building "adrenaline while at range".
- **When / how it ends**: the page does not say.
- **How it stacks / limits**: the page does not say.
- **Interactions**: as listed.
- **Exceptions**: none stated.

## 28. Damage per second (measure)

- **Pages**: `Damage_per_second.html`, `Weapon.html` (DPS table, entry 1).
- **What it is**: "a measure of damage dealt averaged over one second."
- **What it reads**: "attack speed and mean damage per attack."
- **What it changes**: nothing on the body; formula example: "15 (minimum damage) + 22 (maximum damage) =
  37. 37/2 = 18.5 average damage ... 18.5 (damage)/1.3 (seconds) = 13.875 damage/second". (The general
  formula is an image.)
- **When / how it ends / stacks / limits**: not applicable; the page does not say.
- **Interactions**: "the Master of Damage" in the Isle of the Nameless reports DPS.
- **Exceptions**: the example uses 1.3 s for a sword; `Attack_speed.html` gives 1.33.

## 29. Collector weapon

- **Pages**: `Collector_weapon.html`, `Item_rarity.html`.
- **What it is**: "those that can be obtained from collectors in exchange for trophies ... they are
  usually perfect".
- **What it reads**: nothing on the body.
- **What it changes**: as any weapon of its stats. "Some collector weapons come with upgrade components by
  default ... Elonian collector weapons are notable in that they can also be upgraded with inscriptions.
  Default upgrade components and those that have been applied to a collector weapon can be salvaged from
  it. Collector weapons cannot be salvaged for crafting materials." "Most collector weapons cannot be
  dyed". `Item_rarity.html`: "Most crafted weapons and collector's items ... are blue ... these items can,
  and often do, have bonuses with the highest possible variable."
- **When / how it ends / stacks / limits**: the page does not say.
- **Interactions**: requirement rules for non-random off-hands apply (entries 13, 14: collector shields
  and foci are "non-random").
- **Exceptions**: none stated.

## 30. Unique item (green item)

- **Pages**: `Green_item.html` (= `Unique_item.html`), `Item_rarity.html`, `Weapon_mod.html`.
- **What it is**: "an item considered special and difficult to obtain. Most uniques are weapons, shields,
  or focus items, usually named after and dropped by a specific boss."
- **What it reads**: nothing beyond any item's rules.
- **What it changes**: "Unique weapons and focus items have the maximum possible values for their bonuses
  (except the Ogre-Slaying Knife and those from Shing Jea Island and Istan). They can be customized and
  identified, but neither upgraded nor salvaged (except Keiran's Bow) nor dyed (except the Straw Effigy,
  Torivos' Rage, and Traveler's Bo Staff)." `Item_rarity.html`: "Generally have an attribute requirement
  of 9 and the maximum number of bonuses, each of which has the maximum value. The only exceptions are
  unique items obtained on Shing Jea Island and Istan, the Ogre-Slaying Knife, Shiro's Sword and Shiro's
  Blades."
- **When / how it ends / stacks**: the page does not say.
- **Limits**: "Most of them, including all dropped items, have a merchant value of 35 before
  identification".
- **Interactions**: off-hand requirement unmet: "Unique shields" grant +8 (entry 14); unique focus +6 or
  +3 by source (entry 13).
- **Exceptions**: the two pages differ on which items can be dyed (Torivos' Rage named only on
  `Green_item.html`). "Low requirement unique items - Unique items with non-max stats".

## 31. Item rarity (what it changes in a body)

- **Pages**: `Item_rarity.html` (= `Rarity.html`).
- **What it is**: "a characteristic of an item that suggests its value, potential power, and drop-rate
  frequency".
- **What it reads**: nothing on the body.
- **What it changes in a body**: nothing directly; it bounds the item's own values. Weapons and offhand
  items: Common - "No bonuses or inscription slots. If a white item has an upgrade component applied to it,
  the item will become blue."; Magical - "Initially has at least one bonus. On items obtained as loot, all
  variable bonuses have values within the lower half of the variable's range."; Uncommon - "Values for
  variable bonuses are within the second highest quarter of their range, rounded up"; Rare - "Values for
  variable bonuses are within the top quarter of their range, rounded up ... Vampiric and Zealous prefix
  upgrades and the +5 Energy inherent bonuses are typically only available on gold items."; Unique - entry
  30; PvP - "Generally red items have inscription slots, max stats and attribute requirements of 9." "Once
  crafted, they are automatically customized and their modifications are fixed."
- **When / how it ends / stacks**: not applicable.
- **Limits**: as quoted (rounding: "rounded up").
- **Interactions**: "Item rarity does not, by itself, determine an item's merchant or trade value."
- **Exceptions**: "Technically speaking, both common and magical items are considered the same rarity
  'class'. The font color will merely change from white to blue if a bonus is active." "uncommon and rare
  items will retain their font color even if no bonuses are left once all upgrades are removed."

## 32. Perfect ("max") item

- **Pages**: `Max.html` (= `Perfect.html`).
- **What it is**: "Perfect is an unofficial term used to describe items with the maximum possible stats,
  specifically: Weapons: Maximum damage and an attribute requirement of no more than 9. In the case of a
  weapon that does not have an inscription slot (uninscribable or "old school"), they must have an
  inherent modifier with the maximum value as well."
- **What it reads / changes**: no body effect of its own. Perfect values: Melee - Axe 6-28, Daggers
  7-17, Hammer 19-35, Scythe 9-41, Sword 15-22; Ranged - Bow 15-28, Spear 14-27, Staff "11-22, HSR 20%,
  Energy +10", Wand 11-22; Off-hand - Focus item "Energy +12", Shield "16 armor rating". (Upgrade and
  inscription perfect values on the same page: prefixes Furious 10%, Sundering 20%, Adept 20%, Defensive
  5, Hale 30, Insightful 5, Swift 10%, Vampiric "5 (on Hammer, Bow, and Scythe) 3 (on Axe, Sword, Dagger, &
  Spear)", Zealous 1; suffixes of Defense 5, of Shelter 7, of Warding 7, of Enchanting 20%, of Swiftness
  10%, of Aptitude 20%, of Fortitude 30, of Devotion 45, of Endurance 45, of Valor 60, of <Attribute> 20%,
  of Mastery 20%, of Quickening 10%, of <Creature Type> slaying 20%, of Memory 20%, of the (Profession) 5;
  inscriptions "Strength and Honor" 15%, "Guided by Fate" 15%, "Dance with Death" 15%, "To the Pain!" 15%,
  "Brawn over Brains" 15%, "Too Much Information" 15%, "Vengeance is Mine" 20%, "Don't Fear the Reaper"
  20%, "Don't Think Twice" 10%, "I Have the Power" 5, "Let the Memory Live Again" 10%, "Aptitude not
  Attitude" 20%, "Seize the Day" 15, "Hale and Hearty" 5, "Have Faith" 5, "Don't Call it a Comeback!" 7,
  "I am Sorrow" 7, "Serenity Now" 10%, "Forget Me Not" 20%, "Live for Today" 15, "Faith is My Shield" 5,
  "Ignorance is Bliss" 5, "Life is Pain" 5, "Man for All Seasons" 5, "Survival of the Fittest" 5, "Might
  Makes Right" 5, "Knowing is Half the Battle" 5, "Down But Not Out" 10, "Hail to the King" 5, "Be Just and
  Fear Not" 10, "Luck of the Draw" 20%, "Sheltered by Faith" 2, "Nothing to Fear" 3, "Run For Your Life!"
  2, "Master of My Domain!" 20%, "Not the Face!" 10, "Leaf on the Wind" 10, "Like a Rolling Stone" 10,
  "Riders on the Storm" 10, "Sleep Now in the Fire" 10, "Through Thick and Thin" 10, "The Riddle of Steel"
  10, "Swift as the Wind" 20%, "Fear Cuts Deeper" 20%, "Strength of Body" 20%, "Cast Out the Unclean" 20%,
  "Pure of Heart" 20%, "Soundness of Mind" 20%, "I Can See Clearly Now" 20%, "Only the Strong Survive"
  20%. These belong to the upgrades group; listed here because the page is in this group's list.)
  Armor perfect ratings on the same page: 80 (Warrior, Paragon), 70 (Ranger, Assassin, Dervish), 60
  (Monk, Necromancer, Mesmer, Elementalist, Ritualist).
- **When / how it ends / stacks**: not applicable.
- **Limits**: "Perfect weapons generally require a rank of 9 or higher of the appropriate attribute to be
  considered perfect, with 9 being considered "perfect" as a requirement."
- **Interactions**: requirement table (entry 15).
- **Exceptions**: none further.

## 33. PvP reward weapon

- **Pages**: `PvP_reward.html`, `Item_rarity.html`, `Attribute_requirement.html`.
- **What it is**: "weapons, armor and items purchased from the NPC Tolkano in exchange for tournament
  reward points and Zaishen Coins. PvP reward items display as red "rarity"".
- **What it reads / changes**: "The new item (whether armor or weapon) will replace the current item,
  after confirmation, and have identical stats." "The new item will retain the same attribute or bow class
  as the previous weapon, regardless of the attributes or bow class of the PvE versions, as long as the
  weapon's type remains the same." "PvP Equipment always comes with an attribute requirement of 9."
  Customization (entry 18) updates to the current PvP character for PvP heroes.
- **When / how it ends / stacks / limits**: "Basic Weapon is 6 Tournament Reward Points or 4 Silver
  Zaishen Coins" (cost; no body effect). The rest of the page (skins per tier) was skimmed, not
  transcribed: it lists skins only.
- **Interactions**: "Anomaly. The skins of bonus weapons, even by a PvE character, can be changed via the
  PvP reward dialogue."
- **Exceptions**: as above.

## 34. Bonus item

- **Pages**: `Bonus_item.html`.
- **What it is**: "a special item or weapon that is included in special Guild Wars editions."
- **What it changes**: "Bonus items are always customized to the currently logged-on character; they can
  be used by that character or any of their heroes." "Most bonus items can be upgraded with a prefix or a
  suffix unless the item already has that type of upgrade." "cannot be salvaged ... cannot be sold to a
  merchant nor traded." Requirement unmet: focus +3 (`Attribute_requirement.html`: "bonus item").
- **When / how it ends / stacks / limits**: the page does not say.
- **Interactions**: "Items created through the use of the /bonus command are considered PvP items by
  Tolkano".
- **Exceptions**: the list of bonus items (names only) was read and not transcribed (no stats on the
  page).

## 35. Item's attribute (headgear modifier)

- **Pages**: `Item's_Attribute.html` (stub).
- **What it is**: "Certain headgear is available with the inherent effect < item's attribute > +1 , with
  the attribute for the bonus determined by the rune you apply. For example, adding a Rune of Superior
  Divine Favor would result in a total bonus of +4 to Divine Favor: +3 from the rune and +1 from the
  modifier."
- **What it reads**: the rune on the headgear.
- **What it changes**: +1 to that attribute.
- **When / how it ends**: worn.
- **How it stacks**: with the rune ("+3 from the rune and +1 from the modifier").
- **Limits**: the page does not say.
- **Interactions**: "Despite the use of the word item in the description, the bonus is independent from
  the currently equipped weapon." "This modifier is only available for hero, common armor headgear, and
  the profession-specific headgear offered by Professor Yakkington".
- **Exceptions**: "at that time, the bonus could depend on the equipped weapon and heroes could not
  receive the benefit of the mod for an item dependent on an attribute from a secondary profession. When
  the system was overhauled, the wording was not updated". (Armor, not a weapon; listed because the brief
  names the page.) The weapon sense of "item's attribute" (e.g. "Halves casting time of spells of item's
  attribute") means the weapon's linked attribute (`Weapon_bonus.html` rows); the stub page does not
  define it.

---

# Part 2 - in the model's terms

Terms are from `config/flavors/Vanilla/World/skills/terms.json` (fields `kind`, `aim`, `rule`, `when`,
`if`, `do`, `to`, `applies_to`, `lasting_kind`, `change`, `ends`), each looked up there. None of the
fields has a term for "while this item is equipped" or "when the item is taken off or swapped": `when:
while_equipped` is defined as "the effect holds while the skill is on the skill bar", which is a
different thing. So every flat line below carries `no term: "while equipped" / "unequipped or weapon
set swapped"` for its start and end.

| # | Entry | Route | Terms |
|---|---|---|---|
| 1 | Weapon (item class) | flat | `change: damage_dealt` (base range), `change: damage_type`, `change: attack_speed`, `change: attack_range`, `change: projectile_flight`; `no term: "one-handed / two-handed / off-hand slot"`; `no term: "while equipped"` |
| 2 | Martial weapon | none of the three | a category word, not a value on the body; `rule: weapon_requirement` (`weapon: any / axe ...`) is the term that reads it |
| 3 | Spellcasting weapon | none of the three | a category and set advice; its numbers belong to entries 11-14; `no term: "spellcasting weapon"` as a category (`weapon_requirement` parameter "bows, spears and casting weapons" only) |
| 4 | Axe | flat | `change: damage_dealt` (6-28), `change: damage_type` (slashing), `change: attack_speed` (1.33); `if: attribute_rank` (Axe Mastery vs requirement); `if: wielding_weapon` (axe) is how skills read it |
| 5 | Sword | flat | as Axe (15-22, slashing, 1.33); `if: wielding_weapon` (sword) |
| 6 | Hammer | flat | as Axe (19-35, blunt, 1.75); `if: wielding_weapon` (hammer) |
| 7 | Daggers | flat | as Axe (7-17, piercing or slashing, 1.33); `change: double_strike` (inherent 2%; +2% per Dagger Mastery rank); `if: wielding_weapon` (daggers) |
| 8 | Scythe | flat | as Axe (9-41, slashing, 1.5); `change: attack_area` ("target and nearby foes": up to 2 adjacent); `no term: "critical hit factor 1.09 instead of 1.41"`; `if: wielding_weapon` (scythe) |
| 9 | Spear | flat | as Axe (14-27, piercing, 1.5); `change: attack_range`, `change: projectile_flight` (0.60 s, arc); `if: wielding_weapon` (spear) |
| 10 | Bow and bow types | flat | `change: damage_dealt` (15-28), `change: damage_type` (piercing), `change: attack_speed` (per type), `change: attack_range` (per type), `change: projectile_flight` (flight time, arc), `change: armor_penetration` (Hornbow 10%); `no term: "elevation changes range and damage"` |
| 11 | Staff | flat for damage, energy, range; clause for HSR | flat: `change: damage_dealt` (11-22), `change: damage_type` (by linked attribute), `change: maximum_energy` ("Energy +3...10"), `change: attack_speed` (1.75), `change: attack_range`, `change: critical_hits` ("Extremely low critical hit rate"); clause: `when: casts_spell` + `if: chance` ("Chance: 10...20%") + `change: recharge` ("Halves skill recharge of spells"); `no term: "damage scales with character level, not attribute"` |
| 12 | Wand | flat | `change: damage_dealt`, `change: damage_type` (by linked attribute), `change: attack_speed`, `change: attack_range`, `change: projectile_flight`, `change: critical_hits` (low); same `no term` as staff for level scaling |
| 13 | Focus item | flat | `change: maximum_energy` (up to 12; 6 or 3 if unmet); `if: attribute_rank` (requirement); `no term: "random drop vs non-random source"` |
| 14 | Shield | flat | `change: armor` (up to 16; 8, 5 or 6 if unmet; parameter "part: base armor of shields" exists); `if: attribute_rank`; `no term: "random drop vs non-random source"` |
| 15 | Attribute requirement | flat (a condition on the item's flat values) | `if: attribute_rank` (rank vs requirement); `change: damage_dealt` ("1/3 of its stated damage"), `change: armor`, `change: maximum_energy` for the unmet values; `no term: "item requirement"` as a number on the item |
| 16 | Weapon damage scaling | none of the three | the damage calculation itself (strike level, threshold 12, level scaling for caster weapons, hit location, height) is a combat rule, not an item modifier; `do: deal_damage`; `change: attribute_used` (which attribute an attack uses); `no term: "strike level"`, `no term: "attribute threshold above rank 12"`, `no term: "hit location"`, `no term: "height advantage"` |
| 17 | Weapon damage type | flat (base and model); lasting (elemental prefix) | flat: `change: damage_type` (`which: attacks`); lasting (Ebon/Fiery/Icy/Shocking prefix, an upgrade): `lasting_kind: no term ("item upgrade")` + `change: damage_type`; skills read it by `if: wielding_weapon` (fire, cold, lightning, earth) and `applies_to: damage` (type) |
| 18 | Customized weapon | flat | `change: damage_dealt` (+20% base damage); `no term: "customized for a character"` (who may equip) |
| 19 | Inherent modifier | lasting | same changes as the inscription it equals (`change: damage_dealt`, `change: energy_regeneration`, `change: health_regeneration`, `change: armor`, `change: attribute_ranks`, ...) with `if:` terms (`health_threshold`, `is_enchanted`, `is_hexed`, `under_other_effect` stance, `creature_type`); chance ones are clauses (`when: uses_skill` + `if: chance`); `no term: "cannot be removed or salvaged"`, `no term: "counts as bonus armor (capped at 25), not core armor"`; `lasting_kind: no term ("item upgrade")` |
| 20 | Upgrade slots / inscribable | none of the three | a property of the item that decides which upgrades it can hold, not a value on the body; `no term: "upgrade slot"` |
| 21 | Weapon set | none of the three | an inventory arrangement of up to four item pairs; it decides which flat and lasting item effects are on the body; `no term: "weapon set"` |
| 22 | Weapon swap | none of the three | an action that removes one set's item effects and applies another's; `no term: "swap weapon set"` (queued like any action); its consequence for hexes is read by `ends: energy_reaches_zero` / `when: energy_reaches_zero` |
| 23 | Attack speed (interval) | flat (the weapon's interval) | `change: attack_speed` (the weapon's base interval and IAS/DAS); `no term: "IAS cap +33%, DAS cap -50%"` |
| 24 | Critical hit (weapon parts) | none of the three (rule); flat for the item numbers | rule: `do: critical_hit`, `if: attack_hit` (critical), `when: critical_hit`; flat: `change: critical_hits` (staff/wand low rate; Saba Blackstone Holy Staff -5%); `no term: "critical damage = maximum damage * 1.414 (scythe 1.09)"` |
| 25 | Armor penetration (weapon-borne) | flat (Hornbow); clause (Sundering, a chance upgrade) | flat: `change: armor_penetration` (10%); clause: `when: no term ("each attack")` + `if: chance` + `do: armor_penetration`; `no term: "base vs bonus armor penetration (bonus stacks, base takes the highest)"` |
| 26 | Weapon range and projectile | flat | `change: attack_range` (144 / 1004 / 1248 / 1273 / 1498 gwinches), `change: projectile_flight`; `rule: range` ("melee even with a ranged weapon" is a skill rule); `no term: "elevation changes range"`, `no term: "projectiles lead the target, can be dodged"` |
| 27 | Wanding | none of the three | an attack with a caster weapon, no item modifier; `kind: no term ("auto attack")`; "stops natural health regeneration" is `no term` |
| 28 | Damage per second | none of the three | a derived measure, nothing on the body |
| 29 | Collector weapon | none of the three | a source of items; its numbers are the item's (flat) |
| 30 | Unique item | none of the three | a class of item (fixed, maximum bonuses, not upgradable); its numbers are flat or lasting as for any item |
| 31 | Item rarity | none of the three | decides the range an item's values were rolled in, not a value on the body |
| 32 | Perfect / max | none of the three | an unofficial label for maximum values; the values are flat |
| 33 | PvP reward weapon | none of the three | a source; requirement 9, customized; values are flat |
| 34 | Bonus item | none of the three | a source; customized; values are flat |
| 35 | Item's attribute (headgear) | lasting | `change: attribute_ranks` (+1 to the rune's attribute); `lasting_kind: no term ("item modifier")` |

Count by route (a line with two routes counted under each): flat 19 (1, 4-15, 17, 18, 23, 24 item numbers,
25 Hornbow, 26; with 11 also clause), lasting 3 (17 prefix, 19, 35), clause 3 (11 HSR chance, 19 chance
mods, 25 Sundering), none of the three 15 (2, 3, 16, 20, 21, 22, 24 rule, 27, 28, 29, 30, 31, 32, 33, 34).

`no term` phrases used: "while equipped"; "unequipped or weapon set swapped"; "one-handed / two-handed /
off-hand slot"; "spellcasting weapon" (category); "critical hit factor 1.09 instead of 1.41"; "elevation
changes range and damage"; "damage scales with character level, not attribute"; "random drop vs
non-random source"; "item requirement"; "strike level"; "attribute threshold above rank 12"; "hit
location"; "height advantage"; "item upgrade" (lasting_kind); "customized for a character"; "cannot be
removed or salvaged"; "counts as bonus armor (capped at 25), not core armor"; "upgrade slot"; "weapon
set"; "swap weapon set"; "IAS cap +33%, DAS cap -50%"; "critical damage = maximum damage * 1.414 (scythe
1.09)"; "each attack" (when, for an on-attack chance); "base vs bonus armor penetration"; "projectiles
lead the target, can be dodged"; "auto attack"; "stops natural health regeneration"; "item modifier"
(lasting_kind).

---

# Cross-cutting rules met

- **Requirement touches base stats only.** "bonuses from upgrade components and inherent modifiers are
  not affected by requirements" (`Attribute_requirement.html`); "Shield mods always take effect, whether
  or not the wielder meets the shield's requirement" (`Shield.html`); but "Aptitude not Attitude", "Forget
  Me Not", and "Master of My Domain" "are affected by the requirement of the weapon it is on". Unmet
  weapon: "1/3 of its stated damage" / "approximately two-thirds" reduction; unmet shield: 8, 5 or (one
  shield) 6 AR; unmet focus: 6 or 3 energy. The requirement is re-checked against the current rank
  (Weakness, Atrophy, Wail of Doom).
- **What a requirement gates differs by item** (`Spellcasting_weapon.html`): wand, staff and martial
  weapon - damage only; focus - energy; shield - armor rating.
- **Base damage multipliers**: "Weapon customization increases Base Damage by 20%, or a 1.20 multiplier.
  Base Damage can further be increased by one of the following inscription bonuses" (one of the
  "+X% damage" inscriptions or inherent Zealous/Vampiric strength); "of slaying" suffixes "further
  increase Base Damage by +10-20% vs. a specific creature type" on axes, bows, hammers, swords and staves.
  "General damage modifiers ... are taken into account at the end of damage calculation for each packet of
  damage." The multiplication formula itself is an image not in the scrape.
- **Armor from equipment**: inscriptions count as core armor; inherent armor counts as bonus armor,
  "capped at 25" (`Inherent_mod.html`). Shield base AR is core armor in the quoted example (Damage
  calculation "16 AL shield").
- **Armor penetration**: base AP takes the highest one source; bonus AP (Hornbow 10%, Sundering 20% on a
  10-20% chance) adds and is added to the base (`Armor_penetration.html`).
- **Attack interval**: IAS/DAS change the duration of each attack; capped at +33% / -50%
  (`Attack_speed.html`).
- **Critical hit**: maximum weapon damage times 1.414 (scythe 1.09 / "about 1.1"); chance additive
  between skills, multiplicative between base rate, Critical Strikes and skills (`Critical_hit.html`).
- **Height**: ranged weapon damage up to 200% from above; range longer from above (bows, spears only);
  staves, wands and spells not affected in range (`Bow.html`, `Range.html`, `Damage_calculation.html`).
- **Damage type of a weapon**: base by weapon type; overridden by model (irregular weapons), by linked
  attribute (staves, wands) or by an elemental prefix (replaces the physical type, "In place of"); weapons
  with an inherent elemental hilt refuse prefixes.
- **Weapon set swap**: up to 4 sets (F1-F4); a swap is queued like any action; all equipped-item values
  change with it; used to hide energy (energy so hidden "cannot be destroyed"), to swap armor/health, to
  cast enchantments with an of Enchanting set (`Weapon_swap.html`, `Weapon_set.html`).
- **Rounding**: requirement table and item values are integers; rarity rolls "rounded up"; DPS table
  "rounded to the nearest hundredth, .5 is rounded up". Rounding of dealt weapon damage: the pages read do
  not say.
- **Disagreements between pages, recorded as found**: bow attack intervals (2.0/2.4/2.7 vs
  2.025/2.475/2.7); bow ranges (1.35/1.20 vs 1.48/1.2 Danger Zone radii vs 1498/1273/1004 gwinches);
  spear arc (Low vs Medium); staff energy (+3...10 vs +5...10); dagger inherent 2% double strike at rank 0
  (yes on `Dagger.html`, 0% on `Dagger_Mastery.html`); scythe critical factor (1.09 vs about 1.1); unmet
  focus energy by source (`Focus_item.html` vs `Attribute_requirement.html`); unique dye exceptions.

# Pages met and not read

Weapon upgrade and inscription pages (the upgrades group): `Inscription`, `Inscriptions`,
`Off-hand_inscriptions`, `List_of_weapon_upgrades`, `Upgrade_component`, `Weapon_upgrade`, `Axe_Haft`,
`Sword_Hilt`, `Prefix`, `Furious`, `Sundering`, `Vampiric`, `Zealous`, `of_Enchanting`, the "of slaying"
suffix pages, `20/20`, `40/20/20`, `40/40`, `60/60`, `HSR`, `HCT`, `Bundles`. Armor and calculation:
`Armor_calculation`, `Armor_rating`, `Max_armor`, `Armor-ignoring_damage`, `Damage_rating`,
`Critical_Hit_Probability`. Attributes: `Strength`, `Critical_Strikes`, `Expertise`, the weapon
Mastery attribute pages other than Dagger Mastery. Skills named as weapon-linked (Locust's Fury, Way of the
Assassin, Way of the Master, Read the Wind, Favorable Winds, Deft Strike, Conjure Flame/Frost/Lightning,
Stone Striker, Avatar of Grenth, Dwarven Battle Stance, Hundred Blades, ...). Damage subtype pages:
`Blunt_damage`, `Piercing_damage`, `Slashing_damage`, `Cold_damage`, `Earth_damage`, `Fire_damage`,
`Lightning_damage`, `Chaos_damage`, `Dark_damage`, `Holy_damage`, `Shadow_damage`. Item and source
pages: `Weaponsmith`, `Collector`, `Collector_item`, `Hall_of_Monuments`, `PvP_Equipment`,
`Equipment_Pack`, `Salvage`, `Dye`, `Identification`, `Purple_Weapon`, `Old_school`, the unique-item
lists by campaign, profession and weapon type, the galleries, `Longtooth's_Shield`, `Censor's_Icon`,
`Chimeric_Prism`, `Canthan_Targe`, `Runic_Shield`, `Hornbow_(weapon)` and the other "(weapon)" pages,
`Flatbow_(wooden)`, `Flatbow_(feathered)`, `Off-hand_attack`, `Melee_attack`, `Ranged_attack`,
`Physical_attack`, `Aggro`, `Area_of_effect`, `Master_of_Damage`, `Isle_of_the_Nameless`, `Team_roles`.
`Melee_range.html` was fetched; it is a redirect into `Range.html` and its text was not used separately.
The PvP reward skin tables and the bonus item name lists were skimmed, not transcribed (no stats).

# Pages asked for that could not be found as named

- `Weapon_sets`: no file; `Weapon_set.html` read.
- `Attack_interval`: no file; the interval is on `Attack_speed.html` (read).
- `Weapon_damage`, `Damage_range`: no files under these names (searched `Weapon_damage*`, `Damage_range*`,
  `Base_damage`, `Max_damage`); weapon damage ranges are on the weapon pages, `Attribute_requirement.html`
  and `Max.html`, and the calculation on `Damage_calculation.html` (all read).
- `Inherent_modifier`: found, identical to `Inherent_mod.html`.
- `Recurve_bow`: found as `Recurve_Bow.html`.
- `Spellcasting_weapon`: found; same text as `Caster_weapon.html`.
- "the page on how damage type of a weapon is set": no single page; searched `Damage_type*`,
  `Weapon_damage_type`, `Elemental_(mod|upgrade|prefix|weapon)`; read `Damage_type.html` and the four
  elemental prefix pages `Fiery`, `Ebon`, `Icy`, `Shocking`, which state it.
- Formula images of `Damage_calculation.html` (`Damage calculation formula*.png`): not in the scrape
  (searched the path list for `Damage_calculation` and `formula`).
