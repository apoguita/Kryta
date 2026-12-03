# OpenGW, opengw-relay and ogwtoolbox: what their code implements

Read on 2026-12-03 from `research/opengw/` at OpenGW `0985de8`, opengw-relay `db54721` and ogwtoolbox
`95cf3fb1a` (`docs/research-sources.md`). Read only: nothing was built or run, and nothing in it has
been compared with a client. Paths are relative to each repository: `godot/` and `docs/` are in
`opengw/opengw/`, `code/OpenTyria/` is in `opengw-relay/`, `GWToolboxdll/OpenGW/` is in `ogwtoolbox/`.
`docs/port/17-research-code-feature-inventory.md` carries the summary rows; this page carries the
detail they stand on.

## How the three fit together

```text
Gw.exe  <-- 127.0.0.1:6112 -->  opengw-relay (C, OpenTyria fork)  <-- TCP 127.0.0.1:6620 -->  OpenGW (Godot engine)
   ^ ogwtoolbox DLL inside the client
```

- **The relay** is OpenTyria with three commits on top. It still does login, character select, the
  map load and pathing itself. Every client message on its forward list goes to the engine
  (`GameSrv.c:1989-2057`); the engine's messages come back and the relay packs and sends them.
- **The bridge is one TCP connection**, not UDP as the READMEs say: the relay listens on 6620 and the
  engine connects (`RelayCheck.c:95-99`, `GameSrv.c:2343-2361`; `godot/modules/bridge/bridge_node.gd:113-116`).
  A frame is `[u32 length][payload][u32 instance tag]` (`RelayCheck.c:145-257`).
- **The engine writes Guild Wars server messages itself**: a u16 header and the fields in OpenTyria's
  `msgdefs.c` layout (`godot/modules/bridge/wire.gd:2-6,54-64`), then a u16 target (0 = everyone in the
  instance, else one player). The relay checks the size against `msgdefs.c` exactly and packs it with
  OpenTyria's own encoder (`GameSrv.c:2180-2211`). `tools/wire/fmt_check.py` checks the engine's
  layouts against `msgdefs.c` field by field.
- **The engine is the game**: one map at a time, one process, one player (`godot/players.gd:47-52`;
  co-op is a design note with no code, `docs/COOP.md:3`). A zone change reloads the scene
  (`godot/main.gd:376-377`). It has no server tick: actors run on the engine's physics frame and AI
  decides every 0.25 s (`godot/party_ai.gd:49-62`).
- **The DLL** draws some windows itself and gates itself to loopback only. It is client-side.

## Where its facts come from, by its own notes

- `docs/RULES.md` (485 lines): numbers and formulas with a source on each row - "exe" (the author's
  client, with an address; about 13 rows) or "wiki" (a page title; about 198 rows) - and where the
  engine applies each.
- `godot/opengw-core/constants.json`: about 407 tunable values, each with a `status`: exact 170,
  gap 67, inferred 56, guess 54, design 41, and a few others.
- Wire sequences cite "protocol notes" and "live log" counts - the author's own captures, which are
  **not** in the repository, nor are `DATA-SOURCES.md`, `GUESSES.md`, `MECHANICS.md` or the
  `wire-ledger.table.md` the code cites.
- Skills are read from the user's own client: the 164-byte skill table and the description text
  (`godot/convert.gd:534-551`, `godot/content.gd:610-655`). No skill number is kept in its files.
- Map content: placements hand-fitted from wiki map images "about +-500 game units"; creatures and
  levels from a wiki scrape; portal points copied from GWToolbox++; drop chances "AUTHORED GUESSES".
- Hero skill choice is a port of Py4GW Reforged's HeroAI (`godot/heroai.gd:1-5`), reading HeroAI's own
  per-skill files (`godot/heroai_table.gd:1-5`).

## The body: health, energy, adrenaline

- Health and maximum health are integers on `godot/body.gd:13-14`.
  - A player's maximum is the level table: 100 at level 1, +20 per level (`opengw-core/progression.json`;
    `docs/RULES.md:36`, wiki "Health").
  - Runes, insignias and armour are added, and the result is never below 1 (`godot/player.gd:1693-1696`).
  - Death penalty and morale scale it: `round(full*(100-dp)/100) + round(full*morale/100)`
    (`godot/body.gd:153-158`).
  - A skill's health bonus is added on top each frame (`godot/effects.gd:1656-1683`).
- A creature's maximum is `20*level + 80`; level-1 foes outside the starting area have 80
  (`godot/actor.gd:90-95`; `docs/RULES.md:37`, wiki "Level"). A creature row's own value wins.
