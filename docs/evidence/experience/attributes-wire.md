# Attributes and level on the wire: the messages, the sources, the recordings

Research only, 2026-12-04. Extends `wire-and-sources.md` (experience, `0x00E9`, `0x00EE`, the level-up
burst) to attributes: what the client asks for, what the server answers, what each research project
does, what the client stores, and what this tree's recordings show. Nothing here is a decision.
"Wire" is the packed frame (`u16` header, fields at their own widths); "struct" is what
`recordings/client/` holds (`u32` header, every field widened to a dword, arrays as a dword count and
the full declared buffer) - `docs/port/02-wire.md`, "Three kinds of capture".

Attribute ids are the client's `s_attrib` table, 0..50 (51 rows of 20 bytes, `ConstAttrib.cpp`): 0 Fast
Casting ... 44 Mysticism, 45..50 non-player (Rurik `toolkit/authsrv/attribcolumns.py:42-44`; Preforged
`src/runtime/gw_attributes.h:12-24`; Py4GW `py4gw/context/world_context.py:476-489`). Ten are a
profession's primary attribute: 0, 6, 12, 16, 17, 23, 35, 36, 40, 44 (Rurik
`studies/pvpui/FINDINGS.md:2804-2825`; Preforged's `primary_only` bit, `gw_attributes.h:17-24`).

## 1. Messages both ways

Headers are the current client's (Kryta `game/src/Server/Protocol/Tables.rs`). Old builds are shifted:
Preforged (build 37130) uses c2s 12/13/14 and 63 (`src/apps/gw_auth.cpp:3839, 3875`), Entice c2s 7/8/59
and s2c 44..47 (`entice/.../Controllers/GameControllers/AbilitiesController.cs:20-22`,
`Networking/Protocol/GameServerMessage.cs:17-20`), GWLP:R s2c 44 (`P044_AgentAttributeCreate`).

### 1.1 Client to server

| header | name | wire layout | source |
|---|---|---|---|
| `0x800E` | `ATTRIBUTE_DECREASE` | `u32 agent, u32 sequence, u32 attribute` (14 bytes) | Tables.rs:30; Rurik `authsrv.py:3964-3968, 26450-26464`, `studies/pvpui/FINDINGS.md:2738-2757` (read from the client's sender `0x00818A90`); OpenGW reads agent at +2, sequence at +6, attribute at +10 (`godot/modules/bridge/bridge_node.gd:737-738`); Preforged `request.token=read(6); attribute=read(10)` (`gw_attributes.h:161`) |
| `0x800F` | `ATTRIBUTE_INCREASE` | same three dwords | same; sender `0x00818CE0` |
| `0x8010` | `ATTRIBUTE_LOAD` | `u32 agent, u16 n, n x u32 attribute id, u16 n, n x u32 base rank`; n <= 16 | Tables.rs:32 (two `Array32` of 16); Headquarter `code/client/skill.c:350-381` (the client side that sends it); Preforged parse `gw_attributes.h:162-167`; aeratemark `game/src/Server/Packets/SkillPackets.rs:542-556`. The client's own framer clamps at 64 but its buffer holds 16 (Rurik `pvpui/FINDINGS.md:2884-2890`); the template loader passes 12 (`:2869-2882`) |
| `0x8041` | `CHANGE_SECOND_PROFESSION` | `u32 agent, u8 profession` (7 bytes) | Tables.rs:81; Headquarter `skill.c:385-405`; Rurik `authsrv.py:4082-4093` |

The sequence: the client predicts a single-point spend locally, queues a 16-byte modifier
`{sequence, attribute, rank delta, points delta}` at `attribState+0x400`, applies it, then sends. The
sequence comes from a LIFO stack of retired sequences (fresh counter starts at 0), so one click at a
time always carries 0; all 14 retail spends in Rurik's capture `20260818T132739` carry 0 (Rurik
`pvpui/FINDINGS.md:2767-2779`). `0x8010` is not predicted and carries no sequence (`:2869-2882`).
The template loader sends `0x8041` first when the template's secondary differs, then `0x8010` (Rurik
`authsrv.py:4082-4085`; GwAu3 `external/GwAu3/API/Modules/Cmd/GwAu3_Cmd_Attribute.au3:197-215`).

### 1.2 Server to client

