# Levels, per-level stats and talents in AzerothCore

A survey of how AzerothCore implements a character's level, the stats a level gives, and talents, read
from `C:\Users\Apo\Documents\GitHub\WowWarband` (mod-playerbots/azerothcore-wotlk at `30a36ec4d`). Paths
are relative to that tree's `src/server/` unless they start with `data/`. Facts only; every claim cites
`path:line`.

Experience - the formulas, `player_xp_for_level`, `GiveXP`, the kill reward, rest, the XP settings and
the XP update fields - is the sibling survey `azerothcore.md` in this folder and is not repeated here.
Where this page needs one of those facts it points to the section there.

## 1. Level

### Unit::SetLevel - `game/Entities/Unit/Unit.cpp:11935-11951`

Writes `UNIT_FIELD_LEVEL` (`:11937`); with `showLevelChange == false` unsets the field's change bit so it
is not sent (`:11940-11941`); flags `GROUP_UPDATE_FLAG_LEVEL` when grouped (`:11944-11945`); updates the
character cache `sCharacterCache->UpdateCharacterLevel` (`:11947-11950`). It does nothing else: stats,
talents and health are the caller's job.

### Player::GiveLevel(level) - `game/Entities/Player/Player.cpp:2487-2593`

The full step list is in `azerothcore.md`, section 3 "Player::GiveLevel". The parts that concern this
page, in order:

1. Same level -> return (`:2489-2491`); hook `OnPlayerCanGiveLevel` may refuse (`:2493-2494`).
2. Read the new level's `PlayerLevelInfo` (stats) and `PlayerClassLevelInfo` (base health, base mana)
   (`:2499-2503`).
3. Build and send SMSG_LEVELUP_INFO with the deltas against the current create values (`:2505-2521`).
4. `SetLevel(level)` (`:2530`); `UpdateSkillsForLevel()` (`:2532`).
5. Write the new base values: `SetCreateStat` for each of the five stats (`:2535-2536`),
   `SetCreateHealth(basehealth)`, `SetCreateMana(basemana)` (`:2538-2539`).
6. `InitTalentForLevel()` (`:2541`), `InitTaxiNodesForLevel()`, `InitGlyphsForLevel()` (`:2542-2543`).
7. `UpdateAllStats()` (`:2545`) - recomputes the visible stats, max health and max powers from the new
   create values plus all modifiers (section 3).
8. Level-scaled item mods off before `SetLevel` and back on after (`:2528`, `:2550`).
9. If alive: full health, full mana and energy, rage clamped, focus and happiness 0 (`:2552-2562`).
10. Pet level sync, level mail, achievement, Recruit-a-Friend, quest-giver status (`:2565-2590`).
11. Hook `OnPlayerLevelChanged(this, oldLevel)` (`:2592`).

### Player::InitStatsForLevel(reapplyMods) - `game/Entities/Player/Player.cpp:2620-2786`

Resets every derived value to the level's base. In order:

1. If `reapplyMods`, `_RemoveAllStatBonuses()` first (`:2622-2623`) - only the `.reset stats` and
   `.reset level` commands pass `true` (comment `:2622`; callers `scripts/Commands/cs_reset.cpp:157`,
   `:222`).
2. Read class-level info and race-class-level info (`:2625-2629`).
3. `PLAYER_FIELD_MAX_LEVEL` = `MaxPlayerLevel` after hook `OnPlayerSetMaxLevel` (`:2631-2633`);
   `PLAYER_NEXT_LEVEL_XP` (`:2634`).
4. `UNIT_FIELD_AURASTATE` = 0 (`:2637`); `UpdateSkillsForLevel()` (`:2639`); cast speed 1.0 (`:2642`);
   scale 1.0 (`:2645`).
5. Create stats and current stats both set to the table values (`:2648-2652`).
6. `SetCreateHealth(basehealth)`, `SetCreateMana(basemana)` (`:2654-2657`).
7. Armor = create agility * 2 (`:2659`); `InitStatBuffMods()` zeroes `UNIT_FIELD_POSSTAT0..4` and
   `UNIT_FIELD_NEGSTAT0..4` (`:2661`; body `game/Entities/Unit/Unit.h:1077-1081`).
8. Zero combat ratings (`:2664-2665`), healing and spell damage done (`:2667-2673`), attack times 2000
   (`:2676-2678`), weapon damage (`:2680-2685`), attack power and its mods (`:2687-2692`), crit, spell
   crit, parry, block, dodge (`:2695-2708`).
9. Armor again, resistances 0 and their buff mods 0 (`:2711-2720`); target resistance, power cost
   modifiers, no-reagent fields (`:2722-2731`).
10. `InitDataForForm(reapplyMods)` (`:2733`).
11. Max power of each type = create power (`:2736-2737`); `SetMaxHealth(basehealth)` - "stamina bonus
    will applied later" (`:2739`).
12. Clear mount display, unit flags, immunities; set `UNIT_FLAG_PLAYER_CONTROLLED` and
    `UNIT_FLAG2_REGENERATE_POWER` (`:2742-2755`); clear AFK/DND/GM/ghost player flags, stand flags, FFA
    PvP (`:2758-2768`).
13. If `reapplyMods`, `_ApplyAllStatBonuses()` (`:2770-2771`), which ends in `UpdateAllStats()`
    (`game/Entities/Unit/StatSystem.cpp:1004-1014`).
14. Full health, full mana and energy, rage clamped, focus, happiness, runic power 0 (`:2774-2781`).
15. Pet level sync (`:2784-2785`).

Callers: character creation `Player::Create` (`Player.cpp:600`, followed by taxi, glyphs,
`InitTalentForLevel` at `:601-603`); login `PlayerStorage.cpp:5507`; `.reset level` and `.reset stats`.
`GiveLevel` does not call it.

### Per-level tables

This tree has no `player_levelstats` table. It has `player_class_stats` (stats, BaseHP, BaseMana per
class and level) and `player_race_stats` (stat modifiers per race); `data/sql/base/db_world/` lists both
(and `pet_levelstats`, `creature_classlevelstats` for other units). Schemas and the loader are in
`azerothcore.md`, section 2 "Per-level stat tables". In short:

- `ObjectMgr::LoadPlayerInfo()` (`game/Globals/ObjectMgr.cpp:4346`; declared `ObjectMgr.h:1095`),
  called at start-up from `game/World/World.cpp:701`.
- Race query `ObjectMgr.cpp:4765`; class query `ObjectMgr.cpp:4791`
  (`SELECT Class, Level, Strength, Agility, Stamina, Intellect, Spirit, BaseHP, BaseMana`).
- For each race with a `PlayerInfo`, `levelInfo[level-1].stats[i] = class stat + race modifier`
  (`ObjectMgr.cpp:4823-4832`); `PlayerClassInfo.levelInfo[level-1].basehealth/basemana` from BaseHP and
  BaseMana (`:4834-4847`). Arrays are sized `MaxPlayerLevel` (`:4828`, `:4840`).
- Structs: `PlayerClassLevelInfo { basehealth, basemana }` (`game/Entities/Player/Player.h:275-280`),
  `PlayerClassInfo { levelInfo* }` (`:282-287`), `PlayerLevelInfo { stats[MAX_STATS] }` (`:289-297`),
  `PlayerInfo { ..., levelInfo* }` (`:321-341`). Containers `_playerClassInfo[MAX_CLASSES]`,
  `_playerInfo[race][class]` (`ObjectMgr.h:1630`, `:1634`).
- `GetPlayerClassLevelInfo(class, level, out)` (`ObjectMgr.cpp:4977-4988`; `ObjectMgr.h:811`): level 0 or
  bad class -> out untouched; level above `MaxPlayerLevel` clamped to it.
