# Reference part 1: spell definition

The reference is AzerothCore at `30a36ec4d`, `C:\Users\Apo\Documents\GitHub\WowWarband\src\server\`. All
`file:line` references are relative to that folder's `game/Spells/` (SpellInfo.h, SpellInfo.cpp,
SpellDefines.h, SpellMgr.h, SpellMgr.cpp, SpellScript.h, SpellScript.cpp) or `shared/` (SharedDefines.h,
DataStores/DBCStructure.h). The `World.cpp` load-order lines are in `game/World/World.cpp`.

This part is the static side of the model: what a spell IS - one definition per spell id, built once at
start-up from DBC data, corrected and enriched by code and tables, and then read-only. The cast
(`Spell.cpp`), the effect handlers (`SpellEffects.cpp`) and the auras (`Auras/`) are other parts; where this
part names them, it names them only.

`SpellInfoCorrections.cpp` (5,474 lines) was not read whole. What it is: one function,
`SpellMgr::LoadSpellInfoCorrections()` (SpellInfoCorrections.cpp:39), run at load right after the
SpellInfo store is built (World.cpp:413) and before ranks. Its helper `ApplySpellFix(spellIds, fix)`
(SpellInfoCorrections.cpp:24-37) looks up each listed id and applies a lambda that overwrites fields of the
const SpellInfo (attributes, durations, misc values, targets, radii, interrupt flags...); a missing id is
logged as an error. There are 735 `ApplySpellFix` occurrences. The tail of the function also patches
other DBC stores in place (VehicleSeat attachment offsets, an Achievement map id, Graveyard z, a Lock key
type). It is content: hard-coded per-id overrides of DBC data, with no rules of its own.

## 1. The nouns

### SpellInfo (SpellInfo.h:339-586) - the definition of one spell id

Built by `SpellInfo::SpellInfo(SpellEntry const*)` (SpellInfo.cpp:790-882) from one row of Spell.dbc. Fields
(SpellInfo.h:344-428 public, 572-581 private):

- `Id` - the spell id.
- `CategoryEntry` - SpellCategory.dbc row: shared-cooldown category and its flags (COOLDOWN_STARTS_ON_EVENT,
  DBCEnums.h:396).
- `Dispel` - DispelType of the spell's aura (which dispel removes it).
- `Mechanic` - Mechanics value of the whole spell; each effect may add its own.
- `Attributes`, `AttributesEx` .. `AttributesEx7` - SpellAttr0..7 bit sets (section 2).
- `AttributesCu` - SpellCustomAttributes, server-only, computed at load (SpellMgr.cpp:3166-3617).
- `Stances`, `StancesNot` - shapeshift-form masks required / forbidden (CheckShapeshift, SpellInfo.cpp:1468).
- `Targets` - SpellCastTargetFlags the DBC declares for the explicit target.
- `TargetCreatureType` - creature-type mask the target must match (CheckTargetCreatureType, :1906).
- `RequiresSpellFocus` - a spell-focus game object that must be near.
- `FacingCasterFlags` - SpellFacingFlags.
- `CasterAuraState`, `TargetAuraState`, `CasterAuraStateNot`, `TargetAuraStateNot` - AuraStateType required or
  forbidden on caster / target.
- `CasterAuraSpell`, `TargetAuraSpell`, `ExcludeCasterAuraSpell`, `ExcludeTargetAuraSpell` - an aura id that
  must be / must not be on caster / target.
- `CastTimeEntry` - SpellCastTimes.dbc row (base cast time in ms).
- `RecoveryTime` - the spell's own cooldown (ms); `CategoryRecoveryTime` - the category cooldown;
  `StartRecoveryCategory` / `StartRecoveryTime` - the global-cooldown category and length.
- `InterruptFlags` - SpellInterruptFlags (cast interruption); `AuraInterruptFlags` - SpellAuraInterruptFlags
  (what removes the applied aura); `ChannelInterruptFlags` - SpellChannelInterruptFlags.
- `ProcFlags`, `ProcChance`, `ProcCharges` - the DBC proc definition of the spell's aura (defaults for
  SpellProcEntry).
- `MaxLevel`, `BaseLevel`, `SpellLevel` - level window used by value scaling and rank choice.
- `DurationEntry` - SpellDuration.dbc row: Duration[0] base, [1] per level, [2] max; -1 is infinite.
- `PowerType` - Powers; `ManaCost`, `ManaCostPerlevel`, `ManaPerSecond`, `ManaPerSecondPerLevel`,
  `ManaCostPercentage` - cost terms; `RuneCostID` - SpellRuneCost.dbc row.
- `RangeEntry` - SpellRange.dbc row: RangeMin/RangeMax [0] hostile, [1] friendly, Flags.
- `Speed` - projectile speed (delays the hit).
- `StackAmount` - maximum stacks of the aura.
- `Totem[2]`, `Reagent[8]`, `ReagentCount[8]`, `TotemCategory[2]` - consumed and required items.
- `EquippedItemClass`, `EquippedItemSubClassMask`, `EquippedItemInventoryTypeMask` - required equipped item.
- `SpellVisual[2]`, `SpellIconID`, `ActiveIconID`, `SpellPriority` - presentation; `SpellName[16]`,
  `Rank[16]` - texts.
- `MaxTargetLevel` - highest target level affected; `MaxAffectedTargets` - target count cap for area
  selection.
- `SpellFamilyName` - SpellFamilyNames; `SpellFamilyFlags` - flag96, with the family the address that
  modifiers and procs match against (IsAffected, SpellInfo.cpp:1338).
- `DmgClass` - SpellDmgClass; `PreventionType` - SpellPreventionType.
- `AreaGroupId` - AreaGroup.dbc row restricting where the spell works (CheckLocation, :1523).
- `SchoolMask` - SpellSchoolMask.
- `Effects[MAX_SPELL_EFFECTS]` - three SpellEffectInfo (MAX_SPELL_EFFECTS = 3, DBCStructure.h:1673).
- `ExplicitTargetMask` - SpellCastTargetFlags the cast must carry, computed by
  `_InitializeExplicitTargetMask` (SpellInfo.cpp:3029-3055).
- `ChainEntry` - SpellChainNode of the rank chain (first, prev, next, last, rank).
- private: `_auraState` (AuraStateType the aura raises, LoadAuraState), `_spellSpecific` (SpellSpecificType,
  LoadSpellSpecific), `_isStackableWithRanks`, `_isSpellValid`, `_isCritCapable`, `_requireCooldownInfo`,
  `JumpDistance` (from spell_jump_distance), `_diminishInfoNonTriggered` / `_diminishInfoTriggered`
  (SpellInfo.h:578-579), `_immunityInfo[MAX_SPELL_EFFECTS]` (SpellInfo.h:581).

### SpellEffectInfo (SpellInfo.h:269-337) - one of the three effects

Fields (SpellInfo.h:273-294), built by the constructor at SpellInfo.cpp:326-351:

- `_spellInfo`, `EffectIndex` - owner and slot 0..2.
- `Effect` - SpellEffects value (what the effect does).
- `ApplyAuraName` - AuraType when the effect applies an aura (AuraType values are outside this part).
- `Amplitude` - period of a periodic aura in ms.
- `DieSides` - random spread added to the base value.
- `RealPointsPerLevel` - value growth per caster level.
- `BasePoints` - the base value (EffectBasePoints of the DBC row).
- `PointsPerComboPoint` - value added per combo point.
- `ValueMultiplier`, `DamageMultiplier` - DBC multipliers (EffectValueMultiplier, EffectDamageMultiplier).
- `BonusMultiplier` - spell-power coefficient from DBC.
- `MiscValue`, `MiscValueB` - effect-specific parameters (school mask, stat, mechanic, spell mod op, etc.).
- `Mechanic` - Mechanics value of this effect.
- `TargetA`, `TargetB` - SpellImplicitTargetInfo (the implicit target types).
- `RadiusEntry` - SpellRadius.dbc row (min, per level, max).
- `ChainTarget` - number of chain jumps.
- `ItemType` - item created or affected.
- `TriggerSpell` - spell id this effect triggers.
- `SpellClassMask` - flag96 of the spells this effect (a modifier or proc aura) affects, matched with the
  owner's family.
- `ImplicitTargetConditions` - condition list from the conditions table, filtering selected targets.
- `_data` (static, SpellInfo.h:335; table SpellInfo.cpp:620-788) - per effect type: implicit target type and
  used target object type.

### SpellImplicitTargetInfo (SpellInfo.h:237-267)

Wraps one `Targets` value `_target`. Its static `_data[TOTAL_SPELL_TARGETS]` (SpellInfo.cpp:211-324)
gives per target: object type, reference type, selection category, check type, direction. Accessors at
SpellInfo.cpp:60-125 (IsArea, GetSelectionCategory, GetReferenceType, GetObjectType, GetCheckType,
GetDirectionType, CalcDirectionAngle, GetExplicitTargetMask).

### SpellDiminishInfo (SpellInfo.h:217-223)

`DiminishGroup` (DiminishingGroup), `DiminishReturnType` (DiminishingReturnsType), `DiminishMaxLevel`
(DiminishingLevels, default DIMINISHING_LEVEL_IMMUNE = 3), `DiminishDurationLimit` (ms). Held twice per
spell: for a non-triggered and a triggered cast.

### ImmunityInfo (SpellInfo.h:225-235)

What one effect of a spell makes its target immune to: `SchoolImmuneMask`, `ApplyHarmfulAuraImmuneMask`,
`MechanicImmuneMask` (uint64), `DispelImmuneMask`, `DamageSchoolMask`, `AuraTypeImmune` (set of AuraType),
`SpellEffectImmune` (set of SpellEffects). Filled by `_LoadImmunityInfo` (SpellInfo.cpp:2256-2513).

### CustomSpellValues, CastSpellTargetArg, CastSpellExtraArgs (SpellDefines.h:172-240)

The per-cast inputs that are not the definition: `CustomSpellValues` is a list of (SpellValueMod, int32)
overrides. `CastSpellExtraArgs` holds `TriggerFlags` (TriggerCastFlags), `CastItem`, `TriggeringAura`,
`OriginalCaster`, `SpellValueOverrides`. `CastSpellExtraArgs(bool triggered)` maps true to
TRIGGERED_FULL_MASK (SpellDefines.h:210-211).

### SpellMgr side tables (SpellMgr.h)

- `SpellProcEntry` (SpellMgr.h:285-300) - the proc definition of one aura. Each nonzero filter narrows the
  events: `SchoolMask` (school of the triggering spell), `SpellFamilyName` and `SpellFamilyMask` (flag96, its
  family address), `ProcFlags` (overrides the DBC ProcFlags), `SpellTypeMask` (damage / heal / neither),
  `SpellPhaseMask` (cast / hit / finish), `HitMask` (hit result); `AttributesMask` (ProcAttributes);
  `DisableEffectsMask` (effects that do not proc); `ProcsPerMinute` (chance = value * caster weapon speed / 60,
  used instead of Chance when set); `Chance` (overrides DBC ProcChance); `Cooldown` (internal proc cooldown,
  applied to the aura); `Charges` (overrides DBC ProcCharges; 0 is infinite).
- `SpellEnchantProcEntry` (SpellMgr.h:310-316) - weapon-enchant proc: `customChance`, `PPMChance`,
  `procEx` (ProcFlagsExLegacy), `attributeMask`.
- `SpellBonusEntry` (SpellMgr.h:320-326) - spell-power coefficients overriding DBC: `direct_damage`,
  `dot_damage`, `ap_bonus`, `ap_dot_bonus`.
- `SpellThreatEntry` (SpellMgr.h:374-379) - `flatMod` (flat threat, default 0), `pctMod` (multiplier,
  default 1.0), `apPctMod` (share of attack power added as threat, default 0).
- `SpellTargetPosition` (SpellMgr.h:385-392) - map, x, y, z, orientation; keyed by (spell, effect index)
  (SpellMgr.h:394).
- `SpellCone` (SpellMgr.h:396-399) - `cone_degrees` per spell.
- `SpellArea` (SpellMgr.h:523-539) - a spell auto-applied or allowed in an area: `areaId` (0 = anywhere),
  `questStart`/`questStartStatus`, `questEnd`/`questEndStatus`, `auraSpell` (positive = must have, negative =
  must not have), `raceMask`, `gender`, `autocast` (true = applied on entering, false = only allowed to cast);
  `IsFitToRequirements` (SpellMgr.cpp:1062).
- `SpellChainNode` (SpellMgr.h:550-557) - `prev`, `next`, `first`, `last`, `rank`.
- `CreatureImmunities` (SpellMgr.h:570-579) - an immunity set for creatures: `School`, `DispelType`,
  `Mechanic` bitsets, `Effect` and `Aura` lists, `ImmuneAoE`, `ImmuneChain`.
- `SpellLearnSkillNode` (SpellMgr.h:582-588: skill, step, value, maxvalue), `PetAura` (SpellMgr.h:466-512),
  `PetDefaultSpellsEntry` (SpellMgr.h:600-604) - learning and pet relations.
- `SpellCooldownOverride` (SpellMgr.h:615-621) - replacement `RecoveryTime`, `CategoryRecoveryTime`,
  `StartRecoveryTime`, `StartRecoveryCategory`.
- the group and stack maps: `SpellSpellGroupMap`, `SpellGroupSpellMap`, `SpellGroupStackMap`,
  `SameEffectStackMap` (SpellMgr.h:814-844).
- `class SpellMgr` (SpellMgr.h:648-847) - the singleton store: `mSpellInfoMap` (one SpellInfo* per id), every
  table map above, accessors, and the loaders (SpellMgr.h:781-811).

### The script objects (SpellScript.h)

- `_SpellScript` (SpellScript.h:55-155) - base: `m_currentScriptState`, `m_scriptName`, `m_scriptSpellId`;
  `Register`, `Validate`, `Load`, `Unload`; the effect-hook bases `EffectHook` (effect-index mask),
  `EffectNameCheck`, `EffectAuraNameCheck`.
- `SpellScript` (SpellScript.h:181-516) - hooks on a cast (`HookList`s at :319-363) and accessors into the
  running Spell (caster, targets, hit damage/heal, prevent effect).
- `AuraScript` (SpellScript.h:518-966) - hooks on an aura (`HookList`s at :733-868) and accessors into the
  running Aura (duration, charges, stacks, passive, death persistence, :873-949).

## 2. The enumerations

Every enum of this part that names a kind of mechanic, with every value. The value lists below were taken
mechanically from the headers (name, value, line, and the header's own comment where it has one), so they
are complete; the paragraph before each list says what the code does with the enum. Value counts include
closing `MAX_`/`TOTAL_` sentinels and the named masks inside an enum body, which are listed with the values.
A mask whose expression spans several lines is shown with its first line and marked; the full expression
is at the cited line.

Not in this part, and therefore not listed: `AuraType` (SpellAuraDefines.h), `AuraRemoveMode`, `UnitMods`,
`SpellModType` (Player.h:92, FLAT / PCT) and `DiminishingLevels` (Unit.h:270: LEVEL_1 = 0, LEVEL_2 = 1,
LEVEL_3 = 2, LEVEL_IMMUNE = 3, LEVEL_4 = 3, LEVEL_TAUNT_IMMUNE = 4 - given here because SpellDiminishInfo
holds one).

### SpellEffIndex

SharedDefines.h:29, 3 values. Index of one of the three effect slots of a spell. Scripts also use EFFECT_FIRST_FOUND = 254 and EFFECT_ALL = 255 (SharedDefines.h:37-38).

- `EFFECT_0` = 0 (SharedDefines.h:31)
- `EFFECT_1` = 1 (SharedDefines.h:32)
- `EFFECT_2` = 2 (SharedDefines.h:33)

### Stats

SharedDefines.h:244, 5 values. The five primary stats; MAX_STATS = 5 (SharedDefines.h:253).

- `STAT_STRENGTH` = 0 (SharedDefines.h:246)
- `STAT_AGILITY` = 1 (SharedDefines.h:247)
- `STAT_STAMINA` = 2 (SharedDefines.h:248)
- `STAT_INTELLECT` = 3 (SharedDefines.h:249)
- `STAT_SPIRIT` = 4 (SharedDefines.h:250)

### Powers

SharedDefines.h:255, 10 values. The resource pools a spell can cost. SpellInfo::CalcPowerCost (SpellInfo.cpp:2829-2920) treats POWER_HEALTH as a cost paid from health; rune and runic power percentage costs are logged as not implemented (SpellInfo.cpp:2869-2872).

- `POWER_MANA` = 0 (SharedDefines.h:257)
- `POWER_RAGE` = 1 (SharedDefines.h:258)
- `POWER_FOCUS` = 2 (SharedDefines.h:259)
- `POWER_ENERGY` = 3 (SharedDefines.h:260)
- `POWER_HAPPINESS` = 4 (SharedDefines.h:261)
- `POWER_RUNE` = 5 (SharedDefines.h:262)
- `POWER_RUNIC_POWER` = 6 (SharedDefines.h:263)
- `MAX_POWERS` = 7 (SharedDefines.h:264)
- `POWER_ALL` = 127 (SharedDefines.h:265) - default for class?
- `POWER_HEALTH` = 0xFFFFFFFE (SharedDefines.h:266) - (-2 as signed value)

### SpellSchools

SharedDefines.h:269, 7 values. MAX_SPELL_SCHOOL = 7 (SharedDefines.h:280). The first school of the cast school mask picks the per-school slot of the caster power-cost modifier fields (SpellInfo.cpp:2878-2880, 2916).

- `SPELL_SCHOOL_NORMAL` = 0 (SharedDefines.h:271)
- `SPELL_SCHOOL_HOLY` = 1 (SharedDefines.h:272)
- `SPELL_SCHOOL_FIRE` = 2 (SharedDefines.h:273)
- `SPELL_SCHOOL_NATURE` = 3 (SharedDefines.h:274)
- `SPELL_SCHOOL_FROST` = 4 (SharedDefines.h:275)
- `SPELL_SCHOOL_SHADOW` = 5 (SharedDefines.h:276)
- `SPELL_SCHOOL_ARCANE` = 6 (SharedDefines.h:277)

### SpellSchoolMask

SharedDefines.h:282, 11 values. Bit per school plus three unions. GetFirstSchoolInMask (SharedDefines.h:306-313) returns the lowest set school.

- `SPELL_SCHOOL_MASK_NONE` = 0x00 (SharedDefines.h:284) - not exist
- `SPELL_SCHOOL_MASK_NORMAL` = (1 << SPELL_SCHOOL_NORMAL) (SharedDefines.h:285) - PHYSICAL (Armor)
- `SPELL_SCHOOL_MASK_HOLY` = (1 << SPELL_SCHOOL_HOLY) (SharedDefines.h:286)
- `SPELL_SCHOOL_MASK_FIRE` = (1 << SPELL_SCHOOL_FIRE) (SharedDefines.h:287)
- `SPELL_SCHOOL_MASK_NATURE` = (1 << SPELL_SCHOOL_NATURE) (SharedDefines.h:288)
- `SPELL_SCHOOL_MASK_FROST` = (1 << SPELL_SCHOOL_FROST) (SharedDefines.h:289)
- `SPELL_SCHOOL_MASK_SHADOW` = (1 << SPELL_SCHOOL_SHADOW) (SharedDefines.h:290)
- `SPELL_SCHOOL_MASK_ARCANE` = (1 << SPELL_SCHOOL_ARCANE) (SharedDefines.h:291)
- `SPELL_SCHOOL_MASK_SPELL` = (SPELL_SCHOOL_MASK_FIRE [union; full expression at the cited line] (SharedDefines.h:296)
- `SPELL_SCHOOL_MASK_MAGIC` = (SPELL_SCHOOL_MASK_HOLY | SPELL_SCHOOL_MASK_SPELL) [union; full expression at the cited line] (SharedDefines.h:300)
- `SPELL_SCHOOL_MASK_ALL` = (SPELL_SCHOOL_MASK_NORMAL | SPELL_SCHOOL_MASK_MAGIC) [union; full expression at the cited line] (SharedDefines.h:303)

### SpellAttr0 (SpellInfo::Attributes)

SharedDefines.h:368, 32 values. Bit flags from the DBC column Attributes. The text after the value is the EnumUtils TITLE/DESCRIPTION comment of the header; in several rows that text predates the rename of the identifier and describes something else (for example 0x00002000 ALLOW_ITEM_SPELL_IN_PVP is titled Only usable during nighttime). Both are reproduced as written.

- `SPELL_ATTR0_PROC_FAILURE_BURNS_CHARGE` = 0x00000001 (SharedDefines.h:370) - Proc Failure Burns Charge
- `SPELL_ATTR0_USES_RANGED_SLOT` = 0x00000002 (SharedDefines.h:371) - Treat as ranged attack - Use ammo, ranged attack range modifiers, ranged haste, etc.
- `SPELL_ATTR0_ON_NEXT_SWING_NO_DAMAGE` = 0x00000004 (SharedDefines.h:372) - On next melee (type 1) - Both "on next swing" attributes have identical handling in server & client
- `SPELL_ATTR0_DO_NOT_LOG_IMMUNE_MISSES` = 0x00000008 (SharedDefines.h:373) - Replenishment (client only)
- `SPELL_ATTR0_IS_ABILITY` = 0x00000010 (SharedDefines.h:374) - Treat as ability - Cannot be reflected, not affected by cast speed modifiers, etc.
- `SPELL_ATTR0_IS_TRADESKILL` = 0x00000020 (SharedDefines.h:375) - Trade skill recipe - Displayed in recipe list, not affected by cast speed modifiers
- `SPELL_ATTR0_PASSIVE` = 0x00000040 (SharedDefines.h:376) - Passive spell - Spell is automatically cast on self by core
- `SPELL_ATTR0_DO_NOT_DISPLAY` = 0x00000080 (SharedDefines.h:377) - Hidden in UI (client only) - Not visible in spellbook or aura bar (Spellbook, Aura Icon, Combat Log)
- `SPELL_ATTR0_DO_NOT_LOG` = 0x00000100 (SharedDefines.h:378) - Hidden in combat log (client only) - Spell will not appear in combat logs
- `SPELL_ATTR0_HELD_ITEM_ONLY` = 0x00000200 (SharedDefines.h:379) - Auto-target mainhand item (client only) - Client will automatically select main-hand item as cast target
- `SPELL_ATTR0_ON_NEXT_SWING` = 0x00000400 (SharedDefines.h:380) - On next melee (type 2) - Both "on next swing" attributes have identical handling in server & client
- `SPELL_ATTR0_WEARER_CASTS_PROC_TRIGGER` = 0x00000800 (SharedDefines.h:381) - Unknown attribute 11@Attr0
- `SPELL_ATTR0_SERVER_ONLY` = 0x00001000 (SharedDefines.h:382) - Unused attribute 12@Attr0 - not set in 3.3.5a
- `SPELL_ATTR0_ALLOW_ITEM_SPELL_IN_PVP` = 0x00002000 (SharedDefines.h:383) - Only usable during nighttime
- `SPELL_ATTR0_ONLY_INDOORS` = 0x00004000 (SharedDefines.h:384) - Only usable indoors
- `SPELL_ATTR0_ONLY_OUTDOORS` = 0x00008000 (SharedDefines.h:385) - Only usable outdoors
- `SPELL_ATTR0_NOT_SHAPESHIFTED` = 0x00010000 (SharedDefines.h:386) - Not usable while shapeshifted
- `SPELL_ATTR0_ONLY_STEALTHED` = 0x00020000 (SharedDefines.h:387) - Only usable in stealth
- `SPELL_ATTR0_DO_NOT_SHEATH` = 0x00040000 (SharedDefines.h:388) - Don't shealthe weapons (client only)
- `SPELL_ATTR0_SCALES_WITH_CREATURE_LEVEL` = 0x00080000 (SharedDefines.h:389) - Scale with caster level - For non-player casts, scale impact and power cost with caster's level
- `SPELL_ATTR0_CANCELS_AUTO_ATTACK_COMBAT` = 0x00100000 (SharedDefines.h:390) - Stop attacking after cast - After casting this, the current auto-attack will be interrupted
- `SPELL_ATTR0_NO_ACTIVE_DEFENSE` = 0x00200000 (SharedDefines.h:391) - Prevent physical avoidance - Spell cannot be dodged, parried or blocked
- `SPELL_ATTR0_TRACK_TARGET_IN_CAST_PLAYER_ONLY` = 0x00400000 (SharedDefines.h:392) - Automatically face target during cast (client only)
- `SPELL_ATTR0_ALLOW_CAST_WHILE_DEAD` = 0x00800000 (SharedDefines.h:393) - Can be cast while dead - Spells without this flag cannot be cast by dead units in non-triggered contexts
- `SPELL_ATTR0_ALLOW_WHILE_MOUNTED` = 0x01000000 (SharedDefines.h:394) - Can be cast while mounted
- `SPELL_ATTR0_COOLDOWN_ON_EVENT` = 0x02000000 (SharedDefines.h:395) - Cooldown starts on expiry - Spell is unusable while already active, and cooldown does not begin until the effects have worn off
- `SPELL_ATTR0_AURA_IS_DEBUFF` = 0x04000000 (SharedDefines.h:396) - Is negative spell - Forces the spell to be treated as a negative spell
- `SPELL_ATTR0_ALLOW_WHILE_SITTING` = 0x08000000 (SharedDefines.h:397) - Can be cast while sitting
- `SPELL_ATTR0_NOT_IN_COMBAT_ONLY_PEACEFUL` = 0x10000000 (SharedDefines.h:398) - Cannot be used in combat
- `SPELL_ATTR0_NO_IMMUNITIES` = 0x20000000 (SharedDefines.h:399) - Pierce invulnerability - Allows spell to pierce invulnerability, unless the invulnerability spell also has this attribute
- `SPELL_ATTR0_HEARTBEAT_RESIST` = 0x40000000 (SharedDefines.h:400) - Periodic resistance checks - Periodically re-rolls against resistance to potentially expire aura early
- `SPELL_ATTR0_NO_AURA_CANCEL` = 0x80000000 (SharedDefines.h:401) - Aura cannot be cancelled - Prevents the player from voluntarily canceling a positive aura

### SpellAttr1 (SpellInfo::AttributesEx)

SharedDefines.h:405, 32 values. Same conventions as SpellAttr0.

- `SPELL_ATTR1_DISMISS_PET_FIRST` = 0x00000001 (SharedDefines.h:407) - Dismiss Pet on cast - Without this attribute, summoning spells will fail if caster already has a pet
- `SPELL_ATTR1_USE_ALL_MANA` = 0x00000002 (SharedDefines.h:408) - Drain all power - Ignores listed power cost and drains entire pool instead
- `SPELL_ATTR1_IS_CHANNELED` = 0x00000004 (SharedDefines.h:409) - Channeled (type 1) - Both "channeled" attributes have identical handling in server & client
- `SPELL_ATTR1_NO_REDIRECTION` = 0x00000008 (SharedDefines.h:410) - Ignore redirection effects - Spell will not be attracted by SPELL_MAGNET auras (Grounding Totem)
- `SPELL_ATTR1_NO_SKILL_INCREASE` = 0x00000010 (SharedDefines.h:411) - Unknown attribute 4@Attr1 - stealth and whirlwind
- `SPELL_ATTR1_ALLOW_WHILE_STEALTHED` = 0x00000020 (SharedDefines.h:412) - Does not break stealth
- `SPELL_ATTR1_IS_SELF_CHANNELED` = 0x00000040 (SharedDefines.h:413) - Channeled (type 2) - Both "channeled" attributes have identical handling in server & client
- `SPELL_ATTR1_NO_REFLECTION` = 0x00000080 (SharedDefines.h:414) - Ignore reflection effects - Spell will pierce through Spell Reflection and similar
- `SPELL_ATTR1_ONLY_PEACEFUL_TARGETS` = 0x00000100 (SharedDefines.h:415) - Target cannot be in combat
- `SPELL_ATTR1_INITIATE_COMBAT` = 0x00000200 (SharedDefines.h:416) - Enables Auto-Attack (client only) - Caster will begin auto-attacking the target on cast
- `SPELL_ATTR1_NO_THREAT` = 0x00000400 (SharedDefines.h:417) - Does not generate threat - Also does not cause target to engage
- `SPELL_ATTR1_AURA_UNIQUE` = 0x00000800 (SharedDefines.h:418) - Aura will not refresh its duration when recast
- `SPELL_ATTR1_FAILURE_BREAKS_STEALTH` = 0x00001000 (SharedDefines.h:419) - Pickpocket (client only)
- `SPELL_ATTR1_TOGGLE_FAR_SIGHT` = 0x00002000 (SharedDefines.h:420) - Farsight aura (client only)
- `SPELL_ATTR1_TRACK_TARGET_IN_CHANNEL` = 0x00004000 (SharedDefines.h:421) - Track target while channeling - While channeling, adjust facing to face target
- `SPELL_ATTR1_IMMUNITY_PURGES_EFFECT` = 0x00008000 (SharedDefines.h:422) - Immunity cancels preapplied auras - For immunity spells, cancel all auras that this spell would make you immune to when the spell is applied
- `SPELL_ATTR1_IMMUNITY_TO_HOSTILE_AND_FRIENDLY_EFFECTS` = 0x00010000 (SharedDefines.h:423) - Immunity to Hostile & Friendly Effects - Immunity applied by this aura will also be checked for friendly spells (school immunity only) - used by Cyclone for example to cause friendly spells and healing over time to be immune
- `SPELL_ATTR1_NO_AUTOCAST_AI` = 0x00020000 (SharedDefines.h:424) - Cannot be autocast by pet - (AI)
- `SPELL_ATTR1_PREVENTS_ANIM` = 0x00040000 (SharedDefines.h:425) - NYI, auras apply UNIT_FLAG_PREVENT_EMOTES_FROM_CHAT_TEXT
- `SPELL_ATTR1_EXCLUDE_CASTER` = 0x00080000 (SharedDefines.h:426) - Cannot be self-cast
- `SPELL_ATTR1_FINISHING_MOVE_DAMAGE` = 0x00100000 (SharedDefines.h:427) - Requires combo points (type 1)
- `SPELL_ATTR1_THREAT_ONLY_ON_MISS` = 0x00200000 (SharedDefines.h:428) - Unknown attribute 21@Attr1
- `SPELL_ATTR1_FINISHING_MOVE_DURATION` = 0x00400000 (SharedDefines.h:429) - Requires combo points (type 2)
- `SPELL_ATTR1_IGNORE_OWNERS_DEATH` = 0x00800000 (SharedDefines.h:430) - Unknwon attribute 23@Attr1
- `SPELL_ATTR1_SPECIAL_SKILLUP` = 0x01000000 (SharedDefines.h:431) - Fishing (client only)
- `SPELL_ATTR1_AURA_STAYS_AFTER_COMBAT` = 0x02000000 (SharedDefines.h:432) - Aura stays after combat - Aura will not be removed when the unit leaves combat
- `SPELL_ATTR1_REQUIRE_ALL_TARGETS` = 0x04000000 (SharedDefines.h:433) - Unknown attribute 26@Attr1 - Related to [target=focus] and [target=mouseover] macros?
- `SPELL_ATTR1_DISCOUNT_POWER_ON_MISS` = 0x08000000 (SharedDefines.h:434) - Unknown attribute 27@Attr1 - Melee spell?
- `SPELL_ATTR1_NO_AURA_ICON` = 0x10000000 (SharedDefines.h:435) - Hide in aura bar (client only)
- `SPELL_ATTR1_NAME_IN_CHANNEL_BAR` = 0x20000000 (SharedDefines.h:436) - Show spell name during channel (client only)
- `SPELL_ATTR1_COMBO_ON_BLOCK` = 0x40000000 (SharedDefines.h:437) - Enable at dodge - (Mainline: Dispel All Stacks)
- `SPELL_ATTR1_CAST_WHEN_LEARNED` = 0x80000000 (SharedDefines.h:438) - Unknown attribute 31@Attr1

### SpellAttr2 (SpellInfo::AttributesEx2)

SharedDefines.h:442, 32 values. Same conventions as SpellAttr0.

- `SPELL_ATTR2_ALLOW_DEAD_TARGET` = 0x00000001 (SharedDefines.h:444) - Can target dead players or corpses
- `SPELL_ATTR2_NO_SHAPESHIFT_UI` = 0x00000002 (SharedDefines.h:445) - Unknown attribute 1@Attr2 - vanish, shadowform, Ghost Wolf and other
- `SPELL_ATTR2_IGNORE_LINE_OF_SIGHT` = 0x00000004 (SharedDefines.h:446) - Ignore Line of Sight
- `SPELL_ATTR2_ALLOW_LOW_LEVEL_BUFF` = 0x00000008 (SharedDefines.h:447) - Ignore aura scaling
- `SPELL_ATTR2_USE_SHAPESHIFT_BAR` = 0x00000010 (SharedDefines.h:448) - Show in stance bar (client only)
- `SPELL_ATTR2_AUTO_REPEAT` = 0x00000020 (SharedDefines.h:449) - Ranged auto-attack spell
- `SPELL_ATTR2_CANNOT_CAST_ON_TAPPED` = 0x00000040 (SharedDefines.h:450) - Cannot target others' tapped units - Can only target untapped units, or those tapped by caster
- `SPELL_ATTR2_DO_NOT_REPORT_SPELL_FAILURE` = 0x00000080 (SharedDefines.h:451) - Unknown attribute 7@Attr2
- `SPELL_ATTR2_INCLUDE_IN_ADVANCED_COMBAT_LOG` = 0x00000100 (SharedDefines.h:452) - Unused attribute 8@Attr2 - not set in 3.3.5a
- `SPELL_ATTR2_ALWAYS_CAST_AS_UNIT` = 0x00000200 (SharedDefines.h:453) - Unknown attribute 9@Attr2
- `SPELL_ATTR2_SPECIAL_TAMING_FLAG` = 0x00000400 (SharedDefines.h:454) - Unknown attribute 10@Attr2 - Related to taming?
- `SPELL_ATTR2_NO_TARGET_PER_SECOND_COST` = 0x00000800 (SharedDefines.h:455) - Health Funnel
- `SPELL_ATTR2_CHAIN_FROM_CASTER` = 0x00001000 (SharedDefines.h:456) - Chain from caster - Cleave, Heart Strike, Maul, Sunder Armor, Swipe
- `SPELL_ATTR2_ENCHANT_OWN_ITEM_ONLY` = 0x00002000 (SharedDefines.h:457) - Enchant persists when entering arena
- `SPELL_ATTR2_ALLOW_WHILE_INVISIBLE` = 0x00004000 (SharedDefines.h:458) - Unknown attribute 14@Attr2
- `SPELL_ATTR2_DO_NOT_CONSUME_IF_GAINED_DURING_CAST` = 0x00008000 (SharedDefines.h:459) - Unused attribute 15@Attr2 - not set in 3.3.5a
- `SPELL_ATTR2_NO_ACTIVE_PETS` = 0x00010000 (SharedDefines.h:460) - Tame Beast
- `SPELL_ATTR2_DO_NOT_RESET_COMBAT_TIMERS` = 0x00020000 (SharedDefines.h:461) - Don't reset swing timer - Does not reset melee/ranged autoattack timer on cast
- `SPELL_ATTR2_NO_JUMP_WHILE_CAST_PENDING` = 0x00040000 (SharedDefines.h:462) - Requires dead pet
- `SPELL_ATTR2_ALLOW_WHILE_NOT_SHAPESHIFTED` = 0x00080000 (SharedDefines.h:463) - Also allow outside shapeshift (caster form) - Even if Stances are nonzero, allow spell to be cast outside of shapeshift (though not in a different shapeshift)
- `SPELL_ATTR2_INITIATE_COMBAT_POST_CAST` = 0x00100000 (SharedDefines.h:464) - (Enables Auto-Attack)
- `SPELL_ATTR2_FAIL_ON_ALL_TARGETS_IMMUNE` = 0x00200000 (SharedDefines.h:465) - Damage reduction ability - Causes BG flags to be dropped if combined with ATTR1_DISPEL_AURAS_ON_IMMUNITY
- `SPELL_ATTR2_NO_INITIAL_THREAD` = 0x00400000 (SharedDefines.h:466) - Unknown attribute 22@Attr2 - Ambush, Backstab, Cheap Shot, Death Grip, Garrote, Judgements, Mutilate, Pounce, Ravage, Shiv, Shred
- `SPELL_ATTR2_PROC_COOLDOWN_ON_FAILURE` = 0x00800000 (SharedDefines.h:467) - Proc Cooldown On Failure
- `SPELL_ATTR2_ITEM_CAST_WITH_OWNER_SKILL` = 0x01000000 (SharedDefines.h:468) - Unknown attribute 24@Attr2
- `SPELL_ATTR2_DONT_BLOCK_MANA_REGEN` = 0x02000000 (SharedDefines.h:469) - Unknown attribute 25@Attr2
- `SPELL_ATTR2_NO_SCHOOL_IMMUNITIES` = 0x04000000 (SharedDefines.h:470) - Pierce aura application immunities - Allow aura to be applied despite target being immune to new aura applications
- `SPELL_ATTR2_IGNORE_WEAPONSKILL` = 0x08000000 (SharedDefines.h:471) - Unknown attribute 27@Attr2
- `SPELL_ATTR2_NOT_AN_ACTION` = 0x10000000 (SharedDefines.h:472) - Unknown attribute 28@Attr2
- `SPELL_ATTR2_CANT_CRIT` = 0x20000000 (SharedDefines.h:473) - Cannot critically strike
- `SPELL_ATTR2_ACTIVE_THREAT` = 0x40000000 (SharedDefines.h:474) - Allow triggered spell to trigger (type 1) - Without this attribute, any triggered spell will be unable to trigger other auras' procs
- `SPELL_ATTR2_RETAIN_ITEM_CAST` = 0x80000000 (SharedDefines.h:475) - Food buff (client only)

### SpellAttr3 (SpellInfo::AttributesEx3)

SharedDefines.h:479, 32 values. Same conventions as SpellAttr0.

- `SPELL_ATTR3_PVP_ENABLING` = 0x00000001 (SharedDefines.h:481) - Unknown attribute 0@Attr3
- `SPELL_ATTR3_NO_PROC_EQUIP_REQUIREMENT` = 0x00000002 (SharedDefines.h:482) - 1 Ignores subclass mask check when checking proc
- `SPELL_ATTR3_NO_CASTING_BAR_TEXT` = 0x00000004 (SharedDefines.h:483) - Unknown attribute 2@Attr3
- `SPELL_ATTR3_COMPLETELY_BLOCKED` = 0x00000008 (SharedDefines.h:484) - Blockable spell
- `SPELL_ATTR3_NO_RES_TIMER` = 0x00000010 (SharedDefines.h:485) - Ignore resurrection timer
- `SPELL_ATTR3_NO_DURABILITY_LOSS` = 0x00000020 (SharedDefines.h:486) - Unknown attribute 5@Attr3
- `SPELL_ATTR3_NO_AVOIDANCE` = 0x00000040 (SharedDefines.h:487) - Unknown attribute 6@Attr3
- `SPELL_ATTR3_DOT_STACKING_RULE` = 0x00000080 (SharedDefines.h:488) - Stack separately for each caster
- `SPELL_ATTR3_ONLY_ON_PLAYER` = 0x00000100 (SharedDefines.h:489) - Can only target players
- `SPELL_ATTR3_NOT_A_PROC` = 0x00000200 (SharedDefines.h:490) - Allow triggered spell to trigger (type 2) - Without this attribute, any triggered spell will be unable to trigger other auras' procs
- `SPELL_ATTR3_REQUIRES_MAIN_HAND_WEAPON` = 0x00000400 (SharedDefines.h:491) - Require main hand weapon
- `SPELL_ATTR3_ONLY_BATTLEGROUNDS` = 0x00000800 (SharedDefines.h:492) - Can only be cast in battleground
- `SPELL_ATTR3_ONLY_ON_GHOSTS` = 0x00001000 (SharedDefines.h:493) - Can only target ghost players
- `SPELL_ATTR3_HIDE_CHANNEL_BAR` = 0x00002000 (SharedDefines.h:494) - Do not display channel bar (client only)
- `SPELL_ATTR3_HIDE_IN_RAID_FILTER` = 0x00004000 (SharedDefines.h:495) - Honorless Target
- `SPELL_ATTR3_NORMAL_RANGED_ATTACK` = 0x00008000 (SharedDefines.h:496) - Unknown attribute 15@Attr3 - Auto Shoot, Shoot, Throw - ranged normal attack attribute?
- `SPELL_ATTR3_SUPPRESS_CASTER_PROCS` = 0x00010000 (SharedDefines.h:497) - Cannot trigger procs
- `SPELL_ATTR3_SUPPRESS_TARGET_PROCS` = 0x00020000 (SharedDefines.h:498) - No initial aggro
- `SPELL_ATTR3_ALWAYS_HIT` = 0x00040000 (SharedDefines.h:499) - Ignore hit result - Spell cannot miss, or be dodged/parried/blocked
- `SPELL_ATTR3_INSTANT_TARGET_PROCS` = 0x00080000 (SharedDefines.h:500) - Cannot trigger spells during aura proc
- `SPELL_ATTR3_ALLOW_AURA_WHILE_DEAD` = 0x00100000 (SharedDefines.h:501) - Persists through death
- `SPELL_ATTR3_ONLY_PROC_OUTDOORS` = 0x00200000 (SharedDefines.h:502) - Unused attribute 21@Attr3 - Not set in 3.3.5a
- `SPELL_ATTR3_CASTING_CANCELS_AUTOREPEAT` = 0x00400000 (SharedDefines.h:503) - Unused attribute 22@Attr3 - Not set in 3.3.5a
- `SPELL_ATTR3_NO_DAMAGE_HISTORY` = 0x00800000 (SharedDefines.h:504) - Unknown attribute 23@Attr3
- `SPELL_ATTR3_REQUIRES_OFF_HAND_WEAPON` = 0x01000000 (SharedDefines.h:505) - Requires offhand weapon
- `SPELL_ATTR3_TREAT_AS_PERIODIC` = 0x02000000 (SharedDefines.h:506) - Treat as periodic effect
- `SPELL_ATTR3_CAN_PROC_FROM_PROCS` = 0x04000000 (SharedDefines.h:507) - Can trigger from triggered spells
- `SPELL_ATTR3_ONLY_PROC_ON_CASTER` = 0x08000000 (SharedDefines.h:508) - Drain Soul
- `SPELL_ATTR3_IGNORE_CASTER_AND_TARGET_RESTRICTIONS` = 0x10000000 (SharedDefines.h:509) - Unknown attribute 28@Attr3
- `SPELL_ATTR3_IGNORE_CASTER_MODIFIERS` = 0x20000000 (SharedDefines.h:510) - Damage dealt is unaffected by modifiers
- `SPELL_ATTR3_DO_NOT_DISPLAY_RANGE` = 0x40000000 (SharedDefines.h:511) - Do not show range in tooltip (client only)
- `SPELL_ATTR3_NOT_ON_AOE_IMMUNE` = 0x80000000 (SharedDefines.h:512) - Unknown attribute 31@Attr3

### SpellAttr4 (SpellInfo::AttributesEx4)

SharedDefines.h:516, 32 values. Same conventions as SpellAttr0.

- `SPELL_ATTR4_NO_CAST_LOG` = 0x00000001 (SharedDefines.h:518) - Cannot be resisted
- `SPELL_ATTR4_CLASS_TRIGGER_ONLY_ON_TARGET` = 0x00000002 (SharedDefines.h:519) - Only proc on self-cast
- `SPELL_ATTR4_AURA_EXPIRES_OFFLINE` = 0x00000004 (SharedDefines.h:520) - Buff expires while offline - Debuffs (except Resurrection Sickness) will automatically do this
- `SPELL_ATTR4_NO_HELPFUL_THREAT` = 0x00000008 (SharedDefines.h:521) - Unknown attribute 3@Attr4
- `SPELL_ATTR4_NO_HARMFUL_THREAT` = 0x00000010 (SharedDefines.h:522) - Treat as delayed spell - This will no longer cause guards to attack on use??
- `SPELL_ATTR4_ALLOW_CLIENT_TARGETING` = 0x00000020 (SharedDefines.h:523) - Unknown attribute 5@Attr4
- `SPELL_ATTR4_CANNOT_BE_STOLEN` = 0x00000040 (SharedDefines.h:524) - Aura cannot be stolen
- `SPELL_ATTR4_ALLOW_CAST_WHILE_CASTING` = 0x00000080 (SharedDefines.h:525) - Can be cast while casting - Ignores already in-progress cast and still casts
- `SPELL_ATTR4_IGNORE_DAMAGE_TAKEN_MODIFIERS` = 0x00000100 (SharedDefines.h:526) - Deals fixed damage
- `SPELL_ATTR4_COMBAT_FEEDBACK_WHEN_USABLE` = 0x00000200 (SharedDefines.h:527) - Spell is initially disabled (client only)
- `SPELL_ATTR4_WEAPON_SPEED_COST_SCALING` = 0x00000400 (SharedDefines.h:528) - Attack speed modifies cost - Adds 10 to power cost for each 1s of weapon speed
- `SPELL_ATTR4_NO_PARTIAL_IMMUNITY` = 0x00000800 (SharedDefines.h:529) - Unknown attribute 11@Attr4
- `SPELL_ATTR4_AURA_IS_BUFF` = 0x00001000 (SharedDefines.h:530) - Unknown attribute 12@Attr4
- `SPELL_ATTR4_DO_NOT_LOG_CASTER` = 0x00002000 (SharedDefines.h:531) - Unknown attribute 13@Attr4
- `SPELL_ATTR4_DAMAGE_DOESNT_BREAK_AURAS` = 0x00004000 (SharedDefines.h:532) - Damage does not break auras
- `SPELL_ATTR4_NOT_IN_SPELLBOOK` = 0x00008000 (SharedDefines.h:533) - Unknown attribute 15@Attr4
- `SPELL_ATTR4_NOT_IN_ARENA_OR_RATED_BATTLEGROUND` = 0x00010000 (SharedDefines.h:534) - Not usable in arena - Makes spell unusable despite CD <= 10min
- `SPELL_ATTR4_IGNORE_DEFAULT_ARENA_RESTRICTIONS` = 0x00020000 (SharedDefines.h:535) - Usable in arena - Makes spell usable despite CD > 10min
- `SPELL_ATTR4_BOUNCY_CHAIN_MISSILES` = 0x00040000 (SharedDefines.h:536) - Chain area targets - [NYI] Hits area targets over time instead of all at once
- `SPELL_ATTR4_ALLOW_PROC_WHILE_SITTING` = 0x00080000 (SharedDefines.h:537) - Unknown attribute 19@Attr4 - proc dalayed, after damage or don't proc on absorb?
- `SPELL_ATTR4_AURA_NEVER_BOUNCES` = 0x00100000 (SharedDefines.h:538) - Allow self-cast to override stronger aura (client only)
- `SPELL_ATTR4_ALLOW_ENETRING_ARENA` = 0x00200000 (SharedDefines.h:539) - Keep when entering arena
- `SPELL_ATTR4_PROC_SUPPRESS_SWING_ANIM` = 0x00400000 (SharedDefines.h:540) - Unknown attribute 22@Attr4 - Seal of Command (42058,57770) and Gymer's Smash 55426
- `SPELL_ATTR4_SUPPRESS_WEAPON_PROCS` = 0x00800000 (SharedDefines.h:541) - Cannot trigger item spells
- `SPELL_ATTR4_AUTO_RANGED_COMBAT` = 0x01000000 (SharedDefines.h:542) - Unknown attribute 24@Attr4 - Shoot-type spell?
- `SPELL_ATTR4_OWNER_POWER_SCALING` = 0x02000000 (SharedDefines.h:543) - Pet Scaling aura
- `SPELL_ATTR4_ONLY_FLYING_AREAS` = 0x04000000 (SharedDefines.h:544) - Only in Outland/Northrend
- `SPELL_ATTR4_FORCE_DISPLAY_CASTBAR` = 0x08000000 (SharedDefines.h:545) - Inherit critical chance from triggering aura
- `SPELL_ATTR4_IGNORE_COMBAT_TIMERS` = 0x10000000 (SharedDefines.h:546) - Unknown attribute 28@Attr4 - Aimed Shot
- `SPELL_ATTR4_AURA_BOUNCE_FAILS_SPELL` = 0x20000000 (SharedDefines.h:547) - Unknown attribute 29@Attr4
- `SPELL_ATTR4_OBSOLETE` = 0x40000000 (SharedDefines.h:548) - Unknown attribute 30@Attr4
- `SPELL_ATTR4_USE_FACING_FROM_SPELL` = 0x80000000 (SharedDefines.h:549) - Unknown attribute 31@Attr4 - Polymorph (chicken) 228 and Sonic Boom (38052,38488)

### SpellAttr5 (SpellInfo::AttributesEx5)

SharedDefines.h:553, 32 values. Same conventions as SpellAttr0.

- `SPELL_ATTR5_ALLOW_ACTION_DURING_CHANNEL` = 0x00000001 (SharedDefines.h:555) - Can be channeled while moving/casting
- `SPELL_ATTR5_NO_REAGENT_COST_WITH_AURA` = 0x00000002 (SharedDefines.h:556) - No reagents during arena preparation
- `SPELL_ATTR5_REMOVE_ENTERING_ARENA` = 0x00000004 (SharedDefines.h:557) - Remove when entering arena - Force this aura to be removed on entering arena, regardless of other properties
- `SPELL_ATTR5_ALLOW_WHILE_STUNNED` = 0x00000008 (SharedDefines.h:558) - Usable while stunned
- `SPELL_ATTR5_TRIGGERS_CHANNELING` = 0x00000010 (SharedDefines.h:559) - Unknown attribute 4@Attr5
- `SPELL_ATTR5_LIMIT_N` = 0x00000020 (SharedDefines.h:560) - Single-target aura - Remove previous application to another unit if applied
- `SPELL_ATTR5_IGNORE_AREA_EFFECT_PVP_CHECK` = 0x00000040 (SharedDefines.h:561) - Unknown attribute 6@Attr5
- `SPELL_ATTR5_NOT_ON_PLAYER` = 0x00000080 (SharedDefines.h:562) - Cannot target players
- `SPELL_ATTR5_NOT_ON_PLAYER_CONTROLLED_NPC` = 0x00000100 (SharedDefines.h:563) - Cannot target player controlled units but can target players
- `SPELL_ATTR5_EXTRA_INITIAL_PERIOD` = 0x00000200 (SharedDefines.h:564) - Immediately do periodic tick on apply
- `SPELL_ATTR5_DO_NOT_DISPLAY_DURATION` = 0x00000400 (SharedDefines.h:565) - Do not send aura duration to client
- `SPELL_ATTR5_IMPLIED_TARGETING` = 0x00000800 (SharedDefines.h:566) - Auto-target target of target (client only)
- `SPELL_ATTR5_MELEE_CHAIN_TARGETING` = 0x00001000 (SharedDefines.h:567) - Unknown attribute 12@Attr5 - Cleave related?
- `SPELL_ATTR5_SPELL_HASTE_AFFECTS_PERIODIC` = 0x00002000 (SharedDefines.h:568) - Duration scales with Haste Rating
- `SPELL_ATTR5_NOT_AVALIABLE_WHILE_CHARMED` = 0x00004000 (SharedDefines.h:569) - Charmed units cannot cast this spell
- `SPELL_ATTR5_TREAT_AS_AREA_EFFECT` = 0x00008000 (SharedDefines.h:570) - Unknown attribute 15@Attr5 - Related to multi-target spells?
- `SPELL_ATTR5_AURA_AFFECTS_NOT_JUST_REQ_EQUIPPED_ITEM` = 0x00010000 (SharedDefines.h:571) - - this allows spells with EquippedItemClass to affect spells from other items if the required item is equipped
- `SPELL_ATTR5_ALLOW_WHILE_FLEEING` = 0x00020000 (SharedDefines.h:572) - Usable while feared
- `SPELL_ATTR5_ALLOW_WHILE_CONFUSED` = 0x00040000 (SharedDefines.h:573) - Usable while confused
- `SPELL_ATTR5_AI_DOESNT_FACE_TARGET` = 0x00080000 (SharedDefines.h:574) - Do not auto-turn while casting
- `SPELL_ATTR5_DO_NOT_ATTEMPT_A_PET_RESUMMON_WHEN_DISMOUNTING` = 0x00100000 (SharedDefines.h:575) - Unknown attribute 20@Attr5
- `SPELL_ATTR5_IGNORE_TARGET_REQUIREMENTS` = 0x00200000 (SharedDefines.h:576) - Unknown attribute 21@Attr5
- `SPELL_ATTR5_NOT_ON_TRIVIAL` = 0x00400000 (SharedDefines.h:577) - Unknown attribute 22@Attr5
- `SPELL_ATTR5_NO_PARTIAL_RESISTS` = 0x00800000 (SharedDefines.h:578) - Unknown attribute 23@Attr5
- `SPELL_ATTR5_IGNORE_CASTER_REQUIREMENETS` = 0x01000000 (SharedDefines.h:579) - Unknown attribute 24@Attr5
- `SPELL_ATTR5_ALWAYS_LINE_OF_SIGHT` = 0x02000000 (SharedDefines.h:580) - Unknown attribute 25@Attr5
- `SPELL_ATTR5_ALWAYS_AOE_LINE_OF_SIGHT` = 0x04000000 (SharedDefines.h:581) - Ignore line of sight checks
- `SPELL_ATTR5_NO_CASTER_AURA_ICON` = 0x08000000 (SharedDefines.h:582) - Don't show aura if self-cast (client only)
- `SPELL_ATTR5_NO_TARGET_AURA_ICON` = 0x10000000 (SharedDefines.h:583) - Don't show aura unless self-cast (client only)
- `SPELL_ATTR5_AURA_UNIQUE_PER_CASTER` = 0x20000000 (SharedDefines.h:584) - Unknown attribute 29@Attr5
- `SPELL_ATTR5_ALWAYS_SHOW_GROUND_TEXTURE` = 0x40000000 (SharedDefines.h:585) - Unknown attribute 30@Attr5
- `SPELL_ATTR5_ADD_MELEE_HIT_RATING` = 0x80000000 (SharedDefines.h:586) - Unknown attribute 31@Attr5 - Forces nearby enemies to attack caster?

### SpellAttr6 (SpellInfo::AttributesEx6)

SharedDefines.h:590, 32 values. Same conventions as SpellAttr0.

- `SPELL_ATTR6_NO_COOLDOWN_ON_TOOLTIP` = 0x00000001 (SharedDefines.h:592) - Don't display cooldown (client only)
- `SPELL_ATTR6_DO_NOT_RESET_COOLDOWN_IN_ARENA` = 0x00000002 (SharedDefines.h:593) - Only usable in arena
- `SPELL_ATTR6_NOT_AN_ATTACK` = 0x00000004 (SharedDefines.h:594) - Ignore all preventing caster auras
- `SPELL_ATTR6_CAN_ASSIST_IMMUNE_PC` = 0x00000008 (SharedDefines.h:595) - Ignore immunity flags when assisting
- `SPELL_ATTR6_IGNORE_FOR_MOD_TIME_RATE` = 0x00000010 (SharedDefines.h:596) - Unknown attribute 4@Attr6
- `SPELL_ATTR6_DO_NOT_CONSUME_RESOURCES` = 0x00000020 (SharedDefines.h:597) - Don't consume proc charges
- `SPELL_ATTR6_FLOATING_COMBAT_TEXT_ON_CAST` = 0x00000040 (SharedDefines.h:598) - Generate spell_cast event instead of aura_start (client only)
- `SPELL_ATTR6_AURA_IS_WEAPON_PROC` = 0x00000080 (SharedDefines.h:599) - Unknown attribute 7@Attr6
- `SPELL_ATTR6_DO_NOT_CHAIN_TO_CROWD_CONTROLLED_TARGETS` = 0x00000100 (SharedDefines.h:600) - Do not implicitly target in CC - Implicit targeting (chaining and area targeting) will not impact crowd controlled targets
- `SPELL_ATTR6_ALLOW_ON_CHARMED_TARGETS` = 0x00000200 (SharedDefines.h:601) - Unknown attribute 9@Attr6
- `SPELL_ATTR6_NO_AURA_LOG` = 0x00000400 (SharedDefines.h:602) - Can target possessed friends - [NYI]
- `SPELL_ATTR6_NOT_IN_RAID_INSTANCES` = 0x00000800 (SharedDefines.h:603) - Unusable in raid instances
- `SPELL_ATTR6_ALLOW_WHILE_RIDING_VEHICLE` = 0x00001000 (SharedDefines.h:604) - Castable while caster is on vehicle
- `SPELL_ATTR6_IGNORE_PHASE_SHIFT` = 0x00002000 (SharedDefines.h:605) - Can target invisible units
- `SPELL_ATTR6_AI_PRIMARY_RANGED_ATTACK` = 0x00004000 (SharedDefines.h:606) - Unknown attribute 14@Attr6
- `SPELL_ATTR6_NO_PUSHBACK` = 0x00008000 (SharedDefines.h:607) - Not affected by pushback - Casts/Channels will not affected by pushback
- `SPELL_ATTR6_NO_JUMP_PATHING` = 0x00010000 (SharedDefines.h:608) - Unknown attribute 16@Attr6
- `SPELL_ATTR6_ALLOW_EQUIP_WHILE_CASTING` = 0x00020000 (SharedDefines.h:609) - Unknown attribute 17@Attr6 - Mount related?
- `SPELL_ATTR6_ORIGINATE_FROM_CONTROLLER` = 0x00040000 (SharedDefines.h:610) - Spell is cast by charmer - Client will prevent casting if not possessed, charmer will be caster for all intents and purposes
- `SPELL_ATTR6_DELAY_COMBAT_TIMER_DURING_CAST` = 0x00080000 (SharedDefines.h:611) - Unknown attribute 19@Attr6 - only 47488, 50782
- `SPELL_ATTR6_AURA_ICON_ONLY_FOR_CASTER` = 0x00100000 (SharedDefines.h:612) - Only visible to caster (client only) (LIMIT 10)
- `SPELL_ATTR6_SHOW_MECHANIC_AS_COMBAT_TEXT` = 0x00200000 (SharedDefines.h:613) - Client UI target effects (client only)
- `SPELL_ATTR6_ABSORB_CANNOT_BE_IGNORED` = 0x00400000 (SharedDefines.h:614) - Unknown attribute 22@Attr6 - only 72054
- `SPELL_ATTR6_TAPS_IMMEDIATELY` = 0x00800000 (SharedDefines.h:615) - Unknown attribute 23@Attr6
- `SPELL_ATTR6_CAN_TARGET_UNTARGETABLE` = 0x01000000 (SharedDefines.h:616) - Can target untargetable units
- `SPELL_ATTR6_DOESNT_RESET_SWING_TIMER_IF_INSTANT` = 0x02000000 (SharedDefines.h:617) - Do not reset swing timer if cast time is instant
- `SPELL_ATTR6_VEHICLE_IMMUNITY_CATEGORY` = 0x04000000 (SharedDefines.h:618) - Unknown attribute 26@Attr6 - Player castable buff?
- `SPELL_ATTR6_IGNORE_HEALTH_MODIFIERS` = 0x08000000 (SharedDefines.h:619) - Limit applicable %healing modifiers - This prevents certain healing modifiers from applying - see implementation if you really care about details
- `SPELL_ATTR6_DO_NOT_SELECT_TARGET_WITH_INITIATES_COMBAT` = 0x10000000 (SharedDefines.h:620) - Unknown attribute 28@Attr6 - Death grip?
- `SPELL_ATTR6_IGNORE_CASTER_DAMAGE_MODIFIERS` = 0x20000000 (SharedDefines.h:621) - Limit applicable %damage modifiers - This prevents certain damage modifiers from applying - see implementation if you really care about details
- `SPELL_ATTR6_DISABLE_TIED_EFFECT_POINTS` = 0x40000000 (SharedDefines.h:622) - Unknown attribute 30@Attr6
- `SPELL_ATTR6_NO_CATEGORY_COOLDOWN_MODS` = 0x80000000 (SharedDefines.h:623) - Ignore cooldown modifiers for category cooldown

### SpellAttr7 (SpellInfo::AttributesEx7)

SharedDefines.h:627, 32 values. Same conventions as SpellAttr0.

- `SPELL_ATTR7_ALLOW_SPELL_REFLECTION` = 0x00000001 (SharedDefines.h:629) - Unknown attribute 0@Attr7 - Shaman's new spells (Call of the ...), Feign Death.
- `SPELL_ATTR7_NO_TARGET_DURATION_MOD` = 0x00000002 (SharedDefines.h:630) - Ignore duration modifiers
- `SPELL_ATTR7_DISABLE_AURA_WHILE_DEAD` = 0x00000004 (SharedDefines.h:631) - Reactivate at resurrect (client only)
- `SPELL_ATTR7_DEBUG_SPELL` = 0x00000008 (SharedDefines.h:632) - Is cheat spell - Cannot cast if caster doesn't have UnitFlag2 & UNIT_FLAG2_ALLOW_CHEAT_SPELLS
- `SPELL_ATTR7_TREAT_AS_RAID_BUFF` = 0x00000010 (SharedDefines.h:633) - Unknown attribute 4@Attr7 - Soulstone related?
- `SPELL_ATTR7_CAN_BE_MULTI_CAST` = 0x00000020 (SharedDefines.h:634) - Summons player-owned totem
- `SPELL_ATTR7_DONT_CAUSE_SPELL_PUSHBACK` = 0x00000040 (SharedDefines.h:635) - Damage dealt by this does not cause spell pushback
- `SPELL_ATTR7_PREPARE_FOR_VEHICLE_CONTROL_END` = 0x00000080 (SharedDefines.h:636) - Unknown attribute 7@Attr7 - 66218 (Launch) spell.
- `SPELL_ATTR7_HORDE_SPECIFIC_SPELL` = 0x00000100 (SharedDefines.h:637) - Horde only
- `SPELL_ATTR7_ALLIANCE_SPECIFIC_SPELL` = 0x00000200 (SharedDefines.h:638) - Alliance only
- `SPELL_ATTR7_DISPEL_REMOVES_CHARGES` = 0x00000400 (SharedDefines.h:639) - Dispel/Spellsteal remove individual charges
- `SPELL_ATTR7_CAN_CAUSE_INTERRUPT` = 0x00000800 (SharedDefines.h:640) - Only interrupt non-player casting
- `SPELL_ATTR7_CAN_CAUSE_SILENCE` = 0x00001000 (SharedDefines.h:641) - Unused attribute 12@Attr7 - Not set in 3.3.5a.
- `SPELL_ATTR7_NO_UI_NOT_INTERRUPTIBLE` = 0x00002000 (SharedDefines.h:642) - Unused attribute 13@Attr7 - Not set in 3.3.5a.
- `SPELL_ATTR7_RECAST_ON_RESUMMON` = 0x00004000 (SharedDefines.h:643) - Unknown attribute 14@Attr7 - Only 52150 (Raise Dead - Pet) spell.
- `SPELL_ATTR7_RESET_SWING_TIMER_AT_SPELL_START` = 0x00008000 (SharedDefines.h:644) - Unknown attribute 15@Attr7 - Exorcism - guaranteed crit vs families?
- `SPELL_ATTR7_ONLY_IN_SPELLBOOK_UNTIL_LEARNED` = 0x00010000 (SharedDefines.h:645) - Can restore secondary power - Only spells with this attribute can replenish a non-active power type
- `SPELL_ATTR7_DO_NOT_LOG_PVP_KILL` = 0x00020000 (SharedDefines.h:646) - Unknown attribute 17@Attr7 - Only 27965 (Suicide) spell.
- `SPELL_ATTR7_ATTACK_ON_CHARGE_TO_UNIT` = 0x00040000 (SharedDefines.h:647) - Has charge effect
- `SPELL_ATTR7_REPORT_SPELL_FAILURE_TO_UNIT_TARGET` = 0x00080000 (SharedDefines.h:648) - Is zone teleport
- `SPELL_ATTR7_NO_CLIENT_FAIL_WHILE_STUNNED_FLEEING_CONFUSED` = 0x00100000 (SharedDefines.h:649) - Unknown attribute 20@Attr7 - Invulnerability related?
- `SPELL_ATTR7_RETAIN_COOLDOWN_THROUGH_LOAD` = 0x00200000 (SharedDefines.h:650) - Unused attribute 21@Attr7 DESCRPIPTION Not set in 3.3.5a
- `SPELL_ATTR7_IGNORES_COLD_WEATHER_FLYING_REQUIREMENT` = 0x00400000 (SharedDefines.h:651) - Ignore cold weather flying restriction - Set for loaner mounts, allows them to be used despite lacking required flight skill
- `SPELL_ATTR7_NO_ATTACK_DODGE` = 0x00800000 (SharedDefines.h:652) - Spell cannot be dodged 23@Attr7 - Motivate, Mutilate, Shattering Throw
- `SPELL_ATTR7_NO_ATTACK_PARRY` = 0x01000000 (SharedDefines.h:653) - Spell cannot be parried 24@Attr7 - Motivate, Mutilate, Perform Speech, Shattering Throw
- `SPELL_ATTR7_NO_ATTACK_MISS` = 0x02000000 (SharedDefines.h:654) - Spell cannot be missed 25@Attr7
- `SPELL_ATTR7_TREAT_AS_NPC_AOE` = 0x04000000 (SharedDefines.h:655) - Treat as NPC AoE
- `SPELL_ATTR7_BYPASS_NO_RESURRECTION_AURA` = 0x08000000 (SharedDefines.h:656) - Bypasses the prevent resurrection aura
- `SPELL_ATTR7_DO_NOT_COUNT_FOR_PVP_SCOREBOARD` = 0x10000000 (SharedDefines.h:657) - Consolidate in raid buff frame (client only)
- `SPELL_ATTR7_REFLECTION_ONLY_DEFENDS` = 0x20000000 (SharedDefines.h:658) - Unknown attribute 29@Attr7 - only 69028, 71237
- `SPELL_ATTR7_CAN_PROC_FROM_SUPPRESSED_TARGET_PROCS` = 0x40000000 (SharedDefines.h:659) - Unknown attribute 30@Attr7 - Burning Determination, Divine Sacrifice, Earth Shield, Prayer of Mending
- `SPELL_ATTR7_ALWAYS_CAST_LOG` = 0x80000000 (SharedDefines.h:660) - Client indicator (client only)

### SpellEffects (SpellEffectInfo::Effect)

SharedDefines.h:765, 165 values (1..164 plus TOTAL_SPELL_EFFECTS = 165; 0 means no effect). After each value: the per-effect static data of SpellEffectInfo::_data (SpellInfo.cpp:620-788) as implicit target type / used target object type, with its row line. EXPLICIT means the effect needs an explicit target which the target columns of the spell may not provide, so _InitializeExplicitTargetMask adds the missing flag (SpellInfo.cpp:3042-3052); NONE means it never asks for one. The effect handlers themselves are in Spell.cpp and SpellEffects.cpp, outside this part; the further classifications this part makes of effects are in section 4.

- `SPELL_EFFECT_INSTAKILL` = 1 (SharedDefines.h:767) - EXPLICIT / UNIT (SpellInfo.cpp:624)
- `SPELL_EFFECT_SCHOOL_DAMAGE` = 2 (SharedDefines.h:768) - EXPLICIT / UNIT (SpellInfo.cpp:625)
- `SPELL_EFFECT_DUMMY` = 3 (SharedDefines.h:769) - NONE / NONE (SpellInfo.cpp:626)
- `SPELL_EFFECT_PORTAL_TELEPORT` = 4 (SharedDefines.h:770) - NONE / NONE (SpellInfo.cpp:627)
- `SPELL_EFFECT_TELEPORT_UNITS` = 5 (SharedDefines.h:771) - EXPLICIT / UNIT_AND_DEST (SpellInfo.cpp:628)
- `SPELL_EFFECT_APPLY_AURA` = 6 (SharedDefines.h:772) - EXPLICIT / UNIT (SpellInfo.cpp:629)
- `SPELL_EFFECT_ENVIRONMENTAL_DAMAGE` = 7 (SharedDefines.h:773) - EXPLICIT / UNIT (SpellInfo.cpp:630)
- `SPELL_EFFECT_POWER_DRAIN` = 8 (SharedDefines.h:774) - EXPLICIT / UNIT (SpellInfo.cpp:631)
- `SPELL_EFFECT_HEALTH_LEECH` = 9 (SharedDefines.h:775) - EXPLICIT / UNIT (SpellInfo.cpp:632)
- `SPELL_EFFECT_HEAL` = 10 (SharedDefines.h:776) - EXPLICIT / UNIT (SpellInfo.cpp:633)
- `SPELL_EFFECT_BIND` = 11 (SharedDefines.h:777) - EXPLICIT / UNIT (SpellInfo.cpp:634)
- `SPELL_EFFECT_PORTAL` = 12 (SharedDefines.h:778) - NONE / NONE (SpellInfo.cpp:635)
- `SPELL_EFFECT_RITUAL_BASE` = 13 (SharedDefines.h:779) - NONE / NONE (SpellInfo.cpp:636)
- `SPELL_EFFECT_RITUAL_SPECIALIZE` = 14 (SharedDefines.h:780) - NONE / NONE (SpellInfo.cpp:637)
- `SPELL_EFFECT_RITUAL_ACTIVATE_PORTAL` = 15 (SharedDefines.h:781) - NONE / NONE (SpellInfo.cpp:638)
- `SPELL_EFFECT_QUEST_COMPLETE` = 16 (SharedDefines.h:782) - EXPLICIT / UNIT (SpellInfo.cpp:639)
- `SPELL_EFFECT_WEAPON_DAMAGE_NOSCHOOL` = 17 (SharedDefines.h:783) - EXPLICIT / UNIT (SpellInfo.cpp:640)
- `SPELL_EFFECT_RESURRECT` = 18 (SharedDefines.h:784) - EXPLICIT / CORPSE_ALLY (SpellInfo.cpp:641)
- `SPELL_EFFECT_ADD_EXTRA_ATTACKS` = 19 (SharedDefines.h:785) - EXPLICIT / UNIT (SpellInfo.cpp:642)
- `SPELL_EFFECT_DODGE` = 20 (SharedDefines.h:786) - NONE / UNIT (SpellInfo.cpp:643)
- `SPELL_EFFECT_EVADE` = 21 (SharedDefines.h:787) - NONE / UNIT (SpellInfo.cpp:644)
- `SPELL_EFFECT_PARRY` = 22 (SharedDefines.h:788) - NONE / UNIT (SpellInfo.cpp:645)
- `SPELL_EFFECT_BLOCK` = 23 (SharedDefines.h:789) - NONE / UNIT (SpellInfo.cpp:646)
- `SPELL_EFFECT_CREATE_ITEM` = 24 (SharedDefines.h:790) - EXPLICIT / UNIT (SpellInfo.cpp:647)
- `SPELL_EFFECT_WEAPON` = 25 (SharedDefines.h:791) - NONE / UNIT (SpellInfo.cpp:648)
- `SPELL_EFFECT_DEFENSE` = 26 (SharedDefines.h:792) - NONE / UNIT (SpellInfo.cpp:649)
- `SPELL_EFFECT_PERSISTENT_AREA_AURA` = 27 (SharedDefines.h:793) - EXPLICIT / DEST (SpellInfo.cpp:650)
- `SPELL_EFFECT_SUMMON` = 28 (SharedDefines.h:794) - EXPLICIT / DEST (SpellInfo.cpp:651)
- `SPELL_EFFECT_LEAP` = 29 (SharedDefines.h:795) - EXPLICIT / UNIT_AND_DEST (SpellInfo.cpp:652)
- `SPELL_EFFECT_ENERGIZE` = 30 (SharedDefines.h:796) - NONE / UNIT (SpellInfo.cpp:653)
- `SPELL_EFFECT_WEAPON_PERCENT_DAMAGE` = 31 (SharedDefines.h:797) - EXPLICIT / UNIT (SpellInfo.cpp:654)
- `SPELL_EFFECT_TRIGGER_MISSILE` = 32 (SharedDefines.h:798) - NONE / NONE (SpellInfo.cpp:655)
- `SPELL_EFFECT_OPEN_LOCK` = 33 (SharedDefines.h:799) - EXPLICIT / GOBJ_ITEM (SpellInfo.cpp:656)
- `SPELL_EFFECT_SUMMON_CHANGE_ITEM` = 34 (SharedDefines.h:800) - NONE / UNIT (SpellInfo.cpp:657)
- `SPELL_EFFECT_APPLY_AREA_AURA_PARTY` = 35 (SharedDefines.h:801) - EXPLICIT / UNIT (SpellInfo.cpp:658)
- `SPELL_EFFECT_LEARN_SPELL` = 36 (SharedDefines.h:802) - EXPLICIT / UNIT (SpellInfo.cpp:659)
- `SPELL_EFFECT_SPELL_DEFENSE` = 37 (SharedDefines.h:803) - NONE / UNIT (SpellInfo.cpp:660)
- `SPELL_EFFECT_DISPEL` = 38 (SharedDefines.h:804) - EXPLICIT / UNIT (SpellInfo.cpp:661)
- `SPELL_EFFECT_LANGUAGE` = 39 (SharedDefines.h:805) - NONE / UNIT (SpellInfo.cpp:662)
- `SPELL_EFFECT_DUAL_WIELD` = 40 (SharedDefines.h:806) - EXPLICIT / UNIT (SpellInfo.cpp:663)
- `SPELL_EFFECT_JUMP` = 41 (SharedDefines.h:807) - EXPLICIT / UNIT (SpellInfo.cpp:664)
- `SPELL_EFFECT_JUMP_DEST` = 42 (SharedDefines.h:808) - NONE / DEST (SpellInfo.cpp:665)
- `SPELL_EFFECT_TELEPORT_UNITS_FACE_CASTER` = 43 (SharedDefines.h:809) - EXPLICIT / UNIT_AND_DEST (SpellInfo.cpp:666)
- `SPELL_EFFECT_SKILL_STEP` = 44 (SharedDefines.h:810) - EXPLICIT / UNIT (SpellInfo.cpp:667)
- `SPELL_EFFECT_ADD_HONOR` = 45 (SharedDefines.h:811) - EXPLICIT / UNIT (SpellInfo.cpp:668)
- `SPELL_EFFECT_SPAWN` = 46 (SharedDefines.h:812) - NONE / UNIT (SpellInfo.cpp:669)
- `SPELL_EFFECT_TRADE_SKILL` = 47 (SharedDefines.h:813) - NONE / UNIT (SpellInfo.cpp:670)
- `SPELL_EFFECT_STEALTH` = 48 (SharedDefines.h:814) - NONE / UNIT (SpellInfo.cpp:671)
- `SPELL_EFFECT_DETECT` = 49 (SharedDefines.h:815) - NONE / UNIT (SpellInfo.cpp:672)
- `SPELL_EFFECT_TRANS_DOOR` = 50 (SharedDefines.h:816) - EXPLICIT / DEST (SpellInfo.cpp:673)
- `SPELL_EFFECT_FORCE_CRITICAL_HIT` = 51 (SharedDefines.h:817) - NONE / UNIT (SpellInfo.cpp:674)
- `SPELL_EFFECT_GUARANTEE_HIT` = 52 (SharedDefines.h:818) - NONE / UNIT (SpellInfo.cpp:675)
- `SPELL_EFFECT_ENCHANT_ITEM` = 53 (SharedDefines.h:819) - EXPLICIT / ITEM (SpellInfo.cpp:676)
- `SPELL_EFFECT_ENCHANT_ITEM_TEMPORARY` = 54 (SharedDefines.h:820) - EXPLICIT / ITEM (SpellInfo.cpp:677)
- `SPELL_EFFECT_TAMECREATURE` = 55 (SharedDefines.h:821) - EXPLICIT / UNIT (SpellInfo.cpp:678)
- `SPELL_EFFECT_SUMMON_PET` = 56 (SharedDefines.h:822) - EXPLICIT / DEST (SpellInfo.cpp:679)
- `SPELL_EFFECT_LEARN_PET_SPELL` = 57 (SharedDefines.h:823) - EXPLICIT / UNIT (SpellInfo.cpp:680)
- `SPELL_EFFECT_WEAPON_DAMAGE` = 58 (SharedDefines.h:824) - EXPLICIT / UNIT (SpellInfo.cpp:681)
- `SPELL_EFFECT_CREATE_RANDOM_ITEM` = 59 (SharedDefines.h:825) - EXPLICIT / UNIT (SpellInfo.cpp:682)
- `SPELL_EFFECT_PROFICIENCY` = 60 (SharedDefines.h:826) - NONE / UNIT (SpellInfo.cpp:683)
- `SPELL_EFFECT_SEND_EVENT` = 61 (SharedDefines.h:827) - NONE / NONE (SpellInfo.cpp:684)
- `SPELL_EFFECT_POWER_BURN` = 62 (SharedDefines.h:828) - EXPLICIT / UNIT (SpellInfo.cpp:685)
- `SPELL_EFFECT_THREAT` = 63 (SharedDefines.h:829) - EXPLICIT / UNIT (SpellInfo.cpp:686)
- `SPELL_EFFECT_TRIGGER_SPELL` = 64 (SharedDefines.h:830) - NONE / NONE (SpellInfo.cpp:687)
- `SPELL_EFFECT_APPLY_AREA_AURA_RAID` = 65 (SharedDefines.h:831) - EXPLICIT / UNIT (SpellInfo.cpp:688)
- `SPELL_EFFECT_CREATE_MANA_GEM` = 66 (SharedDefines.h:832) - EXPLICIT / UNIT (SpellInfo.cpp:689)
- `SPELL_EFFECT_HEAL_MAX_HEALTH` = 67 (SharedDefines.h:833) - EXPLICIT / UNIT (SpellInfo.cpp:690)
- `SPELL_EFFECT_INTERRUPT_CAST` = 68 (SharedDefines.h:834) - EXPLICIT / UNIT (SpellInfo.cpp:691)
- `SPELL_EFFECT_DISTRACT` = 69 (SharedDefines.h:835) - EXPLICIT / UNIT_AND_DEST (SpellInfo.cpp:692)
- `SPELL_EFFECT_PULL` = 70 (SharedDefines.h:836) - EXPLICIT / UNIT (SpellInfo.cpp:693)
- `SPELL_EFFECT_PICKPOCKET` = 71 (SharedDefines.h:837) - EXPLICIT / UNIT (SpellInfo.cpp:694)
- `SPELL_EFFECT_ADD_FARSIGHT` = 72 (SharedDefines.h:838) - EXPLICIT / DEST (SpellInfo.cpp:695)
- `SPELL_EFFECT_UNTRAIN_TALENTS` = 73 (SharedDefines.h:839) - EXPLICIT / UNIT (SpellInfo.cpp:696)
- `SPELL_EFFECT_APPLY_GLYPH` = 74 (SharedDefines.h:840) - NONE / UNIT (SpellInfo.cpp:697)
- `SPELL_EFFECT_HEAL_MECHANICAL` = 75 (SharedDefines.h:841) - EXPLICIT / UNIT (SpellInfo.cpp:698)
- `SPELL_EFFECT_SUMMON_OBJECT_WILD` = 76 (SharedDefines.h:842) - EXPLICIT / DEST (SpellInfo.cpp:699)
- `SPELL_EFFECT_SCRIPT_EFFECT` = 77 (SharedDefines.h:843) - NONE / NONE (SpellInfo.cpp:700)
- `SPELL_EFFECT_ATTACK` = 78 (SharedDefines.h:844) - NONE / UNIT (SpellInfo.cpp:701)
- `SPELL_EFFECT_SANCTUARY` = 79 (SharedDefines.h:845) - NONE / UNIT (SpellInfo.cpp:702)
- `SPELL_EFFECT_ADD_COMBO_POINTS` = 80 (SharedDefines.h:846) - EXPLICIT / UNIT (SpellInfo.cpp:703)
- `SPELL_EFFECT_CREATE_HOUSE` = 81 (SharedDefines.h:847) - EXPLICIT / DEST (SpellInfo.cpp:704)
- `SPELL_EFFECT_BIND_SIGHT` = 82 (SharedDefines.h:848) - EXPLICIT / UNIT (SpellInfo.cpp:705)
- `SPELL_EFFECT_DUEL` = 83 (SharedDefines.h:849) - EXPLICIT / UNIT_AND_DEST (SpellInfo.cpp:706)
- `SPELL_EFFECT_STUCK` = 84 (SharedDefines.h:850) - NONE / UNIT (SpellInfo.cpp:707)
- `SPELL_EFFECT_SUMMON_PLAYER` = 85 (SharedDefines.h:851) - NONE / NONE (SpellInfo.cpp:708)
- `SPELL_EFFECT_ACTIVATE_OBJECT` = 86 (SharedDefines.h:852) - EXPLICIT / GOBJ (SpellInfo.cpp:709)
- `SPELL_EFFECT_GAMEOBJECT_DAMAGE` = 87 (SharedDefines.h:853) - EXPLICIT / GOBJ (SpellInfo.cpp:710)
- `SPELL_EFFECT_GAMEOBJECT_REPAIR` = 88 (SharedDefines.h:854) - EXPLICIT / GOBJ (SpellInfo.cpp:711)
- `SPELL_EFFECT_GAMEOBJECT_SET_DESTRUCTION_STATE` = 89 (SharedDefines.h:855) - EXPLICIT / GOBJ (SpellInfo.cpp:712)
- `SPELL_EFFECT_KILL_CREDIT` = 90 (SharedDefines.h:856) - EXPLICIT / UNIT (SpellInfo.cpp:713)
- `SPELL_EFFECT_THREAT_ALL` = 91 (SharedDefines.h:857) - EXPLICIT / UNIT (SpellInfo.cpp:714)
- `SPELL_EFFECT_ENCHANT_HELD_ITEM` = 92 (SharedDefines.h:858) - EXPLICIT / UNIT (SpellInfo.cpp:715)
- `SPELL_EFFECT_FORCE_DESELECT` = 93 (SharedDefines.h:859) - NONE / UNIT (SpellInfo.cpp:716)
- `SPELL_EFFECT_SELF_RESURRECT` = 94 (SharedDefines.h:860) - NONE / UNIT (SpellInfo.cpp:717)
- `SPELL_EFFECT_SKINNING` = 95 (SharedDefines.h:861) - EXPLICIT / UNIT (SpellInfo.cpp:718)
- `SPELL_EFFECT_CHARGE` = 96 (SharedDefines.h:862) - EXPLICIT / UNIT (SpellInfo.cpp:719)
- `SPELL_EFFECT_CAST_BUTTON` = 97 (SharedDefines.h:863) - NONE / UNIT (SpellInfo.cpp:720)
- `SPELL_EFFECT_KNOCK_BACK` = 98 (SharedDefines.h:864) - EXPLICIT / UNIT (SpellInfo.cpp:721)
- `SPELL_EFFECT_DISENCHANT` = 99 (SharedDefines.h:865) - EXPLICIT / ITEM (SpellInfo.cpp:722)
- `SPELL_EFFECT_INEBRIATE` = 100 (SharedDefines.h:866) - EXPLICIT / UNIT (SpellInfo.cpp:723)
- `SPELL_EFFECT_FEED_PET` = 101 (SharedDefines.h:867) - EXPLICIT / ITEM (SpellInfo.cpp:724)
- `SPELL_EFFECT_DISMISS_PET` = 102 (SharedDefines.h:868) - EXPLICIT / UNIT (SpellInfo.cpp:725)
- `SPELL_EFFECT_REPUTATION` = 103 (SharedDefines.h:869) - EXPLICIT / UNIT (SpellInfo.cpp:726)
- `SPELL_EFFECT_SUMMON_OBJECT_SLOT1` = 104 (SharedDefines.h:870) - EXPLICIT / DEST (SpellInfo.cpp:727)
- `SPELL_EFFECT_SUMMON_OBJECT_SLOT2` = 105 (SharedDefines.h:871) - EXPLICIT / DEST (SpellInfo.cpp:728)
- `SPELL_EFFECT_SUMMON_OBJECT_SLOT3` = 106 (SharedDefines.h:872) - EXPLICIT / DEST (SpellInfo.cpp:729)
- `SPELL_EFFECT_SUMMON_OBJECT_SLOT4` = 107 (SharedDefines.h:873) - EXPLICIT / DEST (SpellInfo.cpp:730)
- `SPELL_EFFECT_DISPEL_MECHANIC` = 108 (SharedDefines.h:874) - EXPLICIT / UNIT (SpellInfo.cpp:731)
- `SPELL_EFFECT_RESURRECT_PET` = 109 (SharedDefines.h:875) - EXPLICIT / DEST (SpellInfo.cpp:732)
- `SPELL_EFFECT_DESTROY_ALL_TOTEMS` = 110 (SharedDefines.h:876) - NONE / UNIT (SpellInfo.cpp:733)
- `SPELL_EFFECT_DURABILITY_DAMAGE` = 111 (SharedDefines.h:877) - EXPLICIT / UNIT (SpellInfo.cpp:734)
- `SPELL_EFFECT_112` = 112 (SharedDefines.h:878) - EXPLICIT / UNIT (SpellInfo.cpp:735)
- `SPELL_EFFECT_RESURRECT_NEW` = 113 (SharedDefines.h:879) - EXPLICIT / CORPSE_ALLY (SpellInfo.cpp:736)
- `SPELL_EFFECT_ATTACK_ME` = 114 (SharedDefines.h:880) - EXPLICIT / UNIT (SpellInfo.cpp:737)
- `SPELL_EFFECT_DURABILITY_DAMAGE_PCT` = 115 (SharedDefines.h:881) - EXPLICIT / UNIT (SpellInfo.cpp:738)
- `SPELL_EFFECT_SKIN_PLAYER_CORPSE` = 116 (SharedDefines.h:882) - EXPLICIT / CORPSE_ENEMY (SpellInfo.cpp:739)
- `SPELL_EFFECT_SPIRIT_HEAL` = 117 (SharedDefines.h:883) - EXPLICIT / UNIT (SpellInfo.cpp:740)
- `SPELL_EFFECT_SKILL` = 118 (SharedDefines.h:884) - NONE / UNIT (SpellInfo.cpp:741)
- `SPELL_EFFECT_APPLY_AREA_AURA_PET` = 119 (SharedDefines.h:885) - EXPLICIT / UNIT (SpellInfo.cpp:742)
- `SPELL_EFFECT_TELEPORT_GRAVEYARD` = 120 (SharedDefines.h:886) - EXPLICIT / UNIT (SpellInfo.cpp:743)
- `SPELL_EFFECT_NORMALIZED_WEAPON_DMG` = 121 (SharedDefines.h:887) - EXPLICIT / UNIT (SpellInfo.cpp:744)
- `SPELL_EFFECT_122` = 122 (SharedDefines.h:888) - NONE / NONE (SpellInfo.cpp:745)
- `SPELL_EFFECT_SEND_TAXI` = 123 (SharedDefines.h:889) - EXPLICIT / UNIT (SpellInfo.cpp:746)
- `SPELL_EFFECT_PULL_TOWARDS` = 124 (SharedDefines.h:890) - EXPLICIT / UNIT (SpellInfo.cpp:747)
- `SPELL_EFFECT_MODIFY_THREAT_PERCENT` = 125 (SharedDefines.h:891) - EXPLICIT / UNIT (SpellInfo.cpp:748)
- `SPELL_EFFECT_STEAL_BENEFICIAL_BUFF` = 126 (SharedDefines.h:892) - EXPLICIT / UNIT (SpellInfo.cpp:749)
- `SPELL_EFFECT_PROSPECTING` = 127 (SharedDefines.h:893) - EXPLICIT / ITEM (SpellInfo.cpp:750)
- `SPELL_EFFECT_APPLY_AREA_AURA_FRIEND` = 128 (SharedDefines.h:894) - EXPLICIT / UNIT (SpellInfo.cpp:751)
- `SPELL_EFFECT_APPLY_AREA_AURA_ENEMY` = 129 (SharedDefines.h:895) - EXPLICIT / UNIT (SpellInfo.cpp:752)
- `SPELL_EFFECT_REDIRECT_THREAT` = 130 (SharedDefines.h:896) - EXPLICIT / UNIT (SpellInfo.cpp:753)
- `SPELL_EFFECT_PLAY_SOUND` = 131 (SharedDefines.h:897) - NONE / UNIT (SpellInfo.cpp:754)
- `SPELL_EFFECT_PLAY_MUSIC` = 132 (SharedDefines.h:898) - EXPLICIT / UNIT (SpellInfo.cpp:755)
- `SPELL_EFFECT_UNLEARN_SPECIALIZATION` = 133 (SharedDefines.h:899) - EXPLICIT / UNIT (SpellInfo.cpp:756)
- `SPELL_EFFECT_KILL_CREDIT2` = 134 (SharedDefines.h:900) - NONE / UNIT (SpellInfo.cpp:757)
- `SPELL_EFFECT_CALL_PET` = 135 (SharedDefines.h:901) - EXPLICIT / DEST (SpellInfo.cpp:758)
- `SPELL_EFFECT_HEAL_PCT` = 136 (SharedDefines.h:902) - EXPLICIT / UNIT (SpellInfo.cpp:759)
- `SPELL_EFFECT_ENERGIZE_PCT` = 137 (SharedDefines.h:903) - EXPLICIT / UNIT (SpellInfo.cpp:760)
- `SPELL_EFFECT_LEAP_BACK` = 138 (SharedDefines.h:904) - EXPLICIT / UNIT (SpellInfo.cpp:761)
- `SPELL_EFFECT_CLEAR_QUEST` = 139 (SharedDefines.h:905) - EXPLICIT / UNIT (SpellInfo.cpp:762)
- `SPELL_EFFECT_FORCE_CAST` = 140 (SharedDefines.h:906) - EXPLICIT / UNIT (SpellInfo.cpp:763)
- `SPELL_EFFECT_FORCE_CAST_WITH_VALUE` = 141 (SharedDefines.h:907) - EXPLICIT / UNIT (SpellInfo.cpp:764)
- `SPELL_EFFECT_TRIGGER_SPELL_WITH_VALUE` = 142 (SharedDefines.h:908) - EXPLICIT / UNIT (SpellInfo.cpp:765)
- `SPELL_EFFECT_APPLY_AREA_AURA_OWNER` = 143 (SharedDefines.h:909) - EXPLICIT / UNIT (SpellInfo.cpp:766)
- `SPELL_EFFECT_KNOCK_BACK_DEST` = 144 (SharedDefines.h:910) - EXPLICIT / UNIT_AND_DEST (SpellInfo.cpp:767)
- `SPELL_EFFECT_PULL_TOWARDS_DEST` = 145 (SharedDefines.h:911) - EXPLICIT / UNIT_AND_DEST (SpellInfo.cpp:768)
- `SPELL_EFFECT_ACTIVATE_RUNE` = 146 (SharedDefines.h:912) - EXPLICIT / UNIT (SpellInfo.cpp:769)
- `SPELL_EFFECT_QUEST_FAIL` = 147 (SharedDefines.h:913) - EXPLICIT / UNIT (SpellInfo.cpp:770)
- `SPELL_EFFECT_TRIGGER_MISSILE_SPELL_WITH_VALUE` = 148 (SharedDefines.h:914) - NONE / NONE (SpellInfo.cpp:771)
- `SPELL_EFFECT_CHARGE_DEST` = 149 (SharedDefines.h:915) - EXPLICIT / DEST (SpellInfo.cpp:772)
- `SPELL_EFFECT_QUEST_START` = 150 (SharedDefines.h:916) - EXPLICIT / UNIT (SpellInfo.cpp:773)
- `SPELL_EFFECT_TRIGGER_SPELL_2` = 151 (SharedDefines.h:917) - NONE / NONE (SpellInfo.cpp:774)
- `SPELL_EFFECT_SUMMON_RAF_FRIEND` = 152 (SharedDefines.h:918) - NONE / NONE (SpellInfo.cpp:775)
- `SPELL_EFFECT_CREATE_TAMED_PET` = 153 (SharedDefines.h:919) - EXPLICIT / UNIT (SpellInfo.cpp:776)
- `SPELL_EFFECT_DISCOVER_TAXI` = 154 (SharedDefines.h:920) - EXPLICIT / UNIT (SpellInfo.cpp:777)
- `SPELL_EFFECT_TITAN_GRIP` = 155 (SharedDefines.h:921) - NONE / UNIT (SpellInfo.cpp:778)
- `SPELL_EFFECT_ENCHANT_ITEM_PRISMATIC` = 156 (SharedDefines.h:922) - EXPLICIT / ITEM (SpellInfo.cpp:779)
- `SPELL_EFFECT_CREATE_ITEM_2` = 157 (SharedDefines.h:923) - EXPLICIT / UNIT (SpellInfo.cpp:780)
- `SPELL_EFFECT_MILLING` = 158 (SharedDefines.h:924) - EXPLICIT / ITEM (SpellInfo.cpp:781)
- `SPELL_EFFECT_ALLOW_RENAME_PET` = 159 (SharedDefines.h:925) - EXPLICIT / UNIT (SpellInfo.cpp:782)
- `SPELL_EFFECT_FORCE_CAST_2` = 160 (SharedDefines.h:926) - EXPLICIT / UNIT (SpellInfo.cpp:783)
- `SPELL_EFFECT_TALENT_SPEC_COUNT` = 161 (SharedDefines.h:927) - EXPLICIT / UNIT (SpellInfo.cpp:784)
- `SPELL_EFFECT_TALENT_SPEC_SELECT` = 162 (SharedDefines.h:928) - EXPLICIT / UNIT (SpellInfo.cpp:785)
- `SPELL_EFFECT_163` = 163 (SharedDefines.h:929) - EXPLICIT / UNIT (SpellInfo.cpp:786)
- `SPELL_EFFECT_REMOVE_AURA` = 164 (SharedDefines.h:930) - EXPLICIT / UNIT (SpellInfo.cpp:787)
- `TOTAL_SPELL_EFFECTS` = 165 (SharedDefines.h:931)

### SpellCastResult

SharedDefines.h:935, 189 values. uint8. The answer of every cast check; SPELL_FAILED_SUCCESS = 0 is a client value, SPELL_CAST_OK = 255 is the server-side no-error value and is never sent.

- `SPELL_FAILED_SUCCESS` = 0 (SharedDefines.h:937)
- `SPELL_FAILED_AFFECTING_COMBAT` = 1 (SharedDefines.h:938)
- `SPELL_FAILED_ALREADY_AT_FULL_HEALTH` = 2 (SharedDefines.h:939)
- `SPELL_FAILED_ALREADY_AT_FULL_MANA` = 3 (SharedDefines.h:940)
- `SPELL_FAILED_ALREADY_AT_FULL_POWER` = 4 (SharedDefines.h:941)
- `SPELL_FAILED_ALREADY_BEING_TAMED` = 5 (SharedDefines.h:942)
- `SPELL_FAILED_ALREADY_HAVE_CHARM` = 6 (SharedDefines.h:943)
- `SPELL_FAILED_ALREADY_HAVE_SUMMON` = 7 (SharedDefines.h:944)
- `SPELL_FAILED_ALREADY_OPEN` = 8 (SharedDefines.h:945)
- `SPELL_FAILED_AURA_BOUNCED` = 9 (SharedDefines.h:946)
- `SPELL_FAILED_AUTOTRACK_INTERRUPTED` = 10 (SharedDefines.h:947)
- `SPELL_FAILED_BAD_IMPLICIT_TARGETS` = 11 (SharedDefines.h:948)
- `SPELL_FAILED_BAD_TARGETS` = 12 (SharedDefines.h:949)
- `SPELL_FAILED_CANT_BE_CHARMED` = 13 (SharedDefines.h:950)
- `SPELL_FAILED_CANT_BE_DISENCHANTED` = 14 (SharedDefines.h:951)
- `SPELL_FAILED_CANT_BE_DISENCHANTED_SKILL` = 15 (SharedDefines.h:952)
- `SPELL_FAILED_CANT_BE_MILLED` = 16 (SharedDefines.h:953)
- `SPELL_FAILED_CANT_BE_PROSPECTED` = 17 (SharedDefines.h:954)
- `SPELL_FAILED_CANT_CAST_ON_TAPPED` = 18 (SharedDefines.h:955)
- `SPELL_FAILED_CANT_DUEL_WHILE_INVISIBLE` = 19 (SharedDefines.h:956)
- `SPELL_FAILED_CANT_DUEL_WHILE_STEALTHED` = 20 (SharedDefines.h:957)
- `SPELL_FAILED_CANT_STEALTH` = 21 (SharedDefines.h:958)
- `SPELL_FAILED_CASTER_AURASTATE` = 22 (SharedDefines.h:959)
- `SPELL_FAILED_CASTER_DEAD` = 23 (SharedDefines.h:960)
- `SPELL_FAILED_CHARMED` = 24 (SharedDefines.h:961)
- `SPELL_FAILED_CHEST_IN_USE` = 25 (SharedDefines.h:962)
- `SPELL_FAILED_CONFUSED` = 26 (SharedDefines.h:963)
- `SPELL_FAILED_DONT_REPORT` = 27 (SharedDefines.h:964)
- `SPELL_FAILED_EQUIPPED_ITEM` = 28 (SharedDefines.h:965)
- `SPELL_FAILED_EQUIPPED_ITEM_CLASS` = 29 (SharedDefines.h:966)
- `SPELL_FAILED_EQUIPPED_ITEM_CLASS_MAINHAND` = 30 (SharedDefines.h:967)
- `SPELL_FAILED_EQUIPPED_ITEM_CLASS_OFFHAND` = 31 (SharedDefines.h:968)
- `SPELL_FAILED_ERROR` = 32 (SharedDefines.h:969)
- `SPELL_FAILED_FIZZLE` = 33 (SharedDefines.h:970)
- `SPELL_FAILED_FLEEING` = 34 (SharedDefines.h:971)
- `SPELL_FAILED_FOOD_LOWLEVEL` = 35 (SharedDefines.h:972)
- `SPELL_FAILED_HIGHLEVEL` = 36 (SharedDefines.h:973)
- `SPELL_FAILED_HUNGER_SATIATED` = 37 (SharedDefines.h:974)
- `SPELL_FAILED_IMMUNE` = 38 (SharedDefines.h:975)
- `SPELL_FAILED_INCORRECT_AREA` = 39 (SharedDefines.h:976)
- `SPELL_FAILED_INTERRUPTED` = 40 (SharedDefines.h:977)
- `SPELL_FAILED_INTERRUPTED_COMBAT` = 41 (SharedDefines.h:978)
- `SPELL_FAILED_ITEM_ALREADY_ENCHANTED` = 42 (SharedDefines.h:979)
- `SPELL_FAILED_ITEM_GONE` = 43 (SharedDefines.h:980)
- `SPELL_FAILED_ITEM_NOT_FOUND` = 44 (SharedDefines.h:981)
- `SPELL_FAILED_ITEM_NOT_READY` = 45 (SharedDefines.h:982)
- `SPELL_FAILED_LEVEL_REQUIREMENT` = 46 (SharedDefines.h:983)
- `SPELL_FAILED_LINE_OF_SIGHT` = 47 (SharedDefines.h:984)
- `SPELL_FAILED_LOWLEVEL` = 48 (SharedDefines.h:985)
- `SPELL_FAILED_LOW_CASTLEVEL` = 49 (SharedDefines.h:986)
- `SPELL_FAILED_MAINHAND_EMPTY` = 50 (SharedDefines.h:987)
- `SPELL_FAILED_MOVING` = 51 (SharedDefines.h:988)
- `SPELL_FAILED_NEED_AMMO` = 52 (SharedDefines.h:989)
- `SPELL_FAILED_NEED_AMMO_POUCH` = 53 (SharedDefines.h:990)
- `SPELL_FAILED_NEED_EXOTIC_AMMO` = 54 (SharedDefines.h:991)
- `SPELL_FAILED_NEED_MORE_ITEMS` = 55 (SharedDefines.h:992)
- `SPELL_FAILED_NOPATH` = 56 (SharedDefines.h:993)
- `SPELL_FAILED_NOT_BEHIND` = 57 (SharedDefines.h:994)
- `SPELL_FAILED_NOT_FISHABLE` = 58 (SharedDefines.h:995)
- `SPELL_FAILED_NOT_FLYING` = 59 (SharedDefines.h:996)
- `SPELL_FAILED_NOT_HERE` = 60 (SharedDefines.h:997)
- `SPELL_FAILED_NOT_INFRONT` = 61 (SharedDefines.h:998)
- `SPELL_FAILED_NOT_IN_CONTROL` = 62 (SharedDefines.h:999)
- `SPELL_FAILED_NOT_KNOWN` = 63 (SharedDefines.h:1000)
- `SPELL_FAILED_NOT_MOUNTED` = 64 (SharedDefines.h:1001)
- `SPELL_FAILED_NOT_ON_TAXI` = 65 (SharedDefines.h:1002)
- `SPELL_FAILED_NOT_ON_TRANSPORT` = 66 (SharedDefines.h:1003)
- `SPELL_FAILED_NOT_READY` = 67 (SharedDefines.h:1004)
- `SPELL_FAILED_NOT_SHAPESHIFT` = 68 (SharedDefines.h:1005)
- `SPELL_FAILED_NOT_STANDING` = 69 (SharedDefines.h:1006)
- `SPELL_FAILED_NOT_TRADEABLE` = 70 (SharedDefines.h:1007)
- `SPELL_FAILED_NOT_TRADING` = 71 (SharedDefines.h:1008)
- `SPELL_FAILED_NOT_UNSHEATHED` = 72 (SharedDefines.h:1009)
- `SPELL_FAILED_NOT_WHILE_GHOST` = 73 (SharedDefines.h:1010)
- `SPELL_FAILED_NOT_WHILE_LOOTING` = 74 (SharedDefines.h:1011)
- `SPELL_FAILED_NO_AMMO` = 75 (SharedDefines.h:1012)
- `SPELL_FAILED_NO_CHARGES_REMAIN` = 76 (SharedDefines.h:1013)
- `SPELL_FAILED_NO_CHAMPION` = 77 (SharedDefines.h:1014)
- `SPELL_FAILED_NO_COMBO_POINTS` = 78 (SharedDefines.h:1015)
- `SPELL_FAILED_NO_DUELING` = 79 (SharedDefines.h:1016)
- `SPELL_FAILED_NO_ENDURANCE` = 80 (SharedDefines.h:1017)
- `SPELL_FAILED_NO_FISH` = 81 (SharedDefines.h:1018)
- `SPELL_FAILED_NO_ITEMS_WHILE_SHAPESHIFTED` = 82 (SharedDefines.h:1019)
- `SPELL_FAILED_NO_MOUNTS_ALLOWED` = 83 (SharedDefines.h:1020)
- `SPELL_FAILED_NO_PET` = 84 (SharedDefines.h:1021)
- `SPELL_FAILED_NO_POWER` = 85 (SharedDefines.h:1022)
- `SPELL_FAILED_NOTHING_TO_DISPEL` = 86 (SharedDefines.h:1023)
- `SPELL_FAILED_NOTHING_TO_STEAL` = 87 (SharedDefines.h:1024)
- `SPELL_FAILED_ONLY_ABOVEWATER` = 88 (SharedDefines.h:1025)
- `SPELL_FAILED_ONLY_DAYTIME` = 89 (SharedDefines.h:1026)
- `SPELL_FAILED_ONLY_INDOORS` = 90 (SharedDefines.h:1027)
- `SPELL_FAILED_ONLY_MOUNTED` = 91 (SharedDefines.h:1028)
- `SPELL_FAILED_ONLY_NIGHTTIME` = 92 (SharedDefines.h:1029)
- `SPELL_FAILED_ONLY_OUTDOORS` = 93 (SharedDefines.h:1030)
- `SPELL_FAILED_ONLY_SHAPESHIFT` = 94 (SharedDefines.h:1031)
- `SPELL_FAILED_ONLY_STEALTHED` = 95 (SharedDefines.h:1032)
- `SPELL_FAILED_ONLY_UNDERWATER` = 96 (SharedDefines.h:1033)
- `SPELL_FAILED_OUT_OF_RANGE` = 97 (SharedDefines.h:1034)
- `SPELL_FAILED_PACIFIED` = 98 (SharedDefines.h:1035)
- `SPELL_FAILED_POSSESSED` = 99 (SharedDefines.h:1036)
- `SPELL_FAILED_REAGENTS` = 100 (SharedDefines.h:1037)
- `SPELL_FAILED_REQUIRES_AREA` = 101 (SharedDefines.h:1038)
- `SPELL_FAILED_REQUIRES_SPELL_FOCUS` = 102 (SharedDefines.h:1039)
- `SPELL_FAILED_ROOTED` = 103 (SharedDefines.h:1040)
- `SPELL_FAILED_SILENCED` = 104 (SharedDefines.h:1041)
- `SPELL_FAILED_SPELL_IN_PROGRESS` = 105 (SharedDefines.h:1042)
- `SPELL_FAILED_SPELL_LEARNED` = 106 (SharedDefines.h:1043)
- `SPELL_FAILED_SPELL_UNAVAILABLE` = 107 (SharedDefines.h:1044)
- `SPELL_FAILED_STUNNED` = 108 (SharedDefines.h:1045)
- `SPELL_FAILED_TARGETS_DEAD` = 109 (SharedDefines.h:1046)
- `SPELL_FAILED_TARGET_AFFECTING_COMBAT` = 110 (SharedDefines.h:1047)
- `SPELL_FAILED_TARGET_AURASTATE` = 111 (SharedDefines.h:1048)
- `SPELL_FAILED_TARGET_DUELING` = 112 (SharedDefines.h:1049)
- `SPELL_FAILED_TARGET_ENEMY` = 113 (SharedDefines.h:1050)
- `SPELL_FAILED_TARGET_ENRAGED` = 114 (SharedDefines.h:1051)
- `SPELL_FAILED_TARGET_FRIENDLY` = 115 (SharedDefines.h:1052)
- `SPELL_FAILED_TARGET_IN_COMBAT` = 116 (SharedDefines.h:1053)
- `SPELL_FAILED_TARGET_IS_PLAYER` = 117 (SharedDefines.h:1054)
- `SPELL_FAILED_TARGET_IS_PLAYER_CONTROLLED` = 118 (SharedDefines.h:1055)
- `SPELL_FAILED_TARGET_NOT_DEAD` = 119 (SharedDefines.h:1056)
- `SPELL_FAILED_TARGET_NOT_IN_PARTY` = 120 (SharedDefines.h:1057)
- `SPELL_FAILED_TARGET_NOT_LOOTED` = 121 (SharedDefines.h:1058)
- `SPELL_FAILED_TARGET_NOT_PLAYER` = 122 (SharedDefines.h:1059)
- `SPELL_FAILED_TARGET_NO_POCKETS` = 123 (SharedDefines.h:1060)
- `SPELL_FAILED_TARGET_NO_WEAPONS` = 124 (SharedDefines.h:1061)
- `SPELL_FAILED_TARGET_NO_RANGED_WEAPONS` = 125 (SharedDefines.h:1062)
- `SPELL_FAILED_TARGET_UNSKINNABLE` = 126 (SharedDefines.h:1063)
- `SPELL_FAILED_THIRST_SATIATED` = 127 (SharedDefines.h:1064)
- `SPELL_FAILED_TOO_CLOSE` = 128 (SharedDefines.h:1065)
- `SPELL_FAILED_TOO_MANY_OF_ITEM` = 129 (SharedDefines.h:1066)
- `SPELL_FAILED_TOTEM_CATEGORY` = 130 (SharedDefines.h:1067)
- `SPELL_FAILED_TOTEMS` = 131 (SharedDefines.h:1068)
- `SPELL_FAILED_TRY_AGAIN` = 132 (SharedDefines.h:1069)
- `SPELL_FAILED_UNIT_NOT_BEHIND` = 133 (SharedDefines.h:1070)
- `SPELL_FAILED_UNIT_NOT_INFRONT` = 134 (SharedDefines.h:1071)
- `SPELL_FAILED_WRONG_PET_FOOD` = 135 (SharedDefines.h:1072)
- `SPELL_FAILED_NOT_WHILE_FATIGUED` = 136 (SharedDefines.h:1073)
- `SPELL_FAILED_TARGET_NOT_IN_INSTANCE` = 137 (SharedDefines.h:1074)
- `SPELL_FAILED_NOT_WHILE_TRADING` = 138 (SharedDefines.h:1075)
- `SPELL_FAILED_TARGET_NOT_IN_RAID` = 139 (SharedDefines.h:1076)
- `SPELL_FAILED_TARGET_FREEFORALL` = 140 (SharedDefines.h:1077)
- `SPELL_FAILED_NO_EDIBLE_CORPSES` = 141 (SharedDefines.h:1078)
- `SPELL_FAILED_ONLY_BATTLEGROUNDS` = 142 (SharedDefines.h:1079)
- `SPELL_FAILED_TARGET_NOT_GHOST` = 143 (SharedDefines.h:1080)
- `SPELL_FAILED_TRANSFORM_UNUSABLE` = 144 (SharedDefines.h:1081)
- `SPELL_FAILED_WRONG_WEATHER` = 145 (SharedDefines.h:1082)
- `SPELL_FAILED_DAMAGE_IMMUNE` = 146 (SharedDefines.h:1083)
- `SPELL_FAILED_PREVENTED_BY_MECHANIC` = 147 (SharedDefines.h:1084)
- `SPELL_FAILED_PLAY_TIME` = 148 (SharedDefines.h:1085)
- `SPELL_FAILED_REPUTATION` = 149 (SharedDefines.h:1086)
- `SPELL_FAILED_MIN_SKILL` = 150 (SharedDefines.h:1087)
- `SPELL_FAILED_NOT_IN_ARENA` = 151 (SharedDefines.h:1088)
- `SPELL_FAILED_NOT_ON_SHAPESHIFT` = 152 (SharedDefines.h:1089)
- `SPELL_FAILED_NOT_ON_STEALTHED` = 153 (SharedDefines.h:1090)
- `SPELL_FAILED_NOT_ON_DAMAGE_IMMUNE` = 154 (SharedDefines.h:1091)
- `SPELL_FAILED_NOT_ON_MOUNTED` = 155 (SharedDefines.h:1092)
- `SPELL_FAILED_TOO_SHALLOW` = 156 (SharedDefines.h:1093)
- `SPELL_FAILED_TARGET_NOT_IN_SANCTUARY` = 157 (SharedDefines.h:1094)
- `SPELL_FAILED_TARGET_IS_TRIVIAL` = 158 (SharedDefines.h:1095)
- `SPELL_FAILED_BM_OR_INVISGOD` = 159 (SharedDefines.h:1096)
- `SPELL_FAILED_EXPERT_RIDING_REQUIREMENT` = 160 (SharedDefines.h:1097)
- `SPELL_FAILED_ARTISAN_RIDING_REQUIREMENT` = 161 (SharedDefines.h:1098)
- `SPELL_FAILED_NOT_IDLE` = 162 (SharedDefines.h:1099)
- `SPELL_FAILED_NOT_INACTIVE` = 163 (SharedDefines.h:1100)
- `SPELL_FAILED_PARTIAL_PLAYTIME` = 164 (SharedDefines.h:1101)
- `SPELL_FAILED_NO_PLAYTIME` = 165 (SharedDefines.h:1102)
- `SPELL_FAILED_NOT_IN_BATTLEGROUND` = 166 (SharedDefines.h:1103)
- `SPELL_FAILED_NOT_IN_RAID_INSTANCE` = 167 (SharedDefines.h:1104)
- `SPELL_FAILED_ONLY_IN_ARENA` = 168 (SharedDefines.h:1105)
- `SPELL_FAILED_TARGET_LOCKED_TO_RAID_INSTANCE` = 169 (SharedDefines.h:1106)
- `SPELL_FAILED_ON_USE_ENCHANT` = 170 (SharedDefines.h:1107)
- `SPELL_FAILED_NOT_ON_GROUND` = 171 (SharedDefines.h:1108)
- `SPELL_FAILED_CUSTOM_ERROR` = 172 (SharedDefines.h:1109)
- `SPELL_FAILED_CANT_DO_THAT_RIGHT_NOW` = 173 (SharedDefines.h:1110)
- `SPELL_FAILED_TOO_MANY_SOCKETS` = 174 (SharedDefines.h:1111)
- `SPELL_FAILED_INVALID_GLYPH` = 175 (SharedDefines.h:1112)
- `SPELL_FAILED_UNIQUE_GLYPH` = 176 (SharedDefines.h:1113)
- `SPELL_FAILED_GLYPH_SOCKET_LOCKED` = 177 (SharedDefines.h:1114)
- `SPELL_FAILED_NO_VALID_TARGETS` = 178 (SharedDefines.h:1115)
- `SPELL_FAILED_ITEM_AT_MAX_CHARGES` = 179 (SharedDefines.h:1116)
- `SPELL_FAILED_NOT_IN_BARBERSHOP` = 180 (SharedDefines.h:1117)
- `SPELL_FAILED_FISHING_TOO_LOW` = 181 (SharedDefines.h:1118)
- `SPELL_FAILED_ITEM_ENCHANT_TRADE_WINDOW` = 182 (SharedDefines.h:1119)
- `SPELL_FAILED_SUMMON_PENDING` = 183 (SharedDefines.h:1120)
- `SPELL_FAILED_MAX_SOCKETS` = 184 (SharedDefines.h:1121)
- `SPELL_FAILED_PET_CAN_RENAME` = 185 (SharedDefines.h:1122)
- `SPELL_FAILED_TARGET_CANNOT_BE_RESURRECTED` = 186 (SharedDefines.h:1123)
- `SPELL_FAILED_UNKNOWN` = 187 (SharedDefines.h:1124) - actually doesn't exist in client
- `SPELL_CAST_OK` = 255 (SharedDefines.h:1126) - custom value, must not be sent to client

### SpellCustomErrors

SharedDefines.h:1129-1231, 100 values (0..99). Sent with SPELL_FAILED_CUSTOM_ERROR (172); set from scripts by SpellScript::SetCustomCastResultMessage (SpellScript.h:478). Every value is a content-specific message (quest and encounter texts); names only:

`SPELL_CUSTOM_ERROR_NONE`, `SPELL_CUSTOM_ERROR_CUSTOM_MSG`, `SPELL_CUSTOM_ERROR_ALEX_BROKE_QUEST`, `SPELL_CUSTOM_ERROR_NEED_HELPLESS_VILLAGER`, `SPELL_CUSTOM_ERROR_NEED_WARSONG_DISGUISE`, `SPELL_CUSTOM_ERROR_REQUIRES_PLAGUE_WAGON`, `SPELL_CUSTOM_ERROR_CANT_TARGET_FRIENDLY_NONPARTY`, `SPELL_CUSTOM_ERROR_NEED_CHILL_NYMPH`, `SPELL_CUSTOM_ERROR_MUST_BE_IN_ENKILAH`, `SPELL_CUSTOM_ERROR_REQUIRES_CORPSE_DUST`, `SPELL_CUSTOM_ERROR_CANT_SUMMON_GARGOYLE`, `SPELL_CUSTOM_ERROR_NEED_CORPSE_DUST_IF_NO_TARGET`, `SPELL_CUSTOM_ERROR_MUST_BE_AT_SHATTERHORN`, `SPELL_CUSTOM_ERROR_MUST_TARGET_PROTO_DRAKE_EGG`, `SPELL_CUSTOM_ERROR_MUST_BE_CLOSE_TO_TREE`, `SPELL_CUSTOM_ERROR_MUST_TARGET_TURKEY`, `SPELL_CUSTOM_ERROR_MUST_TARGET_HAWK`, `SPELL_CUSTOM_ERROR_TOO_FAR_FROM_BOUY`, `SPELL_CUSTOM_ERROR_MUST_BE_CLOSE_TO_OIL_SLICK`, `SPELL_CUSTOM_ERROR_MUST_BE_CLOSE_TO_BOUY`, `SPELL_CUSTOM_ERROR_WYRMREST_VANQUISHER`, `SPELL_CUSTOM_ERROR_MUST_TARGET_ICE_HEART_JORMUNGAR`, `SPELL_CUSTOM_ERROR_MUST_BE_CLOSE_TO_SINKHOLE`, `SPELL_CUSTOM_ERROR_REQUIRES_HAROLD_LANE`, `SPELL_CUSTOM_ERROR_REQUIRES_GAMMOTH_MAGNATAUR`, `SPELL_CUSTOM_ERROR_MUST_BE_IN_RESURRECTION_CHAMBER`, `SPELL_CUSTOM_ERROR_CANT_CALL_WINTERGARDE_HERE`, `SPELL_CUSTOM_ERROR_MUST_TARGET_WILHELM`, `SPELL_CUSTOM_ERROR_NOT_ENOUGH_HEALTH`, `SPELL_CUSTOM_ERROR_NO_NEARBY_CORPSES`, `SPELL_CUSTOM_ERROR_TOO_MANY_GHOULS`, `SPELL_CUSTOM_ERROR_GO_FURTHER_FROM_SUNDERED_SHARD`, `SPELL_CUSTOM_ERROR_MUST_BE_IN_CAT_FORM`, `SPELL_CUSTOM_ERROR_MUST_BE_DEATH_KNIGHT`, `SPELL_CUSTOM_ERROR_MUST_BE_IN_FERAL_FORM`, `SPELL_CUSTOM_ERROR_MUST_BE_NEAR_HELPLESS_VILLAGER`, `SPELL_CUSTOM_ERROR_CANT_TARGET_ELEMENTAL_MECHANICAL`, `SPELL_CUSTOM_ERROR_MUST_HAVE_USED_DALARAN_CRYSTAL`, `SPELL_CUSTOM_ERROR_YOU_ALREADY_HOLD_SOMETHING`, `SPELL_CUSTOM_ERROR_YOU_DONT_HOLD_ANYTHING`, `SPELL_CUSTOM_ERROR_MUST_BE_CLOSE_TO_VALDURAN`, `SPELL_CUSTOM_ERROR_NO_PASSENGER`, `SPELL_CUSTOM_ERROR_CANT_BUILD_MORE_VEHICLES`, `SPELL_CUSTOM_ERROR_ALREADY_CARRYING_CRUSADER`, `SPELL_CUSTOM_ERROR_CANT_DO_WHILE_ROOTED`, `SPELL_CUSTOM_ERROR_REQUIRES_NEARBY_TARGET`, `SPELL_CUSTOM_ERROR_NOTHING_TO_DISCOVER`, `SPELL_CUSTOM_ERROR_NOT_ENOUGH_TARGETS`, `SPELL_CUSTOM_ERROR_CONSTRUCT_TOO_FAR`, `SPELL_CUSTOM_ERROR_REQUIRES_GRAND_MASTER_ENGINEER`, `SPELL_CUSTOM_ERROR_CANT_USE_THAT_MOUNT`, `SPELL_CUSTOM_ERROR_NOONE_TO_EJECT`, `SPELL_CUSTOM_ERROR_TARGET_MUST_BE_BOUND`, `SPELL_CUSTOM_ERROR_TARGET_MUST_BE_UNDEAD`, `SPELL_CUSTOM_ERROR_TARGET_TOO_FAR`, `SPELL_CUSTOM_ERROR_MISSING_DARK_MATTER`, `SPELL_CUSTOM_ERROR_CANT_USE_THAT_ITEM`, `SPELL_CUSTOM_ERROR_CANT_DO_WHILE_CYCYLONED`, `SPELL_CUSTOM_ERROR_TARGET_HAS_SCROLL`, `SPELL_CUSTOM_ERROR_POISON_TOO_STRONG`, `SPELL_CUSTOM_ERROR_MUST_HAVE_LANCE_EQUIPPED`, `SPELL_CUSTOM_ERROR_MUST_BE_CLOSE_TO_MAIDEN`, `SPELL_CUSTOM_ERROR_LEARNED_EVERYTHING`, `SPELL_CUSTOM_ERROR_PET_IS_DEAD`, `SPELL_CUSTOM_ERROR_NO_VALID_TARGETS`, `SPELL_CUSTOM_ERROR_GM_ONLY`, `SPELL_CUSTOM_ERROR_REQUIRES_LEVEL_58`, `SPELL_CUSTOM_ERROR_AT_HONOR_CAP`, `SPELL_CUSTOM_ERROR_68`, `SPELL_CUSTOM_ERROR_69`, `SPELL_CUSTOM_ERROR_70`, `SPELL_CUSTOM_ERROR_71`, `SPELL_CUSTOM_ERROR_72`, `SPELL_CUSTOM_ERROR_73`, `SPELL_CUSTOM_ERROR_74`, `SPELL_CUSTOM_ERROR_MUST_HAVE_DEMONIC_CIRCLE`, `SPELL_CUSTOM_ERROR_AT_MAX_RAGE`, `SPELL_CUSTOM_ERROR_REQUIRES_350_ENGINEERING`, `SPELL_CUSTOM_ERROR_SOUL_BELONGS_TO_LICH_KING`, `SPELL_CUSTOM_ERROR_ATTENDANT_HAS_PONY`, `SPELL_CUSTOM_ERROR_80`, `SPELL_CUSTOM_ERROR_81`, `SPELL_CUSTOM_ERROR_82`, `SPELL_CUSTOM_ERROR_MUST_HAVE_FIRE_TOTEM`, `SPELL_CUSTOM_ERROR_CANT_TARGET_VAMPIRES`, `SPELL_CUSTOM_ERROR_PET_ALREADY_AT_YOUR_LEVEL`, `SPELL_CUSTOM_ERROR_MISSING_ITEM_REQUIREMENS`, `SPELL_CUSTOM_ERROR_TOO_MANY_ABOMINATIONS`, `SPELL_CUSTOM_ERROR_ALL_POTIONS_USED`, `SPELL_CUSTOM_ERROR_89`, `SPELL_CUSTOM_ERROR_REQUIRES_LEVEL_65`, `SPELL_CUSTOM_ERROR_91`, `SPELL_CUSTOM_ERROR_92`, `SPELL_CUSTOM_ERROR_93`, `SPELL_CUSTOM_ERROR_94`, `SPELL_CUSTOM_ERROR_95`, `SPELL_CUSTOM_ERROR_MAX_NUMBER_OF_RECRUITS`, `SPELL_CUSTOM_ERROR_MAX_NUMBER_OF_VOLUNTEERS`, `SPELL_CUSTOM_ERROR_FROSTMOURNE_RENDERED_RESURRECT`, `SPELL_CUSTOM_ERROR_CANT_MOUNT_WITH_SHAPESHIFT`

### AuraStateType

SharedDefines.h:1275, 19 values. A unit-level state flag raised while an aura of a given kind is on the unit, tested by CasterAuraState/TargetAuraState(Not) of a spell (SpellInfo.cpp:1850-1854). Header legend: C/T = used as caster/target required state, c/t = used as caster/target forbidden state. Commented-out values 6, 7 (alternative), 9, 11, 20, 21 are not in the enum. PER_CASTER_AURA_STATE_MASK (SharedDefines.h:1306-1307) marks CONFLAGRATE and DEADLY_POISON as states that count only for the caster who applied them. Which spell raises which state: SpellInfo::LoadAuraState (SpellInfo.cpp:1999-2074).

- `AURA_STATE_NONE` = 0 (SharedDefines.h:1279) - C   |
- `AURA_STATE_DEFENSE` = 1 (SharedDefines.h:1280) - C   |
- `AURA_STATE_HEALTHLESS_20_PERCENT` = 2 (SharedDefines.h:1281) - CcT |
- `AURA_STATE_BERSERKING` = 3 (SharedDefines.h:1282) - C T |
- `AURA_STATE_FROZEN` = 4 (SharedDefines.h:1283) - c t| frozen target
- `AURA_STATE_JUDGEMENT` = 5 (SharedDefines.h:1284) - C   |
- `AURA_STATE_HUNTER_PARRY` = 7 (SharedDefines.h:1286) - C   |
- `AURA_STATE_BANISHED` = 8 (SharedDefines.h:1288) - c t| banished
- `AURA_STATE_WARRIOR_VICTORY_RUSH` = 10 (SharedDefines.h:1290) - C   | warrior victory rush
- `AURA_STATE_FAERIE_FIRE` = 12 (SharedDefines.h:1292) - c t|
- `AURA_STATE_HEALTHLESS_35_PERCENT` = 13 (SharedDefines.h:1293) - C T |
- `AURA_STATE_CONFLAGRATE` = 14 (SharedDefines.h:1294) - T |
- `AURA_STATE_SWIFTMEND` = 15 (SharedDefines.h:1295) - T |
- `AURA_STATE_DEADLY_POISON` = 16 (SharedDefines.h:1296) - T |
- `AURA_STATE_ENRAGE` = 17 (SharedDefines.h:1297) - C   |
- `AURA_STATE_BLEEDING` = 18 (SharedDefines.h:1298) - T|
- `AURA_STATE_UNKNOWN19` = 19 (SharedDefines.h:1299) - |
- `AURA_STATE_UNKNOWN22` = 22 (SharedDefines.h:1302) - C  t| varius spells (63884, 50240)
- `AURA_STATE_HEALTH_ABOVE_75_PERCENT` = 23 (SharedDefines.h:1303) - C   |

### Mechanics

SharedDefines.h:1311, 38 values. uint32. The kind of control or condition a spell or one effect applies; used for immunity (IMMUNITY_MECHANIC), diminishing-returns grouping (SpellMgr.cpp:265-289), dispel by mechanic and positivity. MAX_MECHANIC = 37. IMMUNE_TO_MOVEMENT_IMPAIRMENT_AND_LOSS_CONTROL_MASK (SharedDefines.h:1354-1370) is the 16-mechanic set CHARM, DISORIENTED, FEAR, ROOT, SLEEP, SNARE, STUN, FREEZE, KNOCKOUT, POLYMORPH, BANISH, SHACKLE, TURN, HORROR, DAZE, SAPPED.

- `MECHANIC_NONE` = 0 (SharedDefines.h:1313)
- `MECHANIC_CHARM` = 1 (SharedDefines.h:1314)
- `MECHANIC_DISORIENTED` = 2 (SharedDefines.h:1315)
- `MECHANIC_DISARM` = 3 (SharedDefines.h:1316)
- `MECHANIC_DISTRACT` = 4 (SharedDefines.h:1317)
- `MECHANIC_FEAR` = 5 (SharedDefines.h:1318)
- `MECHANIC_GRIP` = 6 (SharedDefines.h:1319)
- `MECHANIC_ROOT` = 7 (SharedDefines.h:1320)
- `MECHANIC_SLOW_ATTACK` = 8 (SharedDefines.h:1321)
- `MECHANIC_SILENCE` = 9 (SharedDefines.h:1322)
- `MECHANIC_SLEEP` = 10 (SharedDefines.h:1323)
- `MECHANIC_SNARE` = 11 (SharedDefines.h:1324)
- `MECHANIC_STUN` = 12 (SharedDefines.h:1325)
- `MECHANIC_FREEZE` = 13 (SharedDefines.h:1326)
- `MECHANIC_KNOCKOUT` = 14 (SharedDefines.h:1327)
- `MECHANIC_BLEED` = 15 (SharedDefines.h:1328)
- `MECHANIC_BANDAGE` = 16 (SharedDefines.h:1329)
- `MECHANIC_POLYMORPH` = 17 (SharedDefines.h:1330)
- `MECHANIC_BANISH` = 18 (SharedDefines.h:1331)
- `MECHANIC_SHIELD` = 19 (SharedDefines.h:1332)
- `MECHANIC_SHACKLE` = 20 (SharedDefines.h:1333)
- `MECHANIC_MOUNT` = 21 (SharedDefines.h:1334)
- `MECHANIC_INFECTED` = 22 (SharedDefines.h:1335)
- `MECHANIC_TURN` = 23 (SharedDefines.h:1336)
- `MECHANIC_HORROR` = 24 (SharedDefines.h:1337)
- `MECHANIC_INVULNERABILITY` = 25 (SharedDefines.h:1338)
- `MECHANIC_INTERRUPT` = 26 (SharedDefines.h:1339)
- `MECHANIC_DAZE` = 27 (SharedDefines.h:1340)
- `MECHANIC_DISCOVERY` = 28 (SharedDefines.h:1341)
- `MECHANIC_IMMUNE_SHIELD` = 29 (SharedDefines.h:1342) - Divine (Blessing) Shield/Protection and Ice Block
- `MECHANIC_SAPPED` = 30 (SharedDefines.h:1343)
- `MECHANIC_ENRAGED` = 31 (SharedDefines.h:1344)
- `MECHANIC_WOUNDED` = 32 (SharedDefines.h:1345)
- `MECHANIC_INFECTED_2` = 33 (SharedDefines.h:1346)
- `MECHANIC_INFECTED_3` = 34 (SharedDefines.h:1347)
- `MECHANIC_INFECTED_4` = 35 (SharedDefines.h:1348)
- `MECHANIC_TAUNTED` = 36 (SharedDefines.h:1349)
- `MAX_MECHANIC` = 37 (SharedDefines.h:1350) - SKIP

### DispelType

SharedDefines.h:1373, 13 values. SpellInfo::Dispel. GetDispelMask (SpellInfo.cpp:1980-1987) turns DISPEL_ALL into DISPEL_ALL_MASK = MAGIC|CURSE|DISEASE|POISON (SharedDefines.h:1390), any other type into 1 << type. DISPEL_ENRAGE makes the aura raise AURA_STATE_ENRAGE (SpellInfo.cpp:2034). DISPEL_MAX = 12 closes the enum.

- `DISPEL_NONE` = 0 (SharedDefines.h:1375)
- `DISPEL_MAGIC` = 1 (SharedDefines.h:1376)
- `DISPEL_CURSE` = 2 (SharedDefines.h:1377)
- `DISPEL_DISEASE` = 3 (SharedDefines.h:1378)
- `DISPEL_POISON` = 4 (SharedDefines.h:1379)
- `DISPEL_STEALTH` = 5 (SharedDefines.h:1380)
- `DISPEL_INVISIBILITY` = 6 (SharedDefines.h:1381)
- `DISPEL_ALL` = 7 (SharedDefines.h:1382)
- `DISPEL_SPE_NPC_ONLY` = 8 (SharedDefines.h:1383)
- `DISPEL_ENRAGE` = 9 (SharedDefines.h:1384)
- `DISPEL_ZG_TICKET` = 10 (SharedDefines.h:1385)
- `DESPEL_OLD_UNUSED` = 11 (SharedDefines.h:1386)
- `DISPEL_MAX` = 12 (SharedDefines.h:1387)

### SpellImmunity

SharedDefines.h:1396, 8 values. The kinds of immunity a unit can hold (Unit::ApplySpellImmune). MAX_SPELL_IMMUNITY = 8 (SharedDefines.h:1408). Header comment (1392-1395): school, dispel and damage immunities block whole spells, effect immunities block one effect, mechanic and state immunities block aura application.

- `IMMUNITY_EFFECT` = 0 (SharedDefines.h:1398) - enum SpellEffects
- `IMMUNITY_STATE` = 1 (SharedDefines.h:1399) - enum AuraType
- `IMMUNITY_SCHOOL` = 2 (SharedDefines.h:1400) - enum SpellSchoolMask
- `IMMUNITY_DAMAGE` = 3 (SharedDefines.h:1401) - enum SpellSchoolMask
- `IMMUNITY_DISPEL` = 4 (SharedDefines.h:1402) - enum DispelType
- `IMMUNITY_MECHANIC` = 5 (SharedDefines.h:1403) - enum Mechanics
- `IMMUNITY_ID` = 6 (SharedDefines.h:1404)
- `IMMUNITY_ALLOW_ID` = 7 (SharedDefines.h:1405) - xinef: special type of immunity, npc is immune to everything except for those spells id

### Targets (implicit target types, SpellEffectInfo::TargetA/TargetB)

SharedDefines.h:1412, 105 values (1..110 with gaps; TOTAL_SPELL_TARGETS = 111). Name scheme per header comment (1410-1411): TARGET_[OBJECT_TYPE]_[REFERENCE_TYPE]_[SELECTION_TYPE]_[specifiers]. After each value: its row of SpellImplicitTargetInfo::_data (SpellInfo.cpp:211-324) as object type, reference type, selection category, check type, direction. Values 10, 12, 13, 14, 19, 109 have NYI rows and no name.

- `TARGET_UNIT_CASTER` = 1 (SharedDefines.h:1414) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:214)
- `TARGET_UNIT_NEARBY_ENEMY` = 2 (SharedDefines.h:1415) - UNIT,CASTER,NEARBY,ENEMY,NONE (SpellInfo.cpp:215)
- `TARGET_UNIT_NEARBY_ALLY` = 3 (SharedDefines.h:1416) - UNIT,CASTER,NEARBY,ALLY,NONE (SpellInfo.cpp:216)
- `TARGET_UNIT_NEARBY_PARTY` = 4 (SharedDefines.h:1417) - UNIT,CASTER,NEARBY,PARTY,NONE (SpellInfo.cpp:217)
- `TARGET_UNIT_PET` = 5 (SharedDefines.h:1418) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:218)
- `TARGET_UNIT_TARGET_ENEMY` = 6 (SharedDefines.h:1419) - UNIT,TARGET,DEFAULT,ENEMY,NONE (SpellInfo.cpp:219)
- `TARGET_UNIT_SRC_AREA_ENTRY` = 7 (SharedDefines.h:1420) - UNIT,SRC,AREA,ENTRY,NONE (SpellInfo.cpp:220)
- `TARGET_UNIT_DEST_AREA_ENTRY` = 8 (SharedDefines.h:1421) - UNIT,DEST,AREA,ENTRY,NONE (SpellInfo.cpp:221)
- `TARGET_DEST_HOME` = 9 (SharedDefines.h:1422) - DEST,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:222)
- `TARGET_UNIT_SRC_AREA_UNK_11` = 11 (SharedDefines.h:1423) - UNIT,SRC,NYI,DEFAULT,NONE (SpellInfo.cpp:224)
- `TARGET_UNIT_SRC_AREA_ENEMY` = 15 (SharedDefines.h:1424) - UNIT,SRC,AREA,ENEMY,NONE (SpellInfo.cpp:228)
- `TARGET_UNIT_DEST_AREA_ENEMY` = 16 (SharedDefines.h:1425) - UNIT,DEST,AREA,ENEMY,NONE (SpellInfo.cpp:229)
- `TARGET_DEST_DB` = 17 (SharedDefines.h:1426) - DEST,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:230)
- `TARGET_DEST_CASTER` = 18 (SharedDefines.h:1427) - DEST,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:231)
- `TARGET_UNIT_CASTER_AREA_PARTY` = 20 (SharedDefines.h:1428) - UNIT,CASTER,AREA,PARTY,NONE (SpellInfo.cpp:233)
- `TARGET_UNIT_TARGET_ALLY` = 21 (SharedDefines.h:1429) - UNIT,TARGET,DEFAULT,ALLY,NONE (SpellInfo.cpp:234)
- `TARGET_SRC_CASTER` = 22 (SharedDefines.h:1430) - SRC,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:235)
- `TARGET_GAMEOBJECT_TARGET` = 23 (SharedDefines.h:1431) - GOBJ,TARGET,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:236)
- `TARGET_UNIT_CONE_ENEMY_24` = 24 (SharedDefines.h:1432) - UNIT,CASTER,CONE,ENEMY,FRONT (SpellInfo.cpp:237)
- `TARGET_UNIT_TARGET_ANY` = 25 (SharedDefines.h:1433) - UNIT,TARGET,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:238)
- `TARGET_GAMEOBJECT_ITEM_TARGET` = 26 (SharedDefines.h:1434) - GOBJ_ITEM,TARGET,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:239)
- `TARGET_UNIT_MASTER` = 27 (SharedDefines.h:1435) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:240)
- `TARGET_DEST_DYNOBJ_ENEMY` = 28 (SharedDefines.h:1436) - DEST,DEST,DEFAULT,ENEMY,NONE (SpellInfo.cpp:241)
- `TARGET_DEST_DYNOBJ_ALLY` = 29 (SharedDefines.h:1437) - DEST,DEST,DEFAULT,ALLY,NONE (SpellInfo.cpp:242)
- `TARGET_UNIT_SRC_AREA_ALLY` = 30 (SharedDefines.h:1438) - UNIT,SRC,AREA,ALLY,NONE (SpellInfo.cpp:243)
- `TARGET_UNIT_DEST_AREA_ALLY` = 31 (SharedDefines.h:1439) - UNIT,DEST,AREA,ALLY,NONE (SpellInfo.cpp:244)
- `TARGET_DEST_CASTER_SUMMON` = 32 (SharedDefines.h:1440) - front left, doesn't use radius - DEST,CASTER,DEFAULT,DEFAULT,FRONT_LEFT (SpellInfo.cpp:245)
- `TARGET_UNIT_SRC_AREA_PARTY` = 33 (SharedDefines.h:1441) - UNIT,SRC,AREA,PARTY,NONE (SpellInfo.cpp:246)
- `TARGET_UNIT_DEST_AREA_PARTY` = 34 (SharedDefines.h:1442) - UNIT,DEST,AREA,PARTY,NONE (SpellInfo.cpp:247)
- `TARGET_UNIT_TARGET_PARTY` = 35 (SharedDefines.h:1443) - UNIT,TARGET,DEFAULT,PARTY,NONE (SpellInfo.cpp:248)
- `TARGET_DEST_CASTER_36` = 36 (SharedDefines.h:1444) - DEST,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:249)
- `TARGET_UNIT_LASTTARGET_AREA_PARTY` = 37 (SharedDefines.h:1445) - UNIT,LAST,AREA,PARTY,NONE (SpellInfo.cpp:250)
- `TARGET_UNIT_NEARBY_ENTRY` = 38 (SharedDefines.h:1446) - UNIT,CASTER,NEARBY,ENTRY,NONE (SpellInfo.cpp:251)
- `TARGET_DEST_CASTER_FISHING` = 39 (SharedDefines.h:1447) - DEST,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:252)
- `TARGET_GAMEOBJECT_NEARBY_ENTRY` = 40 (SharedDefines.h:1448) - GOBJ,CASTER,NEARBY,ENTRY,NONE (SpellInfo.cpp:253)
- `TARGET_DEST_CASTER_FRONT_RIGHT` = 41 (SharedDefines.h:1449) - DEST,CASTER,DEFAULT,DEFAULT,FRONT_RIGHT (SpellInfo.cpp:254)
- `TARGET_DEST_CASTER_BACK_RIGHT` = 42 (SharedDefines.h:1450) - DEST,CASTER,DEFAULT,DEFAULT,BACK_RIGHT (SpellInfo.cpp:255)
- `TARGET_DEST_CASTER_BACK_LEFT` = 43 (SharedDefines.h:1451) - DEST,CASTER,DEFAULT,DEFAULT,BACK_LEFT (SpellInfo.cpp:256)
- `TARGET_DEST_CASTER_FRONT_LEFT` = 44 (SharedDefines.h:1452) - DEST,CASTER,DEFAULT,DEFAULT,FRONT_LEFT (SpellInfo.cpp:257)
- `TARGET_UNIT_TARGET_CHAINHEAL_ALLY` = 45 (SharedDefines.h:1453) - UNIT,TARGET,DEFAULT,ALLY,NONE (SpellInfo.cpp:258)
- `TARGET_DEST_NEARBY_ENTRY` = 46 (SharedDefines.h:1454) - DEST,CASTER,NEARBY,ENTRY,NONE (SpellInfo.cpp:259)
- `TARGET_DEST_CASTER_FRONT` = 47 (SharedDefines.h:1455) - DEST,CASTER,DEFAULT,DEFAULT,FRONT (SpellInfo.cpp:260)
- `TARGET_DEST_CASTER_BACK` = 48 (SharedDefines.h:1456) - DEST,CASTER,DEFAULT,DEFAULT,BACK (SpellInfo.cpp:261)
- `TARGET_DEST_CASTER_RIGHT` = 49 (SharedDefines.h:1457) - DEST,CASTER,DEFAULT,DEFAULT,RIGHT (SpellInfo.cpp:262)
- `TARGET_DEST_CASTER_LEFT` = 50 (SharedDefines.h:1458) - DEST,CASTER,DEFAULT,DEFAULT,LEFT (SpellInfo.cpp:263)
- `TARGET_GAMEOBJECT_SRC_AREA` = 51 (SharedDefines.h:1459) - GOBJ,SRC,AREA,DEFAULT,NONE (SpellInfo.cpp:264)
- `TARGET_GAMEOBJECT_DEST_AREA` = 52 (SharedDefines.h:1460) - GOBJ,DEST,AREA,DEFAULT,NONE (SpellInfo.cpp:265)
- `TARGET_DEST_TARGET_ENEMY` = 53 (SharedDefines.h:1461) - DEST,TARGET,DEFAULT,ENEMY,NONE (SpellInfo.cpp:266)
- `TARGET_UNIT_CONE_ENEMY_54` = 54 (SharedDefines.h:1462) - UNIT,CASTER,CONE,ENEMY,FRONT (SpellInfo.cpp:267)
- `TARGET_DEST_CASTER_FRONT_LEAP` = 55 (SharedDefines.h:1463) - for a leap spell - DEST,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:268)
- `TARGET_UNIT_CASTER_AREA_RAID` = 56 (SharedDefines.h:1464) - UNIT,CASTER,AREA,RAID,NONE (SpellInfo.cpp:269)
- `TARGET_UNIT_TARGET_RAID` = 57 (SharedDefines.h:1465) - UNIT,TARGET,DEFAULT,RAID,NONE (SpellInfo.cpp:270)
- `TARGET_UNIT_NEARBY_RAID` = 58 (SharedDefines.h:1466) - UNIT,CASTER,NEARBY,RAID,NONE (SpellInfo.cpp:271)
- `TARGET_UNIT_CONE_ALLY` = 59 (SharedDefines.h:1467) - UNIT,CASTER,CONE,ALLY,FRONT (SpellInfo.cpp:272)
- `TARGET_UNIT_CONE_ENTRY` = 60 (SharedDefines.h:1468) - UNIT,CASTER,CONE,ENTRY,FRONT (SpellInfo.cpp:273)
- `TARGET_UNIT_TARGET_AREA_RAID_CLASS` = 61 (SharedDefines.h:1469) - UNIT,TARGET,AREA,RAID_CLASS,NONE (SpellInfo.cpp:274)
- `TARGET_UNK_62` = 62 (SharedDefines.h:1470) - NONE,NONE,NYI,DEFAULT,NONE (SpellInfo.cpp:275)
- `TARGET_DEST_TARGET_ANY` = 63 (SharedDefines.h:1471) - DEST,TARGET,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:276)
- `TARGET_DEST_TARGET_FRONT` = 64 (SharedDefines.h:1472) - DEST,TARGET,DEFAULT,DEFAULT,FRONT (SpellInfo.cpp:277)
- `TARGET_DEST_TARGET_BACK` = 65 (SharedDefines.h:1473) - DEST,TARGET,DEFAULT,DEFAULT,BACK (SpellInfo.cpp:278)
- `TARGET_DEST_TARGET_RIGHT` = 66 (SharedDefines.h:1474) - DEST,TARGET,DEFAULT,DEFAULT,RIGHT (SpellInfo.cpp:279)
- `TARGET_DEST_TARGET_LEFT` = 67 (SharedDefines.h:1475) - DEST,TARGET,DEFAULT,DEFAULT,LEFT (SpellInfo.cpp:280)
- `TARGET_DEST_TARGET_FRONT_RIGHT` = 68 (SharedDefines.h:1476) - DEST,TARGET,DEFAULT,DEFAULT,FRONT_RIGHT (SpellInfo.cpp:281)
- `TARGET_DEST_TARGET_BACK_RIGHT` = 69 (SharedDefines.h:1477) - DEST,TARGET,DEFAULT,DEFAULT,BACK_RIGHT (SpellInfo.cpp:282)
- `TARGET_DEST_TARGET_BACK_LEFT` = 70 (SharedDefines.h:1478) - DEST,TARGET,DEFAULT,DEFAULT,BACK_LEFT (SpellInfo.cpp:283)
- `TARGET_DEST_TARGET_FRONT_LEFT` = 71 (SharedDefines.h:1479) - DEST,TARGET,DEFAULT,DEFAULT,FRONT_LEFT (SpellInfo.cpp:284)
- `TARGET_DEST_CASTER_RANDOM` = 72 (SharedDefines.h:1480) - DEST,CASTER,DEFAULT,DEFAULT,RANDOM (SpellInfo.cpp:285)
- `TARGET_DEST_CASTER_RADIUS` = 73 (SharedDefines.h:1481) - DEST,CASTER,DEFAULT,DEFAULT,RANDOM (SpellInfo.cpp:286)
- `TARGET_DEST_TARGET_RANDOM` = 74 (SharedDefines.h:1482) - DEST,TARGET,DEFAULT,DEFAULT,RANDOM (SpellInfo.cpp:287)
- `TARGET_DEST_TARGET_RADIUS` = 75 (SharedDefines.h:1483) - DEST,TARGET,DEFAULT,DEFAULT,RANDOM (SpellInfo.cpp:288)
- `TARGET_DEST_CHANNEL_TARGET` = 76 (SharedDefines.h:1484) - DEST,CASTER,CHANNEL,DEFAULT,NONE (SpellInfo.cpp:289)
- `TARGET_UNIT_CHANNEL_TARGET` = 77 (SharedDefines.h:1485) - UNIT,CASTER,CHANNEL,DEFAULT,NONE (SpellInfo.cpp:290)
- `TARGET_DEST_DEST_FRONT` = 78 (SharedDefines.h:1486) - DEST,DEST,DEFAULT,DEFAULT,FRONT (SpellInfo.cpp:291)
- `TARGET_DEST_DEST_BACK` = 79 (SharedDefines.h:1487) - DEST,DEST,DEFAULT,DEFAULT,BACK (SpellInfo.cpp:292)
- `TARGET_DEST_DEST_RIGHT` = 80 (SharedDefines.h:1488) - DEST,DEST,DEFAULT,DEFAULT,RIGHT (SpellInfo.cpp:293)
- `TARGET_DEST_DEST_LEFT` = 81 (SharedDefines.h:1489) - DEST,DEST,DEFAULT,DEFAULT,LEFT (SpellInfo.cpp:294)
- `TARGET_DEST_DEST_FRONT_RIGHT` = 82 (SharedDefines.h:1490) - DEST,DEST,DEFAULT,DEFAULT,FRONT_RIGHT (SpellInfo.cpp:295)
- `TARGET_DEST_DEST_BACK_RIGHT` = 83 (SharedDefines.h:1491) - DEST,DEST,DEFAULT,DEFAULT,BACK_RIGHT (SpellInfo.cpp:296)
- `TARGET_DEST_DEST_BACK_LEFT` = 84 (SharedDefines.h:1492) - DEST,DEST,DEFAULT,DEFAULT,BACK_LEFT (SpellInfo.cpp:297)
- `TARGET_DEST_DEST_FRONT_LEFT` = 85 (SharedDefines.h:1493) - DEST,DEST,DEFAULT,DEFAULT,FRONT_LEFT (SpellInfo.cpp:298)
- `TARGET_DEST_DEST_RANDOM` = 86 (SharedDefines.h:1494) - DEST,DEST,DEFAULT,DEFAULT,RANDOM (SpellInfo.cpp:299)
- `TARGET_DEST_DEST` = 87 (SharedDefines.h:1495) - DEST,DEST,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:300)
- `TARGET_DEST_DYNOBJ_NONE` = 88 (SharedDefines.h:1496) - DEST,DEST,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:301)
- `TARGET_DEST_TRAJ` = 89 (SharedDefines.h:1497) - DEST,DEST,TRAJ,DEFAULT,NONE (SpellInfo.cpp:302)
- `TARGET_UNIT_TARGET_MINIPET` = 90 (SharedDefines.h:1498) - UNIT,TARGET,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:303)
- `TARGET_DEST_DEST_RADIUS` = 91 (SharedDefines.h:1499) - DEST,DEST,DEFAULT,DEFAULT,RANDOM (SpellInfo.cpp:304)
- `TARGET_UNIT_SUMMONER` = 92 (SharedDefines.h:1500) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:305)
- `TARGET_CORPSE_SRC_AREA_ENEMY` = 93 (SharedDefines.h:1501) - UNIT,CASTER,CONE,ENEMY,FRONT (SpellInfo.cpp:306)
- `TARGET_UNIT_VEHICLE` = 94 (SharedDefines.h:1502) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:307)
- `TARGET_UNIT_TARGET_PASSENGER` = 95 (SharedDefines.h:1503) - UNIT,TARGET,DEFAULT,PASSENGER,NONE (SpellInfo.cpp:308)
- `TARGET_UNIT_PASSENGER_0` = 96 (SharedDefines.h:1504) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:309)
- `TARGET_UNIT_PASSENGER_1` = 97 (SharedDefines.h:1505) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:310)
- `TARGET_UNIT_PASSENGER_2` = 98 (SharedDefines.h:1506) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:311)
- `TARGET_UNIT_PASSENGER_3` = 99 (SharedDefines.h:1507) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:312)
- `TARGET_UNIT_PASSENGER_4` = 100 (SharedDefines.h:1508) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:313)
- `TARGET_UNIT_PASSENGER_5` = 101 (SharedDefines.h:1509) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:314)
- `TARGET_UNIT_PASSENGER_6` = 102 (SharedDefines.h:1510) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:315)
- `TARGET_UNIT_PASSENGER_7` = 103 (SharedDefines.h:1511) - UNIT,CASTER,DEFAULT,DEFAULT,NONE (SpellInfo.cpp:316)
- `TARGET_UNIT_CONE_ENEMY_104` = 104 (SharedDefines.h:1512) - UNIT,CASTER,CONE,ENEMY,FRONT (SpellInfo.cpp:317)
- `TARGET_UNIT_UNK_105` = 105 (SharedDefines.h:1513) - 1 spell - UNIT,NONE,NYI,DEFAULT,NONE (SpellInfo.cpp:318)
- `TARGET_DEST_CHANNEL_CASTER` = 106 (SharedDefines.h:1514) - DEST,CASTER,CHANNEL,DEFAULT,NONE (SpellInfo.cpp:319)
- `TARGET_UNK_DEST_AREA_UNK_107` = 107 (SharedDefines.h:1515) - not enough info - only generic spells avalible - NONE,DEST,NYI,DEFAULT,NONE (SpellInfo.cpp:320)
- `TARGET_GAMEOBJECT_CONE` = 108 (SharedDefines.h:1516) - GOBJ,CASTER,CONE,DEFAULT,FRONT (SpellInfo.cpp:321)
- `TARGET_DEST_UNK_110` = 110 (SharedDefines.h:1517) - 1 spell - DEST,NONE,NYI,DEFAULT,NONE (SpellInfo.cpp:323)
- `TOTAL_SPELL_TARGETS` = 111 (SharedDefines.h:1518)

### SpellMissInfo

SharedDefines.h:1521, 12 values. The per-target hit result of a spell.

- `SPELL_MISS_NONE` = 0 (SharedDefines.h:1523)
- `SPELL_MISS_MISS` = 1 (SharedDefines.h:1524)
- `SPELL_MISS_RESIST` = 2 (SharedDefines.h:1525)
- `SPELL_MISS_DODGE` = 3 (SharedDefines.h:1526)
- `SPELL_MISS_PARRY` = 4 (SharedDefines.h:1527)
- `SPELL_MISS_BLOCK` = 5 (SharedDefines.h:1528)
- `SPELL_MISS_EVADE` = 6 (SharedDefines.h:1529)
- `SPELL_MISS_IMMUNE` = 7 (SharedDefines.h:1530)
- `SPELL_MISS_IMMUNE2` = 8 (SharedDefines.h:1531) - one of these 2 is MISS_TEMPIMMUNE
- `SPELL_MISS_DEFLECT` = 9 (SharedDefines.h:1532)
- `SPELL_MISS_ABSORB` = 10 (SharedDefines.h:1533)
- `SPELL_MISS_REFLECT` = 11 (SharedDefines.h:1534)

### SpellHitType

SharedDefines.h:1537, 6 values. Bit flags describing a hit in the combat log.

- `SPELL_HIT_TYPE_CRIT_DEBUG` = 0x01 (SharedDefines.h:1539)
- `SPELL_HIT_TYPE_CRIT` = 0x02 (SharedDefines.h:1540)
- `SPELL_HIT_TYPE_HIT_DEBUG` = 0x04 (SharedDefines.h:1541)
- `SPELL_HIT_TYPE_SPLIT` = 0x08 (SharedDefines.h:1542)
- `SPELL_HIT_TYPE_VICTIM_IS_ATTACKER` = 0x10 (SharedDefines.h:1543)
- `SPELL_HIT_TYPE_ATTACK_TABLE_DEBUG` = 0x20 (SharedDefines.h:1544)

### SpellDmgClass

SharedDefines.h:1547, 4 values. SpellInfo::DmgClass. Selects which proc-flag family (melee / ranged / magic / none) a spell event belongs to (ProcFlags, SpellMgr.h:106-185).

- `SPELL_DAMAGE_CLASS_NONE` = 0 (SharedDefines.h:1549)
- `SPELL_DAMAGE_CLASS_MAGIC` = 1 (SharedDefines.h:1550)
- `SPELL_DAMAGE_CLASS_MELEE` = 2 (SharedDefines.h:1551)
- `SPELL_DAMAGE_CLASS_RANGED` = 3 (SharedDefines.h:1552)

### SpellPreventionType

SharedDefines.h:1555, 3 values. SpellInfo::PreventionType. Which control state blocks the cast: silence or pacify.

- `SPELL_PREVENTION_TYPE_NONE` = 0 (SharedDefines.h:1557)
- `SPELL_PREVENTION_TYPE_SILENCE` = 1 (SharedDefines.h:1558)
- `SPELL_PREVENTION_TYPE_PACIFY` = 2 (SharedDefines.h:1559)

### DiminishingReturnsType

SharedDefines.h:3481, 3 values. Which targets a diminishing group applies to; assigned per group by GetDiminishingReturnsGroupType (SpellMgr.cpp:294-311).

- `DRTYPE_NONE` = 0 (SharedDefines.h:3483) - this spell is not diminished, but may have limited it's duration to 10s
- `DRTYPE_PLAYER` = 1 (SharedDefines.h:3484) - this spell is diminished only when applied on players
- `DRTYPE_ALL` = 2 (SharedDefines.h:3485) - this spell is diminished in every case

### DiminishingGroup

SharedDefines.h:3489, 21 values. The diminishing-returns family of a spell; assigned by GetDiminishingReturnsGroupForSpell (SpellMgr.cpp:107-292). Held per spell in SpellInfo::_diminishInfoNonTriggered/_diminishInfoTriggered (SpellInfo.h:578-579).

- `DIMINISHING_NONE` = 0 (SharedDefines.h:3491)
- `DIMINISHING_BANISH` = 1 (SharedDefines.h:3492)
- `DIMINISHING_CHARGE` = 2 (SharedDefines.h:3493)
- `DIMINISHING_OPENING_STUN` = 3 (SharedDefines.h:3494) - Cheap Shot and Pounce
- `DIMINISHING_CONTROLLED_STUN` = 4 (SharedDefines.h:3495)
- `DIMINISHING_CONTROLLED_ROOT` = 5 (SharedDefines.h:3496)
- `DIMINISHING_CYCLONE` = 6 (SharedDefines.h:3497)
- `DIMINISHING_DISARM` = 7 (SharedDefines.h:3498)
- `DIMINISHING_DISORIENT` = 8 (SharedDefines.h:3499) - Several spells where name cant be generalized.
- `DIMINISHING_ENTRAPMENT` = 9 (SharedDefines.h:3500)
- `DIMINISHING_FEAR` = 10 (SharedDefines.h:3501)
- `DIMINISHING_HORROR` = 11 (SharedDefines.h:3502)
- `DIMINISHING_MIND_CONTROL` = 12 (SharedDefines.h:3503)
- `DIMINISHING_ROOT` = 13 (SharedDefines.h:3504)
- `DIMINISHING_STUN` = 14 (SharedDefines.h:3505)
- `DIMINISHING_SCATTER_SHOT` = 15 (SharedDefines.h:3506)
- `DIMINISHING_SILENCE` = 16 (SharedDefines.h:3507)
- `DIMINISHING_SLEEP` = 17 (SharedDefines.h:3508)
- `DIMINISHING_TAUNT` = 18 (SharedDefines.h:3509)
- `DIMINISHING_LIMITONLY` = 19 (SharedDefines.h:3510)
- `DIMINISHING_DRAGONS_BREATH` = 20 (SharedDefines.h:3511)

### SpellFamilyNames

SharedDefines.h:3782, 15 values. SpellInfo::SpellFamilyName. A family plus the 96-bit SpellFamilyFlags is the address by which modifiers, procs and scripts select groups of spells (SpellInfo::IsAffected, SpellInfo.cpp:1338-1350). Values 2, 14, 16 are unused gaps.

- `SPELLFAMILY_GENERIC` = 0 (SharedDefines.h:3784)
- `SPELLFAMILY_UNK1` = 1 (SharedDefines.h:3785) - events, holidays
- `SPELLFAMILY_MAGE` = 3 (SharedDefines.h:3787)
- `SPELLFAMILY_WARRIOR` = 4 (SharedDefines.h:3788)
- `SPELLFAMILY_WARLOCK` = 5 (SharedDefines.h:3789)
- `SPELLFAMILY_PRIEST` = 6 (SharedDefines.h:3790)
- `SPELLFAMILY_DRUID` = 7 (SharedDefines.h:3791)
- `SPELLFAMILY_ROGUE` = 8 (SharedDefines.h:3792)
- `SPELLFAMILY_HUNTER` = 9 (SharedDefines.h:3793)
- `SPELLFAMILY_PALADIN` = 10 (SharedDefines.h:3794)
- `SPELLFAMILY_SHAMAN` = 11 (SharedDefines.h:3795)
- `SPELLFAMILY_UNK2` = 12 (SharedDefines.h:3796) - 2 spells (silence resistance)
- `SPELLFAMILY_POTION` = 13 (SharedDefines.h:3797)
- `SPELLFAMILY_DEATHKNIGHT` = 15 (SharedDefines.h:3799)
- `SPELLFAMILY_PET` = 17 (SharedDefines.h:3801)

### SummonCategory

SharedDefines.h:3514, 6 values. Category of a summon; read by SPELL_EFFECT_SUMMON, whose handler is outside this part.

- `SUMMON_CATEGORY_WILD` = 0 (SharedDefines.h:3516)
- `SUMMON_CATEGORY_ALLY` = 1 (SharedDefines.h:3517)
- `SUMMON_CATEGORY_PET` = 2 (SharedDefines.h:3518)
- `SUMMON_CATEGORY_PUPPET` = 3 (SharedDefines.h:3519)
- `SUMMON_CATEGORY_VEHICLE` = 4 (SharedDefines.h:3520)
- `SUMMON_CATEGORY_UNK` = 5 (SharedDefines.h:3521) - as of patch 3.3.5a only Bone Spike in Icecrown Citadel

### SummonType

SharedDefines.h:3525, 13 values. Type of a summon; handled outside this part.

- `SUMMON_TYPE_NONE` = 0 (SharedDefines.h:3527)
- `SUMMON_TYPE_PET` = 1 (SharedDefines.h:3528)
- `SUMMON_TYPE_GUARDIAN` = 2 (SharedDefines.h:3529)
- `SUMMON_TYPE_MINION` = 3 (SharedDefines.h:3530)
- `SUMMON_TYPE_TOTEM` = 4 (SharedDefines.h:3531)
- `SUMMON_TYPE_MINIPET` = 5 (SharedDefines.h:3532)
- `SUMMON_TYPE_GUARDIAN2` = 6 (SharedDefines.h:3533)
- `SUMMON_TYPE_WILD2` = 7 (SharedDefines.h:3534)
- `SUMMON_TYPE_WILD3` = 8 (SharedDefines.h:3535) - Related to phases and DK prequest line (3.3.5a)
- `SUMMON_TYPE_VEHICLE` = 9 (SharedDefines.h:3536)
- `SUMMON_TYPE_VEHICLE2` = 10 (SharedDefines.h:3537) - Oculus and Argent Tournament vehicles (3.3.5a)
- `SUMMON_TYPE_LIGHTWELL` = 11 (SharedDefines.h:3538)
- `SUMMON_TYPE_JEEVES` = 12 (SharedDefines.h:3539)

### SummonSlot

SharedDefines.h:3542, 8 values. Slots a caster keeps for summons; MAX_TOTEM_SLOT = 5, MAX_GAMEOBJECT_SLOT = 4 (SharedDefines.h:3554-3555).

- `SUMMON_SLOT_PET` = 0 (SharedDefines.h:3544)
- `SUMMON_SLOT_TOTEM_FIRE` = 1 (SharedDefines.h:3545)
- `SUMMON_SLOT_TOTEM_EARTH` = 2 (SharedDefines.h:3546)
- `SUMMON_SLOT_TOTEM_WATER` = 3 (SharedDefines.h:3547)
- `SUMMON_SLOT_TOTEM_AIR` = 4 (SharedDefines.h:3548)
- `SUMMON_SLOT_MINIPET` = 5 (SharedDefines.h:3549)
- `SUMMON_SLOT_QUEST` = 6 (SharedDefines.h:3550)
- `MAX_SUMMON_SLOT` = 7 (SharedDefines.h:3552)

### SpellInterruptFlags (SpellInfo::InterruptFlags)

SpellDefines.h:32, 6 values. What interrupts or pushes back a cast in progress.

- `SPELL_INTERRUPT_FLAG_MOVEMENT` = 0x01 (SpellDefines.h:34) - why need this for instant?
- `SPELL_INTERRUPT_FLAG_PUSH_BACK` = 0x02 (SpellDefines.h:35) - push back
- `SPELL_INTERRUPT_FLAG_UNK3` = 0x04 (SpellDefines.h:36) - any info?
- `SPELL_INTERRUPT_FLAG_INTERRUPT` = 0x08 (SpellDefines.h:37) - interrupt
- `SPELL_INTERRUPT_FLAG_ABORT_ON_DMG` = 0x10 (SpellDefines.h:38) - _complete_ interrupt on direct damage
- `SPELL_INTERRUPT_UNK` = 0x20 (SpellDefines.h:39) - unk, 564 of 727 spells having this spell start with "Glyph"

### SpellChannelInterruptFlags (SpellInfo::ChannelInterruptFlags)

SpellDefines.h:43, 2 values. Header note: the other values of the channel mask share the SpellAuraInterruptFlags bit meanings.

- `CHANNEL_INTERRUPT_FLAG_INTERRUPT` = 0x08 (SpellDefines.h:45) - interrupt
- `CHANNEL_FLAG_DELAY` = 0x4000 (SpellDefines.h:46)

### SpellAuraInterruptFlags (SpellInfo::AuraInterruptFlags)

SpellDefines.h:49, 28 values. Events that remove an applied aura of this spell. Bit 5 JUMP is commented 'removed by entering combat' in the header. AURA_INTERRUPT_FLAG_NOT_VICTIM = HITBYSPELL|TAKE_DAMAGE|DIRECT_DAMAGE (SpellDefines.h:79). LoadSpellInfoCustomAttributes adds CAST to every invisibility aura except five listed spells (SpellMgr.cpp:3277-3292).

- `AURA_INTERRUPT_FLAG_HITBYSPELL` = 0x00000001 (SpellDefines.h:51) - 0    removed when getting hit by a negative spell?
- `AURA_INTERRUPT_FLAG_TAKE_DAMAGE` = 0x00000002 (SpellDefines.h:52) - 1    removed by any damage
- `AURA_INTERRUPT_FLAG_CAST` = 0x00000004 (SpellDefines.h:53) - 2    cast any spells
- `AURA_INTERRUPT_FLAG_MOVE` = 0x00000008 (SpellDefines.h:54) - 3    removed by any movement
- `AURA_INTERRUPT_FLAG_TURNING` = 0x00000010 (SpellDefines.h:55) - 4    removed by any turning
- `AURA_INTERRUPT_FLAG_JUMP` = 0x00000020 (SpellDefines.h:56) - 5    removed by entering combat
- `AURA_INTERRUPT_FLAG_NOT_MOUNTED` = 0x00000040 (SpellDefines.h:57) - 6    removed by dismounting
- `AURA_INTERRUPT_FLAG_NOT_ABOVEWATER` = 0x00000080 (SpellDefines.h:58) - 7    removed by entering water
- `AURA_INTERRUPT_FLAG_NOT_UNDERWATER` = 0x00000100 (SpellDefines.h:59) - 8    removed by leaving water
- `AURA_INTERRUPT_FLAG_NOT_SHEATHED` = 0x00000200 (SpellDefines.h:60) - 9    removed by unsheathing
- `AURA_INTERRUPT_FLAG_TALK` = 0x00000400 (SpellDefines.h:61) - 10   talk to npc / loot? action on creature
- `AURA_INTERRUPT_FLAG_USE` = 0x00000800 (SpellDefines.h:62) - 11   mine/use/open action on gameobject
- `AURA_INTERRUPT_FLAG_MELEE_ATTACK` = 0x00001000 (SpellDefines.h:63) - 12   removed by attacking
- `AURA_INTERRUPT_FLAG_SPELL_ATTACK` = 0x00002000 (SpellDefines.h:64) - 13   ???
- `AURA_INTERRUPT_FLAG_UNK14` = 0x00004000 (SpellDefines.h:65) - 14
- `AURA_INTERRUPT_FLAG_TRANSFORM` = 0x00008000 (SpellDefines.h:66) - 15   removed by transform?
- `AURA_INTERRUPT_FLAG_UNK16` = 0x00010000 (SpellDefines.h:67) - 16
- `AURA_INTERRUPT_FLAG_MOUNT` = 0x00020000 (SpellDefines.h:68) - 17   misdirect, aspect, swim speed
- `AURA_INTERRUPT_FLAG_NOT_SEATED` = 0x00040000 (SpellDefines.h:69) - 18   removed by standing up (used by food and drink mostly and sleep/Fake Death like)
- `AURA_INTERRUPT_FLAG_CHANGE_MAP` = 0x00080000 (SpellDefines.h:70) - 19   leaving map/getting teleported
- `AURA_INTERRUPT_FLAG_IMMUNE_OR_LOST_SELECTION` = 0x00100000 (SpellDefines.h:71) - 20   removed by auras that make you invulnerable, or make other to lose selection on you
- `AURA_INTERRUPT_FLAG_UNK21` = 0x00200000 (SpellDefines.h:72) - 21
- `AURA_INTERRUPT_FLAG_TELEPORTED` = 0x00400000 (SpellDefines.h:73) - 22
- `AURA_INTERRUPT_FLAG_ENTER_PVP_COMBAT` = 0x00800000 (SpellDefines.h:74) - 23   removed by entering pvp combat
- `AURA_INTERRUPT_FLAG_DIRECT_DAMAGE` = 0x01000000 (SpellDefines.h:75) - 24   removed by any direct damage
- `AURA_INTERRUPT_FLAG_LANDING` = 0x02000000 (SpellDefines.h:76) - 25   removed by hitting the ground
- `AURA_INTERRUPT_FLAG_LEAVE_COMBAT` = 0x80000000 (SpellDefines.h:77) - 31   removed by leaving combat
- `AURA_INTERRUPT_FLAG_NOT_VICTIM` = (AURA_INTERRUPT_FLAG_HITBYSPELL | AURA_INTERRUPT_FLAG_TAKE_DAMAGE | AURA_INTERRUPT_FLAG_DIRECT_DAMAGE) [union; full expression at the cited line] (SpellDefines.h:79)

### SpellModOp

SpellDefines.h:82, 30 values. What a spell modifier (SPELL_AURA_ADD_FLAT_MODIFIER / ADD_PCT_MODIFIER, MiscValue = op) changes in the spells it affects. Value 25 is unused. MAX_SPELLMOD = 32 (SpellDefines.h:117). Users in this part: RANGE (SpellInfo.cpp:2760), RADIUS (567), COST (2902), VALUE_MULTIPLIER (537), DAMAGE_MULTIPLIER (545).

- `SPELLMOD_DAMAGE` = 0 (SpellDefines.h:84)
- `SPELLMOD_DURATION` = 1 (SpellDefines.h:85)
- `SPELLMOD_THREAT` = 2 (SpellDefines.h:86)
- `SPELLMOD_EFFECT1` = 3 (SpellDefines.h:87)
- `SPELLMOD_CHARGES` = 4 (SpellDefines.h:88)
- `SPELLMOD_RANGE` = 5 (SpellDefines.h:89)
- `SPELLMOD_RADIUS` = 6 (SpellDefines.h:90)
- `SPELLMOD_CRITICAL_CHANCE` = 7 (SpellDefines.h:91)
- `SPELLMOD_ALL_EFFECTS` = 8 (SpellDefines.h:92)
- `SPELLMOD_NOT_LOSE_CASTING_TIME` = 9 (SpellDefines.h:93)
- `SPELLMOD_CASTING_TIME` = 10 (SpellDefines.h:94)
- `SPELLMOD_COOLDOWN` = 11 (SpellDefines.h:95)
- `SPELLMOD_EFFECT2` = 12 (SpellDefines.h:96)
- `SPELLMOD_IGNORE_ARMOR` = 13 (SpellDefines.h:97)
- `SPELLMOD_COST` = 14 (SpellDefines.h:98)
- `SPELLMOD_CRIT_DAMAGE_BONUS` = 15 (SpellDefines.h:99)
- `SPELLMOD_RESIST_MISS_CHANCE` = 16 (SpellDefines.h:100)
- `SPELLMOD_JUMP_TARGETS` = 17 (SpellDefines.h:101)
- `SPELLMOD_CHANCE_OF_SUCCESS` = 18 (SpellDefines.h:102)
- `SPELLMOD_ACTIVATION_TIME` = 19 (SpellDefines.h:103)
- `SPELLMOD_DAMAGE_MULTIPLIER` = 20 (SpellDefines.h:104)
- `SPELLMOD_GLOBAL_COOLDOWN` = 21 (SpellDefines.h:105)
- `SPELLMOD_DOT` = 22 (SpellDefines.h:106)
- `SPELLMOD_EFFECT3` = 23 (SpellDefines.h:107)
- `SPELLMOD_BONUS_MULTIPLIER` = 24 (SpellDefines.h:108)
- `SPELLMOD_PROC_PER_MINUTE` = 26 (SpellDefines.h:110)
- `SPELLMOD_VALUE_MULTIPLIER` = 27 (SpellDefines.h:111)
- `SPELLMOD_RESIST_DISPEL_CHANCE` = 28 (SpellDefines.h:112)
- `SPELLMOD_CRIT_DAMAGE_BONUS_2` = 29 (SpellDefines.h:113) - one not used spell
- `SPELLMOD_SPELL_COST_REFUND_ON_FAIL` = 30 (SpellDefines.h:114)

### SpellValueMod

SpellDefines.h:119, 11 values. Per-cast overrides a caller can pass in CastSpellExtraArgs::SpellValueOverrides (SpellDefines.h:171-179, 237).

- `SPELLVALUE_BASE_POINT0` = 0 (SpellDefines.h:121)
- `SPELLVALUE_BASE_POINT1` = 1 (SpellDefines.h:122)
- `SPELLVALUE_BASE_POINT2` = 2 (SpellDefines.h:123)
- `SPELLVALUE_RADIUS_MOD` = 3 (SpellDefines.h:124)
- `SPELLVALUE_MAX_TARGETS` = 4 (SpellDefines.h:125)
- `SPELLVALUE_AURA_STACK` = 5 (SpellDefines.h:126)
- `SPELLVALUE_AURA_DURATION` = 6 (SpellDefines.h:127)
- `SPELLVALUE_FORCED_CRIT_RESULT` = 7 (SpellDefines.h:128)
- `SPELLVALUE_MISCVALUE0` = 8 (SpellDefines.h:129)
- `SPELLVALUE_MISCVALUE1` = 9 (SpellDefines.h:130)
- `SPELLVALUE_MISCVALUE2` = 10 (SpellDefines.h:131)

### SpellFacingFlags (SpellInfo::FacingCasterFlags)

SpellDefines.h:134, 1 values. Caster must face the target.

- `SPELL_FACING_FLAG_INFRONT` = 0x0001 (SpellDefines.h:136)

### TriggerCastFlags

SpellDefines.h:139, 22 values. Which checks and costs a triggered cast skips. CastSpellExtraArgs(true) means TRIGGERED_FULL_MASK (SpellDefines.h:210-211); passing an item, a triggering aura or an original caster also sets TRIGGERED_FULL_MASK (213-220). Note that FULL_MASK = 0x0007FFFF does not include IGNORE_EQUIPPED_ITEM_REQUIREMENT, NO_PERIODIC_RESET or IGNORE_EFFECTS.

- `TRIGGERED_NONE` = 0x00000000 (SpellDefines.h:141) - ! Not triggered
- `TRIGGERED_IGNORE_GCD` = 0x00000001 (SpellDefines.h:142) - ! Will ignore GCD
- `TRIGGERED_IGNORE_SPELL_AND_CATEGORY_CD` = 0x00000002 (SpellDefines.h:143) - ! Will ignore Spell and Category cooldowns
- `TRIGGERED_IGNORE_POWER_AND_REAGENT_COST` = 0x00000004 (SpellDefines.h:144) - ! Will ignore power and reagent cost
- `TRIGGERED_IGNORE_CAST_ITEM` = 0x00000008 (SpellDefines.h:145) - ! Will not take away cast item or update related achievement criteria
- `TRIGGERED_IGNORE_AURA_SCALING` = 0x00000010 (SpellDefines.h:146) - ! Will ignore aura scaling
- `TRIGGERED_IGNORE_CAST_IN_PROGRESS` = 0x00000020 (SpellDefines.h:147) - ! Will not check if a current cast is in progress
- `TRIGGERED_IGNORE_COMBO_POINTS` = 0x00000040 (SpellDefines.h:148) - ! Will ignore combo point requirement
- `TRIGGERED_CAST_DIRECTLY` = 0x00000080 (SpellDefines.h:149) - ! In Spell::prepare, will be cast directly without setting containers for executed spell
- `TRIGGERED_IGNORE_AURA_INTERRUPT_FLAGS` = 0x00000100 (SpellDefines.h:150) - ! Will ignore interruptible aura's at cast
- `TRIGGERED_IGNORE_SET_FACING` = 0x00000200 (SpellDefines.h:151) - ! Will not adjust facing to target (if any)
- `TRIGGERED_IGNORE_SHAPESHIFT` = 0x00000400 (SpellDefines.h:152) - ! Will ignore shapeshift checks
- `TRIGGERED_IGNORE_CASTER_AURASTATE` = 0x00000800 (SpellDefines.h:153) - ! Will ignore caster aura states including combat requirements and death state
- `TRIGGERED_IGNORE_CASTER_MOUNTED_OR_ON_VEHICLE` = 0x00002000 (SpellDefines.h:154) - ! Will ignore mounted/on vehicle restrictions
- `TRIGGERED_IGNORE_CASTER_AURAS` = 0x00010000 (SpellDefines.h:155) - ! Will ignore caster aura restrictions or requirements
- `TRIGGERED_DISALLOW_PROC_EVENTS` = 0x00020000 (SpellDefines.h:156) - ! Disallows proc events from triggered spell (default)
- `TRIGGERED_DONT_REPORT_CAST_ERROR` = 0x00040000 (SpellDefines.h:157) - ! Will return SPELL_FAILED_DONT_REPORT in CheckCast functions
- `TRIGGERED_FULL_MASK` = 0x0007FFFF (SpellDefines.h:158) - ! Used when doing CastSpell with triggered == true
- `TRIGGERED_IGNORE_EQUIPPED_ITEM_REQUIREMENT` = 0x00080000 (SpellDefines.h:159) - ! Will ignore equipped item requirements
- `TRIGGERED_NO_PERIODIC_RESET` = 0x00100000 (SpellDefines.h:160) - ! Periodic aura tick wont be reset on override
- `TRIGGERED_IGNORE_EFFECTS` = 0x00200000 (SpellDefines.h:161) - ! Ignore spell effects - used for ritual portals
- `TRIGGERED_FULL_DEBUG_MASK` = 0xFFFFFFFF (SpellDefines.h:162)

### SpellImmuneBlockType

SpellDefines.h:165, 2 values. 

- `SPELL_BLOCK_TYPE_ALL` = 0 (SpellDefines.h:167)
- `SPELL_BLOCK_TYPE_POSITIVE` = 1 (SpellDefines.h:168)

### SpellCastTargetFlags (SpellInfo::Targets, ExplicitTargetMask)

SpellInfo.h:44, 26 values. What explicit target a cast carries (and, for the 'not sent' rows, what validation applies to it). Masks: UNIT_MASK, GAMEOBJECT_MASK, CORPSE_MASK, ITEM_MASK (SpellInfo.h:69-73).

- `TARGET_FLAG_NONE` = 0x00000000 (SpellInfo.h:46)
- `TARGET_FLAG_UNUSED_1` = 0x00000001 (SpellInfo.h:47) - not used
- `TARGET_FLAG_UNIT` = 0x00000002 (SpellInfo.h:48) - pguid
- `TARGET_FLAG_UNIT_RAID` = 0x00000004 (SpellInfo.h:49) - not sent, used to validate target (if raid member)
- `TARGET_FLAG_UNIT_PARTY` = 0x00000008 (SpellInfo.h:50) - not sent, used to validate target (if party member)
- `TARGET_FLAG_ITEM` = 0x00000010 (SpellInfo.h:51) - pguid
- `TARGET_FLAG_SOURCE_LOCATION` = 0x00000020 (SpellInfo.h:52) - pguid, 3 float
- `TARGET_FLAG_DEST_LOCATION` = 0x00000040 (SpellInfo.h:53) - pguid, 3 float
- `TARGET_FLAG_UNIT_ENEMY` = 0x00000080 (SpellInfo.h:54) - not sent, used to validate target (if enemy)
- `TARGET_FLAG_UNIT_ALLY` = 0x00000100 (SpellInfo.h:55) - not sent, used to validate target (if ally)
- `TARGET_FLAG_CORPSE_ENEMY` = 0x00000200 (SpellInfo.h:56) - pguid
- `TARGET_FLAG_UNIT_DEAD` = 0x00000400 (SpellInfo.h:57) - not sent, used to validate target (if dead creature)
- `TARGET_FLAG_GAMEOBJECT` = 0x00000800 (SpellInfo.h:58) - pguid, used with TARGET_GAMEOBJECT_TARGET
- `TARGET_FLAG_TRADE_ITEM` = 0x00001000 (SpellInfo.h:59) - pguid
- `TARGET_FLAG_STRING` = 0x00002000 (SpellInfo.h:60) - string
- `TARGET_FLAG_GAMEOBJECT_ITEM` = 0x00004000 (SpellInfo.h:61) - not sent, used with TARGET_GAMEOBJECT_ITEM_TARGET
- `TARGET_FLAG_CORPSE_ALLY` = 0x00008000 (SpellInfo.h:62) - pguid
- `TARGET_FLAG_UNIT_MINIPET` = 0x00010000 (SpellInfo.h:63) - pguid, used to validate target (if non combat pet)
- `TARGET_FLAG_GLYPH_SLOT` = 0x00020000 (SpellInfo.h:64) - used in glyph spells
- `TARGET_FLAG_DEST_TARGET` = 0x00040000 (SpellInfo.h:65) - sometimes appears with DEST_TARGET spells (may appear or not for a given spell)
- `TARGET_FLAG_UNUSED20` = 0x00080000 (SpellInfo.h:66) - uint32 counter, loop { vec3 - screen position (?), guid }, not used so far
- `TARGET_FLAG_UNIT_PASSENGER` = 0x00100000 (SpellInfo.h:67) - guessed, used to validate target (if vehicle passenger)
- `TARGET_FLAG_UNIT_MASK` = TARGET_FLAG_UNIT | TARGET_FLAG_UNIT_RAID | TARGET_FLAG_UNIT_PARTY [union; full expression at the cited line] (SpellInfo.h:69)
- `TARGET_FLAG_GAMEOBJECT_MASK` = TARGET_FLAG_GAMEOBJECT | TARGET_FLAG_GAMEOBJECT_ITEM [union; full expression at the cited line] (SpellInfo.h:71)
- `TARGET_FLAG_CORPSE_MASK` = TARGET_FLAG_CORPSE_ALLY | TARGET_FLAG_CORPSE_ENEMY [union; full expression at the cited line] (SpellInfo.h:72)
- `TARGET_FLAG_ITEM_MASK` = TARGET_FLAG_TRADE_ITEM | TARGET_FLAG_ITEM | TARGET_FLAG_GAMEOBJECT_ITEM [union; full expression at the cited line] (SpellInfo.h:73)

### SpellTargetSelectionCategories

SpellInfo.h:76, 7 values. How targets of one implicit target type are searched: default (one fixed object), the channel target, nearest-nearby, cone, area, trajectory.

- `TARGET_SELECT_CATEGORY_NYI` = 0 (SpellInfo.h:78)
- `TARGET_SELECT_CATEGORY_DEFAULT` = 1 (SpellInfo.h:79)
- `TARGET_SELECT_CATEGORY_CHANNEL` = 2 (SpellInfo.h:80)
- `TARGET_SELECT_CATEGORY_NEARBY` = 3 (SpellInfo.h:81)
- `TARGET_SELECT_CATEGORY_CONE` = 4 (SpellInfo.h:82)
- `TARGET_SELECT_CATEGORY_AREA` = 5 (SpellInfo.h:83)
- `TARGET_SELECT_CATEGORY_TRAJ` = 6 (SpellInfo.h:84)

### SpellTargetReferenceTypes

SpellInfo.h:87, 6 values. The object a target type is measured from.

- `TARGET_REFERENCE_TYPE_NONE` = 0 (SpellInfo.h:89)
- `TARGET_REFERENCE_TYPE_CASTER` = 1 (SpellInfo.h:90)
- `TARGET_REFERENCE_TYPE_TARGET` = 2 (SpellInfo.h:91)
- `TARGET_REFERENCE_TYPE_LAST` = 3 (SpellInfo.h:92)
- `TARGET_REFERENCE_TYPE_SRC` = 4 (SpellInfo.h:93)
- `TARGET_REFERENCE_TYPE_DEST` = 5 (SpellInfo.h:94)

### SpellTargetObjectTypes

SpellInfo.h:97, 11 values. The kind of object a target type yields; CORPSE_ENEMY and CORPSE_ALLY are used only as effect target types. GetTargetFlagMask (SpellInfo.cpp:31-58) maps each to a SpellCastTargetFlags mask.

- `TARGET_OBJECT_TYPE_NONE` = 0 (SpellInfo.h:99)
- `TARGET_OBJECT_TYPE_SRC` = 1 (SpellInfo.h:100)
- `TARGET_OBJECT_TYPE_DEST` = 2 (SpellInfo.h:101)
- `TARGET_OBJECT_TYPE_UNIT` = 3 (SpellInfo.h:102)
- `TARGET_OBJECT_TYPE_UNIT_AND_DEST` = 4 (SpellInfo.h:103)
- `TARGET_OBJECT_TYPE_GOBJ` = 5 (SpellInfo.h:104)
- `TARGET_OBJECT_TYPE_GOBJ_ITEM` = 6 (SpellInfo.h:105)
- `TARGET_OBJECT_TYPE_ITEM` = 7 (SpellInfo.h:106)
- `TARGET_OBJECT_TYPE_CORPSE` = 8 (SpellInfo.h:107)
- `TARGET_OBJECT_TYPE_CORPSE_ENEMY` = 9 (SpellInfo.h:109)
- `TARGET_OBJECT_TYPE_CORPSE_ALLY` = 10 (SpellInfo.h:110)

### SpellTargetCheckTypes

SpellInfo.h:113, 9 values. Which relation to the caster a found target must have.

- `TARGET_CHECK_DEFAULT` = 0 (SpellInfo.h:115)
- `TARGET_CHECK_ENTRY` = 1 (SpellInfo.h:116)
- `TARGET_CHECK_ENEMY` = 2 (SpellInfo.h:117)
- `TARGET_CHECK_ALLY` = 3 (SpellInfo.h:118)
- `TARGET_CHECK_PARTY` = 4 (SpellInfo.h:119)
- `TARGET_CHECK_RAID` = 5 (SpellInfo.h:120)
- `TARGET_CHECK_RAID_CLASS` = 6 (SpellInfo.h:121)
- `TARGET_CHECK_PASSENGER` = 7 (SpellInfo.h:122)
- `TARGET_CHECK_CORPSE` = 8 (SpellInfo.h:123)

### SpellTargetDirectionTypes

SpellInfo.h:126, 11 values. Direction of a cone or destination offset; CalcDirectionAngle (SpellInfo.cpp:95-120) gives FRONT 0, BACK pi, RIGHT -pi/2, LEFT pi/2, the diagonals +-pi/4 and +-3pi/4, RANDOM a uniform angle.

- `TARGET_DIR_NONE` = 0 (SpellInfo.h:128)
- `TARGET_DIR_FRONT` = 1 (SpellInfo.h:129)
- `TARGET_DIR_BACK` = 2 (SpellInfo.h:130)
- `TARGET_DIR_RIGHT` = 3 (SpellInfo.h:131)
- `TARGET_DIR_LEFT` = 4 (SpellInfo.h:132)
- `TARGET_DIR_FRONT_RIGHT` = 5 (SpellInfo.h:133)
- `TARGET_DIR_BACK_RIGHT` = 6 (SpellInfo.h:134)
- `TARGET_DIR_BACK_LEFT` = 7 (SpellInfo.h:135)
- `TARGET_DIR_FRONT_LEFT` = 8 (SpellInfo.h:136)
- `TARGET_DIR_RANDOM` = 9 (SpellInfo.h:137)
- `TARGET_DIR_ENTRY` = 10 (SpellInfo.h:138)

### SpellEffectImplicitTargetTypes

SpellInfo.h:141, 3 values. Per-effect: may the effect fall back to an explicit target or the caster when its target columns give none.

- `EFFECT_IMPLICIT_TARGET_NONE` = 0 (SpellInfo.h:143)
- `EFFECT_IMPLICIT_TARGET_EXPLICIT` = 1 (SpellInfo.h:144)
- `EFFECT_IMPLICIT_TARGET_CASTER` = 2 (SpellInfo.h:145)

### SpellSpecificType

SpellInfo.h:149, 22 values. A family classification used for exclusivity (only one of a kind on a unit, or per caster). Assigned once at load by SpellInfo::LoadSpellSpecific (SpellInfo.cpp:2081-2253); exclusivity rules at SpellInfo.cpp:1406-1466.

- `SPELL_SPECIFIC_NORMAL` = 0 (SpellInfo.h:151)
- `SPELL_SPECIFIC_SEAL` = 1 (SpellInfo.h:152)
- `SPELL_SPECIFIC_AURA` = 3 (SpellInfo.h:153)
- `SPELL_SPECIFIC_STING` = 4 (SpellInfo.h:154)
- `SPELL_SPECIFIC_CURSE` = 5 (SpellInfo.h:155)
- `SPELL_SPECIFIC_ASPECT` = 6 (SpellInfo.h:156)
- `SPELL_SPECIFIC_TRACKER` = 7 (SpellInfo.h:157)
- `SPELL_SPECIFIC_WARLOCK_ARMOR` = 8 (SpellInfo.h:158)
- `SPELL_SPECIFIC_MAGE_ARMOR` = 9 (SpellInfo.h:159)
- `SPELL_SPECIFIC_ELEMENTAL_SHIELD` = 10 (SpellInfo.h:160)
- `SPELL_SPECIFIC_MAGE_POLYMORPH` = 11 (SpellInfo.h:161)
- `SPELL_SPECIFIC_JUDGEMENT` = 13 (SpellInfo.h:162)
- `SPELL_SPECIFIC_WARLOCK_CORRUPTION` = 17 (SpellInfo.h:163)
- `SPELL_SPECIFIC_FOOD` = 19 (SpellInfo.h:164)
- `SPELL_SPECIFIC_DRINK` = 20 (SpellInfo.h:165)
- `SPELL_SPECIFIC_FOOD_AND_DRINK` = 21 (SpellInfo.h:166)
- `SPELL_SPECIFIC_PRESENCE` = 22 (SpellInfo.h:167)
- `SPELL_SPECIFIC_CHARM` = 23 (SpellInfo.h:168)
- `SPELL_SPECIFIC_SCROLL` = 24 (SpellInfo.h:169)
- `SPELL_SPECIFIC_MAGE_ARCANE_BRILLANCE` = 25 (SpellInfo.h:170)
- `SPELL_SPECIFIC_PRIEST_DIVINE_SPIRIT` = 26 (SpellInfo.h:171)
- `SPELL_SPECIFIC_HAND` = 27 (SpellInfo.h:172)

### SpellCustomAttributes (SpellInfo::AttributesCu)

SpellInfo.h:175, 35 values. Server-only attributes, never in the DBC: computed in LoadSpellInfoCustomAttributes (SpellMgr.cpp:3166-3617) or read from the table spell_custom_attr. Note FORCE_AURA_SAVING = 0x20000800 shares bit 0x800 with IGNORE_EVADE and bit 0x20000000 with ONLY_ONE_AREA_AURA. SPELL_ATTR0_CU_NEGATIVE and SPELL_ATTR0_CU_POSITIVE are the three per-effect bits ORed (SpellInfo.h:211-212).

- `SPELL_ATTR0_CU_ENCHANT_PROC` = 0x00000001 (SpellInfo.h:177)
- `SPELL_ATTR0_CU_CONE_BACK` = 0x00000002 (SpellInfo.h:178)
- `SPELL_ATTR0_CU_CONE_LINE` = 0x00000004 (SpellInfo.h:179)
- `SPELL_ATTR0_CU_SHARE_DAMAGE` = 0x00000008 (SpellInfo.h:180)
- `SPELL_ATTR0_CU_NO_INITIAL_THREAT` = 0x00000010 (SpellInfo.h:181)
- `SPELL_ATTR0_CU_AURA_CC` = 0x00000020 (SpellInfo.h:182)
- `SPELL_ATTR0_CU_DONT_BREAK_STEALTH` = 0x00000040 (SpellInfo.h:183)
- `SPELL_ATTR0_CU_NO_PVP_FLAG` = 0x00000080 (SpellInfo.h:184)
- `SPELL_ATTR0_CU_DIRECT_DAMAGE` = 0x00000100 (SpellInfo.h:185)
- `SPELL_ATTR0_CU_IGNORE_BINARY` = 0x00000200 (SpellInfo.h:186)
- `SPELL_ATTR0_CU_PICKPOCKET` = 0x00000400 (SpellInfo.h:187)
- `SPELL_ATTR0_CU_IGNORE_EVADE` = 0x00000800 (SpellInfo.h:188)
- `SPELL_ATTR0_CU_NEGATIVE_EFF0` = 0x00001000 (SpellInfo.h:189)
- `SPELL_ATTR0_CU_NEGATIVE_EFF1` = 0x00002000 (SpellInfo.h:190)
- `SPELL_ATTR0_CU_NEGATIVE_EFF2` = 0x00004000 (SpellInfo.h:191)
- `SPELL_ATTR0_CU_IGNORE_ARMOR` = 0x00008000 (SpellInfo.h:192)
- `SPELL_ATTR0_CU_REQ_TARGET_FACING_CASTER` = 0x00010000 (SpellInfo.h:193)
- `SPELL_ATTR0_CU_REQ_CASTER_BEHIND_TARGET` = 0x00020000 (SpellInfo.h:194)
- `SPELL_ATTR0_CU_ALLOW_INFLIGHT_TARGET` = 0x00040000 (SpellInfo.h:195)
- `SPELL_ATTR0_CU_NEEDS_AMMO_DATA` = 0x00080000 (SpellInfo.h:196)
- `SPELL_ATTR0_CU_BINARY_SPELL` = 0x00100000 (SpellInfo.h:197)
- `SPELL_ATTR0_CU_NO_POSITIVE_TAKEN_BONUS` = 0x00200000 (SpellInfo.h:198)
- `SPELL_ATTR0_CU_SINGLE_AURA_STACK` = 0x00400000 (SpellInfo.h:199)
- `SPELL_ATTR0_CU_SCHOOLMASK_NORMAL_WITH_MAGIC` = 0x00800000 (SpellInfo.h:200)
- `SPELL_ATTR0_CU_AURA_CANNOT_BE_SAVED` = 0x01000000 (SpellInfo.h:201)
- `SPELL_ATTR0_CU_POSITIVE_EFF0` = 0x02000000 (SpellInfo.h:202)
- `SPELL_ATTR0_CU_POSITIVE_EFF1` = 0x04000000 (SpellInfo.h:203)
- `SPELL_ATTR0_CU_POSITIVE_EFF2` = 0x08000000 (SpellInfo.h:204)
- `SPELL_ATTR0_CU_FORCE_SEND_CATEGORY_COOLDOWNS` = 0x10000000 (SpellInfo.h:205)
- `SPELL_ATTR0_CU_FORCE_AURA_SAVING` = 0x20000800 (SpellInfo.h:206)
- `SPELL_ATTR0_CU_ONLY_ONE_AREA_AURA` = 0x20000000 (SpellInfo.h:207)
- `SPELL_ATTR0_CU_ENCOUNTER_REWARD` = 0x40000000 (SpellInfo.h:208)
- `SPELL_ATTR0_CU_BYPASS_MECHANIC_IMMUNITY` = 0x80000000 (SpellInfo.h:209)
- `SPELL_ATTR0_CU_NEGATIVE` = SPELL_ATTR0_CU_NEGATIVE_EFF0 | SPELL_ATTR0_CU_NEGATIVE_EFF1 | SPELL_ATTR0_CU_NEGATIVE_EFF2 [union; full expression at the cited line] (SpellInfo.h:211)
- `SPELL_ATTR0_CU_POSITIVE` = SPELL_ATTR0_CU_POSITIVE_EFF0 | SPELL_ATTR0_CU_POSITIVE_EFF1 | SPELL_ATTR0_CU_POSITIVE_EFF2 [union; full expression at the cited line] (SpellInfo.h:212)

### SpellCategories

SpellMgr.h:40, 5 values. Category ids the code tests by number.

- `SPELLCATEGORY_HEALTH_MANA_POTIONS` = 4 (SpellMgr.h:42)
- `SPELLCATEGORY_DEVOUR_MAGIC` = 12 (SpellMgr.h:43)
- `SPELLCATEGORY_JUDGEMENT` = 1210 (SpellMgr.h:44) - Judgement (seal trigger)
- `SPELLCATEGORY_FOOD` = 11 (SpellMgr.h:45)
- `SPELLCATEGORY_DRINK` = 59 (SpellMgr.h:46)

### SpellLinkedType

SpellMgr.h:97, 4 values. Encodes the trigger kind of a spell_linked_spell row into the key: trigger + type * 200000 (SpellMgr.cpp:2621-2628). Positive trigger = cast, negative = removal; positive effect = cast/apply, negative effect = remove/immunity.

- `SPELL_LINK_CAST` = 0 (SpellMgr.h:99) - +: cast; -: remove
- `SPELL_LINK_HIT` = 1 * 200000 (SpellMgr.h:100)
- `SPELL_LINK_AURA` = 2 * 200000 (SpellMgr.h:101) - +: aura; -: immune
- `SPELL_LINK_REMOVE` = 0 (SpellMgr.h:102)

### ProcFlags (SpellInfo::ProcFlags, SpellProcEntry::ProcFlags)

SpellMgr.h:106, 34 values. The event kinds on which an aura may proc, split done/taken and by damage class. Masks (SpellMgr.h:149-184): AUTO_ATTACK_PROC_FLAG_MASK, MELEE_PROC_FLAG_MASK, RANGED_PROC_FLAG_MASK, SPELL_PROC_FLAG_MASK, PERIODIC_PROC_FLAG_MASK, DONE_HIT_PROC_FLAG_MASK, TAKEN_HIT_PROC_FLAG_MASK, REQ_SPELL_PHASE_PROC_FLAG_MASK = SPELL & DONE_HIT; macro MELEE_BASED_TRIGGER_MASK (187-194).

- `PROC_FLAG_NONE` = 0x00000000 (SpellMgr.h:108)
- `PROC_FLAG_KILLED` = 0x00000001 (SpellMgr.h:110) - 00 Killed by agressor - not sure about this flag
- `PROC_FLAG_KILL` = 0x00000002 (SpellMgr.h:111) - 01 Kill target (in most cases need XP/Honor reward)
- `PROC_FLAG_DONE_MELEE_AUTO_ATTACK` = 0x00000004 (SpellMgr.h:113) - 02 Done melee auto attack
- `PROC_FLAG_TAKEN_MELEE_AUTO_ATTACK` = 0x00000008 (SpellMgr.h:114) - 03 Taken melee auto attack
- `PROC_FLAG_DONE_SPELL_MELEE_DMG_CLASS` = 0x00000010 (SpellMgr.h:116) - 04 Done attack by Spell that has dmg class melee
- `PROC_FLAG_TAKEN_SPELL_MELEE_DMG_CLASS` = 0x00000020 (SpellMgr.h:117) - 05 Taken attack by Spell that has dmg class melee
- `PROC_FLAG_DONE_RANGED_AUTO_ATTACK` = 0x00000040 (SpellMgr.h:119) - 06 Done ranged auto attack
- `PROC_FLAG_TAKEN_RANGED_AUTO_ATTACK` = 0x00000080 (SpellMgr.h:120) - 07 Taken ranged auto attack
- `PROC_FLAG_DONE_SPELL_RANGED_DMG_CLASS` = 0x00000100 (SpellMgr.h:122) - 08 Done attack by Spell that has dmg class ranged
- `PROC_FLAG_TAKEN_SPELL_RANGED_DMG_CLASS` = 0x00000200 (SpellMgr.h:123) - 09 Taken attack by Spell that has dmg class ranged
- `PROC_FLAG_DONE_SPELL_NONE_DMG_CLASS_POS` = 0x00000400 (SpellMgr.h:125) - 10 Done positive spell that has dmg class none
- `PROC_FLAG_TAKEN_SPELL_NONE_DMG_CLASS_POS` = 0x00000800 (SpellMgr.h:126) - 11 Taken positive spell that has dmg class none
- `PROC_FLAG_DONE_SPELL_NONE_DMG_CLASS_NEG` = 0x00001000 (SpellMgr.h:128) - 12 Done negative spell that has dmg class none
- `PROC_FLAG_TAKEN_SPELL_NONE_DMG_CLASS_NEG` = 0x00002000 (SpellMgr.h:129) - 13 Taken negative spell that has dmg class none
- `PROC_FLAG_DONE_SPELL_MAGIC_DMG_CLASS_POS` = 0x00004000 (SpellMgr.h:131) - 14 Done positive spell that has dmg class magic
- `PROC_FLAG_TAKEN_SPELL_MAGIC_DMG_CLASS_POS` = 0x00008000 (SpellMgr.h:132) - 15 Taken positive spell that has dmg class magic
- `PROC_FLAG_DONE_SPELL_MAGIC_DMG_CLASS_NEG` = 0x00010000 (SpellMgr.h:134) - 16 Done negative spell that has dmg class magic
- `PROC_FLAG_TAKEN_SPELL_MAGIC_DMG_CLASS_NEG` = 0x00020000 (SpellMgr.h:135) - 17 Taken negative spell that has dmg class magic
- `PROC_FLAG_DONE_PERIODIC` = 0x00040000 (SpellMgr.h:137) - 18 Successful do periodic (damage / healing)
- `PROC_FLAG_TAKEN_PERIODIC` = 0x00080000 (SpellMgr.h:138) - 19 Taken spell periodic (damage / healing)
- `PROC_FLAG_TAKEN_DAMAGE` = 0x00100000 (SpellMgr.h:140) - 20 Taken any damage
- `PROC_FLAG_DONE_TRAP_ACTIVATION` = 0x00200000 (SpellMgr.h:141) - 21 On trap activation (possibly needs name change to ON_GAMEOBJECT_CAST or USE)
- `PROC_FLAG_DONE_MAINHAND_ATTACK` = 0x00400000 (SpellMgr.h:143) - 22 Done main-hand melee attacks (spell and autoattack)
- `PROC_FLAG_DONE_OFFHAND_ATTACK` = 0x00800000 (SpellMgr.h:144) - 23 Done off-hand melee attacks (spell and autoattack)
- `PROC_FLAG_DEATH` = 0x01000000 (SpellMgr.h:146) - 24 Died in any way
- `AUTO_ATTACK_PROC_FLAG_MASK` = PROC_FLAG_DONE_MELEE_AUTO_ATTACK | PROC_FLAG_TAKEN_MELEE_AUTO_ATTACK [union; full expression at the cited line] (SpellMgr.h:149)
- `MELEE_PROC_FLAG_MASK` = PROC_FLAG_DONE_MELEE_AUTO_ATTACK | PROC_FLAG_TAKEN_MELEE_AUTO_ATTACK [union; full expression at the cited line] (SpellMgr.h:152)
- `RANGED_PROC_FLAG_MASK` = PROC_FLAG_DONE_RANGED_AUTO_ATTACK | PROC_FLAG_TAKEN_RANGED_AUTO_ATTACK [union; full expression at the cited line] (SpellMgr.h:156)
- `SPELL_PROC_FLAG_MASK` = PROC_FLAG_DONE_SPELL_MELEE_DMG_CLASS | PROC_FLAG_TAKEN_SPELL_MELEE_DMG_CLASS [union; full expression at the cited line] (SpellMgr.h:159)
- `PERIODIC_PROC_FLAG_MASK` = PROC_FLAG_DONE_PERIODIC | PROC_FLAG_TAKEN_PERIODIC [union; full expression at the cited line] (SpellMgr.h:169)
- `DONE_HIT_PROC_FLAG_MASK` = PROC_FLAG_DONE_MELEE_AUTO_ATTACK | PROC_FLAG_DONE_RANGED_AUTO_ATTACK [union; full expression at the cited line] (SpellMgr.h:171)
- `TAKEN_HIT_PROC_FLAG_MASK` = PROC_FLAG_TAKEN_MELEE_AUTO_ATTACK | PROC_FLAG_TAKEN_RANGED_AUTO_ATTACK [union; full expression at the cited line] (SpellMgr.h:178)
- `REQ_SPELL_PHASE_PROC_FLAG_MASK` = SPELL_PROC_FLAG_MASK & DONE_HIT_PROC_FLAG_MASK [union; full expression at the cited line] (SpellMgr.h:184)

### ProcFlagsExLegacy

SpellMgr.h:196, 28 values. The older extended-proc mask, still used by spell_enchant_proc_data.procEx (SpellEnchantProcEntry, SpellMgr.h:310-316). AURA_SPELL_PROC_EX_MASK (230-234) is the hit-result subset.

- `PROC_EX_NONE` = 0x0000000 (SpellMgr.h:198) - If none can tigger on Hit/Crit only (passive spells MUST defined by SpellFamily flag)
- `PROC_EX_NORMAL_HIT` = 0x0000001 (SpellMgr.h:199) - If set only from normal hit (only damage spells)
- `PROC_EX_CRITICAL_HIT` = 0x0000002 (SpellMgr.h:200)
- `PROC_EX_MISS` = 0x0000004 (SpellMgr.h:201)
- `PROC_EX_RESIST` = 0x0000008 (SpellMgr.h:202)
- `PROC_EX_DODGE` = 0x0000010 (SpellMgr.h:203)
- `PROC_EX_PARRY` = 0x0000020 (SpellMgr.h:204)
- `PROC_EX_BLOCK` = 0x0000040 (SpellMgr.h:205)
- `PROC_EX_EVADE` = 0x0000080 (SpellMgr.h:206)
- `PROC_EX_IMMUNE` = 0x0000100 (SpellMgr.h:207)
- `PROC_EX_DEFLECT` = 0x0000200 (SpellMgr.h:208)
- `PROC_EX_ABSORB` = 0x0000400 (SpellMgr.h:209)
- `PROC_EX_REFLECT` = 0x0000800 (SpellMgr.h:210)
- `PROC_EX_INTERRUPT` = 0x0001000 (SpellMgr.h:211) - Melee hit result can be Interrupt (not used)
- `PROC_EX_FULL_BLOCK` = 0x0002000 (SpellMgr.h:212) - block all attack damage
- `PROC_EX_RESERVED2` = 0x0004000 (SpellMgr.h:213)
- `PROC_EX_NOT_ACTIVE_SPELL` = 0x0008000 (SpellMgr.h:214) - Spell mustn't do damage/heal to proc
- `PROC_EX_EX_TRIGGER_ALWAYS` = 0x0010000 (SpellMgr.h:215) - If set trigger always no matter of hit result
- `PROC_EX_EX_ONE_TIME_TRIGGER` = 0x0020000 (SpellMgr.h:216) - If set trigger always but only one time (not implemented yet)
- `PROC_EX_ONLY_ACTIVE_SPELL` = 0x0040000 (SpellMgr.h:217) - Spell has to do damage/heal to proc
- `PROC_EX_NO_OVERHEAL` = 0x0080000 (SpellMgr.h:218) - Proc if heal did some work
- `PROC_EX_NO_AURA_REFRESH` = 0x0100000 (SpellMgr.h:219) - Proc if aura was not refreshed
- `PROC_EX_ONLY_FIRST_TICK` = 0x0200000 (SpellMgr.h:220) - Proc only on first tick (in case of periodic spells)
- `PROC_EX_INTERNAL_CANT_PROC` = 0x0800000 (SpellMgr.h:223)
- `PROC_EX_INTERNAL_DOT` = 0x1000000 (SpellMgr.h:224)
- `PROC_EX_INTERNAL_HOT` = 0x2000000 (SpellMgr.h:225)
- `PROC_EX_INTERNAL_TRIGGERED` = 0x4000000 (SpellMgr.h:226)
- `PROC_EX_INTERNAL_REQ_FAMILY` = 0x8000000 (SpellMgr.h:227)

### ProcFlagsSpellType

SpellMgr.h:236, 5 values. SpellProcEntry::SpellTypeMask: damage, heal, or neither.

- `PROC_SPELL_TYPE_NONE` = 0x0000000 (SpellMgr.h:238)
- `PROC_SPELL_TYPE_DAMAGE` = 0x0000001 (SpellMgr.h:239) - damage type of spell
- `PROC_SPELL_TYPE_HEAL` = 0x0000002 (SpellMgr.h:240) - heal type of spell
- `PROC_SPELL_TYPE_NO_DMG_HEAL` = 0x0000004 (SpellMgr.h:241) - other spells
- `PROC_SPELL_TYPE_MASK_ALL` = PROC_SPELL_TYPE_DAMAGE | PROC_SPELL_TYPE_HEAL | PROC_SPELL_TYPE_NO_DMG_HEAL [union; full expression at the cited line] (SpellMgr.h:242)

### ProcFlagsSpellPhase

SpellMgr.h:245, 5 values. SpellProcEntry::SpellPhaseMask: at which phase of a cast the proc is tested.

- `PROC_SPELL_PHASE_NONE` = 0x0000000 (SpellMgr.h:247)
- `PROC_SPELL_PHASE_CAST` = 0x0000001 (SpellMgr.h:248)
- `PROC_SPELL_PHASE_HIT` = 0x0000002 (SpellMgr.h:249)
- `PROC_SPELL_PHASE_FINISH` = 0x0000004 (SpellMgr.h:250)
- `PROC_SPELL_PHASE_MASK_ALL` = PROC_SPELL_PHASE_CAST | PROC_SPELL_PHASE_HIT | PROC_SPELL_PHASE_FINISH [union; full expression at the cited line] (SpellMgr.h:251)

### ProcFlagsHit

SpellMgr.h:254, 16 values. SpellProcEntry::HitMask: which hit results allow the proc; default when zero is NORMAL|CRITICAL for taken, NORMAL|CRITICAL|ABSORB for done (SpellMgr.cpp:929-939).

- `PROC_HIT_NONE` = 0x0000000 (SpellMgr.h:256) - no value - PROC_HIT_NORMAL | PROC_HIT_CRITICAL for TAKEN proc type, PROC_HIT_NORMAL | PROC_HIT_CRITICAL | PROC_HIT_ABSORB for DONE
- `PROC_HIT_NORMAL` = 0x0000001 (SpellMgr.h:257) - non-critical hits
- `PROC_HIT_CRITICAL` = 0x0000002 (SpellMgr.h:258)
- `PROC_HIT_MISS` = 0x0000004 (SpellMgr.h:259)
- `PROC_HIT_FULL_RESIST` = 0x0000008 (SpellMgr.h:260)
- `PROC_HIT_DODGE` = 0x0000010 (SpellMgr.h:261)
- `PROC_HIT_PARRY` = 0x0000020 (SpellMgr.h:262)
- `PROC_HIT_BLOCK` = 0x0000040 (SpellMgr.h:263) - partial or full block
- `PROC_HIT_EVADE` = 0x0000080 (SpellMgr.h:264)
- `PROC_HIT_IMMUNE` = 0x0000100 (SpellMgr.h:265)
- `PROC_HIT_DEFLECT` = 0x0000200 (SpellMgr.h:266)
- `PROC_HIT_ABSORB` = 0x0000400 (SpellMgr.h:267) - partial or full absorb
- `PROC_HIT_REFLECT` = 0x0000800 (SpellMgr.h:268)
- `PROC_HIT_INTERRUPT` = 0x0001000 (SpellMgr.h:269) - (not used atm)
- `PROC_HIT_FULL_BLOCK` = 0x0002000 (SpellMgr.h:270)
- `PROC_HIT_MASK_ALL` = 0x0002FFF (SpellMgr.h:271)

### ProcAttributes

SpellMgr.h:274, 7 values. SpellProcEntry::AttributesMask. Value 0x20 and 0x40 are unused.

- `PROC_ATTR_REQ_EXP_OR_HONOR` = 0x0000001 (SpellMgr.h:276) - requires proc target to give exp or honor for aura proc
- `PROC_ATTR_TRIGGERED_CAN_PROC` = 0x0000002 (SpellMgr.h:277) - aura can proc even with triggered spells
- `PROC_ATTR_REQ_MANA_COST` = 0x0000004 (SpellMgr.h:278) - requires triggering spell to have a mana cost for aura proc
- `PROC_ATTR_REQ_SPELLMOD` = 0x0000008 (SpellMgr.h:279) - requires triggering spell to be affected by proccing aura to drop charges
- `PROC_ATTR_USE_STACKS_FOR_CHARGES` = 0x0000010 (SpellMgr.h:280) - consuming proc drops a stack from proccing aura instead of charge
- `PROC_ATTR_REDUCE_PROC_60` = 0x0000080 (SpellMgr.h:281) - aura should have a reduced chance to proc if level of proc actor > 60
- `PROC_ATTR_CANT_PROC_FROM_ITEM_CAST` = 0x0000100 (SpellMgr.h:282) - do not allow aura proc if proc is caused by a spell casted by item

### EnchantProcAttributes

SpellMgr.h:304, 2 values. SpellEnchantProcEntry::attributeMask.

- `ENCHANT_PROC_ATTR_EXCLUSIVE` = 0x1 (SpellMgr.h:306) - Only one instance of that effect can be active
- `ENCHANT_PROC_ATTR_WHITE_HIT` = 0x2 (SpellMgr.h:307) - Enchant shall only proc off white hits (not abilities)

### SpellGroup

SpellMgr.h:330, 4 values. Core-defined groups; ids from the table spell_group must be above SPELL_GROUP_DB_RANGE_MIN = 1000 (SpellMgr.h:350, checked SpellMgr.cpp:1723).

- `SPELL_GROUP_NONE` = 0 (SpellMgr.h:332)
- `SPELL_GROUP_ELIXIR_BATTLE` = 1 (SpellMgr.h:333)
- `SPELL_GROUP_ELIXIR_GUARDIAN` = 2 (SpellMgr.h:334)
- `SPELL_GROUP_CORE_RANGE_MAX` = 3 (SpellMgr.h:335)

### SpellGroupStackRule

SpellMgr.h:360, 6 values. How two auras of the same group may coexist on one unit; the rule is applied outside this part (Aura stacking code in Unit/SpellAuras), selected here by CheckSpellGroupStackRules (SpellMgr.cpp:811-856).

- `SPELL_GROUP_STACK_RULE_DEFAULT` = 0 (SpellMgr.h:362)
- `SPELL_GROUP_STACK_RULE_EXCLUSIVE` = 1 (SpellMgr.h:363)
- `SPELL_GROUP_STACK_RULE_EXCLUSIVE_FROM_SAME_CASTER` = 2 (SpellMgr.h:364)
- `SPELL_GROUP_STACK_RULE_EXCLUSIVE_SAME_EFFECT` = 3 (SpellMgr.h:365)
- `SPELL_GROUP_STACK_RULE_EXCLUSIVE_HIGHEST` = 4 (SpellMgr.h:366)
- `SPELL_GROUP_STACK_RULE_MAX` = 5 (SpellMgr.h:367)

### EffectRadiusIndex

SpellMgr.h:404-463, 57 values. Names for rows of SpellRadius.dbc used by code (the radius itself is the DBC row). Names only:

`EFFECT_RADIUS_2_YARDS` = 7, `EFFECT_RADIUS_5_YARDS` = 8, `EFFECT_RADIUS_20_YARDS` = 9, `EFFECT_RADIUS_30_YARDS` = 10, `EFFECT_RADIUS_45_YARDS` = 11, `EFFECT_RADIUS_100_YARDS` = 12, `EFFECT_RADIUS_10_YARDS` = 13, `EFFECT_RADIUS_8_YARDS` = 14, `EFFECT_RADIUS_3_YARDS` = 15, `EFFECT_RADIUS_1_YARD` = 16, `EFFECT_RADIUS_13_YARDS` = 17, `EFFECT_RADIUS_15_YARDS` = 18, `EFFECT_RADIUS_18_YARDS` = 19, `EFFECT_RADIUS_25_YARDS` = 20, `EFFECT_RADIUS_35_YARDS` = 21, `EFFECT_RADIUS_200_YARDS` = 22, `EFFECT_RADIUS_40_YARDS` = 23, `EFFECT_RADIUS_65_YARDS` = 24, `EFFECT_RADIUS_70_YARDS` = 25, `EFFECT_RADIUS_4_YARDS` = 26, `EFFECT_RADIUS_50_YARDS` = 27, `EFFECT_RADIUS_50000_YARDS` = 28, `EFFECT_RADIUS_6_YARDS` = 29, `EFFECT_RADIUS_500_YARDS` = 30, `EFFECT_RADIUS_80_YARDS` = 31, `EFFECT_RADIUS_12_YARDS` = 32, `EFFECT_RADIUS_99_YARDS` = 33, `EFFECT_RADIUS_55_YARDS` = 35, `EFFECT_RADIUS_0_YARDS` = 36, `EFFECT_RADIUS_7_YARDS` = 37, `EFFECT_RADIUS_21_YARDS` = 38, `EFFECT_RADIUS_34_YARDS` = 39, `EFFECT_RADIUS_9_YARDS` = 40, `EFFECT_RADIUS_150_YARDS` = 41, `EFFECT_RADIUS_11_YARDS` = 42, `EFFECT_RADIUS_16_YARDS` = 43, `EFFECT_RADIUS_0_5_YARDS` = 44, `EFFECT_RADIUS_10_YARDS_2` = 45, `EFFECT_RADIUS_5_YARDS_2` = 46, `EFFECT_RADIUS_15_YARDS_2` = 47, `EFFECT_RADIUS_60_YARDS` = 48, `EFFECT_RADIUS_90_YARDS` = 49, `EFFECT_RADIUS_15_YARDS_3` = 50, `EFFECT_RADIUS_60_YARDS_2` = 51, `EFFECT_RADIUS_5_YARDS_3` = 52, `EFFECT_RADIUS_60_YARDS_3` = 53, `EFFECT_RADIUS_50000_YARDS_2` = 54, `EFFECT_RADIUS_130_YARDS` = 55, `EFFECT_RADIUS_38_YARDS` = 56, `EFFECT_RADIUS_45_YARDS_2` = 57, `EFFECT_RADIUS_32_YARDS` = 59, `EFFECT_RADIUS_44_YARDS` = 60, `EFFECT_RADIUS_14_YARDS` = 61, `EFFECT_RADIUS_47_YARDS` = 62, `EFFECT_RADIUS_23_YARDS` = 63, `EFFECT_RADIUS_3_5_YARDS` = 64, `EFFECT_RADIUS_80_YARDS_2` = 65

### ICCBuff

SpellMgr.h:516, 3 values. Content constants.

- `ICC_AREA` = 4812 (SpellMgr.h:518)
- `ICC_RACEMASK_HORDE` = 690 (SpellMgr.h:519)
- `ICC_RACEMASK_ALLIANCE` = 1101 (SpellMgr.h:520)

### SpellScriptState

SpellScript.h:45, 4 values. Lifecycle state of a script object; SPELL_SCRIPT_STATE_END = UNLOADING + 1 (SpellScript.h:52) is where the hook-type numbering starts.

- `SPELL_SCRIPT_STATE_NONE` = 0 (SpellScript.h:47)
- `SPELL_SCRIPT_STATE_REGISTRATION` = 1 (SpellScript.h:48)
- `SPELL_SCRIPT_STATE_LOADING` = 2 (SpellScript.h:49)
- `SPELL_SCRIPT_STATE_UNLOADING` = 3 (SpellScript.h:50)

### SpellScriptHookType

SpellScript.h:157, 14 values. Which SpellScript hook is executing; checked at run time so that accessors only work in hooks where they mean something (SpellScript.cpp:374-399).

- `SPELL_SCRIPT_HOOK_EFFECT_LAUNCH` = SPELL_SCRIPT_STATE_END (SpellScript.h:159)
- `SPELL_SCRIPT_HOOK_EFFECT_LAUNCH_TARGET` = 0 (SpellScript.h:160)
- `SPELL_SCRIPT_HOOK_EFFECT_HIT` = 1 (SpellScript.h:161)
- `SPELL_SCRIPT_HOOK_EFFECT_HIT_TARGET` = 2 (SpellScript.h:162)
- `SPELL_SCRIPT_HOOK_BEFORE_HIT` = 3 (SpellScript.h:163)
- `SPELL_SCRIPT_HOOK_HIT` = 4 (SpellScript.h:164)
- `SPELL_SCRIPT_HOOK_AFTER_HIT` = 5 (SpellScript.h:165)
- `SPELL_SCRIPT_HOOK_OBJECT_AREA_TARGET_SELECT` = 6 (SpellScript.h:166)
- `SPELL_SCRIPT_HOOK_OBJECT_TARGET_SELECT` = 7 (SpellScript.h:167)
- `SPELL_SCRIPT_HOOK_DESTINATION_TARGET_SELECT` = 8 (SpellScript.h:168)
- `SPELL_SCRIPT_HOOK_CHECK_CAST` = 9 (SpellScript.h:169)
- `SPELL_SCRIPT_HOOK_BEFORE_CAST` = 10 (SpellScript.h:170)
- `SPELL_SCRIPT_HOOK_ON_CAST` = 11 (SpellScript.h:171)
- `SPELL_SCRIPT_HOOK_AFTER_CAST` = 12 (SpellScript.h:172)

### AuraScriptHookType

SpellScript.h:482, 26 values. Which AuraScript hook is executing.

- `AURA_SCRIPT_HOOK_EFFECT_APPLY` = SPELL_SCRIPT_STATE_END (SpellScript.h:484)
- `AURA_SCRIPT_HOOK_EFFECT_AFTER_APPLY` = 0 (SpellScript.h:485)
- `AURA_SCRIPT_HOOK_EFFECT_REMOVE` = 1 (SpellScript.h:486)
- `AURA_SCRIPT_HOOK_EFFECT_AFTER_REMOVE` = 2 (SpellScript.h:487)
- `AURA_SCRIPT_HOOK_EFFECT_PERIODIC` = 3 (SpellScript.h:488)
- `AURA_SCRIPT_HOOK_EFFECT_UPDATE_PERIODIC` = 4 (SpellScript.h:489)
- `AURA_SCRIPT_HOOK_EFFECT_CALC_AMOUNT` = 5 (SpellScript.h:490)
- `AURA_SCRIPT_HOOK_EFFECT_CALC_PERIODIC` = 6 (SpellScript.h:491)
- `AURA_SCRIPT_HOOK_EFFECT_CALC_SPELLMOD` = 7 (SpellScript.h:492)
- `AURA_SCRIPT_HOOK_EFFECT_ABSORB` = 8 (SpellScript.h:493)
- `AURA_SCRIPT_HOOK_EFFECT_AFTER_ABSORB` = 9 (SpellScript.h:494)
- `AURA_SCRIPT_HOOK_EFFECT_MANASHIELD` = 10 (SpellScript.h:495)
- `AURA_SCRIPT_HOOK_EFFECT_AFTER_MANASHIELD` = 11 (SpellScript.h:496)
- `AURA_SCRIPT_HOOK_EFFECT_SPLIT` = 12 (SpellScript.h:497)
- `AURA_SCRIPT_HOOK_CHECK_AREA_TARGET` = 13 (SpellScript.h:498)
- `AURA_SCRIPT_HOOK_DISPEL` = 14 (SpellScript.h:499)
- `AURA_SCRIPT_HOOK_AFTER_DISPEL` = 15 (SpellScript.h:500)
- `AURA_SCRIPT_HOOK_CHECK_PROC` = 16 (SpellScript.h:502)
- `AURA_SCRIPT_HOOK_CHECK_EFFECT_PROC` = 17 (SpellScript.h:503)
- `AURA_SCRIPT_HOOK_AFTER_CHECK_PROC` = 18 (SpellScript.h:504)
- `AURA_SCRIPT_HOOK_PREPARE_PROC` = 19 (SpellScript.h:505)
- `AURA_SCRIPT_HOOK_PROC` = 20 (SpellScript.h:506)
- `AURA_SCRIPT_HOOK_EFFECT_PROC` = 21 (SpellScript.h:507)
- `AURA_SCRIPT_HOOK_EFFECT_AFTER_PROC` = 22 (SpellScript.h:508)
- `AURA_SCRIPT_HOOK_AFTER_PROC` = 23 (SpellScript.h:509)
- `AURA_SCRIPT_HOOK_REMOVE,*/` = 24 (SpellScript.h:511)

## 3. The order of work

### 3.1 Load: how a spell definition comes to exist (World.cpp:407-698)

Each step is a `SpellMgr` loader called by `World::SetInitialWorldSettings` in this order:

1. `LoadSpellInfoStore` (World.cpp:407; SpellMgr.cpp:3022) - one `new SpellInfo(SpellEntry)` per row of
   `sSpellStore` (Spell.dbc), stored in `mSpellInfoMap` by id; then `LoadCreatureImmunities`
   (table `creature_immunities`).
2. `LoadSpellCooldownOverrides` (World.cpp:410; SpellMgr.cpp:3053) - table `spell_cooldown_overrides`.
3. `LoadSpellInfoCorrections` (World.cpp:413; SpellInfoCorrections.cpp:39) - hard-coded per-id field
   overrides (see the preamble).
4. `LoadSpellRanks` (World.cpp:416; SpellMgr.cpp:1279) - table `spell_ranks` -> `SpellChainNode`s, and
   `SpellInfo::ChainEntry`. (`LoadSpellTalentRanks`, SpellMgr.cpp:1218, builds talent chains from Talent.dbc.)
5. `LoadSpellSpecificAndAuraState` (World.cpp:419; SpellMgr.cpp:3112) - per spell `LoadSpellSpecific`
   (SpellInfo.cpp:2081) and `LoadAuraState` (SpellInfo.cpp:1999).
6. `LoadSkillLineAbilityMap` (World.cpp:422; SpellMgr.cpp:2413) - SkillLineAbility.dbc.
7. `LoadSpellInfoCustomAttributes` (World.cpp:425; SpellMgr.cpp:3166) - table `spell_custom_attr`, then the
   derived custom attributes (section 4.1), `_InitializeExplicitTargetMask`, cooldown overrides, the script
   hook `OnLoadSpellCustomAttr` (SpellMgr.cpp:3574), and the binary-spell clean-up pass (3578-3614).
8. `LoadSpellJumpDistances` (World.cpp:428; SpellMgr.cpp:3130) - table `spell_jump_distance`.
9. `LoadSpellInfoImmunities` (World.cpp:431; SpellMgr.cpp:3619) - per spell `_LoadImmunityInfo`.
10. `LoadSpellRequired` (494; SpellMgr.cpp:1390) - `spell_required`.
11. `LoadSpellGroups` (497; 1700) - `spell_group`.
12. `LoadSpellLearnSkills` (500; 1455) - from DBC effects SKILL.
13. `LoadSpellProcs` (503; 2006) - `spell_proc` plus procs generated from DBC (section 4.5).
14. `LoadSpellBonuses` (506; 2295) - `spell_bonus_data`.
15. `LoadSpellThreats` (509; 2336) - `spell_threat`.
16. `LoadSpellMixology` (512; 2377) - `spell_mixology`.
17. `LoadSpellGroupStackRules` (515; 1781) - `spell_group_stack_rules`.
18. `LoadSpellEnchantProcData` (521; 2539) - `spell_enchant_proc_data`.
19. `LoadPetLevelupSpellMap` (581; 2637), `LoadPetDefaultSpells` (584; 2731).
20. `LoadSpellAreas` (653; 2811) - `spell_area`.
21. `LoadSpellPetAuras` (686; 2435) - `spell_pet_auras`.
22. `LoadSpellTargetPositions` (689; 1508) - `spell_target_position`.
23. `LoadSpellCones` (692; 1613) - `spell_cone`.
24. `LoadEnchantCustomAttr` (695; 2498) - from DBC enchant data.
25. `LoadSpellLinked` (698; 2584) - `spell_linked_spell`.
26. `ObjectMgr::LoadSpellScriptNames` (World.cpp:872) and `ValidateSpellScripts` (887) - table
    `spell_script_names`, binding scripts to spell ids.
27. `ObjectMgr::InitializeSpellInfoPrecomputedData` (World.cpp:897; ObjectMgr.cpp:6458-6468) - for every
    SpellInfo: `SetStackableWithRanks(ComputeIsStackableWithRanks())`, `SetCritCapable(ComputeIsCritCapable())`,
    `SetSpellValid(SpellMgr::ComputeIsSpellValid(spell, false))`.

After this the SpellInfo store is read-only for the life of the process.

### 3.2 The SpellInfo constructor (SpellInfo.cpp:790-882)

Copies each DBC column into the fields of section 1; resolves the DBC index columns into store pointers
(CategoryEntry, CastTimeEntry, DurationEntry, RangeEntry, RuneCostID); builds the three SpellEffectInfo
(each resolving RadiusEntry and its two SpellImplicitTargetInfo); sets `ChainEntry = nullptr`,
`ExplicitTargetMask = 0`, and the defaults `_isStackableWithRanks = false`, `_isSpellValid = true`,
`_isCritCapable = false`, `_requireCooldownInfo = false`, `JumpDistance = 0`. The three flags are computed
later, at load step 27.

### 3.3 What a cast asks of the definition

The cast itself (Spell::prepare / CheckCast / cast / handle_immediate) is outside this part. The
definition answers these questions, each a function of SpellInfo:

1. May the caster cast it in this form? `CheckShapeshift(form)` (SpellInfo.cpp:1468-1521): a talent spell that
   learns a spell passes; the form bit in `StancesNot` fails (NOT_SHAPESHIFT); the form bit in `Stances`
   passes; a form without SHAPESHIFT_FLAG_STANCE counts as shifted: then ATTR0_NOT_SHAPESHIFTED fails
   (NOT_SHAPESHIFT) and nonzero Stances fails (ONLY_SHAPESHIFT); unshifted, nonzero Stances without
   ATTR2_ALLOW_WHILE_NOT_SHAPESHIFTED fails (ONLY_SHAPESHIFT); a form flagged
   CAN_ONLY_CAST_SHAPESHIFT_SPELLS fails every spell whose Stances lack it.
2. May it be cast here? `CheckLocation(map, zone, area, player)` (SpellInfo.cpp:1523-1614): AreaGroup
   membership (INCORRECT_AREA); ATTR4_ONLY_FLYING_AREAS (INCORRECT_AREA); ATTR6_NOT_IN_RAID_INSTANCES
   (NOT_IN_RAID_INSTANCE); the `spell_area` rows of the spell through IsFitToRequirements (INCORRECT_AREA /
   REQUIRES_AREA); then per-effect and per-aura map checks (INCORRECT_AREA / REQUIRES_AREA).
3. Is the explicit target acceptable? `CheckExplicitTarget(caster, target, item)` (SpellInfo.cpp:1870-1904):
   the ExplicitTargetMask's ENEMY / ALLY / PARTY / RAID / MINIPET / PASSENGER flags against the relation.
4. Is each target acceptable? `CheckTarget(caster, target, implicit)` (SpellInfo.cpp:1677-1868), in this
   order, each failure a SpellCastResult: ATTR1_EXCLUDE_CASTER (BAD_TARGETS); phase, unless
   ATTR6_IGNORE_PHASE_SHIFT (BAD_TARGETS); ATTR1_ONLY_PEACEFUL_TARGETS (TARGET_AFFECTING_COMBAT);
   ATTR3_NOT_ON_AOE_IMMUNE against AoE-immune units (BAD_TARGETS); ATTR3_ONLY_ON_GHOSTS (TARGET_NOT_GHOST);
   ATTR2_CANNOT_CAST_ON_TAPPED (CANT_CAST_ON_TAPPED); CU_PICKPOCKET (TARGET_NO_POCKETS); disarm without a
   weapon (TARGET_NO_WEAPONS); corpse handling; ATTR5_NOT_ON_PLAYER (TARGET_IS_PLAYER); ATTR3_ONLY_ON_PLAYER
   (TARGET_NOT_PLAYER); ATTR5_NOT_ON_PLAYER_CONTROLLED_NPC (TARGET_IS_PLAYER_CONTROLLED); dead targets
   (TARGETS_DEAD); ATTR6_DO_NOT_CHAIN_TO_CROWD_CONTROLLED_TARGETS for implicit targets (BAD_TARGETS);
   untargetable units unless ATTR6_CAN_TARGET_UNTARGETABLE (BAD_TARGETS); creature type
   (CheckTargetCreatureType, :1906); GM / invisible gods (BM_OR_INVISGOD); in-flight targets unless
   CU_ALLOW_INFLIGHT_TARGET (BAD_TARGETS); `TargetAuraState` / `TargetAuraStateNot` (TARGET_AURASTATE);
   `TargetAuraSpell` / `ExcludeTargetAuraSpell`; resurrection prevented unless
   ATTR7_BYPASS_NO_RESURRECTION_AURA (TARGET_CANNOT_BE_RESURRECTED).
5. What does it cost? `CalcPowerCost(caster, schoolMask)` (SpellInfo.cpp:2829-2920), section 4.8.
6. How long is the cast? `CalcCastTime(level, spell)` (SpellInfo.cpp:2778-2792): CastTimeEntry's time;
   +500 ms for a ranged-slot spell that is not auto-repeat; then the caster's ModSpellCastTime.
7. How far? `GetMinRange/GetMaxRange(positive, caster, spell)` (SpellInfo.cpp:2741-2762): index [1]
   (friendly) when positive, else [0] (hostile); max range modified by SPELLMOD_RANGE.
8. How long does it last? `GetDuration` / `GetMaxDuration` (SpellInfo.cpp:2764-2776): Duration[0] and
   Duration[2]; -1 means no end.
9. How many ticks? `GetMaxTicks` (SpellInfo.cpp:2794-2822): 1 when the duration is 0; otherwise the duration
   (capped at 30000) / Amplitude of the first APPLY_AURA effect that is PERIODIC_DAMAGE, PERIODIC_HEAL,
   PERIODIC_LEECH or PERIODIC_TRIGGER_SPELL_FROM_CLIENT with an amplitude; 6 when none.
10. What is the cooldown? `GetRecoveryTime` (SpellInfo.cpp:2824-2827): max(RecoveryTime,
    CategoryRecoveryTime).
11. Which targets does each effect take? TargetA/TargetB through SpellImplicitTargetInfo's table (section 2,
    Targets): object type, reference, selection category, check, direction; `CalcRadius` (section 4.9)
    for area selections; `MaxAffectedTargets` caps the count.
12. What value does each effect carry? `SpellEffectInfo::CalcValue` (section 3.4).

### 3.4 The value of one effect (SpellEffectInfo::CalcValue, SpellInfo.cpp:409-523)

1. `basePoints` = the override passed in, else `BasePoints`.
2. Level scaling (unit caster, `RealPointsPerLevel` nonzero): level = caster level, lowered to `MaxLevel` if
   above it (MaxLevel > 0) or raised to `BaseLevel` if below it, minus max(BaseLevel, SpellLevel);
   basePoints += level * RealPointsPerLevel.
3. Random spread (the code says: as of patch 3.3.3): `DieSides` 0 adds nothing; 1 adds 1; otherwise a roll
   of 1..DieSides (or DieSides..1 when negative) is added.
4. Combo points: + `PointsPerComboPoint` * the caster's combo points (players).
5. `ApplyEffectModifiers` of the caster's spell modifiers on the value (per effect index, SPELLMOD_EFFECT1..3
   and ALL_EFFECTS).
6. Creature scaling: when the caster is not player-controlled, the spell has a SpellLevel different from the
   caster's level, RealPointsPerLevel is 0 and ATTR0_SCALES_WITH_CREATURE_LEVEL is set, and the effect is one
   of SCHOOL_DAMAGE, DUMMY, POWER_DRAIN, HEALTH_LEECH, HEAL, WEAPON_DAMAGE, POWER_BURN, SCRIPT_EFFECT,
   NORMALIZED_WEAPON_DMG, FORCE_CAST_WITH_VALUE, TRIGGER_SPELL_WITH_VALUE, TRIGGER_MISSILE_SPELL_WITH_VALUE, or
   the aura is PERIODIC_DAMAGE, DUMMY, PERIODIC_HEAL, DAMAGE_SHIELD, PROC_TRIGGER_DAMAGE, PERIODIC_LEECH,
   PERIODIC_MANA_LEECH, SCHOOL_ABSORB, PERIODIC_TRIGGER_SPELL_WITH_VALUE (minus a triggered-spell exclusion at
   :505), the value is multiplied by CreatureBaseStats BaseDamage at the caster's level / at the spell's level,
   for the creature's class and expansion.
7. `CalcBaseValue` (:525) is the base without the roll; `CalcValueMultiplier` (:533) is ValueMultiplier
   modified by SPELLMOD_VALUE_MULTIPLIER; `CalcDamageMultiplier` (:541) is DamageMultiplier modified by
   SPELLMOD_DAMAGE_MULTIPLIER.

### 3.5 The script hooks around a cast (SpellScript.h:366-380)

The documented order of the SpellScript hooks in one cast:

1. `BeforeCast`
2. `OnCheckCast` (may return a SpellCastResult)
3. target selection: `OnObjectAreaTargetSelect`, `OnObjectTargetSelect`, `OnDestinationTargetSelect`
4. `OnCast`
5. `AfterCast`
6. `OnEffectLaunch` (once per effect, at launch)
7. `OnEffectLaunchTarget` (per effect and target, at launch)
8. `OnEffectHit` (per effect, when the spell hits its destination)
9. `BeforeHit` (per target, with the miss result)
10. `OnEffectHitTarget` (per effect and target)
11. `OnHit`
12. `AfterHit`

An effect hook may call `PreventHitEffect` (no handler at all for that effect) or `PreventHitDefaultEffect`
(the default handler is skipped, the script runs) (SpellScript.cpp:595-614). Hit damage and heal can be
read and changed only in the hit phase (SpellScript.cpp:374-399, 519-560).

The AuraScript hooks (AuraScriptHookType, section 2) are called by the aura code: apply / after-apply,
remove / after-remove, periodic and update-periodic, calc-amount / calc-periodic / calc-spellmod, absorb /
after-absorb, mana-shield / after-mana-shield, split, check-area-target, dispel / after-dispel, and the proc
sequence check-proc -> check-effect-proc -> after-check-proc -> prepare-proc -> proc -> effect-proc ->
effect-after-proc -> after-proc. `PreventDefaultAction` is legal only in APPLY, REMOVE, PERIODIC, ABSORB,
SPLIT, PREPARE_PROC, PROC and EFFECT_PROC hooks (SpellScript.cpp:1005).

### 3.6 Script registration and validation (SpellScript.cpp)

1. `_Register` runs the script's `Register()` with state REGISTRATION, filling the hook lists.
2. `_Validate` (SpellScript.cpp:316; AuraScript at :667) checks every effect hook against the SpellInfo: the
   effect-index mask (`GetAffectedEffectsMask`, :78; EFFECT_ALL = every slot, EFFECT_FIRST_FOUND = the first
   matching slot) must match at least one effect whose name passes the check (an effect name of 0 matches an
   empty slot; SPELL_EFFECT_ANY / SPELL_AURA_ANY match any non-empty slot; :122-170). A mismatch is logged.
3. `_Load` calls `Load()` with state LOADING; returning false drops the script for this spell.
4. On each call the script's state is pushed and popped on a stack (`_PrepareScriptCall`,
   `_FinishScriptCall`, :969) so accessors know which hook is running.

### 3.7 Immunity grant (SpellInfo::ApplyAllSpellImmunitiesTo, SpellInfo.cpp:2515-2603)

Called when an effect that grants immunity is applied or removed, with the effect's ImmunityInfo, in this
order: SchoolImmuneMask -> IMMUNITY_SCHOOL, and with ATTR1_IMMUNITY_PURGES_EFFECT (on apply) removal of applied
auras that are not this spell, not passive, of an immune school, dispellable (CanDispelAura), and - unless
ATTR1_IMMUNITY_TO_HOSTILE_AND_FRIENDLY_EFFECTS - not cast by a unit friendly to the target;
MechanicImmuneMask -> IMMUNITY_MECHANIC per mechanic, purging auras with those mechanics; DispelImmuneMask ->
IMMUNITY_DISPEL, purging auras whose Dispel equals the mask value; DamageSchoolMask -> IMMUNITY_DAMAGE;
each AuraTypeImmune -> IMMUNITY_STATE, purging auras having that aura type; each SpellEffectImmune ->
IMMUNITY_EFFECT.

## 4. The rules

### 4.1 Positive and negative (SpellInfo.cpp:3057-3295, SpellMgr.cpp:3460-3465)

Positivity is computed once at load and stored as custom attributes: for each effect, if
`_IsPositiveEffect(i, false)` is false the spell gets CU_NEGATIVE_EFFi. The table `spell_custom_attr` may set
CU_NEGATIVE_EFFi or CU_POSITIVE_EFFi first; a row that sets both for one effect is rejected for that effect
(SpellMgr.cpp:3204-3207). At run time `IsPositiveEffect(i)` (SpellInfo.cpp:1287) is
`!NEGATIVE_EFFi || POSITIVE_EFFi`, and `IsPositive()` (1282) is `!CU_NEGATIVE || CU_POSITIVE` - POSITIVE wins.

`_IsPositiveEffect` decides, in order:
1. ATTR0_AURA_IS_DEBUFF: negative.
2. The spell's Mechanic is IMMUNE_SHIELD: positive.
3. Any effect applies MOD_STEALTH: positive.
4. By effect: HEAL, LEARN_SPELL, SKILL_STEP, HEAL_PCT, ENERGIZE_PCT positive; APPLY_AREA_AURA_ENEMY and
   GAMEOBJECT_DAMAGE negative; SCHOOL_DAMAGE negative when it is the only kind of effect; KNOCK_BACK checks
   gameobject damage.
5. For APPLY_AURA / APPLY_AREA_AURA_FRIEND, by aura: stat-like mods (MOD_DAMAGE_DONE, MOD_STAT, MOD_SKILL,
   MOD_DODGE_PERCENT, MOD_HEALING_PCT, MOD_HEALING_DONE, MOD_DAMAGE_PERCENT_DONE) negative when the value is
   below 0; MOD_DAMAGE_TAKEN negative when above 0; crit chance mods positive when above 0;
   ADD_TARGET_TRIGGER positive; periodic trigger auras negative when the triggered spell has an enemy target;
   MOD_STUN negative when it is the only effect; MOD_PACIFY_SILENCE, MOD_ROOT, MOD_FEAR, MOD_SILENCE, GHOST,
   PERIODIC_LEECH, MOD_STALKED, PERIODIC_DAMAGE_PERCENT, PREVENT_RESURRECTION negative; PERIODIC_DAMAGE
   negative when TargetA is TARGET_UNIT_CASTER; MOD_DECREASE_SPEED negative when TargetA is not the caster,
   and when ATTR0_AURA_IS_DEBUFF on effect 0;
   MECHANIC_IMMUNITY negative for BANDAGE / SHIELD / MOUNT / INVULNERABILITY; a COST modifier above 0 negative
   when no other effect is positive.
6. `_IsPositiveTarget(TargetA, TargetB)` (3274): any of the enemy targets (NEARBY_ENEMY, TARGET_ENEMY,
   SRC/DEST_AREA_ENEMY, the three enemy cones, DEST_DYNOBJ_ENEMY, DEST_TARGET_ENEMY) makes it negative.
7. A non-aura effect that triggers a spell is negative if the triggered spell is not wholly positive
   (`_IsPositiveSpell`, 3264).
8. Otherwise positive.

Positivity selects the range index (friendly or hostile), whether diminishing returns apply
(GetDiminishingReturnsGroupForSpell returns NONE for a positive spell, SpellMgr.cpp:107), and immunity and
dispel behaviour in the aura code.

### 4.2 Other derived custom attributes (SpellMgr.cpp:3166-3617)

- CU_AURA_CC for POSSESS, CONFUSE, CHARM, AOE_CHARM, FEAR, STUN auras (and two family cases).
- CU_NO_PVP_FLAG for BIND_SIGHT.
- CU_DIRECT_DAMAGE for SCHOOL_DAMAGE, WEAPON_DAMAGE, WEAPON_DAMAGE_NOSCHOOL, NORMALIZED_WEAPON_DMG,
  WEAPON_PERCENT_DAMAGE, HEAL.
- CU_NO_INITIAL_THREAT for POWER_DRAIN, POWER_BURN, HEAL_MAX_HEALTH, HEALTH_LEECH, HEAL_PCT, ENERGIZE_PCT,
  ENERGIZE, HEAL_MECHANICAL, CREATE_ITEM, and for some auras (TRACK_CREATURES, MOD_RANGED_HASTE,
  MOD_POSSESS_PET, MOD_INVISIBILITY_DETECT, WATER_BREATHING).
- CU_AURA_CANNOT_BE_SAVED for CONVERT_RUNE, OPEN_STABLE, CONTROL_VEHICLE, BIND_SIGHT, MOD_POSSESS,
  MOD_POSSESS_PET, MOD_CHARM, AOE_CHARM.
- CU_PICKPOCKET for PICKPOCKET; CU_ENCHANT_PROC on the proc spells of enchanting enchantments.
- CU_BINARY_SPELL (all-or-nothing resist): unless ATTR3_ALWAYS_HIT or CU_IGNORE_BINARY, any effect other
  than the damage and trigger effects, and other than periodic damage / dummy / leech / funnel auras, with a
  nonzero value (or an interrupt / NO_IMMUNITIES case) marks the spell binary; a later pass clears it for
  spells whose periodic triggers are all non-binary (3578-3614).
- CU_SCHOOLMASK_NORMAL_WITH_MAGIC: a school mask holding physical and a magic school drops physical.
- AURA_INTERRUPT_FLAG_CAST is added to MOD_INVISIBILITY auras except listed ids (3277-3292).
- `spell_cooldown_overrides` replaces the recovery times (3548-3572; as written, a differing
  StartRecoveryTime or StartRecoveryCategory assigns the override's RecoveryTime).

### 4.3 Stacking and exclusivity

Four mechanisms decide whether two auras coexist; the aura code that applies them is outside this part.

1. Ranks. `IsStackableWithRanks` (ComputeIsStackableWithRanks, SpellInfo.cpp:1157-1188): false for passive
   spells, spells that cost neither mana nor health, profession and riding spells, abilities learned with a
   profession, paladin raid area auras and druid shapeshifts; otherwise true. Ranks of one chain are
   `IsRankOf` / `IsDifferentRankOf` (SpellInfo.cpp:2922-3027); `GetAuraRankForLevel`
   (2959-3004) returns the spell itself when it has ATTR0_COOLDOWN_ON_EVENT, ATTR2_ALLOW_LOW_LEVEL_BUFF or
   ATTR3_ONLY_PROC_ON_CASTER, or has no positive APPLY_AURA / AREA_AURA_PARTY / AREA_AURA_RAID effect;
   otherwise the script hook `OnBeforeAuraRankForLevel` may choose, else it walks down the chain from this
   rank to the first whose SpellLevel <= target level + 10 (none found: no aura).
2. Spell specifics. `IsAuraExclusiveBySpecificWith` (SpellInfo.cpp:1406-1447): TRACKER, WARLOCK_ARMOR,
   MAGE_ARMOR, ELEMENTAL_SHIELD, MAGE_POLYMORPH, PRESENCE, CHARM, SCROLL, MAGE_ARCANE_BRILLANCE,
   PRIEST_DIVINE_SPIRIT exclude another of the same specific on the unit; FOOD excludes FOOD and
   FOOD_AND_DRINK; DRINK excludes DRINK and FOOD_AND_DRINK; FOOD_AND_DRINK excludes all three; script hook
   `OnIsAuraExclusiveBySpecificWith` can change the answer. `IsAuraExclusiveBySpecificPerCasterWith`
   (1449-1466): SEAL, HAND, AURA, STING, CURSE, ASPECT, JUDGEMENT, WARLOCK_CORRUPTION exclude the same
   specific from the same caster only.
3. Spell groups. A spell (by first rank) belongs to groups from `spell_group`; a group may contain
   subgroups (negative ids, `GetSetOfSpellsInSpellGroup`, SpellMgr.cpp:756). `CheckSpellGroupStackRules`
   (SpellMgr.cpp:811-856) collects the groups common to both spells, skipping a group when both spells are
   also in one of its subgroups, and returns the first non-DEFAULT rule from `spell_group_stack_rules`.
   The rules: DEFAULT (stack), EXCLUSIVE (one per unit), EXCLUSIVE_FROM_SAME_CASTER (one per caster),
   EXCLUSIVE_SAME_EFFECT (only the strongest effect of a given aura type counts), EXCLUSIVE_HIGHEST (the
   highest replaces). For EXCLUSIVE_SAME_EFFECT, `LoadSpellGroupStackRules` (1781-1943) records per group the
   aura types concerned (the most frequent aura type among the group's spells), and
   `AddSameEffectStackRuleSpellGroups` (777-809) keeps, per group, the amount with the largest absolute value.
4. Same spell. `StackAmount` is the stack cap; CU_SINGLE_AURA_STACK and the attribute flags feed the aura
   code; `IsMultiSlotAura` (SpellInfo.cpp:1252) is true for passive spells (and one listed id), which may
   hold more than one copy. `IsSingleTarget` (1397: ATTR5_LIMIT_N) limits an aura to one target
   per caster. CU_ONLY_ONE_AREA_AURA limits area auras.

### 4.4 Diminishing returns (SpellMgr.cpp:107-417)

- Group: `GetDiminishingReturnsGroupForSpell(spell, triggered)` (107-292). A positive spell has none. Taunt
  effects give TAUNT. Then family-specific cases by SpellFamilyFlags. Then by the spell's mechanic mask:
  CHARM -> MIND_CONTROL; SILENCE -> SILENCE; SLEEP -> SLEEP; SAPPED/POLYMORPH/SHACKLE -> DISORIENT;
  KNOCKOUT -> DISORIENT...; DISARM -> DISARM; FEAR -> FEAR; STUN -> STUN when triggered, else CONTROLLED_STUN;
  BANISH -> BANISH; ROOT -> ROOT when triggered, else CONTROLLED_ROOT; HORROR -> HORROR. The result is stored
  in the two SpellDiminishInfo (non-triggered / triggered).
- Type: `GetDiminishingReturnsGroupType` (294-311): TAUNT, CONTROLLED_STUN, STUN, OPENING_STUN, CYCLONE,
  CHARGE apply to all targets (DRTYPE_ALL); LIMITONLY and NONE to none; all others to players only.
- Max level: `GetDiminishingReturnsMaxLevel` (313-322): TAUNT goes to LEVEL_TAUNT_IMMUNE (4), every other
  group to LEVEL_IMMUNE (3).
- Duration limit: `IsDiminishingReturnsGroupDurationLimited` (379-417) is true for BANISH, CONTROLLED_STUN,
  CONTROLLED_ROOT, CYCLONE, DISORIENT, ENTRAPMENT, FEAR, HORROR, MIND_CONTROL, OPENING_STUN, ROOT, STUN, SLEEP,
  LIMITONLY; `GetDiminishingReturnsLimitDuration` (324-377) then gives a family-specific limit or 10 s.
- The counting and application per target are in Unit, outside this part.

### 4.5 Procs (SpellMgr.cpp:875-942, 1945-2293)

Definition. `SpellProcEntry` per aura spell, from `spell_proc` (a negative spell id applies the row to
every rank). Missing fields default to the DBC: ProcFlags, ProcChance, ProcCharges. Validation logs and
fixes bad values; Charges is capped at 99. Then, for every spell with a trigger aura (InitTriggerAuraData,
1945-2004: `isTriggerAura`, `isAlwaysTriggeredAura`, per-aura spellTypeMask) and nonzero DBC ProcFlags and
no table row, an entry is generated: SpellPhaseMask = HIT; HitMask gets REFLECT for reflect auras;
KILL proc flags get REQ_EXP_OR_HONOR; TRIGGERED_CAN_PROC for some auras; REQ_SPELLMOD when an aura is a
charged spell modifier; DisableEffectsMask marks the effects that are not trigger auras.

Check. `CanSpellTriggerProcOnEvent(procEntry, eventInfo)` (875-942), in order:
1. the event type must be in ProcFlags;
2. REQ_EXP_OR_HONOR: the target must give the actor XP or honor;
3. REQ_MANA_COST: the triggering spell must have a mana cost;
4. KILLED, KILL and DEATH events pass here unconditionally;
5. SchoolMask, if set, must match the event's school;
6. for spell events, the triggering spell must be affected by SpellFamilyName + SpellFamilyMask;
7. for spell and periodic events, SpellTypeMask, if set, must match (damage / heal / neither);
8. for done spell-hit events, SpellPhaseMask must match the phase (cast / hit / finish);
9. for taken hits, and for done hits outside the cast phase (or when HitMask is set), the hit result must
   be in HitMask, defaulting to NORMAL|CRITICAL for taken and NORMAL|CRITICAL|ABSORB for done.

Chance, PPM, cooldown and charge consumption are applied by the aura code, outside this part.
`ProcAttributes` refine it: TRIGGERED_CAN_PROC (triggered spells may proc it), USE_STACKS_FOR_CHARGES
(stacks are consumed instead of charges), REDUCE_PROC_60 (chance reduced above level 60),
CANT_PROC_FROM_ITEM_CAST.

Linked spells. `spell_linked_spell` (2584-2635): trigger id + type * 200000 is the key (SpellLinkedType:
CAST at cast, HIT on hit, AURA while the aura is applied); a negative trigger means on removal; a negative
effect means remove that aura (or, for AURA type, immunity).

### 4.6 Immunity (SpellInfo.cpp:1375-1395, 2256-2739)

- `_LoadImmunityInfo` (2256-2513) builds, per effect, what the effect grants: MECHANIC_IMMUNITY_MASK (with
  several MiscValue special cases mapping to mechanic sets), MECHANIC_IMMUNITY, EFFECT_IMMUNITY,
  STATE_IMMUNITY (aura types), SCHOOL_IMMUNITY, MOD_IMMUNE_AURA_APPLY_SCHOOL, DAMAGE_IMMUNITY,
  DISPEL_IMMUNITY.
- `CanSpellProvideImmunityAgainstAura` (2605-2687) decides whether an immunity spell covers a given aura.
- `CanSpellCastOverrideAuraEffect` (2689-2739) decides whether a spell is still castable through a given
  aura effect (the ATTR flags that let a spell be cast while stunned, feared, etc.).
- `CanPierceImmuneAura(aura)` (1375-1382): true when this spell has ATTR1_IMMUNITY_PURGES_EFFECT and
  `CanSpellProvideImmunityAgainstAura(aura)` - an immunity spell that removes an aura it protects against.
- `IsAffectedBySpellMods`, CU_BYPASS_MECHANIC_IMMUNITY, and the creature immunity sets from
  `creature_immunities` complete the picture; application is section 3.7.

### 4.7 Dispel (SpellInfo.cpp:1384-1395, 1980-1987)

`Dispel` names the spell's DispelType; `GetDispelMask(type)` (1975-1987) turns DISPEL_ALL into
MAGIC|CURSE|DISEASE|POISON. `CanDispelAura(aura)` (1384-1395): a passive aura is never dispelled; an aura
with ATTR0_NO_IMMUNITIES (for example invulnerability shields) is never dispelled; otherwise yes. The
chance to resist a dispel is a spell modifier (SPELLMOD_RESIST_DISPEL_CHANCE); the dispel itself is in the
effect handler.

### 4.8 Cost (SpellInfo::CalcPowerCost, SpellInfo.cpp:2829-2920)

0. A caster that is not a unit pays 0.
1. ATTR1_USE_ALL_MANA: the cost is the current health (POWER_HEALTH) or all current power of the type.
2. Base: ManaCost.
3. Percentage: + ManaCostPercentage of create (base) health for POWER_HEALTH, create mana for POWER_MANA, max
   power for RAGE / FOCUS / ENERGY / HAPPINESS; rune and runic power are logged as not implemented; an
   unknown type costs 0.
4. + the caster's flat UNIT_FIELD_POWER_COST_MODIFIER for the first school of the spell.
5. ATTR4_WEAPON_SPEED_COST_SCALING: + attack speed / 100 (the shapeshift form's attack speed if shifted,
   else the main-hand, or off-hand with ATTR3_REQUIRES_OFF_HAND_WEAPON, attack time).
6. Spell modifier SPELLMOD_COST (flat and percent, by the modifier owner).
7. Not player-controlled and ATTR0_SCALES_WITH_CREATURE_LEVEL: * GtNPCManaCostScaler ratio at caster level /
   ratio at SpellLevel.
8. * (1 + UNIT_FIELD_POWER_COST_MULTIPLIER[school]).
9. Clamped to >= 0.

### 4.9 Radius, range, durations, ticks

- `CalcRadius(caster, spell)` (SpellInfo.cpp:554-571): RadiusMin; with a caster, + RadiusPerLevel * caster
  level, capped at RadiusMax; then SPELLMOD_RADIUS.
- Range, duration, ticks, recovery: section 3.3, steps 7-10.
- Death persistence: `IsDeathPersistent` (ATTR3_ALLOW_AURA_WHILE_DEAD).
- Channel: `IsChanneled` (ATTR1_IS_CHANNELED or IS_SELF_CHANNELED).
- Cooldown start: `IsCooldownStartedOnEvent` (SpellInfo.cpp:1262-1271): ATTR0_COOLDOWN_ON_EVENT or the
  category flag COOLDOWN_STARTS_ON_EVENT.

### 4.10 Modifiers (spell mods)

A modifier is an aura (ADD_FLAT_MODIFIER / ADD_PCT_MODIFIER, MiscValue = SpellModOp) whose effect's
SpellClassMask, matched with the owning spell family, selects the spells it changes. `IsAffected`
(SpellInfo.cpp:1338-1350): a family of 0 matches every spell; a different family does not match; a nonzero
mask must intersect SpellFamilyFlags. `IsAffectedBySpellMod(mod)` (1357-1373): a spell with
ATTR3_IGNORE_CASTER_MODIFIERS ignores every modifier except SPELLMOD_DURATION; the modifier's spell must
exist; the script hook `OnIsAffectedBySpellModCheck` returning false makes the spell affected; otherwise
IsAffected(modifier spell's family, mod->mask). The combination of flat and percent modifiers (Player::ApplySpellMod) is
outside this part; the ops used by the definition are COST, RANGE, RADIUS, VALUE_MULTIPLIER,
DAMAGE_MULTIPLIER, and the effect value ops through ApplyEffectModifiers.

### 4.11 Interruption

- Cast: `InterruptFlags` (SpellInterruptFlags): MOVEMENT stops the cast on moving, PUSH_BACK delays it on
  damage, INTERRUPT lets it be interrupted, ABORT_ON_DMG stops it on damage.
- Channel: `ChannelInterruptFlags`, sharing the aura-interrupt bit meanings, plus INTERRUPT and DELAY.
- Aura: `AuraInterruptFlags` (SpellAuraInterruptFlags): each event removes auras that carry its bit.
- Prevention: `PreventionType` SILENCE or PACIFY decides which control state blocks the cast.
- Triggered casts skip checks by TriggerCastFlags (section 2), including IGNORE_AURA_INTERRUPT_FLAGS.

### 4.12 Validity and classification

- `ComputeIsSpellValid` (SpellMgr.cpp:419-536): a CREATE_ITEM / CREATE_ITEM_2 effect with no item (unless
  loot crafting) or a missing item template, a LEARN_SPELL effect to an invalid spell, and missing reagent items
  make a spell invalid; recursive through learned spells.
- `HasOnlyDamageEffects`, `IsAffectingArea` (1052), `CanBeRedirectedBySpellMagnet` (1060),
  `NeedsToBeTriggeredByCaster` (1083), `NeedsExplicitUnitTarget`, `IsCritCapable` (damage and heal effects
  only), `HasInitialAggro` (false with ATTR1_NO_THREAT or ATTR3_SUPPRESS_TARGET_PROCS).
- Difficulty: `GetSpellIdForDifficulty` / `GetSpellForDifficultyFromSpell` (SpellMgr.cpp:538-592) map a spell
  to its SpellDifficulty.dbc variant for the map's difficulty.

## 5. Where the data comes from

DBC stores (client files, read at start-up):
- Spell.dbc (`sSpellStore`) - the row behind every SpellInfo field and its three effects.
- SpellCategory, SpellCastTimes, SpellDuration, SpellRange, SpellRadius, SpellRuneCost - the indexed
  sub-records (DBCStructure.h:1793-1872).
- SpellShapeshiftForm (CheckShapeshift), AreaGroup / AreaTable / Map (CheckLocation), SpellDifficulty,
  Talent (talent ranks), SkillLine / SkillLineAbility (professions, learn skills), SpellItemEnchantment
  (enchant procs), SpellVisual (missile and cone visuals), GtNPCManaCostScaler (creature cost),
  CreatureBaseStats (creature value scaling, a database-backed store).

Hard-coded in code:
- SpellInfoCorrections.cpp - per-id field overrides (735 ApplySpellFix calls).
- The target table (SpellInfo.cpp:211-324) and the effect table (SpellInfo.cpp:620-788).
- LoadAuraState, LoadSpellSpecific, _LoadImmunityInfo, _IsPositiveEffect, the derived custom attributes,
  the diminishing-returns groups and limits, InitTriggerAuraData, ComputeIsStackableWithRanks,
  ComputeIsCritCapable, and many family-flag special cases.

World database tables (`SpellMgr` loaders):
`creature_immunities`, `spell_cooldown_overrides`, `spell_ranks`, `spell_custom_attr`,
`spell_jump_distance`, `spell_required`, `spell_group`, `spell_group_stack_rules`, `spell_proc`,
`spell_bonus_data`, `spell_threat`, `spell_mixology`, `spell_enchant_proc_data`, `pet_levelup_spell` and
the pet default spells, `spell_area`, `spell_pet_auras`, `spell_target_position`, `spell_cone`,
`spell_linked_spell`; plus `conditions` (ImplicitTargetConditions) and `spell_script_names` (which script
binds to which spell, read by the script loader, outside this part).

Script hooks:
- Per-spell: SpellScript and AuraScript hook lists (section 3.5), bound by `spell_script_names`.
- Global (sScriptMgr): `OnIsAffectedBySpellModCheck` (SpellInfo.cpp:1357-1373),
  `OnIsAuraExclusiveBySpecificWith` (1444), `OnBeforeAuraRankForLevel` (GetAuraRankForLevel),
  `OnLoadSpellCustomAttr` (SpellMgr.cpp:3574).

## 6. Function by function: SpellInfo.cpp (3,312 lines)

| lines | function | what it does |
|---|---|---|
| 31-58 | GetTargetFlagMask | object type -> SpellCastTargetFlags mask |
| 60-125 | SpellImplicitTargetInfo ctors and accessors (IsArea 65, GetTarget 122) | wrap one target value; IsArea, category, reference, object, check, direction |
| 95-120 | CalcDirectionAngle | direction type -> angle (random uniform for RANDOM) |
| 127-209 | GetExplicitTargetMask | explicit target flags a target type needs, by reference and object type |
| 211-324 | SpellImplicitTargetInfo::_data | the target table: object, reference, category, check, direction per Targets value |
| 326-351 | SpellEffectInfo ctor | copies one effect's DBC columns, resolves radius and targets |
| 353-407 | IsEffect / IsAura / IsTargetingArea / IsAreaAuraEffect / IsFarUnitTargetEffect / IsFarDestTargetEffect / IsUnitOwnedAuraEffect | classify the effect |
| 409-523 | CalcValue | base + level scaling + die roll + combo points + modifiers + creature scaling |
| 525-531 | CalcBaseValue | base value without the roll |
| 533-552 | CalcValueMultiplier, CalcDamageMultiplier | DBC multipliers through spell mods |
| 549-571 | HasRadius, CalcRadius | radius with level growth and cap, through SPELLMOD_RADIUS |
| 573-610 | GetProvidedTargetMask, GetMissingTargetMask, GetImplicitTargetType, GetUsedTargetObjectType, GetImmunityInfo (612) | target masks of one effect; its ImmunityInfo |
| 620-788 | SpellEffectInfo::_data | the effect table: implicit target type and used object type per SpellEffects value |
| 790-882 | SpellInfo ctor | builds the definition from Spell.dbc |
| 884-951 | GetCategory, HasEffect, HasEffectMechanic, HasAura, HasAnyAura, HasAreaAuraEffect, HasOnlyDamageEffects | effect presence tests |
| 953-1050 | IsExplicitDiscovery, IsLootCrafting, IsQuestTame, IsProfessionOrRiding, IsProfession, IsPrimaryProfession, IsPrimaryProfessionFirstRank, IsAbilityLearnedWithProfession, IsAbilityOfSkillType | profession classification |
| 1052-1058 | IsAffectingArea | any area or dest-area effect |
| 1060-1077 | CanBeRedirectedBySpellMagnet, IsTargetingArea | redirect eligibility |
| 1078-1141 | NeedsExplicitUnitTarget, NeedsToBeTriggeredByCaster, IsChannelCategorySpell, IsSelfCast | whether the caster must trigger it / target needs |
| 1143-1153 | IsPassive, IsAutocastable | ATTR0_PASSIVE; autocast allowed |
| 1157-1188 | ComputeIsStackableWithRanks | section 4.3 |
| 1190-1245 | IsStackableWithRanks, ComputeIsCritCapable, IsCritCapable, RequireCooldownInfo, IsSpellValid | cached flags |
| 1247-1281 | IsPassiveStackableWithRanks, IsMultiSlotAura, IsCooldownStartedOnEvent, IsDeathPersistent, IsRequiringDeadTarget, IsAllowingDeadTarget, CanBeUsedInCombat | aura and target predicates |
| 1282-1299 | IsPositive, IsPositiveEffect | read the CU positivity bits |
| 1301-1336 | IsChanneled, IsActionAllowedChannel, NeedsComboPoints, IsBreakingStealth, IsRangedWeaponSpell, IsAutoRepeatRangedSpell, HasInitialAggro | attribute predicates |
| 1338-1355 | IsAffected, IsAffectedBySpellMods | family + flag96 match; ATTR3_IGNORE_CASTER_MODIFIERS |
| 1357-1373 | IsAffectedBySpellMod | modifier applies to this spell; script hook |
| 1375-1395 | CanPierceImmuneAura, CanDispelAura | immunity piercing, dispellability |
| 1397-1404 | IsSingleTarget | ATTR5_LIMIT_N |
| 1406-1466 | IsAuraExclusiveBySpecificWith, IsAuraExclusiveBySpecificPerCasterWith | specific exclusivity |
| 1468-1521 | CheckShapeshift | form requirements |
| 1523-1614 | CheckLocation | area, map, flying, raid, spell_area, battleground checks |
| 1616-1653 | IsAuraEffectEqual | two spells apply the same aura with the same value |
| 1655-1675 | ValidateAttribute6SpellDamageMods | ATTR6 damage-mod limits |
| 1677-1868 | CheckTarget | per-target validity (section 3.3 step 4) |
| 1870-1904 | CheckExplicitTarget | explicit target relation |
| 1906-1919 | CheckTargetCreatureType | creature-type mask |
| 1921-1974 | GetSchoolMask, GetAllEffectsMechanicMask, GetEffectMechanicMask, GetSpellMechanicMaskByEffectMask, GetEffectMechanic, HasAnyEffectMechanic | school and mechanic masks |
| 1975-1993 | GetDispelMask (two forms), GetExplicitTargetMask | dispel mask; cached explicit mask |
| 1994-2075 | GetAuraState, LoadAuraState | which AuraStateType the spell's aura raises |
| 2076-2254 | GetSpellSpecific, LoadSpellSpecific | which SpellSpecificType the spell is |
| 2256-2513 | _LoadImmunityInfo | per-effect immunity sets |
| 2515-2603 | ApplyAllSpellImmunitiesTo | apply / remove the immunities on a target, purging when flagged |
| 2605-2687 | CanSpellProvideImmunityAgainstAura | immunity coverage of an aura |
| 2689-2739 | CanSpellCastOverrideAuraEffect | cast through a control aura |
| 2741-2762 | GetMinRange, GetMaxRange | range by positivity, SPELLMOD_RANGE |
| 2764-2776 | GetDuration, GetMaxDuration | DBC durations |
| 2778-2792 | CalcCastTime | cast time with ranged bonus and haste |
| 2794-2822 | GetMaxTicks | periodic tick count |
| 2824-2827 | GetRecoveryTime | max of spell and category cooldown |
| 2829-2920 | CalcPowerCost | section 4.8 |
| 2922-3027 | IsRanked, GetRank, GetFirstRankSpell, GetLastRankSpell, GetNextRankSpell, GetPrevRankSpell, GetAuraRankForLevel, IsRankOf, IsDifferentRankOf, IsHighRankOf | rank chain navigation |
| 3029-3055 | _InitializeExplicitTargetMask | ExplicitTargetMask from Targets and effect needs |
| 3057-3262 | _IsPositiveEffect | positivity rules (section 4.1) |
| 3264-3272 | _IsPositiveSpell | all effects positive |
| 3274-3295 | _IsPositiveTarget | enemy target types are negative |
| 3297-3312 | _UnloadImplicitTargetConditionLists | frees condition lists |