| header | name (source of name) | wire layout | meaning |
|---|---|---|---|
| `0x0036` | `ATTRIBUTE_SPEND_ACK` (Rurik) | `u32 agent, u32 sequence` (10 bytes; Tables.rs:264) | retires prediction `sequence`: the client reverts it and drops it (Rurik `pvpui/FINDINGS.md:2533-2541, 2759-2765`). Without it the client re-applies the queued guess on every later authoritative value (`:2908-2914`) |
| `0x0037` | `AGENT_UPDATE_ATTRIBUTE_POINTS` | `u32 agent, u8 available, u8 total` (8 bytes; Tables.rs:265) | the CREATOR of the agent's attribute state; asserts `!attribState` (`ChCliAttrib:313`) if one already exists. Field 1 -> `+0x434` attribPointsAvail, field 2 -> `+0x438` lifetime total (Rurik `pvpui/FINDINGS.md:2827-2841`, `authsrv.py:6085-6103`). GWLP:R names them `freePts, maxPts` (`EntityUpdateAttributesView.java:33-41`); Preforged `available, total` (`gw_attributes.h:118-121`) |
| `0x0038` | `ATTRIBUTE_POINTS_AVAILABLE` (Rurik) | `u32 agent, u8` (7 bytes) | sets attribPointsAvail, then replays queued deltas; posts UI `0x1000002E` |
| `0x0039` | `ATTRIBUTE_POINTS_TOTAL` (Rurik) | `u32 agent, u8` (7 bytes) | writes `+0x438`; posts `0x1000002F` |
| `0x003A` | `AGENT_UPDATE_ATTRIBUTES` | `u32 agent, u16 count = 3n, n x u32 id, n x u32 base, n x u32 effective` (Tables.rs:268, max 48 dwords = 16 attributes) | the BULK FILL: drains the pending queue, inserts each attribute, posts `0x10000030` per element. **Column-major**, not interleaved: the handler divides the count by three and slices one flat array at `n` and `2n` (Rurik `attribcolumns.py:59-125`; Headquarter `skill.c:529-542` reads `data[i]`, `data[i+count]`, `data[i+2*count]`; Preforged `gw_attributes.h:126-136`; Entice `Datastructures/Components/AbilityAttributes.cs:57-66`). Interleaving puts ids in the rank column and asserts `level < arrsize(s_attribPoints)`, `CharData.cpp(202)` (Rurik `attribcolumns.py:62-95`) |
| `0x003B` | `AGENT_UPDATE_ATTRIBUTE` (Rurik, Py4GW sniffer `py4gw/packet_sniffer.py:83`, GWCA `Opcodes.h:33`) | `u32 agent, u8 attribute, u8 base, u8 effective` (9 bytes; Tables.rs:269) | one attribute, set in place; posts `0x10000030` |
| `0x00B7` | `PLAYER_UPDATE_PROFESSION` (Rurik: `AGENT_PROFESSIONS`) | `u32 agent, u8 primary, u8 secondary, u8 flag` (Tables.rs:393) | writes the per-agent profession record, then the attribute checker; the client rebuilds the agent's attribute-id list from it (Rurik `pvpui/FINDINGS.md:2562-2566`, `authsrv.py:4051-4059`) |
| `0x00B6` | `PLAYER_UPDATE_UNLOCKED_PROFESSIONS` | `u32 agent, u32 mask` | secondary professions offered; dropped silently unless sent after that agent's `0x00B7` (Rurik `authsrv.py:4066-4080`) |
| `0x00A6` | `AGENT_UPDATE_PROFESSION` | `u32 agent, u8 primary, u8 secondary` | the public profession pair (Rurik `authsrv.py:4085-4087`) |

`0x003A`'s third column is base plus bonuses (runes, headgear, weapons, effects), uncapped (13 seen
against a cap of 12) and display-only: costs and refunds price on the base (Rurik
`attribspend.py:168-185`, `pvpui/FINDINGS.md:2797-2802, 3229-`). Headquarter names it `rank_bonus`
(`skill.c:541`) but the recordings (section 4) show it is the total, not the bonus.

### 1.3 The sequences

