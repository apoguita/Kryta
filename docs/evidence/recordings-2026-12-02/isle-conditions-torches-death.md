# Isle of the Nameless: the students, the torches, the Master of Hexes and a death (tests 25, 26, 29)

Three retail recordings of `docs/port/27-recording-checklist.md`, "The Isle of the Nameless", made on
2026-12-02 (UTC 2026-12-03) with `tools/client/sniff-capture.py`. All three headers carry the client
sha256 `3aa5dcde58da08230c7fbff03320086cfd422c63a025822020aea3ecd1d511c4` (Gw.exe 1.0.0.1) and the
same client pid 32828, so they are one session in one copy of map 280 (the practice-target and
armour-suits files are the same session; `arrive-and-tour.jsonl` is another, pid 26492). The player's
own agent is **25** in all three.

How the files were read: Node scripts in the session scratchpad decoded every record. Layer is
"struct", so a `u16` field arrives widened to four bytes: `0x0042` is 24 bytes here (agent, skill as a
dword, rank, effect id, float seconds) where the table row `game/src/Server/Protocol/Tables.rs:276`
packs it in 20 on the wire. Field layouts used:

- `0x0042` [target, skill, rank, effect id, f32 seconds]; `0x0043` [target, rank, effect id, f32
  seconds]; `0x0044` [target, effect id] (`Tables.rs:276-278`; `rurik.md` section 3, "Effects").
- `0x009F` [kind, agent, i32]; `0x00A0` [kind, a, b, i32]; `0x00A2` [kind, agent, f32]; `0x00A3`
  [kind, target, cause, f32] (`rurik.md` section 3, "Properties"; `sources.md` 1.2).
- `0x00F1` [agent, status word], bits as `rurik.md` section 3 (`0x00F1 AGENT_UPDATE_STATUS`).
- client `0x003D` (table `0x803D` POSITION_UPDATE, `Tables.rs:77`) [x, y, plane, offset x, offset y,
  type]: the first pair is where the client says it is (`game/src/Handlers/MovementHandler.rs:87`).
  Client `0x0047` [x, y, plane] is where it stopped.
- `0x0180` is Headquarter's `Countdown` {u16 text[122], i8, i32, i32 time}
  (`research/Headquarter/code/client/instance.c:122-143`).

Every value below is quoted from the recording; where no source names a field it is shown raw.

---

## Test 25 - `recordings/client/feature/isle/students.jsonl`

`started_at` 2026-12-03T03:17:36.348255+00:00; 2,789 records (summary `packets` 2788); 287.9 s
(t 8.373 to 287.842, tick 645541140 to 645820578).

The students stood in view through the whole file, so **none of them is created in it**. Their places
come from the other session's create messages (`arrive-and-tour.jsonl` seq 1619-1871, definitions
`0x2000009c`-`0x200000a5` = 156-165) and are identical to the Preforged snapshot in `sources.md`
section 4 ("Students"). Their agent ids in *this* copy come from `torches.jsonl` (same session), which
re-creates eight of them (seq 545-893, below): Poison 93, Crippled 99, Burning 102, Bleeding 103, Deep
Wounds 118, Cracked Armor 119, Blind 97, Weakness 89. The player targets 93, 99, 102, 103 and 118 (client
`0x00C1`) right before the matching condition lands (seq 905, 1380, 1650, 1989, 2256), which agrees.
Disease and Dazed are not re-created anywhere in the session; their ids are not shown.

| student | position (x, y) | this copy's agent |
|---|---|---|
| Disease | (-10830, 1173) | not shown (68 uses Healing Signet nearby, seq 249-263; unconfirmed) |
| Dazed | (-10848, 1424) | not shown |
| Weakness | (-10855, 1680) | 89 |
| Poison | (-10866, 1918) | 93 |
| Blind | (-10867, 2165) | 97 |
| Crippled | (-10874, 2422) | 99 |
| Burning | (-10876, 2686) | 102 |
| Bleeding | (-10879, 2945) | 103 |
| Deep Wounds | (-10848, 3193) | 118 |
| Cracked Armor | (-10804, 3422) | 119 |

### The steps as found

The player walks west from (-8362, 1780) (seq 10) to the line of students and does them in order from
south to north. Each step is a client walk (`0x003D` every ~500 ms, then `0x0047` to stop), then
silence, then a walk east. Background throughout: `0x001E`, pings, movement of other agents, the
students healing themselves (below).

| # | condition | walk in (client) | applied | stood until | walk away | removed |
|---|---|---|---|---|---|---|
| 1 | Disease | seq 61-180, t 12.384-18.572 | seq 175, t 18.572 | t 35.763 | seq 285-321 | seq 338, t 40.989 |
| 2 | Dazed | seq 357-395, t 44.140-45.760 | seq 385, t 45.608 | t 59.919 | seq 494-551 | seq 592, t 67.690 |
| 3 | Weakness | seq 602-648, t 68.349-70.326 | seq 641, t 70.275 | t 84.723 | seq 739-790 | seq 872, t 98.214 |
| 4 | Poison | seq 883-915, t 98.977-101.256 | seq 910, t 101.154 | t 115.102 | seq 1011-1073 | seq 1080, t 117.892 |
| 5 | Blind | seq 1102-1147, t 120.936-123.677 | seq 1137, t 123.525 | t 139.038 | seq 1269-1315 | seq 1343, t 145.432 |
| 6 | Crippled | seq 1348-1392, t 146.395-149.435 | seq 1384, t 149.182 | t 163.582 | seq 1489-1554 | seq 1566, t 172.312 |
| 7 | Burning | seq 1596-1671, t 176.116-178.909 | seq 1662, t 178.807 | t 192.450 | seq 1769-1839 | seq 1826, t 194.580 |
| 8 | Bleeding | seq 1910-2007, t 204.726-208.379 | seq 2002, t 208.277 | t 221.308 | seq 2085-2166 | seq 2180, t 227.091 |
| 9 | Deep Wound | seq 2212-2274, t 231.150-233.888 | seq 2264, t 233.736 | t 248.793 | seq 2375-2443 | seq 2476, t 256.502 |
| 10 | Cracked Armor | seq 2486-2536, t 257.216-259.703 | seq 2527, t 259.449 | t 274.401 | seq 2629-2716 | seq 2758, t 284.502 |

