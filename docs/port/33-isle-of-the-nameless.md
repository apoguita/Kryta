# The Isle of the Nameless: the first map with NPCs and mechanics

**Status (2026-12-03):** researched and recorded. Built: step 1 - the isle's 99 NPCs, 15 gadgets, 9 map objects and 2 ground items standing where retail first created them, told to a client in retail's order at load and by range while it walks (`config/flavors/Vanilla/World/maps/unplaced/280/agents.json`, `game/src/Districts/Sight.rs`), checked field by field against the recording and not yet judged by a client; and, for the player's side, the students' circles and the torches putting their effects on a player, and the player's death and return (steps 3 to 5 below). No NPC moves, fights or talks yet. The owner chose this map as the first to replicate ("it has
practice dummies, it has conditions and hexes masters, it has gadgets and mechanics that we can test",
2026-12-02). This page is what is known of it, what the sources already show of its wire, the order it
can be built in, and the recordings it still needs. It is issue 66 of
`docs/port/20-open-issues.md`.

## The map

The Isle of the Nameless is map 280, an explorable reached over a bridge and through a portal from the
Great Temple of Balthazar, the PvP outpost, map 248. The two share one terrain file, 165811: the isle
and the temple are two arrival points 2,205 to 2,734 units apart on one walkable mesh (Rurik, measured
on the wire; `docs/evidence/isle-of-the-nameless/rurik.md`, section 1). This pack already holds both
records and the isle's arrival point, (-6036, -2519) on plane 0, which is retail's
(`config/flavors/Vanilla/World/maps/unplaced/280/`).

The wiki calls it the area "dedicated to the introduction of basic game mechanics to new players".
Party size 8. Practice targets "do not yield experience or loot". A PvP copy of it exists with the same
layout and NPCs, PvP skills and the Flux (`docs/evidence/isle-of-the-nameless/wiki.md`, section 1).

**The map file holds no NPC.** Every NPC, creature and gadget on it is created by the server, and a
creature whose definition was never sent crashes the client (Rurik; `rurik.md`, section 2).

## What is on it

From the wiki (`wiki.md`, sections 2 and 3), about 64 things on the isle:

| what | how many | what it shows |
|---|---|---|
| speaking masters (Winds, Paths, Resurrection, Combat, Magic, Area Effects, Conditions, Items, Blocking, Bows), The Guide, the Ferry Captain, the Guard | 13 | dialogue trees, quoted whole; the Master of Winds casts skill 160 on a visitor |
| fighting masters (Damage, Axes, Hammers, Spirits, Lightning, Energy Denial, Hexes, Healing, Enchantment, Survival, Interrupts) | 11 | each fights with named skills; each returns "after two minutes, with full health and energy, at the location he was defeated" |
| the Master of Damage | 1 | does not attack; 590 Health, 30 Energy, 60 armour; reports damage per second every 5 seconds; stops on /bow; "will automatically heal before dealt lethal damage" |
| students of a condition (Poison, Crippled, Bleeding, Deep Wound, Burning, Disease, Weakness, Blind, Dazed, Cracked Armor) | 10 | "If you stand near the circle around the Student of X, you will be inflicted with the X condition" |
| practice targets (Practice Target; Adjacent; Adjacent to Foe; Nearby; In the Area; Suits of 60, 80 and 100 Armor; Short Bow, Recurve and Longbow targets) | 11 kinds | stationary, fleshy, no skills; the hostile ones come back after 30 seconds |
| torches | 3 | a look-only enchantment (30 s), a look-only hex (30 s), a hex with -1 Health degeneration (10 s), "reapplied approximately every 2 seconds" while adjacent |
| the Master of Items' gadgets: repair kit, lever, trebuchet, flag, Obelisk Flag Stand, Tower Flag Stand | 6 | the obelisk turns back to the enemy "30 seconds after you capture it"; Obelisk Lightning "actually inflicts 42" |
| the Zaishen Chest and the Zaishen weapon masters | 7 | keys, Blessing of War |

The wiki's table of about 45 mechanics, each with the NPC that shows it, is `wiki.md`, section 3. The
temple's 37 NPCs are there too.

## What the sources show of its wire

Three readers on 2026-12-02 read the sources; the owner's own recordings of the same day decide
between them. The files are the record; this is the way in.

