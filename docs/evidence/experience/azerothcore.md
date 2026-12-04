# Experience in AzerothCore

A survey of how AzerothCore implements experience, read from
`C:\Users\Apo\Documents\GitHub\WowWarband` (mod-playerbots/azerothcore-wotlk at `30a36ec4d`).
Paths are relative to that tree. Facts only; every claim cites `path:line`.

## 1. Formulas (`Acore::XP`)

The namespace is declared in `src/server/game/Miscellaneous/Formulas.h:44-152`; `BaseGain` and `Gain`
are defined in `src/server/game/Miscellaneous/Formulas.cpp:27-136`. Unit tests with expected values:
`src/test/server/game/Miscellaneous/FormulasTest.cpp:37-100`.

### GetGrayLevel(pl_level) - `Formulas.h:46-61`

The highest victim level that is "gray" (gives no XP) for a player of `pl_level`:

- `pl_level <= 5` -> 0
- `pl_level <= 39` -> `pl_level - 5 - pl_level / 10`
- `pl_level <= 59` -> `pl_level - 1 - pl_level / 5`
- otherwise -> `pl_level - 9`

Tested: 5->0, 6->1, 39->31, 40->31, 59->47, 60->51, 80->71 (`FormulasTest.cpp:39-46`). The script hook
`OnGrayLevelCalculation` is commented out (`Formulas.h:59`).

### GetColorCode(pl_level, mob_level) - `Formulas.h:63-80`

Returns `XPColorChar` (`src/server/shared/SharedDefines.h:3832-3839`: XP_RED, XP_ORANGE, XP_YELLOW,
XP_GREEN, XP_GRAY):

- `mob_level >= pl_level + 5` -> RED
- `mob_level >= pl_level + 3` -> ORANGE
- `mob_level >= pl_level - 2` -> YELLOW
- `mob_level > GetGrayLevel(pl_level)` -> GREEN
- else GRAY

### GetZeroDifference(pl_level) - `Formulas.h:82-113`

Step table: <8 -> 5; <10 -> 6; <12 -> 7; <16 -> 8; <20 -> 9; <30 -> 11; <40 -> 12; <45 -> 13; <50 -> 14;
<55 -> 15; <60 -> 16; else 17.

### BaseGain(pl_level, mob_level, content) - `Formulas.cpp:27-71`

- `nBaseExp` by content level: CONTENT_1_60 -> 45, CONTENT_61_70 -> 235, CONTENT_71_80 -> 580; unknown
  logs an error and uses 45 (`Formulas.cpp:32-47`).
- Victim at or above the player: `nLevelDiff = min(mob - pl, 4)`;
  `baseGain = ((pl*5 + nBaseExp) * (20 + nLevelDiff) / 10 + 1) / 2` (`Formulas.cpp:49-56`).
- Victim below the player and above gray: `ZD = GetZeroDifference(pl)`;
  `baseGain = (pl*5 + nBaseExp) * (ZD + mob - pl) / ZD` (`Formulas.cpp:57-64`).
- Victim gray: 0 (`Formulas.cpp:65-66`).
- Tested: (60,60,1_60)=345, (50,60,1_60)=354, (65,66,61_70)=588, (79,78,71_80)=917, (60,40)=0
  (`FormulasTest.cpp:93-97`).
- The content level comes from `GetContentLevelsForMapAndZone(mapId, zoneId)`
  (`src/server/game/DataStores/DBCStores.cpp:726-745`): map ids < 2 -> 1_60, otherwise by the map's
  expansion (0 -> 1_60, 1 -> 61_70, 2 -> 71_80). Enum `ContentLevels` in
  `src/server/game/DataStores/DBCStores.h:40`.

### Gain(player, unit, isBattleGround) - `Formulas.cpp:73-136`

- No XP if the victim is a creature that is a totem, a pet, a critter, or has
  `CREATURE_FLAG_EXTRA_NO_XP` (`Formulas.cpp:78-79`).
- Player level passes through hook `OnPlayerBeforeGetLevelForXPGain` (`Formulas.cpp:83-84`), then
  `gain = BaseGain(playerLevel, victimLevel, contentLevel)` (`Formulas.cpp:85`).
- `xpMod` starts at 1.0 (`Formulas.cpp:81`); elite victim -> `*= 2.0` (`Formulas.cpp:89-90`); then
  `*= creature_template.ModExperience` (`Formulas.cpp:93`; column `ExperienceModifier`,
  `data/sql/base/db_world/creature_template.sql:71`, loaded at
  `src/server/game/Globals/ObjectMgr.cpp:689`).
- Battleground: `*= Rate.XP.BattlegroundKill<AV|WSG|AB|EOTS|SOTA|IC>` by the player's map
  (`Formulas.cpp:96-119`); otherwise `*= Rate.XP.Kill` (`Formulas.cpp:120-123`).
- If players did not meet the damage requirement and were credited anyway:
  `*= 1 - 2 * playerDamageReq / maxHealth` (`Formulas.cpp:125-129`).
- `gain = uint32(gain * xpMod)` (`Formulas.cpp:131`). `OnGainCalculation` hook call is commented out
  (`Formulas.cpp:134`).
- Rested XP is NOT applied here; it is applied in `Player::GiveXP` (section 3).