Before step 1, seq 152-157 (t 17.459): the end of a Windborne Speed the player carried in from the
Master of Winds - `0x0044` [25, 127], `0x009F` [7, 25, 13], [7, 25, 11], `0x00F1` [25, 0x60000],
`0x0027` [25, 288.0].

#### The message group, per condition

Every apply is one batch in one tick; every removal likewise. Effect id 127 for steps 1-6, 128 for 7-10
(the id is reused once free). Rank is 0 every time.

| step | apply batch (seq) | removal batch (seq) |
|---|---|---|
| Disease | 175 `0x0042` [25, 483, 0, 127, 5.0]; 176 `0x009F` [6, 25, 26]; 177 `0x00F1` [25, 0x60042]; 178 `0x00A2` [44, 25, -0.0174] | 338 `0x0044` [25, 127]; 339 [7, 25, 26]; 340 `0x00F1` 0x60000; 341 [44, 25, 0] |
| Dazed | 385 `0x0042` [25, 485, 0, 127, 10.0]; 386 [6, 25, 28]; 387 `0x00F1` 0x60002 | 592 `0x0044`; 593 [7, 25, 28]; 594 `0x00F1` 0x60000 |
| Weakness | 641 `0x0042` [25, 486, 0, 127, 16.0]; 642 [6, 25, 29]; 643 `0x00F1` 0x60002; 644-646 `0x003B` [25, 17, 12, 11], [25, 18, 4, 3], [25, 22, 10, 9] | 872 `0x0044`; 873 [7, 25, 29]; 874 `0x00F1` 0x60000; 875-877 `0x003B` [25, 17, 12, 12], [25, 18, 4, 4], [25, 22, 10, 10] |
| Poison | 910 `0x0042` [25, 484, 0, 127, 5.0]; 911 [6, 25, 27]; 912 `0x00F1` 0x60042; 913 [44, 25, -0.0174] | 1080 `0x0044`; 1081 [7, 25, 27]; 1082 `0x00F1` 0x60000; 1083 [44, 25, 0] |
| Blind | 1137 `0x0042` [25, 479, 0, 127, 8.0]; 1138 [6, 25, 24]; 1139 `0x00F1` 0x60002 | 1343 `0x0044`; 1344 [7, 25, 24]; 1345 `0x00F1` 0x60000 |
| Crippled | 1384 `0x0042` [25, 481, 0, 127, 10.0]; 1385 `0x00F1` 0x6000a; 1387 `0x0027` [25, 144.0] | 1566 `0x0044`; 1567 `0x00F1` 0x60000; 1569 `0x0027` [25, 288.0] |
| Burning | 1662 `0x0042` [25, 480, 0, 128, 3.0]; 1663 [6, 25, 25]; 1664 `0x00F1` 0x60002; 1665 [44, 25, -0.0304] | 1826 `0x0044`; 1827 [7, 25, 25]; 1828 `0x00F1` 0x60000; 1829 [44, 25, 0] |
| Bleeding | 2002 `0x0042` [25, 478, 0, 128, 8.0]; 2003 [6, 25, 23]; 2004 `0x00F1` 0x60003; 2005 [44, 25, -0.013] | 2180 `0x0044`; 2181 [7, 25, 23]; 2182 `0x00F1` 0x60000; 2183 [44, 25, 0] |
| Deep Wound | 2264 `0x0042` [25, 482, 0, 128, 10.0]; 2265 `0x00F1` 0x60022; 2266 `0x009F` [42, 25, 368]; 2267 [44, 25, 0.0054] | 2476 `0x0044`; 2477 `0x00F1` 0x60000; 2478 `0x009F` [42, 25, 460] |
| Cracked Armor | 2527 `0x0042` [25, 2077, 0, 128, 10.0]; 2528 [6, 25, 29]; 2529 `0x00F1` 0x60002 | 2758 `0x0044`; 2759 [7, 25, 29]; 2760 `0x00F1` 0x60000 |

The `0x00A2` 44 values are pips over the player's maximum of 460: one pip is 2/460 = 0.0043478 (seq 402
carries exactly that). Disease and Poison -0.0174 = -4 pips, Burning -0.0304 = -7, Bleeding -0.013 = -3.
Deep Wound lowers maximum Health to 368 = 460 x 0.8 and the regeneration then in force is re-sent over the
new maximum (0.0054 = 1 pip over 368).

#### The summary table

| student | condition | effect id | skill id | duration | re-applied every | apply distance (client-reported) | `0x00F1` bits | `[6]` id |
|---|---|---|---|---|---|---|---|---|
| Disease | Disease | 127 | 483 | 5 s | 3000 ms | 92 | 0x60042 | 26 |
| Dazed | Dazed | 127 | 485 | 10 s | 3000 ms | 96 | 0x60002 | 28 |
| Weakness | Weakness | 127 | 486 | 16 s | 3000 ms | 100 | 0x60002 | 29 |
| Poison | Poison | 127 | 484 | 5 s | 3000 ms | 100 | 0x60042 | 27 |
| Blind | Blind | 127 | 479 | 8 s | 3000 ms | 100 | 0x60002 | 24 |
| Crippled | Crippled | 127 | 481 | 10 s | 3000 ms | 90 | 0x6000a | none |
| Burning | Burning | 128 | 480 | 3 s | 3000 ms | 98 | 0x60002 | 25 |
| Bleeding | Bleeding | 128 | 478 | 8 s | 3000 ms | 69 | 0x60003 | 23 |
| Deep Wound | Deep Wound | 128 | 482 | 10 s | 3000 ms | 97 | 0x60022 | none |
| Cracked Armor | Cracked Armor | 128 | 2077 | 10 s | 3000 ms | 100 | 0x60002 | 29 |

