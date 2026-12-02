# The reference's mechanics model, part 5: the unit

Source: `C:\Users\Apo\Documents\GitHub\WowWarband\src\server\`, commit `30a36ec4d`.
Files read: `game/Entities/Unit/Unit.h` (2362 lines, whole), `game/Entities/Unit/UnitDefines.h`
(494 lines, whole), `game/Entities/Unit/StatSystem.cpp` (1402 lines, whole), and
`game/Entities/Unit/Unit.cpp` (17061 lines: every mechanics function; the movement, vehicle,
packet-building, chat and visibility functions were listed but not read line by line, see
section 6).

Paths below are relative to `game/Entities/Unit/`. `Unit.cpp:N` is a line in Unit.cpp.

This report describes the structure only. It does not port, judge or recommend.

---

## 1. The nouns

### 1.1 `Unit` (Unit.h, class body from about L640 to L2265)

A `Unit` is any body that fights: player, creature, pet, totem, vehicle. It derives from
`WorldObject` and holds its numbers in two places: the object's update fields (what the client
sees) and member fields (what only the server uses).

**State held in update fields** (read/written through accessors in Unit.h):

| quantity | field | accessor | meaning |
|---|---|---|---|
| health | `UNIT_FIELD_HEALTH` | `GetHealth`/`SetHealth` (Unit.cpp:11953) | current hit points, clamped 0..max |
| max health | `UNIT_FIELD_MAXHEALTH` | `GetMaxHealth`/`SetMaxHealth` (Unit.cpp:12003) | never below 1; lowering it lowers health |
| power, per type | `UNIT_FIELD_POWER1 + power` | `GetPower`/`SetPower` (Unit.cpp:12041) | one current value per `Powers` type |
| max power, per type | `UNIT_FIELD_MAXPOWER1 + power` | `SetMaxPower` (Unit.cpp:12092) | lowering it lowers current |
| power type | `UNIT_FIELD_BYTES_0` byte | `getPowerType`/`setPowerType` (Unit.cpp:6773) | which power the unit uses |
| stats | `UNIT_FIELD_STAT0 + stat` | `GetStat`/`SetStat` | the five primary attributes, as totals |
| positive/negative stat buffs | `UNIT_FIELD_POSSTAT0`, `UNIT_FIELD_NEGSTAT0` | `UpdateStatBuffMod` (Unit.cpp:6219) | client display of buff parts |
| resistances | `UNIT_FIELD_RESISTANCES + school` | `GetResistance`/`SetResistance` | per school; school NORMAL is armor (`GetArmor`) |
| resistance buff mods | `UNIT_FIELD_RESISTANCEBUFFMODSPOSITIVE/NEGATIVE` | `UpdateResistanceBuffModsMod` (Unit.cpp:6190) | client display |
| attack time | `UNIT_FIELD_BASEATTACKTIME + att` | `GetAttackTime` (Unit.h:917) | swing period, ms; scaled by `m_modAttackSpeedPct` |
| attack power | `UNIT_FIELD_ATTACK_POWER`, `_MODS`, `_MULTIPLIER` (and ranged) | `GetTotalAttackPowerValue` (Unit.cpp:11903) | base, flat mods, multiplier-1 |
| weapon damage display | `UNIT_FIELD_MINDAMAGE` .. `MAXRANGEDDAMAGE` | `UpdateDamagePhysical` (StatSystem.cpp:60) | computed min/max per attack type |
| cast speed | `UNIT_MOD_CAST_SPEED` | `ApplyCastTimePercentMod` (Unit.cpp:13086) | cast-time multiplier |
| aura state bits | `UNIT_FIELD_AURASTATE` | `ModifyAuraState` (Unit.cpp:7383) | one bit per `AuraStateType` |
| unit flags | `UNIT_FIELD_FLAGS`, `UNIT_FIELD_FLAGS_2` | `SetUnitFlag` etc. | `UnitFlags`, `UnitFlags2` (UnitDefines.h:254, 293) |
| level | `UNIT_FIELD_LEVEL` | `SetLevel` (Unit.cpp:11935) | |
| power regen modifiers | `UNIT_FIELD_POWER_REGEN_FLAT_MODIFIER`, `_INTERRUPTED_FLAT_MODIFIER` | `Player::UpdateManaRegen` (StatSystem.cpp:939) | per power |
| stand state, shapeshift, sheath, pvp flags | `UNIT_FIELD_BYTES_1`, `UNIT_FIELD_BYTES_2` | `SetStandState`, `SetShapeshiftForm` (Unit.cpp:16922) | |

**Member fields, public** (Unit.h L2078-2121):

| field | meaning |
|---|---|
| `m_extraAttacks` | queued extra melee swings |
| `_dualWieldMode` | `DualWieldMode` |
| `m_Controlled` | set of units this unit controls (pets, charms) |
| `m_SummonSlot[]`, `m_ObjectSlot[]` | summon slots (totems, pets), object slots |
| `m_modMeleeHitChance`, `m_modRangedHitChance`, `m_modSpellHitChance` | hit bonuses, percent |
| `m_baseSpellCritChance` | base spell crit, 5 at construction (Unit.cpp:334-454) |
| `m_modAttackSpeedPct[MAX_ATTACK]` | attack-speed multiplier per attack type |
| `m_spellImmune[MAX_SPELL_IMMUNITY]` | immunity containers: for each `SpellImmunity` kind, an unordered multimap type value -> spell id that granted it |
| `m_petAuras` | auras this unit grants its pets |
| `IsAIEnabled`, `m_ControlledByPlayer`, `m_CreatedByPlayer` | ownership and AI flags |

**Member fields, protected** (Unit.h L2145-2217):

| field | meaning |
|---|---|
| `i_AI` | the unit's AI |
| `m_attackTimer[MAX_ATTACK]` | ms remaining to the next swing per attack type |
| `m_createStats[MAX_STATS]` | the base stats the unit was created with |
| `m_attackers`, `m_attacking` | who melees me; whom I melee |
| `m_deathState` | `DeathState` |
| `m_procDeep` | proc-suppression depth counter (`SetCantProc`, Unit.cpp:13306) |
| `m_dynObj`, `m_gameObj` | dynamic objects and game objects owned |
| `m_transform` | transform spell id |
| `m_currentSpells[CURRENT_MAX_SPELL]` | one in-flight spell per `CurrentSpellTypes` slot |
| `m_ownedAuras` | multimap spell id -> `Aura*`: auras this unit owns (cast and held), wherever applied |
| `m_appliedAuras` | multimap spell id -> `AuraApplication*`: auras applied to this unit |
| `m_removedAuras`, `m_removedAurasCount` | removed owned auras waiting for deletion; a counter used to detect removal during iteration |
| `m_modAuras[TOTAL_AURAS]` | for each aura type, the list of `AuraEffect*` of that type active on the unit; the index every modifier query reads |
| `m_scAuras` | single-target auras this unit cast |
| `m_interruptableAuras` | applications whose spell has `AuraInterruptFlags` |
| `m_auraStateAuras` | multimap `AuraStateType` -> application, auras that raise an aura state |
| `m_interruptMask` | OR of every interruptable aura's interrupt flags (plus the channel's) |
| `m_auraFlatModifiersGroup[UNIT_MOD_END][MODIFIER_TYPE_FLAT_END]` | flat parts of every unit mod: `BASE_VALUE`, `TOTAL_VALUE` |
| `m_auraPctModifiersGroup[UNIT_MOD_END][MODIFIER_TYPE_PCT_END]` | multiplier parts: `BASE_PCT`, `TOTAL_PCT`; start at 1.0 |
| `m_weaponDamage[MAX_ATTACK][2][MAX_ITEM_PROTO_DAMAGES]` | weapon min/max per attack type and damage index; 1-2 at construction |
| `m_canModifyStats` | false while bulk-applying; `UpdateUnitMod` returns early |
| `m_visibleAuras` | client aura slot -> application |
| `m_speed_rate[MAX_MOVE_TYPE]` | speed multiplier per `UnitMoveType` |
| `m_charmInfo` | pet/charm command state |
| `m_reactiveTimer[MAX_REACTIVE]` | ms left on each `ReactiveType` |
| `m_regenTimer` | regen tick timer |
| `m_threatManager` | the threat list (internals not in these files) |
| `m_combatManager` | the combat references (internals not in these files) |
| `m_vehicle`, `m_unitTypeMask` | vehicle; `UnitTypeMask` |
| `m_applyResilience` | whether resilience applies to this unit |
| `_instantCast` | debug instant cast |

**Member fields, private** (Unit.h L2240-2262):

| field | meaning |
|---|---|
| `m_state` | `UnitState` bit set |
| `m_CombatTimer` | out-of-combat countdown for players and pets |
| `m_lastManaUse` | time of last mana spend (`IsUnderLastManaUseEffect`, 5000 ms, Unit.cpp:13263) |
| `m_Diminishing` | vector of `DiminishingReturn` |
| `m_comboTarget`, `m_comboPoints`, `m_ComboPointHolders` | combo points held on a target, 0..5; who holds points on me |
| `_isCombatDisallowed` | combat forbidden |
| `_lastExtraAttackSpell`, `extraAttacksTargets` | extra-attack bookkeeping |
| `_lastDamagedTargetGuid` | last damaged target |

**Constants** (Unit.h and Unit.cpp):
`BASE_MINDAMAGE` 1, `BASE_MAXDAMAGE` 2, `BASE_ATTACK_TIME` 2000 (Unit.h:40-42);
`MAX_AGGRO_RADIUS` 45 (Unit.h:44); `MAX_CREATURE_SPELLS` 8; `REACTIVE_TIMER_START` 5000
(Unit.h:618); `ATTACK_DISPLAY_DELAY` 200; `CURRENT_FIRST_NON_MELEE_SPELL` 1,
`CURRENT_MAX_SPELL` 4. Base movement speeds (Unit.cpp:80-104), the same table for
`baseMoveSpeed` and `playerBaseMoveSpeed`: walk 2.5, run 7, run back 4.5, swim 4.722222, swim
back 2.5, turn 3.141594, flight 7, flight back 4.5, pitch 3.14.

### 1.2 `DiminishingReturn` (Unit.h:280)

| field | meaning |
|---|---|
| `DRGroup` | the `DiminishingGroup` |
| `stack` | number of auras of the group currently on the unit |
| `hitTime` | game time (ms) the last aura of the group was removed |
| `hitCount` | the current `DiminishingLevels` |

### 1.3 `DispelInfo` (Unit.h:304)

`dispeller` (who), `spellId`, `chargesRemoved` (how many charges or stacks the dispel takes).

### 1.4 `CleanDamage` (Unit.h:323)

Damage that did not land but still counts for rage and threat: `absorbed_damage`,
`mitigated_damage`, `attackType`, `hitOutCome` (`MeleeHitOutcome`).

### 1.5 `DamageInfo` (Unit.h:338; constructors Unit.cpp:106-255)

The proc system's view of a damage event.

| field | meaning |
|---|---|
| `m_attacker`, `m_victim` | the two units |
| `m_damage` | damage after mitigation |
| `m_spellInfo` | spell, or null for a swing |
| `m_schoolMask` | `SpellSchoolMask` |
| `m_damageType` | `DamageEffectType` |
| `m_attackType` | `WeaponAttackType` |
| `m_absorb`, `m_resist`, `m_block` | amounts removed by each mitigation |
| `m_cleanDamage` | the `CleanDamage` |
| `m_hitMask` | `PROC_HIT_*` bits |

Methods: `ModifyDamage` (Unit.cpp:257), `AbsorbDamage` (263), `ResistDamage` (270), `BlockDamage`
(277): each clamps the amount to the remaining damage and subtracts it. `GetUnmitigatedDamage`
(289) is damage plus absorb plus resist plus block.

Constructor from `CalcDamageInfo` (Unit.cpp:126-181) maps the melee result to the hit mask: by
`TargetState` (IS_IMMUNE -> IMMUNE, BLOCKS -> FULL_BLOCK), by `HitInfo` (MISS -> MISS,
FULL_RESIST, PARTIAL/FULL_ABSORB -> ABSORB, BLOCK -> BLOCK), by outcome (DODGE, PARRY, EVADE,
CRIT -> CRITICAL, else NORMAL). Constructor from `SpellNonMeleeDamage` with `SpellMissInfo`
(Unit.cpp:195-255): MISS -> MISS, RESIST -> FULL_RESIST, DODGE, PARRY, BLOCK, EVADE, IMMUNE and
IMMUNE2 -> IMMUNE, DEFLECT, ABSORB, REFLECT; on a hit, block -> BLOCK, absorb -> ABSORB, crit ->
CRITICAL, else NORMAL.

### 1.6 `HealInfo` (Unit.h:385)

`m_healer`, `m_target`, `m_heal`, `m_healBeforeTakenMods`, `m_effectiveHeal` (heal not wasted
as overheal), `m_absorb`, `m_spellInfo`, `m_schoolMask`, `m_hitMask`. `AbsorbHeal` reduces both
heal and effective heal.

### 1.7 `ProcEventInfo` (Unit.h:442; ctor Unit.cpp:294)

The proc event: `_actor` (who acts), `_actionTarget`, `_procTarget` (whose auras are being
tested), `_typeMask` (`PROC_FLAG_*`), `_spellTypeMask` (`PROC_SPELL_TYPE_*`), `_spellPhaseMask`
(`PROC_SPELL_PHASE_*`), `_hitMask` (`PROC_HIT_*`), `_cooldown`, `_spell`, `_damageInfo`,
`_healInfo`, `_triggeredByAuraSpell`, `_procAuraEffectIndex`, optional `_chance`. `GetSpellInfo`
(Unit.cpp:301) and `GetSchoolMask` (315) read from the spell, damage or heal.

### 1.8 `CalcDamageInfo` (Unit.h:485)

One melee swing being computed: `attacker`, `target`, `damages[MAX_ITEM_PROTO_DAMAGES]` each
with `damageSchoolMask`, `damage`, `absorb`, `resist`; `blocked_amount`, `HitInfo`,
`TargetState` (`VictimState`), `attackType`, `procAttacker`, `procVictim`, `cleanDamage`,
`hitOutCome`.

### 1.9 `SpellNonMeleeDamage` (Unit.h:510)

One spell hit: `target`, `attacker`, `spellInfo`, `damage`, `overkill`, `schoolMask`, `absorb`,
`resist`, `physicalLog`, `unused`, `blocked`, `HitInfo`, `cleanDamage`.

### 1.10 `SpellPeriodicAuraLogInfo` (Unit.h:533)

One periodic tick for the log: `auraEff`, `damage`, `overDamage`, `absorb`, `resist`,
`multiplier`, `critical`.

### 1.11 The Player, Creature and Guardian stat overrides (StatSystem.cpp)

These are the subclasses' answers to the virtual stat functions `Unit` declares
(`UpdateStats`, `UpdateAllStats`, `UpdateResistances`, `UpdateArmor`, `UpdateMaxHealth`,
`UpdateMaxPower`, `UpdateAttackPowerAndDamage`, `CalculateMinMaxDamage`). The Player fields they
use: `m_baseSpellPower`, `m_baseSpellDamage`, `m_baseSpellHealing`, `m_baseFeralAP`,
`m_baseManaRegen`, `m_baseHealthRegen`, `m_spellPenetrationItemMod`, `m_realParry`,
`m_realDodge`, `m_Expertise`, `m_OffhandExpertise`. The Creature fields: from the creature
template, `BaseVariance`, `RangeVariance`, `DamageModifier`, `speed_run`.

---

## 2. The enumerations

Enums defined in this part's files. Enums the unit uses but that are defined elsewhere
(`AuraType`, `Powers`, `Stats`, `SpellSchools`, `SpellImmunity`, `ProcFlags`, `PROC_HIT_*`,
`AuraStateType`, `AuraInterruptFlags`, `AuraRemoveMode`, `DiminishingGroup`, `Mechanics`,
`DispelType`, `SpellMissInfo`) are in `SharedDefines.h` and `SpellAuraDefines.h`, outside this
part; see the gaps.

### 2.1 UnitDefines.h

**`UnitBytes1Offsets`** (UnitDefines.h:24), 4 values. Byte offsets inside `UNIT_FIELD_BYTES_1`.
- `UNIT_BYTES_1_OFFSET_STAND_STATE` - stand state byte.
- `UNIT_BYTES_1_OFFSET_PET_TALENTS` - pet talent points byte.
- `UNIT_BYTES_1_OFFSET_VIS_FLAG` - visibility flags byte (`UnitStandFlags`).
- `UNIT_BYTES_1_OFFSET_ANIM_TIER` - animation tier byte (`UnitBytes1_Flags`).

**`UnitStandStateType`** (UnitDefines.h:33), 10 values.
- `UNIT_STAND_STATE_STAND` - standing; stun forces it for players (Unit.cpp:14046).
- `UNIT_STAND_STATE_SIT` - sitting; a sitting victim is always crit by melee (Unit.cpp CalculateMeleeDamage).
- `UNIT_STAND_STATE_SIT_CHAIR` - in a chair.
- `UNIT_STAND_STATE_SLEEP` - lying.
- `UNIT_STAND_STATE_SIT_LOW_CHAIR` - low chair.
- `UNIT_STAND_STATE_SIT_MEDIUM_CHAIR` - medium chair.
- `UNIT_STAND_STATE_SIT_HIGH_CHAIR` - high chair.
- `UNIT_STAND_STATE_DEAD` - dead pose.
- `UNIT_STAND_STATE_KNEEL` - kneeling.
- `UNIT_STAND_STATE_SUBMERGED` - submerged.

**`UnitStandFlags`** (UnitDefines.h:48), 6 values.
- `UNIT_STAND_FLAGS_UNK1` - unknown.
- `UNIT_STAND_FLAGS_CREEP` - creeping (stealth look).
- `UNIT_STAND_FLAGS_UNTRACKABLE` - cannot be tracked.
- `UNIT_STAND_FLAGS_UNK4` - unknown.
- `UNIT_STAND_FLAGS_UNK5` - unknown.
- `UNIT_STAND_FLAGS_ALL` - mask of all.

**`UnitBytes1_Flags`** (UnitDefines.h:59), 6 values.
- `UNIT_BYTE1_FLAG_GROUND` - on the ground.
- `UNIT_BYTE1_FLAG_ALWAYS_STAND` - never sits.
- `UNIT_BYTE1_FLAG_HOVER` - hovers.
- `UNIT_BYTE1_FLAG_FLY` - flies.
- `UNIT_BYTE1_FLAG_SUBMERGED` - submerged.
- `UNIT_BYTE1_FLAG_ALL` - mask.

**`ShapeshiftForm`** (UnitDefines.h:70), 31 values. Forms a unit takes; content names, listed
whole as the brief asks.
- `FORM_NONE` 0 - no form.
- `FORM_CAT` 1 - cat.
- `FORM_TREE` 2 - tree.
- `FORM_TRAVEL` 3 - travel.
- `FORM_AQUA` 4 - aquatic.
- `FORM_BEAR` 5 - bear.
- `FORM_AMBIENT` 6 - ambient.
- `FORM_GHOUL` 7 - ghoul.
- `FORM_DIREBEAR` 8 - dire bear.
- `FORM_STEVES_GHOUL` 9 - ghoul variant.
- `FORM_THARONJA_SKELETON` 0xA - skeleton.
- `FORM_TEST_OF_STRENGTH` 0xB - test form.
- `FORM_BLB_PLAYER` 0xC - special.
- `FORM_SHADOW_DANCE` 0xD - shadow dance.
- `FORM_CREATUREBEAR` 0xE - creature bear.
- `FORM_CREATURECAT` 0xF - creature cat.
- `FORM_GHOSTWOLF` 0x10 - ghost wolf; cannot proc melee-based procs as attacker (Unit.cpp:12385).
- `FORM_BATTLESTANCE` 0x11 - stance.
- `FORM_DEFENSIVESTANCE` 0x12 - stance.
- `FORM_BERSERKERSTANCE` 0x13 - stance.
- `FORM_TEST` 0x14 - test.
- `FORM_ZOMBIE` 0x15 - zombie.
- `FORM_METAMORPHOSIS` 0x16 - metamorphosis.
- `FORM_UNDEAD` 0x19 - undead.
- `FORM_MASTER_ANGLER` 0x1A - angler.
- `FORM_FLIGHT_EPIC` 0x1B - fast flight.
- `FORM_SHADOW` 0x1C - shadow form.
- `FORM_FLIGHT` 0x1D - flight.
- `FORM_STEALTH` 0x1E - stealth.
- `FORM_MOONKIN` 0x1F - moonkin.
- `FORM_SPIRITOFREDEMPTION` 0x20 - post-death spirit form.

**`ShapeshiftFlags`** (UnitDefines.h:105), 17 values. Per-form rules from the form's data.
- `SHAPESHIFT_FLAG_STANCE` - a stance: allows actions otherwise blocked in forms.
- `SHAPESHIFT_FLAG_NOT_TOGGLEABLE` - cannot be toggled off (not implemented).
- `SHAPESHIFT_FLAG_PERSIST_ON_DEATH` - survives death (not implemented).
- `SHAPESHIFT_FLAG_CAN_NPC_INTERACT` - may talk to NPCs.
- `SHAPESHIFT_FLAG_DONT_USE_WEAPON` - weapon not used (not implemented).
- `SHAPESHIFT_FLAG_AGILITY_ATTACK_BONUS` - attack power from agility.
- `SHAPESHIFT_FLAG_CAN_USE_EQUIPPED_ITEMS` - not implemented.
- `SHAPESHIFT_FLAG_CAN_USE_ITEMS` - not implemented.
- `SHAPESHIFT_FLAG_DONT_AUTO_UNSHIFT` - handled by the client.
- `SHAPESHIFT_FLAG_CONSIDERED_DEAD` - not implemented.
- `SHAPESHIFT_FLAG_CAN_ONLY_CAST_SHAPESHIFT_SPELLS` - not implemented.
- `SHAPESHIFT_FLAG_STANCE_CANCEL_AT_FLIGHTMASTER` - not implemented.
- `SHAPESHIFT_FLAG_NO_EMOTE_SOUNDS` - not implemented.
- `SHAPESHIFT_FLAG_NO_TRIGGER_TELEPORT` - not implemented.
- `SHAPESHIFT_FLAG_CANNOT_CHANGE_EQUIPPED_ITEMS` - not implemented.
- `SHAPESHIFT_FLAG_RESUMMON_PETS_ON_UNSHIFT` - not implemented.
- `SHAPESHIFT_FLAG_CANNOT_USE_GAME_OBJECTS` - not implemented.

**`SheathState`** (UnitDefines.h:127), 3 values.
- `SHEATH_STATE_UNARMED` - weapons put away.
- `SHEATH_STATE_MELEE` - melee weapon drawn.
- `SHEATH_STATE_RANGED` - ranged weapon drawn.

**`UnitPVPStateFlags`** (UnitDefines.h:137), 8 values.
- `UNIT_BYTE2_FLAG_PVP` - flagged for PvP.
- `UNIT_BYTE2_FLAG_UNK1` - unknown.
- `UNIT_BYTE2_FLAG_FFA_PVP` - free-for-all PvP.
- `UNIT_BYTE2_FLAG_SANCTUARY` - in a sanctuary.
- `UNIT_BYTE2_FLAG_UNK4` - unknown.
- `UNIT_BYTE2_FLAG_UNK5` - unknown.
- `UNIT_BYTE2_FLAG_UNK6` - unknown.
- `UNIT_BYTE2_FLAG_UNK7` - unknown.

**`UnitRename`** (UnitDefines.h:150), 2 values.
- `UNIT_CAN_BE_RENAMED` - pet may be renamed.
- `UNIT_CAN_BE_ABANDONED` - pet may be abandoned.

**`UnitTypeMask`** (UnitDefines.h:156), 11 values. What kind of controlled unit this is.
- `UNIT_MASK_NONE` - plain unit.
- `UNIT_MASK_SUMMON` - a summon.
- `UNIT_MASK_MINION` - a minion (has an owner slot).
- `UNIT_MASK_GUARDIAN` - a guardian (own stat system, StatSystem.cpp:1189).
- `UNIT_MASK_TOTEM` - a totem.
- `UNIT_MASK_PET` - a pet.
- `UNIT_MASK_VEHICLE` - a vehicle.
- `UNIT_MASK_PUPPET` - possessed puppet.
- `UNIT_MASK_HUNTER_PET` - hunter pet (focus, happiness).
- `UNIT_MASK_CONTROLABLE_GUARDIAN` - controllable guardian.
- `UNIT_MASK_ACCESSORY` - vehicle accessory.

**`UnitState`** (UnitDefines.h:171), 30 bit values plus composite masks. Server-side state bits
(`m_state`).
- `UNIT_STATE_DIED` 0x1 - fake death state (unit is dead for its own logic).
- `UNIT_STATE_MELEE_ATTACKING` - auto-attacking in melee.
- `UNIT_STATE_CHARMED` - charmed.
- `UNIT_STATE_STUNNED` - stunned.
- `UNIT_STATE_ROAMING` - roaming movement.
- `UNIT_STATE_CHASE` - chasing.
- `UNIT_STATE_FLEEING` 0x80 - fleeing (fear).
- `UNIT_STATE_IN_FLIGHT` - on a taxi path.
- `UNIT_STATE_FOLLOW` - following.
- `UNIT_STATE_ROOT` - rooted.
- `UNIT_STATE_CONFUSED` - confused.
- `UNIT_STATE_DISTRACTED` - distracted.
- `UNIT_STATE_ISOLATED` - area auras do not affect others.
- `UNIT_STATE_ATTACK_PLAYER` - has attacked a player (contested PvP, Unit.cpp:13291).
- `UNIT_STATE_CASTING` 0x8000 - casting a non-melee spell.
- `UNIT_STATE_POSSESSED` - possessed.
- `UNIT_STATE_CHARGING` - charging.
- `UNIT_STATE_JUMPING` - jumping.
- `UNIT_STATE_MOVE` 0x100000 - moving.
- `UNIT_STATE_ROTATING` - rotating.
- `UNIT_STATE_EVADE` - evading; no threat is added (Unit.cpp:11204).
- `UNIT_STATE_ROAMING_MOVE` - roaming, moving.
- `UNIT_STATE_CONFUSED_MOVE` - confused, moving.
- `UNIT_STATE_FLEEING_MOVE` - fleeing, moving.
- `UNIT_STATE_CHASE_MOVE` - chasing, moving.
- `UNIT_STATE_FOLLOW_MOVE` - following, moving.
- `UNIT_STATE_IGNORE_PATHFINDING` - pathfinding skipped.
- `UNIT_STATE_NO_ENVIRONMENT_UPD` - no environment update.
- `UNIT_STATE_NO_COMBAT_MOVEMENT` 0x40000000 - no combat movement.
- `UNIT_STATE_LOGOUT_TIMER` 0x80000000 - logout immobilisation (`SetRooted`, Unit.cpp:14082).
- Composites: `UNIT_STATE_ALL_STATE_SUPPORTED`; `UNIT_STATE_UNATTACKABLE` = IN_FLIGHT;
  `UNIT_STATE_MOVING` = the *_MOVE bits; `UNIT_STATE_CONTROLLED` = CONFUSED|STUNNED|FLEEING;
  `UNIT_STATE_LOST_CONTROL` = CONTROLLED|JUMPING|CHARGING; `UNIT_STATE_SIGHTLESS` =
  LOST_CONTROL|EVADE; `UNIT_STATE_CANNOT_AUTOATTACK` = LOST_CONTROL|CASTING;
  `UNIT_STATE_CANNOT_TURN` = LOST_CONTROL|ROTATING|ROOT; `UNIT_STATE_NOT_MOVE` =
  ROOT|STUNNED|DIED|DISTRACTED; `UNIT_STATE_IGNORE_ANTISPEEDHACK`; `UNIT_STATE_ALL_STATE`.

**`ClassContext`** (UnitDefines.h:231), 18 values. The situation in which `IsClass` is asked,
so a script can answer differently per situation.
- `CLASS_CONTEXT_NONE` - no context.
- `CLASS_CONTEXT_INIT` - initialisation.
- `CLASS_CONTEXT_TELEPORT` - teleport.
- `CLASS_CONTEXT_QUEST` - quest.
- `CLASS_CONTEXT_STATS` - stat formulas (StatSystem.cpp:366 and on).
- `CLASS_CONTEXT_TAXI` - taxi.
- `CLASS_CONTEXT_SKILL` - skills.
- `CLASS_CONTEXT_TALENT_POINT_CALC` - talent points.
- `CLASS_CONTEXT_ABILITY` - abilities (Kill, Unit.cpp:13722).
- `CLASS_CONTEXT_ABILITY_REACTIVE` - reactive abilities (Unit.cpp:12413).
- `CLASS_CONTEXT_PET` - pets.
- `CLASS_CONTEXT_PET_CHARM` - charmed pets.
- `CLASS_CONTEXT_EQUIP_RELIC` - relic slot.
- `CLASS_CONTEXT_EQUIP_SHIELDS` - shields.
- `CLASS_CONTEXT_EQUIP_ARMOR_CLASS` - armor class.
- `CLASS_CONTEXT_WEAPON_SWAP` - weapon swap.
- `CLASS_CONTEXT_GRAVEYARD` - graveyard.
- `CLASS_CONTEXT_CLASS_TRAINER` - trainer.

**`UnitFlags`** (UnitDefines.h:254), 33 values (with NONE).
- `UNIT_FLAG_NONE` - none.
- `UNIT_FLAG_SERVER_CONTROLLED` - movement controlled by the server.
- `UNIT_FLAG_NON_ATTACKABLE` - cannot be attacked.
- `UNIT_FLAG_DISABLE_MOVE` - cannot move.
- `UNIT_FLAG_PLAYER_CONTROLLED` - controlled by a player (the code says use IMMUNE_TO_PC instead for immunity).
- `UNIT_FLAG_RENAME` - pet may be renamed.
- `UNIT_FLAG_PREPARATION` - arena preparation.
- `UNIT_FLAG_UNK_6` - unknown.
- `UNIT_FLAG_NOT_ATTACKABLE_1` - not attackable variant.
- `UNIT_FLAG_IMMUNE_TO_PC` - disables combat and assist with player-controlled units (`SetImmuneToPC` ends combat, Unit.cpp:10382).
- `UNIT_FLAG_IMMUNE_TO_NPC` - the same toward NPCs (Unit.cpp:10403).
- `UNIT_FLAG_LOOTING` - looting animation.
- `UNIT_FLAG_PET_IN_COMBAT` - pet in combat.
- `UNIT_FLAG_PVP` - PvP flagged.
- `UNIT_FLAG_SILENCED` - silenced.
- `UNIT_FLAG_CANNOT_SWIM` - cannot swim.
- `UNIT_FLAG_SWIMMING` - swimming.
- `UNIT_FLAG_NON_ATTACKABLE_2` - set by the MOD_UNATTACKABLE aura.
- `UNIT_FLAG_PACIFIED` - cannot attack; AttackerStateUpdate returns (Unit.cpp:2760).
- `UNIT_FLAG_STUNNED` - stunned (SetStunned, Unit.cpp:14042).
- `UNIT_FLAG_IN_COMBAT` 0x80000 - in combat.
- `UNIT_FLAG_TAXI_FLIGHT` - on a taxi.
- `UNIT_FLAG_DISARMED` - main hand disarmed (`CanUseAttackType`, Unit.h:1000).
- `UNIT_FLAG_CONFUSED` - confused.
- `UNIT_FLAG_FLEEING` - fleeing.
- `UNIT_FLAG_POSSESSED` - possessed or rotation disabled (Unit.cpp:14154).
- `UNIT_FLAG_NOT_SELECTABLE` - cannot be targeted.
- `UNIT_FLAG_SKINNABLE` - can be skinned; cleared on respawn (Unit.cpp:11173).
- `UNIT_FLAG_MOUNT` - mounted.
- `UNIT_FLAG_UNK_28` - unknown.
- `UNIT_FLAG_PREVENT_EMOTES_FROM_CHAT_TEXT` - no chat emotes.
- `UNIT_FLAG_SHEATHE` - sheathed.
- `UNIT_FLAG_IMMUNE` 0x80000000 - immune to damage.

**`UnitFlags2`** (UnitDefines.h:293), 19 named values plus NONE and UNUSED_6 (21 enumerators).
- `UNIT_FLAG2_NONE` - none.
- `UNIT_FLAG2_FEIGN_DEATH` - feigning death.
- `UNIT_FLAG2_HIDE_BODY` - body hidden.
- `UNIT_FLAG2_IGNORE_REPUTATION` - reputation ignored for hostility.
- `UNIT_FLAG2_COMPREHEND_LANG` - understands all languages.
- `UNIT_FLAG2_MIRROR_IMAGE` - mirror image display.
- `UNIT_FLAG2_DO_NOT_FADE_IN` - no fade-in.
- `UNIT_FLAG2_FORCE_MOVEMENT` - forced movement.
- `UNIT_FLAG2_DISARM_OFFHAND` - off hand disarmed.
- `UNIT_FLAG2_DISABLE_PRED_STATS` - predicted stats disabled.
- `UNIT_FLAG2_DISARM_RANGED` 0x400 - ranged disarmed.
- `UNIT_FLAG2_REGENERATE_POWER` - regenerates power.
- `UNIT_FLAG2_RESTRICT_PARTY_INTERACTION` - party interaction restricted.
- `UNIT_FLAG2_PREVENT_SPELL_CLICK` - no spell click.
- `UNIT_FLAG2_ALLOW_ENEMY_INTERACT` - enemies may interact.
- `UNIT_FLAG2_CANNOT_TURN` - cannot turn.
- `UNIT_FLAG2_UNK2` - unknown.
- `UNIT_FLAG2_PLAY_DEATH_ANIM` - plays the death animation.
- `UNIT_FLAG2_ALLOW_CHEAT_SPELLS` - cheat spells allowed.
- `UNIT_FLAG2_UNUSED_6` 0x01000000 - unused.

**`NPCFlags`** (UnitDefines.h:319), 28 values plus `UNIT_NPC_FLAG_VENDOR_MASK`. What services an
NPC offers.
- `UNIT_NPC_FLAG_NONE` - none.
- `UNIT_NPC_FLAG_GOSSIP` - talks.
- `UNIT_NPC_FLAG_QUESTGIVER` - gives quests.
- `UNIT_NPC_FLAG_UNK1` - unknown.
- `UNIT_NPC_FLAG_UNK2` - unknown.
- `UNIT_NPC_FLAG_TRAINER` - trainer.
- `UNIT_NPC_FLAG_TRAINER_CLASS` - class trainer.
- `UNIT_NPC_FLAG_TRAINER_PROFESSION` - profession trainer.
- `UNIT_NPC_FLAG_VENDOR` - vendor.
- `UNIT_NPC_FLAG_VENDOR_AMMO` - ammo vendor.
- `UNIT_NPC_FLAG_VENDOR_FOOD` - food vendor.
- `UNIT_NPC_FLAG_VENDOR_POISON` - poison vendor.
- `UNIT_NPC_FLAG_VENDOR_REAGENT` - reagent vendor.
- `UNIT_NPC_FLAG_REPAIR` - repairs.
- `UNIT_NPC_FLAG_FLIGHTMASTER` - flight master.
- `UNIT_NPC_FLAG_SPIRITHEALER` - spirit healer.
- `UNIT_NPC_FLAG_SPIRITGUIDE` - spirit guide.
- `UNIT_NPC_FLAG_INNKEEPER` - innkeeper.
- `UNIT_NPC_FLAG_BANKER` - banker.
- `UNIT_NPC_FLAG_PETITIONER` - petitions.
- `UNIT_NPC_FLAG_TABARDDESIGNER` - tabards.
- `UNIT_NPC_FLAG_BATTLEMASTER` - battlemaster.
- `UNIT_NPC_FLAG_AUCTIONEER` - auctioneer.
- `UNIT_NPC_FLAG_STABLEMASTER` - stable master.
- `UNIT_NPC_FLAG_GUILD_BANKER` - guild banker.
- `UNIT_NPC_FLAG_SPELLCLICK` - spell click.
- `UNIT_NPC_FLAG_PLAYER_VEHICLE` - player vehicle.
- `UNIT_NPC_FLAG_MAILBOX` - mailbox.

**`UnitMoveType`** (UnitDefines.h:354), 9 values. Index of `m_speed_rate` and the base-speed
tables.
- `MOVE_WALK` - walk; only slows apply (Unit.cpp:10887).
- `MOVE_RUN` - run; speed auras, mounted variants.
- `MOVE_RUN_BACK` - backwards; only slows.
- `MOVE_SWIM` - swim; strongest swim aura.
- `MOVE_SWIM_BACK` - swim back; only slows.
- `MOVE_TURN_RATE` - turn rate.
- `MOVE_FLIGHT` - flight.
- `MOVE_FLIGHT_BACK` - flight back; only slows.
- `MOVE_PITCH_RATE` - pitch rate.

**`MovementFlags`** (UnitDefines.h:369), 32 enumerators (NONE plus 31 bits) and masks.
- `MOVEMENTFLAG_NONE` - none.
- `MOVEMENTFLAG_FORWARD` - moving forward.
- `MOVEMENTFLAG_BACKWARD` - moving back.
- `MOVEMENTFLAG_STRAFE_LEFT` - strafe left.
- `MOVEMENTFLAG_STRAFE_RIGHT` - strafe right.
- `MOVEMENTFLAG_LEFT` - turning left.
- `MOVEMENTFLAG_RIGHT` - turning right.
- `MOVEMENTFLAG_PITCH_UP` - pitch up.
- `MOVEMENTFLAG_PITCH_DOWN` - pitch down.
- `MOVEMENTFLAG_WALKING` - walking.
- `MOVEMENTFLAG_ONTRANSPORT` - on a transport.
- `MOVEMENTFLAG_DISABLE_GRAVITY` - no gravity.
- `MOVEMENTFLAG_ROOT` - rooted; never sent with moving bits (Unit.cpp:14115).
- `MOVEMENTFLAG_FALLING` - falling.
- `MOVEMENTFLAG_FALLING_FAR` - falling far.
- `MOVEMENTFLAG_PENDING_STOP` - pending stop.
- `MOVEMENTFLAG_PENDING_STRAFE_STOP` - pending strafe stop.
- `MOVEMENTFLAG_PENDING_FORWARD` - pending forward.
- `MOVEMENTFLAG_PENDING_BACKWARD` - pending backward.
- `MOVEMENTFLAG_PENDING_STRAFE_LEFT` - pending strafe left.
- `MOVEMENTFLAG_PENDING_STRAFE_RIGHT` - pending strafe right.
- `MOVEMENTFLAG_PENDING_ROOT` - pending root.
- `MOVEMENTFLAG_SWIMMING` - swimming.
- `MOVEMENTFLAG_ASCENDING` - ascending.
- `MOVEMENTFLAG_DESCENDING` - descending.
- `MOVEMENTFLAG_CAN_FLY` - can fly.
- `MOVEMENTFLAG_FLYING` - flying.
- `MOVEMENTFLAG_SPLINE_ELEVATION` - spline elevation.
- `MOVEMENTFLAG_SPLINE_ENABLED` - on a spline.
- `MOVEMENTFLAG_WATERWALKING` - water walking.
- `MOVEMENTFLAG_FALLING_SLOW` - feather fall.
- `MOVEMENTFLAG_HOVER` - hovering.
- Masks: `MOVEMENTFLAG_MASK_MOVING`, `MOVEMENTFLAG_MASK_TURNING`, `MOVEMENTFLAG_MASK_MOVING_FLY`,
  `MOVEMENTFLAG_MASK_PLAYER_ONLY`, `MOVEMENTFLAG_MASK_MOVING_OR_TURN`,
  `MOVEMENTFLAG_MASK_HAS_PLAYER_STATUS_OPCODE`.

**`MovementFlags2`** (UnitDefines.h:427), 17 values.
- `MOVEMENTFLAG2_NONE` - none.
- `MOVEMENTFLAG2_NO_STRAFE` - cannot strafe.
- `MOVEMENTFLAG2_NO_JUMPING` - cannot jump.
- `MOVEMENTFLAG2_UNK3` - unknown.
- `MOVEMENTFLAG2_FULL_SPEED_TURNING` - turns at full speed.
- `MOVEMENTFLAG2_FULL_SPEED_PITCHING` - pitches at full speed.
- `MOVEMENTFLAG2_ALWAYS_ALLOW_PITCHING` - may always pitch.
- `MOVEMENTFLAG2_UNK7` - unknown.
- `MOVEMENTFLAG2_UNK8` - unknown.
- `MOVEMENTFLAG2_UNK9` - unknown.
- `MOVEMENTFLAG2_UNK10` - unknown.
- `MOVEMENTFLAG2_INTERPOLATED_MOVEMENT` - interpolated movement.
- `MOVEMENTFLAG2_INTERPOLATED_TURNING` - interpolated turning.
- `MOVEMENTFLAG2_INTERPOLATED_PITCHING` - interpolated pitching.
- `MOVEMENTFLAG2_UNK14` - unknown.
- `MOVEMENTFLAG2_UNK15` - unknown.
- `MOVEMENTFLAG2_UNK16` - unknown.

**`SplineFlags`** (UnitDefines.h:448), 33 values. Spline movement options.
- `SPLINEFLAG_NONE` - none.
- `SPLINEFLAG_FORWARD` - forward.
- `SPLINEFLAG_BACKWARD` - backward.
- `SPLINEFLAG_STRAFE_LEFT` - strafe left.
- `SPLINEFLAG_STRAFE_RIGHT` - strafe right.
- `SPLINEFLAG_TURN_LEFT` - turn left.
- `SPLINEFLAG_TURN_RIGHT` - turn right.
- `SPLINEFLAG_PITCH_UP` - pitch up.
- `SPLINEFLAG_PITCH_DOWN` - pitch down.
- `SPLINEFLAG_DONE` - finished.
- `SPLINEFLAG_FALLING` - falling.
- `SPLINEFLAG_NO_SPLINE` - no spline.
- `SPLINEFLAG_TRAJECTORY` - parabolic trajectory.
- `SPLINEFLAG_WALK_MODE` - walk.
- `SPLINEFLAG_FLYING` - flying.
- `SPLINEFLAG_KNOCKBACK` - knockback.
- `SPLINEFLAG_FINAL_POINT` - face a point at end.
- `SPLINEFLAG_FINAL_TARGET` - face a target at end.
- `SPLINEFLAG_FINAL_FACING` - face an angle at end.
- `SPLINEFLAG_CATMULL_ROM` - smoothed path.
- `SPLINEFLAG_CYCLIC` - cyclic path.
- `SPLINEFLAG_ENTER_CYCLE` - enters the cycle.
- `SPLINEFLAG_ANIMATION_TIER` - animation tier change.
- `SPLINEFLAG_FROZEN` - frozen.
- `SPLINEFLAG_TRANSPORT` - on transport.
- `SPLINEFLAG_TRANSPORT_EXIT` - leaving transport.
- `SPLINEFLAG_UNKNOWN7` - unknown.
- `SPLINEFLAG_UNKNOWN8` - unknown.
- `SPLINEFLAG_ORIENTATION_INVERTED` - inverted orientation.
- `SPLINEFLAG_USE_PATH_SMOOTHING` - path smoothing.
- `SPLINEFLAG_ANIMATION` - animation.
- `SPLINEFLAG_UNCOMPRESSED_PATH` - uncompressed path.
- `SPLINEFLAG_UNKNOWN10` - unknown.

**`SplineType`** (UnitDefines.h:485), 5 values.
- `SPLINETYPE_NORMAL` - normal.
- `SPLINETYPE_STOP` - stop.
- `SPLINETYPE_FACING_SPOT` - face a spot.
- `SPLINETYPE_FACING_TARGET` - face a target.
- `SPLINETYPE_FACING_ANGLE` - face an angle.

### 2.2 Unit.h

**`VictimState`** (Unit.h:83), 9 values. What happened to the victim of a swing.
- `VICTIMSTATE_INTACT` - unaffected (a miss).
- `VICTIMSTATE_HIT` - hit.
- `VICTIMSTATE_DODGE` - dodged.
- `VICTIMSTATE_PARRY` - parried.
- `VICTIMSTATE_INTERRUPT` - interrupted.
- `VICTIMSTATE_BLOCKS` - fully blocked.
- `VICTIMSTATE_EVADES` - evaded.
- `VICTIMSTATE_IS_IMMUNE` - immune (school immunity, CalculateMeleeDamage).
- `VICTIMSTATE_DEFLECTS` - deflected.

**`HitInfo`** (Unit.h:96), 26 values. Bits describing a swing for the client and the hit mask.
- `HITINFO_NORMALSWING` 0 - plain swing.
- `HITINFO_DEBUG` - the packet carries debug chances.
- `HITINFO_AFFECTS_VICTIM` - victim was affected.
- `HITINFO_OFFHAND` - off-hand swing.
- `HITINFO_UNK2` - unknown.
- `HITINFO_MISS` - missed.
- `HITINFO_FULL_ABSORB` - fully absorbed.
- `HITINFO_PARTIAL_ABSORB` - partly absorbed.
- `HITINFO_FULL_RESIST` - fully resisted.
- `HITINFO_PARTIAL_RESIST` - partly resisted.
- `HITINFO_CRITICALHIT` - critical.
- `HITINFO_ROLLED_DODGE` 0x400 - the victim could dodge and the chance was rolled.
- `HITINFO_ROLLED_PARRY` 0x800 - the victim could parry and the chance was rolled.
- `HITINFO_ROLLED_BLOCK` 0x1000 - the victim could block and the chance was rolled.
- `HITINFO_BLOCK` 0x2000 - damage blocked; implies ROLLED_BLOCK.
- `HITINFO_NO_FLOATING_TEXT` 0x4000 - no world text for a 0-damage hit (with a melee spell).
- `HITINFO_BLOOD_SPURT` 0x8000 - extra blood for large hits on players.
- `HITINFO_GLANCING` 0x10000 - glancing blow.
- `HITINFO_CRUSHING` 0x20000 - crushing blow.
- `HITINFO_NO_ANIMATION` 0x40000 - no animation (with a melee spell).
- `HITINFO_PVP` 0x80000 - both sides player-controlled.
- `HITINFO_DUEL` 0x100000 - duel; implies PVP.
- `HITINFO_SWINGNOHITSOUND` 0x200000 - no hit sound.
- `HITINFO_CRITICAL_BLOCK` 0x400000 - critical block (twice the blocked amount); implies BLOCK.
- `HITINFO_RAGE_GAIN` 0x800000 - rage gained.
- `HITINFO_FAKE_DAMAGE` 0x1000000 - damage animation with no damage.

**`UnitModifierFlatType`** (Unit.h:128), 2 values plus end.
- `BASE_VALUE` 0 - flat added before the base percent.
- `TOTAL_VALUE` 1 - flat added after the base percent, before the total percent.
- `MODIFIER_TYPE_FLAT_END` 3 - array bound.

**`UnitModifierPctType`** (Unit.h:135), 2 values plus end.
- `BASE_PCT` 0 - multiplier on (base + BASE_VALUE).
- `TOTAL_PCT` 1 - multiplier on the whole.
- `MODIFIER_TYPE_PCT_END` 2 - array bound.

**`WeaponDamageRange`** (Unit.h:142), 2 values plus end.
- `MINDAMAGE` - minimum.
- `MAXDAMAGE` - maximum.
- `MAX_WEAPON_DAMAGE_RANGE` - bound.

**`UnitMods`** (Unit.h:150), 25 values plus `UNIT_MOD_END` and the range synonyms
`UNIT_MOD_STAT_START/END`, `UNIT_MOD_RESISTANCE_START/END`, `UNIT_MOD_POWER_START/END`. Each is
one modifier slot (flat base, flat total, pct base, pct total). `UpdateUnitMod`
(Unit.cpp:11643) routes each to its recompute.
- `UNIT_MOD_STAT_STRENGTH` - stat; -> `UpdateStats(STAT_STRENGTH)`.
- `UNIT_MOD_STAT_AGILITY` - stat.
- `UNIT_MOD_STAT_STAMINA` - stat.
- `UNIT_MOD_STAT_INTELLECT` - stat.
- `UNIT_MOD_STAT_SPIRIT` - stat.
- `UNIT_MOD_HEALTH` - max health; -> `UpdateMaxHealth`.
- `UNIT_MOD_MANA` - max power; -> `UpdateMaxPower(POWER_MANA)`.
- `UNIT_MOD_RAGE` - max power.
- `UNIT_MOD_FOCUS` - max power.
- `UNIT_MOD_ENERGY` - max power.
- `UNIT_MOD_HAPPINESS` - max power.
- `UNIT_MOD_RUNE` - max power.
- `UNIT_MOD_RUNIC_POWER` - max power.
- `UNIT_MOD_ARMOR` - armor; -> `UpdateArmor`.
- `UNIT_MOD_RESISTANCE_HOLY` - resistance; -> `UpdateResistances(school)`.
- `UNIT_MOD_RESISTANCE_FIRE` - resistance.
- `UNIT_MOD_RESISTANCE_NATURE` - resistance.
- `UNIT_MOD_RESISTANCE_FROST` - resistance.
- `UNIT_MOD_RESISTANCE_SHADOW` - resistance.
- `UNIT_MOD_RESISTANCE_ARCANE` - resistance.
- `UNIT_MOD_ATTACK_POWER` - melee AP; -> `UpdateAttackPowerAndDamage(false)`.
- `UNIT_MOD_ATTACK_POWER_RANGED` - ranged AP; -> `UpdateAttackPowerAndDamage(true)`.
- `UNIT_MOD_DAMAGE_MAINHAND` - main-hand damage; -> `UpdateDamagePhysical(BASE_ATTACK)`.
- `UNIT_MOD_DAMAGE_OFFHAND` - off-hand damage; TOTAL_PCT starts at 0.5 (ctor).
- `UNIT_MOD_DAMAGE_RANGED` - ranged damage.

**`BaseModGroup`** (Unit.h:187), 4 values plus end. Player-only percentage groups.
- `CRIT_PERCENTAGE` - melee main-hand crit.
- `RANGED_CRIT_PERCENTAGE` - ranged crit.
- `OFFHAND_CRIT_PERCENTAGE` - off-hand crit.
- `SHIELD_BLOCK_VALUE` - shield block value.
- `BASEMOD_END` - bound.

**`BaseModType`** (Unit.h:196), 2 values.
- `FLAT_MOD` - flat part (from auras).
- `PCT_MOD` - percent part (crit: from agility, StatSystem.cpp:684).

**`DeathState`** (Unit.h:204), 5 values.
- `Alive` - alive.
- `JustDied` - just died; health forced to 0 (Unit.cpp:11955).
- `Corpse` - corpse.
- `Dead` - dead (player health held at 1, Unit.cpp:11957).
- `JustRespawned` - respawned this tick.

**`WeaponAttackType`** (Unit.h:216), 3 values plus end.
- `BASE_ATTACK` - main hand.
- `OFF_ATTACK` - off hand.
- `RANGED_ATTACK` - ranged.
- `MAX_ATTACK` - bound.

**`CombatRating`** (Unit.h:224), 25 values. Rating slots, converted to percent by the player.
- `CR_WEAPON_SKILL` - weapon skill.
- `CR_DEFENSE_SKILL` - defense skill.
- `CR_DODGE` - dodge.
- `CR_PARRY` - parry.
- `CR_BLOCK` - block.
- `CR_HIT_MELEE` - melee hit.
- `CR_HIT_RANGED` - ranged hit.
- `CR_HIT_SPELL` - spell hit.
- `CR_CRIT_MELEE` - melee crit.
- `CR_CRIT_RANGED` - ranged crit.
- `CR_CRIT_SPELL` - spell crit.
- `CR_HIT_TAKEN_MELEE` - melee hit taken.
- `CR_HIT_TAKEN_RANGED` - ranged hit taken.
- `CR_HIT_TAKEN_SPELL` - spell hit taken.
- `CR_CRIT_TAKEN_MELEE` - resilience vs melee (ApplyResilience, Unit.cpp:14835).
- `CR_CRIT_TAKEN_RANGED` - resilience vs ranged.
- `CR_CRIT_TAKEN_SPELL` - resilience vs spells.
- `CR_HASTE_MELEE` - melee haste.
- `CR_HASTE_RANGED` - ranged haste.
- `CR_HASTE_SPELL` - spell haste.
- `CR_WEAPON_SKILL_MAINHAND` - main-hand skill.
- `CR_WEAPON_SKILL_OFFHAND` - off-hand skill.
- `CR_WEAPON_SKILL_RANGED` - ranged skill.
- `CR_EXPERTISE` - expertise.
- `CR_ARMOR_PENETRATION` - armor penetration.

**`DamageEffectType`** (Unit.h:255), 6 values. What kind of damage event, which decides what
breaks and what bonuses apply.
- `DIRECT_DAMAGE` - weapon damage.
- `SPELL_DIRECT_DAMAGE` - spell direct damage.
- `DOT` - periodic; no pushback (DealDamage); coefficient uses duration/15000 (Unit.cpp:13220).
- `HEAL` - heal.
- `NODAMAGE` - applied without interrupts and aura breaks (used for shared damage, Unit.cpp:990-1360).
- `SELF_DAMAGE` - self damage.

**`DiminishingLevels`** (Unit.h:270), 6 names over 5 values.
- `DIMINISHING_LEVEL_1` 0 - full duration.
- `DIMINISHING_LEVEL_2` 1 - 50% (or 65% for taunt).
- `DIMINISHING_LEVEL_3` 2 - 25% (or 42.25% for taunt).
- `DIMINISHING_LEVEL_IMMUNE` 3 - 0%.
- `DIMINISHING_LEVEL_4` 3 - taunt only: 27.4625%.
- `DIMINISHING_LEVEL_TAUNT_IMMUNE` 4 - taunt only: 0%.

**`MeleeHitOutcome`** (Unit.h:292), 9 values.
- `MELEE_HIT_EVADE` - victim evades; damage zeroed.
- `MELEE_HIT_MISS` - miss; damage zeroed.
- `MELEE_HIT_DODGE` - dodge; damage moved to clean damage.
- `MELEE_HIT_BLOCK` - block; shield value subtracted.
- `MELEE_HIT_PARRY` - parry; damage moved to clean damage.
- `MELEE_HIT_GLANCING` - glancing; reduced.
- `MELEE_HIT_CRIT` - critical; doubled plus mods.
- `MELEE_HIT_CRUSHING` - crushing; x1.5.
- `MELEE_HIT_NORMAL` - normal.

**`ExtraAttackSpells`** (Unit.h:298), 2 values. Spell ids handled as extra-attack sources:
`SPELL_SWORD_SPECIALIZATION` 16459, `SPELL_HACK_AND_SLASH` 66923.

**`CurrentSpellTypes`** (Unit.h:556), 4 values. Slots of `m_currentSpells`.
- `CURRENT_MELEE_SPELL` 0 - next-swing spell.
- `CURRENT_GENERIC_SPELL` 1 - cast-time spell.
- `CURRENT_CHANNELED_SPELL` 2 - channel.
- `CURRENT_AUTOREPEAT_SPELL` 3 - auto-repeat (shoot, wand).

**`ReactStates`** (Unit.h:567), 3 values. `REACT_PASSIVE` - never attacks; `REACT_DEFENSIVE` -
attacks attackers; `REACT_AGGRESSIVE` - attacks hostiles.

**`CommandStates`** (Unit.h:574), 4 values. `COMMAND_STAY`, `COMMAND_FOLLOW`, `COMMAND_ATTACK`,
`COMMAND_ABANDON` - pet commands.

**`SearchMethod`**, 2 values. `MatchAll`, `MatchAny` - aura-presence queries.

**`DualWieldMode`** (Unit.h:590), 3 values. `AUTO`, `DISABLED`, `ENABLED`.

**`ReactiveType`** (Unit.h:620), 4 values plus `MAX_REACTIVE`. Timed reactive windows (5000 ms).
- `REACTIVE_DEFENSE` - after dodge, parry or block: raises `AURA_STATE_DEFENSE`.
- `REACTIVE_HUNTER_PARRY` - after a parry for one class: raises `AURA_STATE_HUNTER_PARRY`.
- `REACTIVE_OVERPOWER` - attacker after a dodge: a combo point; cleared at expiry.
- `REACTIVE_WOLVERINE_BITE` - pet after a crit: a combo point; cleared at expiry.

**`SpellCooldownFlags`** (Unit.h:631), 3 values. `SPELL_COOLDOWN_FLAG_NONE`,
`SPELL_COOLDOWN_FLAG_INCLUDE_GCD`, `SPELL_COOLDOWN_FLAG_INCLUDE_EVENT_COOLDOWNS`.

**`SpeedOpcodeIndex`**, 3 values. `PC` (to the controlling client), `NPC` (broadcast),
`ACK_RESPONSE`.

### 2.3 StatSystem.cpp

No enums are defined there. It holds per-class constant tables: `m_diminishing_k[MAX_CLASSES]`
(StatSystem.cpp:711), `miss_cap` (728), `parry_cap` (755), `dodge_cap` (801).

---

## 3. The order of work

### 3.1 The unit's tick: `Unit::Update` (Unit.cpp:510-646)

1. Script hook `OnUnitUpdate`.
2. `WorldObject::Update`; delayed relocation and AI-notify events.
3. `_UpdateSpells(diff)` (Unit.cpp:3729): auto-repeat spell; clear finished `m_currentSpells`;
   take a snapshot of owned auras and call `UpdateOwner` on each (durations, periodic ticks);
   remove expired auras (`AURA_REMOVE_BY_EXPIRE`) and channelled auras whose caster stopped
   (`CANCEL`); push changed visible-aura slots to the client; `_DeleteRemovedAuras`.
4. Combat timer: for players and pets, when the CombatManager holds no PvP combat, count down
   `m_CombatTimer`; at zero, `ClearInCombat`.
5. `m_combatManager.Update(diff)`.
6. Extra attacks are processed.
7. Attack timers: decrement each `m_attackTimer` unless a cast with
   `DO_NOT_RESET_COMBAT_TIMERS` holds them.
8. `UpdateReactives(diff)` (Unit.cpp:12948): count down reactive windows; on expiry drop the aura
   state or the combo points.
9. Health aura states: `AURA_STATE_HEALTHLESS_20_PERCENT`, `HEALTHLESS_35_PERCENT`,
   `HEALTH_ABOVE_75_PERCENT` set or cleared from the health percent.
10. Spline movement and the motion master.

### 3.2 A melee swing: `AttackerStateUpdate` (Unit.cpp:2760-2857)

1. Return if pacified, if `UNIT_STATE_CANNOT_AUTOATTACK` or a cast prevents it (unless an
   extra attack), if the victim is dead, or without line of sight.
2. `AtTargetAttacked(victim)` (Unit.cpp:11212): engage both sides and owners, tap the creature,
   PvP flagging, remove `ENTER_PVP_COMBAT` interrupt auras.
3. Remove own auras with interrupt flag `MELEE_ATTACK`.
4. If a next-swing spell is queued in `CURRENT_MELEE_SPELL`, it is cast instead (a no-power
   failure falls back to a swing).
5. `GetMeleeHitRedirectTarget` (Unit.cpp:7948).
6. `CalculateMeleeDamage` (Unit.cpp:1678-2018):
   1. Proc flags: attacker `DONE_MELEE_AUTO_ATTACK | DONE_MAINHAND/OFFHAND_ATTACK`, victim
      `TAKEN_MELEE_AUTO_ATTACK`.
   2. If the victim is school-immune: `VICTIMSTATE_IS_IMMUNE`, stop.
   3. For each damage index (index 0, and others only for players):
      `CalculateDamage` (Unit.cpp:3174, random between min and max) ->
      `MeleeDamageBonusDone` (Unit.cpp:9924) -> `MeleeDamageBonusTaken` (Unit.cpp:10114) ->
      script `ModifyMeleeDamage` -> AI hook -> armor (`CalcArmorReducedDamage`, Unit.cpp:2229)
      if the school is reduced by armor.
   4. `RollMeleeOutcomeAgainst` (Unit.cpp:2996); a sitting victim turns the roll into a crit.
   5. Apply the outcome: evade/miss zero; crit x2 plus crit-damage mods; parry/dodge move to
      clean damage; block subtracts the shield value spread over indices, a full block sets
      `BLOCKS`; glancing reduces; crushing x1.5.
   6. `HITINFO_AFFECTS_VICTIM`; resilience (`ApplyResilience`, Unit.cpp:14814); then per index
      `CalcAbsorbResist` (Unit.cpp:2340) with the `TAKEN_DAMAGE` proc bit; set absorb/resist
      hit-info bits.
7. `DealDamageMods` (Unit.cpp:980): a dead, flying or evading victim converts all damage to
   absorb.
8. `SendAttackStateUpdate` (Unit.cpp:6664): the client's swing message.
9. `DealMeleeDamage` (Unit.cpp:2020-2142): emotes; parry haste on the parrying victim; per index
   `DealDamage`; rage on block/dodge/parry; daze from behind; `CastItemCombatSpell`;
   `DealDamageShieldDamage` (Unit.cpp:2144) for the victim's damage shields.
10. `ProcSkillsAndAuras` (Unit.cpp:6554).

### 3.3 The outcome roll: `RollMeleeOutcomeAgainst` (Unit.cpp:2996-3172)

A single roll 0..10000 compared to a running sum, in this order:
1. Evade (victim evading).
2. Miss (`MeleeSpellMissChance`, Unit.cpp:14875).
3. Dodge: not from behind for players; minus expertise; plus `MOD_COMBAT_RESULT_CHANCE`; plus
   `MOD_ENEMY_DODGE`; zero if the victim casts or is controlled; adjusted by skill difference
   (4 per point, in hundredths).
4. Parry: front only, same adjustments.
5. Block: front only.
6. Glancing: player or player pet versus higher level: (10 + defense - skill) * 100, capped 4000.
7. Crushing: creature attacker 4+ levels above: diff * 200 - 1500.
8. Crit: unless the creature flag forbids crits.
9. Normal.
Script hook `OnBeforeRollMeleeOutcomeAgainst` can alter the chances first.

### 3.4 Spell damage: `CalculateSpellDamageTaken` then `DealSpellDamage` (Unit.cpp:1505-1676)

1. Script `ModifySpellDamageTaken`; AI `OnCalculateSpellDamageReceived`.
2. Armor unless `IGNORE_DAMAGE_TAKEN_MODIFIERS`.
3. By damage class:
   - Melee/ranged: block roll (`isSpellBlocked`, Unit.cpp:3287); crit = 200% plus
     `MOD_ATTACKER_*_CRIT_DAMAGE`, `MOD_CRIT_DAMAGE_BONUS`, `MOD_CRIT_PERCENT_VERSUS`, spellmod
     `CRIT_DAMAGE_BONUS`; block = shield value (x2 on a critical block, `isBlockCritical`,
     Unit.cpp:3313); resilience.
   - Magic/none: `SpellCriticalDamageBonus` (Unit.cpp:9160) on crit; resilience.
4. `CalcAbsorbResist`.
5. `DealSpellDamage` (Unit.cpp:1652) calls `DealDamage(..., SPELL_DIRECT_DAMAGE, ...)`.

The bonuses are applied by the spell code before this step: `SpellDamageBonusDone`
(Unit.cpp:8506), then `SpellDamageBonusTaken` (Unit.cpp:8680).

### 3.5 Damage landing: `DealDamage` (Unit.cpp:990-1360)

1. Script `DealDamage` hook; AI `DamageTaken` (victim) and `DamageDealt` (attacker);
   `OnDamage`; pets of the victim's owner get `OwnerAttackedBy`.
2. A victim with god mode returns 0. A pet victim gets `AttackedBy`.
3. Unless `NODAMAGE`:
   - Melee or non-holy spell: `DealDamageShieldDamage` path is reached from melee.
   - Remove the victim's auras with interrupt flag `TAKE_DAMAGE` unless the spell has
     `DAMAGE_DOESNT_BREAK_AURAS`.
   - Damage fully absorbed and a player victim casting with `ABORT_ON_DMG`: interrupt.
   - `SHARE_DAMAGE_PCT` auras: the share is computed, passed through `CalcAbsorbResist`, and
     dealt to the aura caster as `NODAMAGE`.
4. Rage for the attacker from weapon damage.
5. Damage 0: rage from absorbed damage; return 0.
6. Duel: clamp to health - 1. Loot recipient; `LowerPlayerDamageReq`. Sparring clamp.
7. If health <= damage: `Kill` (Unit.cpp:13583).
8. Otherwise: `ModifyHealth(-damage)`; remove auras with interrupt flag `DIRECT_DAMAGE`;
   creature: leash extension and `AddThreat(attacker, damage)`; player: durability on hit;
   rage for the victim; spell pushback for a player victim (generic cast: `ABORT_ON_DMG`
   interrupts, otherwise `PUSH_BACK` delays; channel with `CHANNEL_FLAG_DELAY` gets
   `DelayedChannel`), skipped for `TREAT_AS_PERIODIC`, `DONT_CAUSE_SPELL_PUSHBACK` and `DOT`;
   duel end.

### 3.6 Absorb and resist: `CalcAbsorbResist` (Unit.cpp:2340-2695)

1. Partial resist: non-physical damage (holy only against creatures), not binary, not
   `NO_CAST_LOG`. Effective resistance from `GetEffectiveResistChance` (Unit.cpp:2302); eleven
   bins of 10% each with fixed probabilities; the drawn bin's share is resisted.
   `SCHOOLMASK_NORMAL_WITH_MAGIC` takes the smaller of armor and resist.
2. Ignore-absorb percent from `MOD_TARGET_ABSORB_SCHOOL` and its ability variant, clamped 0-100.
3. `SCHOOL_ABSORB` auras, sorted by `AbsorbAuraOrderPred`: script absorb hooks; absorb up to the
   amount; reduce the aura amount; at 0 remove with `AURA_REMOVE_BY_ENEMY_SPELL`.
4. `MANA_SHIELD` auras: absorb costs mana (amount times multiplier); limited by mana.
5. Unless this is already a split: `SPLIT_DAMAGE_FLAT` then `SPLIT_DAMAGE_PCT` (script split
   hook) to an alive caster, each logged, proc'd and dealt with `DealDamage`.

### 3.7 Healing

1. `SpellHealingBonusDone` (Unit.cpp:9324) and `SpellHealingBonusTaken` (Unit.cpp:9444).
2. Crit: `SpellCriticalHealingBonus` (Unit.cpp:9199).
3. `HealBySpell` (Unit.cpp:8139): script hook; `CalcHealAbsorb` (Unit.cpp:2697, `SCHOOL_HEAL_ABSORB`
   auras, remove expired); `DealHeal` (Unit.cpp:7843: AI hooks, `ModifyHealth`, `OnHeal`);
   `SendHealSpellLog`.
4. Energize: `EnergizeBySpell` (Unit.cpp:8166): `ModifyPower`; threat of half the amount, except
   happiness.

### 3.8 Applying an aura (the unit's side)

1. `AddAura(spellInfo, effMask, target)` (Unit.cpp:14765): `IsImmunedToSpell` on the whole spell;
   drop each effect for which `IsImmunedToSpellEffect`; `Aura::TryRefreshStackOrCreate`; then
   `ApplyForTargets`. `AddAura(spellId, target)` (14750) refuses a dead target unless passive or
   `ALLOW_DEAD_TARGET`.
2. Refresh path: `_TryStackingOrRefreshingExistingAura` (Unit.cpp:4386).
3. New path: `_AddAura` (Unit.cpp:4445): insert into `m_ownedAuras`;
   `_RemoveNoStackAurasDueToAura`; single-target registration removes the caster's previous
   single-target aura.
4. `_CreateAuraApplication` (Unit.cpp:4484): refuse a dead target unless death-persistent or
   dead-allowed; add to `m_interruptableAuras`, `m_auraStateAuras`; `_ApplyForTarget`.
5. `_ApplyAura` (Unit.cpp:4536): no-stack removal again; raise the aura state; stand up for
   `NOT_SEATED`; `HandleAuraSpecificMods`; `_ApplyAuraEffect` (4522) for each effect, which
   registers it in `m_modAuras` (`_RegisterAuraEffect`, 4721) and runs the effect handler;
   `OnAuraApply` hooks.

### 3.9 Removing an aura

`_UnapplyAura` (Unit.cpp:4582-4675): set the remove mode; erase from `m_appliedAuras`;
interrupt list; aura state cleared if no other aura holds it; `_Remove`; `_UnapplyForTarget`;
unhandle each effect; a passive totem aura removed by expiry kills the totem; aura-specific
mods; script `OnAuraRemove` and AI hooks.

### 3.10 Death

1. `Kill(killer, victim)` (Unit.cpp:13583-13914):
   1. Return if the victim has no health.
   2. Reward decision: creature must have taken enough damage and not have rewards disabled;
      the reward player is the loot recipient or a group member in range.
   3. If rewarded: party-kill message, loot generation, group looter,
      `RewardPlayerAndGroupAtKill`.
   4. Procs, before death and combat stop so death-removed auras still proc: owner of a pet or
      totem killer gets `PROC_FLAG_KILL`; killer gets `KILL`, victim `KILLED`; victim gets
      `PROC_FLAG_DEATH`.
   5. Killing-blow achievement.
   6. Spirit-of-redemption branch: auras removed, combat stopped, a form cast instead of
      death.
   7. Otherwise `setDeathState(JustDied)`.
   8. Pet `KilledUnit`. Player victim: PvP death flag, durability loss, killer AI `KilledUnit`,
      duel end. Creature victim: lootable flag, killer AI `KilledUnit`, `JustDied`, summoner
      notification, kill credit, instance bind.
   9. Outdoor PvP, battlefield, battleground kill handlers; achievements; script hooks
      `OnPlayerPVPKill`, `OnPlayerCreatureKill`, `OnPlayerKilledByCreature`, `OnUnitDeath`.
2. `setDeathState(s)` (Unit.cpp:11123): store the state; for any non-alive state:
   `CombatStop`, clear combo holders, interrupt casts, unsummon totems, release controlled
   units, `RemoveAllAurasOnDeath`. For `JustDied`: clear reactives and diminishing returns,
   idle the motion, drop hover, stop moving, health 0, power 0, emote 0, zone script
   `OnUnitDeath`. For `JustRespawned`: clear skinnable.

### 3.11 Crowd control: `SetControlled` (Unit.cpp:13916-14032)

Apply: if the state bit is new, set it, then STUNNED -> `SetStunned(true)`; ROOT -> `SetRooted`
unless stunned; CONFUSED -> stop melee, `SetConfused`, stop casting, unless stunned; FLEEING ->
the same with `SetFeared`, unless stunned or confused.
Remove: only if no aura of that kind remains (`HasStunAura`, `HasRootAura`, `HasConfuseAura`,
`HasFearAura`; a database-rooted creature stays rooted); clear the bit and undo; then re-assert
by priority: stun over everything; else root, and confusion over fear (fear source = the fear
aura's caster or an attacker).

### 3.12 Stat recompute

`HandleStatFlatModifier` / `ApplyStatPctModifier` / `SetStat*Modifier` (Unit.cpp:11553-11619)
change one slot of one unit mod and call `UpdateUnitMod` (Unit.cpp:11643), which calls the
subclass's `UpdateStats` / `UpdateArmor` / `UpdateMaxHealth` / `UpdateMaxPower` /
`UpdateResistances` / `UpdateAttackPowerAndDamage` / `UpdateDamagePhysical`.

`Player::UpdateStats(stat)` (StatSystem.cpp:97): set the stat from `GetTotalStatValue`; then
strength -> shield block value; agility -> armor, crits, dodge; stamina -> max health; intellect
-> max mana, spell crits, armor; then attack power where a stat feeds it; spell damage and
healing display; mana regen; ratings that derive from this stat.
`Player::UpdateAllStats` (StatSystem.cpp:205): all stats, armor, AP, max health, max powers,
ratings, crits, spell crits, defense mods, block value, spell bonus, mana regen, expertise,
armor penetration, resistances.

---

## 4. The rules

### 4.1 Unit mods: how flat and percent combine

- One formula everywhere (Unit.cpp:11786-11818, StatSystem.cpp):
  `value = ((base + BASE_VALUE) * BASE_PCT + TOTAL_VALUE) * TOTAL_PCT`.
  `GetTotalStatValue` adds the create stat to the base; `GetTotalAuraModValue` has no base.
  If `TOTAL_PCT <= 0` the result is 0.
- Flat slots add and subtract (`HandleStatFlatModifier`, Unit.cpp:11553). Percent slots
  multiply by `(1 + pct/100)` (`ApplyStatPctModifier` with `AddPct`, Unit.cpp:11579); the
  setters overwrite (Unit.cpp:11603, 11612) and are used by recompute-from-auras functions.
- `m_canModifyStats` false suspends recompute while items and auras are bulk applied
  (StatSystem.cpp:1004-1026).
- Physical damage done: `UpdateDamageDoneMods` (Unit.cpp:11706) sets TOTAL_VALUE of the damage
  mod to the sum of `MOD_DAMAGE_DONE` for physical school that fits the weapon;
  `UpdateDamagePctDoneMods` (Unit.cpp:11742) sets TOTAL_PCT to the product of
  `MOD_DAMAGE_PERCENT_DONE` times 0.5 for off hand times `MOD_OFFHAND_DAMAGE_PCT`.

### 4.2 Aura-modifier aggregation (Unit.cpp:5964-6188)

Every query reads `m_modAuras[type]`:
- `GetTotalAuraModifier`: sum; but for auras in a spell group with the "same effect" stack rule,
  only the highest of the group counts.
- `GetTotalAuraMultiplier`: product of `(1 + amount/100)`; same group rule.
- `GetMaxPositiveAuraModifier` / `GetMaxNegativeAuraModifier`: the largest positive / most
  negative amount.
- Variants filter by misc mask, misc value, or spell affect mask.
Where each is used names the stacking rule of a quantity: for example speed uses the max positive
increase, the product of "always" auras, the max "not stack" bonus, and the strongest slow
(Unit.cpp:10875-11048).

### 4.3 Stacking and replacing (Unit.cpp:4301-4721)

- Exclusive-highest groups: `IsHighestExclusiveAura` / `IsHighestExclusiveAuraEffect`
  (Unit.cpp:4325-4384) compare the absolute amount; tie -> effect count; tie -> duration, -1
  (permanent) wins. A new higher aura removes the others; a lower one removes itself
  (`_RemoveNoStackAurasDueToAura`, Unit.cpp:4698).
- Otherwise `_RemoveNoStackAurasDueToAura` removes every existing aura that `!CanStackWith` the
  new one.
- Refresh (`_TryStackingOrRefreshingExistingAura`, Unit.cpp:4386): unless the spell may occupy
  several slots, look for the same spell from the same caster (`SINGLE_AURA_STACK` ignores the
  caster; passives and enchant procs match by item); a different effect mask recreates; base
  points are updated; `ModStackAmount(1)`.
- Single-target auras: a caster holds at most one; casting another removes the first
  (Unit.cpp:4445).

### 4.4 Charges, stacks and dispel

- Dispel (`RemoveAurasDueToSpellByDispel`, Unit.cpp:4969): script `OnDispel`; if the spell has
  `DISPEL_REMOVES_CHARGES` the charges drop, otherwise the stacks drop by the number removed,
  remove mode `ENEMY_SPELL`; `AfterDispel`.
- Steal (`RemoveAurasDueToSpellBySteal`, Unit.cpp:5033): the stolen aura's duration is capped at
  2 minutes.
- What can be dispelled (`GetDispellableAuraList`, Unit.cpp:5648): visible, non-passive; magic
  dispel takes positive auras from enemies and negative from friends; banish-type only by
  `NO_IMMUNITIES` dispels; the count is charges if any, else stacks.
- Raid-jumping charges (Unit.cpp:13443, 13532): the aura keeps 1 charge; the remaining jumps go
  to the next target as its charges.

### 4.5 Durations and diminishing returns (Unit.cpp:11352-11490)

- `GetDiminishing(group)`: level 1 if never hit; if no aura of the group is on and the last left
  over 15000 ms ago, reset to level 1; otherwise the stored level.
- `IncrDiminishing(group)`: +1 up to the group's max level; a new group starts at level 2 (the
  next application).
- `ApplyDiminishingToDuration`: permanent (-1) or no group -> unchanged; a limit duration (PvP
  limit) applies when target and source are players (or creature flag `ALL_DIMINISH`); taunt
  group: 1.0, 0.65, 0.4225, 0.274625, 0 (creature flag `OBEYS_TAUNT_DIMINISHING_RETURNS`
  only); other groups, when the group type is player-only and the target is a player (or
  flagged), or the type is all: 1.0, 0.5, 0.25, 0.
- `ApplyDiminishingAura(group, apply)`: counts the auras of the group on; when the last leaves,
  `hitTime` is set (the 15 s window starts then).
- Death clears all (`ClearDiminishings`, Unit.cpp:11146).

### 4.6 Immunity (Unit.cpp:915, 9605-9922, 10206)

- Store: `m_spellImmune[kind]` multimap value -> granting spell. `ApplySpellImmune`
  (Unit.cpp:10206) inserts or erases one entry; spell id 0 is added only once per type.
- `IsImmunedToSpell(spellInfo, caster)` order (Unit.cpp:9776-9846): the spell's id in the ID
  list; the ID allow list; `NO_IMMUNITIES` attribute bypasses; dispel type; mechanic; then all
  effects (`IsImmunedToSpellEffect` for each: immune to all -> immune; with
  `NO_PARTIAL_IMMUNITY` any one -> immune); then school, unless `NO_SCHOOL_IMMUNITIES`.
- `IsImmunedToSpellEffect` (Unit.cpp:9858): effect type; effect mechanic; aura type (STATE);
  `MOD_IMMUNE_AURA_APPLY_SCHOOL` for harmful effects.
- Damage immunity: `IsImmunedToDamage(mask)` / `(spellInfo)` (Unit.cpp:9653, 9672);
  `IsImmunedToSchool` (9714); `HasSchoolImmunityForMask` (9626) honors school-immunity-piercing
  and `IgnoresSchoolImmunityFromFriendlyCaster` (9614); periodic ticks
  `IsImmunedToAuraPeriodicTick` (9736).
- Mechanic resist chance: `GetMechanicResistChance` (Unit.cpp:3320) = max of
  `MOD_MECHANIC_RESISTANCE` for the spell's mechanics.

### 4.7 Interruption

- Aura interrupt: `m_interruptMask` is the OR of every interruptable aura's
  `AuraInterruptFlags`, plus the channelled spell's `ChannelInterruptFlags` while channelling
  (`UpdateInterruptMask`, Unit.cpp:892). Events remove matching auras via
  `RemoveAurasWithInterruptFlags` (Unit.cpp:5215), which also interrupts the channel. Events
  named in this part: `MELEE_ATTACK` (swing), `TAKE_DAMAGE` and `DIRECT_DAMAGE` (damage),
  `ENTER_PVP_COMBAT`, `LEAVE_COMBAT` (`AtExitCombat`), `MOUNT`, `NOT_MOUNTED`.
- Crowd control broken by damage: `HasBreakableByDamageCrowdControlAura` (Unit.cpp:967):
  confuse, fear, stun, root, transform with `TAKE_DAMAGE`.
- Spell slots (`SetCurrentCastedSpell`, Unit.cpp:3868): a generic cast interrupts the
  auto-repeat and channel unless flagged; a channel interrupts generic and auto-repeat; an
  auto-repeat is refused while generic or channel run; sets `UNIT_STATE_CASTING`.
- `IsMovementPreventedByCasting` (Unit.cpp:4086), `IsActionPreventedByCasting` (4110).

### 4.8 Procs

- `ProcSkillsAndAuras` (Unit.cpp:6554): first `ProcSkillsAndReactives` for actor and victim;
  then the spell-type mask: CAST and FINISH phases use all types; heal -> HEAL; damage ->
  DAMAGE; else NO_DMG_HEAL; then `actor->TriggerAurasProcOnEvent`.
- `ProcSkillsAndReactives` (Unit.cpp:12376): skipped while the player loads; for melee-based
  procs on the hit phase: skill gains (not against player-owned units); reactive aura states and
  combo points on dodge, parry, block, crit; a ghost-wolf attacker procs nothing melee-based.
- `createProcFlags` (Unit.cpp:12302): spell damage class -> proc flags: magic and none split by
  positive/negative; melee -> `DONE_SPELL_MELEE_DMG_CLASS` plus main/off hand; ranged ->
  auto-attack or ranged-spell flags; wands; no spell -> melee auto attack.
- `TriggerAurasProcOnEvent` (Unit.cpp:12508): build the actor's event (procTarget = actionTarget)
  and collect actor auras that pass `GetProcEffectMask`; also the spell-mod owner's auras used by
  this spell; build the target's event (procTarget = self); collect; then fire actor's, then
  target's.
- `GetProcAurasTriggeredOnEvent` (Unit.cpp:12465): for each applied aura, if the proc mask is
  non-zero, `PrepareProcToTrigger` (charges and cooldown) and queue; otherwise, with
  `PROC_COOLDOWN_ON_FAILURE`, start the proc cooldown anyway.
- Firing (Unit.cpp:12544): skip removed applications; a spell with procs disabled raises
  `m_procDeep` for the whole batch; `INSTANT_TARGET_PROCS` raises it around one aura; procs
  fired while `m_procDeep` > 0 are suppressed (`SetCantProc`, Unit.cpp:13306).
- Chance helpers: `GetWeaponProcChance` (Unit.cpp:10237); `GetPPMProcChance` = weapon speed *
  PPM / 600, with spellmod `PROC_PER_MINUTE` (Unit.cpp:10248).
- Kill and death procs (Unit.cpp:13698-13711): `KILL`, `KILLED`, `DEATH`, fired before death
  removes auras.

### 4.9 Damage formulas and caps

- Armor (Unit.cpp:2229): armor + `MOD_TARGET_RESISTANCE` (negative), spellmod `IGNORE_ARMOR`,
  `MOD_ABILITY_IGNORE_TARGET_RESIST`, player armor penetration (capped); armor >= 0;
  `levelModifier` = level, above 59 plus 4.5*(level-59); `tmp = 0.1 * armor / (8.5 *
  levelModifier + 40)`; `reduction = tmp / (1 + tmp)`, clamped 0..0.75; result = ceil(damage
  * (1 - reduction)), minimum 0.
- Effective resist (Unit.cpp:2302): resistance + target-resistance mods - penetration, + 5 per
  level of difference for creatures (not for binary spells); constant: 50 at level <= 20; 50 +
  (level-20)*2.5 to 60; 150 + (level-60)*(level-67.5) above; ratio resist/(resist+constant),
  capped 0.75.
- Crit damage (Unit.cpp:9160): melee and ranged +100%, spells +50%, plus crit-damage mods.
- Glancing: damage * (1 - 0.1 * min(level difference, 3)) region per the outcome code.
- Crushing: x1.5.
- Miss (Unit.cpp:14875): victim base miss 5 (`GetUnitMissChance`, 3576); +19 if dual wielding
  without a next-swing spell; skill difference: vs players 0.04/pt (0.02 when favouring), vs
  creatures above 10 points 1 + (d-10)*0.4 else d*0.1; minus spellmod hit; minus hit chance;
  clamp 0..60.
- Creature defenses: dodge 5 (boss 5.85) (3529); parry 5, boss 13.4 (3546); block 5 (3591);
  crit 5 plus `WEAPON_CRIT_PERCENT` and `CRIT_PCT` (3617); minimum 0.
- Resilience (Unit.h:1270-1283; Unit.cpp:15049): melee/ranged/spell damage reduction = rating
  bonus * 2.0, cap 100; crit damage = rating * 2.2, cap 33; applies only to players and
  player-owned creatures (Unit.cpp:14814); pets use the owner's ratings (15037).
- Shield block value soft/hard cap (Unit.h:1183).
- Spell coefficient (Unit.cpp:13216): `(castTime / 3500) * dotFactor`; cast time clamped
  1500..7000; creature instant 3500; DoT non-channel 3500 and `dotFactor = duration/15000 /
  ticks`; mixed DoT+direct splits by `PtOT`; area halves; leech halves; -5% per extra aura
  effect (Unit.cpp:13098).
- AP to damage: AP/14 * speed (melee normalized: 2.4 one hand, 1.7 dagger, 3.3 two hand, 2.8
  ranged, fist 2.4; Unit.cpp:13238).
- Rage (Unit.cpp:15674): conversion = 0.0091107836*L^2 + 3.225598133*L + 4.2652911 (+13.27 per
  level above 70); attacker: (damage/c*7.5 + speed factor)/2, capped at twice the first term,
  plus `MOD_RAGE_FROM_DAMAGE_DEALT`; victim: damage/c*2.5; times config rate; stored x10.
- Healing done (Unit.cpp:9238-9572): pct = max negative + max positive `MOD_HEALING_DONE_PERCENT`
  and `HOT_PCT`; flat `MOD_HEALING` times coefficient (default 1.88 factor); taken mods
  `MOD_HEALING_PCT`, `MOD_HEALING_RECEIVED`; leech and funnel get no bonus.
- AOE damage avoidance (Unit.cpp:15944): product of `MOD_AOE_DAMAGE_AVOIDANCE` (and the creature
  variant for NPC casters) by school.
- Speed (Unit.cpp:10875-11048): `max(nonStack, stack)` then +maxPositive; creature times
  template run speed (player pets 1.15); normalisation cap by `USE_NORMAL_MOVEMENT_SPEED`;
  creatures below 30% health slow by 1.66% per point under 30 (not pets, bosses, snare-immune);
  strongest slow; minimum from `MOD_MINIMUM_SPEED`.
- Health and power clamps: `SetHealth` clamps to max, 0 when just died, 1 for a dead player
  (Unit.cpp:11953); `SetMaxHealth` minimum 1; `SetPower` clamps to max (12041);
  `ModifyHealth`/`ModifyPower` clamp and return the real change (Unit.cpp:10725, 10783).
- Combo points (Unit.cpp:12846): 0..5; a new target resets to the new count.
- Daze from behind (Unit.cpp:2020-2142): 20%, or 0.65*level+0.5 below level 30, adjusted by
  skill, capped 40, config `ENABLE_DAZE`.
- Parry haste (DealMeleeDamage): the parrying unit's swing timer drops by 40% of attack time,
  but not below 20%.

### 4.10 Player stat formulas (StatSystem.cpp)

- Health from stamina: first 20 points 1 each, the rest 10 each (StatSystem.cpp:293). Mana from
  intellect: first 20 1 each, the rest 15 each (303).
- Max health = ((BASE_VALUE + create health) * BASE_PCT + TOTAL_VALUE + stamina bonus) *
  TOTAL_PCT; script `OnPlayerAfterUpdateMaxHealth` (313). Max power alike with the intellect
  bonus for mana (326).
- Armor = (BASE_VALUE * BASE_PCT + agility*2 + TOTAL_VALUE + resistance-of-stat-percent auras)
  * TOTAL_PCT; then AP is recomputed (`MOD_ATTACK_POWER_OF_ARMOR`) (269).
- Resistances = (BASE_VALUE*BASE_PCT + TOTAL_VALUE + stat-percent auras) * TOTAL_PCT (242).
- Attack power base by class and level (347-488, content formulas: e.g. level*3 + str*2 - 20);
  base AP = BASE_VALUE*BASE_PCT; mods = TOTAL_VALUE + AP-of-stat and AP-of-armor auras;
  multiplier = TOTAL_PCT - 1; script hooks before and after (352, 519).
- Weapon min/max = ((weapon + BASE_VALUE + AP/14*speed) * BASE_PCT + TOTAL_VALUE) * TOTAL_PCT;
  forms use level*0.85/1.25*speed; disarm uses 1-2; ranged adds ammo DPS; clamp 0..1e9
  (544-624).
- Block % = 5 + (defense - max skill)*0.04 + `MOD_BLOCK_PERCENT` + rating; config cap
  `Stats.Limits.Block` (95); minimum 0 (633).
- Crit % = flat (auras) + pct (agility) + rating + (weapon skill - max)*0.04; config cap
  `Stats.Limits.Crit` (658).
- Miss from defense, parry, dodge: non-diminishing part + diminishing part * cap / (diminishing
  + cap * k), with per-class `k` and caps (711-838); displayed value is the plain sum, capped by
  config `Stats.Limits.Parry`/`Dodge`.
- Spell crit = intellect crit + `MOD_SPELL_CRIT_CHANCE` + `MOD_CRIT_PCT` +
  `MOD_SPELL_CRIT_CHANCE_SCHOOL` + rating; school NORMAL is 0 (840).
- Hit chances = `MOD_HIT_CHANCE` / `MOD_SPELL_HIT_CHANCE` + rating (871-887). Expertise = rating
  + `MOD_EXPERTISE` for fitting weapons, minimum 0 (895).
- Mana regen (939): prevented by `PREVENT_REGENERATE_POWER`; sqrt(int) * spirit regen *
  `MOD_POWER_REGEN_PERCENT`; mp5 = (`MOD_POWER_REGEN` + base)/5 + stat-based; while casting only
  `MOD_MANA_REGEN_INTERRUPT` percent (capped 100) of the spirit part. Energy regen: 10/s *
  percent mods + flat (973). Rune regen from rune cooldown (983).
- Creature: stats do nothing; health, power, armor, resistances = `GetTotalAuraModValue`;
  AP from the unit mod only; damage = ((weapon + BASE_VALUE + AP/14*variance) * DamageModifier
  * BASE_PCT * speed + TOTAL_VALUE) * TOTAL_PCT (1034-1181).
- Guardian: stats above create stats feed armor (x2 agility), health (x stamina multiplier by
  entry, default 10), mana (x intellect multiplier, default 15); AP 2*str - 20; damage with a
  happiness factor for hunter pets (1189-1402).

### 4.11 Combat state

- `Attack` (Unit.cpp:7073-7233): validity checks; switch target; register in `m_attacking` and
  the victim's `m_attackers`; melee state; creature `EngageWithTarget` and `CallAssistance`;
  off-hand timer starts at 50% delay.
- `EngageWithTarget` (Unit.cpp:7305): threat if the target can hold a threat list, otherwise a
  combat reference.
- `AddThreat` (Unit.cpp:11201): only units that `CanHaveThreatList` (alive, threat manager
  allows, not a vehicle in a battleground, Unit.cpp:11182) and not evading.
- `AtTargetAttacked` (Unit.cpp:11212): as in 3.2.
- `CombatStop` (Unit.cpp:7272), `ClearInCombat` (Unit.cpp:10422), `AtExitCombat` (7352),
  `AtEngage` (7358). `IsInCombatWith` and `IsThreatened` delegate to the managers
  (Unit.cpp:16705, 16712).
- `Creature::SelectVictim` (Unit.cpp:11247): threat-list victim, or for pets the owner's
  attackers; else formation target; else evade (unless someone holds this creature on a threat
  list).

---

## 5. Where the data comes from

| what | source |
|---|---|
| spell definitions (effects, attributes, interrupt flags, mechanics, schools, ranges, durations) | `SpellInfo` from the Spell DBC store plus corrections, via `sSpellMgr->GetSpellInfo` (Unit.cpp:14755) |
| proc entries | `sSpellMgr->GetSpellProcEntry` (Unit.cpp:12479), the spell_proc table |
| spell bonus coefficients | spell_bonus_data table, read by `SpellDamageBonusDone`/`SpellHealingBonusDone` (Unit.cpp:8506, 9324) |
| spell groups and stack rules | spell group tables via SpellMgr (`GetHighestExclusiveSameEffectSpellGroupValue`, Unit.cpp:4301) |
| diminishing group, type and max level | functions of `SpellMgr`/`SpellInfo` (`GetDiminishingReturnsGroupType`, `GetDiminishingReturnsMaxLevel`) |
| creature template: speed, damage modifier, variance, flags_extra, loot id, gold, mechanic immunities | creature_template table and the creature_immunities table (Unit.cpp:10999) |
| creature base stats and health | creature class level stats (read outside this part, into the unit mods) |
| player base stats, health, mana | player class/level stat tables (read outside this part into `m_createStats`, create health/mana) |
| combat ratings to percent | `GetRatingBonusValue` on Player (outside this part; DBC gt tables) |
| speed opcodes | `SetSpeed2Opc_table` in code |
| world config | `CONFIG_DURABILITY_LOSS_IN_PVP`, `RATE_DURABILITY_LOSS_ON_DEATH`, `RATE_POWER_RAGE_INCOME`, `CONFIG_CREATURE_FAMILY_FLEE_DELAY`, `ENABLE_DAZE`, `Stats.Limits.*` |
| formulas and constants | code: armor, resist, rage, crits, defenses, speeds, coefficients, stat bonuses |

Script hooks in this part (`sScriptMgr`): `OnUnitUpdate`; `DealDamage`;
`ModifySpellDamageTaken`; `ModifyMeleeDamage`; `ModifyHealReceived` (HealBySpell);
`OnBeforeRollMeleeOutcomeAgainst`; aura script absorb/split/dispel hooks (`OnDispel`,
`AfterDispel`, `OnAuraApply`, `OnAuraRemove`); `OnPlayerAfterUpdateMaxHealth`,
`OnPlayerAfterUpdateMaxPower`, `OnPlayerBeforeUpdateAttackPowerAndDamage`,
`OnPlayerAfterUpdateAttackPowerAndDamage`; `OnPlayerCreatureKilledByPet`,
`OnPlayerCreatureKillCredit`, `OnPlayerPVPKill`, `OnPlayerCreatureKill`,
`OnPlayerKilledByCreature`, `OnUnitDeath`; `OnUnitSetShapeshiftForm`;
`AnticheatSetRootACKUpd`. AI hooks: `DamageTaken`, `DamageDealt`, `OnCalculateSpellDamageReceived`,
`OnPowerUpdate`, `KilledUnit`, `JustDied`, `SummonedCreatureDies`, `HealReceived`/`HealDone`,
`AttackedBy`, `OwnerAttackedBy`, `EnterEvadeMode`. Zone and instance scripts: `OnUnitDeath`.

---

## 6. Function by function: Unit.cpp

Mechanics functions, in file order. Non-mechanics functions (movement packets, splines,
vehicles, transports, chat, visibility, value-update building) are named at the end.

| lines | function | what it does |
|---|---|---|
| 106-255 | `DamageInfo` constructors | build the proc view of a damage event; map outcomes to hit mask |
| 257-292 | `DamageInfo::Modify/Absorb/Resist/BlockDamage`, `GetHitMask`, `GetUnmitigatedDamage` | clamp-and-subtract mitigation |
| 294-332 | `ProcEventInfo` ctor, `GetSpellInfo`, `GetSchoolMask` | proc event accessors |
| 334-456 | `Unit::Unit` | initialise mods (pct 1, flat 0, off-hand 0.5), weapon damage 1-2, spell crit 5, speeds |
| 458-508 | `Unit::~Unit` | cleanup |
| 510-646 | `Update` | the tick (3.1) |
| 648-655 | `haveOffhandWeapon` | off hand present |
| 769-773 | `resetAttackTimer` | timer = attack time |
| 774-837 | `IsWithinCombatRange`, `IsWithinMeleeRange`, `GetMeleeRange`, `IsWithinRange`, `IsWithinBoundaryRadius` | range checks |
| 878-891 | `getAttackerForHelper` | an attacker to help against |
| 892-902 | `UpdateInterruptMask` | rebuild the interrupt mask |
| 903-914 | `HasAuraTypeWithFamilyFlags` | aura query |
| 915-956 | `IsImmunedToSpell` (effect mask form) | per-effect then school immunity |
| 957-979 | `HasBreakableByDamageAuraType`, `HasBreakableByDamageCrowdControlAura` | CC broken by damage |
| 980-989 | `DealDamageMods` | dead/flying/evading victim -> absorb |
| 990-1364 | `DealDamage` | land damage (3.5) |
| 1365-1371 | `CastStop` | interrupt all spells except one id |
| 1372-1504 | `CastSpell`, `CastCustomSpell` variants | create a Spell and prepare it |
| 1505-1651 | `CalculateSpellDamageTaken` | spell mitigation (3.4) |
| 1652-1677 | `DealSpellDamage` | spell damage to DealDamage |
| 1678-2019 | `CalculateMeleeDamage` | the swing calculation |
| 2020-2143 | `DealMeleeDamage` | land a swing |
| 2144-2197 | `DealDamageShieldDamage` | damage shields hit back |
| 2206-2228 | `IsDamageReducedByArmor` | physical, not ignore-armor, not bleed |
| 2229-2301 | `CalcArmorReducedDamage` | armor formula |
| 2302-2339 | `GetEffectiveResistChance` | resist ratio |
| 2340-2696 | `CalcAbsorbResist` | resist bins, absorbs, mana shield, splits |
| 2697-2759 | `CalcHealAbsorb` | heal absorbs |
| 2760-2858 | `AttackerStateUpdate` | one swing |
| 2859-2947 | `GetMeleeAttackPoint` | melee contact point |
| 2948-2972 | `HandleProcExtraAttackFor`, `AddExtraAttacks` | extra attacks |
| 2973-3173 | `RollMeleeOutcomeAgainst` (2 forms) | outcome table |
| 3174-3229 | `CalculateDamage` | random weapon damage |
| 3230-3250 | `CalculateLevelPenalty` | low-level spell penalty |
| 3251-3286 | `SendMeleeAttackStart/Stop` | client messages |
| 3287-3319 | `isSpellBlocked`, `isBlockCritical` | block checks |
| 3320-3340 | `GetMechanicResistChance` | max mechanic resistance |
| 3341-3513 | `MeleeSpellHitResult` | hit table for melee spells |
| 3514-3528 | `GetDefenseSkillValue` | defense skill |
| 3529-3616 | `GetUnitDodgeChance`, `GetUnitParryChance`, `GetUnitMissChance`, `GetUnitBlockChance` | defenses |
| 3617-3674 | `GetUnitCriticalChance` | melee crit |
| 3675-3719 | `GetWeaponSkillValue` | weapon skill |
| 3720-3728 | `_DeleteRemovedAuras` | free removed auras |
| 3729-3789 | `_UpdateSpells` | spells and auras per tick |
| 3790-3849 | `_UpdateAutoRepeatSpell` | auto-repeat |
| 3850-3867 | `CanSparringWith` | sparring rule |
| 3868-3974 | `SetCurrentCastedSpell` | slot interruption rules |
| 3975-4016 | `InterruptSpell`, `FinishSpell` | stop a slot |
| 4017-4085 | `IsNonMeleeSpellCast`, `InterruptNonMeleeSpells`, `GetFirstCurrentCastingSpell`, `FindCurrentSpellBySpellId`, `GetCurrentSpellCastTime` | casting queries |
| 4086-4129 | `IsMovementPreventedByCasting`, `IsActionPreventedByCasting` | cast blocks |
| 4296-4300 | `DeMorph` | restore display |
| 4301-4385 | `GetHighestExclusiveSameEffectSpellGroupValue`, `IsHighestExclusiveAura`, `IsHighestExclusiveAuraEffect` | exclusive stacking |
| 4386-4444 | `_TryStackingOrRefreshingExistingAura` | refresh or stack |
| 4445-4483 | `_AddAura` | own a new aura |
| 4484-4521 | `_CreateAuraApplication` | apply record |
| 4522-4581 | `_ApplyAuraEffect`, `_ApplyAura` | apply effects |
| 4582-4697 | `_UnapplyAura` (2 forms) | unapply |
| 4698-4729 | `_RemoveNoStackAurasDueToAura`, `_RegisterAuraEffect` | no-stack removal; type index |
| 4730-4935 | `RemoveOwnedAura`, `GetOwnedAura`, `RemoveAura`, `RemoveOwnedAuras`, `RemoveAppliedAuras` | removal primitives |
| 4936-4968 | `RemoveAurasDueToSpell`, `RemoveAuraFromStack` | by spell; one stack |
| 4969-5032 | `RemoveAurasDueToSpellByDispel` | dispel |
| 5033-5118 | `RemoveAurasDueToSpellBySteal` | steal |
| 5119-5319 | `RemoveAurasDueToItemSpell`, `RemoveAurasByType`, `RemoveAurasWithAttribute`, `RemoveNotOwnSingleTargetAuras`, `RemoveAurasWithInterruptFlags`, `RemoveAurasWithFamily`, `RemoveMovementImpairingAuras`, `RemoveAurasWithMechanic`, `RemoveAurasByShapeShift` | removal by criterion |
| 5320-5504 | `RemoveAreaAurasDueToLeaveWorld`, `RemoveAllAuras`, `RemoveArenaAuras`, `RemoveAllAurasOnDeath`, `RemoveAllAurasRequiringDeadTarget`, `RemoveAllAurasExceptType`, `RemoveEvadeAuras` | bulk removal |
| 5505-5536 | `DelayOwnedAuras`, `_RemoveAllAuraStatMods`, `_ApplyAllAuraStatMods` | delay; stat mod bulk |
| 5537-5647 | `GetAuraEffect*`, `GetAuraApplication*`, `GetAura*` | lookups |
| 5648-5710 | `GetDispellableAuraList` | dispellable auras |
| 5711-5963 | `HasAuraEffect`, `GetAuraCount`, `HasAura*`, `IsScriptOverriden`, `GetDiseasesByCaster`, `GetDoTsByCaster` | queries |
| 5964-6189 | `GetTotalAuraModifier`/`Multiplier`/`MaxPositive`/`MaxNegative` and By-variants | aggregation |
| 6190-6268 | `UpdateResistanceBuffModsMod`, `UpdateStatBuffMod` | buff display fields |
| 6269-6454 | dynamic object and game object ownership | owned objects |
| 6455-6553 | `SendSpellNonMeleeReflectLog`, `SendSpellNonMeleeDamageLog` | combat log |
| 6554-6587 | `ProcSkillsAndAuras` | proc entry point |
| 6588-6772 | `SendPeriodicAuraLog`, `SendSpellDamageResist`, `SendSpellDamageImmune`, `SendAttackStateUpdate` | combat messages |
| 6773-6827 | `setPowerType` | change power type and max |
| 6828-7072 | faction and reaction | hostility |
| 7073-7238 | `Attack` | start attacking |
| 7239-7382 | `AttackStop`, `CombatStop`, `CombatStopWithPets`, `EngageWithTarget`, `isAttackingPlayer`, `UpdatePetCombatState`, `AtExitCombat`, `AtEngage`, `RemoveAllAttackers` | combat state |
| 7383-7458 | `ModifyAuraState`, `BuildAuraStateUpdateForTarget`, `HasAuraState` | aura states |
| 7459-7842 | owner, charmer, minion, charm management | control graph |
| 7843-7890 | `DealHeal` | apply a heal |
| 7891-7965 | `RedirectSpellEvent`, `GetMagicHitRedirectTarget`, `GetMeleeHitRedirectTarget` | redirects |
| 7966-8121 | controlled units, raid member pick, vision, totems | control helpers |
| 8122-8177 | `SendHealSpellLog`, `HealBySpell`, `SendEnergizeSpellLog`, `EnergizeBySpell` | heal and energize |
| 8178-8505 | `SpellPctDamageModsDone` | percent done |
| 8506-8679 | `SpellDamageBonusDone` | spell damage done |
| 8680-8781 | `SpellDamageBonusTaken` | spell damage taken |
| 8782-8861 | `processDummyAuras`, `SpellBaseDamageBonusDone`, `SpellBaseDamageBonusTaken` | flat spell power |
| 8862-9159 | `SpellDoneCritChance`, `SpellTakenCritChance` | spell crit |
| 9160-9237 | `SpellCriticalDamageBonus`, `SpellCriticalHealingBonus` | crit multipliers |
| 9238-9604 | `SpellPctHealingModsDone`, `SpellHealingBonusDone`, `SpellHealingBonusTaken`, `SpellBaseHealingBonusDone` | healing bonuses |
| 9605-9923 | immunity functions | see 4.6 |
| 9924-10113 | `MeleeDamageBonusDone` | melee done |
| 10114-10205 | `MeleeDamageBonusTaken` | melee taken |
| 10206-10236 | `ApplySpellImmune` | immunity store |
| 10237-10261 | `GetWeaponProcChance`, `GetPPMProcChance` | proc chance |
| 10262-10381 | `Mount`, `Dismount` | mount state and interrupts |
| 10382-10472 | `SetImmuneToPC`, `SetImmuneToNPC`, `ClearInCombat`, `ClearInPetCombat` | combat flags |
| 10473-10724 | `isTargetableForAttack`, `IsValidAttackTarget`, `_IsValidAttackTarget`, `IsValidAssistTarget`, `_IsValidAssistTarget` | targeting legality |
| 10725-10819 | `ModifyHealth`, `GetHealthGain`, `ModifyPower` | clamped change |
| 10875-11104 | `UpdateSpeed`, `GetSpeed`, `SetSpeed` | speed |
| 11123-11176 | `setDeathState` | death state |
| 11182-11246 | `CanHaveThreatList`, `AddThreat`, `AtTargetAttacked` | threat and engage |
| 11247-11324 | `Creature::SelectVictim` | victim selection |
| 11330-11350 | `ApplyEffectModifiers` | spellmods on effect values |
| 11352-11490 | diminishing functions | see 4.5 |
| 11492-11526 | `GetSpellMaxRangeForTarget`, `GetSpellMinRangeForTarget` | ranges |
| 11553-11705 | unit-mod setters and `UpdateUnitMod` | see 4.1 |
| 11706-11785 | `UpdateDamageDoneMods`, `UpdateDamagePctDoneMods` and All-forms | weapon damage mods |
| 11786-11934 | `GetTotalStatValue`, `GetTotalAuraModValue`, mod-to-school/stat/power maps, `GetTotalAttackPowerValue`, `GetWeaponDamageRange` | totals |
| 11935-12148 | `SetLevel`, `SetHealth`, `SetMaxHealth`, `SetPower`, `SetMaxPower`, `GetCreatePowers` | vitals |
| 12297-12301 | `isFrozen` | frozen aura state |
| 12302-12375 | `createProcFlags` | proc flags from damage class |
| 12376-12464 | `ProcSkillsAndReactives` | skills and reactives |
| 12465-12569 | `GetProcAurasTriggeredOnEvent`, `TriggerAurasProcOnEvent` (3 forms) | aura procs |
| 12570-12600 | `GetSpellModOwner` | player owning spellmods |
| 12710-12761 | stand state, `IsPolymorphed` | |
| 12846-12934 | combo points | 0..5 per target |
| 12935-12991 | `ClearAllReactives`, `UpdateReactives` | reactive windows |
| 12992-13066 | `SelectNearbyTarget`, `SelectNearbyNoTotemTarget` | |
| 13067-13097 | `ApplyAttackTimePercentMod`, `ApplyCastTimePercentMod` | haste |
| 13098-13188 | `GetCastingTimeForBonus` | coefficient time |
| 13216-13262 | `CalculateDefaultCoefficient`, `GetAPMultiplier` | coefficients |
| 13263-13305 | `IsUnderLastManaUseEffect`, `SetContestedPvP` | |
| 13306-13316 | `SetCantProc` | proc depth |
| 13317-13442 | pet auras, tamed pets | |
| 13443-13582 | `HandleAuraRaidProcFromChargeWithValue`, `HandleAuraRaidProcFromCharge` | jumping charges |
| 13583-13915 | `Kill` | death and reward |
| 13916-14222 | `SetControlled`, `SetStunned`, `SetRooted`, `SendMoveRoot`, `DisableRotate`, `SetFeared`, `SetConfused` | crowd control |
| 14223-14601 | `SetCharmedBy`, `RemoveCharmedBy`, `RestoreFaction` | charm |
| 14661-14749 | party/raid membership | |
| 14750-14797 | `AddAura` (2 forms), `SetAuraStack` | direct aura add |
| 14814-14924 | `ApplyResilience`, `MeleeSpellMissChance` | resilience, miss |
| 14998-15036 | `KnockbackFrom` | knockback |
| 15037-15054 | `GetCombatRatingReduction`, `GetCombatRatingDamageReduction` | rating reduction |
| 15055-15106 | `GetModelForForm`, `IsAttackSpeedOverridenShapeShift` | forms |
| 15674-15706 | `RewardRage` | rage |
| 15707-15783 | `StopAttackFaction`, `StopAttackingInvalidTarget` | |
| 15856-15875 | `CastDelayedSpellWithPeriodicAmount` | |
| 15883-15893 | `GetResistance(mask)` | minimum resistance over a mask |
| 15894-15943 | `PetSpellFail` | pet retry |
| 15944-15952 | `CalculateAOEDamageReduction` | AOE avoidance |
| 16705-16716 | `IsInCombatWith`, `IsThreatened` | combat queries |
| 16893-16921 | `CanRestoreMana` | id list allowed to restore mana under a no-mana-restore aura |
| 16922-16927 | `SetShapeshiftForm` | form byte, script hook |

Not mechanics, listed only: `MonsterMoveWithSpeed` 656, `SendMonsterMove` 664,
`UpdateSplineMovement` 702, `UpdateSplinePosition` 734, `DisableSpline` 763,
`GetRandomContactPoint` 838, `isInFrontInMap` 4130, `isInBackInMap` 4135,
`isInAccessiblePlaceFor` 4140, `ProcessPositionDataChanged` 4201, `ProcessTerrainStatusUpdate`
4207, `SafeUnitPointer` 4242-4285, `IsInWater` 4286, `IsUnderWater` 4291, pet messages
12601-12636, movement stop/pause 12637-12709, display 12762-12845, `UpdateAuraForGroup` 13189,
`AddToWorld` 12149, `RemoveFromWorld` 12157, cleanup 12208-12296, phase 14925-14997, vehicles
14602-14660 and 15137-15495, `BuildMovementPacket` 15496, falling/swim 15548-15574, teleports
15575-15620, position updates 15621-15673, `OutDebugInfo` 15784, `SendClearTarget` 15876,
delayed relocation 15953-16064, facing 16065-16107, walk/gravity/swim/fly/feather/hover/water
16108-16373, value updates 16374-16651, cooldown packets 16652-16672, race 16673-16704,
collision 16724-16791, chat 16792-16892, `IsInDisallowedMountForm` 16928, debug 16997,
client control 17008-17061.