- `GetPlayerLevelInfo(race, class, level, out)` (`ObjectMgr.cpp:4990-5003`; `ObjectMgr.h:815`): at or
  below `MaxPlayerLevel` reads the table; above it calls `BuildPlayerLevelInfo` (`:5005` onward;
  `ObjectMgr.h:1632`), which starts from the last table level and adds a hard-coded per-class stat step
  per level (`:5011-5049` and following).

### Stored and loaded

- `characters.level tinyint unsigned` (`data/sql/base/db_characters/characters.sql:30`),
  `characters.leveltime` (`:52`).
- Load: `CHAR_SEL_CHARACTER` selects `level` as column 6
  (`database/Database/Implementation/CharacterDatabase.cpp:69`); `Player::LoadFromDB` writes it straight
  into `UNIT_FIELD_LEVEL` (`game/Entities/Player/PlayerStorage.cpp:5098`), then later calls
  `InitStatsForLevel()` (`:5507`), and at the end `UpdateAllStats()` (`:5620`) before restoring saved
  health clamped to max (`:5623-5624`). Full load order for this subject in section 6.
- Save: `CHAR_INS_CHARACTER` / `CHAR_UPD_CHARACTER` (`CharacterDatabase.cpp:338`, `:348`); see
  `azerothcore.md` section 7.
- Offline level change: `CHAR_UPD_LEVEL` = `UPDATE characters SET level = ?, xp = 0 WHERE guid = ?`
  (`CharacterDatabase.cpp:378`).
- Start level at creation: `Player::Create` uses `StartPlayerLevel`, or `StartHeroicPlayerLevel` for a
  death knight (`Player.cpp:572-575`), raised to `StartGMLevel` for accounts with
  `RBAC_PERM_USE_START_GM_LEVEL` (`:577-580`).
- Level limits: `DEFAULT_MAX_LEVEL 80`, `MAX_LEVEL 100`, `STRONG_MAX_LEVEL 255`
  (`shared/DataStores/DBCEnums.h:35`, `:39`, `:43`).

### GM commands

`scripts/Commands/cs_character.cpp`:

- `.character level [player] #level` -> `HandleCharacterLevelCommand` (table `:74`, body `:439-460`):
  `newlevel < 1` fails (`:449-450`); above `DEFAULT_MAX_LEVEL` clamped (`:452-453`); then
  `HandleCharacterLevel`.
- `.levelup [player] #delta` -> `HandleLevelUpCommand` (table `:83`, body `:766-789`): new = old + delta,
  clamped to 1..`STRONG_MAX_LEVEL` (`:775-781`); then `HandleCharacterLevel`.
- `HandleCharacterLevel` (`:252-282`): online -> `GiveLevel(newLevel)`, `InitTalentForLevel()`,
  `PLAYER_XP = 0` (`:256-258`), and a message to the target (`:260-268`). Offline -> `CHAR_UPD_LEVEL`,
  offline achievement update, character cache (`:273-280`); "everything else will be updated at login"
  (`:272`).

`scripts/Commands/cs_reset.cpp`:

- `.reset level` (`:53`, `:135-172`): `SetLevel(start level)` (`:150-155`), `InitRunes`,
  `InitStatsForLevel(true)`, taxi, glyphs, `InitTalentForLevel()`, `PLAYER_XP = 0` (`:156-161`), level
  scaled item mods (`:154`, `:163`), pet sync, hook `OnPlayerLevelChanged` (`:169`).
- `.reset stats` (`:55`, `:209-228`): `InitRunes`, `InitStatsForLevel(true)`, taxi, glyphs,
  `InitTalentForLevel()` (`:221-225`).

## 2. Talents

### The client data: Talent.dbc and TalentTab.dbc

- `TalentEntry` (`shared/DataStores/DBCStructure.h:1958-1973`): `TalentID`, `TalentTab`, `Row`, `Col`,
  `RankID[MAX_TALENT_RANK]` (one spell id per rank), `DependsOn` (prerequisite talent),
  `DependsOnRank`, `addToSpellBook`. Format string `TalentEntryfmt` (`shared/DataStores/DBCfmt.h:121`).
- `TalentTabEntry` (`DBCStructure.h:1975-1986`): `TalentTabID`, `ClassMask`, `petTalentMask`, `tabpage`.
  Format `TalentTabEntryfmt` (`DBCfmt.h:122`).
- Limits: `MAX_TALENT_RANK 5`, `MAX_PET_TALENT_RANK 3`, `MAX_TALENT_TABS 3` (`DBCStructure.h:1954-1956`);
  `MAX_TALENT_SPECS 2`, `MAX_GLYPH_SLOT_INDEX 6` (`shared/SharedDefines.h:663-664`).
- Stores: `sTalentStore`, `sTalentTabStore` (`game/DataStores/DBCStores.cpp:171`, `:174`; extern
  `DBCStores.h:181-182`), loaded by `LOAD_DBC(..., "Talent.dbc", "talent_dbc")` and
  `"TalentTab.dbc", "talenttab_dbc"` (`DBCStores.cpp:376-377`). `LoadDBC` reads the file and then merges
  rows from the named world-DB table (`DBCStores.cpp:217-244`); the tables are
  `data/sql/base/db_world/talent_dbc.sql` and `talenttab_dbc.sql`. `LoadDBCStores` runs at start-up from
  `game/World/World.cpp:385`.
- Derived indexes built after loading (`DBCStores.cpp:501-538`):
  - `sTalentSpellPosMap`: spell id -> `TalentSpellPos { talent_id, rank }` for every rank of every
    talent (`:502-518`; struct `DBCStructure.h:2267-2276`); pet talent spells into `sPetTalentSpells`
    (`:512-515`).
  - `sTalentTabPages[class][tabpage] = talentTabId` (`:520-538`; storage `:177`).
- Lookups: `GetTalentSpellPos(spellId)` (`DBCStores.cpp:689-696`), `GetTalentSpellCost(spellId)` =
  `rank + 1` (`:698-704`), `GetTalentTabPages(cls)` (`:836-838`); declared `DBCStores.h:33-34`, `:57`.

A talent rank is a spell. Learning rank N of a talent means owning spell `RankID[N]`; the cost of
holding rank N is N+1 points (`GetTalentSpellCost`).

### Talent points per level - Player::CalculateTalentsPoints - `Player.cpp:13974-13997`

- `base_talent = level < 10 ? 0 : level - 9` (`:13976`) - one point per level from level 10.
- Death knight in Ebon Hold (`MAP_EBON_HOLD`): `level < 56 ? 0 : level - 55`, plus
  `m_questRewardTalentCount`, capped at `base_talent` (`:13979-13992`).
- Plus `m_extraBonusTalentCount` (`:13994`).
- Hook `OnPlayerCalculateTalentsPoints(this, points&)` (`:13995`).
- Result multiplied by `Rate.Talent` (`RATE_TALENT`) and truncated (`:13996`).

### Where talents live

- In memory: `PlayerTalentMap m_talents` (`Player.h:2875`), an `unordered_map<spellId, PlayerTalent*>`
  (`Player.h:193`). `PlayerTalent { State, specMask, talentID, inSpellBook, IsInSpec(spec) }`
  (`Player.h:135-142`). `State` is the save state shared with spells (`PLAYERSPELL_NEW`, `CHANGED`,
  `UNCHANGED`, `REMOVED`, `TEMPORARY`). `SPEC_MASK_ALL 255` (`Player.h:178`).
