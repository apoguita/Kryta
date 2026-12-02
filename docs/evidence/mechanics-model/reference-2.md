# Reference part 2: casting (Spell.h, Spell.cpp)

Source: `C:\Users\Apo\Documents\GitHub\WowWarband\src\server\game\Spells\Spell.h` (879 lines) and
`Spell.cpp` (9555 lines), commit `30a36ec4d`. Both files were read in full except `CheckItems`
(Spell.cpp:7477-8078), whose item/trade/enchant branches were read by structure (every return and case
label) rather than line by line; the first 170 lines of it were read in full. Line numbers below are
`Spell.cpp` unless the file is named. Enumerations used by the cast but defined elsewhere are listed
with their own file and line, because the cast cannot be read without them.

This is a description of the reference's structure. It ports nothing and recommends nothing.

---

## 1. The nouns

### 1.1 `Spell` - one cast in flight (Spell.h:297-810)

One `Spell` object is created per cast attempt and lives from `prepare` to deletion by its
`SpellEvent`. It is the only holder of per-cast state; the definition it reads (`SpellInfo`) is
immutable and shared.

Identity and definition
| field | meaning | line |
|---|---|---|
| `m_spellInfo` (const) | the definition. Chosen in the constructor through `sSpellMgr->GetSpellForDifficultyFromSpell(info, caster)` - a cast may swap to a difficulty variant of the spell | Spell.h:535, Spell.cpp:609 |
| `m_caster` (const) | the world object that casts. If the spell has `SPELL_ATTR6_ORIGINATE_FROM_CONTROLLER` and the caster has a charmer/owner, the owner becomes the caster | Spell.h:624, Spell.cpp:610 |
| `m_originalCasterGUID`, `m_originalCaster` | "real source of cast (aura caster/etc), used for spell targets selection" - the unit whose numbers and hostility are used (e.g. a trap's owner, the caster of the aura that triggered this). Defaults to the caster; refreshed by `UpdatePointers` | Spell.h:628-630, Spell.cpp:660-672, 8202-8212 |
| `m_spellValue` (`SpellValue*`) | per-cast overridable copy of definition numbers (see 1.3) | Spell.h:626 |
| `_triggeredCastFlags` (`TriggerCastFlags`) | which checks and costs this cast skips (see 2.x). `SPELL_ATTR4_ALLOW_CAST_WHILE_CASTING` forces `IGNORE_CAST_IN_PROGRESS | CAST_DIRECTLY` | Spell.h:795, Spell.cpp:675-677 |
| `m_triggeredByAuraSpell` (`TriggeredByAuraSpellData`) | the aura effect that triggered this cast: its spell, effect index, tick number. Copied, not referenced, because the aura may be deleted | Spell.h:283-295, 800; Spell.cpp:9321-9326 |
| `m_skipCheck` | constructor flag; on unit hit, any miss result other than IMMUNE is forced to NONE | Spell.h:802, Spell.cpp:2464-2467 |
| `m_CastItem`, `m_castItemGUID` | the item used to cast; re-resolved by GUID every update; null means the cast takes no power | Spell.h:536-538 |
| `m_weaponItem`, `m_cast_count`, `m_glyphIndex` | weapon used; client cast counter echoed in every packet; glyph slot | Spell.h:537-540 |
| `m_preCastSpell` | a spell id applied to each hit target after the hit (aura added, or cast) | Spell.h:541, Spell.cpp:3355-3368, 9137-9176 |
| `m_customError` | sub-code sent with `SPELL_FAILED_CUSTOM_ERROR` | Spell.h:543 |

Numbers computed for this cast
| field | meaning | line |
|---|---|---|
| `m_spellSchoolMask` | school; may be overridden (a wand takes its weapon's damage type) | Spell.h:639, Spell.cpp:649-658 |
| `m_attackType` | BASE/OFF/RANGED attack, from DmgClass and attributes | Spell.h:640, Spell.cpp:629-647 |
| `m_powerCost` | cost, computed once in `prepare` (`SpellInfo::CalcPowerCost`); zero for item casts | Spell.h:641, Spell.cpp:3629 |
| `m_casttime` | cast time, computed once in `prepare` (`SpellInfo::CalcCastTime`); zero when `TRIGGERED_CAST_DIRECTLY` | Spell.h:642, Spell.cpp:3662 |
| `m_channeledDuration` | channel duration after duration mods and haste; base for channel pushback | Spell.h:643, Spell.cpp:4224-4243 |
| `m_timer` | the countdown: cast time remaining while PREPARING, channel time remaining while CASTING | Spell.h:792 |
| `m_canReflect` | magic class, not an ability, not passive, not `NO_REFLECTION`/`NO_IMMUNITIES`, and negative (or has a dispel effect) | Spell.h:644, Spell.cpp:720-722 |
| `m_spellFlags` (`SpellFlags`) | REFLECTED / REDIRECTED | Spell.h:646 |
| `m_autoRepeat` | auto-repeat ranged spell | Spell.h:648 |
| `m_runesState` | rune state before cost was taken (packet) | Spell.h:649 |
| `m_delayAtDamageCount` | pushback counter; `isDelayableNoMore()` returns true once it reaches 2 - a cast is pushed back at most twice | Spell.h:651-659 |
| `m_needComboPoints`, `m_comboTarget`, `m_comboPointGain` | combo point requirement and the gain to apply at finish | Spell.h:545-558, 670 |
| `m_applyMultiplierMask`, `m_damageMultipliers[3]` | per-effect chain multiplier, compounded per successive target | Spell.h:671-672, Spell.cpp:1937-1941, 8700-8704 |
| `m_auraScaleMask` | effects whose aura rank may be scaled down to the target's level | Spell.h:803, Spell.cpp:3577-3597 |
| `m_appliedMods` (`UsedSpellMods`, set of `Aura*`) | spell modifiers consumed by this cast; returned or charged at finish | Spell.h:431, 560 |
| `m_diminishLevel`, `m_diminishGroup` | diminishing-returns data computed at hit, used when the aura is applied | Spell.h:688-689 |

Lifecycle
| field | meaning | line |
|---|---|---|
| `m_spellState` (`SpellState`) | NULL, PREPARING, CASTING, FINISHED, IDLE, DELAYED | Spell.h:791 |
| `_spellEvent` | the `SpellEvent` that drives `update` every tick | Spell.h:794 |
| `m_delayStart`, `m_delayMoment`, `m_delayTrajectory` | delayed-spell clock: start time, time of next arrival, trajectory delay | Spell.h:662-664 |
| `m_immediateHandled` | delayed spells run the immediate phase once | Spell.h:665 |
| `m_referencedFromCurrentSpell`, `m_executedCurrently` | lifetime guards; `IsDeletable()` = neither; `IsInterruptable()` = not executing | Spell.h:575-578, 668-669 |
| `m_selfContainer` | pointer into the caster's `m_currentSpells[]` slot | Spell.h:634 |
| `_spellTargetsSelected` | targets already selected (item casts select in `prepare`) | Spell.h:807 |
| `m_preGeneratedPath` | path computed by the charge check, reused by the charge effect | Spell.h:804 |

Targets
| field | meaning | line |
|---|---|---|
| `m_targets` (`SpellCastTargets`) | the explicit targets (see 1.2) | Spell.h:542 |
| `m_originalTargetGUID` | the explicit object target before correction | Spell.h:632 |
| `m_UniqueTargetInfo` (list of `TargetInfo`) | each unit target, with its own hit result and per-effect mask | Spell.h:710 |
| `m_UniqueGOTargetInfo` (list of `GOTargetInfo`) | game object targets: guid, delay, effect mask, processed | Spell.h:713-720 |
| `m_UniqueItemInfo` (list of `ItemTargetInfo`) | item targets: item, effect mask | Spell.h:722-727 |
| `m_destTargets[3]` (`SpellDestination`) | per-effect destination | Spell.h:729 |
| `m_channelTargetEffectMask` | effects of a channel that require a living, in-range target to continue | Spell.h:711 |
| `focusObject` | the spell-focus game object found by `CheckSpellFocus` | Spell.h:692 |
| `m_reflectionTarget*` | the reflecting unit while the reflected hit is resolved | Spell.h:681-683 |

Effect-handler scratch (valid only inside an effect handler)
| field | meaning | line |
|---|---|---|
| `unitTarget`, `itemTarget`, `gameObjTarget`, `destTarget` | current target of the handler | Spell.h:675-678 |
| `damage` | the effect's computed value (`CalculateSpellDamage`) for this handler call | Spell.h:679, Spell.cpp:5839 |
| `effectHandleMode` | LAUNCH / LAUNCH_TARGET / HIT / HIT_TARGET | Spell.h:680 |
| `m_spellAura` | the aura created on the current target | Spell.h:685 |
| `m_damage`, `m_healing`, `m_damageBeforeTakenMods` | per-target damage/heal accumulated by effects | Spell.h:695-697 |

Proc data
| field | meaning | line |
|---|---|---|
| `m_procAttacker`, `m_procVictim`, `m_procEx` | proc flags for attacker and victim, and extra hit flags, built by `prepareDataForTriggerSystem` | Spell.h:702-705 |
| `m_hitTriggerSpells` (list of `HitTriggerSpell`) | spells to cast on each hit target, from the caster's `SPELL_AURA_ADD_TARGET_TRIGGER` auras: triggered spell, triggering aura, effect index, chance | Spell.h:771-782 |

Scripts and log
| field | meaning | line |
|---|---|---|
| `m_loadedScripts` | `SpellScript` instances bound to this cast | Spell.h:769 |
| `_scriptsLoaded` | guard | Spell.h:754 |
| `m_effectExecuteData[3]` | per-effect buffers for `SMSG_SPELLLOGEXECUTE` | Spell.h:809 |

### 1.2 `SpellCastTargets` - the explicit targets (Spell.h:120-220)

| field | meaning | line |
|---|---|---|
| `m_targetMask` | `SpellCastTargetFlags` bitmask of which targets are present | Spell.h:200 |
| `m_objectTarget`, `m_objectTargetGUID` | unit / game object / corpse target; pointer re-resolved from GUID by `Update` | Spell.h:203, 207 |
| `m_itemTarget`, `m_itemTargetGUID`, `m_itemTargetEntry` | item target (or trade slot number for trade items) | Spell.h:204, 208-209 |
| `m_src`, `m_dst` (`SpellDestination`) | source and destination points | Spell.h:211-212 |
| `m_elevation`, `m_speed` | missile trajectory; `HasTraj()` is `m_speed != 0` | Spell.h:178, 214 |
| `m_strTarget` | string target | Spell.h:215 |
| `m_dstChannel`, `m_objectTargetGUIDChannel` | the channel's target and destination, saved for spells triggered by a channel | Spell.h:218-219 |

Wire form: `Read` (Spell.cpp:163-214) and `Write` (216-251): mask, packed object guid if any
object flag, packed item guid if item flag, src (transport guid + xyz) if SOURCE_LOCATION, dst likewise
if DEST_LOCATION, string if STRING. When the client omits src or dst, the caster's position is used.
`Update` (516-553) re-resolves pointers and moves src/dst with their transport.

### 1.3 `SpellValue` - per-cast overrides (Spell.h:222-232, Spell.cpp:593-606)

`EffectBasePoints[3]` (copied from the definition), `MaxAffectedTargets`, `RadiusMod` (1.0),
`AuraStackAmount` (1), `AuraDuration` (0 = use definition), `ForcedCritResult` (false, visual only),
`MiscVal[3]`. Written only through `SetSpellValue(SpellValueMod, int32)` (8803-8841); `RADIUS_MOD`
is given in 1/10000.

### 1.4 `SpellDestination` (Spell.h:105-118, Spell.cpp:67-110)

`_position` (WorldLocation: x, y, z, o, map), `_transportGUID`, `_transportOffset`. Relocation keeps
the transport offset in step.

### 1.5 `TargetInfo` - one unit target (Spell.h:266-279)

| field | meaning |
|---|---|
| `targetGUID` | the unit |
| `timeDelay` | ms from launch to arrival (speed spells) |
| `missCondition` (`SpellMissInfo`) | the hit roll's result, decided when the target is added |
| `reflectResult` | if reflected: the result of the reflected spell on the caster |
| `effectMask` | effects that apply to this target (immune effects removed) |
| `processed` | effects already applied |
| `alive` | alive state at selection; a target whose state changed is skipped at hit (Spell.cpp:2667) |
| `crit` | crit roll, decided at launch |
| `scaleAura` | aura rank may be lowered to the target's level |
| `damage`, `damageBeforeTakenMods` | sum over effects computed at launch (negative for heals) |

### 1.6 `SpellEvent` - the driver (Spell.cpp:555-567, 8469-8564)

A `BasicEvent` on the caster's event queue, first scheduled 1 ms after `prepare` (3607-3608).
`Execute` calls `Spell::update(p_time)` while not FINISHED, then: FINISHED -> event ends when the spell
is deletable; DELAYED -> on first visit records `delayStart` and re-schedules at
`delayStart + delayMoment`; on later visits calls `handle_delayed(e_time - delayStart)` and re-schedules
at the returned offset; any other state -> re-schedule next tick (`e_time + 1`). `Abort` and the
destructor cancel an unfinished spell.

### 1.7 `ReflectEvent` (Spell.h:867-877, Spell.cpp:8566-8572)

Scheduled at the reflected missile's original arrival time; fires a proc on the reflector with victim
flag `TAKEN_SPELL_MAGIC_DMG_CLASS_NEG` and `PROC_EX_REFLECT`.

### 1.8 Target-check functors (Spell.h:812-863, Spell.cpp:9337-9555)

`WorldObjectSpellTargetCheck` (base: `SpellInfo::CheckTarget`, then per `SpellTargetCheckTypes`:
ENEMY = valid attack target and not a totem; ALLY = valid assist target, not totem; PARTY = assist,
not an uncontrollable guardian, in party with the referer; RAID_CLASS = same class as referer, then
RAID = assist, in raid with referer; CORPSE = not friendly; then the effect's implicit-target
conditions). `...NearbyTargetCheck` keeps the closest (shrinks range to each match).
`...AreaTargetCheck` checks distance (3D; for SRC/DEST/TARGET reference adds the target's combat reach
when a player-controlled caster hits a non-player target; 2D for ENTRY checks), skips creatures that
avoid AoE or are immune to AoE/chain by `CreatureImmunities`. `...ConeTargetCheck` adds the cone (in
front within angle, or behind with `CU_CONE_BACK`, or a line with `CU_CONE_LINE`).
`...TrajTargetCheck` keeps objects on the missile line within the 2D distance.

### 1.9 Other small nouns

`ChannelTargetData` (Spell.h:253-263): channel guid and destination. `HitTriggerSpell` (771-777).
`GOTargetInfo`, `ItemTargetInfo` (713-727). Constant `SPELL_INTERRUPT_NONPLAYER = 32747`
(Spell.h:281) - the spell cast on a non-player target by a spell with `SPELL_ATTR7_CAN_CAUSE_INTERRUPT`.
Constants `SPELL_CHANNEL_UPDATE_INTERVAL = 1000 ms`, `TRAJECTORY_MISSILE_SIZE = 3.0` (Spell.h:50-51).
`GCDLimits { MIN_GCD = 1000, MAX_GCD = 1500 }` (Spell.cpp:9207-9211).

### 1.10 What the cast keeps on the caster (Unit.h / Unit.cpp, read for context)

`Unit::m_currentSpells[CURRENT_MAX_SPELL]` - one slot per `CurrentSpellTypes`; set by
`Unit::SetCurrentCastedSpell` (Unit.cpp:3868-3973). Global cooldown is held by the player's
`GlobalCooldownMgr` (or a controlled unit's `CharmInfo`). Spell and category cooldowns are held by the
player (`AddSpellAndCategoryCooldowns`). These live outside this part.

---

## 2. The enumerations

### 2.1 Defined in Spell.h

**`SpellCastFlags`** (Spell.h:53-88), 32 values, sent in SMSG_SPELL_START / SMSG_SPELL_GO:
CAST_FLAG_NONE 0x0; PENDING 0x1 (triggered/aura-triggered instant spell); HAS_TRAJECTORY 0x2 (always set
on START); UNKNOWN_3 0x4; UNKNOWN_4 0x8 ("ignore AOE visual"); UNKNOWN_5 0x10; PROJECTILE 0x20 (ammo
data follows); UNKNOWN_7 0x40; UNKNOWN_8 0x80; UNKNOWN_9 0x100 (always set on GO); UNKNOWN_10 0x200;
UNKNOWN_11 0x400; POWER_LEFT_SELF 0x800 (caster's remaining power follows); UNKNOWN_13 0x1000;
UNKNOWN_14 0x2000; UNKNOWN_15 0x4000; UNKNOWN_16 0x8000; UNKNOWN_17 0x10000; ADJUST_MISSILE 0x20000
(elevation + delay follow); NO_GCD 0x40000 (set when StartRecoveryTime is 0, and for rune spells);
VISUAL_CHAIN 0x80000; UNKNOWN_21 0x100000; RUNE_LIST 0x200000; UNKNOWN_23 0x400000; UNKNOWN_24 0x800000;
UNKNOWN_25 0x1000000; UNKNOWN_26 0x2000000; IMMUNITY 0x4000000; UNKNOWN_28 0x8000000; UNKNOWN_29
0x10000000; UNKNOWN_30 0x20000000; HEAL_PREDICTION 0x40000000 (unused); UNKNOWN_32 0x80000000.

**`SpellFlags`** (Spell.h:91-96), 3 values: SPELL_FLAG_NORMAL 0; REFLECTED 1 (the spell was reflected -
affects diminishing); REDIRECTED 2 (explicit target replaced by a redirect - skips the LOS check).

**`SpellRangeFlag`** (Spell.h:98-103), 3 values: SPELL_RANGE_DEFAULT 0; MELEE 1 (melee-range check);
RANGED 2 (adds a minimum range of min_range + melee range).

**`SpellState`** (Spell.h:234-242), 6 values: NULL 0 (constructed); PREPARING 1 (cast bar running);
CASTING 2 (channel running); FINISHED 3; IDLE 4 (not set anywhere in Spell.cpp); DELAYED 5 (missile in
flight).

**`SpellEffectHandleMode`** (Spell.h:244-250), 4 values: LAUNCH (once per effect at cast, no target);
LAUNCH_TARGET (per effect per target at cast - computes damage); HIT (once per effect when the spell
lands - destinations, items); HIT_TARGET (per effect per target when it lands).

**`Acore::WorldObjectSpellAreaTargetSearchReason`** (Spell.h:43-47), 2 values: Area; Chain - selects
which creature immunity (`ImmuneAoE` / `ImmuneChain`) excludes a target.

### 2.2 Used by the cast, defined elsewhere

**`TriggerCastFlags`** (SpellDefines.h:139-162), 22 values:
NONE 0; IGNORE_GCD 0x1 (no GCD check, no GCD started); IGNORE_SPELL_AND_CATEGORY_CD 0x2 (no cooldown
check, no cooldown set); IGNORE_POWER_AND_REAGENT_COST 0x4 (no power/reagent check or take);
IGNORE_CAST_ITEM 0x8 (item not consumed); IGNORE_AURA_SCALING 0x10; IGNORE_CAST_IN_PROGRESS 0x20 (may
start while another cast runs); IGNORE_COMBO_POINTS 0x40; CAST_DIRECTLY 0x80 (cast time 0, cast
immediately without taking a current-spell slot); IGNORE_AURA_INTERRUPT_FLAGS 0x100 (stealth etc. not
broken at start); IGNORE_SET_FACING 0x200; IGNORE_SHAPESHIFT 0x400; IGNORE_CASTER_AURASTATE 0x800
(no aura-state, combat or death requirement); IGNORE_CASTER_MOUNTED_OR_ON_VEHICLE 0x2000;
IGNORE_CASTER_AURAS 0x10000 (no stun/silence/etc. check except prevention type); DISALLOW_PROC_EVENTS
0x20000 (marks procs as from a triggered spell); DONT_REPORT_CAST_ERROR 0x40000 (errors replaced by
DONT_REPORT); FULL_MASK 0x7FFFF (what `triggered = true` means; `IsTriggered()` tests any bit of it);
IGNORE_EQUIPPED_ITEM_REQUIREMENT 0x80000; NO_PERIODIC_RESET 0x100000 (refreshing an aura keeps the
periodic timer); IGNORE_EFFECTS 0x200000 (no effect handlers, no packets); FULL_DEBUG_MASK 0xFFFFFFFF.

**`CurrentSpellTypes`** (Unit.h:556-562), 4 values: CURRENT_MELEE_SPELL 0 (on-next-swing spells);
GENERIC 1 (normal casts); CHANNELED 2; AUTOREPEAT 3. Chosen by `GetCurrentContainer` (8253-8263).

**`SpellInterruptFlags`** (SpellDefines.h:32-40), 6 values, `SpellInfo::InterruptFlags` (cast bar):
MOVEMENT 0x1 (moving cancels the cast bar); PUSH_BACK 0x2 (damage delays the cast bar); UNK3 0x4;
INTERRUPT 0x8 (also gates whether a cast resets swing timers, 8418-8432); ABORT_ON_DMG 0x10 (damage, or
fully absorbed damage, cancels the cast); SPELL_INTERRUPT_UNK 0x20.

**`SpellChannelInterruptFlags`** (SpellDefines.h:43-47), 2 named values (the field shares bits with
`SpellAuraInterruptFlags`): CHANNEL_INTERRUPT_FLAG_INTERRUPT 0x8; CHANNEL_FLAG_DELAY 0x4000 (damage
shortens the channel). The whole `ChannelInterruptFlags` value is added to the caster's aura-interrupt
mask while channelling (4241, 4249) and removed at finish (`UpdateInterruptMask`, 4631).

**`SpellAuraInterruptFlags`** (SpellDefines.h:49-80) - used by the cast at 3157, 3745, 3766-3767,
3000; full list belongs to the aura part. The cast uses: HITBYSPELL 0x1 (removed from a hostile target
when hit), CAST 0x4 and SPELL_ATTACK 0x2000 (removed from the caster at cast start when the spell
breaks stealth), TALK 0x400 (failed pickpocket), NOT_SEATED 0x40000 (spell needs sitting: standing up
is forced otherwise; such spells cannot start while moving).

**`SpellCastTargetFlags`** (SpellInfo.h:44-74), 22 values + 4 masks: NONE 0; UNUSED_1 0x1; UNIT 0x2
(packed guid); UNIT_RAID 0x4 (validation only); UNIT_PARTY 0x8 (validation); ITEM 0x10 (guid);
SOURCE_LOCATION 0x20 (guid + xyz); DEST_LOCATION 0x40 (guid + xyz); UNIT_ENEMY 0x80 (validation);
UNIT_ALLY 0x100 (validation); CORPSE_ENEMY 0x200 (guid); UNIT_DEAD 0x400 (validation); GAMEOBJECT 0x800
(guid); TRADE_ITEM 0x1000 (trade slot); STRING 0x2000; GAMEOBJECT_ITEM 0x4000; CORPSE_ALLY 0x8000
(guid); UNIT_MINIPET 0x10000; GLYPH_SLOT 0x20000; DEST_TARGET 0x40000; UNUSED20 0x80000;
UNIT_PASSENGER 0x100000. Masks: UNIT_MASK, GAMEOBJECT_MASK, CORPSE_MASK, ITEM_MASK.

**`SpellTargetSelectionCategories`** (SpellInfo.h:76-85), 7 values: NYI (logged, nothing selected);
DEFAULT (single object or destination by reference type); CHANNEL (the running channel's target);
NEARBY (closest matching object within max range); CONE; AREA; TRAJ (missile trajectory).

**`SpellTargetReferenceTypes`** (SpellInfo.h:87-95), 6 values: NONE; CASTER; TARGET (explicit target);
LAST (last target added for the effect); SRC (source point); DEST (destination point).

**`SpellTargetObjectTypes`** (SpellInfo.h:97-111), 11 values: NONE; SRC; DEST; UNIT; UNIT_AND_DEST;
GOBJ; GOBJ_ITEM; ITEM; CORPSE; CORPSE_ENEMY; CORPSE_ALLY. Decides which grid containers are searched
(`GetSearcherTypeMask`, 2137-2171).

**`SpellTargetCheckTypes`** (SpellInfo.h:113-124), 9 values: DEFAULT; ENTRY (by condition entry);
ENEMY; ALLY; PARTY; RAID; RAID_CLASS; PASSENGER; CORPSE. Meanings in 1.8.

**`SpellTargetDirectionTypes`** (SpellInfo.h:126-139), 11 values: NONE, FRONT, BACK, RIGHT, LEFT,
FRONT_RIGHT, BACK_RIGHT, BACK_LEFT, FRONT_LEFT, RANDOM, ENTRY - the angle used to offset a destination
(`CalcDirectionAngle`, used at 1738, 1794, 1837).

**`SpellEffectImplicitTargetTypes`** (SpellInfo.h:141-146), 3 values: NONE; EXPLICIT (effect falls back
to the explicit target); CASTER (effect falls back to the caster) - `SelectEffectTypeImplicitTargets`.

**`SpellMissInfo`** (SharedDefines.h:1521-1535), 12 values: NONE 0 (hit); MISS 1; RESIST 2; DODGE 3;
PARRY 4 (also the result when a reflected spell would reflect again); BLOCK 5 (set after damage if a
block ate it all); EVADE 6 (no original caster, evading creature, or non-attackable target of a
missile); IMMUNE 7; IMMUNE2 8 (written for targets whose effect mask became empty); DEFLECT 9;
ABSORB 10; REFLECT 11 (spell turns back to the caster).

**`SpellHitType`** (SharedDefines.h:1537-1545), 6 values: CRIT_DEBUG 0x1; CRIT 0x2 (set on forced
crit); HIT_DEBUG 0x4; SPLIT 0x8; VICTIM_IS_ATTACKER 0x10; ATTACK_TABLE_DEBUG 0x20.

**`SpellDmgClass`** (SharedDefines.h:1547-1553), 4 values: NONE 0; MAGIC 1 (reflectable, redirect by
magic, chain-bounce far); MELEE 2 (attack type melee, chain jump 10 yd in front); RANGED 3 (chain jump
7.5 yd).

**`SpellPreventionType`** (SharedDefines.h:1555-1560), 3 values: NONE 0; SILENCE 1 (blocked by silence
flag); PACIFY 2 (blocked by pacify flag).

**`SpellFacingFlags`** (SpellDefines.h:134-137), 1 value: SPELL_FACING_FLAG_INFRONT 0x1 (player caster
must face the target, 7390).

**`SpellValueMod`** (SpellDefines.h:119-132), 11 values: BASE_POINT0, BASE_POINT1, BASE_POINT2,
RADIUS_MOD, MAX_TARGETS, AURA_STACK, AURA_DURATION, FORCED_CRIT_RESULT, MISCVALUE0, MISCVALUE1,
MISCVALUE2 - each sets one `SpellValue` field.

**`SpellModOp`** (SpellDefines.h:82-115), 30 values (25 unassigned). The cast applies: DURATION (channel,
4233), RANGE (7359, 3495), JUMP_TARGETS (1933), NOT_LOSE_CASTING_TIME (pushback, 8126, 8168),
GLOBAL_COOLDOWN (9255), COST (runes, 5620), SPELL_COST_REFUND_ON_FAIL (5510). Full list: DAMAGE 0,
DURATION 1, THREAT 2, EFFECT1 3, CHARGES 4, RANGE 5, RADIUS 6, CRITICAL_CHANCE 7, ALL_EFFECTS 8,
NOT_LOSE_CASTING_TIME 9, CASTING_TIME 10, COOLDOWN 11, EFFECT2 12, IGNORE_ARMOR 13, COST 14,
CRIT_DAMAGE_BONUS 15, RESIST_MISS_CHANCE 16, JUMP_TARGETS 17, CHANCE_OF_SUCCESS 18, ACTIVATION_TIME 19,
DAMAGE_MULTIPLIER 20, GLOBAL_COOLDOWN 21, DOT 22, EFFECT3 23, BONUS_MULTIPLIER 24, PROC_PER_MINUTE 26,
VALUE_MULTIPLIER 27, RESIST_DISPEL_CHANCE 28, CRIT_DAMAGE_BONUS_2 29, SPELL_COST_REFUND_ON_FAIL 30.

**`SpellCooldownFlags`** (Unit.h:631-636), 3 values: NONE 0; INCLUDE_GCD 0x1 (packet also starts the
GCD; sent for creature/vehicle spell cooldowns at 4495); INCLUDE_EVENT_COOLDOWNS 0x2.

**`ProcFlagsSpellPhase`** (SpellMgr.h:245-252), 5 values: NONE; CAST 0x1 (proc fired once in `_cast`
before effects land); HIT 0x2 (per target at hit); FINISH 0x4 (fired in `_handle_finish_phase`);
MASK_ALL.

**`ProcFlags`** (SpellMgr.h:106-182), 25 single flags + 8 masks. The cast assigns: melee class ->
DONE_SPELL_MELEE_DMG_CLASS 0x10 + DONE_MAINHAND 0x400000 / DONE_OFFHAND 0x800000, victim
TAKEN_SPELL_MELEE_DMG_CLASS 0x20; ranged auto-repeat -> DONE/TAKEN_RANGED_AUTO_ATTACK 0x40/0x80; ranged
-> DONE/TAKEN_SPELL_RANGED_DMG_CLASS 0x100/0x200; none class pos/neg -> 0x400/0x800 and 0x1000/0x2000;
magic pos/neg -> 0x4000/0x8000 and 0x10000/0x20000; periodic -> 0x40000/0x80000; TAKEN_DAMAGE 0x100000
added when damage is dealt; DONE_TRAP_ACTIVATION 0x200000. Others: NONE 0, KILLED 0x1, KILL 0x2,
DONE/TAKEN_MELEE_AUTO_ATTACK 0x4/0x8, DEATH 0x1000000. Masks: AUTO_ATTACK, MELEE, RANGED, SPELL,
PERIODIC, DONE_HIT, TAKEN_HIT, REQ_SPELL_PHASE. (Full semantics belong to the proc part.)

**`ProcFlagsExLegacy`** (SpellMgr.h:196-231), 28 values: NONE; NORMAL_HIT 0x1; CRITICAL_HIT 0x2; MISS
0x4; RESIST 0x8; DODGE 0x10; PARRY 0x20; BLOCK 0x40; EVADE 0x80; IMMUNE 0x100; DEFLECT 0x200; ABSORB
0x400; REFLECT 0x800; INTERRUPT 0x1000; FULL_BLOCK 0x2000; RESERVED2 0x4000; NOT_ACTIVE_SPELL 0x8000;
EX_TRIGGER_ALWAYS 0x10000; EX_ONE_TIME_TRIGGER 0x20000; ONLY_ACTIVE_SPELL 0x40000; NO_OVERHEAL 0x80000
(added when a heal healed something, 2871); NO_AURA_REFRESH 0x100000 (added when the aura was created,
not refreshed, 3251); ONLY_FIRST_TICK 0x200000; INTERNAL_CANT_PROC 0x800000 (triggered spell with
ACTIVE_THREAT or NOT_A_PROC); INTERNAL_DOT 0x1000000; INTERNAL_HOT 0x2000000; INTERNAL_TRIGGERED
0x4000000 (cast with DISALLOW_PROC_EVENTS); INTERNAL_REQ_FAMILY 0x8000000 (player totem casts).

**`ProcFlagsHit`** (SpellMgr.h:254-272), 16 values: NONE; NORMAL 0x1; CRITICAL 0x2; MISS 0x4;
FULL_RESIST 0x8; DODGE 0x10; PARRY 0x20; BLOCK 0x40; EVADE 0x80; IMMUNE 0x100; DEFLECT 0x200; ABSORB
0x400; REFLECT 0x800; INTERRUPT 0x1000; FULL_BLOCK 0x2000; MASK_ALL. The cast sets NORMAL or CRITICAL.

**`SpellLinkedType`** (SpellMgr.h:97-103), 4 values: SPELL_LINK_CAST 0 (linked spells run after cast;
positive id = cast, negative = remove aura); HIT 200000 (linked spells run per hit target); AURA
400000; REMOVE 0.

**`SpellScriptHookType`** (SpellScript.h:157-172), 14 values: EFFECT_LAUNCH; EFFECT_LAUNCH_TARGET;
EFFECT_HIT; EFFECT_HIT_TARGET; BEFORE_HIT; HIT; AFTER_HIT; OBJECT_AREA_TARGET_SELECT;
OBJECT_TARGET_SELECT; DESTINATION_TARGET_SELECT; CHECK_CAST; BEFORE_CAST; ON_CAST; AFTER_CAST.

**`SpellCastResult`** (SharedDefines.h:935-1127), 189 values (0-187 and 255). Every value, with the
place the cast returns it where it does:
0 SUCCESS; 1 AFFECTING_COMBAT (in combat and spell not usable in combat, 5985); 2
ALREADY_AT_FULL_HEALTH (consumable heal, 7530); 3 ALREADY_AT_FULL_MANA; 4 ALREADY_AT_FULL_POWER (7545);
5 ALREADY_BEING_TAMED; 6 ALREADY_HAVE_CHARM; 7 ALREADY_HAVE_SUMMON; 8 ALREADY_OPEN; 9 AURA_BOUNCED
(target already has a stronger exclusive aura, 7031); 10 AUTOTRACK_INTERRUPTED; 11 BAD_IMPLICIT_TARGETS
(channel with no targets, 907); 12 BAD_TARGETS; 13 CANT_BE_CHARMED; 14 CANT_BE_DISENCHANTED; 15
CANT_BE_DISENCHANTED_SKILL; 16 CANT_BE_MILLED; 17 CANT_BE_PROSPECTED; 18 CANT_CAST_ON_TAPPED; 19
CANT_DUEL_WHILE_INVISIBLE; 20 CANT_DUEL_WHILE_STEALTHED; 21 CANT_STEALTH; 22 CASTER_AURASTATE (aura
state, required/excluded aura, health cost, condition failure); 23 CASTER_DEAD (5854); 24 CHARMED; 25
CHEST_IN_USE; 26 CONFUSED; 27 DONT_REPORT (silent failure); 28 EQUIPPED_ITEM; 29 EQUIPPED_ITEM_CLASS;
30 EQUIPPED_ITEM_CLASS_MAINHAND; 31 EQUIPPED_ITEM_CLASS_OFFHAND; 32 ERROR; 33 FIZZLE; 34 FLEEING; 35
FOOD_LOWLEVEL; 36 HIGHLEVEL; 37 HUNGER_SATIATED; 38 IMMUNE; 39 INCORRECT_AREA; 40 INTERRUPTED (sent by
`cancel`); 41 INTERRUPTED_COMBAT; 42 ITEM_ALREADY_ENCHANTED; 43 ITEM_GONE; 44 ITEM_NOT_FOUND; 45
ITEM_NOT_READY; 46 LEVEL_REQUIREMENT; 47 LINE_OF_SIGHT; 48 LOWLEVEL (aura-scaling left no target, 939);
49 LOW_CASTLEVEL; 50 MAINHAND_EMPTY; 51 MOVING (3675, 6016); 52 NEED_AMMO; 53 NEED_AMMO_POUCH; 54
NEED_EXOTIC_AMMO; 55 NEED_MORE_ITEMS; 56 NOPATH (charge); 57 NOT_BEHIND; 58 NOT_FISHABLE; 59 NOT_FLYING;
60 NOT_HERE; 61 NOT_INFRONT; 62 NOT_IN_CONTROL; 63 NOT_KNOWN; 64 NOT_MOUNTED; 65 NOT_ON_TAXI; 66
NOT_ON_TRANSPORT; 67 NOT_READY (cooldown or GCD, 5882, 5901); 68 NOT_SHAPESHIFT; 69 NOT_STANDING; 70
NOT_TRADEABLE; 71 NOT_TRADING; 72 NOT_UNSHEATHED; 73 NOT_WHILE_GHOST; 74 NOT_WHILE_LOOTING; 75 NO_AMMO;
76 NO_CHARGES_REMAIN (item, 7513); 77 NO_CHAMPION; 78 NO_COMBO_POINTS (7064); 79 NO_DUELING; 80
NO_ENDURANCE; 81 NO_FISH; 82 NO_ITEMS_WHILE_SHAPESHIFTED; 83 NO_MOUNTS_ALLOWED; 84 NO_PET; 85 NO_POWER
(7472); 86 NOTHING_TO_DISPEL (6314); 87 NOTHING_TO_STEAL; 88 ONLY_ABOVEWATER; 89 ONLY_DAYTIME; 90
ONLY_INDOORS; 91 ONLY_MOUNTED; 92 ONLY_NIGHTTIME; 93 ONLY_OUTDOORS; 94 ONLY_SHAPESHIFT; 95
ONLY_STEALTHED; 96 ONLY_UNDERWATER; 97 OUT_OF_RANGE (7385, 7388); 98 PACIFIED; 99 POSSESSED; 100
REAGENTS; 101 REQUIRES_AREA; 102 REQUIRES_SPELL_FOCUS; 103 ROOTED; 104 SILENCED; 105 SPELL_IN_PROGRESS
(3620); 106 SPELL_LEARNED; 107 SPELL_UNAVAILABLE (disabled, 3612; blocked family, 5952); 108 STUNNED;
109 TARGETS_DEAD; 110 TARGET_AFFECTING_COMBAT; 111 TARGET_AURASTATE; 112 TARGET_DUELING; 113
TARGET_ENEMY; 114 TARGET_ENRAGED; 115 TARGET_FRIENDLY; 116 TARGET_IN_COMBAT; 117 TARGET_IS_PLAYER; 118
TARGET_IS_PLAYER_CONTROLLED; 119 TARGET_NOT_DEAD; 120 TARGET_NOT_IN_PARTY; 121 TARGET_NOT_LOOTED; 122
TARGET_NOT_PLAYER; 123 TARGET_NO_POCKETS; 124 TARGET_NO_WEAPONS; 125 TARGET_NO_RANGED_WEAPONS; 126
TARGET_UNSKINNABLE; 127 THIRST_SATIATED; 128 TOO_CLOSE (min range, 7403, 7406); 129 TOO_MANY_OF_ITEM;
130 TOTEM_CATEGORY; 131 TOTEMS; 132 TRY_AGAIN; 133 UNIT_NOT_BEHIND; 134 UNIT_NOT_INFRONT (7391); 135
WRONG_PET_FOOD; 136 NOT_WHILE_FATIGUED; 137 TARGET_NOT_IN_INSTANCE; 138 NOT_WHILE_TRADING; 139
TARGET_NOT_IN_RAID; 140 TARGET_FREEFORALL; 141 NO_EDIBLE_CORPSES; 142 ONLY_BATTLEGROUNDS; 143
TARGET_NOT_GHOST; 144 TRANSFORM_UNUSABLE; 145 WRONG_WEATHER; 146 DAMAGE_IMMUNE (self-cast mechanic the
caster is immune to, 6265); 147 PREVENTED_BY_MECHANIC; 148 PLAY_TIME; 149 REPUTATION; 150 MIN_SKILL;
151 NOT_IN_ARENA; 152 NOT_ON_SHAPESHIFT; 153 NOT_ON_STEALTHED; 154 NOT_ON_DAMAGE_IMMUNE; 155
NOT_ON_MOUNTED; 156 TOO_SHALLOW; 157 TARGET_NOT_IN_SANCTUARY; 158 TARGET_IS_TRIVIAL; 159
BM_OR_INVISGOD; 160 EXPERT_RIDING_REQUIREMENT; 161 ARTISAN_RIDING_REQUIREMENT; 162 NOT_IDLE; 163
NOT_INACTIVE; 164 PARTIAL_PLAYTIME; 165 NO_PLAYTIME; 166 NOT_IN_BATTLEGROUND; 167 NOT_IN_RAID_INSTANCE;
168 ONLY_IN_ARENA; 169 TARGET_LOCKED_TO_RAID_INSTANCE; 170 ON_USE_ENCHANT; 171 NOT_ON_GROUND; 172
CUSTOM_ERROR (followed by a `SpellCustomErrors` code); 173 CANT_DO_THAT_RIGHT_NOW; 174 TOO_MANY_SOCKETS;
175 INVALID_GLYPH; 176 UNIQUE_GLYPH; 177 GLYPH_SOCKET_LOCKED; 178 NO_VALID_TARGETS; 179
ITEM_AT_MAX_CHARGES; 180 NOT_IN_BARBERSHOP; 181 FISHING_TOO_LOW; 182 ITEM_ENCHANT_TRADE_WINDOW; 183
SUMMON_PENDING; 184 MAX_SOCKETS; 185 PET_CAN_RENAME; 186 TARGET_CANNOT_BE_RESURRECTED; 187 UNKNOWN
(server-only, script refused prepare); 255 SPELL_CAST_OK (server-only success value, never sent).

**`SpellCustomErrors`** (SharedDefines.h:1129-1231), 100 values (0-99), the sub-code of
CUSTOM_ERROR; almost all are Azeroth quest texts. Values: 0 NONE; 1 CUSTOM_MSG; 2 ALEX_BROKE_QUEST; 3
NEED_HELPLESS_VILLAGER; 4 NEED_WARSONG_DISGUISE; 5 REQUIRES_PLAGUE_WAGON; 6
CANT_TARGET_FRIENDLY_NONPARTY; 7 NEED_CHILL_NYMPH; 8 MUST_BE_IN_ENKILAH; 9 REQUIRES_CORPSE_DUST; 10
CANT_SUMMON_GARGOYLE; 11 NEED_CORPSE_DUST_IF_NO_TARGET; 12 MUST_BE_AT_SHATTERHORN; 13
MUST_TARGET_PROTO_DRAKE_EGG; 14 MUST_BE_CLOSE_TO_TREE; 15 MUST_TARGET_TURKEY; 16 MUST_TARGET_HAWK; 17
TOO_FAR_FROM_BOUY; 18 MUST_BE_CLOSE_TO_OIL_SLICK; 19 MUST_BE_CLOSE_TO_BOUY; 20 WYRMREST_VANQUISHER; 21
MUST_TARGET_ICE_HEART_JORMUNGAR; 22 MUST_BE_CLOSE_TO_SINKHOLE; 23 REQUIRES_HAROLD_LANE; 24
REQUIRES_GAMMOTH_MAGNATAUR; 25 MUST_BE_IN_RESURRECTION_CHAMBER; 26 CANT_CALL_WINTERGARDE_HERE; 27
MUST_TARGET_WILHELM; 28 NOT_ENOUGH_HEALTH; 29 NO_NEARBY_CORPSES; 30 TOO_MANY_GHOULS; 31
GO_FURTHER_FROM_SUNDERED_SHARD; 32 MUST_BE_IN_CAT_FORM; 33 MUST_BE_DEATH_KNIGHT; 34
MUST_BE_IN_FERAL_FORM; 35 MUST_BE_NEAR_HELPLESS_VILLAGER; 36 CANT_TARGET_ELEMENTAL_MECHANICAL; 37
MUST_HAVE_USED_DALARAN_CRYSTAL; 38 YOU_ALREADY_HOLD_SOMETHING; 39 YOU_DONT_HOLD_ANYTHING; 40
MUST_BE_CLOSE_TO_VALDURAN; 41 NO_PASSENGER; 42 CANT_BUILD_MORE_VEHICLES; 43 ALREADY_CARRYING_CRUSADER;
44 CANT_DO_WHILE_ROOTED; 45 REQUIRES_NEARBY_TARGET; 46 NOTHING_TO_DISCOVER; 47 NOT_ENOUGH_TARGETS; 48
CONSTRUCT_TOO_FAR; 49 REQUIRES_GRAND_MASTER_ENGINEER; 50 CANT_USE_THAT_MOUNT; 51 NOONE_TO_EJECT; 52
TARGET_MUST_BE_BOUND; 53 TARGET_MUST_BE_UNDEAD; 54 TARGET_TOO_FAR; 55 MISSING_DARK_MATTER; 56
CANT_USE_THAT_ITEM; 57 CANT_DO_WHILE_CYCYLONED; 58 TARGET_HAS_SCROLL; 59 POISON_TOO_STRONG; 60
MUST_HAVE_LANCE_EQUIPPED; 61 MUST_BE_CLOSE_TO_MAIDEN; 62 LEARNED_EVERYTHING; 63 PET_IS_DEAD; 64
NO_VALID_TARGETS; 65 GM_ONLY (debug spells, 5895); 66 REQUIRES_LEVEL_58; 67 AT_HONOR_CAP; 68-74
unnamed (68, 69, 70, 71, 72, 73, 74); 75 MUST_HAVE_DEMONIC_CIRCLE; 76 AT_MAX_RAGE; 77
REQUIRES_350_ENGINEERING; 78 SOUL_BELONGS_TO_LICH_KING; 79 ATTENDANT_HAS_PONY; 80-82 unnamed (80, 81,
82); 83 MUST_HAVE_FIRE_TOTEM; 84 CANT_TARGET_VAMPIRES; 85 PET_ALREADY_AT_YOUR_LEVEL; 86
MISSING_ITEM_REQUIREMENS; 87 TOO_MANY_ABOMINATIONS; 88 ALL_POTIONS_USED; 89 unnamed; 90
REQUIRES_LEVEL_65; 91-95 unnamed (91, 92, 93, 94, 95); 96 MAX_NUMBER_OF_RECRUITS; 97
MAX_NUMBER_OF_VOLUNTEERS; 98 FROSTMOURNE_RENDERED_RESURRECT; 99 CANT_MOUNT_WITH_SHAPESHIFT.

**Effect handler table** - not an enum, but the effect dispatch: `extern pEffect
SpellEffects[TOTAL_SPELL_EFFECTS]` (Spell.cpp:65; `pEffect` Spell.h:865), indexed by the effect type
(`SpellEffects` enum, 165 values, SharedDefines.h, ends at :932). `HandleEffects` calls
`SpellEffects[eff]` (5845). The handlers declared on `Spell` (Spell.h:305-429), 125 of them, are:
EffectNULL, EffectUnused, EffectDistract, EffectPull, EffectSchoolDMG, EffectEnvironmentalDMG,
EffectInstaKill, EffectDummy, EffectTeleportUnits, EffectApplyAura, EffectSendEvent, EffectPowerBurn,
EffectPowerDrain, EffectHeal, EffectBind, EffectHealthLeech, EffectQuestComplete, EffectCreateItem,
EffectCreateItem2, EffectCreateRandomItem, EffectPersistentAA, EffectEnergize, EffectOpenLock,
EffectSummonChangeItem, EffectProficiency, EffectApplyAreaAura, EffectSummonType, EffectLearnSpell,
EffectDispel, EffectDualWield, EffectPickPocket, EffectAddFarsight, EffectUntrainTalents,
EffectHealMechanical, EffectJump, EffectJumpDest, EffectLeapBack, EffectQuestClear,
EffectTeleUnitsFaceCaster, EffectLearnSkill, EffectAddHonor, EffectTradeSkill, EffectEnchantItemPerm,
EffectEnchantItemTmp, EffectTameCreature, EffectSummonPet, EffectLearnPetSpell, EffectWeaponDmg,
EffectForceCast, EffectTriggerSpell, EffectTriggerMissileSpell, EffectThreat, EffectHealMaxHealth,
EffectInterruptCast, EffectSummonObjectWild, EffectScriptEffect, EffectSanctuary,
EffectAddComboPoints, EffectDuel, EffectStuck, EffectSummonPlayer, EffectActivateObject,
EffectApplyGlyph, EffectEnchantHeldItem, EffectSummonObject, EffectResurrect, EffectParry, EffectBlock,
EffectLeap, EffectTransmitted, EffectDisEnchant, EffectInebriate, EffectFeedPet, EffectDismissPet,
EffectReputation, EffectForceDeselect, EffectSelfResurrect, EffectSkinning, EffectCharge,
EffectChargeDest, EffectProspecting, EffectMilling, EffectRenamePet, EffectSendTaxi,
EffectSummonCritter, EffectKnockBack, EffectPullTowards, EffectDispelMechanic, EffectResurrectPet,
EffectDestroyAllTotems, EffectDurabilityDamage, EffectSkill, EffectTaunt, EffectDurabilityDamagePCT,
EffectModifyThreatPercent, EffectResurrectNew, EffectAddExtraAttacks, EffectSpiritHeal,
EffectSkinPlayerCorpse, EffectStealBeneficialBuff, EffectUnlearnSpecialization, EffectHealPct,
EffectEnergizePct, EffectTriggerRitualOfSummoning, EffectSummonRaFFriend, EffectKillCreditPersonal,
EffectKillCredit, EffectQuestFail, EffectQuestStart, EffectRedirectThreat, EffectGameObjectDamage,
EffectGameObjectRepair, EffectGameObjectSetDestructionState, EffectActivateRune, EffectCreateTamedPet,
EffectDiscoverTaxi, EffectTitanGrip, EffectEnchantItemPrismatic, EffectPlayMusic, EffectSpecCount,
EffectActivateSpec, EffectPlaySound, EffectRemoveAura, EffectCastButtons, EffectRechargeManaGem.
Their bodies are in SpellEffects.cpp (not this part).

---

## 3. The order of work

### 3.1 Construction (Spell::Spell, 608-734)

Pick difficulty variant -> pick caster (controller with ORIGINATE_FROM_CONTROLLER) -> new `SpellValue`
-> attack type from DmgClass -> school mask (wand override) -> original caster -> state NULL ->
triggered flags (+ALLOW_CAST_WHILE_CASTING) -> zero all scratch -> auto-repeat -> `m_canReflect` ->
empty target lists -> each effect's destination = caster position.

### 3.2 `prepare(targets, triggeredByAura)` (3556-3807)

1. Remember the cast item guid (3559-3566).
2. `InitExplicitTargets` (766-834): copy targets; drop an object target of the wrong kind for the
   spell's explicit mask; if no target and the spell needs a unit: player's selection if valid, else a
   creature's victim, else self for ally/party/raid spells; set dst to target/self or clear it; set src
   to self or clear it.
3. Script hook `sScriptMgr->CanPrepare` - false finishes with UNKNOWN (3570-3574).
4. Aura scaling mask: for positive APPLY_AURA / AREA_AURA_PARTY / AREA_AURA_RAID effects of a
   player-controlled (or totem) caster with a SpellLevel, not channelled, not IGNORE_AURA_SCALING; any
   overridden base points disable scaling (3577-3597).
5. State = PREPARING; remember the triggering aura (3599-3604).
6. Create and schedule the `SpellEvent` at +1 ms (3607-3608).
7. Disabled spell -> SPELL_UNAVAILABLE (3610-3615).
8. Another non-melee cast in progress and not IGNORE_CAST_IN_PROGRESS and client counter set ->
   SPELL_IN_PROGRESS (3618-3623).
9. `LoadScripts` (8876-8896), `OnSpellLaunch` (9297-9319).
10. `m_powerCost = CalcPowerCost` (0 if item) (3629); clear combo need for IGNORE_COMBO_POINTS or item.
11. `CheckCast(true)` (3635). On failure (and not auto-repeat): a periodic non-passive aura that
    triggered a failing player cast is ended (duration 0); unless an on-next-swing spell failed only
    for range, send cast result and `finish(false)` (3636-3656).
12. `prepareDataForTriggerSystem` (2301-2384).
13. `m_casttime = CalcCastTime` (0 if CAST_DIRECTLY; 0 with cheat) (3662-3666).
14. Player moving and spell has cast time or channel and MOVEMENT interrupt flag, not triggered:
    MOVING unless a channel that allows actions (3670-3679).
15. Item cast whose every effect targets NEARBY+ENTRY: select targets now, fail with CASTER_AURASTATE
    if none (3682-3737).
16. `ReSetTimer()` - `m_timer = m_casttime` (3740).
17. Force stand up if sitting and spell does not require sitting (3745-3746).
18. If CAST_DIRECTLY and (not channelled or zero duration): `cast(true)` now (3751-3752).
    Otherwise (3754-3802):
    a. If the spell breaks stealth and not IGNORE_AURA_INTERRUPT_FLAGS: remove caster auras with
       interrupt flag CAST and SPELL_ATTACK (3757-3768).
    b. `SetCurrentCastedSpell(this)` - takes the slot, interrupting what the slot rules say (see 4.10).
    c. `SendSpellStart` (SMSG_SPELL_START).
    d. Creature AI `OnSpellStart` for cast-time or channel; creature focuses its target (3775-3791).
    e. If cast time is 0 and the slot is GENERIC: `cast(true)` now (3797-3798).
    f. Unless IGNORE_GCD: `TriggerGlobalCooldown` (3800-3801).
19. Script hook `OnSpellPrepare` (3804).

### 3.3 `update(difftime)` - each tick from SpellEvent (4525-4610)

1. `UpdatePointers` fails -> `cancel()`. Unit target guid set but unit gone -> `cancel()`.
2. Player caster moving, timer not 0, MOVEMENT interrupt flag, state PREPARING (and not a falling
   "stuck" spell): not melee/auto-repeat/triggered -> `cancel(true)` (4545-4552).
3. PREPARING: count `m_timer` down; at 0 (and not melee/auto-repeat) -> `cast(!m_casttime)` - instant
   spells skip the second CheckCast (4556-4569).
4. CASTING (channel): count down (a timer of -1 never counts); at 0 -> `SendChannelUpdate(0)`,
   `finish()`, AI `OnChannelFinished`. Otherwise, if timer < 0 or > 300 ms and
   `UpdateChanneledTargetList()` is false -> channel ends for lack of targets (4571-4606).

### 3.4 `cast(skipCheck)` / `_cast` (3894-4216)

1. Suspend any outer spell-mod-taking spell; run `_cast`; restore (3894-3909).
2. `UpdatePointers` fails or explicit object target lost -> `cancel()` (3915-3927).
3. DISMISS_PET_FIRST: dismiss pet, remove charm (3930-3938).
4. Player: script hook `OnPlayerSpellCast`; pets told `OwnerAttacked` for damaging unit-target spells
   (3940-3956).
5. `SetExecutedCurrently(true)`; creature faces target (3958-3962).
6. Script `BeforeCast` handlers (3964).
7. If not skipCheck: `CheckCast(false)`; failure -> cast result + SMSG_SPELL_FAILURE, `finish(false)`.
   Trade-item target with trade not accepted -> park the spell in the trade (3968-4003).
8. Select targets if not already (`SelectSpellTargets`, 869-947) with mods taken (4005-4012). If that
   finished the spell -> stop (4015-4021).
9. `PrepareTriggersExecutedOnHit` (9130-9204); script `OnCast` handlers (4026-4028).
10. Trade-slot item guid fix; achievements (4035-4046).
11. Unless IGNORE_POWER_AND_REAGENT_COST: `TakePower`, `TakeReagents` - "powers have to be taken before
    SendSpellGo" (4048-4059).
12. `SendSpellCooldown` - cooldown starts here, at cast, not at hit (4061).
13. `HandleLaunchPhase` (8582-8658): LAUNCH effects; per target: ammo, enter combat, and
    `DoAllEffectOnLaunchTarget` (8660-8726): LAUNCH_TARGET effects compute `m_damage`; AoE reduction
    and >10-target division for players; chain multipliers; damage summed into the TargetInfo; crit
    rolled (`SpellDoneCritChance` then `SpellTakenCritChance`).
14. `SendSpellGo` (SMSG_SPELL_GO) - before the item is consumed (4072).
15. Whether to reset auto-attack timers (`IsAutoActionResetSpell`, unless an IGNORE_MELEE_RESET aura
    affects it) (4074-4086).
16. CAST-phase proc on the original caster, non-triggered only, hit mask NORMAL (+CRITICAL if any hit
    target crit), `PROC_SPELL_PHASE_CAST` (4092-4124).
17. Branch:
    - Speed > 0 and not channelled: consume cast item, state = DELAYED, delayStart 0, clear CASTING unit
      state, drop applied mods ("dont allow user to use them twice in case spell did not reach current
      target"), creature releases focus (4127-4151). The SpellEvent then drives `handle_delayed`.
    - Otherwise `handle_immediate()` (4155).
18. Reset attack timers (not for an instant whose definition has a cast time) (4158-4176).
19. Script `AfterCast` handlers (4178).
20. Linked spells `spell_linked_spell` for this id: negative id removes that aura from caster, positive
    casts it (triggered) on the unit target or caster (4183-4195).
21. CAN_CAUSE_INTERRUPT on a creature target: cast 32747 on it (4199-4202).
22. Cooldown cheat; script hook `OnSpellCast`; `SetExecutedCurrently(false)`; AI `OnSpellCast`.

### 3.5 `handle_immediate` (4218-4287)

1. Channelled: duration from definition (-1 if IGNORE_EFFECTS); positive -> apply SPELLMOD_DURATION
   then haste ("First mod_duration then haste"); state = CASTING; add `ChannelInterruptFlags` to the
   caster's interrupt mask; `m_channeledDuration`; `SendChannelStart` (sets `m_timer`, UNIT_CHANNEL_SPELL,
   channel object). Duration -1: CASTING, mask, `SendChannelStart(-1)`.
2. `PrepareTargetProcessing`; `_handle_immediate_phase` (4366-4392): reset diminishing data,
   `HandleThreatSpells`, HIT effects (no target), item targets.
3. Channelled persistent-area aura: set its duration to the hasted channel duration (4260-4265).
4. `DoAllEffectOnTarget` for each unit target, then each GO target.
5. `FinishTargetProcessing` (sends SMSG_SPELLLOGEXECUTE).
6. `_handle_finish_phase` (4394-4473): clear combo points if needed; add combo-point gain; extra-attack
   bookkeeping; reset event cooldowns for self-misses; FINISH-phase proc on original caster.
7. `TakeCastItem`; channelled ranged weapon spell: `TakeAmmo`.
8. Not CASTING -> `finish(true)`. A channel stays CASTING and is finished by `update`.

### 3.6 `handle_delayed(t_offset)` (4289-4364)

1. `UpdatePointers` fails -> `finish(false)`.
2. Immediate phase once, when the trajectory delay has elapsed.
3. Each unprocessed unit target: if the spell has a destination ("single missile") or its timeDelay has
   arrived -> `DoAllEffectOnTarget`; else note the earliest remaining time. Same for GO targets.
4. Nothing left -> `_handle_finish_phase`, `finish(true)`, return 0; else return next time.
   Arrival time per target: `max(dist, 5) / Speed * 1000` ms (2474-2489); for destination spells
   `dist / Speed` or trajectory `dist2d / speedXY` (949-968).

### 3.7 Hit on one unit: `DoAllEffectOnTarget(TargetInfo*)` (2627-3086)

1. Skip processed; mark processed. Resolve the unit; a missing unit on another map receives only
   "far" effects via `FindPlayer` (2638-2665).
2. Skip if alive state changed since selection (2667).
3. Sanctuary windows: a delayed negative spell launched before the target's last sanctuary is dropped;
   an instant negative spell within 400 ms after sanctuary is dropped (2670-2679).
4. `caster` = original caster or caster unit. `unitTarget` = target. `m_damage = target->damage`;
   `m_healing = -target->damage`.
5. Hostile, negative (or dispel), and initial aggro or target engaged -> target enters combat with the
   original caster (2697-2698).
6. Scripts: prepare hit, `BeforeHit(missInfo)`.
7. `canEffectTrigger` = not SUPPRESS_CASTER_PROCS, target can proc, and triggers allowed for the mask
   (or IMMUNE2) (2704).
8. Miss NONE -> hit target is the unit. REFLECT -> use `reflectResult`; if NONE the hit lands on the
   caster (or original caster for GO casts), remembering the reflector (2709-2727).
9. `DoSpellHitOnUnit(hitTarget, mask, scaleAura)` (3088-3348); a non-NONE return sends SMSG_SPELLMISS
   (except plain MISS), zeroes damage, EVADE overrides (2744-2760).
10. Missed combo-point spell on its main target: keep combo points; restore certain mods (2763-2770).
11. Proc flags for none/magic classes decided now from positivity: damage > 0 -> negative; else any
    applied negative effect -> negative (2777-2820).
12. Script `OnHit`.
13. With a unit caster:
    - healing > 0: crit bonus, `HealInfo`, `HealBySpell`, threat = gain * 0.5 (halved again for
      paladins) forwarded to the target's attackers, NO_OVERHEAL mask, procs (2828-2880).
    - damage > 0: last damaged target; `SpellNonMeleeDamage`; damage immunity zeroes it; else
      `CalculateSpellDamageTaken` (armor/resist/absorb/block/crit), BLOCK override, forced crit,
      `DealDamageMods`, health leech heal to caster, damage log, reflect log, TAKEN_DAMAGE victim flag,
      `DealSpellDamage`, procs, item combat spells for melee/ranged (2882-2976).
    - neither: procs with NODAMAGE; item combat spells on a hit; failed pickpocket reveals (2978-3003).
    Without a unit caster (pure GO cast): heal via `DealHeal`, or damage reduced by armor and
    absorb/resist then `DealDamage`, no procs (3005-3036).
14. Hostile non-evaded: `AtTargetAttacked` (threat/aggro) unless the triggering aura re-applied itself
    without damage; stand the target up (3038-3049).
15. Friendly positive on an in-combat target: caster enters combat with it (3051-3055).
16. CAN_CAUSE_INTERRUPT on a non-player: cast 32747 (3058-3059).
17. If it hit: AI `SpellHit` / `SpellHitTarget`; `DoTriggersOnSpellHit`; PvP flag; script `AfterHit`.

### 3.8 `DoSpellHitOnUnit(unit, effectMask, scaleAura)` (3088-3348)

1. Missile spells re-check immunity at arrival (damage immunity if damaging, or spell immunity) ->
   IMMUNE (3095-3098).
2. Remove effects the unit is immune to; none left -> IMMUNE (3101-3126).
3. Achievements.
4. Unit is not the caster: missiles re-check evade and NON_ATTACKABLE -> EVADE. Valid attack target ->
   remove its HITBYSPELL auras. Friendly: delayed negative non-triggered spell on a friendly player ->
   EVADE; assisting a unit attacking players flags PvP; assisting an in-combat unit inherits its combat
   and forwards 0 threat (unless triggered by aura) (3141-3184).
5. `aura_effmask` = effects that are unit-owned aura effects (3186-3189).
6. Diminishing: group for the spell; level read, then incremented on the unit for player targets
   (DRTYPE_PLAYER) or all (DRTYPE_ALL), only when the caster is player-controlled; not for self-casts or
   world bosses; reflected spells always (3197-3216).
7. Hostile negative non-triggered spell removes the target's MOD_STEALTH auras (3218-3219).
8. Aura application, if any aura effect and an original caster exists (3221-3327):
   - scaled rank chosen for the target level (falls back if effect types differ);
   - `Aura::TryRefreshStackOrCreate(..., &refresh, refreshPeriodic)` with `refreshPeriodic` =
     StackAmount < 2 and not NO_PERIODIC_RESET; not refreshed -> NO_AURA_REFRESH;
   - stack amount from `SpellValue` (set if new, added if refreshed);
   - duration: max duration -> diminishing (`ApplyDiminishingToDuration`, limited by
     `GetDiminishingReturnsLimitDuration`); diminished to 0 -> aura removed, IMMUNE when all effects
     were auras or group is taunt;
   - else set diminish group, `ModSpellDuration` (positive per application), haste applied to the
     duration if PERIODIC_HASTE or ATTR5_SPELL_HASTE_AFFECTS_PERIODIC, `SpellValue.AuraDuration`
     overrides, relic cooldown, triggered-by info, `_RegisterForTargets`.
9. All HIT_TARGET effects in index order, except SANCTUARY which runs last "after aura apply"
   (3329-3345). Return NONE.

### 3.9 Target selection: `SelectSpellTargets` (869-947)

`SelectExplicitTargets` (redirect for enemy/negative unit targets: magic -> `GetMagicHitRedirectTarget`,
melee/ranged -> `GetMeleeHitRedirectTarget`; marks REDIRECTED). For each effect in index order: set
UNIT / GAMEOBJECT target flags for the client; select TargetA, then TargetB
(`SelectEffectImplicitTargets`, 976-1092); then effect-type fallback (`SelectEffectTypeImplicitTargets`,
2053-2135); store the destination for the effect. Channelled: no target of any kind -> fail
BAD_IMPLICIT_TARGETS; record effects that have a unit target into `m_channelTargetEffectMask`.
Aura scaling: drop targets of a scale-only mask that are more than 10 levels below the spell; none left
-> LOWLEVEL. Finally the destination delay.

NEARBY/CONE/AREA effects with identical TargetA, TargetB, conditions, radius and compatible scripts
share one search (995-1012). Category dispatch: CHANNEL (1094-1148), NEARBY (1150-1270: range by check
type, ENTRY fallback to focus object, closest match, then chain), CONE (1272-1339: default 60 degrees,
table override or 24/54/104 by target type; radius * RadiusMod + leeway; MaxAffectedTargets +
MOD_MAX_AFFECTED_TARGETS auras, random resize), AREA (1341-1429: referer and centre by reference type;
same max-target rule), TRAJ (1970-2051), DEFAULT: SRC caster; DEST by caster (1431-1779: home, db,
fishing, front leap ray-walk, offset by direction and radius, moved to first collision), by target
(1781-1816), by dest (1818-1852); OBJECT by caster (1854-1905: self, master, pet, summoner, vehicle,
passengers) or by target (1907-1927, then chain).

Chain (`SelectImplicitChainTargets` 1929-1954, `SearchChainTargets` 2204-2299): count = ChainTarget +
SPELLMOD_JUMP_TARGETS; jump radius 7.5 ranged, 10 melee, 10 magic/none, 12.5 chain heal, or
`JumpDistance`; magic/none/BOUNCY bounce from each new target with search radius = jump * count; others
only in front of the caster; chain heal picks the largest health deficit, others the closest in LOS;
CHAIN_FROM_CASTER keeps the caster as the source.

`AddUnitTarget` (2395-2529): remove effects failing `CheckEffectTarget` (8265-8406: charm level, LOS
with exceptions) -> `SpellInfo::CheckTarget` -> remove immune effects -> merge into an existing entry or
create a new `TargetInfo`, where the hit roll happens: `missCondition = originalCaster->SpellHitResult
(target, this, m_canReflect)` (no original caster -> EVADE); arrival delay; on REFLECT the caster's own
result is rolled (REFLECT again becomes PARRY), a `ReflectEvent` is scheduled and the delay grows by
half.

### 3.10 Interruption and end

`cancel(bySelf)` (3809-3892): state FINISHED; by old state: PREPARING -> cancel GCD, SMSG_CAST_FAILED
INTERRUPTED, then SMSG_SPELL_FAILURE; DELAYED -> SMSG_SPELL_FAILURE; CASTING (not by self) -> remove the
channel's auras from every hit target (`AURA_REMOVE_BY_CANCEL`), reset event cooldown, channel update 0,
failure packets; drop spell mods. Free the slot; remove the spell's dynamic objects (not farsight by
self); channel: remove its game object. Restore old state, script hook `OnSpellCastCancel`,
`finish(false)`.

`finish(ok)` (4612-4702): FINISHED; channel -> recompute caster interrupt mask; clear UNIT_STATE_CASTING
if nothing else casts; unsummon a channel's puppet; release focus. ok: channel event cooldown reset.
not ok: restore spell mods, reset event cooldown, return. ok continues: encounter credit, statue
unsummon, potion cooldown, consume spell mods ("mods are taken only on succesfull cast"), clear
reactive aura states, stop attack for CANCELS_AUTO_ATTACK_COMBAT.

---

## 4. The rules

### 4.1 Checks (`CheckCast`, 5849-7083), in order

1. Dead caster, unless passive, ALLOW_CAST_WHILE_DEAD, or triggered not by aura -> CASTER_DEAD.
2. Spectator. Script hook `OnSpellCheckCast`.
3. Not passive: player with ALLOW_ONLY_ABILITY flag -> SPELL_IN_PROGRESS; spell on cooldown (unless
   IGNORE_SPELL_AND_CATEGORY_CD) -> NOT_READY (DONT_REPORT if triggered by aura); potion already used in
   combat -> NOT_READY; creature whose school is prohibited (it was interrupted) -> NOT_READY.
4. Debug spell -> CUSTOM_ERROR GM_ONLY.
5. strict and not IGNORE_GCD and GCD running -> NOT_READY.
6. Ended battleground -> DONT_REPORT. Outdoors / indoors attributes.
7. strict, not IGNORE_SHAPESHIFT: shapeshift requirement unless an IGNORE_SHAPESHIFT aura covers it;
   ONLY_STEALTHED.
8. Caster auras BLOCK_SPELL_FAMILY -> SPELL_UNAVAILABLE; ABILITY_IGNORE_AURASTATE removes the combo
   requirement and (misc 1) the combat requirement.
9. Unless IGNORE_CASTER_AURASTATE: CasterAuraState, CasterAuraStateNot, CasterAuraSpell,
   ExcludeCasterAuraSpell -> CASTER_AURASTATE; in combat and not usable in combat -> AFFECTING_COMBAT.
10. Resurrect during encounter -> TARGET_CANNOT_BE_RESURRECTED.
11. Player moving, not triggered: auto-repeat or sitting spell -> MOVING.
12. Vehicle seat flags -> DONT_REPORT.
13. DB conditions (`CONDITION_SOURCE_TYPE_SPELL`) -> the condition's error, or CASTER_AURASTATE /
    BAD_TARGETS.
14. Explicit target (`SpellInfo::CheckExplicitTarget`) and unit target (`SpellInfo::CheckTarget`); behind
    / facing custom attributes; line of sight to the unit target (skipped for IGNORE_LINE_OF_SIGHT,
    ALWAYS_AOE_LINE_OF_SIGHT, redirected, positive totem spells) and to the destination.
15. Pet required (TARGET_UNIT_PET) -> NO_PET. Battleground-only. Arena restriction (cooldown >= 10 min
    or attribute) -> NOT_IN_ARENA. Location (`SpellInfo::CheckLocation`) unless GM. Mounted player ->
    NOT_ON_TAXI / NOT_MOUNTED.
16. Not passive: `CheckSpellFocus` (game object of the focus type within visibility range),
    `CheckItems` (cast item, charges, consumable full-health/power, item target, equipped item
    requirement, reagents, totems, totem categories, per-effect item checks, main/off hand weapon).
17. `CheckRange(strict)` - triggered spells are range-checked too.
18. Unless IGNORE_POWER_AND_REAGENT_COST: `CheckPower`.
19. IGNORE_EFFECTS -> OK now.
20. Unless IGNORE_CASTER_AURAS (or the spell has a prevention type and was triggered by a positive
    aura): `CheckCasterAuras`; self-cast spell with a mechanic the caster is immune to -> DAMAGE_IMMUNE.
21. Script `CheckCast` handlers - the first non-OK result wins (8937-8954).
22. Pure single-target dispel: hostile in sanctuary -> NOTHING_TO_DISPEL; target has no dispellable
    aura for the mask -> NOTHING_TO_DISPEL.
23. Per-effect checks (learn spell, glyph, feed pet, power burn/drain needs the power, charge:
    already charging, rooted, dead target, LOS and a pre-generated path within 1.5 x max range,
    skinning, open lock with lockpick failure roll, resurrect pet, summon categories, summon player,
    leap in battleground, steal buff needs a visible positive non-passive aura, leap back / jump while
    rooted, talent spec).
24. Per-aura checks (possess/charm: already charmed, vehicle, mounted, owned by a player, level > the
    effect value -> HIGHLEVEL; mount: water, map allows mounts, forms; flight: water, no-fly area; mana
    leech target needs mana; hover; shapeshift).
25. A spell made only of auras, single-target: the target already holds a stronger exclusive aura of
    the same type -> AURA_BOUNCED (`IsHighestExclusiveAuraEffect`, 7027-7031).
26. Trade slot; combo points (on the target for explicit-unit spells) -> NO_COMBO_POINTS; relic
    cooldown.

`CheckCast` runs twice for a cast-time spell: `prepare` with strict = true, and `_cast` with strict =
false (skipped for instants via `cast(!m_casttime)`). Non-strict skips GCD and shapeshift checks and
relaxes range (4.4).

### 4.2 Caster state (`CheckCasterAuras`, 7122-7280)

`SPELL_ATTR6_NOT_AN_ATTACK` -> always OK. If not prevention-only: STUNNED flag -> STUNNED, unless the
spell is usable while stunned (ATTR5_ALLOW_WHILE_STUNNED) and every stun aura's mechanic is in {STUN,
FREEZE, HORROR} (plus per-spell extras); CONFUSED unless ALLOW_WHILE_CONFUSED; FLEEING unless
ALLOW_WHILE_FLEEING. Then SILENCED flag with prevention type SILENCE -> SILENCED; PACIFIED flag with
PACIFY -> PACIFIED. If prevented and the spell itself grants school/mechanic/dispel immunity
(ATTR1_IMMUNITY_PURGES_EFFECT), only the preventing auras it would not purge count, each giving its
specific failure.

### 4.3 Power (`CheckPower` 7428-7475, `TakePower` 5482-5548)

Item casts pay nothing. Health cost: fails (CASTER_AURASTATE) if health <= cost; taken by
`ModifyHealth`. Rune cost checked through the rune table. Otherwise power < cost -> NO_POWER.
Taken at cast (before SPELL_GO), not at hit; nothing is taken for spells triggered by an aura. For a
player's RAGE/ENERGY/RUNE/RUNIC_POWER spell whose main target result is a miss other than BLOCK, ABSORB
or REFLECT: cost refund mod applies and only `rand(0, cost/4)` is taken. Mana spend sets the "last mana
use" time (five-second rule). Rune spells: runes of each type go on cooldown (miss -> short
RUNE_MISS_COOLDOWN), death runes consumed base-type first then any; runic power gained on hit times the
world rate (5642-5713).

### 4.4 Range (`CheckRange`, 7331-7426)

Non-strict with zero cast time -> skipped. Range entry 1 (self) -> OK. Max/min range from
`GetSpellMaxRangeForTarget/MinRange`; SPELLMOD_RANGE applied. Non-strict, non-melee: max range +
min(3, 10%) tolerance. Melee range: max range minus 1 or 2 x MIN_MELEE_REACH (leeway) via
`IsWithinMeleeRange`; else `IsWithinCombatRange`. Player with INFRONT facing flag must have the target
in front (180 degrees) or inside its boundary -> UNIT_NOT_INFRONT. Ranged min range = min_range + melee
range -> TOO_CLOSE. Game-object target at interact distance. Destination (non-trajectory) within max +
leeway radius, and not within min.

### 4.5 Cast time, global cooldown, cooldowns

Cast time from `SpellInfo::CalcCastTime` (casting-time table, mods, haste - not this file). GCD
(`TriggerGlobalCooldown` 9228-9275): `StartRecoveryTime`; 0 means none (charmed units with no cooldowns
get 1000). If the definition's value is within 1000..1500: SPELLMOD_GLOBAL_COOLDOWN for players; haste
for StartRecoveryCategory 133 at 1500 ms that is not melee/ranged/ability; clamp to 1000..1500. Values
outside that range are used unmodified. Stored per StartRecoveryCategory by the GCD manager. GCD is
started at cast start (in `prepare`) and cancelled when a cast in PREPARING is cancelled while it is
the generic spell (9277-9295).
Spell and category cooldowns (`SendSpellCooldown` 4475-4523) start in `_cast` before the effects:
creatures only get a client packet for vehicle-like spells; potions and event-started cooldowns are
deferred (`SetLastPotionId`; `SendCooldownEvent`); passive, triggered with IGNORE_SPELL_AND_CATEGORY_CD
and no item, and IGNORE_EFFECTS casts set none; otherwise `AddSpellAndCategoryCooldowns`.
Event cooldowns ("cooldown starts on event") are reset when the cast fails or is cancelled, and for a
channel when it finishes successfully.

### 4.6 Hit and miss

Rolled once per unit target when it is added (`SpellHitResult`, in Unit - outside this part), before
any effect runs; the client gets hit and miss lists in SMSG_SPELL_GO (`WriteSpellGoTargets` 5164-5222:
at most 255 of each; targets with empty effect mask written as IMMUNE2). Crit rolled per target at
launch. Immunity is applied three times: per effect at selection (2414-2416), again at arrival for
missiles (3095), and per effect at hit (3102-3107); damage immunity once more before dealing damage
(2890).

### 4.7 Delay of travel

Missile (Speed > 0, not channelled) -> DELAYED state; each target hit at its own arrival time; for a
destination spell all targets are hit when the missile lands. Reflection: hit on caster scheduled at
1.5 x the original delay.

### 4.8 Pushback (`Delayed` 8104-8148, `DelayedChannel` 8150-8195)

Called from `Unit::DealDamage` (Unit.cpp:1303-1333) only for player victims, non-DOT damage, damage > 0,
spell not TREAT_AS_PERIODIC / DONT_CAUSE_SPELL_PUSHBACK. Cast bar in PREPARING: ABORT_ON_DMG ->
interrupt; else PUSH_BACK -> `Delayed`. Channel in CASTING with CHANNEL_FLAG_DELAY -> `DelayedChannel`.
Fully absorbed non-DOT damage also interrupts an ABORT_ON_DMG cast (Unit.cpp:1045-1059).
Both: at most twice per cast (`m_delayAtDamageCount`), never with ATTR6_NO_PUSHBACK; reduction =
SPELLMOD_NOT_LOSE_CASTING_TIME + total SPELL_AURA_REDUCE_PUSHBACK; reduction >= 100 -> no pushback.
Cast: 500 ms reduced by the percentage, added to `m_timer`, capped at the full cast time; sends
SMSG_SPELL_DELAYED. Channel: 25% of the channel duration reduced by the percentage, removed from
`m_timer` (floor 0); the channel's auras on hit targets and its dynamic object are shortened by the same
time; MSG_CHANNEL_UPDATE.

### 4.9 Movement

Player only. Start: moving + cast time or channel + MOVEMENT flag, not triggered -> MOVING (except
action-allowed channels). During PREPARING: moving + MOVEMENT flag -> `cancel(true)` unless melee,
auto-repeat or triggered. Channels are broken by movement through their channel interrupt flags (aura
interrupt mask on the caster), not by this file.

### 4.10 Concurrent casts (`Unit::SetCurrentCastedSpell`, Unit.cpp:3868-3973)

One spell per slot. A new spell interrupts the same slot (not if delayed). GENERIC interrupts a
non-action-allowed channel, a non-Auto-Shot auto-repeat, and a melee spell if it has cast time; sets
CASTING state if cast time. CHANNELED interrupts generic (unless action-allowed), any channel, non-Auto-
Shot auto-repeat; sets CASTING. AUTOREPEAT (not Auto Shot) interrupts channels. A spell that is
executing cannot be interrupted (`IsInterruptable`).

### 4.11 Channel upkeep (`UpdateChanneledTargetList`, 3467-3554)

For each required effect: a hit target that is valid (alive, or dead if the spell targets dead) keeps
the channel; for aura effects the target must still hold the channel's aura (dispelled -> not counted)
and be within max range (+ min(3, 10%) tolerance) or its aura is removed. If any required effect lost
all its targets, the channel's auras are removed from all targets and the channel finishes.

### 4.12 Threat (`HandleThreatSpells`, 5768-5821)

None with NO_THREAT / SUPPRESS_TARGET_PROCS. Amount from `spell_threat` (flat + AP percentage) or the
spell level unless CU_NO_INITIAL_THREAT; divided evenly among all unit targets; missed targets get 0;
positive spells forward threat to those fighting the target, negative spells add threat directly.
Heals: 0.5 x healed amount forwarded (2863-2866).

### 4.13 Procs from a cast

Three phases: CAST (once, before effects, non-triggered only, 4092-4124), HIT (per target in
`DoAllEffectOnTarget`, with damage/heal info), FINISH (once in `_handle_finish_phase`). Proc flags by
damage class (2312-2345); triggered casts carry INTERNAL_TRIGGERED or INTERNAL_CANT_PROC; the Hellfire
family spell is treated as periodic. Per-hit triggers: `SPELL_AURA_ADD_TARGET_TRIGGER` auras on the
caster at cast time each cast their spell on every hit target with chance = effect amount x stacks;
an infinite triggered aura takes the duration of this spell's aura on the target (3374-3401). Linked
spells on hit (`SPELL_LINK_HIT`) cast or remove on the target (3405-3416).

### 4.14 Chain multipliers and AoE

Chain effects multiply damage per jump: first target x1, each next by `CalcDamageMultiplier`
(8700-8704). Area/chain (non-magic) damage is reduced by `CalculateAOEDamageReduction`; a player's
AoE damage on more than 10 targets is scaled by 10 / count (8686-8697).

### 4.15 Item charges (`TakeCastItem`, 5415-5480)

Per item spell with charges: one charge used (counting toward zero from either sign); an item whose
charges are negative (expendable) is destroyed when they reach zero.

### 4.16 Combo points

Required spells clear the caster's combo points at finish (not on a miss of the main target); points
gained by effects are added at finish, removing RETAIN_COMBO_POINTS auras unless the spell has one.

### 4.17 Packets the cast sends

SMSG_CAST_FAILED (castCount, id, result, extras per result; 4704-4818), SMSG_PET_CAST_FAILED,
SMSG_SPELL_START (item/caster guids, castCount, id, flags, timer, targets, power, ammo; 4865-4944),
SMSG_SPELL_GO (guids, castCount, id, flags, time, hit/miss lists, targets, power, runes, missile,
ammo; 4946-5076), SMSG_SPELLLOGEXECUTE (per effect log; 5224-5256), SMSG_SPELL_FAILURE and
SMSG_SPELL_FAILED_OTHER (5325-5340), MSG_CHANNEL_START / MSG_CHANNEL_UPDATE (5342-5387),
SMSG_SPELL_DELAYED (8143-8147), SMSG_SPELL_COOLDOWN (creatures, 4493-4498), SMSG_RESURRECT_REQUEST
(5389-5413). Nothing is sent when `IsNeedSendToClient` is false: IGNORE_EFFECTS, or a triggered spell
with no visual, no channel, no speed (8434-8442).

---

## 5. Where the data comes from

DBC (client data stores) through `SpellInfo`: everything per spell the cast reads - effects, targets,
attributes, DmgClass, school, power type and cost, cast time entry, duration, range entry, Speed,
StartRecoveryTime/Category, RecoveryTime, interrupt flags, channel interrupt flags, aura interrupt
flags, prevention type, mechanic, caster/target aura states and aura spells, reagents, totems, totem
categories, equipped item requirements, spell focus, stack amount, chain targets, max affected targets,
spell level, visuals, family name/flags. Other DBC stores read here: SpellRuneCost (5606, 5651),
SpellShapeshiftForm (6028), SummonProperties (6656), GlyphProperties (6373), Lock (8735), Map (6193,
6752), AreaTable (6984), Item (5120).

World tables through SpellMgr / ConditionMgr / DisableMgr / ObjectMgr:
- `spell_threat` - `GetSpellThreatEntry` (5781);
- `spell_linked_spell` - `GetSpellLinked` for cast (4183) and hit (3405);
- `spell_target_position` - `GetSpellTargetPosition` for TARGET_DEST_DB (1446);
- `spell_cone` - `GetSpellCone` (1284);
- the jump-distance override `SpellInfo::JumpDistance` ("spell_jump_distance table", 2229-2231);
- creature immunities - `GetCreatureImmunities` (9490);
- `conditions` with source type SPELL (6052) and implicit-target conditions per effect;
- `disables` - spell disabled (3610), LOS disabled (8295);
- difficulty variants (`GetSpellForDifficultyFromSpell`, 609);
- creature templates (flags_extra for diminishing, type_flags for missiles), instance templates, item
  templates, pet stable.
World configuration: `CONFIG_ENABLE_INFINITEAMMO`, `RATE_POWER_RUNICPOWER_INCOME`,
`CONFIG_MAX_RECRUIT_A_FRIEND_BONUS_PLAYER_LEVEL`.

In code: the GCD limits 1000/1500, pushback 500 ms and 25%, two pushbacks, chain jump radii, default
cone 60 degrees, 5-yard minimum missile distance, 1.5x reflect delay, 400 ms sanctuary window,
10-target AoE cap, range tolerance min(3, 10%), heal threat 0.5, missile size 3, numerous spell-id and
family special cases (listed inline in sections 3 and 4).

Scripts hook in at:
- `SpellScript` per spell (`LoadScripts` 8876): CheckCast, BeforeCast, OnCast, AfterCast, the four
  effect hooks (which can prevent the default handler, 8962-9008), BeforeHit, OnHit, AfterHit, and the
  three target-select hooks (object area, object, destination).
- `ScriptMgr` global hooks: CanPrepare (3570), CanScalingEverything (3577), OnSpellPrepare (3804),
  OnSpellCheckCast (5863), OnPlayerSpellCast (3944), OnSpellCast (4208), OnSpellCastCancel (3889),
  OnScaleAuraUnitAdd (2434, 2458), CanSelectSpecTalent (6847).
- Creature AI: OnSpellStart, OnSpellCast, OnChannelFinished, SpellHit, SpellHitTarget, OwnerAttacked;
  GameObject AI SpellHit; and (in Unit) OnSpellFailed.

---

## 6. Function by function (Spell.cpp)

| lines | function | what it does |
|---|---|---|
| 67-110 | SpellDestination ctors, Relocate, RelocateOffset | point with transport offset |
| 112-147 | CastSpellTargetArg ctors | wrap a target for `CastSpell` |
| 149-161 | SpellCastTargets ctor/dtor | empty targets |
| 163-214 | SpellCastTargets::Read | parse client targets; default src/dst to caster |
| 216-251 | SpellCastTargets::Write | serialise targets |
| 253-364 | Get/Set Unit, GO, Corpse, Object target | typed views of the object target guid |
| 365-392 | SetItemTarget, SetTradeItemTarget, UpdateTradeSlotItem | item targets |
| 394-489 | Src/Dst getters, setters, Mod, Remove | source and destination points and flags |
| 491-514 | channel target/dest accessors | saved channel target |
| 516-553 | SpellCastTargets::Update | re-resolve pointers; move with transports |
| 555-567 | class SpellEvent | driver declaration |
| 569-591 | OutDebug | log targets |
| 593-606 | SpellValue ctor | copy definition numbers |
| 608-734 | Spell::Spell | build the cast state (3.1) |
| 736-764 | Spell::~Spell | release mods, scripts, container |
| 766-834 | InitExplicitTargets | correct and default the explicit targets |
| 836-867 | SelectExplicitTargets | magic/melee redirection |
| 869-947 | SelectSpellTargets | all target selection per effect |
| 949-974 | CalculateDelayMomentForDst, RecalculateDelayMomentForDst | missile delay to a point |
| 976-1092 | SelectEffectImplicitTargets | share searches; dispatch by category |
| 1094-1148 | SelectImplicitChannelTargets | channel's target / destination |
| 1150-1270 | SelectImplicitNearbyTargets | nearest matching object |
| 1272-1339 | SelectImplicitConeTargets | cone search |
| 1341-1429 | SelectImplicitAreaTargets | area search |
| 1431-1779 | SelectImplicitCasterDestTargets | destination from the caster (home, db, fishing, leap, offset) |
| 1781-1816 | SelectImplicitTargetDestTargets | destination from the target |
| 1818-1852 | SelectImplicitDestDestTargets | destination from the destination |
| 1854-1905 | SelectImplicitCasterObjectTargets | self, master, pet, summoner, vehicle, passengers |
| 1907-1927 | SelectImplicitTargetObjectTargets | explicit target, then chain |
| 1929-1954 | SelectImplicitChainTargets | chain count, multipliers, add chain targets |
| 1956-1966 | tangent | clamped tan |
| 1970-2051 | SelectImplicitTrajTargets | first object hit on a ballistic path |
| 2053-2135 | SelectEffectTypeImplicitTargets | fallback target by effect type |
| 2137-2171 | GetSearcherTypeMask | which grid containers to search |
| 2173-2180 | SearchTargets | visit grid cells |
| 2182-2192 | SearchNearbyTarget | closest |
| 2194-2202 | SearchAreaTargets | all in area |
| 2204-2299 | SearchChainTargets | chain jumps |
| 2301-2384 | prepareDataForTriggerSystem | base proc flags |
| 2386-2393 | CleanupTargetList | empty target lists |
| 2395-2529 | AddUnitTarget | validate, immunity, hit roll, delay, reflect |
| 2531-2591 | AddGOTarget | GO target with delay |
| 2593-2620 | AddItemTarget | item target |
| 2622-2625 | AddDestTarget | per-effect destination |
| 2627-3086 | DoAllEffectOnTarget(TargetInfo) | the hit on a unit (3.7) |
| 3088-3348 | DoSpellHitOnUnit | immunity, diminishing, aura application, HIT_TARGET effects (3.8) |
| 3350-3417 | DoTriggersOnSpellHit | pre-cast spell, add-target-trigger, linked-on-hit |
| 3419-3447 | DoAllEffectOnTarget(GOTargetInfo) | hit a game object |
| 3449-3465 | DoAllEffectOnTarget(ItemTargetInfo) | hit an item |
| 3467-3554 | UpdateChanneledTargetList | channel upkeep (4.11) |
| 3556-3807 | prepare | start of cast (3.2) |
| 3809-3892 | cancel | interruption (3.10) |
| 3894-3909 | cast | mod-owner bracket around _cast |
| 3911-4216 | _cast | execution (3.4) |
| 4218-4287 | handle_immediate | non-missile execution, channel start (3.5) |
| 4289-4364 | handle_delayed | missile arrivals (3.6) |
| 4366-4392 | _handle_immediate_phase | threat, HIT effects, items |
| 4394-4473 | _handle_finish_phase | combo points, finish procs |
| 4475-4523 | SendSpellCooldown | start cooldowns |
| 4525-4610 | update | per-tick state machine (3.3) |
| 4612-4702 | finish | end of cast (3.10) |
| 4704-4807 | WriteCastResultInfo | failure packet body |
| 4809-4840 | SendCastResult (static, member) | SMSG_CAST_FAILED |
| 4842-4863 | SendPetCastResult | SMSG_PET_CAST_FAILED |
| 4865-4944 | SendSpellStart | SMSG_SPELL_START |
| 4946-5076 | SendSpellGo | SMSG_SPELL_GO |
| 5078-5161 | WriteAmmoToPacket | projectile display |
| 5164-5222 | WriteSpellGoTargets | hit/miss lists |
| 5224-5256 | SendLogExecute | SMSG_SPELLLOGEXECUTE |
| 5258-5323 | ExecuteLogEffect* (10 functions) | per-effect log entries |
| 5325-5340 | SendInterrupted | failure packets |
| 5342-5359 | SendChannelUpdate | channel time / clear channel fields |
| 5361-5387 | SendChannelStart | channel start, set timer and fields |
| 5389-5413 | SendResurrectRequest | resurrect offer |
| 5415-5480 | TakeCastItem | item charges, destroy expendable |
| 5482-5548 | TakePower | pay cost (4.3) |
| 5550-5582 | TakeAmmo | ammo / thrown durability |
| 5584-5640 | CheckRuneCost | rune availability |
| 5642-5713 | TakeRunePower | rune cooldowns, runic power |
| 5715-5766 | TakeReagents | destroy reagents |
| 5768-5821 | HandleThreatSpells | initial threat (4.12) |
| 5823-5847 | HandleEffects | compute value, script hooks, dispatch to effect handler |
| 5849-7083 | CheckCast | all cast checks (4.1) |
| 7085-7120 | CheckPetCast | pet-specific checks then CheckCast |
| 7122-7280 | CheckCasterAuras | stun/confuse/fear/silence/pacify (4.2) |
| 7282-7329 | CanAutoCast | pet autocast: stacking rules then target list |
| 7331-7426 | CheckRange | range, facing, min range (4.4) |
| 7428-7475 | CheckPower | enough power (4.3) |
| 7477-8078 | CheckItems | item, reagent, totem, equipment checks |
| 8080-8102 | CheckSpellFocus | nearby focus object |
| 8104-8148 | Delayed | cast pushback (4.8) |
| 8150-8195 | DelayedChannel | channel pushback (4.8) |
| 8197-8200 | GetOriginalTarget | saved explicit target |
| 8202-8251 | UpdatePointers | re-resolve caster, item, targets, destinations |
| 8253-8263 | GetCurrentContainer | which slot |
| 8265-8406 | CheckEffectTarget | per-effect target validity, LOS |
| 8408-8442 | IsNextMeleeSwingSpell, IsIgnoringCooldowns, IsAutoActionResetSpell, IsNeedSendToClient | predicates |
| 8444-8459 | HaveTargetsForEffect | any target for an effect |
| 8461-8467 | GetUnitCasterForEffectHandlers | caster or original caster |
| 8469-8564 | SpellEvent ctor/dtor/Execute/Abort/IsDeletable | driver (1.6) |
| 8566-8572 | ReflectEvent::Execute | reflect proc |
| 8574-8580 | IsValidDeadOrAliveTarget | alive/dead requirement |
| 8582-8658 | HandleLaunchPhase | LAUNCH effects, per-target launch |
| 8660-8726 | DoAllEffectOnLaunchTarget | damage computation, AoE reduction, crit roll |
| 8728-8801 | CanOpenLock | lock requirements |
| 8803-8841 | SetSpellValue | per-cast overrides |
| 8843-8874 | PrepareTargetProcessing, FinishTargetProcessing, InitEffectExecuteData, CheckEffectExecuteData | execute-log bracket |
| 8876-9112 | LoadScripts, CallScript* (13), CheckScriptEffectImplicitTargets | script binding and calls |
| 9114-9128 | CanExecuteTriggersOnHit | whether on-hit triggers may run |
| 9130-9204 | PrepareTriggersExecutedOnHit | pre-cast spell, add-target-trigger list |
| 9207-9295 | GCDLimits, HasGlobalCooldown, TriggerGlobalCooldown, CancelGlobalCooldown | GCD (4.5) |
| 9297-9319 | OnSpellLaunch | slow-open lock visual |
| 9321-9326 | TriggeredByAuraSpellData::Init | copy triggering aura data |
| 9328-9335 | GetDebugInfo | debug string |
| 9337-9555 | Acore target-check functors | 1.8 |
