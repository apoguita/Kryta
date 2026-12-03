# The world simulation and its enemy AI: the plan

How this server is to simulate its world - every running copy of every map, the agents in it, and
the AI that drives the enemies - and what that is expected to cost. Written on 2026-11-28 from the
owner's direction and from reading the sources named below.

**This is a plan, and its first piece is built**: a running copy that owns its bodies, its clock and
movement, and a world that decides every rule a connection used to decide for its own player
("What runs today"). That piece passes this tree's tests and the program's end-to-end test, and is
not yet judged by a client. Everything else is unbuilt, and every cost figure but one
is an estimate from reading code. The decisions the plan needs are listed at the end and in
`docs/port/20-open-issues.md`; four are settled
(`docs/decisions/0018-a-running-copy-and-its-clock.md`). Until the owner takes the rest, the
sections marked *recommended* are recommendations of the session that wrote this page, not
decisions.

What a client is sent is not this page's subject. Every packet still comes from a source or a
recording under Rule 0 (`AGENTS.md`). This page governs when and where the server does its work,
not which packets result.

## What this page covers, and the part it does not

"World simulation" is the whole: every running copy of every map and everything that is decided in
it. This page plans three parts of it - the container (a copy, its bodies, its clock), the
scheduling of many copies, and the enemy AI.

It does not plan **the mechanics model**: what a body holds - health, energy, attributes, effects -
and how the game's mechanics change those things and each other. That part is designed in
`docs/port/31-mechanics-model.md` and not built (`docs/port/20-open-issues.md`, issue 64). The owner's
reason it comes first: the mechanics "interact amosngs eachother, and ewe could even want to add
our own ones", so they cannot be added one at a time as each is wanted; they are described in one
shared model, and a new one - the game's or a server's own - is added by describing it there.
"The mechanics model" is the session's working name for it; the owner has not named it.

Where a section below speaks of skills, combat, effects, regeneration or death, it says when that
work would run or what it would cost. It does not say what those mechanics are, and nothing in it
is a design of them.

## The whole picture (2026-12-02)

The world simulation is six parts. Each has its page; this table is where they meet, with what
else happens in a running map and where it sits.

| part | what it is | state | where it is written |
|---|---|---|---|
| the container | a running copy of a map: its bodies, its clock, movement, and every rule a connection used to decide | built and tested; not yet judged by a client | this page, "What runs today"; `docs/decisions/0018-a-running-copy-and-its-clock.md` |
| the contract | what the component owns, who may call it, its eight rules | agreed (owner, 2026-11-29) | `docs/port/26-simulation-contract.md` |
| scheduling | many copies stepped by a pool, each when it is due; enemies ticked around players | recommended; issues 47, 48, 51 open | this page, "The design (recommended)" |
| map content | where agents stand, what they do, where they walk: configuration of the map | the piping that holds and walks a body no player owns is built; the map file is not designed; telling a client needs a source (issue 58) | `docs/port/26-simulation-contract.md`, "Where a map's content plugs in" |
| the enemy AI | HeroAI, ported as the decider | read and planned; issues 52 to 55 open; nothing built | this page, "The enemy AI: HeroAI" |
| what else happens in a running map | quests and missions, drops, experience and progress, death and defeat, a copy's life and travel: each placed in one of these parts or in the character's and account's state, with the reference's noun for it | read from the wiki, not designed (issue 65) | `docs/port/32-world-inventory.md` |
| **the mechanics model** | what a body holds - Health, Energy, attributes, effects - and how the mechanics change it and each other | **designed, not built**: `docs/port/31-mechanics-model.md` (issue 64). Its inputs are gathered; below | `docs/port/20-open-issues.md`, issue 64 |

**What the mechanics model is to be designed against.** The design is right when every entry of
these can be said in it:

| input | what it holds | page |
|---|---|---|
| the inventory of the game's mechanics | the general rules from the wiki's mechanics pages: what each reads, changes and acts on; attributes and how amounts scale (0, 12 and 15 points) | `docs/port/29-mechanics-inventory.md` |
| the skill census, as clauses | 3,051 skills, every one with a wiki page, each written as what happens, when, if, to whom, how much and how long, and the lasting effects it leaves with their standing changes and endings: 5,350 clauses, 1,940 lasting effects, 2,305 standing changes | `docs/port/30-skill-census.md`, "The second pass" |
| the census merged | every phrase merged by meaning: 122 kinds of thing that happens, 66 kinds of start, 50 of condition, 68 of standing change, 24 of ending, 37 kinds of lasting thing | `docs/port/30-skill-census.md`, "The categories the data holds" |
| the categories | 23 questions every skill is answered by, written into each `skill.json`, and whether each standing change helps or hurts its carrier | the same; `config/flavors/Vanilla/World/skills/categories.json` |
| the skill record | the client's record of each skill, what the wiki states, HeroAI's record | `docs/port/28-skill-system.md` |
| the owner's rules | how the game works, by subject: death and morale, aggro, combat numbers | `docs/game-rules.md` |

**What is not known yet.** What the client must be sent as a body's state changes - Health, Energy,
effects, a cast - comes from sources and recordings, and the recordings of skills, combat and
enemies do not exist (issue 62; `docs/port/28-skill-system.md`, "Recordings this subject needs").
449 rows of the client's skill table are not in the census, because this tree has not matched their
pages. The census is each reader's reading, not checked by a second.

