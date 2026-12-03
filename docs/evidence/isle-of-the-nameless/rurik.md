# The Isle of the Nameless in Rurik

What the Rurik research project (`research/Rurik/`, not tracked by Git) knows about map 280. Map 280
shares terrain file 165811 with map 248, the Great Temple of Balthazar. This page covers the isle's
practice dummies, its "Master of ..." NPCs, its gadgets, and the server messages a combat or
mechanics map needs.

Paths are relative to `research/Rurik/`. Rurik uses these confidence labels (studies/isle/PLAN.md:12-16):

- OBSERVED: seen in a capture.
- UPSTREAM: taken from another project.
- RECONSTRUCTION: inferred from evidence.
- CORROBORATED: confirmed by an independent source.
- CONTESTED: sources disagree.
- UNVERIFIED: not yet checked.
- NOT FOUND: looked for and not found.

Its study documents also use SOURCED (read from the client binary), MEASURED, INFERRED and WIKI.

Where Rurik is silent on a point, this page says "Rurik does not say". Every fact here comes from
the files cited. Nothing is filled in from memory.

Line numbers are approximate to within a few lines wherever a section heading is cited rather than a
single line. The studies are long, append-only documents, so each section number (written "s" plus a
number) is the stable handle.

## 1. The study: aim, captures, dates, what each did, conclusions

### Aim

The plan is studies/isle/PLAN.md (1400 lines, dated 2026-08-16).

Its thesis (PLAN.md:33-44) is that the isle is a calibration range. Every instrument on it measures a
constant that Rurik's server had invented. The constants it names are HIT_FRACTION, ATTACK_RANGE,
ENEMY_MELEE_RANGE, AGGRO_RANGE, REVIVE_AFTER and ENEMY_SKILL_RANK.

PLAN.md:46-81 lists four weaknesses:

- An NPC's name is an EncString in field 9 of 0x0056, while a player's name in field 7 of 0x0059 is
  ASCII.
- The x-axis comes from a 2010 wiki page.
- The corpus held no effect messages at the time: 0x003F to 0x0044 counted 0, except 0x0041 with 4.
  FINDINGS.md:1185-1199 later supersedes this count.
- The damage was invented: authsrv.py:2273 had `dealt = agent["max_health"] * HIT_FRACTION +
  bonus_damage`, with HIT_FRACTION = 0.15.

### Which map row

PLAN.md s2:91-109 gives row 280 as:

| field | value |
|---|---|
| campaign | 0 |
| continent | 3 |
| region | 21 |
| type | 2 |
| flags | 0x420000 |
| thumbnail | 167881 |
| name_id | 2972 |
| description_id | 2973 |

Row 784 is the PvP isle. Rurik chooses 280, because the Flux applies on 784.

PLAN.md:120-140: the map binds MFT row 21641, 352x320, with file ids 380638 and 165811. The
prediction for 0x0195 field 1 was 165811, and a third branch (113021) was registered before the run.

### The captures

| capture | date | what it did | where written up |
|---|---|---|---|
| (offline bench B1-B9) | 2026-08-16/17 | Client-table and corpus analysis: AoE radii, property 44 on 0x00A2, the 0x00A4 fields, properties 16 and 17, coded-string arguments, damage fraction | FINDINGS.md:15-25 |
| loopback, rung 4 (R4-1..R4-4) | 2026-08-17 | Rurik's server against its own client: enc_name rendering, condition ids 478/480, health properties 16/17/18, chat 0x5D/0x5E/0x5F | FINDINGS.md, rung 4 section |
| 20260817T231139 | 2026-08-17 | Rung 6 LIVE roster pass. Of 15 connections, port 63805 (map 280, 122,432 bytes) was recovered: 426 creates, 332 NPC creates, 32 definitions, 109-110 stations, 32/32 enc_names | FINDINGS.md:476-600 (table at :511-516) |
| 20260818T094648 | 2026-08-18 | Rung 6b. 0x0195 field 1 = 165811 (6 of 6) and field 2 = (-6036.0, -2519.0). Missing slots found, the summons table, and the Pin Down episode | FINDINGS.md:600-760 |
| 20260818T132739 | 2026-08-18 | Rung 7 LIVE damage pass: 495 events on the armour suits and the Master of Damage | FINDINGS.md:778-1175 |
| 20260820T192221 | 2026-08-20 | Harness that confirmed one quantum of property 44 is one HUD pip | FINDINGS.md B4 |
| 20260821T152147 | 2026-08-21 | Rung 8: skill 999 observed; the condition visuals (see effects.py:371-377) | FINDINGS.md rung 8 LIVE s7 |
| 20260821T155022 | 2026-08-21 | Rung 8: the condition map closed, the Deep Wound batch, Cracked Armor 2077 | FINDINGS.md s8; effects.py:304-306 |
| 20260821T163511 | 2026-08-21 | Rung 8, Leg C | PLAN.md s6 rung 8 |

Rung status at PLAN.md s6 (rungs 1-10):

- Done: rung 1, agentroster.py (2026-08-16); rung 4, loopback probes (2026-08-17); rung 7, damage
  (2026-08-18); rung 8, effects.
