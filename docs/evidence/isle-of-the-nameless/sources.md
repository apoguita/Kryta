# Isle of the Nameless (map 280) - what the sources and recordings hold

Scope: map 280, "Isle of the Nameless", terrain file 165811, which it shares with map 248, the Great
Temple of Balthazar. The subjects are dummies, the "Master of ..." NPCs that put conditions and hexes on a
visitor, and gadgets. This page records what exists. It decides nothing. Rurik is surveyed separately and
is not covered here. One private research project was excluded by instruction and is not cited.

How opcodes are numbered. Unless a line says otherwise, opcodes use the current client numbering, which
is the one Kryta, Headquarter, the aeratemark fork and the Preforged retail captures use. Other projects
number differently:

- Preforged's own code targets build 37130, where each opcode is one lower: 85/86/154/155/158/161/162/163/65/67/240/32 stand for 0x56/0x57/0x9B/0x9C/0x9F/0xA2/0xA3/0xA4/0x42/0x44/0xF1/0x20.
- Preservation uses an older client: 0x55, 0x56, 0x9a, 0xef.
- GWLP:R and Entice use their own protocol-class numbers.

"Retail capture" means the Preforged packet logger's StoC files under
`research/preforged/bin/PacketLogger/`. These are struct-layer JSONL, server to client only; the
client's outgoing messages are not captured. A position written `file:N` is the line number in that file.

## 1. The subjects, source by source

### 1.1 Creating a non-player agent (NPC, creature, gadget, signpost)

The retail order, map 280. File: `packets-1360-15821281.jsonl.part001`. The map 280 load is 0x019A at
line 1915, `01000000 18010000 01000000`; the third dword is map 0x118 = 280. The visit runs to about line
3421. Fields are dwords unless noted.

- **Map objects and gadgets come before the player.**
  - Line 2291: 0x0020 creates agent 9, model 0x0f29, type 3, h000b 0, team 0. Then 0x0111 [0xd5c7, 1, 1] and 0x010E [0xd5c7, 3, 3].
  - Lines 2294-2319: more of the same pairs for agents 0x0a, 0x0b, 0x0e, 0x12, 0x14 and 0x16, sometimes with 0x010F.
  - Lines 2303-2308: 0x0107, then 0x0020 type 2, then 0x0115. Agent 0x0f has model 0x4b and agent 0x10 has model 0x0e43, both with h000b 1 and h0027 0x41a00000.
  - Lines 2366-2368: the same three messages for agent 0x1a, model 0x2533.
- **The player.** Line 2328: 0x0020 for agent 0x19, model 0x30000001, team 'play'. Line 2331: 0x0022 [0x19, 3].
- **An NPC.** From line 2369, one block per NPC:
  - 0x0056, but only the first time a definition is used on the connection;
  - 0x0057;
  - 0x009B, the name;
  - 0x00F0 [agent, 0];
  - 0x0020 [agent, 0x20000000|def, type 1, h000b 9, team 'nonc' or 'mon1' or 'play'];
  - 0x0161 for each held item, when there are any;
  - 0x006D [agent, lead, offhand], sent even when both are 0.

  Example, line 2369 onward:
  - def 0x8d: 0x0056, 0x0057, 0x009B [0x1b], 0x00F0 [0x1b, 0], 0x0020 [0x1b, 0x2000008d, type 1, h000b 9, 'nonc'], 0x006D [0x1b, 0, 0].
  - def 0x8e: agent 0x1c, two 0x0161, then 0x006D [0x1c, 3, 4].
  - defs 0x98-0x9b: model file 0x02963e, primary 4. These are the dummies, agents 0x1d-0x2b, with team 'mon1' (0x316e6f6d) or 'play' (0x706c6179). Some carry no 0x009B. Some carry no 0x0056 because the definition was already sent.
  - def 0x6f: agent 0x2c, with 0x009F [0x0b, 0x2c, 5] after its 0x006D.
- **The same order in Kryta's own recording.** `recordings/client/feature/maps/pre-searing-load-3.jsonl` seq 229-252 shows 0x0056, 0x0057, 0x009B, 0x00F0, 0x0020, [0x0161 x2], 0x006D, [0x009F [0x0b, agent, 5]], repeated per NPC.
  - The 0x0020 at seq 233 is `29000000 b3050020 01000000 09000000`: agent 0x29, model 0x200005b3, type 1, h000b 9.
  - At seq 251 an unarmed NPC still gets 0x006D [0x2b, 0, 0].
- **Gadgets in Kryta's recording.** `recordings/client/raw/login-unfiltered-9292.jsonl` seq 383-411:
  - 0x0020 type 3 (agent 0x16, model 0x13), then 0x0111 [0xdcce, 0, 1] and 0x010E [0xdcce, 0x10, 3].
  - 0x0107 [0x0d, 0x6e15, 0, 0x64, x, y, ...], then 0x0020 type 2 (agent 0x1a, model 0x0d, h000b 1), then 0x0115 [0x1a, 0].
  - The 0x0107 / 0x0020 type 2 / 0x0115 triple repeats for models 0x117f and 0x1181.

**The projects:**

