# Reference part 3: instant effects (SpellEffects.cpp)

Source read: `C:\Users\Apo\Documents\GitHub\WowWarband\src\server\game\Spells\SpellEffects.cpp`
at `30a36ec4d`, 6,694 lines, read in full (lines 1-6694). Paths below are relative to
`WowWarband\src\server\`. Where a fact sits outside the file (the dispatcher, the phases that call the
handlers, the effect enum), the caller was opened and is cited; those callers belong to other parts
of this survey and are only described as far as they decide what an effect handler sees and what is
done with its result.

This is a description of the reference's structure. It does not port, judge, or recommend.

---

## 1. The nouns

### 1.1 The dispatch table

| noun | where | what it holds |
|---|---|---|
| `pEffect` | `game/Spells/Spell.h:865` | `typedef void(Spell::*pEffect)(SpellEffIndex)`: an effect handler is a member function of `Spell` taking only the effect index (0..2). |
| `SpellEffects[TOTAL_SPELL_EFFECTS]` | `game/Spells/SpellEffects.cpp:70-237` | 165 entries, index = `SpellEffects` enum value, value = the handler. Several effect numbers share one handler (see 2.1). |

The effect type is pure data (`SpellEffectInfo::Effect`); what it *does* is entirely the handler the
table selects. There is no per-effect object: the handler reads the `Spell`'s current-target fields and
the spell's static effect record.

### 1.2 `Spell` - the per-effect working state handlers read and write

All in `game/Spells/Spell.h`. The comment at 674 says these are "to be used in SpellEffects (MUST BE
USED ONLY IN SPELL EFFECTS)".

| field | line | meaning |
|---|---|---|
| `unitTarget` | 675 | the unit this invocation acts on (null in the non-target phases) |
| `itemTarget` | 676 | item target (enchant, open lock, disenchant, prospect, mill, feed pet) |
| `gameObjTarget` | 677 | gameobject target (open lock, activate, GO damage/repair) |
| `destTarget` | 678 | the effect's destination point (`&m_destTargets[i]._position`, set in `HandleEffects`, `Spell.cpp:5832`) |
| `damage` | 679 | the effect's computed value for this invocation: `CalculateSpellDamage(i, nullptr)` (`Spell.cpp:5839`). Despite the name it is the generic "amount" of every effect: hit points, power, count, percent, speed, reputation, item count, number of dispels. |
| `effectHandleMode` | 680 | which of the four phases is running (enum 2.2) |
| `m_reflectionTarget`, `m_reflectionTargetGuid`, `m_reflectionTargetPosition` | 681-683 | when a spell was reflected, the unit it bounced from (used by knock back, `SpellEffects.cpp:5257-5273`) |
| `m_spellAura` | 685 | the `Aura` created for this target at hit (unit auras) or for the dynamic object (persistent area aura); apply-aura effects attach their effect to it |
| `m_diminishLevel`, `m_diminishGroup` | 688-689 | set at hit, consumed by the aura application |
| `focusObject` | 692 | spell-focus gameobject (send event, summon wild object) |
| `m_damage` | 695 | damage accumulated by the effects for the current target ("Damge in effects count here") |
| `m_healing` | 696 | healing accumulated for the current target |
| `m_damageBeforeTakenMods` | 697 | heal amount before the target's taken-modifiers (negative), carried for later heal logic |
| `m_procAttacker`, `m_procVictim`, `m_procEx` | 702-704 | proc flags filled before targets; read after effects |
| `m_UniqueTargetInfo` | 709 | list of `TargetInfo` (shared-damage effects count it) |
| `m_applyMultiplierMask`, `m_damageMultipliers[3]` | 670-671 | chain-damage multiplier per effect |
| `m_CastItem` | 536 | item the spell was cast from |
| `m_glyphIndex` | 540 | glyph slot targeted (apply glyph) |
| `m_comboTarget`, `m_comboPointGain` | 557-558 | combo points earned by effects, committed at finish (`AddComboPointGain`, 545-555) |
| `m_spellSchoolMask` | 639 | school(s) of this cast (can be overwritten per cast) |
| `m_attackType` | 640 | weapon slot for weapon-based damage |
| `m_runesState` | 649 | rune snapshot (activate rune) |
| `m_preGeneratedPath` | 804 | path precomputed for charge |
| `m_originalCaster` | 630 | the unit the spell is cast "on behalf of"; bonuses, heals and auras are computed from it |
| `m_spellValue` | 626 | per-cast override values (1.3) |
| `GetUnitCasterForEffectHandlers()` | 594; body `Spell.cpp:8461-8467` | returns `m_caster` if it is a unit, otherwise `m_originalCaster` (gameobject casts with an owner). |

### 1.3 `SpellValue` - per-cast overrides of the static record

`game/Spells/Spell.h:222-232`.

| field | meaning |
|---|---|
| `EffectBasePoints[3]` | base points per effect; `damage` is computed from these, not from the static record, so a caster may cast a spell with a different value ("custom spell") |
| `MaxAffectedTargets` | target cap |
| `RadiusMod` | radius multiplier |
| `AuraStackAmount` | stacks to apply |
| `AuraDuration` | duration override |
| `ForcedCritResult` | display a crit |
| `MiscVal[3]` | MiscValue override per effect (summon reads it, `SpellEffects.cpp:2455`) |

The `*_WITH_VALUE` effects write into this structure of the spell they trigger:
`args.AddSpellMod(SPELLVALUE_BASE_POINT0..2, damage)` (`SpellEffects.cpp:966-972`, `1025-1031`,
`1083-1089`).

### 1.4 `SpellEffectInfo` - the static record a handler reads

`game/Spells/SpellInfo.h:269-294` (fields), `game/Spells/SpellInfo.cpp` (methods).

| field | line | what the effect handlers use it for |
|---|---|---|
| `EffectIndex` | 273 | 0..2 |
| `Effect` | 274 | the `SpellEffects` value; picks the handler |
| `ApplyAuraName` | 275 | aura type, for apply-aura effects (inspected by handlers to classify auras, e.g. `SpellEffects.cpp:903-905`) |
| `Amplitude` | 276 | period of an aura; read by school damage to count ticks of a consumed DoT (`SpellEffects.cpp:430`) |
| `DieSides` | 277 | random range added to base points |
| `RealPointsPerLevel` | 278 | base points added per caster level |
| `BasePoints` | 279 | the fixed value |
| `PointsPerComboPoint` | 280 | value added per combo point |
| `ValueMultiplier` | 281 | "gain" multiplier: power drain returns `drained * ValueMultiplier` to the caster (`1454`), power burn deals `burned * ValueMultiplier` as damage (`1537`), health leech heals `damage * ValueMultiplier` (`Spell.cpp:2933`); jump uses it as a speed multiplier (`1220`) |
| `DamageMultiplier` | 282 | chain multiplier applied per jump (`Spell.cpp:4596-4598`, `4710-4714`); also read raw by one handler (`496`) |
| `BonusMultiplier` | 283 | coefficient for power bonuses (read in the bonus functions, not here) |
| `MiscValue` | 284 | effect-specific parameter: power type, dispel type, mechanic, creature entry, gameobject entry, quest, faction, skill, enchant id, item slot, horizontal knock speed x10, sound id, taxi path, glyph id, GO action, rune type, button offset, area id, honor flag |
| `MiscValueB` | 285 | second parameter: summon properties id, jump max height x10, rune base type, button count |
| `Mechanic` | 286 | effect mechanic (read through `GetAllEffectsMechanicMask`) |
| `TargetA`, `TargetB` | 287-288 | implicit targets; knock back checks `GetCheckType() == TARGET_CHECK_ENTRY` (`5229`) |
| `RadiusEntry` | 289 | radius (persistent area aura, summons, farsight, transmitted) |
| `ChainTarget` | 290 | number of chain jumps; chain damage gets AoE reduction (`Spell.cpp:4693`) |
| `ItemType` | 291 | item to create / to change into / mana gem |
| `TriggerSpell` | 292 | spell to trigger / force-cast / learn / unlearn / remove |
| `SpellClassMask` | 293 | family mask (aura targeting; not read here) |
| `ImplicitTargetConditions` | 294 | condition list (targeting) |

Methods the handlers call:
- `CalcValue(caster, bp, target)` `SpellInfo.cpp:409-523`: the value formula (4.1).
- `CalcBaseValue(v)` `525-531`: inverse for writing a base point (`v - 1` when `DieSides != 0`).
- `CalcValueMultiplier` `533-539`: `ValueMultiplier` modified by the owner's `SPELLMOD_VALUE_MULTIPLIER`.
- `CalcDamageMultiplier` `541-547`: `DamageMultiplier` modified by `SPELLMOD_DAMAGE_MULTIPLIER`.
- `CalcRadius`, `HasRadius`, `GetProvidedTargetMask`, `GetUsedTargetObjectType`.

`SpellEffectInfo::_data` (`SpellInfo.cpp:620-786`) is a second 165-entry table, parallel to the handler
table, giving per effect type its implicit target type (`EXPLICIT` / `NONE`) and the target object type
it acts on (`UNIT`, `UNIT_AND_DEST`, `DEST`, `ITEM`, `GOBJ`, `GOBJ_ITEM`, `CORPSE_ALLY`,
`CORPSE_ENEMY`, `NONE`). It is reproduced in the per-effect table in 2.1.

### 1.5 `TargetInfo` - where an effect's result is carried between phases

`game/Spells/Spell.h:266-279`: `targetGUID`, `timeDelay`, `missCondition`, `reflectResult`,
`effectMask`, `processed`, `alive`, `crit`, `scaleAura`, **`damage`**, **`damageBeforeTakenMods`**.
The launch phase sums each effect's `m_damage` into `damage` (negative for heals) and rolls `crit`
(`Spell.cpp:4718-4738`); the hit phase starts from it (`Spell.cpp:2692-2693`).

### 1.6 Other structures handlers touch

- `DispelChargesList = std::list<std::pair<Aura*, uint8>>` `game/Entities/Unit/Unit.h:79`: candidate
  auras and how many charges or stacks each may lose.
- `DispelList = std::list<std::pair<uint32, ObjectGuid>>` `SpellEffects.cpp:2703`: (spell id, caster).
- `PetAura` (from `spell_pet_auras`) looked up by `sSpellMgr->GetPetAura(spellId, effIndex)`
  (`SpellEffects.cpp:783`).
- `SummonPropertiesEntry` (DBC `SummonProperties`) `Category`, `Type`, `Flags`, `Id` (`2461-2666`).

---

## 2. The enumerations

### 2.1 `SpellEffects` - `shared/SharedDefines.h:765-931`, 165 values (0..164) plus `TOTAL_SPELL_EFFECTS = 165`

Columns: number, enum name, handler (`SpellEffects.cpp` line of the table entry / handler body), phase
the handler acts in (L = LAUNCH, LT = LAUNCH_TARGET, H = HIT, HT = HIT_TARGET), target object type
from `_data` (`SpellInfo.cpp:623-785`), what it does to its target.

"Unused" = `EffectUnused` (244: empty body, "not used by any spell or useless or implemented in
different way"). "NULL" = `EffectNULL` (239: logs only).

| # | name | handler (body line) | phase | target | what it does |
|---|---|---|---|---|---|
| 0 | (none) | NULL (239) | - | NONE | nothing |
| 1 | INSTAKILL | EffectInstaKill (279) | HT | UNIT | skips dead, aura 27827, GM god mode; if self, `finish()`; sends `SMSG_SPELLINSTAKILLLOG`; `DealDamage(target, current health, NODAMAGE, school NORMAL)` |
| 2 | SCHOOL_DAMAGE | EffectSchoolDMG (330) | LT | UNIT | computes direct spell damage: shared-damage split, family special cases, then `SpellDamageBonusDone` (caster) and `SpellDamageBonusTaken` (target); adds to `m_damage`. Damage is dealt later in the hit phase |
| 3 | DUMMY | EffectDummy (691) | HT | NONE | hardcoded per-spell actions; else pet aura from `spell_pet_auras`; else DB `spell_scripts` (`id | effIndex<<24`); then `OnDummyEffect` script hook for GO, creature or item target |
| 4 | PORTAL_TELEPORT | Unused | - | NONE | - |
| 5 | TELEPORT_UNITS | EffectTeleportUnits (1241) | HT | UNIT_AND_DEST | moves the target to `destTarget` (near teleport on same map, vehicle teleport, cross-map only for players); post-effects for some self-casts |
| 6 | APPLY_AURA | EffectApplyAura (1374) | HT | UNIT | `m_spellAura->_ApplyEffectForTargets(effIndex)` - the aura was created in `DoSpellHitOnUnit`; asserts target is the aura owner |
| 7 | ENVIRONMENTAL_DAMAGE | EffectEnvironmentalDMG (303) | HT | UNIT | player: `EnvironmentalDamage(DAMAGE_FIRE, damage)`; other: builds `DamageInfo`, `DealDamageMods`, sends non-melee log (no damage applied in the non-player branch beyond the log; `damage` overwritten) |
| 8 | POWER_DRAIN | EffectPowerDrain (1421) | HT | UNIT | power type = MiscValue; damage bonuses done/taken; mana reduced by crit-damage reduction (resilience); `ModifyPower(-power)`; caster gains `drained * ValueMultiplier` (not from self) |
| 9 | HEALTH_LEECH | EffectHealthLeech (1706) | HT | UNIT | damage bonuses done/taken; adds to `m_damage`. The heal back is done in `Spell.cpp:2926-2946` after mitigation |
| 10 | HEAL | EffectHeal (1547) | LT | UNIT | healing bonus done (caster) and taken (target); special cases consume HoTs; `m_damage -= heal` (heals are negative damage at launch) |
| 11 | BIND | EffectBind (6614) | HT | UNIT | sets the player's home point (dest or current position; area = MiscValue or current); sends `SMSG_BINDPOINTUPDATE`, `SMSG_PLAYERBOUND` |
| 12 | PORTAL | NULL | - | NONE | - |
| 13 | RITUAL_BASE | Unused | - | NONE | - |
| 14 | RITUAL_SPECIALIZE | Unused | - | NONE | - |
| 15 | RITUAL_ACTIVATE_PORTAL | Unused | - | NONE | - |
| 16 | QUEST_COMPLETE | EffectQuestComplete (4967) | HT | UNIT | quest MiscValue: in log -> area explored/event happened; else if takeable -> set rewarded silently |
| 17 | WEAPON_DAMAGE_NOSCHOOL | EffectWeaponDmg (3528) | LT | UNIT | weapon damage + flat bonus (see 4.3) |
| 18 | RESURRECT | EffectResurrect (4847) | HT | CORPSE_ALLY | dead player only, no pending request: offer resurrection with `damage`% health and mana; `SendResurrectRequest` |
| 19 | ADD_EXTRA_ATTACKS | EffectAddExtraAttacks (4883) | HT | UNIT | `AddExtraAttacks(damage)` on a living target; log |
| 20 | DODGE | Unused | - | UNIT | - |
| 21 | EVADE | Unused | - | UNIT | - |
| 22 | PARRY | EffectParry (4900) | H | UNIT | player caster `SetCanParry(true)` |
| 23 | BLOCK | EffectBlock (4913) | H | UNIT | player caster `SetCanBlock(true)` |
| 24 | CREATE_ITEM | EffectCreateItem (1869) | HT | UNIT | `DoCreateItem(ItemType)` (1739): count `damage`, clamped 1..max stack, perfect-item and extra-item rolls, stores what fits |
| 25 | WEAPON | Unused | - | UNIT | - |
| 26 | DEFENSE | Unused | - | UNIT | - |
| 27 | PERSISTENT_AREA_AURA | EffectPersistentAA (1937) | H | DEST | creates a `DynamicObject` (area spell) at `destTarget` with the effect radius, creates an `Aura` owned by it, registers targets, applies this effect |
| 28 | SUMMON | EffectSummonType (2448) | H | DEST | creature entry MiscValue (or override), properties MiscValueB; dispatch by summon category/type (4.6) |
| 29 | LEAP | EffectLeap (4926) | HT | UNIT_AND_DEST | near-teleport target to dest |
| 30 | ENERGIZE | EffectEnergize (1975) | HT | UNIT | power type MiscValue; immune-to-periodic check; level-scaled exceptions; `EnergizeBySpell(target, damage, power)` |
| 31 | WEAPON_PERCENT_DAMAGE | EffectWeaponDmg (3528) | LT | UNIT | weapon damage x percent (4.3) |
| 32 | TRIGGER_MISSILE | EffectTriggerMissileSpell (984) | HT / H | NONE | casts `TriggerSpell` at the hit target (HT) or at dest/caster (H), fully triggered, with original caster |
| 33 | OPEN_LOCK | EffectOpenLock (2188) | HT | GOBJ_ITEM | lock check `CanOpenLock`; loot GO / unlock item; gather skill-up |
| 34 | SUMMON_CHANGE_ITEM | EffectSummonChangeItem (2309) | H | UNIT | replaces the cast item by `ItemType`, keeping enchantments and durability loss |
| 35 | APPLY_AREA_AURA_PARTY | EffectApplyAreaAura (1385) | HT | UNIT | same as 6 (area auras are owner auras that spread; spreading is in the aura code) |
| 36 | LEARN_SPELL | EffectLearnSpell (2675) | HT | UNIT | player learns `TriggerSpell` (two spells use `damage`); pet target -> 57 |
| 37 | SPELL_DEFENSE | Unused | - | UNIT | - |
| 38 | DISPEL | EffectDispel (2704) | HT | UNIT | removes up to `damage` dispel charges of type MiscValue (4.5) |
| 39 | LANGUAGE | Unused | - | UNIT | - |
| 40 | DUAL_WIELD | EffectDualWield (2818) | HT | UNIT | `SetCanDualWield(true)` |
| 41 | JUMP | EffectJump (1120) | LT | UNIT | caster jumps to the target unit (4.7) |
| 42 | JUMP_DEST | EffectJumpDest (1145) | L | DEST | caster jumps to dest (4.7) |
| 43 | TELEPORT_UNITS_FACE_CASTER | EffectTeleUnitsFaceCaster (2912) | HT | UNIT_AND_DEST | near-teleport to dest facing the caster |
| 44 | SKILL_STEP | EffectLearnSkill (2926) | HT | UNIT | set skill MiscValue to step `CalcValue()`, max `damage*75` |
| 45 | ADD_HONOR | EffectAddHonor (2942) | HT | UNIT | honor reward: item cast `damage/10`; `damage<=50` scaled by level; else raw |
| 46 | SPAWN | Unused | - | UNIT | client-side spawn visual |
| 47 | TRADE_SKILL | EffectTradeSkill (2976) | H | UNIT | no-op (body commented out) |
| 48 | STEALTH | Unused | - | UNIT | - |
| 49 | DETECT | Unused | - | UNIT | - |
| 50 | TRANS_DOOR | EffectTransmitted (5637) | H | DEST | spawns a gameobject owned by the caster (fishing bobber, ritual, duel arbiter...) |
| 51 | FORCE_CRITICAL_HIT | Unused | - | UNIT | - |
| 52 | GUARANTEE_HIT | Unused | - | UNIT | - |
| 53 | ENCHANT_ITEM | EffectEnchantItemPerm (2992) | HT | ITEM | permanent enchantment (or vellum -> scroll) |
| 54 | ENCHANT_ITEM_TEMPORARY | EffectEnchantItemTmp (3127) | HT | ITEM | temporary enchantment with duration and charges |
| 55 | TAMECREATURE | EffectTameCreature (3294) | HT | UNIT | turns a creature into the caster's pet |
| 56 | SUMMON_PET | EffectSummonPet (3354) | H | DEST | summons or refreshes the owner's pet |
| 57 | LEARN_PET_SPELL | EffectLearnPetSpell (3469) | HT | UNIT | pet learns `TriggerSpell` |
| 58 | WEAPON_DAMAGE | EffectWeaponDmg (3528) | LT | UNIT | weapon damage + flat bonus |
| 59 | CREATE_RANDOM_ITEM | EffectCreateRandomItem (1918) | HT | UNIT | items from `spell_loot_template` |
| 60 | PROFICIENCY | EffectProficiency (2422) | H | UNIT | adds weapon/armor subclass proficiency |
| 61 | SEND_EVENT | EffectSendEvent (1463) | HT / H | NONE | event MiscValue to zone or instance script, then DB `event_scripts` |
| 62 | POWER_BURN | EffectPowerBurn (1504) | HT | UNIT | removes power; damage = burned x `ValueMultiplier`, added to `m_damage` |
| 63 | THREAT | EffectThreat (3872) | HT | UNIT | adds `damage` flat threat (ignores threat modifiers) |
| 64 | TRIGGER_SPELL | EffectTriggerSpell (808) | LT / L | NONE | casts `TriggerSpell` (4.8) |
| 65 | APPLY_AREA_AURA_RAID | EffectApplyAreaAura (1385) | HT | UNIT | as 35 |
| 66 | CREATE_MANA_GEM | EffectRechargeManaGem (6580) | HT | UNIT | resets item charges of the mana gem item |
| 67 | HEAL_MAX_HEALTH | EffectHealMaxHealth (3892) | HT | UNIT | `m_healing += (damage==0 ? caster max health : target missing health)` |
| 68 | INTERRUPT_CAST | EffectInterruptCast (3921) | LT | UNIT | interrupts interruptible casts and locks the school (4.9) |
| 69 | DISTRACT | EffectDistract (2832) | HT | UNIT_AND_DEST | non-engaged, non-CC'd target faces dest and is distracted `damage` seconds |
| 70 | PULL | EffectPull (2826) | - | UNIT | calls `EffectNULL` |
| 71 | PICKPOCKET | EffectPickPocket (2849) | HT | UNIT | opens pickpocket loot |
| 72 | ADD_FARSIGHT | EffectAddFarsight (2864) | H | DEST | replaces caster's farsight dynamic object at dest |
| 73 | UNTRAIN_TALENTS | EffectUntrainTalents (2896) | HT | UNIT | sends talent-wipe confirmation |
| 74 | APPLY_GLYPH | EffectApplyGlyph (4517) | H | UNIT | glyph slot level gate, type match, removes old glyph aura and its triggered auras, casts new glyph spell |
| 75 | HEAL_MECHANICAL | EffectHealMechanical (1688) | LT | UNIT | heal `damage` with bonuses (no max-health percent) |
| 76 | SUMMON_OBJECT_WILD | EffectSummonObjectWild (3956) | H | DEST | ownerless gameobject at dest, lifetime = spell duration |
| 77 | SCRIPT_EFFECT | EffectScriptEffect (4007) | HT | NONE | hardcoded per-spell; then DB `spell_scripts` |
| 78 | ATTACK | Unused | - | UNIT | - |
| 79 | SANCTUARY | EffectSanctuary (4203) | HT | UNIT | drop out of combat / zero threat; interrupt enemy casts aimed at target; stamp `m_lastSanctuaryTime` (4.10). Always run last among a target's effects (`Spell.cpp:3329-3345`) |
| 80 | ADD_COMBO_POINTS | EffectAddComboPoints (4263) | HT | UNIT | `AddComboPointGain(target, damage)` (committed at finish) |
| 81 | CREATE_HOUSE | Unused | - | DEST | - |
| 82 | BIND_SIGHT | NULL | - | UNIT | - |
| 83 | DUEL | EffectDuel (4278) | HT | UNIT_AND_DEST | area flag check, spawns arbiter GO, sends duel request, creates `DuelInfo` on both |
| 84 | STUCK | EffectStuck (4359) | H | UNIT | dead: repop at graveyard; else 5 yd random nudge or cast hearthstone |
| 85 | SUMMON_PLAYER | EffectSummonPlayer (4403) | HT | NONE | sets summon point and sends `SMSG_SUMMON_REQUEST` |
| 86 | ACTIVATE_OBJECT | EffectActivateObject (4439) | HT | GOBJ | performs `GameObjectActions` MiscValue on the GO |
| 87 | GAMEOBJECT_DAMAGE | EffectGameObjectDamage (6228) | HT | GOBJ | `ModifyHealth(-damage)` on non-friendly destructible GO |
| 88 | GAMEOBJECT_REPAIR | EffectGameObjectRepair (6247) | HT | GOBJ | `ModifyHealth(+damage)` |
| 89 | GAMEOBJECT_SET_DESTRUCTION_STATE | EffectGameObjectSetDestructionState (6262) | HT | GOBJ | sets destructible state MiscValue |
| 90 | KILL_CREDIT | EffectKillCreditPersonal (5994) | HT | UNIT | `KilledMonsterCredit(MiscValue)` for the owning player only |
| 91 | THREAT_ALL | Unused | - | UNIT | - |
| 92 | ENCHANT_HELD_ITEM | EffectEnchantHeldItem (4605) | HT | UNIT | temporary enchant on target's equipped main hand (not if a different one is there) |
| 93 | FORCE_DESELECT | EffectForceDeselect (4996) | H | UNIT | clears caster as target for hostiles in range; stops non-threat attackers; mirror-image retarget |
| 94 | SELF_RESURRECT | EffectSelfResurrect (5073) | H | UNIT | dead caster revives with flat (`-damage`, MiscValue) or `damage`% health/mana; rage 0, energy full |
| 95 | SKINNING | EffectSkinning (5117) | HT | UNIT | skinning loot and gather skill-up |
| 96 | CHARGE | EffectCharge (5148) | LT | UNIT | caster charges to the target (4.7) |
| 97 | CAST_BUTTON | EffectCastButtons (6533) | H | UNIT | casts the multi-castable spells on action buttons MiscValue+132.. (count MiscValueB) if affordable |
| 98 | KNOCK_BACK | EffectKnockBack (5220) | HT | UNIT | knocks target from caster (or reflection source) (4.7) |
| 99 | DISENCHANT | EffectDisEnchant (4662) | HT | ITEM | disenchant loot |
| 100 | INEBRIATE | EffectInebriate (4683) | HT | UNIT | drunk value += `damage`, clamped 0..100; 25% vomit at 100 |
| 101 | FEED_PET | EffectFeedPet (4719) | HT | ITEM | consumes food item, casts `TriggerSpell` on the pet with the food benefit as value |
| 102 | DISMISS_PET | EffectDismissPet (4756) | HT | UNIT | removes the pet |
| 103 | REPUTATION | EffectReputation (4941) | HT | UNIT | reputation `damage` with faction MiscValue (after gain modifiers) |
| 104 | SUMMON_OBJECT_SLOT1 | EffectSummonObject (4770) | H | DEST | gameobject in caster object slot 0 (replaces previous) |
| 105 | SUMMON_OBJECT_SLOT2 | EffectSummonObject | H | DEST | slot 1 |
| 106 | SUMMON_OBJECT_SLOT3 | EffectSummonObject | H | DEST | slot 2 |
| 107 | SUMMON_OBJECT_SLOT4 | EffectSummonObject | H | DEST | slot 3 |
| 108 | DISPEL_MECHANIC | EffectDispelMechanic (5416) | HT | UNIT | removes auras carrying mechanic MiscValue (4.5) |
| 109 | RESURRECT_PET | EffectResurrectPet (5463) | H | DEST | revives (or re-summons) the caster's pet at `damage`% health |
| 110 | DESTROY_ALL_TOTEMS | EffectDestroyAllTotems (5519) | H | UNIT | unsummons totems; returns `damage`% of their mana cost via spell 39104 |
| 111 | DURABILITY_DAMAGE | EffectDurabilityDamage (5552) | HT | UNIT | durability points loss on slot MiscValue (-1 equipped, -2 all) |
| 112 | 112 | Unused | - | UNIT | - |
| 113 | RESURRECT_NEW | EffectResurrectNew (249) | HT | CORPSE_ALLY | resurrection offer with flat health `damage`, mana MiscValue |
| 114 | ATTACK_ME | EffectTaunt (3495) | HT | UNIT | caster's threat set to the top of the target's threat list (4.11) |
| 115 | DURABILITY_DAMAGE_PCT | EffectDurabilityDamagePCT (5587) | HT | UNIT | durability percent loss |
| 116 | SKIN_PLAYER_CORPSE | EffectSkinPlayerCorpse (5865) | HT | CORPSE_ENEMY | removes insignia, corpse to bones |
| 117 | SPIRIT_HEAL | EffectSpiritHeal (5846) | HT | UNIT | empty (body commented out; handled in Battleground.cpp per the comment 5842-5845) |
| 118 | SKILL | EffectSkill (5834) | H | UNIT | log only |
| 119 | APPLY_AREA_AURA_PET | EffectApplyAreaAura (1385) | HT | UNIT | as 35 |
| 120 | TELEPORT_GRAVEYARD | Unused | - | UNIT | - |
| 121 | NORMALIZED_WEAPON_DMG | EffectWeaponDmg (3528) | LT | UNIT | weapon damage with normalized speed + flat bonus |
| 122 | 122 | Unused | - | NONE | - |
| 123 | SEND_TAXI | EffectSendTaxi (5369) | HT | UNIT | `ActivateTaxiPathTo(MiscValue)` |
| 124 | PULL_TOWARDS | EffectPullTowards (5383) | HT | UNIT | target jumps to caster position (4.7) |
| 125 | MODIFY_THREAT_PERCENT | EffectModifyThreatPercent (5622) | HT | UNIT | target's threat toward caster modified by `damage`% |
| 126 | STEAL_BENEFICIAL_BUFF | EffectStealBeneficialBuff (5885) | HT | UNIT | steals up to `damage` positive dispellable auras (4.5) |
| 127 | PROSPECTING | EffectProspecting (5776) | HT | ITEM | needs >=5 of a prospectable item; loot; optional skill-up |
| 128 | APPLY_AREA_AURA_FRIEND | EffectApplyAreaAura (1385) | HT | UNIT | as 35 |
| 129 | APPLY_AREA_AURA_ENEMY | EffectApplyAreaAura (1385) | HT | UNIT | as 35 |
| 130 | REDIRECT_THREAT | EffectRedirectThreat (6215) | HT | UNIT | registers `damage`% of caster's generated threat to be redirected to the target |
| 131 | PLAY_SOUND | EffectPlaySound (6487) | HT | UNIT | plays sound MiscValue to the player (table comment: PLAYER_NOTIFICATION) |
| 132 | PLAY_MUSIC | EffectPlayMusic (6434) | HT | UNIT | sends music MiscValue |
| 133 | UNLEARN_SPECIALIZATION | EffectUnlearnSpecialization (1396) | HT | UNIT | player unlearns `TriggerSpell` |
| 134 | KILL_CREDIT2 | EffectKillCredit (6008) | HT | UNIT | group kill credit for creature MiscValue |
| 135 | CALL_PET | NULL | - | DEST | - |
| 136 | HEAL_PCT | EffectHealPct (1669) | LT | UNIT | heal `damage`% of target max health, with bonuses |
| 137 | ENERGIZE_PCT | EffectEnergizePct (2087) | HT | UNIT | restore `damage`% of max power MiscValue; refused if target is isolated |
| 138 | LEAP_BACK | EffectLeapBack (5294) | LT | UNIT | target jumps (backward unless hunter family) with xy MiscValue/10, z `damage`/10 |
| 139 | CLEAR_QUEST | EffectQuestClear (5321) | HT | UNIT | removes quest MiscValue from log and rewarded set |
| 140 | FORCE_CAST | EffectForceCast (1043) | HT | UNIT | the *target* casts `TriggerSpell` (4.8) |
| 141 | FORCE_CAST_WITH_VALUE | EffectForceCast (1043) | HT | UNIT | as 140, base points = `damage` |
| 142 | TRIGGER_SPELL_WITH_VALUE | EffectTriggerSpell (808) | LT / L | UNIT | as 64, base points = `damage` |
| 143 | APPLY_AREA_AURA_OWNER | EffectApplyAreaAura (1385) | HT | UNIT | as 35 |
| 144 | KNOCK_BACK_DEST | EffectKnockBack (5220) | HT | UNIT_AND_DEST | knock back from dest |
| 145 | PULL_TOWARDS_DEST | EffectPullTowards (5383) | HT | UNIT_AND_DEST | pull to dest |
| 146 | ACTIVATE_RUNE | EffectActivateRune (6071) | L | UNIT | resets cooldown of `damage` runes of type MiscValue |
| 147 | QUEST_FAIL | EffectQuestFail (6033) | HT | UNIT | fail quest MiscValue |
| 148 | TRIGGER_MISSILE_SPELL_WITH_VALUE | EffectTriggerMissileSpell (984) | HT / H | NONE | as 32, base points = `damage` |
| 149 | CHARGE_DEST | EffectChargeDest (5191) | L | DEST | caster charges to dest (clipped at first collision when out of LOS) |
| 150 | QUEST_START | EffectQuestStart (6047) | HT | UNIT | offers quest MiscValue (auto-accept if flagged) |
| 151 | TRIGGER_SPELL_2 | EffectTriggerRitualOfSummoning (1101) | H | NONE | `finish()` this spell, then cast `TriggerSpell` triggered |
| 152 | SUMMON_RAF_FRIEND | EffectSummonRaFFriend (6665) | HT | NONE | summon request to target player |
| 153 | CREATE_TAMED_PET | EffectCreateTamedPet (6148) | HT | UNIT | creates pet of creature entry MiscValue for target |
| 154 | DISCOVER_TAXI | EffectDiscoverTaxi (6176) | HT | UNIT | teaches taxi node MiscValue |
| 155 | TITAN_GRIP | EffectTitanGrip (6195) | H | UNIT | refreshes/casts 49152; `SetCanTitanGrip(true)` |
| 156 | ENCHANT_ITEM_PRISMATIC | EffectEnchantItemPrismatic (3060) | HT | ITEM | enchant into prismatic slot (only socket-adding enchants) |
| 157 | CREATE_ITEM_2 | EffectCreateItem2 (1878) | HT | UNIT | create item; loot-crafting spells convert it into `spell_loot_template` items |
| 158 | MILLING | EffectMilling (5805) | HT | ITEM | as prospecting for millable items |
| 159 | ALLOW_RENAME_PET | EffectRenamePet (6422) | HT | UNIT | hunter pet may be renamed again |
| 160 | FORCE_CAST_2 | EffectForceCast (1043) | HT | UNIT | as 140 |
| 161 | TALENT_SPEC_COUNT | EffectSpecCount (6459) | HT | UNIT | `UpdateSpecCount(damage)` |
| 162 | TALENT_SPEC_SELECT | EffectActivateSpec (6473) | HT | UNIT | `ActivateSpec(damage-1)` |
| 163 | 163 | NULL | - | UNIT | - |
| 164 | REMOVE_AURA | EffectRemoveAura (6522) | HT | UNIT | `RemoveAurasDueToSpell(TriggerSpell)` (any caster) |

Counts: 21 effect numbers map to `EffectUnused`; 5 to `EffectNULL` (0, 12, 82, 135, 163) and 70 calls
it; the remaining 139 numbers map to 122 distinct handler functions (124 `Spell::Effect*` bodies in the file, minus `EffectNULL` and `EffectUnused`). Handlers shared by several numbers: `EffectWeaponDmg`
(17, 31, 58, 121), `EffectApplyAreaAura` (35, 65, 119, 128, 129, 143), `EffectTriggerSpell` (64, 142),
`EffectTriggerMissileSpell` (32, 148), `EffectForceCast` (140, 141, 160), `EffectSummonObject`
(104-107), `EffectKnockBack` (98, 144), `EffectPullTowards` (124, 145).

### 2.2 `SpellEffectHandleMode` - `game/Spells/Spell.h:244-250`, 4 values

| value | called from | what the handler sees |
|---|---|---|
| `SPELL_EFFECT_HANDLE_LAUNCH` | `Spell::HandleLaunchPhase` `Spell.cpp:4586-4593`, once per effect, no target | caster-only movement (jump dest, charge dest), rune activation, trigger spell without unit target |
| `SPELL_EFFECT_HANDLE_LAUNCH_TARGET` | `DoAllEffectOnLaunchTarget` `Spell.cpp:4682`, once per (target, effect), at launch, before travel time | amount computation: school damage, weapon damage, heals, interrupt, charge, jump, leap back, trigger spell |
| `SPELL_EFFECT_HANDLE_HIT` | `_handle_immediate_phase` `Spell.cpp:4386`, once per effect, no target, at hit time | object creation: summons, persistent area aura, gameobjects, pet summon, farsight, self-resurrect, stuck |
| `SPELL_EFFECT_HANDLE_HIT_TARGET` | `DoSpellHitOnUnit` `Spell.cpp:3341/3345`, `DoAllEffectOnTarget(GO)` `3439`, `(Item)` `3460`, far targets `2663` | state changes on the struck object: aura application, dispel, power drain/burn/energize, teleport, knock back, instakill, everything else |

Every handler first returns unless `effectHandleMode` is its phase; a handler can act in two
(trigger spell: LT or L; trigger missile, send event: HT or H; charge: only LT). An effect number is
therefore invoked up to four times per cast and does its work in the phase(s) its handler accepts.

### 2.3 Enumerations the handlers branch on

`Powers` `shared/SharedDefines.h:255-267`, 7 real values + `MAX_POWERS`, `POWER_ALL`, `POWER_HEALTH`
(10 names): `POWER_MANA` 0 (drain/burn subtract crit-damage reduction only for mana, 1444/1531; resurrect
restores it), `POWER_RAGE` 1 (zeroed on self-resurrect), `POWER_FOCUS` 2, `POWER_ENERGY` 3 (filled on
self-resurrect; Ferocious Bite spends it), `POWER_HAPPINESS` 4, `POWER_RUNE` 5, `POWER_RUNIC_POWER` 6,
`MAX_POWERS` 7 (power effects refuse `MiscValue >= MAX_POWERS`, 1427/1510/1995/2107), `POWER_ALL` 127,
`POWER_HEALTH` 0xFFFFFFFE.

`DispelType` `shared/SharedDefines.h:1373-1388`, 12 values + `DISPEL_MAX`: `DISPEL_NONE` 0, `DISPEL_MAGIC`
1 (friendly/hostile polarity check in `GetDispellableAuraList`, `Unit.cpp:5686-5691`), `DISPEL_CURSE` 2,
`DISPEL_DISEASE` 3, `DISPEL_POISON` 4, `DISPEL_STEALTH` 5, `DISPEL_INVISIBILITY` 6, `DISPEL_ALL` 7
(expands to `DISPEL_ALL_MASK` = magic|curse|disease|poison, `SpellInfo.cpp:1980-1987`),
`DISPEL_SPE_NPC_ONLY` 8, `DISPEL_ENRAGE` 9, `DISPEL_ZG_TICKET` 10, `DESPEL_OLD_UNUSED` 11.
Dispel effects read the type from MiscValue and build a bit mask `1 << type`.

`Mechanics` `shared/SharedDefines.h:1311-1351`, 37 values + `MAX_MECHANIC`: NONE 0, CHARM 1,
DISORIENTED 2, DISARM 3, DISTRACT 4, FEAR 5, GRIP 6, ROOT 7, SLOW_ATTACK 8, SILENCE 9, SLEEP 10,
SNARE 11, STUN 12, FREEZE 13, KNOCKOUT 14, BLEED 15 (Cloak of Shadows case stops at a bleed, 895;
dispel-mechanic BasePoints 1 removes one bleed only, 5444-5448), BANDAGE 16, POLYMORPH 17, BANISH 18
(only dispelled by a spell with `SPELL_ATTR0_NO_IMMUNITIES`, `Unit.cpp:5694-5698`), SHIELD 19,
SHACKLE 20, MOUNT 21, INFECTED 22, TURN 23, HORROR 24, INVULNERABILITY 25, INTERRUPT 26, DAZE 27,
DISCOVERY 28, IMMUNE_SHIELD 29, SAPPED 30, ENRAGED 31, WOUNDED 32, INFECTED_2 33, INFECTED_3 34,
INFECTED_4 35, TAUNTED 36. `EffectDispelMechanic` tests `GetAllEffectsMechanicMask() & (1ULL << MiscValue)`.

`SpellDmgClass` `shared/SharedDefines.h:1547-1553`, 4 values: NONE 0, MAGIC 1, MELEE 2, RANGED 3. Read
by the Cloak of Shadows case (899, 913) and by the hit phase for proc flags and AoE reduction.

`SpellPreventionType` `shared/SharedDefines.h:1555-1560`, 3 values: NONE 0, SILENCE 1 (only these are
interruptible by `EffectInterruptCast`, 3940), PACIFY 2.

`CurrentSpellTypes` `game/Entities/Unit/Unit.h:556-562`, 4 values: MELEE 0, GENERIC 1, CHANNELED 2,
AUTOREPEAT 3; `CURRENT_FIRST_NON_MELEE_SPELL` 1, `CURRENT_MAX_SPELL` 4. Interrupt loops 1..2
(3932); sanctuary loops 1..3 (4234).

`DamageEffectType` `game/Entities/Unit/Unit.h:255-263`, 6 values: `DIRECT_DAMAGE` 0 (white hits),
`SPELL_DIRECT_DAMAGE` 1 (all direct spell damage bonuses here), `DOT` 2 (consumed-DoT recomputation,
428; HoT, 1613), `HEAL` 3, `NODAMAGE` 4 (instakill, 300), `SELF_DAMAGE` 5.

`SpellValueMod` `game/Spells/SpellDefines.h:119-132`, 11 values: BASE_POINT0, BASE_POINT1, BASE_POINT2
(set from `damage` by the *_WITH_VALUE effects), RADIUS_MOD, MAX_TARGETS, AURA_STACK, AURA_DURATION,
FORCED_CRIT_RESULT, MISCVALUE0, MISCVALUE1, MISCVALUE2.

`SummonCategory` `shared/SharedDefines.h:3514-3522`, 6 values: WILD 0, ALLY 1 (summon takes owner and
faction), PET 2 (old minions of same entry removed, then guardian), PUPPET 3, VEHICLE 4 (caster casts a
ride spell on it), UNK 5. Dispatch at `SpellEffects.cpp:2511-2666`.

`SummonType` `shared/SharedDefines.h:3525-3539`, 13 values: NONE 0, PET 1, GUARDIAN 2, MINION 3 (these
three and GUARDIAN2 -> `SummonGuardian`), TOTEM 4 (health = `damage` when non-zero), MINIPET 5
(placed at a fixed angle, passive, immune, follows), GUARDIAN2 6, WILD2 7, WILD3 8 (default branch:
timed or dead-despawn creatures, `numSummons` copies), VEHICLE 9, VEHICLE2 10, LIGHTWELL 11, JEEVES 12.

`TempSummonType` `game/Entities/Object/Object.h:48-60`, 10 values: TIMED_OR_DEAD_DESPAWN 1,
TIMED_OR_CORPSE_DESPAWN 2, TIMED_DESPAWN 3 (default summon when duration > 0, 2586), TIMED_DESPAWN_OUT_OF_COMBAT
4, CORPSE_DESPAWN 5, CORPSE_TIMED_DESPAWN 6, DEAD_DESPAWN 7 (default summon when duration <= 0),
MANUAL_DESPAWN 8, DESPAWNED 9, TIMED_DESPAWN_OOC_ALIVE 10.

`GameObjectActions` `game/Entities/GameObject/GameObject.h:75-102`, 25 values: None (logged fatal,
4508), AnimateCustom0-3 (custom animation), Disturb and Open (`Use`), Unlock, Lock (toggle locked
flag), OpenAndUnlock (use door, then unlock), Close and Rebuild (`ResetDoorOrButton`), ToggleOpen
(unhandled -> error), Destroy (`UseDoorOrButton(..., true)`), Creation (unhandled), Despawn, MakeInert,
MakeActive (toggle not-selectable), CloseAndLock, UseArtKit0-3 (art kit from
`gameobject_template_addon`), SetTapList (unhandled).

`EnchantmentSlot` `game/Entities/Item/Item.h:167-185`, 13 names: PERM 0 (enchant item), TEMP 1 (temporary
and held-item enchants), SOCK 2, SOCK_2 3, SOCK_3 4, BONUS 5, PRISMATIC 6 (prismatic enchant),
MAX_INSPECTED 7, PROP_0..PROP_4 7-11, MAX 12.

---

## 3. The order of work

### 3.1 One effect invocation: `Spell::HandleEffects` `Spell.cpp:5823-5847`

1. If the cast carries `TRIGGERED_IGNORE_EFFECTS`, nothing happens.
2. Set `effectHandleMode`, `unitTarget`, `itemTarget`, `gameObjTarget`, `destTarget = &m_destTargets[i]`.
3. `damage = CalculateSpellDamage(i, nullptr)` - recomputed every invocation (random die roll each time;
   `DamageMultiplier` deliberately not applied here, 5838).
4. `CallScriptEffectHandlers(i, mode)` (`Spell.cpp:8962`): every loaded `SpellScript`'s
   `OnEffectLaunch` / `OnEffectLaunchTarget` / `OnEffectHit` / `OnEffectHitTarget` hooks for this
   effect run; any of them may prevent the default.
5. If not prevented: `(this->*SpellEffects[eff])(i)`.

### 3.2 A cast, from the effects' point of view

```
prepare -> cast
  HandleLaunchPhase                                   Spell.cpp:4581
    for each effect: HandleEffects(LAUNCH)            4586-4593
    multiplier[i] = CalcDamageMultiplier              4595-4598
    for each target:
      (ammo; combat start)
      DoAllEffectOnLaunchTarget                       4664
        for each effect in target mask:
          m_damage = m_healing = m_damageBeforeTakenMods = 0
          HandleEffects(unit, LAUNCH_TARGET)          4682
          if m_damage > 0 and (area aura | area targeting | non-magic chain):
              m_damage = CalculateAOEDamageReduction; players: x10/targets if >10 targets   4684-4697
          if chained: m_damage *= m_damageMultipliers[i]; multiplier compounds             4700-4704
          target.damage += m_damage; target.damageBeforeTakenMods += ...                    4705-4706
        crit roll: SpellDoneCritChance (caster) -> SpellTakenCritChance (target)           4718-4738
  handle_immediate / _handle_immediate_phase          4218 / 4366
    HandleThreatSpells
    for each effect: HandleEffects(HIT)               4380-4387
    item targets: DoAllEffectOnTarget(item) -> HandleEffects(HIT_TARGET)
  (travel time for delayed spells)
  DoAllEffectOnTarget(unit)                           2627
    sanctuary windows can swallow the hit             2670-2679
    m_damage = target.damage; m_healing = -target.damage          2692-2693
    DoSpellHitOnUnit                                  3088
      immunity strips effects from the mask           3100-3126
      HITBYSPELL interrupt flags / assist handling    3141-3184
      diminishing returns group and level             3195-3216
      create or refresh the Aura for aura effects     3221-3327
      HandleEffects(HIT_TARGET) for each effect, SANCTUARY deferred to last   3329-3345
    if m_healing > 0: crit heal, HealBySpell, threat = gain*0.5 (paladin x0.5), procs    2828-2880
    else if m_damage > 0: damage immunity, CalculateSpellDamageTaken (crit, armor,
         resist, absorb, block), DealDamageMods, health leech heal-back, log,
         DealSpellDamage, procs, weapon item procs                                       2882-2976
    else: procs with NODAMAGE                                                            2978-3003
    combat, AI SpellHit, DoTriggersOnSpellHit (pre-cast spell, ADD_TARGET_TRIGGER auras,
         spell_linked_spell)                                                              3038-3085
  DoAllEffectOnTarget(gameobject) -> HandleEffects(HIT_TARGET)                           3419
  _handle_finish_phase: combo points spent / gained, extra attacks                       4389-