### xp_in_group_rate(count, isRaid) - `Formulas.h:119-151`

Raid -> 1.0 (FIXME, `Formulas.h:123-127`). Otherwise by count of members: 0,1,2 -> 1.0; 3 -> 1.166;
4 -> 1.3; 5 and more -> 1.4 (`Formulas.h:130-146`).

### Relation to `player_xp_for_level`

The formulas never read `player_xp_for_level`; the level table is only the per-level threshold read
by `GiveXP`/`GiveLevel` through `PLAYER_NEXT_LEVEL_XP` (section 2, 3). The only other formula that
reads a level-indexed table is exploration via `exploration_basexp` (section 5).

## 2. The level table and per-level stats

### player_xp_for_level

- Schema: `data/sql/base/db_world/player_xp_for_level.sql:23-27` - `Level tinyint unsigned` (PK),
  `Experience int unsigned`. Rows `(1,400)` (`:37`) ... `(79,1670800)` (`:115`): the row for level N is
  the XP needed to go from N to N+1.
- Loaded inside `ObjectMgr::LoadPlayerInfo()` (`src/server/game/Globals/ObjectMgr.cpp:4346`), block
  "Loading Player Create XP Data" (`ObjectMgr.cpp:4918-4974`):
  - `_playerXPperLevel` resized to `MaxPlayerLevel`, zeroed (`:4923-4925`).
  - `SELECT Level, Experience FROM player_xp_for_level` (`:4928`); empty table -> `exit(1)` (`:4930-4935`).
  - Rows with `Level >= MaxPlayerLevel` ignored (error if > STRONG_MAX_LEVEL) (`:4946-4956`).
  - Gaps filled with previous level + 100, logged as error (`:4963-4970`).
- Container: `PlayerXPperLevel _playerXPperLevel` (`src/server/game/Globals/ObjectMgr.h:1637`).
- Accessor: `ObjectMgr::GetXPForLevel(level)` returns `_playerXPperLevel[level]` or 0 when out of
  range (`ObjectMgr.cpp:8065-8070`; declared `ObjectMgr.h:1125`).
- Startup order: `World.cpp:700-701` calls `LoadPlayerInfo()`, then `World.cpp:703-704`
  `LoadExplorationBaseXP()` (`src/server/game/World/World.cpp`).
- Player reads it only by writing it into `PLAYER_NEXT_LEVEL_XP`: in `InitStatsForLevel`
  (`src/server/game/Entities/Player/Player.cpp:2634`) and in `GiveLevel` (`Player.cpp:2523`); `GiveXP`
  then reads `GetUInt32Value(PLAYER_NEXT_LEVEL_XP)` (`Player.cpp:2468`, `:2479`). Pets read it scaled
  by `Rate.Pet.LevelXP` (`src/server/game/Entities/Pet/Pet.cpp:956`, `:1027`, `:1182`).

### Per-level stat tables

- `player_race_stats` (`data/sql/base/db_world/player_race_stats.sql:23-31`: Race, Strength, Agility,
  Stamina, Intellect, Spirit) - loaded `ObjectMgr.cpp:4765-4788` as per-race modifiers.
- `player_class_stats` (`data/sql/base/db_world/player_class_stats.sql:23-34`: Class, Level, BaseHP,
  BaseMana, Strength, Agility, Stamina, Intellect, Spirit; PK Class+Level) - loaded
  `ObjectMgr.cpp:4791-4850`: empty -> `exit(1)` (`:4793-4797`); levels above MaxPlayerLevel ignored
  (`:4812-4821`); stats per race = class stat + race modifier into `PlayerLevelInfo.stats`
  (`:4823-4834`); BaseHP/BaseMana into `PlayerClassLevelInfo` (`:4836-4847`). Missing starting-level data
  is fatal, gaps copy the previous level (`:4852-4912`).
- Readers: `ObjectMgr::GetPlayerClassLevelInfo(class, level)` (`ObjectMgr.cpp:4977-4988`, clamps to
  MaxPlayerLevel) and `ObjectMgr::GetPlayerLevelInfo(race, class, level)` (`ObjectMgr.cpp:4990-5003`,
  above MaxPlayerLevel calls `BuildPlayerLevelInfo`, `:5005`).

### InitStatsForLevel(reapplyMods) - `Player.cpp:2620` onward

Reads class and level info (`:2625-2629`); `PLAYER_FIELD_MAX_LEVEL` = MaxPlayerLevel after hook
`OnPlayerSetMaxLevel` (`:2631-2633`); `PLAYER_NEXT_LEVEL_XP = GetXPForLevel(level)` (`:2634`); then
resets aura state, skills, cast speed, scale, create/current stats, create health/mana, armor, ratings,
damage, attack power, crit, etc. (`:2636-2714` and following). Called on load
(`src/server/game/Entities/Player/PlayerStorage.cpp:5507`) before rest bonus is restored (`:5517-5518`).

### SMSG_LEVELUP_INFO

