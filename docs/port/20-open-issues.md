# Open issues

Things that are not settled, in one place. Each one is the owner's to decide or to schedule. An item
leaves this file when it is settled, and the document it belongs to is corrected in the same change.

Written on 2026-11-23, after the documentation was read and corrected in full.

## The game rules against the code

| # | issue | where it is recorded |
|---|---|---|
| 1 | **Travel gating.** Rule R12 says a character can only travel to maps it has unlocked. The code refuses nothing: it marks the map unlocked when the character arrives. The owner marked this to resolve later. | `docs/game-rules.md`, "Travel gating"; `docs/port/08-rules-coverage.md`, R20/R12 |
| 2 | **Surname.** Rule R65 says a first name and a surname are both required. The evidence (E229) says the client's own name rule does not require a surname. | `docs/game-rules.md`, R65 and E229 |
| 3 | **Outpost teardown.** Rules R37 and R38 give an outpost a 15-minute empty timeout and no reconnection hold. The code holds every empty copy for 900 seconds, outposts and explorables alike. | `docs/port/08-rules-coverage.md`, R11 and R37 rows |
| 4 | **Pairs of rules the ledger itself lists as unreconciled:** R14 and R13 (last-outpost placement), R17 and R26 (disband or truncate a party), R29 and R34 (when a map's population exists), R32 (instance reuse), R2 and R35 (instance scope). | `docs/game-rules.md`, "Questions carried from the later ASURA review" |
| 5 | **Ledger tidying.** The rule rows are out of numeric order, and R66 writes "Melandrus Accord" where the evidence writes "Melandru's Accord". | `docs/game-rules.md` |

## The JSON policy

| # | issue | where it is recorded |
|---|---|---|
| 6 | **The game's numbers are in a file that cannot be shared.** Spawn scatter, tick interval, party cap, movement limits and the rest of the `World` section are in `worldserver.json`, beside the machine's database password and ports. ASURA kept them in separate files under `config/Server/` (`spawns.json`, `movement.json`, `intervals.json`, `portals.json`), and rule R13 names `config/Server/spawns.json`. | `docs/port/04-configuration.md`; `docs/port/08-rules-coverage.md`, R13 |
| 7 | **Values a person could want to change are still in the code.** Two known ones: the twenty `/tp` travel aliases (`game/src/Maps/TravelTargets.rs`) and the `/maps` text. The code has not been searched for the rest. | `docs/port/04-configuration.md` |
| 8 | **Some settings have a default in the code**, for example `Console.Enable` and `Control.Port`. Whether a setting may fall back to a code default is not decided. | `docs/port/04-configuration.md` |
## Protocol and content

| # | issue | where it is recorded |
|---|---|---|
| 10 | **Custom titles: the client side is rebuilt and confirmed; the server side is open.** The patch on disk now only redirects the client and makes it load `Kryta.dll` by itself; the DLL finds the client's title functions by byte pattern, from offsets the server provides, and is sent the title text over its own link to the login program (`docs/port/22-client-platform.md`). The owner tested it on 2026-11-23 ("everything seems to be working"), and the first implementation was removed. What is left for titles is items 10a and 10b, and the points under "Not built" and "Choices made while building" on that page. | `docs/port/22-client-platform.md` |
| 10b | **The title files mix two things, because of a bad implementation.** The titles are loaded from the JSON files, and the values are loaded from them as well (`config/flavors/Vanilla/World/titles.json`, `config/flavors/Vanilla/World/vanilla-title-wire.json`: the files carry points, thresholds and display states beside the title definitions). This needs to be fixed. | `config/flavors/Vanilla/World/README.md`; `game/src/Characters/Titles.rs` |
| 10c | **A displaced client gets no notice.** Only one login per account is ever permitted: a new login closes any old connection (owner, 2026-11-23). Both programs enforce it (`authserver/src/Server/logins.rs`, `game/src/Accounts/Logins.rs`), and the owner tested it. The displaced client is not sent retail's notice (`ENetError` 0x23, "another client has connected using your account"), because no source shows the message that carries it; its connection is closed and it reports the loss in its own words. | `docs/port/09-parity-audit.md`, the one-login row |
| 10d | **The character "Player One" ends the client on entering a map.** The client raises its own assertion, `id < s_items.Count()` at `P:\Code\Gw\Composite\Data\CpsData.cpp(432)`, with the id `0x47C34`, while loading map 148. It happens with the old `Gw.custom.exe` and with the new client alike, and the other character of the same account ("Test Subject") loads; so it is that character's rows, not the client: the data is corrupt (owner, 2026-11-23). Its nine `item_instance` rows have `item_type` 0, `model_id` 0 and no name, where the working character's rows have all three - rows written before those columns were filled. Nothing in the server refuses or repairs such a character before sending it to a client. Found 2026-11-23; the rows are left as they are. | the client's `ArenaNet.log` under `Documents\Guild Wars` |
| 10a | **Titles are not finished.** Title earning and persistence do not exist: every metric is zero and nothing is recorded per character. | `docs/port/19-title-research.md`; `docs/port/09-parity-audit.md`, section 5 |
| 11 | **NPCs and monsters.** No map population is sent. The retail recordings under `recordings/client/raw/` record other agents being created; ASURA and GWPS send none. Not started. | `docs/port/09-parity-audit.md`, "What is not ported" |
| 12 | **The district-count query.** The login connection answers `0x800B`; ASURA does not handle it. It is in none of the audit's per-message tables and names no source. | `docs/port/09-parity-audit.md`, section 6 |
| 13 | **Map 148 has a third entry point** that ASURA's pack does not have. Nothing records where it came from. | `docs/decisions/0014-the-world-content-is-a-pack.md` |
| 14 | **The placement rule lacks one fact.** The login does not know the kind of the map a client asks for, so the outpost rule is ported but not in force. Three ways to supply it: the login reads the world's content, the character row carries the map's kind, or the rule is applied in the world. | `docs/port/09-parity-audit.md`, section 7a |
| 15 | **Profession change.** On `0x8060` this tree omits GWPS's `0x015A` and `0x014B`, as ASURA does. Adopting them is open. | `docs/port/02-wire.md`, "The creation screen's conversation" |
| 16 | **Smaller items the audit lists:** the unread `createFlags` in the creation confirm, the creation error code the client has no text for, the seven armour-colour messages nobody reads, the missing reference client, and three unported ASURA tests. | `docs/port/09-parity-audit.md`, section 8 |

## Flavors: a later phase

The owner, 2026-11-27: what is left of flavors is work for a later phase, after map support. What
is built is `docs/decisions/0016-a-server-is-a-flavor.md`.

| # | issue | where |
|---|---|---|
| 37 | **A second flavor has never been run.** Only `Vanilla` exists. Nobody has copied a flavor, chosen it, restarted the stack and connected a client, and the panel's Flavors and Settings pages have not been used in a browser. | `docs/decisions/0016-a-server-is-a-flavor.md`; `tools/manage/src/areas/flavors.rs` |
| 38 | **Characters are not a flavor's.** The databases are the machine's (`config/machine.json`), so every flavor shows the same accounts and characters, and a character saved on a map another flavor lacks or has changed is not handled. Not decided. | `config/machine.json.dist` |
| 39 | **The panel does not rename or remove a flavor**, and does not move a value between a flavor and the machine. | `docs/port/23-control-panel.md` |
| 40 | **A flavor is not packed for distribution**, and neither is the map pack a user loads ahead of time or a map served from a path the server names. | `docs/port/24-custom-maps.md`, "The delivery plan" |

## Maps made outside the game: what is left after the feature

The owner called the feature complete on 2026-11-28: a map of the server's own, under its own
id, served to the client, with its own row, name and description, entered, walked and left
(`docs/port/24-custom-maps.md`). What is left is to verify or to polish.

| # | issue | where |
|---|---|---|
| 41 | **A doorway into or out of such a map has not been walked.** It is reached with `/tp`. The transfer is the same; the step across an arch and the arrival point on such a map are not proven. | `docs/port/24-custom-maps.md`; `portals.json` of the map |
| 42 | **Walking on such a map has glitches** (owner, 2026-11-28), put down to the walk function. `cartography::grid_for` answers Tyria's grid for every map, which may be part of it. | `docs/port/24-custom-maps.md`, step R5 |
| 43 | **Seven places of the client still refuse a map id past its 898**, none reached in the owner's runs: `MsCliMan.cpp(409)`, `GmSelectMission.cpp(147)` and `(747)`, `GmMapCtlLocationTag.cpp(2786)` and `(3271)`, `PtButtons.cpp(868)`, `UiCtlWebLink.cpp(603)`. Each is a hook like the two built when a run reaches it. | `tools/client-dll/src/runtime/map_row_hooks.rs`; `measure_the_map_count_checks` |
| 44 | **The test map is in the `Vanilla` flavor** (`maps/Custom/Kryta Test Vale/Outposts/10000/`). It belongs in a flavor of its own when the flavors work is taken up. | issue 37 |
| 45 | **No map has been authored.** The one map that went through is the fork's test map. How a map is made is the editor's subject, set aside by the owner until after the server work. | `docs/port/24-custom-maps.md`, "The direction" |

## The world simulation and the enemy AI

The plan is `docs/port/25-world-simulation.md` (2026-11-28). Its first piece is built - a running
copy that owns its players' bodies, its clock and movement, and a world that decides the rules a
connection used to decide - and passes the program's end-to-end test. A client has not judged it.
Each row is a decision the plan needs, with that page's recommendation beside it there. Issues 46,
49, 50 and 57 were settled by the owner on 2026-11-28 and are
`docs/decisions/0018-a-running-copy-and-its-clock.md`.

| # | issue | where it is recorded |
|---|---|---|
| 47 | **When a group exists**: created with its copy and woken at the compass edge, or created at the compass edge. Part of R29 against R34 (issue 4). | `docs/port/25-world-simulation.md`, "Inside a copy" |
| 48 | **Grids are not in the plan.** A deviation from the reference; it needs a record under `docs/decisions/` when taken. | `docs/port/25-world-simulation.md`, "The reference" |
| 51 | **The size of the worker pool**, and its setting. | `docs/port/25-world-simulation.md`, "Scheduling" |
| 52 | **HeroAI's tree takes five ticks for a pass**, because an action reports its result one tick late. Whether that is kept at a 100 ms tick, kept on a faster clock, or dropped. | `docs/port/25-world-simulation.md`, "The behaviour tree's own properties"; `docs/port/11-content-and-behaviour.md` |
| 53 | **An enemy's reaction delay**, for interrupts above all: the server knows a cast exactly. | `docs/port/25-world-simulation.md`, "What does not carry over" |
| 54 | **When an enemy decides**: on events with a slow re-check, or on every pass. | `docs/port/25-world-simulation.md`, "What the server keeps" |
| 55 | **Whether the specialised builds follow the generic engine.** HeroAI's 1,362 skill records now live in each skill's own `skill.json` (`docs/decisions/0019-a-skill-is-a-folder.md`). | `docs/port/25-world-simulation.md`; `docs/port/11-content-and-behaviour.md` |
| 56 | **Two facts the plan lacks**: memory for each copy, and the compass range (R34 says 10,000 units, Py4GW says 5,000). | `docs/port/25-world-simulation.md`, "What is not known" |
| 58 | **How a non-player agent is told to a client.** Settled for the isle by the recording: the creation sequence is retail's (`arrive-and-tour.jsonl`), with aeratemark's builders where the two agree, and is built (`game/src/Districts/Sight.rs`). An NPC's damage, death and return in place are told as retail tells them (`game/src/Combat/Fight.rs`). Open: an NPC that moves, fights back or talks, and the fields no source names (`0x0107`, `0x0108`, `0x010F`, `0x00A6`). | `docs/port/25-world-simulation.md`, "How a non-player agent is told to a client" |
| 64 | **The mechanics model is not designed**: what a body holds - health, energy, attributes, effects - and how the game's mechanics change those things and each other. It comes before any mechanic, because the mechanics act on each other and a server may add its own; they are not added one at a time. What a skill does is defined against it. What it is to be designed against is gathered: the inventory of the game's mechanics, and the census of 3,051 skills written as clauses, merged by meaning and categorised, with the categories in every `skill.json` (2026-12-02); `docs/port/25-world-simulation.md`, "The whole picture", lists them. Its structure and fifteen decisions are taken (owner, 2026-12-02: the reference's model, and the game's rule where the reference has none; the fifteenth places what a body wears): `docs/port/31-mechanics-model.md`, `docs/decisions/0020-the-mechanics-model.md`. Every skill the census read states what it does in its terms (`does`, `terms.json`). The wiki's equipment pages are read into it (`docs/port/29-mechanics-inventory.md`, "What a body wears and uses"). Built so far: lasting effects on a player's body (the reference's `Aura`, `game/src/Agents/Effects.rs`), reading their health, maximum-Health and speed changes from `does.lasting`. Open: the rest of the build, with what each term carries, and the terms equipment lacks, written as its mechanism is built. | `docs/port/29-mechanics-inventory.md`; `docs/port/30-skill-census.md`; `docs/port/25-world-simulation.md`, "What this page covers, and the part it does not"; `docs/port/26-simulation-contract.md`; `docs/port/28-skill-system.md` |
| 66 | **The Isle of the Nameless is the first map to replicate** (owner, 2026-12-02): its NPCs, practice targets, condition students, masters and gadgets. Step 1 is built: the map's NPC file (`maps/unplaced/280/agents.json`) and every agent standing, told at load and by range in retail's order. Built on 2026-12-03 for the player's side: the students' circles and the torches putting their effects on a player, and the player's death and return (`game/src/Agents/Life.rs`); the player's own skill on a practice target (Putrid Bile) and on itself (Seven Weapon Stance), `game/src/Skills/Spell.rs`; the Master of Combat's dialogue, page for page as recorded (`maps/unplaced/280/dialogues.json`, `game/src/Agents/GossipDef.rs`). Built on 2026-12-03 for a player's attack: the swings on the practice targets, suits and masters, their death and return, their regeneration, and the Master of Damage's test (`game/src/Combat/`, audit section 4.5) - without a damage number, because this tree holds no attribute rank. Open: the last modifier dword of 0x0161 for the items no capture holds whole; the damage number (a character's attributes), the masters fighting back, the other masters' dialogue (no string ids recorded), the walk to an NPC waited for before its page, and the trebuchet shot's kill of the practice targets (its hit list is kept, `RunningCopy::shot_hits`; the gadgets in use are built from test 30, `game/src/Districts/Gadgets.rs`); map 248, recorded only in part; and the meaning of the fields no source names. | `docs/port/33-isle-of-the-nameless.md`; `docs/evidence/isle-of-the-nameless/`; `docs/evidence/recordings-2026-12-02/isle-*.md` |
| 67 | **The recordings of tests 1-14 differ from what this tree sends** (2026-12-02). Chat: the Advisory notices, the throttle's refusal, Trade echoed outside a town, `/dance` and `/bow`, and the unknown-command answer `0x0106 [4]` are ported (2026-12-03, audit row `0x8064`); left: whispers (the `0x000E` answer's type was lost to the capture tool, a re-record is needed), the throttle's exact window (bounded, not known), other emotes (their line ids are not recorded), who else receives a line or an emote (one client recorded), and Team chat to the party alone (no parties: it is still told to the whole copy). Items, ported from tests 6-11 (audit rows `0x8072`, `0x8075`, `0x8069`, `0x8030`, `0x804F`, `0x802C`, `0x803F`); what is still open: the stats an equip re-sends (`0x003B`, `0x009F` 42, `0x00A2` 43, `0x00F1`) are not sent, because this tree holds no item's effect on a body; whether `0x0161` or `0x0162` carries a split's new stack is read as the map kind, from one recording of each; the off-hand's `0x006F` is not recorded; a part-stack drop and a merge past 250 are not recorded and are refused; a ground item is told to the dropper only, with no view-range streaming, and a pickup out of reach is not walked to; the equip recording's armour piece sat in cell 4 at visual position 6, which `worn_slots.json` names the head, while the test called it gloves. Movement: ported on 2026-12-03 - a click with no path (`0x0028`, after a cut-short leg or alone), the key turn (`0x8040` -> `0x002E`), and `0x80C1` as the selection; still open there, the others' view of a turn and whether a long found walk is one leg (`items-and-movement.md` questions 15, 17). Each difference is to be ported from its recording and entered in the audit. | `docs/evidence/recordings-2026-12-02/chat.md`, `items-and-movement.md` |
| 65 | **What happens in a running map besides combat is read, not designed**: quests and missions, drops, experience and progress, death and defeat, and a copy's life and travel. 218 entries from the wiki, each placed in a part of the simulation that exists, with the reference's noun for it (Quests, Loot, Reputation, Achievements, InstanceScript). Open: the events of the copy and the character they wait for (a foe dies, the party enters, a quest or mission is completed, the party is wiped), which `terms.json` does not name; and twelve places where the owner's ledger and the wiki disagree (R11, R13, R17, R18, R19, R51, R56, R76, R85, E71, E109, E102). | `docs/port/32-world-inventory.md`; `docs/evidence/world-inventory/` |