- Rung 8d still owes a rank-13 bench block.
- Rung 9, respawn: the analyser is built, but its LIVE run has not happened.
- Rung 10, Churrhir Fields: the character cannot reach it.

studies/isle/HANDOFF.md (166 lines) reports the state as of 2026-08-18, with rungs 1-8 done.

### Conclusions, with citations

**Armour and damage formula.** FINDINGS.md rung 7, labelled OBSERVED/RECONSTRUCTION:

    round(roll x 1.20 x 2^((SL-AR)/40))

SL is 5 x rank up to rank 12, then +2 per rank. The supporting findings:

- The D_joint interval is [37.30, 42.00].
- The "unmet requirement /3" hypothesis is refuted.
- The roll is finer-grained than the integer range (K >= 40).
- Property 17 is the critical hit (c near sqrt 2).
- The client draws a critical like a normal hit, in yellow. Incoming damage is red.
- Skill damage has no armour term, and GV_ARMOR_IGNORING = 55 is not read (FINDINGS.md rung 7 s4.1-4.2).
- The damage fraction is integer points / max health, 49 of 49 (B9).

**Health properties.**

- 16 and 17 debit health; 18 does not (R4-3).
- 17 replaces 16, and an overkill of -1.125 is not clamped (B6).

**Property 44.** It rides 0x00A2, not 0x009F, as do 34 and 43. It is the net health-regeneration rate
in quanta of 2/H, and one quantum is one HUD pip (B4).

**Effects** (FINDINGS.md rung 8 prep, :1185-1316).

- 0x0044 [target, buff_id] closes 0x0042 [target, skill, field3, buff_id, f32 duration] at apply time
  plus the duration, 57 of 88 within 5 ms.
- Field 3 is the applier's attribute rank, settled four ways (rank table at :1219-1225).
- The torches are 984 (Enchantment) and 998 (Hex), each with duration 30 s.
- Skill 999 lasts 10 s and gives -1 degeneration.

**Conditions** (rung 8 LIVE s7.2):

| skill id | condition |
|---|---|
| 478 | Bleeding |
| 479 | Blind |
| 480 | Burning |
| 481 | Crippled |
| 482 | Deep Wound |
| 483 | Disease |
| 484 | Poison |
| 485 | Dazed |
| 486 | Weakness |
| 2077 | Cracked Armor (s8.1) |

**Pips** (s7.3-7.4): Bleeding 3, Burning 7, Disease 4, Poison 4. The ramp is +1 pip every 2.0 s.

**Refresh** (s8.6). Retail extends an effect silently, while Rurik's server does remove-then-apply.

**Respawn** (rung 8 LIVE s10). All values are OBSERVED.

- Retail revives in place with `0x00F1 [agent, 0x0]` followed by `0x0026 [agent, 9]`.
- 0x0026 values: an NPC is 8 dead and 9 alive; a player is 4 dead and 5 alive.
- A corpus corpse is a kind-8 create with health 0.0 (63 of them).
- Practice targets respawn at 30 s +-0.011 (n=15).
- Student slot 161 revived at 120.499 s.
- Sparring waves were 3.3-29.5 s.
- The player revived at 10.044 s and 12.168 s.

**The map file has no agent chunk** (PLAN.md:729-761, a load-bearing negative). Its props are
`u16 model; f32 x,y,z; u8 rot[3]; u8 scale; u8 flags; u8 points; (i16 dx,i16 dy)*points`, and its
Mission chunk is 391 bytes on this row. Everything about the NPCs therefore comes from the server.

An undefined monster crashes the client with `Assertion: index < m_count / P:\Code\Base\rtl\Array.h(587)`.

## 2. Every isle NPC observed on the wire

### How Rurik knows

There are two kinds of agent:

- The definition: 0x0056 and 0x0057, keyed by slot (the definition index).
- The agent: 0x00F0, 0x0020 and others, keyed by agent id.

Definition indices are global: slot 111 is identical across maps 248, 280 and 309-312 (FINDINGS.md
rung 6).

Positions come from field 5 of 0x0020, models from 0x0057, levels from field 7 of 0x0056, and teams
from field 12 of 0x0020. Delivery is by proximity streaming (FINDINGS.md:433-473).