- **Kryta (this tree).** The 99-byte 0x0020 builder and the 0x0021 removal are ported. Nothing creates an NPC or a gadget (`docs/port/09-parity-audit.md` section 7, the cinematic row and about lines 690-698). `docs/port/25-world-simulation.md` lines 506-600 survey the retail order.
- **Kryta-aeratemark** (`research/Kryta-aeratemark`). The most complete NPC entry of any project.
  - `game/src/Server/Packets/NpcPackets.rs` lines 13-27 give the order, and `entry_with_status` (187-280) builds it:
    1. `[0x0056 [0x0057]]`, once per definition per connection; 0x0057 only when the NPC has model files;
    2. `[0x009A]` scale;
    3. `[0x009B]` name;
    4. `[0x009F 36]` level;
    5. 0x00F0;
    6. 0x0020;
    7. `[0x0161...]` held items;
    8. 0x006D, always, as (0, 0) when unarmed;
    9. the placement's properties;
    10. for a combat body, 0x009F 42 (max health) and 0x00A2 34 = 1.0 (lines 263-278).
  - `burrow_recreate` (290-326): 0x009F [66, a, 0], 0x00F0 [a, 0x1000], 0x0020, 0x006D, 0x0026 [a, 9].
  - Its tests check frame sizes against `pre-searing-load-3.jsonl` seq 246-252: (0x56, 38), (0x57, 12), (0x9B, 16), (0xF0, 10), (0x20, 99), (0x6D, 14), (0x9F, 14).
  - `game/src/Server/Packets/AgentPackets.rs`:
    - `world_create_agent`, 215-249, the 99-byte layout. Fields in order:
      1. agent u32, model u32, type u8, h000b u8;
      2. x, y f32, plane u16, direction x, y;
      3. h001e u8, speed f32, h0023 f32;
      4. h0027 u32, which is 0x41400000 for a living agent;
      5. team u32;
      6. 5 zero u32;
      7. two 0 f32;
      8. INF, INF, u16 0, u32 0;
      9. INF, INF, u16 0.
    - The NPC model word is 0x20000000 | definition; the player's is 0x30000000.
    - h000b is 5 for a player, 9 for a person NPC and 8 for an animal.
    - `npc_update_properties` (551-563): six dwords, two bytes, String16 capped at 8.
    - `npc_update_model` (569-574): u32 plus a counted dword array capped at 8.
    - `agent_update_npc_name` (580): agent plus units, capped at 32.
    - `agent_update_scale` (591).
    - `npc_update_weapons` (602): agent, lead, offhand.
  - Its own audit, `docs/port/09-parity-audit.md` lines 159, 160, 166 and 174, gives 0x0056/0x0057/0x006D/0x009B the verdict "ported; not yet sent".
  - The code says it is ported from ASURA `npc/burst.rs` and `npc/frames.rs`. Neither file is in the local `research/ASURA`.
  - It has no gadget builder: no 0x0107, 0x010E, 0x0111 or 0x0115.
- **Preforged** (`research/preforged/preforged-source/src/runtime`, build 37130).
  - `gw_npc_wire.h:22-58`:
    - name_2022, opcode 154: actor u32, count u16, units, at most 31;
    - properties_2022, opcode 85: id, model_file, skin_file, 4 visual bytes, appearance, flags, primary u8, level u8, name of at most 7;
    - model_files_2022, opcode 86: id, count u16, files, at most 8.
  - `gw_agent_wire.h:58-75`: spawn_2022, opcode 32, with type 1, h000b 0 and NPC speed 220. The same file has team_token 241, allegiance 47, timer 31, base speed 39, speed 43 and facing 46.
  - `gw_world_simulation.h:15701-15750`, `npc_packets_locked`, sends:
    1. every definition (85, 86);
    2. then every spawn (32);
    3. then the literal names (154);
    4. then motion (39, 43, destination);
    5. then, for each combat NPC, health (42, 34) and allegiance 47.

    It sends no 0x00F0 and no 0x006D.
- **OpenTyria** (`code/OpenTyria`). Players and item agents only.
  - `GmAgent.c:137-160` `BuildCreateAgentMsg`: h000B 5, h001E 1, h0023 1, h0027 0x41400000, INF vectors.
  - `GmAgent.c:300-330` sends: [player create], create, level (36), initial effects, [items, visual equipment], cape.
- **GWLP:R.**
  - `mapshard/views/EntitySpawningView.java` sends, in order:
    1. P074_NPCGeneral: localID, file, scale<<24, flags, profession, level, texture, name;
    2. P075_NPCModel;
    3. P143_UpdateNpcName, when the NPC is named;
    4. P021_SpawnAgent: unknown1 1, unknown2 9, unknown5 0x41400000, spawnType four characters.
  - `SpawnType.java` lists "play", "nonc", "ally" and "mob".
  - The npcs table has no rows.
- **Preservation** (`gameservice`).
  - `instance.go:616-645` `SendActiveAgents`: for each new definition, 0x55 properties and 0x56 model; then 0x9a name, 0xef initial effects (0), and 0x20 spawn (type 0x2000<<16|def, unk1 1, unk2 9).
  - `StoC.go:104-125` holds the layouts.
- **Entice** (gw-interface).
  - `NonPlayerCharacter.cs:41-69` sends:
    1. NpcStats (id, model, 0, size<<24, 0, flags, prof, 20, name);
    2. [NpcModel];
    3. NpcName;
    4. professions, level, status;
    5. max health, max energy, current health, current energy;
    6. Spawn (0x20000000);
    7. orientation;
    8. morale.
  - `Agent.cs:80-110`: Spawn with team "MONS" or 0x61747431.
- **Headquarter** (`code/client`), a client.
  - `agent.c:182-268`, the AgentSpawned struct, offsets h0000-h0061.
  - Type 1 is living, 2 a gadget and 4 an item; type 3 is not handled. The model's top nibble is 2 for an NPC and 3 for a player.
  - `opcodes.h:178-299` names 0x010E MANIPULATE_MAP_OBJECT and 0x0111 MANIPULATE_MAP_OBJECT2.
- **ASURA and ASURA_testfork** (local copies). These create only player agents (`player.rs:333`, `instance.rs:453`). There is no NPC builder.

**Where they disagree:**

1. **Order.** Retail and aeratemark interleave the messages per agent: 0x0056, 0x0057, 0x009B, 0x00F0, 0x0020, 0x006D. Preforged groups them: every definition, then every spawn, then the names, and sends no 0x00F0 or 0x006D. Entice and GWLP:R send the name before the spawn, but in other shapes.
2. **0x006D.** Retail sends it for every NPC, including [a, 0, 0] when unarmed, and so does aeratemark. Rurik sends it only when the NPC is armed (`docs/port/25-world-simulation.md`).
3. **The 0x0020 type of a gadget.** Headquarter says 2 is a gadget. Retail uses type 3 for map objects, followed by 0x0111/0x010E, and type 2 after a 0x0107.
4. **h000b.** Retail NPCs use 9 and gadgets 0 or 1. Preforged writes 0.

### 1.2 Property updates (Health, Energy, maxima, regeneration, morale, level)

The generic messages, in current numbering:

- 0x009F int [kind, agent, value];
- 0x00A0 int-target [kind, a, b, value];
- 0x00A2 float [kind, agent, value];
- 0x00A3 float-target [kind, target, cause, value].

The kinds used here: 33/34 energy/health fraction, 36 level, 41/42 max energy/health, 43/44 energy/health regeneration, 55 armour-ignoring health change.