- Regeneration and degeneration are pips (`godot/effects.gd`).
  - Each source adds pips (`:14, 22`).
  - Positive and negative pips are capped at 10 each, then summed (`regen_pips`, `:368-389`;
    `docs/RULES.md:66`).
  - Every frame, health changes by `pips * 2.0 * dt` (`:1607-1620`).
  - Natural regeneration, for the party only: +1 pip after 5 s out of combat, then +1 every 2 s, up to
    7 (`:1490-1507`; wiki "Health").
  - Conditions' pips: bleeding -3, poison -4, disease -4, burning -7 (`constants.json` `conditions`).
- Energy: 20 + armour + Energy Storage + focus, scaled by death penalty and morale
  (`godot/player.gd:83-111`). It moves at `net_pips/3` per second, and overcast recovers 1 point every
  3 s (`:393-396`).
- Adrenaline is kept per skill. It gains 25 per hit (a GUESS in its own words, `godot/skills.gd:414-417`)
  and 1 per 1% of health lost (`godot/body.gd:250-251`). It drains after 25 s.
- Death penalty: 15% per death, capped at 60%; 1% is removed per 75 XP; none in pre-war maps
  (`godot/player.gd:1798-1829`).

## Combat, skills and effects

- One damage path for every body (`godot/body.gd:216-260`): immunity, redirects, caps, health down,
  adrenaline, the "hp" event, death at 0.
- Hits and misses: the attacker's miss chance, then the target's block (`godot/combat.gd:13-22`).
- Damage is `roll * 2^((strike_level - armour)/40)`; a critical hit is the maximum against armour
  minus 20 (`godot/body.gd:423-452`).
- Armour by hit location (`:395-420`). Creature armour is `3*level` plus a profession bonus
  (`godot/actor.gd:98-100`).
- Attacks: the weapon's interval, and the hit lands halfway through (`godot/player.gd:1244-1264`).
- Skills come from the client's table, run in one of three ways (`godot/skills/records.json`, 1,032
  rows):
  - 964 by rule keys parsed from the English description (`godot/desc_rules.gd`, 2,951 lines);
  - 57 by effect records;
  - 11 by script.
  - Anything else is cast generically by type, logged "approximate".
- A skill use (`godot/player.gd:929-1189`):
  - checks in order: outpost, knockdown, queue, recharge, cost, weapon, chain, range;
  - then cast time, energy and overcast, recharge from the use, aftercast, finish;
  - an interrupt keeps the recharge running.
- Effects (`godot/effects.gd`):
  - conditions are refreshed, never stacked, and the most recent is removed first;
  - for boosts the strongest counts;
  - one stance, one preparation and one weapon spell at a time;
  - spirits, minions, wards, wells and traps are stand-ins, by its own words
    (`godot/spirit.gd:1-6`, `godot/minion.gd:1-7`).
- Tests: `godot/tests/test.gd` (255 scripted in-game tests, run with flags, e.g. `--regentest` at
  `:8701-8718`) and headless checks of the data tables and knobs.

## The world

- Foes:
  - placed from `placements.json`, or generated per explorable from `creatures.json`
    (`godot/modules/foes/gen_foes.gd`);
  - they come back on every zone entry.
- Aggro:
  - one radius of 1,000 units, no line-of-sight check and no facing (`godot/actor.gd:8-9,833-851`);
  - the whole group joins, and so do nearby groups of the same model;
  - leash 2,024 units ("guess"); re-aggro calm 10 s ("gap").
- Pathing: A* over the map's trapezoids plus a funnel (`godot/nav_mesh.gd:322-456`). The map is read
  from the user's `Gw.dat` (`godot/archive.gd`, `godot/convert.gd`).
- Party: heroes and henchmen generated by the heroes module, driven by the HeroAI port
  (`godot/party_ai.gd`, `godot/heroai.gd`).
- Items:
  - weapon, armour and off-hand stat tables in code;
  - drops rolled from `drops.json` with guessed chances;
  - storage of 40 slots shared by every character on the install (`godot/storage.gd:1-11`).
- Quests:
  - givers, objectives (talk, kill, enter, open, pick, charm, skill), rewards and failure
    (`godot/quest.gd`);
  - dialogue is short summary text; `dialogue.json` is empty.
- Saves are per character, in `user://saves/<name>.json` (`godot/save.gd:1-28`).
- Configuration:
  - content is JSON in modules (`docs/MODDING.md:38-109`, `godot/content.gd:256-389`);
  - rows merge by id, with `_patch` and `_delete`;
  - tunable values are `{id, value, lo, hi, status, where, note}` rows read clamped
    (`godot/content.gd:803-810`);
  - behaviour code runs only from a module that declares `"code": true`, answering named hooks.

