# Isle recordings of 2026-12-02: arriving and touring, the Master of Combat's dialogue, the Master of Items' gadgets

Three retail recordings made by the owner for `docs/port/27-recording-checklist.md` tests 22, 28 and 30, read
on 2026-12-02. Every fact below cites the file and its `seq`. Values are decoded with the field lists of
`game/src/Server/Protocol/Tables.rs` laid out as the client struct (every field widened to four bytes,
`docs/port/02-wire.md`, "Three kinds of capture"); a meaning is given only where a source gives one,
otherwise the raw value is shown and the meaning is said to be unknown. Floats carried in dword fields are
shown as floats where the field is a float (`0x00A2`/`0x00A3` values, `0x0042` seconds, `0x0020` h0027).
Encoded strings are shown as their u16 words in hex (`d54 981e f108 5aa`); they are string ids the client
resolves, not text, and nothing is masked in them.

Scripts used (Node, not committed): a struct decoder driven by `Tables.rs`, a create-block tracker and a
JSON generator, kept in the session scratchpad.

Abbreviations: `S` server to client, `C` client to server; `A27` is agent 27; `t` is the tool's clock in
seconds.

All three headers carry client `Gw.exe` file version 1.0.0.1, sha256
`3aa5dcde58da08230c7fbff03320086cfd422c63a025822020aea3ecd1d511c4`, layer `struct`, header_len 4, both
directions, sanitised.

---

## A. Test 22 - `recordings/client/feature/isle/arrive-and-tour.jsonl`

### A.1 The file

| | |
|---|---|
| started_at | 2026-12-03T02:52:51.118165+00:00 |
| records | 8,084 lines: header, 8,082 messages (seq 1-8082), summary |
| duration | 373.9 s (summary `seconds` 373.867; t 8.237 to 382.1) |
| player agent | 375 in the temple (its `0x0029` follow the client's `0x803D`, seq 78-82); **25** on the isle (`0x0022 [25, 3]`, seq 1128) |

### A.2 The map change, temple (248) to isle (280)

The client walked north through the portal. It sent nothing but position updates and two `0x80C1`; the
server moved it by position, as this tree's `cross_portal` does.

| seq | t | dir | message | decoded |
|---|---|---|---|---|
| 78 | 11.738 | C | `0x803D` | position (-6091.27, -4578.39), plane 0, direction (-12.58, 766.63), 1 - walking north |
| 88 | 12.043 | C | `0x80C1` | [35, 0] |
| 104 | 12.550 | C | `0x80C1` | [0, 0] |
| 163 | 13.516 | C | `0x803D` | (-6099.70, -4064.78), plane 26, direction (-8.37, 767.95) |
| 165 | 13.567 | S | `0x0029` | [375, (-6108.07, -3296.33), 26, 26] |
| 202 | 14.128 | S | `0x0028` | [374] (another agent; it is the only other stop in the batch) |
| 203 | 14.178 | S | `0x00F1` | [375, 256] - the player's agent, 0x100 |
| 205 | 14.178 | S | `0x0028` | [375] - the player stops |
| 206 | 14.229 | S | `0x01A6` | blob 24 bytes = an AF_INET sockaddr, port 6112, then dwords 3859012614, 0, **280**, 1, 1371817198 |
| 207 | 14.229 | S | `0x0099` | [280, 0] |
| 211 | 14.583 | S | `0x017C` | [63, 63, 0, 0] - first message on the new game server |
| 212-214 | 14.583 | S | `0x0186`, `0x017D` (redacted name), `0x019A` | `0x019A` [1, 280, 1, 0, 0, 0, 0] |
| 215 | 14.583 | C | `0x8091` | [0, 0] |
| 216-898 | 14.63-14.76 | S | items, bags, weapon sets, gold, 22 `0x0050` quests, factions, `0x0030` | the character's own load |
| 899 | 14.759 | S | `0x0099` | [280, 0] |
| 900 | 14.759 | S | `0x01AC` | [0x73696D70] |
| 901-910 | 14.759 | S | `0x0199`/`0x0197`/`0x0198` manifest | ends `0x0198 [0, 280, 401969982]` (seq 910) |
| 911 | 14.760 | C | `0x8088` | - |
| 912 | 14.811 | S | `0x0196` | [165811, (-6036.00, -2519.00), 0, 58, 0, blob 2286fa6fd182dd01] - the arrival point this pack already holds |
| 913-914 | 15.521 | C | `0x8090`, `0x800C` | |
| 915-1086 | 15.57 | S | `0x01AE`, five `0x000F`, `0x00F2`, the player's data (attributes, skills, 23 `0x0073` hero rows, titles, `0x009F [42, 25, 490]` seq 1085, `0x0041` seq 1086) | |
| 1087 | 15.576 | S | `0x001F` | [1393] - after this, the isle's agents |

The redirect sends only `0x00F1 [player, 0x100]`, `0x0028 [player]`, `0x01A6`, `0x0099` on the temple
connection (seq 203-207); no `0x00B0`, `0x00B1`, `0x005A` or `0x0021` for the player follows before the new
server's `0x017C`. The two `0x80C1` (seq 88, 104) are not a travel request: see A.7.

### A.3 What the isle's server creates, in order

The isle connection creates 128 agents besides the player (25): **102 living (type 1), 15 gadgets (type 2),
9 map objects (type 3) and 2 items on the ground (type 4)**. 44 definitions are declared with `0x0056`,
each exactly once (no definition is sent twice in the file); 43 of them with a `0x0057` (definition 2937
has none, seq 6792).

**The load burst (t 15.576-15.634, seq 1088-1376), in this order:**

1. Map objects and gadgets, before the player: A9, A10, A11, A14 (type 3), A15, A16 (type 2), A18, A20,
   A22 (type 3) - seq 1088-1116.
2. The player: `0x0059`, `0x00B0`, `0x00B1`, `0x00A6`, `0x009F 36`, `0x00F4`, `0x003C`, `0x00F0`, `0x0020`
   [25, 0x30000001, type 1, h000b 5, (-6036, -2519), plane 0, ..., 288, 1, 12.0f, 'play'], `0x006E`,
   `0x0048`, `0x0022 [25, 3]`, ... (seq 1117-1131).
3. Quest marker, guild, party, `0x018E` INSTANCE_LOAD_FINISH (1152), `0x0194 [0]` (1153), then
   `0x010E [37381, 1, 0]` (1154).
4. Gadget A26 (seq 1155-1157), then **36 NPCs, A27 to A62** (seq 1158-1375) - every NPC within about 5,000
   units of the arrival point, all **after** `0x018E`.
5. `0x00A0 [60, 50, 25, 160]` (seq 1376): A50, a Master of Winds, starts Windborne Speed on the player at
   once.

**After the load** every other agent is created as the player walks within range, and removed as it walks
out (A.5). 92 agents are first created during the walk (seq 1452-7589).

### A.4 The create sequences

**A living NPC**, first time on the connection (A28, seq 1164-1171):

| seq | message | decoded |
|---|---|---|
| 1164 | `0x0056` | [def 142, model_file 155536, 0, 0x64000000, 0, flags 524, profession 1, level 20, name "be6 ca5f f953 122e"] |
| 1165 | `0x0057` | [142, files [155687]] |
| 1166 | `0x009B` | [28, "d50 c2ed c115 6782"] |
| 1167 | `0x00F0` | [28, 0] |
| 1168 | `0x0020` | [28, 0x2000008E, type 1, h000b 9, (-5832, 1761), plane 0, dir (1, 0), 1, speed 288, 1.0, h0027 12.0f, 'nonc', 0, 0, 0, 0, 0, (0, 0), (INF, INF), 0, 0, (INF, INF), 0] |
| 1169-1170 | `0x0161` x2 | items 3 and 4 (models 9451, 14376) |
| 1171 | `0x006D` | [28, 3, 4] |

- `0x0056` and `0x0057` come only the first time a definition is used (A32 at seq 1190 reuses def 152:
  `0x00F0`, `0x0020`, `0x0161`, `0x006D` only).
- `0x009B` comes only for an agent whose name is not its definition's: the suits (A29-A32), the Practice
  Targets of def 155 (A70, A101, A133, A160, A161) and the ten students carry none.
- `0x006D` is sent for every living NPC, `[a, 0, 0]` when unarmed (A55 seq 1330, A56 seq 1338, A95, A106,
  A128, A156, A158).
- Some carry more after `0x006D`: The Guide `0x009F [11, 44, 5]` (seq 1259); Razah `0x00A2 [44, 56,
  0.00833]` (seq 1339); the Master of Magic four `0x009F [6, 69, n]` and two `0x00F1` (seq 1515-1520);
  every student its own condition (A.6); the Master of Hexes `0x009F [48, 85, 10]`, `[21, 85, 21]` (seq
  5447-5448); the Master of Interrupts `0x009F [60, 145, 1870]`, `[58, 145, 0]` (seq 6425-6426).
- Razah's block carries `0x009F [36, 56, 20]` and `0x00A6 [56, 8, 0]` **before** `0x00F0` (seq 1334-1335).
- `0x0056`'s fourth dword is 0x64000000 for every definition but the spirits (0x50000000 for def 2937, seq
  6792). Flags are 524 for every master, student, guard and target; 13 for the wolf (def 1387, seq 6427),
  16388 for defs 4274/4264, 16384 for def 2937.

**A re-created NPC** (the player came back into range): `[0x009B]`, `0x00F0`, `0x0020`, `0x006D` - no
`0x0056`, no `0x0057`, **no `0x0161`** (200 NPC re-creates, 0 with `0x0161`, 157 with `0x009B`). Its
`0x0020` is not the first one: the dword at the fourth of the five "zero" dwords after the team is non-zero
(1415 for A27 at seq 3685; 22470 for A158 at seq 2161), and an NPC re-created while walking carries its
motion: A52 at seq 2298 is `[..., 'nonc', 0, 53877, 0, 25661, 0, (-76.62, 23.00), (-6695, 382), 0, 0,
(-6695, 382), 0]` with speed multiplier 0.278 - a velocity and its destination twice.

**A summoned body** (A115, spirit of the Master of Spirits, seq 6475-6486): `0x009F [58, 106, 0]`,
`0x009F [21, 106, 1107]` on the caster; then `0x0056 [4274, 184548, 0, 0x64000000, 0, 16388, 2, level 0,
...]`, `0x0057 [4274, [185422]]`, `0x009A [115, 0x61000000]`, `0x009F [36, 115, 13]`, `0x009F [66, 115, 0]`,
`0x00F0 [115, 0x1000]`, `0x0020 [115, ..., speed 12, 'mon1']`, `0x006D [115, 0, 0]`, `0x0026 [115, 9]`.
The same shape for A108 (seq 6533-6543) and A112 (seq 6790-6800, preceded by `0x00A1` at its position).

**A tamed pet** (A107, seq 6427-6435): `0x0056 [1387, 128483, 0, 0x64000000, 0, 13, 2, 15, ...]`, `0x0057`,
`0x009B`, `0x009F [36, 107, 15]`, `0x00F0`, `0x0020 [..., speed 360, 'anim']`, `0x006D [107, 0, 0]`,
`0x009F [65, 107, 0]`, `0x002F [107, 'mon1']` - created as 'anim' and turned to its master's team.

**A gadget (type 2)**, two shapes:

- `0x0107` then `0x0020` type 2 then `0x0115` - A15 seq 1100-1102: `0x0107 [75, 156384, 2, 100, "c6e"]`,
  `0x0020 [15, 75, type 2, h000b 1, (-1943, -1725), plane 0, dir (-0.93, -0.37), 1, speed 0, 1.0, h0027
  20.0f, team 0, ...]`, `0x0115 [15, 0]`.
- `0x0108 [model]` then `0x0020` type 2 then `0x0115` - A1 seq 1500-1503 (`0x0108 [4177]`), A2 (4178), A23
  seq 1802-1805 (3928).
- `0x0107`/`0x0108` is per gadget model, once per connection: A4 and A8 (model 13) come with neither,
  because A6's `0x0107 [13, 28181, 0, 100, ""]` (seq 1486) declared model 13; and no re-created gadget
  carries one (71 gadget re-creates, 0 with `0x0107`/`0x0108`).
- The `0x0107` fields, by the table (`AgentId, Dword, Dword, Byte, String16`): the first is the model the
  `0x0020` uses; the others are raw (156384, 111902, 28181, 135899, 28793, 81284, 275564; then 0, 2 or 4;
  then 100 or 150; then a string id). What they mean: no source says.
- h0027 of a gadget is a float: 20.0 (A15, A16, A17, A19), 10.0 (A1-A8), 30.0 (A23), 64.0 (A26).

**A map object (type 3)**: `0x0020 [a, model, type 3, h000b 0, ..., h0027 0x34000000]` then `0x0111 [object,
x, y]` then `0x010E [object, x, y]`, sometimes `0x010F [object, 7]` (A18 seq 1106-1109, A20 seq 1110-1113).
The object id (54727, 42127, 37381, 47786, 23639, 6059, 55387, 16717, 56944) is not the agent id; it is
what `0x010E`/`0x010F`/`0x0111` name later (C.2). A re-created map object carries its current state in
`0x0111`/`0x010E`.

**An item on the ground (type 4)**: a lone `0x0020 [a, item id, type 4, h000b 0, ..., h0027 0x34000000]`
(A24 seq 1658, item 204; A103 seq 1704, item 203).

The full first-create sequence of every agent is in A.10; the table of every agent is in A.8.

### A.5 Range: created at about 5,000, map objects at about 10,000

Distances are from the player's last reported position (its `0x803D`/`0x8047`, or its `0x0029`), so they
lag by up to half a second of walking. For agents that never moved:

| type | creates | largest distance at a create | removes | smallest distance at a remove |
|---|---|---|---|---|
| 1 living | 227 | 5,028 | 249 | 5,003 |
| 2 gadget | 64 | 5,043 | 67 | 5,027 |
| 4 item | 7 | 5,009 | 7 | 4,990 |
| 3 map object | 16 | 9,998 | 16 | 10,051 |

So a body, a gadget or a ground item is created when the player comes within about 5,000 units and removed
(a lone `0x0021`) when it goes beyond about 5,000; a map object at about 10,000. No hysteresis shows beyond
the sampling error. 400 creates and 386 removes on the isle; A1, A2 and A5-A8 were each created 6 times.
Summoned bodies are the exception: A115 and A108 were created at 665 and 1,619 units, when cast.

### A.6 The students carry their condition from creation

Each student's create is followed by its own condition visual and status bits (Rurik's table, `rurik.md`
section 3, "6 and 7 (int), condition and hex visual"; `0x00F1` bits as in `33-isle-of-the-nameless.md`):

| agent | def | after `0x006D` | reads as |
|---|---|---|---|
| A124 | 156 | `0x009F [6, 124, 23]`, `0x00F1 [124, 3]`, `0x00A2 [44, 124, -0.0125]` (seq 1837-1839) | Bleeding |
| A120 | 157 | `0x009F [6, 120, 24]`, `0x00F1 [120, 2]` (1748-1749) | Blind |
| A123 | 158 | `0x009F [6, 123, 25]`, `0x00F1 [123, 2]`, `0x00A2 [44, 123, -0.02917]` (1815-1817) | Burning |
| A122 | 159 | `0x00F1 [122, 10]`, then `0x0027 [122, 144]` (1795-1796) | Crippled (no visual, half speed) |
| A96 | 160 | `0x009F [6, 96, 28]`, `0x00F1 [96, 2]` (1650-1651) | Dazed |
| A92 | 161 | `0x009F [6, 92, 26]`, `0x00F1 [92, 66]`, `0x00A2 [44, 92, -0.01667]` (1623-1625) | Disease |
| A117 | 162 | `0x009F [6, 117, 27]`, `0x00F1 [117, 66]`, `0x00A2 [44, 117, -0.01667]` (1716-1718) | Poison |
| A99 | 163 | `0x009F [6, 99, 29]`, `0x00F1 [99, 2]` (1676-1677) | Weakness |
| A125 | 164 | `0x00F1 [125, 34]` (1857) | Deep Wound (no visual) |
| A139 | 165 | `0x009F [6, 139, 29]`, `0x00F1 [139, 2]` (1875-1876) | Cracked Armor |

This matches Rurik's condition-to-visual table entry for entry, and it names each student independently of
position.

### A.7 Other messages during the tour

- **`0x80C1` is the client's hovered or targeted agent, not a travel request.** 21 in this file, each
  `[agent, 0]` followed about one second later by `[0, 0]`: A97 Master of Items (2633), A24 the flag
  (2645), A103 the repair kit (2869), A5 a torch (4935), A69 Master of Magic (4948), A3 a torch (4972), A102,
  A51, A77, A74, A87 (6066-8022). The player talked to nobody, and the server never answered one. In
  `gadgets.jsonl` it also takes a second agent (`[21, 88]`, `[24, 71]`, seq 114, 520). The temple's `[35, 0]`
  (seq 88) is the same thing.
