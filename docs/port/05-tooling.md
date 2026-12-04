# The tools: what this tree owns, and what it still borrows

A server is not the only thing this project runs. There is a client to patch so it talks to us instead
of ArenaNet, a machine setting that decides whether it reaches us at all, and captures that say what
the client sent when a log is not enough. Those are tools, they are part of the deliverable, and they
live in this tree.

## The rule

**No tool reads another project's tree at run time.** A tool here takes its input from this repository
or from the machine, and a fact it needs from outside is imported once, as data, with the import named.
A port that reaches into `C:\Users\Apo\Documents\GitHub\ASURA` when it runs is not ported yet - it is
borrowed, and the borrow is the thing that breaks when that tree moves.

Two consequences:

- An imported row set is data, not a link: `config/flavors/Vanilla/World/creation/inventory.json` and `config/flavors/Vanilla/World/creation/equipment.json` are this
  tree's files, and `tools/import-creation-inventory.py` is the record of where they came from. Running
  it again is provenance, not a dependency - nothing in `cargo test` or either program calls it.
- A tool that must depend on something external says so at the top of its own file, and says what
  happens without it.

No Rust code in this tree names ASURA's tree or `research/` at run time; the mentions are citations in
comments. What remains: `tools/client/sniff-capture.py` still honours the `ASURA_PY32` variable beside
`KRYTA_PY32`, `tools/import-creation-inventory.py` defaults to `C:\Users\Apo\Documents\GitHub\ASURA`
(the provenance run), and the `doc` of most rows in `config/flavors/Vanilla/World/vanilla-title-wire.json` (37 of
45 tracks, 82 of 98 ranks) cites a capture under `research/`, which is gitignored and so is not in a
clone.

## What is here now