| trigger | server answers (in one frame) | source |
|---|---|---|
| load (every map) | `0x0037 [agent, available, total]` -> `0x00B7` -> `0x00B6` ... (skill bar, vitals reset, progress record, titles) ... `0x003A [agent, columns]` -> vitals -> `0x001F` -> `0x0020` | retail recordings (section 4); Rurik `authsrv.py:43593-43617` |
| `0x800F` / `0x800E` | `0x0036 [agent, sequence]`, `0x0038 [agent, available]`, `0x003B [agent, attr, base, effective]` - always all three, also on a refusal (then with unchanged values) | Rurik `authsrv.py:25996-26019, 26450-26508`; 14 of 14 retail spends in `20260818T132739`, acks 25-48 ms after the send (`pvpui/FINDINGS.md:2759-2779`) |
| `0x8010` | `0x0038 [agent, available]`, then one `0x003B` per attribute that held or now holds a rank; no ack | Rurik `authsrv.py:26511-26552` (RECONSTRUCTION - no retail capture of a template load) |
| `0x8041` (accepted) | retail n=1: `0x00B7 [agent, primary, secondary, 1]` -> `0x00A6 [agent, primary, secondary]` -> `0x00DB` (unlocked skills, the same bytes as the load) at +44 ms; no `0x00B6`, no attribute message | Rurik `authsrv.py:4082-4093, 26555-26600` (capture `20260824T074002` :61329, a PvP character from no secondary) |
| level-up | `0x0039 [agent, total]`, `0x0038 [agent, available]` inside the burst | `wire-and-sources.md` 1.3 |
| effect / equipment change | one `0x003B` per affected attribute | recordings (section 4.3); Rurik `authsrv.py:31296-31333` (Weakness) |

Rules the server must keep: never a second `0x0037` for an agent that has state (it asserts), never
`0x003A` mid-session for a spend (it drains the prediction queue); mid-session changes go through
`0x0038` + `0x003B` (Rurik `authsrv.py:26585-26596`, the secondary-change docstring).

## 2. What each project does