- **Kryta.** Ported: 0x009F and 0x00A2 (audit section 4.2), and morale 0x009C (ported). The constants are in `game/src/Server/Packets/AgentPackets.rs`.
- **Kryta-aeratemark.**
  - `AgentPackets.rs` lines 70-108 hold the kind constants 41, 33, 34, 42, 36, 43, 8 and 39.
  - `game/src/Skills/Engine.rs` `vitals` (843-877) sends MaxEnergy, MaxHealth, Energy, Health, EnergyRegen.
  - An NPC's max health is sent at creation (`NpcPackets.rs` 263-278).
- **ASURA.** `player.rs:346-360` sends morale 100 (0x009C), then 41 energy, then 42 health, then a float. Player only.
- **OpenTyria.** `GmAgent.c:80-101` sends int 41 energy_max, int 42 health_max and float 43 regen. `GameSrv.c:997-1005` sets health_max 400 and energy_max 25. The property names 0-65 are in `GmAgentProperties.h`.
- **Preforged** `gw_vitals.h`.
  - packets_2022 (153-168): 158/41 max energy, 158/42 max health, 161/33, 161/34.
  - public_health_2022 sends 42 and 34 only.
  - energy_regeneration_2022: 161/43 = pips / (3 * max).
  - morale_2022: 155. level_2022: 158/36.
- **GWLP:R.**
  - `InstanceLoadView.java:195-199`: Energy 20, Health 20, EnergyRegen 0.033, HealthRegen 0, PublicLevel 1.
  - `UpdateGenericValueView.java` uses P147/P150/P148/P151, with the target first and the caster second.
- **Entice.** `CreatureHealth.cs:21-48`: regeneration as a float, the current value as a fraction, the maximum as an int, and changes through the target-float message.
- **Headquarter.** `agent.c:691-750`: int 42 sets max health and 41 max energy.

**Where they disagree: when an NPC's max health is sent.**

- aeratemark and Entice send it at creation.
- Retail sends it at the first hit:
  - Kryta `recordings/doors-20261031-095754.jsonl` seq 10277: 0x009F [42, 0x14, 120], then at seq 10278 0x00A3 [17, 0x14, 9, -0.133].
  - Retail map 280, `packets-1360-15821281.jsonl.part001:15898-15899`: 0x009F [42, 0x1e, 0x1e0 = 480], then 0x00A3 [55, 0x1e, 0x19, -0.00625].
- Counting every map 280 hit on a non-player agent:

  | file | hits on non-player agents | 0x009F 42 for the target on the 1-2 lines before | 0x009F 42 at some earlier line | never |
  |---|---|---|---|---|
  | `packets-1360-15821281.jsonl.part001` | 856 | 113 | 662 | 81 |
  | `packets-19472-19186421.jsonl.part001` | 280 | 26 | 188 | 66 |

  (Hits are 0x00A3 kinds 16, 17 and 55.) No dummy create in the map 280 burst carries a 0x009F 42.

### 1.3 Effects (conditions and hexes, icons, durations)

- **The messages:**
  - 0x0042 applied: agent, skill u16, rank/type u32, effect id u32, seconds f32. The table row is `GAME_SMSG_EFFECT_APPLIED`, 20 bytes, `game/src/Server/Protocol/Tables.rs:276`.
  - 0x0043 renewed. 0x0044 removed: agent, id.
  - 0x003F, 0x0040 and 0x0041 are the upkeep messages.
  - 0x00F0 initial effects word, and 0x00F1 effects word [agent, bits]. The bits:

    | bit | meaning |
    |---|---|
    | 0x01 | bleeding |
    | 0x02 | conditioned |
    | 0x08 | crippled |
    | 0x10 | dead |
    | 0x20 | deep wound |
    | 0x40 | poison/disease |
    | 0x80 | enchanted |
    | 0x400 | degen hex |
    | 0x800 | hexed |
    | 0x1000 | burrow transition |

  - Condition skill ids: bleeding 478, blind 479, burning 480, crippled 481, deep wound 482, disease 483, poison 484, dazed 485, weakness 486, cracked armor 2077 (`config/World/Vanilla/combat.json:101` in aeratemark; `gw_conditions.h:11-12` in Preforged).