**The next step** is building the mechanics model, whose structure and decisions are taken, in
whose terms every skill the census read now states what it does, and in which equipment is placed
(`docs/port/31-mechanics-model.md`, decision 15; issue 64). The wiki's equipment pages are read
into it (`docs/port/29-mechanics-inventory.md`, "What a body wears and uses"). Nothing in the
other parts waits on it except what a body holds; the enemy AI decides with skills, so it needs the
model before it can act.

## What the owner has said

| statement | when |
|---|---|
| The game instances every map. Simulating many instances at once is the resource problem, so the system that keeps metrics, runs AI, applies game rules and holds items has to be lean. | 2026-11-28 |
| World of Warcraft has one giant world with instanced dungeons; Guild Wars instances every map. The design starts from that difference. | 2026-11-28 |
| Enemies are ticked around the players, as the game does it, and not the whole instance. Some enemies and patrols are ticked outside that boundary in the same instance, and the design must allow it. | 2026-11-28 |
| HeroAI is this server's combat AI and is to be ported. | 2026-11-28; the earlier choice is `docs/port/11-content-and-behaviour.md`, "HeroAI and behaviour trees" |
| The sizing case: 100 players connected, 100 instances, 100 enemies in each. | 2026-11-28 |
| A copy runs on its own deadline; a player's message is handled by its copy when it arrives; a copy is handed the time; a character's state is to be held by the world while it plays, built later. | 2026-11-28; `docs/decisions/0018-a-running-copy-and-its-clock.md` |
| Everything gameplay-related is the world's. The example given: a character unlocks a map by visiting it, through play, and that record is the world's to keep. | 2026-11-28 |

The ledger's rules this plan rests on (`docs/game-rules.md`): R3 (an explorable is private to a
party), R15 (party size, 8 for most content), R29 (everything exists when the instance is created),
R33 (an instance ticks, and whether this server ticks it is a setting), R34 (most enemies spawn and
tick only inside a player's compass range), R37 and R40 (when a copy is disposed), R43 (aggro is a
bubble, and its simulation belongs to the AI layer), and the evidence E11 and E139 to E155 (aggro
is per group and shared, the bubble is about 1012 units, the leash outcomes, and that no server AI
ships in the client).

## What runs today

A running copy owns its bodies and its clock (2026-11-28). Before that day nothing did: a copy was a
counter, the population was one table for the whole world behind one lock, a player's body was its
connection's state, and each connection kept a clock that advanced its own body only - so a map
with nobody connected had no clock and a body no connection owned had nowhere to be.

| what | where it lives | file |
|---|---|---|
| the directory of copies: the district numbers, the allotment, the hold, and for each copy a handle to the running copy and its next deadline | the world, behind one lock held only to look up or to list what is due | `game/src/Districts/mod.rs` (`Districts`, `running`, `due`) |
| a running copy: its bodies, who is told about them, the step its reports last made, its one clock | its own lock | `game/src/Districts/Running.rs` (`RunningCopy`) |
| a copy's step: every loaded body walked by the time handed in, each told the elapsed time, every told player told each waypoint a body crossed, a connection told its body walked through a doorway | called by the world's update for the copies that are due | `RunningCopy::step`; `World::update` in `game/src/World/mod.rs` |
| movement: the walk request, the position report, the stop and the stopping point, each telling the others in the copy | the copy; the handler reads the message and writes the answer | `RunningCopy::walk_to`, `report_position`, `cancel_walk`, `stopping_point`; `game/src/Handlers/MovementHandler.rs` |
| what play does to a character: arriving, entering and leaving, items, display, titles, travel, creation | the world; the handler reads the message and writes the answer | the `Rules.rs` of each noun (`docs/port/26-simulation-contract.md`); `game/src/Handlers/` |
| the character and login databases | the world | `World::attach_characters`, `attach_login`, `characters`, `travels` |
| a connection: its socket, its cipher, the copy it entered, the channel the copy pushes into | its own task, which waits on the socket and the channel together | `game/src/Server/WorldSession.rs`; `SessionIo::read_beside` in `shared/src/Network/Socket.rs` |

`RunningCopy` is a port of ASURA's `Instance` (`ASURA/crates/asura-world/src/instance.rs:93-403`),
which this tree had divided between a peer table and the connection; the reference's `Map` owns its
objects the same way. Three things follow the plan rather than ASURA:

- A copy is stepped by the world's update on the copy's own deadline, `World.SimulationTickMs`
  apart, and only while somebody is inside. ASURA runs a task for each map.
- A copy is handed the time and reads no clock, so it is stepped by tests with no socket and no
  thread.
- A message is handled when it arrives, under the copy's lock, as ASURA does. It is not queued for
  the next step: queueing delays every answer by up to a tick, and no source shows that.

All three are the owner's decisions (`docs/decisions/0018-a-running-copy-and-its-clock.md`).

Every frame leaves in the order it did, to the same clients.

One fault was found and corrected on the way: a copy that was left empty and entered again kept
the time it emptied, so the sweep disposed it with players inside once the hold had passed
(`Districts::enter`).

### What proves it