A slot's name is not recoverable from a capture. The enc_name refers to the client's text, so names
are reconstructed from the wiki by position and role (HANDOFF.md traps: "you cannot name a body from
a capture"; "a summon looks like several stations").

### Roster, rung 6 and 6b

Unless stated, everything below is OBSERVED for slot, model, level, team and position.

**Spot checks** (FINDINGS.md:543-548):

| agent | slot | model | level | profession | committed by |
|---|---|---|---|---|---|
| 36 | 155 | 170342 | 20 | 4 | 0x0026 or 0x0039 |
| 29 | 152 | 170342 | 20 | 4 | 0x0026 or 0x0039 |
| 28 | 142 | 155687 | 20 | 1 | 0x0026 or 0x0039 |
| 93 | 162 | 158806 | 20 | 4 | 0x0026 or 0x0039 |

c2s 0x00C1 also appears in these exchanges. Agent 27 stands at the centre of the eleven slot-155
markers. Slot 142's enc_name is [3046, 51807, 63827, 4654], which cannot be resolved to a name from the
capture.

**Armour suits** (rung 7 prep, FINDINGS.md:726-760). All four are model 170342, level 20, team mon1.
The wiki says two Suits of 60, one of 80 and one of 100.

| slot | position |
|---|---|
| 152 | (-5915, 2079) |
| 153 | (-5768, 1978) |
| 154 | (-5618, 1864) |
| 152 | (-5483, 1751) |

**Slot 142.** A Warrior, model 155687, team nonc, at (-5832, 1761).

**Master of Damage = slot 144.** Model: Rurik does not say. It stands at (-2000, 3233), team mon1,
with 590 health.

- Health 480/590 was recovered through property 42 (rung 7 s5).
- The 1496 it announced matches the summed points.
- Its end-of-combat line carried the arguments `0x101 0x6d8 | 0x102 0x149 | 0x103 0x114`. 0x5F
  names agent 100.
- The player's /bow (c2s 0x0064) followed 4.46 s later.
- Identity is RECONSTRUCTION by position plus the wiki's 590 health.

**Master of Magic = slot 145.** It stands at (-5033, 2970), team nonc, with three tag-0 bodies at
198.7, 202.9 and 376.9 units (rung 8 prep). RECONSTRUCTION.

**Students.** Slots 156-165 stand in a line at x about -10,850, y 1173 to 3422. FINDINGS.md:1281-1292,
from south to north:

| # | y | slot | model | side |
|---|---|---|---|---|
| 1 | 1173 | 161 | 130065 | foe |
| 2 | 1424 | 160 | 130098 | foe |
| 3 | 1680 | 163 | 116661 | foe |
| 4 | 1918 | 162 | 158806 | ally |
| 5 | 2165 | 157 | 130065 | foe |
| 6 | 2422 | 159 | 129922 | ally |
| 7 | 2686 | 158 | 116718 | ally |
| 8 | 2945 | 156 | 129922 | ally |
| 9 | 3193 | 164 | 129922 | ally |
| 10 | 3422 | 165 | 130065 | foe |

Five are team play and five are mon1 (rung 6). The wiki says each Student carries one condition, is
level 20 and has one self-heal (PLAN.md s3.3).

**Slot 129** is fixed at (6521, 1628). An item-tagged body stands at (9298, -39) (rung 6b).

**Summons** (FINDINGS.md:656-663). The reading in the last column is RECONSTRUCTION.

| position | master slot | summoned slots | reading |
|---|---|---|---|
| (3363, -7008) | 136 (level 20 Ranger, mon1) | 1387 (level 15, team anim) | Master of Interrupts |
| (7856, -1950) | 132 (level 20 Mesmer) | 2937 (level 0 spirit; agent ids 118, 123, 158) | Master of Energy Denial |
| (3049, -2902) | 138 (Ritualist) | 4274 and 4264 (level 0) | Master of Spirits |

**Master of Survival = slot 137**, as agent 103 (Ranger, level 20). It shot the player once with Pin
Down (skill 392). The episode, in order, is OBSERVED (rung 7 prep; content/world.toml:910-920):

1. Draw: `0x00A0 [50, 103, 25, 392]`.
2. 0x00A4 projectile, flight about 1.0 s.
3. Impact: `0x009F [10, 25, 392]`, `0x00A3 [16, 25, 103, -0.0270833]`, `0x0042 [25, 481, 13, 95,
   13.0f]`, `0x0027 [25, 144.0]` (speed 288 -> 144).
4. Cure by Charge!: `0x0042 [25, 364, 10, 96, 10.0f]`, with speed 383.04.

**Master of Winds.** It casts 160 (Windborne Speed) at rank 15 for 13.0 s (content/world.toml:860-867;
effects.py:25-27).

- The isle friendly 108 re-casts 160 about 0.23-0.25 s after it expires (studies/monsterai/FINDINGS.md
  s17 C3).
- 709 of 880 AI casts in the corpus are on map 280 (s17).

**Slots found but unnamed:** 131, 133 and 140 (rung 6b). Slots 130, 139 and 146 were never seen.

**Torch gadgets.** The three torches are Enchanting, Hexes, and Hexes (degeneration) (PLAN.md s3.3).
Their effects are 984, 998 and 999. Their agent ids and gadget creates: Rurik does not say.

Other observations:

- Maps 309-312 are arenas; map 248 showed 28-31 players. Map 281 was seen once.
- The client sent 0x0039 INTERACT_AGENT 29 times and 0x003B 22 times. Rurik handles neither beyond
  state. There were 117 tag-0 creates (PLAN.md s3.3).

### What Rurik does not have

- Health per slot: only the Master of Damage's (590) is measured.
- Armour per suit: only from the wiki. Armour is not on the wire (PLAN.md:710-718).
- Skill bars: monster bars are never sent (PLAN.md s7 ENEMY_SKILL_RANK).
- Names: by wiki only.
- Spawn rows: Rurik's content holds NO isle spawn rows. content/npcs.toml has none (its rows are
  hatcher, lakeside_worm, lieutenant_fisk, townsfolk, bandit, academy_monk, henchmen,
  stone_elemental and animal_1343), and content/world.toml has none.