## What the client is sent, by feature

Each sequence is the order the engine (or the relay) sends; file and line are where it is built.
None of these sequences was checked against a recording here.

| feature | sequence | where |
|---|---|---|
| load, the engine's part | "notes" the relay holds and replays into OpenTyria's load: the body (`0xAE`, `0x56`, `0x57`), `0x9F` 42 max health, `0x9F` 41 max energy, `0xA2` 43 energy regen, `0x9F` 36 level, `0x37`, `0xE9`, optional `0x22`, then `0x9C` morale last, which releases the load | `bridge_node.gd:496-508`; relay `RelayCheck.c:279-426` |
| load, the relay's changes | cartography begin `0x8B [64, 128, 0]` before load finish (height a GUESS); the player's `0x20`, then the body; `0x22` waits for the driven agent's `0x20` | `GmPlayer.c:244-254`, `GameSrv.c:1514-1590` |
| travel | the engine sends `0x1A6`; the relay sends `0x28`, then `0x1A6`, then `0x99 [map, 0]`, "the order retail sends" | `GameSrv.c:1332-1387, 2152-2176` |
| movement | the relay answers `0x3D` key walk with `0x2B [agent, mult, key]`, then `0x29` (multiplier 0.66 for keys 4-6, 0.75 for 7-8); `0x47` with `0x2C`, then `0x28`; others' moves are `0x2B` on a speed change, then `0x29`, then `0x25` | `GmAgent.c:337-588`; `bridge_node.gd:1119-1130, 1909-1941` |
| foe spawn | `0x56` once per kind, `0x20`, `0x27`, `0x9F` 42, `0xF0 [id, 0]`, `0x35` | `bridge_node.gd:1870-1902` |
| neutral NPC | `0x56`, `0x57`, `0x20`, `0x9B` (the name, marked GUESS) | `merchant_wire.gd:28-42` |
| foe death | `0xF1 [id, 16]`, `0x26 [id, 8]`, `0x21` after a delay | `bridge_node.gd:2040-2077` |
| player death and return | `0xF1 16`, `0x2D`, `0x26 [p, 4]`, then `0x180` countdown; on return `0x17E`, `0x2C`, `0xF1 0`, `0xA2` 34 = 1.0, `0xA2` 33 = 1.0, `0x9F` 41, `0xA2` 43, `0x26 [p, 5]` | `bridge_node.gd:1433-1496` |
| melee hit | `0xA0 [4, attacker, target, 0]` at the swing; at the hit `0x9F [1, attacker]`, `0xA3 [16 or 17 crit, target, cause, -amount/max]`; health `0xA2 [34, id, fraction]`, `0x9F` 32 at full; miss `0x9F 1`, `0x9F 3`; block `0x9F 1`, `0xA0 [19, ...]` | `bridge_combat.gd:131-204` |
| ranged hit | `0xA0` 4 and `0xA4` at release; `0xA7`, `0xA3`, `0x9F 1` on landing | `bridge_combat.gd:120-161` |
| health and regeneration | health as a fraction `0xA2 [34]`; maximum `0x9F [42]`; regeneration as a rate `0xA2 [44, id, pips*2/max]`; condition and enchantment bits `0xF0` | `bridge_effects.gd:129-181` |
| energy | `0xA3 [52, +-delta/max]`; `0x9F` 41 and `0xA2` 43 when maximum or regeneration change | `bridge_combat.gd:164-178`, `bridge_node.gd:1239-1252` |
| spell cast | start `0xA0 [60]` or `0x9F [60]`, `0xA2 [61, cast time]`; finish `0xE4`, `0x9F 58`, the effect, `0xE3`, `0xE5` recharge, `0xE6` recharged; interrupt `0x9F 59`, `0xE2`, `0xE3` | `cast.gd:95-196` |
| attack skill | `0xD2` if adrenal, `0xA0 [50]`, `0x9F [46]`, `0xE4`, `0xE3`, later `0xE5`, `0xE6` | `cast.gd:111-117, 220-228` |
| effects | `0x42 [agent, skill, 0, number from 3, seconds]`, `0x9F 6` per aura; renewed `0x43`; ended `0x9F 7`, `0x44` | `bridge_effects.gd:57-212` |
| adrenaline | `0xCF` gain, `0xD0` drained, `0xD2` spent | `cast.gd:234-247` |
| chest drop and pickup | `0x161`, `0x135`, `0x15A`, `0x168`, `0x20`, `0x115`; pickup `0x159`, `0x13E`, `0x21` | `godot/modules/chests/chest_wire.gd:34-127` |
| merchant | `0x84`, `0xF9`, `0xC4`, `0xCA [1, 1.0]`, `0x85 [1]`, `0xCA [11, 1.0]`; `0xCC` done, `0xC6` refused (prices GUESS) | `merchant_wire.gd:73-104` |
| skill trainer | `0xC4`, `0xE0` pages, `0xCB [10]`; purchase `0xEE [13, -1]`, `0xDC`, `0x1C` | `skill_trainer_wire.gd:32-50`, `skill_shop.gd:71-73` |
| NPC dialogue | `0x80` body, `0x81 [npc]`, one `0x7E` per button | `bridge_node.gd:1578-1585` |
| quests | accept `0x49`, `0x4C`, `0x4C`; step `0x54`, `0x4C`, `0x51`; reward `0x4D`, `0x4C`, `0x52`, xp, `0x52`, `0x4A` | `quest_wire.gd:102-137` |
| hero joins | `0x74`, `0x56`, `0x57`, `0x59`, `0x161` per worn item, `0x20`, `0xAE`, `0x6E`, `0x9F 42`, `0x35`; later `0x37`, `0xB7`, `0x144` (GUESS), `0x72`, `0x9B`; then `0x1C3`; bar `0xDA`, `0x9C`, `0xDC`, `0xD9`; leaving `0x75`, `0x1C4`, `0x21` | `ally.gd:225-445`, `bridge_node.gd:1688-1711` |
| party | `0xB0 [player, size]`, then `0xB1 [player, player]` | `bridge_node.gd:1279-1285` |