- `cargo test --workspace`: every test that needs no database passes, the session tests of a load,
  of two connections introducing each other and of a loaded map being ticked among them. The
  session tests run a world loop of their own (`WorldLoop`), because the copies are stepped by
  `World::update` and by nothing else.
- `game/src/Districts/Running.rs` has the copy's own tests, with no socket: a loading body is not
  walked or ticked, a step walks and announces, a step crosses a doorway, the reported step is
  consumed once, a stop and a stopping point reach the others.
- The tests that need the databases, run on 2026-11-28 with this machine's servers stopped: the
  thirteen in `game` pass, among them a creation confirm writing its character
  (`World::create_character`), an arrival unlocking the map it reaches (`World::arrive`), and a
  claimed travel record deciding the map and the district, with its drag, equip and drop.
- `worldserver/tests/end_to_end.rs`, the program's own conversation, same day, servers stopped:
  all four pass - a creation and a load with its walk, drag, equip, drop, chat, commands, travel
  request and ticks; a second outpost; a step through Ascalon City's arch crossing to Lakeside
  County; and a reconnect to an explorable resuming where the character left.

Three things about those runs:

- Two tests were stale and were corrected. `a_travel_record_decides_the_map_and_the_district`
  asserted that the head of a load wrote a starting unlock, a rule this tree dropped when the
  arrival became what unlocks a map; it now asserts that the head unlocks nothing. Both it and the
  end-to-end test asked the starting set for a stack of more than one, and the creation content has
  held none since its two backpack stacks were taken out; each now makes one of its own character's
  rows a stack before dropping from it.
- Three tests read the seed account `user1@example.com`, which this machine's login database does
  not hold: the world's and the login's end-to-end tests and `authserver`'s
  `an_account_is_read_from_the_table`. Each now supplies its own account (owner, 2026-11-28) - the
  world's names one and reads no row, the other two write a row and remove it - and all three pass.
  The login's end-to-end test (`authserver/tests/end_to_end.rs`) passes with them.
- `worldserver/tests/fresh_world.rs` was not run: the database role may not create a database.

**Not judged:** a client. Until one has, the stage is not done (rule 6). The owner put the client
check off on 2026-11-28; it is `docs/port/07-manual-test.md`.

### What one step costs

One run in `Running.rs` (an ignored test, release build), on this machine, once: 50 steps of 100
copies at 100 ms, each copy holding 100 loaded players with a channel each
(`a_hundred_copies_of_a_hundred_walking_bodies_are_stepped`). One step of one copy took 27
microseconds, so 100 such copies take 2.7 ms in every 100, about 3% of one core.

It measures walking and the push of a tick to each player's channel, which is all a step does.
It has no path search, decision, combat or socket write in it.

### The rules that were the connection's

The owner's rule is that gameplay is the world's. Until 2026-11-28 each of these was decided by a
connection's handler for its own player, with the database called as the packet was answered. Each
is now an operation of the world (the `Rules.rs` of its noun) or of the running copy, so anything
can ask for it - a handler today, a script, a command or another body later - and a handler only
reads the message and writes the answer.

| behaviour | whose it is now |
|---|---|
| a visit unlocks the map (R12), and the list of reached maps | `World::arrive` |
| which district a character enters (R5, R22, R57, R58), and the copy it enters | `World::admit` |
| the last outpost is recorded on entering one (R14) | `World::record_last_outpost` |
| where a character stands on entry: a doorway's landing, the saved position, a scattered spawn point (R13, R21) | `World::saved_position`, `World::entry_point` |
| the position saved on leaving, or forgotten on a travel | `World::save_position`, `World::place_for_travel` |
| giving the place back and telling the others the body left | `World::depart` |
| movement: walk, report, stop, stopping point | `RunningCopy::walk_to`, `report_position`, `cancel_walk`, `stopping_point` |
| the doorway: which arch a step crossed and where the traveller lands | `World::crossing` |
| travel: whether a map can be served, the token, the hand-off, the place at the destination, the redirect's explorable flag | `World::hosted`, `World::start_travel` |
| where `/tp` goes, with its refusals | `World::teleport_target` |
| items: move, equip with its eviction, drop from a stack, and the worn list when it changed | `World::move_item`, `equip_item`, `drop_item` |
| whether a worn piece is shown | `World::change_display_mode` |
| which title is displayed, kept for later arrivals and told to the others | `World::display_title` |
| a new character: its row, starting items, colours and first unlock | `World::create_character` |
| what a load reads: the sheet, the inventory, the worn list, the preferences | `World::sheet`, `inventory`, `drawn_wearing`, `preferences` |
| a spoken line told to the others; a typed command | the copy's `broadcast`; the world's operation registry, as before |

The databases are the world's as well (`World::attach_characters`, `attach_login`); a connection
holds neither.

What a connection still does that touches state, and why it stays:

- It claims the travel record its login wrote (`WorldSession::converse`). That is the connection
  proving which map it was sent to, before it is anyone in the world.
- It stores the client-preferences blob (`Handlers/CharacterHandler.rs`, `answer_store_preferences`).
  That is the client's own settings, not play.
- It keeps the flag that a travel is in flight (`Connection::moved`), which is about its own socket.

What is not done by this:

- **The database is still called on the caller's thread.** A world operation reads and writes as
  it goes, so a connection's task still waits on the database while a packet is answered. The
  world does not hold a character's state in memory.