- Map rows: only content/maps.toml [map.280] at :300-354 (file_id 0x287B3, spawn (-6036.0, -2519.0),
  plane 0, explorable) and [map.248] at :715-770 (file_id 165811, spawn (-5574.08, -4944.68), type
  13, name_id 2974).

## 3. Server messages a combat or mechanics map needs

Fields are listed in wire order. Directions are s2c unless marked c2s. Labels are as Rurik gives them.

### Agent creation and lifetime

**0x0056 NPC_UPDATE_PROPERTIES**

- Shape: 6x dword, 2x byte, string16(8), at most 46 bytes (enemy/PLAN.md:83-97).
- Field 1 is the definition index. Fields 2-8 fill element dwords 0, 1, 2, 3, 4, 5 and 7 (0x18 is a
  hole). Field 4's top octet is the scale percentage (100/120/150). Field 7, the level, was widened
  from a byte (1..11). Field 9 is the EncString (smsg/FINDINGS.md).
- In enemy/PLAN.md s3:165-175 terms: dword1 = definition, dword2 = model file id, dword3 = skin,
  dword4 = packed hue/sat/light/scale% (0x64000000 = 100%), dword5 = appearance, dword6 = NPC flags
  (gw-pres sends 0x20C), byte1 = primary profession, byte2 = level.
- Must precede any agent that uses it (Array.h(587) assert).
- OBSERVED: 246 of 246 definitions arrive with an enc_name (FINDINGS.md:433-473).

**0x0057 MONSTER_COMPOSITE**

- [slot, array32 composite file ids, at most 8], where enemy/PLAN.md has npcId, u16 count, modelId.
- Optional: 8 of 44 definitions come with no 0x0057 (authsrv.py:41372-41377). OBSERVED.

**0x009B AGENT_UPDATE_NPC_NAME**: [agent_id, string16(32)]. UPSTREAM name (ldufr).

**0x00F0 AGENT_INITIAL_STATUS**: [agent, status word].

- Always immediately precedes its create, 472 of 472.
- It precedes the create if and only if field 4 is 5 or 9.
- Kind 9 payloads are 0x0000 x357 and 0x1000 x202 (authsrv.py:41398-41406). OBSERVED.

**0x0020 WORLD_CREATE_AGENT**: 23 fields, 99 bytes. The fields (smsg/FINDINGS.md:166-191):

| field | meaning |
|---|---|
| 1 | agent id |
| 2 | model/definition; top nibble 2 = NPC, 3 = player; model id = 0x20000000 + definition |
| 3 | agentDef: CHAR=1, GADGET=2, ITEM=4 |
| 4 | m_flags, values 0/1/5/9 |
| 5 | position (x, y) |
| 6 | plane |
| 7 | vector, UNVERIFIED (HANDOFF open item: "the 0x0020 field-7 conflict") |
| 8 | {1, 4, 9} |
| 9 | speed (288 for players) |
| 10 | speed multiplier |
| 11 | float, 12.0 |
| 12 | teamToken FourCC: 'play' 0x706C6179, 'nonc' 0x6E6F6E63, 'mon1', 'anim', 'band', 'mons' 0x6D6F6E73 |
| 13 | float 0 |
| 14-15 | timestamps |
| 16-23 | further vectors and planes |

- Allegiance: an unknown FourCC renders red. 'play', 'nonc' and 'nonn' render green. The client
  predicate is `x == 'nonc' || x == 'nonn'` (enemy/PLAN.md s6e). OBSERVED.
- Field-4 values: 0 = item, 5 = player, 9 = NPC (agents.py AGENT_KIND_*). Rurik's builder sends
  `[id, model, 1, kind, (x,y), plane, (1.0,0.0), 1, speed, 1.0, 0x41400000, allegiance, 0,0,0,0,0,
  (0,0), (inf,inf), 0, 0, (inf,inf), 0]` (agents.py:1101-1112).
- Create templates (smsg/FINDINGS.md:1179-1213):
  - `009F 00F0 0020 006D 0026`
  - `009B 00F0 0020 006D`
  - `0020 0115` for a gadget (0x0115 follows if and only if field 4 = 1)

**0x0021 WORLD_REMOVE_AGENT**: [agent]. A removal is a lone 0x0021.

**0x0026 AGENT_UPDATE_FLAGS**: [agent, m_flags].

- The client keeps the 0x3f0000 bits.
- NPC: 9 alive, 8 dead. Player: 5 alive, 4 dead. OBSERVED.
- Bit 0 meaning "alive" is RECONSTRUCTION (authsrv.py:5889-5898).
- Do not confuse it with c2s 0x0026 ATTACK_AGENT.

