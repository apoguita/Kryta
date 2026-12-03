# How a map's agents reach a client: the server-side sources, against retail

Research of 2026-12-03, read-only. Question: is creating a map's agents by range (about 5,000 units)
and removing them with `0x0021` beyond it the wrong method, as the owner suspects after a client crash
(`Assertion: index < m_count, Array.h(587)`) while walking near an enemy on map 280? And what do the
sources say about range, removal, re-creation and that assert?

Everything below is a fact with a `file:line` or a recording `seq`, except lines marked **GUESS**.
Paths under `research/` are the local copies `docs/research-sources.md` lists.

## Short answer

- **Retail streams by range.** Three independent retail measurements put living agents, gadgets and
  ground items at about 5,000 units from the player and map objects at about 10,000; the guild wars wiki
  gives the same number, 5,020, as "the visual range for creatures, bundles and objects". No source,
  capture or document shows a living agent created farther out. Range streaming is not the defect.
- **Retail never re-sends a definition after `0x0021`.** One `0x0056` per definition per connection,
  however many times its bodies are removed and created again (isle tour: 44 definitions, 400 creates;
  Rurik: 1 declaration to 140 creates; a cinematic that removes and re-creates every agent: 89 creates,
  0 `0x0056`). Kryta's re-create without `0x0056`/`0x0057`/`0x0161` is retail's.
- **Every documented `Array.h(587)` is a message naming an index the client does not hold** - an agent
  id, a definition slot, an item id, a title rank, a prop index. The agent-visibility form of it is a
  message about an agent the client was not sent (or was told to remove). Retail never sends one; the
  one server that streams by range and is complete about it (Preforged) filters every outgoing message
  through the client's visible set. That filter, not the range, is the part a port must not miss.

## 1. How each source introduces a map's agents