- **A handler still says what to send.** The world answers what happened as plain data and the
  handler builds the frames to the asking client. Nothing but a connection is told the answer.

### What the stage still needs of the rest

| piece | verdict |
|---|---|
| a body no player owns | piping only (2026-11-29): a copy can hold one, walk it with its clock and take it out (`RunningCopy::spawn`, `despawn`, `with_unowned`). Nothing puts one in a copy and no client is told of one. What creates an agent on a client is a packet sequence that needs its source (Rule 0); the research projects that spawn NPCs are where it is, and none is ported (issue 58) |
| a character's state in the world | every operation reads and writes the character database as it goes, as ASURA does. The owner decided it is to be held by the world while the character is in a copy and written outside the step, and built when the first enemy exists (`docs/decisions/0018-a-running-copy-and-its-clock.md`, point 4) |
| the path finder | one finder for each map, shared by every running copy of that map behind that map's lock (`PathGraphsInner::finders`, `game/src/Terrain/Pathfind.rs`). Until 2026-11-28 one lock covered every map. Many copies of one map searching at once still take turns; a finder for each copy costs its scratch memory, which is not measured |
| `Agent::begin_manual_walk`, `stop_manual_walk` | build frames inside the body (`game/src/Agents/mod.rs`); the copy should |
| an explorable's copy | changes with parties: today each connection opens its own (`Districts::enter`) |
| the worker pool | not built: one thread steps every copy (issue 51). The measurement above says when it is needed |
| `game/src/Behaviour/`, `Combat/`, `Movement/`, `Parties/`, `Drops/` | empty: nothing to redo |
| `game/src/Skills/` | holds the skill factory (2026-12-01): what a skill is, read from JSON, and nothing that uses one (`docs/port/28-skill-system.md`) |
| what a body holds | the first piece of the mechanics model (2026-12-02): a player's body in a copy holds its Health and Energy, created full at its level, with the reference's modifier store and maximum formula (`game/src/Agents/StatSystem.rs`) and its regeneration run by the copy's clock - pips summed and capped, natural regeneration by calm time, morale on the base values, overcast, death and resurrection (`game/src/Agents/Unit.rs`). Every number is the pack's `body.json`. Proven by the tests of both files and `a_told_bodys_energy_regenerates_by_the_copys_clock`. **No client is told any of it**: the load still states the settings `AgentHealth` and `AgentEnergy`, and what a client is sent as the values change needs a source (issue 62). Not here yet: adrenaline (a skill bar), equipment's and attributes' modifiers, bodies no player owns |

## The reference: what carries over and what does not

The reference keeps one large shared world and treats instances as the exception. Here the
exception is the whole game, so the part of the reference to take is its instance path.

| the reference has | where (`src/server/game/`) | here |
|---|---|---|
| one world loop that updates every map and waits for them | `World/World.cpp:1131`, `Maps/MapMgr.cpp:251` | taken: the world loop already exists |
| a worker pool, one task per map, the world thread waiting for all | `Maps/MapUpdater.cpp`, `MapUpdate.Threads` | taken, with copies batched per worker - see "Scheduling" |
| a map as a template and an instance as the running thing, created on demand | `Maps/MapInstanced.cpp:44` | taken: `game/Maps/` is the catalogue and `game/Districts/` the copies |
| a map's own update handling its players' packets, then its objects | `Maps/Map.cpp:436-538` | taken, with a message handled when it arrives (`docs/decisions/0018-a-running-copy-and-its-clock.md`) |
| only objects that need it are updated: active, near a player, in combat, visible to a player, or a summon; rechecked every 30 seconds | `Maps/Map.cpp:540-581`, `Entities/Creature/Creature.cpp:3999`, `Maps/Map.h:96` | taken as the wake list - see "Inside a copy" |
| an instance unloads on a timer started when its last player leaves | `Maps/Map.cpp:2178-2181`, `Instance.UnloadDelay` | already here as R37 and R40 |
| removals, moves and outgoing updates collected and applied once at the end of the update | `Maps/Map.cpp:508-522` | taken |
| per-instance script state | `Instances/InstanceScript.cpp` | taken, for a mission's objectives and a party's quest state |
| tick-time statistics, a timer per world stage and per map, object counts per map; compiled to nothing when off | `Time/UpdateTime.h`, `Maps/MapUpdater.cpp`, `Maps/Map.cpp:531`, `src/common/Metric/Metric.h` | taken - see "Metrics" |
| grids: a map loaded and unloaded in cells | `Grids/` | **not taken** - a copy here is small and is loaded whole or not at all. A deviation: open issue 48 |
| the three-class update rotation (open world, battleground, dungeon) | `Maps/MapMgr.cpp:272-298` | **not taken** - it exists to interleave a world with its dungeons |
| visibility distance that shrinks as sessions grow | `Misc/DynamicVisibility.cpp` | **not taken** - an open-world crowd tool |

What Guild Wars needs and the reference never had to solve:

- **The count is inverted.** The reference runs dozens of large maps with many players each. Here
  one explorable copy exists for each party, so the number of simulations grows with the number of
  parties.
- **Every copy carries a whole map's population** for a party of at most eight (R15), nearly all
  of it far from any player.
- **Memory is per copy** unless the map's own data is shared.
- **Creating a copy is a burst**: a whole map's population at once (R29).

