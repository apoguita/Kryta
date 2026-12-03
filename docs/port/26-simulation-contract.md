# The world simulation component: its contract

**Status (owner, 2026-11-29):** the rules below are agreed. The operations are separated into files
by noun, with items in a directory of their own, and the piping for agents no player owns is added
and nothing beyond it - both done on 2026-11-29. Next is the game-rules ledger
(`docs/game-rules.md`), detailed by rounds of questions and answers over what this tree supports
today, for one player and for several accounts; what else is done with the code is defined after
that. Where a line is still a choice, it is marked *proposed*.

The plan and its research are `docs/port/25-world-simulation.md`. This page is shorter and stricter:
what the component is, what it owns, how it is called, and what it must never do. What a client is
sent is not its subject; every packet still comes from a source or a recording (Rule 0, `AGENTS.md`).

## What it is

The world simulation is the part of `game/` that holds every running copy of every map and decides
what happens in them. Everything that is play is decided there and nowhere else (owner, 2026-11-28:
"everything gameplay related should be on world").

| inside the component | outside it |
|---|---|
| the world, its directory of copies, each running copy | sockets, ciphers, the session's conversation (`game/src/Server/`) |
| the bodies in a copy and their movement | reading a message and building its answer (`game/src/Handlers/`) |
| the rules of play: arriving, districts, travel, items, titles, creation | the packet builders (`game/src/Server/Packets/`) |
| the clock of each copy | the database layer (`database/`) and the login program |
| | what a map contains: its content is configuration (below) |

**One part of it is not designed: the mechanics model** - what a body holds (health, energy,
attributes, effects) and how the game's mechanics change those things and each other. The rules
below say where a rule of play is decided and how the component is called; they do not say what
the mechanics are. That design comes before any mechanic is built, because the mechanics act on
each other and a server may add its own (owner, 2026-12-01; `docs/port/25-world-simulation.md`,
"What this page covers, and the part it does not"; `docs/port/20-open-issues.md`, issue 64).

## What it owns

| state | owner | file today |
|---|---|---|
| which copies exist, their district numbers, who may enter, when each is next due | the directory, one for the world | `game/src/Districts/mod.rs` (`Districts`) |
| the bodies in one copy, who is told about them, that copy's one clock | the running copy, behind its own lock | `game/src/Districts/Running.rs` (`RunningCopy`) |
| the catalogue: maps, entry points, doorways, path graphs, item definitions, settings | the world, read once at start-up and never changed | `game/src/World/mod.rs` |
| a character's row, items, unlocks and position | the character database, reached only through the world | `game/src/World/Players.rs` for the databases; the `Rules.rs` of each noun for the operations |

A connection owns its socket, its cipher and the channel a copy pushes into. It owns no state of
play.

## How it is called

Three callers, and no fourth:

| caller | may call | may not |
|---|---|---|
| the world loop (`worldserver`) | `World::update`, which steps the copies that are due | step a copy any other way |
| a handler, for its own player's message | an operation of the world or of the copy its player is in; it is answered with plain data and builds the frames itself | decide a rule, touch a database, reach another player's connection |
| a script or an operator command | the same operations a handler calls | anything a handler may not |

A copy tells its connections through the channel each gave it on joining (`RunningCopy::join`,
`Pushed`). Nothing else writes to another player's connection.

## The rules

1. **A rule of play is decided once, in the component.** A handler that contains an `if` about the
   game is a defect.
2. **A copy is handed the time and reads no clock** (`RunningCopy::step`). A random number, when
   one is needed, is handed in the same way.
3. **A copy does no socket work and no database work in its step.**
4. **A message is handled when it arrives, under its copy's lock**, not queued for the next step
   (`docs/decisions/0018-a-running-copy-and-its-clock.md`).
5. **A copy nobody is inside is not stepped.**
6. **Every frame a copy or an operation causes has a source** (Rule 0). The component decides when
   and to whom; it never invents what.
