# The census mapped onto the reference's mechanics model

This file describes. It does not design. Every census group (`docs/evidence/skill-census/merged/<field>.json`)
is set against the element of AzerothCore's model that expresses it. The element is found in the five
reports `reference-1.md` to `reference-5.md`. The game's facts are cited from
`docs/port/29-mechanics-inventory.md`. Each group's entry is in `mapping.json`.

## Totals

There are 540 groups in 12 fields, and every one has an entry.

| fit | groups | meaning |
|---|---|---|
| same | 106 | the element expresses the group as it is |
| close | 183 | the element expresses it, with a stated difference |
| partial | 156 | an element covers part of it, or approximates it |
| none | 95 | no element expresses it |

The same counts by field:

| field | same | close | partial | none |
|---|---|---|---|---|
| do (122) | 17 | 55 | 31 | 19 |
| when (66) | 11 | 20 | 18 | 17 |
| if (54) | 5 | 20 | 19 | 10 |
| to (34) | 14 | 11 | 7 | 2 |
| ends (24) | 9 | 7 | 4 | 4 |
| change (68) | 17 | 18 | 21 | 12 |
| lasting_kind (37) | 8 | 10 | 12 | 7 |
| kind (41) | 1 | 13 | 21 | 6 |
| targets (18) | 13 | 3 | 0 | 2 |
| self_rule (43) | 5 | 16 | 13 | 9 |
| applies_to (20) | 3 | 7 | 7 | 3 |
| applies_when (13) | 3 | 3 | 3 | 4 |

Seven of the 95 `none` groups are `unstated`: the source does not say what the skill does.

**The two census files disagree, and that is left as found.** The merged files hold 540 groups.
`group-counts.json` holds 526. There are 14 groups only in the merged files:

- `if`: drunk, skill_used_during_effect, character_sex, gains_adrenaline.
- `applies_to`: attributes, combat_xp, projectiles, healing, items, creatures, health_sacrifice,
  bounties_and_blessings, adrenaline_gain, speed_boosts.

`skills-normalized.json` uses none of these 14. Many skill counts also differ between the two files:

- `do:deal_damage` is 1010 merged and 877 counted.
- `when:on_use` is 2955 merged and 2040 counted.
- `if:game_mode` is 321 merged and 77 counted.

`mapping.json` takes `skills` from `group-counts.json` where the group is there. For the 14 groups it takes the
merged count, and marks the entry in `difference`. Each game_only theme's `skills` is the number of
distinct skills in `skills-normalized.json` that use any of its groups.

## The reference's structure, in a few lines

- **Definition.** A spell's definition is `SpellInfo` (reference-1.md:24-77). It has three `SpellEffectInfo` (reference-1.md:79-104). Each one carries:
  - an `Effect`, out of 165 (reference-3.md:139-320), or an `ApplyAuraName`, out of 317 aura types (reference-4.md:183-509);
  - its values: BasePoints, DieSides, Amplitude and MiscValue;
  - a Mechanic;
  - two implicit targets, out of 105 (reference-1.md:1015-1123);
  - a class mask, which addresses other spells.
- **Rules on the spell.** Attributes (reference-1.md:251-545) and side tables decide most rules: spell_proc, spell_group, spell_area and linked spells.
- **Casting.** A cast is a `Spell` (reference-2.md:16). Its path is: check (reference-2.md:710-763), pay power (reference-2.md:775-784), cast, travel, and hit in four phases (reference-3.md:322-333).
- **Lasting effects.** A lasting effect is an `Aura`, which has duration, stacks, charges and three `AuraEffect` (reference-4.md:47-97). The aura is applied to a target by an `AuraApplication` (reference-4.md:28-45).
- **Rules on auras.** Stacking (reference-4.md:855-897), dispel (reference-3.md:584-621) and procs (reference-4.md:812-837) are rules over auras.
- **The body.** A body is a `Unit` (reference-5.md:18-117). It holds:
  - health and one power per type;
  - stats;
  - `UnitMods`, combined as `((base+BASE_VALUE)*BASE_PCT+TOTAL_VALUE)*TOTAL_PCT` (reference-5.md:1011-1025);
  - `m_modAuras[type]`, which code reads when it needs the value, and combines by sum, product or max (reference-5.md:1027-1038).

## What carries over whole (same)