No source has a scheduler or a memory model for that. Under Rule 0 that part is the owner's to
decide before it is designed further; what follows is the recommended shape.

## The design (recommended)

### Three kinds of data

| kind | holds | owned by |
|---|---|---|
| map data | terrain, path graphs, spawn definitions, skill and item definitions | the world; loaded once, never changed, shared by every copy of the map |
| copy state | agents, ground items, timers, objectives, effects | exactly one copy |
| the directory | who is in which copy, parties, guilds, travel, district numbers | the world; small, and the only state that is shared and changes |

Only party membership, guild and whisper chat, travel and district assignment cross copies.
Everything else stays inside one copy.

### A copy is a step, not a thread

`step(now, inputs) -> outputs`: a copy takes the packets that arrived for its players and the
current time, and returns the packets to send and the time it next needs to run. It does no socket
or database work inside the step. That makes a copy testable without a client, replayable from a
record of its inputs, and safe to run on any worker.

It follows that time and randomness are passed into the step and never read inside it.

### Scheduling: a copy runs when it has something to do

The server does not tick every copy on every tick. Each copy states its next deadline, and the
world loop runs the copies that are due.

| a copy that is | is due |
|---|---|
| fighting, or has anyone moving | on the next simulation tick (`World.SimulationTickMs`) |
| occupied but still, with nothing active | when a packet arrives for it, or at its next timer |
| empty and held | once, at the end of its hold (R37) |

A packet for a sleeping copy makes it due at once. Due copies are batched across the worker pool
and the world thread waits for the batch. A busy copy therefore keeps a steady rhythm; only idle
copies are treated differently.

An outpost and an explorable are two kinds of copy with different costs: an outpost is a shared
district with many players and no combat; an explorable or a mission is private, with AI and
combat.

Creating a copy and saving characters happen off the simulation workers; a copy joins the
schedule when it is ready.

### Inside a copy: three rings and the group

| ring | where | what an enemy does |
|---|---|---|
| outside compass | beyond a player's compass range (R34) | nothing: not ticked |
| inside compass, outside aggro | up to compass range | cheap life at a slow rate: patrol legs, wandering, idle |
| inside its aggro bubble, or in combat | about 1012 units, larger for some foes (E139, E141) | full AI |

- **The unit is the group.** Aggro is per group and shared (E11): one member in combat wakes its
  group.
- **Combat overrides distance.** A group that is chasing stays fully ticked until it breaks off
  and is home again (E144, E145).
- **Some agents are always ticked.** The owner's statement above: some enemies and patrols run
  outside the rings. An agent or a group carries a flag for that, the reference's "active object"
  (`Entities/Object/Object.cpp:3247`).
- **The ring test is cheap.** A group's position against at most a party's positions, and the
  outer ring does not need testing every tick.
- **Asleep is no work at all**, not a cheap check: an agent that is not on the wake list is not
  visited.

*Recommended:* a group is created with its copy (R29) and only woken at the compass edge; a patrol
that was asleep is placed where it would have walked to, worked out from the time that passed.
R29 and R34 are listed as unreconciled in the ledger (issue 4), so this is open issue 47.

### Compute on read

What changes at a steady rate - regeneration, recharge, an effect's remaining time - is stored as
a value, a rate and a time, and worked out when it is read or when the rate changes. Only decisions
and contacts need steps.

### The order of work in one step

Input, AI decisions, movement, the mechanics, output. Changes that add or remove an agent are
collected and applied at the end, and each player's outgoing packets are sent once.

What happens inside "the mechanics", and in what order - skills, damage, effects, death - is the
mechanics model's to say, and it is not designed.

### Metrics

The scheduler already knows each step's duration and how late a copy ran past its deadline.
Lateness is the health figure. Kept: tick-time average, maximum and percentile for the world loop;
a timer per stage and per copy; agents awake and asleep per copy. Off by default, at no cost when
off, and shown through the status line and `world.status`.

*Recommended, with no source:* when lateness grows, idle copies have their interval stretched
first and copies in combat last.

## The enemy AI: HeroAI

### The source, and what was read

Py4GW Reforged, `C:\Users\Apo\Py4GW_Reforged` at `007b71d63a3a661e34082d753df48b17e03a173a`, clean.
An earlier review of commit `a5fd2e5` is
`docs/evidence/asura-history/docs/research/heroai-server-port.md`; where the two differ, the line
numbers here are the newer commit's.

| file under `Py4GWCoreLib/` | lines | read |
|---|---|---|
| `HeroAI/combat.py` | 2,173 | whole |
| `HeroAI/headless_tree.py` | 354 | whole |
| `HeroAI/cache_data.py` | 357 | whole |
| `HeroAI/targeting.py` | 593 | whole |
| `HeroAI/custom_skill_src/skill_types.py` | 125 | whole |
| `Builds/Any/HeroAI.py` | 262 | whole |
| `py4gwcorelib_src/BehaviorTree.py` | 2,086 | the base node, action, condition, sequence, selector, choice, switch, repeater, parallel, subtree, the wait nodes and the tree wrapper |
| `HeroAI/custom_skill_src/*.py` (the per-profession tables) | about 12,000 | one sample and a count: 1,362 skill records |
| `HeroAI/interrupt.py` | 761 | its header only |
| `HeroAI/follow/`, `HeroAI/utils.py`, `BuildMgr.py`, `routines_src/` | - | not read, beyond the follow leaf's return paths and the build's state flags |