Opcode 0x1D4 (`src/server/game/Server/Protocol/Opcodes.h:498`, `Opcodes.cpp:599`). Class
`WorldPackets::Misc::LevelUpInfo` (`src/server/game/Server/Packets/MiscPackets.h:44-55`, size hint 56).
Write order (`src/server/game/Server/Packets/MiscPackets.cpp:34-46`): uint32 Level, uint32 HealthDelta,
uint32 PowerDelta[MAX_POWERS], uint32 StatDelta[MAX_STATS]. Filled in `GiveLevel`
(`Player.cpp:2505-2521`): HealthDelta = new basehealth - current create health; PowerDelta[0] = new
basemana - create mana, others 0; StatDelta[i] = new stat - create stat.

## 3. Granting XP

### Player::GiveXP(xp, victim, group_rate, isLFGReward) - `Player.cpp:2411-2483`

In order:

1. `xp < 1` -> return (`:2413-2414`).
2. Dead, not in a battleground and not an LFG reward -> return (`:2416-2417`).
3. Flag `PLAYER_FLAGS_NO_XP_GAIN` (0x02000000, `Player.h:484`) or `PLAYER_FLAGS_NO_PLAY_TIME` -> return
   (`:2419-2420`).
4. Victim is a creature with no loot recipient -> return (`:2422-2423`).
5. Level through hook `OnPlayerBeforeGetLevelForXPGain` (`:2425-2426`).
6. Zone favour bonus: +5% in five Hellfire areas with aura 32096 or 32098 (`:2428-2435`).
7. `maxLevel = MaxPlayerLevel`, lowered to `Trial.LevelCap` for trial accounts (`:2438-2443`);
   `level >= maxLevel` -> return (`:2445-2446`).
8. `PLAYER_FLAGS_PARTIAL_PLAY_TIME` -> `xp = max(1, xp/2)` (`:2448-2449`).
9. Bonus: Recruit-a-Friend -> `bonus_xp = 2*xp`; otherwise, only for kills (victim set),
   `bonus_xp = GetXPRestBonus(xp)` (`:2451-2458`).
10. `xp < 1` re-check (`:2462-2463`).
11. `SendLogXPGain(xp, victim, bonus_xp, recruitAFriend, group_rate)` - packet sent BEFORE the fields
    change (`:2465`).
12. `newXP = PLAYER_XP + xp + bonus_xp` (`:2467-2469`).
13. Loop while `newXP >= nextLvlXP && level < maxLevel`: subtract `nextLvlXP`, `GiveLevel(level+1)`,
    re-read level and `PLAYER_NEXT_LEVEL_XP` (`:2471-2480`).
14. `SetUInt32Value(PLAYER_XP, newXP)` (`:2482`).

### Rested bonus

- `GetXPRestBonus(xp)`: bonus = min(rest pool, xp), pool reduced by it (`Player.cpp:9119-9130`), so the
  maximum is 200% of the base XP.
- `SetRestBonus(v)`: 0 at MaxPlayerLevel, floor 0, cap `PLAYER_NEXT_LEVEL_XP * Rate.Rest.MaxBonus / 2`;
  sets rest state byte in `PLAYER_BYTES_2` and `PLAYER_REST_STATE_EXPERIENCE` (`Player.cpp:10392-10424`).
- In-game accrual while `PLAYER_FLAGS_RESTING`, every >= 10 s:
  `+= timeDiff * (NEXT_LEVEL_XP / 72000) * 0.125 * Rate.Rest.InGame`
  (`src/server/game/Entities/Player/PlayerUpdates.cpp:243-262`).
- Offline accrual at load: bubble 0.125 * `Rate.Rest.Offline.InTavernOrCity` or 0.031 *
  `Rate.Rest.Offline.InWilderness`; `+= time_diff * (NEXT_LEVEL_XP / 144000) * bubble`
  (`PlayerStorage.cpp:5520-5532`).

### SMSG_LOG_XPGAIN

Opcode 0x1D0 (`Opcodes.h:494`, `Opcodes.cpp:595`). Built in `Player::SendLogXPGain`
(`Player.cpp:2392-2409`):

- ObjectGuid victim guid (empty if no victim)
- uint32 GivenXP + BonusXP
- uint8 type: 0 = kill, 1 = non-kill
- if victim: uint32 GivenXP (without bonus); float 1.0 (group bonus; `group_rate` is unused, comment
  `:2403`)
- uint8 recruitAFriend flag

### Player::GiveLevel(level) - `Player.cpp:2487-2593`

Same level -> return (`:2489-2491`); hook `OnPlayerCanGiveLevel` may refuse (`:2493-2494`); guild
member data level updated (`:2496-2497`); read level and class info (`:2499-2503`); send
SMSG_LEVELUP_INFO (`:2505-2521`); `PLAYER_NEXT_LEVEL_XP = GetXPForLevel(level)` (`:2523`); reset level
played time (`:2526`); remove level-scaled item mods (`:2528`); `SetLevel(level)` (`:2530`); skills
for level (`:2532`); create stats, create health/mana (`:2535-2539`); talents, taxi nodes, glyphs
(`:2541-2543`); `UpdateAllStats()` (`:2545`); optional max weapon skill (`AlwaysMaxWeaponSkill`,
`:2547-2548`); reapply item mods (`:2550`); if alive, full health and mana/energy, clamp rage, zero
focus/happiness (`:2552-2562`); pet level sync (`:2565-2566`); level mail reward
(`GetMailLevelReward`, hook `OnPlayerCanGiveMailRewardAtGiveLevel`, `:2568-2575`); achievement
REACH_LEVEL (`:2577`); RaF grantable levels (`:2580-2588`); `SendQuestGiverStatusMultiple()` (`:2590`);
hook `OnPlayerLevelChanged(this, oldLevel)` (`:2592`).