### What it answers

- **Who applies the condition: no agent is named.** The `0x0042` carries no source, and in the ten
  batches (seq 175, 385, 641, 910, 1137, 1384, 1662, 2002, 2264, 2527) nothing precedes it from any agent:
  no `0x00A0` kind 60, no `0x009F` kind 60 aimed at the player, no `0x00A3`, no `0x003F`/`0x0041`
  upkeep message, no `0x00E2`-`0x00E8`. The 14 records before each apply are only movement, removes of
  far agents and the client's own target change (checked one by one). The `0x009F` [60, 102, 313] at
  seq 383 and 1381, just before Dazed and Crippled, is the Student of Burning casting Healing Touch on
  himself on his own 11.5 s cycle (seq 46, 202, 272, 383, 472, 607 ...), not a cast on the player.
- **How often:** the apply lands when the player enters, then `0x0043` [25, 0, id, the full duration]
  renews it on a fixed **3000 ms** pulse of the client tick (+-16 ms) for as long as the player stands
  there - 47 renewals in the file (e.g. Disease seq 191, 221, 234, 246, 268, 290 at ticks 645553718,
  556718, 559718, 562703, 565734, 568703). The first renewal comes 31 ms to 3.0 s after the apply (seq
  389 Dazed +31 ms, 2532 Cracked Armor +78 ms, 671 Weakness +2985 ms), so the apply is not on the pulse:
  entering applies at once, the pulse only renews. The 3 s Burning shows the two together: at seq
  1698-1705 and 1755-1762 the renewal's 3 s run out on the same tick as the next pulse, and the batch is
  a full removal (`0x0044`, [7], `0x00F1`, [44, 0]) followed by a full apply, not a `0x0043`.
- **How it ends:** never by an explicit cancel. The `0x0044` comes exactly one duration after the last
  renewal, every time: Disease 568703 + 5000 = 573703 (seq 338 at 573734); Dazed 590421 + 10000 (seq
  592 at 600437); Weakness 615000 + 16000 (seq 872 at 630984); Poison 645625 + 5000 (seq 1080 at
  650640); Blind 670203 + 8000 (seq 1343 at 678203); Crippled 695046 + 10000 (seq 1566 at 705046);
  Burning 724328 + 3000 (seq 1826 at 727328); Bleeding 751859 + 8000 (seq 2180 at 759859); Deep Wound
  779250 + 10000 (seq 2476 at 789250); Cracked Armor 807265 + 10000 (seq 2758 at 817265).
- **The radius.** Interpolating the player between its `0x003D`/`0x0047` reports, each condition first
  lands when the client says it is **90 to 100 units** from the student (table above; Bleeding 69 is a
  coarse interpolation, its next report at seq 2007 is 33 units away). Standing at 101 units (Cracked
  Armor, stopped by `0x0047` seq 2536 at (-10724, 3483), renewals seq 2567-2616) still renews, and Disease renewed once (seq 290,
  t 35.966) while the walking client reported about 133. The server's view of the player lags the
  client's reports, so the circle is about 100 to 133 units; these files cannot pin it closer. Fairly
  sure of the bracket; not of a single number.
- **Health:** the conditions with degeneration set `0x00A2` 44 on the player in the apply batch and set
  it back to 0 at the removal; the others send no 44. No absolute Health is sent. Crippled sends the
  halved speed `0x0027` 144; Weakness lowers three attributes by one with `0x003B`; Deep Wound lowers
  maximum Health by 20 percent.
- **Natural regeneration** is visible between steps: after a removal the player's 44 climbs one pip
  every 2000 ms - seq 1127, 1153, 1170, 1188, 1200, 1216, 1230 = 0.0043 to 0.0304, +1 to +7, starting 5 s
  after the Poison removal (seq 1083 at t 117.892, first pip t 122.865) and ending at +7 12 s later. A
  `0x009F` [32, 25, 0] follows when it has run (seq 574, 1266, 2474); its meaning is not in any source
  read.
- **The students carry their own condition** (from `torches.jsonl`, which creates them): Cracked Armor
  119 [6, 119, 29] (seq 547); Bleeding 103 `0x00A2` [34, 103, 0.3366], [44, 103, -0.0179], [6, 103, 23]
  (seq 561-563); Blind 97 [6, 97, 24] (872); Poison 93 [34, 93, 0.8114], [44, 93, -0.0303], [6, 93, 27]
  (878-880); Weakness 89 [6, 89, 29] (893); Crippled 99 is created with speed 144 (seq 864, field 9);
  Burning 102 [6, 102, 25] with [44, 102, -0.053] (580-582), and is re-created **dead** (flags 8,
  [34, 102, 0]) at seq 855-857. They heal themselves: `0x009F` [60, agent, 1] (Healing Signet), [58,
  agent, 0] 2 s later and `0x00A3` [55, agent, agent, +f] (students seq 249-266, 343-352; torches seq
  587-588); agent 102 uses skill 313 Healing Touch (0.75 s, seq 46-53). In students.jsonl agent 102's
  own Burning is removed and re-applied in one batch every 6 to 15 s - `0x009F` [7, 102, 25], `0x00F1`
  [102, 0], [44, 102, 0], [6, 102, 25], `0x00F1` [102, 0x2], [44, 102, -0.0343] (seq 3-8, 214-219, 465-470
  ...) - with no `0x0042`/`0x0044` for a body that is not the player.
