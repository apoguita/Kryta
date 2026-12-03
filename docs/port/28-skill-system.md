# The skill system: what a skill needs, and where each part comes from

**Status (2026-12-03):** the skill factory is built, and a player can use a skill of its own bar:
the checks, the cast's steps and the recharge are retail's (`game/src/Skills/Spell.rs`;
`docs/port/09-parity-audit.md`, 4.4a), and a skill's lasting effect is applied where the pack's
`effects.json` holds a row for it. The bar is the load's, which is empty, so a live client is refused
until a character's bar is held. Attack skills are not used. A skill is a
JSON file, read and checked at start-up, with the client's record, HeroAI's record as typed values
and the whole of its wiki page (`game/src/Skills/`, `config/flavors/Vanilla/World/skills/`,
`tools/skill-seed/`; "Where the work stands"). `Combat/mod.rs` and `Behaviour/mod.rs` are stubs.
This page replaces the research of 2026-11-30, which the owner rejected on 2026-12-01 as done
"under the wrong paradigm and under the wrong objective"; "What the earlier research got wrong"
lists what changed.

**What a skill does is not defined here, and is not to be defined on its own.** It is defined
against the mechanics model - what a body holds and how mechanics change it and each other - which
is the part of the world simulation that is designed first and is not designed yet (owner,
2026-12-01; `docs/port/25-world-simulation.md`, "What this page covers, and the part it does not").
The sections below on the messages of a cast and on each source's way of saying what a skill does
are research for that design. They are not a plan to build casting.

The enemy AI's plan is `docs/port/25-world-simulation.md`. The rules the component is built by are
`docs/port/26-simulation-contract.md`. Every packet still comes from a source or a recording
(Rule 0, `AGENTS.md`); this page says which source holds which packet, and ports none.

## The objective

The owner's statement, 2026-12-01:

1. The server has no combat AI, for enemies or for allies. Combat needs the skill system first.
2. No research server implements skills adequately. HeroAI is the only source that implements
   skills and their categories.
3. HeroAI was written to act in combat, not to categorize and handle skills. It is read to see
   **what structure a skill needs to have**, because skills are configured in a JSON file, like
   every other system in the server (rule 7, `AGENTS.md`).
4. More data is needed about a skill than a decision system holds - effects, animations and the
   rest of what a client is shown - and it is taken from the other projects' packets, because no
   recording in `recordings/` holds a cast.

5. The JSON is the priority, and it must hold a skill's data properly: the aim is not only to
   replicate the game's skills but, later, to let a user make new ones **using the same fields**.
6. How a skill is carried out mechanically is not the JSON's scope. That part is the **skill
   factory**: the code that reads a record and makes the skill happen.
7. A new skill reaches the client through `Kryta.dll`, which already detours the client and adds to
   it, as it does for custom maps (`docs/port/22-client-platform.md`, `docs/port/24-custom-maps.md`).

So the question this page answers is: **what must the JSON record of a skill hold, so that the
game's skills and a user's own are described by the same fields?**

## What is settled

| # | decision | owner's words |
|---|---|---|
| 1 | **Skills are configured in a JSON file**, one record for each skill. | 2026-12-01: "were configurin ghtem trough a json file (lik eevery ohte sytem in the server)" |
| 2 | **HeroAI is the model for that record**: how a skill is configured, how it is categorized, and what is inferred from its category. | 2026-11-30: "the heroai is the one that already categorizes and handled most things generally"; 2026-12-01: "the heroai is out configuration system, it handles how we should configure the skills, it handles how it should be categorized and inferred, it also categorize skills themselves" |
| 3 | **Skill descriptions are taken from the Guild Wars Wiki.** The wiki is already a witness the ledger accepts (`docs/game-rules.md`, "Evidenced"). | 2026-11-30: "we will have to scrape the wiki" |
| 4 | **The game's skills and a user's own use the same fields.** The record is complete: nothing a skill needs is kept outside it. | 2026-12-01: "we not only want to replicate the in game skills, but eventually create user generated ones using the same fields, so the thats why json is a priority" |
| 5 | **The JSON describes a skill; it does not say how the server carries it out.** That is the skill factory's. | 2026-12-01: "how its done mechanically under the hood is not scope for the json, its for the skill factory" |
| 6 | **A new skill reaches the client through `Kryta.dll`.** | 2026-12-01: "we already have a dll where we can tedour and add functionality (see custom maps) thats how we achieve a new skill" |
| 7 | **What a skill does is fields of the JSON record, not a script.** | 2026-12-01: "waht a skill does, field on the json, we dont have any advantage scripting that part, its not AI its mechanical work" |

## The result: a skill is three layers, and the JSON record holds all three

| layer | what it holds | where the game's skills get it | a user's own skill |
|---|---|---|---|
| 1. the client's record | type, target kind, flags, weapon and chain requirements, costs, timings, three scaled amounts, area radius, visual ids, icons, text ids | generated from the client's own skill table, 164 bytes a skill | written |
| 2. what the skill does | what each amount means, what is caused or removed, the shape (direct, burst, area over time, projectile), triggers | written; nothing in the client has it, and every server adds its own | written |
| 3. when a body uses it | who it goes on, its priority, the conditions under which it makes sense | HeroAI's records | written |

A skill a user makes has no row in the client's table, so layer 1 cannot be left in the client and
read from there: the JSON carries it, the server holds it, and `Kryta.dll` gives the client the
record it needs (decision 6). For the game's skills layer 1 is not typed by hand; it is generated
from the table.

The record is the description. The skill factory is everything that acts on it: the casting
rules, the arithmetic, the messages. Nothing on this page about packets or formulas is a field of
the JSON; it is what the factory has to do with the fields.

## The sources, and how far each was read

Read on 2026-12-01. The reports are in `research/skill-mechanics/`, which Git ignores, with the
instructions the readers were given (`BRIEF.md`). Each report ends with an exact list of what it
did not reach; the largest gaps are repeated in "What was not read", below.