- **Targeting.**
  - The definition's target flags and implicit targets cover 13 of the 18 `targets` groups, and 14 of the 34 `to` groups. Examples: self, target foe or ally, location, corpse, pet, named creature (reference-1.md:1015-1123, 1408-1437).
  - `SPELL_ATTR1_EXCLUDE_CASTER` is "other ally" (reference-1.md, SharedDefines.h:426).
- **Ends.**
  - Duration is AURA_REMOVE_BY_EXPIRE (reference-4.md:899-908).
  - Charges are m_procCharges (reference-4.md:910-917).
  - Death is AURA_REMOVE_BY_DEATH.
  - Leaving an area aura's radius is the 500 ms target refresh (reference-4.md, SpellAuras.cpp:750-752).
  - Zoning is AURA_INTERRUPT_FLAG_CHANGE_MAP.
  - A body that cannot pay a per-second cost is the power-drain removal (SpellAuras.cpp:855-871).
- **Plain changes on a body.** Maximum health and energy, damage dealt and taken, healing done and received, immunity, targetability, root, faction, visibility, energy cost and resurrection prevention. Each has an aura type whose meaning matches (reference-4.md:183-509).
- **Triggers.** Kill, death, being struck, critical hit, taking damage, dealing damage and a projectile's arrival have proc flags or hit masks (reference-1.md:1602-1713).
- **Discrete effects.**
  - The extra attack is ADD_EXTRA_ATTACKS.
  - Instant death is INSTAKILL.
  - Trigger skill is TRIGGER_SPELL and FORCE_CAST.
  - Energy steal is POWER_DRAIN.
  - Teleport is TELEPORT_UNITS.
  - Unblockable and cannot-miss are attributes.
  - Range is SPELLMOD_RANGE.
  - Resurrection block is PREVENT_RESURRECTION.

## What carries over with changes (close)

- **Damage.** `do:deal_damage` (877 skills) maps to SCHOOL_DAMAGE and WEAPON_DAMAGE. It differs in three ways:
  - The game's damage types (fire, cold, lightning, earth, holy, shadow, dark, chaos, and the physical blunt, piercing and slashing) nest under parent types. The reference has seven flat schools in a mask.
  - Armour depends on damage type and body part (29-mechanics-inventory.md:59, 150).
  - The damage number follows a different curve (29-mechanics-inventory.md:212). The reference's version is reference-5.md:886-920.
- **Healing.** HEAL goes through heal bonuses and crit (reference-5.md:922-930). The game keeps three things apart that the reference merges into one: healing, health gain and life stealing (29-mechanics-inventory.md:146-147).
- **Lasting effects.** `do:put_lasting_effect` (1151 skills) has the reference's structure: aura, effects, duration, stacks and charges. The game adds a kind on every effect. That kind decides who removes it, what replaces it and the removal order, which is newest first (29-mechanics-inventory.md:130-136). The reference decides the same questions by dispel type, by `SpellSpecificType` exclusivity (reference-1.md:1516-1541) and by spell groups (reference-1.md:1743-1752).
- **Removal.** Removing a condition, a hex or an enchantment maps to DISPEL. The reference picks auras at random, with a resist roll (reference-3.md:593-598). The game removes the newest first.
- **Interrupt.** It maps to INTERRUPT_CAST, without the school lockout (reference-3.md:677-682). The game also interrupts attacks, and the cost and the recharge still happen (29-mechanics-inventory.md:187-189).
- **Modifiers and caps.** Movement speed, attack speed, activation time, recharge and armour map to aura types and spell mods, but the game sets different caps:
  - speed: +34% and -50%;
  - attack speed: +33% and -50%;
  - activation time: -25% and +150%;
  - recharge: 50%;
  - bonus armour: +25.
  
  The game also multiplies chances where the reference sums them (29-mechanics-inventory.md:60, 161-166). The reference's caps are at reference-5.md:1141-1190.
- **Timing.** Pulses are the periodic amplitude (reference-4.md:598-619). The triggers "uses a skill", "casts a spell", "attack hits" and "effect ends" have proc phases or AuraScript hooks. The game filters them by skill type, not by family mask.
- **Summons and pets.** Summons, minions, pets and taming map to SUMMON with its SummonType (reference-1.md:1224-1264) and to TAMECREATURE.
- **Conditions on use.** Creature type, location, wielded weapon and moving or attacking map to definition fields and unit states.

## What is game-only (none, and the partial groups that are the game's own idea)