| source | what it holds | file |
|---|---|---|
| **the owner's recordings, 2026-12-02** | tests 22-31 of `docs/port/27-recording-checklist.md` on the live game: the arrival and a tour of the whole isle, a dialogue, the gadgets, attacks on the suits and the Master of Damage, a skill of the player's own, the ten students, the three torches, the Master of Hexes until death and the return | `recordings/client/feature/isle/`; `docs/evidence/recordings-2026-12-02/isle-*.md` |
| **Preforged's retail captures** | full visits of map 280: 8 packet logs, NPC and gadget snapshots, 31 creature definitions | `research/preforged/bin/`; `sources.md`, sections 3 and 4 |
| **Rurik's isle study** | six captures (not on this machine) and their decodes: the roster, the damage formula, effects, death and respawn, the skill cycle, projectiles | `rurik.md` |
| **aeratemark's fork of this tree** | the most complete NPC creation and resurrection of any project, in retail's order. No gadget, no isle content | `sources.md`, section 1 |

What the recordings show (the evidence file and its sequence numbers are in brackets):

- **Arrival.** The isle's server creates the map objects and gadgets first, then the player, then
  `0x018E`, then the NPCs within range. Everything else is created and removed as the player walks:
  living agents, gadgets and ground items at about 5,000 units, map objects at about 10,000. One tour
  saw 128 agents: 102 NPCs, 15 gadgets, 9 map objects and 2 ground items, of 44 definitions
  (`isle-arrival-dialogue-gadgets.md`, A.3-A.5). Every agent, with its first create, is in A.8 and
  A.10, and as JSON in A.11 - the input of the map's NPC file. Names are matched by reasoning, not read.
- **An NPC is created** with `0x0056` and `0x0057` (the first time its definition is used), `0x009B`,
  `0x00F0`, `0x0020` (type 1), one `0x0161` + `0x015A` for each item it holds, and `0x006D`, always.
  A re-creation carries no definition; one that is walking carries its velocity and destination (A.4).
- **The kinds of `0x0020`**: 1 a living agent, 2 a gadget (after `0x0107` or `0x0108`, followed by
  `0x0115`), 3 a map object (followed by `0x0111` and `0x010E`), 4 an item on the ground. This tree's
  builder fixes two fields at the player's values; retail's differ by kind (A.9).
- **An attack**: the client sends `0x80C1` (the target) and `0x8026`; each swing is `0x00A0` [1],
  `0x00CF` (adrenaline) and `0x00A3` kind 16, or 17 for a critical, with the loss as a fraction of the
  maximum. An NPC's maximum Health is sent once, with the first hit. No kind 10 or 34 is ever sent
  (`isle-attacks-and-skill.md`, tests 23 and 24).
- **Damage** fits Rurik's formula on all three suits, with strike level 68 for rank 16 under Seven
  Weapon Stance; the weapon's own range cannot be read from the file (test 24).
- **An NPC's death** is `0x00F1` dead and `0x0026` 8; its return, exactly 30.000 s later, is `0x00F1`
  [agent, 0], `0x00A2` 55 = 1.0 and `0x0026` 9 (test 23). The Master of Damage instead heals in full
  before a lethal hit and reports damage every 5 seconds on the team channel (test 27).
- **A student's condition has no caster on the wire.** It is one `0x0042` [player, skill, rank 0,
  effect id, seconds] when the player is about 100 units from the student, renewed with `0x0043`
  every 3,000 ms while the player stays, and ended with `0x0044` one duration after the last renewal.
  The torches work the same, at 114-144 units (`isle-conditions-torches-death.md`, tests 25 and 26).
  The effect ids, durations, status bits and Health regeneration are a table there.
- **An NPC using a skill** on the player is `0x00A0` 60 [caster, target, skill], about a second later
  `0x009F` 58, `0x00A0` 20, the effect and the regeneration change - not the player's own skill cycle.
  **The player's own skill** is `0x00E4` (with the Energy taken), `0x00E5` (with the recharge),
  `0x00E3` and `0x00E6` at the recharge's end (test 31; test 29).
- **The player's Health is never sent** while it falls: the client computes it from the hits and the
  regeneration rate. **The player's death** is 17 messages in one tick - Rurik's seven and ten more,
  among them every effect removed and a 10-second countdown; **the return** is 10.1 s later at a
  resurrection point, message for message aeratemark's resurrection, with the death penalty taken
  from base Health (test 29).
- **Dialogue**: the client's `0x8039`; the server walks the player to the NPC, then sends a page
  (`0x0080` body, `0x0081` sender, one `0x007E` per button, `0x009F` 12); a choice is `0x803B`, also
  for links inside the body text (`isle-arrival-dialogue-gadgets.md`, B).