- **Windborne Speed from every Master of Winds the player passes** (Rurik: "the isle friendly 108 re-casts
  160"): `0x00A0 [60, caster, 25, 160]`, about 0.76 s later `0x009F [58, caster, 0]`, `0x00A0 [20, 25,
  caster, 284]`, `0x0042 [25, 160, 15, effect, 13.0f]`, `0x00F1 [25, 128]`, `0x0027 [25, 383.04]` (seq 1376,
  1403-1410; the first also `0x009F [6, 25, 13]`, `[6, 25, 11]`, seq 1406-1407); it ends 13.0 s later with
  `0x0044 [25, effect]`, `0x00F1 [25, 0]`, `0x0027 [25, 288]` (seq 1782-1787). Repeated at 4302, 5184, 5521,
  6109, 6619, 7230 by A76, A86, A51, A65, A77.
- **Torches**: `0x0042 [25, 998, 0, 119, 30.0f]` + `0x00F1 [25, 2048]` (seq 4939, t 175.174) with the
  player about 120 units from A5; `0x0042 [25, 984, 0, 93, 30.0f]` + `0x00F1 [25, 2176]` (seq 4981, t
  176.749) about 110 units from A3. Both end 30 s later (`0x0044 [25, 119]` seq 5514, `[25, 93]` seq 5531).
  998 is Torch Hex, 984 Torch Enchantment (`config/flavors/Vanilla/World/skills/.../998-Torch_Hex`,
  `984-Torch_Enchantment`). A7 never applied anything: the player passed it at about 270 units.
- **Shrines**: `0x010E [object, 1, 0]` arrives once per shrine when the player first comes within about
  4,300-4,700 units (37381 seq 1154, 47786 seq 1637, 16717 seq 5331, 56944 seq 6937); before it the shrine
  is created with `0x010E [object, 9, 3]`, after it re-created with `[object, 1, 1]` (seq 3251, 7899, 7906,
  7298). What the values mean: no source says.
- **A9 and A10** (objects 54727, 42127): created `[1, 1]`/`[3, 3]` (seq 1089-1093), then `0x010E [obj, 16,
  2]` (1140-1141), `0x0111 [obj, 0, 1]` (1412-1413); re-created `0x0111 [obj, 0, 1]`, `0x010E [obj, 16, 3]`
  (7752-7753, 7973-7974).
- **The fighting masters engaged the player** although it attacked nothing: the Master of Hexes (A85)
  cast 126 Life Transfer and 135 Faintheartedness on it (`0x00A0 [60, 85, 25, 126]` seq 5643, `0x0042 [25,
  126, 13, 162, 11.0f]` seq 5665; 5702-5724); the Master of Interrupts (A145) shot it (`0x00A0 [50, 145, 25,
  409]` seq 6651, `0x00A4` 6653, `0x00A7` 6661, `0x00CF [25, 6]` 6662, `0x00A3 [16, 25, 145, -0.05714]`
  6664); the Master of Energy Denial (A111) cast 475, 66, 49, 42 and 39 (seq 6761, 7033-7159, with `0x00A3
  [52|55|61, ...]` and `0x00A0 [54, 25, 111, -1|-9]`); the Quickening Zephyr effect landed (`0x0042 [25,
  475, 7, 149, 43.0f]` seq 6916). The player did not die (no `0x0026 [25, 4]`).
- **NPC movement** (`0x002B` then `0x0029`, the speed multiplier 0.278 for a walk): the four Guards A45-A48
  patrol in pairs between (-7771, -229), (-7779, -514), (-7773, -83), (-7777, -648), (-7780, 518),
  (-7745, -1149), (-8174, 890), (-8063, -1497) (seq 1425-1569); Masters of Winds A52, A63, A76, A89, A90
  walk routes (seq 1427-4924); the Master of Healing A95 kites (5843-6082); the wolf A107 (33 moves) and the
  Masters of Interrupts, Spirits, Survival, Axes, Enchantment, Hammers move while fighting. Moves per agent
  are in A.8.
- **Unnamed periodic messages**: `0x008C [18-25, 21-27, 1]` 37 times (e.g. seq 1752, 2084); `0x00A1 [(7856,
  -1950), 53, 0, 769, 0, 0]` every 2.0 s from seq 6791 to 7524 at the Master of Energy Denial's spirit;
  `0x005D/0x005E` once (seq 1442-1443, channel 10); `0x00A5` speech bubbles from A142 (seq 6329).

### A.8 Every agent on the isle

Columns: `def or model` is the definition (type 1, from `0x0020` model word minus 0x20000000) or the gadget
or item model (types 2-4); `0x0057 files`, `prof`, `lvl` from the definition's `0x0056`/`0x0057`; `team` is
the `0x0020` FourCC ('nonc' and 'play' draw green, others red - Rurik, `rurik.md` section 3); `0x009B first
word` is the first u16 of the name string id; `0x006D` is [lead, offhand] item ids; `created / removed` count
the `0x0020` and `0x0021` for that agent; `moved` counts its `0x0029`/`0x0025`/`0x002A`/`0x002B`/`0x0028`/
`0x0027`. `when`: `load` = in the load burst (seq < 1400), `walk` = created as the player walked.

Basis of each name (all are matches by reasoning; none is a name read from the wire):

- **P** - the same definition id carries this name in Preforged's retail logger (`sources.md` section 4,
  `npc_definition_observed` and the placed names), and the position equals its snapshot's (most to the
  unit; Preforged's agent ids differ for some).
- **N** - definition 155 named by its `0x009B`: the agents sharing one string id are exactly the ones
  Preforged's snapshot names Adjacent (`d7f`), Nearby (`d83`), In the Area (`d80`), Adjacent to Foe (`d82`),
  Longbow (`d84`), Recurve (`d85`), Short Bow Target (`d86`) at the same positions. **N0** - def 155 with no
  `0x009B`: Preforged's "Practice Target" positions.
- **C** - a student: its own condition at creation (A.6) agrees with Preforged's name for its definition.
- **T** - a torch: the effect landed on the player within 0.5 s of hovering it, at 110-120 units (A.7).
- **G** - confirmed by the gadget test (C).
- **S** - the skills it used in this recording are on the wiki's list for that master (`wiki.md` 2.B), and
  where Rurik has the slot, its position agrees (`rurik.md` section 2).
- **U** - Rurik's slot reading (a reconstruction there) and the wiki's behaviour; nothing in this file
  confirms it.
- **H** - Razah: definition 4553's model file 161898 and model 275887 are hero 15's in the `0x0073` hero
  list of this load (seq 944: `[15, 20, 8, 0, 161898, 275887, ...]`), and the wiki lists Razah on the isle.
- **R** - a resurrection shrine: the four type-3 objects of model 34 stand 255-314 units from the four
  Masters of Resurrection, and "They stand alongside resurrection shrines" (`wiki.md` 2.A).
- **E** - by elimination among the wiki's list. **W** - weak: by location only. **-** - unknown.


| agent | first seq | when | type | def or model | 0x0057 files | prof | lvl | x, y | plane | team | 0x009B first word | 0x006D | other at create | created / removed | moved | match (basis) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 | 1088 | load | 3 | 3881 |  |  |  | -4456, -363 | 0 | 0 |  |  | 0x0111[54727,1,1] 0x010e[54727,3,3] | 2 / 1 | no | unknown map object (-) |
| 10 | 1091 | load | 3 | 3882 |  |  |  | -3808, 5977 | 0 | 0 |  |  | 0x0111[42127,1,1] 0x010e[42127,3,3] | 2 / 1 | no | unknown map object (-) |
| 11 | 1094 | load | 3 | 34 |  |  |  | -3106, 562 | 41 | 0 |  |  | 0x0111[37381,0,0] 0x010e[37381,9,3] | 3 / 2 | no | resurrection shrine (R) |
| 14 | 1097 | load | 3 | 34 |  |  |  | -6830, 4658 | 45 | 0 |  |  | 0x0111[47786,0,0] 0x010e[47786,9,3] | 2 / 1 | no | resurrection shrine (R) |
| 15 | 1101 | load | 2 | 75 |  |  |  | -1943, -1725 | 0 | 0 |  |  | 0x0107[75 , 156384 , 2 , 100 , c6e] 0x0115[15,0] | 3 / 3 | no | unknown gadget (-) |
| 16 | 1104 | load | 2 | 3651 |  |  |  | -6371, -2880 | 0 | 0 |  |  | 0x0107[3651 , 156384 , 2 , 100 , c9e] 0x0115[16,0] | 3 / 3 | no | unknown gadget (near the arrival point) (-) |
| 18 | 1106 | load | 3 | 3880 |  |  |  | -10132, 4502 | 0 | 0 |  |  | 0x0111[23639,0,0] 0x010e[23639,9,3] 0x010f[23639,7] | 2 / 2 | no | tower (map object of the Tower Flag Stand) (E) |
| 20 | 1110 | load | 3 | 3876 |  |  |  | -9350, 3544 | 65 | 0 |  |  | 0x0111[6059,0,0] 0x010e[6059,9,3] 0x010f[6059,7] | 3 / 2 | no | obelisk (map object) (G) |
| 22 | 1114 | load | 3 | 3875 |  |  |  | -9096, 5335 | 0 | 0 |  |  | 0x0111[55387,0,0] 0x010e[55387,11,3] | 3 / 2 | no | trebuchet (map object) (G) |
| 26 | 1156 | load | 2 | 9523 |  |  |  | -9346, -802 | 25 | 0 |  |  | 0x0107[9523 , 275564 , 4 , 150 , 8102 37b5 e9aa eb0a 5c0c] 0x0115[26,0] | 3 / 3 | no | unknown gadget (Zaishen Chest candidate) (W) |
| 27 | 1162 | load | 1 | 141 | 130095 | 1 | 20 | -7046, 1599 | 0 | nonc | d44 | 27,0,0 |  | 4 / 4 | no | Master of Area Effects (P) |
| 28 | 1168 | load | 1 | 142 | 155687 | 1 | 20 | -5832, 1761 | 0 | nonc | d50 | 28,3,4 |  | 4 / 4 | no | Master of Combat (P) |
| 29 | 1175 | load | 1 | 152 | 170342 | 4 | 20 | -5915, 2079 | 0 | mon1 |  | 29,5,0 |  | 4 / 4 | no | Suit of 60 Armor (P) |
| 30 | 1181 | load | 1 | 153 | 170342 | 4 | 20 | -5768, 1978 | 0 | mon1 |  | 30,7,0 |  | 4 / 4 | no | Suit of 80 Armor (P) |
| 31 | 1187 | load | 1 | 154 | 170342 | 4 | 20 | -5618, 1864 | 0 | mon1 |  | 31,9,0 |  | 6 / 6 | no | Suit of 100 Armor (P) |
| 32 | 1191 | load | 1 | 152 | 170342 | 4 | 20 | -5483, 1751 | 0 | mon1 |  | 32,11,0 |  | 6 / 6 | no | Suit of 60 Armor (P) |
| 33 | 1198 | load | 1 | 155 | 170342 | 4 | 20 | -7649, 1618 | 0 | mon1 | d7f | 33,41,0 |  | 4 / 4 | no | Adjacent (N) |
| 34 | 1203 | load | 1 | 155 | 170342 | 4 | 20 | -7428, 1703 | 0 | mon1 | d7f | 34,43,0 |  | 5 / 5 | no | Adjacent (N) |
| 35 | 1208 | load | 1 | 155 | 170342 | 4 | 20 | -7438, 1468 | 0 | play | d7f | 35,47,0 |  | 3 / 3 | no | Adjacent (N) |
| 36 | 1213 | load | 1 | 155 | 170342 | 4 | 20 | -7509, 1828 | 0 | mon1 | d83 | 36,49,0 |  | 5 / 5 | no | Nearby (N) |
| 37 | 1218 | load | 1 | 155 | 170342 | 4 | 20 | -7552, 1369 | 0 | mon1 | d83 | 37,51,0 |  | 2 / 2 | no | Nearby (N) |
| 38 | 1223 | load | 1 | 155 | 170342 | 4 | 20 | -7292, 1501 | 0 | play | d83 | 38,57,0 |  | 3 / 3 | no | Nearby (N) |
| 39 | 1228 | load | 1 | 155 | 170342 | 4 | 20 | -7732, 1555 | 0 | play | d83 | 39,59,0 |  | 3 / 3 | no | Nearby (N) |
| 40 | 1233 | load | 1 | 155 | 170342 | 4 | 20 | -7751, 1416 | 0 | mon1 | d80 | 40,63,0 |  | 2 / 2 | no | In the Area (N) |
| 41 | 1238 | load | 1 | 155 | 170342 | 4 | 20 | -7728, 1795 | 0 | mon1 | d80 | 41,65,0 |  | 5 / 5 | no | In the Area (N) |
| 42 | 1243 | load | 1 | 155 | 170342 | 4 | 20 | -7409, 1309 | 0 | play | d80 | 42,69,0 |  | 2 / 2 | no | In the Area (N) |
| 43 | 1248 | load | 1 | 155 | 170342 | 4 | 20 | -7211, 1697 | 0 | play | d80 | 43,71,0 |  | 5 / 5 | no | In the Area (N) |
| 44 | 1255 | load | 1 | 111 | 155687 | 3 | 20 | -8152, 515 | 0 | nonc | d3b | 44,104,0 | 0x009f[11,44,5] | 2 / 2 | no | The Guide (P) |
| 45 | 1264 | load | 1 | 103 | 158794 | 1 | 20 | -7732, -342 | 0 | nonc | d39 | 45,106,107 |  | 2 / 2 | yes (4) | Guard of the Isles (P) |
| 46 | 1270 | load | 1 | 103 | 158794 | 1 | 20 | -7727, -266 | 0 | nonc | d39 | 46,109,110 |  | 2 / 2 | yes (5) | Guard of the Isles (P) |
| 47 | 1276 | load | 1 | 103 | 158794 | 1 | 20 | -7734, -399 | 0 | nonc | d39 | 47,112,113 |  | 4 / 4 | yes (4) | Guard of the Isles (P) |
| 48 | 1282 | load | 1 | 103 | 158794 | 1 | 20 | -7752, -472 | 0 | nonc | d39 | 48,115,116 |  | 3 / 3 | yes (5) | Guard of the Isles (P) |
| 49 | 1290 | load | 1 | 108 | 158800 | 6 | 20 | -3245, -2231 | 0 | nonc | d37 | 49,118,0 |  | 3 / 3 | no | Master of Winds (P) |
| 50 | 1296 | load | 1 | 108 | 158800 | 6 | 20 | -6551, -2876 | 0 | nonc | d37 | 50,120,0 |  | 3 / 3 | no | Master of Winds (P) |
| 51 | 1302 | load | 1 | 108 | 158800 | 6 | 20 | -2020, -87 | 0 | nonc | d37 | 51,122,0 |  | 4 / 4 | no | Master of Winds (P) |
| 52 | 1308 | load | 1 | 108 | 158800 | 6 | 20 | -3359, 267 | 0 | nonc | d37 | 52,124,0 |  | 5 / 5 | yes (12) | Master of Winds (P) |
| 53 | 1316 | load | 1 | 150 | 130098 | 2 | 20 | -2852, 582 | 0 | nonc | d76 | 53,152,0 |  | 4 / 4 | no | Master of Resurrection (P) |
| 54 | 1321 | load | 1 | 111 | 155687 | 3 | 20 | -5745, -2839 | 0 | nonc | d87 | 54,160,0 |  | 3 / 3 | no | Master of Paths (W) |
| 55 | 1329 | load | 1 | 2001 | 142069 | 3 | 2 | -1499, -2419 | 40 | nonc | d92 | 55,0,0 |  | 3 / 3 | no | Canthan Ferry Captain (P) |
| 56 | 1337 | load | 1 | 4553 | 275887 | 8 | 20 | -7417, -2073 | 0 | nonc | 8101 | 56,0,0 | pre 0x009F[36,a,20] 0x00a2[44,56,1007192201] | 3 / 3 | no | Razah (H) |
| 57 | 1342 | load | 1 | 111 | 155687 | 3 | 20 | -7322, -1099 | 0 | nonc | 8103 | 57,192,0 |  | 3 / 3 | no | Zaishen weapon master (Martial) (P) |
| 58 | 1348 | load | 1 | 111 | 155687 | 3 | 20 | -7321, -978 | 0 | nonc | 8103 | 58,194,0 |  | 3 / 3 | no | Zaishen weapon master (Mesmeric) (P) |
| 59 | 1354 | load | 1 | 111 | 155687 | 3 | 20 | -7320, -853 | 0 | nonc | 8103 | 59,196,0 |  | 3 / 3 | no | Zaishen weapon master (Elemental) (P) |
| 60 | 1360 | load | 1 | 111 | 155687 | 3 | 20 | -7353, 96 | 0 | nonc | 8103 | 60,198,0 |  | 3 / 3 | no | Zaishen weapon master (Necromantic) (P) |
| 61 | 1366 | load | 1 | 111 | 155687 | 3 | 20 | -7352, 216 | 0 | nonc | 8103 | 61,200,0 |  | 3 / 3 | no | Zaishen weapon master (Divine) (P) |
| 62 | 1372 | load | 1 | 111 | 155687 | 3 | 20 | -7351, 332 | 0 | nonc | 8103 | 62,202,0 |  | 3 / 3 | no | Zaishen weapon master (Spirit) (P) |
| 63 | 1452 | walk | 1 | 108 | 158800 | 6 | 20 | -1100, -1592 | 0 | nonc | d37 | 63,140,0 |  | 5 / 5 | yes (5) | Master of Winds (P) |
| 66 | 1468 | walk | 1 | 155 | 170342 | 4 | 20 | -8271, 2267 | 0 | mon1 | d80 | 66,67,0 |  | 5 / 5 | no | In the Area (N) |
| 67 | 1477 | walk | 1 | 155 | 170342 | 4 | 20 | -8229, 2414 | 0 | mon1 | d7f | 67,45,0 |  | 5 / 5 | no | Adjacent (N) |
| 5 | 1484 | walk | 2 | 3655 |  |  |  | -4890, 2826 | 0 | 0 |  |  | 0x0107[3655 , 111902 , 2 , 100 , c5f 983b ee2a 1c97] 0x0115[5,0] | 6 / 6 | no | Torch of Hexes (T) |
| 6 | 1487 | walk | 2 | 13 |  |  |  | -4890, 2826 | 0 | 0 |  |  | 0x0107[13 , 28181 , 0 , 100 , ] 0x0115[6,0] | 6 / 6 | no | model-13 gadget paired with torch 5 (-) |
| 68 | 1497 | walk | 1 | 155 | 170342 | 4 | 20 | -7996, 2581 | 0 | mon1 | d83 | 68,53,0 |  | 4 / 4 | no | Nearby (N) |
| 1 | 1502 | walk | 2 | 4177 |  |  |  | -5033, 2970 | 0 | 0 |  |  | 0x0115[1,0] | 6 / 6 | no | unknown gadget at the Master of Magic (-) |
| 2 | 1505 | walk | 2 | 4178 |  |  |  | -5033, 2970 | 0 | 0 |  |  | 0x0115[2,0] | 6 / 6 | no | unknown gadget at the Master of Magic (-) |
| 69 | 1511 | walk | 1 | 145 | 158797 | 6 | 20 | -5033, 2970 | 0 | nonc | d67 | 69,18,0 | 0x009f[6,69,13] 0x009f[6,69,18] 0x00f1[69,128] 0x009f[6,69,1] 0x009f[6,69,9] 0x00f1[69,2176] | 6 / 6 | no | Master of Magic (P) |
| 70 | 1522 | walk | 1 | 155 | 170342 | 4 | 20 | -8224, 2562 | 0 | mon1 |  | 70,37,0 |  | 4 / 4 | no | Practice Target (N0) |
| 71 | 1527 | walk | 1 | 155 | 170342 | 4 | 20 | -8423, 2444 | 0 | mon1 | d83 | 71,55,0 |  | 5 / 5 | no | Nearby (N) |
| 72 | 1534 | walk | 1 | 155 | 170342 | 4 | 20 | -8181, 2610 | 0 | mon1 | d82 | 72,39,0 |  | 4 / 4 | no | Adjacent to Foe (N) |
| 3 | 1544 | walk | 2 | 3654 |  |  |  | -5176, 3108 | 0 | 0 |  |  | 0x0107[3654 , 111902 , 2 , 100 , c5e b281 9a59 795] 0x0115[3,0] | 5 / 5 | no | Torch of Enchanting (T) |
| 4 | 1546 | walk | 2 | 13 |  |  |  | -5176, 3108 | 0 | 0 |  |  | 0x0115[4,0] | 5 / 5 | no | model-13 gadget paired with torch 3 (-) |
| 88 | 1557 | walk | 1 | 155 | 170342 | 4 | 20 | -8229, 2865 | 0 | mon1 | d80 | 88,61,0 |  | 4 / 4 | no | In the Area (N) |
| 7 | 1563 | walk | 2 | 3656 |  |  |  | -4771, 3241 | 0 | 0 |  |  | 0x0107[3656 , 111902 , 2 , 100 , c60 d9f7 f0dc 5ace] 0x0115[7,0] | 6 / 6 | no | Torch of Hexes (degeneration) (E) |
| 8 | 1565 | walk | 2 | 13 |  |  |  | -4771, 3241 | 0 | 0 |  |  | 0x0115[8,0] | 6 / 6 | no | model-13 gadget paired with torch 7 (-) |
| 89 | 1574 | walk | 1 | 108 | 158800 | 6 | 20 | -2576, 2136 | 39 | nonc | d37 | 89,130,0 |  | 5 / 5 | yes (15) | Master of Winds (P) |
| 91 | 1597 | walk | 1 | 143 | 142017 | 6 | 20 | -10192, 1798 | 0 | nonc | d5b | 91,36,0 |  | 3 / 3 | no | Master of Conditions (P) |
| 92 | 1619 | walk | 1 | 161 | 130065 | 1 | 20 | -10830, 1173 | 0 | mon1 |  | 92,74,75 | 0x009f[6,92,26] 0x00f1[92,66] 0x00a2[44,92,3163064457] | 1 / 1 | no | Student of Disease (C) |
| 93 | 1631 | walk | 1 | 150 | 130098 | 2 | 20 | -6581, 4475 | 0 | nonc | d76 | 93,158,0 |  | 1 / 1 | no | Master of Resurrection (P) |
| 19 | 1640 | walk | 2 | 3877 |  |  |  | -9350, 3544 | 65 | 0 |  |  | 0x0107[3877 , 135899 , 2 , 100 , 20f0 9245 eb35 6e5f] 0x0115[19,0] | 3 / 3 | no | Obelisk Flag Stand (G) |
| 96 | 1647 | walk | 1 | 160 | 130098 | 3 | 20 | -10848, 1424 | 0 | mon1 |  | 96,77,0 | 0x009f[6,96,28] 0x00f1[96,2] | 1 / 1 | no | Student of Dazed (C) |
| 24 | 1658 | walk | 4 | 204 |  |  |  | -8800, 4178 | 0 | 0 |  |  |  | 4 / 4 | no | Flag (item 204 on the ground) (G) |
| 97 | 1664 | walk | 1 | 151 | 170339 | 2 | 20 | -8657, 4301 | 0 | nonc | d5f | 97,188,0 |  | 3 / 3 | no | Master of Items (P) |
| 99 | 1673 | walk | 1 | 163 | 116661 | 4 | 20 | -10855, 1680 | 0 | mon1 |  | 99,79,0 | 0x009f[6,99,29] 0x00f1[99,2] | 1 / 1 | no | Student of Weakness (C) |
| 102 | 1696 | walk | 1 | 104 | 158794 | 1 | 20 | -1360, 1607 | 0 | nonc | d94 | 102,165,166 |  | 5 / 4 | no | Guard of the Isles (P) |
| 103 | 1704 | walk | 4 | 203 |  |  |  | -8797.14, 4464.41 | 0 | 0 |  |  |  | 3 / 3 | no | Repair Kit (item 203 on the ground) (G) |
| 117 | 1713 | walk | 1 | 162 | 158806 | 4 | 20 | -10866, 1918 | 0 | play |  | 117,81,0 | 0x009f[6,117,27] 0x00f1[117,66] 0x00a2[44,117,3163064457] | 2 / 2 | no | Student of Poison (C) |
| 118 | 1724 | walk | 1 | 155 | 170342 | 4 | 20 | -2073, 3261 | 0 | mon1 | d7f | 118,99,0 |  | 8 / 7 | no | Adjacent (N) |
| 119 | 1735 | walk | 1 | 144 | 245393 | 6 | 20 | -2000, 3233 | 0 | mon1 | 8101 | 119,97,0 |  | 7 / 6 | no | Master of Damage (P) |
| 120 | 1744 | walk | 1 | 157 | 130065 | 1 | 20 | -10867, 2165 | 0 | mon1 |  | 120,83,84 | 0x009f[6,120,24] 0x00f1[120,2] | 3 / 3 | no | Student of Blind (C) |
| 121 | 1764 | walk | 1 | 155 | 170342 | 4 | 20 | -1954, 3315 | 0 | mon1 | d7f | 121,101,0 |  | 7 / 6 | no | Adjacent (N) |
| 12 | 1773 | walk | 3 | 34 |  |  |  | 1861, 6649 | 38 | 0 |  |  | 0x0111[16717,0,0] 0x010e[16717,9,3] | 4 / 3 | no | resurrection shrine (R) |
| 122 | 1792 | walk | 1 | 159 | 129922 | 2 | 20 | -10874, 2422 | 0 | play |  | 122,86,0 | 0x00f1[122,10] | 3 / 3 | yes (1) | Student of Crippled (C) |
| 21 | 1800 | walk | 2 | 3873 |  |  |  | -8725, 5075 | 0 | 0 |  |  | 0x0107[3873 , 28793 , 2 , 100 , 2128 d5b6 eebc 22c] 0x0115[21,1] | 3 / 3 | no | Lever (G) |
| 23 | 1804 | walk | 2 | 3928 |  |  |  | -9225, 4877 | 0 | 0 |  |  | 0x0115[23,0] | 3 / 3 | no | unknown gadget near the trebuchet (-) |
| 123 | 1811 | walk | 1 | 158 | 116718 | 3 | 20 | -10876, 2686 | 0 | play |  | 123,91,0 | 0x009f[6,123,25] 0x00f1[123,2] 0x00a2[44,123,3169775343] | 2 / 2 | no | Student of Burning (C) |
| 124 | 1831 | walk | 1 | 156 | 129922 | 4 | 20 | -10879, 2945 | 0 | play |  | 124,88,89 | 0x009f[6,124,23] 0x00f1[124,3] 0x00a2[44,124,3159149773] | 2 / 2 | no | Student of Bleeding (C) |
| 125 | 1853 | walk | 1 | 164 | 129922 | 4 | 20 | -10848, 3193 | 0 | play |  | 125,93,0 | 0x00f1[125,34] | 2 / 2 | no | Student of Deep Wounds (C) |
| 17 | 1862 | walk | 2 | 3879 |  |  |  | -10132, 4502 | 0 | 0 |  |  | 0x0107[3879 , 81284 , 2 , 100 , 20f1 a26b e63c 3731] 0x0115[17,0] | 3 / 3 | no | Tower Flag Stand (E) |
| 139 | 1871 | walk | 1 | 165 | 130065 | 1 | 20 | -10804, 3422 | 0 | mon1 |  | 139,95,96 | 0x009f[6,139,29] 0x00f1[139,2] | 2 / 2 | no | Student of Cracked Armor (C) |
| 143 | 1892 | walk | 1 | 147 | 130101 | 2 | 20 | -6288, 6551 | 0 | nonc | d48 | 143,20,0 |  | 3 / 3 | no | Master of Bows (P) |
| 156 | 1933 | walk | 1 | 149 | 116776 | 1 | 20 | -9089, 6314 | 0 | mon1 | d39 | 156,0,0 |  | 2 / 2 | no | Guard of the Isles (P) |
| 158 | 1955 | walk | 1 | 149 | 116776 | 1 | 20 | -8871, 6679 | 0 | mon1 | d39 | 158,0,0 |  | 3 / 3 | no | Guard of the Isles (P) |
| 159 | 2188 | walk | 1 | 148 | 158806 | 2 | 20 | -10951, 7649 | 50 | nonc | d6f | 159,14,0 |  | 2 / 2 | no | Master of Blocking (W) |
| 160 | 2479 | walk | 1 | 155 | 170342 | 4 | 20 | -7677, 7552 | 0 | mon1 |  | 160,23,0 |  | 2 / 2 | no | Practice Target (N0) |
| 161 | 2487 | walk | 1 | 155 | 170342 | 4 | 20 | -5171, 6867 | 0 | mon1 |  | 161,25,0 |  | 4 / 4 | no | Practice Target (N0) |
| 162 | 2497 | walk | 1 | 155 | 170342 | 4 | 20 | -6792, 7675 | 0 | mon1 | d86 | 162,31,0 |  | 2 / 2 | no | Short Bow Target (N) |
| 163 | 2511 | walk | 1 | 155 | 170342 | 4 | 20 | -7132, 7889 | 0 | mon1 | d85 | 163,29,0 |  | 2 / 2 | no | Recurve Target (N) |
| 164 | 2524 | walk | 1 | 155 | 170342 | 4 | 20 | -7319, 8007 | 0 | mon1 | d84 | 164,27,0 |  | 2 / 2 | no | Longbow Target (N) |
| 133 | 2550 | walk | 1 | 155 | 170342 | 4 | 20 | -5812, 8030 | 0 | mon1 |  | 133,33,0 |  | 3 / 3 | no | Practice Target (N0) |
| 101 | 2890 | walk | 1 | 155 | 170342 | 4 | 20 | -5104, 8303 | 0 | mon1 |  | 101,21,0 |  | 3 / 3 | no | Practice Target (N0) |
| 90 | 2916 | walk | 1 | 108 | 158800 | 6 | 20 | -3538, 6856 | 0 | nonc | d37 | 90,126,0 |  | 2 / 2 | yes (9) | Master of Winds (P) |
| 94 | 2935 | walk | 1 | 108 | 158800 | 6 | 20 | -3306, 6787 | 0 | nonc | d37 | 94,142,0 |  | 4 / 3 | no | Master of Winds (P) |
| 76 | 2947 | walk | 1 | 108 | 158800 | 6 | 20 | -3035, 6247 | 0 | nonc | d37 | 76,128,0 |  | 2 / 2 | yes (3) | Master of Winds (P) |
| 86 | 4396 | walk | 1 | 108 | 158800 | 6 | 20 | 415, 3741 | 0 | nonc | d37 | 86,150,0 |  | 3 / 2 | no | Master of Winds (P) |
| 95 | 4502 | walk | 1 | 134 | 130098 | 3 | 20 | 1, 662 | 61 | mon1 |  | 95,0,0 |  | 2 / 2 | yes (15) | Master of Healing (P) |
| 87 | 5312 | walk | 1 | 150 | 130098 | 2 | 20 | 1624, 6855 | 0 | nonc | d76 | 87,154,0 |  | 2 / 1 | no | Master of Resurrection (P) |
| 98 | 5358 | walk | 1 | 108 | 158800 | 6 | 20 | 2294, 6703 | 0 | nonc | d37 | 98,146,0 |  | 2 / 1 | no | Master of Winds (P) |
| 128 | 5392 | walk | 1 | 131 | 170324 | 3 | 20 | 1814, 9687 | 57 | mon1 |  | 128,0,0 |  | 2 / 1 | yes (9) | Master of Enchantment (W) |
| 85 | 5441 | walk | 1 | 135 | 116691 | 5 | 20 | 3548, 3921 | 59 | mon1 |  | 85,170,171 | 0x009f[48,85,10] 0x009f[21,85,21] | 4 / 3 | no | Master of Hexes (S) |
| 104 | 5509 | walk | 1 | 108 | 158800 | 6 | 20 | 3727, 1316 | 0 | nonc | d37 | 104,132,0 |  | 3 / 3 | no | Master of Winds (P) |
| 13 | 5524 | walk | 3 | 34 |  |  |  | 9298, -39 | 43 | 0 |  |  | 0x0111[56944,0,0] 0x010e[56944,9,3] | 2 / 2 | no | resurrection shrine (R) |
| 142 | 5552 | walk | 1 | 104 | 158794 | 1 | 20 | 890, -791 | 0 | nonc | d94 | 142,162,163 |  | 2 / 2 | no | Guard of the Isles (P) |
| 105 | 5589 | walk | 1 | 108 | 158800 | 6 | 20 | 5683, 5765 | 0 | nonc | d37 | 105,144,0 |  | 2 / 2 | no | Master of Winds (P) |
| 157 | 5619 | walk | 1 | 129 | 130095 | 6 | 20 | 6521, 1628 | 54 | mon1 |  | 157,176,0 | 0x009f[60,157,164] | 2 / 2 | no | Master of Lightning (S) |
| 106 | 5833 | walk | 1 | 138 | 184744 | 8 | 20 | 3049, -2902 | 58 | mon1 |  | 106,0,0 |  | 2 / 2 | yes (5) | Master of Spirits (P) |
| 65 | 6363 | walk | 1 | 108 | 158800 | 6 | 20 | 3901, -5286 | 0 | nonc | d37 | 65,134,0 |  | 1 / 1 | no | Master of Winds (P) |
| 145 | 6422 | walk | 1 | 136 | 129978 | 2 | 20 | 3363, -7008 | 62 | mon1 |  | 145,183,0 | 0x009f[60,145,1870] 0x009f[58,145,0] | 1 / 1 | yes (3) | Master of Interrupts (S) |
| 107 | 6432 | walk | 1 | 1387 | 129929 | 2 | 15 | 3363, -7008 | 62 | anim | efa | 107,0,0 | pre 0x009F[36,a,15] 0x009f[65,107,0] 0x002f[107,1836019249] | 1 / 1 | yes (33) | Elder Wolf (pet of the Master of Interrupts) (S) |
| 115 | 6484 | walk | 1 | 4274 | 185422 | 2 | 0 | 3049, -2902 | 58 | mon1 |  | 115,0,0 | pre 0x009F[36,a,13] 0x0026[115,9] | 1 / 1 | no | spirit of the Master of Spirits (U) |
| 108 | 6540 | walk | 1 | 4264 | 185352 | 2 | 0 | 3049, -2902 | 58 | mon1 |  | 108,551,0 | pre 0x009F[36,a,11] 0x0026[108,9] | 1 / 1 | no | spirit of the Master of Spirits (U) |
| 109 | 6712 | walk | 1 | 137 | 130101 | 2 | 20 | 9056, -4657 | 0 | mon1 |  | 109,185,0 |  | 1 / 1 | yes (6) | Master of Survival (U) |
| 111 | 6755 | walk | 1 | 132 | 116685 | 5 | 20 | 7856, -1950 | 53 | mon1 |  | 111,173,174 | 0x009f[60,111,475] | 1 / 1 | no | Master of Energy Denial (S) |
| 110 | 6779 | walk | 1 | 108 | 158800 | 6 | 20 | 9913, -3824 | 0 | nonc | d37 | 110,136,0 |  | 1 / 1 | no | Master of Winds (P) |
| 112 | 6798 | walk | 1 | 2937 |  | 2 | 0 | 7856, -1950 | 53 | mon1 |  | 112,0,0 | pre 0x009F[36,a,5] 0x0026[112,9] | 1 / 1 | no | Quickening Zephyr spirit (Master of Energy Denial) (S) |
| 77 | 6949 | walk | 1 | 108 | 158800 | 6 | 20 | 9937, -309 | 0 | nonc | d37 | 77,138,0 |  | 1 / 1 | no | Master of Winds (P) |
| 74 | 6962 | walk | 1 | 150 | 130098 | 2 | 20 | 9244, 268 | 0 | nonc | d76 | 74,156,0 |  | 1 / 1 | no | Master of Resurrection (P) |
| 75 | 7199 | walk | 1 | 108 | 158800 | 6 | 20 | 8746, 3379 | 0 | nonc | d37 | 75,148,0 |  | 1 / 1 | no | Master of Winds (P) |
| 73 | 7337 | walk | 1 | 133 | 116671 | 1 | 20 | 8673, 6179 | 55 | mon1 |  | 73,181,0 | 0x009f[60,73,290] | 1 / 1 | yes (4) | Master of Hammers (S) |
| 79 | 7589 | walk | 1 | 140 | 116681 | 1 | 20 | 5843, 8816 | 56 | mon1 |  | 79,178,180 |  | 1 / 1 | yes (17) | Master of Axes (E) |

Agents with no create in this file, although ids near them were used (64, 78, 80-84, 100, 113-114, 116,
126-127, 129-132, 134-138, 140-141, 144, 146-155): the player never came within range of them, so they are
not in it. The Master of Paths, Master of Blocking and Master of Enchantment are weak (W) matches, the Master of Survival and the two Spirits rest on Rurik (U),
and the Zaishen Chest is not identified.

### A.9 What it answers, and against this tree

**Checklist test 22 asks for** the map change, every agent with its create sequence, and whether agents are
created at the load or by range. Answers:

- The isle's server creates **map objects and gadgets before the player, NPCs after `0x018E`**, and only
  those within about 5,000 units (map objects about 10,000) of the player; everything else is created and
  removed by range as the player walks (A.3, A.5). The load holds 36 NPCs of the 102 met.
- An NPC create is `0x0056` (first use) `0x0057` (first use) `[0x009B]` `0x00F0` `0x0020` `[0x0161 +
  0x015A per item]` `0x006D`; `0x006D` is always sent (A.4).
- No NPC's maximum Health is sent at creation: the only `0x009F` kind 42 in the file are the player's own
  (seq 929 `[42, 25, 1]` and seq 1085 `[42, 25, 490]`). The player hit nothing, so the "first hit" side is not tested here.
- The masters engage a passing player (A.7). No R-number in the checklist for test 22 is refused; nothing
  was asked of the game.

**Against `docs/port/33-isle-of-the-nameless.md` and the evidence files:**

- *Confirms*: the NPC create order ("What the sources show", first bullet); the two gadget shapes (type 3
  + `0x0111` + `0x010E`; `0x0107` + type 2 + `0x0115`), now with a third (`0x0108` instead of `0x0107`) and
  a fourth kind of agent (type 4, an item on the ground) for the flag and the repair kit; that `0x006D` is
  always sent (one of the disagreements listed in the page; the retail answer is "always"); the Master of
  Winds casting 160 on a visitor; arrival at (-6036, -2519) plane 0 on file 165811 (seq 912); Rurik's
  condition-to-visual table (A.6); Preforged's definitions and names, and most positions to the unit.
- *Adds*: range streaming at 5,000 / 10,000 units, with re-creation without `0x0056`/`0x0057`/`0x0161`
  (A.4-A.5) - the page says nothing of range; map objects and gadgets come before the player and NPCs after
  `0x018E`; `0x0107` is once per gadget model; summoned spirits and a pet have their own create shape
  (`0x009A`, `0x009F 36`, `0x00F0 0x1000`, `0x0026 9`; `0x002F` team change); the students are created
  already wearing their condition (A.6); Razah is on the isle as definition 4553.
- *"What is not known"*: positions - this file gives the server's own create positions for 102 NPCs, which
  are spawn positions for every NPC that had not moved when first created (A.8, `moved` column; NPCs created
  while walking carry a velocity and destination, A.4, so their first create is not a spawn point for the
  patrollers). Health, armour, regeneration of targets and masters: not here. Students' circle reach and
  frequency: not here (test 24's file). Skill bars, aggro and leash: partly - six fighting masters used
  skills on the player who passed (A.7). Property 6 on the player: values 13 and 11 with Windborne Speed
  (seq 1406-1407), still not explained.
- *Contradicts*: nothing in the page. One correction to its wording: the page says the type of a gadget's
  `0x0020` is disputed; retail uses **both** type 2 (gadgets) and type 3 (map objects), for different
  things.

**Against this tree's code:**

- `game/src/Server/Packets/AgentPackets.rs:102-131` builds `0x0020` with h000b 5, h0027 0x41400000 (12.0)
  and zero motion fields - correct for the player (seq 1125: h000b 5, 12.0f), but NPCs are h000b **9**
  (dummies 9, speed 12), gadgets h000b **1** with h0027 10/20/30/64, map objects and items h000b **0** with
  h0027 0x34000000. A port of NPC creation needs these as parameters, cited to this file.
- No builder exists for `0x0056`, `0x0057`, `0x009B`, `0x006D`, `0x0107`, `0x0108`, `0x0111`, `0x010E`,
  `0x010F`, `0x0115`, `0x009A`, `0x002F` (grep of `game/src`, none); `docs/port/09-parity-audit.md:522`
  says "no NPC or gadget is spawned by this tree".
- No range streaming exists: the map load sends no agent but the player.
- The map's content: `config/flavors/Vanilla/World/maps/unplaced/280/spawns.json` holds the player's spawn
  only. The JSON block of A.11 is the input for its NPC file (owner's memory: "NPC data is map
  configuration").
- Audit rows: `0x0020` (line 163), `0x00F0` (201), `0x009F` (189), `0x00A2` (190), `0x0161` (216), `0x0029`/
  `0x0025`/`0x0028`/`0x002B` (166-169), `0x0022` (165), `0x0059` (176), `0x01A6` (231) are rows of the
  audit. **Opcodes in this file with no audit row:** 0x002E 0x002F 0x0041 0x0042 0x0044 0x004C 0x0050 0x0053
  0x0056 0x0057 0x006B 0x006D 0x0073 0x009A 0x009B 0x00A0 0x00A1 0x00A3 0x00A4 0x00A5 0x00A6 0x00BA 0x00DD
  0x00EB 0x00EC 0x010F 0x0118 0x0121 0x013A 0x0140 0x8012; and 0x0107, 0x010E, 0x0111, 0x0115 appear only in
  the prose of sequence rows (lines 49, 522, 525), not as rows.

### A.10 The first create sequence of every agent, raw

One line per agent, in the order first created. Each message is `seq opcode [fields]`; strings are the
u16 words of the string id; `0x0161` shows its first 11 fields. `rest` is the twelve fields after the team
in `0x0020`: five dwords, a vector, a vector, a word, a dword, a vector, a word.

```text
A9: 1088 0x0020 [9, 0xf29, type 3, h000b 0, (-4456, -363), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 0f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1089 0x0111 [54727, 1, 1]; 1090 0x010e [54727, 3, 3]
A10: 1091 0x0020 [10, 0xf2a, type 3, h000b 0, (-3808, 5977), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 0f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1092 0x0111 [42127, 1, 1]; 1093 0x010e [42127, 3, 3]
A11: 1094 0x0020 [11, 0x22, type 3, h000b 0, (-3106, 562), plane 41, dir (1.00,0.00), 1, speed 0, mul 1, h0027 0f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1095 0x0111 [37381, 0, 0]; 1096 0x010e [37381, 9, 3]
A14: 1097 0x0020 [14, 0x22, type 3, h000b 0, (-6830, 4658), plane 45, dir (1.00,0.00), 1, speed 0, mul 1, h0027 0f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1098 0x0111 [47786, 0, 0]; 1099 0x010e [47786, 9, 3]
A15: 1100 0x0107 [75, 156384, 2, 100, "c6e"]; 1101 0x0020 [15, 0x4b, type 2, h000b 1, (-1943, -1725), plane 0, dir (-0.93,-0.37), 1, speed 0, mul 1, h0027 20f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1102 0x0115 [15, 0]
A16: 1103 0x0107 [3651, 156384, 2, 100, "c9e"]; 1104 0x0020 [16, 0xe43, type 2, h000b 1, (-6371, -2880), plane 0, dir (-0.00,1.00), 1, speed 0, mul 1, h0027 20f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1105 0x0115 [16, 0]
A18: 1106 0x0020 [18, 0xf28, type 3, h000b 0, (-10132, 4502), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 0f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1107 0x0111 [23639, 0, 0]; 1108 0x010e [23639, 9, 3]; 1109 0x010f [23639, 7]
A20: 1110 0x0020 [20, 0xf24, type 3, h000b 0, (-9350, 3544), plane 65, dir (1.00,0.00), 1, speed 0, mul 1, h0027 0f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1111 0x0111 [6059, 0, 0]; 1112 0x010e [6059, 9, 3]; 1113 0x010f [6059, 7]
A22: 1114 0x0020 [22, 0xf23, type 3, h000b 0, (-9096, 5335), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 0f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1115 0x0111 [55387, 0, 0]; 1116 0x010e [55387, 11, 3]
A25: 1124 0x00f0 [25, 0]; 1125 0x0020 [25, 0x30000001, type 1, h000b 5, (-6036, -2519), plane 0, dir (0.14,0.99), 1, speed 288, mul 1, h0027 12f, team play, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]
A26: 1155 0x0107 [9523, 275564, 4, 150, "8102 37b5 e9aa eb0a 5c0c"]; 1156 0x0020 [26, 0x2533, type 2, h000b 1, (-9346, -802), plane 25, dir (0.72,0.69), 1, speed 0, mul 1, h0027 64f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1157 0x0115 [26, 0]
A27: 1158 0x0056 [141, 15490, 0, 1677721600, 0, 524, 1, 20, "be4 94ca d170 18f6"]; 1159 0x0057 [141, a32[130095]]; 1160 0x009b [27, "d44 cc20 8964 6f4c"]; 1161 0x00f0 [27, 0]; 1162 0x0020 [27, 0x2000008d, type 1, h000b 9, (-7046, 1599), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1163 0x006d [27, 0, 0]
A28: 1164 0x0056 [142, 155536, 0, 1677721600, 0, 524, 1, 20, "be6 ca5f f953 122e"]; 1165 0x0057 [142, a32[155687]]; 1166 0x009b [28, "d50 c2ed c115 6782"]; 1167 0x00f0 [28, 0]; 1168 0x0020 [28, 0x2000008e, type 1, h000b 9, (-5832, 1761), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1169 0x0161 [3, 9451, 27, 3, 0, 486, 1, 570425664, 34, 416, 1]; 1170 0x0161 [4, 14376, 24, 3, 0, 223, 1, 545260352, 35, 323, 1]; 1171 0x006d [28, 3, 4]
A29: 1172 0x0056 [152, 169534, 0, 1677721600, 0, 524, 4, 20, "bd8 a06e c195 4292"]; 1173 0x0057 [152, a32[170342]]; 1174 0x00f0 [29, 0]; 1175 0x0020 [29, 0x20000098, type 1, h000b 9, (-5915, 2079), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1176 0x0161 [5, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20144, 1]; 1177 0x006d [29, 5, 0]
A30: 1178 0x0056 [153, 169534, 0, 1677721600, 0, 524, 4, 20, "bd9 dfe5 e564 5bf4"]; 1179 0x0057 [153, a32[170342]]; 1180 0x00f0 [30, 0]; 1181 0x0020 [30, 0x20000099, type 1, h000b 9, (-5768, 1978), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1182 0x0161 [7, 111902, 27, 0, 0, 0, 0, 570425600, 0, 8413, 1]; 1183 0x006d [30, 7, 0]
A31: 1184 0x0056 [154, 169534, 0, 1677721600, 0, 524, 4, 20, "bd7 82cb d9e7 528"]; 1185 0x0057 [154, a32[170342]]; 1186 0x00f0 [31, 0]; 1187 0x0020 [31, 0x2000009a, type 1, h000b 9, (-5618, 1864), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1188 0x0161 [9, 111902, 27, 0, 0, 0, 0, 570425600, 0, 8414, 1]; 1189 0x006d [31, 9, 0]
A32: 1190 0x00f0 [32, 0]; 1191 0x0020 [32, 0x20000098, type 1, h000b 9, (-5483, 1751), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1192 0x0161 [11, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20144, 1]; 1193 0x006d [32, 11, 0]
A33: 1194 0x0056 [155, 169534, 0, 1677721600, 0, 524, 4, 20, "bda 8f1b cccf 7f30"]; 1195 0x0057 [155, a32[170342]]; 1196 0x009b [33, "d7f b5a9 dc00 3373"]; 1197 0x00f0 [33, 0]; 1198 0x0020 [33, 0x2000009b, type 1, h000b 9, (-7649, 1618), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1199 0x0161 [41, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1200 0x006d [33, 41, 0]
A34: 1201 0x009b [34, "d7f b5a9 dc00 3373"]; 1202 0x00f0 [34, 0]; 1203 0x0020 [34, 0x2000009b, type 1, h000b 9, (-7428, 1703), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1204 0x0161 [43, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1205 0x006d [34, 43, 0]
A35: 1206 0x009b [35, "d7f b5a9 dc00 3373"]; 1207 0x00f0 [35, 0]; 1208 0x0020 [35, 0x2000009b, type 1, h000b 9, (-7438, 1468), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team play, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1209 0x0161 [47, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1210 0x006d [35, 47, 0]
A36: 1211 0x009b [36, "d83 8fb5 fa35 771a"]; 1212 0x00f0 [36, 0]; 1213 0x0020 [36, 0x2000009b, type 1, h000b 9, (-7509, 1828), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1214 0x0161 [49, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1215 0x006d [36, 49, 0]
A37: 1216 0x009b [37, "d83 8fb5 fa35 771a"]; 1217 0x00f0 [37, 0]; 1218 0x0020 [37, 0x2000009b, type 1, h000b 9, (-7552, 1369), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1219 0x0161 [51, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1220 0x006d [37, 51, 0]
A38: 1221 0x009b [38, "d83 8fb5 fa35 771a"]; 1222 0x00f0 [38, 0]; 1223 0x0020 [38, 0x2000009b, type 1, h000b 9, (-7292, 1501), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team play, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1224 0x0161 [57, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1225 0x006d [38, 57, 0]
A39: 1226 0x009b [39, "d83 8fb5 fa35 771a"]; 1227 0x00f0 [39, 0]; 1228 0x0020 [39, 0x2000009b, type 1, h000b 9, (-7732, 1555), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team play, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1229 0x0161 [59, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1230 0x006d [39, 59, 0]
A40: 1231 0x009b [40, "d80 d7e3 96fb 5c39"]; 1232 0x00f0 [40, 0]; 1233 0x0020 [40, 0x2000009b, type 1, h000b 9, (-7751, 1416), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1234 0x0161 [63, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1235 0x006d [40, 63, 0]
A41: 1236 0x009b [41, "d80 d7e3 96fb 5c39"]; 1237 0x00f0 [41, 0]; 1238 0x0020 [41, 0x2000009b, type 1, h000b 9, (-7728, 1795), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1239 0x0161 [65, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1240 0x006d [41, 65, 0]
A42: 1241 0x009b [42, "d80 d7e3 96fb 5c39"]; 1242 0x00f0 [42, 0]; 1243 0x0020 [42, 0x2000009b, type 1, h000b 9, (-7409, 1309), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team play, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1244 0x0161 [69, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1245 0x006d [42, 69, 0]
A43: 1246 0x009b [43, "d80 d7e3 96fb 5c39"]; 1247 0x00f0 [43, 0]; 1248 0x0020 [43, 0x2000009b, type 1, h000b 9, (-7211, 1697), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team play, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1249 0x0161 [71, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1250 0x006d [43, 71, 0]
A44: 1251 0x0056 [111, 155536, 0, 1677721600, 0, 524, 3, 20, "bc4 dbad a6cd 6757"]; 1252 0x0057 [111, a32[155687]]; 1253 0x009b [44, "d3b 9f59 d6db 3d9"]; 1254 0x00f0 [44, 0]; 1255 0x0020 [44, 0x2000006f, type 1, h000b 9, (-8152, 515), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1256 0x0161 [104, 112081, 26, 0, 0, 483, 1, 572522816, 47, 382, 1]; 1257 0x015a [104, 3]; 1258 0x006d [44, 104, 0]; 1259 0x009f [11, 44, 5]
A45: 1260 0x0056 [103, 116228, 0, 1677721600, 0, 524, 1, 20, "bbd d354 eb27 401f"]; 1261 0x0057 [103, a32[158794]]; 1262 0x009b [45, "d39 cf3b ed6e 4ef1"]; 1263 0x00f0 [45, 0]; 1264 0x0020 [45, 0x20000067, type 1, h000b 9, (-7732, -342), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1265 0x0161 [106, 14396, 27, 6, 0, 486, 1, 570425664, 40, 396, 1]; 1266 0x0161 [107, 14374, 24, 3, 0, 223, 1, 536871232, 35, 331, 1]; 1267 0x006d [45, 106, 107]
A46: 1268 0x009b [46, "d39 cf3b ed6e 4ef1"]; 1269 0x00f0 [46, 0]; 1270 0x0020 [46, 0x20000067, type 1, h000b 9, (-7727, -266), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1271 0x0161 [109, 14396, 27, 6, 0, 486, 1, 570425664, 36, 396, 1]; 1272 0x0161 [110, 14374, 24, 3, 0, 223, 1, 536871232, 45, 345, 1]; 1273 0x006d [46, 109, 110]
A47: 1274 0x009b [47, "d39 cf3b ed6e 4ef1"]; 1275 0x00f0 [47, 0]; 1276 0x0020 [47, 0x20000067, type 1, h000b 9, (-7734, -399), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1277 0x0161 [112, 9549, 27, 3, 0, 486, 1, 570425664, 48, 419, 1]; 1278 0x0161 [113, 9528, 24, 3, 0, 228, 1, 536871232, 39, 328, 1]; 1279 0x006d [47, 112, 113]
A48: 1280 0x009b [48, "d39 cf3b ed6e 4ef1"]; 1281 0x00f0 [48, 0]; 1282 0x0020 [48, 0x20000067, type 1, h000b 9, (-7752, -472), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1283 0x0161 [115, 14403, 27, 3, 0, 486, 1, 570426176, 36, 397, 1]; 1284 0x0161 [116, 13222, 24, 7, 0, 223, 1, 536871232, 35, 338, 1]; 1285 0x006d [48, 115, 116]
A49: 1286 0x0056 [108, 16258, 0, 1677721600, 0, 524, 6, 20, "bcd b9bb c71a 3f1e"]; 1287 0x0057 [108, a32[158800]]; 1288 0x009b [49, "d37 fd69 bce0 266d"]; 1289 0x00f0 [49, 0]; 1290 0x0020 [49, 0x2000006c, type 1, h000b 9, (-3245, -2231), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1291 0x0161 [118, 175817, 26, 0, 0, 483, 1, 572522816, 40, 602, 1]; 1292 0x015a [118, 6]; 1293 0x006d [49, 118, 0]
A50: 1294 0x009b [50, "d37 fd69 bce0 266d"]; 1295 0x00f0 [50, 0]; 1296 0x0020 [50, 0x2000006c, type 1, h000b 9, (-6551, -2876), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1297 0x0161 [120, 123442, 26, 0, 0, 483, 1, 572522816, 44, 589, 1]; 1298 0x015a [120, 6]; 1299 0x006d [50, 120, 0]
A51: 1300 0x009b [51, "d37 fd69 bce0 266d"]; 1301 0x00f0 [51, 0]; 1302 0x0020 [51, 0x2000006c, type 1, h000b 9, (-2020, -87), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1303 0x0161 [122, 175827, 26, 0, 0, 483, 1, 572522816, 42, 614, 1]; 1304 0x015a [122, 6]; 1305 0x006d [51, 122, 0]
A52: 1306 0x009b [52, "d37 fd69 bce0 266d"]; 1307 0x00f0 [52, 0]; 1308 0x0020 [52, 0x2000006c, type 1, h000b 9, (-3359, 267), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1309 0x0161 [124, 175827, 26, 0, 0, 483, 1, 572522816, 32, 614, 1]; 1310 0x015a [124, 6]; 1311 0x006d [52, 124, 0]
A53: 1312 0x0056 [150, 16267, 0, 1677721600, 0, 524, 2, 20, "bee c27e eaed 4bf2"]; 1313 0x0057 [150, a32[130098]]; 1314 0x009b [53, "d76 b709 adfc 2b9d"]; 1315 0x00f0 [53, 0]; 1316 0x0020 [53, 0x20000096, type 1, h000b 9, (-2852, 582), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1317 0x0161 [152, 97352, 5, 4, 0, 454, 1, 572522816, 34, 138, 1]; 1318 0x006d [53, 152, 0]
A54: 1319 0x009b [54, "d87 c64d f6c5 ef9"]; 1320 0x00f0 [54, 0]; 1321 0x0020 [54, 0x2000006f, type 1, h000b 9, (-5745, -2839), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1322 0x0161 [160, 123446, 26, 0, 0, 483, 1, 582025536, 41, 386, 1]; 1323 0x015a [160, 3]; 1324 0x006d [54, 160, 0]
A55: 1325 0x0056 [2001, 116228, 0, 1677721600, 0, 524, 3, 2, "1133 9bc5 da3f 3fb8"]; 1326 0x0057 [2001, a32[142069]]; 1327 0x009b [55, "d92 ac7c fc74 2a19"]; 1328 0x00f0 [55, 0]; 1329 0x0020 [55, 0x200007d1, type 1, h000b 9, (-1499, -2419), plane 40, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1330 0x006d [55, 0, 0]
A56: 1331 0x0056 [4553, 161898, 0, 1677721600, 0, 524, 8, 20, "8101 3c59 8ed5 ff7c 349"]; 1332 0x0057 [4553, a32[275887]]; 1333 0x009b [56, "8101 38fa"]; 1334 0x009f [36, 56, 20]; 1335 0x00a6 [56, 8, 0]; 1336 0x00f0 [56, 0]; 1337 0x0020 [56, 0x200011c9, type 1, h000b 9, (-7417, -2073), plane 0, dir (0.93,-0.37), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1338 0x006d [56, 0, 0]; 1339 0x00a2 [44, 56, 1007192201]
A57: 1340 0x009b [57, "8103 b99 8a8a e371 37d1"]; 1341 0x00f0 [57, 0]; 1342 0x0020 [57, 0x2000006f, type 1, h000b 9, (-7322, -1099), plane 0, dir (-0.77,0.64), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1343 0x0161 [192, 112081, 26, 0, 0, 483, 1, 572522816, 34, 379, 1]; 1344 0x015a [192, 3]; 1345 0x006d [57, 192, 0]
A58: 1346 0x009b [58, "8103 b9b c740 de7f 4bd0"]; 1347 0x00f0 [58, 0]; 1348 0x0020 [58, 0x2000006f, type 1, h000b 9, (-7321, -978), plane 0, dir (0.98,0.21), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1349 0x0161 [194, 112081, 26, 0, 0, 483, 1, 572522816, 34, 383, 1]; 1350 0x015a [194, 3]; 1351 0x006d [58, 194, 0]
A59: 1352 0x009b [59, "8103 b9a c12e c9eb 4c57"]; 1353 0x00f0 [59, 0]; 1354 0x0020 [59, 0x2000006f, type 1, h000b 9, (-7320, -853), plane 0, dir (0.98,0.21), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1355 0x0161 [196, 123446, 26, 0, 0, 483, 1, 572522816, 42, 388, 1]; 1356 0x015a [196, 3]; 1357 0x006d [59, 196, 0]
A60: 1358 0x009b [60, "8103 b9c c3a5 ff69 2cee"]; 1359 0x00f0 [60, 0]; 1360 0x0020 [60, 0x2000006f, type 1, h000b 9, (-7353, 96), plane 0, dir (0.98,0.21), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1361 0x0161 [198, 112081, 26, 0, 0, 483, 1, 572522816, 48, 382, 1]; 1362 0x015a [198, 3]; 1363 0x006d [60, 198, 0]
A61: 1364 0x009b [61, "8103 b9d a3ba 9069 4c54"]; 1365 0x00f0 [61, 0]; 1366 0x0020 [61, 0x2000006f, type 1, h000b 9, (-7352, 216), plane 0, dir (0.98,0.21), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1367 0x0161 [200, 123446, 26, 0, 0, 483, 1, 581960000, 41, 388, 1]; 1368 0x015a [200, 3]; 1369 0x006d [61, 200, 0]
A62: 1370 0x009b [62, "8103 b9e e5de d223 3993"]; 1371 0x00f0 [62, 0]; 1372 0x0020 [62, 0x2000006f, type 1, h000b 9, (-7351, 332), plane 0, dir (0.98,0.21), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1373 0x0161 [202, 123446, 26, 0, 0, 483, 1, 572522816, 49, 384, 1]; 1374 0x015a [202, 3]; 1375 0x006d [62, 202, 0]
A63: 1449 0x009b [63, "d37 fd69 bce0 266d"]; 1450 0x00f0 [63, 0]; 1452 0x0020 [63, 0x2000006c, type 1, h000b 9, (-1100, -1592), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1453 0x0161 [140, 87301, 26, 0, 0, 483, 1, 580911424, 38, 607, 1]; 1454 0x015a [140, 6]; 1455 0x006d [63, 140, 0]
A66: 1465 0x009b [66, "d80 d7e3 96fb 5c39"]; 1466 0x00f0 [66, 0]; 1468 0x0020 [66, 0x2000009b, type 1, h000b 9, (-8271, 2267), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1469 0x0161 [67, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1470 0x006d [66, 67, 0]
A67: 1474 0x009b [67, "d7f b5a9 dc00 3373"]; 1475 0x00f0 [67, 0]; 1477 0x0020 [67, 0x2000009b, type 1, h000b 9, (-8229, 2414), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1478 0x0161 [45, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1479 0x006d [67, 45, 0]
A5: 1482 0x0107 [3655, 111902, 2, 100, "c5f 983b ee2a 1c97"]; 1484 0x0020 [5, 0xe47, type 2, h000b 1, (-4890, 2826), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 10f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1485 0x0115 [5, 0]
A6: 1486 0x0107 [13, 28181, 0, 100, ""]; 1487 0x0020 [6, 0xd, type 2, h000b 1, (-4890, 2826), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 10f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1488 0x0115 [6, 0]
A68: 1495 0x009b [68, "d83 8fb5 fa35 771a"]; 1496 0x00f0 [68, 0]; 1497 0x0020 [68, 0x2000009b, type 1, h000b 9, (-7996, 2581), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1498 0x0161 [53, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1499 0x006d [68, 53, 0]
A1: 1502 0x0020 [1, 0x1051, type 2, h000b 1, (-5033, 2970), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 10f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1503 0x0115 [1, 0]
A2: 1505 0x0020 [2, 0x1052, type 2, h000b 1, (-5033, 2970), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 10f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1506 0x0115 [2, 0]
A69: 1507 0x0056 [145, 16202, 0, 1677721600, 0, 524, 6, 20, "be9 c464 f3eb 40bf"]; 1508 0x0057 [145, a32[158797]]; 1509 0x009b [69, "d67 bf52 dec2 70f0"]; 1510 0x00f0 [69, 0]; 1511 0x0020 [69, 0x20000091, type 1, h000b 9, (-5033, 2970), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1512 0x0161 [18, 175812, 26, 0, 0, 483, 1, 572522816, 38, 557, 1]; 1513 0x015a [18, 6]; 1514 0x006d [69, 18, 0]; 1515 0x009f [6, 69, 13]; 1516 0x009f [6, 69, 18]; 1517 0x00f1 [69, 128]; 1518 0x009f [6, 69, 1]; 1519 0x009f [6, 69, 9]; 1520 0x00f1 [69, 2176]
A70: 1521 0x00f0 [70, 0]; 1522 0x0020 [70, 0x2000009b, type 1, h000b 9, (-8224, 2562), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1523 0x0161 [37, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1524 0x006d [70, 37, 0]
A71: 1525 0x009b [71, "d83 8fb5 fa35 771a"]; 1526 0x00f0 [71, 0]; 1527 0x0020 [71, 0x2000009b, type 1, h000b 9, (-8423, 2444), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1528 0x0161 [55, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1529 0x006d [71, 55, 0]
A72: 1531 0x009b [72, "d82 fdf3 95b0 4670"]; 1532 0x00f0 [72, 0]; 1534 0x0020 [72, 0x2000009b, type 1, h000b 9, (-8181, 2610), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1535 0x0161 [39, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1536 0x006d [72, 39, 0]
A3: 1542 0x0107 [3654, 111902, 2, 100, "c5e b281 9a59 795"]; 1544 0x0020 [3, 0xe46, type 2, h000b 1, (-5176, 3108), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 10f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1545 0x0115 [3, 0]
A4: 1546 0x0020 [4, 0xd, type 2, h000b 1, (-5176, 3108), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 10f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1547 0x0115 [4, 0]
A88: 1554 0x009b [88, "d80 d7e3 96fb 5c39"]; 1555 0x00f0 [88, 0]; 1557 0x0020 [88, 0x2000009b, type 1, h000b 9, (-8229, 2865), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1558 0x0161 [61, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1559 0x006d [88, 61, 0]
A7: 1561 0x0107 [3656, 111902, 2, 100, "c60 d9f7 f0dc 5ace"]; 1563 0x0020 [7, 0xe48, type 2, h000b 1, (-4771, 3241), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 10f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1564 0x0115 [7, 0]
A8: 1565 0x0020 [8, 0xd, type 2, h000b 1, (-4771, 3241), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 10f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1566 0x0115 [8, 0]
A89: 1571 0x009b [89, "d37 fd69 bce0 266d"]; 1572 0x00f0 [89, 0]; 1574 0x0020 [89, 0x2000006c, type 1, h000b 9, (-2576, 2136), plane 39, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1575 0x0161 [130, 175827, 26, 0, 0, 483, 1, 581960000, 45, 612, 1]; 1576 0x015a [130, 6]; 1577 0x006d [89, 130, 0]
A91: 1593 0x0056 [143, 116227, 0, 1677721600, 0, 524, 6, 20, "be7 8859 9ccc 2a22"]; 1594 0x0057 [143, a32[142017]]; 1595 0x009b [91, "d5b dea2 f7e5 409e"]; 1596 0x00f0 [91, 0]; 1597 0x0020 [91, 0x2000008f, type 1, h000b 9, (-10192, 1798), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1598 0x0161 [36, 175827, 26, 0, 0, 483, 1, 582025536, 45, 612, 1]; 1599 0x015a [36, 6]; 1600 0x006d [91, 36, 0]
A92: 1615 0x0056 [161, 116228, 0, 1677721600, 0, 524, 1, 20, "be0 8d50 d487 7295"]; 1616 0x0057 [161, a32[130065]]; 1617 0x00f0 [92, 0]; 1619 0x0020 [92, 0x200000a1, type 1, h000b 9, (-10830, 1173), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1620 0x0161 [74, 9494, 2, 6, 0, 452, 1, 570425664, 34, 110, 1]; 1621 0x0161 [75, 14374, 24, 3, 0, 223, 1, 536871232, 39, 345, 1]; 1622 0x006d [92, 74, 75]; 1623 0x009f [6, 92, 26]; 1624 0x00f1 [92, 66]; 1625 0x00a2 [44, 92, 3163064457]
A93: 1628 0x009b [93, "d76 b709 adfc 2b9d"]; 1629 0x00f0 [93, 0]; 1631 0x0020 [93, 0x20000096, type 1, h000b 9, (-6581, 4475), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1632 0x0161 [158, 9380, 5, 4, 0, 454, 1, 572522816, 32, 132, 1]; 1633 0x006d [93, 158, 0]
A19: 1638 0x0107 [3877, 135899, 2, 100, "20f0 9245 eb35 6e5f"]; 1640 0x0020 [19, 0xf25, type 2, h000b 1, (-9350, 3544), plane 65, dir (1.00,0.00), 1, speed 0, mul 1, h0027 20f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1641 0x0115 [19, 0]
A96: 1643 0x0056 [160, 16267, 0, 1677721600, 0, 524, 3, 20, "bdf fb0b f320 3739"]; 1644 0x0057 [160, a32[130098]]; 1645 0x00f0 [96, 0]; 1647 0x0020 [96, 0x200000a0, type 1, h000b 9, (-10848, 1424), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1648 0x0161 [77, 9454, 27, 3, 0, 486, 1, 570425664, 52, 418, 1]; 1649 0x006d [96, 77, 0]; 1650 0x009f [6, 96, 28]; 1651 0x00f1 [96, 2]
A24: 1658 0x0020 [24, 0xcc, type 4, h000b 0, (-8800, 4178), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 0f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]
A97: 1659 0x0056 [151, 116228, 0, 1677721600, 0, 524, 2, 20, "beb dc9b 8ccf 9b7"]; 1660 0x0057 [151, a32[170339]]; 1661 0x009b [97, "d5f fd6b d878 260b"]; 1662 0x00f0 [97, 0]; 1664 0x0020 [97, 0x20000097, type 1, h000b 9, (-8657, 4301), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1665 0x0161 [188, 108207, 27, 0, 0, 0, 0, 570425600, 0, 7778, 1]; 1666 0x006d [97, 188, 0]
A99: 1669 0x0056 [163, 141551, 0, 1677721600, 0, 524, 4, 20, "be2 9f4a cae8 687"]; 1670 0x0057 [163, a32[116661]]; 1671 0x00f0 [99, 0]; 1673 0x0020 [99, 0x200000a3, type 1, h000b 9, (-10855, 1680), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1674 0x0161 [79, 9513, 15, 6, 0, 456, 1, 572522816, 39, 214, 1]; 1675 0x006d [99, 79, 0]; 1676 0x009f [6, 99, 29]; 1677 0x00f1 [99, 2]
A102: 1691 0x0056 [104, 116228, 0, 1677721600, 0, 524, 1, 20, "bbe b31b d889 3138"]; 1692 0x0057 [104, a32[158794]]; 1693 0x009b [102, "d94 f4cc a651 571"]; 1694 0x00f0 [102, 0]; 1696 0x0020 [102, 0x20000068, type 1, h000b 9, (-1360, 1607), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1697 0x0161 [165, 9549, 27, 3, 0, 486, 1, 570425664, 37, 419, 1]; 1698 0x0161 [166, 14368, 24, 3, 0, 223, 1, 536871232, 39, 327, 1]; 1699 0x006d [102, 165, 166]
A103: 1704 0x0020 [103, 0xcb, type 4, h000b 0, (-8797.14, 4464.41), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 0f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]
A117: 1709 0x0056 [162, 16049, 0, 1677721600, 0, 524, 4, 20, "be1 ad77 9b5d 2068"]; 1710 0x0057 [162, a32[158806]]; 1711 0x00f0 [117, 0]; 1713 0x0020 [117, 0x200000a2, type 1, h000b 9, (-10866, 1918), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team play, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1714 0x0161 [81, 98840, 5, 4, 0, 454, 1, 572522816, 39, 144, 1]; 1715 0x006d [117, 81, 0]; 1716 0x009f [6, 117, 27]; 1717 0x00f1 [117, 66]; 1718 0x00a2 [44, 117, 3163064457]
A118: 1721 0x009b [118, "d7f b5a9 dc00 3373"]; 1722 0x00f0 [118, 0]; 1724 0x0020 [118, 0x2000009b, type 1, h000b 9, (-2073, 3261), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1725 0x0161 [99, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1726 0x006d [118, 99, 0]
A119: 1730 0x0056 [144, 243828, 0, 1677721600, 0, 524, 6, 20, "be8 93be f7a9 1e5a"]; 1731 0x0057 [144, a32[245393]]; 1732 0x009b [119, "8101 7c9 b3fa 9c14 5d72"]; 1733 0x00f0 [119, 0]; 1735 0x0020 [119, 0x20000090, type 1, h000b 9, (-2000, 3233), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1736 0x0161 [97, 112081, 26, 0, 0, 0, 0, 572522752, 0, 20143, 1]; 1737 0x006d [119, 97, 0]
A120: 1740 0x0056 [157, 116228, 0, 1677721600, 0, 524, 1, 20, "bdc f8b5 ce9b 6bfe"]; 1741 0x0057 [157, a32[130065]]; 1742 0x00f0 [120, 0]; 1744 0x0020 [120, 0x2000009d, type 1, h000b 9, (-10867, 2165), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1745 0x0161 [83, 9549, 27, 3, 0, 486, 1, 570425664, 33, 407, 1]; 1746 0x0161 [84, 13222, 24, 7, 0, 223, 1, 536871232, 46, 338, 1]; 1747 0x006d [120, 83, 84]; 1748 0x009f [6, 120, 24]; 1749 0x00f1 [120, 2]
A121: 1761 0x009b [121, "d7f b5a9 dc00 3373"]; 1762 0x00f0 [121, 0]; 1764 0x0020 [121, 0x2000009b, type 1, h000b 9, (-1954, 3315), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1765 0x0161 [101, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 1766 0x006d [121, 101, 0]
A12: 1773 0x0020 [12, 0x22, type 3, h000b 0, (1861, 6649), plane 38, dir (1.00,0.00), 1, speed 0, mul 1, h0027 0f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1774 0x0111 [16717, 0, 0]; 1775 0x010e [16717, 9, 3]
A122: 1788 0x0056 [159, 116225, 0, 1677721600, 0, 524, 2, 20, "bde bd93 f4d5 6a1a"]; 1789 0x0057 [159, a32[129922]]; 1790 0x00f0 [122, 0]; 1792 0x0020 [122, 0x2000009f, type 1, h000b 9, (-10874, 2422), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team play, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1793 0x0161 [86, 98835, 5, 4, 0, 454, 1, 581960000, 32, 134, 1]; 1794 0x006d [122, 86, 0]; 1795 0x00f1 [122, 10]
A21: 1798 0x0107 [3873, 28793, 2, 100, "2128 d5b6 eebc 22c"]; 1800 0x0020 [21, 0xf21, type 2, h000b 1, (-8725, 5075), plane 0, dir (-0.07,-1.00), 1, speed 0, mul 1, h0027 10f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1801 0x0115 [21, 1]
A23: 1804 0x0020 [23, 0xf58, type 2, h000b 1, (-9225, 4877), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 30f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1805 0x0115 [23, 0]
A123: 1807 0x0056 [158, 16267, 0, 1677721600, 0, 524, 3, 20, "bdd 9e2e 9fa5 2009"]; 1808 0x0057 [158, a32[116718]]; 1809 0x00f0 [123, 0]; 1811 0x0020 [123, 0x2000009e, type 1, h000b 9, (-10876, 2686), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team play, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1812 0x0161 [91, 123446, 26, 0, 0, 483, 1, 572522816, 34, 386, 1]; 1813 0x015a [91, 3]; 1814 0x006d [123, 91, 0]; 1815 0x009f [6, 123, 25]; 1816 0x00f1 [123, 2]; 1817 0x00a2 [44, 123, 3169775343]
A124: 1827 0x0056 [156, 116225, 0, 1677721600, 0, 524, 4, 20, "bdb daae cc97 511f"]; 1828 0x0057 [156, a32[129922]]; 1829 0x00f0 [124, 0]; 1831 0x0020 [124, 0x2000009c, type 1, h000b 9, (-10879, 2945), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team play, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1832 0x0161 [88, 94937, 22, 0, 0, 468, 1, 570425664, 32, 265, 1]; 1833 0x015a [88, 4]; 1834 0x0161 [89, 87278, 12, 0, 0, 178, 1, 536871744, 47, 161, 1]; 1835 0x015a [89, 4]; 1836 0x006d [124, 88, 89]; 1837 0x009f [6, 124, 23]; 1838 0x00f1 [124, 3]; 1839 0x00a2 [44, 124, 3159149773]
A125: 1849 0x0056 [164, 116225, 0, 1677721600, 0, 524, 4, 20, "be3 c7d0 fc63 393f"]; 1850 0x0057 [164, a32[129922]]; 1851 0x00f0 [125, 0]; 1853 0x0020 [125, 0x200000a4, type 1, h000b 9, (-10848, 3193), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team play, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1854 0x0161 [93, 112078, 26, 0, 0, 483, 1, 572522816, 41, 354, 1]; 1855 0x015a [93, 4]; 1856 0x006d [125, 93, 0]; 1857 0x00f1 [125, 34]
A17: 1860 0x0107 [3879, 81284, 2, 100, "20f1 a26b e63c 3731"]; 1862 0x0020 [17, 0xf27, type 2, h000b 1, (-10132, 4502), plane 0, dir (1.00,0.00), 1, speed 0, mul 1, h0027 20f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1863 0x0115 [17, 0]
A139: 1867 0x0056 [165, 116228, 0, 1677721600, 0, 524, 1, 20, "8103 73f 8210 ae49 48d5"]; 1868 0x0057 [165, a32[130065]]; 1869 0x00f0 [139, 0]; 1871 0x0020 [139, 0x200000a5, type 1, h000b 9, (-10804, 3422), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1872 0x0161 [95, 9549, 27, 3, 0, 486, 1, 570425664, 38, 419, 1]; 1873 0x0161 [96, 13222, 24, 7, 0, 223, 1, 536871232, 35, 338, 1]; 1874 0x006d [139, 95, 96]; 1875 0x009f [6, 139, 29]; 1876 0x00f1 [139, 2]
A143: 1887 0x0056 [147, 12818, 0, 1677721600, 0, 524, 2, 20, "be5 8d71 c5ae 1c6f"]; 1888 0x0057 [147, a32[130101]]; 1889 0x009b [143, "d48 9250 cc60 2a43"]; 1890 0x00f0 [143, 0]; 1892 0x0020 [143, 0x20000093, type 1, h000b 9, (-6288, 6551), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1893 0x0161 [20, 97341, 5, 4, 0, 455, 1, 572522816, 50, 136, 1]; 1894 0x006d [143, 20, 0]
A156: 1928 0x0056 [149, 116228, 0, 1677721600, 0, 524, 1, 20, "bed 8fe3 e663 2ef4"]; 1929 0x0057 [149, a32[116776]]; 1930 0x009b [156, "d39 cf3b ed6e 4ef1"]; 1931 0x00f0 [156, 0]; 1933 0x0020 [156, 0x20000095, type 1, h000b 9, (-9089, 6314), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1934 0x006d [156, 0, 0]
A158: 1953 0x009b [158, "d39 cf3b ed6e 4ef1"]; 1954 0x00f0 [158, 0]; 1955 0x0020 [158, 0x20000095, type 1, h000b 9, (-8871, 6679), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 1956 0x006d [158, 0, 0]
A159: 2184 0x0056 [148, 16049, 0, 1677721600, 0, 524, 2, 20, "bec a160 f684 1548"]; 2185 0x0057 [148, a32[158806]]; 2186 0x009b [159, "d6f dfca f5a5 43c1"]; 2187 0x00f0 [159, 0]; 2188 0x0020 [159, 0x20000094, type 1, h000b 9, (-10951, 7649), plane 50, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 2189 0x0161 [14, 98840, 5, 4, 0, 454, 1, 572522816, 48, 144, 1]; 2190 0x006d [159, 14, 0]
A160: 2477 0x00f0 [160, 0]; 2479 0x0020 [160, 0x2000009b, type 1, h000b 9, (-7677, 7552), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 2480 0x0161 [23, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 2481 0x006d [160, 23, 0]
A161: 2485 0x00f0 [161, 0]; 2487 0x0020 [161, 0x2000009b, type 1, h000b 9, (-5171, 6867), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 2488 0x0161 [25, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 2489 0x006d [161, 25, 0]
A162: 2494 0x009b [162, "d86 eaea af17 3173"]; 2495 0x00f0 [162, 0]; 2497 0x0020 [162, 0x2000009b, type 1, h000b 9, (-6792, 7675), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 2498 0x0161 [31, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 2499 0x006d [162, 31, 0]
A163: 2508 0x009b [163, "d85 a4df ac95 3211"]; 2509 0x00f0 [163, 0]; 2511 0x0020 [163, 0x2000009b, type 1, h000b 9, (-7132, 7889), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 2512 0x0161 [29, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 2513 0x006d [163, 29, 0]
A164: 2521 0x009b [164, "d84 d392 a3b2 5fa9"]; 2522 0x00f0 [164, 0]; 2524 0x0020 [164, 0x2000009b, type 1, h000b 9, (-7319, 8007), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 2525 0x0161 [27, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 2526 0x006d [164, 27, 0]
A133: 2548 0x00f0 [133, 0]; 2550 0x0020 [133, 0x2000009b, type 1, h000b 9, (-5812, 8030), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 2551 0x0161 [33, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 2552 0x006d [133, 33, 0]
A101: 2888 0x00f0 [101, 0]; 2890 0x0020 [101, 0x2000009b, type 1, h000b 9, (-5104, 8303), plane 0, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 2891 0x0161 [21, 111902, 1, 0, 0, 0, 0, 536871168, 0, 20145, 1]; 2892 0x006d [101, 21, 0]
A90: 2913 0x009b [90, "d37 fd69 bce0 266d"]; 2914 0x00f0 [90, 0]; 2916 0x0020 [90, 0x2000006c, type 1, h000b 9, (-3538, 6856), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 2917 0x0161 [126, 175827, 26, 0, 0, 483, 1, 572522816, 34, 612, 1]; 2918 0x015a [126, 6]; 2919 0x006d [90, 126, 0]
A94: 2932 0x009b [94, "d37 fd69 bce0 266d"]; 2933 0x00f0 [94, 0]; 2935 0x0020 [94, 0x2000006c, type 1, h000b 9, (-3306, 6787), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 2936 0x0161 [142, 175812, 26, 0, 0, 483, 1, 581960000, 34, 557, 1]; 2937 0x015a [142, 6]; 2938 0x006d [94, 142, 0]
A76: 2944 0x009b [76, "d37 fd69 bce0 266d"]; 2945 0x00f0 [76, 0]; 2947 0x0020 [76, 0x2000006c, type 1, h000b 9, (-3035, 6247), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 2948 0x0161 [128, 175822, 26, 0, 0, 483, 1, 582025536, 41, 611, 1]; 2949 0x015a [128, 6]; 2950 0x006d [76, 128, 0]
A86: 4394 0x009b [86, "d37 fd69 bce0 266d"]; 4395 0x00f0 [86, 0]; 4396 0x0020 [86, 0x2000006c, type 1, h000b 9, (415, 3741), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 4397 0x0161 [150, 175827, 26, 0, 0, 483, 1, 580911424, 40, 614, 1]; 4398 0x015a [150, 6]; 4399 0x006d [86, 150, 0]
A95: 4498 0x0056 [134, 16267, 0, 1677721600, 0, 524, 3, 20, "bd4 8e71 f6db bab"]; 4499 0x0057 [134, a32[130098]]; 4500 0x00f0 [95, 0]; 4502 0x0020 [95, 0x20000086, type 1, h000b 9, (1, 662), plane 61, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 4503 0x006d [95, 0, 0]
A87: 5309 0x009b [87, "d76 b709 adfc 2b9d"]; 5310 0x00f0 [87, 0]; 5312 0x0020 [87, 0x20000096, type 1, h000b 9, (1624, 6855), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 5313 0x0161 [154, 97341, 5, 4, 0, 455, 1, 572522816, 34, 136, 1]; 5314 0x006d [87, 154, 0]
A98: 5355 0x009b [98, "d37 fd69 bce0 266d"]; 5356 0x00f0 [98, 0]; 5358 0x0020 [98, 0x2000006c, type 1, h000b 9, (2294, 6703), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 5359 0x0161 [146, 175812, 26, 0, 0, 483, 1, 580911424, 37, 560, 1]; 5360 0x015a [146, 6]; 5361 0x006d [98, 146, 0]
A128: 5389 0x0056 [131, 116228, 0, 1677721600, 0, 524, 3, 20, "bd3 85f3 8c1b 5ea2"]; 5390 0x0057 [131, a32[170324]]; 5391 0x00f0 [128, 0]; 5392 0x0020 [128, 0x20000083, type 1, h000b 9, (1814, 9687), plane 57, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 5393 0x006d [128, 0, 0]
A85: 5437 0x0056 [135, 16377, 0, 1677721600, 0, 524, 5, 20, "bd1 fdc1 e5bb 5299"]; 5438 0x0057 [135, a32[116691]]; 5439 0x00f0 [85, 0]; 5441 0x0020 [85, 0x20000087, type 1, h000b 9, (3548, 3921), plane 59, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 5442 0x0161 [170, 93544, 22, 0, 0, 468, 1, 578814272, 32, 258, 1]; 5443 0x015a [170, 5]; 5444 0x0161 [171, 89528, 12, 0, 0, 180, 1, 536871744, 42, 157, 1]; 5445 0x015a [171, 5]; 5446 0x006d [85, 170, 171]; 5447 0x009f [48, 85, 10]; 5448 0x009f [21, 85, 21]
A104: 5506 0x009b [104, "d37 fd69 bce0 266d"]; 5507 0x00f0 [104, 0]; 5509 0x0020 [104, 0x2000006c, type 1, h000b 9, (3727, 1316), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 5510 0x0161 [132, 175817, 26, 0, 0, 483, 1, 572522816, 44, 605, 1]; 5511 0x015a [132, 6]; 5512 0x006d [104, 132, 0]
A13: 5524 0x0020 [13, 0x22, type 3, h000b 0, (9298, -39), plane 43, dir (1.00,0.00), 1, speed 0, mul 1, h0027 0f, team 0, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 5525 0x0111 [56944, 0, 0]; 5526 0x010e [56944, 9, 3]
A142: 5549 0x009b [142, "d94 f4cc a651 571"]; 5550 0x00f0 [142, 0]; 5552 0x0020 [142, 0x20000068, type 1, h000b 9, (890, -791), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 5553 0x0161 [162, 33296, 27, 6, 0, 486, 1, 570425664, 36, 406, 1]; 5554 0x0161 [163, 15449, 24, 3, 0, 228, 1, 536871232, 43, 330, 1]; 5555 0x006d [142, 162, 163]
A105: 5587 0x009b [105, "d37 fd69 bce0 266d"]; 5588 0x00f0 [105, 0]; 5589 0x0020 [105, 0x2000006c, type 1, h000b 9, (5683, 5765), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 5590 0x0161 [144, 175822, 26, 0, 0, 483, 1, 572522816, 35, 610, 1]; 5591 0x015a [144, 6]; 5592 0x006d [105, 144, 0]
A157: 5615 0x0056 [129, 15490, 0, 1677721600, 0, 524, 6, 20, "bcf 8fbe ae3e 4796"]; 5616 0x0057 [129, a32[130095]]; 5617 0x00f0 [157, 0]; 5619 0x0020 [157, 0x20000081, type 1, h000b 9, (6521, 1628), plane 54, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 5620 0x0161 [176, 175827, 26, 0, 0, 483, 1, 572522816, 38, 614, 1]; 5621 0x015a [176, 6]; 5622 0x006d [157, 176, 0]; 5623 0x009f [60, 157, 164]
A106: 5829 0x0056 [138, 116228, 0, 1677721600, 0, 524, 8, 20, "8101 f41 efcb e7ff 254e"]; 5830 0x0057 [138, a32[184744]]; 5831 0x00f0 [106, 0]; 5833 0x0020 [106, 0x2000008a, type 1, h000b 9, (3049, -2902), plane 58, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 5834 0x006d [106, 0, 0]
A65: 6360 0x009b [65, "d37 fd69 bce0 266d"]; 6361 0x00f0 [65, 0]; 6363 0x0020 [65, 0x2000006c, type 1, h000b 9, (3901, -5286), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 6364 0x0161 [134, 175812, 26, 0, 0, 483, 1, 572522816, 41, 557, 1]; 6365 0x015a [134, 6]; 6366 0x006d [65, 134, 0]
A145: 6418 0x0056 [136, 16049, 0, 1677721600, 0, 524, 2, 20, "bd2 cd02 e0d3 6c23"]; 6419 0x0057 [136, a32[129978]]; 6420 0x00f0 [145, 0]; 6422 0x0020 [145, 0x20000088, type 1, h000b 9, (3363, -7008), plane 62, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 6423 0x0161 [183, 9380, 5, 0, 0, 0, 0, 572522752, 0, 7763, 1]; 6424 0x006d [145, 183, 0]; 6425 0x009f [60, 145, 1870]; 6426 0x009f [58, 145, 0]
A107: 6427 0x0056 [1387, 128483, 0, 1677721600, 0, 13, 2, 15, "efa c4af 9cf6 43d2"]; 6428 0x0057 [1387, a32[129929]]; 6429 0x009b [107, "efa c4af 9cf6 43d2"]; 6430 0x009f [36, 107, 15]; 6431 0x00f0 [107, 0]; 6432 0x0020 [107, 0x2000056b, type 1, h000b 9, (3363, -7008), plane 62, dir (1.00,0.00), 1, speed 360, mul 1, h0027 12f, team anim, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 6433 0x006d [107, 0, 0]; 6434 0x009f [65, 107, 0]; 6435 0x002f [107, 1836019249]
A115: 6477 0x0056 [4274, 184548, 0, 1677721600, 0, 16388, 2, 0, "416d 8d84 c067 1f90"]; 6478 0x0057 [4274, a32[185422]]; 6480 0x009f [36, 115, 13]; 6482 0x00f0 [115, 4096]; 6484 0x0020 [115, 0x200010b2, type 1, h000b 9, (3049, -2902), plane 58, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 6485 0x006d [115, 0, 0]; 6486 0x0026 [115, 9]
A108: 6533 0x0056 [4264, 184446, 0, 1677721600, 0, 16388, 2, 0, "4163 8c20 fd77 39dc"]; 6534 0x0057 [4264, a32[185352]]; 6536 0x009f [36, 108, 11]; 6538 0x00f0 [108, 4096]; 6540 0x0020 [108, 0x200010a8, type 1, h000b 9, (3049, -2902), plane 58, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 6541 0x0161 [551, 111902, 28, 0, 0, 0, 0, 536871168, 0, 3584, 1]; 6542 0x006d [108, 551, 0]; 6543 0x0026 [108, 9]
A109: 6708 0x0056 [137, 12818, 0, 1677721600, 0, 524, 2, 20, "bce ea5e a733 49bd"]; 6709 0x0057 [137, a32[130101]]; 6710 0x00f0 [109, 0]; 6712 0x0020 [109, 0x20000089, type 1, h000b 9, (9056, -4657), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 6713 0x0161 [185, 9380, 5, 0, 0, 0, 0, 572522752, 0, 7765, 1]; 6714 0x006d [109, 185, 0]
A111: 6751 0x0056 [132, 116228, 0, 1677721600, 0, 524, 5, 20, "bd5 9ba4 b464 2118"]; 6752 0x0057 [132, a32[116685]]; 6753 0x00f0 [111, 0]; 6755 0x0020 [111, 0x20000084, type 1, h000b 9, (7856, -1950), plane 53, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 6756 0x0161 [173, 93541, 22, 0, 0, 468, 1, 578814272, 39, 254, 1]; 6757 0x015a [173, 5]; 6758 0x0161 [174, 89522, 12, 0, 0, 187, 1, 536871744, 32, 150, 1]; 6759 0x015a [174, 5]; 6760 0x006d [111, 173, 174]; 6761 0x009f [60, 111, 475]
A110: 6776 0x009b [110, "d37 fd69 bce0 266d"]; 6777 0x00f0 [110, 0]; 6779 0x0020 [110, 0x2000006c, type 1, h000b 9, (9913, -3824), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 6780 0x0161 [136, 175822, 26, 0, 0, 483, 1, 572522816, 38, 610, 1]; 6781 0x015a [136, 6]; 6782 0x006d [110, 136, 0]
A112: 6792 0x0056 [2937, 141876, 0, 1342177280, 0, 16384, 2, 0, "f98 84f2 c816 298e"]; 6794 0x009f [36, 112, 5]; 6796 0x00f0 [112, 4096]; 6798 0x0020 [112, 0x20000b79, type 1, h000b 9, (7856, -1950), plane 53, dir (1.00,0.00), 1, speed 12, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 6799 0x006d [112, 0, 0]; 6800 0x0026 [112, 9]
A77: 6946 0x009b [77, "d37 fd69 bce0 266d"]; 6947 0x00f0 [77, 0]; 6949 0x0020 [77, 0x2000006c, type 1, h000b 9, (9937, -309), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 6950 0x0161 [138, 175822, 26, 0, 0, 483, 1, 572522816, 32, 608, 1]; 6951 0x015a [138, 6]; 6952 0x006d [77, 138, 0]
A74: 6959 0x009b [74, "d76 b709 adfc 2b9d"]; 6960 0x00f0 [74, 0]; 6962 0x0020 [74, 0x20000096, type 1, h000b 9, (9244, 268), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 6963 0x0161 [156, 98840, 5, 4, 0, 454, 1, 581960000, 41, 144, 1]; 6964 0x006d [74, 156, 0]
A75: 7196 0x009b [75, "d37 fd69 bce0 266d"]; 7197 0x00f0 [75, 0]; 7199 0x0020 [75, 0x2000006c, type 1, h000b 9, (8746, 3379), plane 0, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team nonc, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 7200 0x0161 [148, 175827, 26, 0, 0, 483, 1, 572522816, 45, 615, 1]; 7201 0x015a [148, 6]; 7202 0x006d [75, 148, 0]
A73: 7333 0x0056 [133, 116228, 0, 1677721600, 0, 524, 1, 20, "bd0 d2fa d64a 52cb"]; 7334 0x0057 [133, a32[116671]]; 7335 0x00f0 [73, 0]; 7337 0x0020 [73, 0x20000085, type 1, h000b 9, (8673, 6179), plane 55, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 7338 0x0161 [181, 39765, 15, 0, 0, 0, 0, 572522752, 0, 7759, 1]; 7339 0x006d [73, 181, 0]; 7340 0x009f [60, 73, 290]
A79: 7585 0x0056 [140, 116228, 0, 1677721600, 0, 524, 1, 20, "bd6 c8d0 e0f2 43d4"]; 7586 0x0057 [140, a32[116681]]; 7587 0x00f0 [79, 0]; 7589 0x0020 [79, 0x2000008c, type 1, h000b 9, (5843, 8816), plane 56, dir (1.00,0.00), 1, speed 288, mul 1, h0027 12f, team mon1, rest 0 0 0 0 0 (0,0) (INF,INF) 0 0 (INF,INF) 0]; 7590 0x0161 [178, 63421, 2, 0, 0, 0, 0, 570425600, 0, 7767, 1]; 7591 0x0161 [180, 14366, 24, 3, 0, 223, 1, 545259840, 33, 326, 1]; 7592 0x006d [79, 178, 180]
```

### A.11 The agents as JSON (input for the map 280 NPC file)

Generated from the file by the tracker; `first_seq` is the first `0x0020`, `x`/`y`/`plane` its position, `level` from `0x0056` (`level_0x009F_36` where a `0x009F` kind 36 set it), `model_file`/`model_files` from `0x0056`/`0x0057`, `weapons_0x006D` [lead, offhand], `match`/`basis` as in A.8 (all by reasoning). For agents with `moved: true` the position is where it was first seen, not a spawn point.

```json
[
{"agent":9,"first_seq":1088,"created":"load","type":3,"h000b":0,"model":3881,"x":-4456,"y":-363,"plane":0,"team":null,"speed":0,"map_object":54727,"creates":2,"removes":1,"moved":false,"match":"unknown map object","basis":"-"},
{"agent":10,"first_seq":1091,"created":"load","type":3,"h000b":0,"model":3882,"x":-3808,"y":5977,"plane":0,"team":null,"speed":0,"map_object":42127,"creates":2,"removes":1,"moved":false,"match":"unknown map object","basis":"-"},
{"agent":11,"first_seq":1094,"created":"load","type":3,"h000b":0,"model":34,"x":-3106,"y":562,"plane":41,"team":null,"speed":0,"map_object":37381,"creates":3,"removes":2,"moved":false,"match":"resurrection shrine","basis":"R"},
{"agent":14,"first_seq":1097,"created":"load","type":3,"h000b":0,"model":34,"x":-6830,"y":4658,"plane":45,"team":null,"speed":0,"map_object":47786,"creates":2,"removes":1,"moved":false,"match":"resurrection shrine","basis":"R"},
{"agent":15,"first_seq":1101,"created":"load","type":2,"h000b":1,"model":75,"x":-1943,"y":-1725,"plane":0,"team":null,"speed":0,"x0107":"75 | 156384 | 2 | 100 | c6e","flags_0x0115":0,"creates":3,"removes":3,"moved":false,"match":"unknown gadget","basis":"-"},
{"agent":16,"first_seq":1104,"created":"load","type":2,"h000b":1,"model":3651,"x":-6371,"y":-2880,"plane":0,"team":null,"speed":0,"x0107":"3651 | 156384 | 2 | 100 | c9e","flags_0x0115":0,"creates":3,"removes":3,"moved":false,"match":"unknown gadget (near the arrival point)","basis":"-"},
{"agent":18,"first_seq":1106,"created":"load","type":3,"h000b":0,"model":3880,"x":-10132,"y":4502,"plane":0,"team":null,"speed":0,"map_object":23639,"creates":2,"removes":2,"moved":false,"match":"tower (map object of the Tower Flag Stand)","basis":"E"},
{"agent":20,"first_seq":1110,"created":"load","type":3,"h000b":0,"model":3876,"x":-9350,"y":3544,"plane":65,"team":null,"speed":0,"map_object":6059,"creates":3,"removes":2,"moved":false,"match":"obelisk (map object)","basis":"G"},
{"agent":22,"first_seq":1114,"created":"load","type":3,"h000b":0,"model":3875,"x":-9096,"y":5335,"plane":0,"team":null,"speed":0,"map_object":55387,"creates":3,"removes":2,"moved":false,"match":"trebuchet (map object)","basis":"G"},
{"agent":26,"first_seq":1156,"created":"load","type":2,"h000b":1,"model":9523,"x":-9346,"y":-802,"plane":25,"team":null,"speed":0,"x0107":"9523 | 275564 | 4 | 150 | 8102 37b5 e9aa eb0a 5c0c","flags_0x0115":0,"creates":3,"removes":3,"moved":false,"match":"unknown gadget (Zaishen Chest candidate)","basis":"W"},
{"agent":27,"first_seq":1162,"created":"load","type":1,"h000b":9,"definition":141,"model_file":15490,"model_files":[130095],"profession":1,"level":20,"x":-7046,"y":1599,"plane":0,"team":"nonc","speed":288,"name_string":"d44 cc20 8964 6f4c","weapons_0x006D":[0,0],"creates":4,"removes":4,"moved":false,"match":"Master of Area Effects","basis":"P"},
{"agent":28,"first_seq":1168,"created":"load","type":1,"h000b":9,"definition":142,"model_file":155536,"model_files":[155687],"profession":1,"level":20,"x":-5832,"y":1761,"plane":0,"team":"nonc","speed":288,"name_string":"d50 c2ed c115 6782","weapons_0x006D":[3,4],"creates":4,"removes":4,"moved":false,"match":"Master of Combat","basis":"P"},
{"agent":29,"first_seq":1175,"created":"load","type":1,"h000b":9,"definition":152,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-5915,"y":2079,"plane":0,"team":"mon1","speed":12,"weapons_0x006D":[5,0],"creates":4,"removes":4,"moved":false,"match":"Suit of 60 Armor","basis":"P"},
{"agent":30,"first_seq":1181,"created":"load","type":1,"h000b":9,"definition":153,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-5768,"y":1978,"plane":0,"team":"mon1","speed":12,"weapons_0x006D":[7,0],"creates":4,"removes":4,"moved":false,"match":"Suit of 80 Armor","basis":"P"},
{"agent":31,"first_seq":1187,"created":"load","type":1,"h000b":9,"definition":154,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-5618,"y":1864,"plane":0,"team":"mon1","speed":12,"weapons_0x006D":[9,0],"creates":6,"removes":6,"moved":false,"match":"Suit of 100 Armor","basis":"P"},
{"agent":32,"first_seq":1191,"created":"load","type":1,"h000b":9,"definition":152,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-5483,"y":1751,"plane":0,"team":"mon1","speed":12,"weapons_0x006D":[11,0],"creates":6,"removes":6,"moved":false,"match":"Suit of 60 Armor","basis":"P"},
{"agent":33,"first_seq":1198,"created":"load","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7649,"y":1618,"plane":0,"team":"mon1","speed":12,"name_string":"d7f b5a9 dc00 3373","weapons_0x006D":[41,0],"creates":4,"removes":4,"moved":false,"match":"Adjacent","basis":"N"},
{"agent":34,"first_seq":1203,"created":"load","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7428,"y":1703,"plane":0,"team":"mon1","speed":12,"name_string":"d7f b5a9 dc00 3373","weapons_0x006D":[43,0],"creates":5,"removes":5,"moved":false,"match":"Adjacent","basis":"N"},
{"agent":35,"first_seq":1208,"created":"load","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7438,"y":1468,"plane":0,"team":"play","speed":12,"name_string":"d7f b5a9 dc00 3373","weapons_0x006D":[47,0],"creates":3,"removes":3,"moved":false,"match":"Adjacent","basis":"N"},
{"agent":36,"first_seq":1213,"created":"load","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7509,"y":1828,"plane":0,"team":"mon1","speed":12,"name_string":"d83 8fb5 fa35 771a","weapons_0x006D":[49,0],"creates":5,"removes":5,"moved":false,"match":"Nearby","basis":"N"},
{"agent":37,"first_seq":1218,"created":"load","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7552,"y":1369,"plane":0,"team":"mon1","speed":12,"name_string":"d83 8fb5 fa35 771a","weapons_0x006D":[51,0],"creates":2,"removes":2,"moved":false,"match":"Nearby","basis":"N"},
{"agent":38,"first_seq":1223,"created":"load","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7292,"y":1501,"plane":0,"team":"play","speed":12,"name_string":"d83 8fb5 fa35 771a","weapons_0x006D":[57,0],"creates":3,"removes":3,"moved":false,"match":"Nearby","basis":"N"},
{"agent":39,"first_seq":1228,"created":"load","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7732,"y":1555,"plane":0,"team":"play","speed":12,"name_string":"d83 8fb5 fa35 771a","weapons_0x006D":[59,0],"creates":3,"removes":3,"moved":false,"match":"Nearby","basis":"N"},
{"agent":40,"first_seq":1233,"created":"load","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7751,"y":1416,"plane":0,"team":"mon1","speed":12,"name_string":"d80 d7e3 96fb 5c39","weapons_0x006D":[63,0],"creates":2,"removes":2,"moved":false,"match":"In the Area","basis":"N"},
{"agent":41,"first_seq":1238,"created":"load","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7728,"y":1795,"plane":0,"team":"mon1","speed":12,"name_string":"d80 d7e3 96fb 5c39","weapons_0x006D":[65,0],"creates":5,"removes":5,"moved":false,"match":"In the Area","basis":"N"},
{"agent":42,"first_seq":1243,"created":"load","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7409,"y":1309,"plane":0,"team":"play","speed":12,"name_string":"d80 d7e3 96fb 5c39","weapons_0x006D":[69,0],"creates":2,"removes":2,"moved":false,"match":"In the Area","basis":"N"},
{"agent":43,"first_seq":1248,"created":"load","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7211,"y":1697,"plane":0,"team":"play","speed":12,"name_string":"d80 d7e3 96fb 5c39","weapons_0x006D":[71,0],"creates":5,"removes":5,"moved":false,"match":"In the Area","basis":"N"},
{"agent":44,"first_seq":1255,"created":"load","type":1,"h000b":9,"definition":111,"model_file":155536,"model_files":[155687],"profession":3,"level":20,"x":-8152,"y":515,"plane":0,"team":"nonc","speed":288,"name_string":"d3b 9f59 d6db 3d9","weapons_0x006D":[104,0],"creates":2,"removes":2,"moved":false,"match":"The Guide","basis":"P"},
{"agent":45,"first_seq":1264,"created":"load","type":1,"h000b":9,"definition":103,"model_file":116228,"model_files":[158794],"profession":1,"level":20,"x":-7732,"y":-342,"plane":0,"team":"nonc","speed":288,"name_string":"d39 cf3b ed6e 4ef1","weapons_0x006D":[106,107],"creates":2,"removes":2,"moved":true,"match":"Guard of the Isles","basis":"P"},
{"agent":46,"first_seq":1270,"created":"load","type":1,"h000b":9,"definition":103,"model_file":116228,"model_files":[158794],"profession":1,"level":20,"x":-7727,"y":-266,"plane":0,"team":"nonc","speed":288,"name_string":"d39 cf3b ed6e 4ef1","weapons_0x006D":[109,110],"creates":2,"removes":2,"moved":true,"match":"Guard of the Isles","basis":"P"},
{"agent":47,"first_seq":1276,"created":"load","type":1,"h000b":9,"definition":103,"model_file":116228,"model_files":[158794],"profession":1,"level":20,"x":-7734,"y":-399,"plane":0,"team":"nonc","speed":288,"name_string":"d39 cf3b ed6e 4ef1","weapons_0x006D":[112,113],"creates":4,"removes":4,"moved":true,"match":"Guard of the Isles","basis":"P"},
{"agent":48,"first_seq":1282,"created":"load","type":1,"h000b":9,"definition":103,"model_file":116228,"model_files":[158794],"profession":1,"level":20,"x":-7752,"y":-472,"plane":0,"team":"nonc","speed":288,"name_string":"d39 cf3b ed6e 4ef1","weapons_0x006D":[115,116],"creates":3,"removes":3,"moved":true,"match":"Guard of the Isles","basis":"P"},
{"agent":49,"first_seq":1290,"created":"load","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":-3245,"y":-2231,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[118,0],"creates":3,"removes":3,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":50,"first_seq":1296,"created":"load","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":-6551,"y":-2876,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[120,0],"creates":3,"removes":3,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":51,"first_seq":1302,"created":"load","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":-2020,"y":-87,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[122,0],"creates":4,"removes":4,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":52,"first_seq":1308,"created":"load","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":-3359,"y":267,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[124,0],"creates":5,"removes":5,"moved":true,"match":"Master of Winds","basis":"P"},
{"agent":53,"first_seq":1316,"created":"load","type":1,"h000b":9,"definition":150,"model_file":16267,"model_files":[130098],"profession":2,"level":20,"x":-2852,"y":582,"plane":0,"team":"nonc","speed":288,"name_string":"d76 b709 adfc 2b9d","weapons_0x006D":[152,0],"creates":4,"removes":4,"moved":false,"match":"Master of Resurrection","basis":"P"},
{"agent":54,"first_seq":1321,"created":"load","type":1,"h000b":9,"definition":111,"model_file":155536,"model_files":[155687],"profession":3,"level":20,"x":-5745,"y":-2839,"plane":0,"team":"nonc","speed":288,"name_string":"d87 c64d f6c5 ef9","weapons_0x006D":[160,0],"creates":3,"removes":3,"moved":false,"match":"Master of Paths","basis":"W"},
{"agent":55,"first_seq":1329,"created":"load","type":1,"h000b":9,"definition":2001,"model_file":116228,"model_files":[142069],"profession":3,"level":2,"x":-1499,"y":-2419,"plane":40,"team":"nonc","speed":288,"name_string":"d92 ac7c fc74 2a19","weapons_0x006D":[0,0],"creates":3,"removes":3,"moved":false,"match":"Canthan Ferry Captain","basis":"P"},
{"agent":56,"first_seq":1337,"created":"load","type":1,"h000b":9,"definition":4553,"model_file":161898,"model_files":[275887],"profession":8,"level":20,"level_0x009F_36":20,"x":-7417,"y":-2073,"plane":0,"team":"nonc","speed":288,"name_string":"8101 38fa","weapons_0x006D":[0,0],"creates":3,"removes":3,"moved":false,"match":"Razah","basis":"H"},
{"agent":57,"first_seq":1342,"created":"load","type":1,"h000b":9,"definition":111,"model_file":155536,"model_files":[155687],"profession":3,"level":20,"x":-7322,"y":-1099,"plane":0,"team":"nonc","speed":288,"name_string":"8103 b99 8a8a e371 37d1","weapons_0x006D":[192,0],"creates":3,"removes":3,"moved":false,"match":"Zaishen weapon master (Martial)","basis":"P"},
{"agent":58,"first_seq":1348,"created":"load","type":1,"h000b":9,"definition":111,"model_file":155536,"model_files":[155687],"profession":3,"level":20,"x":-7321,"y":-978,"plane":0,"team":"nonc","speed":288,"name_string":"8103 b9b c740 de7f 4bd0","weapons_0x006D":[194,0],"creates":3,"removes":3,"moved":false,"match":"Zaishen weapon master (Mesmeric)","basis":"P"},
{"agent":59,"first_seq":1354,"created":"load","type":1,"h000b":9,"definition":111,"model_file":155536,"model_files":[155687],"profession":3,"level":20,"x":-7320,"y":-853,"plane":0,"team":"nonc","speed":288,"name_string":"8103 b9a c12e c9eb 4c57","weapons_0x006D":[196,0],"creates":3,"removes":3,"moved":false,"match":"Zaishen weapon master (Elemental)","basis":"P"},
{"agent":60,"first_seq":1360,"created":"load","type":1,"h000b":9,"definition":111,"model_file":155536,"model_files":[155687],"profession":3,"level":20,"x":-7353,"y":96,"plane":0,"team":"nonc","speed":288,"name_string":"8103 b9c c3a5 ff69 2cee","weapons_0x006D":[198,0],"creates":3,"removes":3,"moved":false,"match":"Zaishen weapon master (Necromantic)","basis":"P"},
{"agent":61,"first_seq":1366,"created":"load","type":1,"h000b":9,"definition":111,"model_file":155536,"model_files":[155687],"profession":3,"level":20,"x":-7352,"y":216,"plane":0,"team":"nonc","speed":288,"name_string":"8103 b9d a3ba 9069 4c54","weapons_0x006D":[200,0],"creates":3,"removes":3,"moved":false,"match":"Zaishen weapon master (Divine)","basis":"P"},
{"agent":62,"first_seq":1372,"created":"load","type":1,"h000b":9,"definition":111,"model_file":155536,"model_files":[155687],"profession":3,"level":20,"x":-7351,"y":332,"plane":0,"team":"nonc","speed":288,"name_string":"8103 b9e e5de d223 3993","weapons_0x006D":[202,0],"creates":3,"removes":3,"moved":false,"match":"Zaishen weapon master (Spirit)","basis":"P"},
{"agent":63,"first_seq":1452,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":-1100,"y":-1592,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[140,0],"creates":5,"removes":5,"moved":true,"match":"Master of Winds","basis":"P"},
{"agent":66,"first_seq":1468,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-8271,"y":2267,"plane":0,"team":"mon1","speed":12,"name_string":"d80 d7e3 96fb 5c39","weapons_0x006D":[67,0],"creates":5,"removes":5,"moved":false,"match":"In the Area","basis":"N"},
{"agent":67,"first_seq":1477,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-8229,"y":2414,"plane":0,"team":"mon1","speed":12,"name_string":"d7f b5a9 dc00 3373","weapons_0x006D":[45,0],"creates":5,"removes":5,"moved":false,"match":"Adjacent","basis":"N"},
{"agent":5,"first_seq":1484,"created":"walk","type":2,"h000b":1,"model":3655,"x":-4890,"y":2826,"plane":0,"team":null,"speed":0,"x0107":"3655 | 111902 | 2 | 100 | c5f 983b ee2a 1c97","flags_0x0115":0,"creates":6,"removes":6,"moved":false,"match":"Torch of Hexes","basis":"T"},
{"agent":6,"first_seq":1487,"created":"walk","type":2,"h000b":1,"model":13,"x":-4890,"y":2826,"plane":0,"team":null,"speed":0,"x0107":"13 | 28181 | 0 | 100 | ","flags_0x0115":0,"creates":6,"removes":6,"moved":false,"match":"model-13 gadget paired with torch 5","basis":"-"},
{"agent":68,"first_seq":1497,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7996,"y":2581,"plane":0,"team":"mon1","speed":12,"name_string":"d83 8fb5 fa35 771a","weapons_0x006D":[53,0],"creates":4,"removes":4,"moved":false,"match":"Nearby","basis":"N"},
{"agent":1,"first_seq":1502,"created":"walk","type":2,"h000b":1,"model":4177,"x":-5033,"y":2970,"plane":0,"team":null,"speed":0,"flags_0x0115":0,"creates":6,"removes":6,"moved":false,"match":"unknown gadget at the Master of Magic","basis":"-"},
{"agent":2,"first_seq":1505,"created":"walk","type":2,"h000b":1,"model":4178,"x":-5033,"y":2970,"plane":0,"team":null,"speed":0,"flags_0x0115":0,"creates":6,"removes":6,"moved":false,"match":"unknown gadget at the Master of Magic","basis":"-"},
{"agent":69,"first_seq":1511,"created":"walk","type":1,"h000b":9,"definition":145,"model_file":16202,"model_files":[158797],"profession":6,"level":20,"x":-5033,"y":2970,"plane":0,"team":"nonc","speed":288,"name_string":"d67 bf52 dec2 70f0","weapons_0x006D":[18,0],"creates":6,"removes":6,"moved":false,"match":"Master of Magic","basis":"P"},
{"agent":70,"first_seq":1522,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-8224,"y":2562,"plane":0,"team":"mon1","speed":12,"weapons_0x006D":[37,0],"creates":4,"removes":4,"moved":false,"match":"Practice Target","basis":"N0"},
{"agent":71,"first_seq":1527,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-8423,"y":2444,"plane":0,"team":"mon1","speed":12,"name_string":"d83 8fb5 fa35 771a","weapons_0x006D":[55,0],"creates":5,"removes":5,"moved":false,"match":"Nearby","basis":"N"},
{"agent":72,"first_seq":1534,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-8181,"y":2610,"plane":0,"team":"mon1","speed":12,"name_string":"d82 fdf3 95b0 4670","weapons_0x006D":[39,0],"creates":4,"removes":4,"moved":false,"match":"Adjacent to Foe","basis":"N"},
{"agent":3,"first_seq":1544,"created":"walk","type":2,"h000b":1,"model":3654,"x":-5176,"y":3108,"plane":0,"team":null,"speed":0,"x0107":"3654 | 111902 | 2 | 100 | c5e b281 9a59 795","flags_0x0115":0,"creates":5,"removes":5,"moved":false,"match":"Torch of Enchanting","basis":"T"},
{"agent":4,"first_seq":1546,"created":"walk","type":2,"h000b":1,"model":13,"x":-5176,"y":3108,"plane":0,"team":null,"speed":0,"flags_0x0115":0,"creates":5,"removes":5,"moved":false,"match":"model-13 gadget paired with torch 3","basis":"-"},
{"agent":88,"first_seq":1557,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-8229,"y":2865,"plane":0,"team":"mon1","speed":12,"name_string":"d80 d7e3 96fb 5c39","weapons_0x006D":[61,0],"creates":4,"removes":4,"moved":false,"match":"In the Area","basis":"N"},
{"agent":7,"first_seq":1563,"created":"walk","type":2,"h000b":1,"model":3656,"x":-4771,"y":3241,"plane":0,"team":null,"speed":0,"x0107":"3656 | 111902 | 2 | 100 | c60 d9f7 f0dc 5ace","flags_0x0115":0,"creates":6,"removes":6,"moved":false,"match":"Torch of Hexes (degeneration)","basis":"E"},
{"agent":8,"first_seq":1565,"created":"walk","type":2,"h000b":1,"model":13,"x":-4771,"y":3241,"plane":0,"team":null,"speed":0,"flags_0x0115":0,"creates":6,"removes":6,"moved":false,"match":"model-13 gadget paired with torch 7","basis":"-"},
{"agent":89,"first_seq":1574,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":-2576,"y":2136,"plane":39,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[130,0],"creates":5,"removes":5,"moved":true,"match":"Master of Winds","basis":"P"},
{"agent":91,"first_seq":1597,"created":"walk","type":1,"h000b":9,"definition":143,"model_file":116227,"model_files":[142017],"profession":6,"level":20,"x":-10192,"y":1798,"plane":0,"team":"nonc","speed":288,"name_string":"d5b dea2 f7e5 409e","weapons_0x006D":[36,0],"creates":3,"removes":3,"moved":false,"match":"Master of Conditions","basis":"P"},
{"agent":92,"first_seq":1619,"created":"walk","type":1,"h000b":9,"definition":161,"model_file":116228,"model_files":[130065],"profession":1,"level":20,"x":-10830,"y":1173,"plane":0,"team":"mon1","speed":288,"weapons_0x006D":[74,75],"creates":1,"removes":1,"moved":false,"match":"Student of Disease","basis":"C"},
{"agent":93,"first_seq":1631,"created":"walk","type":1,"h000b":9,"definition":150,"model_file":16267,"model_files":[130098],"profession":2,"level":20,"x":-6581,"y":4475,"plane":0,"team":"nonc","speed":288,"name_string":"d76 b709 adfc 2b9d","weapons_0x006D":[158,0],"creates":1,"removes":1,"moved":false,"match":"Master of Resurrection","basis":"P"},
{"agent":19,"first_seq":1640,"created":"walk","type":2,"h000b":1,"model":3877,"x":-9350,"y":3544,"plane":65,"team":null,"speed":0,"x0107":"3877 | 135899 | 2 | 100 | 20f0 9245 eb35 6e5f","flags_0x0115":0,"creates":3,"removes":3,"moved":false,"match":"Obelisk Flag Stand","basis":"G"},
{"agent":96,"first_seq":1647,"created":"walk","type":1,"h000b":9,"definition":160,"model_file":16267,"model_files":[130098],"profession":3,"level":20,"x":-10848,"y":1424,"plane":0,"team":"mon1","speed":288,"weapons_0x006D":[77,0],"creates":1,"removes":1,"moved":false,"match":"Student of Dazed","basis":"C"},
{"agent":24,"first_seq":1658,"created":"walk","type":4,"h000b":0,"model":204,"x":-8800,"y":4178,"plane":0,"team":null,"speed":0,"creates":4,"removes":4,"moved":false,"match":"Flag (item 204 on the ground)","basis":"G"},
{"agent":97,"first_seq":1664,"created":"walk","type":1,"h000b":9,"definition":151,"model_file":116228,"model_files":[170339],"profession":2,"level":20,"x":-8657,"y":4301,"plane":0,"team":"nonc","speed":288,"name_string":"d5f fd6b d878 260b","weapons_0x006D":[188,0],"creates":3,"removes":3,"moved":false,"match":"Master of Items","basis":"P"},
{"agent":99,"first_seq":1673,"created":"walk","type":1,"h000b":9,"definition":163,"model_file":141551,"model_files":[116661],"profession":4,"level":20,"x":-10855,"y":1680,"plane":0,"team":"mon1","speed":288,"weapons_0x006D":[79,0],"creates":1,"removes":1,"moved":false,"match":"Student of Weakness","basis":"C"},
{"agent":102,"first_seq":1696,"created":"walk","type":1,"h000b":9,"definition":104,"model_file":116228,"model_files":[158794],"profession":1,"level":20,"x":-1360,"y":1607,"plane":0,"team":"nonc","speed":288,"name_string":"d94 f4cc a651 571","weapons_0x006D":[165,166],"creates":5,"removes":4,"moved":false,"match":"Guard of the Isles","basis":"P"},
{"agent":103,"first_seq":1704,"created":"walk","type":4,"h000b":0,"model":203,"x":-8797.14,"y":4464.41,"plane":0,"team":null,"speed":0,"creates":3,"removes":3,"moved":false,"match":"Repair Kit (item 203 on the ground)","basis":"G"},
{"agent":117,"first_seq":1713,"created":"walk","type":1,"h000b":9,"definition":162,"model_file":16049,"model_files":[158806],"profession":4,"level":20,"x":-10866,"y":1918,"plane":0,"team":"play","speed":288,"weapons_0x006D":[81,0],"creates":2,"removes":2,"moved":false,"match":"Student of Poison","basis":"C"},
{"agent":118,"first_seq":1724,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-2073,"y":3261,"plane":0,"team":"mon1","speed":12,"name_string":"d7f b5a9 dc00 3373","weapons_0x006D":[99,0],"creates":8,"removes":7,"moved":false,"match":"Adjacent","basis":"N"},
{"agent":119,"first_seq":1735,"created":"walk","type":1,"h000b":9,"definition":144,"model_file":243828,"model_files":[245393],"profession":6,"level":20,"x":-2000,"y":3233,"plane":0,"team":"mon1","speed":288,"name_string":"8101 7c9 b3fa 9c14 5d72","weapons_0x006D":[97,0],"creates":7,"removes":6,"moved":false,"match":"Master of Damage","basis":"P"},
{"agent":120,"first_seq":1744,"created":"walk","type":1,"h000b":9,"definition":157,"model_file":116228,"model_files":[130065],"profession":1,"level":20,"x":-10867,"y":2165,"plane":0,"team":"mon1","speed":288,"weapons_0x006D":[83,84],"creates":3,"removes":3,"moved":false,"match":"Student of Blind","basis":"C"},
{"agent":121,"first_seq":1764,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-1954,"y":3315,"plane":0,"team":"mon1","speed":12,"name_string":"d7f b5a9 dc00 3373","weapons_0x006D":[101,0],"creates":7,"removes":6,"moved":false,"match":"Adjacent","basis":"N"},
{"agent":12,"first_seq":1773,"created":"walk","type":3,"h000b":0,"model":34,"x":1861,"y":6649,"plane":38,"team":null,"speed":0,"map_object":16717,"creates":4,"removes":3,"moved":false,"match":"resurrection shrine","basis":"R"},
{"agent":122,"first_seq":1792,"created":"walk","type":1,"h000b":9,"definition":159,"model_file":116225,"model_files":[129922],"profession":2,"level":20,"x":-10874,"y":2422,"plane":0,"team":"play","speed":288,"weapons_0x006D":[86,0],"creates":3,"removes":3,"moved":true,"match":"Student of Crippled","basis":"C"},
{"agent":21,"first_seq":1800,"created":"walk","type":2,"h000b":1,"model":3873,"x":-8725,"y":5075,"plane":0,"team":null,"speed":0,"x0107":"3873 | 28793 | 2 | 100 | 2128 d5b6 eebc 22c","flags_0x0115":1,"creates":3,"removes":3,"moved":false,"match":"Lever","basis":"G"},
{"agent":23,"first_seq":1804,"created":"walk","type":2,"h000b":1,"model":3928,"x":-9225,"y":4877,"plane":0,"team":null,"speed":0,"flags_0x0115":0,"creates":3,"removes":3,"moved":false,"match":"unknown gadget near the trebuchet","basis":"-"},
{"agent":123,"first_seq":1811,"created":"walk","type":1,"h000b":9,"definition":158,"model_file":16267,"model_files":[116718],"profession":3,"level":20,"x":-10876,"y":2686,"plane":0,"team":"play","speed":288,"weapons_0x006D":[91,0],"creates":2,"removes":2,"moved":false,"match":"Student of Burning","basis":"C"},
{"agent":124,"first_seq":1831,"created":"walk","type":1,"h000b":9,"definition":156,"model_file":116225,"model_files":[129922],"profession":4,"level":20,"x":-10879,"y":2945,"plane":0,"team":"play","speed":288,"weapons_0x006D":[88,89],"creates":2,"removes":2,"moved":false,"match":"Student of Bleeding","basis":"C"},
{"agent":125,"first_seq":1853,"created":"walk","type":1,"h000b":9,"definition":164,"model_file":116225,"model_files":[129922],"profession":4,"level":20,"x":-10848,"y":3193,"plane":0,"team":"play","speed":288,"weapons_0x006D":[93,0],"creates":2,"removes":2,"moved":false,"match":"Student of Deep Wounds","basis":"C"},
{"agent":17,"first_seq":1862,"created":"walk","type":2,"h000b":1,"model":3879,"x":-10132,"y":4502,"plane":0,"team":null,"speed":0,"x0107":"3879 | 81284 | 2 | 100 | 20f1 a26b e63c 3731","flags_0x0115":0,"creates":3,"removes":3,"moved":false,"match":"Tower Flag Stand","basis":"E"},
{"agent":139,"first_seq":1871,"created":"walk","type":1,"h000b":9,"definition":165,"model_file":116228,"model_files":[130065],"profession":1,"level":20,"x":-10804,"y":3422,"plane":0,"team":"mon1","speed":288,"weapons_0x006D":[95,96],"creates":2,"removes":2,"moved":false,"match":"Student of Cracked Armor","basis":"C"},
{"agent":143,"first_seq":1892,"created":"walk","type":1,"h000b":9,"definition":147,"model_file":12818,"model_files":[130101],"profession":2,"level":20,"x":-6288,"y":6551,"plane":0,"team":"nonc","speed":288,"name_string":"d48 9250 cc60 2a43","weapons_0x006D":[20,0],"creates":3,"removes":3,"moved":false,"match":"Master of Bows","basis":"P"},
{"agent":156,"first_seq":1933,"created":"walk","type":1,"h000b":9,"definition":149,"model_file":116228,"model_files":[116776],"profession":1,"level":20,"x":-9089,"y":6314,"plane":0,"team":"mon1","speed":288,"name_string":"d39 cf3b ed6e 4ef1","weapons_0x006D":[0,0],"creates":2,"removes":2,"moved":false,"match":"Guard of the Isles","basis":"P"},
{"agent":158,"first_seq":1955,"created":"walk","type":1,"h000b":9,"definition":149,"model_file":116228,"model_files":[116776],"profession":1,"level":20,"x":-8871,"y":6679,"plane":0,"team":"mon1","speed":288,"name_string":"d39 cf3b ed6e 4ef1","weapons_0x006D":[0,0],"creates":3,"removes":3,"moved":false,"match":"Guard of the Isles","basis":"P"},
{"agent":159,"first_seq":2188,"created":"walk","type":1,"h000b":9,"definition":148,"model_file":16049,"model_files":[158806],"profession":2,"level":20,"x":-10951,"y":7649,"plane":50,"team":"nonc","speed":288,"name_string":"d6f dfca f5a5 43c1","weapons_0x006D":[14,0],"creates":2,"removes":2,"moved":false,"match":"Master of Blocking","basis":"W"},
{"agent":160,"first_seq":2479,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7677,"y":7552,"plane":0,"team":"mon1","speed":12,"weapons_0x006D":[23,0],"creates":2,"removes":2,"moved":false,"match":"Practice Target","basis":"N0"},
{"agent":161,"first_seq":2487,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-5171,"y":6867,"plane":0,"team":"mon1","speed":12,"weapons_0x006D":[25,0],"creates":4,"removes":4,"moved":false,"match":"Practice Target","basis":"N0"},
{"agent":162,"first_seq":2497,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-6792,"y":7675,"plane":0,"team":"mon1","speed":12,"name_string":"d86 eaea af17 3173","weapons_0x006D":[31,0],"creates":2,"removes":2,"moved":false,"match":"Short Bow Target","basis":"N"},
{"agent":163,"first_seq":2511,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7132,"y":7889,"plane":0,"team":"mon1","speed":12,"name_string":"d85 a4df ac95 3211","weapons_0x006D":[29,0],"creates":2,"removes":2,"moved":false,"match":"Recurve Target","basis":"N"},
{"agent":164,"first_seq":2524,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-7319,"y":8007,"plane":0,"team":"mon1","speed":12,"name_string":"d84 d392 a3b2 5fa9","weapons_0x006D":[27,0],"creates":2,"removes":2,"moved":false,"match":"Longbow Target","basis":"N"},
{"agent":133,"first_seq":2550,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-5812,"y":8030,"plane":0,"team":"mon1","speed":12,"weapons_0x006D":[33,0],"creates":3,"removes":3,"moved":false,"match":"Practice Target","basis":"N0"},
{"agent":101,"first_seq":2890,"created":"walk","type":1,"h000b":9,"definition":155,"model_file":169534,"model_files":[170342],"profession":4,"level":20,"x":-5104,"y":8303,"plane":0,"team":"mon1","speed":12,"weapons_0x006D":[21,0],"creates":3,"removes":3,"moved":false,"match":"Practice Target","basis":"N0"},
{"agent":90,"first_seq":2916,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":-3538,"y":6856,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[126,0],"creates":2,"removes":2,"moved":true,"match":"Master of Winds","basis":"P"},
{"agent":94,"first_seq":2935,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":-3306,"y":6787,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[142,0],"creates":4,"removes":3,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":76,"first_seq":2947,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":-3035,"y":6247,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[128,0],"creates":2,"removes":2,"moved":true,"match":"Master of Winds","basis":"P"},
{"agent":86,"first_seq":4396,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":415,"y":3741,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[150,0],"creates":3,"removes":2,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":95,"first_seq":4502,"created":"walk","type":1,"h000b":9,"definition":134,"model_file":16267,"model_files":[130098],"profession":3,"level":20,"x":1,"y":662,"plane":61,"team":"mon1","speed":288,"weapons_0x006D":[0,0],"creates":2,"removes":2,"moved":true,"match":"Master of Healing","basis":"P"},
{"agent":87,"first_seq":5312,"created":"walk","type":1,"h000b":9,"definition":150,"model_file":16267,"model_files":[130098],"profession":2,"level":20,"x":1624,"y":6855,"plane":0,"team":"nonc","speed":288,"name_string":"d76 b709 adfc 2b9d","weapons_0x006D":[154,0],"creates":2,"removes":1,"moved":false,"match":"Master of Resurrection","basis":"P"},
{"agent":98,"first_seq":5358,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":2294,"y":6703,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[146,0],"creates":2,"removes":1,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":128,"first_seq":5392,"created":"walk","type":1,"h000b":9,"definition":131,"model_file":116228,"model_files":[170324],"profession":3,"level":20,"x":1814,"y":9687,"plane":57,"team":"mon1","speed":288,"weapons_0x006D":[0,0],"creates":2,"removes":1,"moved":true,"match":"Master of Enchantment","basis":"W"},
{"agent":85,"first_seq":5441,"created":"walk","type":1,"h000b":9,"definition":135,"model_file":16377,"model_files":[116691],"profession":5,"level":20,"x":3548,"y":3921,"plane":59,"team":"mon1","speed":288,"weapons_0x006D":[170,171],"creates":4,"removes":3,"moved":false,"match":"Master of Hexes","basis":"S"},
{"agent":104,"first_seq":5509,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":3727,"y":1316,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[132,0],"creates":3,"removes":3,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":13,"first_seq":5524,"created":"walk","type":3,"h000b":0,"model":34,"x":9298,"y":-39,"plane":43,"team":null,"speed":0,"map_object":56944,"creates":2,"removes":2,"moved":false,"match":"resurrection shrine","basis":"R"},
{"agent":142,"first_seq":5552,"created":"walk","type":1,"h000b":9,"definition":104,"model_file":116228,"model_files":[158794],"profession":1,"level":20,"x":890,"y":-791,"plane":0,"team":"nonc","speed":288,"name_string":"d94 f4cc a651 571","weapons_0x006D":[162,163],"creates":2,"removes":2,"moved":false,"match":"Guard of the Isles","basis":"P"},
{"agent":105,"first_seq":5589,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":5683,"y":5765,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[144,0],"creates":2,"removes":2,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":157,"first_seq":5619,"created":"walk","type":1,"h000b":9,"definition":129,"model_file":15490,"model_files":[130095],"profession":6,"level":20,"x":6521,"y":1628,"plane":54,"team":"mon1","speed":288,"weapons_0x006D":[176,0],"creates":2,"removes":2,"moved":false,"match":"Master of Lightning","basis":"S"},
{"agent":106,"first_seq":5833,"created":"walk","type":1,"h000b":9,"definition":138,"model_file":116228,"model_files":[184744],"profession":8,"level":20,"x":3049,"y":-2902,"plane":58,"team":"mon1","speed":288,"weapons_0x006D":[0,0],"creates":2,"removes":2,"moved":true,"match":"Master of Spirits","basis":"P"},
{"agent":65,"first_seq":6363,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":3901,"y":-5286,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[134,0],"creates":1,"removes":1,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":145,"first_seq":6422,"created":"walk","type":1,"h000b":9,"definition":136,"model_file":16049,"model_files":[129978],"profession":2,"level":20,"x":3363,"y":-7008,"plane":62,"team":"mon1","speed":288,"weapons_0x006D":[183,0],"creates":1,"removes":1,"moved":true,"match":"Master of Interrupts","basis":"S"},
{"agent":107,"first_seq":6432,"created":"walk","type":1,"h000b":9,"definition":1387,"model_file":128483,"model_files":[129929],"profession":2,"level":15,"level_0x009F_36":15,"x":3363,"y":-7008,"plane":62,"team":"anim","speed":360,"name_string":"efa c4af 9cf6 43d2","weapons_0x006D":[0,0],"creates":1,"removes":1,"moved":true,"match":"Elder Wolf (pet of the Master of Interrupts)","basis":"S"},
{"agent":115,"first_seq":6484,"created":"walk","type":1,"h000b":9,"definition":4274,"model_file":184548,"model_files":[185422],"profession":2,"level":0,"level_0x009F_36":13,"x":3049,"y":-2902,"plane":58,"team":"mon1","speed":12,"weapons_0x006D":[0,0],"creates":1,"removes":1,"moved":false,"match":"spirit of the Master of Spirits","basis":"U"},
{"agent":108,"first_seq":6540,"created":"walk","type":1,"h000b":9,"definition":4264,"model_file":184446,"model_files":[185352],"profession":2,"level":0,"level_0x009F_36":11,"x":3049,"y":-2902,"plane":58,"team":"mon1","speed":12,"weapons_0x006D":[551,0],"creates":1,"removes":1,"moved":false,"match":"spirit of the Master of Spirits","basis":"U"},
{"agent":109,"first_seq":6712,"created":"walk","type":1,"h000b":9,"definition":137,"model_file":12818,"model_files":[130101],"profession":2,"level":20,"x":9056,"y":-4657,"plane":0,"team":"mon1","speed":288,"weapons_0x006D":[185,0],"creates":1,"removes":1,"moved":true,"match":"Master of Survival","basis":"U"},
{"agent":111,"first_seq":6755,"created":"walk","type":1,"h000b":9,"definition":132,"model_file":116228,"model_files":[116685],"profession":5,"level":20,"x":7856,"y":-1950,"plane":53,"team":"mon1","speed":288,"weapons_0x006D":[173,174],"creates":1,"removes":1,"moved":false,"match":"Master of Energy Denial","basis":"S"},
{"agent":110,"first_seq":6779,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":9913,"y":-3824,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[136,0],"creates":1,"removes":1,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":112,"first_seq":6798,"created":"walk","type":1,"h000b":9,"definition":2937,"model_file":141876,"model_files":[],"profession":2,"level":0,"level_0x009F_36":5,"x":7856,"y":-1950,"plane":53,"team":"mon1","speed":12,"weapons_0x006D":[0,0],"creates":1,"removes":1,"moved":false,"match":"Quickening Zephyr spirit (Master of Energy Denial)","basis":"S"},
{"agent":77,"first_seq":6949,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":9937,"y":-309,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[138,0],"creates":1,"removes":1,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":74,"first_seq":6962,"created":"walk","type":1,"h000b":9,"definition":150,"model_file":16267,"model_files":[130098],"profession":2,"level":20,"x":9244,"y":268,"plane":0,"team":"nonc","speed":288,"name_string":"d76 b709 adfc 2b9d","weapons_0x006D":[156,0],"creates":1,"removes":1,"moved":false,"match":"Master of Resurrection","basis":"P"},
{"agent":75,"first_seq":7199,"created":"walk","type":1,"h000b":9,"definition":108,"model_file":16258,"model_files":[158800],"profession":6,"level":20,"x":8746,"y":3379,"plane":0,"team":"nonc","speed":288,"name_string":"d37 fd69 bce0 266d","weapons_0x006D":[148,0],"creates":1,"removes":1,"moved":false,"match":"Master of Winds","basis":"P"},
{"agent":73,"first_seq":7337,"created":"walk","type":1,"h000b":9,"definition":133,"model_file":116228,"model_files":[116671],"profession":1,"level":20,"x":8673,"y":6179,"plane":55,"team":"mon1","speed":288,"weapons_0x006D":[181,0],"creates":1,"removes":1,"moved":true,"match":"Master of Hammers","basis":"S"},
{"agent":79,"first_seq":7589,"created":"walk","type":1,"h000b":9,"definition":140,"model_file":116228,"model_files":[116681],"profession":1,"level":20,"x":5843,"y":8816,"plane":56,"team":"mon1","speed":288,"weapons_0x006D":[178,180],"creates":1,"removes":1,"moved":true,"match":"Master of Axes","basis":"E"}
]
```

### A.12 Open questions (test 22)

1. `0x80C1` is named `GAME_CMSG_TRAVEL_INIT` in `Tables.rs` and the audit (line 130), but everywhere in
   these three files it is `[agent, 0]` / `[agent, agent2]` / `[0, 0]` sent while the cursor or target
   passes an agent (A.7, C.2), never answered. What it is: no source in hand says; the name looks wrong.
2. `0x0107` fields 2-5 (156384, 111902, ...; 0/2/4; 100/150; a string id), `0x0108`'s single value, the
   `0x010E`/`0x0111`/`0x010F` values of map objects (`[1,1]`, `[3,3]`, `[9,3]`, `[16,2]`, `[1,0]`, `[0,1]`,
   7), and `0x0115` gadget flags 0 and 1: no source gives a meaning.
3. `0x0056` dwords 3-5 (0, 0x64000000 or 0x50000000, 0) and flags 524/13/16384/16388; the fourth "rest"
   dword of a re-created NPC (1415, 22470, 25661); `0x009A` values 0x61000000, 0x5C000000, 0x4D000000;
   `0x009F` kinds 11, 58, 60, 65, 66, 21, 48; `0x00A0` kind 20 [20, 25, caster, 284]; `0x008C`; `0x00A1`
   value 769: raw only.
4. Which agent is the Zaishen Chest (A26 is a weak guess), what A1, A2 (models 4177, 4178 at the Master of
   Magic), A4/A6/A8 (model 13 at each torch), A9, A10, A15, A16 and A23 are.
5. Whether the two Guard pairs' waypoints in A.7 are their whole patrol: the player left their range.

---

## B. Test 28 - `recordings/client/feature/isle/master-of-combat-dialogue.jsonl`

### B.1 The file

| | |
|---|---|
| started_at | 2026-12-03T03:29:46.645956+00:00 |
| records | 283 messages (seq 1-283), plus header and summary |
| duration | 52.2 s |
| player / NPC | player 25; the Master of Combat is **A28**, the same id as in test 22 (sender of every `0x0081`) |

### B.2 The steps

Strings are string ids (u16 words); "wiki" names the line of `wiki.md` (Master of Combat, lines 282-320)
the reply matches by its place in the tree (match by reasoning: the ids are not text).

| seq | t | dir | message | decoded |
|---|---|---|---|---|
| 31 | 14.300 | C | `0x8039` INTERACT_LIVING | [28, 0] |
| 33 | 14.351 | S | `0x002B` | [25, 1, 1] |
| 34 | 14.351 | S | `0x002A` | [25, (-5832, 1761), 0, 0, 28] - the player walks to A28 |
| 37 | 14.604 | S | `0x0080` DIALOG_BODY | "d54 981e f108 5aa" - the greeting (wiki: "You come to me seeking to start a fight? ... What would you like to learn?") |
| 38 | 14.604 | S | `0x0081` DIALOG_SENDER | [28] |
| 39 | 14.756 | S | `0x007E` DIALOG_BUTTON | [icon 11, "d5a be33 84ed ada", id 31, skill 0xFFFFFFFF] - "Tell me about foes and allies" |
| 40 | 14.908 | S | `0x007E` | [11, "d53 f115 d305 d59", 11, 0xFFFFFFFF] - "Tell me about attacking" |
| 41 | 15.061 | S | `0x007E` | [11, "d57 a130 bf5d 4332", 21, 0xFFFFFFFF] - "Tell me about skill use" |
| 42 | 15.214 | S | `0x007E` | [15, "2ae5 ddc2 e736 d21", 128, 0xFFFFFFFF] - the leave button (icon 15) |
| 43 | 15.366 | S | `0x009F` | [12, 28, 0] |
| 50 | 16.431 | C | `0x803B` SEND_DIALOG | 31 |
| 51-53 | 16.482-16.635 | S | `0x0080` "d58 9a35 9357 8c1", `0x0081` [28], `0x009F` [12, 28, 0] | the foes-and-allies reply; **no button** |
| 77 | 19.831 | C | `0x803B` | **32** - no button carried 32 |
| 78-81 | 19.933-20.189 | S | `0x0080` "d59 b696 c83d 664d", `0x0081` [28], `0x007E` [11, "cd4 85bb eb9b 19cb", **0**, 0xFFFFFFFF], `0x009F` [12, 28, 0] | "Tell me more about foes and allies" reply, then "Let's talk about something else" (id 0) |
| 114 | 24.595 | C | `0x803B` | 0 |
| 116-122 | 24.697-25.411 | S | the greeting and the same four buttons and `0x009F [12, 28, 0]` as seq 37-43 | back to the menu |
| 133 | 27.539 | C | `0x803B` | 11 |
| 134 | 27.589 | S | `0x007A` | [22, "8102 3a38 da5c c394 1393", "8102 3a39 fe54 9826 17c6", "8102 3a3a 8266 b46c 611f", 15, 0, 0, 0, 18] |
| 135-137 | 27.589-27.742 | S | `0x0080` "d51 d542 8aa4 7455", `0x0081`, `0x009F [12, 28, 0]` | the attacking reply; no button |
| 153 | 32.056 | C | `0x803B` | **12** (no button carried it) |
| 156-159 | 32.157-32.463 | S | `0x0080` "d52 c5c3 c361 76ce", `0x0081`, `0x007E` [11, cd4.., 0, 0xFFFFFFFF], `0x009F [12, 28, 0]` | "Tell me more about attacking" |
| 177 | 35.400 | C | `0x803B` | 0 |
| 178-184 | 35.503-36.223 | S | the menu again | |
| 196 | 38.403 | C | `0x803B` | 21 |
| 197-199 | 38.454-38.607 | S | `0x0080` "d55 bd0b a9c5 18a7", `0x0081`, `0x009F [12, 28, 0]` | the skill-use reply; no button |
| 222 | 42.669 | C | `0x803B` | **22** (no button carried it) |
| 223-226 | 42.720-43.030 | S | `0x0080` "d56 8cd6 d607 6a78", `0x0081`, `0x007E` [11, cd4.., 0, 0xFFFFFFFF], `0x009F [12, 28, 0]` | "Tell me more" (skill use) |
| 243 | 46.225 | C | `0x803B` | 0 |
| 247-253 | 46.327-47.044 | S | the menu again | |
| 260 | 47.044 | S | `0x007A` | [23, "8102 3a3b ebfe aa50 511b", "8102 3a3c f071 b578 e0e", "8102 3a3d f4c8 ecf4 7231", 15, 0, 0, 0, 18] - no client message before it |

The leave button (128) was never chosen, so what closes a dialogue is not in this file.

### B.3 What it answers

- **The interact**: the client sends `0x8039 [npc, 0]`; the server first walks the player to the NPC
  (`0x002B`, `0x002A` with the NPC as the fifth field, seq 33-34), then opens the dialogue about 0.25 s later
  (seq 37). Whether the server waits for arrival: the player was already near, so not shown.
- **A dialogue page** is always `0x0080` body, `0x0081` sender, one `0x007E` per button, then `0x009F [12,
  npc, 0]`; the buttons arrive one per about 150 ms (client ticks 646277812, 646277968, 646278125,
  646278265 at seq 39-42), the `0x009F 12` 150 ms after the last. A page with no button still ends with
  `0x009F 12`.
- **A choice** is `0x803B [dialog id]`; the answer starts 50-100 ms later. Ids 32, 12 and 22 were sent with no
  button carrying them: the "Tell me more" choices are inside the body text (the wiki shows them as choices
  under each reply), so the client takes them from the body string, not from a `0x007E`.
- **Id 0** returns the greeting page (seq 114, 177, 243): "Let's talk about something else" is a button
  with id 0.
- **The skill field** of every button is 0xFFFFFFFF. Nothing was refused.
- **`0x007A`** comes once with the attacking choice (seq 134) and once unprompted (seq 260), each with three
  string ids that are consecutive (3a38-3a3a, 3a3b-3a3d) and [15, 0, 0, 0, 18]. What it is: no source in hand
  names 0x007A server-to-client (aeratemark's table carries the same fields, unnamed,
  `research/Kryta-aeratemark/game/src/Server/Protocol/Tables.rs:332`). Raw only.

### B.4 Against this tree

- `game/src/Server/WorldSession.rs` dispatch (about lines 956-1140) has no arm for `0x8039` or `0x803B`;
  no builder for `0x0080`, `0x0081`, `0x007E` or `0x007A` exists in `game/src` (grep). The audit has no row
  for any of 0x002A 0x002E 0x007A 0x007E 0x0080 0x0081 0x00A3 0x8039 0x803B.
- The order agrees with aeratemark's port (`research/Kryta-aeratemark/game/src/Server/Packets/
  DialogPackets.rs`, `Handlers/NpcHandler.rs`, from ASURA's `dialog.rs`): body, sender, buttons, then
  `0x009F [12, npc, 0]`. Differences from retail: it sends **text** bodies split at 121 units where retail
  sends one string id per page; its skill field "0 on one choice and 0xFFFFFFFF on the rest" - retail
  sends 0xFFFFFFFF on every button here, including the id-0 button; it does not send the walk
  (`0x002B`/`0x002A`) first; it has no `0x007A`. Headquarter's client (`research/Headquarter/code/client/
  dialog.c`) agrees with the layouts: button {icon, caption u16[128], dialog_id, skill_id}, body u16[122],
  sender AgentId; `SendDialog` an int32.
- Doc 33 "The recordings it still needs", first bullet ("what a dialogue choice sends (`0x803B`) and what
  follows it") is answered by this file.

### B.5 Open questions

1. What `0x007A` is, and what [22|23, ..., 15, 0, 0, 0, 18] mean; why one came with no client message (seq 260).
2. What `0x009F [12, npc, 0]` means (it closes every page).
3. What choice 128 (leave) sends back; whether the server checks the player's distance before opening.
4. Whether the body's inline ids (32, 12, 22) are validated by the server against the page.

---

## C. Test 30 - `recordings/client/feature/isle/gadgets.jsonl`

### C.1 The file

| | |
|---|---|
| started_at | 2026-12-03T03:35:34.364875+00:00 |
| records | 1,277 messages, plus header and summary |
| duration | 142.2 s |
| ids | a new copy of the isle: player 25, lever **A21**, trebuchet map object **55387**, obelisk flag stand **A19**, obelisk map object **6059**, flag **A24**, repair kit **A88** (the ids of the gadgets agree with test 22 except the repair kit, which test 22 had as A103) |

### C.2 The steps

| step | seq | t | dir | message | decoded |
|---|---|---|---|---|---|
| lever, trebuchet broken | 30-31 | 11.771 | C | `0x80C1` [21, 0]; `0x8051` INTERACT_GADGET [21, 0] | |
| | 33-34 | | S | `0x002B` [25, 1, 1]; `0x002A` [25, (-8725, 5075), 0, 0, 21] | walk to the lever; nothing else |
| | 76 | 19.129 | C | `0x8051` [21, 0] | no answer at all: the lever does nothing |
| repair kit picked up | 135-136 | 24.655 | C | `0x80C1` [88, 0]; `0x803F` INTERACT_ITEM [88, 0] | |
| | 137 | | S | `0x009F` [8, 25, 1] | |
| | 138-149 | | S | `0x009F` [39, 25, 88]; `0x005D` [7fc c559 a2e7 5e3 10a 108 10a 2250 815a ee5d 3f22 1 1] + `0x005E` [1, 10] (a chat line, channel 10); `0x0159` [203, 25]; `0x0151` [1, 203]; `0x006F` [25, 1, 0]; `0x006F` [25, 0, 203]; `0x00F1` [25, 0]; `0x003B` [25, 6, 0, 0]; `0x0021` [88]; `0x0027` [25, 230.4] | the kit leaves the ground (`0x0021`), the player holds item 203 in slot 0 and walks at 230.4 |
| | 152 | | S | `0x009F` [8, 25, 0] | |
| repair | 179-180 | 28.822 | C | `0x80C1` [21, 0]; `0x8051` [21, 0] | used the lever while holding the kit |
| | 182-183 | | S | `0x002B`, `0x002A` [25, (-8725, 5075), 0, 0, 21] | walk |
| | 204-211 | 30.395 | S | `0x010E` [55387, 2, 2]; `0x0151` [1, 0]; `0x006F` [25, 0, 248]; `0x006F` [25, 1, 249]; `0x00F1` [25, 393216]; `0x003B` [25, 6, 0, 5]; `0x0027` [25, 288] | the trebuchet changes state, the kit is gone, the weapons return, speed 288 |
| load | 246 | 37.545 | C | `0x8051` [21, 0] | |
| | 248-249 | | S | `0x010E` [55387, 17, 2]; `0x0115` [21, 4] | |
| fire | 315 | 51.590 | C | `0x8051` [21, 0] | |
| | 316-317 | | S | `0x010E` [55387, 12, 2]; `0x0115` [21, 3] | |
| | 342 | 56.666 | S | `0x00A1` [(-8257.44, 2379.55), 0, 0, 151, 0, 0] | an effect at the impact point, 5.1 s after the shot |
| | 384-399 | 58.690 | S | `0x00A2` [17, a, -1.4729] for 17 agents: 33-37, 39-41, 43, 186-189, 191-193 | property 17: a Health debit as a fraction of maximum Health; Rurik reads 17 as the critical hit (`rurik.md:102`, `:109`) |
| | 400 | | S | `0x0047` [16.0, 0.25, (-8257.44, 2379.55), 0] | raw; fields typed Dword, Dword, Vect2, Word |
| | 409-441 | | S | `0x00F1` [a, 16] and `0x0026` [a, 8] for each | every target killed (`0x00F1` 0x10 dead, `rurik.md:484`; `0x0026` 8 = NPC dead, `rurik.md:354`) |
| | 825-873 | 88.949 | S | `0x00F1` [a, 0], `0x00A2` [55, a, 1.0], `0x0026` [a, 9] | all back, **30.0 s** later |
| flag picked up | 460, 465 | 60.06-60.21 | C | `0x80C1` [21, 71], [21, 24] | |
| | 503-504 | 64.934 | C | `0x80C1` [24, 0]; `0x803F` [24, 0] | |
| | 505-519 | | S | as for the kit, with item 204, two chat lines ("7fc ... 224f c074 ab2a 3a6", "7fa e108 edff 7770"), `0x0021` [24] | |
| | 523 | | S | `0x009F` [8, 25, 0] | |
| flag dropped | 689 | 75.963 | C | `0x802E` (no fields) | |
| | 690-699 | | S | chat "7f2 ..."; `0x0020` [87, 204, type 4, h000b 0, (-9635.44, 4020.24), ..., h0027 0x34000000]; `0x0151` [1, 0]; `0x006F` x2 (weapons); `0x00F1` [25, 393216]; `0x003B` [25, 6, 0, 5]; `0x0027` [25, 288] | the flag is a new agent, 87, where the player stood |
| picked up again | 721 | 82.306 | C | `0x803F` [87, 0] | |
| | 722-736 | | S | the same answer as seq 505-519, `0x0021` [87] | |
| obelisk captured | 758-759 | 83.831 | C | `0x80C1` [19, 0]; `0x8051` [19, 0] | |
| | 778 | | S | `0x002A` [25, (-9350, 3544), 65, 65, 19] | walk to the stand |
| | 804-817 | 86.214 | S | `0x0151` [1, 0]; `0x006F` x2; `0x00F1` [25, 393216]; `0x003B` [25, 6, 0, 5]; `0x0161` item 203 (name "224f..", the flag's string); `0x0020` [98, 203, type 4, (-8800, 4178)]; `0x0115` [19, 11]; `0x0115` [19, 9]; `0x0112` [19, 6]; `0x010E` [6059, 1, 0]; `0x010F` [6059, 6]; `0x0027` [25, 288] | the flag is placed; a new flag appears at its spawn point (-8800, 4178), A24's position in test 22 |
| obelisk turns | 1029-1032 | 116.197 | S | `0x0115` [19, 9]; `0x0112` [19, 2]; `0x010E` [6059, 1, 0]; `0x010F` [6059, 2] | exactly **30.0 s** after the capture |
| obelisk fires | 1037-1267 | 116.704-141.661 | S | each about 2.5 s: `0x00CF` [25, 6]; `0x009F` [10, 25, 499]; `0x00A2` [17, 25, -0.0592784]; `0x009F` [20, 25, 396] | skill 499 Obelisk Lightning (`config/.../499-...`) on the player, 11 times |

### C.3 What it answers

- **Interacting with a gadget** is `0x8051 [gadget, 0]` (Headquarter `agent.c:1095-1110`: {agent_id, u8});
  picking up an item on the ground `0x803F [agent, 0]`; dropping what is held `0x802E` with no body. The
  server answers the first by walking the player there (`0x002A` with the gadget as target).
- **The lever refuses silently** while the trebuchet is broken: no message at all (seq 76).
- **A held item** (kit or flag): picked up = `0x009F [8, 25, 1]`, `[39, 25, agent]`, a chat line, `0x0159`,
  `0x0151 [1, item]`, two `0x006F` (weapons off, item in hand), `0x00F1 [25, 0]`, `0x003B [25, 6, 0, 0]`,
  `0x0021 [agent]`, speed 230.4 (0.8 x 288), then `0x009F [8, 25, 0]`. Released = `0x0151 [1, 0]`, weapons
  back, `0x00F1 [25, 393216]`, `0x003B [25, 6, 0, 5]`, speed 288.
- **The trebuchet** states via `0x010E [55387, n, 2]`: 2 (repaired), 17 (loaded), 12 (fired); the lever's
  `0x0115` 4 then 3. The shot lands 5.1 s later and kills every practice target near (-8257, 2379), which
  return after 30 s (wiki: "the hostile ones come back after 30 seconds").
- **The obelisk** is captured by using its stand while holding the flag; it turns back after 30.0 s (wiki:
  "30 seconds after you capture it") and then hits the player with Obelisk Lightning every 2.5 s, each hit
  -0.0592784 of maximum Health (`0x00A2` 17). Wiki: "actually inflicts 42". The player's maximum Health is
  not sent in this file; test 22 has it 490 for this character (seq 1085), which gives 29, not 42.
- No R-number of `docs/game-rules.md` is refused by these steps; the morale boost for holding the flag two
  minutes was not reached (held about 11 s, then 4 s).

### C.4 Against this tree

- No arm for `0x8051`, `0x803F` or `0x802E` in `game/src/Server/WorldSession.rs`; no builder for `0x010E`,
  `0x010F`, `0x0111`, `0x0112`, `0x0115`, `0x0151`, `0x0159`, `0x003B`, `0x0047`. Audit rows absent for
  0x002A 0x002E 0x003B 0x0047 0x006D 0x009B 0x00A1 0x00A3 0x010F 0x0112 0x0151 0x0159 0x802E 0x803F 0x8051,
  and 0x0107/0x010E/0x0111/0x0115 are in prose only (lines 49, 522, 525).
- aeratemark's fork has no gadget (`sources.md` section 1); this file is the only source for these
  sequences.
- Doc 33 "The recordings it still needs": "the fields of the gadget messages, and what interacting with one
  sends" and "a lever, the trebuchet, the flag and the obelisk" are answered here at the level of the
  sequence; the meaning of each field value is still not (C.5).

### C.5 Open questions

1. `0x010E`/`0x010F`/`0x0112`/`0x0115` value meanings (2/17/12; 1,0; 6/2; 0/1/3/4/9/11).
2. `0x0151` [1, item], `0x0159` [item, player], `0x003B` [25, 6, 0, 0|5], `0x009F` kinds 8 and 39: raw only.
3. `0x00F1 [25, 393216]` (0x60000) after release, against `[25, 0]` while holding.
4. `0x0047` [16.0, 0.25, impact, 0]: what it is (16 = the radius? raw only).
5. The obelisk hit fraction 0.0592784 against the wiki's 42; the player's maximum Health in this copy.
6. Why `0x0161` of the new flag at the obelisk is item 203 when the first flag was 204.

---

## D. Proposed `recordings/index.jsonl` lines

The header's client sha256 is `3aa5dcde58da08230c7fbff03320086cfd422c63a025822020aea3ecd1d511c4` in all
three.

```json
{"source":"client","kind":"feature","subject":"isle","path":"client/feature/isle/arrive-and-tour.jsonl","recorded":"2026-12-03T02:52:51.118165+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["isle","map-280","travel","npc-create","gadget-create","range-streaming","movement","effects"],"note":"Temple 248 to isle 280 by the portal (redirect seq 203-207, load seq 211-1376) and a 6-minute tour: 128 agents created (102 NPCs, 15 gadgets, 9 map objects, 2 ground items), by range at about 5000 units (map objects 10000). First creates seq 1088-7589."}
{"source":"client","kind":"feature","subject":"isle","path":"client/feature/isle/master-of-combat-dialogue.jsonl","recorded":"2026-12-03T03:29:46.645956+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["isle","dialogue","0x8039","0x803B","0x0080","0x0081","0x007E"],"note":"Master of Combat (agent 28): interact seq 31, menu seq 37-43, choices 31/32/0/11/12/0/21/22/0 at seq 50-243; inline body links send ids no button carries; 0x007A at seq 134 and 260."}
{"source":"client","kind":"feature","subject":"isle","path":"client/feature/isle/gadgets.jsonl","recorded":"2026-12-03T03:35:34.364875+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["isle","gadget","0x8051","0x803F","0x802E","trebuchet","flag","obelisk"],"note":"Master of Items' gadgets: lever refused (seq 76), repair kit (135-152), repair/load/fire the trebuchet (179-441, targets back at 825), flag pick-up, drop, re-pick (503-736), obelisk captured (758-817), turns after 30 s (1029) and fires Obelisk Lightning 499 (1037-1267)."}
```