## 4. Kill XP: KillRewarder

Files: `src/server/game/Entities/Player/KillRewarder.h:27-62`, `KillRewarder.cpp:18-325`. The
algorithm is documented in the comment at `KillRewarder.cpp:28-67`.

- Entry: `Player::RewardPlayerAndGroupAtKill(victim, isBG)` constructs and runs
  `KillRewarder(this, victim, isBG).Reward()` (`Player.cpp:13059-13062`).
- Constructor: `_isPvP` if the victim is a player, or owned by a player and not a vehicle
  (`KillRewarder.cpp:68-79`); calls `_InitGroupData()` (`:81`).
- `_InitGroupData()` (`:84-123`): for each group member that is the killer or
  `IsAtGroupRewardDistance(victim)`: level via `_GetPlayerLevel` (hook-adjusted, `:282-287`); if alive:
  `_count++`, `_aliveSumLevel += lvl`, `_maxLevel = max`, and `_maxNotGrayMember` = the highest-level
  alive member for whom the victim is above gray (`:94-113`); `_sumLevel += lvl` for all (`:115`).
  `_isFullXP = _maxNotGrayMember && _maxLevel == _maxNotGrayMemberLevel` (`:119`). No group ->
  `_count = 1` (`:121-122`).
- `IsAtGroupRewardDistance(source)` (`Player.cpp:13094-13113`): uses the corpse position if dead and a
  corpse exists; must be in the same map; in a dungeon always true; otherwise distance <=
  `MaxGroupXPDistance` (default 74).
- `_InitXP(player)` (`KillRewarder.cpp:125-140`): XP only if battleground, or not PvP and the killer is
  not on a vehicle; `_xp = Acore::XP::Gain(player, victim, isBG)`; outside battlegrounds, creatures with
  `ModHealth` between 0 and 0.75 scale `_xp *= ModHealth`.
- `Reward()` (`:289-314`): grouped -> `_RewardGroup()`; solo -> `_InitXP(killer)` and, if the killer is
  in the victim's map, `_RewardPlayer(killer, false)`; then dungeon-boss encounter credit (`:310-313`).
- `_RewardGroup()` (`:243-280`): needs `_maxLevel`; `_InitXP(_maxNotGrayMember)` (XP based on the
  highest non-gray member, `:247-250`); outside battlegrounds `_groupRate = xp_in_group_rate(_count,
  isRaid)` where isRaid = raid map and raid group (`:257-262`); then `_RewardPlayer(member, isDungeon)`
  for every member (alive or dead) that is the killer or at reward distance (`:265-277`).
- `_RewardPlayer(player, isDungeon)` (`:210-241`): outside BG, honor (`_RewardHonor`, alive only,
  `:142-147`) and player-kill credit; if not PvP or BG: `xpRate = grouped ? _groupRate * playerLevel /
  _aliveSumLevel : 1.0` (`:226`), hook `OnPlayerRewardKillRewarder` may change it (`:227`), then
  `_RewardXP` if `_xp` (`:229-233`); outside BG, reputation and kill credit (`:234-239`).
- `_RewardXP(player, rate)` (`:149-190`):
  - Grouped: XP only if `_maxNotGrayMember` exists, the player is alive and the player's level <=
    `_maxNotGrayMemberLevel`; then `xp * rate` if `_isFullXP`, else `xp * rate / 2 + 1`; otherwise 0
    (`:152-164`).
  - Out-levelled helper: if the creature's highest player attacker level is above the reference level
    (`_maxLevel` grouped, own level solo) and the victim is gray for that attacker, `xp = xp/2 + 1`
    (`:169-176`).
  - `xp *= GetTotalAuraMultiplier(SPELL_AURA_MOD_XP_PCT)` (`:181`).
  - Hook `OnPlayerGiveXP(player, xp, victim, XPSOURCE_KILL)` (`:184`), then
    `player->GiveXP(xp, victim, _groupRate)` (`:185`).
  - Hunter pet: `pet->GivePetXP(grouped ? xp/2 : xp)` (`:186-188`). `Pet::GivePetXP`
    (`Pet.cpp:909-946`): hunter pets only, `*= Rate.XP.Pet`, capped at min(MaxPlayerLevel, owner level),
    same subtract-and-level loop on `UNIT_FIELD_PETEXPERIENCE`/`UNIT_FIELD_PETNEXTLEVELEXP`;
    `GivePetLevel` sets next-level XP = `GetXPForLevel(level) * Rate.Pet.LevelXP` (`Pet.cpp:948-962`).

## 5. Other XP sources and hooks

### Quest XP

- `Quest::XPValue(playerLevel)` (`src/server/game/Quests/QuestDef.cpp:199-237`): quest level = player
  level if `Level == -1`; look up `sQuestXPStore` (QuestXP.dbc, `DBCStores.cpp:138`, `:350`; struct
  `QuestXPEntry { id; Exp[10]; }`, `src/server/shared/DataStores/DBCStructure.h:1487-1491`; format
  `DBCfmt.h:95`; SQL override table `questxp_dbc`, `data/sql/base/db_world/questxp_dbc.sql:23-36`);
  `diffFactor = clamp(2*(questLevel - playerLevel) + 20, 1, 10)`;
  `xp = diffFactor * Exp[RewardXPDifficulty] / 10`; rounded: <=100 to 5, <=500 to 10, <=1000 to 25,
  else to 50.