**0x00A6 AGENT_SET_PROFESSION**: [agent, primary, secondary]. Sent after the create in Rurik
(authsrv.py:41443-41453). Retail ordering: Rurik does not say.

**0x0035 AGENT_UPDATE_ATTACK_SPEED**: agent_id, float base, float modifier, 14 bytes
(enemy/PLAN.md s6q).

- Handler: 0x0091D810 -> AvChar::SetAttackSpeed.
- Asserts base != 0 (AvChar.cpp:7207) and modifier != 0 (:7208).
- Every living agent needs one.
- Base is 1.33 for sword/axe/daggers, 1.5 for scythe/spear, 1.75 for hammer/staff/wand.
- SOURCED and OBSERVED.

**0x00F1 [agent, 0] 2.00 s after the create, for mon1** (smsg/FINDINGS.md create idioms). OBSERVED.

**0x002F AGENT_UPDATE_ALLEGIANCE.** Its handler writes [esi+0xE8], not the attackability byte
(authsrv.py:42368-42383, SOURCED). Retail uses it for 'anim' -> 'anin' on a provoked animal.

**0x00AA AGENT_CREATE_NPC**: agent_id, class, npc_id. Never sent by anyone. CONTESTED.

**0x0195**: field 1 = file id 165811, field 2 = spawn (-6036.0, -2519.0), 6 of 6 OBSERVED. Field 5
is open (HANDOFF). The decode is in studies/mapload/FINDINGS.md.

### Properties: 0x009F int, 0x00A0 int with target, 0x00A2 float, 0x00A3 float with target

- Shapes: 0x009F [prop_id, agent_id, value]; 0x00A0 [prop_id, target, cause, value]; 0x00A2 and
  0x00A3 are the float twins.
- The client dispatch pairs 9F/A0 and A2/A3 (authsrv.py:5861-5866). CORROBORATED.
- Int and float property ids are disjoint, 0..66 (skillcast/FINDINGS.md s15).
- The first slot of 0x00A3 is the target (enemy/PLAN.md s6f). The slots must be read per value id,
  never once per opcode: for 0x00A0 value 4, slot 1 is the attacker (s6q).
- Observed 0x009F ids on the isle: {1,3,8,11,12,13,20,22,23,28,30,32,36,37,41,42,45,58,60,64,66}
  (PLAN.md:710-718).

Properties one by one:

**16, 17, 18 (float), damage.**

- The value is a fraction of maximum health; the client reads `fld [esi+0x24]` then `fmul`
  (agentprops/FINDINGS.md).
- -0.25 shows 25 damage (enemy/PLAN.md s6b).
- Health floors at 1.
- A positive value asserts `damage.amount <= 0` (AvChar.cpp(5893)).
- 17 is a critical hit. 18 does not debit health.
- OBSERVED.

**34 (float), health setter.** Fraction x maximum. Silent. Asserts `fraction <= 1.0f` at
CharPool.cpp(84). Only ever appears at create (agentprops s1b, s1d, s1e; PLAN.md s3.4). OBSERVED.

**42 (int), maximum health.**

- Int 0 asserts `range > 0` at CharPool.cpp(98). It adds new_max - old_max to health (enemy/PLAN.md s6g).
- An NPC's maximum is NOT sent at create: 0 of 5,910 corpus create intervals carry it. It rides the
  first landed hit (authsrv.py:41421-41435, MAXHP-1). OBSERVED.

**41, 43, 44, 52, 54, 55 (pools and regeneration).**

- 44 is net health regeneration on 0x00A2, in quanta of 2/H (B4).
- 55 = -1.0 removes 100 (agentprops s1b).
- 0x00A2 [55, agent, f] appears in the revive segment 88 of 88 times, with f = 1.0 on 86 of them
  (agentprops s1g).
- 54 draws the "+N" energy callout.
- 62 = -0.25 energy for skill 364 (FINDINGS.md rung 7 s9).

**6 and 7 (int), condition and hex visual.** [6, agent, id] at the apply and [7, agent, id] at the
close (effects.py:361-390).

| condition | id |
|---|---|
| 478 | 23 |
| 479 | 24 |
| 480 | 25 |
| 483 | 26 |
| 484 | 27 |
| 485 | 28 |
| 486 | 29 |
| 2077 | 29 |

- Crippled and Deep Wound draw none.
- 54 of 54 OBSERVED. That the client draws them is UNVERIFIED on screen.

**10 (int), the skill behind the next damage.** Sent immediately before the damage
(skillcast/FINDINGS.md s15).

**Cast family** (s15.3): 4, 50 and 60 start; 1, 3, 46, 49, 58 and 59 finish or stop; 48 instant;
61 is the cast-time modifier.

- 60 [60, caster, skill] is the self-cast announcement and drives the animation (monsterai s17 C1;
  skillcast s6).
- 0x00A0 value 50 is the attack-skill draw (the Pin Down episode).

**35 and 63: knockdown or interrupt.** CONTESTED (s15).

**3 (int) [3, agent, 0] at death.** Observed but not sent by Rurik (combat/PLAN.md s13).

**66 (int) at create.** Meaning NOT FOUND (authsrv.py:41387-41388).