- No step was refused.

### Against this tree and the isle documents

- **Kryta sends none of it.** There is no builder for `0x0042`, `0x0043` or `0x0044` anywhere under
  `game/src` (only the table rows, `Tables.rs:276-278`), and the audit has no verdict row for them
  (`sources.md` 1.3, "The audit has no verdict row for 0x0042, 0x0043 or 0x0044"). `0x00F1` has a builder
  (`AgentPackets.rs:333`) and no caller for effects. `0x009F`/`0x00A2` builders exist
  (`AgentPackets.rs:152`, `:181`) and are used only at the load. `game/src/Agents/Unit.rs` keeps pips
  and natural regeneration (`health_pips`, `:532`) but nothing puts them on the wire.
- **The player's base status bits.** Every `0x00F1` for the player in this session carries 0x60000
  (bits 0x20000 and 0x40000), even with nothing on (seq 155, 340); in the other session
  (`arrive-and-tour.jsonl` seq 1124 `0x00F0` [25, 0], 1785 `0x00F1` [25, 0]) it does not. No source names
  these bits. Kryta sends `0x00F0` [agent, 0] at the load (`game/src/Agents/Player.rs:243`).
- **`body.json` against the wire:** a pip is 2 Health a second (44 quantum 2/460) - agrees; the cap of 10
  - agrees (test 29); the natural regeneration rows 5, 7, ... 17 s for +1 ... +7 - agrees with seq
  1127-1230. This character's maximum is 460, not the 480 `body.json` gives a level 20 character (the
  morale arithmetic in test 29 shows the base is 480; what takes 20 off is not in the recording).
- **Confirms in `rurik.md`:** the condition-to-`[6]` table (478 23, 479 24, 480 25, 483 26, 484 27, 485 28,
  486 29, 2077 29; Crippled and Deep Wound none); every status bit used (0x01, 0x02, 0x08, 0x20, 0x40);
  the Deep Wound batch and its close exactly (`[0x0042 482, 0x00F1 0x22, 0x009F 42 = max*0.8]`, close
  `[0x0044, 0x00F1, 0x009F 42 = max]`); Crippled 288 -> 144; "on a foe, 0x0042 is not sent but [6] still
  is" (agent 102).
- **Contradicts `rurik.md`:** "0x0043 counts 0 in the isle corpus. A re-application is silent on retail".
  Retail renews with `0x0043` every 3 s (47 here, 14 in test 26). The Preforged frame
  `packets-19472-19186421.jsonl.part001:419423` (`sources.md` 1.3) already showed one.
- **Adds to `33-isle-of-the-nameless.md` "What is not known":** how often the students apply (3000 ms
  pulse, entry applies at once) and how far (about 100-133); what property 6 is (the visual id per
  condition, sent with [7] at the end); and "which agent casts a student's condition" (none - the
  condition is an area effect with no caster on the wire).
- **Against the wiki** (`wiki.md` 2.A/2.B): Student of Blind "for 10 seconds" - retail sends 8.0 (seq
  1137); Student of Crippled "a 10 second cripple" - 10.0 (seq 1384), agrees; "Student of Disease can die
  from the degeneration" - the Student of Burning is seen dead (torches seq 855).

### Open questions

1. What the bits 0x20000 and 0x40000 on the player are, and why one session has them and the other not.
2. What `0x009F` [32, 25, 0] means (it follows the natural regeneration reaching its top, seq 574, 1266,
   2474, and the Master of Hexes gets [32, 101, 0] at seq 180 and 339 of test 29).
3. The circle's exact radius: a slow approach with the client reporting more often, or a recording that
   holds the server's own position echoes, would narrow 100-133.
4. Why the natural-regeneration clock starts 5 s after a Poison or Bleeding removal (seq 1083 -> 1127,
   2183 -> 2228) but only 2 s after the Burning removal (seq 1829 -> 1850).
5. Which agents are the Students of Disease and Dazed in this copy (not created in the session).

### Proposed `recordings/index.jsonl` line

```json
{"source":"client","kind":"feature","subject":"isle-students","path":"client/feature/isle/students.jsonl","recorded":"2026-12-03T03:17:36.348255+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["isle","map-280","conditions","effects","regeneration","sanitised"],"note":"the retail client on map 280, both directions, 288 s: the player (agent 25) walks into the circle of each of the ten Students of a condition in turn, stands, and walks away. Each condition is one 0x0042 batch with no caster (seq 175, 385, 641, 910, 1137, 1384, 1662, 2002, 2264, 2527), renewed by 0x0043 every 3000 ms while standing, and removed by 0x0044 one duration after the last renewal (seq 338 ... 2758)."}
```

---

## Test 26 - `recordings/client/feature/isle/torches.jsonl`

`started_at` 2026-12-03T03:23:49.240604+00:00; 1,040 records; 129.7 s (t 8.242 to 137.924, tick
645913890 to 646043562).

The torches are not created in this file (in view the whole time). Their gadgets, from the other
session's creates (`arrive-and-tour.jsonl` seq 1484-1565) and the Preforged snapshot (`sources.md`
section 4, "gadgets"), each a pair of agents on one point, `0x0020` type 2 flags 1: agent 3 gadget 3654
and agent 4 gadget 13 at (-5176, 3108); agent 5 gadget 3655 and agent 6 gadget 13 at (-4890, 2826);
agent 7 gadget 3656 and agent 8 gadget 13 at (-4771, 3241). In this session agents 3 and 4 are at the
same point (`students.jsonl` seq 1834-1837, each followed by `0x0115` [agent, 0]).