### How it decides

- **One pass over at most eight skills, and the first usable one wins** (`combat.py:1880`,
  `FindCastableSkill`). There is no scoring across skills.
- **The order is fixed by the skillbar**: 27 natures in priority order, then skill type, then
  combo stage (`combat.py:347`, `PrioritizeSkills`).
- **Cheap refusals come first** (`combat.py:1592-1684`, `IsReadyToCast`): recharging, already
  casting, adrenaline, silenced, energy, health, sacrifice floors. Each is one read.
- **A target is searched only after those pass** (`combat.py:1687`), by one of about 45 target
  kinds (`combat.py:772`, `GetAppropiateTarget`).
- **Then the skill's conditions**, about 35 flags that must all hold (`combat.py:1065`,
  `AreCastConditionsMet`).
- **It is data.** Each of the 1,362 records gives a skill type, a nature, a target kind and
  conditions (`custom_skill_src/skill_types.py:103`). About 40 skills also have hard-coded
  special cases (`combat.py:1078-1223`).
- **It only decides.** It asks for a skill to be used (`combat.py:2169`); damage, effects, energy
  and cast completion are the server's.
- **It paces itself.** After choosing it locks out for 250 ms, 500 for a resurrection
  (`combat.py:2136`); the tree does nothing during a cast (`headless_tree.py:332`); its view of
  being in combat refreshes every 75 ms and lingers 750 ms (`cache_data.py:144`,
  `constants.py`). Its scan range is earshot, 1012, when calm and spellcast, 1248, when alert
  (`cache_data.py:242`).

### The behaviour tree's own properties

The tree is a sequence of three guards (alive, within range of its destination, not knocked down),
a casting gate, then a selector over four actions: looting, out-of-combat skills, follow, combat
(`headless_tree.py:278-354`). The node rules that matter:

| rule | where in `BehaviorTree.py` |
|---|---|
| A sequence and a selector loop over their children inside one tick and stop only at a child that is running. | `:608`, `:687` |
| Both have memory: they resume at the running child and do not re-check the children before it. When they finish they reset every child. | `:609`, `:688` |
| **An action costs at least two ticks**: when its function finishes the node still answers "running", and reports the result on the next tick, even with no aftercast. | `:448-470` |
| A choice re-evaluates from its first child every tick, and does not stop a later child that was running. | `:764` |
| A parallel ticks every child on every tick, including children that already succeeded. HeroAI's tree does not use one. | `:1232` |
| A repeater runs all its repetitions in one tick when each completes at once. | `:933` |
| A subtree and a switch discard their subtree on reset and build it again. | `:1311`, `:837` |
| A wait polls its function on every tick it is reached; only `WaitUntil` throttles. | `:1460`, `:1558` |
| Reset clears a node's memory. Nothing cancels a move or a cast already asked for. | `:234`, `:488` |
| Time is read from the clock inside the nodes; every node tick takes three readings and updates its metrics. | `:157-198`, `:450` |
| Before every tick the tree's shared data is assigned to every node, and the player's profession names are looked up. | `:2025-2060` |

**The consequence: one pass of HeroAI's tree takes five ticks.**

| tick | what runs |
|---|---|
| 1 | the guards, the casting gate, the looting action (its result held one tick) |
| 2 | the out-of-combat action (held) |
| 3 | the follow action (normally fails; held) |
| 4 | the combat action - the skill decision |
| 5 | the result is reported and the tree resets |

At a client's frame rate that is not noticeable. At a 100 ms server tick it is 300 ms before combat
is considered and 500 ms for a pass. The guards are checked once in a pass, not every tick. Outside
the tree, on every tick, the skill order is rebuilt (`headless_tree.py:252`,
`cache_data.py:255`).

### What does not carry over

- **One controlled character for each process.** State is in process-wide singletons
  (`cache_data.py:22`, `:89`). Every enemy needs its own context.
- **Team coordination through memory shared between game clients**: spike locks and skill locks
  (`combat.py:615`, `:2048`), party aggro (`cache_data.py:317-337`), account options. On the
  server this is plain state of the group.
- **Client-only matters**: alcohol, the enemy blacklist, called targets through the party window,
  ping compensation.
- **Interrupts** assume a client that watches casts frame by frame and allows for ping
  (`interrupt.py`). The server knows a cast exactly, so a reaction delay has to be chosen or an
  enemy interrupts perfectly - open issue 53.
- **Movement for an enemy.** Auto-attack selects and interacts with a target
  (`combat.py:1788`); the follow code follows a party leader. Chase, kiting, patrol and leash are
  not in HeroAI, and E148 records that they are authored, not transcribed.
- **The specialised builds.** `BuildMgr` matches a skillbar to a scripted build and runs it as a
  coroutine (`Builds/Any/HeroAI.py:90-142`, `:237`). The generic engine above is the fallback, and
  it is the part read here.

### What the server keeps, and what it changes (recommended)

- The decision rules and their order: the natures, the target kinds, the conditions, the special
  cases.
- The skill order, built once for each monster type and shared by every monster of that type.
- Each agent's own state: recharge, energy, target, cast progress, lockout.
- A decision when something changes (a cast ended, a target died, a skill recharged, energy
  crossed a cost) and on a slow re-check, in place of one every pass.