- Counters (`Player.h:2954-2958`): `m_resetTalentsCost`, `m_resetTalentsTime`, `m_usedTalentCount`,
  `m_questRewardTalentCount`, `m_extraBonusTalentCount`.
- Free points: `PLAYER_CHARACTER_POINTS1` (`game/Entities/Object/Updates/UpdateFields.h:342`, PRIVATE,
  `UpdateFieldFlags.cpp:1184`). Read by `GetFreeTalentPoints()` (`Player.h:1741`); written only by
  `SetFreeTalentPoints(points)` (`Player.cpp:3989-3993`), which calls hook
  `OnPlayerFreeTalentPointsChanged` first. `PLAYER_CHARACTER_POINTS2` (`UpdateFields.h:343`) is the free
  primary-profession count, not talents (`Player.h:1796-1797`). Free points are not stored: they are
  recomputed by `InitTalentForLevel` at load.
- Database: `character_talent (guid, spell, specMask)`, primary key `(guid, spell)`
  (`data/sql/base/db_characters/character_talent.sql:23-28`). Statements: `CHAR_SEL_CHARACTER_TALENTS`
  `SELECT spell, specMask ...` (`CharacterDatabase.cpp:107`), `CHAR_DEL_CHAR_TALENT` (`:507`),
  `CHAR_DEL_CHAR_TALENT_BY_SPELL` (`:551`), `CHAR_INS_CHAR_TALENT` (`:552`).
- Columns on `characters`: `resettalents_cost`, `resettalents_time` (`characters.sql:56-57`),
  `talentGroupsCount` default 1, `activeTalentGroup` default 0 (`:89-90`), `extraBonusTalentCount`
  (`:103`). Loaded at `PlayerStorage.cpp:5452-5453` (reset cost/time), `:5546-5547` (spec count, active
  spec), `:5578` (extra bonus).
- `_LoadTalents` (`Player.cpp:15460-15476`): for each row `addTalent(spell, specMask, 0)`.
- `_SaveTalents` (`Player.cpp:15478-15521`): skips TEMPORARY; REMOVED or CHANGED -> delete by spell;
  NEW or CHANGED -> insert; REMOVED entries erased, others set UNCHANGED. Called from the player save
  (`PlayerStorage.cpp:7277`).
- `m_questRewardTalentCount` is not a column: it is rebuilt from rewarded quests' `GetBonusTalents()`
  at load (`PlayerStorage.cpp:6507`) and on quest reward (`PlayerQuest.cpp:821-825`, which then calls
  `InitTalentForLevel`).
- `RewardExtraBonusTalentPoints(n)` adds to `m_extraBonusTalentCount` only (`Player.cpp:6276-6282`); the
  header says the caller then calls `InitTalentForLevel()` (`Player.h:2173`).

### addTalent / _removeTalent - `Player.cpp:3017-3132`

- `addTalent(spellId, addSpecMask, oldTalentRank)` (`:3017-3076`): validates spell, talent position and
  talent entry (`:3019-3029`); if an old rank is given, removes it from the spec, removes its auras and
  spells, and sends the unlearn packet for it (`:3032-3037`); if the spec mask includes the active spec,
  `_addTalentAurasAndSpells` (`:3040-3041`); then either creates a `PlayerTalent` (state NEW, or
  UNCHANGED while loading) and adds `(rank+1) - oldRank` to `m_usedTalentCount` when in the active spec
  (`:3047-3060`), or ORs in the spec mask and marks CHANGED (`:3063-3073`).
- `_removeTalent(spellId | itr, specMask)` (`:3078-3107`): clears the spec bits; with no spec left, a NEW
  entry is deleted and others marked REMOVED; otherwise CHANGED.
- `_removeTalentAurasAndSpells(spellId)` (`:3109-3132`): removes the owned aura, pet auras, triggered
  auras, and recursively the spells a learn-spell talent taught.
- `_addTalentAurasAndSpells(spellId)` (`:3134-3149`): a learn-spell talent adds its taught spells as
  temporary (not saved); a passive talent is cast on the player.

### InitTalentForLevel - `Player.cpp:2600-2618`

1. `points = CalculateTalentsPoints()` (`:2602`).
2. If `m_usedTalentCount > points`: `resetTalents(true)` unless the session has
   `RBAC_PERM_SKIP_CHECK_MORE_TALENTS_THAN_ALLOWED`, in which case free points = 0 (`:2605-2611`).
3. Else free points = `points - m_usedTalentCount` (`:2613-2614`).
4. If not loading, `SendTalentsInfoData(false)` (`:2616-2617`).

The hook `OnPlayerBeforeInitTalentForLevel(player, level&, points&)` is declared
(`game/Scripting/ScriptDefines/PlayerScript.h:507`, `ScriptMgr.h:386`) and dispatched
(`PlayerScript.cpp:495-497`), but nothing in `src/` or `modules/` calls `sScriptMgr->
OnPlayerBeforeInitTalentForLevel`: `InitTalentForLevel` does not reach it.

Callers of `InitTalentForLevel`: `Player::Create` (`Player.cpp:603`), `GiveLevel` (`:2541`),
`ActivateSpec` (`:15672`), load (`PlayerStorage.cpp:5581`), quest bonus talents (`PlayerQuest.cpp:824`),
`.character level` / `.levelup` (`cs_character.cpp:257`), `.reset level` (`cs_reset.cpp:160`),
`.reset stats` (`cs_reset.cpp:225`).

### Learning a talent

Client messages (`game/Server/Protocol/Opcodes.h`, handlers in `Opcodes.cpp`):

- `CMSG_LEARN_TALENT = 0x251` (`Opcodes.h:623`), `STATUS_LOGGEDIN`, `PROCESS_INPLACE`,
  `HandleLearnTalentOpcode` (`Opcodes.cpp:724`).
- `CMSG_LEARN_PREVIEW_TALENTS = 0x4C1` (`Opcodes.h:1247`), `HandleLearnPreviewTalents`
  (`Opcodes.cpp:1348`); pet variant `0x4C2` (`Opcodes.cpp:1349`).
- `CMSG_UNLEARN_TALENTS = 0x213` is `STATUS_NEVER` / `Handle_NULL` (`Opcodes.cpp:662`).

Handlers (`game/Handlers/SkillHandler.cpp`):

- `HandleLearnTalentOpcode` (`:25-32`): reads `uint32 talent_id, uint32 requested_rank`, calls
  `LearnTalent`, then always `SendTalentsInfoData(false)`.
- `HandleLearnPreviewTalents` (`:34-56`): reads `uint32 count`, then up to 150 pairs
  `uint32 talentId, uint32 talentRank`, `LearnTalent` each, then one `SendTalentsInfoData(false)`.

`Player::LearnTalent(talentId, talentRank, command)` (`Player.cpp:14304-14438`). `talentRank` is
0-based. Checks in order; any failure returns silently, with no error message:

1. Not a command: free points 0 -> stop (`:14311-14314`); `talentRank >= MAX_TALENT_RANK` -> stop
   (`:14316-14319`).
2. Talent entry exists (`:14322-14324`).
3. Hook `OnPlayerCanLearnTalent(this, talentInfo, talentRank)` may refuse (`:14326-14327`).
4. Tab entry exists (`:14329-14331`); tab's `ClassMask` includes the player's class (`:14334-14335`).
5. Current rank found by scanning `RankID[]` with `HasTalent(rankSpell, activeSpec)` (`:14338-14346`);
   already at or above the requested rank -> stop (`:14349-14350`).
6. Cost `talentRank - currentRank + 1`; not a command and free points below cost -> stop
   (`:14352-14360`).
