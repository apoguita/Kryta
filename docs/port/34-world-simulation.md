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
player's outgoing queue, its own clock, and its own two counters: player numbers and agent ids, each
from 1 (`RunningCopy::allocate_player`, `allocate_agent`; AzerothCore's per-map `_guidGenerators`,
`Maps/Map.h:691-698`). The client keeps a player array and an agent array per instance, and retail's
numbers are per map (`recordings/client/feature/vitals/retail-map-change.jsonl` seq 953, 938; 2267,
2252). The world finds a player's session by the queue its copy holds, never by the number. It broadcasts to its own players only.

Since 2027-01-01 it holds **every living thing in it as a body**, by agent id, the players' and everyone
else's, and one step advances them all alike ("Fighting", below).

## Fighting: what a combat AI stands on

Built on 2027-01-01 on the owner's word to make the platform ready for the combat AI. Proven by the
workspace's tests, which run whole fights in a running copy by the flavor's own files and compare what is
sent with retail's order (`game/src/Combat/Tests.rs`). **None of it is seen on a client yet.**

| what | where |
|---|---|
| a body of any kind: level, team, weapon, armor, skills, death, where it returns | `Agents/mod.rs`, `Combat/Fighter.rs`; a foe's from its definition, and from the flavor where the definition is silent (`Districts/Sight.rs`, `body_of`) |
| attacking: reach, walking to the target, swings, projectiles, damage by armor and level, critical hits, adrenaline | `Combat/Fight.rs`, `Combat/Damage.rs` |
| using a skill: cost, range, walking into range, activation, aftercast, recharge, projectiles, stopping; and of what skills do: damage, healing, conditions, hexes and enchantments that change health regeneration, maximum health or speed | `Skills/Using.rs`, `Skills/Effects.rs` |
| dying and returning, the death penalty | `Combat/Death.rs` |
| the numbers | `combat-rules.json`, `death-rules.json`, `movement-rules.json` (`docs/port/04-configuration.md`) |
| **the place a behaviour plugs in** | `Behaviour/UnitAI.rs`: `UnitAi::happened` (attacked, hurt, a skill used on it, died, killed, returned, arrived, no way) and `UnitAi::update`, given to a body by `RunningCopy::set_behaviour` |
| by command, on the selected body | `/skill`, `/skill back`, `/damage`, `/die`, `/revive`, `/combatstop`, `/effect` (`scripts/src/Commands/cs_misc.rs`) |

A behaviour and a player's client reach the same functions (`attack`, `use_skill`, `walk_to`, `stop_attack`,
`stop_using`) and get the same refusals. **No body has a behaviour**, so nothing attacks on its own. Which
body gets which one, from which file, when it notices a player and where it goes are not designed.

Choices of the session that built it, for the owner to keep or change:

- a player comes back at its map's first spawn point, because this tree has no shrines;
- a foe without a stated attribute rank strikes by its level; a skill projectile nobody measured flies at
  1,800 units a second (both are values in `combat-rules.json`);
- `/skill` uses a skill that is not on the bar, at rank 0 when the body has no rank in its attribute.

Not built, and each a limit a combat AI will meet:

- **a character has no skill bar and no attributes**, so a client has no skill to press, and strikes and skills
  are at rank 0;
- of what skills do: whatever depends on a condition, counts something, or answers a later event; energy and
  health stealing, interrupts, knock-down, removing effects, summoning. `/skill` names what it left out. Twelve
  skills have an amount that does not read (`Skills/Effects.rs`, the last test);
- blocking, missing (Blind), dodging a projectile, walls between two bodies, attack speed changes, hitting
  several at once; and the other conditions' own changes, listed in the plan below;
- a party's defeat, resurrection skills and shrines; the death penalty is not kept from one map to the next;
- **hard mode**: how a party switches it is not in any recording here. Its numbers are in the flavor.

## A temporary demonstration

The isle's NPCs stand on map 280 again as a **proof of work, not a design**, to show people: the
owner asked for it on 2026-12-08 with nothing settled and no engine decision taken. Nothing in it is a
decision - not the file's place, not its shape, not how or when a client is told - and it is to be
replaced when the simulation reaches NPCs.

- `config/flavors/Vanilla/World/maps/unplaced/280/agents.json`, copied from `fea20919`: 99 NPCs, 15
  gadgets, 9 map objects and 2 ground items of the owner's 2026-12-02 tour, read at start-up
  (`game/src/Maps/Population.rs`, `Maps/Pack.rs`).
- A copy of the map is opened with them (`Districts::open_copy`, `RunningCopy::populate`); they take
  its first agent ids.
- Every one of them is created on a client at its load, in retail's order and messages - map objects
  and gadgets before the player's `0x0059`, NPCs after `0x018E` (`game/src/Districts/Sight.rs`,
  `Server/Packets/NpcPackets.rs`, from `fea20919`). No range: nothing is created or removed while the
  player walks. Each living one has a body that can be attacked and can fight, and none has a behaviour. Its
  definitions may state armor, damage and how long until it returns.

Every file and code path of it is marked TEMPORARY. Proven by the game crate's tests and the world's
start-up log (`Map 280 has a temporary population: 125 agent(s) ...`). **Not yet seen on a client.**