## The skill system

The research is `docs/port/28-skill-system.md` (2026-12-01). Seven things are settled there: skills
are configured in a JSON file; HeroAI is the model for that record; descriptions are taken from the
Guild Wars Wiki; the game's skills and a user's own use the same fields; how a skill is carried out
is the skill factory's and not the JSON's; a new skill reaches the client through `Kryta.dll`; and
what a skill does is fields of the record, not a script.
A skill is three layers, all held by the record: the client's own 164-byte record, generated for the
game's skills; what the skill does; and when a body uses it, which is HeroAI's record as it stands.
The work is listed there in order. Each row is something that page still needs.

| # | issue | where it is recorded |
|---|---|---|
| 62 | **The recordings of skills, combat and enemies are not all in the checklist.** Of the nine listed, a spell with a cast time, a skill with none and a melee attack skill are recorded on the isle (checklist tests 23, 27, 31, 2026-12-02) and a player's own use of the first two is built (`game/src/Skills/Spell.rs`); a refusal, a cancel, a bow attack skill, an enchantment that runs out or is dropped, a condition applied twice, a projectile and an area spell, an enemy's pursuit and casting, and one cast seen from a second account are not recorded. | `docs/port/28-skill-system.md`, "Recordings this subject needs"; `docs/port/27-recording-checklist.md` |
| 63 | **Three things a client is shown are in no column of the record**: a visual on the ground, a mark on a body while an effect lasts, and a projectile's speed. Rurik and Preforged type them by hand from recordings, for a few skills each. | `docs/port/28-skill-system.md`, "What the server must name" |