| project | requests handled | answers | checks | storage |
|---|---|---|---|---|
| **Rurik** (`research/Rurik/toolkit/authsrv/`) | `0x000E`/`0x000F`/`0x0010`/`0x0041` (dispatch `authsrv.py:48344-48350`); player and owned heroes (`:26465-26483`) | spend: the triple `0x0036`/`0x0038`/`0x003B`, also on refusal (`:25996-26019`); load: `0x0038` + `0x003B` per touched attribute (`:26511-26552`); secondary: refund the old secondary's ranks by `0x0038` + `0x003B [agent, attr, 0, eff]`, then `0x00B7` -> `0x00A6` -> `0x00DB`, then strip its skills by `0x00D9` (`:26555-26720`); Weakness: `0x003B` with effective - 1 for every ranked attribute (`:31296-31333`) | the client's own, in its order (`attribspend.py:192-231`): attribute in the table, profession non-zero, owned (primary or secondary), a primary attribute only for that primary profession; rank < 12; available >= `s_attribPoints[rank+1]`; decrease: rank > 0. Load: <= 16 pairs, no duplicate, ranks 0..12, total cost <= budget, all or nothing (`:248-277`). Costs `[1,2,3,4,5,6,7,9,11,13,16,20]` per rank, 97 to rank 12, read from the client and fitted to 9 retail transitions (`pvpui/FINDINGS.md:2781-2802`). **No town/explorable check on spends**; the secondary change is refused in an explorable (`authsrv.py:26667-26671`) | per character `attributes: [[id, rank], ...]` in its store (`persist_attributes`, `:25974-25993`); the budget (lifetime total) is content, not stored |
| **OpenGW** (`research/opengw/opengw/opengw/godot/`) | `0x0F`/`0x0E` (`bridge_node.gd:737-750`); no `0x10`, no `0x41` found | `0x36 [p, 0]` (sequence always 0, not echoed), `0x38`, `0x3B [p, attr, rank, combat rank]` - **only when the rank changed**; nothing on a refusal (`:748-751`). Level: `0x39`, `0x38` (`:1309-1310`). Load `0x37 [0, free, total - free]` (`:507`) | `player.gd:1854-1866`: rank 0..12, points >= 0, **a decrease only in a town or outpost** (wiki "Attribute points") | run state `char_state.gd:9` `attrs` by name |
| **Preforged** (`research/preforged-source/src/`, build 37130) | 12/13/14 and 63 (`apps/gw_auth.cpp:3839-3880`), only once loaded and not on map type 11 | every request, accepted or not: `0x003A` snapshot + `0x0038` + `0x0039` (`gw_attributes.h:137-143, 182-186`); **no `0x0036`**; the token is parsed and not used. Secondary: profession packets + the attribute triple (`runtime/gw_profession.h:52-68`) | `gw_attributes.h:76-115, 182-208`: owner, attribute available to the pair, rank 0..12, no duplicate, load <= 16, spent <= total; by instance type: towns/outposts/guild hall raise and lower, active PvE raises only, PvP and others neither (`:76-86`). Secondary only in an outpost-type map, profession unlocked, then zeroes attributes the new pair does not own (`gw_profession.h:81-103`) | table `fw_gw_character_attributes (character, revision, profile blob)`; the 54-byte profile is `{1, source, quest_bonus, ranks[51]}`, quest bonus 0/15/30 (`gw_attributes.h:42-68`; `runtime/accounts_attributes.inc:1-31`). Total = level table + quest bonus (`:26-28, 47`) |
| **aeratemark's Kryta fork** (`research/Kryta-aeratemark/game/src/`) | `0x800E`/`0x800F`/`0x8010` (`Handlers/SkillHandler.rs:358-406`); reads agent at 0 and attribute at 8, skipping the sequence (`Server/Packets/SkillPackets.rs:533-538`); no `0x8041` | always the snapshot: `0x003A` + `0x0038` + `0x0039` (`Characters/Skills.rs:75-95`); no `0x0036`. Lists every attribute the pair owns (`listed`), base = effective | `Skills/Rules.rs:290-371`: attribute owned, rank 0..12, no duplicate, load <= 16, spent <= level points; **lowering only in an outpost** (`may_change_skills`, `SkillHandler.rs:45-51`) | `character_skills.ranks SMALLINT[]` by attribute index 0..50 (`data/sql/base/db_characters/0013-character-skills.sql`); costs and level points in `config/World/Vanilla/attributes.json` (level points 0, 5, ..., 45, 55, ..., 95, 110, ..., 170) |
| **Entice** (old build) | decrease/increase (7/8), attribute at field 3; secondary (59) (`AbilitiesController.cs:20-51`) | the bulk `UpdateAttributes` (47 = `0x003A`) listing attributes with base > 0 or bonus > 0, column-major (`AbilityAttributes.cs:57-73`); free points sent in **both** 45 and 46 (= `0x0038`, `0x0039`) (`Datastructures/Player/Abilities.cs:77-91`); no ack | primary-attribute rule and rank <= 12 as asserts (`AbilityAttributes.cs:34-36`) | none |
| **GWLP:R** (old build) | none found | `P044_AgentAttributeCreate [agent, freePts, maxPts]` at creation (`mapshard/.../views/EntityUpdateAttributesView.java:23-41`; `CharacterCreation.java:72` sends `1, 0, 0`) | none | table `attributepoints (CharacterID, AttributeID, Amount)` (`database/src/main/sql/default_data.sql:53-66`); level -> attribute points in `levels` (`:424-437`) |
| **OpenTyria** / GWPS | none (opcodes only, `code/OpenTyria/opcodes.h:59-61`) | `0x0037` fixed `50, 50` named `unused_points, used_points` (`GmPlayer.c:120-128`, `GameMsg.h:370-375`); `0x003A` with `data_len = Attribute_Count` (42) of zeros (`GmPlayer.c:262-269`); `0x00B7` with no secondary | none | `secondary_profession` and `level` columns, no ranks (`DbSchema.h:83-92`) |
| **ASURA** (`ca9f532`) and its test fork | none | `0x0037 [50, 50]`, `0x003A` 42 zeros (`crates/asura-world/src/player.rs:265-301`; `asura-protocol/src/game/mod.rs:1060-1072, 1113-1118`; creation `asura-world/src/creation.rs:217, 233`) | none | none |
| **Headquarter** (a client) | sends `0x8010` and `0x8041` (`skill.c:350-405`) | parses `0x003A` column-major into `attribute_id, rank_base, rank_bonus` (`skill.c:499-542`) | client asserts n <= 16 | - |
| **Preservation** | none | `0x0037 [agent, 0, 0]` (`gameservice/player.go:385, 501-503`) | none | none |
| **offline prototype**, **gw-nav** | nothing on attributes | | | |