### The steps as found

| # | torch | walk in | applied | stood until | walk away | removed |
|---|---|---|---|---|---|---|
| 1 | Torch Hex | seq 21-81, t 13.108-15.338 | seq 76, t 15.237 | t 27.973 | seq 143-214 | seq 322, t 57.249 |
| 2 | Torch Degeneration Hex | seq 331-392, t 57.961-59.941 | seq 370, t 59.484 | t 74.333 | seq 458-556 | seq 603, t 84.477 |
| 3 | Torch Enchantment | seq 630-694, t 88.329-90.715 | seq 681, t 90.511 | t 106.343 | seq 780-882 | seq 1024, t 135.487 |

The batches:

- Torch Hex: 76 `0x0042` [25, 998, 0, 123, 30.0]; 77-78 `0x009F` [6, 25, 1], [6, 25, 9]; 79 `0x00F1`
  [25, 0x60800]. No 44. Renewed by `0x0043` [25, 0, 123, 30.0] at seq 92, 111, 119, 133 (3016, 2984,
  3000, 3000 ms). Removed 322: `0x0044` [25, 123]; [7, 25, 1]; [7, 25, 9]; `0x00F1` 0x60000 - 30000 ms
  after the renewal at seq 133.
- Torch Degeneration Hex: 370 `0x0042` [25, 999, 0, 119, 10.0]; 371-372 [6, 25, 1], [6, 25, 9]; 373
  `0x00F1` [25, 0x60c00]; 374 `0x00A2` [44, 25, -0.0043] (-1 pip). Renewed 402, 415, 427, 447, 465 (3 s).
  Removed 603: `0x0044` [25, 119]; [7, 25, 1]; [7, 25, 9]; `0x00F1` 0x60000; [44, 25, 0] - 10016 ms after
  seq 465.
- Torch Enchantment: 681 `0x0042` [25, 984, 0, 119, 30.0]; 682-683 [6, 25, 13], [6, 25, 18]; 684
  `0x00F1` [25, 0x60080]. Renewed 712, 730, 744, 756, 771 (3 s). Removed 1024: `0x0044` [25, 119]; [7, 25,
  18] only - 30000 ms after seq 771. The [7, 25, 13] and the `0x00F1` wait for the last enchantment, a
  Windborne Speed, to end at seq 1031-1036.

| torch (gadget, agent) | effect | skill id | effect id | duration | re-applied every | apply distance (client) | stop distance (`0x0047`) | `0x00F1` | `[6]` ids |
|---|---|---|---|---|---|---|---|---|---|
| (-4890, 2826), gadget 3655 | Torch Hex | 998 | 123 | 30 s | 3000 ms | ~114 | 100 (seq 81) | 0x60800 | 1, 9 |
| (-4771, 3241), gadget 3656 | Torch Degeneration Hex | 999 | 119 | 10 s | 3000 ms | ~144 | 90 (seq 392) | 0x60c00 | 1, 9 |
| (-5176, 3108), gadget 3654 | Torch Enchantment | 984 | 119 | 30 s | 3000 ms | ~139 | 81 (seq 694) | 0x60080 | 13, 18 |

Which torch gives which effect is read from where the player stood (the nearest torch at each apply is
the one in the row; the next is 460 or more away) and agrees with the Master of Magic's dialogue
("Torch of Enchantment to your left", `wiki.md` line 337).

Also in the file, not a torch: the Master of Winds (agent 194) casts Windborne Speed on the player twice
- seq 821 `0x00A0` [60, 194, 25, 160]; 858 `0x009F` [58, 194, 0]; 859 `0x00A0` [20, 25, 194, 284]; 860
`0x0042` [25, 160, 15, 142, 13.0]; 861 [6, 25, 11]; 866 `0x0027` [25, 383.04]; removed seq 947 with
[7, 25, 11] and `0x0027` 288; again seq 953-965.

### What it answers

- **The source agent: none on the wire.** As with the students, the `0x0042` has no source and nothing
  from a gadget or any agent precedes it (seq 63-75, 361-369, 659-680). No `0x0115`, `0x010E` or `0x0111`
  for the torch agents appears in the file.
- **How often:** every 3000 ms, not the wiki's "approximately every 2 seconds" (`wiki.md` lines 893,
  904). The end is one duration after the last renewal, as with the students.
- **How far:** the effect lands at a client-reported 114 to 144 units, farther than the students' 90-100;
  the torch range is at least about 140. Less sure than for the students: one approach each.
- **Hex and enchantment marks:** the first hex on a body sends [6, 1] and [6, 9] and `0x00F1` 0x800; a
  hex with degeneration adds 0x400 (seq 373, and test 29 seq 52). The first enchantment sends [6, 13] and
  `0x00F1` 0x80, and each enchantment its own [6] id (18 Torch Enchantment, 11 Windborne Speed); a
  second effect of the same class sends only its own id (seq 861), and the class marks go only with the
  last one (seq 1024 vs 1031-1034).

### Against this tree and the isle documents