- The time passed in, never read inside.

## What it is expected to cost

Estimates from reading the code. The one thing measured is a step that only walks players
("What one step costs"). No decision has been measured.

The owner's case: 100 instances with 100 enemies each is 10,000 agents. Taken at its worst, with
every one awake and fighting. One decision is at most eight cheap checks, one search over a
party-sized list and one condition check; 10 microseconds is assumed, on the pessimistic side.

| decisions for each agent, each second | total each second | CPU at 10 microseconds |
|---|---|---|
| 2 (one for each 500 ms pass, HeroAI's own pacing at a 100 ms tick) | 20,000 | 20% of one core |
| 4 | 40,000 | 40% of one core |
| 10 (every tick, no pacing) | 100,000 | one core |

Why the real figure should be lower: with one party in a copy only the groups inside compass
range are awake and only the group being fought decides at the full rate; an enemy that is casting
does not decide; the skill order is shared.

What would make it expensive:

- running the tree as written, with its preparation on every tick and its walk of every node;
- a script call for each decision. `docs/port/11-content-and-behaviour.md` puts the game-specific
  leaves in the profile's Lua; that is the first thing to measure;
- allied AI choosing a clustered target among many foes. That search grows with the square of the
  enemy count (`targeting.py:347-366`). For an enemy the list is one party with its pets and
  minions, so it stays small; for a henchman or an allied NPC it needs a spatial index.

AI decisions are expected to be small next to path searches for every chasing enemy, the
resolution of skill effects, conditions and damage, and the packets that show all of it.

## What the sources and the recordings say

Surveyed on 2026-11-28 by three readers, each over one question; their reports were not checked
line by line by a second reading. This is the plan's step 1 and the survey Rule 0a asks for before
the first enemy is told to a client.

### How many agents a map holds

Only one research project places non-player agents on real maps in any number: aeratemark's fork
of this tree (`research/Kryta-aeratemark/config/World/Vanilla/`), with 114 definitions in
`npcs/definitions.json` and one `npcs.json` for each of 11 pre-Searing maps - 377 agents, taken by
its own notes from the Preforged project's catalogue. The Preservation project places 11 friendly
NPCs on two maps. The Preforged catalogue itself (142 actors on eight maps, by its README) is not
in the local copy.

| | all agents | hostile | friendly |
|---|---|---|---|
| maps with data | 11 | | |
| fewest on a map | 3 | 0 | 2 |
| median | 24 | 20 | 3 |
| mean | 34 | 29 | 6 |
| most on a map | 98 (Lakeside County) | 92 | 23 (Ascalon City) |

So the owner's sizing case of 100 enemies for each instance is the largest map of this data, not
the typical one. It is pre-Searing only; later maps are not counted by anything on this machine.

No source states enemy groups. The fork implies them by a range (`combat.json`, `assist_range`
600: nearby idle creatures join a fight); the Preforged project has encounter structures whose
data is not here. Two patrol routes exist, both hand-written for Ascalon City's guards. This
tree's own pack places no NPC at all.

### What a client is sent while nothing happens

From the retail captures under `recordings/client/` (struct layer; sizes are the struct's).

| message | cadence | where |
|---|---|---|
| `0x001E` world simulation tick | the dword is the milliseconds since the previous one. In a busy outpost about every 20 ms (976 ticks in 32.6 s; 20 and 21 the commonest values, range 1 to 212). In a quiet outpost it stretches: median 85 ms, with 500 or 501 nine times | `feature/maps/pre-searing-load.jsonl` seq 1-1133; `raw/login-unfiltered-9292.jsonl` seq 581-776 |
| `0x000C` ping request | every 5,000 ms | `feature/maps/pre-searing-load.jsonl` seq 91, 257, 477, 650, 796, 963, 1107 |
| `0x000D` ping reply | 50 to 100 ms after each request, its dword 81 to 105 | the same file, seq 96, 264, 484 |

Nothing else is on a timer. The other traffic of an idle player is other agents moving
(`0x0029`, `0x009F`, `0x002E`, `0x002B`, `0x0025`).

**The retail tick is not a fixed 100 ms.** It follows activity: about 20 ms where agents are moving
and up to 500 ms where nothing is. `World.SimulationTickMs` is 100 from ASURA's own measurement
(`game/src/World/WorldConfig.rs`). This is the retail server doing what issue 46 decided - a copy
that has little to do runs less often - and it is evidence for a copy saying when it next needs to
run, which is not built.

### How a non-player agent is told to a client

In the retail login (`raw/login-unfiltered-9292.jsonl`): 46 creates for 46 agent ids, 32 of them
NPCs. One NPC, agent `0x27` of template `0xDD`, seq 443-448:

| seq | message | |
|---|---|---|
| 443 | `0x0056` NPC properties | keyed by the template, once for each template |
| 444 | `0x0057` NPC model | keyed by the template |
| 445 | `0x009B` NPC name | |
| 446 | `0x00F0` initial effects | |
| 447 | `0x0020` create | model `0x200000DD`; a four-letter team code, `nonc` here |
| 448 | `0x006D` weapons | |

An agent that comes into range later is told without the template messages
(`feature/travel/doors-20261031-095754.jsonl` seq 9877-9890, team code `mon1`), and one that
leaves is `0x0021` (seq 9884). Agent ids are reused.

Five research projects send this. Two matter:

| source | what it has | what it lacks |
|---|---|---|
| aeratemark's fork, `game/src/Server/Packets/NpcPackets.rs:187-280` with `Districts/Npcs.rs` | the fullest order - properties and model once for each definition and connection, scale, name, level, effects, create, held items, weapons, properties, health for a combat body; range enter and leave; movement by the players' own `0x0029`; already Rust against this tree's table; its tests check sizes against a retail capture | no client has confirmed it, by its own audit |
| Rurik, `toolkit/authsrv/authsrv.py:41309-41480` | measured against its own client, which drew hostile bodies | Python, another shape |

They disagree, and under Rule 0 the disagreement is settled against the recording before either
is ported:

- `0x0035` attack speed: Rurik says the client asserts without it; the fork never sends it.
- `0x0026` flags 9: Rurik on every create; the fork only when a burrowed body is created again.
- `0x006D` weapons: the fork always; Rurik only when armed. The retail capture has 35 for 46 creates.
- Max health: the fork at create for a combat body; Rurik at the first hit.

Which source is ported, and whether the fork's content comes with it, is issue 58.

## What is not known

- How many agents the maps after pre-Searing hold. Nothing on this machine counts them.
- How much memory one copy's changing state takes. A step that walks is measured ("What one step
  costs"); a path search, a decision and combat are not.
- The compass range. R34 says 10,000 units; Py4GW's `Range.Compass` is 5,000
  (`Py4GWCoreLib/enums_src/GameData_enums.py`). One may be a diameter. Not checked.
- What HeroAI's follow, interrupt and build code do beyond what is listed as read above.
- Whether an enemy is hostile from the team code alone. The captures show `mon1` and `mons` and no
  attack near them.

## The order of work, when it is taken up

1. Count agents for each map from the sources, and read the recordings for what an idle player is
   sent. Done on 2026-11-28 ("What the sources and the recordings say").
2. Take the decisions below. The owner settled issues 46, 49, 50 and 57 on 2026-11-28
   (`docs/decisions/0018-a-running-copy-and-its-clock.md`); 47, 48 and 51 to 56 are open.
3. Give a copy an owner, with players only ("What runs today"). Done on 2026-11-28 for the bodies,
   the population, the clock, movement and every rule the connection decided ("The rules that
   were the connection's"); a client has not judged it.
   What is left of it is a client's judgement, which the owner has put off (2026-11-28).
4. One thin vertical: one explorable whose enemies only idle, wake and sleep, run headless as many
   copies. Not started; enemies from content, and telling a client about one, each need a source
   (issue 58).
5. Port HeroAI's generic engine against the copy's own state, and run the sizing case headless -
   10,000 agents through the decision loop - as an automated test in this tree.
6. Design the mechanics model, before any mechanic is built (issue 64). Health, energy, effects,
   damage and the rest are not added one at a time as each is wanted: an attempt to do so on
   2026-12-01 was taken back out at the owner's word.
7. Build the mechanics against that model, each measured as it lands. What a client is sent at
   each stage comes from a source under Rule 0 and is entered in `docs/port/09-parity-audit.md`.

The owner has not said where step 6 falls among steps 4 and 5; it is listed here because nothing
after it can start without it.

## The decisions this plan needs

Each is in `docs/port/20-open-issues.md` under the number given. Issues 46, 49, 50 and 57 are no
longer here: the owner settled them on 2026-11-28
(`docs/decisions/0018-a-running-copy-and-its-clock.md`).

| # | decision | recommended |
|---|---|---|
| 47 | Whether a group is created with its copy and woken at the compass edge, or created at the compass edge. | Created with the copy, woken at the edge. |
| 48 | Whether grids are dropped. A deviation from the reference, needing a record under `docs/decisions/`. | Dropped: a copy is one grid. |
| 51 | The size of the worker pool, as a setting. | A setting, in the reference's shape (`MapUpdate.Threads`). |
| 52 | Whether an action keeps its extra tick. Keeping it at 100 ms makes a pass 500 ms; ticking the tree faster than the world needs a second clock; dropping it finishes a pass in one tick and changes the timing against the source. | Dropped, with the reaction delay stated for each enemy as a setting. Settled together with the node semantics of `docs/port/11-content-and-behaviour.md`. |
| 53 | The reaction delay for interrupts and for noticing a change. | A stated delay, never zero. |
| 54 | Whether an enemy decides on events with a slow re-check, or on every pass. | On events with a re-check. |
| 55 | Whether the specialised builds are ported after the generic engine. The skill records' home is settled: each is in its skill's own `skill.json` (`docs/decisions/0019-a-skill-is-a-folder.md`). | The generic engine first. |
| 64 | The mechanics model: what a body holds and how mechanics change it and each other. | Not designed; no recommendation yet. |
| 58 | Which source the first enemy on a client is ported from, and whether its content comes with it. | The fork's `NpcPackets.rs` and `Districts/Npcs.rs`, with each point where Rurik disagrees settled against the retail capture first; its 11 maps of placements as the first content, into this tree's pack. The fork is a port of ASURA's NPC code and is not yet read whole (`docs/port/17-research-code-feature-inventory.md`). |