Most complete protocol: **Rurik** - both directions, every reply message including the ack, the
column-major layout, the cost curve, the client's refusal rules, all read from the client binary and
checked against 14 retail spends and 34 retail `0x003A`. Preforged is the most complete on rules a
retail server adds (the instance-type gate, quest bonus points, secondary cleanup) but answers with a
shape retail does not use.

## 3. What the client stores (Py4GW Stealth)

`C:\Users\Apo\Py4GW_Stealth`:

- `py4gw/context/world_context.py:245-280` `AttributeStruct` (0x14 bytes): `attribute_id`,
  `level_base` (rank without modifiers), `level` (with runes, consumables, effects), `decrement_points`
  (points refunded by one decrease), `increment_points` (points one increase costs). GWCA's comments
  are the same (`research/opengw/ogwtoolbox/Dependencies/GWCA/include/GWCA/GameEntities/Attribute.h:11-17`).
  The two point fields are what Rurik reads as the client's derived costs, recomputed by `0x00818E40`
  after every change and set to -1 to refuse (`pvpui/FINDINGS.md:2804-2825`).
- `world_context.py:302-321` `PartyAttributeStruct` (0x43C bytes): `agent_id` then 54 records; the world
  context's `party_attributes_array` (`:1468`), read per agent (`:1765-1797`, the first 45 records only).
  Rurik's reading of the same 0x43C block (`attribState`, `pvpui/FINDINGS.md:2526-2545`): the records,
  then the pending-modifier queue at `+0x400`, retired sequences at `+0x410`, the store at `+0x424`,
  attribPointsAvail at `+0x434`, the total at `+0x438` - so the last records of the 54 overlap that
  bookkeeping.
- `py4gw/gwa3/data_attribute.py:52, 197-225`: unused points at block `+0x14*45+0xB0` (= `+0x434`), total
  at `+0x438`; `IsMaxed` is `level_base >= 12`, `BonusLevel` is `level - level_base` (`:160-195`).
