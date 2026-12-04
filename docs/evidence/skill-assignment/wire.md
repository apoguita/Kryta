# Skill assignment on the wire: known skills, unlocks and the skill bar

Research only, 2026-12-04. What a Guild Wars server and client exchange about which skills a
character knows, which skills its account has unlocked, and what is on its skill bar (and a hero's):
the load, the client's requests to change the bar, the server's answers, buying and unlocking a
skill, and a secondary-profession change. Nothing here is a decision. The cast itself (`0x8046`,
`0x00E2`-`0x00E6`, the general notices) is `docs/port/28-skill-system.md`, "The messages"; skill
points and attributes are `docs/evidence/experience/wire-and-sources.md` and `attributes-wire.md`.

Layers, as in those pages: "wire" is the packed frame (`u16` header, fields at their own widths,
array counts as `u16`); "struct" is what `recordings/client/` holds (`u32` header, every field widened
to a dword) - `docs/port/02-wire.md`, "Three kinds of capture". Headers are the current client's
(`game/src/Server/Protocol/Tables.rs`). Older builds number these one or two lower: Preforged (build
37130) and Preservation (37600) put the bar at 217 / `0xD9` and the learned bitmap at 218 / `0xDA`, and
Preforged's bar edits at CMSG 90-93; their numbers are translated to this tree's below.

## 1. Messages both ways

### From the client

| header | name (Tables.rs) | wire layout | what it does | source |
|---|---|---|---|---|
| `0x805C` | `GAME_CMSG_SKILLBAR_SKILL_SET` | `u32 agent, u32 slot (0..7), u32 skill (0 clears the slot), u32 copy` (18) | one skill into one slot: a drag from the Skills window, or a clear | Tables.rs:108; Rurik `toolkit/authsrv/authsrv.py:3969-3978` (field order fixed by retail's byte-identical echo, n=2); Preforged `src/runtime/gw_skillbar.h:158` and fixture `tests/fixtures/skillbar-2022.txt` `set_request` = actor 42, slot 7, skill 5, copy 9 |
| `0x805D` | `GAME_CMSG_SKILLBAR_LOAD` | `u32 agent, u16 n (<= 8), n x u32 skill` (42) | the whole bar at once (a template load) | Tables.rs:109; Headquarter `code/client/skill.c:320-348` (sends n = 8); Preforged `gw_skillbar.h:159-162`, fixture `load_request` |
| `0x805E` | `GAME_CMSG_SKILLBAR_SKILL_REPLACE` | `u32 agent, u32 source skill, u32 source copy, u32 target skill, u32 target copy` (22) | swap two occupied slots; keyed by skill, not slot: source = the skill picked up, target = the skill in the slot it was dropped on | Tables.rs:110; Rurik `authsrv.py:3979-3990` (four sightings on its own client, copies 0); Preforged `gw_skillbar.h:163-164` |
| `0x805F` | unnamed | `u32 agent, u32 skill, u32 copy, u32 slot` (18) | move a bar skill into an empty slot | Tables.rs:111 (row only); Preforged `gw_skillbar.h:165`, fixture `move_request` = actor 42, skill 3, copy 1, slot 7; Rurik's reading of the client: the swap sender sends `0x005E` when both slots hold a skill and `0x005F` when one is empty (`studies/cmsg/FINDINGS.md:1265-1269`) |
| `0x8019` | `GAME_CMSG_HERO_SKILL_TOGGLE` | `u32 agent, u32 slot` (10) | suppress / allow one hero slot | Tables.rs:41; Rurik `authsrv.py:35997-36064` |
| `0x8041` | `GAME_CMSG_CHANGE_SECOND_PROFESSION` | `u32 agent, u8 profession` (7) | the K window's secondary drop-down, and the template loader | `docs/evidence/experience/attributes-wire.md` (row `0x8041`); Rurik `authsrv.py:26555-26575` |
| `0x8010` | `GAME_CMSG_ATTRIBUTE_LOAD` | see `attributes-wire.md` | the template's attributes | `attributes-wire.md` |
| `0x803B` | `GAME_CMSG_SEND_DIALOG` | `u32 dialog id` (6) | **buy a skill from a trainer**: dialog id `0x0A000000 | skill`; **unlock at the Priest of Balthazar**: `0x10000000 | skill` (the PvP-remapped id) | Py4GW Stealth `py4gw/player.py:1272-1306` (`BuySkill`, `UnlockBalthazarSkill`), `py4gw/gwa3/cmd_skill.py:105-121` (GwAu3's `'0x0A' & Hex(id, 6)` and `'0x10' & Hex(id, 6)`) |
| `0x806D` | `GAME_CMSG_TOME_UNLOCK_SKILL` | `u32, u32` (10) | learn a skill from a tome | Tables.rs:125; fields unnamed in every source |

The agent field makes `0x805C`-`0x805F`, `0x8019` and `0x8041` edit the player's bar or a hero's
(Rurik `authsrv.py:26237-26260`).

### From the server

| header | name (Tables.rs) | wire layout | what it carries | source |
|---|---|---|---|---|
| `0x001D` | `GAME_SMSG_PVP_UPDATE_UNLOCKED_SKILLS` | `u16 n (<= 128), n x u32` (518) | the **account's** unlocked skills, a bitmap: skill `i` is bit `i % 32` of word `i / 32` | Tables.rs:239; Rurik `authsrv.py:43440-43455` (byte-identical on every connection of one account); Py4GW `py4gw/context/account_context.py:73, 185-199` |
| `0x001C` | unnamed (Rurik `GAME_SMSG_SKILL_UNLOCKED`) | `u16 skill, u8 (0)` (5) | one skill newly unlocked **for the account** | Tables.rs:238; Rurik `authsrv.py:6125-6131, 29495-29506` |
| `0x00DA` | `GAME_SMSG_SKILLBAR_UPDATE` | `u32 agent, u16 8, 8 x u32 skill, u16 8, 8 x u32 second array, u8` (79 declared, 75 at 8/8) | a whole bar | Tables.rs:428; OpenTyria `code/OpenTyria/GmPlayer.c:150-167`; Headquarter `skill.c:58-89`; Preforged `gw_skillbar.h:83-93` |
| `0x00D9` | `GAME_SMSG_SKILLBAR_UPDATE_SKILL` | `u32 agent, u8 slot, u16 skill, u32 copy` (13) | one slot | Tables.rs:427; Headquarter `skill.c:30-56`; Preforged `gw_skillbar.h:77-82`; Rurik `authsrv.py:6123-6129` |
| `0x00DB` | `GAME_SMSG_UPDATE_UNLOCKED_SKILLS` | `u16 n (<= 128), n x u32` (518) | the **character's** learned skills, the same bitmap shape | Tables.rs:429; Rurik `authsrv.py:43440-43472`; Preforged `gw_skillbar.h:94-104`; Py4GW `py4gw/skillbar.py:163-175` |
| `0x00DC` | `GAME_SMSG_SKILL_WINDOW_COUNT` | `u16 skill, u32 count` (8) | a skill **newly learned** by the character; count = total copies | Tables.rs:430; Preforged `gw_skillbar.h:106-117` ("displays the client's new-skill UI. Its retail handler asserts count != 0"); Rurik `SKILL_SET_COPIES` `[skill, 1]` (`authsrv.py:29445`); Py4GW native `include/GW/common/stoc.h:556-562` (`UpdateSkillCountAfterMapLoad`) |
| `0x00DD` | unnamed | `u16 skill, u32 count` (8) | a learned skill's copy count, silently; 0 removes it | Tables.rs:431; Preforged `gw_skillbar.h:118-126`; Py4GW native `stoc.h:563-569` (`UpdateSkillCountPreMapLoad`, "during initial character load") |
| `0x00E0` | `GAME_SMSG_SKILL_WINDOW_DATA` | `u8, u16 n (<= 16), n x u32` (71) | skills added to a trainer / tome / capture window | Tables.rs:434; Py4GW native `include/GW/common/opcodes.h:108` (`SKILL_ADD_TO_WINDOWS_DATA`); the world context's `learnable_character_skills` is "populated at skill trainer and when using signet of capture" (`include/GW/context/world.h:235`) |
| `0x00E1` | `GAME_SMSG_SKILL_WINDOW_END` | `u8` (3) | the end of that list | Tables.rs:435; Py4GW native `opcodes.h:109` |
| `0x0154` | `GAME_SMSG_TOME_SHOW_SKILLS` | `u32, u8 profession, u8 elite` (8) | opens a tome's window | Tables.rs:550; Headquarter `skill.c:479-497` (`unk0, prof, elite`) |
| `0x0065` | `GAME_SMSG_HERO_SKILL_STATUS_BITMAP` | `u32 agent, u8 mask` (7) | a hero's whole suppress mask, bit = slot | Tables.rs:311; Headquarter `skill.c:447-477`; Rurik `authsrv.py:7000-7011` |
| `0x0064` | `GAME_SMSG_HERO_SKILL_STATUS` | `u32 agent, u8 slot, u8 status` (8) | one bit of that mask (1 disabled) | Tables.rs:310; Headquarter `skill.c:414-445`; Rurik: never on retail's wire, 0 of 96 connections (`authsrv.py:7012-7021`) |

Around them, in the same blocks: `0x0037` attribute points, `0x00B7` profession pair, `0x00B6`
unlocked-professions mask, `0x00A6` the agent's professions (`attributes-wire.md`).

### The `0x00DA` second array and the trailing byte

- Second array. Upstream (OpenTyria, Headquarter, GWLP:R) calls it `pvp_masks` and sends zeros.
  Preforged reads it as each slot's zero-based **copy** index and checks it against the learned copy
  count (`gw_skillbar.h:53-75`); Rurik found the client fills the slot's copy field (`+0x10`) from it
  (`authsrv.py:27610-27627`). The retail recordings (section 4) show `0xFFFFFFFF` in the one slot whose
  skill the server replaced by its PvP version in a guild hall.
- Trailing byte: 1 at every load in every source and every recording. Preforged names it `create`
  and sends 0 in the answer to a bar edit (`gw_skillbar.h:83-93`, `restore_packets` in
  `gw_character_skills.h:97-106`); the aeratemark fork does the same (`Handlers/SkillHandler.rs:187-191`).
  Rurik: "Upstream sets it to 1 with no citation anywhere" (its `research/skill-wire/rurik.md` row).

## 2. What each project does

| project | load | bar edits | learning / unlock | secondary change | heroes | storage |
|---|---|---|---|---|---|---|
| **Rurik** (`research/Rurik/toolkit/authsrv/`) | `0x001D` account bitmap, `0x00DA` the stored bar (masks 0, byte 1), `0x00DB` character bitmap after the bar ("retail, 126 of 126 live connections"), `authsrv.py:43425-43472`, `7659-7686` | `0x805C` (`26237-26337`) and `0x805E` (`26340-26445`). Checks: slot 0..7; skill 0 clears; skill in the body's library = its own skills plus the account unlocks (`herolib.py:53-80`), because the client's `GmSkSlot` asserts on an equip of a skill outside the account set (`GmSkSlot.cpp:204/206`, `authsrv.py:43473-43480`); swap: both skills on the bar, distinct (`herolib.py:95-125`). **No outpost check.** Answer on success: `0x00D9 [agent, slot, skill, 0]`; a hero's adds `0x0065 [hero, mask]`; a swap is two `0x00D9`, source slot first. A refusal still answers with the slot's unchanged `0x00D9`. `0x805D` and `0x805F` are not handled | `grant_skill` (`29429-29513`), a quest reward: `0x00DC [skill, 1]`, `0x00D9` into the first empty slot, `0x001C [skill, 0]` only when the account did not hold it (observed 3 of 3 on a Factions tutorial capture; the gate 19 of 19, `29402-29427`). No trainer, no tome | `handle_secondary_change` (`26555-26830`): refused in an explorable; refunds the old secondary's ranks, then `0x00B7 -> 0x00A6 -> 0x00DB` (the character bitmap unchanged, as retail's n=1), then one `0x00D9 [agent, slot, 0, 0]` per bar skill of the old profession - that last part is RECONSTRUCTION (`4095`, `52894-52900`) | hero block `0x0037, 0x00B7, 0x00DA, 0x0065` after the bar (`34902-34967`); `0x8019` toggles answered by `0x0065` | `charstore.py:618-800`: account `unlocked_skills`, character `learned_skills` and `skillbar`, hero `skills`, `skillbar`, `disabled_slots` |
| **Preforged** (`research/preforged-source/`, build 37130) | `restore_packets` (`gw_character_skills.h:97-106`): profession `0x00B7` then `0x00B6`, `0x00DD [id, 0]` for stale ids, `0x00DB` learned bitmap, `0x00DD [id, count]` for every learned id, `0x00DA` with byte 1; owner only - "218/219/220 have no actor field" (`docs/skill-integration.txt:194-226`) | CMSG set/load/swap/move (`gw_skillbar.h:152-232`, wired `src/apps/gw_auth.cpp:3965-3992`). Checks (`validate`, `:53-75`): actor owned; changes only in a staging area (`can_change`); slot < 8; id in the catalogue; learned; copy < learned count and unique; profession = primary or secondary (or a map trial skill); campaign owned; at most one elite; at most three PvE-only (special bit `0x80000`). Load: copies numbered by repetition. Swap/move by (skill, copy). Answer to **every** edit, accepted or refused: the whole bar `0x00DA` with byte 0; nothing saved on refusal | `0x00DC` builder "new learning" and `0x00DD` silent count, fixtures `tests/fixtures/skill-copies-2022.txt`; separate account unlocks "must never become learning" (`skill-integration.txt`) | not implemented ("does not implement ... secondary-profession changes, hero bars") | not implemented | SQLite `fw_gw_character_skills`: a versioned blob with learned (id, copies), eight (skill, copy) slots, professions, revision for compare-and-set (`skill-integration.txt:120-190`) |
| **aeratemark's Kryta fork** (`research/Kryta-aeratemark/game/src/`) | `0x00DA` with the stored (skill, copy) pairs and byte 1, `0x00DB` the learned set (`Agents/Player.rs:204-231`) | all four (`Handlers/SkillHandler.rs:195-270`), through `answer_bar` (`:128-193`): own agent, **outpost only** (`:43-51`), learned, professions, one elite, three PvE-only (`Skills/Rules.rs:85-188`); answers the whole bar `0x00DA` byte 0, accepted or refused | a `/skill` command only: `0x00DB` + `0x00DC` to learn, `0x00DD [id, 0]` + `0x00DB` + `0x00DA` to forget (`SkillHandler.rs:411-520`) | not handled | none | `character_skills` table: `learned INTEGER[]`, `bar_skills`, `bar_copies` (8 each), `ranks` (`data/sql/base/db_characters/0013-character-skills.sql`) |
| **ASURA** (`C:\Users\Apo\Documents\GitHub\ASURA` at `ca9f532`) | `0x001D` empty, `0x00DA` eight zeros / eight zeros / 1, `0x00DB` empty (`crates/asura-world/src/player.rs:223, 279-280`; `creation.rs:228-229, 265, 307`) | none | none | none | none | none. The fork's citations of `asura-world/src/skill/character.rs` are not in this commit |
| **OpenTyria** (`research/OpenTyria/code/OpenTyria/`) | `GmPlayer.c:150-176`: `0x0037, 0x00B7, 0x00B6, 0x00DA` (skill1..skill8, masks 0, byte 1), `0x00DB`; `0x001D` (`:236-247`) and `0x00DB` (`:249-260`) send the **same** bitmap | none (no skill CMSG dispatched; Rurik `studies/skills/FINDINGS.md:742-749`) | none | none | none | `DbSchema.h:93-107`: `unlocked_skills` (Bitmap1024), `skill1`..`skill8` |
| **Preservation** (`research/preservation-main/gameservice/`, 37600) | `player.go:236-243, 415-455, 513-517`: account bitmap of 128 x `0xFFFFFFFF`, learned bitmap with count 0, bar all zeros | none | none | none | none | none |
| **GWLP:R** (`research/GameRevision-GWLP-R-4208ffa/`, older build) | `mapshard/.../views/EntityUpdateSkillsView.java`: bar (P206) from the entity's `skillbar` and `pvpmask`, available skills (P207) as a bitfield | none | none | none | none | `Skillbar` and `Skill` tables (`documentation/diagrams/database.uxf`) |
| **Headquarter** (a client, build 38974) | parses `0x00D9`, `0x00DA`, `0x0064`, `0x0065`, `0x0154`; `0x00E0`/`0x00E1` stubs (`code/client/skill.c:30-497`) | sends `0x805D` (`:320-348`), `0x8010`, `0x8041` (`:350-405`) | - | sends `0x8041` | reads the hero masks | - |

**The most complete protocol is Rurik's.** It is the only source whose answers to bar edits were
checked against the retail server (the `0x805C` echo, n=2; the hero set, 17 of 17; the hero swap,
2 of 2), whose load order and two-library split were measured over its live corpus (126 connections),
which grants a skill the way retail did (`0x00DC`, `0x00D9`, `0x001C`), answers the secondary change
in retail's order, and covers heroes (`0x0065`, `0x8019`). Its gaps: no `0x805D` or `0x805F`, no
`0x00DD`, no outpost check on edits, no trainer, tome or Balthazar purchase, and the bar clean-up on a
secondary change is its own reconstruction. Preforged is the most complete for **validation** (elite,
PvE-only, copies, profession, campaign, staging area) and for duplicated copies (`0x00DD`), but it
answers every edit with a whole bar, which no retail capture shows.

## 3. What the client stores (Py4GW)

From Py4GW Stealth (`C:\Users\Apo\Py4GW_Stealth`) and Py4GW's native headers
(`C:\Users\Apo\Py4GW_Reforged_Native` at `82e4746`):

| where | offset | what | filled by (as the sources say) |
|---|---|---|---|
| world context `skillbar` | `+0x6F0`, array of `Skillbar` (0xBC) | `agent_id`; 8 x `SkillbarSkill` (0x14: `adrenaline_a`, `adrenaline_b`, `recharge`, `skill_id` at `+0x0C`, `event` at `+0x10`); `disabled` at `+0xA4`; a cast array; `casting` at `+0xB0` (`include/GW/context/skill.h:91-120`; `py4gw/context/world_context.py:1059-1100`) | `0x00DA` (whole bar, and it zeroes `+0xA4`), `0x00D9` (one slot); `+0x10` holds the slot's copy from `0x00DA`'s second array (Rurik `authsrv.py:27621-27624`); `+0xA4` is the hero suppress mask written by `0x0065`/`0x0064` (Rurik `studies/cmsg/FINDINGS.md:1257-1263`) |
| world context `learnable_character_skills` | `+0x700`, `u32` array | "populated at skill trainer and when using signet of capture" (`world.h:235`) | by that comment, the window list (`0x00E0`) |
| world context `unlocked_character_skills` | `+0x710`, `u32` bit field | the character's learned skills | `0x00DB` |
| world context `duplicated_character_skills` | `+0x720`, array of `{skill_id, count}` | "When res signet is bought more than once" (`world.h:237`) | `0x00DD` / `0x00DC` by Py4GW's comments on those messages (`stoc.h:556-569`) |
| world context `party_profession_states` | `+0x6BC` | primary, secondary, unlocked professions per player and hero | `0x00B7`, `0x00B6` |
| account context `unlocked_account_skills` | `+0x124`, `u32` bit field | the account's unlocked skills (`py4gw/context/account_context.py:73, 204`) | `0x001D`; this is the container the client's `GmSkSlot` bit-tests before an equip (Rurik reads `acctCtx[+0x28]+0x124`, `authsrv.py:43473-43480`) |

How Py4GW decides:

- **Learned**: `IsSkillLearnt` tests bit `id % 32` of word `id / 32` of `unlocked_character_skills`
  (`py4gw/skillbar.py:163-175, 788-794`).
- **Unlocked**: `IsSkillUnlocked` tests the same bit of the account's `unlocked_account_skills`
  (`skillbar.py:780-786`, `account_context.py:185-199`).

Actions Py4GW takes (it calls the client's own functions; the message each sends is named from the
other sources):

| Py4GW action | what it calls | message |
|---|---|---|
| `LoadSkillTemplate` (`skillbar.py:608-633`) | refuses outside an outpost (`INSTANCE_TYPE_OUTPOST = 0`); decodes the code; reconciles professions (`:575-605`): may call the change-secondary function; then `load_skillbar` (`:429-444`, `agent, count, ids`) and `set_attributes` (`:447-479`) | `0x8041`, then `0x805D [agent, n, ids]`, then `0x8010` (Headquarter `skill.c:320-405`; Rurik: the template loader `0x0058ADB0` sends `0x8041`, `studies/profession/SECONDARY.md:90`) |
| `LoadHeroSkillTemplate` (`:636-676`) | the same with the hero's agent; the hero must be owned by this player; the hero skips the unlocked-profession test | the same three, hero agent |
| `ChangeHeroSecondary` (`:796-808`) | change-secondary function with the hero's agent | `0x8041` |
| `Player.BuySkill` (`player.py:1272-1286`) | `SendRawDialog(0x0A000000 | skill)` | `0x803B` |
| `Player.UnlockBalthazarSkill` (`player.py:1288-1306`) | `SendRawDialog(0x10000000 | pvp id)` | `0x803B` |
| GwAu3 `Skill_SetSkillbarSkill`, `Skill_LoadSkillBar`, `Skill_UnlockTomeSkillByID` | refused in the Stealth port (`gwa3/cmd_skill.py:13-16`) | - |

## 4. What the recordings show

Every file under `recordings/` was scanned for the messages of section 1. **No capture holds a bar
edit, a template load, a trainer purchase, a Balthazar unlock, a tome, a secondary change or a skill
grant**: there is no client `0x805C`-`0x805F`, `0x8019`, `0x8041`, `0x8010` or `0x806D` anywhere, no
`0x00D9`, `0x00DC`, `0x001C`, `0x00E0` or `0x0065`, and the nine `0x803B` in
`client/feature/isle/master-of-combat-dialogue.jsonl` are not skill dialogs. What the recordings
show is the load.

Retail loads (client `3aa5dcde`, struct layer; values are dwords):

| file | seq | message | values |
|---|---|---|---|
| `client/session/login-to-spawn-20261124-180308.jsonl` (map 5, Guild Hall - Hunter's Isle, by `0x019A` seq 4) | 819 | `0x001D` | 70 words, 1,235 bits set, ids 1 .. 2238; sent right after the client's `0x8090` (seq 818), before `0x0018` |
| | 1220-1223 | `0x0037`, `0x00B7 [36, 4, 3, 0]`, `0x00B6 [36, 2030]`, `0x00DA` | bar `[835, 2863, 2103, 2058, 1365, 290, 105, 2235]`, second array `[0, 0xFFFFFFFF, 0, 0, 0, 0, 0, 0]`, byte 1 |
| | 1224-1226 | `0x009F [41, 36, 1]`, `0x009F [42, 36, 1]`, `0x009C [36, 100]` | the reset pair and morale |
| | 1227-1250 | `0x0073` x 24 | hero records |
| | 1251-1253 | `0x008B`, `0x008A`, `0x00B5` | |
| | 1254 | `0x00DB` | 108 words, 587 bits set, ids 1 .. 3425 |
| | 1255 | `0x00DD [3, 5]` | skill 3 (Signet of Capture), 5 copies |
| `client/raw/char-settings-unfiltered.jsonl` (same character) | 821, 1223-1257 | the same as above, first load in map 5 | slot 1 = 2863, second array slot 1 = `0xFFFFFFFF` |
| | 2855-2889 (map 248, `0x019A` seq 2030) | `0x00B7`, `0x00B6`, `0x00DA`, ..., `0x00DB`, `0x00DD [3, 5]`; **no `0x001D`** | bar `[835, 817, 2103, 2058, 1365, 290, 105, 2235]`, second array all 0 |
| `client/feature/preferences/weapon-sets-travel-20261124.jsonl` | 1576-1610 | the same block | bar with 817, second array 0, `0x00DD [3, 5]` |
| `client/feature/vitals/retail-map-change.jsonl` (a Ranger) | 823-833 | `0x0037`, `0x00B7 [31, 2, 0, 0]`, `0x00B6 [31, 0]`, `0x00DA`, ..., `0x00DB` | bar `[396, 394, 431, 1, 446, 436, 411, 2]`; `0x00DB` 14 words, 10 bits: `1, 2, 382, 384, 394, 396, 411, 431, 436, 446`; no `0x00DD`; no `0x001D` on either load |
| | 890-899 | the pet's block: `0x00B2` (pet record), `0x0037 [32, 0, 80]`, `0x00B7 [32, 0, 0, 0]`, `0x00DA`, reset pair, morale, vitals | pet bar `[511, 0, 0, 0, 0, 0, 0, 0]`, byte 1; no `0x00B6`, no `0x00DB` |
| | 2030-2039 | the second load | the same bar and bitmap |
| `client/feature/isle/arrive-and-tour.jsonl` (map 280) | 925-958 | `0x00B7 [25, 1, 2, 0]`, `0x00B6 [25, 1188]`, `0x00DA`, ..., `0x00DB`, `0x00DD [3, 13]` | bar `[330, 2107, 336, 347, 343, 3426, 412, 0]`, second array 0; `0x00DB` 108 words, 75 bits |
| `client/raw/creation-armor-color-unfiltered.jsonl` (character creation) | 644; 651-652, 1062-1063, ... | `0x00DA` all zeros, byte 1; then `0x00B7 [41, p, 0, 0]` + `0x00DB` with 0 words after each primary picked | |

What follows from them:

1. **Load order** (every retail load): `0x0037 -> 0x00B7 -> 0x00B6 -> 0x00DA -> 0x009F 41 -> 0x009F 42
   -> 0x009C -> (0x0073 hero records) -> 0x008B -> 0x008A -> 0x00B5 -> 0x00DB -> (0x00DD per
   duplicated skill) -> 0x00E9`. The bar precedes the learned bitmap, as Rurik measured.
2. **`0x001D` is sent once**, at the first load after the character is entered, directly after the
   client's `0x8090`; the later map changes of the same session carry none (char-settings 1 of 2 loads,
   retail-map-change 0 of 2).
3. **The bitmaps are trimmed** to the last non-zero word: 14, 70 or 108 words, never a fixed 128.
4. **`0x001D` and `0x00DB` are different sets**: 1,235 account bits against 587 character bits; the
   character set holds ids the account set does not reach (3425, 3426).
5. **`0x00DD` follows `0x00DB`** only for a skill held in more than one copy (Signet of Capture, 5 and
   13 copies); a character without duplicates gets none.
6. **The second array marks a PvP substitution.** In the guild hall the server sent 2863 in slot 1
   with `0xFFFFFFFF` beside it; in map 248 and 857 the same slot held 817 with 0. The client's table
   links the two: row 817 has `skill_id_pvp` 2863 and row 2863 has 817
   (`research/preforged/bin/skills/skill-constants-8e50edfb...json`). So the server, not the client,
   wrote the PvP version into the bar in that area.
7. **Owned bodies get their own bar** in their own block: the pet `0x00DA [32, 511, ...]` follows its
   `0x00B7`, with no `0x00B6` and no `0x00DB`.
8. The captures made by the older sniffer (`asura/tools/sniff-capture.py`: `doors-20261031-095754`,
   `login-to-portal-20261031-003720`, `portal-battery-20261031-013856`, the factions creation and
   Northlands files) truncate arrays: `0x001D` there is 63 words with the top id 2015 and `0x00DA` is
   cut short. Their arrays are not evidence; their order is.

Retail's answers to bar edits are on Rurik's tapes only, not in this tree: `0x805C [59, 0, 348, 0]`
answered by `0x00D9 [59, 0, 348, 0]` at +36 ms (its capture `20260821T205552` :65135, and
`20260824T074002` :61329 for `[568, 5, 105, 0]`); a hero's set by `0x00D9` then `0x0065 [hero, 0]`,
17 of 17 (`20261008T132845` :65410); a hero swap by two `0x00D9` then `0x0065`, 2 of 2
(`authsrv.py:3991-4008`).

## 5. What this tree sends today and how it differs

`game/src/Agents/Player.rs`, `load_block` (lines 115-198), sends for skills:

- `0x001D` with **no words** (`misc_packets::pvp_update_unlocked_skills(&[])`, line 129), first in
  the block, **on every load**.
- `0x0037 [agent, 50, 50]`, `0x00B7 [agent, profession, 0, 0]`, `0x00B6 [agent, unlocked]`
  (lines 156-166).
- `0x00DA [agent, 8 x 0, 8 x 0, 1]` (lines 167-169): **an empty bar**, eight zero slots, eight zero
  masks, trailing byte 1.
- the reset pair and morale; the preferences blob when stored; then `0x00DB` with **no words**
  (line 198).
- no `0x00DD`, no `0x001C`, no `0x00D9`, no `0x00DC`, no `0x0065`.

The same empty `0x00DA` and `0x00DB` are in the creation block (`game/src/Creation/mod.rs:418-424`)
and the character handler (`game/src/Handlers/CharacterHandler.rs:266, 324`). The builders are
`game/src/Server/Packets/CharacterPackets.rs:139-151` and `MiscPackets.rs:150-152`; their doc comments
call `0x00DB` and `0x001D` "a counted list of skill ids", where every source and recording reads a
bitmap. No client message of section 1 is dispatched (`game/src/Server/WorldSession.rs:1171-`):
`0x805C`-`0x805F`, `0x8019`, `0x8041`, `0x806D` and `0x803B` fall through. The audit lists `0x001D`,
`0x00DA`, `0x00DB` as "ported" from ASURA (`docs/port/09-parity-audit.md:160, 196-197`).
`recordings/client/feature/vitals/kryta-map-change.jsonl` seq 249-656 and 1121-1528 is this load on
the client: `0x001D` empty on both loads, `0x00DA` zeros, `0x00DB` empty.

Against retail:

| | retail | this tree |
|---|---|---|
| `0x001D` | the account bitmap, once per session | empty, every load |
| `0x00DA` | the character's eight skills; second array 0, or `0xFFFFFFFF` beside a PvP-substituted slot | eight zeros |
| `0x00DB` | the character's learned bitmap, trimmed | empty |
| `0x00DD` | one per duplicated skill, after `0x00DB` | none |
| owned bodies (pet, heroes) | their own `0x0037, 0x00B7, 0x00DA` (+ `0x0065` for a hero, Rurik) | none |
| bar edits | answered (`0x00D9` echo; Rurik) | not handled; the client keeps its own drawing |
| a skill used from the bar | - | refused, because the held bar is the empty load bar (`docs/port/28-skill-system.md` status) |

## 6. Disagreements

1. **The answer to a bar edit.** Retail, on Rurik's tapes: per-slot `0x00D9` (one for a set, two for a
   swap, source slot first), plus `0x0065` for a hero. Preforged and the aeratemark fork: the whole
   bar `0x00DA` with byte 0, after every edit, accepted or refused. Rurik on a refusal: the unchanged
   slots by `0x00D9` (its own choice; retail's refusal is not recorded).
2. **Where edits are allowed.** Preforged and the aeratemark fork: outpost (staging area) only; Py4GW
   refuses a template outside an outpost. Rurik: no check on bar edits, and refuses only the secondary
   change in an explorable.
3. **What is checked.** Rurik: slot range and library (own skills plus account unlocks), citing the
   client's own `GmSkSlot` assert. Preforged: character-learned (not account), copies, profession,
   campaign, one elite, three PvE-only. The aeratemark fork: learned, profession, elite, PvE-only.
4. **The second array of `0x00DA`.** `pvp_masks` sent as zeros (OpenTyria, Headquarter, GWLP:R,
   ASURA, this tree); copy index (Preforged, the aeratemark fork, Rurik's reading of the client). The
   recording's `0xFFFFFFFF` beside a PvP-substituted skill fits neither plainly.
5. **The trailing byte.** 1 at every load everywhere; 0 in an edit's answer (Preforged "create",
   aeratemark). No recording has a mid-session `0x00DA`.
6. **One bitmap or two.** OpenTyria sends the same bitmap in `0x001D` and `0x00DB`; Preservation sends
   all bits in `0x001D` and nothing in `0x00DB`; Rurik, Preforged and the recordings: two different
   sets.
7. **`0x00DC` / `0x00DD` names.** This tree's table: `0x00DC` "SKILL_WINDOW_COUNT", `0x00DD` unnamed.
   Py4GW: `SKILL_UPDATE_SKILL_COUNT_1` (after map load) / `_2` (initial load). Rurik: `0x00DC`
   `SKILL_SET_COPIES`. Preforged (one lower): new learning with the new-skill UI / silent count. The
   recordings agree with the second reading for `0x00DD` (sent at load).
8. **`0x001D` frequency.** This tree and ASURA send it on every load; retail once.
9. **Secondary change.** Retail (Rurik, n=1, from no secondary): `0x00B7 -> 0x00A6 -> 0x00DB`, no bar
   message. Whether the old secondary's skills leave the bar, and by which message, is unrecorded;
   Rurik's `0x00D9 [agent, slot, 0, 0]` is its reconstruction.

## 7. Open points, with the steps to record each on the live game

Each needs a retail capture with the sniffer (`tools/client/sniff-capture.py`, current version, both
directions).

1. **A bar edit by the player.** In an outpost, open the Skills window (K); drag a skill from the list
   into an empty bar slot; drag a different skill onto an occupied slot; drag a bar skill out of the bar
   to clear it; drag one bar skill onto another; drag a bar skill into an empty slot. Shows `0x805C` (set
   and clear), `0x805E`, `0x805F` and each answer for the player's own bar.
2. **A refused edit.** Same window: try to place a second elite while one is on the bar; try to place a
   skill of a profession the character does not have (from a template, item 3). Shows whether retail
   refuses on the server and with what.
3. **A template load.** In an outpost, save the current bar as a template, change two slots and the
   attributes, then load the template from the K window; then load a template whose secondary differs
   from the current one. Shows `0x8041`, `0x8010`, `0x805D` order and the answers (whole bar or per slot).
4. **An edit in an explorable.** Leave town, open K, try to drag a skill to the bar. Shows whether the
   client sends anything at all there.
5. **A secondary change with skills of the old secondary on the bar.** In an outpost, with two
   secondary-profession skills on the bar and ranks in its attributes, pick another secondary from the K
   window. Shows the refund, the order and whether the old skills leave the bar by `0x00D9`.
6. **Buying a skill from a trainer.** Talk to a skill trainer in an outpost, open its skill list, buy one
   skill the character does not have; then buy a skill already unlocked on the account by another
   character, and one that is not. Shows `0x803B [0x0A000000 | skill]`, the trainer list (`0x00E0`,
   `0x00E1`), and the answer (`0x00DC`, `0x001C`, the gold message).
7. **Unlocking at the Priest of Balthazar.** In a PvP outpost, unlock one skill with Balthazar faction.
   Shows `0x803B [0x10000000 | id]` and the answer (`0x001C`? `0x001D`? the faction change).
8. **A tome.** Use a skill tome from the inventory and pick a skill. Shows `0x0154`, the window list,
   `0x806D`'s two fields and the answer.
9. **A hero's bar.** In an outpost with a hero in the party: open the hero's panel, set a skill, swap two
   skills, suppress a slot (`0x8019`), load a template for the hero, change the hero's secondary; then
   travel so the hero block reloads. Confirms Rurik's `0x00D9` + `0x0065` and gives the hero load block in
   this tree's captures.
10. **A skill granted mid-map.** Hand in a quest whose reward is a skill (or capture an elite with
    Signet of Capture on a boss). Shows `0x00DC`, `0x00D9` into an empty slot, `0x001C`, and for a
    capture the window list.
11. **The `0x00DA` second array.** In a guild hall, load a bar holding a skill with a PvP version
    (e.g. 817), and one with two Signets of Capture; then travel to a PvE outpost. Shows when the server
    substitutes, what the second array holds for a substituted slot and for a second copy.
12. **A fresh session's `0x001D`.** Log in, enter a character, travel twice, switch character without
    logging out, enter again. Shows whether `0x001D` is once per connection, per character entry or per
    login.