- **Kryta.** The 0x00F0 initial effects are ported. The 0x00F1 builder is `agent_update_effects`, `AgentPackets.rs:334` (audit section 4.3). The audit has no verdict row for 0x0042, 0x0043 or 0x0044.
- **Kryta-aeratemark.**
  - `SkillPackets.rs`:
    - `effect_applied` 0x0042: agent u32, skill u16, rank u32, id u32, seconds f32;
    - `effect_removed` 0x0044: agent, id;
    - `effect_upkeep_applied` 0x0041: agent, caster, skill u16, rank, id.
  - `Engine.rs` `inflict` (2344-2378) reapplies a condition as: EffectRemove for the old id, then EffectAdd (skill = the condition's skill, rank 0), then publish_flags.
  - `effect_flags` is at 2517-2544, the flags module at 322-328.
- **Preforged.**
  - `gw_skill_casting.h:654-657`: effect_add 65 (actor, skill WORD, rank, effect, float seconds) and effect_remove 67.
  - `gw_world_simulation.h:1764-1781`: health_effect_add 65, stamina 64, remove 67.
  - `gw_conditions.h`: degeneration pips at 52-57, presentation bits at 61-73.
- **Headquarter.** `effect.c:23-168`:
  - 0x003F upkeep added (skill i16, effect_type, effect_id);
  - 0x0042 applied (agent, skill u16, effect_type, effect_id, duration float);
  - 0x0043 renewed;
  - 0x0044 removed.
- **GWLP:R.** The protocol classes P053, P054 and P056 SkillEffect exist, but nothing calls them.
- **Entice, OpenTyria, Preservation, ASURA.** No effect-applied message.

**Retail: conditions on the player in map 280.** A scan of 0x0042 to the player with skill 478-486 or 2077 found:

| file | lines |
|---|---|
| `packets-19472-19186421.jsonl.part001` | 419411 (485 dazed), 419436 (486 weakness), 419527 (484), 419576 (479), 419635 (481), 419681 (480), 419733 (478), 419793 (482), 419841 (2077), 420049 (483) |
| `packets-1360-15821281.jsonl.part001` | 27630, 60682, 86414, 91137, 91417, 101572, 112010, 182490 |
| `packets-108988-190116609.jsonl` | 136768 |
| `packets-6468-5728843.jsonl` | 86773 |
| `packets-19472-19186421.jsonl.part002` | 20982, 21451, 21721, 21902, 27534 |

The 419411-419841 series lands one condition about every 0.5-0.6 s, and covers all nine conditions plus cracked armor.

The exact frames at `packets-19472-19186421.jsonl.part001:419411-419437`:

```
419411 0x0042 19000000 e5010000 00000000 48000000 00002041   player 0x19, skill 485, 0, id 0x48, 10.0 s
419412 0x009F 06000000 19000000 1c000000                     [6, 0x19, 0x1c]
419413 0x00F1 19000000 82000000                              player effects word 0x82
419423 0x0043 19000000 00000000 48000000 00002041            renew id 0x48, 10.0 s
419436 0x0042 19000000 e6010000 00000000 76000000 0000a041   skill 486, id 0x76, 20.0 s
419437 0x009F 06000000 19000000 1d000000                     [6, 0x19, 0x1d]
```

Between lines 419396 and 419411, no 0x00A0 or 0x00A3 from another agent precedes these 0x0042. The
movement opcodes were filtered out of that look. So whether a Master casts these, and how, is not shown
by these frames.

**No hex on the player cast by an NPC was found in `packets-1360` part001 or part002.**

### 1.4 Damage, healing, death and resurrection

- **Kryta.** None of it is ported. The audit has no verdict row for 0x00A3 or 0x002D (see section 2).
- **Kryta-aeratemark** `game/src/Skills/Wire.rs`. It is ported from ASURA_testfork `skill/wire.rs` at `071735e`, which is not in the local copy.
  - **Damage:** int(10, **target**, skill), then float_target(16 or 55, target, source, -amount/max), then float(34, target, fraction). It cites `packets-30352-81363781.jsonl` lines 7318-7319.
  - **Heal:** (55, target, source, +fraction), then 34.
  - **Player death**, in this order:
    1. 0x00F1 (dead | conditions);
    2. [0x009C morale, 0x00EE (10, -penalty)];
    3. 0x009F (8, a, 1);
    4. [0x009F (7, a, 24), 0x00F1 dead];
    5. [0x009F 41 max];
    6. 0x00A2 (43, 0);
    7. [0x009F 42 max];
    8. 0x002D;
    9. 0x0026 {4}.
  - **Creature death:** 0x00F1 with 0x10 only.
  - **Resurrection** has three variants:
    - E103: countdown stop, 0x00F1 0, 0x00A2 43, 0x009F (8, 0);
    - E108: 0x00F1 0, 0x00A2 (55, fraction), 0x0026 {9};
    - refill: 0x00A2 (52, 1.0), 0x009F (54, max_energy), 0x00A2 (55, 1.0), 0x0026 {5}.
- **Preforged** `gw_combat.h:220-258`.
  - health_packets_2022: 158/42, 161/34, [240 effects, when dead].
  - damage_packets_2022:
    1. 158/10 with the **cause** (the dealer) and the skill;
    2. 162, kind 17, 55 or 16 (target, cause, -damage/max);
    3. 161/34 for the target;
    4. [240 effects with dead].
- **Headquarter.** `agent.c:823-869`: float-target (attr, target, cause, value); damage of kind 16, 17 or 55 adjusts health.
- **GWLP:R, Entice, OpenTyria, Preservation, ASURA.** No damage or death sequence. Entice changes health only through the target-float message.

**Where they disagree: the agent in property kind 10.** aeratemark puts the target and cites a retail
capture. Preforged's code puts the dealer, although Preforged's document says the recipient
(`docs/port/28-skill-system.md` lines 275-405, disagreement #4).

**Retail, map 280** (`packets-1360-15821281.jsonl.part001`).

The player dies (0x002D) at line 15978. The frames around it:

```
15962 0x00A3 [55, 0x1e, 0x19, -0.00625]
15978 0x002D [0x19]
15982 0x00A3 [55, 0x1e, 0x19, -0.00625]
15984 0x00A3 [55, 0x1e, 0x19, +0.075]
15985 0x009F [7, 0x1e, 1]
15986 0x009F [7, 0x1e, 4]
15987 0x00F1 [0x1e, 0]
15988 0x00A2 [44, 0x1e, 0]
```

The first NPC death in a map 280 visit:

```
81693 0x009F [1, 0x75, 0]
81694 0x00A3 [16, 0x1e, 0x19, -0.00208]
81696 0x00F1 [0x75, 0x10]
81697 0x0093 [0x19, 0]
81698 0x00A2 [44, 0x75, 0]
81699 0x003E [0x75]
81701 0x0026 [0x75, 8]
```

A resurrection-shaped triple on another agent, `packets-19472-19186421.jsonl.part001:419400-419403`:
0x00F1 [0x60, 0], 0x00A2 [55, 0x60, 1.0], 0x0026 [0x60, 9].

**Kryta's recordings.** `recordings/doors-20261031-095754.jsonl`, map 146 window, seq 2962-2988: one NPC kills another with a projectile.

```
0x0035 [0x28, 2.475, 1.0]
0x00A0 [4, 0x28, 0x27, 0]
0x00A4 [0x28, x, y, 0, 0.21, 0x8f, 1, 1]
0x00A7 [0x28, 1, 1]
0x00A3 [16, 0x27, 0x28, -2.2]
0x00F1 [0x27, 0x10]
0x006F
0x0026 [0x27, 8]
```

### 1.5 An NPC casting on a player, and projectiles

- **Kryta-aeratemark.**
  - `SkillPackets.rs` constants (16-79), with these layouts:
    - 0x00A4 projectile launched: agent, x, y, u16 0, seconds, model, counter, u8 flag. The models are 1 skale spit, 143 arrow/spear and 343 Firestarter, from `packets-30352-81363781.jsonl`.
    - 0x00A7 projectile arrived: agent, counter, kind.
    - 0x0035 attack timing: agent, interval, modifier.
    - The bar messages 0x00E2-0x00E6: agent, skill u16, copy u32.
  - `Engine.rs` `admit` (1000-1073): Energy, AdrenalineSpent, Health (sacrifice), AttackTiming, SkillActivate, then either Instant + complete, or CastStart.
  - `complete` (1151-1267):
    1. CastFinish, except for an instant or a bow attack;
    2. CasterBody, TargetBody, ops;
    3. SkillAck (0x00E3);
    4. SkillSpent or SkillRecharge.

    Its cast order follows Preforged; lines 15-19 of the file say the order is not measured.
  - `game/src/Districts/Combat.rs` `tick` (328-430) issues attack and use_skill for NPCs.
  - `Behaviour/mod.rs` is a behaviour tree, ported from ASURA `npc/behavior.rs`, which is not in the local copy.
- **Preforged.**
  - `gw_skill_particle_wire.h:187-221`: projectile 163 with flag byte 0x80. Spell models map skill to model (for example 571 -> 1141); a bow uses model 143 with is_attack 1.
- **Entice.** `Creature.cs:130-175` has these casts:
  - CastInstant;
  - CastSkill: the cast-time modifier, then the target property;
  - CastAttack;
  - Cancel;
  - Projectile: x, y, plane, flight, effect, 1, 0.
- **GWLP:R, OpenTyria, Preservation, ASURA.** None of these has an NPC cast.

The disagreement over 0x00A7 is `docs/port/28-skill-system.md`, disagreement #6.

**Retail, map 280.** The only NPC cast on the player found in `packets-1360` part001 and part002 is skill 160 (Windborne Speed in Kryta's skill config, `playable/elementalist/160-Windborne_Speed`).

```
~2600  0x00A0 [60, caster 0x32, target 0x19, skill 160]   (kind 60 = cast start; hex 3c000000 32000000 19000000 a0000000)
2614   0x0042 [0x19, 160, 15, id 0x43, 13.0 s]
```

Casters across the visits are agents 50, 51, 52, 53, 63, 66, 67, 88, 89, 158, 186, 192, 194 and 195.
Agent 52 is a "Master of Winds" (def 108) in the world-log snapshot of section 4.

Projectiles occur in the map 280 windows: 0x00A4 593 times and 0x00A7 591 times. They were not decoded
by caster.

### 1.6 NPC placements, definitions or dialogue for maps 280 and 248

- **Code and configuration of any project.**
  - **aeratemark** `config/World/Vanilla/maps/unplaced/280/` holds only `basic.json` (map_id 280, map_type 1, file 165811) and `spawns.json` (idx 0 at -6036.0, -2519.0, plane 0).
    - `.../unplaced/248/` holds `basic.json` (map_type 0, file 165811) and `spawns.json` ((-5474.0, -4873.9) and (-6558.1, -6010.7)).
    - Its `npcs.json` covers only maps 145, 146, 147, 160, 161, 162, 148, 163, 164, 165 and 166. Its dialog Lua files are for pre-Searing NPCs only.
  - **Preforged** `config/spawn-points.txt`: line 207 `248 -6014.794434 -4703.799805`, line 222 `280 -6036.000000 -2519.000000`.
    - `config/map-portals.txt` lines 19-20 hold the 248 <-> 280 portal pair, `capture_248_280_191` and `capture_280_248_241` (file 165811, arrival -6036, -2519 and -6031.52, -4582.40).
    - `docs/capture-8432-import.txt` lists map 248 among the installed NPC populations, "GToB (34)", but that catalogue is not in the local copy. Git's tree has no population file for 248 or 280; `data/gw/npcs/` holds only pre-Searing review files.
  - **Entice** `logic/lib/entice/logic/maps/maps.ex:14-15`: spawn points only, GreatTempleOfBalthazar (-6558, -6010) and IsleOfTheNameless (-6036, -2519).
  - **Preservation** `instance_definitions.go:1054` (248, file 0x287b3) and `:1129` (280). Map rows only; agents exist only for maps 165 and 166 (lines 753, 764).
  - **GWLP:R.** Map rows only.
  - **OpenTyria, ASURA, the offline prototype.** Nothing.
- **Retail observations.** Preforged world logger, `research/preforged/bin/GuildWarsLogger/world-1360-15811984.jsonl.part001..part003`. These records are capture data, not code: events `npc_definition_observed`, `npc_observations` and `gadget_observations`. Each carries the flag `observed_positions_not_spawns: true`, and names decoded by the logger. The data is in section 4.
- **Dialogue (retail, map 280).** The sender is 0x0081 [agent]. Across the map 280 windows, 13 dialogs come from def 142, Master of Combat (agent 0x1c), and 1 from def 150 (agent 0x42).
  - Lines: `packets-1360` part001 86101, 265883, 274846, 279923, 289853, 294331, 299087, 309297 and 322137; part002 273958; `packets-108988` 107697; `packets-19472` part001 411073; `packets-6468` 60644 (agent 0x42) and 103303.
  - The sequence at `packets-1360` part001 86100-86106 is:
    1. 0x0080, the body;
    2. 0x0081 [0x1c];
    3. four 0x007E buttons: icons 0x0b, 0x0b, 0x0b and 0x0f; dialog ids 0x1f, 0x0b, 0x15 and 0x80; skill 0xffffffff;
    4. 0x009F [0x0c, 0x1c, 0].
  - Agent 0x42 (`packets-6468` 60645-60648) offers dialog ids 0x84, 0x85, 0x86 and 0x80.
  - The client's choice (0x803B) is not captured. The body text was not decoded.
  - aeratemark `DialogPackets.rs` builds:
    - 0x0080 body, 121 units per part;
    - 0x0081 sender (agent);
    - 0x007E button: icon u8, label capped at 128, dialog id, skill (0xFFFFFFFF = none);
    - the choice 0x803B.

## 2. What Kryta's parity audit says

The audit is `docs/port/09-parity-audit.md`.

| subject | verdict and row |
|---|---|
| 0x0020 create agent (99) | ported (section 4.2) |
| 0x0021 remove | ported (section 4.2) |
| 0x009C morale | ported (section 4.2) |
| 0x009F, 0x00A2 generic int/float | ported (section 4.2) |
| 0x00F0 initial effects | ported (section 4.2) |
| 0x00F1 effects word | builder `agent_update_effects`, `AgentPackets.rs:334`, used in travel (section 4.3) |
| NPCs, monsters, gadgets | about lines 690-698: "nothing is ported (issue 58). ASURA creates exactly one agent per connection - the player's own (`agent.rs:1219`) ... the retail captures record ... some 46 `0x0020` per login". Section 7, the cinematic row (about line 522): "no NPC or gadget is spawned by this tree" |
| 0x0042, 0x0043, 0x0044, 0x003F-0x0041, 0x0056, 0x0057, 0x009A, 0x009B, 0x006D, 0x00A0, 0x00A3, 0x00A4, 0x00A7, 0x002D, 0x0026, 0x0035, 0x0107, 0x010E, 0x010F, 0x0111, 0x0115, 0x007E, 0x0080, 0x0081 | no verdict row. They appear only as rows of the copied 782-row packet table (section 1; for example `Tables.rs:255` 0x002D, 276 0x0042, 296 0x0056, 374 0x00A4) |

Section 1 also notes that 0x0026, 0x0035, 0x00A7, 0x0107 and 0x0115 carry evidence strings that are
compared by hand only.

Open issues in `docs/port/20-open-issues.md`:

- **Issue 58:** which source to port for the first enemy.
- **Issue 62:** recordings of skills, combat and enemies. Nine are listed and none exists.

The aeratemark fork's own audit (`research/Kryta-aeratemark/docs/port/09-parity-audit.md`) gives
0x0056, 0x0057, 0x006D and 0x009B the verdict "ported; not yet sent". That audit belongs to the fork,
not to this tree.

## 3. What Kryta's `recordings/` hold

**Map 248:**

- `recordings/client/raw/char-settings-unfiltered.jsonl`. The 0x019A is at seq 2030 (`9a010000 29000000 f8000000`). From seq 3024 the file holds:

  | message | where |
  |---|---|
  | 0x0020 | n=100, seq 3025-5526 |
  | 0x0056 | n=54, seq 3081-4686 |
  | 0x009B | n=90 |
  | 0x00A0 | n=80; kinds 0x0e/0x0f at load, for example seq 3087-3088 |
  | 0x0107 | seq 3024 and 3039 |
  | 0x0111 | 4 |
  | 0x0115 | seq 3026 and 3041 |

  The upkeep 0x0041 at seq 1806 and 1809 comes before the 248 load.
- Map 248 is also loaded in `weapon-sets-settings-unfiltered.jsonl` seq 1006, `maps-tour.jsonl` seq 12 and `maps-tour2.jsonl` seq 4.

**Map 280:**

- Only `maps-tour2.jsonl` seq 9 (`9a010000 01000000 18010000 01000000`). That capture is filtered to the travel cycle and holds no agent messages for 280.

**NPC and gadget creation elsewhere:**

- `recordings/client/feature/maps/pre-searing-load-3.jsonl`: map 148, 42 creates. The NPC entry order is at seq 229-252 (section 1.1).
- `recordings/client/raw/login-unfiltered-9292.jsonl`: map 5, an outpost, with 46 creates.
  - NPC entries at seq 443-448: 0x0056, 0x0057, 0x009B, 0x00F0, 0x0020 (model 0x200000DD, 'nonc'), 0x006D.
  - Gadget entries at seq 383-411 (section 1.1).
  - 0x0041 and 0x0044 occur 4 times each.

**Combat:**

- `recordings/doors-20261031-095754.jsonl`:
  - The map 146 window has an NPC kill by projectile at seq 2962-2988, and a 0x0021 removal at seq 9884.
  - The late-entry NPC with team `mon1` is at seq 9877-9890.
  - The map 160 window, seq 10246-10460:
    - 0x0035 [0x0a, 2.0, 1.0];
    - 0x00A0 [4, 0x0a, 0x14, 0];
    - 0x009F [42, 0x14, 120] at seq 10277;
    - 0x00A3 [17, 0x14, 9, -0.133] at seq 10278;
    - 0x002F allegiance [0x14, 'anin'];
    - 0x00A3 [17, 0x14, 9, -0.108] at seq 10359.
  - Seq 410, 1079, 8998 and 9008 carry 0x0026 [agent, 9]. Seq 12 carries 0x00A7 [0x26, 6, 4].
- `recordings/client/feature/movement/alternating-live.jsonl` seq 751: 0x002D [0xe9].

**What `recordings/` does not hold:**

- any 0x0020 burst on map 280;
- the Isle's dummies, Masters, Students or gadgets;
- any 0x0042 from an NPC onto the player;
- any hex or condition on the player;
- the player's health or energy pool changing in combat;
- the player's own death and resurrection;
- any Master's dialog, the client's choice 0x803B, or what follows it.

## 4. Does any source place NPCs on 280 or 248?

**No project's code or configuration places an NPC on map 280 or 248** (section 1.6). The only placement
data is retail observation, in the Preforged world logger. Its records say
`observed_positions_not_spawns: true`, and `visibility_is_not_full_map_coverage: true` for gadgets.
Names are as the logger decoded them.

### Map 280 definitions (`npc_definition_observed`, world-1360-15811984)

Each row gives the table id, model_file, primary profession, level, model_files and name, then the
part and line where it was first seen. Flags are 524 and the visual bytes [0, 0, 0, 100] unless noted.

| id | model_file | primary | level | model_files | name | first seen |
|---|---|---|---|---|---|---|
| 103 | 116228 | 1 | 20 | 158794 | Guard of the Isles | part001:280 |
| 104 | 116228 | 1 | 20 | 158794 | Guard of the Isles | part001:342 |
| 108 | 16258 | 6 | 20 | 158800 | Master of Winds | part001:281 |
| 111 | 155536 | 3 | 20 | 155687 | The Guide | part001:279 |
| 134 | 16267 | 3 | 20 | 130098 | Master of Healing | part001:3522 |
| 138 | 116228 | 8 | 20 | 184744 | Master of Spirits | part001:3551 |
| 141 | 15490 | 1 | 20 | 130095 | Master of Areas | part001:273 |
| 142 | 155536 | 1 | 20 | 155687 | Master of Combat | part001:274 |
| 143 | 116227 | 6 | 20 | 142017 | Master of Conditions | part001:336 |
| 144 | 243828 | 6 | 20 | 245393 | Master of Damage | part001:349 |
| 145 | 16202 | 6 | 20 | 158797 | Master of Magics | part001:324 |
| 147 | 12818 | 2 | 20 | 130101 | Master of Bows | part001:379 |
| 149 | 116228 | 1 | 20 | 116776 | Guard of the Isles | part001:2244 |
| 150 | 16267 | 2 | 20 | 130098 | Master of Shrines | part001:282 |
| 151 | 116228 | 2 | 20 | 170339 | Master of Items | part001:350 |
| 152 | 169534 | 4 | 20 | 170342 | Suit of 60 Armor | part001:275 |
| 153 | 169534 | 4 | 20 | 170342 | Suit of 80 Armor | part001:276 |
| 154 | 169534 | 4 | 20 | 170342 | Suit of 100 Armor | part001:277 |
| 155 | 169534 | 4 | 20 | 170342 | Practice Target | part001:278 |
| 156 | 116225 | 4 | 20 | 129922 | Student of Bleeding | part001:2232 |
| 157 | 116228 | 1 | 20 | 130065 | Student of Blind | part001:378 |
| 158 | 16267 | 3 | 20 | 116718 | Student of Burning | part001:1897 |
| 159 | 116225 | 2 | 20 | 129922 | Student of Crippled | part001:695 |
| 160 | 16267 | 3 | 20 | 130098 | Student of Dazed | part001:366 |
| 161 | 116228 | 1 | 20 | 130065 | Student of Disease | part001:360 |
| 162 | 16049 | 4 | 20 | 158806 | Student of Poison | part001:373 |
| 163 | 141551 | 4 | 20 | 116661 | Student of Weakness | part001:367 |
| 164 | 116225 | 4 | 20 | 129922 | Student of Deep Wounds | part001:2233 |
| 165 | 116228 | 1 | 20 | 130065 | Student of Cracked Armor | part001:2234 |
| 2001 | 116228 | 3 | 2 | 142069 | Canthan Ferry Captain | part001:283 |
| 4553 | 161898 | 8 | 20 | 275887 | name undecoded | part001:284 |

Also seen on map 280 are summoned or transient agents. Their flags and visual bytes differ:

- def 966: flags 13, name undecoded, part002:13622.
- def 2280: Bone Horror, flags 256, part001:5130.
- Spirits, all flags 16384, model 141876, part002, lines 15070-18433: 2925-2928, 2931, 2934, 2936-2938, 4285, 4286, 4288, 5767 and 5768.

A definition's name is not always an agent's name. 0x009B names each agent:

- def 141 "Master of Areas" is placed as "Master of Area Effects";
- def 145 "Master of Magics" as "Master of Magic";
- def 150 "Master of Shrines" as "Master of Resurrection";
- def 111 as "The Guide" and as six "Zaishen ... Weapon Master [Collector]" NPCs;
- def 155 as "Practice Target", "Adjacent", "Nearby", "In the Area", "Adjacent to Foe" and "Longbow/Recurve/Short Bow Target".

### Map 280 placements: the largest single snapshot

The snapshot is `world-1360-15811984.jsonl.part001:3979`: 68 NPCs, epoch 33, instance_ms 89044. All are on plane 0 at level 20.

Allegiance is 6 for every agent except these, which have allegiance 3:

- defs 144, 149, 152-154 and 157;
- def 155 agents 33, 34, 36, 37, 40, 41, 70, 91, 119-125 and 186-193;
- defs 160, 161 and 163;
- def 165.

**Guards and guides:**

| def | name | agents and positions (x, y, facing) |
|---|---|---|
| 103 | Guard of the Isles | 45 (-7780, 518, -2.659); 46 (-8174, 890, -2.362); 47 (-7745, -1149, 2.940) |
| 149 | Guard of the Isles | 117 (-9089, 6314, 1.444); 118 (-8871, 6679, -2.564) |
| 111 | The Guide | 44 (-8152, 515, -2.237) |
| 111 | Zaishen Weapon Masters [Collector] | Martial 57 (-7322, -1099, 0.094); Mesmeric 58 (-7321, -978, 0.033); Elemental 59 (-7320, -853, -0.031); Necromantic 60 (-7353, 96, 0.059); Divine 61 (-7352, 216, 0.002); Spirit 62 (-7351, 332, -0.053) |

**Masters:**

| def | name | agents and positions (x, y, facing) |
|---|---|---|
| 108 | Master of Winds | 52 (-6695, 382, 2.850); 63 (-6389, 1862, 2.004); 158 (-6281, 3760, 2.765); 159 (-5454, 5502, -2.972); 160 (-3306, 6787, -0.685); 194 (-6504, 2669, -2.739) |
| 141 | Master of Area Effects | 27 (-7046, 1599, -0.047) |
| 142 | Master of Combat | 28 (-5832, 1761, -2.332) |
| 143 | Master of Conditions | 195 (-10192, 1798, -0.089) |
| 144 | Master of Damage | 72 (-2000, 3233, -1.388) |
| 145 | Master of Magic | 189 (-5033, 2970, -2.154) |
| 147 | Master of Bows | 99 (-6288, 6551, 2.535) |
| 150 | Master of Resurrection | 53 (-2852, 582, -1.714); 66 (-6581, 4475, -2.361) |
| 151 | Master of Items | 69 (-8657, 4301, -0.372) |

**Armor suits and targets** (facing 0):

| def | name | agents and positions (x, y) |
|---|---|---|
| 152 | Suit of 60 Armor | 29 (-5915, 2079); 32 (-5483, 1751) |
| 153 | Suit of 80 Armor | 30 (-5768, 1978) |
| 154 | Suit of 100 Armor | 31 (-5618, 1864) |
| 155 | Adjacent | 33 (-7649, 1618); 34 (-7428, 1703); 35 (-7438, 1468); 70 (-2073, 3261); 91 (-1954, 3315); 187 (-8229, 2414) |
| 155 | Nearby | 36 (-7509, 1828); 37 (-7552, 1369); 38 (-7292, 1501); 39 (-7732, 1555); 188 (-7996, 2581); 191 (-8423, 2444) |
| 155 | In the Area | 40 (-7751, 1416); 41 (-7728, 1795); 42 (-7409, 1309); 43 (-7211, 1697); 186 (-8271, 2267); 193 (-8229, 2865) |
| 155 | Adjacent to Foe | 192 (-8181, 2610) |
| 155 | Practice Target | 119 (-5104, 8303); 120 (-7677, 7552); 121 (-5171, 6867); 125 (-5812, 8030); 190 (-8224, 2562) |
| 155 | bow targets | Longbow Target 122 (-7319, 8007); Recurve Target 123 (-7132, 7889); Short Bow Target 124 (-6792, 7675) |

**Students**, one per condition (x, y, facing):

| def | name | agent and position |
|---|---|---|
| 156 | Student of Bleeding | 139 (-10879, 2945, -0.114) |
| 157 | Student of Blind | 96 (-10867, 2165, 0.063) |
| 158 | Student of Burning | 100 (-10876, 2686, -0.056) |
| 159 | Student of Crippled | 97 (-10874, 2422, 0.004) |
| 160 | Student of Dazed | 89 (-10848, 1424, 0.228) |
| 161 | Student of Disease | 68 (-10830, 1173, 0.283) |
| 162 | Student of Poison | 93 (-10866, 1918, 0.118) |
| 163 | Student of Weakness | 92 (-10855, 1680, 0.172) |
| 164 | Student of Deep Wounds | 143 (-10848, 3193, -0.171) |
| 165 | Student of Cracked Armor | 156 (-10804, 3422, -0.223) |

Two Masters were defined on map 280 but are not in this snapshot: def 134, Master of Healing, and def
138, Master of Spirits. Across all observations there are 10022 distinct (model, name, rounded
position) rows, which includes NPCs that moved; 1958 of them were seen 3 or more times.

### Map 280 gadgets: the largest snapshot

The snapshot is `world-1360-15811984.jsonl.part001:372`. Each line gives agent, gadget_id, x, y, plane and facing.

```
3 3654 -5176 3108 0 0       4 13 -5176 3108 0 0
5 3655 -4890 2826 0 0       6 13 -4890 2826 0 0
7 3656 -4771 3241 0 0       8 13 -4771 3241 0 0
15 75 -1943 -1725 0 -2.757615
16 3651 -6371 -2880 0 1.5708
19 3877 -9350 3544 65 0
21 3873 -8725 5075 0 -1.640605
26 9523 -9346 -802 25 0.767945
```

The logger classifies every one as "unverified_gadget".

### Map 248 placements: the largest snapshot

The snapshot is `world-1360-15811984.jsonl.part001:2380`: 36 NPCs, all with allegiance 6. Each line gives agent, def, name, x, y, plane, facing and level.

```
33 111 High Priest Zhang -4004 -7668 0 2.032 20
34 111 Master of the Isle -6281 -4424 0 -0.557 20
41 201 Profession Changer -3071 -7258 0 -2.748 20
48 216 Canthan Ambassador [Guild Halls] -2672 -9067 0 2.294 15
35/36/37/38/50 218 Priest of Balthazar [Rewards] (-3565,-9531) (-3854,-8935) (-2777,-7880) (-5181,-4927) (-1693,-8473) lvl 10
28 219 Tolkano [Tournament] -6057 -5481 15 -0.658 10
30 221 Xunlai Agent [Storage] -7118 -6415 0 0.193 15
44 225 Sebastian [Mercenary Registrar] -4224 -9037 0 1.502 20
21 1192 Zehnchu [Zaishen Challenge] -5019 -5496 0 -2.937 20
22 1193 Tesla [Zaishen Copper Rewards] -4968 -5665 0 -3.051 20
23 1194 Pokhe [Zaishen Silver Rewards] -4959 -5766 0 -3.116 20
24 1195 Jessie Llam [Zaishen Gold Rewards] -4955 -5866 0 3.102 20
26 1196 Anatomical Engineer Llye [Stylist] -5906 -6546 67 1.633 20
18/19/20 1197/1198/1199 Zaishen Mission/Bounty/Combat (-5065,-5211) (-5044,-5301) (-5033,-5391) lvl 24
40 1201 Ai Tei [Merchant] -4861 -7441 0 1.713 20
39 2035 Rune Trader -4822 -7730 0 -0.079 2
46 3295 Tsumugi [Guild Emblemer] -6146 -6437 0 2.464 10
47 3320 Kei [Guild Registrar] -6317 -6400 0 2.892 20
42 3447 Kurzick Recruiter -6892 -5367 0 1.723 10
27 3658 Coldan [Costume Maker] -5760 -6546 0 1.813 10
43 3658 Luxon Diplomat -6512 -4640 0 -2.708 10
31/32 5052 Xunlai Chest (-7143,-6201) (-7267,-6472) lvl 24
29 6806 Xunlai Gift-Giver Ruxx -6404 -4527 0 -0.971 20
45 8061 Kazuma [Xunlai Bakery Agent] -3383 -7060 0 -2.239 10
25 8567 Zenjal [Zaishen Guide] -5436 -6142 0 2.406 20
17 8793 Foreman the Crier -5344 -4696 0 -1.481 20
49 8820 The Purveyor [Bonus Merchant] -7020 -4949 0 -0.417 20
```

The snapshot also includes players' miniatures: Ghostly hero Doll 1251 and Celestial Rabbit Doll 1577.

The map 248 gadgets come from snapshot part001:2381. There are 11:

- agents 1-9, with gadget_ids 5545, 5828, 9342, 9816, 9817, 9917, 10195, 10633 and 10746, all at facing 2.35619, between (-1789, -8589) and (-3216, -9955);
- agent 10, gadget 3650, at (-5771, -4310) facing -1.570795;
- agent 15, gadget 9499, at (-6757, -4596) facing -0.785395.

The definitions for these placements are the 38 `npc_definition_observed` rows for map 248 in the same files.

## 5. What no source and no recording has

1. **What each Master does, as a protocol.** What a dialog choice (dialog ids 0x1f, 0x0b, 0x15, 0x80, 0x84, 0x85, 0x86) triggers: the client's 0x803B is not captured anywhere. No project implements the Isle's Masters.
2. **Which agent casts the conditions on the player in map 280, and with which messages.** The retail 0x0042 series at `packets-19472` part001 419411-420049 has no NPC 0x00A0 or 0x00A3 before it in the look made. No source has the cast. No hex on the player from an NPC was found in the files checked.
3. **The text of the dialog bodies (0x0080) and button labels (0x007E).** None was decoded.
4. **The field meanings of 0x0107, 0x010E, 0x010F, 0x0111 and 0x0115.** Only Headquarter names 0x010E and 0x0111 (MANIPULATE_MAP_OBJECT, MANIPULATE_MAP_OBJECT2). No project builds any of them. What 0x0020 type 3 means is unhandled in Headquarter.
5. **Any project placing NPCs or gadgets on 280 or 248.** Preforged's "GToB (34)" population catalogue is named in `docs/capture-8432-import.txt` but is absent from the local copy. Only the retail logger's observations exist, and they say they are not spawns.
6. **The dummies' combat values.** Retail sends 0x009F 42 at a hit rather than at creation. No source gives the dummies' health, armour, regeneration or respawn behaviour as data.
7. **ASURA's NPC sources.** `npc/burst.rs`, `npc/frames.rs`, `npc/behavior.rs`, and ASURA_testfork `skill/wire.rs` and `skill/engine.rs` at `071735e`, which the aeratemark fork says it ported from, are not in the local research copies.
8. **A Kryta recording of map 280's agents.** `recordings/` has only the 0x019A load of 280 (`maps-tour2.jsonl` seq 9). It has no NPC cast on the player, no effect on the player from an NPC, and no player death or resurrection.
9. **The meaning of 0x009F kind 6 on the player.** It follows each condition: [6, 0x19, 0x1c], [6, 0x19, 0x1d]. It is not named in any source read for this page.
