# 34 - The world simulation: where it stands, and what comes next

This page is where the world simulation is resumed from. It states what exists today, what proves it,
how the work is done, and the next steps in order. It is a statement of today: a change that moves any
of it updates this page in the same commit.

## How we got here

The first attempt put mechanics in - combat, effects, NPCs, gadgets, sight - before the simulation they
live in was designed, and placed their JSON where nothing had decided it should go. It was rejected and
removed: `fa69d7cf` returns the code to `0420507d`, before any of it, and keeps the research, the
recordings and the skill factory. The attempt itself is still in the history at `fea20919`.

The simulation was then started again from its base: the running copy of a map, built to the
reference's contracts, with **no mechanics at all**.

## What exists today

| commit | what it does | proven by |
|---|---|---|
| `0c3a723f` | The reference's session and update contract. A socket does the handshake, then only reads, frames and queues messages, and writes what its session queued (`game/src/Server/WorldSocket.rs`). Every handler runs in the world's update: `WorldSessionMgr::UpdateSessions` with the world's filter, then each copy somebody is inside with the map's filter, then each player's update, then the copy's clock (`game/src/Server/WorldSessionMgr.rs`, `World::update`, `World::update_maps`). Which message runs where is the reference's `ProcessingPlace` column (`WorldSession.rs`, `processing_place`). Shutdown kicks every session and unloads them. | the owner ran the stack on a client: it works. Workspace tests; three of the four live tests. |
| `3682c4d9` | The running copy holds its players' bodies. A body is its session's from the entry point until the players answer, then the copy's (`Map::AddPlayerToMap`) until the player leaves (`Map::RemovePlayerFromMap`); every walk, report, stop and tick reaches it through the copy (`RunningCopy::with_body`). | workspace tests, the live reconnect and arch tests. **Not yet seen on a client.** |
| `0a20e9d7` | `0x0021`, `0x005A`, `0x00B0` and `0x00B1` at the client's own lengths (6, 6, 5, 6 bytes). Without it a second player entering or leaving a copy crashes the other client at `Array.h(587)` (`docs/evidence/isle-of-the-nameless/crash-2026-12-03.md`). | workspace tests, the live arch test. **The two-player case is not yet seen on a client.** |

What a running copy is today (`game/src/Districts/Running.rs`): one outpost district or one party's
explorable (R3, R4), opened and disposed by `Districts`. It holds its players, their bodies, each
player's outgoing queue, and its own clock. It broadcasts to its own players only. It holds nothing else:
no NPCs, no objects, no health, no effects.

## The reference's contract, and how ours matches it

From `Maps/MapMgr.cpp`, `Maps/MapInstanced.cpp`, `Maps/Map.cpp`, `Maps/MapUpdater.cpp`,
`Server/WorldSession.cpp`, `Server/WorldSessionMgr.cpp` and `World/World.cpp` at `30a36ec4d`:

| the reference | ours |
|---|---|
| `MapMgr` -> `MapInstanced` -> one `InstanceMap` per instance id; every instanced map is a set of copies (`MapInstanced.cpp:96-178`) | `Districts` holds the copies directly: every Guild Wars map is instanced, so the middle layer has nothing to add yet |
| the map owns its players' bodies in its grid; the session points at the player (`Map.cpp:258-285`, `719-737`) | the copy owns the bodies (`3682c4d9`) |
| the socket queues messages, never runs a handler (`WorldSocket.cpp:496`) | the same (`0c3a723f`) |
| `World::Update`: `UpdateSessions` first (`World.cpp:1227`), then `MapMgr::Update` (`World.cpp:1254`) | the same order in `World::update` |
| `Map::Update`: its players' sessions with `MapSessionFilter`, then `Player::Update`, then everything else in active cells, then the changes are sent (`Map.cpp:436-538`) | sessions, then each player's update (the tick), then the copy's clock. Nothing else exists in a copy yet |
| `PROCESS_INPLACE` / `THREADSAFE` / `THREADUNSAFE` per opcode, read by the two filters (`WorldSession.cpp:66-107`) | `processing_place`, each row following the reference's row for the same kind of message |
| at most 150 messages per session per update (`WorldSession.cpp:412`) | the same |
| maps run on `MapUpdate.Threads` workers, the world waits for all (`MapUpdater.cpp`) | copies run one after another on the world's thread - the reference's own behaviour with no map threads |
| an empty instance starts an unload timer, `Instance.UnloadDelay` (`Map.cpp:2178-2183`, `Map.h:178-188`) | `Districts::sweep` with the R37/R40 hold. **Not yet compared with `CanUnload` line by line** |

## How the work is done

Every feature is split three ways before any code is written:

- **mechanism** - code, the same on every server. What a pip does; that maximum health can never be
  below 1 (`docs/evidence/mechanics-inventory/body-values.md:128`; the owner agreed this is mechanism).
- **amounts** - JSON an operator edits. How many pips; the health table by level; regeneration rates.
- **game rules** - each placed by the owner (`docs/game-rules.md`).