- `Player::CalculateQuestRewardXP` (`src/server/game/Entities/Player/PlayerQuest.cpp:1485-1497`): level
  via hook, `XPValue(level) * GetQuestRate(isDF)`, `*= SPELL_AURA_MOD_XP_QUEST_PCT`.
  `GetQuestRate` = `Rate.XP.Quest` or `Rate.XP.Quest.DF`, then hook `OnPlayerGetQuestRate`
  (`Player.cpp:16643-16650`).
- `Player::RewardQuest` (`PlayerQuest.cpp:677`): XP 0 for already-rewarded non-repeating-period quests
  (`:761-764`); hook `OnPlayerQuestComputeXP` (`:766`); at MaxPlayerLevel or if
  `OnPlayerShouldBeRewardedWithMoneyInsteadOfExp`, money via `GetRewMoneyMaxLevel` (XP * 6 copper,
  `QuestDef.cpp:258-268`) instead (`:768-771`); else hook `OnPlayerGiveXP(..., XPSOURCE_QUEST or
  XPSOURCE_QUEST_DF)` and `GiveXP(XP, nullptr, 1.0, isLFGReward)` (`:772-776`). The XP is shown in
  SMSG_QUESTGIVER_QUEST_COMPLETE `Experience` unless max level (`PlayerQuest.cpp:2441-2465`).

### Exploration XP - `Player::CheckAreaExploreAndOutdoor()` (`Player.cpp:5901-6017`)

Called from the player update (`PlayerUpdates.cpp:1203`). Alive, not in flight (`:5903-5907`); hook
`OnPlayerCanAreaExploreAndOutdoor` (`:5948-5949`); area's `exploreFlag` bit in
`PLAYER_EXPLORED_ZONES_1 + offset` (`:5961-5970`); if newly set: field written, achievement criterion
(`:5972-5976`); if `area_level > 0`: at MaxPlayerLevel sends exploration with 0 XP (`:5983-5986`);
otherwise `diff = playerLevel - area_level`; `diff < -5` -> `GetBaseXP(playerLevel+5)`; `diff > 5` ->
`GetBaseXP(area_level) * clamp(100 - (diff-5)*5, 0, 100) / 100`; else `GetBaseXP(area_level)`; each
`* Rate.XP.Explore` (`:5989-6008`); hook `OnPlayerGiveXP(..., XPSOURCE_EXPLORE)`, `GiveXP(XP, nullptr)`,
`SendExplorationExperience(areaId, XP)` (`:6010-6012`).

- `exploration_basexp` (`data/sql/base/db_world/exploration_basexp.sql:23-27`: level PK, basexp),
  loaded by `ObjectMgr::LoadExplorationBaseXP` (`ObjectMgr.cpp:8032-8058`, empty table is a warning,
  not fatal), read by `GetBaseXP(level)` (`ObjectMgr.cpp:8060-8063`).
- SMSG_EXPLORATION_EXPERIENCE, opcode 0x1F8 (`Opcodes.h:534`): uint32 area, uint32 experience
  (`src/server/game/Entities/Player/PlayerMisc.cpp:161-167`).

### Battleground XP

- Kills: `Battleground::RewardXPAtKill` only if `Battleground.GiveXPForKills`, then
  `RewardPlayerAndGroupAtKill(victim, true)` (`src/server/game/Battlegrounds/Battleground.cpp:1895-1899`,
  called `:1799`).
- Objective honor: `xp = honor * (3 + level * 0.30) * Rate.XP.BattlegroundBonus`, hook
  `OnPlayerGiveXP(..., XPSOURCE_BATTLEGROUND)`, `GiveXP` (`Player.cpp:6408-6420`).

### Toggling XP

`npc_experience` sets/clears `PLAYER_FLAGS_NO_XP_GAIN` for `ToggleXP.Cost`
(`src/server/scripts/World/npcs_special.cpp:1970-2020`).

### Source enum and hooks

`enum PlayerXPSource` (`src/server/game/Entities/Player/Player.h:1005-1011`): KILL 0, QUEST 1,
QUEST_DF 2, EXPLORE 3, BATTLEGROUND 4.

PlayerScript hooks (virtuals in `src/server/game/Scripting/ScriptDefines/PlayerScript.h`, dispatch in
`PlayerScript.cpp`, declared in `src/server/game/Scripting/ScriptMgr.h`):