| tool | is | needs | ported from |
|---|---|---|---|
| `tools/client/patch-gw.py` | builds `Gw.custom.exe`: the connection patches and one import-table entry that makes the client load `Kryta.dll` by itself (`tools/client/dll_patch.py`); builds the DLL with cargo and installs it beside the client. Works on any client build its two connection patterns fit | `pefile`; Rust with the `i686-pc-windows-msvc` target (`rust-toolchain.toml` installs it), or a built DLL with `--dll` | ASURA `client-patcher/patch-gw.py` for the connection; [the client platform](22-client-platform.md) for the DLL |
| `tools/client/dll_patch.py` | adds `Kryta.dll` to a client's import table | `pefile` | this tree's own |
| `tools/client-dll/` | `Kryta.dll`, a Rust crate (`kryta-client`): what Kryta adds to the client, found by byte pattern and hooked while the client runs | built for `i686-pc-windows-msvc` | Py4GW Reforged Native for the scanner, the offset resolver and the hook layer |
| `tools/client-link/` | the messages of the link between `Kryta.dll` and the server, used by both ends (`kryta-client-link`) | - | this tree's own |
| `tools/client/keys.txt` | the key material the patch writes: `generator`, `prime`, `server_private`, `server_public` | - | ASURA `client-patcher/keys.txt`; the prime and `server_private` are the same values as `shared/src/Cryptography/Handshake.rs` |
| `tools/client/hosts-redirect.py` | sends the client's seven baked-in names to this machine, or puts them back; recognises a block an earlier tool left | an elevated shell to write the hosts file | ASURA `client-patcher/hosts-redirect.py`, itself from GWPS `tools/hosts-gwps.ps1` |
| `tools/adapt-protocol-table.py` | moved the ported message table into `game/src/Server/Protocol/Tables.rs`, once | nothing; it is the record of the move | ASURA `crates/asura-protocol/src/packets.rs` |
| `tools/import-creation-inventory.py` | imported the bags, items and profession sets into `config/flavors/Vanilla/World/creation/inventory.json` and `equipment.json`, once | a checkout of ASURA to read | ASURA `state/inventory/seed.rs` and `default_equipment.rs` |
| `tools/split-protocol-table.py` | split the merged protocol table into `game/src/Server/Protocol/Tables.rs` (682 world rows) and `authserver/src/Protocol/Tables.rs` (100 login rows), once | nothing; it is the record of the move | this tree's own move |
| `tools/extract-protocol-types.py` | moved the table's types into `shared/src/Packets/Types.rs`, once, after the split | nothing; it is the record of the move | this tree's own move |
| `tools/repoint-table-names.py` | points each split table's name module at `shared::packets::types`; idempotent | nothing | this tree's own move |
| `tools/recover-game-rules.py` | recovered the owner's ledger into `docs/game-rules.md`, as ASCII, from ASURA's history | a checkout of ASURA with its history | ASURA `git show f7c2f31:docs/36-game-rules-ledger.md` |
| `tools/client/sniff-capture.py` | captures the live client's packets into a JSONL file (see "Capturing a client" below) | Py4GW_Stealth and a 32-bit Python; an elevated shell | ASURA `tools/sniff-capture.py` |
| `tools/client/vitals-watch.py` | reads, twice a second, the health and energy the running client itself holds for the player - its agent (`hp`, `max_hp`, `energy`, `max_energy`, the rates) and the world context's map-agent record - with the map, the agent id and morale, into a JSONL file; a read-only connection that writes nothing to the client | Py4GW_Stealth and a 32-bit Python; an elevated shell; it loads `sniff-capture.py` for finding the client | this tree's own |
| `tools/client/capture-fresh-character.ps1` | elevates, finds the one retail `Gw.exe`, and runs `sniff-capture.py --raw` into `recordings/client/raw/fresh-character-<stamp>.jsonl` while a character is created | 32-bit Python 3.13 under `%LOCALAPPDATA%`, Py4GW_Stealth (`PY4GW_STEALTH` or `%USERPROFILE%\Py4GW_Stealth`) | this tree's own |
| `tools/capture/read.py` | reads a capture back in the layer it declares - `--describe`, `--header`, `--limit`, `--assume-layer`, `--self-test` - and refuses a file that states no layer | nothing; it is Python 3 and standard library only | ASURA `tools/capture-read.py` |
| `tools/capture/diff.py` | compares two captures message by message: agreement count, then the first divergences with both payloads; refuses a struct-layer file against a wire-layer one, because the two widen fields differently | nothing; standard library only | new; the comparison workflow `0012-chat-text-is-sent.md` used by hand |
| `tools/capture/capture_file.py` | the one implementation of the layer rules both of the above use | nothing | ASURA `tools/capture-read.py`'s layer half |
| `worldserver --bin kryta-cli` | the standalone operator client, AzerothCore's SOAP caller: `kryta-cli <command line>` sends one line to the world's `POST /v1/commands` and prints what the command printed (`kryta-cli server info`, `kryta-cli commands`, `kryta-cli help server info`), `--help` prints the usage, and `init-credential <file>` creates and restricts the service credential. It holds no command of its own: the line runs through the world's command tree as the console runs it. The port and credential come from `Control.Port`/`Control.CredentialFile` in the world program's settings - its file in the flavor `config/flavor.json` names, with `config/machine.json` over it (another file with `-c`), or from `--port` and `--credential-file`, so no plumbing is typed per call | a running world with `Control.Enable` and a credential file | new; the client ASURA's supervisor verbs are the precedent for |

## Capturing the server

`worldserver`'s `CaptureFile` names where to record the wire: every game message, both directions, as
plaintext JSONL with two-byte headers, after ARC4 on the way in and before it on the way out
(`game/Server/Capture.rs`, ported from ASURA `crates/asura-world/src/capture.rs`). Empty is off. The
record is `{seq, t, direction, header, size, data}` after a header record that states the layer, so a
reader never has to guess; the writer flushes after every batch it sends and every 200 ms otherwise, and
flushes when a connection ends and when the program stops, because the last frames of a session are what
a capture is for.

