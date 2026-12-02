# Reference part 4: auras

Source: `C:\Users\Apo\Documents\GitHub\WowWarband\src\server\`, commit `30a36ec4d`.
Files read (all lines): `game/Spells/Auras/SpellAuraDefines.h` (399), `SpellAuras.h` (324),
`SpellAuras.cpp` (3053), `SpellAuraEffects.h` (406), `SpellAuraEffects.cpp` (7091). Content-only
switches (per-spell-id and per-SpellFamily cases inside `Aura::HandleAuraSpecificMods`,
`AuraEffect::HandleShapeshiftBoosts`, `HandleAuraTransform`, `HandleAuraDummy`,
`HandlePeriodicTriggerSpellAuraTick`) were read for their shape, not catalogued case by case.
For the pipeline, the aura entry points that live in `game/Entities/Unit/Unit.cpp` were also read
(lines 3729-3770, 4325-4780), because the aura classes declare them as friends and cannot be
understood without them. Paths below are relative to `src/server/game/Spells/Auras/` unless they
say `Unit.cpp`.

This report describes the reference's structure. It does not port, judge or recommend.

## 1. The nouns

The model has three nouns, split by who owns what:

* **Aura** - one instance of one spell's aura, owned by one object (a unit or a dynamic object),
  cast by one caster. It holds the time, the stack, the charges and up to three effects.
* **AuraEffect** - one effect slot (0..2) of an Aura: its kind (`AuraType`), its amount and its
  periodic clock. Shared by every target the aura is applied on.
* **AuraApplication** - the link between one Aura and one target unit. An area aura has one Aura and
  many applications; a single-target aura has one of each. It holds which effects are live on that
  target, the client slot, and why it was removed.

### 1.1 `AuraApplication` (SpellAuras.h:36-85)

| field | meaning | line |
|---|---|---|
| `_target` (`Unit* const`) | the unit this application is on | h:45 |
| `_base` (`Aura* const`) | the aura it applies | h:46 |
| `_removeMode` (`AuraRemoveMode`, 8 bits) | why it is being removed; `AURA_REMOVE_NONE` while live. Every handler checks it to stop if a script removed the aura mid-apply | h:47 |
| `_slot` (`uint8`) | visible-aura slot on the target, `MAX_AURAS` (255) when not visible | h:48 |
| `_flags` (`uint8`, `AURA_FLAGS`) | bits 0..2: which effect indexes are applied; plus CASTER / POSITIVE / NEGATIVE | h:49 |
| `_effectsToApply` (`uint8`) | effect mask decided at hit; used by `_ApplyEffectForTargets` | h:50 |
| `_needClientUpdate` (bit) | send `SMSG_AURA_UPDATE` at next unit update | h:51 |
| `_disableMask` (`uint8`) | "stacking" mask: an effect index set here is inactive - `AuraEffect::HandleEffect` returns early for it (cpp:775). Set/cleared by the group stack code in Unit | h:54, 82-84 |

Positive/negative is decided per application in `_InitFlags` (cpp:124-159): self-cast or cast by a
non-friend -> negative if any applied effect is negative; cast by a friend -> positive if any applied
effect is positive. `BuildUpdatePacket` (cpp:187-223) adds `AFLAG_DURATION` when max duration > 0 and
strips `AFLAG_POSITIVE` for paladin auras not self-cast; the stack byte is `StackAmount ? stacks :
charges` (cpp:213).

### 1.2 `Aura` (SpellAuras.h:87-287), abstract; subclasses `UnitAura` (h:289-310), `DynObjAura` (h:312-323)

| field | meaning | line |
|---|---|---|
| `m_spellInfo` | the definition (spell row) | h:258 |
| `m_casterGuid` | caster identity (guid, not pointer; caster may be gone) | h:259 |
| `m_castItemGuid`, `m_castItemEntry` | the item that cast it, if any | h:260-261 |
| `m_applyTime` | game time of creation | h:262 |
| `m_owner` (`WorldObject*`) | the unit or dynamic object that owns the aura | h:263 |
| `m_maxDuration` | max duration ms; -1 = permanent (`IsPermanent`, h:140) | h:265 |
| `m_duration` | remaining ms; 0 = expired (`IsExpired`, h:139) | h:266 |
| `m_timeCla` | 1 s timer for per-second resource drain (`ManaPerSecond`) | h:267 |
| `m_updateTargetMapInterval` | countdown to the next area-target refresh (500 ms, cpp:45) | h:268 |
| `m_casterLevel` (const) | caster level at creation (or spell level if no caster) | h:270 |
| `m_procCharges` | charges; 0 = infinite when not using charges | h:271 |
| `m_stackAmount` | current stack count, starts at 1 | h:272 |
| `m_effects[3]` | the effects; null where the mask does not include the index | h:274 |
| `m_applications` (`map<guid, AuraApplication*>`) | targets it is applied on | h:275 |
| `m_isRemoved` | set once by `_Remove` | h:277 |
| `m_isSingleTarget` | registered in caster's single-cast list; only one such aura per caster per rule | h:278 |
| `m_isUsingCharges` | charges are meaningful (set when created with charges, or by raid-proc) | h:279 |
| `m_procCooldown` (`TimePoint`) | proc internal cooldown end | h:281 |
| `m_removedApplications` | applications to delete after the update | h:284 |
| `m_triggeredByAuraSpellInfo` | the aura spell that triggered this aura, if any | h:286 |
| `m_loadedScripts` (`list<AuraScript*>`) | script objects bound to this aura | h:247 |
| `UnitAura::m_AuraDRGroup` (`DiminishingGroup`) | diminishing-returns group; registered on apply/unapply | h:309; cpp:2883-2899 |

### 1.3 `AuraEffect` (SpellAuraEffects.h:38-346)

| field | meaning | line |
|---|---|---|
| `m_base` | owning Aura | h:122 |
| `m_spellInfo` | definition | h:124 |
| `m_baseAmount` (const, but rewritten on restack, Unit.cpp:4424) | base points (from cast or `Effects[i].BasePoints`) | h:125 |
| `m_dieSides` | random spread from the definition | h:126 |
| `m_applyResilience` | caster may apply resilience (PvP reduction) to ticks | h:128 |
| `m_casterLevel` | caster level | h:129 |
| `m_amount` | current magnitude; `GetAmount()` returns 0 when disabled (h:64) | h:130 |
| `m_critChance` | periodic crit chance snapshot | h:131 |
| `m_pctMods` | snapshot of caster's percent damage/heal done mods for DoT/HoT | h:132 |
| `m_oldAmount` | amount before caster bonuses, times stacks | h:134 |
| `m_isAuraEnabled` | effect on/off switch | h:135 |
| `m_channelData` | channel target snapshot for triggered spells | h:137 |
| `m_spellmod` (`SpellModifier*`) | the modifier this effect contributes (only flat/pct modifier auras) | h:139 |
| `m_periodicTimer` | ms until next tick | h:141 |
| `m_amplitude` | tick period ms | h:142 |
| `m_tickNumber` | ticks done | h:143 |
| `m_effIndex` | 0..2 | h:145 |
| `m_canBeRecalculated` | amount may be recomputed by mods (false for CC, absorbs, or after `SetAmount`) | h:146 |
| `m_isPeriodic` | this effect ticks | h:147 |
| `m_isRecalculatingPassiveAuras` | recursion guard in `ApplySpellMod` | h:148 |

Read from the definition, not stored: `GetAuraType()` = `Effects[i].ApplyAuraName`, `GetMiscValue()`,
`GetMiscValueB()` (cpp:437-450). MiscValue is the effect's parameter (stat index, school mask,
mechanic, power type, spellmod op, form, faction...).

### 1.4 Other nouns in the files

* `AuraEffectHandler[TOTAL_AURAS]` (SpellAuraEffects.cpp:63-382): dispatch table, one apply/remove
  handler per `AuraType`. Handler signature `(AuraApplication const*, uint8 mode, bool apply) const`
  (h:29).
* `Acore::AbsorbAuraOrderPred` (SpellAuraEffects.h:351-404): sort order of absorb effects - wards
  (category 56), then fixed spell ids, then Ice Barrier (category 471), then Sacrifice (icon 693),
  else unordered. Content-specific.
* `BrewfestEntries` (h:31-36): content constants.
* Constants: `MAX_AURAS 255` visible-slot limit (Defines.h:21); `MAX_AURAS_GROUP_UPDATE 64` (Defines.h:22);
  `UPDATE_TARGET_MAP_INTERVAL 500` ms (SpellAuras.cpp:45).

Owner-side containers on `Unit` (named by these files, defined in Unit): `m_ownedAuras` (auras this
unit owns, by spell id), `m_appliedAuras` (applications on this unit), `m_modAuras[AuraType]` (live
effects by type - the list every "get total modifier" query reads, filled by `_RegisterAuraEffect`,
Unit.cpp:4721-4727), `m_interruptableAuras` + interrupt mask, `m_auraStateAuras`, visible-aura map,
single-cast aura list.

## 2. The enumerations

### 2.1 `AURA_FLAGS` (SpellAuraDefines.h:24-35), 9 values - client aura-slot flags

| value | name | meaning |
|---|---|---|
| 0x00 | AFLAG_NONE | nothing |
| 0x01 | AFLAG_EFF_INDEX_0 | effect 0 applied on this target |
| 0x02 | AFLAG_EFF_INDEX_1 | effect 1 applied |
| 0x04 | AFLAG_EFF_INDEX_2 | effect 2 applied |
| 0x08 | AFLAG_CASTER | caster is the target (no caster guid sent) |
| 0x10 | AFLAG_POSITIVE | buff |
| 0x20 | AFLAG_DURATION | max and remaining duration are sent |
| 0x40 | AFLAG_ANY_EFFECT_AMOUNT_SENT | used with the effect index bits |
| 0x80 | AFLAG_NEGATIVE | debuff |

### 2.2 `AuraEffectHandleModes` (SpellAuraDefines.h:39-52), 11 values - why a handler is called

| value | name | meaning |
|---|---|---|
| 0x00 | AURA_EFFECT_HANDLE_DEFAULT | none |
| 0x01 | AURA_EFFECT_HANDLE_REAL | real apply/remove of the effect on the unit |
| 0x02 | AURA_EFFECT_HANDLE_SEND_FOR_CLIENT | resend client state only |
| 0x04 | AURA_EFFECT_HANDLE_CHANGE_AMOUNT | amount changed; undo with old, redo with new |
| 0x08 | AURA_EFFECT_HANDLE_REAPPLY | aura re-applied (restack/refresh) |
| 0x10 | AURA_EFFECT_HANDLE_STAT | core rebuilding stats; reapply stat contributions |
| 0x20 | AURA_EFFECT_HANDLE_SKILL | core rebuilding skills |
| 0x03 | ..._SEND_FOR_CLIENT_MASK | REAL or SEND_FOR_CLIENT: anything that sets client-visible state |
| 0x05 | ..._CHANGE_AMOUNT_MASK | REAL or CHANGE_AMOUNT: anything that depends on the amount |
| 0x07 | ..._CHANGE_AMOUNT_SEND_FOR_CLIENT_MASK | the union of the two above |
| 0x09 | ..._REAL_OR_REAPPLY_MASK | REAL or REAPPLY |

`AuraEffect::HandleEffect` asserts the mode is exactly one of REAL, SEND_FOR_CLIENT, CHANGE_AMOUNT,
STAT, SKILL, REAPPLY, or CHANGE_AMOUNT|REAPPLY (SpellAuraEffects.cpp:758-764). Each handler starts
with a mask test that decides which of these it reacts to (notes at cpp:51-61: handlers must not
modify the Aura or AuraEffect).

### 2.3 `DAMAGE_ABSORB_TYPE` (SpellAuraDefines.h:55-59), 2 values

`ALL_DAMAGE_ABSORB = -2`, `ONLY_MAGIC_ABSORB = -1` (comment: `m_schoolAbsorb`; no use in these files).

### 2.4 `AuraObjectType` (SpellAuraDefines.h:383-387), 2 values

`UNIT_AURA_TYPE` (owned by a unit; `UnitAura`), `DYNOBJ_AURA_TYPE` (owned by a ground dynamic object;
`DynObjAura`). `Aura::GetType` (SpellAuras.cpp:425-434).

### 2.5 `AuraRemoveMode` (SpellAuraDefines.h:389-397), 6 values

| value | name | meaning / where it matters |
|---|---|---|
| 0 | AURA_REMOVE_NONE | live |
| 1 | AURA_REMOVE_BY_DEFAULT | scripted removal, replaced by a non-stacking aura, area target left range (cpp:752), charges/stacks ran out (default arg of `ModCharges`/`ModStackAmount`) |
| 2 | AURA_REMOVE_BY_CANCEL | player cancelled; channeled aura whose caster left the map (Unit.cpp:3761) |
| 3 | AURA_REMOVE_BY_ENEMY_SPELL | dispelled, or absorb shield broken |
| 4 | AURA_REMOVE_BY_EXPIRE | duration reached 0 (Unit.cpp:3759); `HandleAuraRetainComboPoints` and several family cases test it |
| 5 | AURA_REMOVE_BY_DEATH | owner died; linked "on remove" casts are skipped (SpellAuras.cpp:1356); `HandleChannelDeathItem` acts only on it (cpp:5618) |

### 2.6 `BrewfestEntries` (SpellAuraEffects.h:31-36), 3 values

`BREWFEST_KODO 30507`, `GREAT_BREWFEST_KODO 27707`, `FRESH_BREWFEST_HOPS 66052`: content ids used by
`HandleAuraMounted`.

### 2.7 `AuraType` (SpellAuraDefines.h:61-381), 317 values (0..316) plus `TOTAL_AURAS = 317`

Every value, its header line, the handler bound to it in `AuraEffectHandler` and that table's line,
and the table's own note. The handler meanings are in 2.8. `HandleNoImmediateEffect` means the aura
does nothing when applied or removed: it is a passive marker that other code reads from
`m_modAuras[type]` at the moment it matters (the note names where). `HandleNULL` means not
implemented; `HandleUnused` means intentionally empty.

| # | name | h line | handler | cpp line | note |
|---|---|---|---|---|---|
| 0 | `SPELL_AURA_NONE` | 63 | HandleNULL | 65 |  |
| 1 | `SPELL_AURA_BIND_SIGHT` | 64 | HandleBindSight | 66 |  |
| 2 | `SPELL_AURA_MOD_POSSESS` | 65 | HandleModPossess | 67 |  |
| 3 | `SPELL_AURA_PERIODIC_DAMAGE` | 66 | HandleNoImmediateEffect | 68 | implemented in AuraEffect::PeriodicTick |
| 4 | `SPELL_AURA_DUMMY` | 67 | HandleAuraDummy | 69 |  |
| 5 | `SPELL_AURA_MOD_CONFUSE` | 68 | HandleModConfuse | 70 |  |
| 6 | `SPELL_AURA_MOD_CHARM` | 69 | HandleModCharm | 71 |  |
| 7 | `SPELL_AURA_MOD_FEAR` | 70 | HandleModFear | 72 |  |
| 8 | `SPELL_AURA_PERIODIC_HEAL` | 71 | HandleNoImmediateEffect | 73 | implemented in AuraEffect::PeriodicTick |
| 9 | `SPELL_AURA_MOD_ATTACKSPEED` | 72 | HandleModAttackSpeed | 74 |  |
| 10 | `SPELL_AURA_MOD_THREAT` | 73 | HandleModThreat | 75 |  |
| 11 | `SPELL_AURA_MOD_TAUNT` | 74 | HandleModTaunt | 76 |  |
| 12 | `SPELL_AURA_MOD_STUN` | 75 | HandleAuraModStun | 77 |  |
| 13 | `SPELL_AURA_MOD_DAMAGE_DONE` | 76 | HandleModDamageDone | 78 |  |
| 14 | `SPELL_AURA_MOD_DAMAGE_TAKEN` | 77 | HandleNoImmediateEffect | 79 | implemented in Unit::MeleeDamageBonus and Unit::SpellDamageBonus |
| 15 | `SPELL_AURA_DAMAGE_SHIELD` | 78 | HandleNoImmediateEffect | 80 | implemented in Unit::DoAttackDamage |
| 16 | `SPELL_AURA_MOD_STEALTH` | 79 | HandleModStealth | 81 |  |
| 17 | `SPELL_AURA_MOD_STEALTH_DETECT` | 80 | HandleModStealthDetect | 82 |  |
| 18 | `SPELL_AURA_MOD_INVISIBILITY` | 81 | HandleModInvisibility | 83 |  |
| 19 | `SPELL_AURA_MOD_INVISIBILITY_DETECT` | 82 | HandleModInvisibilityDetect | 84 |  |
| 20 | `SPELL_AURA_OBS_MOD_HEALTH` | 83 | HandleNoImmediateEffect | 85 | implemented in AuraEffect::PeriodicTick (header: unofficial) |
| 21 | `SPELL_AURA_OBS_MOD_POWER` | 84 | HandleNoImmediateEffect | 86 | implemented in AuraEffect::PeriodicTick (header: unofficial) |
| 22 | `SPELL_AURA_MOD_RESISTANCE` | 85 | HandleAuraModResistance | 87 |  |
| 23 | `SPELL_AURA_PERIODIC_TRIGGER_SPELL` | 86 | HandleNoImmediateEffect | 88 | implemented in AuraEffect::PeriodicTick |
| 24 | `SPELL_AURA_PERIODIC_ENERGIZE` | 87 | HandleNoImmediateEffect | 89 | implemented in AuraEffect::PeriodicTick |
| 25 | `SPELL_AURA_MOD_PACIFY` | 88 | HandleAuraModPacify | 90 |  |
| 26 | `SPELL_AURA_MOD_ROOT` | 89 | HandleAuraModRoot | 91 |  |
| 27 | `SPELL_AURA_MOD_SILENCE` | 90 | HandleAuraModSilence | 92 |  |
| 28 | `SPELL_AURA_REFLECT_SPELLS` | 91 | HandleNoImmediateEffect | 93 | implement in Unit::SpellHitResult |
| 29 | `SPELL_AURA_MOD_STAT` | 92 | HandleAuraModStat | 94 |  |
| 30 | `SPELL_AURA_MOD_SKILL` | 93 | HandleAuraModSkill | 95 |  |
| 31 | `SPELL_AURA_MOD_INCREASE_SPEED` | 94 | HandleAuraModIncreaseSpeed | 96 |  |
| 32 | `SPELL_AURA_MOD_INCREASE_MOUNTED_SPEED` | 95 | HandleAuraModIncreaseMountedSpeed | 97 |  |
| 33 | `SPELL_AURA_MOD_DECREASE_SPEED` | 96 | HandleAuraModDecreaseSpeed | 98 |  |
| 34 | `SPELL_AURA_MOD_INCREASE_HEALTH` | 97 | HandleAuraModIncreaseHealth | 99 |  |
| 35 | `SPELL_AURA_MOD_INCREASE_ENERGY` | 98 | HandleAuraModIncreaseEnergy | 100 |  |
| 36 | `SPELL_AURA_MOD_SHAPESHIFT` | 99 | HandleAuraModShapeshift | 101 |  |
| 37 | `SPELL_AURA_EFFECT_IMMUNITY` | 100 | HandleAuraModEffectImmunity | 102 |  |
| 38 | `SPELL_AURA_STATE_IMMUNITY` | 101 | HandleAuraModStateImmunity | 103 |  |
| 39 | `SPELL_AURA_SCHOOL_IMMUNITY` | 102 | HandleAuraModSchoolImmunity | 104 |  |
| 40 | `SPELL_AURA_DAMAGE_IMMUNITY` | 103 | HandleAuraModDmgImmunity | 105 |  |
| 41 | `SPELL_AURA_DISPEL_IMMUNITY` | 104 | HandleAuraModDispelImmunity | 106 |  |
| 42 | `SPELL_AURA_PROC_TRIGGER_SPELL` | 105 | HandleNoImmediateEffect | 107 | implemented in Aura::TriggerProcOnEvent |
| 43 | `SPELL_AURA_PROC_TRIGGER_DAMAGE` | 106 | HandleNoImmediateEffect | 108 | implemented in Aura::TriggerProcOnEvent |
| 44 | `SPELL_AURA_TRACK_CREATURES` | 107 | HandleAuraTrackCreatures | 109 |  |
| 45 | `SPELL_AURA_TRACK_RESOURCES` | 108 | HandleAuraTrackResources | 110 |  |
| 46 | `SPELL_AURA_46` | 109 | HandleNULL | 111 | (used in test spells 54054 and 54058, and spell 48050) (3.0.8a) (header: Ignore all Gear test spells) |
| 47 | `SPELL_AURA_MOD_PARRY_PERCENT` | 110 | HandleAuraModParryPercent | 112 |  |
| 48 | `SPELL_AURA_PERIODIC_TRIGGER_SPELL_FROM_CLIENT` | 111 | HandleNoImmediateEffect | 113 |  (header: One periodic spell) |
| 49 | `SPELL_AURA_MOD_DODGE_PERCENT` | 112 | HandleAuraModDodgePercent | 114 |  |
| 50 | `SPELL_AURA_MOD_CRITICAL_HEALING_AMOUNT` | 113 | HandleNoImmediateEffect | 115 | implemented in Unit::SpellCriticalHealingBonus |
| 51 | `SPELL_AURA_MOD_BLOCK_PERCENT` | 114 | HandleAuraModBlockPercent | 116 |  |
| 52 | `SPELL_AURA_MOD_WEAPON_CRIT_PERCENT` | 115 | HandleAuraModWeaponCritPercent | 117 |  |
| 53 | `SPELL_AURA_PERIODIC_LEECH` | 116 | HandleNoImmediateEffect | 118 | implemented in AuraEffect::PeriodicTick |
| 54 | `SPELL_AURA_MOD_HIT_CHANCE` | 117 | HandleModHitChance | 119 |  |
| 55 | `SPELL_AURA_MOD_SPELL_HIT_CHANCE` | 118 | HandleModSpellHitChance | 120 |  |
| 56 | `SPELL_AURA_TRANSFORM` | 119 | HandleAuraTransform | 121 |  |
| 57 | `SPELL_AURA_MOD_SPELL_CRIT_CHANCE` | 120 | HandleModSpellCritChance | 122 |  |
| 58 | `SPELL_AURA_MOD_INCREASE_SWIM_SPEED` | 121 | HandleAuraModIncreaseSwimSpeed | 123 |  |
| 59 | `SPELL_AURA_MOD_DAMAGE_DONE_CREATURE` | 122 | HandleNoImmediateEffect | 124 | implemented in Unit::MeleeDamageBonus and Unit::SpellDamageBonus |
| 60 | `SPELL_AURA_MOD_PACIFY_SILENCE` | 123 | HandleAuraModPacifyAndSilence | 125 |  |
| 61 | `SPELL_AURA_MOD_SCALE` | 124 | HandleAuraModScale | 126 |  |
| 62 | `SPELL_AURA_PERIODIC_HEALTH_FUNNEL` | 125 | HandleNoImmediateEffect | 127 | implemented in AuraEffect::PeriodicTick |
| 63 | `SPELL_AURA_63` | 126 | HandleNULL | 128 | unused (3.2.0) old SPELL_AURA_PERIODIC_MANA_FUNNEL (header: old SPELL_AURA_PERIODIC_MANA_FUNNEL) |
| 64 | `SPELL_AURA_PERIODIC_MANA_LEECH` | 127 | HandleNoImmediateEffect | 129 | implemented in AuraEffect::PeriodicTick |
| 65 | `SPELL_AURA_MOD_CASTING_SPEED_NOT_STACK` | 128 | HandleModCastingSpeed | 130 |  |
| 66 | `SPELL_AURA_FEIGN_DEATH` | 129 | HandleFeignDeath | 131 |  |
| 67 | `SPELL_AURA_MOD_DISARM` | 130 | HandleAuraModDisarm | 132 |  |
| 68 | `SPELL_AURA_MOD_STALKED` | 131 | HandleAuraModStalked | 133 |  |
| 69 | `SPELL_AURA_SCHOOL_ABSORB` | 132 | HandleNoImmediateEffect | 134 | implemented in Unit::CalcAbsorbResist |
| 70 | `SPELL_AURA_EXTRA_ATTACKS` | 133 | HandleUnused | 135 | clientside |
| 71 | `SPELL_AURA_MOD_SPELL_CRIT_CHANCE_SCHOOL` | 134 | HandleModSpellCritChanceShool | 136 |  |
| 72 | `SPELL_AURA_MOD_POWER_COST_SCHOOL_PCT` | 135 | HandleModPowerCostPCT | 137 |  |
| 73 | `SPELL_AURA_MOD_POWER_COST_SCHOOL` | 136 | HandleModPowerCost | 138 |  |
| 74 | `SPELL_AURA_REFLECT_SPELLS_SCHOOL` | 137 | HandleNoImmediateEffect | 139 | implemented in Unit::SpellHitResult |
| 75 | `SPELL_AURA_MOD_LANGUAGE` | 138 | HandleNoImmediateEffect | 140 |  |
| 76 | `SPELL_AURA_FAR_SIGHT` | 139 | HandleFarSight | 141 |  |
| 77 | `SPELL_AURA_MECHANIC_IMMUNITY` | 140 | HandleModMechanicImmunity | 142 |  |
| 78 | `SPELL_AURA_MOUNTED` | 141 | HandleAuraMounted | 143 |  |
| 79 | `SPELL_AURA_MOD_DAMAGE_PERCENT_DONE` | 142 | HandleModDamagePercentDone | 144 |  |
| 80 | `SPELL_AURA_MOD_PERCENT_STAT` | 143 | HandleModPercentStat | 145 |  |
| 81 | `SPELL_AURA_SPLIT_DAMAGE_PCT` | 144 | HandleNoImmediateEffect | 146 | implemented in Unit::CalcAbsorbResist |
| 82 | `SPELL_AURA_WATER_BREATHING` | 145 | HandleWaterBreathing | 147 |  |
| 83 | `SPELL_AURA_MOD_BASE_RESISTANCE` | 146 | HandleModBaseResistance | 148 |  |
| 84 | `SPELL_AURA_MOD_REGEN` | 147 | HandleNoImmediateEffect | 149 | implemented in Player::RegenerateHealth |
| 85 | `SPELL_AURA_MOD_POWER_REGEN` | 148 | HandleModPowerRegen | 150 | implemented in Player::Regenerate |
| 86 | `SPELL_AURA_CHANNEL_DEATH_ITEM` | 149 | HandleChannelDeathItem | 151 |  |
| 87 | `SPELL_AURA_MOD_DAMAGE_PERCENT_TAKEN` | 150 | HandleNoImmediateEffect | 152 | implemented in Unit::MeleeDamageBonus and Unit::SpellDamageBonus |
| 88 | `SPELL_AURA_MOD_HEALTH_REGEN_PERCENT` | 151 | HandleNoImmediateEffect | 153 | implemented in Player::RegenerateHealth |
| 89 | `SPELL_AURA_PERIODIC_DAMAGE_PERCENT` | 152 | HandleNoImmediateEffect | 154 |  |
| 90 | `SPELL_AURA_90` | 153 | HandleNULL | 155 | unused (3.0.8a) old SPELL_AURA_MOD_RESIST_CHANCE (header: old SPELL_AURA_MOD_RESIST_CHANCE) |
| 91 | `SPELL_AURA_MOD_DETECT_RANGE` | 154 | HandleNoImmediateEffect | 156 | implemented in Creature::GetAggroRange |
| 92 | `SPELL_AURA_PREVENTS_FLEEING` | 155 | HandlePreventFleeing | 157 |  |
| 93 | `SPELL_AURA_MOD_UNATTACKABLE` | 156 | HandleModUnattackable | 158 |  |
| 94 | `SPELL_AURA_INTERRUPT_REGEN` | 157 | HandleNoImmediateEffect | 159 | implemented in Player::Regenerate |
| 95 | `SPELL_AURA_GHOST` | 158 | HandleAuraGhost | 160 |  |
| 96 | `SPELL_AURA_SPELL_MAGNET` | 159 | HandleNoImmediateEffect | 161 | implemented in Unit::SelectMagnetTarget |
| 97 | `SPELL_AURA_MANA_SHIELD` | 160 | HandleNoImmediateEffect | 162 | implemented in Unit::CalcAbsorbResist |
| 98 | `SPELL_AURA_MOD_SKILL_TALENT` | 161 | HandleAuraModSkill | 163 |  |
| 99 | `SPELL_AURA_MOD_ATTACK_POWER` | 162 | HandleAuraModAttackPower | 164 |  |
| 100 | `SPELL_AURA_AURAS_VISIBLE` | 163 | HandleUnused | 165 | obsolete? all player can see all auras now, but still have spells including GM-spell |
| 101 | `SPELL_AURA_MOD_RESISTANCE_PCT` | 164 | HandleModResistancePercent | 166 |  |
| 102 | `SPELL_AURA_MOD_MELEE_ATTACK_POWER_VERSUS` | 165 | HandleNoImmediateEffect | 167 | implemented in Unit::MeleeDamageBonus |
| 103 | `SPELL_AURA_MOD_TOTAL_THREAT` | 166 | HandleAuraModTotalThreat | 168 |  |
| 104 | `SPELL_AURA_WATER_WALK` | 167 | HandleAuraWaterWalk | 169 |  |
| 105 | `SPELL_AURA_FEATHER_FALL` | 168 | HandleAuraFeatherFall | 170 |  |
| 106 | `SPELL_AURA_HOVER` | 169 | HandleAuraHover | 171 |  |
| 107 | `SPELL_AURA_ADD_FLAT_MODIFIER` | 170 | HandleNoImmediateEffect | 172 | implemented in AuraEffect::CalculateSpellMod() |
| 108 | `SPELL_AURA_ADD_PCT_MODIFIER` | 171 | HandleNoImmediateEffect | 173 | implemented in AuraEffect::CalculateSpellMod() |
| 109 | `SPELL_AURA_ADD_TARGET_TRIGGER` | 172 | HandleNoImmediateEffect | 174 |  |
| 110 | `SPELL_AURA_MOD_POWER_REGEN_PERCENT` | 173 | HandleModPowerRegenPCT | 175 | implemented in Player::Regenerate, Creature::Regenerate |
| 111 | `SPELL_AURA_ADD_CASTER_HIT_TRIGGER` | 174 | HandleNoImmediateEffect | 176 | implemented in Unit::SelectMagnetTarget |
| 112 | `SPELL_AURA_OVERRIDE_CLASS_SCRIPTS` | 175 | HandleNoImmediateEffect | 177 |  |
| 113 | `SPELL_AURA_MOD_RANGED_DAMAGE_TAKEN` | 176 | HandleNoImmediateEffect | 178 | implemented in Unit::MeleeDamageBonus |
| 114 | `SPELL_AURA_MOD_RANGED_DAMAGE_TAKEN_PCT` | 177 | HandleNoImmediateEffect | 179 | implemented in Unit::MeleeDamageBonus |
| 115 | `SPELL_AURA_MOD_HEALING` | 178 | HandleNoImmediateEffect | 180 | implemented in Unit::SpellBaseHealingBonusForVictim |
| 116 | `SPELL_AURA_MOD_REGEN_DURING_COMBAT` | 179 | HandleNoImmediateEffect | 181 |  |
| 117 | `SPELL_AURA_MOD_MECHANIC_RESISTANCE` | 180 | HandleNoImmediateEffect | 182 | implemented in Unit::MagicSpellHitResult |
| 118 | `SPELL_AURA_MOD_HEALING_PCT` | 181 | HandleNoImmediateEffect | 183 | implemented in Unit::SpellHealingBonus |
| 119 | `SPELL_AURA_119` | 182 | HandleNULL | 184 | unused (3.2.0) old SPELL_AURA_SHARE_PET_TRACKING (header: old SPELL_AURA_SHARE_PET_TRACKING) |
| 120 | `SPELL_AURA_UNTRACKABLE` | 183 | HandleAuraUntrackable | 185 |  |
| 121 | `SPELL_AURA_EMPATHY` | 184 | HandleAuraEmpathy | 186 |  |
| 122 | `SPELL_AURA_MOD_OFFHAND_DAMAGE_PCT` | 185 | HandleModOffhandDamagePercent | 187 |  |
| 123 | `SPELL_AURA_MOD_TARGET_RESISTANCE` | 186 | HandleModTargetResistance | 188 |  |
| 124 | `SPELL_AURA_MOD_RANGED_ATTACK_POWER` | 187 | HandleAuraModRangedAttackPower | 189 |  |
| 125 | `SPELL_AURA_MOD_MELEE_DAMAGE_TAKEN` | 188 | HandleNoImmediateEffect | 190 | implemented in Unit::MeleeDamageBonus |
| 126 | `SPELL_AURA_MOD_MELEE_DAMAGE_TAKEN_PCT` | 189 | HandleNoImmediateEffect | 191 | implemented in Unit::MeleeDamageBonus |
| 127 | `SPELL_AURA_RANGED_ATTACK_POWER_ATTACKER_BONUS` | 190 | HandleNoImmediateEffect | 192 | implemented in Unit::MeleeDamageBonus |
| 128 | `SPELL_AURA_MOD_POSSESS_PET` | 191 | HandleModPossessPet | 193 |  |
| 129 | `SPELL_AURA_MOD_SPEED_ALWAYS` | 192 | HandleAuraModIncreaseSpeed | 194 |  |
| 130 | `SPELL_AURA_MOD_MOUNTED_SPEED_ALWAYS` | 193 | HandleAuraModIncreaseMountedSpeed | 195 |  |
| 131 | `SPELL_AURA_MOD_RANGED_ATTACK_POWER_VERSUS` | 194 | HandleNoImmediateEffect | 196 | implemented in Unit::MeleeDamageBonus |
| 132 | `SPELL_AURA_MOD_INCREASE_ENERGY_PERCENT` | 195 | HandleAuraModIncreaseEnergyPercent | 197 |  |
| 133 | `SPELL_AURA_MOD_INCREASE_HEALTH_PERCENT` | 196 | HandleAuraModIncreaseHealthPercent | 198 |  |
| 134 | `SPELL_AURA_MOD_MANA_REGEN_INTERRUPT` | 197 | HandleAuraModRegenInterrupt | 199 |  |
| 135 | `SPELL_AURA_MOD_HEALING_DONE` | 198 | HandleModHealingDone | 200 |  |
| 136 | `SPELL_AURA_MOD_HEALING_DONE_PERCENT` | 199 | HandleNoImmediateEffect | 201 | implemented in Unit::SpellHealingBonus |
| 137 | `SPELL_AURA_MOD_TOTAL_STAT_PERCENTAGE` | 200 | HandleModTotalPercentStat | 202 |  |
| 138 | `SPELL_AURA_MOD_MELEE_HASTE` | 201 | HandleModMeleeSpeedPct | 203 |  |
| 139 | `SPELL_AURA_FORCE_REACTION` | 202 | HandleForceReaction | 204 |  |
| 140 | `SPELL_AURA_MOD_RANGED_HASTE` | 203 | HandleAuraModRangedHaste | 205 |  |
| 141 | `SPELL_AURA_MOD_RANGED_AMMO_HASTE` | 204 | HandleRangedAmmoHaste | 206 |  |
| 142 | `SPELL_AURA_MOD_BASE_RESISTANCE_PCT` | 205 | HandleAuraModBaseResistancePCT | 207 |  |
| 143 | `SPELL_AURA_MOD_RESISTANCE_EXCLUSIVE` | 206 | HandleAuraModResistanceExclusive | 208 |  |
| 144 | `SPELL_AURA_SAFE_FALL` | 207 | HandleNoImmediateEffect | 209 | implemented in WorldSession::HandleMovementOpcodes |
| 145 | `SPELL_AURA_MOD_PET_TALENT_POINTS` | 208 | HandleAuraModPetTalentsPoints | 210 |  |
| 146 | `SPELL_AURA_ALLOW_TAME_PET_TYPE` | 209 | HandleNoImmediateEffect | 211 |  |
| 147 | `SPELL_AURA_MECHANIC_IMMUNITY_MASK` | 210 | HandleModStateImmunityMask | 212 |  |
| 148 | `SPELL_AURA_RETAIN_COMBO_POINTS` | 211 | HandleAuraRetainComboPoints | 213 |  |
| 149 | `SPELL_AURA_REDUCE_PUSHBACK` | 212 | HandleNoImmediateEffect | 214 |  (header: Reduce Pushback) |
| 150 | `SPELL_AURA_MOD_SHIELD_BLOCKVALUE_PCT` | 213 | HandleShieldBlockValuePercent | 215 |  |
| 151 | `SPELL_AURA_TRACK_STEALTHED` | 214 | HandleAuraTrackStealthed | 216 |  (header: Track Stealthed) |
| 152 | `SPELL_AURA_MOD_DETECTED_RANGE` | 215 | HandleNoImmediateEffect | 217 | implemented in Creature::GetAggroRange (header: Mod Detected Range) |
| 153 | `SPELL_AURA_SPLIT_DAMAGE_FLAT` | 216 | HandleNoImmediateEffect | 218 |  (header: Split Damage Flat) |
| 154 | `SPELL_AURA_MOD_STEALTH_LEVEL` | 217 | HandleModStealthLevel | 219 |  (header: Stealth Level Modifier) |
| 155 | `SPELL_AURA_MOD_WATER_BREATHING` | 218 | HandleNoImmediateEffect | 220 |  (header: Mod Water Breathing) |
| 156 | `SPELL_AURA_MOD_REPUTATION_GAIN` | 219 | HandleNoImmediateEffect | 221 |  (header: Mod Reputation Gain) |
| 157 | `SPELL_AURA_PET_DAMAGE_MULTI` | 220 | HandleNULL | 222 |  (header: Mod Pet Damage) |
| 158 | `SPELL_AURA_MOD_SHIELD_BLOCKVALUE` | 221 | HandleShieldBlockValue | 223 |  |
| 159 | `SPELL_AURA_NO_PVP_CREDIT` | 222 | HandleNoImmediateEffect | 224 | only for Honorless Target spell |
| 160 | `SPELL_AURA_MOD_AOE_AVOIDANCE` | 223 | HandleNoImmediateEffect | 225 | implemented in Unit::MagicSpellHitResult |
| 161 | `SPELL_AURA_MOD_HEALTH_REGEN_IN_COMBAT` | 224 | HandleNoImmediateEffect | 226 |  |
| 162 | `SPELL_AURA_POWER_BURN` | 225 | HandleNoImmediateEffect | 227 | implemented in AuraEffect::PeriodicTick |
| 163 | `SPELL_AURA_MOD_CRIT_DAMAGE_BONUS` | 226 | HandleNoImmediateEffect | 228 |  |
| 164 | `SPELL_AURA_164` | 227 | HandleUnused | 229 | unused (3.2.0), only one test spell |
| 165 | `SPELL_AURA_MELEE_ATTACK_POWER_ATTACKER_BONUS` | 228 | HandleNoImmediateEffect | 230 | implemented in Unit::MeleeDamageBonus |
| 166 | `SPELL_AURA_MOD_ATTACK_POWER_PCT` | 229 | HandleAuraModAttackPowerPercent | 231 |  |
| 167 | `SPELL_AURA_MOD_RANGED_ATTACK_POWER_PCT` | 230 | HandleAuraModRangedAttackPowerPercent | 232 |  |
| 168 | `SPELL_AURA_MOD_DAMAGE_DONE_VERSUS` | 231 | HandleNoImmediateEffect | 233 | implemented in Unit::SpellDamageBonus, Unit::MeleeDamageBonus |
| 169 | `SPELL_AURA_MOD_CRIT_PERCENT_VERSUS` | 232 | HandleNoImmediateEffect | 234 | implemented in Unit::DealDamageBySchool, Unit::DoAttackDamage, Unit::SpellCriticalBonus |
| 170 | `SPELL_AURA_DETECT_AMORE` | 233 | HandleDetectAmore | 235 | various spells that change visual of units for aura target (clientside?) |
| 171 | `SPELL_AURA_MOD_SPEED_NOT_STACK` | 234 | HandleAuraModIncreaseSpeed | 236 |  |
| 172 | `SPELL_AURA_MOD_MOUNTED_SPEED_NOT_STACK` | 235 | HandleAuraModIncreaseMountedSpeed | 237 |  |
| 173 | `SPELL_AURA_173` | 236 | HandleNULL | 238 | unused (3.2.0) no spells, old SPELL_AURA_ALLOW_CHAMPION_SPELLS  only for Proclaim Champion spell (header: old SPELL_AURA_ALLOW_CHAMPION_SPELLS) |
| 174 | `SPELL_AURA_MOD_SPELL_DAMAGE_OF_STAT_PERCENT` | 237 | HandleModSpellDamagePercentFromStat | 239 | implemented in Unit::SpellBaseDamageBonus (header: by defeult intelect, dependent from SPELL_AURA_MOD_SPELL_HEALING_OF_STAT_PERCENT) |
| 175 | `SPELL_AURA_MOD_SPELL_HEALING_OF_STAT_PERCENT` | 238 | HandleModSpellHealingPercentFromStat | 240 | implemented in Unit::SpellBaseHealingBonus |
| 176 | `SPELL_AURA_SPIRIT_OF_REDEMPTION` | 239 | HandleSpiritOfRedemption | 241 | only for Spirit of Redemption spell, die at aura end |
| 177 | `SPELL_AURA_AOE_CHARM` | 240 | HandleCharmConvert | 242 |  |
| 178 | `SPELL_AURA_MOD_DEBUFF_RESISTANCE` | 241 | HandleNoImmediateEffect | 243 | implemented in Unit::MagicSpellHitResult |
| 179 | `SPELL_AURA_MOD_ATTACKER_SPELL_CRIT_CHANCE` | 242 | HandleNoImmediateEffect | 244 | implemented in Unit::SpellCriticalBonus |
| 180 | `SPELL_AURA_MOD_FLAT_SPELL_DAMAGE_VERSUS` | 243 | HandleNoImmediateEffect | 245 | implemented in Unit::SpellDamageBonus |
| 181 | `SPELL_AURA_181` | 244 | HandleNULL | 246 | unused (3.2.0) old SPELL_AURA_MOD_FLAT_SPELL_CRIT_DAMAGE_VERSUS (header: old SPELL_AURA_MOD_FLAT_SPELL_CRIT_DAMAGE_VERSUS - possible flat spell crit damage versus) |
| 182 | `SPELL_AURA_MOD_RESISTANCE_OF_STAT_PERCENT` | 245 | HandleAuraModResistenceOfStatPercent | 247 |  |
| 183 | `SPELL_AURA_MOD_CRITICAL_THREAT` | 246 | HandleNULL | 248 | only used in 28746 - miscvalue - spell school |
| 184 | `SPELL_AURA_MOD_ATTACKER_MELEE_HIT_CHANCE` | 247 | HandleNoImmediateEffect | 249 | implemented in Unit::RollMeleeOutcomeAgainst |
| 185 | `SPELL_AURA_MOD_ATTACKER_RANGED_HIT_CHANCE` | 248 | HandleNoImmediateEffect | 250 | implemented in Unit::RollMeleeOutcomeAgainst |
| 186 | `SPELL_AURA_MOD_ATTACKER_SPELL_HIT_CHANCE` | 249 | HandleNoImmediateEffect | 251 | implemented in Unit::MagicSpellHitResult |
| 187 | `SPELL_AURA_MOD_ATTACKER_MELEE_CRIT_CHANCE` | 250 | HandleNoImmediateEffect | 252 | implemented in ObjectAccessor::GetUnitCriticalChance |
| 188 | `SPELL_AURA_MOD_ATTACKER_RANGED_CRIT_CHANCE` | 251 | HandleNoImmediateEffect | 253 | implemented in ObjectAccessor::GetUnitCriticalChance |
| 189 | `SPELL_AURA_MOD_RATING` | 252 | HandleModRating | 254 |  |
| 190 | `SPELL_AURA_MOD_FACTION_REPUTATION_GAIN` | 253 | HandleNoImmediateEffect | 255 | implemented in Player::CalculateReputationGain |
| 191 | `SPELL_AURA_USE_NORMAL_MOVEMENT_SPEED` | 254 | HandleAuraModUseNormalSpeed | 256 |  |
| 192 | `SPELL_AURA_MOD_MELEE_RANGED_HASTE` | 255 | HandleModMeleeRangedSpeedPct | 257 |  |
| 193 | `SPELL_AURA_MELEE_SLOW` | 256 | HandleModCombatSpeedPct | 258 | (in fact combat (any type attack) Speed pct) |
| 194 | `SPELL_AURA_MOD_TARGET_ABSORB_SCHOOL` | 257 | HandleNoImmediateEffect | 259 | implemented in Unit::CalcAbsorbResist |
| 195 | `SPELL_AURA_MOD_TARGET_ABILITY_ABSORB_SCHOOL` | 258 | HandleNoImmediateEffect | 260 | implemented in Unit::CalcAbsorbResist |
| 196 | `SPELL_AURA_MOD_COOLDOWN` | 259 | HandleNoImmediateEffect | 261 | - flat mod of spell cooldowns (header: only 24818 Noxious Breath) |
| 197 | `SPELL_AURA_MOD_ATTACKER_SPELL_AND_WEAPON_CRIT_CHANCE` | 260 | HandleNoImmediateEffect | 262 | implemented in Unit::SpellCriticalBonus ObjectAccessor::GetUnitCriticalChance |
| 198 | `SPELL_AURA_198` | 261 | HandleNULL | 263 | unused (3.2.0) old SPELL_AURA_MOD_ALL_WEAPON_SKILLS (header: old SPELL_AURA_MOD_ALL_WEAPON_SKILLS) |
| 199 | `SPELL_AURA_MOD_INCREASES_SPELL_PCT_TO_HIT` | 262 | HandleNoImmediateEffect | 264 | implemented in Unit::MagicSpellHitResult |
| 200 | `SPELL_AURA_MOD_XP_PCT` | 263 | HandleNoImmediateEffect | 265 | implemented in Player::RewardPlayerAndGroupAtKill |
| 201 | `SPELL_AURA_FLY` | 264 | HandleAuraAllowFlight | 266 | this aura enable flight mode... |
| 202 | `SPELL_AURA_IGNORE_COMBAT_RESULT` | 265 | HandleNoImmediateEffect | 267 | implemented in Unit::RollPhysicalOutcomeAgainst |
| 203 | `SPELL_AURA_MOD_ATTACKER_MELEE_CRIT_DAMAGE` | 266 | HandleNoImmediateEffect | 268 | implemented in Unit::CalculateMeleeDamage and Unit::CalculateSpellDamage |
| 204 | `SPELL_AURA_MOD_ATTACKER_RANGED_CRIT_DAMAGE` | 267 | HandleNoImmediateEffect | 269 | implemented in Unit::CalculateMeleeDamage and Unit::CalculateSpellDamage |
| 205 | `SPELL_AURA_MOD_SCHOOL_CRIT_DMG_TAKEN` | 268 | HandleNULL | 270 |  |
| 206 | `SPELL_AURA_MOD_INCREASE_FLIGHT_SPEED` | 269 | HandleAuraModIncreaseFlightSpeed | 271 |  |
| 207 | `SPELL_AURA_MOD_INCREASE_MOUNTED_FLIGHT_SPEED` | 270 | HandleAuraModIncreaseFlightSpeed | 272 |  |
| 208 | `SPELL_AURA_MOD_FLIGHT_SPEED_ALWAYS` | 271 | HandleAuraModIncreaseFlightSpeed | 273 |  |
| 209 | `SPELL_AURA_MOD_MOUNTED_FLIGHT_SPEED_ALWAYS` | 272 | HandleAuraModIncreaseFlightSpeed | 274 |  |
| 210 | `SPELL_AURA_MOD_FLIGHT_SPEED_NOT_STACKING` | 273 | HandleAuraModIncreaseFlightSpeed | 275 |  |
| 211 | `SPELL_AURA_MOD_FLIGHT_SPEED_MOUNTED_NOT_STACKING` | 274 | HandleAuraModIncreaseFlightSpeed | 276 |  |
| 212 | `SPELL_AURA_MOD_RANGED_ATTACK_POWER_OF_STAT_PERCENT` | 275 | HandleAuraModRangedAttackPowerOfStatPercent | 277 |  |
| 213 | `SPELL_AURA_MOD_RAGE_FROM_DAMAGE_DEALT` | 276 | HandleNoImmediateEffect | 278 | implemented in Unit::RewardRage |
| 214 | `SPELL_AURA_214` | 277 | HandleNULL | 279 | amed Pet Passive |
| 215 | `SPELL_AURA_ARENA_PREPARATION` | 278 | HandleArenaPreparation | 280 |  |
| 216 | `SPELL_AURA_HASTE_SPELLS` | 279 | HandleModCastingSpeed | 281 |  |
| 217 | `SPELL_AURA_MOD_MELEE_HASTE_2` | 280 | HandleNULL | 282 | - killing spree helper - unknown use (header: NYI) |
| 218 | `SPELL_AURA_HASTE_RANGED` | 281 | HandleAuraModRangedHaste | 283 |  |
| 219 | `SPELL_AURA_MOD_MANA_REGEN_FROM_STAT` | 282 | HandleModManaRegen | 284 |  |
| 220 | `SPELL_AURA_MOD_RATING_FROM_STAT` | 283 | HandleModRatingFromStat | 285 |  |
| 221 | `SPELL_AURA_MOD_DETAUNT` | 284 | HandleModDetaunt | 286 |  |
| 222 | `SPELL_AURA_222` | 285 | HandleUnused | 287 | unused (3.2.0) only for spell 44586 that not used in real spell cast |
| 223 | `SPELL_AURA_RAID_PROC_FROM_CHARGE` | 286 | HandleNoImmediateEffect | 288 |  |
| 224 | `SPELL_AURA_224` | 287 | HandleUnused | 289 | unused (3.0.8a) |
| 225 | `SPELL_AURA_RAID_PROC_FROM_CHARGE_WITH_VALUE` | 288 | HandleNoImmediateEffect | 290 |  |
| 226 | `SPELL_AURA_PERIODIC_DUMMY` | 289 | HandleNoImmediateEffect | 291 | implemented in AuraEffect::PeriodicTick |
| 227 | `SPELL_AURA_PERIODIC_TRIGGER_SPELL_WITH_VALUE` | 290 | HandleNoImmediateEffect | 292 | implemented in AuraEffect::PeriodicTick |
| 228 | `SPELL_AURA_DETECT_STEALTH` | 291 | HandleNoImmediateEffect | 293 | stealth detection |
| 229 | `SPELL_AURA_MOD_AOE_DAMAGE_AVOIDANCE` | 292 | HandleNoImmediateEffect | 294 |  |
| 230 | `SPELL_AURA_230` | 293 | HandleAuraModIncreaseMaxHealth | 295 | only Blood Pact and Commanding Shout |
| 231 | `SPELL_AURA_PROC_TRIGGER_SPELL_WITH_VALUE` | 294 | HandleNoImmediateEffect | 296 |  |
| 232 | `SPELL_AURA_MECHANIC_DURATION_MOD` | 295 | HandleNoImmediateEffect | 297 | implement in Unit::CalculateSpellDuration |
| 233 | `SPELL_AURA_CHANGE_MODEL_FOR_ALL_HUMANOIDS` | 296 | HandleUnused | 298 | set model id to the one of the creature with id GetMiscValue() - clientside (header: client-side only) |
| 234 | `SPELL_AURA_MECHANIC_DURATION_MOD_NOT_STACK` | 297 | HandleNoImmediateEffect | 299 | implement in Unit::CalculateSpellDuration |
| 235 | `SPELL_AURA_MOD_DISPEL_RESIST` | 298 | HandleNoImmediateEffect | 300 | implement in Unit::MagicSpellHitResult |
| 236 | `SPELL_AURA_CONTROL_VEHICLE` | 299 | HandleAuraControlVehicle | 301 |  |
| 237 | `SPELL_AURA_MOD_SPELL_DAMAGE_OF_ATTACK_POWER` | 300 | HandleModSpellDamagePercentFromAttackPower | 302 | implemented in Unit::SpellBaseDamageBonus |
| 238 | `SPELL_AURA_MOD_SPELL_HEALING_OF_ATTACK_POWER` | 301 | HandleModSpellHealingPercentFromAttackPower | 303 | implemented in Unit::SpellBaseHealingBonus |
| 239 | `SPELL_AURA_MOD_SCALE_2` | 302 | HandleAuraModScale | 304 | only in Noggenfogger Elixir (16595) before 2.3.0 aura 61 |
| 240 | `SPELL_AURA_MOD_EXPERTISE` | 303 | HandleAuraModExpertise | 305 |  |
| 241 | `SPELL_AURA_FORCE_MOVE_FORWARD` | 304 | HandleForceMoveForward | 306 | Forces the caster to move forward |
| 242 | `SPELL_AURA_MOD_SPELL_DAMAGE_FROM_HEALING` | 305 | HandleNULL | 307 | - 2 test spells: 44183 and 44182 |
| 243 | `SPELL_AURA_MOD_FACTION` | 306 | HandleAuraModFaction | 308 |  |
| 244 | `SPELL_AURA_COMPREHEND_LANGUAGE` | 307 | HandleComprehendLanguage | 309 |  |
| 245 | `SPELL_AURA_MOD_AURA_DURATION_BY_DISPEL` | 308 | HandleNoImmediateEffect | 310 |  |
| 246 | `SPELL_AURA_MOD_AURA_DURATION_BY_DISPEL_NOT_STACK` | 309 | HandleNoImmediateEffect | 311 | implemented in Spell::EffectApplyAura |
| 247 | `SPELL_AURA_CLONE_CASTER` | 310 | HandleAuraCloneCaster | 312 |  |
| 248 | `SPELL_AURA_MOD_COMBAT_RESULT_CHANCE` | 311 | HandleNoImmediateEffect | 313 | implemented in Unit::RollMeleeOutcomeAgainst |
| 249 | `SPELL_AURA_CONVERT_RUNE` | 312 | HandleAuraConvertRune | 314 |  |
| 250 | `SPELL_AURA_MOD_INCREASE_HEALTH_2` | 313 | HandleAuraModIncreaseHealth | 315 |  |
| 251 | `SPELL_AURA_MOD_ENEMY_DODGE` | 314 | HandleNoImmediateEffect | 316 |  |
| 252 | `SPELL_AURA_MOD_SPEED_SLOW_ALL` | 315 | HandleModCombatSpeedPct | 317 | Is there any difference between this and SPELL_AURA_MELEE_SLOW ? maybe not stacking mod? |
| 253 | `SPELL_AURA_MOD_BLOCK_CRIT_CHANCE` | 316 | HandleNoImmediateEffect | 318 | implemented in Unit::isBlockCritical |
| 254 | `SPELL_AURA_MOD_DISARM_OFFHAND` | 317 | HandleAuraModDisarm | 319 |  |
| 255 | `SPELL_AURA_MOD_MECHANIC_DAMAGE_TAKEN_PERCENT` | 318 | HandleNoImmediateEffect | 320 | implemented in Unit::SpellDamageBonus |
| 256 | `SPELL_AURA_NO_REAGENT_USE` | 319 | HandleNoReagentUseAura | 321 | Use SpellClassMask for spell select |
| 257 | `SPELL_AURA_MOD_TARGET_RESIST_BY_SPELL_CLASS` | 320 | HandleNULL | 322 | Use SpellClassMask for spell select |
| 258 | `SPELL_AURA_258` | 321 | HandleNULL | 323 |  |
| 259 | `SPELL_AURA_MOD_HOT_PCT` | 322 | HandleNoImmediateEffect | 324 | implemented in Unit::SpellHealingBonus |
| 260 | `SPELL_AURA_SCREEN_EFFECT` | 323 | HandleNoImmediateEffect | 325 | (miscvalue = id in ScreenEffect.dbc) not required any code |
| 261 | `SPELL_AURA_PHASE` | 324 | HandlePhase | 326 |  |
| 262 | `SPELL_AURA_ABILITY_IGNORE_AURASTATE` | 325 | HandleNoImmediateEffect | 327 | implemented in spell::cancast |
| 263 | `SPELL_AURA_ALLOW_ONLY_ABILITY` | 326 | HandleAuraAllowOnlyAbility | 328 | player can use only abilities set in SpellClassMask |
| 264 | `SPELL_AURA_264` | 327 | HandleUnused | 329 | unused (3.2.0) |
| 265 | `SPELL_AURA_265` | 328 | HandleUnused | 330 | unused (3.2.0) |
| 266 | `SPELL_AURA_266` | 329 | HandleUnused | 331 | unused (3.2.0) |
| 267 | `SPELL_AURA_MOD_IMMUNE_AURA_APPLY_SCHOOL` | 330 | HandleNoImmediateEffect | 332 | implemented in Unit::IsImmunedToSpellEffect |
| 268 | `SPELL_AURA_MOD_ATTACK_POWER_OF_STAT_PERCENT` | 331 | HandleAuraModAttackPowerOfStatPercent | 333 |  |
| 269 | `SPELL_AURA_MOD_IGNORE_TARGET_RESIST_MODIFIERS` | 332 | HandleNoImmediateEffect | 334 | implemented in Unit::CalcAbsorbResist and CalcArmorReducedDamage (header: Sanctified Wrath, reduces effectiveness of a target's damage reduction effects like Shield Wall) |
| 270 | `SPELL_AURA_MOD_ABILITY_IGNORE_TARGET_RESIST` | 333 | HandleNoImmediateEffect | 335 | implemented in Unit::CalcAbsorbResist and CalcArmorReducedDamage (header: Possibly need swap vs 195 aura used only in 1 spell Chaos Bolt Passive) |
| 271 | `SPELL_AURA_MOD_DAMAGE_FROM_CASTER` | 334 | HandleNoImmediateEffect | 336 | implemented in Unit::SpellDamageBonus |
| 272 | `SPELL_AURA_IGNORE_MELEE_RESET` | 335 | HandleNoImmediateEffect | 337 |  |
| 273 | `SPELL_AURA_X_RAY` | 336 | HandleUnused | 338 | clientside |
| 274 | `SPELL_AURA_ABILITY_CONSUME_NO_AMMO` | 337 | HandleNoImmediateEffect | 339 | implemented in spell::CalculateDamageDoneForAllTargets |
| 275 | `SPELL_AURA_MOD_IGNORE_SHAPESHIFT` | 338 | HandleNoImmediateEffect | 340 | Use SpellClassMask for spell select |
| 276 | `SPELL_AURA_MOD_DAMAGE_DONE_FOR_MECHANIC` | 339 | HandleNULL | 341 | mod damage % mechanic? (header: NYI) |
| 277 | `SPELL_AURA_MOD_MAX_AFFECTED_TARGETS` | 340 | HandleNoImmediateEffect | 342 | implemented in spell::settargetmap |
| 278 | `SPELL_AURA_MOD_DISARM_RANGED` | 341 | HandleAuraModDisarm | 343 | disarm ranged weapon |
| 279 | `SPELL_AURA_INITIALIZE_IMAGES` | 342 | HandleNoImmediateEffect | 344 |  |
| 280 | `SPELL_AURA_MOD_ARMOR_PENETRATION_PCT` | 343 | HandleNoImmediateEffect | 345 |  |
| 281 | `SPELL_AURA_MOD_HONOR_GAIN_PCT` | 344 | HandleNoImmediateEffect | 346 | implemented in Player::RewardHonor |
| 282 | `SPELL_AURA_MOD_BASE_HEALTH_PCT` | 345 | HandleAuraIncreaseBaseHealthPercent | 347 |  |
| 283 | `SPELL_AURA_MOD_HEALING_RECEIVED` | 346 | HandleNoImmediateEffect | 348 | implemented in Unit::SpellHealingBonus (header: Possibly only for some spell family class spells) |
| 284 | `SPELL_AURA_LINKED` | 347 | HandleAuraLinked | 349 |  |
| 285 | `SPELL_AURA_MOD_ATTACK_POWER_OF_ARMOR` | 348 | HandleAuraModAttackPowerOfArmor | 350 | implemented in Player::UpdateAttackPowerAndDamage |
| 286 | `SPELL_AURA_ABILITY_PERIODIC_CRIT` | 349 | HandleNoImmediateEffect | 351 | implemented in AuraEffect::PeriodicTick |
| 287 | `SPELL_AURA_DEFLECT_SPELLS` | 350 | HandleNoImmediateEffect | 352 | implemented in Unit::MagicSpellHitResult and Unit::MeleeSpellHitResult |
| 288 | `SPELL_AURA_IGNORE_HIT_DIRECTION` | 351 | HandleNoImmediateEffect | 353 | implemented in Unit::MagicSpellHitResult and Unit::MeleeSpellHitResult Unit::RollMeleeOutcomeAgainst |
| 289 | `SPELL_AURA_PREVENT_DURABILITY_LOSS` | 352 | HandleNoImmediateEffect | 354 | implemented in Player::DurabilityPointsLoss |
| 290 | `SPELL_AURA_MOD_CRIT_PCT` | 353 | HandleAuraModCritPct | 355 |  |
| 291 | `SPELL_AURA_MOD_XP_QUEST_PCT` | 354 | HandleNoImmediateEffect | 356 | implemented in Player::RewardQuest |
| 292 | `SPELL_AURA_OPEN_STABLE` | 355 | HandleAuraOpenStable | 357 |  |
| 293 | `SPELL_AURA_OVERRIDE_SPELLS` | 356 | HandleAuraOverrideSpells | 358 | auras which probably add set of abilities to their target based on it's miscvalue |
| 294 | `SPELL_AURA_PREVENT_REGENERATE_POWER` | 357 | HandleModManaRegen | 359 | implemented in Player::Regenerate(Powers power), HandleModManaRegen to refresh regeneration clientside |
| 295 | `SPELL_AURA_295` | 358 | HandleNULL | 360 | spells in 3.3.5 |
| 296 | `SPELL_AURA_SET_VEHICLE_ID` | 359 | HandleAuraSetVehicle | 361 | sets vehicle on target |
| 297 | `SPELL_AURA_BLOCK_SPELL_FAMILY` | 360 | HandleNULL | 362 | pirit Burst spells |
| 298 | `SPELL_AURA_STRANGULATE` | 361 | HandleNULL | 363 | - Strangulating, maybe prevents talk or cast |
| 299 | `SPELL_AURA_299` | 362 | HandleNULL | 364 | unused |
| 300 | `SPELL_AURA_SHARE_DAMAGE_PCT` | 363 | HandleNoImmediateEffect | 365 | implemented in Unit::DealDamage |
| 301 | `SPELL_AURA_SCHOOL_HEAL_ABSORB` | 364 | HandleNoImmediateEffect | 366 | implemented in Unit::CalcHealAbsorb |
| 302 | `SPELL_AURA_302` | 365 | HandleNULL | 367 | spells in 3.3.5 |
| 303 | `SPELL_AURA_MOD_DAMAGE_DONE_VERSUS_AURASTATE` | 366 | HandleNoImmediateEffect | 368 | implemented in Unit::SpellDamageBonus, Unit::MeleeDamageBonus |
| 304 | `SPELL_AURA_MOD_FAKE_INEBRIATE` | 367 | HandleAuraModFakeInebriation | 369 |  |
| 305 | `SPELL_AURA_MOD_MINIMUM_SPEED` | 368 | HandleAuraModIncreaseSpeed | 370 |  |
| 306 | `SPELL_AURA_306` | 369 | HandleNULL | 371 | spells in 3.3.5 |
| 307 | `SPELL_AURA_HEAL_ABSORB_TEST` | 370 | HandleNULL | 372 | spells in 3.3.5 |
| 308 | `SPELL_AURA_MOD_CRIT_CHANCE_FOR_CASTER` | 371 | HandleNoImmediateEffect | 373 | implemented in Unit::isSpellCrit, ObjectAccessor::GetUnitCriticalChance |
| 309 | `SPELL_AURA_309` | 372 | HandleNULL | 374 | spells in 3.3.5 |
| 310 | `SPELL_AURA_MOD_CREATURE_AOE_DAMAGE_AVOIDANCE` | 373 | HandleNoImmediateEffect | 375 | implemented in Spell::CalculateDamageDone |
| 311 | `SPELL_AURA_311` | 374 | HandleNULL | 376 | spells in 3.3.5 |
| 312 | `SPELL_AURA_312` | 375 | HandleNULL | 377 | spells in 3.3.5 |
| 313 | `SPELL_AURA_313` | 376 | HandleNULL | 378 | spells in 3.3.5 |
| 314 | `SPELL_AURA_PREVENT_RESURRECTION` | 377 | HandlePreventResurrection | 379 | todo |
| 315 | `SPELL_AURA_UNDERWATER_WALKING` | 378 | HandleNoImmediateEffect | 380 | todo |
| 316 | `SPELL_AURA_PERIODIC_HASTE` | 379 | HandleNoImmediateEffect | 381 | implemented in AuraEffect::CalculatePeriodic |

### 2.8 What each apply/remove handler does (SpellAuraEffects.cpp)

Mode filter in brackets: R = REAL, C = SEND_FOR_CLIENT mask (R or client resend), A = CHANGE_AMOUNT
mask (R or amount change), S = also STAT, K = also SKILL, RR = REAL or REAPPLY.

Common rule seen in most flag handlers: on remove, if the target still has another effect of the
same type (`HasAuraType`, `Has...Aura()`), the flag is left set - the state is "on while any effect
of the type is on".

Visibility and phase
* `HandleModInvisibilityDetect` 1653-1676 [A]: add/subtract amount to the target's invisibility-detect value for type MiscValue; update visibility.
* `HandleModInvisibility` 1678-1743 [A+C]: add/subtract invisibility value of type MiscValue, glow flag; on real apply removes auras with interrupt flag IMMUNE_OR_LOST_SELECTION.
* `HandleModStealthDetect` 1745-1768 [A]: same for stealth detect.
* `HandleModStealth` 1770-1817 [A+C]: stealth value and flags, creep stand flag, cancels auto-repeat spell; real apply removes IMMUNE_OR_LOST_SELECTION auras.
* `HandleModStealthLevel` 1819-1834 [A]: add/subtract stealth value only.
* `HandleDetectAmore` 1836-1867 [C]: player byte flag by MiscValue.
* `HandleSpiritOfRedemption` 1869-1902 [R]: on apply health set to 1 and an immunity spell cast; on remove the unit dies.
* `HandleAuraGhost` 1904-1929 [C]: ghost flag and server-side ghost visibility.
* `HandlePhase` 1931-1985 [R]: recompute phase mask from all phase auras.

Unit model
* `HandleAuraModShapeshift` 1991-2290 [RR]: set form; remove other shapeshift auras; change power type; set display; on remove restore form/power/display; calls `HandleShapeshiftBoosts` (1350-1643), which casts/removes the form's passive spells and removes auras whose `Stances` no longer fit (`IsRemovedOnShapeLost`).
* `HandleAuraTransform` 2293-2901 [C]: change display id (creature model from MiscValue or per-spell table); records the active transform spell; polymorph side effects.
* `HandleAuraModScale` 2903-2909 [A+C]: recompute object scale.
* `HandleAuraCloneCaster` 2911-2933 [C]: copy caster display.

Fight state
* `HandleFeignDeath` 2939-3056 [R]: interrupt enemies' spells on the target, zero threat, stop combat, set dead-looking flags.
* `HandleModUnattackable` 3058-3078 [C]: NON_ATTACKABLE flag.
* `HandleAuraModDisarm` 3080-3147 [R]: disarm flag per slot (main/off/ranged by aura type), remove/reapply weapon damage and weapon-dependent auras.
* `HandleAuraModSilence` 3149-3176 [R]: SILENCED flag; interrupts current spells whose `PreventionType` is SILENCE.
* `HandleAuraModPacify` 3178-3197 [C]: PACIFIED flag.
* `HandleAuraModPacifyAndSilence` 3199-3214 [C]: both of the above.
* `HandleAuraAllowOnlyAbility` 3216-3235 [C]: player flag.

Tracking, skills
* `HandleAuraTrackCreatures` 3241, `HandleAuraTrackResources` 3257, `HandleAuraTrackStealthed` 3273, `HandleAuraModStalked` 3292, `HandleAuraUntrackable` 3313 [C]: client flags.
* `HandleAuraModPetTalentsPoints` 3335-3348 [A]: recompute pet talents.
* `HandleAuraModSkill` 3350-3365 [A+K]: add/subtract skill bonus (MiscValue = skill).

Movement
* `HandleAuraMounted` 3371-3436 [C]: mount display from creature MiscValue; dismount on remove.
* `HandleAuraAllowFlight` 3438, `HandleAuraWaterWalk` 3458, `HandleAuraFeatherFall` 3480, `HandleAuraHover` 3506, `HandleForceMoveForward` 3540 [C]: movement flags.
* `HandleWaterBreathing` 3528 [C]: refresh breath timers.
* `HandleAuraModIncreaseSpeed` 3823, `...MountedSpeed` 3838, `...SwimSpeed` 3883 [A]: recompute one speed (`UpdateSpeed`); `...FlightSpeed` 3843 [A+C] also toggles flying; `HandleAuraModDecreaseSpeed` 3898 [A] recomputes all seven move types; `HandleAuraModUseNormalSpeed` 3919 [R]. The handlers do not add the amount; `Unit::UpdateSpeed` re-reads all speed effects.

Threat
* `HandleModThreat` 3562 [A], `HandleAuraModTotalThreat` 3571 [A]: rebuild threat modifiers.
* `HandleModTaunt` 3586 [R], `HandleModDetaunt` 3599 [R]: threat manager taunt update.

Control (crowd control)
* `HandleModConfuse` 3617, `HandleModFear` 3629, `HandleAuraModStun` 3639, `HandleAuraModRoot` 3651 [R]: `SetControlled(apply, UNIT_STATE_CONFUSED / FLEEING / STUNNED / ROOT)`; stun and confuse re-evaluate threat suppression.
* `HandlePreventFleeing` 3661 [R]: stops low-health fleeing on creatures.

Charm
* `HandleModPossess` 3679, `HandleModPossessPet` 3701, `HandleModCharm` 3754, `HandleCharmConvert` 3769 [R]: `SetCharmedBy` / `RemoveCharmedBy` with charm type POSSESS / CHARM / CONVERT.
* `HandleAuraControlVehicle` 3788 [A]: enter seat `amount - 1`; exit on remove.

Immunity (all [R])
* `HandleModStateImmunityMask` 3940, `HandleModMechanicImmunity` 3949, `HandleAuraModDmgImmunity` 4056, `HandleAuraModDispelImmunity` 4069: `SpellInfo::ApplyAllSpellImmunitiesTo(target, effect, apply)` - the definition decides what the immunity covers.
* `HandleAuraModEffectImmunity` 3958: immune to spell effect MiscValue (`IMMUNITY_EFFECT`).
* `HandleAuraModStateImmunity` 3981: immune to aura type MiscValue (`IMMUNITY_STATE`); with attribute IMMUNITY_PURGES_EFFECT also removes existing auras of that type.
* `HandleAuraModSchoolImmunity` 3994-4054: immune to school mask MiscValue; banish mechanic adds ISOLATED state; physical immunity removes IMMUNE_OR_LOST_SELECTION auras; a positive spell with IMMUNITY_PURGES_EFFECT removes negative dispellable auras of those schools.

Stats and modifiers - every one of these is [A+S], and writes into the unit's modifier table (`UnitMods` x `UnitModifierType`) or calls a recompute:
* Resistance: `HandleAuraModResistanceExclusive` 4086 (only the excess over the highest other exclusive effect, BASE_VALUE), `HandleAuraModResistance` 4109 (flat, TOTAL_VALUE, per school in mask), `HandleAuraModBaseResistancePCT` 4127 (BASE_PCT), `HandleModResistancePercent` 4148 (TOTAL_PCT, set to product of all such effects), `HandleModBaseResistance` 4170 (flat TOTAL_VALUE), `HandleModTargetResistance` 4185 (client field only; real use in damage code).
* Stats: `HandleAuraModStat` 4207 (flat TOTAL_VALUE on stat MiscValue, -1/-2 = all stats; group-exclusive check), `HandleModPercentStat` 4238 (BASE_PCT, players only), `HandleModTotalPercentStat` 4347 (TOTAL_PCT; keeps health percent for stamina with IS_ABILITY).
* Spell power from stat/AP, healing done: 4273, 4289, 4303, 4319, 4333: recompute `UpdateSpellDamageAndHealingBonus` (client display; real use in bonus code).
* `HandleAuraModResistenceOfStatPercent` 4387: recompute armor. `HandleAuraModExpertise` 4409: recompute expertise.
* Power/regen: `HandleModPowerRegen` 4426, `HandleModPowerRegenPCT` 4446, `HandleModManaRegen` 4451, `HandleAuraModRegenInterrupt` 4650: recompute regen.
* Health/power max: `HandleAuraModIncreaseHealth` 4465 (flat TOTAL_VALUE on UNIT_MOD_HEALTH and current health moved by the same amount, never below 1), `HandleAuraModIncreaseMaxHealth` 4492 (flat, keeps health percent), `HandleAuraModIncreaseEnergy` 4515 (flat on UNIT_MOD_POWER_START+MiscValue), `HandleAuraModIncreaseEnergyPercent` 4535 (TOTAL_PCT), `HandleAuraModIncreaseHealthPercent` 4564 (TOTAL_PCT, keeps percent), `HandleAuraIncreaseBaseHealthPercent` 4588 (BASE_PCT).
* Avoidance/crit/hit: 4608 parry, 4624 dodge, 4637 block, 4655 weapon crit, 4668 hit (players recompute; others add to `m_modMeleeHitChance`/`m_modRangedHitChance`), 4687 spell hit, 4700 spell crit, 4713 spell crit by school, 4728 crit pct.
* Speed of attacks and casts: `HandleModCastingSpeed` 4751 (amount >= 1000 means instant cast; otherwise percent cast-time mod with group exclusivity), `HandleModMeleeRangedSpeedPct` 4775, `HandleModCombatSpeedPct` 4787 (cast + all attack timers, group exclusive), `HandleModAttackSpeed` 4811, `HandleModMeleeSpeedPct` 4822 (group exclusive), `HandleAuraModRangedHaste` 4841, `HandleRangedAmmoHaste` 4851.
* Ratings: `HandleModRating` 4868 (per rating bit in MiscValue), `HandleModRatingFromStat` 4883.
* Attack power: 4903 flat, 4913 ranged flat, 4926 pct (TOTAL_PCT), 4943 ranged pct, 4963/4975/4980 recompute from stat/armor.
* Damage done: `HandleModDamageDone` 4994 (recompute physical; client fields), `HandleModDamagePercentDone` 5018 (recompute; client field = product), `HandleModOffhandDamagePercent` 5044, `HandleShieldBlockValue` 5055, `HandleShieldBlockValuePercent` 5067.
* Power cost: `HandleModPowerCostPCT` 5089 [A] and `HandleModPowerCost` 5102 [A]: per-school cost multiplier / modifier fields.

Others
* `HandleArenaPreparation` 5114 [R], `HandleNoReagentUseAura` 5132 [R], `HandleAuraRetainComboPoints` 5152 [R] (removes combo points only when the aura expired by time).
* `HandleAuraDummy` 5172-5611 [A or REAPPLY]: pet-aura registration, then per-spell-id and per-family content.
* `HandleChannelDeathItem` 5613 [R]: on remove-by-death creates item ItemType x amount for the caster.
* `HandleBindSight` 5658, `HandleFarSight` 5673 [R]: viewpoint.
* `HandleForceReaction` 5699 [A]: forced faction reaction.
* `HandleAuraEmpathy` 5722 [R], `HandleAuraModFaction` 5740 [R], `HandleComprehendLanguage` 5761 [C], `HandleAuraConvertRune` 5779 [R], `HandleAuraOpenStable` 5851 [R], `HandleAuraModFakeInebriation` 5867 [A], `HandleAuraOverrideSpells` 5880 [R], `HandleAuraSetVehicle` 5910 [R], `HandlePreventResurrection` 5942 [R].
* `HandleAuraLinked` 5813-5849: [R] apply casts TriggerSpell on the target (with amount as base points if non-zero); remove removes that aura with the same remove mode; [REAPPLY] sets the linked aura's stack count equal to this aura's.

### 2.9 Periodic tick kinds (`AuraEffect::PeriodicTick`, SpellAuraEffects.cpp:1129-1194)

The aura types that set `m_isPeriodic` (cpp:604-628): OBS_MOD_POWER (default amplitude 1000 if 0),
PERIODIC_DAMAGE, PERIODIC_HEAL, OBS_MOD_HEALTH, PERIODIC_TRIGGER_SPELL,
PERIODIC_TRIGGER_SPELL_FROM_CLIENT, PERIODIC_ENERGIZE, PERIODIC_LEECH, PERIODIC_HEALTH_FUNNEL,
PERIODIC_MANA_LEECH, PERIODIC_DAMAGE_PERCENT, POWER_BURN, PERIODIC_DUMMY,
PERIODIC_TRIGGER_SPELL_WITH_VALUE (14). A script may make any effect periodic (cpp:630).

| aura type(s) | tick handler | lines |
|---|---|---|
| PERIODIC_DUMMY | `HandlePeriodicDummyAuraTick` (content only) | 5956-6011 |
| PERIODIC_TRIGGER_SPELL | `HandlePeriodicTriggerSpellAuraTick`: cast TriggerSpell, fully triggered, on the target, caster = aura caster or the target per `NeedsToBeTriggeredByCaster` | 6013-6254 |
| PERIODIC_TRIGGER_SPELL_FROM_CLIENT | nothing (client casts) | 1159-1161 |
| PERIODIC_TRIGGER_SPELL_WITH_VALUE | `HandlePeriodicTriggerSpellWithValueAuraTick`: same, with base point 0 = amount | 6256-6288 |
| PERIODIC_DAMAGE, PERIODIC_DAMAGE_PERCENT | `HandlePeriodicDamageAurasTick` | 6290-6440 |
| PERIODIC_LEECH | `HandlePeriodicHealthLeechAuraTick` | 6442-6550 |
| PERIODIC_HEALTH_FUNNEL | `HandlePeriodicHealthFunnelAuraTick` | 6552-6579 |
| PERIODIC_HEAL, OBS_MOD_HEALTH | `HandlePeriodicHealAurasTick` | 6581-6720 |
| PERIODIC_MANA_LEECH | `HandlePeriodicManaLeechAuraTick` | 6722-6791 |
| OBS_MOD_POWER | `HandleObsModPowerAuraTick` (percent of max power) | 6793-6825 |
| PERIODIC_ENERGIZE | `HandlePeriodicEnergizeAuraTick` (flat power) | 6827-6859 |
| POWER_BURN | `HandlePeriodicPowerBurnAuraTick` (drain power, deal damage = drained x multiplier) | 6861-6906 |

### 2.10 Proc kinds (`AuraEffect::HandleProc`, SpellAuraEffects.cpp:1290-1326)

| aura type(s) | proc handler | lines |
|---|---|---|
| MOD_CONFUSE, MOD_FEAR, MOD_STUN, MOD_ROOT, TRANSFORM | `HandleBreakableCCAuraProc`: amount is a damage budget; subtract the hit's damage; remove the aura when it reaches 0 | 6908-6916 |
| DUMMY, PROC_TRIGGER_SPELL | `HandleProcTriggerSpellAuraProc`: aura target casts TriggerSpell (triggered) at the other party of the event | 6918-6933 |
| PROC_TRIGGER_SPELL_WITH_VALUE | `HandleProcTriggerSpellWithValueAuraProc`: same with base point 0 = amount | 6935-6954 |
| PROC_TRIGGER_DAMAGE | `HandleProcTriggerDamageAuraProc`: deal amount as spell damage (with done/taken bonuses) to the other party | 6956-6977 |
| RAID_PROC_FROM_CHARGE | `HandleRaidProcFromChargeAuraProc`: zero own charges, recast the aura on a random group member in radius carrying the remaining charges, cast the trigger on self (spell ids in code) | 6979-7025 |
| RAID_PROC_FROM_CHARGE_WITH_VALUE | `HandleRaidProcFromChargeWithValueAuraProc`: same, jumping to the group member with most missing health (Prayer of Mending only) | 7027-7075 |

`CheckEffectProc` (1196-1288) filters per effect before the proc: breakable CC needs a damaging hit
and ignores its own spell's first hit; MECHANIC_IMMUNITY / MOD_MECHANIC_RESISTANCE need the spell's
mechanic to match MiscValue; MOD_CASTING_SPEED_NOT_STACK needs a spell with cast time; SPELL_MAGNET
needs a redirectable spell; power-cost auras need school match and a cost; REFLECT_SPELLS_SCHOOL needs
school match; MOD_DAMAGE_FROM_CASTER needs the actor to be the caster; extra-attack triggers cannot
chain themselves.

## 3. The order of work

### 3.1 Creation: `Aura::TryRefreshStackOrCreate` (SpellAuras.cpp:270-294)

1. `BuildEffectMaskForOwner` (242-268): keep only effects that a unit may own
   (`IsUnitOwnedAuraEffect`) or, for a dynamic object, only `SPELL_EFFECT_PERSISTENT_AREA_AURA`. Empty
   mask -> nothing.
2. `Unit::_TryStackingOrRefreshingExistingAura` (Unit.cpp:4386-4443): unless the spell is multi-slot,
   look up an owned aura of the same spell from the same caster (any caster if
   `SPELL_ATTR0_CU_SINGLE_AURA_STACK`; same item for passives/enchant procs). If found and the effect
   mask matches: overwrite each effect's base points with the new ones, update cast item, call
   `ModStackAmount(+1, BY_DEFAULT, periodicReset)` (see 3.6) and return it ("refresh").
3. Otherwise `Aura::Create` (308-351): resolve caster; refuse a non-self single-target aura on an
   owner that is not in world; `new UnitAura` or `new DynObjAura`.
4. `Aura::Aura` constructor (353-369): store identity, caster level; start the 1 s drain timer if the
   spell drains per second; `m_maxDuration = m_duration = CalcMaxDuration(caster)`;
   `m_procCharges = CalcMaxCharges(caster)`; `m_isUsingCharges = charges != 0`.
5. `UnitAura` constructor (2874-2881): DR group NONE, `LoadScripts` (2447-2464), `_InitEffects`
   (379-389) creating each `AuraEffect`, then `Unit::_AddAura` (Unit.cpp:4445-4480).
   `DynObjAura` (2977-2986): `LoadScripts`, `_InitEffects`, attach to the dynamic object.
6. `AuraEffect` constructor (SpellAuraEffects.cpp:384-403): `CalculatePeriodic(create=true)` ->
   `CalculatePeriodicData` -> `m_amount = CalculateAmount(caster)` -> caster level, resilience flag ->
   `CalculateSpellMod` -> channel snapshot.
7. `Unit::_AddAura`: insert in owned auras; `_RemoveNoStackAurasDueToAura(owned=true)` - if this aura
   is not the highest exclusive it removes itself, else removes owned auras it cannot stack with; if
   single-target, register in caster's single-cast list and remove the caster's other single-target
   auras that `IsSingleTargetWith` this one (SpellAuras.cpp:1181-1204).
8. `Create` returns null if the aura was removed during step 7.

### 3.2 Amount: `AuraEffect::CalculateAmount` (SpellAuraEffects.cpp:452-582)

1. `Effects[i].CalcValue(caster, &m_baseAmount)` (base points plus die, scaled by level - SpellInfo).
2. If zero and cast by an item with a random suffix: amount from the suffix allocation.
3. Per type: CONFUSE/FEAR/STUN/ROOT/TRANSFORM become non-recalculable; if the spell has proc flags
   (and is not a proc-trigger), amount becomes a damage-break budget = warrior base health at caster
   level / 4.75, raised by override-class-script 7801 (cpp:492-523). SCHOOL_ABSORB and MANA_SHIELD
   become non-recalculable (524-527).
4. `m_oldAmount = amount x stacks` (554).
5. Caster "done" bonuses are folded in now, for unit auras: PERIODIC_DAMAGE/LEECH -> `SpellDamageBonusDone(... DOT ..., pctMods, 1)`; PERIODIC_HEAL -> `SpellHealingBonusDone`; DAMAGE_SHIELD -> direct-damage bonus (557-576). This is the snapshot.
6. Script hook `CalcAmount` (578).
7. `amount *= stackAmount` (580). Stacks multiply the whole amount.

### 3.3 Period: `AuraEffect::CalculatePeriodic` (599-688)

1. `m_amplitude = Effects[i].Amplitude`; mark periodic by type (604-628); script hook (630).
2. If periodic: amplitude <= 0 becomes 1000; apply caster spell mod `SPELLMOD_ACTIVATION_TIME`; if the
   caster has PERIODIC_HASTE affecting the spell or the spell has `SPELL_ATTR5_SPELL_HASTE_AFFECTS_PERIODIC`,
   amplitude x caster cast-speed multiplier (639-653).
3. Loaded from DB: tick number and timer recovered from remaining duration (655-661).
4. Created or reapplied: tick number 0; the timer is reset on create, and on reapply only for types
   other than PERIODIC_DAMAGE and PERIODIC_DAMAGE_PERCENT (a DoT keeps its phase on refresh). Reset
   timer = amplitude (first tick one period after apply); with `SPELL_ATTR5_EXTRA_INITIAL_PERIOD` from a totem caster,
   100 ms and the duration lengthened by 100 (664-686).
5. `GetTotalTicks` (7077-7091) = maxDuration / amplitude, +1 with EXTRA_INITIAL_PERIOD.

`CalculatePeriodicData` (584-597) snapshots `m_pctMods` (caster percent done mods for DoT/HoT) and
`m_critChance` (`CalcPeriodicCritChance`, 1073-1104: 0 unless the caster has
ABILITY_PERIODIC_CRIT affecting the spell or content exceptions; then target taken-crit mods).

### 3.4 Application to targets: `Aura::UpdateTargetMap` (SpellAuras.cpp:578-767)

Called from `ApplyForTargets` (h:123) after creation by the spell code, and every 500 ms from
`UpdateOwner`.

1. Reset interval to 500 ms; `FillTargetMap` builds `{unit -> effect mask}`:
   * `UnitAura::FillTargetMap` (2908-2975): APPLY_AURA -> owner only; area auras (PARTY, RAID,
     FRIEND, ENEMY, PET, OWNER) -> units in `CalcRadius` around the owner by grid search, unless the
     owner is banished.
   * `DynObjAura::FillTargetMap` (2995-3053): units in the dynamic object's radius, friendly or any or
     AoE-hostile by TargetB, with line-of-sight check unless the spell ignores it.
2. For each existing application: target gone from the map -> to remove. Otherwise, for area auras
   strip immune effects; paladin-aura dominance (535-576, 615-627); effect mask changed or
   `CanBeAppliedOn` false -> to remove; else drop from the "new" map.
3. For each new target: strip effects the target is immune to; skip if no effect left, immune to the
   spell, `CanBeAppliedOn` false (1976-1996, script `CheckAreaTarget`), or not
   `IsHighestExclusiveAura(this, removeOthers=true)` (Unit.cpp:4325-4384). Dynamic-object auras skip
   flying targets and, with `ONLY_ONE_AREA_AURA`, targets that already have it. Unit auras on a target
   other than the owner skip if any aura on the target cannot stack with this one (`CanStackWith`).
   Survivors get `Unit::_CreateAuraApplication` (Unit.cpp:4484-4520): refuse dead targets unless death
   persistent / allowing dead target; `new AuraApplication` (picks visible slot, sets flags); insert
   in applied auras, interruptible list (owner only), aura-state map; `Aura::_ApplyForTarget`
   (436-457) records it and starts an "infinite" cooldown for cooldown-on-event spells.
4. Remove listed applications with `_UnapplyAura(..., BY_DEFAULT)` (750-752).
5. If `apply`: for each new target `Unit::_ApplyAura(aurApp, mask)` (Unit.cpp:4536-4579):
   `_RemoveNoStackAurasDueToAura(owned=false)`; set aura state; sit if the spell needs it;
   `HandleAuraSpecificMods(apply=true, onReapply=false)` (SpellAuras.cpp:1305-1974); then for each
   effect `AuraApplication::_HandleEffect(i, true)`; script `OnAuraApply`. Each step stops if the
   application got a remove mode.

### 3.5 One effect on: `AuraApplication::_HandleEffect` (161-185) -> `AuraEffect::HandleEffect` (SpellAuraEffects.cpp:755-804)

1. Set the effect bit in `_flags`; call `HandleEffect(REAL, apply)`.
2. REAL: `_RegisterAuraEffect` adds/removes the effect in `m_modAuras[type]` - always before the
   handler (768-769).
3. If the effect is disabled by `_disableMask`, stop (775).
4. Amount-mask modes: `ApplySpellMod` (813-924) adds/removes the effect's `SpellModifier` on a player
   and, unless the aura uses charges, recalculates the owner's (and pet's) passive/permanent auras
   affected by that modifier (only for ops ALL_EFFECTS / EFFECT1..3).
5. Script `OnEffectApply` / `OnEffectRemove`; if a script prevented default or removed the aura, stop.
6. `AuraEffectHandler[type](aurApp, mode, apply)`.
7. Unless removed meanwhile: script `AfterEffectApply` / `AfterEffectRemove`.
8. On remove, `_HandleEffect` also calls `CleanupTriggeredSpells` (1328-1348): remove the aura of the
   effect's TriggerSpell if that spell is permanent.
9. Mark client update.

### 3.6 Restack and refresh: `Aura::ModStackAmount` (SpellAuras.cpp:1056-1092)

1. New stacks = old + num. On increase, cap at `SpellInfo::StackAmount` (non-stackable -> 1). At <= 0,
   `Remove(removeMode)` and return.
2. `refresh = new >= old && (StackAmount || !SPELL_ATTR1_AURA_UNIQUE)`. If refresh:
   `RefreshSpellMods` (restore player's mods), `RefreshTimers(periodicReset)` (944-963: recompute max
   duration, `RefreshDuration` - duration = max, drain timer reset, tick counters reset - and
   recompute each effect's period and snapshot), and reset charges to `CalcMaxCharges`.
3. `SetStackAmount` (1030-1054): store; for each live application `HandleAuraSpecificMods(remove,
   onReapply=true)`; every effect `ChangeAmount(CalculateAmount(caster), mark=false,
   onStackOrReapply=true)`; then `HandleAuraSpecificMods(apply, onReapply=true)` (which syncs the
   stack count of `spell_linked_spell` aura links).

`AuraEffect::ChangeAmount` (713-753): mode = CHANGE_AMOUNT if the value changed, plus REAPPLY if from a
restack. For each application with this effect: unregister, `HandleEffect(mode, false)`. Then set
`m_amount` (and `m_canBeRecalculated = false` if `mark`), recompute the spellmod. Then for each still-
live application: register, `HandleEffect(mode, true)`. An amount change is a full unapply/reapply
of the effect at the old and new value.

### 3.7 Time: per unit update

`Unit::_UpdateSpells` (Unit.cpp:3729-3770): for each owned aura, `Aura::UpdateOwner(diff)`; then
remove expired auras with BY_EXPIRE and channeled auras whose caster is not on the map with
BY_CANCEL; then send client updates for visible auras that need it; then delete removed auras.

`Aura::UpdateOwner` (SpellAuras.cpp:791-831): mark the caster's current matching spell as the
"mod-taking" spell; `Update(diff)`; area refresh when the 500 ms interval elapses; each effect's
`AuraEffect::Update(diff)`; clear the mod-taking spell; delete removed applications.

`Aura::Update` (833-877): if duration > 0, subtract diff (floor 0); each elapsed second, take
`ManaPerSecond + ManaPerSecondPerLevel x level` of `PowerType` (health or a power) from the caster,
and `Remove()` the aura if the caster cannot pay.

`AuraEffect::Update` (926-954): if periodic and (duration >= 0 or passive or permanent): timer -= diff;
while timer <= 0: stop if non-permanent and the next tick would exceed `GetTotalTicks`; ++tick;
timer += amplitude; `UpdatePeriodic` (956-1071, content plus script `OnEffectUpdatePeriodic`); then
`PeriodicTick` for each application that has this effect. Ticks are caught up in a loop when diff
spans several periods.

`PeriodicTick` (1129-1194): script `OnEffectPeriodic` may prevent; channel facing update; dispatch
by type (2.9).

### 3.8 The damage tick: `HandlePeriodicDamageAurasTick` (6290-6440)

1. Target dead -> nothing. Target immune to damage or a totem -> immune log, stop.
2. Persistent-area-aura ticks roll a spell hit and may miss silently.
3. Content: some DoTs remove themselves at a health threshold.
4. damage = max(amount, 0); PERCENT type: damage = ceil(maxHealth x amount%).
5. Script hooks `ModifyPeriodicDamageAurasTick`, AI `OnCalculatePeriodicTickReceived`.
6. PERIODIC_DAMAGE: dynamic-object auras add caster done bonus now (unit auras did it at amount time);
   then target `SpellDamageBonusTaken(... DOT, stacks)`; then armor mitigation if the school is
   physical-affected.
7. Crit roll with the snapshot `m_critChance`; crit bonus.
8. AoE damage reduction if the effect is area-like and the spell does not ignore taken modifiers.
9. Resilience reduction if `m_applyResilience`.
10. `CalcAbsorbResist` (absorb shields and resistance), `DealDamageMods`.
11. Proc flags: attacker DONE_PERIODIC, victim TAKEN_PERIODIC (+TAKEN_DAMAGE if damage > 0), hit
    mask INTERNAL_DOT + NORMAL/CRITICAL + ABSORB.
12. Periodic log to client; `DealDamage`; `ProcSkillsAndAuras`.

Leech (6442-6550) is the same up to damage, then heals the caster for dealt x `CalcValueMultiplier`
with caster healing bonuses, threat = heal/2 (halved again for paladins). Heal tick (6581-6720):
skip if target dead, immune, caster dead for per-second-cost heals, or permanent aura on full health;
OBS_MOD_HEALTH is percent of max health times taken percent mods; PERIODIC_HEAL adds the caster's
MOD_HEALING_DONE_PERCENT multiplier then target taken bonus; crit; heal absorb; `DealHeal`; threat
gain/2; health-funnel self-damage; procs (not for item heals or OBS_MOD_HEALTH). Power ticks
(6722-6906) move power with `ModifyPower` and log.

### 3.9 Proc: `Aura::GetProcEffectMask` -> `PrepareProcToTrigger` -> `TriggerProcOnEvent` (2207-2436)

`GetProcEffectMask` (2228-2362), in order, any failure returns 0:
1. A `SpellProcEntry` must exist for the aura spell.
2. The proc spell is not triggered by this aura; triggered spells cannot proc it unless
   `SPELL_ATTR3_CAN_PROC_FROM_PROCS`, `PROC_ATTR_TRIGGERED_CAN_PROC`, auto-attack, or kill/death
   events (or the triggering spell has `SPELL_ATTR3_NOT_A_PROC`); item casts blocked with
   `PROC_ATTR_CANT_PROC_FROM_ITEM_CAST`.
3. Stealth auras ignore friendly / positive / don't-break-stealth spells.
4. Has charges if using charges; not on proc cooldown.
5. `SpellMgr::CanSpellTriggerProcOnEvent(procEntry, event)` (the table's flags and masks).
6. `PROC_ATTR_REQ_SPELLMOD`: the proc spell must have used this aura's spellmod.
7. Conditions table (`CONDITION_SOURCE_TYPE_SPELL_PROC`).
8. Script `CheckProc`.
9. Per effect: drop effects in `DisableEffectsMask` or failing `CheckEffectProc`; none left -> 0.
10. Passive auras with an equipped-item requirement check the weapon/shield used.
11. Roll `CalcProcChance` (2364-2401): table chance, or PPM from attack speed / cast time (min
    1.5 s); then caster spellmod `CHANCE_OF_SUCCESS`; then `PROC_ATTR_REDUCE_PROC_60` level falloff.

`PrepareProcToTrigger` (2207-2226): script `PrepareProc` may cancel; take one charge (unless the
proc spell has `SPELL_ATTR6_DO_NOT_CONSUME_RESOURCES`); start proc cooldown for the whole aura.

`TriggerProcOnEvent` (2403-2422): script `OnProc` (may prevent); else each selected effect's
`HandleProc` (script `OnEffectProc`, the type's proc handler, script `AfterEffectProc`) and script
`AfterProc`; then `ConsumeProcCharges` (2424-2436): with `PROC_ATTR_USE_STACKS_FOR_CHARGES` drop one
stack, else remove the aura if charges reached 0.

### 3.10 Removal

* `UnitAura::Remove(mode)` (2901-2906) -> `Unit::RemoveOwnedAura` (Unit.cpp:4730-4779): out of
  owned auras, into removed list; unregister single target; `Aura::_Remove(mode)`.
  `DynObjAura::Remove` (2988-2993) calls `_Remove` directly.
* `Aura::_Remove` (518-530): mark removed; for each application `target->_UnapplyAura(app, mode)`.
* `Unit::_UnapplyAura` (Unit.cpp:4582-4675): set remove mode; drop from applied auras,
  interruptible list, aura-state map; `AuraApplication::_Remove` (SpellAuras.cpp:94-122: free or hand
  over the visible slot, send remove packet); `Aura::_UnapplyForTarget` (459-514: forget target, end
  the event cooldown); `_HandleEffect(i, false)` for each applied effect; totem dies if its passive
  aura expired; clear aura state if no other aura holds it; `HandleAuraSpecificMods(apply=false)`
  (linked spells on remove, content); script `OnAuraRemove`; creature AI `OnAuraRemove`.
* Deletion happens later (`_DeleteRemovedApplications`, 2438-2445; Unit `_DeleteRemovedAuras`).

## 4. The rules

### 4.1 Stacking and replacing

* Same spell, same caster (or any caster with SINGLE_AURA_STACK): never a second instance; the
  existing one is restacked/refreshed (Unit.cpp:4386-4443). Multi-slot auras skip this and always
  create a new instance.
* Stack count: +1 per reapplication, capped at `StackAmount` (0 -> stays 1); amount = per-stack amount
  x stacks (SpellAuraEffects.cpp:580). A reapplication refreshes duration and charges unless it
  lowered stacks, or the spell is non-stacking and `AURA_UNIQUE` (SpellAuras.cpp:1076).
* `Aura::CanStackWith(existing)` (2027-2180), in order:
  1. itself -> stacks.
  2. existing is a dynamic-object aura -> stacks, except same caster same spell with PERIODIC_DAMAGE.
  3. passive, same caster, different rank or same id without item -> does not stack (unless both
     from different items).
  4. one triggers the other -> stacks.
  5. `IsAuraExclusiveBySpecificWith` (or per-caster variant, same caster) -> does not stack.
  6. spell group rule (`SpellMgr::CheckSpellGroupStackRules`): EXCLUSIVE and EXCLUSIVE_HIGHEST ->
     no; EXCLUSIVE_FROM_SAME_CASTER -> no if same caster; DEFAULT / EXCLUSIVE_SAME_EFFECT -> continue.
  7. different SpellFamily -> stacks.
  8. different casters: channeled existing -> stacks; `SPELL_ATTR3_DOT_STACKING_RULE` -> stacks;
     either has a periodic type (DAMAGE, DUMMY, HEAL, TRIGGER_SPELL, ENERGIZE, MANA_LEECH, LEECH,
     POWER_BURN, OBS_MOD_POWER, OBS_MOD_HEALTH, TRIGGER_SPELL_WITH_VALUE) that is not area-targeted ->
     stacks.
  9. both CONTROL_VEHICLE -> stacks if a seat is free.
  10. same rank chain: stacks only for different-caster paladin auras, multi-slot non-area auras, or
      passive/enchant-proc auras from different items; otherwise does not stack.
  11. otherwise stacks.
  A new aura that cannot stack with an old one removes the old one (`_RemoveNoStackAurasDueToAura`,
  Unit.cpp:4698-4719), unless the new one is not the highest of an EXCLUSIVE_HIGHEST group, in which
  case the new one removes itself.
* EXCLUSIVE_HIGHEST (Unit.cpp:4335-4384): compare |amount|; on tie, the number of effects; on tie and
  different rank chains, the longer max duration (permanent wins). Higher removes the lower's
  application on that unit (except area auras on their own owner); lower is refused.
* EXCLUSIVE_SAME_EFFECT is applied inside stat handlers: `GetHighestExclusiveSameEffectSpellGroupValue`
  - if another effect of the group is as strong or stronger the handler does nothing; otherwise it
  removes the weaker contribution and applies its own (SpellAuraEffects.cpp:4219-4235, 4765-4772,
  4793-4808, 4828-4838).
* `IsAuraStronger` (SpellAuras.cpp:1998-2025): for same type and MiscValue, larger |amount| is
  stronger; on tie, a non-passive non-permanent aura with longer remaining duration.
* Paladin auras (SpellSpecific AURA) of one chain from different casters coexist; only the strongest
  keeps effects on each target (535-576, 615-627, 725-743).
* Single-target auras: one per caster per "single target group" (same rank chain, same specific type
  JUDGEMENT or MAGE_POLYMORPH, or both CONTROL_VEHICLE); a new one removes the older
  (SpellAuras.cpp:1181-1204, Unit.cpp:4464-4478).

### 4.2 Duration

* `CalcMaxDuration` (SpellAuras.cpp:879-901): caster's `CalcSpellDuration` (or the spell's duration
  with no caster); passive without a duration entry -> -1; script `OnCalcMaxDuration`; then
  `SPELLMOD_DURATION` from the caster's modifiers unless permanent.
* `SetDuration(d, withMods)` (903-913), `RefreshDuration(withMods)` (915-942): duration = max (or the
  spell max x cast-speed when haste affects periodics), tick counters reset.
* `RefreshTimersWithMods` (966-985): "dot rolling" - recompute max duration with haste, refresh,
  recompute periods without resetting the timer.
* Expiry is checked only in the owner's update; removal mode EXPIRE.

### 4.3 Charges

* Max charges = `SpellProcEntry.Charges` if a proc entry exists, else `SpellInfo::ProcCharges`; then
  `SPELLMOD_CHARGES` (996-1006).
* `ModCharges(num)` (1008-1028): only when using charges; increases capped at max; <= 0 removes.
* A proc takes one charge in `PrepareProcToTrigger` and removes the aura at 0 in
  `ConsumeProcCharges`; with `USE_STACKS_FOR_CHARGES` a stack is dropped instead.
* Client shows stacks if the spell is stackable, else charges (cpp:213).

### 4.4 Immunity

* At application: per effect `IsImmunedToSpellEffect` strips effects; `IsImmunedToSpell` refuses the
  whole aura (SpellAuras.cpp:604-608, 664-670). Area auras re-check every 500 ms.
* At tick: damage ticks check `IsImmunedToDamage`; heal/energize/leech-mana/funnel ticks check
  `IsImmunedToAuraPeriodicTick`; immune ticks send an immune log (SpellAuraEffects.cpp:1123-1127).
* Immunity sources are auras: EFFECT (spell effect id), STATE (aura type), SCHOOL (school mask),
  DAMAGE, DISPEL, MECHANIC, MECHANIC_IMMUNITY_MASK - all write the unit's immunity lists through
  `ApplySpellImmune` / `ApplyAllSpellImmunitiesTo`. `SPELL_ATTR1_IMMUNITY_PURGES_EFFECT` also removes
  existing auras the new immunity covers (3990-3991, 4029-4053).
* `spell_linked_spell` with a negative id in the aura-link slot grants `IMMUNITY_ID` to that spell
  while the aura is on (SpellAuras.cpp:1340-1341, 1364-1365).

### 4.5 Dispel

* `CalcDispelChance(target, offensive)` (1221-1240): resist = caster `SPELLMOD_RESIST_DISPEL_CHANCE`
  + (offensive only) target's total MOD_DISPEL_RESIST; clamp 0..100; chance = 100 - resist.
* Hooks `OnDispel` / `AfterDispel` (2481-2505). The dispel itself is in Unit / Spell (not in these
  files); dispel removes with `AURA_REMOVE_BY_ENEMY_SPELL`.

### 4.6 Procs and what may trigger what

See 3.9. Additionally an aura never procs from a spell it triggered (2240); the proc cooldown is per
aura, not per application (2224-2225); CC auras with proc flags break after a damage budget
(6908-6916); auras with charges do not re-mod passive auras when their spellmod applies (cpp:821).

### 4.7 Modifiers and how they combine

* Unit stat modifiers (`UnitMods` x `BASE_VALUE / BASE_PCT / TOTAL_VALUE / TOTAL_PCT`):
  flat effects add with `HandleStatFlatModifier(..., apply)` (add on apply, subtract on remove).
  Percent effects are multiplicative: on apply `ApplyStatPctModifier(pct)`; on remove the slot is
  set to the product of all remaining effects (`GetTotalAuraMultiplier...`) (e.g. 4127-4146,
  4238-4271, 4535-4562, 4564-4586, 4926-4941). Which slot each type writes is in 2.8.
* "Exclusive" resistance effects only contribute their excess over the highest other (4086-4107).
* Many types are not applied at all but summed/multiplied/maxed at use time from
  `m_modAuras[type]` (the `HandleNoImmediateEffect` rows, 2.7). Examples in these files: heal tick
  uses `GetMaxNegativeAuraModifier` + `GetMaxPositiveAuraModifier` (only the strongest of each sign)
  for MOD_HEALING_PCT, MOD_HOT_PCT (6613-6628); MOD_DISPEL_RESIST is summed (1235).
* Spell modifiers (ADD_FLAT_MODIFIER 107, ADD_PCT_MODIFIER 108): `CalculateSpellMod` (690-711) builds a
  `SpellModifier {op = MiscValue, type = flat|pct, spellId, mask = SpellClassMask, value = amount}`;
  it is added to the player on apply (813-818) and consulted by `ApplySpellMod(spellId, op, value)`
  for duration, charges, activation time, chance of success, dispel resist and every other op.
  `IsAffectedOnSpell` (1106-1116): an effect affects a spell when the spell's family and class mask
  match the effect's SpellClassMask.
* Snapshots: DoT/HoT/damage-shield amounts include caster done bonuses at creation/restack; crit
  chance and percent mods are snapshotted in `CalculatePeriodicData`; only target "taken" bonuses
  are applied per tick (except dynamic-object auras, which take done bonuses per tick).

### 4.8 Caps and floors

* Stacks <= `StackAmount`; charges <= max charges on increase; visible auras <= 255 slots.
* Tick amounts are floored at 0 (6339, 6459, 6601, 6740, 6848, 6875).
* Health from MOD_INCREASE_HEALTH removal never drops below 1 (4483-4486); max-health changes keep
  the percentage (4499-4512, 4572-4585).
* Health funnel never kills the donor (6565-6566). Mana leech of percent spells is capped at 2x the
  percent of the caster's max (6744-6751).
* Dispel resist clamped 0..100 (1237-1238). Amplitude <= 0 becomes 1000 (636-637).

### 4.9 School and type checks

School masks are effect MiscValues for resistance, damage done, school immunity, power cost and
reflect auras (iterated bit by bit over `MAX_SPELL_SCHOOL`). Armor applies to ticks whose school is
armor-reduced (6364). Proc filters check school masks (1245, 1252).

### 4.10 Interruption

* Auras with `AuraInterruptFlags` are put on the owner's interruptible list at application
  (Unit.cpp:4509-4513); events elsewhere call `RemoveAurasWithInterruptFlags(flag)`. In these files:
  stealth, invisibility, phase, school immunity to physical, unattackable and feign death fire
  `AURA_INTERRUPT_FLAG_IMMUNE_OR_LOST_SELECTION`; mana leech fires `AURA_INTERRUPT_FLAG_TAKE_DAMAGE`
  (6775).
* Silence interrupts current spells with `PreventionType == SILENCE` (3162-3166); feign death
  interrupts enemies' unit-targeted spells on the target (2963-2995).
* Shapeshift loss removes auras whose `Stances` do not fit the new form (1627-1636).
* Death: auras that are not death-persistent are removed with BY_DEATH (in Unit); a dead target
  refuses new non-death-persistent applications (Unit.cpp:4499-4500).
* Per-second drain: aura removed when the caster cannot pay (SpellAuras.cpp:855-871).

## 5. Where the data comes from

* **DBC stores via `SpellInfo`** (definition): `Effects[i]` - `Effect`, `ApplyAuraName`,
  `BasePoints`, `DieSides`, `Amplitude`, `MiscValue`, `MiscValueB`, `TriggerSpell`, `SpellClassMask`,
  radius, TargetA/B, ItemType, value multiplier; spell-level fields `StackAmount`, `ProcCharges`,
  `ProcFlags`, duration entry, `ManaPerSecond(PerLevel)`, `PowerType`, `AuraInterruptFlags`,
  `Stances`, `Mechanic`, `Dispel`, `SchoolMask`, `SpellFamilyName/Flags`, attributes
  (SPELL_ATTR0..7 and core `SPELL_ATTR0_CU_*`). Other stores read here: `ItemRandomSuffix`,
  `SpellItemEnchantment` (amount for suffix items, SpellAuraEffects.cpp:465-485),
  `OverrideSpellData` (5895), `GlyphProperties` (1489), creature templates (mount, transform models).
* **World DB tables via `SpellMgr` / `ConditionMgr`**: `spell_proc` (`SpellProcEntry`: chance, PPM,
  cooldown, charges, attributes, disable-effects mask, event masks - SpellAuras.cpp:999-1000,
  2220-2230); `spell_group` + `spell_group_stack_rules` (`CheckSpellGroupStackRules`, 2070); spell
  ranks (rank chains); `spell_linked_spell` (`GetSpellLinked`, 1336-1381); `spell_area`
  (`GetSpellAreaForAuraMapBounds`, 1310-1328); `spell_pet_auras` (`GetPetAura`, 5184); `conditions`
  with source `SPELL_PROC` (2290-2293); creature base stats (the CC damage budget, 507).
* **Character DB**: saved auras restored by `SetLoadedState` (1242-1260): max duration, duration,
  charges, stacks, recalculate mask and amounts; `CanBeSaved` (1136-1174) decides what is saved
  (not passive, not channeled, not single-target from others, not out of charges; core attributes
  can force either way).
* **In code**: the 317-entry handler table; per-type amount and period rules; content switches by
  spell id and family (`HandleAuraSpecificMods`, `HandleAuraDummy`, `HandleShapeshiftBoosts`,
  transform models, periodic dummy/trigger cases, `UpdatePeriodic`, absorb order predicate).
* **Script hooks**: `AuraScript` objects created per spell by `sScriptMgr->CreateAuraScripts`
  (2447-2464). Hook points (each with a `CallScript...` at the given lines): CheckAreaTarget 2466,
  Dispel 2481, AfterDispel 2494, EffectApply 2507, EffectRemove 2527, AfterEffectApply 2546,
  AfterEffectRemove 2560, EffectPeriodic 2574, EffectUpdatePeriodic 2594, EffectCalcAmount 2608,
  EffectCalcPeriodic 2622, EffectCalcSpellMod 2636, EffectAbsorb 2650, EffectAfterAbsorb 2668,
  EffectManaShield 2682, EffectAfterManaShield 2696, EffectSplit 2710, CheckProc 2724,
  CheckEffectProc 2740, AfterCheckProc 2757, PrepareProc 2773, Proc 2792, AfterProc 2809,
  EffectProc 2822, AfterEffectProc 2841. "Prevent default" exists on EffectApply/Remove,
  EffectPeriodic, EffectAbsorb, PrepareProc, Proc and EffectProc. Global `ScriptMgr` hooks:
  `OnCalcMaxDuration` (895), `OnAuraApply` (Unit.cpp:4437, 4578), `OnAuraRemove` (Unit.cpp:4671),
  `ModifyPeriodicDamageAurasTick` (6349, 6462, 6667), `ModifyHealReceived` (6668), `OnDummyEffect`
  (6283), anticheat hooks in movement handlers; creature AI `OnCalculatePeriodicTickReceived`,
  `OnAuraRemove`.

## 6. Function by function

### 6.1 SpellAuraEffects.cpp (7091 lines, the largest file)

| lines | function | what it does |
|---|---|---|
| 63-382 | `AuraEffectHandler[]` | type -> apply/remove handler |
| 384-403 | `AuraEffect::AuraEffect` | build effect: period, snapshot, amount, spellmod, channel data |
| 405-409 | `~AuraEffect` | free spellmod and channel data |
| 411-430 | `GetTargetList`, `GetApplicationList` | applications that have this effect |
| 432-450 | `GetId`, `GetMiscValueB`, `GetMiscValue`, `GetAuraType` | read the definition |
| 452-582 | `CalculateAmount` | base value, suffix items, CC budget, caster done bonus snapshot, script, x stacks |
| 584-597 | `CalculatePeriodicData` | snapshot pct mods and crit chance |
| 599-688 | `CalculatePeriodic` | periodic flag, amplitude with mods/haste, tick/timer reset or reload |
| 690-711 | `CalculateSpellMod` | build the SpellModifier of flat/pct modifier auras |
| 713-753 | `ChangeAmount` | unapply at old amount, set, reapply at new amount |
| 755-804 | `HandleEffect(AuraApplication*)` | register, disable check, spellmod, scripts, dispatch, after-scripts |
| 806-811 | `HandleEffect(Unit*)` | same by target |
| 813-924 | `ApplySpellMod` | add/remove player spellmod and recalc affected passive auras |
| 926-954 | `Update` | run the tick loop |
| 956-1071 | `UpdatePeriodic` | per-tick pre-step (content) and script hook |
| 1073-1104 | `CalcPeriodicCritChance` | periodic crit chance |
| 1106-1121 | `IsAffectedOnSpell`, `HasSpellClassMask` | family/class mask match |
| 1123-1127 | `SendTickImmune` | immune log |
| 1129-1194 | `PeriodicTick` | script hook, dispatch to tick handler |
| 1196-1288 | `CheckEffectProc` | per-type proc filter |
| 1290-1326 | `HandleProc` | script hook, dispatch to proc handler |
| 1328-1348 | `CleanupTriggeredSpells` | remove permanent triggered aura on effect removal |
| 1350-1643 | `HandleShapeshiftBoosts` | form passives on/off; remove stance-bound auras |
| 1653-1985 | visibility and phase handlers | see 2.8 |
| 1991-2933 | unit model handlers (shapeshift, transform, scale, clone) | see 2.8 |
| 2939-3235 | fight handlers (feign death, unattackable, disarm, silence, pacify, allow-only-ability) | see 2.8 |
| 3241-3365 | tracking, pet talents, skill | see 2.8 |
| 3371-3556 | movement flags | see 2.8 |
| 3562-3611 | threat handlers | see 2.8 |
| 3617-3673 | control handlers | see 2.8 |
| 3679-3818 | charm and vehicle | see 2.8 |
| 3823-3934 | speed handlers | see 2.8 |
| 3940-4076 | immunity handlers | see 2.8 |
| 4086-4201 | resistance handlers | see 2.8 |
| 4207-4421 | stat handlers | see 2.8 |
| 4426-4602 | regen, health and power max handlers | see 2.8 |
| 4608-4745 | avoidance, hit, crit handlers | see 2.8 |
| 4751-4862 | cast and attack speed handlers | see 2.8 |
| 4868-4990 | rating and attack power handlers | see 2.8 |
| 4994-5083 | damage done, block value | see 2.8 |
| 5089-5166 | power cost, arena prep, no reagent, combo points | see 2.8 |
| 5172-5611 | `HandleAuraDummy` | pet auras + content |
| 5613-5954 | other handlers (channel death item ... prevent resurrection) | see 2.8 |
| 5956-6011 | `HandlePeriodicDummyAuraTick` | content |
| 6013-6254 | `HandlePeriodicTriggerSpellAuraTick` | content for missing trigger ids, then generic triggered cast |
| 6256-6288 | `HandlePeriodicTriggerSpellWithValueAuraTick` | triggered cast with amount |
| 6290-6440 | `HandlePeriodicDamageAurasTick` | DoT pipeline (3.8) |
| 6442-6550 | `HandlePeriodicHealthLeechAuraTick` | DoT + heal caster |
| 6552-6579 | `HandlePeriodicHealthFunnelAuraTick` | move caster health to target |
| 6581-6720 | `HandlePeriodicHealAurasTick` | HoT pipeline |
| 6722-6791 | `HandlePeriodicManaLeechAuraTick` | drain power to caster |
| 6793-6825 | `HandleObsModPowerAuraTick` | percent power regen |
| 6827-6859 | `HandlePeriodicEnergizeAuraTick` | flat power regen |
| 6861-6906 | `HandlePeriodicPowerBurnAuraTick` | burn power, deal damage |
| 6908-7075 | proc handlers | see 2.10 |
| 7077-7091 | `GetTotalTicks` | ticks per duration |

### 6.2 SpellAuras.cpp (3053 lines)

| lines | function | what it does |
|---|---|---|
| 47-92 | `AuraApplication::AuraApplication` | find/reuse visible slot, init flags |
| 94-122 | `AuraApplication::_Remove` | release slot, send remove |
| 124-159 | `_InitFlags` | caster/positive/negative |
| 161-185 | `_HandleEffect` | toggle one effect on the target |
| 187-240 | `BuildUpdatePacket`, `ClientUpdate` | `SMSG_AURA_UPDATE` |
| 242-268 | `BuildEffectMaskForOwner` | owner-type effect filter |
| 270-351 | `TryRefreshStackOrCreate`, `TryCreate`, `Create` | entry points |
| 353-369 | `Aura::Aura` | init time, charges |
| 371-434 | scripts lookup, `_InitEffects`, `~Aura`, `GetId`, `GetCaster`, `GetType` | |
| 436-530 | `_ApplyForTarget`, `_UnapplyForTarget`, `_Remove` | target bookkeeping, event cooldowns |
| 535-576 | paladin aura dominance helpers | |
| 578-767 | `UpdateTargetMap` | 3.4 |
| 770-790 | `_ApplyEffectForTargets` | apply a late effect to registered targets |
| 791-877 | `UpdateOwner`, `Update` | 3.7 |
| 879-985 | duration functions | 4.2 |
| 987-1028 | charges functions | 4.3 |
| 1030-1099 | stacks functions, `RefreshSpellMods` | 3.6 |
| 1101-1180 | predicates (`IsArea`, `IsPassive`, `CanBeSaved`, `CanBeSentToClient`...) | |
| 1181-1240 | single target, `CalcDispelChance` | |
| 1242-1302 | `SetLoadedState`, `HasEffectType`, `RecalculateAmountOfEffects`, `HandleAllEffects`, application list, client update flag | |
| 1305-1974 | `HandleAuraSpecificMods` | spell_area, spell_linked_spell, then family content on apply / remove / both |
| 1976-1996 | `CanBeAppliedOn`, `CheckAreaTarget` | |
| 1998-2180 | `IsAuraStronger`, `CanStackWith` | 4.1 |
| 2182-2436 | proc functions | 3.9 |
| 2438-2872 | removed-app deletion, scripts load, all `CallScript...` | 5 |
| 2874-2975 | `UnitAura` ctor, apply/unapply (DR), `Remove`, `FillTargetMap` | |
| 2977-3053 | `DynObjAura` ctor, `Remove`, `FillTargetMap` | |