### Effects (0x003F-0x0044)

Layouts are from skillcast/FINDINGS.md s14:

| opcode | name | size | fields |
|---|---|---|---|
| 0x003F | BuffSourceAdd | 20 bytes | {targetAgent, casterAgent, u16 skill, u32 unnamed, u32 buffId} |
| 0x0040 | BuffSourceRemove | 10 bytes | {casterAgent, buffId} |
| 0x0041 | BuffTargetAdd | 20 bytes | {targetAgent, sourceAgent, u16 skill, u32 unnamed, u32 buffId} |
| 0x0042 | (timed apply) | 20 bytes | {targetAgent, u16 skill, u32 unnamed, u32 buffId, float duration} |
| 0x0043 | BuffTargetExtendTimed | 18 bytes | {targetAgent, u32 unnamed, u32 buffId, float duration} |
| 0x0044 | BuffTargetRemove | 10 bytes | {targetAgent, buffId} |

- 0x0042 has no source-agent field. Its duration is typed dword in the catalog and read as a float
  (PLAN.md s3.3).
- The unnamed field is the attribute rank: GWCA agrees and Headquarter disagrees (s14.7).
- Buff ids must be small and dense, or the client asserts at GmEffect:3030.
- The source list draws the upkeep monitor (s14.8).
- 0x0042 and 0x0044 are OBSERVED: 102 applies and 88 removals (effects.py:122-129).
- On a foe, 0x0042 is not sent but [6] still is (effects.py:381).
- 0x0043 counts 0 in the isle corpus. A re-application is silent on retail (FINDINGS.md rung 8 s8.6).

**0x00F1 AGENT_UPDATE_STATUS with effects.** [agent, status word], sent in the same batch after
0x0042 and 0x0044. The status bits (effects.py:298-359):

| bit | meaning | label |
|---|---|---|
| 0x0001 | Bleeding | OBSERVED |
| 0x0002 | any condition | OBSERVED |
| 0x0008 | Crippled | OBSERVED |
| 0x0010 | dead | OBSERVED |
| 0x0020 | Deep Wound | OBSERVED |
| 0x0040 | Disease or Poison | OBSERVED |
| 0x0080 | enchanted | OBSERVED |
| 0x0400 | snared | RECONSTRUCTION; set by the isle's 999 |
| 0x0800 | hexed | OBSERVED |
| 0x1000 | burrow/transition | OBSERVED |

The Deep Wound batch is `[0x0042 482, 0x00F1 0x22, 0x009F 42 = max*0.8]`, and its close is
`[0x0044, 0x00F1 0x00, 0x009F 42 = max]` (n=2, 20260821T155022, agent 25). OBSERVED.

### The skill cycle (0x00E2-0x00E8)

- The order is E4 -> E5 -> E3 -> E6 (smsg s7).
- 0x00E5 field 4 is the recharge in seconds. E6 = E5 + recharge (combat/PLAN.md s6 0b).
- 0x00E4 is broadcast, and the client discards its own (s6 0a; skillcast s6).
- E3 is the end of the aftercast. A cancel is E4 + a bare E2 (castmech/FINDINGS.md:25-71).
- The E5 batch is `0x00E5 [31,skill,0,recharge]`, `0x009F [58,31,0]`, `0x00A0 [20,40,31,value]`,
  then the damage, then `0x009F [8,31,0]` and `[8,31,1]` (castmech s3c).