| source | method | range, from whose position | removal | re-creation |
|---|---|---|---|---|
| **Preforged** (`research/preforged-source`) | by range, NPCs only | `5020.f`, set per instance at `src/apps/gw_auth.cpp:1530`, comment "Wiki Range: creatures/objects fade and cannot be selected beyond5020"; flat distance `std::hypot(peer.x-npc.x, peer.y-npc.y) <= radius` from the server's own copy of the player (`src/runtime/gw_world_simulation.h:15318-15325`); re-evaluated every instance tick (`tick` at `:18612`, `refresh_npc_visibility_locked()` at `:18741`) | lone `0x0021` (`u16(packet,33)`), plus a pet remove for a pet, and the player's selected / secondary-selected agent cleared if it was that NPC (`:15334-15341`) | full burst again: `npc_packets_locked(&entered)` (`:15345`) re-emits the definition pair `properties_2022` + `model_files_2022` for every entered NPC (`:15712`) and then restores current state: motion, health, allegiance, maintained effects, pets (`:15716-15750`). The definition resend is **not retail** (section 2) but harmless |
| **Preforged, the message filter** | - | - | - | `Outbox::visible_reference` (`gw_world_simulation.h:359-389`) drops, at enqueue time, every packet whose actor field names an NPC hidden from that client: opcodes 32, 33, 37-41, 43-47, 53, 65-67, 97, 98, 154, 163, 177, 178, 240 (actor at byte 2), 158, 159, 161, 162 (byte 6), 69 (byte 10), and the second actor of 159 and 98. The same filter runs on deferred batches (`:464`). `docs/npc-ai-visibility-reference-audit.txt:1-12` states the design: one central filter, "per-AI broadcast loops therefore need no duplicated visibility conditions"; `:24-32` records two opcodes (53, 163) found missing from it and added |
| **Kryta-aeratemark** (`research/Kryta-aeratemark`) | by range, NPCs | `compass_range: 5000.0` (`game/src/Agents/NpcContent.rs:650-653`), flat 2D distance (`:265-271`), "a body is created for a client inside it, removed outside it" (`:259-263`); ported from ASURA's `npc/table.rs` (`game/src/Districts/Npcs.rs:4-10`) | `Msg::Remove` = `0x0021` (`Npcs.rs:496-500`) | definition once per connection (`Sight.definitions`, `Npcs.rs:230-241`, `enter` `:458-479`); items (`0x0161`) re-sent on every entry (`game/src/Server/Packets/NpcPackets.rs:226-231`) - not retail. Walk messages are sent only for bodies in the viewer's `visible` set (`Npcs.rs:657-661`) |
| **Rurik** (`research/Rurik`) | **all at load**, no range | none: `spawn_population` places every row of the area at instance load (`toolkit/authsrv/authsrv.py:42034-42120`, called once at `:43812-43815`) | `remove_agent` (`authsrv.py:41261-41306`), used for burrowing worms and kills | `create_agent_world(..., send_definition=True)` (`:41309`); since 2026-08-11 the burrow re-create passes `send_definition=False` (`:41326-41340`), settled by a probe (section 2) |
| **ASURA** (`research/ASURA`, this copy) | no NPCs at all in this copy; players: all at join | none | `farewell` = `0x005A` + `0x0021` when a player leaves (`crates/asura-world/src/instance.rs:466-473`, `connection.rs:402`) | `introduction` for every other player at load (`player.rs:499-501`). The `npc/table.rs` that aeratemark cites (dated 2026-11-22) is **not in this local copy** |
| **ASURA_testfork** | same tree shape, no NPC table | - | - | - |
| **OpenTyria** | all at load | none: `GameSrv_SendWorldAgents` loops over every agent (`code/OpenTyria/GmAgent.c:302-322`, called at `GameSrv.c:1480`) | `GameSrv_RemoveAgentById` broadcasts `0x0021` and frees the id for reuse (`GmAgent.c:41-57`), only on a player leaving (`GmPlayer.c:39`) | - |
| **GWLP:R** (`research/GameRevision-GWLP-R-4208ffa`) | by range, players and NPCs | `viewDistance = 1000` (`mapshard/src/main/java/gwlpr/mapshard/entitysystem/Components.java:82`), checked every 500 ms (`systems/AgentVisibilitySystem.java:37`, `:102-131`), from each entity's position | `despawnAgent` (`views/EntitySpawningView.java:95-104`) on `LostSightEvent` (`systems/SpawningSystem.java:82-98`) | `spawnAgent` sends the NPC definition (`P074_NPCGeneral`, `P075_NPCModel`) on every spawn (`EntitySpawningView.java:41-85`, `:114-154`). The 1000 is a placeholder; nothing cites it |
| **preservation** (`research/preservation-main`) | all at load | none: `SendActiveAgents` (`gameservice/instance.go:616-647`) | `TransmitAgentDespawned` to every player (`instance.go:209-214`), only for a leaving player (`:231`) | definitions once per load, tracked in `transmittedDefinitions` (`:619-627`) |
| **entice** | all at load | none: `Zone.SpawnAgents` at instance load (`gw-interface/GuildWarsInterface/Datastructures/Zone.cs:72-80`, `Controllers/GameControllers/InstanceLoadController.cs:134`) | `DespawnAgent` on the creature's destruction (`Datastructures/Agents/Agent.cs:75-78`, `Zone.cs:62-70`) | - |
| **Headquarter** (a client, not a server) | - | - | `remove_agent` frees the slot and sets it to NULL; the array is never shrunk (`code/client/agent.c:87-96`); a message about an agent not spawned is logged and ignored (`agent.c:316-321`, "Received 'AgentStopMoving' before agent %d spawned") | - |

So: four sources load everything (Rurik, OpenTyria, preservation, entice; ASURA for players), three
stream by range (Preforged 5,020, aeratemark 5,000, GWLP:R 1,000). Only Preforged streams by range
**and** filters every other message by what the client was sent.

## 2. What retail does

### The distances

| capture | living | gadget | ground item | map object |
|---|---|---|---|---|
| owner's isle tour, `recordings/client/feature/isle/arrive-and-tour.jsonl` (`docs/evidence/recordings-2026-12-02/isle-arrival-dialogue-gadgets.md` A.5) | created at most 5,028, removed at least 5,003 (227 creates, 249 removes) | 5,043 / 5,027 | 5,009 / 4,990 | 9,998 / 10,051 |
| two other retail recordings (`docs/game-rules.md` E250, line 615) | creations quartiles 4994 / 5046 / 5153, removals 4877 / 5012 / 5155; second recording medians 5162 / 5079 | | | |
| Rurik, map 242 (`research/Rurik/studies/isle/FINDINGS.md:448-462`) | load burst max 4,463 and 5,418; late creates min 3,117 and 5,136, "a proximity-streaming signature" | | | |
| Rurik, isle walk (`studies/isle/FINDINGS.md:595-599`) | "Only 7 of 108 bodies were ever delivered from >= 5,000 u" | | | |

No hysteresis shows in any of them (A.5; E250). The distances are from the player's last reported
position, so they carry up to half a second of walking (A.5).

