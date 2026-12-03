# Local research sources

## Why these sources exist

Kryta grew from ASURA: ASURA worked as a Guild Wars server, but its structure combined
responsibilities the owner wanted separated. Kryta ports that server's client-facing behaviour
into Rust while following AzerothCore's server structure and segmentation, as measured from
WowWarband. The goal is AzerothCore's arrangement serving Guild Wars, not ASURA's arrangement
under a different name.

The copies live in `research/`, which `.gitignore` excludes: a fresh clone of Kryta has no
`research/` folder, and nothing in the build reads it. The two authority checkouts AGENTS.md names,
`C:\Users\Apo\Documents\GitHub\ASURA` and `C:\Users\Apo\Documents\GitHub\WowWarband`, are the ones
to open and cite; `research/ASURA/` and `research/WowWarband/` are snapshots of them. Today both
pairs are at the same commit: ASURA `ca9f532a54f55f51e80076b656f489fc9f734f4c`, WowWarband
`30a36ec4d56dacee0ac89d7b54d5551093e7c08f`.

A relative citation such as `Eden/...` or `Rurik/...` in `docs/game-rules.md` names the original
checkout under `C:\Users\Apo\Documents\GitHub\` (`Eden`, `Rurik`). The copies under `research/`
carry the same sources: `research/Rurik/` is at the original's commit
(`0710df3b5cb068362c61120820753e59a36dd149`), and `research/Eden/` omits only the build output.

The projects in this folder include servers and clients, at different stages, with different designs.
Their documentation can conflict. Read a statement in its original project and revision as evidence
about that project, not as a current Kryta decision or proof of Kryta's implementation.

| Question | Source to use |
|---|---|
| Server structure, services, ownership and segmentation | AzerothCore as measured from WowWarband, with Kryta's recorded decisions for deviations; see `docs/port/01-structure.md` and `docs/decisions/`. ASURA's architecture is not Kryta's design authority. |
| Client-facing protocol and behaviour | The project or live recording that carries the most complete packet contract for the feature (Rule 0 in `AGENTS.md`). ASURA was the source of truth until parity with it was reached and is now one source among the others; `docs/port/09-parity-audit.md` records its port. Cite the source. |
| What the client actually does | The game client and Eden are the client sources (owner, 2026-11-23): Eden is a reverse-engineered game client and can be used for testing too. The running client and recordings are evidence; report a disagreement with the port. Interpret each capture by its layer as described in `docs/port/02-wire.md`. |
| Guild Wars rules and owner decisions | `docs/game-rules.md` and the applicable active Kryta documents; trace facts to their stated evidence. |
| How a game mechanic works, as the game explains it to a player | The Guild Wars Wiki: the scrape of the whole wiki for the pages on mechanics, and `research/wiki-skills/` for the skill pages in their source form. See "Sources for the skill system and for the mechanics". A wiki page says what a player observes; it is not a recording and not server code. |
| Other implementations, prototypes and historical documents | Research and leads, not automatic authority for Kryta's structure, behaviour, current status or implementation. Resolve conflicts against the applicable sources above and ask the owner when the rules require it. |

This division does not make ASURA proof of complete live-game parity. A working ASURA behaviour,
a recording and an observation from a real client are distinct evidence. Kryta's current status is
recorded in `docs/port/01-structure.md`, and client-visible work is judged with a real client.

## Packet-sequence completeness criterion

Every client-visible function is a packet contract. It starts with a client request or event, continues
through every required server packet in order, changes the necessary state, and ends when the client
accepts the result. A function is complete only when Kryta fulfils that entire contract. Packet count,
program structure, language, transport adapter, process layout, and the project that supplied the
evidence are irrelevant to that question.

Any research project can supply packet evidence. Its adapter, client build, and implementation model
are provenance to record, not a reason to dismiss the evidence. Where a source's packet numbering or
shape differs, map it to Kryta's active protocol using the source's fields, packet order, and a current
capture; do not discard the function because it came through a different vessel.

For every candidate function, make one contract record containing:

1. The client trigger or event.
2. Every client-to-server and server-to-client packet, with the fields that matter and their required
   order.
3. The state change and the client-visible completion condition.
4. Kryta's corresponding handlers, builders, and ordered sequence, with a verdict: complete, partial,
   or absent.
5. The evidence source and its provenance, including build or adapter where known.

A declared table row, a no-op handler, or a feature-list bullet is not a contract record. Conversely,
a complete sequence remains relevant even when its source used a different adapter or server design.
For client-facing implementation, Rule 0 requires opening the sources that implement the feature and
porting from the one whose contract is the most complete. If no project and no recording has it, say
so and ask the owner rather than inventing a Kryta response. `docs/port/17-research-code-feature-inventory.md` is the canonical
code-derived feature inventory; `docs/port/16-packet-completeness-research.md` records the source
survey and the contract-comparison method.

## Copies and origins

The source copies live under `research/`, which is ignored by Kryta's Git repository. They are
research materials, not Kryta dependencies. Check each source's own license and provenance before
reusing its material. Recorded revisions identify the copies initially placed here; check the local
HEAD before citing a file because a checkout can change.

| Source | Local path | Origin and role | Initial revision |
|---|---|---|---|
| WowWarband / AzerothCore | `research/WowWarband/` | [WowWarband](https://github.com/apoguita/WowWarband); [AzerothCore reference](https://github.com/mod-playerbots/azerothcore-wotlk). Server infrastructure and design authority. | `30a36ec4d56dacee0ac89d7b54d5551093e7c08f` |
| ASURA | `research/ASURA/` | [ASURA](https://github.com/apoguita/ASURA), the server Kryta was ported from; the source of truth until parity, one source among the others since. | `ca9f532a54f55f51e80076b656f489fc9f734f4c` |
| Superjack fork | `research/ASURA_testfork/` | [ASURA_testfork](https://github.com/aeratemark/ASURA_testfork), including its [milestones](https://github.com/aeratemark/ASURA_testfork/blob/main/MILESTONES.md). | `eff172b7e5b6f149c3b953c482e26e4f04dd5489` |
| Kryta fork (aeratemark) | `research/Kryta-aeratemark/` | [aeratemark/Kryta](https://github.com/aeratemark/Kryta), a fork of this tree with functionality added, some of it complete and some partial (owner, 2026-11-23). It branched from Kryta at `7679ba1` (2026-11-21), so it has none of the later work here: the documentation corrections, the code clean-up, the client platform. Seven commits on top change 469 files. Its own README lists what it adds: the client's UI layout stored on the account, exploration saved per character with the `0x008C` reveal, the item catalogue with the six item operations and ground items, experience and levels, the real skillbar, attributes and health/energy maxima, the party (invite, accept, decline, leave, kick, travel as one, `/resign`, defeat), NPC definitions, placements and agent frames with behaviour trees and a creature combat brain, the skill and combat engine read from the pack, and guilds; it names NPC dialogue, quests, vendors, trade, storage and heroes as not done. It is a source like the others: a feature of it is ported here from its code, under Rule 0, after its packet contract has been read - not merged. Its README is its own claim; nothing in it has been read against a client or inventoried by code yet. Same licence as this tree (`GPL-2.0-or-later`). | `1e1304a58f01c96e838132f0f98bbb1831d5e6b1` |
| Preforged | `research/preforged-source/` and `research/preforged/` | [preforged](https://github.com/CmonMeow/preforged). Source, headers, documentation, tests, config and third-party files were extracted to `preforged-source/`. The Git repository is in `preforged/`, but its working tree is incomplete. | `9183090ac02047ea8fcb2bb8bdc2b665dee4f75c` |
| OpenTyria | `research/OpenTyria/` | [OpenTyria](https://github.com/ldufr/OpenTyria). | `53acb8e984784d0e219e4e4ade6a4925562e3fe6` |
| Headquarter | `research/Headquarter/` | [Headquarter](https://github.com/ldufr/Headquarter), a client and plugin project useful for Guild Wars research; see its `LICENSE`. | `223c9ee33ce3c34bd733505cabee47f103ce92cd` |
| Eden | `research/Eden/` | Copy of the unpacked `C:\Users\Apo\Documents\GitHub\Eden` custom client for live Guild Wars servers; its workspace identifies [Eden](https://github.com/berlic/eden). Its source, documentation and vendored material are included; build output is omitted. See `NOTICE` and `docs/licenses/` before reuse. | Unpacked source; revision not established. |
| Rurik | `research/Rurik/` | [Rurik](https://github.com/GameJawnsInc/Rurik), a Guild Wars server emulator and mod-kit research project. Its skill and combat implementation was reviewed in `docs/port/12-research-and-control-panel.md`. See its `LICENSE` and `THIRD-PARTY-NOTICES.md` for licensing. Updated on 2026-12-03 from `0710df3b` (9 commits): `toolkit/authsrv/authsrv.py` is unchanged, so every line this tree cites in it still holds; the commits add tests that run without its private content overlay, five area skills checked against their wiki pages (`content/world.toml`, `studies/weapons/PLAN.md` 45) and an untyped-damage reader in its skill-description scanner that is switched off (`studies/skills/FINDINGS.md` 70). | `fed3b10bab24e9155c8ae427b87766ef24796b55` |
| Entice | `research/entice/` | Extracted from `Downloads/entice-repos.zip`: several related repositories described in its [project documentation](https://github.com/entice/entice), including client, server logic, web and entity projects. | ZIP SHA-256 `E919661DA870D4B5AEEDF49E9FCBCE870EB72E638F91ECF5DAF6FDFDE32073EB`; individual revisions not established. |
| GameRevision GWLP:R | `research/GameRevision-GWLP-R-4208ffa/` | Extracted from `Downloads/GameRevision-GWLP-R-4208ffa.zip`; its README identifies [GWLP-R](https://github.com/GameRevision/GWLP-R) as a Java Guild Wars server emulator and names Entice as its successor. | ZIP SHA-256 `D1A3FC25AB746D46685C0CC3834D951816441D342A7E4EECFCE3641FDBC99F41`; `4208ffa` appears in the archive name. |
| Preservation | `research/preservation-main/` | Extracted from `Downloads/preservation-main.zip`; a Go Guild Wars server source tree containing protocol and pathing material. The archive does not establish its repository URL or revision. | ZIP SHA-256 `B7E2597D13DFE886682AD3B0BB00B510E25008F95EAFC524302756CA047A92C1`. |
| GWPS (PreSearing) | `C:\Users\Apo\Documents\GitHub\PreSearing` only; no copy under `research/` | [GWPS](https://github.com/apoguita/GWPS), a C server for Pre-Searing Ascalon forked from [apoguita/OpenTyria](https://github.com/apoguita/OpenTyria) (its `upstream` remote). The checkout holds `code/OpenTyria/`, `portal/`, `docs/`, `tools/`, `data/` (`gwdat-maps.csv`, `packet-catalog.csv`), `db/` and `captures/`, with an ignored `Gw.dat`, `captures/` and `db/database.db`. The server whose traces are `recordings/gwps/`. | `d246a2a811191644d02d1ad7c285a6615622153f` |
| Offline prototype | `research/prototype-offline-20261007-v1-apoguita-en/` | Extracted from `C:\Users\Apo\Downloads\prototype-offline-20261007-v1-apoguita-en.zip`. | ZIP SHA-256 `A97AA8C2320C30B8F6B7310FE0ECE7D81F412B5EC85441E5A8A5D1989B47AD6B` |
| gw-nav (Guild Wars Navigator) | `research/gw-nav/` | [gw-nav](https://github.com/GregLando113/gw-nav), a Rust toolkit and visualizer for the game's pathing maps (owner, 2026-11-28; a source for Kryta-cs as well). Not a server and not a game client: it speaks the fileserver's download protocol and works on map files. By its README and `docs/`: `crates/gw-fileconn/` is a client of the fileserver (framing, flow control, pipelining, decompression, the asset manifest), compared with `Gw.exe` build 38974 in `docs/fileserver-protocol.md`; `src/mapfile/` reads the map container's chunks in the form the fileserver serves and in the form the client compiles (`docs/mapblob-format.md`); `src/pathgen/` is a port of the client's pathing compile - slope tracer, prop collision, plane assembly, trapezoid builder - that its tests hold byte for byte against a `Gw.dat` copy, with zone obstacles (path tag 13) not ported; `src/pathfind.rs` finds paths over that mesh; `src/render/` draws a map top-down; `mapfiles.db` maps map ids to map file ids. Its code is inventoried in `docs/port/17-research-code-feature-inventory.md`, by module and public item; nothing in it has been built, run or compared with Kryta's path graphs. No licence file of its own; `src/render/` and `src/mapfile/environment.rs` are ported from GuildWarsMapBrowser under that project's licence, which asks for credit (`THIRD_PARTY_NOTICES.md`). | `b218f49bf76601c2c2e22bfd2fe9eae134e0098c` |
| OpenGW (Grenth's Gauntlet) | `research/opengw/opengw/` | [OpenGW](https://github.com/alec-wilson-studio/opengw), described at [Grenth's Gauntlet](https://wilson.studio/alec/grenths-gauntlet/) (owner, 2026-12-03). A single-player roguelite for the real game client, run locally against the player's own install. The game logic is an engine written in Godot 4 GDScript (`opengw/godot/`, 70 `.gd` files): combat, attributes, conditions, hexes, the skill engine and a skill-description rule parser, party and hero AI, foes and encounter waves, items, mods, drops and storage, a `Gw.dat` reader, map loading and pathmesh navigation. The client talks to it through the relay below; it writes the Guild Wars messages itself, in OpenTyria's layouts. `opengw/docs/RULES.md` is a ledger of numbers and formulas (attack timing, adrenaline, health and energy, armor and more), each row citing the wiki page or a client address it came from and where the engine applies it. Its wiki-derived tables are GFDL 1.3; the rest is MIT. Fourteen commits, 2026-10-14 to 2026-12-03. Read on 2026-12-03 (`docs/port/17-research-code-feature-inventory.md`, `docs/evidence/opengw/feature-inventory.md`); nothing in it has been built, run or compared with a client or a recording. | `0985de88a47d09d504b55bd3407e0c4bcaea20c6` |
| opengw-relay | `research/opengw/opengw-relay/` | [opengw-relay](https://github.com/alec-wilson-studio/opengw-relay), OpenGW's network half: a fork of OpenTyria (190 of its commits are OpenTyria's own) that serves the client on `127.0.0.1:6112` - login, character select, map loads - and forwards 39 kinds of client message to OpenGW over one local TCP connection (port 6620; its README still says UDP) and sends OpenGW's messages to the client after its crash-rule checks. Three commits on top (2026-11-10 to 2026-12-03) add that bridge, movement sync, a capture dialog, a pass-through server-to-client relay with packet size and agent-id guards, slash commands and their tests (`code/OpenTyria/`). Its message layouts are OpenTyria's unchanged `msgdefs.c` (its `opcodes.h` only adds three names), and its own server key differs from OpenTyria's. Read on 2026-12-03: `docs/port/17-research-code-feature-inventory.md` and `docs/evidence/opengw/feature-inventory.md`. Unlicense. | `db54721da79117978245b2d9e02a296070d5c5a8` |
| ogwtoolbox | `research/opengw/ogwtoolbox/` | [ogwtoolbox](https://github.com/alec-wilson-studio/ogwtoolbox), a fork of GWToolbox++ for OpenGW, loopback only: three commits on top (2026-11-12 to 2026-12-03) add `GWToolboxdll/OpenGW/` - a UI kit, party portraits, a tome book, character-select models, pause and hero-drive controls - and `opengw/kit/`, and remove the modules that talk to live servers. A client-side source: what a DLL in the client draws and reads, not what a server sends. MIT (GWToolbox++'s licence). | `95cf3fb1a4c3b98781b4ab58ef39923ff0cda1b7` |

The existing Git checkouts were cloned locally, not moved. Local clones contain tracked Git
content and history, not ignored or untracked files; `_fork_asura_test/_code_diff.txt` remains only
in the original checkout. The original ASURA and WowWarband paths remain in use by AGENTS.md and
existing documentation. Creating these copies does not change source authority or replace those paths.
The prototype, Entice, GameRevision and Preservation ZIPs remain in Downloads. Extracted archives
are snapshots, not Git checkouts; use their archive hashes for provenance where revisions are unknown.

Preforged's full checkout is approximately 113 GB, mainly capture data, and was stopped with about
19 GB free on the drive. Its compressed Git objects are present locally, but the full working tree
was not checked out. The source extraction omits `data/` and `bin/`; additional storage is needed to
expand the complete checkout. Do not treat the partial working tree as complete.

## Sources for the skill system and for the mechanics

Added on 2026-12-01 with `docs/port/28-skill-system.md`, which says what each was read for and how
far.

| Source | Local path | Role | Revision |
|---|---|---|---|
| HeroAI (Py4GW Reforged) | `C:\Users\Apo\Py4GW_Reforged\Py4GWCoreLib\HeroAI`; no copy under `research/` | The model for a skill's configuration record (owner, 2026-11-30 and 2026-12-01): 1,362 records of who a skill goes on, what kind of thing it does and when it makes sense, and the code that reads them. It runs in the client and decides; it applies nothing. | `007b71d6` |
| Py4GW Reforged, client research | `C:\Users\Apo\Py4GW_Reforged\docs\game-client\research\` | Reverse-engineering notes on the client; `gw-combat-ai-reverse-engineering.md` covers how the client builds a cast or attack animation from its own skill record. | `007b71d6` |
| Py4GW Reforged Native | `C:\Users\Apo\Py4GW_Reforged_Native`; no copy under `research/` | The C++ under Py4GW. `include/GW/context/skill.h` names every field of the client's 164-byte skill record; `include/GW/common/stoc.h` names the general notice's kinds and the effect, projectile and bar messages. | `82e4746` |
| Preforged's skill table dump | `research/preforged/bin/skills/skill-constants-8e50edfb83515fabfec50bfd9d17968e8635a39b4c3e796e311bbc5cd15e5878.json` | The skill table of a current client: 3,495 rows of 164 bytes, raw and labelled, keyed to the executable's SHA-256 and build timestamp 1790796237. The only full current copy on this machine. | the file names its client |
| The Guild Wars Wiki, skill pages | `research/wiki-skills/` | 63 saved answers from `https://wiki.guildwars.com/api.php` (2026-11-30) and 2,347 parsed records in `parsed/skills.json`. The wiki blocks addresses that ask too much; work from the saved copy. | pages as of 2026-11-30 |
| The skill research reports | `research/skill-mechanics/` | What each project holds and sends for a skill, with file and line for every claim, and the instructions the readers were given (`BRIEF.md`). Research output, not a source: it is ignored by Git with the rest of `research/`, and `docs/port/28-skill-system.md` is the record of it. | 2026-12-01 |
| A scrape of the whole Guild Wars Wiki | none: read on GitHub, [frenkey-derp/scraped_wiki](https://github.com/frenkey-derp/scraped_wiki/tree/main/pages), and not cloned (owner, 2026-12-01: "its ok not to clone and to acess on git") | 24,875 wiki pages as the HTML a reader sees, under `pages/`, one file for each page named by its title, and 2,802 images under `images/`. It is every kind of page and not only skills: the pages that explain a mechanic - Damage, Damage calculation, Armor rating, Health, Energy, Adrenaline, Condition, Hex, Enchantment, Effect, Attribute, Aftercast, Critical hit, Knockdown, Interrupt, Health regeneration, Aggro - are all there, which `research/wiki-skills/` does not hold. The owner: an old scrape, "its data its mostly up to dateat leats where mechanics related". It has no skill history pages, no licence file and no description. A witness for how a mechanic works as the game shows it; the wiki is a witness the ledger accepts (`docs/game-rules.md`, "Evidenced") | one commit, `3991eaee3c83`, 2025-11-21 |