The Prophecies outposts have recorded NPCs the same temporary way: 59 maps, 1016 NPCs standing where live recordings
first showed them (apoguita/Kryta-Recordings issue #1). Nothing about their place or shape is decided either.
**Not yet seen on a client in this tree.**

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
   3. **done:** the maxima from the rules (`Unit::init_stats_for_level`, AzerothCore's
      `Player::InitStatsForLevel`): at the entry point the body takes maximum health for its level from
      `health-rules.json` and maximum energy and its pips from `energy-rules.json`, full. What a body
      states on itself (armor, attributes) is added by those subjects when they arrive. The world
      settings `AgentHealth`, `AgentEnergy` and `AgentEnergyRegen` are gone;
   4. **done:** regeneration in each player's update (`Unit::regenerate_all`, run from the
      connection's tick, `WorldSession::update_player`, as AzerothCore's `Player::Update` runs
      `Player::RegenerateAll`): pips summed, capped, applied over the time passed with the part below a
      whole point carried; natural health regeneration starts 5 seconds after health was last lost and
      climbs one pip every 2 seconds to 7, only while the other pips come to +0 or better and the body is
      below full. The body's effects give the other pips (step 3);
   5. **done:** what the client is told (`Agent::vitals_load_frames`, `Agent::take_vitals_update`,
      `docs/port/09-parity-audit.md` rows `0x009F` and `0x00A2`): at the load, retail's reset pair
      41 = 1 and 42 = 1 after the skill bar, morale (`0x009C`) directly after it, then 41, 43, 42 in retail's order, after the attributes and
      before the agent is created, where retail sends them; afterwards, on the next tick, whatever changed - a maximum (41, 42), a current value set by a
      command (33, 34 as fractions) and a rate (43, 44). Regeneration itself is not sent: the client
      runs the rate, and the rate is told on a full bar too: retail sends it at the load and never again
      while energy is spent and refills (`recordings/client/feature/vitals/retail-map-change.jsonl` seq
      888, the skill at 1131). Told to the body's own player only. The live arch test reads the load's three
      frames off the real program (`a_step_through_ascalon_citys_arch_crosses_to_lakeside_county`).
      Seen on a client (2026-12-29): a maximum, a current value and the regeneration of both. The client
      can stay one point under a full health of 600;
   6. hard mode as the difficulty of a party and of the copy it plays in (AzerothCore's
      `Group::SetDungeonDifficulty`, instances kept per map and difficulty); the switch waits for a
      retail recording of it.
   Beside them, the way to operate them: AzerothCore's command tree, ported
   (`docs/decisions/0011-the-command-surface-is-content.md`). Chat, the console and the control
   endpoint run one tree; `modify health`, `modify health max`, `modify energy` and `modify energy max`
   (`scripts/src/Commands/cs_modify.rs`) set a body's numbers through the functions of step 2. An account's level comes from its `account_access`
   row and its permissions from AzerothCore's RBAC tables
   (`docs/decisions/0021-account-security-is-the-database.md`); by the command table's rows all four need
   level 2, a game master. Seen on a client (2026-12-29): the commands answer in game and the bars move.
3. **The effects on a body: conditions first** (owner, 2026-12-28: the simulation is to support
   conditions, hexes, enchantments and the other status effects). Everything lasting on a body is one
   thing, an effect: AzerothCore's `Aura`, held in a list by the body (`game/src/Skills/Effects.rs`,
   `Unit::effects`). What the list comes to - pips, maximum health, speed, the status word - is worked out
   from it and never set by hand. What an effect changes is read from the skill's own file, so the
   amounts are the flavor's.
   1. **done:** the list and its time, run in each player's update before regeneration
      (AzerothCore's `Unit::_UpdateSpells`). The same skill from the same caster renews its time; from
      another caster it is a second effect that counts once;
   2. **done:** the ten conditions. What works: the degeneration of Bleeding, Burning, Poison and
      Disease, summed and capped; Deep Wound's maximum health; Crippled's speed. All ten are timed and
      shown. What waits for its own subject: Blind's misses, Dazed's casting, Weakness's damage and
      attributes, Cracked Armor's armor, Deep Wound's healing, Disease's spreading, and that Bleeding,
      Poison and Disease only take hold of a fleshy body (every player is one);
   3. **done:** what the client is told (`docs/port/09-parity-audit.md`, "The effects on a body");
   4. **done:** the `effect` and `effect remove` commands (AzerothCore's `aura` and `unaura`), to put a skill's effect on yourself and take
      it off (`scripts/src/Commands/cs_misc.rs`). A skill that leaves nothing in force is refused;
   5. **done** (2027-01-01): hexes and enchantments that change health regeneration, maximum health or speed.

   Seen on a client (2026-12-29): the ten icons, the degeneration of the four that have it and its cap at ten
   pips, Deep Wound's grey end of the bar, Crippled's half speed, the time running out, and `effect remove`.
   Everything another player sees of them is not yet seen. An effect does not outlive the map: a body is made new
   at each load. A body whose health degenerates to 0 dies.
4. Then, each on its own: whatever the owner names next. The research for later subjects is already
   gathered and is read, not adopted: `docs/port/29-mechanics-inventory.md`,
   `docs/port/32-world-inventory.md`, `docs/port/30-skill-census.md`, `docs/port/28-skill-system.md`,
   `docs/port/33-isle-of-the-nameless.md`, and agent visibility in
   `docs/evidence/isle-of-the-nameless/agent-visibility-*.md` (retail creates and removes living agents
   at about 5,000 units; no range-based spawning until that research is used).

## Open items

- **Health and energy on the wire, against retail.** Retail's energy rate is 0.33 per pip (0.033 at 2
  pips and maximum 20); the flavor's 1 energy per 3 seconds gives 1/3, which is what is sent. Retail's
  level-20 character shows maximum health 460, not the wiki's 480 (`isle-conditions-torches-death.md`).
  Other players are told a body's maximum health with the first hit they see on it, and its health rate.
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