- `world_context.py:282-299` `AttributeInfoStruct`: the client's constant table `{profession_id,
  attribute_id, name_id, desc_id, is_pve}`, 0x33 rows.
- `world_context.py:929-944` `ProfessionStateStruct` per party agent: `agent_id, primary, secondary,
  unlocked_professions, unk` - what `0x00B7` and `0x00B6` write.
- Level: see `wire-and-sources.md` 3 (world-context record fed by `0x00E9`, per-agent `u8 level` set by
  property 36/37).
- Names: `py4gw/enums_src/packet_enums.py:26-28` c2s `ATTRIBUTE_DECREASE/INCREASE/LOAD`;
  `packet_sniffer.py:81-83` s2c `0x0037 AGENT_UPDATE_ATTRIBUTE_POINTS`, `0x003A AGENT_UPDATE_ATTRIBUTES`,
  `0x003B AGENT_UPDATE_ATTRIBUTE`. GwAu3 (bundled) raises one point per call, waits for `level_base` to
  move, and loads a template by lowering then raising point by point (`GwAu3_Cmd_Attribute.au3:3-67,
  176-300`); its cost table is `[1,2,3,4,5,6,7,9,11,13,16,20]` (`:305`).

## 4. What the recordings show

Scanned every `.jsonl` under `recordings/` for c2s `0x000E`, `0x000F`, `0x0010`, `0x0041` and s2c
`0x0036`..`0x003B`, `0x00A6`, `0x00B6`, `0x00B7`. **No recording holds an attribute spend, a template
load or a secondary change**: no c2s attribute message, no `0x0036`, `0x0038` or `0x0039` anywhere.
What they hold is the load and unsolicited `0x003B`. Struct layer: `0x003A` is `[hdr, agent, count,
48 dwords]`, the dwords past `count` are buffer garbage.

### 4.1 The load (retail)

| file | seq | `0x0037` [agent, available, total] | `0x00B7` [agent, pri, sec, flag] | `0x003A` decoded (id: base/effective) | check |
|---|---|---|---|---|---|
| `client/feature/vitals/retail-map-change.jsonl` | 823, 824, 886 (again 2029, 2030, 2085) | [31, 0, 75] | [31, 2, 0, 0] Ranger | count 9: 23: 3/3, 24: 6/6, 25: 9/9 | level 13 (`0x00E9`), 6 + 21 + 48 = 75 spent, 0 left |
| same | 891, 892 | [32, 0, 80] | [32, 0, 0, 0] | none sent | agent 32 is the Ranger's pet (`0x00B2 [32, 31, ...]` seq 890): a pet gets `0x0037` and no `0x003A` |
| `client/feature/isle/arrive-and-tour.jsonl` | 924, 925, 1082 | [25, 17, 185] | [25, 1, 2, 0] Warrior/Ranger | count 12: 17: 12/12, 18: 4/4, 20: 0/4, 22: 10/10 | 97 + 10 + 61 = 168 = 185 - 17; Swordsmanship listed with base 0 |
| `client/session/login-to-spawn-20261124-180308.jsonl` | 1220, 1221, 1385 | [36, 49, 200] | [36, 4, 3, 0] Necromancer/Elementalist | count 12: 4: 3/3, 5: 12/12, 6: 9/9, 7: 0/4 | 6 + 97 + 48 = 151 = 200 - 49; Curses listed with base 0 |
| `client/raw/char-settings-unfiltered.jsonl` 1222/1387, 2854/3019; `client/raw/weapon-sets-settings-unfiltered.jsonl` 1832/1997, 3543/3708; `client/feature/preferences/weapon-sets-travel-20261124.jsonl` 1575/1740 | | [.., 49, 200] | [.., 4, 3, 0] | the same 4 attributes as login-to-spawn | the same character on other loads |
| `client/feature/character_creation/creation-armor-color-20261124.jsonl` | 641 | [.., 0, 0] | | none | level 1, the creation screen |

Read from these: the second byte of `0x0037` is the lifetime total (75 at 13; 185 and 200 at 20); the
first is what is left. `0x003A` lists only attributes with base > 0 or effective > 0, never every
attribute the pair owns (Ranger attribute 22 at 0 is absent; the W/R's Hammer and Tactics are absent;
the N/E's Elementalist attributes are absent). Order is ascending id. The third column exceeds the
second by an item bonus (+4 on a base-0 attribute twice). Order in the load: `0x0037` -> `0x00B7` ->
`0x00B6` early; `0x003A` after the titles and before the body's vitals (seq 1082 then 1083-1085 in
arrive-and-tour).

### 4.2 This tree's own load

`client/feature/vitals/kryta-map-change.jsonl` seq 650 `0x0037 [2, 50, 50]`, 651 `0x00B7 [2, 6, 0, 0]`,
652 `0x00B6 [2, 64]`, 809 `0x003A` count 42 all zero (again 1522-1524, 1681): fourteen columns-major
entries of attribute 0 rank 0.

### 4.3 Unsolicited `0x003B` (retail, agent 25 = the W/R above unless noted)

| file | seq | what | values [attr, base, effective] |
|---|---|---|---|
| `client/feature/isle/master-of-damage.jsonl` | 24, 25-31 | `0x0042` effect 3426 applied, then seven `0x003B` | 18: 4/16, 19: 0/12, 20: 0/16, 25: 0/12, 29: 0/12, 37: 0/12, 41: 0/12 - every weapon attribute's effective set to 12 plus its item bonus, base unchanged |
| same | 296-302 | the effect ends | the same seven back: 18: 4/4, 20: 0/4, the rest 0/0 |
| `client/feature/isle/practice-target.jsonl` | 105-111, 326-332 | the same pair | identical values |
| `client/feature/isle/armour-suits.jsonl` | 87-93, 304-310, 336-342 | the same, twice | identical values |
| `client/feature/isle/students.jsonl` | 641-646 | `0x0042` effect 486 (Weakness), `0x00F1`, then | 17: 12/11, 18: 4/3, 22: 10/9 - effective - 1 on every attribute with base > 0; not sent for 20 (base 0, effective 4) |
| same | 875-877 | Weakness ends | 17: 12/12, 18: 4/4, 22: 10/10 |
| `client/feature/isle/gadgets.jsonl` | 141-146, 204-209 (and 516, 698, 733, 808) | `0x006F` item changes and `0x00F1`, then | 6: 0/0 and 6: 0/5 alternately - Soul Reaping +5 on a Warrior with no Soul Reaping, carried by something the player picked up or dropped |
| `client/feature/items/equip-swap.jsonl` (agent 36, a Warrior with Strength 12) | 41-44 | `0x0030 EQUIP_ITEM [112]`, `0x00F1`, then | 6: 0/5 |
| same | 80-87 | `EQUIP_ITEM [154]`, `0x006F`, then four | 20: 0/1, 17: 12/15, 20: 0/4, 17: 12/12 - one equip sends two values per attribute in one batch |
| same | 135-136, 183-184 | further swaps | 20: 0/3, 0/0, 0/1, 0/4 |
| `client/feature/items/equip-swap-explorable.jsonl` | 67, 112-115 | equips in an explorable | 6: 0/5; 17: 12/13, 20: 0/3, 17: 12/16, 20: 0/0 |

So `0x003B` is the message for any change after the load, for spends (Rurik's corpus) and for bonuses
(these). The Weakness batch matches Rurik's reading of his own capture `20260917T090355`
(`authsrv.py:31299-31303`) value for value.

## 5. What this tree sends today, and where it differs

| what | this tree | sources and recordings | difference |
|---|---|---|---|
| `0x0037` at load | `[agent, 50, 50]` fixed (`game/src/Agents/Player.rs:156`; creation `game/src/Creation/mod.rs:410`); builder names the bytes `unused, used` (`game/src/Server/Packets/AgentPackets.rs:175-182`) | retail: available, lifetime total from level and quests (75 at 13, 185/200 at 20); creation screen `[0, 0]` | values are invented; the second byte's name is wrong (it is the total) |
| `0x003A` at load | 42 zero dwords (`Player.rs:216`; `Creation/mod.rs:429`); builder `AgentPackets.rs:184-190` takes a flat list | retail: column-major ids / base / effective, only non-zero attributes; Rurik, Preforged, Entice, aeratemark encode columns | no ranks at all; 42 zeros is 14 writes of attribute 0 = 0, accepted silently (Rurik `authsrv.py:6058-6061`); no column encoder |
| `0x00B7` at load | `[agent, primary, 0, 0]` twice (`Player.rs:157-162, 227-232`) | retail sends the stored secondary (`[25, 1, 2, 0]`, `[36, 4, 3, 0]`) | secondary always 0, although `characters.secondary_profession` exists (`data/sql/base/db_characters/characters.sql:26-27`) |
| `0x00B6` | `self.unlocked_professions` (`Player.rs:163-166`) | retail PvE characters here carry 1188 and 2030 | not studied here |
| level | `0x00E9` field 9 and property 36 from `characters.level` (`Player.rs:124-127, 233-240`) | as `wire-and-sources.md` | the attribute total is not derived from it |
| `0x800E` / `0x800F` / `0x8010` / `0x8041` | in the table only (`Tables.rs:30-32, 81`); no handler anywhere in `game/`, `worldserver/` | Rurik, Preforged, aeratemark, OpenGW handle them | nothing answers; a client spend stays as the client's own prediction |
| `0x0036`, `0x0038`, `0x0039`, `0x003B` | unnamed table rows (`Tables.rs:264, 266, 267, 269`), no builder | Rurik names and sends all four; retail sends `0x003B` for bonuses and effects | no builders; `0x003B` absent where effects and equipment change attributes |
| storage | no attribute ranks, no attribute points | Rurik per-character pairs; Preforged a ranks blob plus quest bonus; aeratemark `ranks SMALLINT[]`; GWLP:R a row per attribute | nothing to load or persist |
| audit | rows `0x0037` and `0x003A` "ported" (`docs/port/09-parity-audit.md:172-173`), `0x00B7` "ported" (`:195`) | | ported from ASURA's zeros, which are not the retail values; no rows for the c2s messages or for `0x0036`, `0x0038`, `0x0039`, `0x003B` |

## 6. Disagreements

1. **The spend reply.** Rurik: `0x0036` + `0x0038` + `0x003B`, every time including a refusal (14 of
   14 retail, plus the client's own queue logic). OpenGW: the same three, but the sequence sent as 0
   and nothing on a refusal. Preforged and aeratemark: `0x003A` + `0x0038` + `0x0039`, no ack - the
   bulk fill that drains the queue, which Rurik says is the load's message only. Entice: bulk + free
   points twice. Only Rurik cites retail.
2. **Which attributes `0x003A` lists.** Retail recordings and Entice: base > 0 or effective > 0.
   Rurik: base > 0 only (a bonus-only attribute is dropped: `attribute_columns` takes the rank list).
   Preforged and aeratemark: every attribute the profession pair owns. OpenTyria/ASURA/Kryta: 42 zeros.
3. **`0x0037`'s second byte.** Rurik, GWLP:R (`maxPts`), Preforged (`total`), aeratemark, the
   recordings: lifetime total. OpenTyria, ASURA, Kryta: `used_points`. OpenGW sends `total - free`
   (spent) in it (`bridge_node.gd:507`).
4. **Where a spend is allowed.** OpenGW, aeratemark: raise anywhere, lower only in a town/outpost
   (the wiki). Preforged: by instance type - raise and lower in towns, outposts and guild halls; raise
   only in active PvE; neither in PvP. Rurik: no gate on spends (the secondary change only in a town).
   Retail's refusal is unrecorded in every source.
5. **Third column.** Headquarter names it `rank_bonus`; Rurik, Preforged, Entice, the recordings:
   effective total (base + bonus).
6. **Attribute points by level.** aeratemark, Preforged, GWLP:R: 0 at level 1, +5 to 10, +10 to 15,
   +15 to 20 = 170, plus 15 per attribute quest (Preforged's `quest_bonus` 0/15/30). Retail 185 and 200 at
   level 20 fit 170 + 15 and 170 + 30; 75 at 13 fits the table.
7. **The secondary change.** Rurik: retail's reply carries no attribute message; the old secondary's
   ranks are refunded by `0x0038` + `0x003B` (his reconstruction). Preforged: zeroes them and sends the
   bulk triple. No source has a retail witness of a change from one secondary to another.
8. **The flag byte of `0x00B7`.** Kryta and OpenTyria call it `is_pvp`; Rurik's one retail witness has 1
   on a PvP character and retail PvE loads here carry 0.

## 7. Open points, and how to record each on the live game

Each is a capture with the sniffer running, both directions, unfiltered, the character's build noted
on paper first (level, professions, each attribute's base rank, runes and headgear worn).

1. **A single spend and its reply** (the triple's order, the sequence, the values). In an outpost, open
   the Hero panel (H) on the Attributes tab, press + on one attribute once, wait two seconds, press -
   once. Then press + five times as fast as possible (shows whether sequence 1, 2 appear). Stop.
2. **A refused spend.** In an outpost with 0 unspent points (or an attribute at 12), press + on it.
   Shows whether retail answers a refusal and with what. The panel greys the button, so also try an
   attribute whose next rank costs more than what is left.
3. **Spending outside a town.** Leave for an explorable area with unspent points; press + once, then -
   once. Shows whether the lowering is refused by the client (nothing sent) or by the server (what is
   sent back).
4. **A template load.** In an outpost, open the Skills and Attributes window (K), load a saved template
   with the same secondary but different ranks; then a template with a different secondary. Shows
   `0x8010` (and `0x8041` first) on the wire and retail's whole answer.
5. **A secondary change from one profession to another.** In an outpost, with points spent in the
   current secondary's attributes and its skills on the bar, pick another secondary in the K window
   drop-down. Shows how retail refunds the old secondary's ranks and clears its skills.
6. **A rune.** In an outpost, equip an armor piece with a Minor rune, then remove it; then the same with
   a headgear carrying +1. Shows `0x003B` for a rune bonus, and whether a rank-0 attribute is added to
   the panel by it.
7. **The level-up's attribute pair outside a quest** - covered by `wire-and-sources.md` open point 1;
   while recording it, note the points shown in the panel before and after.
8. **An attribute quest's +15.** A character who has not done "Attribute Points" quests hands one in
   (for example in Pre-Searing or the first such quest in a campaign). Shows whether retail sends
   `0x0039` + `0x0038`, or the record again.
9. **A hero's attributes.** In an outpost, open a hero's attribute panel and press + once. Shows whether
   the client sends the spend with the hero's agent and what the reply is (Rurik: zero exposure).
10. **The Soul Reaping +5 seen in `gadgets.jsonl` and `equip-swap.jsonl`.** Repeat the step that caused
    it (pick up / drop the gadget, equip item 112) and note on screen which item or effect it is.
11. **Another player's attributes.** Two accounts in one outpost; one spends a point. Shows whether the
    other receives anything (`0x003B` with a foreign agent).