```powershell
# in worldserver.json: "CaptureFile": { "value": "logs/session.jsonl" }
python tools/capture/read.py logs/session.jsonl --describe
python tools/capture/read.py logs/session.jsonl --header 0x005D
```

The path is the operator's: `logs/` is a scratch folder Git ignores. `recordings/asura/` holds ASURA's
own captures, and no folder under `recordings/` is assigned to this server's yet
(`recordings/README.md`).

Proved against a live session on this machine: the end-to-end test's world, run with
`AC_CAPTURE_FILE` set, wrote 564 records of a real creation-and-load conversation; the reader described
the file (`tool: worldserver`, `layer: wire`, `header_len: 2`) and printed the load head `0x017C`, the
inventory stream `0x0161`, the chat body `0x005D` and its tag `0x0061`. **That last pair is also how a
fault was read rather than guessed**: the body's declared unit count is `0800` (8),
`docs/decisions/0012-chat-text-is-sent.md` records the measured bytes as `5d00 0800 0108 0107 ...`, and
the assertion in `worldserver/tests/end_to_end.rs:960-963` expects the same 8.

`tools/capture/diff.py` was proved on the same pair: a capture against itself agrees on every one of its
564 messages and answers zero; two runs of the same test agree on 551 of 564 and the first three
divergences are named with both payloads - a fresh character's guid in `0x0188`, a scattered spawn point
in `0x0196`, and a counter in `0x001F` that read 6 and 7. A pair whose layers differ is refused (exit 2)
rather than compared, because a struct record and a wire record are not the same bytes.

## The supervisor's channel and both exit codes

The channel is tested over a real loopback socket, not only by hand: `Control.rs` binds port 0, connects
a client, sends `stop world` and answers it the way the supervisor's loop does, then reads `status` and
gets one line per service, then a line that is not a verb and gets an error. `cargo test -p
kryta-supervisor` is the command.

Both exit codes of the reference's contract (`Main.cpp:434-439`) were observed on this machine:

- **`2` restarts the service.** `kryta-cli ... world.restart` (the operation that is now the command
  `server restart`) answered "Restarting: this process stops
  and the supervisor starts it again"; the supervisor logged `asked to restart (exit 2), request 1 of 5`,
  the world's process id changed, the stack stayed up with one world in it, and the new world answered
  its status again.
- **`0` stops the stack.** `kryta-cli ... world.exit` (now `server exit`) answered "Stopping the world"; the supervisor
  logged `world | exited with exit code: 0; stopping the rest`, stopped `auth` and `manage`, and left no
  process behind. That is the rule this file states: a service that ends on its own stops the rest.
  The first service that makes that terminal decision supplies the stack's exit code. Remaining children
  are then stopped as consequences; on Windows their control-event status (for example
  `0xc000013a`) cannot replace the initiating service's normal `0`.

The clients' own codes were checked too: `kryta-supervisor status` answers 1 when nothing is listening,
`--help` answers 0, and `kryta-cli` answers 1 with the reason when the world is not there.

## One command tree, every caller

Commands are AzerothCore's `ChatCommands` system (`docs/decisions/0011-the-command-surface-is-content.md`):
each is declared by a command script in `scripts/src/Commands/` (`cs_misc`, `cs_modify`, `cs_server`,
`cs_tele`), the tree (`game/src/Chat/ChatCommands/ChatCommand.rs`) is built once at start-up, and
`config/flavors/Vanilla/Server/commands.json` gives each command its help text and, where it differs,
its security level. The chat line after `/`, the console and the control endpoint all run a command line
through that one tree with a `ChatHandler` (`game/src/Chat/Chat.rs`), on the world's update thread; a
token may be any unique prefix, an ambiguous one lists the candidates, and a line no command matches
answers "Command '...' does not exist".

Proved on this machine: the running world answered `kryta-cli server info`, `kryta-cli commands`,
`kryta-cli help server info` and `kryta-cli ser inf` (the prefix form). **Not yet seen on a client:** a
`/` command in game since the tree replaced the earlier operation registry.