- Nothing of it is in Kryta (no effect builder; see test 25). Gadgets: `0x0115` has a row
  (`Tables.rs:487`); no gadget is created on map 280 (`33-isle-of-the-nameless.md`, "Nothing on it is
  built").
- **Settles a disagreement on bit 0x400:** `rurik.md` labels it "snared, RECONSTRUCTION; set by the
  isle's 999"; `sources.md` 1.3 calls it "degen hex". Here 998 (no degeneration) sends 0x60800 and 999
  sends 0x60c00, and in test 29 Life Transfer (a degeneration hex) sends 0x60c00 with no snare: the
  recording supports "hex with degeneration".
- **Answers "a torch"** in `33-isle-of-the-nameless.md` "The recordings it still needs", and the wiki
  durations (30, 30, 10 s; "-1 Health degeneration") are confirmed.

### Open questions

1. What [6] ids 1 and 9 mean separately: both are sent for every first hex, with or without degeneration.
2. The torch's range exactly (one approach each, a 500 ms client report spacing).
3. What the twin agent of gadget 13 on each torch's point is (`arrive-and-tour.jsonl` seq 1487, 1546,
   1565).

### Proposed `recordings/index.jsonl` line

```json
{"source":"client","kind":"feature","subject":"isle-torches","path":"client/feature/isle/torches.jsonl","recorded":"2026-12-03T03:23:49.240604+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["isle","map-280","gadgets","effects","hexes","enchantments","sanitised"],"note":"the retail client on map 280, both directions, 130 s: the player stands by each of the three torches and walks away. Torch Hex 998 (seq 76, removed 322), Torch Degeneration Hex 999 (seq 370, removed 603) and Torch Enchantment 984 (seq 681, removed 1024), each a 0x0042 with no caster renewed by 0x0043 every 3000 ms; also the Master of Winds casting Windborne Speed (seq 821-866) and eight Students re-created with their own conditions (seq 545-893)."}
```

---

## Test 29 - `recordings/client/feature/isle/master-of-hexes-death.jsonl`

`started_at` 2026-12-03T03:31:55.275300+00:00; 486 records; 58.8 s (t 8.426 to 67.248, tick 646400078
to 646458921). The Master of Hexes is agent **101** (in view all along, never created); his maximum
Health 480 arrives at the player's first hit, seq 98 `0x009F` [42, 101, 480], as `sources.md` 1.2 says
retail does.

### The steps as found

1. **Walk up and attack** (seq 7-35, t 9.388-11.463): `0x003D` reports from (2010, 3683) to (2281, 3848),
   `0x0047` at seq 26; then client seq 34 `0x00C1` [101, 0] (the tool names it TRAVEL_INIT; here it
   selects the target) and seq 35 `0x0026` ATTACK_AGENT [101, 0]. The server walks the player in:
   `0x0029` to (3047, 3892) (seq 38), `0x002A` [25, 3548, 3921, 59, 59, 101] (seq 86, the destination
   with the target). No further client message until the end: the player attacks until it dies.
2. **The fight** (t 12.427-39.56). No `0x00E2`-`0x00E8` at all: the Master's casts are told by
   properties.
   - The Master's cast: `0x00A0` [60, 101, 25, skill] (cast start, caster then target); ~1.0 s later one
     batch: `0x009F` [58, 101, 0], `0x00A0` [20, 25, 101, X] (target first, X a per-skill constant: 234
     for 126, 245 for 135, 184 for 99, 284 for Windborne 160), `0x0042` on the player, `0x009F` [6, ...]
     when it is the first hex, `0x00F1`, `0x00A2` 44 on the player, and for Life Transfer `0x00A2` 44 on
     the Master. Twice `0x009F` [3, 101, 0] precedes the cast start (seq 281, 323).
   - The Master's attack: `0x0035` [101, 1.75, 1.0] once (seq 109); each swing `0x00A0` [4, 101, 25, 0],
     then `0x00A4` [101, 3478, 3917, 59, 0.044, 0, 1, 0] (a 44 ms flight, the last flag 0 - a staff or
     wand bolt in `rurik.md`'s reading), `0x00A7` [101, 1, 6], `0x00CF` [25, 2 or 3], `0x00A3` [16, 25,
     101, -f]. Nine swings, ~1.75-1.95 s apart (seq 121, 134, 150, 172, 191, 207, 230, 265, 306).
   - The player's attack: `0x00A0` [4, 25, 101, 0]; `0x009F` [8, 25, 1] once (seq 91, after the first);
     each hit `0x009F` [1, 25, 0], `0x00CF` [25, 25], `0x00A3` [16, 101, 25, -f] (1 to 5 damage).
   - Faintheartedness: `0x0035` [25, 1.33, 1.5] (seq 89, 262) at the player's next swing after it lands,
     and [25, 1.33, 1.0] (seq 246) at the next swing after it ends - not in the hex batch itself.
3. **Death** (seq 329-350, t 39.56-39.712), in one tick 646431234.
4. **Waiting dead** (t 39.56-49.643): only the Master's `0x009F` [59, 101, 0] (seq 350) and others'
   movement.
5. **The return** (seq 380-408, t 49.643-49.694), then standing (t 49.7-67.2) while the Master of Winds
   (agent 164) casts Windborne Speed on the player twice (seq 417-428, 474-484).

### Every skill the Master of Hexes uses on the player

| seq (start / land) | skill | rank | effect id | duration | 44 on player after | 44 on Master | removed |
|---|---|---|---|---|---|---|---|
| 40 / 49 | 126 Life Transfer | 13 | 130 | 11 s | -0.0304 (-7) | +0.0292 (+7 of 480) | seq 178, t 24.492 (11.0 s) |
| 69 / 83 | 135 Faintheartedness | 12 | 159 | 15 s | -0.0435 (-10, the cap) | - | seq 236, t 30.176 (15.0 s) |
| 93 / 104 | 99 Parasitic Bond | 12 | 160 | 20 s | none sent (still -10) | - | seq 302, t 36.977 (20.0 s), with `0x00A3` [55, 101, 101, +0.2125] = +102 on the Master |
| 243 / 251 | 135 Faintheartedness | 12 | 100 | 15 s | -0.0174 (-4) | - | at death, seq 340 |
| 282 / 290 | 126 Life Transfer | 13 | 159 | 11 s | -0.0435 (-10) | +0.0292 | at death, seq 334 |
| 324 / - | 99 Parasitic Bond | - | - | - | - | - | never lands: the player dies first; seq 350 [59, 101, 0] |