The wiki (`research/scraped-wiki/frenkey-derp-scraped_wiki-3991eae/pages/Range.html`, section "Compass
and party range"): "their size is 5020 gwinches, slightly larger than the area shown on the compass.
This distance is also the visual range for creatures, bundles and objects; outside this range, they
fade from sight and cannot be selected." Preforged's constant cites that sentence (`gw_auth.cpp:1529`).

**Reconciling R34 / R102 (10,000).** `docs/game-rules.md:96` (R34) and `:211` (R102) say 10,000. The
ledger's own open conflict C9 (`docs/game-rules.md:633`) already reads it as the diameter of the circle,
not its radius. The sources agree with C9: every measurement and the wiki give about 5,000 as the
radius for creatures, gadgets and items. 10,000 is measured as a radius only for **map objects** (type
3, A.5). Nothing measures living agents at 10,000.

**The owner's observation** that retail draws enemies and their nameplates "at a much larger distance":
no capture or source supports a creation radius above about 5,000 for a living agent, and a client
cannot draw an agent it has not been sent. **GUESS:** what reads as "much larger" may be the 10,000 of
map objects, or a Kryta range measured from a different position than retail's (Kryta's player position
on the server versus the client's own), or simply the crash cutting the walk short. Worth one directed
recording: stand still, note where a known body appears and vanishes, and compare.

### Re-creation: definitions are never re-sent

- **Isle tour:** 44 definitions, each `0x0056` exactly once, over 400 creates and 386 removes; "200 NPC
  re-creates, 0 with `0x0161`"; 71 gadget re-creates, 0 with `0x0107`/`0x0108` (A.3, A.4). A re-created
  NPC is `[0x009B]`, `0x00F0`, `0x0020`, `0x006D` (A.4), and its `0x0020` is not a copy of the first:
  a non-zero dword where the first had zero (1415 for A27 seq 3685; 22470 for A158 seq 2161), and a
  walking NPC carries its velocity and destination (A52 seq 2298).
- **Rurik, live captures:** "1 `0x0056` declaration, 32 creates for the Lakeside worm ... and 1
  declaration to 140 creates pooled across both captures ... otherwise 31 of those 32 creates would name
  a slot it no longer holds and it would go down on `Array.h`'s `index < m_count`"
  (`research/Rurik/PLAN-LOG.md:17833-17845`).
- **Rurik, probe on the retail client:** `0x0056`/`0x0057` once at t=2.73 s, then `0x0021` at 12.76,
  then bare `0x0020` at the same id (16.78) and at a fresh id (22.78): "both re-creates worked ... a
  definition is per-INSTANCE and outlives the agents using it. Declare once at map load, re-create
  freely" (`studies/enemy/PLAN.md:2337-2357`, capture `authsrv-20260811T135809-c1.jsonl`).
- **Rurik, corpus:** "creates >> stations (426 -> 109): a body is re-created when the player re-enters
  its streaming radius" (`studies/isle/FINDINGS.md:520-522`); "Visibility churn is the corpus's dominant
  pattern - agent 50 cycles create/remove five times in 135 s" (`studies/isle/PLAN.md:630-632`).
- **Retail cinematic, a whole-world rebuild** (counted for this note with gawk over
  `recordings/client/raw/creation-armor-head-hidden-unfiltered.jsonl`, server messages): before seq 3829,
  90 `0x0020`, 26 `0x0056`, 670 `0x0161`; seq 3829-4864 (every agent removed, every agent created again,
  `docs/port/09-parity-audit.md:675`), 140 `0x0021` and 89 `0x0020` with **0 `0x0056`, 0 `0x0057`,
  0 `0x0161`**; after the skip (4865 on), 87 `0x0021`, 94 `0x0020`, 2 `0x0056`/`0x0057`, 2 `0x0161`.
  **GUESS:** the 2 later definitions are bodies new to the connection; not checked one by one.

### Cases where retail re-creates and what it sends

- Range re-entry: `[0x009B] 0x00F0 0x0020 0x006D`, plus the agent's live state (A.4). Students carry
  their condition from creation (A.6); whether their re-creates repeat it is not checked here.
- A corpse re-entering range is re-created with `0x0020` kind 8 and health 0.0 (63 corpus-wide, zero
  exceptions) (`studies/isle/FINDINGS.md:1819-1823`). Respawn itself is a revive in place, never a
  remove and create (`:1805-1813`).
- A summoned spirit is created under fresh agent ids each time (118, 123, 158 at one position)
  (`studies/isle/FINDINGS.md:661`), with its definition the first time (A.4, A115).
- Burrowing: `0x00F1 [a, 0x1000]`, 2.00 s, `0x0021`; later bare `0x0020` and `0x00F1 [a, 0]` 2.00 s on
  (`studies/enemy/PLAN.md:2346-2378`).
- Agent ids are reused, and only after a removal: "301 of 301 id re-creations in the live capture are
  preceded by a removal of that same id, and 0 of 416 removals target a never-created id or
  double-remove" (`research/Rurik/toolkit/authsrv/authsrv.py:4044-4047`).

### Retail never addresses an agent the client does not hold

Counted for this note with gawk over the isle tour (server messages from seq 1087, the isle connection),
tracking each agent from its `0x0020` to its `0x0021`, for the messages whose first field is an agent
(`0x0021`, `0x0023`, `0x0026`-`0x0029`, `0x002B`, `0x002C`, `0x002E`, `0x002F`, `0x009A`, `0x009B`,
`0x006D`, `0x00F0`, `0x00F1`, `0x0115`) and those whose second field is (`0x009F`, `0x00A0`, `0x00A2`):
400 creates, 382 removes, 2,233 messages checked. **Every** message naming an agent that was not live is
one of the pre-create messages `0x009A`, `0x009B`, `0x009F`, `0x00F0` that the A.4 sequence puts in front
of its own `0x0020`, and all 544 of them are followed by that agent's `0x0020`. **Zero** movement,
status, weapon or skill messages name an agent the client does not hold; **zero** `0x0021` name an agent
not live. Other opcodes (`0x00A3`, `0x0042`, `0x0044` ...) were not checked.

## 3. Every documented cause of `Array.h(587)`, and how the source avoided it

What the assert is: the inlined bounds check of ArenaNet's array template, `P:\Code\Base\rtl\Array.h`
line 587, `index < m_count`; it "names the type, not a different owner" and guards 18 of 477 receive
handlers (`research/Rurik/studies/movement/FINDINGS.md:3215`; `studies/enemy/PLAN.md:700-706`).
Some per-agent record arrays are **grown** to `id + 1` by the message that writes them (`0x00F0`,
`studies/smsg/FINDINGS.md:217`; a ChCli array, `:1030`); the agent-message handlers only **check**.

| # | cause | evidence | how a source avoids it |
|---|---|---|---|
| 1 | `0x0020` naming a definition slot never sent with `0x0056` | probe `npc_agent`, index 99, crash time equal to the send time (`studies/enemy/PLAN.md:449-470`); again with slot 392 on build 38833 (`studies/quests/FINDINGS.md:90-97`); `studies/unitsetup/FINDINGS.md:160-162`; for a hero body (`studies/heroes/FINDINGS.md:624-625`) | send `0x0056`/`0x0057` once per instance before the first body that uses it: preservation (`instance.go:619-627`), aeratemark (`Npcs.rs:458-463`), Rurik (`authsrv.py:41309-41340`) |
| 2 | a message naming an **agent id** outside the client's agent array | the `0x0021` handler bounds-checks its dword against the agent array, then clears every binding of that agent (`authsrv.py:4037-4043`); `0x0023` checks `id < [agentMgr+0xF0]` under `Array.h:587`, then asserts `AgMsg.cpp:370 'ptr'` if the slot is empty (`studies/movement/FINDINGS.md:6060-6085`); `0x002D`/`0x0028` open the same way (`studies/enemy/PLAN.md:666-670`); AgTrack's position check asserts `source.id < world[1].m_count` (`studies/movement/FINDINGS.md:3104-3122`); `0x00A3` damage indexes a per-agent `0x34`-byte record under the same assert (`studies/agentprops/FINDINGS.md:215-221`) | **Preforged:** `visible_reference` drops every such packet for a hidden NPC (`gw_world_simulation.h:359-389`), and its audit names the two opcodes it first missed (`docs/npc-ai-visibility-reference-audit.txt:14-32`). **aeratemark:** walks only to the viewer's visible set (`Npcs.rs:657-661`). **Retail:** never does it (section 2) |
| 3 | an **item id** never declared | the client indexes its item table by id (`ctx+0xB8`, bound `ctx+0xC0`) (`Kryta-aeratemark/game/src/Server/Packets/NpcPackets.rs:39-41`); every id worn by `0x006E` was declared first, 621/621 (`studies/unitsetup/FINDINGS.md:172`); a non-item value where an item id belongs asserts `ItCliApi.cpp(400) 'ptr'` (same table, `authsrv.py:6674-6688`) | declare with `0x0161` before `0x006D`/`0x006E`; ids kept small (`NpcPackets.rs:39-49`) |
| 4 | a title rank id (`0x00F6`) never sent with `0x00F3` | silent on receive, fatal on first render of the Hero window (`studies/character/RUNS.md:172-184`; `STORAGE.md:247`) | never reference a rank not sent |
| 5 | a map prop index past `propCount` in a custom map's plane table | `portalpropbad`, `edi = 0x43 = 67` (`PLAN-LOG.md:18055-18070`; `studies/customarea/FINDINGS.md:3998`, `:4061`) | not a wire cause; not relevant here |
| 6 | `0x00C5` before its accumulator holds a value | `ChCliApi.cpp:2956` then `Array.h:587` (`studies/newopcodes/FINDINGS.md:1884-1891`) | not relevant here |

**Applied to Kryta's crash - GUESS, to be confirmed from the crash dialog and the server's trace.**
Kryta's create and re-create bursts match retail's (A.4; `game/src/Districts/Sight.rs:1-20`), so causes
1 and 3 are unlikely unless the per-connection record (`Sight::Known`) says a definition or item was sent
when the client never got it. Cause 2 is the one range streaming introduces and the one that fits "near
an enemy": a message about a body the client has not been sent, or was told to remove - for example a
creature's effect ending (`game/src/Agents/Life.rs:219-253` tells `creature.told` with no check of
`Known.created`), a skill landing, a property update, or a movement of a body outside the 5,000 circle -
whose agent id is past the highest id that client has created. Rurik's method reads the culprit off the
crash itself: the trace arguments carry the bad index and the crash time equals the culprit's send time
(`studies/enemy/PLAN.md:455-460`; `studies/isle/PLAN.md:749-756`).