The relay drops anything that would break one of the author's "crash rules" (F1-F70, `RelayCheck.c:461-734`;
`godot/modules/bridge/wire.gd:110-232`). Examples:

- F1: no message for an agent that was never created, or was removed.
- F7: no skill id above `0xDAA`.
- F14: a coded string must start with a word of `0x100` or more.
- F13: `0x20` with a type of 1-4.

They are client facts the author measured, with client addresses in the comments; the ledger they
come from is not in the repository.

## The DLL (ogwtoolbox)

The Guild Wars Toolbox++ fork, with OpenGW's windows added and the live-server modules removed. What
matters for a server is where the DLL stands in for a server message:

- **The capture dialog.** The server sends `0xD4` open, `0xD7` the skill cards, `0xD8` bosses and
  `0xD5` close. The DLL swallows them and draws its own book; the reply is the client's own
  `0x5B [skill]` or `0x5A` (`GWToolboxdll/OpenGW/OpenGWTomeBook.cpp:29-43, 228-335`).
- **Party portraits** are drawn by the DLL because the engine's heroes have no client hero record
  (`OpenGWPartyBar.cpp:190-193`).
- **On-screen cues** travel as chat text starting `#kit|` and are swallowed by the DLL
  (`Kit.h:120-133`).
- **The HUD** is rebound by writing the client's player number after a `0x22` control switch
  (`OpenGWControls.cpp:50-79`).

Client facts in its code, for `Gw.exe` build 39112 (`OpenGWLogger.cpp:241-271`, `MessageDecoder.h:15-176`):

- **The client's message descriptor tables:**
  - server-to-client at codec+0x2C, 12-byte entries;
  - client-to-server at codec+0x1C, 8-byte entries.
- **The descriptor word:** bits 0-3 are the type, 4-7 the size code, 8-23 the count.
- **The chat literal form.**

## Differences from Kryta found while reading

- `0x01A6`:
  - OpenTyria's `msgdefs.c:4659-4667`, which the relay and engine use, packs it as 39 bytes:
    blob 24, dword, byte, word, byte, dword, byte.
  - Kryta's table row and builder send 46 bytes (blob 24 and five dwords, `Tables.rs:632`,
    `MiscPackets.rs:106-126`).
  - Travel works on the client with Kryta's form, so this is recorded, not acted on.
- `0x005E`: Kryta's table row says 10 bytes (two dwords, `Tables.rs:304`). Kryta's builder already
  writes 5 (word, byte, `ChatPackets.rs:25-153`), as OpenTyria's `msgdefs.c:2389-2393` does. The row
  and the builder disagree.
- `0x00E9`, `0x00EE`, `0x00F1`, `0x0026`: the engine uses them for the experience record, a change to
  one of its fields, dead or alive, and the agent's kind. Kryta's table names them factions, faction
  update, effects and flags.