- A queued cast begins `0x00E3`, `0x00A2 [62,31,f32]`, `0x00A0 [60,31,40,105]`.
- An attack-skill E5 is followed by 0x00A4 and then E3.
- 0x00E7 is SKILL_DISABLED (Rurik's own name). 0x00E8 is the fractional recharge (skillcast s5).
- Skill damage lands at E5 (combat/PLAN.md s18). NPC damage and FINISHED arrive together, 40 of 40;
  the windup ratio is 0.4540 (s17b). No misses were observed (s17c).

c2s messages:

- 0x0046 USE_SKILL {skillId, skillCopy, target, u8 flag}; attack skills use 0x0027 (skillcast s7).
- 0x0026 ATTACK_AGENT.
- 0x0047 is the trigger for the ranges instrument (PLAN.md s3.2).

### Projectiles

**0x00A4 AGENT_PROJECTILE_LAUNCHED** (FINDINGS.md B5). OBSERVED, 13 of 13 and 37 of 37.

- v[1] = the shooter.
- v[2] = the target's position at the shot.
- v[4] as f32 = flight time in seconds; mean error 9.3 ms.
- v[5] = the weapon's 617 modifier argument (the projectile).
- v[7] = 1 for arrows, 0 for wand and staff bolts.
- Launch is at 0.44-0.47 of the windup.

**0x00A7 AGENT_PROJECTILE_ARRIVED** is named at authsrv.py:15994. Its fields: Rurik does not say in
the files read.

### Death, reward, morale, revive

The kill window is `0x00F1 [agent, 0x10]`, `0x00EE [0, 26]`, `0x0026 [agent, 8]`
(combat/PLAN.md s6 0c and s13). It encodes to `ee00000000001a000000`. The [10,0]+[0,X] pair is a trap.

0x00EE [attr, delta] carries two attributes:

- Attribute 0 is experience. The value varies per foe and fits the wiki's level-difference table,
  CORROBORATED (authsrv.py:5915-5929).
- Attribute 10 is morale.

0x009C AGENT_MORALE is [agent, absolute morale] (authsrv.py:5946-5960).

**Player death tick** (morale/FINDINGS.md:56-77), in order:

1. `0x00F1 [27,0x10]`
2. `0x009C [27,85]`
3. `0x00EE [10,0xFFFFFFF1]`
4. `0x009F [41,27,22]`
5. `0x00A2 [43,27,0.0f]`
6. `0x009F [42,27,102]`
7. `0x0026 [27,4]`

**Player revive**: `[27,0]`, `[43, 0.06f]`, `[52, 1.0f]`, `0x009F [54,27,22]`, `[55, 1.0f]`,
`0x0026 [27,5]`. That is seven messages (agentprops s1g).

**Party body revive**: status, [43], [52], [55], flags 9.

Morale: `effective_max = total_max + base*(morale-100)/100`. The death penalty took health from 480
to 408 (FINDINGS.md rung 8 s7.7). OBSERVED.

**NPC revive**: `0x00F1 [agent, 0]` + `0x0026 [agent, 9]` in place, with no remove and re-create.
Practice targets wait 30 s, Masters 120 s (FINDINGS.md s10). OBSERVED.

0x002D AGENT_PLAYER_DIE does nothing to an NPC (enemy/PLAN.md s6f).

### Movement under effects

0x0027 [agent, f32 maxSpeed]:

- Crippled halves it: 288 -> 144.
- Charge! and Windborne Speed multiply it by 1.33.
- Teinai's Prison multiplies it by 0.34.

OBSERVED (content/world.toml:855-859; effects.py:330-332).

### Chat and announcements

- 0x005D CHAT_MESSAGE_CORE carries coded-string numeric arguments as cleartext varints (B8).
- A bare 0x5D renders nothing; it needs 0x5E [51,10]. Argument 7 collides with 0x107.
- 0x5F with a bare sid crashes the client (c0000005) (R4-4).
- The /bow report rides 0x5D.

### Attributes

From FINDINGS.md rung 7 s8:

- 0x0037 [agent, unspent, 200]
- 0x003A, column-major
- 0x003B [agent, attribute, base, effective]
- 0x0038 [agent, unspent]

## 4. What Rurik's server implements

Rurik's server is Python, toolkit/authsrv/ (authsrv.py is about 53,000 lines). It serves no isle
population: no spawn row places an isle NPC (section 2). Its machinery is generic.

**Definition and create burst: complete for an NPC.** create_agent_world at authsrv.py:41309-41480.
The order is:

1. 0x0056 (refused if the level does not fit the byte, :41363-41368).
2. 0x0057, only if the row has model_id.
3. 0x00F0, always (:41407).
4. 0x0020.
5. 0x009F 42, only for a party body or under --npc-max-at-create.
6. 0x00A6 profession.
7. 0x0026 [agent, 9] (:41459).
8. 0x0035 (:41463).

A definition is sent once per instance (:41326-41339). Builders are agents.py:283 (npc_properties
`[def, file, 0, scale, 0, flags, profession, level, enc_name]`), :295 (npc_model) and :1101
(create_agent).

Missing from Rurik's burst compared with retail: 0x009F [66], 0x006D, and 0x009B. The comment at
:41382-41397 says 0x009F [66] and 0x006D are left out on purpose.

**Spawning.**

- spawn_population at :42034 and spawn_row_on_map at :41876 place area rows.
- spawn_enemy at :42282 places the invented test Hatcher. content/world.toml [spawn.test_enemy]
  :9-80: agent 10, definition 3, 100 health, provenance "invented".

**Attack speed: complete.** send_attack_speed at :41586. Re-declared on effect change by
attack_speed_tick at :41636.

**Damage.**

- hit_enemy at :24262, land_swing at :40099, land_swing_on_body at :34122, land_skill at :40451.
- _damage_fraction at :1738.
- HIT_FRACTION = 0.15 still exists at :15722 (labelled "~7 clicks to kill").
- PLAN.md s6 rung 7 says the measured formula was wired afterwards. From the files read I did not
  verify which path is the default.

**Attack timing**: attack_tick at :23289. **Projectiles**: projectile_tick at :16736 and
projectile_connects at :17437.

**Cast cycle.**

- handle_skill_press at :27210 and cast_tick at :28046.
- NPC recharge is anchored at completion: npc_recharge_anchor at :6701.
- NPC aftercast hold: npc_aftercast and npc_aftercast_holds at :6753-6762.
- Monster bars are not served by any source, so ENEMY_SKILL_RANK stays open (PLAN.md s7).

**Effects: partial.** effects.py (715 lines) is the state machine. apply_effect is at authsrv.py:29516
and strip_effects at :29789. Only 0x0042 and 0x0044 are sent (effects.py:128-129). What it does:

- Episode types are stance, hex, enchantment, glyph, preparation, and content rows with opens_episode
  (effects.py:94-118, 212-218).
- Stance, glyph and preparation are exclusive (:256).
- Conditions with pips: :271-295.
- status_word: :393-409. agent_status_word: authsrv.py:30533.
- Condition visual ids: :388-390.

What it leaves out:

- 0x003F, 0x0040, 0x0041 and 0x0043 are never sent.
- Refresh is remove-then-apply, not retail's silent extension (FINDINGS.md s8.6).
- Dazed and Cracked Armor are not modelled (effects.py:290).

EFFECTS = True at authsrv.py:6152.

**Death.**

- kill_agent at :23771. It sends 0x00F1 dead, 0x00EE reward, 0x0026 [8], then the loot creates.
- kill_experience at :23753.
- kill_player at :30250.

**Revive.**

- revive_due at :31815 sends 0x00F1 [id,0], 0x00A2, 0x0026 alive, 0x009F and 0x00A3.
- revive_player at :41094 and revive_party_body at :34258.
- REVIVE_AFTER = 8.0 at :15723 and PLAYER_REVIVE_AFTER = 10.0 at :20116 are invented values
  (PLAN.md s3.4).
- REVIVE_HEAL_GAIN = True at :15781.
- The rung 9 respawn analyser is toolkit/authsrv/respawn.py (508 lines). Rung 9 LIVE has not run.

**Morale.** push_morale at :32150; morale.py (230 lines).

**Kill reward.** Constant 26 at :5929, or the wiki table when KILL_XP_RULE is on (:5930). Balthazar
faction per kill is gated on a map row field that no shipped row carries (:5961-5977).

**Map rows.** content/maps.toml [map.280] and [map.248] only. There is no spawn-row compiler for the
isle (PLAN.md s5:769-820).

**Readers.** These analyse captures; the server does not use them.

- agentroster.py (rung 1)
- bufflog.py (the effects reader)
- damagepass.py (rung 7)
- npcdefs.py (714 lines)
- population.py (161 lines)
- pools.py (834 lines)

## 5. What Rurik says is unknown or needs a recording

**PLAN.md s7 open rows (:1262-1286).**

- ENEMY_SKILL_RANK: monster skill bars are never sent.
- The server-side range check.
- Aggro and leash.
- KILL_REWARD_VALUE = 26 (since refuted as a constant: authsrv.py:5915).
- Enemy swing damage.

**Invented values still in the server.** PLAN.md s3.4 calls REVIVE_AFTER = 8.0 and
PLAYER_REVIVE_AFTER = 10.0 invented.

**Respawn.** Rung 9 LIVE has not run (PLAN.md s6). Rurik says the respawn key must be
(definition slot, spawn position) plus a death bit (PLAN.md s3.4).

**Slots never seen.** 130, 139 and 146 were not found (FINDINGS.md rung 6b). The full first-pass list
of missing indices was 130-133, 136-140 and 146.

**Names cannot come from captures.** HANDOFF.md: "you cannot name a body from a capture"; "a summon
looks like several stations"; "do not plan in compass words".

**HANDOFF.md:121-158 open list.**

- Field 5 of 0x0195.
- The conflict over field 7 of 0x0020.

**Effect messages.**

- Skill 999's identity "is not in the player corpus and the bit is NOT mapped in status_word"
  (effects.py:328-329).
- "Weakness and Cracked Armor SHARE 29; that one live copy holds it for the other is ...
  RECONSTRUCTION -- no overlap of the two is on tape" (effects.py:385-387).
- Condition visuals: "that our 38797 client draws them as retail's does is UNVERIFIED on screen"
  (effects.py:364-365).
- 35 and 63 as knockdown or interrupt are CONTESTED (skillcast s15).
- Cracked Armor shows nothing on the wire except its 0x0042 (FINDINGS.md s8.3).

**Durations.** "bit CLEAR, endpoints DIFFER -> REFUSE. 49 skills, zero witnesses"; the equal ones at
or above 0x10000 are "a sentinel we have not decoded" (effects.py:84-89).

**Create burst.** "0x009F [66, agent, 0] property 66 appears nowhere else in this repo and its
meaning is NOT FOUND" (authsrv.py:41387-41388).

**Interrupts.** GV_INTERRUPTED = 35 occurs 0 times in the corpus (PLAN.md s3.4).

**Rung 8d** owes the rank-13 bench block (PLAN.md s6).

**Rung 7 open items (FINDINGS.md:1137-1160).** These include property 62 = -0.25 energy for skill
364.

**Gadgets.** Rurik does not say how the torch gadgets are created on the wire (their creates, 0x0115
contents and interaction). The client's 0x0039 and 0x003B are "unhandled beyond state" (PLAN.md s3.3).

**Hero shouts.** "The player's own shout reaching a hero is unwitnessed (RECONSTRUCTION by
symmetry)", and "a hero's cure on screen is final-confirmation-needs-run" (content/world.toml:893-896).