7. Dependency: if `DependsOn > 0`, the player must hold the prerequisite at `DependsOnRank` or higher
   in the active spec (`:14363-14380`). This check applies to commands too.
8. Tier: not a command and `Row > 0`: points spent in this tab (sum of `rank+1` over active-spec,
   not-removed talents of the same `TalentTab`) must be at least `Row * MAX_TALENT_RANK`, i.e. 5 per row
   (`:14382-14401`).
9. `RankID[talentRank]` non-zero (`:14404-14406`) and spell info exists (`:14408-14410`).

Then the effects, in order:

10. `addToSpellBook` and the spell is neither passive nor learn-spell -> `learnSpell(spellId)`
    (`:14415-14420`); otherwise `SendLearnPacket(spellId, true)` = SMSG_LEARNED_SPELL (`:14422-14423`).
11. Additional talent spells the rank teaches -> `learnSpell` (`:14425-14428`).
12. `addTalent(spellId, activeSpecMask, currentRank)` - removes the old rank, adds auras, updates
    `m_usedTalentCount` (`:14430`).
13. Not a command: `SetFreeTalentPoints(free - cost)` (`:14432-14435`).
14. Hook `OnPlayerLearnTalents(this, talentId, talentRank, spellId)` (`:14437`).

The rank-up is persisted by the next player save (`_SaveTalents`), not at once.

`.learn all my talents` (`scripts/Commands/cs_learn.cpp:42`, `:161-208`) calls
`LearnTalent(id, maxRank, true)` for every class talent, then free points 0 and `SendTalentsInfoData`.
`.modify talentpoints #n` (`scripts/Commands/cs_modify.cpp:59`, `:338-363`) sets free points directly
and sends talent info.

### Resetting talents

Cost - `Player::resetTalentsCost()` (`Player.cpp:3861-3892`), in copper, by the last cost paid
(`m_resetTalentsCost`):

- last < 1 gold -> 1 gold; last < 5 gold -> 5 gold; last < 10 gold -> 10 gold (`:3864-3871`).
- Otherwise, whole months since the last reset (`m_resetTalentsTime`): if any, last - 5 gold per month,
  minimum 10 gold (`:3874-3881`); if none, last + 5 gold, maximum 50 gold (`:3884-3889`).

`Player::resetTalents(noResetCost)` (`Player.cpp:3894-3987`), in order:

1. Hook `OnPlayerTalentsReset(this, noResetCost)` - before anything (`:3896`).
2. Clear the `AT_LOGIN_RESET_TALENTS` flag (`:3899-3900`).
3. `points = CalculateTalentsPoints()` (`:3903`).
4. No points used -> return false (`:3906-3907`); else `m_usedTalentCount = 0` (`:3908`).
5. Unless `noResetCost` or `NoResetTalentsCost`: cost = `resetTalentsCost()`; not enough money ->
   `SendBuyError(BUY_ERR_NOT_ENOUGHT_MONEY)` and return false (`:3911-3920`). (`m_usedTalentCount` is
   already 0 at this point.)
6. `RemovePet(..., PET_SAVE_NOT_IN_SLOT, true)` (`:3922`).
7. For each active-spec talent: remove auras and spells; remove the spell-book spell if it was one,
   otherwise SMSG_REMOVED_SPELL; remove additional talent spells; `_removeTalent` (`:3925-3962`).
8. Titan Grip off, dual wield off if spell 674 is not known, unequip off-hand if needed (`:3965-3971`).
9. `SetFreeTalentPoints(points)` (`:3974`). No database save here (comment `:3973`).
10. Unless `noResetCost`: take the money, two achievement criteria, store `m_resetTalentsCost` and
    `m_resetTalentsTime` (`:3976-3984`).
11. Return true (`:3986`).

`resetTalents` does not send SMSG_TALENTS_INFO itself; every caller sends it after.

The trainer path:

- Gossip option `GOSSIP_OPTION_UNLEARNTALENTS` is shown only if `creature->CanResetTalents(player)`
  (`game/Entities/Player/PlayerGossip.cpp:96-99`): the creature has a trainer entry, the player is level
  10 or more and the trainer is valid for the player (`game/Entities/Creature/Creature.cpp:1301-1308`).
- Choosing it closes the gossip and calls `SendTalentWipeConfirm(npcGuid)` (`PlayerGossip.cpp:350-353`).
  The spell effect `SPELL_EFFECT_UNTRAIN_TALENTS` (73) does the same with the caster as the trainer
  (`game/Spells/SpellEffects.cpp:145`, `:2896-2910`).
- `SendTalentWipeConfirm` (`Player.cpp:9139-9146`) sends `MSG_TALENT_WIPE_CONFIRM` (0x2AA,
  `Opcodes.h:712`): `guid npc`, `uint32 cost` (0 if `NoResetTalentsCost`). The client shows the
  confirmation.
- The client answers with the same opcode; `HandleTalentWipeConfirmOpcode` (`SkillHandler.cpp:58-89`;
  `Opcodes.cpp:813`): read guid; NPC must be interactable with `UNIT_NPC_FLAG_TRAINER` (`:64-69`) and
  `CanResetTalents` (`:71-72`); feign death removed (`:75-76`); `resetTalents()` with cost. If it returns
  false (no talents, or no money) the server sends `MSG_TALENT_WIPE_CONFIRM` with `uint64 0, uint32 0`
  (`:78-85`). Otherwise `SendTalentsInfoData(false)` and the NPC casts spell 14867 "Untalent Visual
  Effect" on the player (`:87-88`).

Other resets:

- At login with `AT_LOGIN_RESET_TALENTS`: `resetTalents(true)`, `SendTalentsInfoData(false)`, and a
  notification (`game/Handlers/CharacterHandler.cpp:985-990`).
- `.reset talents` (`cs_reset.cpp:56`, `:230-269`): online -> `resetTalents(true)`, send, messages, pet
  talents reset; offline -> set `AT_LOGIN_RESET_TALENTS | AT_LOGIN_RESET_PET_TALENTS` (`:260-263`).
- `InitTalentForLevel` resets for free when used points exceed available (above).
- `SMSG_TALENTS_INVOLUNTARILY_RESET = 0x4FA` is declared with the comment `// uint8`
  (`Opcodes.h:1304`; `Opcodes.cpp:1405`) but nothing in this tree sends it.

### Sending talents - SMSG_TALENTS_INFO (0x4C0)

`Opcodes.h:1246`, `Opcodes.cpp:1347`. `Player::SendTalentsInfoData(pet)` (`Player.cpp:14876-14885`):
`uint8 isPet`, then the player or pet body.

Player body - `BuildPlayerTalentsInfoData` (`Player.cpp:14770-14802`):

```text
uint32 unspentTalentPoints       (PLAYER_CHARACTER_POINTS1)
uint8  specCount                 (m_specsCount, 1 or 2)
uint8  activeSpec                (m_activeSpec)
repeat specCount times:
  uint8  talentCount
  repeat talentCount times:
    uint32 talentId              (Talent.dbc id)
    uint8  rank                  (0-based, 0-4)
  uint8  glyphCount              (always MAX_GLYPH_SLOT_INDEX = 6)
  repeat 6 times:
    uint16 glyphId               (GlyphProperties.dbc)
```

Pet body - `BuildPetTalentsInfoData` (`Player.cpp:14804-14874`): `uint32 unspent`, `uint8 count`, then
`uint32 talentId, uint8 rank` pairs for the pet family's tab.