7. **The component holds no content.** No position, behaviour, route, path or patrol is written in
   code, and none is shipped by this project as if it were the service's. See below.
8. **One home for each thing.** An operation lives with the noun it is about (below), and the world
   is the one handle a caller holds.

## Where a map's content plugs in

Owner, 2026-11-29: where an agent stands, what it does and where it walks are configuration of the
map itself. The service provides the mechanism and no data.

| the service provides (mechanism) | the map's configuration provides (data) |
|---|---|
| putting a body no player owns into a copy, and taking it out | which agents a map has, and where each stands |
| walking such a body with the copy's clock | where it walks: its route, path or patrol |
| telling the clients in range about it, from a ported source | what it is: its definition |
| running a behaviour the configuration names | which behaviour, and its parameters |

**Built:** a copy holds a body no player owns, walks it with its clock and takes it out
(`RunningCopy::spawn`, `despawn`, `with_unowned`, `game/src/Districts/Running.rs`; 2026-11-29). A map
states its agents in `agents.json` in its own folder, beside `basic.json`, `spawns.json` and
`portals.json`, read once at start-up by `game/src/Maps/Pack.rs` through the strict reader
`game/src/Maps/Population.rs`; a map with no such file has none. A copy is given its map's
population when first entered (`World::admit` -> `RunningCopy::populate`, ids from the players'
counter, each living one a `Unit`), and a client is told the agents in range of its body, at load
and while it walks, with retail's messages and order (`game/src/Districts/Sight.rs`;
`docs/port/09-parity-audit.md`, section 5). Only the Isle of the Nameless has a file
(`maps/unplaced/280/agents.json`). It has no groups, no waking and no behaviour: nothing moves,
fights or talks. The owner's limit (2026-11-29): only the piping that is necessary, and nothing
beyond it.

## Where today's code does not meet this

| gap | rule |
|---|---|
| a copy's state is in two places joined by a handle: the directory's entry and the `RunningCopy` | 8 |
| an operation reads and writes the character database on the calling connection's task, while its packet is answered | 3, in spirit: the step itself does none |
| nothing but a connection can be told an operation's answer: the handler builds the frames | none; stated so it is not mistaken for done |
| no test fails when a handler decides a rule or reaches a database | 1 |

Where each operation lives (2026-11-29), each still an operation the world offers. Items are in a
directory of their own and not an agent's (owner, 2026-11-29); the session chose the other homes.

| operations | home |
|---|---|
| `arrive`, `sheet`, `preferences`, `saved_position`, `save_position`, `display_title` | `game/src/Characters/Rules.rs` |
| `create_character` | `game/src/Creation/Rules.rs` |
| `admit`, `depart`, `record_last_outpost`, `entry_point`, `place_for_travel` | `game/src/Districts/Rules.rs` |
| `crossing`, `hosted`, `teleport_target`, `start_travel` | `game/src/Maps/Rules.rs` |
| `inventory`, `drawn_wearing`, `move_item`, `equip_item`, `drop_item`, `change_display_mode` | `game/src/Items/Rules.rs` |
| `attach_characters`, `attach_login`, `characters`, `travels` | `game/src/World/Players.rs` |

## What is decided, and what is not

| | |
|---|---|
| the rules | agreed (owner, 2026-11-29) |
| the operations separated by noun, items in `game/src/Items/` | agreed (owner, 2026-11-29) and done |
| agents no player owns | piping only (owner, 2026-11-29), done; the file a map states them in is not designed |
| the order | the ledger next; further code after it |
| the mechanics model | not designed (owner, 2026-12-01); nothing a body holds beyond its position and its walk exists. What it is to be designed against is gathered (`docs/port/25-world-simulation.md`, "The whole picture") |

Still the owner's to decide:

1. Whether the directory's entry and the running copy become one thing.
2. Whether a map's agents are a file in the map's folder, as proposed.
3. Whether a test is to enforce rule 1, in the way `authserver/tests/separation.rs` enforces the
   library boundary.
