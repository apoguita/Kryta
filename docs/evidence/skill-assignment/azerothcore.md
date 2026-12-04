# Known spells, trainers and the action bar in AzerothCore

A survey of how AzerothCore keeps the spells a character knows, how a trainer teaches them, and how the
action bar holds them, read from `C:\Users\Apo\Documents\GitHub\WowWarband`
(mod-playerbots/azerothcore-wotlk at `30a36ec4d`). Paths are relative to that tree's `src/server/`
unless they start with `data/`. Facts only; every claim cites `path:line`.

Not repeated here: talents, `LearnTalent`, `addTalent`, dual spec as a talent subject and
SMSG_TALENTS_INFO are in `../experience/azerothcore-levels-and-talents.md` (sections 2 and 6); level and
XP are in `../experience/azerothcore.md`. This page only touches spec switching where it moves spells
and action buttons.

## 1. The spell book

### The store

- `enum PlayerSpellState` - `PLAYERSPELL_UNCHANGED = 0`, `CHANGED = 1`, `NEW = 2`, `REMOVED = 3`,
  `TEMPORARY = 4` (`game/Entities/Player/Player.h:118-125`). The state drives the save; `TEMPORARY` is
  never saved.
- `struct PlayerSpell` - three bit fields: `State : 7`, `Active : 1` ("lower rank of a spell are not
  useable, but learnt"), `specMask : 8`, plus `IsInSpec(spec)` = `specMask & (1 << spec)`
  (`Player.h:127-133`). This tree has no `dependent` field and no `disabled` field on `PlayerSpell`.
- `SPEC_MASK_ALL 255` (`Player.h:178`).
- `typedef std::unordered_map<uint32, PlayerSpell*> PlayerSpellMap` (`Player.h:194`); the member is
  `Player::m_spells` (`Player.h:2874`), read through `GetSpellMap()` (`Player.h:1800-1801`).

### Queries

- `HasSpell(spell)`: in `m_spells`, state not `REMOVED`, and `IsInSpec(m_activeSpec)`
  (`Entities/Player/Player.cpp:4069-4073`).
- `HasActiveSpell(spell)`: the same plus `Active` (`Player.cpp:4081-4085`).
- `IsSpellFitByClassAndRace(spell)`: true when the spell has no `SkillLineAbility` row; otherwise true
  when one row's `RaceMask`/`ClassMask` fit (zero = any) and `SkillRaceClassInfo` exists for the skill
  line (`Player.cpp:12656-12683`).
- `CheckSkillLearnedBySpell(spell)`: when `CONFIG_VALIDATE_SKILL_LEARNED_BY_SPELLS` is on, false if every
  skill line of the spell is invalid for the race/class (`Player.cpp:3226-3253`).

### SendLearnPacket(spellId, learn) - `Player.cpp:3151-3166`

- learn: `SMSG_LEARNED_SPELL` (0x12B): `uint32 spellId, uint16 0` (`Player.cpp:3155-3158`).
- forget: `SMSG_REMOVED_SPELL` (0x203): `uint32 spellId` (`Player.cpp:3162-3164`).
- Opcode values: `game/Server/Protocol/Opcodes.h:329` (0x12B), `:545` (0x203).

### _addSpell(spellId, addSpecMask, temporary, learnFromSkill, sendPacket) - `Player.cpp:3255-3425`

In order:
1. `SpellMgr::CheckSpellValid` or return false (`:3260-3262`).
2. Already present and `TEMPORARY` -> return false (`:3265-3267`).
3. In world, not loading, `temporary`, `sendPacket`, not `learnFromSkill`, displayable or aura-less, no
   learn-spell effect -> `SendLearnPacket(id, true)` (`:3272-3275`).
4. A temporary spell whose effects are learn-spell effects: each target is `_addSpell`ed temporary; the
   wrapper itself is not stored (`:3279-3293`).
5. Already in the map: no-op if already in all requested specs; otherwise state -> `CHANGED` (unless
   `NEW`), `Active = true`, `specMask |= addSpecMask`; return true if it was already in the active spec
   (`:3295-3316`).
6. Not in the map: new `PlayerSpell`, `Active = true`, state `TEMPORARY` / `UNCHANGED` while loading /
   `NEW` (`:3317-3325`).
7. Not in the active spec -> return true (`:3329-3330`).
8. A spell with a learn-spell effect is erased and refused (`:3333-3339`); a passive is cast on self if
   `IsNeedCastPassiveSpellAtLearn` (`:3341-3345`, `:3427-3434`); a skill-step spell is cast and returns
   false (`:3347-3351`).
9. Caster-aura-state stats unapplied if not met (`:3355-3364`); free primary profession points
   decremented (`:3367-3371`).
10. Skill side: `SpellLearnSkillNode` sets the skill value/max (`:3373-3388`); otherwise skill lines
    learned on skill-learn are given via `LearnDefaultSkill` (`:3389-3408`).
11. Achievement criteria LEARN_SKILL_LINE, LEARN_SKILLLINE_SPELLS, LEARN_SPELL when not loading
    (`:3412-3420`).

### addSpell(spellId, addSpecMask, updateActive, temporary, learnFromSkill) - `Player.cpp:3168-3224`

`_addSpell`, then when `updateActive` and the spell is ranked and not stackable with ranks, walks the
rank chain (`:3180-3217`): a known lower rank is set inactive and, in world,
`SMSG_SUPERCEDED_SPELL` (0x12C) `uint32 oldSpellId, uint32 newSpellId` is sent (`:3189-3201`), comment
"send packet to swap on action bar" (`:3178`); a known higher rank makes the new spell inactive
(`:3204-3214`). `SendUnlearnSpells` (SMSG_SEND_UNLEARN_SPELLS, 0x41E, `Player.cpp:2899` onward) is sent
when `IsUnlearnNeededForSpell` (`:3192-3193`, `:3210-3211`, `:3220-3221`).

### learnSpell(spellId, temporary, learnFromSkill) - `Player.cpp:3436-3478`

1. `sScriptMgr->OnPlayerCanLearnSpell` false -> return (`:3438-3439`).
2. Already `HasActiveSpell` -> return (`:3442-3446`).
3. `specMask = GetLearnSpellSpecMask(spellId)` (`:3448`): `SPEC_MASK_ALL` unless the first rank is a
   talent spell or additional talent spell; then the active spec, the first rank's specs and the specs
   holding all `spell_required` prerequisites (`:3480-3519`).
4. `addSpell(..., updateActive = true, ...)`; if added: `OnPlayerLearnSpell` hook, then in world
   `SendLearnPacket(spellId, true)` (`:3450-3458`).
5. A next rank already in the map but not in this spec is learned recursively (`:3461-3468`); spells
   requiring this one that exist but are not in this spec are learned (`:3471-3477`).

### removeSpell(spellId, removeSpecMask, onlyTemporary, sendPacket) - `Player.cpp:3521-3673`

1. Absent, `REMOVED`, or not in `removeSpecMask` -> return (`:3523-3529`); `onlyTemporary` and not
   `TEMPORARY` -> return (`:3532-3533`).
2. Higher non-talent ranks removed first, recursively (`:3537-3539`); for a talent-cost spell, spells
   requiring it removed (`:3542-3550`).
3. `specMask &= ~removeSpecMask` (`:3557`). Non-talent with empty mask: `NEW`/`TEMPORARY` are erased,
   others become `REMOVED` (`:3560-3569`); otherwise `CHANGED` (`:3570-3571`).
4. Owned aura, pet auras, triggered auras removed (`:3576-3588`); primary profession point returned up
   to `CONFIG_MAX_PRIMARY_TRADE_SKILL` (`:3591-3596`); 310 flyer flag (`:3599-3602`, `:3640-3664`);
   learned skill removed or stepped back to the previous rank's skill node (`:3605-3638`).
5. Unless `onlyTemporary` on a hidden aura spell: `OnPlayerForgotSpell` hook, then if `sendPacket`
   `SMSG_REMOVED_SPELL` (`:3667-3672`).

`removeSpell` does not touch `m_actionButtons` (the only caller of `removeActionButton` is
`Handlers/MiscHandler.cpp:912`).

### resetSpells - `Player.cpp:12101-12117`

Clears `AT_LOGIN_RESET_SPELLS`, removes every spell (`SPEC_MASK_ALL`), then `LearnDefaultSkills`,
`LearnCustomSpells`, `learnQuestRewardedSpells`. Called at login when the flag is set
(`Handlers/CharacterHandler.cpp:979-981`) and by `.reset spells` (`scripts/Commands/cs_reset.cpp:190`).

### Initial spells and skills

- `PlayerInfo` per race/class holds `customSpells`, `castSpells`, `action`, `skills`
  (`Player.h:321-341`; element types `PlayerCreateInfoSpells` `:299`, `PlayerCreateInfoAction` `:301-311`,
  `PlayerCreateInfoSkill { SkillId, Rank }` `:313-319`). Filled by `ObjectMgr::LoadPlayerInfo`
  (`game/Globals/ObjectMgr.cpp:4346`), from `playercreateinfo_skills` (`ObjectMgr.cpp:4518`),
  `playercreateinfo_spell_custom` (`:4593`) and `playercreateinfo_action` (`:4710`); called at startup
  (`game/World/World.cpp:701`).
- Tables: `playercreateinfo_skills (raceMask, classMask, skill, rank, comment)`, PK
  (raceMask, classMask, skill) (`data/sql/base/db_world/playercreateinfo_skills.sql:23-30`);
  `playercreateinfo_spell_custom (racemask, classmask, Spell, Note)`
  (`data/sql/base/db_world/playercreateinfo_spell_custom.sql:23-29`).
- `LearnDefaultSkills` - for each `info->skills` not already held, `LearnDefaultSkill(skill, rank)`
  (`Player.cpp:12145-12157`). `LearnDefaultSkill` sets the value by skill range type: language 300/300,
  level-based 1 or max (`CONFIG_ALWAYS_MAXSKILL`, always-max flag, DK formula), mono 1/1, rank-based from
  `SkillTiers` (`Player.cpp:12159-12227`).
- `LearnCustomSpells` - only when `CONFIG_START_CUSTOM_SPELLS`; each custom spell is `addSpell(...,
  SPEC_MASK_ALL, true)` when not in world ("will send in INITIAL_SPELLS"), else `learnSpell`
  (`Player.cpp:12119-12143`).
- Spells given by a skill: `learnSkillRewardedSpells(skill, value)` sorts the skill line's
  `SkillLineAbility` rows by `MinSkillLineRank`, keeps those whose `AcquireMethod` is learned-on-value or
  learned-on-skill-learn and whose race/class masks fit; below the rank (on-value) -> `removeSpell(...,
  onlyTemporary = true)`; otherwise `addSpell(..., temporary = true, learnFromSkill = true)` when not in
  world, else `learnSpell(..., true, true)`, skipping a learn-on-skill spell whose superseding spell
  also qualifies (`Player.cpp:12277-12352`). Skill-given spells are therefore `TEMPORARY` and never
  saved. Called from `SetSkill` (`Player.cpp:5537`, `:5610`), after `_LoadSkills` for every loaded skill
  (`Player.cpp:14117-14120`), and from `Entities/Player/PlayerUpdates.cpp:990`.
- At creation: `Player::Create` calls `LearnDefaultSkills(); LearnCustomSpells();` then adds every
  `info->action` with `addActionButton` (`Player.cpp:622-627`).
- Quest spells: `learnQuestRewardedSpells(quest)` casts the quest's `RewSpellCast` if it carries a
  learn-spell effect for an unknown spell (`Player.cpp:12229-12262`); the no-argument form walks
  `m_RewardedQuests` (`:12264-12275`).

### Supporting stores

`sSpellMgr->GetSpellInfo` (Spell.dbc), `GetSkillLineAbilityMapBounds` (`SpellMgr::LoadSkillLineAbilityMap`,
`game/Spells/SpellMgr.cpp:2413`), rank chains from `spell_ranks` (`SpellMgr.cpp:1279`, query `:1287`),
prerequisites from `spell_required` (`SpellMgr.cpp:1390`, query `:1398`), learned skills
(`SpellMgr::LoadSpellLearnSkills`, `SpellMgr.cpp:1455`). The learn-spell effect is
`Spell::EffectLearnSpell`, which calls `player->learnSpell(TriggerSpell)`
(`game/Spells/SpellEffects.cpp:2675-2701`).

### character_spell, load and save

- Table: `character_spell (guid, spell, specMask default 1)`, PK (guid, spell)
  (`data/sql/base/db_characters/character_spell.sql:23-28`).
- Statements (`database/Database/Implementation/CharacterDatabase.cpp`): `CHAR_SEL_CHARACTER_SPELL`
  "SELECT spell, specMask FROM character_spell WHERE guid = ?" (`:78`); `CHAR_DEL_CHAR_SPELL_BY_SPELL`
  (`:483`); `CHAR_DEL_CHAR_SPELL` (all, `:499`, used by character deletion `Player.cpp:4304`);
  `CHAR_INS_CHAR_SPELL` ... "ON DUPLICATE KEY UPDATE specMask" (`:539-540`).
- Login query bound as `PLAYER_LOGIN_QUERY_LOAD_SPELLS` (`Handlers/CharacterHandler.cpp:84-86`).
- `_LoadSpells` - each row: `CheckSkillLearnedBySpell` -> `addSpell(spell, specMask, true)`; otherwise
  `removeSpell` and an immediate `CHAR_DEL_CHAR_SPELL_BY_SPELL` (`Entities/Player/PlayerStorage.cpp:6633-6657`).
- `_SaveSpells` - skip `TEMPORARY`; `REMOVED`/`CHANGED` -> delete row; `NEW`/`CHANGED` -> insert row;
  `REMOVED` entries erased, the rest set `UNCHANGED` (`PlayerStorage.cpp:7887-7928`). Called from
  `SaveToDB` after `_SaveTalents` (`PlayerStorage.cpp:7277-7278`).

### SMSG_INITIAL_SPELLS (0x12A) - `Player::SendInitialSpells`, `Player.cpp:2796-2897`

```
uint8   0
uint16  spellCount                    (patched after the loop, :2864)
repeat spellCount:
  uint32 spellId
  uint16 0                            ("it's not slot id")
uint16  cooldownCount                 (= m_spellCooldowns.size(), :2866-2867)
repeat (entries with needSendToClient and a SpellInfo):
  uint32 spellId
  uint16 itemId
  uint16 category
  uint32 cooldown                     (0 if category)
  uint32 categoryCooldown             (0 if no category)
  infinite: uint32 1, uint32 0x80000000 (:2882-2887)
```

Spells listed: `m_spells` entries not `REMOVED`, `Active`, in the active spec, skipping temporary stance
spells of the current shapeshift form (`:2812-2828`); glyph spells (`:2831-2843`); talents in the active
spec not already in the spell book (`:2846-2862`).

## 2. Trainers

### The model - `game/Entities/Creature/Trainer.h`

- `namespace Trainer` (`Trainer.h:29`): `enum class Type { Class = 0, Mount = 1, Tradeskill = 2, Pet = 3 }`
  (`:31-37`); `enum class SpellState : uint8 { Available = 0, Unavailable = 1, Known = 2 }` (`:39-44`);
  `enum class FailReason : uint32 { Unavailable = 0, NotEnoughMoney = 1, NotEnoughSkill = 2 }` (`:46-51`).
- `struct Spell { SpellId, MoneyCost, ReqSkillLine, ReqSkillRank, std::array<uint32,3> ReqAbility,
  uint8 ReqLevel; IsCastable() }` (`:53-63`). `IsCastable` = the spell has a learn-spell effect
  (`Trainer.cpp:28-31`).
- `class Trainer { _trainerId, _type, _requirement, _spells, _greeting[TOTAL_LOCALES] }` with `GetSpell`,
  `GetSpells`, `SendSpells`, `CanTeachSpell`, `TeachSpell`, `IsTrainerValidForPlayer`,
  `GetSpellState`, `GetDefaultSpellState`, `SendTeachFailure`, `SendTeachSucceeded`, `GetGreeting`,
  `AddGreetingLocale` (`Trainer.h:65-95`).

### Tables and loading

- `trainer (Id, Type default 2, Requirement, Greeting, VerifiedBuild)` (`data/sql/base/db_world/trainer.sql:23-30`).
- `trainer_spell (TrainerId, SpellId, MoneyCost, ReqSkillLine, ReqSkillRank, ReqAbility1..3, ReqLevel,
  VerifiedBuild)`, PK (TrainerId, SpellId) (`data/sql/base/db_world/trainer_spell.sql:23-35`).
- `trainer_locale (Id, locale, Greeting_lang)` (`trainer_locale.sql:23-29`).
- `creature_default_trainer (CreatureId, TrainerId)` (`creature_default_trainer.sql:23-27`).
- `npc_trainer` still has a base file (`data/sql/base/db_world/npc_trainer.sql:23-32`) but is dropped by
  `data/sql/archive/db_world/2025_12_29_12.sql:46`, and no source file reads it.
- `ObjectMgr::LoadTrainers` (`game/Globals/ObjectMgr.cpp:9941-10071`): reads `trainer_spell` (`:9950`),
  rejecting rows whose spell is missing, is a talent, whose skill line is missing, or whose ReqAbility
  spell is missing (`:9967-10000`); reads `trainer` (`:10006`) into `_trainers`, and class trainers into
  `_classTrainers[class]` (`:10024-10034`); reports spells for unknown trainers (`:10038-10045`); reads
  `trainer_locale` (`:10047`).
- `ObjectMgr::LoadCreatureDefaultTrainers` reads `creature_default_trainer` into
  `_creatureDefaultTrainers` (`ObjectMgr.cpp:10073-10096`).
- `ObjectMgr::GetTrainer(creatureEntry)` = `_trainers[_creatureDefaultTrainers[entry]]`
  (`ObjectMgr.cpp:10098-10105`); `GetClassTrainers(classId)` (`ObjectMgr.h:1446`). Members
  `ObjectMgr.h:1699-1701`. Startup calls at `World.cpp:786` and `:789`. `.reload trainer`
  (`scripts/Commands/cs_reload.cpp:135`).

### Who may use a trainer

- `IsTrainerValidForPlayer`: no requirement -> true; Class/Pet -> class equals requirement; Mount ->
  race equals requirement; Tradeskill -> player has the requirement spell (`Trainer.cpp:223-245`).
- `Player::CanSeeTrainer` - an NPC with `UNIT_NPC_FLAG_TRAINER` (0x10, `game/Entities/Unit/UnitDefines.h:326`)
  whose trainer is not valid for the viewer (`Player.cpp:14758-14768`) has the flag masked out of the
  `UNIT_NPC_FLAGS` value sent to that player (`game/Entities/Unit/Unit.cpp:16531-16532`).

### Spell state - `Trainer.cpp:161-221`

`GetSpellState` = `GetDefaultSpellState`, then the `OnPlayerGetTrainerSpellState` hook may overwrite it
(`:161-166`). `GetDefaultSpellState`, in order:
1. `HasSpell(SpellId)` -> Known (`:170-171`).
2. not `IsSpellFitByClassAndRace` -> Unavailable (`:174-175`).
3. `ReqSkillLine` and base skill value < `ReqSkillRank` -> Unavailable (`:178-179`).
4. any non-zero `ReqAbility` not known -> Unavailable (`:181-183`).
5. level < `ReqLevel` -> Unavailable (`:186-187`).
6. for each learn-spell effect: previous rank of the taught spell unknown -> Unavailable; all taught
   spells known -> Known; with no learn-spell effect, the previous rank of `SpellId` unknown ->
   Unavailable (`:190-213`).
7. any `spell_required` prerequisite unknown -> Unavailable (`:216-218`).
8. Available (`:220`).

`CanTeachSpell` = state is Available and, for a primary profession first rank, a free profession point
exists (`Trainer.cpp:140-159`).

### CMSG_TRAINER_LIST -> SMSG_TRAINER_LIST

- Opcodes: CMSG_TRAINER_LIST 0x1B0, SMSG_TRAINER_LIST 0x1B1, CMSG_TRAINER_BUY_SPELL 0x1B2,
  SMSG_TRAINER_BUY_SUCCEEDED 0x1B3, SMSG_TRAINER_BUY_FAILED 0x1B4 (`game/Server/Protocol/Opcodes.h:462-466`);
  handlers `STATUS_LOGGEDIN, PROCESS_INPLACE` (`Opcodes.cpp:563-567`).
- Client packet `WorldPackets::NPC::Hello { ObjectGuid Unit }` (`game/Server/Packets/NPCPackets.h:33-41`,
  read `NPCPackets.cpp:20-23`).
- `HandleTrainerListOpcode`: `GetNPCIfCanInteractWith(guid, UNIT_NPC_FLAG_TRAINER)` or return;
  `SendTrainerList(npc)` (`game/Handlers/NPCHandler.cpp:81-91`).
- `SendTrainerList`: remove feign death; `GetTrainer(entry)` or return; `IsTrainerValidForPlayer` or
  return; `npc->PauseMovementForInteraction()`; `trainer->SendSpells(npc, player, locale)`
  (`NPCHandler.cpp:93-115`). Every refusal is silent (log only).
- `Trainer::SendSpells` (`Trainer.cpp:38-81`): `reputationDiscount = GetReputationPriceDiscount(npc)`;
  for each spell fitting class and race: `Usable = GetSpellState`, `MoneyCost = MoneyCost * discount`,
  `PointCost[0] = 0`, `PointCost[1] = 1` if it teaches a primary profession first rank; then the
  `OnPlayerBeforeReceiveSpellListFromTrainer` hook may edit the list; then send.
- Layout (`NPCPackets.h:43-66`, writer `NPCPackets.cpp:25-46`):

```
ObjectGuid TrainerGUID
int32      TrainerType
int32      spellCount
repeat:
  int32  SpellID
  uint8  Usable            (SpellState: 0 available, 1 unavailable, 2 known)
  int32  MoneyCost
  int32  PointCost[2]
  uint8  ReqLevel
  int32  ReqSkillLine
  int32  ReqSkillRank
  int32  ReqAbility[3]
cstring    Greeting
```

### CMSG_TRAINER_BUY_SPELL -> TeachSpell

- Client packet `TrainerBuySpell { ObjectGuid TrainerGUID; int32 SpellID }` (`NPCPackets.h:68-77`,
  `NPCPackets.cpp:48-52`).
- `HandleTrainerBuySpellOpcode` (`NPCHandler.cpp:117-135`): interact check with the trainer flag
  (silent), feign death removed, `GetTrainer` (silent), `TeachSpell`.
- `Trainer::TeachSpell` (`Trainer.cpp:83-125`), in order:
  1. `IsTrainerValidForPlayer` false -> return, nothing sent (`:85-86`).
  2. `GetSpell` missing -> failure `Unavailable` (`:88-93`).
  3. `CanTeachSpell` false -> failure `NotEnoughSkill` (`:95-99`).
  4. cost = `MoneyCost * GetReputationPriceDiscount(npc)`; `HasEnoughMoney` false -> failure
     `NotEnoughMoney` (`:101-107`).
  5. `ModifyMoney(-cost)` (`:109`) - `OnPlayerMoneyChanged` hook and `SetMoney` (`Player.cpp:11712-11730`).
  6. `npc->SendPlaySpellVisual(179)` -> SMSG_PLAY_SPELL_VISUAL `guid, uint32` and
     `npc->SendPlaySpellImpact(player, 362)` -> SMSG_PLAY_SPELL_IMPACT `guid, uint32`, both to the set
     (`Trainer.cpp:111-112`; `Unit.cpp:14798-14812`).
  7. Not castable -> `player->learnSpell(SpellId, false)`; castable -> if `OnPlayerCanLearnSpell` allows,
     `player->CastSpell(player, SpellId, true)`, whose learn-spell effect calls `learnSpell`
     (`Trainer.cpp:117-120`; `SpellEffects.cpp:2696-2697`).
  8. `SMSG_TRAINER_BUY_SUCCEEDED`: `ObjectGuid TrainerGUID, int32 SpellID` (`Trainer.cpp:122`,
     `:256-262`; `NPCPackets.cpp:63-69`).
  9. `OnPlayerAfterTrainSpell` hook (`Trainer.cpp:124`).
- `SMSG_TRAINER_BUY_FAILED`: `ObjectGuid TrainerGUID, int32 SpellID, int32 TrainerFailedReason`
  (`Trainer.cpp:247-254`; `NPCPackets.cpp:54-61`).
- SMSG_TRAINER_BUY_SUCCEEDED is also sent by the innkeeper bind, with spell 3286
  (`NPCHandler.cpp:319-330`).

### The gossip path

- CMSG_GOSSIP_HELLO (0x17B) -> `HandleGossipHelloOpcode` (`NPCHandler.cpp:139-194`;
  `Opcodes.cpp:510`): interact check, no npc flags -> return, gossip-hello conditions, feign/interrupt,
  pause movement; if no script handles `OnGossipHello`, `PrepareGossipMenu(unit, menuId, true)` and
  `SendPreparedGossip` (`NPCHandler.cpp:187-192`).
- `PrepareGossipMenu` drops a `GOSSIP_OPTION_TRAINER` (5, `game/Entities/Creature/GossipDef.h:40`) item
  when the creature has no trainer or it is not valid for the player
  (`Entities/Player/PlayerGossip.cpp:119-128`).
- CMSG_GOSSIP_SELECT_OPTION (0x17C, `Opcodes.cpp:511`) -> `HandleGossipSelectOptionOpcode`
  (`Handlers/MiscHandler.cpp:89`) -> `Player::OnGossipSelect` (`MiscHandler.cpp:179`, `:201`) ->
  `GOSSIP_OPTION_TRAINER` -> `GetSession()->SendTrainerList(creature)` (`PlayerGossip.cpp:335-336`).
  Scripts call `SendTrainerList` directly too (`scripts/World/npc_professions.cpp:517`).
- Related trainer-flag gossip options: UNLEARNTALENTS 16, UNLEARNPETTALENTS 17, LEARNDUALSPEC 18,
  DUALSPEC_INFO 20 (`GossipDef.h:51-55`).

### Settings

There is no trainer cost rate setting. The price shown and taken is `MoneyCost` times the reputation
discount (`Trainer.cpp:69`, `:101-102`), computed by `Player::GetReputationPriceDiscount`, which a
script can change through `OnPlayerGetReputationPriceDiscount` (`Player.cpp:12625-12647`). Settings that
touch this subject: `PlayerStart.CustomSpells` -> `CONFIG_START_CUSTOM_SPELLS`
(`game/World/WorldConfig.cpp:560`; `apps/worldserver/worldserver.conf.dist:1687-1693`);
`ValidateSkillLearnedBySpells` (`WorldConfig.cpp:172`; `worldserver.conf.dist:1864-1871`);
`AlwaysMaxWeaponSkill` -> `CONFIG_ALWAYS_MAXSKILL` (`WorldConfig.cpp:564`; `worldserver.conf.dist:1669-1675`);
`MaxPrimaryTradeSkill` (`worldserver.conf.dist:2322-2327`).

## 3. The action bar

### The store - `Player.h:212-263`

- `enum ActionButtonUpdateState { UNCHANGED 0, CHANGED 1, NEW 2, DELETED 3 }` (`:212-218`).
- `enum ActionButtonType { SPELL 0x00, C 0x01, EQSET 0x20, MACRO 0x40, CMACRO 0x41, ITEM 0x80 }` (`:220-228`).
- Packed value: action = low 24 bits, type = high 8 bits (`ACTION_BUTTON_ACTION`, `ACTION_BUTTON_TYPE`,
  `MAX_ACTION_BUTTON_ACTION_VALUE = 0x01000000`, `:235-237`).
- `struct ActionButton { uint32 packedData; ActionButtonUpdateState uState = NEW; GetType; GetAction;
  SetActionAndType }`; `SetActionAndType` writes when the value changed or the button was DELETED and
  moves a non-NEW button to CHANGED (`:239-259`).
- `MAX_ACTION_BUTTONS 144` (`:261`); `typedef std::map<uint8, ActionButton> ActionButtonList` (`:263`);
  member `m_actionButtons` (`Player.h:2885`). The list holds one spec's buttons, the active one.

### Functions - `Player.cpp:5741-5847`

- `IsActionButtonDataValid(button, action, type)` (`:5769-5810`), in order: `button >= 144` -> false;
  `action >= 0x01000000` -> false; SPELL: no `SpellInfo` -> false, `!HasSpell(action)` -> false; ITEM: no
  item template -> false; other types unchecked -> true.
- `addActionButton(button, action, type)` (`:5812-5825`): validity or nullptr; `m_actionButtons[button]`
  (new = NEW); `SetActionAndType`.
- `removeActionButton(button)` (`:5827-5839`): absent or DELETED -> return; NEW -> erased; otherwise
  DELETED.
- `GetActionButton(button)` (`:5841-5847`).
- `SendActionButtons(state)` (`:5741-5767`); `SendInitialActionButtons()` = `SendActionButtons(1)`
  (`Player.h:1872`).

### SMSG_ACTION_BUTTONS (0x129, `Opcodes.h:327`)

```
uint8   state
if state != 2:
  repeat 144 (button 0..143):
    uint32 packedData    (0 for an empty or DELETED button)
```

State byte, from the comment at `Player.cpp:5747-5752`: 0 seen at initial send on retail, this tree
uses 1; 1 for any packet with button data; 2 clears the client's bars, sent during a spec swap before
unlearning and before the new buttons.

### CMSG_SET_ACTION_BUTTON (0x128) - `Handlers/MiscHandler.cpp:899-938`

Registered `STATUS_LOGGEDIN, PROCESS_THREADUNSAFE` (`Opcodes.cpp:427`). Reads `uint8 button, uint32
packetData`; `packetData == 0` -> `removeActionButton(button)`; otherwise type MACRO, CMACRO, EQSET,
SPELL or ITEM -> `addActionButton(button, action, type)`; any other type -> log and return. No reply
packet is sent in either branch.

### character_action, load and save

- Table: `character_action (guid, spec, button, action, type)`, PK (guid, spec, button)
  (`data/sql/base/db_characters/character_action.sql:23-30`).
- Statements (`CharacterDatabase.cpp`): `CHAR_SEL_CHARACTER_ACTIONS` joins `characters` on
  `spec = activeTalentGroup`, ordered by button (`:92`); `CHAR_SEL_CHARACTER_ACTIONS_SPEC` (`:117`);
  `CHAR_DEL_CHAR_ACTION` (`:492`, used by deletion `Player.cpp:4268`); `CHAR_INS_CHAR_ACTION` with ON
  DUPLICATE KEY UPDATE (`:518-519`); `CHAR_UPD_CHAR_ACTION` (`:520`); `CHAR_DEL_CHAR_ACTION_BY_BUTTON_SPEC`
  (`:521`).
- Login query bound as `PLAYER_LOGIN_QUERY_LOAD_ACTIONS` (`CharacterHandler.cpp:116-118`).
- `_LoadActions` (`PlayerStorage.cpp:5799-5822`): clears the list; each row through `addActionButton`;
  accepted -> UNCHANGED; refused (for example a spell no longer known) -> the slot is created DELETED, so
  the row is deleted at the next save.
- `_SaveActions` (`PlayerStorage.cpp:7328-7377`): NEW -> insert with `m_activeSpec`; CHANGED -> update;
  DELETED -> delete by (guid, button, spec) and erase. Called from `SaveToDB` (`PlayerStorage.cpp:7280`).
- Creation: `playercreateinfo_action (race, class, button, action, type)`
  (`data/sql/base/db_world/playercreateinfo_action.sql:23-31`) -> `addActionButton` in `Player::Create`
  (`Player.cpp:625-627`).

### When a spell is removed

`removeSpell` sends SMSG_REMOVED_SPELL and leaves `m_actionButtons` alone (section 1). The button stays
in memory and in the table until the next load, where `IsActionButtonDataValid` refuses it and it is
marked DELETED (`PlayerStorage.cpp:5812-5820`). For a rank upgrade the server sends
SMSG_SUPERCEDED_SPELL old -> new (`Player.cpp:3197-3200`).

### When specs switch - `Player::ActivateSpec`, `Player.cpp:15523-15734`

1. `_SaveActions` in its own transaction (`:15536-15539`).
2. `SendActionButtons(2)` - client clears its bars (`:15551`).
3. Talent and spell-book changes, each sending SMSG_LEARNED_SPELL / SMSG_REMOVED_SPELL for what enters
   or leaves the spec (`:15556-15629`); `SetActiveSpec(spec)` (`:15585`).
4. Async `CHAR_SEL_CHARACTER_ACTIONS_SPEC` for the new spec; callback `Player::LoadActions` =
   `_LoadActions` + `SendActionButtons(1)` (`:15675-15690`, `:15736-15742`).
5. `OnPlayerAfterSpecSlotChanged` hook (`:15733`).

`Player::UpdateSpecCount` copies the current buttons to spec 1 when the count grows and deletes other
specs' rows when it shrinks (`Entities/Player/PlayerUpdates.cpp:2253-2290`).
`WorldSession::HandleLoadActionsSwitchSpec` does the same load-and-send (`MiscHandler.cpp:579-588`).

## 4. Hooks

All `PlayerScript` (`game/Scripting/ScriptDefines/PlayerScript.h`), dispatched by `ScriptMgr`
(`PlayerScript.cpp`).

| hook | declared | enum | call site |
|---|---|---|---|
| `bool OnPlayerCanLearnSpell(player, spellId)` | `PlayerScript.h:930` | `PLAYERHOOK_CAN_LEARN_SPELL` `:234` | `learnSpell` `Player.cpp:3438`; trainer cast `Trainer.cpp:119` |
| `OnPlayerLearnSpell(player, spellId)` | `:327` | `PLAYERHOOK_ON_LEARN_SPELL` `:68` | `learnSpell` after a successful add `Player.cpp:3453` |
| `OnPlayerForgotSpell(player, spellId)` | `:330` | `PLAYERHOOK_ON_FORGOT_SPELL` `:69` | `removeSpell` `Player.cpp:3669` |
| `OnPlayerBeforeReceiveSpellListFromTrainer(player, trainer, TrainerList&)` | `:944` | `:235` | `Trainer.cpp:78` |
| `OnPlayerGetTrainerSpellState(player, trainerId, spellId, SpellState&)` | `:956` | `:236` | `Trainer.cpp:164` |
| `OnPlayerAfterTrainSpell(player, trainer, spellId)` | `:969` | `:237` | `Trainer.cpp:124` |
| `OnPlayerAfterSpecSlotChanged(player, newSlot)` | `:298` | `:58` | `Player.cpp:15733` |
| `OnPlayerSetSkill(...)` | - | `PLAYERHOOK_ON_SET_SKILL` `:225` | `SetSkill` `Player.cpp:5566`, `:5613` |

The documentation on the trainer hooks (`PlayerScript.h:920-969`) states: the list hook changes only
what is displayed, a spell dropped there can still be bought unless also refused in the state hook; the
state hook drives both display and teaching; `OnPlayerAfterTrainSpell` runs after money is taken and
success is reported, even if `OnPlayerCanLearnSpell` refused or the spell was already active.

There is no hook on `addActionButton`, `removeActionButton` or CMSG_SET_ACTION_BUTTON.

## 5. Order of operations

### Login

`HandlePlayerLoginOpcode` -> `Player::LoadFromDB` (`CharacterHandler.cpp:806`), which runs, for this
subject:
1. `_LoadSkills` (`PlayerStorage.cpp:5541`), ending in `learnSkillRewardedSpells` for each loaded skill
   (`Player.cpp:14117-14120`) - temporary spells, no packets (not in world).
2. `m_specsCount`, `m_activeSpec` from the row (`PlayerStorage.cpp:5546-5547`).
3. `LearnDefaultSkills(); LearnCustomSpells();` (`:5549-5550`).
4. `_LoadSpells` (`:5552`), then `_LoadTalents` (`:5553`).
5. ... `_LoadActions` (`:5594`) - after spells, so `HasSpell` can validate spell buttons.

Then `SendInitialPacketsBeforeAddToMap` (`CharacterHandler.cpp:881`; `Player.cpp:11781-11830`):
SMSG_CONTACT_LIST (social list, `:11784`), SMSG_BINDPOINTUPDATE (`:11789-11793`), `SendTalentsInfoData`
(`:11800`), SMSG_INSTANCE_DIFFICULTY (`:11803-11806`), **SMSG_INITIAL_SPELLS** (`:11808`),
**SMSG_SEND_UNLEARN_SPELLS** (`:11809`), **SMSG_ACTION_BUTTONS state 1** (`:11811`), initial
reputations (`:11812`), achievements (`:11813`), equipment sets (`:11815`), SMSG_LOGIN_SETTIMESPEED
(`:11817-11821`), forced reactions (`:11823`). Then `SendInitialPacketsAfterAddToMap`
(`CharacterHandler.cpp:917`). If `AT_LOGIN_RESET_SPELLS` is set, `resetSpells` runs after that
(`CharacterHandler.cpp:979-981`) and its in-world `learnSpell` calls send SMSG_LEARNED_SPELL.

### A trainer purchase

1. Client: CMSG_GOSSIP_HELLO -> gossip menu -> CMSG_GOSSIP_SELECT_OPTION on a trainer option, or
   CMSG_TRAINER_LIST directly.
2. Server: `SendTrainerList` -> `Trainer::SendSpells` -> list hook -> SMSG_TRAINER_LIST.
3. Client: CMSG_TRAINER_BUY_SPELL (guid, spell).
4. Server: `HandleTrainerBuySpellOpcode` -> `TeachSpell`: validity -> spell on list -> state Available
   (+ profession point) -> money -> `ModifyMoney` (coinage update field) -> SMSG_PLAY_SPELL_VISUAL,
   SMSG_PLAY_SPELL_IMPACT -> `learnSpell` directly, or `CastSpell` -> `EffectLearnSpell` -> `learnSpell`.
5. Inside `learnSpell`: `OnPlayerCanLearnSpell` -> `addSpell` -> `_addSpell` (state NEW, passives cast,
   skills set, achievements) -> rank walk: SMSG_SUPERCEDED_SPELL for a lower known rank, possibly
   SMSG_SEND_UNLEARN_SPELLS -> `OnPlayerLearnSpell` -> SMSG_LEARNED_SPELL -> next ranks / dependants.
6. SMSG_TRAINER_BUY_SUCCEEDED -> `OnPlayerAfterTrainSpell`.
7. The row is written at the next `SaveToDB` by `_SaveSpells` (insert for NEW).

A failure at step 4 sends SMSG_TRAINER_BUY_FAILED with reason 0, 1 or 2 and stops; an invalid trainer
or missing NPC stops with nothing sent.

### Placing a spell on the action bar

1. Client: CMSG_SET_ACTION_BUTTON (uint8 button, uint32 spellId | 0x00 << 24).
2. Server: `HandleSetActionButtonOpcode` -> type SPELL -> `addActionButton` -> `IsActionButtonDataValid`
   (button < 144, action < 2^24, spell exists, `HasSpell`) -> `m_actionButtons[button]` NEW or CHANGED.
   A refusal is logged; nothing is sent back either way.
3. Clearing a button: packetData 0 -> `removeActionButton` (erase if NEW, else DELETED).
4. Next `SaveToDB` -> `_SaveActions` writes the row for `m_activeSpec`.
5. The client hears about the bar again only at the next login (state 1) or spec switch (state 2, then 1).

## Shape for a port

- Store `PlayerSpell` / `PlayerSpellState` / `PlayerSpellMap` / `SPEC_MASK_ALL` - `game/Entities/Player/Player.h`
- Store `ActionButton` / `ActionButtonType` / `ActionButtonUpdateState` / `ActionButtonList` / `MAX_ACTION_BUTTONS` - `game/Entities/Player/Player.h`
- Store `PlayerInfo.customSpells` / `.skills` / `.action` - `game/Entities/Player/Player.h`, filled by `ObjectMgr::LoadPlayerInfo` in `game/Globals/`
- Functions `addSpell`, `_addSpell`, `learnSpell`, `GetLearnSpellSpecMask`, `removeSpell`, `HasSpell`, `HasActiveSpell`, `IsSpellFitByClassAndRace`, `CheckSkillLearnedBySpell`, `SendLearnPacket`, `SendInitialSpells`, `SendUnlearnSpells`, `resetSpells`, `LearnDefaultSkills`, `LearnDefaultSkill`, `LearnCustomSpells`, `learnSkillRewardedSpells`, `learnQuestRewardedSpells` - `game/Entities/Player/Player.cpp`
- Functions `addActionButton`, `removeActionButton`, `GetActionButton`, `IsActionButtonDataValid`, `SendActionButtons`, `ActivateSpec`, `LoadActions` - `game/Entities/Player/Player.cpp`; `UpdateSpecCount` - `game/Entities/Player/PlayerUpdates.cpp`
- Functions `_LoadSpells`, `_SaveSpells`, `_LoadActions`, `_SaveActions`, `LoadFromDB`, `SaveToDB` - `game/Entities/Player/PlayerStorage.cpp`
- Class `Trainer::Trainer`, `Trainer::Spell`, `Type`, `SpellState`, `FailReason`, `SendSpells`, `TeachSpell`, `CanTeachSpell`, `GetSpellState`, `IsTrainerValidForPlayer` - `game/Entities/Creature/Trainer.{h,cpp}`
- Trainer stores `_trainers`, `_classTrainers`, `_creatureDefaultTrainers`, `LoadTrainers`, `LoadCreatureDefaultTrainers`, `GetTrainer`, `GetClassTrainers` - `game/Globals/ObjectMgr.{h,cpp}`
- Trainer visibility `Player::CanSeeTrainer` - `game/Entities/Player/Player.cpp`; npc-flag masking - `game/Entities/Unit/Unit.cpp`; gossip `GOSSIP_OPTION_TRAINER` - `game/Entities/Creature/GossipDef.h`, `game/Entities/Player/PlayerGossip.cpp`
- Spell data: `SpellMgr` (spell info, `spell_ranks`, `spell_required`, skill-line abilities, learned skills) - `game/Spells/SpellMgr.cpp`; `EffectLearnSpell` - `game/Spells/SpellEffects.cpp`; `SkillLineAbility` / `SkillRaceClassInfo` / `SkillTiers` stores - `game/DataStores/`
- Handlers `HandleTrainerListOpcode`, `SendTrainerList`, `HandleTrainerBuySpellOpcode`, `HandleGossipHelloOpcode` - `game/Handlers/NPCHandler.cpp`; `HandleSetActionButtonOpcode`, `HandleGossipSelectOptionOpcode`, `HandleLoadActionsSwitchSpec` - `game/Handlers/MiscHandler.cpp`; login sequence - `game/Handlers/CharacterHandler.cpp`
- Packet classes `Hello`, `TrainerList`, `TrainerListSpell`, `TrainerBuySpell`, `TrainerBuyFailed`, `TrainerBuySucceeded` - `game/Server/Packets/NPCPackets.{h,cpp}`; SMSG_INITIAL_SPELLS, SMSG_LEARNED_SPELL, SMSG_REMOVED_SPELL, SMSG_SUPERCEDED_SPELL, SMSG_SEND_UNLEARN_SPELLS, SMSG_ACTION_BUTTONS are built inline in `game/Entities/Player/Player.cpp`; CMSG_SET_ACTION_BUTTON is read inline in `MiscHandler.cpp`
- Opcodes 0x128 CMSG_SET_ACTION_BUTTON, 0x129 SMSG_ACTION_BUTTONS, 0x12A SMSG_INITIAL_SPELLS, 0x12B SMSG_LEARNED_SPELL, 0x12C SMSG_SUPERCEDED_SPELL, 0x1B0-0x1B4 trainer, 0x203 SMSG_REMOVED_SPELL, 0x41E SMSG_SEND_UNLEARN_SPELLS - `game/Server/Protocol/Opcodes.{h,cpp}`
- Hooks `OnPlayerCanLearnSpell`, `OnPlayerLearnSpell`, `OnPlayerForgotSpell`, `OnPlayerBeforeReceiveSpellListFromTrainer`, `OnPlayerGetTrainerSpellState`, `OnPlayerAfterTrainSpell`, `OnPlayerAfterSpecSlotChanged` - `game/Scripting/ScriptDefines/PlayerScript.{h,cpp}`, `game/Scripting/ScriptMgr.h`
- Character tables `character_spell`, `character_action` - `data/sql/base/db_characters/`; statements `CHAR_SEL_CHARACTER_SPELL`, `CHAR_INS_CHAR_SPELL`, `CHAR_DEL_CHAR_SPELL_BY_SPELL`, `CHAR_DEL_CHAR_SPELL`, `CHAR_SEL_CHARACTER_ACTIONS`, `CHAR_SEL_CHARACTER_ACTIONS_SPEC`, `CHAR_INS_CHAR_ACTION`, `CHAR_UPD_CHAR_ACTION`, `CHAR_DEL_CHAR_ACTION_BY_BUTTON_SPEC`, `CHAR_DEL_CHAR_ACTION` - `database/Database/Implementation/CharacterDatabase.cpp`
- World tables `trainer`, `trainer_spell`, `trainer_locale`, `creature_default_trainer`, `playercreateinfo_skills`, `playercreateinfo_spell_custom`, `playercreateinfo_action`, `spell_ranks`, `spell_required` - `data/sql/base/db_world/`
- Settings `PlayerStart.CustomSpells`, `ValidateSkillLearnedBySpells`, `AlwaysMaxWeaponSkill`, `MaxPrimaryTradeSkill` - `apps/worldserver/worldserver.conf.dist`, read in `game/World/WorldConfig.cpp`; no trainer cost rate setting exists
- Commands `.learn` (incl. class trainer spells via `GetClassTrainers`), `.reset spells`, `.reload trainer` - `scripts/Commands/cs_learn.cpp`, `cs_reset.cpp`, `cs_reload.cpp`