Senders: `SendInitialPacketsBeforeAddToMap` at login (`Player.cpp:11800`; called
`CharacterHandler.cpp:881`); `InitTalentForLevel` when not loading (`Player.cpp:2617`); the learn
handlers (`SkillHandler.cpp:31`, `:53`); the wipe handler (`:87`); `UpdateSpecCount`
(`PlayerUpdates.cpp:2299`); glyph apply (`SpellEffects.cpp:4600`); the GM commands above.

Inspect: `SMSG_INSPECT_TALENT = 0x3F4` (`Opcodes.h:1042`), built in `HandleInspectOpcode`
(`game/Handlers/MiscHandler.cpp:977-1015`): packed guid, then the same player body if `TalentsInspecting`
or the inspector is a GM, otherwise `uint32 0, uint8 0, uint8 0` (`:1004-1013`), then enchantment info.

Per-rank spell packets: `SendLearnPacket(spellId, true)` sends SMSG_LEARNED_SPELL (0x12B,
`Opcodes.h:329`) `uint32 spellId, uint16 0`; `false` sends SMSG_REMOVED_SPELL (0x203, `Opcodes.h:545`)
`uint32 spellId` (`Player.cpp:3151-3166`).

### Dual spec

- `m_specsCount` and `m_activeSpec`, stored in `talentGroupsCount` / `activeTalentGroup` (above).
- Learning dual spec: gossip `GOSSIP_OPTION_LEARNDUALSPEC`, shown if one spec, `CanResetTalents`, and
  level >= `MinDualSpecLevel` (`PlayerGossip.cpp:91-95`); selecting it casts spells 63680 and 63624
  (`PlayerGossip.cpp:339-344`). `SPELL_EFFECT_TALENT_SPEC_COUNT` (161) -> `UpdateSpecCount(count)`
  (`SpellEffects.cpp:233`, `:6459-6469`; `PlayerUpdates.cpp:2253-2300`), which copies or deletes action
  bars and sends talent info.
- Switching: `SPELL_EFFECT_TALENT_SPEC_SELECT` (162) -> `ActivateSpec(damage - 1)`
  (`SpellEffects.cpp:234`, `:6473-6485`). `ActivateSpec` (`Player.cpp:15523` onward) interrupts casts,
  saves actions, removes pet and summons (`:15532-15548`), removes old-spec talent auras, adds new-spec
  talent auras and learn/unlearn packets while counting spent points (`:15556-15631`), applies glyphs,
  sets `m_usedTalentCount = spent` and calls `InitTalentForLevel()` (`:15671-15672`), then loads the
  spec's action bars (`:15675` onward).
- `GetTalentTreePoints(points[3])` (`Player.cpp:15744-15763`) and `GetMostPointsTalentTree()` (`:15765`
  onward) sum ranks per tab page.

## 3. Stats

### The modifier store

- `UnitMods` (`game/Entities/Unit/Unit.h:150-185`): five stats (`UNIT_MOD_STAT_STRENGTH..SPIRIT`, indexed
  by `Stats`), `UNIT_MOD_HEALTH`, seven powers (indexed by `Powers`), armor and six resistances (indexed
  by school), attack power melee and ranged, damage main-hand, off-hand, ranged.
- Per mod two flat slots `BASE_VALUE`, `TOTAL_VALUE` (`Unit.h:128-133`) and two percent slots
  `BASE_PCT`, `TOTAL_PCT` (`:135-140`), in `m_auraFlatModifiersGroup[UNIT_MOD_END][...]` and
  `m_auraPctModifiersGroup[UNIT_MOD_END][...]` (`Unit.h:2185-2186`). Initialised flat 0, percent 1.0;
  off-hand damage total percent 0.5 (`Unit.cpp:392-400`).
- `HandleStatFlatModifier(mod, type, amount, apply)` adds or subtracts and calls `UpdateUnitMod`
  (`Unit.cpp:11553-11576`). `ApplyStatPctModifier(mod, type, pct)` applies `AddPct` and calls
  `UpdateUnitMod` (`:11579-11601`). `SetStatFlatModifier` / `SetStatPctModifier` set directly
  (`:11603-11619`). Getters `GetFlatModifierValue`, `GetPctModifierValue` (`:11621-11641`).
- `UpdateUnitMod(mod)` (`Unit.cpp:11643` onward) returns at once if `!CanModifyStats()` (`:11645-11646`);
  otherwise dispatches: stat -> `UpdateStats(stat)`, armor -> `UpdateArmor`, health ->
  `UpdateMaxHealth`, power -> `UpdateMaxPower`, resistance -> `UpdateResistances`, and so on
  (`:11648-11680` and following). `SetCanModifyStats` (`Unit.h:1105-1106`) is the batch switch.

### The formula

- `GetTotalStatValue(stat, extra)` (`Unit.cpp:11786-11800`):
  `((BASE_VALUE + createStat) * BASE_PCT + TOTAL_VALUE + extra) * TOTAL_PCT`, 0 if `TOTAL_PCT <= 0`.
- `GetTotalAuraModValue(mod)` (`Unit.cpp:11802` onward): the same without the create value.
- `Player::UpdateMaxHealth()` (`StatSystem.cpp:313-324`):
  `((BASE_VALUE + createHealth) * BASE_PCT + TOTAL_VALUE + GetHealthBonusFromStamina()) * TOTAL_PCT`,
  then hook `OnPlayerAfterUpdateMaxHealth(this, value&)`, then `SetMaxHealth`. Create health is the
  level's `BaseHP` (section 1).
- `GetHealthBonusFromStamina()` (`StatSystem.cpp:293-301`): the first 20 stamina give 1 health each,
  each point above gives 10.
- `Player::UpdateMaxPower(power)` (`StatSystem.cpp:326-339`): same shape with create power; mana adds
  `GetManaBonusFromIntellect()` (first 20 intellect 1 each, then 15 each, `:303-311`); hook
  `OnPlayerAfterUpdateMaxPower`.
- `Player::UpdateArmor()` (`StatSystem.cpp:269-291`): `(BASE_VALUE * BASE_PCT + agility*2 + TOTAL_VALUE +
  stat-percent auras) * TOTAL_PCT`, then attack power.
- `Unit::SetMaxHealth(val)` (`Unit.cpp:12003` onward): minimum 1; writes `UNIT_FIELD_MAXHEALTH`; flags
  `GROUP_UPDATE_FLAG_MAX_HP` when grouped (`:12018-12019`).

### Player::UpdateStats(stat) - `StatSystem.cpp:97-165`

Sets `UNIT_FIELD_STAT0+stat` to `GetTotalStatValue(stat)` (`:103-105`), then the dependants: strength ->
shield block; agility -> armor, crit, dodge; stamina -> `UpdateMaxHealth`; intellect -> max mana, spell
crit, armor (`:107-127`); attack power where the stat feeds it (`:129-147`); spell damage/healing bonus
and mana regen (`:149-150`); ratings derived from the stat (`:152-163`).

### Player::UpdateAllStats() - `StatSystem.cpp:205-234`

All five stats written (`:207-211`), then armor, ranged attack power, max health, every max power,
ratings, crit, spell crit, defense, block value, spell bonus, mana regen, expertise, armor penetration,
resistances (`:213-231`).

`_ApplyAllStatBonuses()` turns stat updates off, applies all aura stat mods and all item mods, turns them
on and calls `UpdateAllStats()`; `_RemoveAllStatBonuses()` is the reverse (`StatSystem.cpp:1004-1026`).

### Where an item or aura stat enters

