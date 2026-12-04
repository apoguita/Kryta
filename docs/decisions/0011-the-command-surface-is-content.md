# 0011 - Commands are AzerothCore's command tree

Status: accepted, 2026-12-03, replacing the earlier decision that command names were JSON rows mapped
to a registry of operations. The owner asked for a proper command system built on AzerothCore's
("we have the chat commands so far that are hacked together, we need a proper system, we can also
use azerothcore systems").

## Decision

Commands are AzerothCore's `ChatCommands` system (`src/server/game/Chat/ChatCommands/`,
`src/server/scripts/Commands/` at `30a36ec4d`), ported:

- **A command is declared in code by a command script**, as AzerothCore's `cs_*.cpp` declare theirs:
  a name, a handler with typed arguments, the security level it needs and whether the console may run
  it (`ChatCommandBuilder`). The scripts are `scripts/src/Commands/`, registered on the script manager
  as `CommandScript`s (`game/src/Scripting/mod.rs`).
- **The flavor's command table gives each command its help text and, where it differs, its level**:
  `config/flavors/<flavor>/Server/commands.json`, AzerothCore's `command` table (`name`, `security`,
  `help`). A row naming no command is logged and skipped; a level that differs from the script's
  overrides it with a warning (`LoadCommandMap`, `ChatCommand.cpp:82-138`).
- **One tree, every caller.** The tree (`game/src/Chat/ChatCommands/ChatCommand.rs`) is built once at
  start-up and held by the world. A chat line after `/` (`game/src/Handlers/ChatHandler.rs`), the
  embedded console (`worldserver/src/CommandLine/`) and the loopback control endpoint
  (`worldserver/src/RemoteAccess/`, AzerothCore's SOAP) all run a line through it with a
  `ChatHandler` (`game/src/Chat/Chat.rs`); the console and the endpoint run as AzerothCore's
  `CliHandler`, on the world's update thread. `kryta-cli` and the panel's Console page send a command
  line to the endpoint. A token may be any unique prefix; an ambiguous one lists the candidates; a
  handler that fails without a message is answered with its help.
- **Who may run what is a security level**, AzerothCore's `AccountTypes` (`common/src/Common.rs`), or,
  for a required value of 200 or more, an RBAC permission (`ChatCommand.cpp:505-524`). An account's level
  is its `account_access` row for the world (none is `SEC_PLAYER`) and its permissions are AzerothCore's
  RBAC (`docs/decisions/0021-account-security-is-the-database.md`); by the command table's rows
  `modify health`, `modify health max`, `modify energy` and `modify energy max` need level 2, a game master. The console sees `Console::Yes` commands
  only, whatever their level.

## What this tree does differently, and why

- The command marker in game is `/`, the Guild Wars client's, not AzerothCore's `.` or `!`; the
  console takes a line with or without any of them. The help texts say `/`.
- No target is recorded, so a command's selected player is the speaker - AzerothCore's own answer when
  nothing is selected.
- No command hooks (`OnBeforeIsInvokerVisible` among them), no `.reload command`, no `readline` completion on the console (the tree
  answers completions for the day it has a line editor). The control endpoint authenticates the one
  service credential, not an administrator account as SOAP does.
- The texts are AzerothCore's `acore_string` rows (`game/src/Chat/Language.rs`), in code until a
  flavor's strings file is placed (`docs/port/20-open-issues.md`). A line no command matches answers
  AzerothCore's "Command '...' does not exist" (`LANG_CMD_INVALID`) where GWPS answered "Unknown
  command", and `/tp` with no name answers its help.
- Health and energy are each set by the same two commands, the owner's (2026-12-03, 2026-12-04):
  `/modify health 480` sets current health and `/modify health max 480` sets maximum health, and
  `/modify energy` and `/modify energy max` do the same for energy, where AzerothCore's `modify hp` and
  `modify energy` each set both to one value (`scripts/src/Commands/cs_modify.rs`). The commands are one
  cohesive set: a number that can be set has both commands.
- GWPS's commands (`tp`, `teleport`, `maps`, `stuck`) keep GWPS's behaviour inside command scripts
  (`cs_tele`, `cs_misc`), at level 0.

## What proves it

The tree's own tests (`game/src/Chat/ChatCommands/ChatCommand.rs`: prefixes, ambiguity, levels, the
flavor's override, help on failure, a game master's `modify hp` changing a body, in the tree's own test table), the console's
(`worldserver/src/CommandLine/mod.rs`) and the endpoint's (`worldserver/src/RemoteAccess/mod.rs`), and
the running world answering `kryta-cli server info`, `commands`, `help server info` and `ser inf`.
**Not yet seen on a client:** a `/` command in game since this change.
