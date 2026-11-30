# 0018 - A running copy owns its bodies, runs on its own deadline, and is handed the time

Status: accepted (owner, 2026-11-28). It settles issues 46, 49, 50 and 57 of
`docs/port/20-open-issues.md`. The plan it belongs to is `docs/port/25-world-simulation.md`.

## The question

Every map of this game is an instance, so a server runs many copies of maps at once and most of
them are quiet. The reference has one large world and treats an instance as the exception. Four
things had to be decided before a copy could be given enemies:

- when a copy runs;
- where a player's message is handled;
- whether a copy reads the clock;
- where a character's state lives while it plays.

## The decision

1. **A copy runs on its own deadline.** Each copy somebody is inside is due
   `World.SimulationTickMs` after it was last due; a copy nobody is inside is not due at all
   (`Districts::due`, `game/src/Districts/mod.rs`). The world's update steps the copies that are due
   (`World::update`).
2. **A player's message is handled by its copy when it arrives**, under that copy's lock. It is not
   queued for the copy's next step.
3. **A copy is handed the time and reads no clock** (`RunningCopy::step`, `join`,
   `report_position`). When it needs a random number it will be handed that too.
4. **A character's state is to be held by the world while the character is in a copy** - its sheet,
   items, unlocks and position - and written to the database outside the step. **Not yet**: it is
   built when the first enemy exists and many bodies act at once. Until then each operation of the
   world reads and writes the character database as it runs (the `Rules.rs` of each noun).

## Why this leaves the reference

The reference updates its maps from one world timer (`MapMgr::Update`,
`src/server/game/Maps/MapMgr.cpp:251`, `i_timer`), in three classes on a rotation (`:272-298`),
because most of its maps always have somebody in them. Here most copies are empty or idle, so a
copy that has nothing to do is the common case and must cost nothing. A fixed tick for every copy
is this decision's special case - every copy asking for the next tick - so nothing is lost by it.

The rest follows the reference: a map owns its objects (`Maps/Map.cpp:436-538`), the world's one
loop decides which maps run, and handlers call into the objects.

The reference keeps a player's state in memory and saves it on a schedule (`Player::SaveToDB`).
Point 4 is that arrangement, taken later.

## Why a message is not queued

ASURA handles a message when it arrives, under the instance's lock
(`ASURA/crates/asura-world/src/instance.rs:233`, `with_slot`), and its clock is a separate thing.
Queueing a message for the next step would delay every answer by up to one tick, and no source
shows a server doing that to this client. If the worker pool (issue 51) needs queued input, that
is a new decision with a measurement behind it.

## What is built, and what is not

Built on 2026-11-28: points 1 to 3, with movement and every rule a connection used to decide for
its own player moved to the copy and the world (`docs/port/25-world-simulation.md`, "What runs
today"). A copy can hold a body no player owns and walk it; nothing
puts one there and no client is told of one.
It passes this tree's tests and both programs' end-to-end tests. A client has not judged it.

Not built: point 4; a copy saying when it next needs to run, so a quiet copy somebody is inside is
still stepped every tick; the worker pool, so one thread steps every copy.

## How to undo it

- Point 1: step every copy from one world timer in `World::update` and drop `Districts::due`.
- Point 3: read the clock inside `RunningCopy::step`.
- Points 2 and 4 are arrangements of code, not switches; undoing either is a change of its own.