**Accepted on a live client before the tree** (the earlier operation registry): the owner connected `Gw.custom.exe` to this tree's world,
typed a line in chat and saw it rendered, and typed `/maps` and saw a list of maps. The line's frames are
`5d 00 08 00 08 01 07 01 h e l l o 01 00` and `61 00 01 00 03` in the capture, which is what
`docs/decisions/0012-chat-text-is-sent.md` records as measured - the body's count is eight because it
counts the two wrapper units, the text and the terminator.

The recovered control-panel and research requirements are in `docs/port/12-research-and-control-panel.md`.
The research and plan for the operator's surfaces - the command line, a console over the same command
table in-game chat uses, and a control console over recordings, analysis and maps - are in
`docs/port/14-operator-surfaces.md`, which also surveys research projects. Eden is a potential
patchable client for debugging and automated research; its proposed role is recorded in
`docs/port/12-research-and-control-panel.md`.

## The administration tool

```powershell
copy tools\manage\manage.json.dist tools\manage\manage.json   # then state the three database strings
cargo run -p kryta-management-service -- -c tools\manage\manage.json  # http://127.0.0.1:6602/
```

`tools/manage/` is the Configuration Manager: the operator's web front door. It is not a game server -
no client talks to it, it serves no game protocol, and neither server program knows it exists
(`docs/decisions/0008-administration-tool.md`). It links the same libraries the servers link and reaches
existing data through the nouns' own repositories, so what a page writes is what a server reads. Its
scope and ordered delivery record are canonical in `14-operator-surfaces.md`.

The panel is layered, and each layer knows only the one below it. `web/` holds the shell every page is
drawn into, the panel's stylesheet and the components a page is built from; `view.rs` holds the game's own
names for the numbers a row stores and the row shapes a page lists; `pages/` holds one module per
destination; and `lib.rs` holds one routing table plus the two owners the panel asks - the supervisor for
process lifecycle, the running world for commands. Its destinations follow the game's ownership, not
the database layout: the server hosts Accounts; an account owns its Players (the characters); and a
player's page owns its own data - campaign and professions, level and stored experience, carried gold,
position, inventory and equipment (the item rows), titles, and the maps it has unlocked. Accounts and
Players are separate rail categories because account-owned state and player-owned state are different
owners; the account page lists the players it owns and its Players tab opens them.

Three rules keep the surface trustworthy. A page is served before any other process is asked: the
supervisor's status, the world's list of commands and the world's own status are probed by the page
after it has answered, so a missing or slow owner never delays a page. A destination that does not work
is not in the rail - there is no placeholder page pretending to be a roadmap step. And every write
answers a `303` whose `Location` header the browser follows, so a form's outcome is the page it names.
The stylesheet is one asset (`GET /static/style.css`) served from the program's own memory; there is no
JavaScript except the three probes, and the pages work without it.

`tools/supervisor/` is `kryta-supervisor`, and it is the one command that runs the stack: it reads
`tools/supervisor/stack.json` - a service per row, with the program, its arguments and the port it
binds, plus `control_port` and `console_service` - starts every service, waits for its READY handshake,
and stops them all together on Ctrl+C. A service that dies on its own stops the rest and the command
answers that service's exit code. The arrangement is ASURA's `asura-supervisor` (this tree's programs
are several, and one command that runs them is what makes a stack a stack); the *list* is data, so a
second world or a changed port is an edit in that file, not a program change.

**Its console is the stack's, not the services'.** A service's standard output is never shown: the
supervisor reads it for the handshake, keeps a thirty-line tail for a failure report, and prints only
its own lifecycle lines and a service's standard error. `--logs` mirrors the output when that is what is
wanted. The services themselves log where their appenders say - `Server.log`, `Auth.log` and
`Errors.log` - and `03-tracing.md`, "What reaches a screen", is the rule. The `READY: listening on ...`
handshake is printed to standard output only when `KRYTA_STACK` is set, which this program sets; it is
consumed here and never shown.