## The repository

| # | issue | where it is recorded |
|---|---|---|
| 17 | **Six unsanitised client recordings are committed** under `recordings/client/raw/`. Each one's header says `"sanitised":false` and "do not commit". | `recordings/README.md` |
| 18 | **No folder is assigned to this server's own recordings.** `recordings/asura/` holds ASURA's. | `recordings/README.md`; `docs/port/05-tooling.md`, "Capturing the server" |
| 19 | **Three questions in the structure doc's open table:** the five unassigned game directories, `game/Modules/` against `modules/`, and where a pack's configuration lives (decision 0014 may already answer the last). | `docs/port/01-structure.md`, "Open, and needing a word" |
| 20 | **One phrase could not be verified:** the audit says a test loads map 163, "not the map the schema seeded by hand". Nothing is seeded now. | `docs/port/09-parity-audit.md`, section 9 |
| 21 | **The documentation changes of 2026-11-23 are not committed.** | - |

## The control panel

The panel was rebuilt on 2026-11-23 as a data service with static pages, with a recordings area and one registration point per area so it can be extended (`docs/port/23-control-panel.md`, which also lists what is still not built: the administrator login, editing settings and content, logs, online players, and item, unlock and title editing). The same page records why the database filled with orphan rows: the database tests do not clean up after themselves, and the character tables have no foreign keys.