Each theme is in `mapping.json` `game_only`, with its groups and the number of distinct skills:

1. **Conditions, hexes and enchantments as kinds of effect** (978 skills). The game has a fixed set of conditions whose effect is the same from any source. It holds one of each condition on a body. Hexes scale, and enchantments can be maintained (29-mechanics-inventory.md:136-138). The reference has no such kind: dispel type, mechanic and positivity approximate it (reference-1.md:941-1000).
2. **The 8-slot bar** (484 skills): elite skills, capture, disabling and recharging named skills. The reference has a spellbook, cooldowns and a school lockout (reference-2.md:796-810).
3. **One-at-a-time kinds** (345 skills): stance, preparation, glyph, weapon spell, form, party bonus, shout, chant and echo, each with its own replacement rule.
4. **Knockdown as a state and as a skill outcome** (186 skills). The nearest reference elements are MOD_STUN and MECHANIC_KNOCKOUT.
5. **Health regeneration and degeneration as pips capped at +-10** (173 skills). These are neither healing nor damage (29-mechanics-inventory.md:54).
6. **Attribute ranks 0-20 scaling every number of a skill** (163 skills). The reference's CalcValue scales by level, die and combo points only (reference-1.md:1929-1950; reference-3.md:508-525).
7. **Titles, hunt ranks, blessings, bounties and flux** (161 skills).
8. **Signets and the nested skill-type hierarchy** (126 skills).
9. **Damage, health loss, life stealing and health sacrifice as four events** (123 skills).
10. **Spirits as bodies that affect everything in range** (113 skills). The nearest reference element is a totem with an area aura.
11. **Adrenaline, one pool for each adrenal skill** (97 skills). The nearest is POWER_RAGE, one pool a unit (reference-1.md:208-221; 29-mechanics-inventory.md:57).
12. **Energy pips and overcast** (79 skills).
13. **Bundles** (50 skills).
14. **Maintained enchantments and their upkeep** (46 skills).
15. **The attack chain: lead, off-hand, dual** (45 skills).
16. **Corpses as a resource consumed** (27 skills).
17. **Morale and the death penalty** (20 skills): a single scale from +10% to -60% (29-mechanics-inventory.md:61).
18. **Caps on damage per hit or per second** (12 skills).

The reference has parts the game does not use. They are listed in `mapping.json` `reference_unused`:

- powers other than mana and health;
- combo points;
- threat;
- diminishing returns;
- ratings;
- dodge, parry, glancing and crushing blows, and partial resists;
- the school lockout, pushback and the global cooldown;
- spell ranks and level scaling;
- vehicles, flight and taxi;
- professions and durability;
- talents and glyph slots;
- pet happiness;
- honor;
- stealth detection;
- family masks as the address scheme;
- phasing, languages, duels and bind points.

## Design questions this mapping raises (for the owner, not answered here)

1. Is an effect's kind (condition, hex, enchantment, stance, ...) carried as a dispel type, as an exclusivity class like `SpellSpecificType`, or as a new axis of the definition?
2. Does newest-first removal replace the reference's random dispel and stacking rules, or sit beside them?
3. Where does adrenaline live: one pool a skill slot, outside `Unit`'s power array?
4. Are regeneration and degeneration pips a unit total read every tick, or periodic auras like the reference's PERIODIC_HEAL and PERIODIC_DAMAGE?
5. Is attribute-rank scaling a step in the effect value calculation (the reference's CalcValue), and where is a skill's attribute recorded?
6. Is knockdown a mechanic and a stun-like aura, or a state of its own beside the four ways a skill ends?
7. Are disabling and recharge one cooldown store per bar slot, and does the reference's school lockout have any use?
8. Are spirits units with an area aura that reaches both sides, and how do spirit range and their health fit?
9. Are corpses an object with an "exploited" state, and who owns that state?
10. How do damage types with parents, and armour per body part, replace school masks and one resistance per school?
11. Is morale a percentage modifier on base health and energy (UnitMods BASE_PCT), kept outside the instance?
12. Are damage, health loss, life stealing and sacrifice separate event kinds for triggers?
13. Is threat kept for the monster AI, or replaced by the game's own targeting (`do:give_priority_target`, `change:ai_behaviour`)?
14. Are game caps (speed, attack speed, activation, recharge, armour, damage per hit) one table of limits, and do chances multiply everywhere?
15. Which census count set is canonical: the merged files or `group-counts.json`?
