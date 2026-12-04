# Experience on the wire: the messages, the sources, the recordings

Research only, 2026-12-04. What a Guild Wars server tells the client about experience, level, skill
points and attribute points: the messages, their fields and their order; what each research project
does with them; what the client stores; and what this tree's recordings show. Nothing here is a
decision. Layers: "wire" is the packed frame (`u16` header, then the fields at their own widths);
"struct" is what `recordings/client/` holds (`u32` header, every field widened to a dword) -
`docs/port/02-wire.md`, "Three kinds of capture".

## 1. The messages

All server to client. Headers are the current client's (Kryta's table, `game/src/Server/Protocol/Tables.rs`;
GWCA `opengw/ogwtoolbox/Dependencies/GWCA/include/GWCA/Packets/Opcodes.h:114-130`).

### 1.1 `0x00E9` - the progress record (Kryta/OpenTyria `CHARACTER_UPDATE_FACTIONS`, GWCA `PLAYER_ATTR_SET`)

Wire 62 bytes: header + fifteen `u32`. Struct layer 64 bytes. Absolute values; the client replaces its
record with them.

| # | field | names in the sources |
|---|---|---|
| 0 | total experience | all |
| 1, 2 | Kurzick current, total earned | all |
| 3, 4 | Luxon current, total earned | all |
| 5, 6 | Imperial current, total earned | all |
| 7, 8 | hero skill points, current and total (GWCA `Hero_Skill_Points[_Total]`, Preforged `hero_points[_total]`) | OpenTyria `unk_faction4/5`, Kryta "two faction words the reference sends zero", Headquarter `data1/2`, GWLP:R `unknown1/2` |
| 9 | level | all |
| 10 | morale percent (40..110; 100 neutral) | all |
| 11, 12 | Balthazar current, total earned | all |
| 13, 14 | skill points, current and total earned | all |

Sources: GWCA `Packets/StoC.h:1046-1063`; OpenTyria `code/OpenTyria/GameMsg.h:219-236`, sender
`GmPlayer.c:87-107`; Headquarter `code/client/player.c:24-70`; GWLP:R
`protocol/.../outbound/P221_UpdateFaction.java` (old build, header 221); Preforged
`src/runtime/gw_progression.h` `restore` (build 37130, header 232); Kryta
`game/src/Server/Packets/CharacterPackets.rs:153-178`. Sent once per load, followed at once by `0x00EF
[0xFFFFFFFF, 0xFFFFFFFF]` (Rurik `toolkit/authsrv/authsrv.py:43526-43530`, 95 of 95 live loads; OpenGW
`godot/modules/bridge/bridge_node.gd:1293-1294`).

### 1.2 `0x00EE` - one progress field, a delta (OpenTyria `CHARACTER_FACTION_UPDATE`, GWCA `PLAYER_ATTR_UPDATE`, Rurik `AGENT_KILL_REWARD`)

Wire 10 bytes: header, `u32` field id, `i32` delta. Struct layer 12 bytes. The field id is the index in
the `0x00E9` table above; the client adds the delta (`+=`) to that field (Headquarter
`code/client/player.c:149-181`; GWCA `StoC.h:1022-1044`, `PlayerAttrId`, `modifier` is `int32_t`).

The experience award is `0x00EE [0, x]`. The same message carries morale (`[10, d]`), skill points
(`[13, d]`, `[14, d]`), level (`[9, d]`), faction (`[11, d]`, `[12, d]`, `[1..6, d]`).

### 1.3 The level-up burst

Observed by Rurik on retail (`research/Rurik/studies/unitsetup/FINDINGS.md:298-367`;
`studies/quests/FINDINGS.md:1672-1683`, capture `20260913T210901`, t=736.185, level 1 -> 2 on a quest
hand-in), and reproduced message for message by OpenGW (`bridge_node.gd:1296-1316`):

| order | message | meaning |
|---|---|---|
| 1 | `0x009C [player agent, morale]` + `0x00EE [10, d]` | the 75-XP death-penalty tick, only when the award crosses a multiple of 75 (see 1.4) |
| 2 | `0x00EE [0, xp]` | the experience |
| 3 | `0x00EE [14, n]` | skill points earned +n |
| 4 | `0x00EE [13, n]` | skill points held +n |
| 5 | `0x00EE [9, n]` | level +n |
| 6 | `0x0039 [agent, total]` | total attribute points (Rurik `ATTRIBUTE_POINTS_TOTAL`), wire 7 bytes: `u32` agent, `u8` |
| 7 | `0x0038 [agent, available]` | unspent attribute points (Rurik `ATTRIBUTE_POINTS_AVAILABLE`), wire 7 bytes |
| 8 | `0x009F [37, agent, new level]` | agent property 37 "level up", the event, carrying the new level |
| 9 | `0x009F [42, agent, max health]` | the new maximum health, 100 + 20 x (level - 1) |