The first hex batch (seq 49-54): `0x0042` [25, 126, 13, 130, 11.0]; [6, 25, 1]; [6, 25, 9]; `0x00F1`
[25, 0x60c00]; [44, 25, -0.0304]; [44, 101, 0.0292]. Later hexes send no [6] and no `0x00F1`: the hexed
bits are already set. Cast times, start to land: 1015, 1000, 1015, 1000, 1031 ms; Windborne 750 ms. The
sums check: Life Transfer 7 + Faintheartedness 3 = 10 (seq 84); + Parasitic Bond 1 = 11, capped, so no
44 at seq 104; at seq 179 the Life Transfer ends and 44 becomes -4 (3 + 1); seq 237 Faintheartedness ends,
-1; and so on. Durations and amounts agree with this tree's skill files at those ranks
(`config/flavors/Vanilla/World/skills/playable/necromancer/126-Life_Transfer`, `135-Faintheartedness`,
`99-Parasitic_Bond`: 6..12 s at 13 = 11; 4..18 s at 12 = 15; heal 30..120 at 12 = 102).

### The player's Health going down

No message carries the player's Health. Starting from full (460) and applying only the `0x00A3` kind
16 fractions (x 460) and the running `0x00A2` 44 rate, the player reaches **-0.8** at the tick of seq
329 - the death: 93 Health from nine hits (12, 9, 9, 8, 10, 10, 14, 13, 8 at seq 125, 138, 154, 176, 195,
211, 234, 269, 310) and 368 from degeneration. The client is told the rate and the hits and works
Health out itself; the server's death follows its own count within the same ~35 ms.

### The death (seq 329-348, one tick)

```
329 0x00F1 [25, 0x60c10]        dead bit 0x10 on top of the hexes
330 0x009C [25, 85]             morale 85
331 0x00EE [10, -15]            attribute 10 (morale) by -15
332 0x009F [3, 25, 0]
333 0x00D0 [25]
334 0x0044 [25, 159]            Life Transfer removed
335 0x009F [41, 25, 21]         maximum Energy 21
336 0x00A2 [43, 25, 0]          Energy regeneration 0
337 0x009F [42, 25, 388]        maximum Health 388
338 0x00A2 [44, 25, 0]          Health regeneration 0
339 0x009F [32, 101, 0]
340 0x0044 [25, 100]            Faintheartedness removed
341 0x009F [7, 25, 1]
342 0x009F [7, 25, 9]
343 0x00F1 [25, 0x60010]        dead, no hexes
345 0x002D [25]                 AGENT_PLAYER_DIE
346 0x0026 [25, 4]              flags 4: a dead player
348 0x0180 text [0x0575], 5, 0, 10000      the countdown, 10 000 ms (t 39.662)
```

388 = 460 - 72, and 72 is 15 percent of 480: morale takes from base Health (480), not from this
character's 460 (`body.json` "morale": "on base Health and base Energy only", death_penalty 15 - both
agree).

Against Rurik's seven (`rurik.md` section 3, "Player death tick": F1 0x10, 9C 85, EE [10,-15], 9F 41,
A2 43 0, 9F 42, 0026 4): all seven are here in that order, and retail adds `0x009F` [3], `0x00D0`, the
removal of every effect with its [7] marks and `0x00F1`, `0x00A2` 44 = 0, `0x002D`, and the `0x0180`
countdown. aeratemark's player death (`sources.md` 1.4: F1, 9C, EE, 9F (8,a,1), [7], F1, 41, 43 0, 42,
002D, 0026 4) is closer but has `0x009F` [8, a, 1] where retail has [3, 25, 0] and `0x00D0`, and no
countdown.

**While dead** the client is told only the countdown: `0x0180` with text id 0x0575 and time 10000
(Headquarter stores it as the timer, `instance.c:139-141`). Nothing else for the player until the return.

### The return (seq 380-408, t 49.643-49.694, 10.1 s after the death)

```
380 0x017E                      countdown stop
381 0x00BA                      MISSION_STREAM_START
383 0x0025 [25, -1.0, 0.0, 1]   facing
384 0x0020 agent 14, 34, type 3, flags 0, (-6830, 4658), plane 45 ...   a type-3 agent
385 0x0111 [47786, 0, 0]
386 0x010E [47786, 1, 1]
387-392 removes (76, 90, 139) and creates (133, 86) of agents now out of / in range
393 0x002C [25, 1925.08, 6687.97, 38]        the player is put at the return point
394-400 0x0056/0x0057 definition 140, 0x00F0, 0x0020 agent 86, two 0x0161, 0x006D
401 0x00F1 [25, 0x60000]
402 0x00A2 [43, 25, 0.0314286]  Energy regeneration
403 0x009F [8, 25, 0]
404 0x00A2 [52, 25, 1.0]
405 0x009F [54, 25, 21]         Energy 21 (full)
406 0x00A2 [55, 25, 1.0]        Health +100 percent (full)
408 0x0026 [25, 5]              flags 5: a living player
```

- **Where:** (1925.08, 6687.97) on plane 38 (seq 393). The player died near (3478, 3917); the return point
  is about 3,180 units away. No source in `sources.md` or `rurik.md` places a shrine or a resurrection point on
  map 280, so this point is new; whether it is "the nearest shrine" cannot be told from one death.