```

Consequences for the instant effects:
- **Damage and heal amounts are fixed at launch**, against the caster's and target's state at launch
  (bonus done and bonus taken are both applied in the LT handlers, 683-684, 1649-1651), then mitigated
  and dealt at hit.
- **The heal sign convention**: heals subtract from `m_damage` at launch; at hit `m_healing =
  -target.damage` turns that into a positive heal (`Spell.cpp:2693`). A spell's net damage and heal on
  one target are one signed number.
- **HIT_TARGET handlers may still add**: `EffectHealthLeech` and `EffectPowerBurn` add to `m_damage`
  at hit (1726, 1544), `EffectHealMaxHealth` adds to `m_healing` (3918); these run inside
  `DoSpellHitOnUnit`, before the damage/heal block, so they are dealt in the same hit.
- **Aura first, then the other effects**: the aura object is created before any HIT_TARGET handler, so
  `EffectApplyAura` only attaches its effect to `m_spellAura` (1382).
- **Sanctuary last** among a target's effects (`Spell.cpp:3333-3345`).

### 3.3 Inside the amount handlers

School damage (`EffectSchoolDMG` 330-689):
1. LT only; target alive.
2. Family switch (339-675): shared damage (`SPELL_ATTR0_CU_SHARE_DAMAGE`: `damage /= count of targets of
   this effect`, 344-352); class cases that add flat values (block value, attack power x factor,
   combo points x factor, weapon range), multiply by consumed stacks (`damage *= doses`, 554), or
   consume another aura (the DoT whose remaining ticks are converted into direct damage and which is
   then removed, 400-443; `apply_direct_bonus = false`).
3. If an original caster exists and the bonus was not suppressed: clamp at 0, then
   `SpellDamageBonusDone(target, ..., SPELL_DIRECT_DAMAGE, effIndex)` then
   `target->SpellDamageBonusTaken(...)` (677-685).
4. `m_damage += damage`.

Heal (`EffectHeal` 1547-1667):
1. LT; target alive; `damage >= 0`; healer = original caster if set.
2. Special cases: consume a stacked buff for its amount (1565-1576); consume the shortest own (else
   anyone's) HoT of a family and add `tick x tickcount` (1578-1639); percent-of-max-health heal
   (1641-1646).
3. General: `SpellHealingBonusDone`, record `m_damageBeforeTakenMods -= amount`, `SpellHealingBonusTaken`.
4. `m_damage -= addhealth`.

`EffectHealPct` (1669): `CountPctFromMaxHealth(damage)` through done/taken bonuses.
`EffectHealMechanical` (1688): `damage` through done/taken bonuses.

Weapon damage (`EffectWeaponDmg` 3528-3870): 4.3.

Power drain (1421): 4.4. Power burn (1504): 4.4. Energize (1975, 2087): 4.4.

---

## 4. The rules

### 4.1 The effect value (`damage`)

`SpellEffectInfo::CalcValue` `SpellInfo.cpp:409-523`, through `WorldObject::CalculateSpellDamage`
(`Object.cpp:3371-3374`) with `m_spellValue->EffectBasePoints[i]` as base:
1. `basePoints` (per-cast override or static).
2. `+ (clamp(level, BaseLevel, MaxLevel) - max(BaseLevel, SpellLevel)) * RealPointsPerLevel` when
   per-level points are non-zero.
3. Die roll: `DieSides` 0 -> none; 1 -> +1; otherwise `+ irand(1, DieSides)` (or `(DieSides, 1)` if
   negative).
4. `+ PointsPerComboPoint * caster combo points`.
5. `ApplyEffectModifiers` (spell modifiers on the effect value).
6. Creature casters of spells with `SPELL_ATTR0_SCALES_WITH_CREATURE_LEVEL` and no per-level points:
   scaled by the ratio of creature base damage at caster level to that at spell level, for a fixed
   list of effects (SCHOOL_DAMAGE, DUMMY, POWER_DRAIN, HEALTH_LEECH, HEAL, WEAPON_DAMAGE, POWER_BURN,
   SCRIPT_EFFECT, NORMALIZED_WEAPON_DMG, the three *_WITH_VALUE) and aura types (`SpellInfo.cpp:460-517`).

`CalcBaseValue` writes a base point so that the next `CalcValue` yields the wanted number (used when
one effect rewrites another's base points, `SpellEffects.cpp:435`).

### 4.2 Modifiers and how they combine (in the effect handlers)

- Damage-type amounts pass through two functions in fixed order: **done** (caster side,
  `Unit::SpellDamageBonusDone` `Unit.cpp:8506`) then **taken** (target side, `SpellDamageBonusTaken`
  `8680`). Heals: `SpellHealingBonusDone` `9324` then `SpellHealingBonusTaken` `9444`. Melee and
  weapon: `MeleeDamageBonusDone` `9924` then `MeleeDamageBonusTaken` `10114`. Their internals are a
  different part of this survey.
- Percent helpers: `AddPct(x, p)` = x * (1 + p/100); `ApplyPct(x, p)` = x * p/100;
  `CalculatePct(base, p)` = base * p/100. Effect code accumulates class percent bonuses into one
  `totalDamagePercentMod` by repeated `AddPct` - **multiplicative** among themselves (3557, 3571-3762).
- Chain multiplier: each successive target of a chain gets the previous multiplier times
  `CalcDamageMultiplier` (`Spell.cpp:4700-4704`).
- AoE: effects that are area auras, area-targeted, or non-magic chains get
  `CalculateAOEDamageReduction`, and a player's AoE damage on more than 10 targets is scaled by 10/N
  (`Spell.cpp:4684-4697`).
- Shared damage (`SPELL_ATTR0_CU_SHARE_DAMAGE`) divides by the number of targets of that effect, for
  school damage before bonuses (351) and for weapon damage after bonuses (3859-3867).
- Damage is clamped to >= 0 before bonuses (680-681, 3852).

### 4.3 Weapon damage (`EffectWeaponDmg` 3528-3870)

1. LT only; target alive.
2. **Only the last weapon-type effect of the spell runs**: if a later effect index is WEAPON_DAMAGE,
   WEAPON_DAMAGE_NOSCHOOL, NORMALIZED_WEAPON_DMG or WEAPON_PERCENT_DAMAGE, return (3543-3554). All
   weapon effects of the spell are then folded into one computation.
3. Family cases set `totalDamagePercentMod` (start 100), `spell_bonus` (flat), `normalized`
   (3557-3767); some add combo points or stack an aura.
4. Over all effects (3772-3790): WEAPON_DAMAGE / NOSCHOOL add their value to `fixed_bonus`;
   NORMALIZED adds and sets `normalized`; PERCENT sets `weaponDamagePercentMod` (`ApplyPct` from 100).
5. If the cast is physical and there is a flat bonus: `fixed_bonus` and `spell_bonus` are multiplied by
   the caster's `UNIT_MOD_DAMAGE_MAINHAND/OFFHAND/RANGED` `TOTAL_PCT` (3792-3815).
6. `weaponDamage = CalculateDamage(attackType, normalized, isPhysical)` (rolled weapon damage;
   `Unit.cpp:3174`).
7. **Sequence is important** (3829): walking effects in index order, a fixed-bonus effect adds
   `fixed_bonus`, a percent effect applies `weaponDamagePercentMod` - so the effect order decides
   whether the flat bonus is multiplied.
8. `+ spell_bonus`, then `ApplyPct(totalDamagePercentMod)`, clamp >= 0.
9. `MeleeDamageBonusDone`, `MeleeDamageBonusTaken`; shared-damage split; `m_damage +=`.

### 4.4 Power

- Effects that act on a power read the power from MiscValue and refuse out-of-range values.
- Drain (1421): target must be alive, have that power active, `damage >= 0`. Spell damage bonuses
  apply to the drained amount (1436-1440). For mana, the amount is reduced by the target's spell crit
  damage reduction (1444-1445). `ModifyPower(-x)` returns the amount actually removed; the caster gains
  `removed * CalcValueMultiplier`, never from itself (1452-1459). Logged.
- Burn (1504): same entry checks; one hardcoded percent-of-max-power form capped at 2x of the caster's
  (1519-1527); crit reduction for mana; damage = removed x `CalcValueMultiplier` added to `m_damage`
  (1542-1544) - it then goes through the normal damage pipeline at hit.
- Energize (1975): caster must be a unit; target alive; refused (immune message) if
  `IsImmunedToAuraPeriodicTick`; a player target must use that power unless the spell is a potion or
  spellbook-only; target max power must be > 0; level-based decrement for a few spells; negative ->
  nothing; `EnergizeBySpell` (`Unit.cpp:8166`).
- Energize percent (2087): refused if the target is `UNIT_STATE_ISOLATED`; `CalculatePct(maxPower, damage)`.
- Destroy all totems (5519): refunds `damage`% of their mana costs (flat + percent of base mana) via a
  custom-value spell.

### 4.5 Dispel, dispel mechanic, steal

Dispel (`EffectDispel` 2704-2816):
1. Mask from MiscValue (`GetDispelMask`).
2. `GetDispellableAuraList(caster, mask, list, spell)` (`Unit.cpp:5648-5708`): visible, non-passive
   auras whose dispel type is in the mask; for magic, only positive auras of a hostile target and
   negative auras of a friendly one (neutral not at war counts as friendly); banish only by a spell
   with `NO_IMMUNITIES`; each entry carries the number of charges (if `SPELL_ATTR7_DISPEL_REMOVES_CHARGES`)
   or stacks.
3. Loop `damage` times while candidates remain: pick a random entry; chance =
   `Aura::CalcDispelChance(target, offensive)` (`SpellAuras.cpp:1221-1240`: 100 minus the aura caster's
   `SPELLMOD_RESIST_DISPEL_CHANCE` minus, for offensive dispels, the target's
   `SPELL_AURA_MOD_DISPEL_RESIST`, clamped 0..100). Chance 0 -> drop the entry without consuming an
   attempt. Success -> record, decrement its charges, drop it at 0. Failure -> record in the fail
   packet. Every non-zero attempt counts.
4. Fail packet `SMSG_DISPEL_FAILED`; friendly target -> caster enters its combat through
   `ForwardThreatForAssistingMe(caster, 0)`.
5. Success: `SMSG_SPELLDISPELLOG`; for each, `RemoveAurasDueToSpellByDispel(spell, dispeller, caster,
   charges)` (`Unit.cpp:4969`): aura script `OnDispel`, then lose charges or stacks with remove mode
   `AURA_REMOVE_BY_ENEMY_SPELL`, then `AfterDispel`.
6. One hardcoded follow-up (heal on successful devour).

Charges and stacks are one unit of dispel: one attempt removes one charge or one stack. The number of
distinct auras, not their stacks, decides the selection odds (comment 5917-5919, `Unit.cpp:5700-5702`).

Dispel mechanic (`EffectDispelMechanic` 5416-5461): over all auras *owned* by the target and applied to
it, roll `CalcDispelChance` first, then test the mechanic mask; queue matches; `BasePoints == 1` stops
after the first. Removes them with `AURA_REMOVE_BY_ENEMY_SPELL` (whole aura, not a stack). No polarity
check. Friendly target -> assist combat.

Steal (`EffectStealBeneficialBuff` 5885-5992): never from self; candidates are owned auras in the mask
that are positive on the target, not passive, not `SPELL_ATTR4_CANNOT_BE_STOLEN`; same random-attempt
loop with dispel chance; success -> `RemoveAurasDueToSpellBySteal(spell, caster, stealer)` (moves to
the stealer, `Unit.cpp:5033`); `SMSG_SPELLSTEALLOG`.

Hardcoded mass removal (trigger-spell case 35729, 882-925): removes all non-positive, non-passive
auras that are magic class or in the all-dispel mask or a generic "none" class aura made only of
periodic damage/trigger/dummy effects; it returns (stops the whole loop) at the first bleed aura.

### 4.6 Summons

`EffectSummonType` (2448-2673), H phase:
- Entry MiscValue (or `m_spellValue->MiscVal`), properties MiscValueB from `SummonProperties.dbc`;
  needs an original caster.
- Duration = spell duration modified by `SPELLMOD_DURATION`. Personal spawn if properties flag says
  only visible to summoner.
- Count = `damage` for a hardcoded list of properties ids, else 1 (2487-2509).
- Category/type dispatch (2511-2666), then creator GUID set and logged.

`SummonGuardian` (6274-6420): owner = totem's owner or pet's owner if the caster is one; level = owner
level (item-specific overrides; engineering skill/5), clamped to max player level + boss diff; position
= dest if single and not SUMMON_PET or dest is DB with no radius, else random within 5 yd; `InitStatsForLevel`
when the level differs; follow angle spread when several; follow owner; ALLY category takes owner faction.

`EffectSummonPet` (3354): existing pet of the same entry is teleported, healed to full, power filled,
cooldowns cleared, and non-passive non-pet-aura auras removed; otherwise old pet removed and new pet
summoned at full health with a new name.

### 4.7 Movement effects

- Jump speeds (`CalculateJumpSpeeds` 1212-1239): horizontal = min(run speed x 3 x ValueMultiplier,
  max(28, current run speed x 4)); height = g x t^2 / 8 clamped between MiscValue/10 (default 0.5) and
  MiscValueB/10 (default 1000); vertical = sqrt(2 g h).
- Knock back (5220-5292): skipped (unless target check is ENTRY) for non-beast vehicles, passengers,
  world/dungeon bosses, knockback-immune creatures, giants; skipped if rooted; **interrupts non-melee
  casts**; horizontal = MiscValue x 0.1, vertical = `damage` x 0.1; nothing if both <= 0.1; origin =
  reflection source, else dest (KNOCK_BACK_DEST), else caster.
- Pull towards (5383): to dest or caster (+1 z); horizontal = MiscValue x 0.1 (default 30); vertical
  from distance and gravity.
- Charge (5148): speed = spell speed or `SPEED_CHARGE`; uses a pre-generated path if one exists, else
  first collision point at the target's combat reach.
- Leap back (5294): xy MiscValue/10, z `damage`/10.
- Teleport (1241): needs a destination; same map: vehicle teleport or near teleport; other map:
  players only.

### 4.8 What may trigger what

- `EffectTriggerSpell` (808-982): LT - casts at `unitTarget` only if the triggered spell
  `NeedsToBeTriggeredByCaster`; L - casts at dest/explicit unit/caster only otherwise. Flags =
  `TRIGGERED_FULL_MASK` except `TRIGGERED_NO_PERIODIC_RESET`; original caster carried; *_WITH_VALUE
  writes `damage` into all three base points; if the triggered spell shares the category and has a
  category cooldown, its own spell cooldown is removed first (974-978).
- `EffectTriggerMissileSpell` (984): same split on HT/H, flags default (not full mask).
- `EffectForceCast` (1043): the **target** casts the spell, fully triggered, with the caster as the
  unit target when the spell can take one (1095-1096).
- `EffectTriggerRitualOfSummoning` (1101): finishes the current spell, then casts.
- `EffectDummy`/`EffectScriptEffect`: DB `spell_scripts` and script hooks.
- `EffectSendEvent`: zone script, instance script, DB `event_scripts`.
- Hit-phase trigger sources outside this file: `ADD_TARGET_TRIGGER` auras, `spell_linked_spell` with
  `SPELL_LINK_HIT`, procs (`ProcSkillsAndAuras`) (`Spell.cpp:2877`, `2966`, `3350-3417`).

### 4.9 Interruption

`EffectInterruptCast` (3921-3954), LT: for the generic and channeled current spells of the target:
interruptible if (casting, or preparing with cast time > 0) and `PreventionType == SILENCE` and (generic
with `InterruptFlags & SPELL_INTERRUPT_FLAG_INTERRUPT` or channeled with `ChannelInterruptFlags &
CHANNEL_INTERRUPT_FLAG_INTERRUPT`). Then: the interrupted spell's **school is prohibited** for the
interrupting spell's duration (modified by `ModSpellDuration`, i.e. diminishing/duration mods), the
interrupt is logged, and `InterruptSpell`. Other interrupting effects: knock back interrupts
non-melee casts unconditionally (5247-5248); sanctuary interrupts enemy casts aimed at the target
(4229-4257) except world/dungeon bosses' phase-ignoring spells and spells whose effects do not truly
target a unit.

### 4.10 Combat exit (sanctuary)

`EffectSanctuary` (4203-4261): re-evaluate suppressed threat; player outside dungeons -> `CombatStop`
(PvE stop, PvP suppressed); otherwise every threat entry the target holds on others is scaled to 0.
Then the interrupt above; then `m_lastSanctuaryTime = now`. That timestamp makes the hit phase swallow
hostile delayed spells launched before it and hostile instant spells within 400 ms after it
(`Spell.cpp:2670-2679`).

### 4.11 Threat effects

- THREAT (3872): flat `damage` threat, not modified by threat reduction, skipped for friendly or
  threat-list-less targets.
- ATTACK_ME (3495): fails silently if the target has no threat list or the caster is already its
  victim; else `MatchUnitThreatToHighestThreat(caster)`.
- MODIFY_THREAT_PERCENT (5622): `ModifyThreatByPercent(caster, damage)`.
- REDIRECT_THREAT (6215): `RegisterRedirectThreat(spell, target, damage%)`.
- Heal threat: gain x 0.5, x 0.5 again for paladins, spread through `ForwardThreatForAssistingMe`
  (`Spell.cpp:2863-2866`). Dispel on a friend: zero-threat assist (2783-2784, 5459-5460).

### 4.12 Death and resurrection

- Instakill: deals current health as NODAMAGE damage from the caster; skipped for one specific aura
  and god mode (284-289).
- Resurrect / resurrect new: only dead, in-world players with no pending request; the effect stores a
  request (caster position, health, mana) and sends it - the target accepts later.
- Self resurrect: immediate; flat when `damage < 0`, percent otherwise.
- Resurrect pet: percent health, repositioned, state cleared.

### 4.13 Immunity checks inside handlers

Most immunity is checked before the handler (effect-level immunity strips the effect from the mask,
`Spell.cpp:3100-3126`; damage immunity zeroes damage at hit, `2890`). Inside this file:
`IsImmunedToAuraPeriodicTick` refuses energize and heal-max-health (1989, 3904); `UNIT_STATE_ISOLATED`
refuses energize-percent (2101); knock back refuses bosses, giants, knockback-immune creatures, rooted
units.

### 4.14 Items and enchantments (mechanics-adjacent)

Temporary enchant duration: 1 h default, 30 min shaman, per-spell exceptions (3226-3267); charges from
the enchantment record. Held-item enchant: duration = spell duration, else `damage` s, else 10 s; not
applied over a different existing temporary enchant (4652-4654). Enchanting: remove old enchant effect,
set, apply new (3040-3045). Item creation: count clamped to stack size; extra-item rolls repeat while
the chance succeeds; partial store when bags are full (1786-1840).

---

## 5. Where the data comes from

| what | source |
|---|---|
| Effect type, values, misc values, trigger spell, item type, radius, targets, multipliers | DBC `Spell.dbc` loaded into `SpellInfo`/`SpellEffectInfo` (corrections in `SpellMgr`/`SpellInfoCorrections`, other parts) |
| Summon properties | DBC `SummonProperties.dbc` (`sSummonPropertiesStore`, 2461, 3375) |
| Enchantments | DBC `SpellItemEnchantment.dbc` (3030, 3078, 3219, 4645) |
| Glyphs | DBC `GlyphProperties`, `GlyphSlot` (4561-4563) |
| Factions | DBC `Faction`, `FactionTemplate` (4959, 6241) |
| Areas (duel flag) | DBC `AreaTable` (4298) |
| Sounds | DBC `SoundEntries` (6450, 6513) |
| Taxi nodes | DBC `TaxiNodes` (6191) |
| Locks | DBC `Lock` (`CanOpenLock`, `Spell.cpp` after 4740) |
| Spell-specific DB scripts | world table `spell_scripts` (`sSpellScripts`, key `spellId | effIndex << 24`, 792, 4200) |
| Event scripts | world table `event_scripts` (`sEventScripts`, 1501) |
| Pet auras | world table `spell_pet_auras` (`SpellMgr.cpp:2435-2442`) |
| Random item results | world table `spell_loot_template` (`LootTemplates_Spell`, 1910, 1933) |
| Spell groups (elixirs) | `spell_group` via `SpellMgr` (2056-2069) |
| Linked spells on hit | `spell_linked_spell` (`Spell.cpp:3405`) |
| GO art kits | `gameobject_template_addon` (4493-4504) |
| Quests, items, gameobject templates, pet names | `ObjectMgr` templates |
| Config | `CONFIG_SKILL_PROSPECTING`, `CONFIG_SKILL_MILLING`, `CONFIG_MAX_PLAYER_LEVEL`, `CONFIG_WORLD_BOSS_LEVEL_DIFF` |

In code: the whole handler table; every per-spell, per-family and per-icon special case (by spell id,
`SpellFamilyName`, `SpellFamilyFlags`, `SpellIconID`, `SpellVisual`, category), which form most of the
bulk of `EffectSchoolDMG`, `EffectDummy`, `EffectTriggerSpell`, `EffectHeal`, `EffectEnergize`,
`EffectWeaponDmg`, `EffectScriptEffect`, `EffectTeleportUnits`, `EffectEnchantItemTmp`,
`SummonGuardian`; constants such as knock ratio 0.1, jump bounds, sanctuary 400 ms, heal threat 0.5.

Script hooks:
- `SpellScript` per-effect hooks `OnEffectLaunch`, `OnEffectLaunchTarget`, `OnEffectHit`,
  `OnEffectHitTarget`, each able to prevent the default handler (`Spell.cpp:8962-9002`,
  `SpellScript.h:188-337`); before/on/after-hit hooks around the target (`Spell.cpp:2700-2701`,
  `2821`, `3084`).
- `sScriptMgr->OnDummyEffect` (GO / creature / item) (796-805).
- `sScriptMgr->OnPlayerCreateItem` (1861), `OnPlayerDuelRequest` (4356), `OnGossipHello` (2149),
  `AnticheatSetUnderACKmount` (movement effects).
- Zone and instance scripts `ProcessEvent` (1496-1499); GO AI `GossipHello` (2152).
- Aura scripts `OnDispel` / `AfterDispel` (via `Unit.cpp:4979-4987`).

---

## 6. Function by function (`SpellEffects.cpp`)

| lines | function | what it does |
|---|---|---|
| 70-237 | `SpellEffects[]` | effect number -> handler table |
| 239-242 | `EffectNULL` | log only |
| 244-247 | `EffectUnused` | empty |
| 249-277 | `EffectResurrectNew` | resurrection request, flat health, mana MiscValue |
| 279-301 | `EffectInstaKill` | kill target for its current health |
| 303-328 | `EffectEnvironmentalDMG` | environmental damage (player) or logged damage mods |
| 330-689 | `EffectSchoolDMG` | direct spell damage amount at launch, with family cases and done/taken bonuses |
| 691-806 | `EffectDummy` | hardcoded cases, pet auras, DB spell scripts, dummy-effect script hook |
| 808-982 | `EffectTriggerSpell` | trigger another spell at launch (target or dest), with special cases |
| 984-1041 | `EffectTriggerMissileSpell` | trigger another spell at hit |
| 1043-1099 | `EffectForceCast` | make the target cast a spell |
| 1101-1118 | `EffectTriggerRitualOfSummoning` | finish and cast the trigger spell |
| 1120-1143 | `EffectJump` | caster jumps to target unit |
| 1145-1210 | `EffectJumpDest` | caster jumps to destination |
| 1212-1239 | `CalculateJumpSpeeds` | horizontal/vertical jump speeds from distance and misc values |
| 1241-1372 | `EffectTeleportUnits` | teleport target to destination; post-effects |
| 1374-1383 | `EffectApplyAura` | attach this effect to the aura created at hit |
| 1385-1394 | `EffectApplyAreaAura` | same, for area aura effects |
| 1396-1419 | `EffectUnlearnSpecialization` | player unlearns a spell |
| 1421-1461 | `EffectPowerDrain` | remove target power, give a multiple to caster |
| 1463-1502 | `EffectSendEvent` | run event script |
| 1504-1545 | `EffectPowerBurn` | remove target power, deal a multiple as damage |
| 1547-1667 | `EffectHeal` | heal amount at launch, HoT consumption cases, done/taken bonuses |
| 1669-1686 | `EffectHealPct` | heal percent of max health |
| 1688-1704 | `EffectHealMechanical` | heal flat with bonuses |
| 1706-1737 | `EffectHealthLeech` | damage that heals caster (heal-back in Spell.cpp) |
| 1739-1867 | `DoCreateItem` | create item stack in player bags with crafting rolls |
| 1869-1876 | `EffectCreateItem` | create `ItemType` |
| 1878-1916 | `EffectCreateItem2` | create item or loot-crafting result |
| 1918-1935 | `EffectCreateRandomItem` | spell loot into bags |
| 1937-1973 | `EffectPersistentAA` | dynamic object with area aura at destination |
| 1975-2085 | `EffectEnergize` | restore power |
| 2087-2121 | `EffectEnergizePct` | restore percent of max power |
| 2123-2186 | `SendLoot` | GO use/gossip or open loot window |
| 2188-2307 | `EffectOpenLock` | lock check, loot or unlock, gather skill-up |
| 2309-2420 | `EffectSummonChangeItem` | replace cast item with another, same slot |
| 2422-2446 | `EffectProficiency` | add weapon/armor proficiency |
| 2448-2673 | `EffectSummonType` | summon creatures by summon category and type |
| 2675-2701 | `EffectLearnSpell` | player learns spell |
| 2704-2816 | `EffectDispel` | random dispel attempts by dispel type |
| 2818-2824 | `EffectDualWield` | allow dual wield |
| 2826-2830 | `EffectPull` | no-op |
| 2832-2847 | `EffectDistract` | distract target toward destination |
| 2849-2862 | `EffectPickPocket` | pickpocket loot |
| 2864-2894 | `EffectAddFarsight` | farsight dynamic object |
| 2896-2910 | `EffectUntrainTalents` | talent wipe confirm |
| 2912-2924 | `EffectTeleUnitsFaceCaster` | teleport to dest facing caster |
| 2926-2940 | `EffectLearnSkill` | set skill step |
| 2942-2974 | `EffectAddHonor` | reward honor |
| 2976-2990 | `EffectTradeSkill` | no-op |
| 2992-3058 | `EffectEnchantItemPerm` | permanent enchant / vellum |
| 3060-3125 | `EffectEnchantItemPrismatic` | prismatic socket enchant |
| 3127-3292 | `EffectEnchantItemTmp` | temporary enchant with duration and charges |
| 3294-3352 | `EffectTameCreature` | creature becomes pet |
| 3354-3467 | `EffectSummonPet` | summon or refresh pet |
| 3469-3493 | `EffectLearnPetSpell` | pet learns spell |
| 3495-3526 | `EffectTaunt` | match top threat |
| 3528-3870 | `EffectWeaponDmg` | combined weapon damage of all weapon effects |
| 3872-3890 | `EffectThreat` | flat threat |
| 3892-3919 | `EffectHealMaxHealth` | heal to full / for caster max health |
| 3921-3954 | `EffectInterruptCast` | interrupt and school lockout |
| 3956-4005 | `EffectSummonObjectWild` | ownerless gameobject |
| 4007-4201 | `EffectScriptEffect` | hardcoded cases, DB spell scripts |
| 4203-4261 | `EffectSanctuary` | leave combat, drop threat, interrupt casts on target |
| 4263-4276 | `EffectAddComboPoints` | queue combo point gain |
| 4278-4357 | `EffectDuel` | start duel request |
| 4359-4401 | `EffectStuck` | unstuck |
| 4403-4437 | `EffectSummonPlayer` | summon request |
| 4439-4515 | `EffectActivateObject` | gameobject action |
| 4517-4603 | `EffectApplyGlyph` | glyph socket |
| 4605-4660 | `EffectEnchantHeldItem` | temporary enchant on main hand |
| 4662-4681 | `EffectDisEnchant` | disenchant loot |
| 4683-4717 | `EffectInebriate` | drunk level |
| 4719-4754 | `EffectFeedPet` | feed pet |
| 4756-4768 | `EffectDismissPet` | remove pet |
| 4770-4845 | `EffectSummonObject` | slotted owned gameobject |
| 4847-4881 | `EffectResurrect` | resurrection request, percent |
| 4883-4898 | `EffectAddExtraAttacks` | extra melee swings |
| 4900-4911 | `EffectParry` | enable parry |
| 4913-4924 | `EffectBlock` | enable block |
| 4926-4939 | `EffectLeap` | near-teleport to dest |
| 4941-4965 | `EffectReputation` | reputation change |
| 4967-4994 | `EffectQuestComplete` | quest objective/rewarded |
| 4996-5071 | `EffectForceDeselect` | drop as target, mirror image retarget |
| 5073-5115 | `EffectSelfResurrect` | revive self |
| 5117-5146 | `EffectSkinning` | skinning |
| 5148-5189 | `EffectCharge` | charge to unit |
| 5191-5218 | `EffectChargeDest` | charge to point |
| 5220-5292 | `EffectKnockBack` | knock back |
| 5294-5319 | `EffectLeapBack` | jump back |
| 5321-5367 | `EffectQuestClear` | reset quest |
| 5369-5381 | `EffectSendTaxi` | start taxi path |
| 5383-5414 | `EffectPullTowards` | pull to point |
| 5416-5461 | `EffectDispelMechanic` | remove auras by mechanic |
| 5463-5517 | `EffectResurrectPet` | revive pet |
| 5519-5550 | `EffectDestroyAllTotems` | remove totems, refund mana |
| 5552-5585 | `EffectDurabilityDamage` | durability points loss |
| 5587-5620 | `EffectDurabilityDamagePCT` | durability percent loss |
| 5622-5635 | `EffectModifyThreatPercent` | threat percent |
| 5637-5774 | `EffectTransmitted` | owned gameobject by GO type (fishing, ritual, duel) |
| 5776-5803 | `EffectProspecting` | prospect |
| 5805-5832 | `EffectMilling` | mill |
| 5834-5840 | `EffectSkill` | log only |
| 5846-5862 | `EffectSpiritHeal` | empty |
| 5865-5883 | `EffectSkinPlayerCorpse` | remove insignia |
| 5885-5992 | `EffectStealBeneficialBuff` | steal buffs |
| 5994-6006 | `EffectKillCreditPersonal` | personal kill credit |
| 6008-6031 | `EffectKillCredit` | group kill credit |
| 6033-6045 | `EffectQuestFail` | fail quest |
| 6047-6069 | `EffectQuestStart` | offer quest |
| 6071-6146 | `EffectActivateRune` | reset rune cooldowns |
| 6148-6174 | `EffectCreateTamedPet` | create pet from entry |
| 6176-6193 | `EffectDiscoverTaxi` | learn taxi node |
| 6195-6213 | `EffectTitanGrip` | titan grip |
| 6215-6226 | `EffectRedirectThreat` | redirect threat |
| 6228-6245 | `EffectGameObjectDamage` | damage destructible GO |
| 6247-6260 | `EffectGameObjectRepair` | repair destructible GO |
| 6262-6272 | `EffectGameObjectSetDestructionState` | set GO destruction state |
| 6274-6420 | `SummonGuardian` | spawn guardians/minions at a computed level |
| 6422-6432 | `EffectRenamePet` | allow pet rename |
| 6434-6457 | `EffectPlayMusic` | music |
| 6459-6471 | `EffectSpecCount` | spec count |
| 6473-6485 | `EffectActivateSpec` | activate spec |
| 6487-6520 | `EffectPlaySound` | sound |
| 6522-6531 | `EffectRemoveAura` | remove aura by spell id |
| 6533-6578 | `EffectCastButtons` | multi-cast action bar |
| 6580-6612 | `EffectRechargeManaGem` | refill item charges |
| 6614-6663 | `EffectBind` | set home |
| 6665-6694 | `EffectSummonRaFFriend` | summon request |