Rurik's retail values: level 1 -> 2: `[0, 2000]`, `[14, 1]`, `[13, 1]`, `[9, 1]`, `0x0039 [9, 5]`,
`0x0038 [9, 5]`, `0x009F [37, 9, 2]`, `0x009F [42, 9, 120]`; level 2 -> 3: `0x009F [37, 27, 3]`,
`[42, 27, 140]`, `0x0039 [27, 10]`. Another player's level-up (16 -> 17, agent 323) carried only props
37 then 36, so props 37/36 look public and the rest private (Rurik's own reading: RECONSTRUCTION).

Agent property 36 is the level state (sent at every agent's creation); 37 is the event (Headquarter
`code/client/agent.c:12-13, 730-736`: 36 sets the level, 37 does `level += 1`; OpenTyria
`GmAgentProperties.h:41` `AgentProperty_LevelUp = 37`). Rurik measured 37 carrying the new level, not
1 (`unitsetup/FINDINGS.md:317-331`).

### 1.4 The kill award and its order

Rurik `authsrv.py:23771-23930` (`kill_agent`), every step citing retail captures:
`0x00F1` status word of the dead body; a drop (if any); the 75-XP tick `0x009C [player, m]` +
`0x00EE [10, d]` (23 of 23 ticking kill frames); `0x00EE [0, xp]`; heroes' morale ticks; the corpse's
effects stripped; `0x0026 [foe, 8]` flags. A share of 0 sends no `0x00EE` at all (the two unpaid
deaths in Rurik's corpus carry none).

The tick: retail sends `0x009C [player, morale]` + `0x00EE [10, d]` ahead of an award each time the
player's experience *since this instance loaded* crosses a multiple of 75, even at neutral morale, where
it is `[player, 100]` + `[10, 0]` (`authsrv.py:32294-32325`, `morale.py:175-183`; predicted 68 of 68
PvE awards).

### 1.5 Quest reward

Rurik `authsrv.py:449-560` (`grant_quest_reward`): inside the hand-in frame, between the first `0x0052`
and the closing `0x0052`, `0x004A`: the tick, `0x00EE [0, xp]`, then the level-up lines when a level is
crossed, then the gold `0x0140 [inventory key, gold]`, then any granted skills (`0x00DC`/`0x00D9`).
Observed on 10 hand-ins (gold after xp) and 4 skill-granting hand-ins.

### 1.6 Attribute points `0x0037`

Wire 8 bytes: header, `u32` agent, `u8`, `u8`. Sent at load. Rurik (`authsrv.py:6085-6103`, 48 of 48
sightings) and the recordings (section 4) read the two bytes as **available, then lifetime total**.
OpenTyria (`GameMsg.h:370-375`), ASURA (`crates/asura-protocol/src/game/mod.rs:1060-1072`) and Kryta
(`game/src/Server/Packets/AgentPackets.rs:175-181`) name them `unused_points, used_points`.

### 1.7 Other experience carriers (named, not studied here)

`0x006C` `DUNGEON_REWARD` [experience, gold, skill points] (GWCA `StoC.h:277-282`; Kryta table size 14)
and `0x00FB` `VANQUISH_COMPLETE` [map, experience, gold] (GWCA `StoC.h:586-591`; Kryta table size 12).
Rurik: neither appears in a live quest hand-in (`authsrv.py:452-454`). The client also posts UI
message `kExperienceGained` 0x10000066 with the amount (GWCA `Constants/UIMessages.h:241`); what posts
it is not read.

## 2. What each research project does with experience

| project | sends / parses | detail |
|---|---|---|
| **Rurik** (`research/Rurik/`) | sends `0x00E9` at load, `0x00EE [0, x]` on kills and quests, the 75-XP tick; observes (does not send) the level-up burst | `authsrv.py:5900-6005` (constants, reward accrual), `23753-23769` `kill_experience`, `23887-23893` the send, `449-560` quest reward, `32294-32325` tick, `43500-43530` load record. Kill formula `toolkit/authsrv/killxp.py:53-70`: `floor(T(foe - player) x (105 if effect 3434 else 100) / (100 x party))`, T from `content/world.toml:1196-1201` `[0,16,32,48,64,80,100,120,136,152,168,184,200,216,232,248,264,280]` for difference -6..+11; level-0 foe `[25,20,15,10,5]` by player level 1..5. Fitted with no free parameter on 49 of 49 retail awards (`world.toml:1208-1221`). Boss x2 and hard mode x1.5 not modelled. Captures not on disk (`vault/` is not in the copy). |
| **OpenGW** (`research/opengw/opengw/opengw/`) | sends `0x00E9` (whole record on first/switch/decrease), otherwise `0x00EE [10,0]` then `[0, delta]`, and on a level `[14, sp]`, `[13, sp]`, `[9, levels]`, `0x0039`, `0x0038`, `0x009F 37` (to all), `0x009F 42` (to all) | `godot/modules/bridge/bridge_node.gd:1254-1316`, `constants.json:129` (`xp_0xEE`). Kill XP `godot/player.gd:1642-1648` (same table as Rurik's, as knobs), party split `kill_share` (an even split, marked GUESS), boss x2 `godot/actor.gd:366`, gain/death-penalty `player.gd:1820-1835`, `docs/RULES.md:451-452`. Its relay keeps the engine's record for the load (`opengw-relay/code/OpenTyria/GameSrv.c:1011-1015`, `GmPlayer.c:94-109`). Its `[10, 0]` rides every award, not only 75-crossings. |
| **Headquarter** (`research/Headquarter/`) | client: parses `0x00E9` and `0x00EE`, props 36/37 | `code/client/player.c:24-70` (record), `149-181` (`+=` by field id, 0 experience ... 14 skill points total; 7-9 commented out, 10 "always 0"), `agent.c:7-17, 730-736`. |
| **OpenTyria** (`research/OpenTyria/`) | sends `0x00E9` at load with `level = 0`, `morale = 0`; `0x0037` fixed 50/50; never sends `0x00EE`; no award | `GmPlayer.c:87-107`, `118-127`; `GmPlayer.h:3-19` (enum `FactionType`: skill points written as 11/12, a duplicate of Balthazar's; the wire index is 13/14); DB columns `DbSchema.h:86-88`. GWPS (`C:\Users\Apo\Documents\GitHub\PreSearing`) is the same code here. |
| **Preforged** (`research/preforged-source/`, build 37130) | on a quest reward: stores experience, sends `0x009F [36, agent, level]` (the state, not 37) and attribute packets when a level is crossed, then resends the whole progress record; no `0x00EE`; no kill XP found | `src/apps/gw_auth.cpp:4464-4478`, `src/runtime/gw_vitals.h:41-48`, `src/runtime/gw_progression.h` `restore` (fields 7/8 = hero points), curve `src/runtime/gw_experience_level.h:4-11`: level L -> L+1 costs `2000 + 600 x (L - 1)`, level 20 at 140,600. |
| **aeratemark's Kryta fork** (`research/Kryta-aeratemark/`) | `/.exp <total>` only: a rise of at most one level sends one `0x00EE [0, delta]`; otherwise the whole `0x00E9`; nothing else (its comment: ASURA's client crashed when `0x009F 36` and `0x0037` were also sent) | `game/src/Handlers/CharacterHandler.rs:424-560`, `game/src/Characters/Experience.rs:30-62, 121-174`, `game/src/Server/Packets/CharacterPackets.rs:162-183`, `config/World/Vanilla/experience.json` (Preforged's curve, 1 skill point per level). It cites `ASURA/crates/asura-rules/src/experience.rs` and `asura-world/src/player.rs:462-569`; neither is in ASURA at `ca9f532`. |
| **ASURA** (`C:\Users\Apo\Documents\GitHub\ASURA`, `ca9f532`) | sends `0x00E9` at load (`character_update_factions`) with experience fixed at 500 for test; `0x0037`; no award | `crates/asura-protocol/src/game/mod.rs:936-992, 1060-1072`, `crates/asura-worldserver/src/game/entities/player.rs:302-306, 420-427`. ASURA_testfork: same builders (`crates/asura-protocol/src/game/mod.rs:134-`). |
| **GWLP:R** (`research/GameRevision-GWLP-R-4208ffa/`, old build) | sends the record (header 221) with level, morale and experience at load | `mapshard/.../views/EntityUpdateFactionPtsView.java:23-59`; levels table `database/src/main/sql/default_data.sql:424-437`: attribute points by level `0,5,10,...,45` (to 10), `55,65,75,85,95` (to 15), `110,125,140,155,170` (to 20). |
| **Entice** (`research/entice/`, old build) | sends the record (header 221) with only the level set; attribute points 44/45/46 (old headers) | `gw-interface/.../Controllers/GameControllers/InstanceLoadController.cs:55-79`, `Datastructures/Player/Abilities.cs:80-92, 158-163`. |
| **Preservation**, **offline prototype**, **gw-nav** | nothing on experience found | grep of their source trees. |

## 3. What the client stores

Py4GW Stealth (`C:\Users\Apo\Py4GW_Stealth`):

- `py4gw/context/world_context.py:1514-1543`: the world context holds the fifteen fields of `0x00E9` in
  wire order, each **twice** (`experience`, `experience_dupe`, `current_kurzick`, ..., `unk_faction4`,
  `unk_faction5`, `level`, `level_dupe`, `morale`, `morale_dupe`, `current_balth`, ...,
  `current_skill_points`, `total_earned_skill_points`, each with `_dupe`), then `max_kurzick`,
  `max_luxon`, `max_balth`, `max_imperial` (single). GWCA puts `experience` at world context `+0x740`
  (`GWCA/Context/WorldContext.h:263-264`).
- `py4gw/player.py:190-200` `_pick_highest`: only one copy is current; a reader ignores 0 and
  0xFFFFFFFF and takes the higher. `GetExperience` (`:696-704`), `GetLevel` (`:707-713`), `GetMorale`
  (`:687-693`), `GetSkillPointData` (`:716-735`, current and total earned).
- Per agent: `level` as `u8` in the living agent (`py4gw/context/agent_array.py:864`) - what prop 36/37
  set; party attribute records `PartyAttributeStruct` (`world_context.py:302-309`, 54 records of
  `attribute_id, level_base, level, decrement_points, increment_points`).
- Py4GW's sniffer names `0x0037 AGENT_UPDATE_ATTRIBUTE_POINTS`, `0x00E9 CHARACTER_UPDATE_FACTIONS`,
  `0x00EE CHARACTER_FACTION_UPDATE` (`py4gw/packet_sniffer.py:81, 169, 174`).

The client therefore keeps one experience total and one level per character in the world context, fed
whole by `0x00E9` and stepped by `0x00EE`; it does not compute either itself.

## 4. What the recordings show

Scanned: every `.jsonl` under `recordings/` for `0x00E9`, `0x00EE`, `0x0037`, `0x0038`, `0x0039`,
`0x009C` and `0x009F` props 36/37/42. **No recording in this tree holds an experience award or a
level-up.** No `0x00EE [0, x]`, no `0x0038`, no `0x0039`, no `0x009F` prop 37 anywhere.

Progress records at load (retail, struct layer, 64 bytes):

| file | seq | xp | level | morale | fields 7, 8 | skill points held / earned |
|---|---|---|---|---|---|---|
| `client/feature/character_creation/creation-armor-color-20261124.jsonl` | 648, 2384 | 0 | 1 | 100 | 0, 0 | 0 / 0 |
| `client/feature/vitals/retail-map-change.jsonl` | 834, 2040 | 68,113 | 13 | 100 | 0, 0 | 12 / 12 |
| `client/raw/northlands-live-20261106-014922.jsonl` | 534, 955 | 68,113 | 13 | 100 | 0, 0 | 12 / 12 |
| `client/feature/isle/arrive-and-tour.jsonl` | 959 | 12,511,518 | 20 | 100 | 58, 59 | 6 / 988 |
| `client/session/login-to-spawn-20261124-180308.jsonl` | 1256 | 14,753,543 | 20 | 100 | 61, 72 | 89 / 1314 |

Checks against the sources: 68,113 lies between Preforged's level-13 threshold 63,600 and level-14
threshold 73,200; a level-13 character with 12 skill points earned is one point per level from 2.

`0x0037` at load (struct `[hdr, agent, a, b]`): level 1 `[.., 0, 0]` (creation seq 641); level 13
`[31, 0, 75]` (retail-map-change seq 823) - 75 is GWLP:R's level-13 total; level 20 `[25, 17, 185]`
(arrive-and-tour seq 924) and `[36, 49, 200]` (login-to-spawn seq 1220) - 200 is 170 from levels plus
30 from quests. The second byte is the lifetime total, as Rurik reads it.

Kills without experience:

- `client/feature/isle/practice-target.jsonl`: the level-20 player kills the Suit of 60 Armor, agent 29:
  `0x00F1 [29, 0x10]` seq 311, `0x0026 [29, 8]` seq 313, and **no `0x00EE`**. Consistent with Rurik's
  rule that a share of 0 sends nothing (the foe's level is not in the capture).
- `client/feature/isle/master-of-hexes-death.jsonl`: the player's death, `0x009C [25, 85]` seq 330 then
  `0x00EE [10, -15]` seq 331 - the morale field of the same message.

Nothing in any capture marks a floating "+XP" number; the recordings have no award to look at.

## 5. Disagreements between sources

1. **The `[10, 0]` before an award.** Rurik: only when experience since the instance loaded crosses a
   multiple of 75, preceded by `0x009C` (68 of 68 retail awards). OpenGW: `[10, 0]` before every award,
   no `0x009C`. Rurik's is measured; OpenGW's carries no recording citation.
2. **How a level-up is told.** Rurik (retail) and OpenGW: the burst in 1.3 with prop **37**. Preforged:
   prop **36** plus attribute packets plus a resent record. aeratemark/ASURA: no level message at all
   (one `0x00EE` or a whole `0x00E9`), because its client crashed when 36 and `0x0037` were sent - not
   checked against the burst's order or its `0x0038`/`0x0039`.
3. **`0x0037`'s second byte.** Rurik and the recordings: lifetime total. OpenTyria, ASURA, Kryta:
   `used_points`.
4. **`0x00E9` fields 7 and 8.** GWCA and Preforged: hero skill points. OpenTyria, ASURA, Kryta: unknown,
   sent 0. Retail sends 58/59 and 61/72 on level-20 characters, 0/0 on level 1 and 13.
5. **`0x00E9` level and morale.** OpenTyria sends 0 for both; retail sends the level and 100.
6. **OpenTyria's enum** writes skill points as ids 11/12 (Balthazar's); Headquarter, GWCA and Rurik
   say 13/14.
7. **Kill XP party split.** Rurik divides by the whole roster (the wiki's "nearby" unverified); OpenGW
   by heroes and henchmen in compass range, an even split marked GUESS.
8. **Level-0 foes past player level 5.** Rurik pays 0 (RECONSTRUCTION); OpenGW uses a formula from
   knobs. The wiki table stops at 5.

Most complete protocol for experience: **Rurik** (every message, its order, its values, measured on
retail with the kill formula fitted to 49 awards), with OpenGW the only project that sends the whole
level-up burst.

## 6. Open points

No source and no recording in this tree has:

1. **A kill award and a level-up on this tree's own recordings.** Rurik's captures are not on disk.
   Record: a fresh level-1 character; from Ascalon City walk into Lakeside County; kill single foes one
   at a time (target each first so its level shows), waiting a few seconds between kills; keep going
   until the level-2 message appears (2,000 xp); stop. That shows `0x00EE [0, x]` per foe level, the
   75-XP tick, and a level-up reached by a **kill** rather than a quest (Rurik's two are quest hand-ins),
   including where the burst sits relative to the kill's `0x0026`.
2. **A party split.** Same, with a second player (or henchmen and heroes after the Searing) grouped and
   standing near, then far: shows the divisor and whether a distant or dead member counts.
3. **The level-20 skill point.** A level-20 character kills foes until crossing a multiple of 15,000
   experience (watch the skill-point counter in the Hero panel): shows whether it is `[13, 1]` +
   `[14, 1]` alone, without `[9, n]` or prop 37.
4. **Another player's level-up seen from outside.** Two accounts in one explorable; one levels: shows
   which of the burst the observer receives (Rurik's public/private reading is unconfirmed).
5. **Multiple levels in one award.** A level-1 character hands in a large-reward quest (for example the
   Pre-Searing quests worth 1,000+): shows whether `[9, n]` carries n > 1 and whether prop 37 is sent
   once or per level.
6. **Hero skill points (fields 7/8).** Not explained: a level-20 character earns experience past a
   15,000 multiple with heroes in the party, and the capture shows whether `[7, d]`/`[8, d]` move.
7. **Hard mode and boss multipliers.** A kill of a boss, and a kill in hard mode, by a character whose
   level and the foe's level are known: the wiki's x2 and x1.5 are untested on the wire.
8. **Death-penalty recovery by experience.** Die once (-15%), then kill: shows `0x009C [player, m]` +
   `0x00EE [10, +1]` at each 75-crossing with a non-neutral morale.
9. **`0x006C` and `0x00FB`.** A dungeon chest reward and a completed vanquish.
10. **The floating "+XP" number.** Whether the client draws it from `0x00EE [0, x]` alone (the client
    posts `kExperienceGained` 0x10000066 with the amount, GWCA `UIMessages.h:241`; what posts it is not
    read). A live recording cannot separate it; a test from this tree sending `0x00EE [0, x]` alone to
    a client, and looking, would.