| source | where | build | what it is for this subject | report |
|---|---|---|---|---|
| HeroAI | `C:\Users\Apo\Py4GW_Reforged\Py4GWCoreLib\HeroAI`, checkout `007b71d6` | a current client | layer 3: 1,362 records and the code that reads them | read directly; this page |
| Py4GW's native project | `C:\Users\Apo\Py4GW_Reforged_Native`, checkout `82e4746`: `include/GW/context/skill.h`, `include/GW/common/stoc.h`, `src/listeners/agent_events_listener.cpp` | a current client | layer 1: the 164-byte record with every field named; the names of the general notice's kinds; the effect and bar structures | read directly; this page |
| Py4GW's client research | `C:\Users\Apo\Py4GW_Reforged\docs\game-client\research\gw-combat-ai-reverse-engineering.md`, 1,441 lines | a current client | how the client builds a cast or attack animation from its own record once it is told the skill id | 435 of 1,441 lines read |
| Rurik | `research/Rurik` | 38797, table from 38888 | layers 1 and 2: the record decoded; a data table saying what each amount means; a working cast, with counts from recordings | `rurik.md`, `rurik-2.md` |
| the client research | not named here | 38833 to 38974 | layer 1 from the client's side: which columns the client itself reads, the tables beside the skill table, and what the client does with each field of each message | one report, not named here |
| Preforged | `research/preforged-source`, `research/preforged` | 37130 for the server; a current client for its table dump and recordings | the widest set of working skills, as code; a full dump of a current client's table | `preforged.md` |
| aeratemark's fork | `research/Kryta-aeratemark` | 39112 and 39167 | 44 working skills as a JSON row and a Lua script each | `others.md` |
| Headquarter | `research/Headquarter` | up to 38797 | field names for 40 skill, effect and agent-state messages; no skill table | `others.md` |
| entice | `research/entice` | an older numbering | 12 skills of its own on its own protocol; its interface layer writes Guild Wars messages | `others.md` |
| OpenTyria, GWLP:R, Preservation, ASURA, ASURA_testfork | `research/` | | the skill bar, unlocked skills and attributes at load; no cast | `others.md` |
| the offline prototype, kryta-cs, gw-nav | `research/` | | nothing about skills | `others.md` |
| the Guild Wars Wiki | `research/wiki-skills/` | pages as of 2026-11-30 | descriptions, and labels for what a skill causes | "The wiki data", below |

## Layer 1: the client's record

### Where copies are