| hook | virtual | dispatch | called at |
|---|---|---|---|
| OnPlayerGiveXP(player, uint32& amount, victim, xpSource) | `PlayerScript.h:315` | `PlayerScript.cpp:145-147` | `KillRewarder.cpp:184`, `Player.cpp:6010`, `:6417`, `PlayerQuest.cpp:774` |
| OnPlayerBeforeGetLevelForXPGain(player, uint8& level) | `:892` | `:976-978` | `Formulas.cpp:84`, `KillRewarder.cpp:285`, `Player.cpp:2426`, `:5981`, `PlayerQuest.cpp:1488` |
| OnPlayerRewardKillRewarder(player, rewarder, isDungeon, float& rate) | `:548` | `:575-577` | `KillRewarder.cpp:227` |
| OnPlayerCanGiveLevel(player, newLevel) -> bool | `:849` | `:951-953` | `Player.cpp:2493` |
| OnPlayerLevelChanged(player, oldLevel) | `:286` | `:105-107` | `Player.cpp:2592` |
| OnPlayerSetMaxLevel(player, uint32& max) | `:511` | `:430-432` | `Player.cpp:2632` |
| OnPlayerQuestComputeXP(player, quest, uint32& xp) | `:486` | `:505-507` | `PlayerQuest.cpp:766` |
| OnPlayerGetQuestRate(player, float& rate) | `:629` | `:740-742` | `Player.cpp:16647` |
| OnPlayerShouldBeRewardedWithMoneyInsteadOfExp(player) -> bool | `:514` | `:440-442` | `PlayerQuest.cpp:768` |
| OnPlayerCanAreaExploreAndOutdoor(player) -> bool | `:587` | `:635-637` | `Player.cpp:5948` |

FormulaScript hooks (`src/server/game/Scripting/ScriptDefines/FormulaScript.h:59-65`, dispatch
`FormulaScript.cpp:42-57`): `OnBaseGainCalculation`, `OnGainCalculation`, `OnGroupRateCalculation`.
Their call sites in the formulas are commented out (`Formulas.cpp:69`, `:134`; `Formulas.h:149`).

## 6. Configuration

Read in `src/server/game/World/WorldConfig.cpp` (enum in `WorldConfig.h`), listed in
`src/server/apps/worldserver/worldserver.conf.dist`:

| setting | key | default | read | conf.dist | used |
|---|---|---|---|---|---|
| Rate.XP.Kill | RATE_XP_KILL | 1.0 | `WorldConfig.cpp:55` | `:2499` | `Formulas.cpp:122` |
| Rate.XP.BattlegroundKill{AV,WSG,AB,EOTS,SOTA,IC} | RATE_XP_BG_KILL_* | 1.0 | `:56-61` | `:2511-2516` | `Formulas.cpp:100-117` |
| Rate.XP.Quest | RATE_XP_QUEST | 1.0 | `:62` | `:2500` | `Player.cpp:16645` |
| Rate.XP.Quest.DF | RATE_XP_QUEST_DF | 1.0 | `:63` | `:2501` | `Player.cpp:16645` |
| Rate.XP.Explore | RATE_XP_EXPLORE | 1.0 | `:64` | `:2502` | `Player.cpp:5993-6007` |
| Rate.XP.Pet | RATE_XP_PET | 1.0 | `:65` | `:2503` | `Pet.cpp:914` |
| Rate.Pet.LevelXP | RATE_XP_PET_NEXT_LEVEL | 0.05 | `:66` | `:2531` | `Pet.cpp:956` |
| Rate.XP.BattlegroundBonus | RATE_XP_BATTLEGROUND_BONUS | 1.0 | `:67` | `:2523` | `Player.cpp:6416` |
| Rate.Rest.InGame | RATE_REST_INGAME | 1.0 | `:111` | `:2228` | `PlayerUpdates.cpp:253` |
| Rate.Rest.Offline.InTavernOrCity | RATE_REST_OFFLINE_IN_TAVERN_OR_CITY | 1.0 | `:112` | `:2229` | `PlayerStorage.cpp:5527` |
| Rate.Rest.Offline.InWilderness | RATE_REST_OFFLINE_IN_WILDERNESS | 1.0 | `:113` | `:2230` | `PlayerStorage.cpp:5528` |
| Rate.Rest.MaxBonus | RATE_REST_MAX_BONUS | 1.5 | `:114` | `:2231` | `Player.cpp:10402` |
| MaxGroupXPDistance | CONFIG_GROUP_XP_DISTANCE | 74.0 | `:185` | `:2485` | `Player.cpp:13112` |
| MaxPlayerLevel | CONFIG_MAX_PLAYER_LEVEL | DEFAULT_MAX_LEVEL, not reloadable, 1..MAX_LEVEL | `:240` | `:2127` (80) | `Player.cpp:2438`, `:2631`, `:5983`, `:10395`; `ObjectMgr.cpp:4813`, `:4923`, `:4946`; `PlayerQuest.cpp:768` |
| StartPlayerLevel | CONFIG_START_PLAYER_LEVEL | 1 | `:244` | `:2064` | `ObjectMgr.cpp:4879` |
| StartHeroicPlayerLevel | CONFIG_START_HEROIC_PLAYER_LEVEL | 55 | `:245` | `:2072` | `ObjectMgr.cpp:4879` |
| RecruitAFriend.MaxLevel | CONFIG_MAX_RECRUIT_A_FRIEND_BONUS_PLAYER_LEVEL | 60 | `:260` | `:4593` | `Player.cpp:2581` |
| Trial.LevelCap | CONFIG_TRIAL_LEVEL_CAP | 20 | `:361` | `:1714` | `Player.cpp:2441` |
| Battleground.GiveXPForKills | CONFIG_BG_XP_FOR_KILL | false | `:455` | `:3879` | `Battleground.cpp:1897` |
| AlwaysMaxWeaponSkill | CONFIG_ALWAYS_MAXSKILL | false | `:564` | - | `Player.cpp:2547` |
| ToggleXP.Cost | CONFIG_TOGGLE_XP_COST | 100000 | `:571` | `:2274` | `npcs_special.cpp:1977` |