- Item: `Player::_ApplyItemBonuses` (`Player.cpp:6800` onward, from `_ApplyItemMods` `:6763`): e.g.
  `ITEM_MOD_HEALTH` -> `HandleStatFlatModifier(UNIT_MOD_HEALTH, BASE_VALUE, val, apply)` (`:6867-6869`);
  `ITEM_MOD_STAMINA` -> `HandleStatFlatModifier(UNIT_MOD_STAT_STAMINA, BASE_VALUE, ...)` then
  `UpdateStatBuffMod(STAT_STAMINA)` (`:6886-6889`). Items use `BASE_VALUE`.
- Aura: `AuraEffect::HandleAuraModStat` (`game/Spells/Auras/SpellAuraEffects.cpp:4207-4236`) ->
  `HandleStatFlatModifier(UNIT_MOD_STAT_START + i, TOTAL_VALUE, amount, apply)` and `UpdateStatBuffMod`
  for players and pets (`:4229-4233`); `HandleAuraModIncreaseHealth` -> `UNIT_MOD_HEALTH, TOTAL_VALUE`
  (`:4465`, `:4474`). Auras use `TOTAL_VALUE`.
- `Unit::UpdateStatBuffMod(stat)` (`Unit.cpp:6219` onward) splits item BASE_VALUE and `SPELL_AURA_MOD_STAT`
  amounts into positive and negative, scales by the percent-stat auras, and writes
  `UNIT_FIELD_POSSTAT0+stat` / `UNIT_FIELD_NEGSTAT0+stat` (`:6262-6265` and following) - the green and red
  numbers on the character sheet.

### Update fields that carry stats (`game/Entities/Object/Updates/UpdateFields.h`)

- `UNIT_FIELD_HEALTH` (`:96`), `UNIT_FIELD_MAXHEALTH` (`:104`), `UNIT_FIELD_MAXPOWER1` (`:105`) - PUBLIC.
- `UNIT_FIELD_STAT0..4` (`:141`), `UNIT_FIELD_POSSTAT0..4` (`:146`), `UNIT_FIELD_NEGSTAT0..4` (`:151`),
  `UNIT_FIELD_RESISTANCES` (`:156`) - PRIVATE | OWNER.
- `UNIT_FIELD_BASE_MANA` (`:159`, PUBLIC), `UNIT_FIELD_BASE_HEALTH` (`:160`, PRIVATE | OWNER) - the create
  health and mana (`Unit.h:1120`, `:1136`, `:1157`).
- `PLAYER_CHARACTER_POINTS1` (`:342`) - free talent points.
- Every one is written through `Object::SetUInt32Value` / `SetFloatValue` and reaches the client in the
  next SMSG_UPDATE_OBJECT, as described in `azerothcore.md` section 7.

## 4. Hooks

All PlayerScript, declared in `game/Scripting/ScriptDefines/PlayerScript.h`, dispatched in
`PlayerScript.cpp`, listed in `game/Scripting/ScriptMgr.h`.

| hook | declared | call site | when |
|---|---|---|---|
| `OnPlayerCanGiveLevel(player, newLevel) -> bool` | `:849` | `Player.cpp:2493` | start of `GiveLevel`; false cancels |
| `OnPlayerLevelChanged(player, oldLevel)` | `:286` | `Player.cpp:2592`; `cs_reset.cpp:169` | end of `GiveLevel`; end of `.reset level` |
| `OnPlayerSetMaxLevel(player, maxLevel&)` | `:511` | `Player.cpp:2632` | `InitStatsForLevel`, before `PLAYER_FIELD_MAX_LEVEL` |
| `OnPlayerLoadFromDB(player)` | `:353` | `PlayerStorage.cpp:5512` | after `InitStatsForLevel` at load |
| `OnPlayerCalculateTalentsPoints(player, points&)` | `:252` | `Player.cpp:13995` | inside `CalculateTalentsPoints`, before `Rate.Talent` |
| `OnPlayerBeforeInitTalentForLevel(player, level&, points&)` | `:507` | none in `src/` or `modules/` | declared and dispatched (`PlayerScript.cpp:495-497`), never called |
| `OnPlayerFreeTalentPointsChanged(player, points)` | `:289` | `Player.cpp:3991` | every `SetFreeTalentPoints` |
| `OnPlayerCanLearnTalent(player, talent, rank) -> bool` | `:295` | `Player.cpp:14326` | `LearnTalent`, after the talent lookup, before class and rank checks |
| `OnPlayerLearnTalents(player, talentId, rank, spellId)` | `:751` | `Player.cpp:14437` | end of a successful `LearnTalent` |
| `OnPlayerTalentsReset(player, noCost)` | `:292` | `Player.cpp:3896` | first line of `resetTalents`, before the "nothing to reset" and money checks |
| `OnPlayerAfterUpdateMaxHealth(player, value&)` | `:502` | `StatSystem.cpp:322` | before `SetMaxHealth` |
| `OnPlayerAfterUpdateMaxPower(player, power&, value&)` | `:500` | `StatSystem.cpp:337` | before `SetMaxPower` |

The comment on the learn-spell hook says `LearnTalent` "spends the point and records the talent anyway"
when that hook refuses, and points to `OnPlayerCanLearnTalent` for stopping a talent
(`PlayerScript.h:905-910`). One in-tree consumer of `OnPlayerLevelChanged`:
`game/DungeonFinding/LFGScripts.cpp:44`.

## 5. Settings

Read in `game/World/WorldConfig.cpp`, enum in `WorldConfig.h`, documented in
`apps/worldserver/worldserver.conf.dist`. The XP-related settings (and `MaxPlayerLevel`,
`StartPlayerLevel`, `StartHeroicPlayerLevel`, `AlwaysMaxWeaponSkill`) are tabulated in `azerothcore.md`
section 6; their level-and-stat uses are added here.

| setting | key | default | read | conf.dist | used |
|---|---|---|---|---|---|
| MaxPlayerLevel | CONFIG_MAX_PLAYER_LEVEL | 80, not reloadable, 1..MAX_LEVEL | `WorldConfig.cpp:240` | `:2127` | table sizes and clamps `ObjectMgr.cpp:4828`, `:4840`, `:4985`, `:4999`, `:5008`; `PLAYER_FIELD_MAX_LEVEL` `Player.cpp:2631` |
| StartPlayerLevel | CONFIG_START_PLAYER_LEVEL | 1, 1..MaxPlayerLevel | `:244` | `:2064` | `Player.cpp:574`; `cs_reset.cpp:151`; load check `ObjectMgr.cpp:4879`, `:4886` |
| StartHeroicPlayerLevel | CONFIG_START_HEROIC_PLAYER_LEVEL | 55 | `:245` | `:2072` | `Player.cpp:575`; `cs_reset.cpp:152` |
| Rate.Talent | RATE_TALENT | 1.0, >= 0, reloadable | `:129` | `:2179` | `Player.cpp:13996` |
| Rate.Talent.Pet | RATE_TALENT_PET | 1.0, >= 0 | `:130` | `:2186` | `Pet.cpp:2244` |
| NoResetTalentsCost | CONFIG_NO_RESET_TALENT_COST | false | `:570` | `:2266` | `Player.cpp:3912`, `:9143` |
| MinDualSpecLevel | CONFIG_MIN_DUALSPEC_LEVEL | 40 | `:242` | `:2134` | `PlayerGossip.cpp:93`, `:339` |
| TalentsInspecting | CONFIG_TALENTS_INSPECTING | true | `:406` | `:4571` | `MiscHandler.cpp:1004` |
| AlwaysMaxWeaponSkill | CONFIG_ALWAYS_MAXSKILL | false | `:564` | `:1675` | `Player.cpp:2547` |