- **After:** maximum Health 388 and full (55 = 1.0), Energy 21 of 21, morale 85 (no new `0x009C`), Energy
  regeneration 0.0314286. That value is exactly 0.66 / 21 in float32; 2 pips at one Energy every 3 s
  over 21 would be 0.031746, which is not what is sent.
- **Against Rurik's revive** (`[27,0]`, `[43, 0.06]`, `[52, 1.0]`, `9F [54,27,22]`, `[55, 1.0]`,
  `0x0026 [27,5]`): the same messages in the same order, plus `0x009F` [8, 25, 0] after 43, plus the
  countdown stop, `0x00BA`, the position and the area's agent stream before them. aeratemark's "E103 then
  refill" variant (`sources.md` 1.4: countdown stop, F1 0, A2 43, 9F (8, 0); A2 (52, 1.0), 9F (54, max),
  A2 (55, 1.0), 0026 5) matches the recording message for message, apart from what lies between.
- **Timing:** death to return 10.109 s (tick 646431234 to 646441343; t 39.560 to 49.643), matching the countdown's 10000.
- **Then standing:** the Master of Winds' Windborne Speed - seq 417 `0x00A0` [60, 164, 25, 160], 421-428
  [58, 164, 0], `0x00A0` [20, 25, 164, 284], `0x0042` [25, 160, 15, 157, 13.0], [6, 25, 13], [6, 25, 11],
  `0x00F1` 0x60080, `0x0027` 383.04; removed seq 467-472 (13.0 s) and cast again at 474. The Master of
  Hexes sends [48, 101, 10] and [21, 101, 21] at seq 412-413.

### What it answers

- An NPC using skills on the player is three property messages and the effect, with no skill-bar
  messages; every one of the Master's spells is a hex on the player; his attack is a projectile.
- The player's Health falls by `0x00A3` kind 16 fractions and the `0x00A2` 44 rate; the server never
  sends the number.
- The death is the 17-message tick above plus the 10 s countdown; the return puts the player at (1925,
  6688) plane 38 with full Health and Energy and 15 morale lost.
- No step was refused.

### Against this tree

- None of the fight, the death or the return is sent by Kryta. No builder exists for `0x0042`-`0x0044`,
  `0x00A0`, `0x00A3`, `0x00A4`, `0x00A7`, `0x0035`, `0x00CF`, `0x00D0`, `0x002D`, `0x00EE` (a morale
  change), `0x017E` or `0x0180` (search of `game/src` and `worldserver/src`; only the table rows exist).
  The audit's verdict rows cover `0x009C`, `0x009F`, `0x00A2` and `0x00F0` (all "ported", the load's
  forms only, `09-parity-audit.md` section 4.2); `0x009C` is sent only as 100 at the load
  (`game/src/Agents/Player.rs:222`).
- `game/src/Agents/Unit.rs` can die (`regenerate`, `:600-604`) and applies morale, but nothing turns it into
  the death tick, the countdown or the return. The load sends maximum Energy and Health from
  `worldserver.json` (`AgentHealth`, `AgentEnergy`, `AgentEnergyRegen`; defaults 400, 25, 0.0 at
  `game/src/World/WorldConfig.rs:130-132`), not from `Unit`.
- `body.json` death_penalty 15, morale on base Health, pip cap 10: confirmed. The Energy pip: retail's
  `0x00A2` 43 is 0.66/21 per second, not `seconds_per_point` 3's 0.6667/21.
- `0x0180`'s table row (`Tables.rs:594`) is String16(122), byte, dword, dword - the recording fits it
  (260 struct bytes), and its first field is a one-unit text id, 0x0575.
- New for `33-isle-of-the-nameless.md`: "an NPC hexing the player" and "the player's own death and
  resurrection on this map" are now recorded; the return point (1925, 6688, plane 38) is the first
  placement of it on map 280.

### Surprises and open questions

1. What `0x00A0` kind 20 carries (234, 245, 184, 284: one constant per skill, target first).
2. `0x00CF` [25, 2 or 3] when the player is hit and [25, 25] when it hits; `0x00D0` [25] at death.
   Rurik reads the family as adrenaline (`Tables.rs:417-418`); a warrior's adrenaline is the likely
   subject, not shown.
3. `0x009F` kinds 3, 8, 21, 32, 48, 58, 59 on the Master and the player: Rurik's "cast family" names 3,
   58, 59 finish or stop; the rest are raw.
4. The type-3 agent 14 (model 34) at (-6830, 4658) with map object 47786 (`0x0111`, `0x010E`) created in
   the return tick: what it is, and why it comes with the return.
5. Why retail's maximum Health for this character is 460 when a level 20 body is 480.
6. Why Energy regeneration is 0.66/21 rather than 2/3 per second over 21.
7. Client `0x00C1` [agent, 0] - named TRAVEL_INIT in this tree (`Tables.rs:209`) - is sent here whenever
   the target changes (to the Master, seq 34; to 0 when a targeted agent leaves view, students seq 376,
   904), which is not a travel.

### Proposed `recordings/index.jsonl` line

```json
{"source":"client","kind":"feature","subject":"isle-hexes-death","path":"client/feature/isle/master-of-hexes-death.jsonl","recorded":"2026-12-03T03:31:55.275300+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["isle","map-280","combat","hexes","death","resurrection","morale","sanitised"],"note":"the retail client on map 280, both directions, 59 s: the player attacks the Master of Hexes (agent 101, seq 35) and is hexed (Life Transfer, Faintheartedness, Parasitic Bond: seq 40-54, 69-84, 93-104, 243-252, 282-292) and shot until it dies at seq 329-348 (0x00F1 dead, morale 85, 0x002D, 0x0026 4, 0x0180 10 s countdown); the return at seq 380-408 puts it at (1925, 6688) plane 38 with full Health and Energy."}
```