`console_service` is empty, and that is deliberate: with a service's output hidden, an embedded console
would answer into nothing. Run a program directly when you want its console, and use `kryta-cli` (or
`kryta-supervisor status`) for one that is running under the stack. Set the key to a service name only
if that service's output will not be hidden - whose only current reader is a terminal run of the
supervisor with `--logs`.

It owns the control channel (`tools/supervisor/src/Control.rs`), a loopback line protocol with
`status`, `stop [service]`, `restart <service>` and `quit`, so a running stack can be asked what it is
doing and told to restart one thing without a second owner of its processes. And it reads the
reference's exit-code contract (`Main.cpp:434-439`): a world that exits `2` asked to be restarted, and
this program - the restarter that comment names - starts it again, up to five times before stopping the
stack. Health checks beyond the handshake are still not done, and the header says so.

**A service that is already running is attached to.** `stack.json` names a port for each service, and
before a service starts the supervisor looks at it. If a listener is already there, it asks the
operating system which process owns it. A process running the same program as the service is that
service, already running: the stack attaches to it - counts it as up, does not start a second copy,
and does not stop it (owner, 2026-11-24). `status` shows it as `up on <port> (attached)`. Because
this stack did not start it, stopping the stack leaves it running, and `stop <service>` answers that
it is not this stack's to stop. `restart <service>` takes it over: the running copy is stopped and
this stack starts and watches its own (`take_port`), which is also what the exit-code-2 restarter
does. A program this stack does not run is never killed: the supervisor names it and refuses to
start, so a stranger holding one of the stack's ports is one clear line instead of a half-up stack.

The supervisor's own control port is still claimed outright (`take_control_port`): starting a second
stack replaces the first supervisor instead of half-existing beside it.

Proved on this machine on 2026-11-24: with a world started on its own, the stack reported
`world | already running on port 6113 (pid ...); attached, not started again`, came up with the other
two services, answered `stop world` with the refusal, and after `stop` the attached world was still
running. Earlier, with a `powershell.exe` holding 6602, the supervisor refused, exited non-zero, and left the stranger alive.

```powershell
cargo run -p kryta-supervisor                # the stack: every service, stopped together on Ctrl+C
cargo run -p kryta-supervisor -- --check     # start, wait for every READY, stop, report
cargo run -p kryta-supervisor -- status          # ask the running stack what it is doing
cargo run -p kryta-supervisor -- restart world   # start one service again
cargo run -p kryta-supervisor -- quit            # stop every service and exit
```