Not settings but fixed in code: talents start at level 10 (`Player.cpp:13976`), trainer reset requires
level 10 (`Creature.cpp:1307`), 5 points per tier row (`MAX_TALENT_RANK`, `Player.cpp:14399`), the reset
cost ladder (`Player.cpp:3861-3892`), the stamina and intellect bonus curves (`StatSystem.cpp:293-311`).
`Rate.Health` and `Rate.Mana` (`WorldConfig.cpp:30-31`, conf `:2208-2209`) are regeneration rates, not
per-level stats.

## 6. Order of operations

### A level-up, from XP to the client

1. `Player::GiveXP` crosses `PLAYER_NEXT_LEVEL_XP` and calls `GiveLevel(level + 1)` per level
   (`azerothcore.md` section 3).
2. `GiveLevel`: hook `OnPlayerCanGiveLevel` (`Player.cpp:2493`).
3. Read the level tables; build and send SMSG_LEVELUP_INFO (0x1D4) at once (`:2499-2521`) - level, health
   delta, power deltas, stat deltas.
4. `PLAYER_NEXT_LEVEL_XP`, `SetLevel` -> `UNIT_FIELD_LEVEL` (`:2523`, `:2530`).
5. `SetCreateStat` x5, `SetCreateHealth` -> `UNIT_FIELD_BASE_HEALTH`, `SetCreateMana` ->
   `UNIT_FIELD_BASE_MANA` (`:2535-2539`).
6. `InitTalentForLevel` -> `CalculateTalentsPoints` (hook, `Rate.Talent`) -> `SetFreeTalentPoints`
   (hook) -> `PLAYER_CHARACTER_POINTS1`; then SMSG_TALENTS_INFO sent at once (`:2541`;
   `:2600-2618`).
7. `UpdateAllStats` -> `UNIT_FIELD_STAT0..4`, armor, `UNIT_FIELD_MAXHEALTH` (hook
   `OnPlayerAfterUpdateMaxHealth`), max powers, ratings (`:2545`).
8. Full health and mana -> `UNIT_FIELD_HEALTH`, powers (`:2555-2561`).
9. Pet, mail, achievement, quest-giver status, hook `OnPlayerLevelChanged` (`:2565-2592`).
10. All changed fields reach the client in SMSG_UPDATE_OBJECT at the end of the map update
    (`azerothcore.md` section 7). So the client receives, in this order: SMSG_LEVELUP_INFO,
    SMSG_TALENTS_INFO, then the update object with level, stats, health and free points.

### A talent learned, from the client's ask to the client's update

1. Client sends CMSG_LEARN_TALENT `talentId, rank` (or CMSG_LEARN_PREVIEW_TALENTS with a list).
2. `HandleLearnTalentOpcode` -> `LearnTalent` (`SkillHandler.cpp:25-30`).
3. Checks: free points, rank bound, entry, hook `OnPlayerCanLearnTalent`, tab and class, current rank,
   cost, dependency, tier (section 2). A failure is silent.
4. Spell-book talent -> `learnSpell` (SMSG_LEARNED_SPELL); otherwise SMSG_LEARNED_SPELL directly;
   additional spells learned (`Player.cpp:14415-14428`).
5. `addTalent`: old rank's auras removed and SMSG_REMOVED_SPELL for it; new rank's auras/passives applied
   (stat changes go through `HandleStatFlatModifier` -> `UpdateUnitMod` -> update fields);
   `m_talents` entry NEW or CHANGED; `m_usedTalentCount` raised (`Player.cpp:3017-3076`).
6. `SetFreeTalentPoints(free - cost)` -> `PLAYER_CHARACTER_POINTS1` (`:14434`); hook
   `OnPlayerLearnTalents` (`:14437`).
7. Handler sends SMSG_TALENTS_INFO, whether or not the learn succeeded (`SkillHandler.cpp:31`).
8. Field changes flushed in SMSG_UPDATE_OBJECT; `character_talent` written at the next save
   (`_SaveTalents`).

### A talent reset at a trainer

1. Player opens the trainer's gossip; the unlearn option is shown if `CanResetTalents` (level >= 10,
   valid trainer) (`PlayerGossip.cpp:96-99`).
2. Option chosen -> gossip closed, MSG_TALENT_WIPE_CONFIRM `guid, cost` to the client
   (`PlayerGossip.cpp:350-353`; `Player.cpp:9139-9146`).
3. Client confirms with MSG_TALENT_WIPE_CONFIRM `guid` -> `HandleTalentWipeConfirmOpcode`: NPC and
   `CanResetTalents` checked again, feign death removed (`SkillHandler.cpp:58-76`).
4. `resetTalents()`: hook `OnPlayerTalentsReset`, points, nothing-used check, money check, pet removed,
   every active-spec talent removed with SMSG_REMOVED_SPELL or spell-book removal, free points =
   all points, money taken, cost and time stored (`Player.cpp:3894-3987`).
5. Failure -> MSG_TALENT_WIPE_CONFIRM `0, 0` (`SkillHandler.cpp:78-85`). Success -> SMSG_TALENTS_INFO
   and the trainer casts 14867 on the player (`:87-88`).
6. `PLAYER_CHARACTER_POINTS1` and the money field reach the client in SMSG_UPDATE_OBJECT; the
   `character_talent` rows are deleted at the next save.

### At login, for this subject

`Player::LoadFromDB` (`PlayerStorage.cpp`): level into `UNIT_FIELD_LEVEL` (`:5098`); reset cost and time
(`:5452-5453`); `InitStatsForLevel()` (`:5507`); hook `OnPlayerLoadFromDB` (`:5512`); skills (`:5541`);
spec count and active spec (`:5546-5547`); spells (`:5552`); `_LoadTalents` (`:5553`); glyphs and auras
(`:5555-5557`); quest status, which rebuilds quest bonus talents (`:5569-5575`); extra bonus talents
(`:5578`); `InitTalentForLevel()` (`:5581`, no send while loading); inventory (`:5589`); then
`SetCanModifyStats(true)` and `UpdateAllStats()` (`:5619-5620`); saved health restored, clamped
(`:5623-5624`). Then `SendInitialPacketsBeforeAddToMap` sends SMSG_TALENTS_INFO
(`CharacterHandler.cpp:881`; `Player.cpp:11800`), and the `AT_LOGIN_RESET_TALENTS` reset follows if set
(`CharacterHandler.cpp:985-990`).

## Shape for a port

All directories relative to `src/server/` unless noted.

- Level and level-up: `Unit::SetLevel`, `Unit::SetMaxHealth`, `SetCreateHealth`, `SetCreateMana`,
  `SetCreateStat`, `SetStat` - `game/Entities/Unit/` (`Unit.cpp`, `Unit.h`). `Player::GiveLevel`,
  `InitStatsForLevel`, `Player::Create` (start level) - `game/Entities/Player/Player.cpp`; load order -
  `game/Entities/Player/PlayerStorage.cpp`.
- Per-level tables: world DB `player_class_stats`, `player_race_stats` - `data/sql/base/db_world/` (repo
  root). Loader `ObjectMgr::LoadPlayerInfo`, readers `GetPlayerClassLevelInfo`, `GetPlayerLevelInfo`,
  `BuildPlayerLevelInfo` - `game/Globals/`; structs `PlayerClassLevelInfo`, `PlayerClassInfo`,
  `PlayerLevelInfo`, `PlayerInfo` - `game/Entities/Player/Player.h`.
