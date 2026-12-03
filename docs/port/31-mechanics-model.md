# The mechanics model

**Status (2026-12-02): the structure and the fifteen decisions are taken; the first piece is built** -
what a body holds: Health, Energy, their pips, natural regeneration, morale, overcast, death and
resurrection (`game/src/Agents/Unit.rs`, `StatSystem.rs`; `config/flavors/Vanilla/World/body.json`). The
owner, on the draft: "if everythign is based on azerothcore, i guess theres not much to decide now,
just stay within the same boundaries and methodology". So the rule of this page is the rule of the
whole port: the reference's model, as it is, wherever it has an answer; the game's own documented
rule wherever the game differs and the reference has none. The departures are recorded in
`docs/decisions/0020-the-mechanics-model.md`. It is issue 64 of `docs/port/20-open-issues.md`.

## What it is

The mechanics model is what a body holds - Health, Energy, adrenaline, attributes, the effects on
it - and the rules by which the game's mechanics change those things and each other. It is one
shared model, not mechanics added one at a time, because they act on each other and a server may add
its own (owner, 2026-12-01). What a skill does is written against it.

It is the part of the world simulation that every other part waits on for play
(`docs/port/25-world-simulation.md`, "The whole picture").

## Where it comes from

`AGENTS.md`, rule 1: the reference decides design. AzerothCore's spell, aura and unit code is the
reference's own mechanics model, and the draft follows its shape. Five readers described it, about
71,000 lines at `30a36ec4d` (`docs/evidence/mechanics-model/reference-1.md` to `reference-5.md`:
spell definition, casting, instant effects, auras, units). A sixth set every group of the skill
census against it (`mapping.json`, `mapping.md` in the same folder).

What the game needs comes from the census of 3,051 skills (`docs/port/30-skill-census.md`), the
inventory of the game's general mechanics (`docs/port/29-mechanics-inventory.md`) and the owner's
rules (`docs/game-rules.md`).

## The reference's model, in plain words

| part | the reference | what it holds |
|---|---|---|
| the definition | `SpellInfo` with up to three `SpellEffectInfo` | everything a spell is: costs, times, range, targets, and up to three effects, each an instant effect (165 kinds) or a lasting one (317 kinds of aura) with its numbers |
| the use | `Spell` | one cast: checked, paid, cast, travelling, then landing on each target in four phases |
| what happens at once | the effect handlers of `SpellEffects.cpp` | damage, heal, energy drain, teleport, summon, interrupt, dispel, ... one handler for each kind |
| what lasts | `Aura`, `AuraApplication`, `AuraEffect` | an effect on a body: its duration, stacks and charges, and up to three standing changes ("aura effects") or periodic ticks |
| the body | `Unit` | Health, one pool of each power, stats, and modifiers combined as `((base + flat) * percent + total flat) * total percent`; the auras on it, grouped by kind, read when a value is needed |
| what triggers what | proc flags and `spell_proc` | "when hit", "when you cast", "when you kill", with filters, chances and cooldowns |
| the rules between them | spell groups, exclusivity classes, dispel types, mechanics, immunities | which effects replace or stack with which, what removes what, what a body is immune to |

Most of a spell's rules are data the reference reads from tables (the client's DBC stores and 19
world tables); the machinery is code, and scripts hook in where a spell needs more.

## How the game fits it

Every one of the census's 540 groups was set against the reference:

| fit | groups | meaning |
|---|---|---|
| same | 106 | the reference expresses it as it is |
| close | 183 | the reference expresses it, with a stated difference |
| partial | 156 | the reference covers part of it |
| none | 95 | nothing in the reference expresses it; 7 of these only record that a page said nothing |

So the reference's shape holds: a definition with effects, a use, instant effects, lasting effects
with standing changes, a body with modifiers, and triggers. What differs is below.

**Carries over as it is:** targeting (13 of the 18 kinds of aim), the ways a lasting effect ends
(time, charges, death, leaving an area, changing map, not paying its cost), plain standing changes
(maximum Health and Energy, damage dealt and taken, healing done and received, immunity,
targetability, root), the triggers kill, death, being struck, critical hit, taking and dealing
damage, and discrete effects (an extra attack, instant death, triggering another skill, Energy
steal, teleport, unblockable, cannot miss).