| copy | rows | bytes a row | state |
|---|---|---|---|
| `research/preforged/bin/skills/skill-constants-8e50edfb...json` | 3,495 | 164 | **on this machine.** Every row with its raw bytes and labelled fields. It names the client it was read from by that executable's SHA-256 (`8e50edfb...`) and build timestamp 1790796237 (October 2026). Opened and its header read on 2026-12-01; the rows were not recounted |
| `research/preforged-source/src/runtime/gw_skill_catalog_generated.h` | 3,433 | 160 | on this machine; from the 2022 client, 30 fields, two of them visual |
| Rurik's `vault/content/skills.toml` | 1,333 player skills | | **not on this machine**: the folder is ignored by that project's Git. 14 rows are in `content/overrides/skills_38888.toml` |
| the owner's client, `F:\GW\GW1\Gw.exe`, stock build 39167 (`docs/port/22-client-platform.md`) | 3,499 | 164 | **the copy the game's skills are generated from, and this tree reads it**: `game/src/DataStores/SkillTable.rs` finds the table by its structure (ported from Rurik's `toolkit/clientscan/skilltable.py`) and decodes all 164 bytes of a record. Read on 2026-12-01: the table is at file offset `0x5872C0`; every row holds its own id and a name; 1,334 rows are skills a player can put on a bar; every record encodes back to the bytes it was read from. The file's SHA-256 is `3aa5dcde...d511c4`; the dump above names `8e50edfb...`, so the dump is of another build. The command is in the file's last test |

The table's row count grows with the build, by the client research's documents: 3,443 at 38833,
3,476 at 38881, 3,495 at 38974. Rurik gives 3,438 at 38519 and 3,443 from 38797.

### The fields

Three readings of the same 164 bytes. "Py4GW" is the name in `skill.h`. A dash means that reading
does not decode the column.

| offset | size | Py4GW's name | Rurik | the client research |
|---|---|---|---|---|
| +0x00 | u32 | `skill_id` | the row's id | the row's id |
| +0x04 | u32 | `h0004` | - | - |
| +0x08 | u32 | `campaign` | a small number, at most 4 | a bit index; 0 is core |
| +0x0C | u32 | `type` | the type (below) | the type |
| +0x10 | u32 | `special` | a flags word (below) | a flags word |
| +0x14 | u32 | `combo_req` | what the skill must follow | the same, plus two more bits |
| +0x18 | u32 | `effect1` | - | - |
| +0x1C | u32 | `condition` | - | - |
| +0x20 | u32 | `effect2` | - | - |
| +0x24 | u32 | `weapon_req` | a weapon mask (below) | the same mask |
| +0x28 | u8 | `profession` | profession; 0 is common | profession |
| +0x29 | u8 | `attribute` | the attribute it scales on | attribute; 0x33 is none |
| +0x2A | u16 | `title` | not explained | title; 0x30 is none |
| +0x2C | u32 | `skill_id_pvp` | a linked skill id | the id used in templates; the row count means none |
| +0x30 | u8 | `combo` | what it counts as: 1 lead, 2 off-hand, 3 dual | the same |
| +0x31 | u8 | `target` | the target kind (below) | the target kind |
| +0x32 | u8 | `h0032` | - | - |
| +0x33 | u8 | `skill_equip_type` | 1 is a skill a player can load | the same |
| +0x34 | u8 | `overcast` | valid when flag bit 0 is set | the same |
| +0x35 | u8 | `energy_cost` | coded: 11 means 15, 12 means 25 | an index into a 19-row energy table |
| +0x36 | u8 | `health_cost` | not explained | sacrifice, percent |
| +0x37 | u8 | `h0037` | - | - |
| +0x38 | u32 | `adrenaline` | units; 25 is one strike | points; 25 is one strike; the client reads the low 16 bits |
| +0x3C | f32 | `activation` | cast time, seconds | cast time, seconds |
| +0x40 | f32 | `aftercast` | aftercast, seconds | no client code reads it |
| +0x44, +0x48 | u32 x 2 | `duration0`, `duration15` | duration at rank 0 and rank 15 | the description's third amount |
| +0x4C | u32 | `recharge` | whole seconds | seconds; `0x7FFFFFFF` is none |
| +0x50, +0x54 | u16 x 4 | `h0050` | not found | two hashes of the skill's own cast animation; 0 is none |
| +0x58 | u32 | `skill_arguments` | bits: 1 duration, 2 scale, 4 bonus scale | - |
| +0x5C, +0x60 | u32 x 2 | `scale0`, `scale15` | the first amount | the description's first amount |
| +0x64, +0x68 | u32 x 2 | `bonusScale0`, `bonusScale15` | the second amount | the description's second amount |
| +0x6C | f32 | `aoe_range` | area radius; commonest 156, 240, 312, 1000 | - |
| +0x70 | f32 | `const_effect` | - | - |
| +0x74 | u32 | `caster_overhead_animation_id` | - | a visual effect id; the cast effect; the only one of the six the client reads |
| +0x78 | u32 | `caster_body_animation_id` | the visual on the caster | a visual effect id; no reader found |
| +0x7C | u32 | `target_body_animation_id` | the visual on the recipient | a visual effect id; no reader found |
| +0x80 | u32 | `target_overhead_animation_id` | - | a visual effect id; no reader found |
| +0x84 | u32 | `projectile_animation_1_id` | the projectile's impact visual | a visual effect id; no reader found |
| +0x88 | u32 | `projectile_animation_2_id` | the projectile's model | a visual effect id; no reader found |
| +0x8C | u32 | `icon_file_id` | - | icon file |
| +0x90 | u32 | `icon_file_id_2` | - | high-definition icon |
| +0x94 | u32 | `icon_file_id_hi_res` | - | "tame content" icon |
| +0x98 | u32 | `name` | name text id | name text id |
| +0x9C | u32 | `concise` | concise text id | concise text id |
| +0xA0 | u32 | `description` | description text id | description text id |

Two things follow.

1. **The six fields Py4GW calls animations are visual effect ids**, into one table of 2,077 rows
   in the client (an id and a model file). 2077 means none; `skill.h` says so in its own comment.
   A visual's sound is inside its model.
2. **The columns no client code reads are the server's.** The client research found no reader for
   `effect1`, `condition`, `effect2`, the aftercast, the "which amounts are used" word, the area
   radius and `const_effect`, nor for five of the six visual ids. Rurik and Preforged use several
   of them on the server side. That the real server reads them from the same table is an inference
   from that pattern; no source states it.

### The enumerations

**Type (+0x0C).** 1 Bounty, 2 Scroll, 3 Stance, 4 Hex, 5 Spell, 6 Enchantment, 7 Signet,
8 Condition, 9 Well, 10 Skill, 11 Ward, 12 Glyph, 13 Title, 14 Attack, 15 Shout, 16 Skill2,
17 Passive, 18 Environmental, 19 Preparation, 20 PetAttack, 21 Trap, 22 Ritual,
23 EnvironmentalTrap, 24 ItemSpell, 25 WeaponSpell, 26 Form, 27 Chant, 28 EchoRefrain,
29 Disguise. Py4GW and the client research agree on all 29. Rurik reads the names from the
client's own text and differs on six: 1 Blessing, 2 Party Bonus, 23 Environment Effect; 17 and 18
have no name in the client; 22 is "conditioned on profession or title".

What the sources hang on the type:

| rule | types | source |
|---|---|---|
| instant: no cast time, no cast-start animation | 3, 15, 16 | Rurik, 133 of 133 recorded |
| the client does not stop moving to cast it | 3, 15, 16, 20 | the client research |
| sent by the client as an attack skill (`0x8027`) and not as a skill (`0x8046`) | 14 | the client research, Rurik |
| a spell, for Dazed and for cast-triggered hexes | 4, 5, 6 | Rurik |
| a spell, for half recharge | 4, 5, 6, 9, 11, 24, 25 | Rurik |
| leaves a timed effect on a body | 3, 4, 6, 12, 19 | Rurik |
| one at a time on a body | 3, 12, 19 | Rurik |

**Target (+0x31).** By the client research, from the client's own check: 0 self; 1 anyone alive;
2 anyone alive but the caster; 3 an ally; 4 an ally but the caster; 5 and 16 a foe; 6 a dead party
member; 7 the caster's pet; 11 an unexploited corpse; 12 a player; 13 a player but the caster;
15 a dead ally. Rurik uses 0, 3, 4, 5, 6 and reads 16 as "aimed at the ground: an area".

**Flags (+0x10).**

| bit | meaning | source |
|---|---|---|
| 0x1 | the overcast field is valid | all three |
| 0x2 | touch range | all three |
| 0x4 | elite | all three |
| 0x8 | half range | all three |
| 0x100 | a fixed cast animation pair, not one chosen by cast time | the client research |
| 0x10000, 0x20000 | stacking, not stacking | Py4GW, Rurik |
| 0x80000 | PvE only | all three |
| 0x400000 | a PvP version (Py4GW, Rurik); use the +0x2C id in templates (the client research) | disagree on the wording |
| 0x800000 | casting it does not stop the caster moving | the client research; "its meaning is Unknown" beyond that |
| 0x2000000 | not playable | all three |

No range in units is in the record: touch and half range are two bits, and the rest is a rule.

**Chain requirement (+0x14).** 1 follows a dual attack, 2 follows a lead attack, 4 follows an
off-hand attack (all three); 8 the target is enchanted, 0x10 the target is hexed (the client
research; Rurik marks 0x10 unverified).

**Weapon (+0x24).** 0x01 axe, 0x02 bow, 0x04 staff or wand, 0x08 daggers, 0x10 hammer, 0x20 scythe,
0x40 spear, 0x80 sword; 0xB9 any melee; 0x46 any ranged; 0 none. Rurik and the client research
agree.

### The amounts

One formula for the duration, the scale and the bonus scale (Rurik, measured in the client at
`0x005A8920`; the client research has the same):

```text
value(rank) = max(0, round_half_up(lo + (hi - lo) * rank / 15))
```

- The word at +0x58 says which of the three a skill uses. An amount whose bit is clear is not a
  progression.
- A duration of `0x10000` or more is not seconds: `0x20000` marks a maintained enchantment.
- The client's description text marks which amount is which: its first placeholder is the scale,
  its second the bonus scale, its third the duration. Rurik states 1,265 of 1,333 player skills
  carry a placeholder.

**The record does not say what an amount means.** Nothing in it marks the scale as damage, healing
or a health bonus. That is layer 2.

## What a client is shown

### What the client works out for itself

| what | from |
|---|---|
| the cast animation | the skill id in the cast-start notice, and the cast time: three bands (up to 0.667 s, up to 1.5 s, longer), by whether the target is another body. A skill with hashes at +0x50 plays its own |
| the cast effect on the caster's hands | the record's +0x74 |
| the cast bar and the recharge sweep | predicted; the server sends no progress |
| a projectile's curve | fitted from the flight time it is sent |
| an effect's remaining time | counted down from the duration it is sent |
| icons, names, descriptions | the record's file ids and text ids |

No source sends an animation id for a skill. The general notice's animation kinds (22, 23, 28)
are not about skills: Rurik found 59 of 60 recorded ones with no cast by that body within 6 s.

### What the server must name

| what | message | the value, and where a server gets it |
|---|---|---|
| the visual on the caster | general notice kind 21 | a visual effect id: the record's +0x78 (Rurik, Preforged, aeratemark's fork) |
| the visual on the recipient | general notice kind 20, recipient first, then caster | the record's +0x7C. Rurik: 656 of 658 recorded events predicted from +0x78 and +0x7C |
| a projectile | `0x00A4` | the flight time (distance over a speed) and a model id: the record's +0x88 (Rurik). Speeds are not in the record: Rurik has four for spells from recordings and one for each weapon type; Preforged uses 1,800 and calls it uncalibrated |
| a projectile's impact | general notice kind 20 at arrival | the record's +0x84 (Rurik) |
| a visual on the ground | `0x00A1` | **in no column of the record.** Rurik holds two by hand (333, 350); Preforged holds twelve, each cited to a recording |
| a mark on a body while an effect lasts | general notice kinds 6 and 7 | an id into a second client table of 44 rows. Not in the record. Rurik: every hex sends 1 and a second id by the skill's profession, known for four professions; conditions have their own eight ids |
| a condition's icon | the timed-effect message | the condition's own skill id: 478 Bleeding, 479 Blind, 480 Burning, 481 Crippled, 482 Deep Wound, 483 Disease, 484 Poison, 485 Dazed, 486 Weakness, 2077 Cracked Armor (Rurik, Preforged, aeratemark's fork) |
| a damage or healing number | general notice kinds 16, 17, 55 | a fraction of the taker's maximum health, negative for damage; kind 10 before it names the skill, so the client can label the number |
| a shout's speech bubble | `0x00A5` | a text id, by hand; Rurik has two from recordings |

## The messages

Numbers are this tree's (`game/src/Server/Protocol/Tables.rs`); Rurik's are the same. The layout
is this tree's row; the meaning is the source's.

### From the client

| what | message | fields |
|---|---|---|
| use a skill | `0x8046` | skill, copy, target, call |
| use an attack skill | `0x8027`, unnamed in the table | Rurik and the client research read it as skill, copy, target, call; the table's row puts an agent first |
| attack | `0x8026` | target, call |
| cancel | `0x8028`, which the table names `GAME_CMSG_CANCEL_MOVEMENT` and this tree handles for movement | none |
| drop a maintained enchantment | `0x8029` | the enchantment's handle |

### The skill bar: to the bar's owner, and for a hero

A slot is named by the skill and a copy number, never by its position.

| message | meaning | fields |
|---|---|---|
| `0x00E4` | a skill order is issued | agent, skill, copy |
| `0x00E5` | the recharge starts | agent, skill, copy, recharge in whole seconds |
| `0x00E3` | the order is complete: the caster is free | agent, skill, copy |
| `0x00E6` | the recharge is over | agent, skill, copy |
| `0x00E2` | the order is released: refused or cancelled | agent, skill, copy |
| `0x00E7`, unnamed | the skill is disabled with no end; recorded only for Resurrection Signet, 3 of 3 | agent, skill, copy |
| `0x00E8`, unnamed | never recorded | |
| `0x00CF`, `0x00D0`, `0x00D2`, unnamed | adrenaline gained (25 a hit), cleared, spent | |
| `0x00DA`, `0x00D9` | the bar, and one slot of it | |

This tree's table names `0x00E2`, `0x00E3` and `0x00E4` "interrupted", "cancel" and "activate".
The client's own names for them, by the client research, are the order's cancel, complete and
issue.

### The general notice: to everyone who sees the body

One message in four shapes: `0x009F` a number, `0x00A0` a number and a second agent, `0x00A2` a
decimal, `0x00A3` a decimal and a second agent. The client research counts 67 kinds. The kinds a
skill uses, by Py4GW's names, with Rurik's counts from recordings:

| kind | meaning | shape |
|---|---|---|
| 60 | a skill begins: this is what plays the cast animation | with the target when it lands on another body, without when it does not (758 of 758) |
| 50 | an attack skill begins | the same (222 of 222) |
| 48 | an instant skill is used | number: the skill (133 of 133) |
| 61 | a cast time that differs from the record's, in seconds; sent just before kind 60 | decimal |
| 58, 46 | a skill, an attack skill, finished | number: 0 |
| 59, 49 | a skill, an attack skill, stopped | number: 0 |
| 45 | a cast that never began is dropped | number: 0 (4 of 4) |
| 35 | interrupted | number: 0 |
| 62 | energy spent: a negative fraction of maximum energy | decimal |
| 52, 43 | energy gained; energy regeneration | decimal |
| 4, 1, 3 | an attack starts; a melee attack finished; an attack stopped | |
| 2, 47 | a double strike; a dual attack's second strike | number: 0 |
| 38 | an attack failed: 0 blocked, 1 dodged, 2 failed, 3 missed | target, attacker, reason |
| 10 | the skill the next damage belongs to | number: the skill |
| 16, 17 | damage; a critical hit, which replaces 16 | taker, dealer, negative fraction |
| 55 | healing when positive; armour-ignoring damage and life stealing when negative | taker, source, fraction |
| 34 | health, set and not shown as a number | fraction |
| 44, 32 | health regeneration; maximum health reached | |
| 20, 21 | a visual on a recipient; on the body itself | a visual effect id |
| 6, 7 | a mark on a body, on and off | a mark id |
| 63 | knocked down, in seconds | decimal |
| 8 | the body may not act, 1 and 0 | number |

### Effects on a body

| message | meaning | fields |
|---|---|---|
| `0x0042` | a timed effect is added | body, skill, the caster's attribute rank, handle, duration as a decimal |
| `0x0043` | a timed effect is extended | body, the rank, handle, duration |
| `0x0044` | an effect is removed | body, handle |
| `0x003F` | a maintained enchantment is added to the caster's list | target, caster, skill, the rank, handle |
| `0x0041` | a maintained enchantment is put on its target | target, source, skill, the rank, handle |
| `0x0040` | a maintained enchantment leaves the caster's list | caster, handle |
| `0x00F1` | the body's state word | body, bits: 0x01 bleeding, 0x02 has a condition, 0x08 crippled, 0x10 dead, 0x20 deep wound, 0x40 poison or disease, 0x80 enchanted, 0x400 a degeneration hex, 0x800 hexed, 0x8000 a weapon spell |

A maintained enchantment needs `0x003F` and `0x0041`, tied by one handle. The effect list is sent
for the player and heroes only; a foe's hex is seen by others through kinds 6 and 20 and the state
word alone. Handles are a small dense space: the client indexes frames by them.

### The order of a cast

Rurik's code, with its recorded counts; the client research gives the same order from its own
recordings. Whether the two sets of recordings are separate was not established.

| when | what is sent |
|---|---|
| at the key press | `0x00E4`; kind 62, the energy; kind 61 only when the cast time differs; kind 60 or 50; kind 8 with 1 |
| when the activation ends | `0x00E5` with the recharge; kind 58 or 46; the visuals (21, then 20); the result (damage, an effect, a projectile, healing) |
| one aftercast later | `0x00E3`; kind 8 with 0. The gap matches the record's +0x40 on 10 of 11 skills recorded |
| when the recharge ends | `0x00E6`, within 13.7 ms on 6 of 6 |

- **An instant skill:** `0x00E4`, kind 62, `0x00E5`, kind 48, kind 21, then its effects (62
  recorded).
- **An attack skill:** `0x00E5` goes at the hit, not at the end of an activation. A melee hit is
  `0x00E5`, kind 46, the damage, `0x00E3`. A bow sends no kind 46: the projectile goes, and the
  damage rides its arrival.
- **A skill with no recharge** gets neither `0x00E5` nor `0x00E6`.
- **A refusal:** two chat messages carrying the reason's text id, then `0x00E2`; nothing is spent
  and `0x00E4` is not sent (40 of 40 in that order). The reasons: 1960 not enough adrenaline,
  1961 not enough energy, 1985 wrong weapon, 1986 invalid spell target.
- **A cancel:** kind 59 or 49, then `0x00E2`; no recharge.
- **An interrupt:** `0x00E5`, kind 59 or 49, `0x00E2`, kind 35, and a second, longer `0x00E5` when
  the interrupt also disables the skill.
- **A monster** sends none of the bar messages and no energy notice: only the general notice.
- **A kill:** the state word with 0x10, each effect removed, the reward, the body's flags.

### Where the sources disagree

| # | subject | the sources | which is recorded |
|---|---|---|---|
| 1 | the end of a cast | Rurik and the client research: `0x00E5`, then `0x00E3` one aftercast later. Preforged: kind 58, its 226, then its 228, with no wait; its numbers are the 2022 client's, which its report puts one lower than a current client's, so that is `0x00E3` and then `0x00E5`. aeratemark's fork follows Preforged and never sends the aftercast | Rurik and the client research |
| 2 | a refusal | Rurik and the client research: two chat messages, then `0x00E2`. Preforged: its 226 alone. aeratemark's fork: `0x00E3` alone | Rurik and the client research |
| 3 | the third field of `0x0042` | Headquarter: an effect type (0 condition or shout, 8 stance, 11 maintained enchantment, 14 enchantment). Rurik, Py4GW, aeratemark's fork: the caster's attribute rank. Rurik's study says the first reading was refuted | the rank |
| 4 | the two agents of `0x00A0` and `0x00A3` | Headquarter, GWLP:R, entice's interface: target, then caster. Rurik: for kinds 60, 50 and 4 the first agent is the one that acts, and for kinds 16, 17, 20, 38 and 55 it is the one that receives. Py4GW's listener notes the same swap | Rurik |
| 5 | who is told | the client research, recorded: the bar's owner gets the bar and effect messages, others the general notice and the state word. Preforged and aeratemark's fork send to everyone in the copy | the client research |
| 6 | `0x00A7` | Rurik sends it as a projectile's arrival (shooter, handle, damage type) and the client research reads it so. This tree's own evidence for the row describes a walking-time message | not settled |
| 7 | the fields of `0x8027` | the table's row puts an agent first; Rurik and the client research read it as skill, copy, target, call. Rurik: "the discriminator is inferred, not proven" | the recording |
| 8 | the aftercast of ranged attacks | 17 bow and spear attacks carry 0.6, 1.0 or 1.5 at +0x40 where the wiki says none. Rurik: what the field holds there is "not found" | not settled |

### What no source has recorded

A maintained enchantment's messages (described from the client, never sent by a server here);
health sacrifice, overcast and exhaustion; spirits, minions, wells, wards, traps and weapon spells;
an area skill and a ranged attack skill, in the client research's recordings; an interrupt landing
on a body the server owns.

## Layer 2: what a skill does

Every server adds this layer its own way.

| source | how it is written | skills | is it data |
|---|---|---|---|
| Rurik | a `skill_effect` row of labels and flags, read by generic code | 83 rows by hand; 47 more generated from the client's descriptions, not on this machine | yes |
| Preforged | C++ "plan" functions, by family, with a branch for each skill | 481 ids named: 255 one by one, 226 through 24 families | no |
| aeratemark's fork | a JSON row and a Lua script choosing from 15 operations; several named skills are still in the engine | 44 | partly |
| the wiki | a `causes` label, a `removes` label, a named number table, and the description text | most; "The wiki data", below | it is a description, not behaviour |

### Rurik's model

It is the only one shaped like configuration, and it is built on layer 1: a row holds no numbers
the record already has.

**The shape of a skill comes from the record alone**, tried in this order:

| shape | the record says |
|---|---|
| its own projectile | a projectile at +0x88 |
| a burst at the target | target 16, type 5, a radius, no duration |
| an area over time | target 16, type 5, a radius, a duration |
| adjacent to the target | the row's `adjacent_damage`, type 5, a radius |
| an area around the caster | target 0, a radius |
| an area hex | target 16, type 4, a radius |
| direct | none of the above |

**A row says what the amounts mean.**

- `scale_means`, what the first amount is: 27 values over 69 rows. "+ Damage" 17, "Fire damage"
  10, "Lightning damage" 4, "Holy damage", "Earth damage", "Cold damage", "Healing" and "Movement
  speed increase" 3 each, and 19 more used once or twice (heal, life stealing, resurrect, attack
  speed, maximum health, regeneration and degeneration, energy, a condition's name).
- `bonus_scale_means`, what the second amount is: 16 values over 28 rows. "Armor penetration %" 5,
  a condition's name 12 in all (the amount is then that condition's duration), movement speed,
  degeneration, "Health threshold %", and others once each.