Per-creature content, not configuration: `creature_template.ExperienceModifier` (section 1).

## 7. Update fields and how they reach the client

- `UNIT_FIELD_LEVEL = OBJECT_END + 0x0030`, PUBLIC (`src/server/game/Entities/Object/Updates/UpdateFields.h:114`).
- `PLAYER_XP = UNIT_END + 0x01E6`, PRIVATE (`UpdateFields.h:339`; flag `UpdateFieldFlags.cpp:798`).
- `PLAYER_NEXT_LEVEL_XP = UNIT_END + 0x01E7`, PRIVATE (`UpdateFields.h:340`; `UpdateFieldFlags.cpp:799`).
- `PLAYER_REST_STATE_EXPERIENCE = UNIT_END + 0x03FD`, PRIVATE (`UpdateFields.h:358`).
- `PLAYER_FIELD_MAX_LEVEL = UNIT_END + 0x046B`, PRIVATE (`UpdateFields.h:384`).
- `UNIT_FIELD_PETEXPERIENCE`, `UNIT_FIELD_PETNEXTLEVELEXP`, OWNER (`UpdateFields.h:134-135`).
- `Unit::SetLevel(lvl, showLevelChange)` writes `UNIT_FIELD_LEVEL`, may unset its change bit, flags a
  group update `GROUP_UPDATE_FLAG_LEVEL`, updates the character cache
  (`src/server/game/Entities/Unit/Unit.cpp:11935-11951`).
- `Object::SetUInt32Value` stores the value, sets the bit in `_changesMask`, and calls
  `AddToObjectUpdateIfNeeded` (`src/server/game/Entities/Object/Object.cpp:648-659`), which queues the
  object once on its map (`Object.cpp:522-529`, `WorldObject::AddToObjectUpdate` -> `Map::AddUpdateObject`,
  `Object.cpp:3127-3130`).
- At the end of `Map::Update` (`src/server/game/Maps/Map.cpp:508`), `Map::SendObjectUpdates`
  (`Map.cpp:1730-1756`) builds per-player update data; `Object::BuildValuesUpdate`
  (`Object.cpp:495-520`) writes only changed fields visible to the target (PRIVATE fields go to the
  owner only), and `UpdateData::BuildPacket` sends them as SMSG_UPDATE_OBJECT
  (`src/server/game/Entities/Object/Updates/UpdateData.cpp:48`, `:66`; opcode 0x0A9, `Opcodes.h:199`).
- Persistence: `characters.level`, `characters.xp`, `characters.rest_bonus`, `characters.restState`
  (`data/sql/base/db_characters/characters.sql:30-31`, `:39`, `:55`); read by `CHAR_SEL_CHARACTER`
  (`src/server/database/Database/Implementation/CharacterDatabase.cpp:69`) into `UNIT_FIELD_LEVEL` and
  `PLAYER_XP` (`PlayerStorage.cpp:5098-5099`); written by `CHAR_INS_CHARACTER`/`CHAR_UPD_CHARACTER`
  (`CharacterDatabase.cpp:338`, `:348`) from `GetLevel()` and `PLAYER_XP` (`Player.cpp:15153-15154`).

## 8. Order of operations, creature death to client

1. Damage reaches zero: `Unit::DealDamage` calls `Unit::Kill` (`Unit.cpp:1251`).
2. `Unit::Kill` (`Unit.cpp:13583`): reward allowed only if the creature took enough damage and loot
   reward is not disabled (`:13596-13602`); the rewarded player becomes the loot recipient or the first
   loot-recipient group member at loot distance (`:13605-13618`); player-owned pets give nothing
   (`:13621-13622`).
3. SMSG_PARTYKILLLOG to the group or the player; loot generated (`Unit.cpp:13626-13691`).
4. `player->RewardPlayerAndGroupAtKill(victim, false)` (`Unit.cpp:13693`) -> `KillRewarder(...).Reward()`
   (`Player.cpp:13059-13062`).
5. `_InitGroupData` (count, level sums, max non-gray member), then `_InitXP` ->
   `Acore::XP::Gain` -> `BaseGain` (section 1, 4).
6. Per eligible member `_RewardPlayer` -> honor, `_RewardXP`: group share, aura multiplier, hook
   `OnPlayerGiveXP`, `Player::GiveXP`, pet XP; then reputation and kill credit (section 4).
7. `Player::GiveXP`: checks, cap, rested bonus, SMSG_LOG_XPGAIN sent immediately
   (`Player.cpp:2465`), then the level loop.
8. Each level: `GiveLevel` sends SMSG_LEVELUP_INFO immediately (`Player.cpp:2521`), writes
   `PLAYER_NEXT_LEVEL_XP` and `UNIT_FIELD_LEVEL` and stats, ends with `OnPlayerLevelChanged`.
9. `PLAYER_XP` written last (`Player.cpp:2482`).
10. Changed fields are flushed to clients in SMSG_UPDATE_OBJECT at the end of the map update
    (`Map.cpp:508`, `:1730-1756`).