**Carries over with changes:**

- *Damage.* The game's damage types nest (fire, cold, lightning and earth are elemental; blunt,
  piercing and slashing are physical), armour depends on the type and the body part hit, and the
  damage curve is the game's own (`29-mechanics-inventory.md`).
- *Healing.* The game keeps healing, Health gain and life stealing apart; the reference has one.
- *Lasting effects.* Same structure, and every effect has a kind (condition, hex, enchantment,
  stance, ...) that decides what removes it, what it replaces, and the removal order, newest first.
- *Removal.* The reference picks an aura at random; the game removes the newest.
- *Interrupt.* No school lockout; attacks are interrupted too, and the cost and recharge still apply.
- *Modifiers and caps.* The game's caps differ (speed +34% and -50%, attack speed +33% and -50%,
  activation -25% and +150%, recharge 50%, bonus armour +25), and chances multiply where the
  reference adds them.

**What the game has and the reference does not** (skills that use each):

| | theme | skills |
|---|---|---|
| 1 | conditions, hexes and enchantments as kinds of effect | 978 |
| 2 | the eight-slot skill bar: elite, capture, disabling and recharging named skills | 484 |
| 3 | one-at-a-time kinds: stance, preparation, glyph, weapon spell, form, shout, chant, echo | 345 |
| 4 | knockdown as a state | 186 |
| 5 | Health regeneration and degeneration in pips, capped at plus or minus 10 | 173 |
| 6 | attribute ranks 0 to 20 scaling a skill's numbers | 163 |
| 7 | titles, hunt ranks, blessings, bounties, Flux | 161 |
| 8 | signets, and skill types nested inside one another | 126 |
| 9 | damage, Health loss, life stealing and Health sacrifice as four events | 123 |
| 10 | spirits as bodies that affect everything in range | 113 |
| 11 | adrenaline, one pool for each skill | 97 |
| 12 | Energy pips, and Overcast | 79 |
| 13 | bundles carried in the hands | 50 |
| 14 | maintained enchantments and their upkeep | 46 |
| 15 | the dagger attack chain | 45 |
| 16 | corpses as a resource used up | 27 |
| 17 | morale and the death penalty | 20 |
| 18 | caps on damage a hit or a second | 12 |

**What the reference has and the game does not use:** powers other than Energy, combo points,
threat, diminishing returns, ratings, dodge, parry, glancing and crushing blows, partial resists,
the school lockout, pushback, the global cooldown, spell ranks and level scaling, vehicles, flight,
professions, durability, talents, honor, stealth detection, phasing, duels.

## The structure

The reference's parts, named for the game, with what each holds here:

| part | here | holds |
|---|---|---|
| the definition | the skill (`skill.json`, `game/src/Skills/`) | what it already holds, plus **what it does**: a list of effects, each instant or lasting, written as the census's clauses are - when, if, what, to whom, how much, how long |
| the use | a skill use | one use from a bar slot: checked, paid, activated, landing on its targets |
| what happens at once | the instant effects | one handler for each kind of thing that happens (the census's 122 kinds, merged further where the reference has one handler for several) |
| what lasts | an effect on a body | its kind, its source, duration, charges, what it counts, its standing changes, its triggered clauses, how it ends |
| the body | the body's values | Health, Energy, adrenaline per skill, attributes, the effects on it, and the modifiers, read when needed in the reference's way |
| what triggers what | triggers | the census's 66 kinds of start, with their filters |
| the rules between them | the rules of each kind of effect | for each kind: what removes it, what it replaces, how many may be on a body, the removal order |

Which mechanisms are code and which are data follows rule 7 of `AGENTS.md`: each kind of instant
effect, standing change and trigger is code, because it is machinery; every skill's use of them,
the rules of each kind of effect, the damage types, and the caps are JSON a server can change.

## The decisions

Taken by that rule: the reference where it has an answer, the game where it does not.

| # | question | taken | why |
|---|---|---|---|
| 1 | Is an effect's kind (condition, hex, enchantment, stance, ...) a field of its own? | Yes: a field of every lasting effect, and a JSON table of kinds stating each kind's rules | The game decides removal, replacement and order by kind; the reference spreads the same over dispel types, exclusivity classes and spell groups |
| 2 | Does newest-first removal replace the reference's random choice? | Replace it | The game's rule (`29-mechanics-inventory.md`); random choice is the reference's content, not its structure |
| 3 | Where does adrenaline live? | On the skill bar, one counter a slot | The game gains and spends it per skill; the reference's one rage pool cannot hold that |
| 4 | Are regeneration and degeneration a total read when needed, or ticking effects? | A total of the body's standing changes, capped at plus or minus 10, read each tick | The game sums pips and caps them; the reference reads its aura totals when needed the same way |
| 5 | Is attribute-rank scaling a step of working out a number? | Yes: the step where the reference works out an effect's value, with the rank of the skill's attribute | `value_at_rank` in `game/src/Skills/Factory.rs` already does it; the attribute is in the client's record |
| 6 | Is knockdown a state of its own? | A kind of standing change, as the reference's stun is, with its own rules for what it stops | 186 skills cause or test it, and it interrupts and stops actions |
| 7 | Are recharge and disabling kept per bar slot? | One timer store a slot; no school lockout | The game recharges and disables named skills; the lockout is the reference's alone |
| 8 | Are spirits bodies? | Yes: a body with an area effect reaching every side in range | The reference's totem with an area aura is the same shape; spirits have Health and can be killed |
| 9 | Are corpses a thing a skill uses up? | A corpse in the copy with a "used" mark the copy keeps | 27 skills exploit a corpse; it must be used once |
| 10 | What replaces the reference's seven schools? | A JSON table of damage types with their parents, and armour by type and body part | The game's types nest, and armour depends on them |
| 11 | Where does morale live? | A percentage on base Health and Energy, held by the body for the run of the instance | Measured: morale scales base Health and Energy only (`docs/game-rules.md`, E98); it resets in an outpost (E100) |
| 12 | Are damage, Health loss, life stealing and sacrifice four events? | Yes, four kinds of event a trigger can wait for | The game keeps them apart, and skills react to one and not the others |
| 13 | Is the reference's threat kept? | No: the enemy AI is HeroAI, which picks its own targets | Owner, 2026-11-28: HeroAI is this server's combat AI |
| 14 | Are the caps one table, and do chances multiply? | One JSON table of limits; chances multiply, as the game states | The game's caps and its rule for chances (`29-mechanics-inventory.md`) |
| 15 | Is what a body wears in the same model as skills? | Yes, in the reference's three routes. An item's own fixed numbers (a weapon's damage and type, armour's rating) are flat modifiers on the body while it is worn. Each upgrade, inscription, rune and insignia is a lasting effect with standing changes, its source the item, applied when worn and removed when taken off. A chance-on-hit upgrade is a clause started by the hit, as the item's own trigger | The reference applies a worn item by `Player::_ApplyItemMods` (`Entities/Player/Player.cpp:6763`): its fixed stats as flat modifiers (`_ApplyItemBonuses`, `:6800`; `_ApplyWeaponDamage`, `:7098`), its equip spells as auras cast with the item as their source (`ApplyEquipSpell`, `:7387`) and removed with it (`Unit::RemoveAurasDueToItemSpell`, `Entities/Unit/Unit.cpp:5119`), its enchantments the same two ways (`Player::ApplyEnchantment`, `PlayerStorage.cpp:4414`), and its on-hit spells as procs (`Player::CastItemCombatSpell`, `Player.cpp:7426`). The wiki: "all effects are internally implemented as skills" (`29-mechanics-inventory.md`). Session's choice, 2026-12-02, at the owner's word to settle it |

## How a skill states what it does

Each skill file has a `does` section, written on 2026-12-02 for the 3,051 skills the census read
by `kryta-skill-does` (`tools/skill-seed/src/does.rs`), and read by `game/src/Skills/Does.rs`. It
is the census's clause form with each phrase replaced by the term it was merged into, so it has the
reference's parts:

| the reference | `does` |
|---|---|
| `SpellEffectInfo`: `Effect`, `TargetA`, `BasePoints`, ... | `clauses`: each with `when`, `if`, `do`, `to`, `amount`, `for`, `applies_to`, `modifies`, `inside` |
| the aura, and its `AuraEffect` list | `lasting`: each with `kind`, `on`, `for`, `charges`, `changes` (the standing changes), `ends` |
| proc flags | a clause's `when`: `on_use`, `projectile_hits`, `attack_hits`, ... |
| attributes and cast checks | `rules`, and a clause's `if` |

- **A term** is written `{ "is": "deal_damage", "with": "fire", "says": "deal fire damage" }`: the
  term's name, what it carries, and the census's own words, kept so that nothing read is lost.
- **A number** is written `{ "part": "base", "value": "20...65", "from": "scale" }`: `from` names
  the client amount it comes from (`scale`, `bonus_scale`, `duration`), so a rank scales it as
  the client does (`value_at_rank`, decision 5); `fixed` is a number in none of them.
- **The terms** are the pack's `terms.json`: 518 terms in 11 fields, each with its definition,
  what it may carry, the reference's element and how well it fits (`mapping.json`). A skill naming a
  term the pack lacks stops the load (`game/src/Skills/Terms.rs`).

**A skill is only a skill** (owner, 2026-12-02: "things like 'when' are not within the scope of a
skill, that will be the scope of a map maker or map setup"). A skill states its own timing - on use,
when its projectile hits, every second, when its effect ends - because that is how it works, as a
spell's triggers are part of the spell. Where and when the world puts a skill in force is not in it:
the places, modes, quests, festivals and PvP formats it holds in, which row of a page it is, who
grants a lasting effect and what changes it from outside, the clauses a map's events start (shrine
bonuses, mission stages, blessing ranks) or that hold only in a place, mission event or mode, and the
rules of where a skill may be had and by whom. The reference keeps the same apart from the spell, in
its `spell_area` table (`SpellMgr.h`, `SpellArea`: the spell, the area, the quests that start and
end it). What the census read of it - 1,219 skills: 778 places and modes, 278 variants, 319 clauses,
124 rules and 702 entries on lasting effects - is `docs/evidence/skill-census/world-placement.json`,
for the map setup to take when it is designed; its 24 terms are not terms of the pack, so a skill
that names one is refused.

Every phrase the census wrote is a term. The 216 that no group held - who a lasting effect is on
(131) and the conditions of a skill's rules (85) - were placed by two readers on 2026-12-02, with two
new conditions, `skill_was_copied` and `combo_requirement`, both with no reference element.

## What is not settled

- **The map setup** that takes `world-placement.json` is not designed
  (`docs/port/25-world-simulation.md`).
- **What a term carries is only partly stated.** 426 terms take a parameter (which condition, which
  damage type, how far). `with` holds it for 3,395 of the 31,231 uses of those terms: where the
  phrase states it after a colon ("apply condition: Bleeding") and for damage types. For the others
  it is in `says` only. This is a detail of each skill, not of the model (owner, 2026-12-02: "this
  are technicalities of each skill, not the skill factory per se"): a term's parameters are read
  into fields when the mechanism that carries them out is built, not before.
- **The terms equipment needs.** The wiki's equipment pages are read into the model
  (`29-mechanics-inventory.md`, "What a body wears and uses"): every entry takes one of decision
  15's three routes or is a rule of the body. The terms lack some of what they need - an effect that
  lasts while its item is worn, an item's lasting kind, core and bonus armour, armour by piece - and
  each is added when the mechanism that carries it is built.
- **What the client is sent** as a body's values and effects change. That comes from sources and
  recordings under Rule 0, and the recordings of skills and combat do not exist (issue 62).
- **The 449 rows of the client's table the census did not read**, and the 194 standing changes the
  readers could not say help or hurt.
- **The census is one reading.** No second reader checked it; the mapping inherits that.

## The next step

The skill factory's structure is settled: a skill, what it does, and what a body wears all fit the
model, and the wiki's equipment pages are read into it. The model is built next, mechanism by
mechanism, each tested against the skills and items that use it; each term's parameters, and the
terms equipment lacks, are written as the mechanism that carries them is built.