- Level limits `DEFAULT_MAX_LEVEL`, `MAX_LEVEL`, `STRONG_MAX_LEVEL` - `shared/DataStores/DBCEnums.h`.
- Talent client data: `TalentEntry`, `TalentTabEntry`, `TalentSpellPos`, `MAX_TALENT_RANK`,
  `MAX_TALENT_TABS` - `shared/DataStores/DBCStructure.h`; formats - `shared/DataStores/DBCfmt.h`;
  `MAX_TALENT_SPECS`, `MAX_GLYPH_SLOT_INDEX` - `shared/SharedDefines.h`. Stores `sTalentStore`,
  `sTalentTabStore`, `sTalentSpellPosMap`, `sTalentTabPages`, `GetTalentSpellPos`,
  `GetTalentSpellCost`, `GetTalentTabPages` - `game/DataStores/` (`DBCStores.cpp`, `DBCStores.h`);
  DB overrides `talent_dbc`, `talenttab_dbc` - `data/sql/base/db_world/`.
- Talent state on the player: `PlayerTalent`, `PlayerTalentMap m_talents`, `m_usedTalentCount`,
  `m_questRewardTalentCount`, `m_extraBonusTalentCount`, `m_resetTalentsCost`, `m_resetTalentsTime`,
  `m_specsCount`, `m_activeSpec` - `game/Entities/Player/Player.h`.
- Talent behaviour: `CalculateTalentsPoints`, `InitTalentForLevel`, `SetFreeTalentPoints`,
  `LearnTalent`, `addTalent`, `_removeTalent`, `_addTalentAurasAndSpells`, `_removeTalentAurasAndSpells`,
  `resetTalentsCost`, `resetTalents`, `SendTalentWipeConfirm`, `BuildPlayerTalentsInfoData`,
  `SendTalentsInfoData`, `SendLearnPacket`, `_LoadTalents`, `_SaveTalents`, `ActivateSpec`,
  `GetTalentTreePoints`, `RewardExtraBonusTalentPoints` - `game/Entities/Player/Player.cpp`;
  `UpdateSpecCount` - `game/Entities/Player/PlayerUpdates.cpp`; quest bonus talents -
  `game/Entities/Player/PlayerQuest.cpp`; trainer gossip options - `game/Entities/Player/PlayerGossip.cpp`;
  `Creature::CanResetTalents` - `game/Entities/Creature/`.
- Talent persistence: character DB `character_talent`, `characters.resettalents_cost`,
  `resettalents_time`, `talentGroupsCount`, `activeTalentGroup`, `extraBonusTalentCount`, `level`,
  `at_login` - `data/sql/base/db_characters/`; statements `CHAR_SEL_CHARACTER_TALENTS`,
  `CHAR_INS_CHAR_TALENT`, `CHAR_DEL_CHAR_TALENT`, `CHAR_DEL_CHAR_TALENT_BY_SPELL`, `CHAR_UPD_LEVEL` -
  `database/Database/Implementation/CharacterDatabase.cpp`.
- Stats: `UnitMods`, `UnitModifierFlatType`, `UnitModifierPctType`, the modifier arrays,
  `HandleStatFlatModifier`, `ApplyStatPctModifier`, `UpdateUnitMod`, `GetTotalStatValue`,
  `GetTotalAuraModValue`, `UpdateStatBuffMod`, `InitStatBuffMods`, `SetCanModifyStats` -
  `game/Entities/Unit/` (`Unit.h`, `Unit.cpp`). `Player::UpdateStats`, `UpdateAllStats`, `UpdateMaxHealth`,
  `UpdateMaxPower`, `UpdateArmor`, `UpdateResistances`, `GetHealthBonusFromStamina`,
  `GetManaBonusFromIntellect`, `_ApplyAllStatBonuses`, `_RemoveAllStatBonuses` -
  `game/Entities/Unit/StatSystem.cpp`. Item stat entry `_ApplyItemBonuses` -
  `game/Entities/Player/Player.cpp`; aura stat entry `HandleAuraModStat`, `HandleAuraModIncreaseHealth` -
  `game/Spells/Auras/SpellAuraEffects.cpp`.
- Spell effects that touch talents: `EffectUntrainTalents` (73), `EffectSpecCount` (161),
  `EffectActivateSpec` (162) - `game/Spells/SpellEffects.cpp`.
- Handlers: `HandleLearnTalentOpcode`, `HandleLearnPreviewTalents`, `HandleTalentWipeConfirmOpcode` -
  `game/Handlers/SkillHandler.cpp`; `HandleInspectOpcode` - `game/Handlers/MiscHandler.cpp`; login talent
  send and `AT_LOGIN_RESET_TALENTS` - `game/Handlers/CharacterHandler.cpp`; declarations -
  `game/Server/WorldSession.h`.
- Messages: CMSG_LEARN_TALENT (0x251), CMSG_LEARN_PREVIEW_TALENTS (0x4C1), MSG_TALENT_WIPE_CONFIRM
  (0x2AA, both directions), SMSG_TALENTS_INFO (0x4C0), SMSG_INSPECT_TALENT (0x3F4),
  SMSG_TALENTS_INVOLUNTARILY_RESET (0x4FA, declared, never sent), SMSG_LEARNED_SPELL (0x12B),
  SMSG_REMOVED_SPELL (0x203), SMSG_LEVELUP_INFO (0x1D4, `game/Server/Packets/MiscPackets.{h,cpp}`),
  SMSG_UPDATE_OBJECT - opcodes in `game/Server/Protocol/Opcodes.{h,cpp}`. The talent messages are built
  inline in `Player.cpp` and the handlers, not in `game/Server/Packets/`.
- Update fields `UNIT_FIELD_LEVEL`, `UNIT_FIELD_HEALTH`, `UNIT_FIELD_MAXHEALTH`, `UNIT_FIELD_MAXPOWER1..`,
  `UNIT_FIELD_STAT0..4`, `UNIT_FIELD_POSSTAT0..4`, `UNIT_FIELD_NEGSTAT0..4`, `UNIT_FIELD_BASE_HEALTH`,
  `UNIT_FIELD_BASE_MANA`, `PLAYER_FIELD_MAX_LEVEL`, `PLAYER_CHARACTER_POINTS1` -
  `game/Entities/Object/Updates/UpdateFields.h`, visibility in `UpdateFieldFlags.cpp`.
- Settings `MaxPlayerLevel`, `StartPlayerLevel`, `StartHeroicPlayerLevel`, `Rate.Talent`,
  `Rate.Talent.Pet`, `NoResetTalentsCost`, `MinDualSpecLevel`, `TalentsInspecting`,
  `AlwaysMaxWeaponSkill` - read in `game/World/WorldConfig.cpp`, enum in `WorldConfig.h`, documented in
  `apps/worldserver/worldserver.conf.dist`.
- Hooks `OnPlayerCanGiveLevel`, `OnPlayerLevelChanged`, `OnPlayerSetMaxLevel`, `OnPlayerLoadFromDB`,
  `OnPlayerCalculateTalentsPoints`, `OnPlayerBeforeInitTalentForLevel` (uncalled),
  `OnPlayerFreeTalentPointsChanged`, `OnPlayerCanLearnTalent`, `OnPlayerLearnTalents`,
  `OnPlayerTalentsReset`, `OnPlayerAfterUpdateMaxHealth`, `OnPlayerAfterUpdateMaxPower` -
  `game/Scripting/ScriptDefines/PlayerScript.{h,cpp}`, listed in `game/Scripting/ScriptMgr.h`.
- GM commands `.character level`, `.levelup` - `scripts/Commands/cs_character.cpp`; `.reset level`,
  `.reset stats`, `.reset talents` - `scripts/Commands/cs_reset.cpp`; `.modify talentpoints` -
  `scripts/Commands/cs_modify.cpp`; `.learn all my talents` - `scripts/Commands/cs_learn.cpp`.