- **Gadgets**: `0x8051` uses one, `0x803F` picks up an item, `0x802E` drops what is held; the
  trebuchet, the flag and the obelisk are traced step by step in C.

Settled by the recordings: maximum Health at the first hit, not at creation; `0x006D` always sent; a
gadget's `0x0020` is type 2 and a map object's type 3. Contradicted: an NPC's death has no `0x00A2` 44
or `0x003E` on these bodies; a renewed effect is not silent (`0x0043`); bit `0x400` of the status word
marks a hex with degeneration, not "snared"; the obelisk hits for about 29, not the wiki's 42.

## The order it can be built in

Each step is one subject and ends with a client judging it. Each step's packets go into
`docs/port/09-parity-audit.md` as it lands.

1. **The isle with its NPCs standing.** Every creature of the retail snapshot created where retail put
   it, in retail's order, with its definition, model and name: a map file of NPCs for map 280 (the map
   setup, `docs/port/25-world-simulation.md`), the creation sequence ported from aeratemark's fork against
   the retail captures, and the bodies no player owns given a `Unit` (`game/src/Agents/Unit.rs`). Nothing
   moves or fights. This is also issue 58's first enemy.
2. **The practice targets.** A player attacks one: the attack, the damage by the formula, the target's
   Health told at its first hit, its death, and its return after 30 seconds.
3. **The students.** Standing in a circle puts the condition on the player: effects on a body (the
   mechanics model's lasting effects), `0x0042`, `0x0044`, `0x00F1`, and degeneration on the player's
   Health bar. **Built** for the player (`game/src/Agents/Effects.rs`, `DynamicObject.rs`, `Life.rs`;
   the circles are map 280's `effect_areas.json`), whether or not the Student stands there; not
   Weakness's attribute messages.
4. **Death and resurrection of the player**, at the isle's shrine. **Built**: the recorded death tick
   and the return at the recorded point (`Life.rs`; map 280's `resurrection_points.json`), without the
   area's agents retail streams in the return.
5. **The torches**, the first gadgets. Their effects on a player are **built** with the circles; the
   gadgets themselves are not created.
6. **The fighting masters**: an NPC using skills on a player - the enemy AI's first decisions.
7. **The speaking masters**: dialogue. **Built** for the Master of Combat, the one recorded: the talk's
   walk (`0x002B`, `0x002A`), its pages from map 280's `dialogues.json` with the buttons paced 150 ms
   apart, and every choice of the recording, the body's links among them (`game/src/Agents/GossipDef.rs`,
   `Handlers/NpcHandler.rs`); the page is not held for the walk's arrival, and the other masters have no
   recorded string ids.
8. **The Master of Items' gadgets**: lever, trebuchet, flag, obelisk. **Built** from test 30, as
   map 280's `gadgets.json` (`game/src/Maps/Gadgets.rs`, `game/src/Districts/Gadgets.rs`,
   `game/src/Handlers/GadgetHandler.rs`): the lever refusing, the repair kit, the trebuchet loaded and
   fired, the flag carried and dropped, the obelisk captured, turning after 30 s and striking with
   Obelisk Lightning. Not the shot's kill of the practice targets, which waits for step 2's death.

## The recordings it still needs

None. The owner recorded tests 22-31 on 2026-12-02, every step as written; the steps that do not show
in a file are the client's own (talking to the Master of Damage, a foe, is the first attack; leaving a
dialogue sends nothing). Test 23's practice target is a suit: the wiki counts the suits among the
practice targets.

## What is not known

- **Names.** The wire gives definition and model ids, never a name; each agent is matched to the wiki
  by position and kind, and 11 gadgets and objects are not matched (`isle-arrival-dialogue-gadgets.md`,
  A.8, A.12).
- **Fields with values and no meaning** in any source: the gadget and map-object messages (`0x0107`,
  `0x0108`, `0x010E`, `0x010F`, `0x0111`, `0x0112`, `0x0115` flags), `0x009F` kinds 3, 8, 11, 12, 21,
  22, 32, 39, 48, 58, 59, 60, 65 and 66, `0x00A0` kind 20, and the player's status bits `0x60000`.
- **The exact radius** of a student's circle and a torch: between about 100 and 133, and 114 and 144.
- **This character's maximum Health**: 460 before the death, 505 under Seven Weapon Stance; Energy
  regeneration sent as 0.66/21 where `body.json` gives 2/3 of a point a second.
- Monster skill bars and ranks, aggro and leash: the recordings show what was used, not the rules.