**And 51 optional fields**, most used by one to four rows. By kind:

| kind | fields |
|---|---|
| damage | `damage_type`, `adjacent_damage`, `damage0` and `damage15`, `hits_on_cast` |
| control | `knocks_down`, `knocks_down_if_blocked`, `self_knocks_down`, `interrupts`, `interrupt_disable` |
| removal and healing | `removes_conditions`, `removes_condition`, `removes_hexes`, `heal_per_condition_removed`, `heal_per_condition_remaining`, `heal_if_removed`, `prevents_damage` |
| requirements | `requires_condition`, `condition_requires`, `bonus_requires`, `bonus_if` |
| triggers | `triggers_on_cast`, `triggers_on_attack`, `on_skill_use`, `ends_on_skill_use`, `on_end` and `end_radius` |
| areas | `tick_period`, `tick_ramp`, `party_wide`, `projectiles` and `projectile_interval` |
| a lasting effect's rules | `opens_episode`, `block_chance`, `energy_per_melee_block`, `signet_activation_multiplier`, `armour_while_casting`, `damage_taken_percent`, `blocks_adrenaline`, `clears_adrenaline`, `random_conditions` |
| presentation the record lacks | `area_visual`, `auras` |
| resurrection | `resurrect_energy`, `recharge_on` |

