# Isle recordings of 2026-12-02: attacks, armour, the Master of Damage, a skill (checklist tests 23, 24, 27, 31)

The four retail recordings of `docs/port/27-recording-checklist.md`, "The Isle of the Nameless", tests
23, 24, 27 and 31, read message by message. All four are `recordings/client/feature/isle/*.jsonl`, made
by `tools/client/sniff-capture.py` against the retail client (header `client.sha256`
`3aa5dcde58da...d511c4`, `Gw.exe` 1.0.0.1, in all four), layer `struct`, header 4 bytes, both
directions, sanitised. Line 1 is the header, the last line is the tool's summary record.

## How the records are read

- **The struct layer, not the wire** (`docs/port/02-wire.md`, "Three kinds of capture"): every field
  is widened to four bytes, so `0x009F` is 16 bytes here and `0x0042` 24.
- **The general notice** is one message in four shapes (`docs/port/28-skill-system.md`, "The general
  notice"): `0x009F [kind, agent, int]`, `0x00A0 [kind, agent1, agent2, int]`, `0x00A2 [kind, agent,
  float]`, `0x00A3 [kind, agent1, agent2, float]`. Which agent is first is read per kind (Rurik,
  `docs/evidence/isle-of-the-nameless/rurik.md` section 3; `28-skill-system.md` disagreement #4). Kind
  meanings below are `28-skill-system.md`'s table unless said otherwise; a kind no source names is
  given raw.
- **Coded strings** in `0x005D` are read as in `docs/evidence/recordings-2026-12-02/chat.md`, "How the
  records are read" (OpenTyria `GmText.c`): the body is the units before the first `0x0000`; a word with
  `0x8000` set continues into the next; `0x0101-0x0106`, `0x010D-0x010F` are numeric parameters whose
  value is the next word minus `0x0100`.
- **FourCC allegiance** in `0x002F` and `0x0020` field 12: `0x6E6F6E63` 'nonc' (green),
  `0x6D6F6E31` 'mon1' (foe) (rurik.md section 3, `0x0020`).
- **The player is agent 25 (`0x19`) in all four files.** The agents attacked are identified by their
  definition and position in this tree's own `arrive-and-tour.jsonl` seq 1172-1189 (definitions 152,
  153, 154 created as agents 29, 30, 31 at (-5915, 2079), (-5768, 1978), (-5618, 1864)) and Preforged's
  retail snapshot (`sources.md` section 4: def 152 Suit of 60 Armor agent 29, def 153 Suit of 80 agent
  30, def 154 Suit of 100 agent 31, at the same three points).
- Damage points are `-fraction x maximum Health`; every one below comes out a whole number.
- Scripts used: Node, in the session scratchpad (not committed). No recording was changed.

Background traffic present in every file and not part of any step: `0x001E` ticks, pings, `0x002E`
rotations, the Masters of Winds (agents 63, 89, 194) casting skill 160 on the player (`0x00A0 [60,
caster, 25, 160]`, then `0x0042 [25, 160, 15, handle, 13.0]`, `0x0027` speed 383.04, `0x00F1` 0x80),
and nearby NPCs (agents 68, 93, 102, 103, 123, 125) running their own 12-s cycles of
`[60, a, 313]`/`[21, a, 557/558]`/`0x00A3 [55, a, a, +f]` (self heals) and `[6/7, a, 25]` with
`0x00A2 [44, a, -0.02917]` (a condition mark id 25 and degeneration on themselves). They are not
answers to the player.

---

## Test 23 - `practice-target.jsonl`

`started_at` 2026-12-03T03:14:28.257439+00:00; 632 records (seq 1-632); summary `seconds` 73.778,
t 8.537 to 73.463, ticks 645353187 to 645418109.

**The target is agent 29, definition 152** - the same body test 24 hits first, by position and
definition the Suit of 60 Armor. The wiki counts the suits among the practice targets ("Practice target
with, predictably, 60 armor rating", `wiki.md`), so this is a practice target, as the test asked; the
target kind called only "Practice Target" (definition 155 by `sources.md` section 4) is a different one.

### Steps

| step | seq, t | client sent | server answered |
|---|---|---|---|
| 0 (not in the test) | 98, t 21.513 | `0x8046` USE_SKILL [skill 3426, copy 0, target 0, 0] | 99-113 (t 21.615): `0x00E4 [25, 3426, 0]`; `0x00A2 [62, 25, -0.20833]` (5 energy of 24); `0x00E5 [25, 3426, 0, 20]`; `0x009F [48, 25, 3426]`; `0x009F [21, 25, 639]`; `0x0042 [25, 3426, 12, 123, 17.0]`; seven `0x003B [25, attr, base, effective]` (attrs 18, 19, 20, 25, 29, 37, 41 raised by 12); `0x009F [42, 25, 505]`; `0x00E3 [25, 3426, 0]` - all one batch. Skill 3426 is Seven Weapon Stance (`config/flavors/Vanilla/World/skills/playable/warrior/3426-Seven_Weapon_Stance`) |
| 1 attack | 124-125, t 22.528 | `0x80C1` [29, 0] and `0x8026` ATTACK_AGENT [29, 0], same tick | 129-131 (t 22.579): `0x0035 [25, 1.33, 0.67]`; `0x00A0 [4, 25, 29, 0]`; `0x009F [8, 25, 1]` |
| 1 the swings | 140-307, t 22.935-35.411 | nothing more | 15 swings, each `0x00A0 [4, 25, 29, 0]` (attack starts), then ~0.36 s later `0x009F [1, 25, 0]`, `0x00CF [25, 25]`, `0x00A3 [16 or 17, 29, 25, -f]`. Only the **first** hit (seq 140-143) also carries `0x009F [42, 29, 480]`, between `0x00CF` and the `0x00A3` |
| 1 death | 311-313, t 35.664 | - | `0x00F1 [29, 0x10]`, `0x0026 [29, 8]` (a `0x001E` between them), 250 ms after the last hit |
| 1 after | 314-315 | 314 `0x80C1` [0, 0] (t 35.714) | 315 `0x009F [8, 25, 0]` (t 35.968) |
| 2 wait | 316-632 | none | stance ends at 325-333 (t 38.606): `0x0044 [25, 123]`, seven `0x003B` back, `0x009F [42, 25, 460]`; `0x00E6 [25, 3426, 0]` at 374 (t 41.597); `0x00D0 [25]` at 517 (t 60.417) |
| 2 respawn | 554-557, t 65.695 | - | `0x00F1 [29, 0]`, `0x00A2 [55, 29, 1.0]`, `0x0026 [29, 9]` (a `0x001E` before the last) |

The 15 hits on agent 29 (max 480), points: 32, 33, 10, 28, **63c**, 20, 31, 39, **63c**, 18, **63c**,
20, 15, 17, 38 (seq 143, 153, 160, 171, 181, 193, 216, 227, 236, 249, 256, 265, 272, 283, 307; c = kind
17). Sum before the last hit 452, after it 490: the last hit (38) killed with 28 Health left, and the
sum fits **no regeneration** on the suit during the attack (no `0x00A2 [44, 29, ...]` in the file).

Swing period: (35.411 - 22.935) / 14 = **0.891 s** = 1.33 x 0.67, the values in `0x0035` (seq 129).
Attack start to hit: 344-359 ms by tick (e.g. 645367265 -> 645367609).

### What it answers

- **The client's attack message**: `0x8026 [target, 0]` preceded in the same tick by `0x80C1 [target,
  0]` (seq 124-125). On the target's death the client sends `0x80C1 [0, 0]` (seq 314).
- **The server's attack cycle**: `0x0035` (attack speed: base 1.33, modifier 0.67 under the stance),
  `0x00A0 [4, attacker, target, 0]` and `0x009F [8, attacker, 1]` at the start; per swing `[1,
  attacker, 0]`, `0x00CF [attacker, 25]` (adrenaline gained, `28-skill-system.md`), the damage, and the
  next `[4]`. Attacker first in kind 4; taker first in kinds 16/17 (`[16, 29, 25, -f]`).
- **Damage kinds**: 16 normal, 17 critical (always 63 against this suit). **No kind 10** precedes any
  damage (searched: 0 in all four files). No kind 34 follows any damage.
- **Maximum Health**: `0x009F [42, 29, 480]` arrives at the first landed hit, in the hit's batch, and
  at no other time. The Suit of 60 Armor has **480 Health**.
- **Death**: `0x00F1 [29, 0x10]` + `0x0026 [29, 8]`, nothing else: no reward `0x00EE`, no
  `0x00A2 [44]`, no `0x003E`, no `[3, ...]`, no `0x0093`.
- **Respawn**: in place, `0x00F1 [29, 0]`, `0x00A2 [55, 29, 1.0]`, `0x0026 [29, 9]`. No remove and no
  re-create. **Delay: 30.000 s by tick** (645410343 - 645380343), 30.031 s by t.
- **R31** ("enemies do not respawn unless a script says so"): this body does respawn after 30 s; on
  this map the respawn is the setup's, as R31 allows.

### Against the isle evidence

- **Confirms** `33-isle-of-the-nameless.md` and rurik.md: maximum Health at the first hit, not at
  creation (`arrive-and-tour.jsonl` seq 1180-1189 create agents 29-31 with no `[42]`); kind 16/17 taker
  first, dealer second (rurik.md "for 0x00A0 value 4, slot 1 is the attacker"); respawn in place after
  30 s (rurik.md "Practice targets respawn at 30 s +-0.011").
- **Corrects** `33-isle-of-the-nameless.md` "an NPC dies with `0x00F1` dead, `0x00A2` 44, `0x003E` and
  `0x0026` 8": the suit's death is two messages, `0x00F1` and `0x0026`. And "brought back with
  `0x00F1 [agent, 0]` then `0x0026` 9": retail puts `0x00A2 [55, agent, 1.0]` between them - the triple
  `sources.md` saw at `packets-19472` 419400-419403, and aeratemark's "E108" variant.
- **Contradicts** aeratemark's damage order (`int(10, target, skill)`, float_target, float(34)) and
  Preforged's (`158/10`, `162`, `161/34`): for a plain attack neither 10 nor 34 is sent.
- **Answers** "What is not known": the suit's Health is 480; it does not regenerate while being hit.
- **Max Health is per client and agent, not per respawn**: `armour-suits.jsonl`, recorded 94 s later
  with agent 29 alive again, sends no `[42, 29]` with its first hit (seq 75).

### Against this tree

No NPC exists in this tree (issue 58; `09-parity-audit.md` about lines 690-698). There is no handler
for `0x8026` ATTACK_AGENT or `0x8046` USE_SKILL (`Tables.rs:54`, `:86`; nothing in `game/src` outside
the table), `game/src/Combat/` is an empty `mod.rs`, and there are no builders for `0x00A0`, `0x00A3`,
`0x0026` (server), `0x0035`, `0x00CF`, `0x00D0`, `0x0042`, `0x0044`, `0x00E3`-`0x00E6` - none of them has
an audit verdict row (`sources.md` section 2). `0x009F`, `0x00A2` and `0x00F1` have builders
(`AgentPackets.rs:152`, `:181`, `:333`). `0x80C1` is read as a travel touch and answered with a log
line (`TravelHandler.rs:246-283`, audit row `0x80C1`); here it is sent before every attack with the
target and `[0, 0]` when the target dies, which is not a travel.

---

## Test 24 - `armour-suits.jsonl`

`started_at` 2026-12-03T03:16:02.568235+00:00; 445 records; summary `seconds` 51.248, t 8.438 to
51.144, ticks 645447406 to 645490109.

### Steps

| step | seq, t | client sent | server answered |
|---|---|---|---|
| 1 Suit of 60 (agent 29) | 66-67, t 19.704 | `0x80C1 [29, 0]`, `0x8026 [29, 0]` | 68 `0x0035 [25, 1.33, 1.0]`, 69 `[4, 25, 29, 0]`, 70 `[8, 25, 1]`; hit 73-75 (t 20.313) - **no `[42, 29]`** |
| | 79, t 20.870 | `0x8046 [3426, 0, 0, 0]` | 81-95 the stance batch, as in test 23 (`0x0042 [25, 3426, 12, 123, 17.0]`) |
| | 99-143 | - | 99 `0x0035 [25, 1.33, 0.67]` with the next `[4]`; hits at 106, 114, 121, 135, 143 |
| walk | 151-198 | `0x803D` moves, `0x8047` | 152 `[8, 25, 0]`; agents leave view: `0x0021` for 103, 102, 99, 117, 68, 97, 17, 70, 89, 93 (158-194); agent 49 created (160-164: `0x009B`, `0x00F0`, `0x0020`, `0x006D`) |
| 2 Suit of 80 (agent 30) | 204-205, t 28.881 | `0x80C1 [30, 0]`, `0x8026 [30, 0]` | 206 `[4, 25, 30, 0]`, 207 `[8, 25, 1]`; first hit 209-212 with `0x009F [42, 30, 480]` at 211; hits 212, 221, 230, 240, 250 |
| walk | 255-280 | moves | 256 `[8, 25, 0]`, 257 `[3, 25, 0]` (attack stopped) |
| | 303-311, t 37.959 | - | stance ends (`0x0044 [25, 123]`, `[42, 25, 460]`); 323 `0x00E6` (t 40.952) |
| | 329, t 41.307 | `0x8046 [3426, 0, 0, 0]` | 330-344 the stance again, same handle 123 |
| 3 Suit of 100 (agent 31) | 351-352, t 42.371 | `0x80C1 [31, 0]`, `0x8026 [31, 0]` | 354-355 the player walks (`0x002B`, `0x002A [25, -5618, 1864, 0, 0, 31]`), 358 `0x0035 [25, 1.33, 0.67]`, 359 `[4, 25, 31, 0]`, 360 `[8, 25, 1]`; first hit 362-365 with `[42, 31, 480]` at 364; hits 365, 374, 382, 389, 404 |
| walk | 409-434 | moves | 412 `[8, 25, 0]`, 413 `[3, 25, 0]`; 429-430 a gadget appears: `0x0020 [15, 75, 2, 1, ...]` then `0x0115 [15, 0]` |

Damage, all `0x00A3 [kind, suit, 25, -f]`, max 480 each:

| suit | seq | points (c = kind 17) | weapon rank in force |
|---|---|---|---|
| 60 (agent 29) | 75 | 2 | before the stance: Axe Mastery 4 (`0x003B` 304 shows the unstanced value 4) |
| 60 (agent 29) | 106, 114, 121, 135, 143 | 16, 63c, 63c, 63c, 33 | stance: Axe Mastery 16 |
| 80 (agent 30) | 212, 221, 230, 240, 250 | 17, 8, 16, 29, 44c | stance (applied t 20.971, ends t 37.959) |
| 100 (agent 31) | 365, 374, 382, 389, 404 | 16, 6, 6, 7, 11 | stance (re-applied t 41.358) |

Regeneration after the attack (`0x00A2 [44, suit, n x 0.004167]`): agent 29 from seq 217 (t 29.998,
5.000 s by tick after its last hit) one quantum (2/480) more every 2.0 s to 7 quanta (0.02917, seq
349, t 42.015) and no further step to the end of the file (7.9 s); agent 30 the same from seq 301
(t 37.858, 5.0 s after its last hit). One quantum is 2/H (rurik.md, property 44).

### What it answers, and the formula

The weapon is an **axe**: base attack speed 1.33 (`0x0035`, rurik.md "1.33 for sword/axe/daggers"),
the stance raises attribute 18 (Axe Mastery) from 4 to 16, and in test 27 the same player uses Cyclone
Axe and Executioner's Strike, both axe attacks. With the stance the rank is 16, so the strike level by
Rurik's rule (5 a rank to 12, then 2) is 68.

**What cannot be known from the file**: the axe's damage range and any damage modifier, the weapon's
attribute requirement, the critical-hit rule, and the suits' armour (armour is never on the wire).

Checked against Rurik's `round(roll x 1.20 x 2^((SL - AR) / 40))`, SL 68, AR 60/80/100, and the
critical hit taken as the maximum roll x sqrt 2 (rurik.md: "Property 17 is the critical hit (c near
sqrt 2)"); every normal hit under the stance on AR 60 in tests 23, 24 and 27 is included (21 values,
10..43):

| assumed axe | AR 60: range / observed | AR 80: range / observed | AR 100: range / observed | crit 60 / 80 |
|---|---|---|---|---|
| 6-28, no modifier | 8..39 / 10..43 (43 outside) | 6..27 / 8..29 (29 outside) | 4..19 / 6..16 | 55 / 39 - observed 63 / 44: **no** |
| 6-28 with +15% damage | 10..44 / 10..43 | 7..31 / 8..29 | 5..22 / 6..16 | 63 / 44 - observed 63 / 44: **yes** |

- **Weapon-independent check**: the two criticals are 63 on the 60 suit and 44 on the 80 suit. Their
  ratio, 1.432 (rounding interval 1.404-1.460), contains 2^(20/40) = 1.414: the data fit a 20-point
  armour difference between the two suits by the formula. The 100 suit gave no critical, so its armour
  is not separately checked; its five values (6..16) lie inside every range above.
- **All stanced values fit the formula with SL 68 and 60/80/100 armour** if the axe is 6-28 with a
  +15% damage modifier. The modifier is a fit, not a fact: the file does not hold the weapon.
- **The unstanced hits do not fit plain SL 20.** At Axe Mastery 4 the player hit for 2 (seq 75 here)
  and 5, 3, 3 (`master-of-damage.jsonl` seq 307, 321, 334, AR 60). SL 20 gives 4..17 (4..19 with the
  modifier); SL 0 gives 3..12. Values of 2 and 3 fit only a smaller roll (a weapon whose minimum is not
  6) or a reduction such as the "/3 for an unmet requirement" that rurik.md lists as **refuted**. Open.
- The Master of Damage (60 armour by the wiki, `wiki.md` 2.B) takes the same 63 critical as the Suit of
  60 Armor (`master-of-damage.jsonl` seq 73, 131, 144, 250): consistent with both having 60 armour.

### Against the isle evidence

- **Confirms** rurik.md's formula shape and 20-point armour steps (above) and "the client draws ... a
  critical" as kind 17; the three suits have **480 Health** each (seq 211, 364; test 23 seq 142).
- **Confirms** rurik.md "0x0115 follows if and only if field 4 = 1": seq 429-430.
- **Adds** to "What is not known" (the dummies' regeneration): none while hit; after 5.0 s without
  damage, `0x00A2 [44]` rises one quantum every 2.0 s, observed to 7 quanta and no higher within 7.9 s.
- **Adds**: `0x0035` is sent at the start of an attack when the speed changed (seq 68 at 1.0, seq 99 at
  0.67 after the stance, `master-of-damage.jsonl` seq 315 at 1.0 after it ended), not when the effect
  is applied or removed.
- **Adds**: walking away from an attack sends `[8, 25, 0]` and `[3, 25, 0]` (seq 256-257, 412-413).

### Against this tree

As test 23: nothing of it exists. The player's own maximum Health changes with the stance (`[42, 25,
505]` at 94, back to 460 at 311); this tree sends `0x009F [42]` only at load.

---

## Test 27 - `master-of-damage.jsonl`

`started_at` 2026-12-03T03:27:30.396738+00:00; 411 records; summary `seconds` 41.004, t 8.286 to
40.772, ticks 646135109 to 646167593.

**Step 1 sends no talk.** The Master of Damage is a foe ('mon1' until /bow), so clicking him is an
attack: the first client message, `0x8026 [92, 0]` (seq 9, t 10.772), is the start of the test, and no
dialogue or interact message is sent anywhere in the file (client messages:
`0x8026`, `0x8046`, `0x8027`, `0x8064`, `0x80C1`, `0x803D`, `0x8047` only). The Master is agent **92**,
created before the file starts; the two Adjacent targets beside him are agents 91 and 96 (first hit
in the file at seq 56 and 61; Preforged's snapshot has two Adjacent at the Master, `sources.md`
section 4).

### Steps

| step | seq, t | client sent | server answered |
|---|---|---|---|
| 2 attack | 9, t 10.772 | `0x8026 [92, 0]` (no `0x80C1` before it) | 11 `0x002A [25, -2000, 3233, 0, 0, 92]` (walk to him), 39 `0x0028 [25]` |
| | 18, t 11.634 | `0x8046 [3426, 0, 0, 0]` | 19-33 stance batch (handle 150) |
| | 35-43 | - | `0x0035 [25, 1.33, 0.67]`, `[4, 25, 92, 0]`, `[8, 25, 1]`; first hit 40-43: `[1, 25, 0]`, `0x00CF [25, 25]`, **`0x009F [42, 92, 590]`**, `0x00A3 [16, 92, 25, -0.02203]` (13) |
| Cyclone Axe | 45, t 12.548 | `0x8027 [330, 0, 92, 0]` | 46 `0x00E4 [25, 330, 0]`, `[8, 25, 0]`, `[8, 25, 1]`; 50-51 (t 12.752) `0x00A2 [62, 25, -0.20833]`, `0x00A0 [50, 25, 92, 330]`; 53-63 (t 13.106) `0x00E5 [25, 330, 0, 4]`, `[46, 25, 0]`, then per foe `0x00CF [25, 25]` + (first hit) `[42, foe, 480]` + `0x00A3 [16, foe, 25, -f]` for 91 (32), 92 (31), 96 (61); `0x00E3 [25, 330, 0]` |
| Whirlwind Attack | 85, t 15.486 | `0x8027 [2107, 0, 92, 0]` | 86-91 `0x00E4`, `[8, 25, 0]`, `[3, 25, 0]`, **`0x00D2 [25, 2107, 0]`**, `[50, 25, 92, 2107]`, `[8, 25, 1]`; 93-101 `0x00E5 [.., 1]`, `[46]`, three `0x00CF` + `0x00A3` (91: 44, 92: 64, 96: 31), `0x00E3`; 116 `0x00E6` exactly 1000 ms after `0x00E5` |
| Executioner's Strike | 108, t 16.653 | `0x8027 [336, 0, 92, 0]` | 109-114 `0x00E4`, `[8,0]`, `[3,0]`, `0x00D2 [25, 336, 0]`, `[50, 25, 92, 336]`, `[8,1]`; 118-122 `[46, 25, 0]`, `0x00CF`, `0x00A3 [16, 92, 25, -0.10169]` (60), **`0x00A0 [20, 92, 25, 600]`**, `0x00E3` - **no `0x00E5`/`0x00E6`** (no recharge) |
| For Great Justice! | 156, t 20.406 | `0x8046 [343, 0, 0, 0]` | 157-164 `0x00E4`, `[62, 25, -0.20833]`, `0x00E5 [25, 343, 0, 45]`, `[48, 25, 343]`, `[21, 25, 593]`, **`0x00A5 [25, 0x662C]`** (speech bubble, one text word), `0x0042 [25, 343, 0, 148, 20.0]`, `0x00E3`. From seq 167 every `0x00CF` is `[25, 50]` |
| more attacks and skills | 173-334 | `0x8027` 330 (182), 2107 (202), 336 (229, 272) | the same shapes; stance ends at 295-303 (t 28.727); 315 `0x0035 [25, 1.33, 1.0]` |
| 3 `/bow` | 338, t 31.825 | `0x8064 [agent 92, "/BOW"]` (UTF-16 `2f00 4200 4f00 5700`, not masked) | see "/bow" below |

**The Master's reports**, each `0x005D` then `0x005F [92, 11, sender name]` (channel 11, Group/Team;
`ChatPackets.rs:73`), no speech bubble:

| seq, t, tick | `0x005D` body | wiki quote (`wiki.md` 2.B, Master of Damage) |
|---|---|---|
| 103-104, 16.349, 646143156 | `0x8101 0x451D` + `0x0101 0x0125` -> **37** | "You are averaging <number> damage per second in the last 5 seconds." |
| 175-176, 21.370, 646148156 | `0x8101 0x451D` + 47 | same |
| 259-260, 26.346, 646153156 | `0x8101 0x451D` + 63 | same |
| 329-330, 31.369, 646158156 | `0x8101 0x451D` + 29 | same |
| 349-350, 32.334, 646159156 | `0x8101 0x451C` + `0x0101 0x045F` **863**, `0x0102 0x0115` **21**, `0x0103 0x0129` **41** | "You did <number> damage over <number> seconds, for an average of <number> damage per second." |
| 401-402, 40.364, 646167156 | `0x8101 0x451E` + `0x0101 0x0191` **145**, `0x0102 0x010C` **12** | "Your best damage in a single second was <number>, done at <number> seconds." |

The reports are exactly 5000 ms apart by tick; the clock they imply started at tick ~646138156
(t ~11.35), between the attack order (seq 9) and the first hit (seq 43), where no message is sent.

Checked against the hits on agent 92 (21 hits; 91 and 96 excluded): 5-s windows ending at each report
hold 188, 239, 317 and 116 points; floor(x / 5) = 37, 47, 63 - matching the first three - and 23 for
the fourth, which was reported as **29** (116 / 4 = 29; only four of that window's five seconds hold a
hit). The total, 13+31+63+17+64+60+63+63+38+15+31+53+92+63+63+15+43+65+5+3+3 = **863**, matches; 863 /
21 = 41.1 -> **41**; the best second, ticks 646149156-646150156, holds 53 (seq 196) + 92 (seq 219) =
**145**, at second 12 of the test. The wiki's "Damage against the two Adjacent targets ... is not
counted" is confirmed: the total includes none of their 8 hits.

**The heal before lethal damage** (seq 219-220, t 23.351): the Master had 79 left (590 - 511); the
critical Whirlwind hit `0x00A3 [17, 92, 25, -0.15593]` (92) is sent whole, then in the same batch
`0x00A2 [55, 92, 1.0]` - a full heal. No `0x00F1` dead, no `0x0026`, and no "Death occurred" quote.

**`/bow`**:

- seq 339-340 (t 31.927, 78 ms after the client): `0x005D [0x0797, 0x010D, 0x0101]` (#1687 with
  parameter 1) and `0x005E [1, 6]` (player 1, channel 6 Emote): the emote line. The same template as an
  outpost `/bow` (`chat.md`, test 4, seq 1482-1483: `[0x0797, 0x010D, 0x0134]` with player 52).
- seq 341-343 (t 32.030): `[8, 25, 0]`, `[22, 25, 0x3003D184]` (the same value as the outpost bow,
  `chat.md`), `[8, 25, 1]`; 357 (t 32.893) `[8, 25, 0]`.
- seq 348-353 (t 32.334, the next 1-s step of the Master's clock): `0x009F [65, 92, 0]`, the total
  report (349-350), `0x00A2 [55, 92, 0.44068]` - a heal of exactly the 260 points taken since the
  lethal-damage heal (63+63+15+43+65+5+3+3) - and `0x002F [92, 'nonc']`. The client answers
  `0x80C1 [0, 0]` and `0x80C1 [92, 0]` (354-355).
- seq 400-405 (t 40.364, **8000 ms** after by tick): `0x009F [65, 92, 0]`, the best-second report,
  `0x00A2 [55, 92, 0.0]`, `0x002F [92, 'mon1']`; client again `0x80C1 [0, 0]`, `[92, 0]` (406-407).

### What it answers

- A body that does not fight back: the Master sends no attack, skill or effect message in 30 s.
- His Health is **590** (seq 42, at the first hit; the wiki's 590 confirmed). His armour fits 60 (the
  same 63 critical as the Suit of 60 Armor).
- His report is chat: `0x005D` coded line (string ids `0x8101 0x451D/0x451C/0x451E`, numbers as
  parameters) + `0x005F [92, 11, name]`, every 5.000 s while the test runs.
- `/bow` sends `0x8064 [target agent, "/BOW"]`; it is answered with the emote line and the bow
  animation to the player, the total line 0.4 s later at the Master's next second, a heal of the damage
  he took, and his allegiance turned to 'nonc'. The best-second line follows 8.000 s later together
  with 'mon1' again. The wiki's last quote ("Death occurred after ...") is not sent: he did not die.
- **R112** (an emote writes a chat line): confirmed on the isle too (seq 339-340).

### Against the isle evidence

- **Confirms** rurik.md: "The /bow report rides 0x5D"; `0x005E` channel 6 for the emote
  (`ChatPackets.rs:232` already cites the same five bytes from Rurik).
- **Confirms** `28-skill-system.md` for attack skills: `0x00E4` at the order, kind 50 [actor, target,
  skill], `0x00E5` at the hit with kind 46, the damage, `0x00E3` in the same batch; a skill with no
  recharge (Executioner's Strike) gets no `0x00E5`/`0x00E6`; `0x00E6` = `0x00E5` + recharge (1000 ms
  for Whirlwind, seq 93/116). And the adrenaline trio: `0x00CF [25, 25]` per hit, doubled to 50 under
  For Great Justice!, `0x00D2 [agent, skill, 0]` when an adrenal skill is used (2107, 336), and
  `0x00D0 [25]` once, in test 23 at seq 517, exactly 25.000 s by tick after the last hit.
- **Settles** `28-skill-system.md` disagreement #7 (the fields of `0x8027`): `[330, 0, 92, 0]`,
  `[2107, 0, 92, 0]`, `[336, 0, 92, 0]` - skill, copy, target, call. This tree's table row
  (`Tables.rs:55`) puts an agent first; the recording does not.
- **Adds**: an energy attack skill's `[62]` and `[50]` come in a second batch 141-407 ms after
  `0x00E4` (seq 50-51, 187-188), not with it; an adrenal skill's `0x00E4` batch has `[3, 25, 0]` and
  `0x00D2` instead of `[62]`.
- **Adds**: no kind 10 before skill damage either (Cyclone Axe, Whirlwind Attack, Executioner's
  Strike all land without it). Executioner's Strike adds `0x00A0 [20, 92, 25, 600]` after its damage
  (kind 20, visual on the recipient, taker first).
- **Answers** for `33-isle-of-the-nameless.md` "What is not known": the Master's Health and his
  report's exact wire; the Adjacent targets have 480 Health (seq 56, 61).

### Against this tree

- No Master, no attack, no skill, no report: nothing of steps 2-3 can happen (as test 23).
- `/bow` here reaches `answer_chat_message`'s slash branch: `bow` is not in
  `config/flavors/Vanilla/Server/commands.json`, so it is "not a command this world has; nothing is
  sent" (`ChatHandler.rs:125-145`, R111). Retail sends the emote line (`0x005D` + `0x005E [1, 6]`)
  and `[8]`/`[22]`/`[8]` - also missing in an outpost (`chat.md`, test 4).
- `0x005F` CHAT_MESSAGE_NPC has a table row (`Tables.rs:305`, `[agent, dword, String16(8)]`) and no
  builder; `0x002F` (`Tables.rs:257`), `0x00A5` and `0x00D2` likewise have no builder.
- `0x8064`'s agent field (`Tables.rs:116`) carries the current target (92) here; the handler does not
  read it.

---

## Test 31 - `own-skill.jsonl`

`started_at` 2026-12-03T03:40:22.924404+00:00; 289 records; summary `seconds` 41.372, t 8.633 to
41.288, ticks 646907953 to 646940640.

The skill is **2058 Putrid Bile** (Necromancer hex spell: 10 Energy, 1 s activation, 12 s recharge,
5...25 s, 1...3 Health degeneration; `config/.../necromancer/2058-Putrid_Bile`), on agent 29 (the Suit
of 60 Armor, by its id; this file has no create to confirm it). The player's energy fraction differs
from tests 23-27 (10 Energy = 0.15873 = 10/63, there 5/24), so this is very likely another character
on the same agent id 25; its maximum Energy is not sent in the file.

### Steps

| step | seq, t, tick | client sent | server answered |
|---|---|---|---|
| target | 10, t 10.66 | `0x8026 [29, 0]` (then a move, 16, and `0x8047`, 25) | 11-12 `[4, 25, 29, 0]`, `[8, 25, 1]`; 19-20 `[8, 25, 0]`, `[3, 25, 0]` (the move cancels it, no hit) |
| 1 use | 50, t 12.790, 646912109 | `0x8046 [2058, 0, 29, 0]` | 51-54 (646912187): `0x00E4 [25, 2058, 0]`, `0x00A2 [62, 25, -0.15873]`, `0x00A0 [60, 25, 29, 2058]`, `[8, 25, 1]` |
| 1 lands | 65-73, t 13.855, 646913187 (+1000 ms) | - | `0x00E5 [25, 2058, 0, 12]`, `[58, 25, 0]`, `0x00A0 [20, 29, 25, 1728]`, `[6, 29, 1]`, `[6, 29, 9]`, `0x00F1 [29, 0x0C00]`, `0x00A2 [44, 29, -0.0125]`, `[8, 25, 0]`, `[8, 25, 1]` |
| 1 aftercast | 81-82, t 14.615, 646913937 (+750 ms) | - | `0x00E3 [25, 2058, 0]`, `[8, 25, 0]` |
| 2 recharge | 161, t 25.861, 646925187 | - | `0x00E6 [25, 2058, 0]`: exactly 12000 ms after `0x00E5` |
| 2 hex ends | 220-223, t 34.845, 646934171 | - | `[7, 29, 1]`, `[7, 29, 9]`, `0x00F1 [29, 0]`, `0x00A2 [44, 29, 0]`: 20984 ms after the hex landed |
| after | 277, t 39.867 | - | `0x00A2 [44, 29, +0.00417]`: the suit's regeneration ramp, 5.0 s after the hex ended |

### What it answers

- **The client's skill message**: `0x8046 [skill, copy, target, call]` = `[2058, 0, 29, 0]`.
- **The skill cycle** (`0x00E2`-`0x00E8`): `0x00E4` at the order (+78 ms), `0x00E5` at the end of the
  1-s activation with the recharge 12, `0x00E3` one aftercast (750 ms) later, `0x00E6` 12.000 s after
  `0x00E5`. No `0x00E2`, `0x00E7` or `0x00E8`.
- **Energy**: `0x00A2 [62, 25, -0.15873]` with `0x00E4`, a negative fraction of maximum Energy.
- **Kinds**: 60 [caster, target, skill] at the start; 58 [caster, 0] finished; 20 [**target**, caster,
  1728] the visual on the recipient. Caster first in 60, taker first in 20 - Rurik's per-kind reading.
- **The effect on an NPC**: no `0x0042`/`0x0044` (those are for the player's own effects: the stance
  and For Great Justice! in tests 23-27 go to agent 25). The foe gets marks `[6, 29, 1]` and
  `[6, 29, 9]` (and `[7, ...]` off), the state word `0x0C00` (0x800 hexed + 0x400 degeneration hex),
  and its degeneration as `0x00A2 [44, 29, -0.0125]` = -3 quanta of 2/480. No damage message is sent
  for the degeneration.
- **Duration and rank**: 20.984 s and -3 quanta fit Putrid Bile at rank 12 (5 + 20 x 12/15 = 21 s;
  1 + 2 x 12/15 = 2.6 -> 3). The rank itself is not on the wire for a foe.

### Against the isle evidence

- **Confirms** rurik.md: "On a foe, 0x0042 is not sent but [6] still is"; the status bits 0x800 and
  0x400 (rurik.md marks 0x400 "RECONSTRUCTION; set by the isle's 999" - here it is set by a
  degeneration hex the player cast); `0x00E6 = 0x00E5 + recharge`; `28-skill-system.md` "every hex
  sends 1 and a second id by the skill's profession": 1 and **9** for a Necromancer hex (rurik.md knows
  four professions; this adds or confirms Necromancer = 9).
- **Adds**: the cast's order is E4 batch [E4, 62, 60, 8=1] -> E5 batch [E5, 58, 20, marks, F1, 44, 8=0,
  8=1] -> E3 batch [E3, 8=0], 1000 and 750 ms apart.

### Against this tree

None of it is sent: no `0x8046` handler, no `0x00E3`-`0x00E6`, `0x00A0` builders or skill cast
(`game/src/Skills/` holds the JSON skill factory only: `Catalog.rs`, `Factory.rs`, `Record.rs` ...).

---

## Surprises and open questions

1. **Test 23's practice target is a suit** (agent 29 = definition 152), so the kind named only
   "Practice Target" (definition 155) has no recording of its own; nothing says it behaves differently.
2. **Test 27's test starts with the first attack**: no message marks a talk, because talking to a foe
   is attacking it.
3. **The fourth 5-s report is 29**, where floor(116 / 5) = 23; 116 / 4 = 29 fits an average over the
   seconds that held damage, but the first three reports fit / 5 (every one of their seconds held a
   hit). One reading, not a source.
4. **Unstanced hits of 2, 3, 3, 5** at Axe Mastery 4 do not fit Rurik's formula with SL 20 and a 6-28
   axe; the weapon and its requirement are not in the files.
5. **`0x009F` kinds 22 and 65**: 22 carries `0x3003D184` at the bow (and `0x313AC9D1`/`0x3036F616` for
   agents 194 and 89 elsewhere); 65 `[65, 92, 0]` precedes each of the Master's /bow lines. No source
   names 65.
6. **The player's state word carries 0x60000** in tests 23-27 (`0x00F1 [25, 393344]` = 0x60080 with
   Windborne Speed, 393216 = 0x60000 without; test 23 seq 206, 350) and not in test 31 (`[25, 128]`,
   `[25, 0]`). Rurik's bit table stops at 0x1000.
7. **The warrior's maximum Health rises 460 -> 505 with Seven Weapon Stance** (`[42, 25, 505]`, test
   23 seq 112), which the skill's text does not say; and Swordsmanship (20) reads base 0, effective 4
   without the stance (`0x003B [25, 20, 0, 4]`). Not explained by any source read.
8. **`0x80C1`** precedes every attack with the target and is sent as `[0, 0]` when the target dies or
   turns friendly (test 23 seq 314; test 27 seq 354-355, 406-407): a target notice, not only a travel
   touch. This tree names and handles it as TRAVEL_INIT.
9. **Kind 8 is 1 while attacking or casting and 0 when it ends** - the opposite of the "may not act"
   wording in `28-skill-system.md`. The meaning needs a source.
10. **`0x00A2 [55, 92, 0.0]`** with the 8-s line: a zero heal. Why it is sent is not known.
11. The Master's 'nonc' after /bow and 'mon1' 8 s later: is 'mon1' his state before the test was
    started (his create is not in the file)?

---

## Proposed `recordings/index.jsonl` lines

```json
{"source":"client","kind":"feature","subject":"isle","path":"client/feature/isle/practice-target.jsonl","recorded":"2026-12-03T03:14:28.257439+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["isle","map-280","attack","damage","max-health","npc-death","npc-respawn","seven-weapon-stance"],"note":"map 280, 74 s: the player (agent 25, axe) kills agent 29, the Suit of 60 Armor (def 152, not a Practice Target): 0x8026 at seq 125, 15 hits of 0x00A3 kind 16/17, max Health 480 only with the first hit (seq 142); death 0x00F1 0x10 + 0x0026 8 at seq 311-313; respawn 0x00F1 0 + 0x00A2 [55, 29, 1.0] + 0x0026 9 at seq 554-557, 30.000 s later by tick."}
{"source":"client","kind":"feature","subject":"isle","path":"client/feature/isle/armour-suits.jsonl","recorded":"2026-12-03T03:16:02.568235+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["isle","map-280","attack","damage","armor","critical","regeneration"],"note":"map 280, 51 s: five or six axe hits each on the Suits of 60, 80 and 100 Armor (agents 29, 30, 31; hits at seq 75-143, 212-250, 365-404) under Seven Weapon Stance; criticals 63 and 44 on 60 and 80 armour; 480 Health each; the suits' 0x00A2 kind 44 regeneration ramp from seq 217."}
{"source":"client","kind":"feature","subject":"isle","path":"client/feature/isle/master-of-damage.jsonl","recorded":"2026-12-03T03:27:30.396738+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["isle","map-280","master-of-damage","attack-skill","adrenaline","npc-chat","emote","bow"],"note":"map 280, 41 s, the dialogue start not included: the player attacks the Master of Damage (agent 92, 590 Health, seq 42) with axe attacks and skills 330, 2107, 336, 343; his 5-s reports 0x005D + 0x005F at seq 103, 175, 259, 329; heal before lethal at seq 219-220; /bow 0x8064 at seq 338, emote 339-340, total report 349 (863 damage, 21 s, 41), allegiance nonc at 353, best second (145 at 12 s) and mon1 8 s later at 401-405."}
{"source":"client","kind":"feature","subject":"isle","path":"client/feature/isle/own-skill.jsonl","recorded":"2026-12-03T03:40:22.924404+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["isle","map-280","skill","hex","skill-cycle","npc-effect"],"note":"map 280, 41 s: the player casts Putrid Bile (2058) on agent 29: 0x8046 at seq 50, 0x00E4 + energy at 51-54, 0x00E5 + marks [6, 29, 1/9] + 0x00F1 0x0C00 + degeneration 0x00A2 44 at 65-71, 0x00E3 at 81, 0x00E6 12.000 s later at 161, the hex's end at 220-223 after 21 s; no 0x0042/0x0044 for the foe."}
```