## 4. Which source is most complete, and what a correct port is

**Rule 0's verdict.** For agent visibility, **Preforged** has the most complete protocol among the
servers: range from the wiki's 5,020, per-client published set, `0x0021` on leaving (with pet removal and
target clearing), a full state-restoring burst on entering, and a central outgoing filter so that no
other subsystem can name a hidden agent. Its one departure from retail is resending the definition pair
on each entry (`gw_world_simulation.h:15712`), which retail never does. Aeratemark has the retail
definition-once rule and a visible-set filter for walks, but nothing else is filtered (it has no fight
yet) and it resends items. Rurik, OpenTyria, preservation and entice do not stream at all. GWLP:R streams
at an uncited 1,000 and resends definitions. **The retail recordings outrank all of them** for the
messages themselves (Rule 0 item 3), and Kryta already ports those.

**A correct port** (what the sources jointly support; Kryta-specific names are pointers, not designs):

1. Keep streaming by range: living, gadget, ground item at about 5,000 (the wiki's 5,020 is the only
   stated constant; the recordings cannot separate 5,000 from 5,020), map objects at about 10,000, from
   the player's position; no hysteresis (A.5, E250, wiki, `gw_auth.cpp:1530`). Which number goes in
   `agents.json` is the owner's call (C9).
2. Keep the retail bursts: definition, gadget model and items once per connection; re-create as
   `[0x009B] 0x00F0 0x0020 0x006D` plus current state (A.4, `PLAN-LOG.md:17833-17845`,
   `studies/enemy/PLAN.md:2337-2357`). Do **not** port Preforged's or GWLP:R's definition resend.
3. Add what Kryta is missing, from Preforged: **one place where every outgoing frame for a client is
   checked against that client's created set**, dropping any frame whose agent field names an agent the
   client does not currently hold (`Outbox::visible_reference`, `gw_world_simulation.h:359-389`, with its
   opcode/offset table), applied to deferred and owed frames too (`:464`), and clearing the client's
   target when its target is removed (`:15338-15339`). Retail's own traffic is the test: zero such frames
   in the isle tour (section 2).
4. On re-entry, restore current state the way Preforged does (motion, health, allegiance, effects;
   `:15719-15748`) and the way retail does (a re-created mover carries its velocity and destination,
   A.4 seq 2298; a corpse is kind 8, `studies/isle/FINDINGS.md:1819-1823`).
5. Reuse an agent id only after its `0x0021`, never remove an agent twice or one never created
   (`authsrv.py:4044-4047`; isle tour count above).

Open, and not answered by any source: the meaning of the non-zero dword in a re-create's `0x0020`
(A.4), and whether retail's 5,000 is measured from the server's position of the player or the client's.