The binaries it starts are `target/debug/<program>.exe`; every one is built by the supervisor itself
before it starts (`cargo build -p <program>`, with cargo's own output on the console), so the stack runs
the code in the tree and the single command is enough from a fresh checkout, and a program that fails
to build says so with cargo's reason rather than starting nothing.

The panel was rebuilt on 2026-11-23 (`docs/port/23-control-panel.md`): the service answers JSON under
`/api/v1/`, and its pages are static files served at `/` that route on the `#` part of the address. The
addresses the panel had before - `/accounts`, `/players/{uuid}`, `/status`, `/static/style.css`,
`/api/navigation/maps` and the redirects for older ones - no longer exist.

| page | is | state |
|---|---|---|
| `#/overview` | the counts, the services, the running world's own answer, and what needs attention | done - unreachable data is named, not shown as zero |
| `#/services` | the running supervisor's state and its restart, stop and stop-all controls | done against the existing loopback channel: `SupervisorStackFile` supplies its `control_port`; the panel cannot start a missing supervisor because it has no start protocol and must not become one |
| `#/console` | the commands the console may run, and a command line to run one | done against the existing world endpoint: it lists the world's `commands` answer, sends a command line to `/v1/commands`, and shows what the command printed or its error; it does not dispatch commands itself |
| `#/accounts`, `#/accounts/{id}` | the login identities; one account's identity, EULA state, activation, removal and players | done - the portal token is masked until asked for |
| `#/players`, `#/players/{uuid}` | every character with the account that owns it and a data check; one character's identity, position, item rows and unlocked maps (R12); create, rename, level (1 to 20, R48), remove | done - a character is created from the creation record lists and the pack's campaign spawn data, by the panel's own copy of the creation; removal deletes the row with its own items and unlocks |
| `#/content` | the world pack's maps with their entry points and arrivals (R13/R21), the creation items and sets, the title and metric sheets, the copies the world has open, and the world list | done - read only: content is the pack (`docs/decisions/0014-the-world-content-is-a-pack.md`), read through the same reader the world uses |
| `#/navigation` | the extracted path-graph cache: inspection, and one selected map dumped in from `MapArchiveFile` | done - the cache is an operator asset, not state the running world owns |
| `#/flavors` | the flavors this machine holds, the one it runs, and making another as a copy | done - `ConfigFolder` in `manage.json` says where `flavor.json` and `flavors/` are; a chosen flavor runs from the next restart of the stack |
| `#/settings` | the two programs' settings in the running flavor with the machine's values over them, key by key, each with the file that states it | done - a value is changed in the file that states it (the flavor's or `config/machine.json`); passwords are masked by the reader and are changed in the file |
| `#/schema` | each database's own record of what its updater has applied, against the files on disk | done - read only; `changed` is the one to act on before a server refuses to start |
| `#/recordings` | the capture command to run by hand with its instructions, what a capture needs, and the library with its index | done - the panel cannot run the client capture, which needs an elevated shell |

The routes, what was proved on 2026-11-23 and how, and what is not built are in
`docs/port/23-control-panel.md`, "What is rebuilt".

The world's status was proved against a live world on this machine, three ways, with the panel as it was before the rebuild. With the world running and
`Control.Enable` on, `kryta-cli --port 7878 --credential-file worldserver/control.credential world.status` (the operation that is now the command `server info`) answered
`World 2: 265 map(s) loaded.` and the same operation through `kryta-cli` with a wrong 32-character
credential answered `authentication failed` with exit 1; the manager's status page of that day rendered
`World 2: 265 map(s) loaded.` from the world's own queue; and with the world stopped the same page
answered "The running world did not answer. This is not an empty result" naming the refused connection.
`kryta-supervisor --check` then started `auth`, `world` and `manage` together and reported
`the stack is up: auth on 6112, world on 6113, manage on 6602`, so the manager is a stack service and
not a program started by hand.

`kryta-cli` was proved against a live world with the settings doing the plumbing, on 2026-12-03: the
world answered `kryta-cli server info`, `kryta-cli commands`, `kryta-cli help server info` and
`kryta-cli ser inf`, each reading the port and the credential from the world program's settings (its
file in the flavor `config/flavor.json` names, with `config/machine.json` over it). The client names no
command of its own - `commands` is the world's own list.
The endpoint's contract, `POST /v1/commands` with `{request_id, command}`, is pinned by
`cargo test -p worldserver`: a command answers 200 with `{"ok":true,"result":...}`; a command that
answered an error answers 400 with `"code":"command_failed"` and what it printed; an empty line answers
400 with `"code":"empty_command"` and is never queued; a request with no or a wrong credential answers
401 with `"code":"authentication_failed"`; another path answers 404 with `"code":"unknown_endpoint"`; a
full queue answers `unavailable` and a world that never answers `unknown_completion`.
`cargo test -p game` pins the tree: prefixes, ambiguity, levels, the flavor's override and help on
failure.

The EULA itself is a column now (`data/sql/base/db_auth/account_eula.sql`): the version an account
accepted, or 0 for none. The auth program's answer reports it, so a client that has accepted stops asking.

## Building and running the client

```powershell
pip install pefile                                                                    # once per machine
python tools/client/patch-gw.py "F:\GW\GW1\Gw.exe" tools/client/keys.txt
python tools/client/hosts-redirect.py status
& 'F:\GW\GW1\Gw.custom.exe' -authsrv 127.0.0.1 -portal 127.0.0.1
```

The patch does two things: it redirects the client to this server, and it adds `Kryta.dll` to the
client's import table, so the client loads the DLL by itself when it starts. The patcher then builds
the DLL (`cargo build -p kryta-client --release --target i686-pc-windows-msvc`) and writes it beside
`Gw.custom.exe`. `--dll` takes a DLL that is already built. The patcher does not check which client
build it is given.

What the DLL does, and what it needs:

- When the client starts, the DLL connects to the login program's client link - the `-portal` host,
  port 6650 (`ClientLink.Bind` in `authserver.json`). A file `Kryta.json` beside the client,
  `{ "link": "host:port" }`, names another address.
- The server sends it the offsets under `config/flavors/Vanilla/Client/`; it finds the client's title functions by
  them, installs its hooks, and is sent the custom title text.
- **The stack must be running before the client is started.** A client that cannot reach the link,
  or whose build the offsets do not fit, shows a message that says why and ends.
- It writes `Kryta.<pid>.log` beside the client: the build it is in, every offset, every hook, the first
  few times a title hook answers the client, and any fault inside the client with where it happened.

Edit the world pack's `titles.json` and restart the stack to change the title text. After a client
update, see `config/flavors/Vanilla/Client/README.md`: the offsets are corrected on the server and nothing is
rebuilt or redistributed.

`--retire-title-probes` archives the old title test executables beside the client.

The hosts block is **off by default and that is the normal state**: with the patch above the client
dials the address on its command line, so nothing needs the block. `enable --file-server` is for a
client built with `--detach`, which repoints the client's own DNS base name and therefore needs both
the block and a content server.

## Capturing a client

```powershell
# start an elevated PowerShell first: py4gw.connect() is a write, and refuses without it
python tools/client/sniff-capture.py --seconds 90 --dir both --out recordings/client/feature/<subject>/<name>.jsonl
python tools/client/sniff-capture.py --self-test        # needs neither a client nor elevation
```

Proved: the self-test passes from this tree (masking, record writing, the capture header), and the
copy carries the same records ASURA's did.

The capture tooling stays, in Python: many more recordings will be made (owner, 2026-11-23).

**Py4GW_Stealth is a declared dependency of this tool and of nothing else here.** It is a separate
project that injects into the client (`--py4gw-root`, or `PY4GW_STEALTH`); no program in this
repository reads from it. A record is the client's message *struct*, not the packed frame -
`docs/port/02-wire.md`, "Three kinds of capture", says which one a file holds, and so does the `layer`
field in the header of a capture this tool writes now; the older committed captures have no such field.

## Evidence

`recordings/` and `docs/evidence/` hold the measurements this tree cites, copied here so a citation
points at something in the repository. `docs/evidence/README.md` says what each file is, where it came
from, and that a document there is evidence rather than a rule.

## What is still borrowed

| borrowed | used for | status |
|---|---|---|
| `ASURA/crates/asura-protocol`, `crates/asura-world` | read for the protocol: the message table, the builders, the creation handlers | not a dependency: read, ported into `game/src/Server/Protocol/`, `Packets/` and `Creation/`, cited where a fact came from, and never called at run time |
| `ASURA/tools/*` beyond those listed above | their own milestones: test batteries, seed scripts, table generators | not used here; a tool this tree needs is ported before it is used |

## Where a tool goes

`tools/` is one directory per subject: `tools/client/` is everything about the client the server talks
to, `tools/capture/` reads captures, and `tools/manage/`, `tools/management-service/` and
`tools/supervisor/` are the three programs. The scripts at its top are one-time records of an import or
a move (`import-*`, `adapt-*`, `split-*`, `extract-*`, `repoint-*`, `recover-*`), not tools to run again.
A new tool states, at the top of its own file, what it reads, what it writes, and what it needs that
this tree does not have.