11. Dungeon-boss encounter credit after rewards (`KillRewarder.cpp:310-313`); KILL/KILLED procs after
    rewards (`Unit.cpp:13696-13708`).

## Shape for a port

All directories relative to `src/server/` unless noted.

- Formulas `Acore::XP::GetGrayLevel`, `GetColorCode`, `GetZeroDifference`, `BaseGain`, `Gain`,
  `xp_in_group_rate` - `game/Miscellaneous/` (`Formulas.h`, `Formulas.cpp`); `XPColorChar` -
  `shared/SharedDefines.h`; `ContentLevels`, `GetContentLevelsForMapAndZone` - `game/DataStores/`.
- `KillRewarder` - `game/Entities/Player/`.
- `Player::GiveXP`, `GiveLevel`, `InitStatsForLevel`, `SendLogXPGain`, `GetXPRestBonus`, `SetRestBonus`,
  `CheckAreaExploreAndOutdoor`, `IsAtGroupRewardDistance`, `RewardPlayerAndGroupAtKill`,
  `GetQuestRate` - `game/Entities/Player/Player.cpp`; `CalculateQuestRewardXP`, `RewardQuest`,
  `SendQuestReward` - `game/Entities/Player/PlayerQuest.cpp`; `SendExplorationExperience` -
  `game/Entities/Player/PlayerMisc.cpp`; rest accrual - `PlayerUpdates.cpp`, `PlayerStorage.cpp`;
  `PlayerXPSource` - `Player.h`.
- `Unit::Kill`, `Unit::SetLevel` - `game/Entities/Unit/`.
- `Pet::GivePetXP`, `GivePetLevel` - `game/Entities/Pet/`.
- `Quest::XPValue` - `game/Quests/`; `sQuestXPStore` - `game/DataStores/` (struct in
  `shared/DataStores/`).
- `ObjectMgr::LoadPlayerInfo` (class stats, race stats, XP per level), `LoadExplorationBaseXP`,
  `GetXPForLevel`, `GetBaseXP`, `GetPlayerLevelInfo`, `GetPlayerClassLevelInfo` - `game/Globals/`;
  called from `game/World/World.cpp`.
- Tables (world DB) `player_xp_for_level`, `player_class_stats`, `player_race_stats`,
  `exploration_basexp`, `questxp_dbc`, `creature_template.ExperienceModifier` -
  `data/sql/base/db_world/` (repo root). Character DB `characters.level/xp/rest_bonus/restState` -
  `data/sql/base/db_characters/`; statements in `database/Database/Implementation/CharacterDatabase.cpp`.
- Settings (`Rate.XP.*`, `Rate.Pet.LevelXP`, `Rate.Rest.*`, `MaxGroupXPDistance`, `MaxPlayerLevel`,
  `StartPlayerLevel`, `StartHeroicPlayerLevel`, `Trial.LevelCap`, `RecruitAFriend.MaxLevel`,
  `Battleground.GiveXPForKills`, `ToggleXP.Cost`) - read in `game/World/WorldConfig.cpp`, enum in
  `WorldConfig.h`, documented in `apps/worldserver/worldserver.conf.dist`.
- Hooks: PlayerScript (`OnPlayerGiveXP`, `OnPlayerBeforeGetLevelForXPGain`,
  `OnPlayerRewardKillRewarder`, `OnPlayerCanGiveLevel`, `OnPlayerLevelChanged`, `OnPlayerSetMaxLevel`,
  `OnPlayerQuestComputeXP`, `OnPlayerGetQuestRate`, `OnPlayerShouldBeRewardedWithMoneyInsteadOfExp`,
  `OnPlayerCanAreaExploreAndOutdoor`) and FormulaScript (`OnBaseGainCalculation`, `OnGainCalculation`,
  `OnGroupRateCalculation`) - `game/Scripting/ScriptDefines/`, declared in `game/Scripting/ScriptMgr.h`.
- Messages: SMSG_LOG_XPGAIN (0x1D0, built inline in `Player.cpp`), SMSG_LEVELUP_INFO (0x1D4,
  `game/Server/Packets/MiscPackets.{h,cpp}`), SMSG_EXPLORATION_EXPERIENCE (0x1F8, inline in
  `PlayerMisc.cpp`), SMSG_QUESTGIVER_QUEST_COMPLETE (Experience field, `game/Server/Packets/` Quest
  family), SMSG_UPDATE_OBJECT (0x0A9, `game/Entities/Object/Updates/UpdateData.cpp`); opcodes in
  `game/Server/Protocol/Opcodes.{h,cpp}`.
- Update fields `UNIT_FIELD_LEVEL`, `PLAYER_XP`, `PLAYER_NEXT_LEVEL_XP`, `PLAYER_REST_STATE_EXPERIENCE`,
  `PLAYER_FIELD_MAX_LEVEL`, `UNIT_FIELD_PETEXPERIENCE`, `UNIT_FIELD_PETNEXTLEVELEXP` -
  `game/Entities/Object/Updates/UpdateFields.h`, visibility in `UpdateFieldFlags.cpp`; flushed by
  `Map::SendObjectUpdates` in `game/Maps/`.
- Toggle-XP NPC `npc_experience` - `scripts/World/npcs_special.cpp`.