The complete lists, with each field's reader, are in `research/skill-mechanics/rurik-2.md`,
section 2.

**How far it reaches, by Rurik's own count.** Its reader of the client's descriptions sorts an
amount into 50 labels and a sentence into 30 flags; the server consumes 15 of the labels. Of 1,333
player skills, 350 are served by what the server reads.

**Where its rows came from:** 65 from the wiki, 10 from the client's table, 6 from recordings, 1
measured, 1 invented (Remove Hex's count of 1).

### aeratemark's fork: a Lua script for each skill

Read on 2026-12-01 from `research/Kryta-aeratemark` at `1e1304a`: its
`docs/decisions/0016-skills-are-lua-scripts.md`, `config/World/Vanilla/skills/README.md`, five of
the 44 scripts, and the reader's report.

**What it is.** A skill is a JSON row and one Lua file. The row holds the data, 25 fields: costs,
timings, profession, attribute, target, weapon, the three scaled amounts and two visual ids. The
file says what the skill does. That fork's decision record gives it as its owner's decision of
2026-11-23: "the script decides what happens; the ported engine decides how."

```lua
-- Flare
return { on_use = function(cast)
    cast:damage{ to = "target", kind = "fire", amount = "scale" }
end }

-- Fire Storm
return { on_use = function(cast)
    cast:field{ at = "target", duration = "duration", every_ms = 1000, radius = "aoe",
        pulse = { op.damage{ to = "foes_in_field", kind = "fire", amount = "scale" } } }
end }
```

**How it works.**

- The script runs once, when the cast completes.
- It is given a read-only view: the skill, the caster's rank, the three amounts already worked out
  at that rank, the radius, and snapshots of the caster and the target (health, energy, level,
  position, hexed, enchanted, attacking, casting, conditions, effects).
- It cannot change anything. It queues operations, and the Rust engine carries them out.
- It is sandboxed (Lua 5.4 through `mlua`; only `table`, `string` and `math`) with a budget of
  1,000,000 instructions a call. A faulty script makes the cast do nothing and is logged.

**Its vocabulary.**

| operation | fields | scripts |
|---|---|---|
| `effect` | `to`, `duration` or `maintained`, `mods` | 18 |
| `attack` | `to`, `bonus`, `strikes`, `damage_multiplier`, `on_hit` | 8 |
| `damage` | `to`, `kind`, `amount` | 8 |
| `condition` | `to`, `condition`, `duration`, `if_target` | 3 |
| `heal` | `to`, `amount`, `divine_favor` | 2 |
| `life_steal` | `amount` | 2 |
| `knockdown` | `to`, `seconds`, `if_target` | 2 |
| `field` | `at`, `duration`, `every_ms`, `radius`, `pulse` | 2 |
| `interrupt`, `chain`, `drain_energy`, `remove_hex`, `resurrect`, `lose_adrenaline` | | 1 each |

A lasting effect carries modifiers, 18 kinds: `health_regen` in 6 scripts, `attack_period` in 2,
and one each of `damage_taken`, `damage_reduction`, `damage_on_spell`, `damage_on_attack`,
`move_speed`, `charges`, `spell_energy_discount` and nine more. An amount is `"scale"`, `"bonus"`,
`"duration"`, a number, or a range. A place is `self`, `target`, `target_and_adjacent_foes`,
`adjacent_foes_of_self` or `foes_in_field`.

**What the script adds over data.** The 44 scripts are, by that fork's own record, one-to-one
translations of 44 lists of the same operations that the ASURA test fork kept as JSON. So today
they say nothing a list in the row could not. What Lua adds is a branch on the cast: `if
cast.target.hexed then ...`.

**Where it stops.**

- A new kind of operation is still a Rust change; the decision record says so.
- Named skills are still written into the engine: Backfire, Aura of Restoration, Empathy,
  Reversal of Fortune, Retribution, Soul Barbs, Ignite Arrows, Read the Wind, glyph charges,
  Blood Renewal, Divine Favor.
- 44 pre-Searing skills; no pet, corpse, minion or spell projectile.
- Its messages are, in its own words, not measured on this build.

**What it means here.** Its split is this page's split: the operations are a first skill factory,
and the script chooses among them. It is not a second place for a skill's data. Here that choice
is made by fields of the record (decision 7); the fork's operations and modifiers are a list of
what those fields have to be able to say.

### Preforged's families

The largest, by ids named: attack skills 78, stances 32, degeneration hexes 27, elemental damage
23, lightning 15, direct healing 12, damage fields 11, party healing 8. The parameters of each
family are in `research/skill-mechanics/preforged.md`, Part 3; they are the widest list of what a
family of skills varies by.

Its server reads only cast time, recharge, energy, adrenaline, aftercast and the two body visuals
from the record. Durations, ranges, radii and damage are typed for each skill. By its own count 17
of 30 reviewed skills use a radius that differs from the record's +0x6C. Its formulas are the
wiki's community model by its own statement.

### What every working source has in common

Condition icons as skill ids 478 to 486 and 2077; the two body visuals from the record; damage and
healing as fractions of maximum health; the scaling formula. Rurik and aeratemark's fork also
share: degeneration pips for each condition (Bleeding 3, Burning 7, Disease 4, Poison 4), at 2
health a second a pip.

## Layer 3: when a body uses a skill - HeroAI

Read from `combat.py` (2,173 lines, in full), `types.py`, `custom_skill.py`, and
`custom_skill_src/skill_types.py`; the eleven record files were counted, not read line by line.

### The record

One for each skill (`CustomSkill`, `custom_skill_src/skill_types.py`):

| field | what it says | defined | used by a record |
|---|---|---|---|
| `SkillID` | which skill | | 1,362 |
| `SkillType` | the family | 29 | 20 |
| `TargetAllegiance` | who it goes on | 44 | 30 |
| `Nature` | what kind of thing it does; it is also the priority | 28 | 15 |
| `Conditions` | what must be true for it to make sense | 58 fields | 46 |

**`SkillType` is layer 1's type, typed again by hand**: the same 29 numbers as the record's +0x0C.
HeroAI's own work is the target, the nature and the conditions.

A record states only what differs from the defaults: 595 records state no condition, 555 one, 170
two, 42 three or more.

### What the records use

| `Nature` | records | | `TargetAllegiance` | records |
|---|---|---|---|---|
| Offensive | 631 | | Enemy | 525 |
| Buff | 491 | | Self | 490 |
| Healing | 77 | | Ally | 109 |
| Interrupt | 44 | | OtherAlly | 44 |
| Enchantment removal | 25 | | EnemyCasting | 24 |
| Resurrection | 17 | | ExploitableCorpse | 18 |
| Energy buff | 15 | | EnemyAttacking, AllyMartial | 15 each |
| Condition removal | 14 | | ResurrectionAlly, EnemyMartial | 14 each |
| Hex removal | 13 | | EnemyCaster | 13 |
| the custom levels, Neutral, Self-targeted, Offensive A | 36 | | 19 others | 81 |

The commonest pairs: Offensive on Enemy 490, Buff on Self 387, Offensive on Self 55, Buff on Ally
45, Healing on Ally 38.

The commonest conditions: `IsOutOfCombat` 229, `RequireWeapon` 164 (Bow 41, Daggers 26, Hammer 22,
Spear 20, Axe 19, Sword 18, Scythe 17), `LessLife` 111, `UniqueProperty` 61, `HasCondition` 50,
`IsCasting` 49, `TargetingStrict` 48, `HasEnchantment` 41, `HasHex` 31.

### What it takes from layer 1 at run time

HeroAI does not copy a skill's mechanics into its record. It reads them from the client's record
as it decides: energy, adrenaline, health cost, activation, aftercast, recharge, the chain step,
and the type again. Its record adds only the judgement.

`RequireWeapon` repeats layer 1 as well: the record's weapon mask at +0x24 says the same thing.

### How a cast is decided

1. **The bar is put in order once** (`PrioritizeSkills`): by `Nature`, in a fixed list of 27
   levels with interrupts near the top and plain offence at the bottom; then by `SkillType`, 19
   levels; then by chain step.
2. **The bar is walked in that order and the first skill that passes is used**
   (`FindCastableSkill`).
3. **Each skill is checked cheapest first** (`IsReadyToCast`): recharged; the caster is not
   casting; adrenaline; silencing effects; energy after cost modifiers; health sacrifice floors;
   then a target is found (`GetAppropiateTarget`); a hex is never put on a spirit; the chain step
   fits the target; the target does not already carry the effect; then the record's own conditions
   (`AreCastConditionsMet`).
4. **The record's conditions are "all must hold"**: the count switched on must equal the count
   that hold.

It decides and asks for a skill to be used. It does not apply one.

### What the JSON record takes from it

HeroAI's record, as it stands (decision 2; the owner, 2026-12-01: "we have the answer heroai gicves
for the skills"). Its answers are not reopened here.

| field | taken as |
|---|---|
| `SkillType` | the record states it, as HeroAI's does: the 29 values |
| `TargetAllegiance` | one list, the 44 values |
| `Nature` | the 28 values; the factory orders a bar by it as `PrioritizeSkills` does |
| `Conditions` | the 58 fields, each with HeroAI's default, so a record states only what differs; `RequireWeapon` among them |
| `CoordinatesViaWhiteboard`, `SkillLock`, `SkillLockAftercastMs`, `SpikeLock` | the four flags for bodies acting together |

What HeroAI keeps in code and not in the record is the factory's to port with it:

| what | where it is in HeroAI |
|---|---|
| the rule for a skill whose record sets `UniqueProperty`, 61 records | `AreCastConditionsMet`, about 50 comparisons by skill |
| how a `TargetAllegiance` value picks a body | `GetAppropiateTarget`, about 240 lines |
| the order of natures and types | `PrioritizeSkills`, two lists |
| the table's size | `CustomSkillClass.MaxSkillData` is 3,433 |

## The wiki data

Fetched on 2026-11-30 from `https://wiki.guildwars.com/api.php`: every page that uses the skill
form, with its source text. Recounted on 2026-12-01: 63 saved answers in `research/wiki-skills/`
and 2,347 records in `research/wiki-skills/parsed/skills.json` (2,225 in the game today, 75 never
shipped, 45 removed, 2 unmarked). `research/` is ignored by Git, so a fresh clone has neither. The
wiki blocks addresses that ask too much: the saved answers are the copy to work from.

The fetch and the reader are `tools/fetch-wiki-skills.py` and `tools/parse-wiki-skills.py`. They
are Python and are not committed; the owner's rule is that tooling is Rust.

A record holds the wiki's fields as it writes them: name, id, profession, attribute, type, target,
range, area; energy, activation, recharge, adrenaline, sacrifice, upkeep, overcast; what it
`causes`, `removes`, `requires` and `prevents`; the full and the concise description; every scaling
number with its two ends; and the number table, which names each amount ("Duration", "Damage").

That number table is the wiki's own form of Rurik's `scale_means`: 65 of Rurik's 83 rows took
their label from it.

The counts the earlier research made over these records (how many carry a label, how many
distinct labels) were not repeated and are not carried here.

## What the earlier research got wrong

| it said | what was found |
|---|---|
| the skill table holds costs and timings and no presentation | it holds six visual ids, three icon ids and three text ids |
| the only full copy of the table is Preforged's, from 2022, at 160 bytes | a 164-byte dump of 3,495 rows from a current client is in Preforged's distribution |
| HeroAI's skill type is its own | it is the record's type field, typed again |
| HeroAI is a decision system, one source among five | by the owner's decision it is the model for the skill's configuration |
| "no server describes a skill without code written for that skill" | Rurik describes 83 as data rows read by generic code |
| it did not ask where a value on the wire comes from | the visuals, the projectile and the radius are fields of the record |

## What is not known

| # | what | why it matters |
|---|---|---|
| 2 | **What `effect1`, `condition`, `effect2`, `const_effect` and the unnamed bytes hold.** No source decodes them, and the dump's own header calls them "raw/unresolved". | they are in every row and may be layer 2's data |
| 3 | **Where a ground visual and a body mark come from.** Neither is in the record. | they are sent by number; today they are typed by hand from recordings |
| 4 | **Projectile speeds.** | the flight time on the wire is distance over speed |
| 5 | **Range in units.** The record has two bits. | every cast checks it |
| 6 | **How many skills a set of labels covers.** Rurik reaches 350 of 1,333 with 15 labels. | it is the number the design rests on |
| 7 | **The owner's recordings of a cast cover two skills and three attack skills** (`recordings/client/feature/isle/own-skill.jsonl`, `practice-target.jsonl`, `master-of-damage.jsonl`, 2026-12-02). A refusal, a cancel, an interrupt and a maintained enchantment are still recorded only on builds 38797 to 38974 by other projects. | Rule 0: a recording on this build settles it |

## What was not read

| source | not read |
|---|---|
| Rurik | about 11,500 of 12,030 lines of `studies/skills/FINDINGS.md`; most of the cast, animation, monster AI and weapon studies; nine combat modules beyond their outlines; the hero's skill choice (`pick_skill`); its full skill table, which is not on this machine |
| Preforged | all but about 400 of 18,825 lines of `gw_world_simulation.h`; about 390 skill files beyond their ids; 475 of 485 documents; the recordings' contents |
| aeratemark's fork | `Rules.rs` and `Tests.rs` line by line; its combat files; its `recordings/` folder, so the recordings it cites are unchecked |
| the client research | its sound and particle documents; parts of its skill bar, tooltip and effect pages |
| Py4GW | 1,006 of 1,441 lines of its client research; HeroAI's `targeting.py`, `interrupt.py` and `utils.py`; the eleven record files line by line |

## The work

In the order the pieces depend on each other. The record comes first; the factory is built
against it.

| # | piece | what it is | what it needs first |
|---|---|---|---|
| 1 | **The record's fields.** | Every field of the JSON record, named, with its type and its allowed values: layer 1's fields from the table above, layer 3's from HeroAI's record, layer 2's vocabulary. The game's skills must pass through it and back with nothing lost, so a column no source decodes is carried as it is. | |
| 2 | **The game's skills, generated.** | A Rust tool that writes layer 1 for every skill from the skill table inside the owner's own `Gw.exe`. The reader is built (`game/src/DataStores/SkillTable.rs`, 2026-12-01); writing the JSON waits for piece 1. | piece 1 |
| 3 | **HeroAI's records, carried over.** | The 1,362 records as layer 3 of the same rows. | piece 1 |
| 4 | **What each skill does, filled in.** | Layer 2 for the game's skills, from the wiki's number tables and labels, Rurik's 83 rows, Preforged's families and aeratemark's 44 scripts. This is the long piece, and it is done skill by skill. | piece 1 |
| 5 | **What the record lacks today.** | A ground visual, a body mark, a projectile's speed and a range in units, as fields. | issue 63 |
| 6 | **The skill factory.** | The code that reads a record and carries the skill out. Every message it sends is ported from a source or a recording (Rule 0); "The messages" says which source holds which. It is a game-mechanics commit, never mixed with infrastructure (rule 2). | pieces 1 and 2; issue 62 |
| 7 | **The client's side.** | `Kryta.dll` gives the client the record of a skill its own table does not have. Which client functions read the table is in the client research's report. | piece 1 |

### Where the work stands (2026-12-01)

| piece | state |
|---|---|
| 1. the record's fields | built: `game/src/Skills/Record.rs`. The file is `skill.json`, one folder for each skill (`docs/decisions/0019-a-skill-is-a-folder.md`). `effect` holds what the wiki states - what each amount means and what is caused, removed, needed and prevented; it grows as what a skill does is designed |
| 2. the game's skills, generated | done: 3,499 skills under `config/flavors/Vanilla/World/skills/`, from the owner's `Gw.exe`, by `kryta-skill-seed` (`tools/skill-seed/`) |
| 3. HeroAI's records, carried over | done: 1,360 skills carry HeroAI's record. Its files hold 1,362 records: one names a skill no name list holds (`Ebon_Battle_Standard_of_Power`) and was not placed, and one skill is recorded twice, where the later record is the one kept, as it is in HeroAI |
| 4. what each skill does, filled in | written (2026-12-02): the `does` section of 3,051 skill files states it in the terms of the mechanics model (`docs/port/31-mechanics-model.md`, "How a skill states what it does"), from the skill census, by `kryta-skill-does`; the terms are the pack's `terms.json`. What each term carries is stated for some uses and kept in words for the rest. The wiki's own data stays whole in `wiki` and `effect` |
| 5. what the record lacks | not begun; it is the mechanics model's to say what a skill needs beyond its record |
| 6. the skill factory | built as far as it was asked for: a skill is defined in JSON, read and checked at start-up, its amounts at a rank and its kind of cast are worked out from the record, and HeroAI's record is typed: its 29 types, 44 targets and 28 natures as values, its 58 conditions as fields with HeroAI's defaults (`game/src/Skills/`). What a skill does is defined against the mechanics model, which is designed first (owner, 2026-12-01; issue 64); the wiki data it will be filled from is whole in each file. A player's own use of a skill is built from the retail recordings of 2026-12-02 (`Spell.rs`, `SpellHandler.rs`; 2026-12-03): the checks against the bar, the recharge, the Energy and a living target, the order, landing, aftercast and recharge messages, and the lasting effect of a skill `effects.json` names (Putrid Bile, Seven Weapon Stance). Not built: a character's own bar and attribute ranks (the load sends neither), refusal messages (none recorded on this build), attack skills and adrenaline, damage, the skill clauses other than a lasting effect, interrupts |
| 7. the client's side | not begun |
| 8. categories | done (2026-12-02): HeroAI's three fields were judged not enough by the owner, so the skill census found the questions the data holds (`docs/port/30-skill-census.md`). 23 questions, from what puts a skill into play to whether its lasting effect helps or hurts its carrier, are stated in the pack's `categories.json` and answered in the `categories` section of 3,050 skill files by `kryta-skill-categorise`; a skill naming a question or answer the pack lacks stops the load (`game/src/Skills/Categories.rs`). HeroAI's record stays beside them in `usage` |


## What the owner has not decided

Each is a row in `docs/port/20-open-issues.md`, "The skill system".

| issue | question |
|---|---|
| 62 | the recordings of skills, combat and enemies, which the checklist does not hold |
| 63 | where a ground visual, a body mark and a projectile's speed come from |


## Recordings this subject needs

None exists. They are listed here until they are written into
`docs/port/27-recording-checklist.md` (issue 62).

| # | what is done in the client |
|---|---|
| 1 | a spell with a cast time; a skill with none; a melee attack skill; a bow attack skill |
| 2 | a cast refused for lack of energy, and one refused while the skill recharges |
| 3 | a cast cancelled by moving |
| 4 | an enchantment that runs out, and a maintained one that is dropped |
| 5 | the same condition applied twice |
| 6 | a spell with a projectile, and an area spell that lasts |
| 7 | an enemy notices the player, chases, gives up and walks back |
| 8 | an enemy casts on the player, and the player dies |
| 9 | one cast, seen from a second account |