Binding on the design work:

- One idea at a time, explained and agreed before the next. No finished designs, no option menus.
- Where a JSON file goes is decided with the owner before it is written. An existing layout is not a
  decision (`docs/decisions/` holds the ones that are).
- Infrastructure and mechanics never share a commit (AGENTS.md rule 2).
- Only the client proves a feature. A test passing is reported as a test passing.
- The owner commits; Claude gives `!` commands.

## The plan, in order

1. **See the last two commits on a client.** One client: enter a map, walk, log out and back in - it
   should come back where it stood (`3682c4d9`). Two clients in the same outpost district: one enters
   while the other is there, then leaves; neither crashes (`0a20e9d7`).
2. **Health and energy on the body, then hard mode - the first mechanics.** Built on AzerothCore's
   shape; the wiki gives the Guild Wars numbers and the recordings what the client is told; the research
   projects only supply details. **Agreed so far:** every amount is the flavor's, one
   `<feature>-rules.json` per feature in `config/flavors/<flavor>/World/` - `health-rules.json`,
   `energy-rules.json`, `hard-mode-rules.json` - one ruleset for every body, a body that differs
   states its own, and a system never decides who may use it
   (`docs/decisions/0020-mechanic-rules-are-the-flavors.md`). Vanilla's files hold the wiki's values. Hard mode's research: `docs/evidence/hard-mode/research.md`. The order, each
   piece agreed with the owner before it is built:
   1. **done:** the world reads the three files at start-up and stops if one is missing or broken
      (`game/src/Globals/ObjectMgr.rs`; AzerothCore's `SetInitialWorldSettings` loading
      `player_class_stats` and `creature_classlevelstats`). The world's log says what it read;
      nothing uses the rules during play yet;
   2. **done:** the body holds health and energy (`game/src/Agents/Unit.rs`, `Agent::unit`): current
      and maximum each, changed only through AzerothCore's
      `Unit::SetHealth`, `SetMaxHealth`, `ModifyHealth` (`Unit.cpp:11953`, `:12003`, `:10725`) and
      `Unit::SetPower`, `SetMaxPower`, `ModifyPower` (`Unit.cpp:12041`, `:12092`, `:10783`), with the
      Guild Wars rules where they differ (current follows a change of maximum; maximum health never
      below 1; energy may go below 0);
   3. the maxima from the rules: health from level (`Creature::SelectLevel`, `Creature.cpp:1512`),
      energy from the base, with what a body states on itself added;
   4. regeneration in each body's update, as AzerothCore's `Player::RegenerateAll` runs
      `Regenerate(power)` and `RegenerateHealth` (`Player.cpp:1801`, `:1884`, `:2031`): pips summed,
      capped, applied over the time passed; natural health regeneration's clock;
   5. what the client is told, from the recordings: maximum health `0x9F` 42, maximum energy `0x9F`
      41, health rate `0xA2` 44, energy rate `0xA2` 43;
   6. hard mode as the difficulty of a party and of the copy it plays in (AzerothCore's
      `Group::SetDungeonDifficulty`, instances kept per map and difficulty); the switch waits for a
      retail recording of it.
   Beside them, the way to operate them: AzerothCore's command tree, ported
   (`docs/decisions/0011-the-command-surface-is-content.md`). Chat, the console and the control
   endpoint run one tree; `modify hp` and `modify energy` (`scripts/src/Commands/cs_modify.rs`) set a
   body's numbers through the functions of step 2. They are level 2, and every account is a player
   until accounts carry a security level - the next piece of the command system.
3. Then, each on its own: whatever the owner names next. The research for later subjects is already
   gathered and is read, not adopted: `docs/port/29-mechanics-inventory.md`,
   `docs/port/32-world-inventory.md`, `docs/port/30-skill-census.md`, `docs/port/28-skill-system.md`,
   `docs/port/33-isle-of-the-nameless.md`, and agent visibility in
   `docs/evidence/isle-of-the-nameless/agent-visibility-*.md` (retail creates and removes living agents
   at about 5,000 units; no range-based spawning until that research is used).

## Open items

- **Two failing tests, not caused by this work:** `a_travel_record_decides_the_map_and_the_district`
  (database) expects the load to write a starting unlock it does not write, at `0420507d` as well; and
  `an_end_to_end_creation_and_load_against_the_live_program` needs the account `user1@example.com`,
  which this machine's database lacks.
- **Docs 28 and 33 describe code that was removed** with the first attempt (the skill loader and
  casting; the isle's population). They are research and plans now, not statements of today.
- The handshake is still written in `WorldSession.rs` (`converse`); the reference keeps it in
  `WorldSocket` (`HandleAuthSession`). It works; moving it is a later tidy-up.
- Each connection still keeps its own tick clock (`World.SimulationTickMs`), stepped from its copy's
  update; the reference's map runs on `MapUpdateInterval`. To compare when a mechanic first ticks.
- `Districts::sweep` against the reference's `CanUnload` and `Instance.UnloadDelay` (above).