## The code's design

The whole code was read on 2026-11-23 and assessed for style, paradigm, how well its structures are
delimited, and patched functionality. The findings, by file and line, and the order they suggest for
changing the code, are `docs/port/21-code-assessment.md`. Its steps 1 to 5 are done and confirmed by the owner's live test (2026-11-23); titles and the title client patch remain (items 10, 10a, 10b).

## Code defects found while reading the documents

Not fixed; the documents were the subject.

| # | defect | where |
|---|---|---|
| 22 | A comment says the load sends "the first tick" and that the party stream is not sent; neither is true. | `game/src/Server/WorldSession.rs:1205-1211` |
| 23 | Comments about item destroy sit above the drop code; no destroy handler exists. | `game/src/Server/WorldSession.rs:111`, `:1665-1666` |
| 24 | A doc comment still says item templates are seeded and read back. | `game/src/DataStores/mod.rs` |
| 25 | The comment above the `admin.json` bootstrap cites decision 0013 and calls the row "the first administrator"; it is the first game account. | `authserver/src/main.rs` |
| 26 | The dependency comment says `authserver` links only `shared`; it also links `game`. The note in the stack file says only a missing program is built; every one is. | `Cargo.toml`; `tools/supervisor/stack.json` |
| 28 | Two tests still read the map tables, which are empty by design. | `game/src/World/mod.rs` (`every_hosted_map_walks_from_one_of_its_own_spawn_points`); `worldserver/tests/end_to_end.rs:464` |
| 29 | The capture reader refuses most committed recordings unless given `--assume-layer`, because it does not know the tool names in their headers. | `tools/capture/capture_file.py` |
| 30 | The recordings index covers 18 of 54 recordings, and three cited `.log` recordings are ignored by Git. | `recordings/index.jsonl`; `.gitignore` |
| 31 | The code has not been searched for values written as literals inside logic. | - |
| 32 | The fallback character sheet has campaign 0, which is a PvP character; its test names and asserts it as Prophecies. | `game/src/Characters/Sheet.rs`, `CharacterSheet::missing` |
| 33 | `World.MaxAllowedCorrection` defaults to 250 and cites OpenTyria's `MAXIMUM_ALLOWED_CORRECTION`, which is 100 in `research/OpenTyria` (`GmAgent.c:4`). Which value is right has not been checked against GWPS or ASURA. | `game/src/World/WorldConfig.rs` |
| 34 | The supervisor starts the old binary when a build fails: only the file's existence is checked. | `tools/supervisor/src/main.rs`, `ensure_built` |
| 35 | Text the programs print that is wrong: "the first administrator" for the first game account; "until the map_arch table is readable" though doorways come from the pack; "needs 16" where the check is 14 bytes; the `/stuck` help says it broadcasts. | `authserver/src/main.rs`; `worldserver/src/main.rs`; `game/src/Handlers/MovementHandler.rs`; `game/src/Chat/Operations.rs` |
| 36 | The EULA version 26 is a literal in the panel (a named constant since the rebuild), where the login program takes it from the client. | `tools/manage/src/areas/accounts.rs` |
