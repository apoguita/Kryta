# Chat recordings of 2026-12-02 (checklist tests 1 to 5)

The five retail recordings of `docs/port/27-recording-checklist.md`, "Chat", read message by message.
All five are `recordings/client/feature/chat/*.jsonl`, made by `tools/client/sniff-capture.py` against
the retail client (header `client.sha256` `3aa5dcde58da...c4`, `Gw.exe` 1.0.0.1, in all five), layer
`struct`, header 4 bytes, both directions, sanitised.

## How the records are read

- **The struct layer, not the wire** (`docs/port/02-wire.md`, "Three kinds of capture"): every field is
  widened to four bytes. So `0x0061` and `0x005E` are 12 bytes here - `u32 header, u32 player, u32
  channel` - where the wire carries `[u16 player, u8 channel]`, 5 bytes (`game/src/Server/Packets/ChatPackets.rs`,
  `Rurik/studies/chat/FINDINGS.md:36-41`).
- **`0x005D` is a 122-unit buffer**, 248 bytes. The client copies the body and ends it with one
  `0x0000`; everything after that is left-over bytes of the same buffer. Proof: in
  `channels-outpost.jsonl` seq 1139 units 2-3 are `0x000B 0x0000`, which are exactly the channel dword
  of the `0x0061` struct at seq 1138, and units 4 on are the tail of the `0x005D` at seq 1137. Below, a
  body is the units **before the first `0x0000`**.
- **Coded-string words** are read with OpenTyria's `GmText.c`: `0x0107` literal mark, `0x0108` the
  wrapper, `0x0001` `TERM_INTERMEDIATE`, `0x0101-0x0106` and `0x010D-0x010F` numeric parameters
  (`GmText.c:3-30`), a numeric value written as `0x0100 + n` (`WORD_VALUE_BASE`, `GmText.c:8`), and a
  word with `0x8000` set continuing into the next (`WORD_BIT_MORE`, `GmText.c:9`). A string id is
  given as the raw word and, in Rurik's notation, `#(word - 0x100)` (`FINDINGS.md:264`: `0797` = `#1687`).
  What text a string id renders is in the client's archive and is **not** known here.
- **`0x8064` (CtoS, header 100)** is `{u32 header, u32 agent, u16 text[138]}`, 284 bytes
  (`research/Headquarter/code/client/chat.c:275-296`); the first text unit is the channel mark. The
  sanitiser zeroes a UTF-16 run of 6 units or more (`masked` is `[byte offset, byte length]`), so
  short lines stay readable and longer ones do not.
- Channels are OpenTyria's enum (`research/OpenTyria/code/OpenTyria/GmChat.h:3-20`): 3 All, 6 Emote,
  10 Global, 11 Group (Team), 12 Trade, **13 Advisory**, 14 Whisper.

---

## Test 1 - `channels-outpost.jsonl`

`started_at` 2026-12-03T02:13:19.248850+00:00; 1,752 records; 49.6 s (summary `seconds` 49.612). An
outpost with other players present (`0x0059`, `0x0020` and `0x005A` for other players through the file).
The speaker's own player id is **36 (`0x24`)**: every echo of the speaker's own line is tagged with it.

**The owner typed the channel's name, not `hello`**: the bodies read `all`, `trade`, `team`.

| step | seq, t | client sent | server answered (all within 51-103 ms) |
|---|---|---|---|
| 1 All | 368, t 18.341 | `0x8064` agent 0, text `!all` (`21 61 6c 6c`) | 370 `0x005D` [`0x0108 0x0107` `a l l` `0x0001`]; 371 `0x0061` [player 36, channel **3**] |
| 2 Trade | 714, t 29.528 | `0x8064` agent 0, text masked (6 units, `$trade`, bytes 8-19) | 716 `0x005D` [`0x0108 0x0107` `t r a d e` `0x0001`]; 717 `0x0061` [36, **12**] |
| 3 Team | 1133, t 40.525 | `0x8064` agent 0, text `#team` | 1137 `0x005D` [`0x0108 0x0107` `t e a m` `0x0001`]; 1138 `0x0061` [36, **11**]; then 1139 `0x005D` [**`0x087B`**] (`#1915`, one word, no parameter); 1140 `0x005E` [36, channel **13**] |

Nothing else chat-shaped answers any step. The party traffic at seq 1153-1157 (`0x00B0`, `0x00B1`,
`0x005A` for player `0x48`, `0x0021`) is another player leaving and is not an answer.
Background, not a step: seq 280 `0x00A5` speech bubble for agent `0x12` (an NPC's coded line, the
same body is seen in the other files).

### What it answers

- **The server's answer per channel** is the speaker's own line echoed back: a `0x005D` body in the
  same framing for all three channels (`0x0108 0x0107 text 0x0001`), then `0x0061` [own player id,
  channel], with channel 3 for `!`, 12 for `$`, 11 for `#` (seq 370-371, 716-717, 1137-1138). Trade and
  Team bodies use the `0x0108` wrapper too, which `ChatPackets.rs` calls "the All-chat body wrapper".
- **R108 (Team chat alone):** confirmed. The Team line is accepted and echoed (seq 1137-1138), and
  then a second, separate server line follows: body `0x087B` committed by `0x005E` on channel 13,
  Advisory, about the speaker (seq 1139-1140). That is the notice. Its wording is string `#1915`'s.
- **R110 (All chat):** the line is echoed to the speaker; whether the other players received it
  cannot be seen from one client. No notice follows an All or Trade line here, where other players
  were present (contrast throttle.jsonl, below, where an All line in an empty outpost gets the
  same `0x087B` notice).
- **R109:** Trade is accepted in an outpost (seq 716-717).

### Against this tree

`answer_chat_message` (`game/src/Handlers/ChatHandler.rs:77-125`; audit row `0x8064`, ported; rows
`0x005D`, `0x0061`, ported) sends exactly the echo pair for `!`, `$` and `#`: the same body framing
(`ChatPackets.rs:all_chat_body`) and the same channels 3, 12, 11 (`ChatHandler.rs:102-106`). The
recording confirms that part. Differences:

1. **No Advisory notice.** Kryta never sends `0x005D [0x087B]` + `0x005E [player, 13]`; it has no
   channel-13 constant at all (`ChatPackets.rs` defines 3, 6, 7, 10, 11, 12). `docs/port/08-rules-coverage.md`
   R108 says "no notice is sent".
2. **Team goes to the whole copy.** Kryta broadcasts a `#` line to everyone in the map
   (`ChatHandler.rs:115`); retail's other clients are not visible here, but the notice says retail
   delivered it to nobody.

---

## Test 2 - `whisper.jsonl`

`started_at` 2026-12-03T02:16:41.401423+00:00; 5,420 records; 123.3 s. An outpost with other players.

**Four whispers were sent.** Every one is a `0x8064` whose text is
entirely masked, so the target name and the line are not readable; only their lengths are.

| # | seq, t | client sent | server answered |
|---|---|---|---|
| 1 | 985, t 25.095 | `0x8064` agent 0, one masked run of 29 units (bytes 8-65) | 991, t 25.197: one `0x000E`, 1,036 bytes, **redacted** (`data` null, `redacted: "utf16-name-header"`) |
| 2 | 2208, t 45.402 | `0x8064` agent 0, masked run of 33 units (bytes 8-73) | 2209, t 45.554: one `0x000E`, 1,036 bytes, redacted |
| 3 | 3350, t 67.186 | `0x8064` agent 0, 6 masked units, one unmasked unit `0x00ED` at unit 6, 21 masked units | 3351, t 67.237: one `0x000E`, 1,036 bytes, redacted |
| 4 | 3799, t 78.298 | `0x8064` agent 0, 6 masked units, `0x00ED` at unit 6, 27 masked units | 3801, t 78.401: one `0x000E`, 1,036 bytes, redacted |

No `0x005D`, `0x005E` or `0x0061` appears anywhere in the file, and no other message answers a
whisper. Whispers 3 and 4 share the unmasked unit `0x00ED` at the same place; why the masker split that
run is not known.

`0x000E` is `GAME_SMSG_FRIENDLIST_MESSAGE` (`game/src/Server/Protocol/Tables.rs:224`: `Dword, Dword,
String16(256), String16(256)`, declared 1,042). The struct size 1,036 = 4 + 4 + 4 + 512 + 512 matches
Headquarter's reader exactly (`research/Headquarter/code/client/game.c:442-492`: `int32 type, int32
unk2, u16 subject[256], u16 message[256]`), which reads `type` **2 as "outgoing whisper"** (the
sender's own copy) and **54 as "player is not online"**. The whisper is sent as `"target,message`
(`Headquarter/code/client/chat.c:298-330`), on the game connection.

### What it answers

- **How a whisper is sent:** `0x8064` with the `"` mark, on the game connection (seq 985, 2208, 3350,
  3799), and each is answered by exactly one `0x000E` 50-152 ms later. Retail sends no chat-line pair for
  a whisper.
- **R106 (offline) and the unknown name:** **not answerable from this file.** The sanitiser drops the
  whole `0x000E` record, so its `type` dword - the one field that would tell an echo (2) from "not
  online" (54) - is gone. All four answers have the same size and the same timing, so nothing else
  separates them.
- **R107:** not testable from one client.

### Against this tree

Kryta reads the `"` mark and **ignores it** (`ChatHandler.rs:194-200`, "ignored, as the reference
ignores it"); `docs/port/08-rules-coverage.md` R106/R107 "not started". Retail answers every whisper
with `0x000E`. Kryta has no builder for `0x000E` and the audit has no row for it (only the table row).

---

## Test 3 - `commands-and-emote.jsonl`

`started_at` 2026-12-03T02:19:24.966613+00:00; 1,843 records; 51.7 s. An outpost (the same rotating
agents `0x13`-`0x1B` as test 1). The speaker's player id is **52 (`0x34`)**, its agent **`0x35`**
(the agent the move at seq 1330 moves, seq 1339/1345).

| step | seq, t | client sent | server answered |
|---|---|---|---|
| 1 `/nonsense` | 326, t 18.937 | `0x8064` agent 0, text masked (9 units, bytes 8-25) | 327, t 19.038: **`0x0106` [4]** - header 262, one dword, value 4. Nothing else. |
| 2 `/dance` | 795, t 28.476 | `0x8064` agent 0, text masked (6 units) | 804 `0x005D` [**`0x079D`** (`#1693`), `0x010D`, `0x0134`]; 805 `0x005E` [52, channel **6** Emote]; 806 `0x009F` [attr **`0x1C`**, agent `0x35`, value `0x31939CBB`]; 807 `0x009F` [attr **8**, agent `0x35`, value **1**] (t 28.578-28.681) |
| 2 stop | 1330, t 37.220 | `0x003D` move to a point; 1334 `0x0047` | 1336, t 37.270 `0x009F` [attr 8, agent `0x35`, value **0**], then the move (1338 `0x0025`, 1339 `0x0029`) |
| 3 `/bow` | 1481, t 41.333 | `0x8064` agent 0, text `/bow` | 1482 `0x005D` [**`0x0797`** (`#1687`), `0x010D`, `0x0134`]; 1483 `0x005E` [52, 6]; 1484 `0x009F` [attr **`0x16`**, agent `0x35`, value `0x3003D184`]; 1485 `0x009F` [attr 8, `0x35`, 1]; then, with no client message, 1545 t 42.401 `0x009F` [attr 8, `0x35`, 0] |

Not a step: seq 1655-1658, t 45.547, another player (player 28, agent `0x8C`, joined at seq 852) gets
`0x009F` [attr `0x14`, 7] and [attr `0x15`, `0x99`], then `0x005D` [`0x0817` (`#1815`), `0x010D`,
`0x011C`] and `0x005E` [28, channel **10** Global]. The parameter is that player's id (`0x011C` = 28).

### What it answers

- **R111 (unknown command):** no chat line is sent (no `0x005D`/`0x005E` after seq 326), so "no
  error line" holds. **But the server is not silent:** it sends `0x0106` with the dword 4 (seq 327),
  the only recording of that header in `recordings/`. No source names `0x0106` or its value
  (`Tables.rs:472` is `name: None`, `Status::Unnamed`; ASURA's `packets.rs:790` the same).
- **R112 (emote):** an emote is a server line: a template body whose numeric parameter (`0x010D`) is
  the emoting player's id (`0x0134` = `0x100 + 52`, and the tag says 52), committed by `0x005E` on
  channel 6. This matches Rurik's loopback `/bow` (`FINDINGS.md:264`: `0797 010D 0101`, player 1) word
  for word, with this capture's player id. The animation is carried on the agent: `0x009F` attr `0x1C`
  (dance) or `0x16` (bow) with a 32-bit value whose meaning no source gives, and attr 8 set to 1 for
  the emote's duration. Headquarter names attr 8 `AG_ATTR_FREEZE_PLAYER` (`agent.c:6`); 0x16 and 0x1C
  are not named there. Attr 8 returns to 0 when the player moves (seq 1336, 50 ms after the move
  request, before the move is answered) or by itself after a bow (seq 1545, 1.07 s later). Who else
  receives the line and the `0x009F`s ("seen in range") cannot be seen from one client.
- An `0x009F` [attr `0x16`, agent `0x12`, `0x57AA9566`] also arrives for an NPC with no emote (seq 217;
  `whisper.jsonl` seq 3338), so attr `0x16` is not emote-only.

### Against this tree

`commands.json` (`config/flavors/Vanilla/Server/commands.json`) has no emote; `/nonsense`, `/dance`
and `/bow` all reach "not a command this world has; nothing is sent" (`ChatHandler.rs:133-145`).
Differences: Kryta sends no `0x0106` for an unknown command (and has no builder for it); no emote
line (`0x005D` template + `0x005E` on 6 - `CHANNEL_EMOTE` exists in `ChatPackets.rs` but nothing uses
it); no `0x009F` attr `0x16`/`0x1C`/8 for an emote, and no clearing of attr 8 on a move. Audit rows:
`0x009F` "ported" as a builder; `0x0106` no row.

---

## Test 4 - `throttle.jsonl`

`started_at` 2026-12-03T02:21:56.042083+00:00; 556 records; 47.2 s. An outpost (the same rotating
NPC agents `0x13`-`0x1B` as tests 1 and 3) **with no other player**: no `0x0059`, `0x0020` or `0x005A`
for a player in the file, and the speaker is player **1**. Many `0x0040`/`0x003D`/`0x0047` client
moves are mixed in (the character was turned and moved); they get no chat answer.

**One line, then the burst of six**: `!as` 1.5 s before (seq 35), then six times `!asd` (seq 99-246).

| line | seq, t (client tick) | accepted? | server answered |
|---|---|---|---|
| 1 | 35, t 12.627 (642205093) | yes | 39 `0x005D` [`0x0108 0x0107` `a s` `0x0001`]; 40 `0x0061` [1, 3]; 41 `0x005D` [`0x087B`]; 42 `0x005E` [1, 13] |
| 2 | 99, t 14.150 (+1532 ms) | yes | 100-103: the same four, body `a s d` |
| 3 | 128, t 14.914 (+765 ms) | yes | 129-132: the same four |
| 4 | 159, t 15.725 (+781 ms) | **no** | 160 `0x005D` [**`0x086E`** (`#1902`), `0xBC62`, `0xA705`, `0x385C`]; 161 `0x005E` [1, 13]. **No echo.** |
| 5 | 195, t 16.438 (+719 ms) | no | 196-197: the same refusal |
| 6 | 220, t 17.150 (+703 ms) | no | 221-222: the same refusal |
| 7 | 246, t 17.812 (+688 ms) | no | 247-248: the same refusal |
| 8 (step 2) | 356, t 26.290 (+8484 ms) | yes | 357-360: echo + `0x087B` notice |
| 9 (step 3) | 516, t 43.291 (+17000 ms) | yes | 517-520: echo + `0x087B` notice |

The refusal body is one string id followed by a three-word value (`0xBC62` and `0xA705` carry
`0x8000`, `0x385C` ends it), the same shape as Rurik's gold-pickup line "template id, its three-word
key" (`research/Rurik/toolkit/authsrv/chatdefs.py:342-347`). What the key selects is not known.

### What it answers

- **R113 (throttle):** the throttle is real, and its message is a server line on channel 13 Advisory
  (`0x086E` + key), sent **instead of** the echo; a refused line is not echoed at all.
- **How many:** the **4th** line was refused, not the 6th: three lines were accepted in 2.29 s
  (ticks 642205093-642207390), and the 4th, 3,078 ms after the 1st, was refused. Every further line in
  the burst was refused (4 of 4).
- **When it lifts:** a line 8.48 s after the last refused one (10.59 s after the first refused, 13.67 s
  after the first line) was **accepted** (seq 356-360). So, in this run, the block did **not** last 30
  seconds; R113's "one message every 30 seconds" is contradicted as written. One run does not give the
  window or the lift time: any limit at or below about 8.5 s fits.
- **R108 again:** an All line in an empty outpost gets the same `0x087B` Advisory notice as Team chat
  alone (seq 41-42 and every accepted line). So `0x087B` follows a line that reached no other player,
  whatever its channel; in test 1 the All and Trade lines, with players present, got none.

### Against this tree

Nothing counts a player's lines (`docs/port/08-rules-coverage.md` R113, "not started"); every line is
echoed. Kryta sends no refusal (`0x086E` body + `0x005E` on 13) and no `0x087B` notice.

---

## Test 5 - `trade-explorable.jsonl`

`started_at` 2026-12-03T02:24:07.630383+00:00; 204 records; 35.8 s. An explorable: the speaker is
player **1**, there are combat effects on agent `0x19` (seq 62-89: `0x0044`, `0x0042`, `0x00A0`), and none
of the outpost's rotating agents. Both client lines are masked (6 units, `$hello` and `!hello` by
length and by the echoed body).

| step | seq, t | client sent | server answered (t 13.620-13.621, 29.966) |
|---|---|---|---|
| 1 Trade | 46, t 13.569 | `0x8064` agent 0, text masked (6 units) | 47 `0x005D` [`0x0108 0x0107` `h e l l o` `0x0001`]; 48 `0x0061` [1, **12**]; 49 `0x005D` [**`0x087C`** (`#1916`)]; 50 `0x005E` [1, 13] |
| 2 All | 146, t 29.864 | `0x8064` agent 0, text masked (6 units) | 147 `0x005D` [the same body]; 148 `0x0061` [1, **3**]; 149 `0x005D` [`0x087C`]; 150 `0x005E` [1, 13] |

### What it answers

- **R109 (Trade outside a town):** the client **let the owner pick Trade** and sent the line, and the
  server **accepted and echoed it on channel 12** (seq 47-48), exactly as in an outpost. It was then
  followed by a notice. R109's "Trade chat exists only in outposts" is therefore not what the wire
  shows for the speaker; whether any other player could have read it cannot be seen (there was none).
- The notice in the explorable is **`0x087C`**, not the outpost's `0x087B`, and it follows the All
  line too (seq 149-150). Both are channel-13 Advisory lines about the speaker. Which of them means
  what is the archive's text, not known here.

### Against this tree

`ChatHandler.rs:90-100` drops a `$` line outside an outpost and sends nothing ("there is no trade
chat there"). Retail echoes it on 12 and adds the `0x087C` notice. An All line alone in an explorable
is echoed by Kryta (`ChatHandler.rs:115-116`) but without the notice. The R109 row of
`docs/port/08-rules-coverage.md` ("in") rests on the rule this recording contradicts.

---

## Differences from this tree, together

| what retail does | seq | Kryta |
|---|---|---|
| echo `0x005D` + `0x0061` [own id, 3/11/12] | channels-outpost 370-371, 716-717, 1137-1138 | same (confirmed) |
| `0x005D [0x087B]` + `0x005E [id, 13]` after a line nobody else hears (outpost) | channels-outpost 1139-1140; throttle 41-42 ... | not sent; no channel 13 |
| `0x005D [0x087C]` + `0x005E [id, 13]` after a line in an explorable | trade-explorable 49-50, 149-150 | not sent |
| Trade in an explorable is echoed on 12 | trade-explorable 47-48 | dropped silently |
| Team line to the party only (inferred from the notice) | channels-outpost 1139 | broadcast to the whole copy |
| whisper answered by `0x000E` (Headquarter: type 2 / 54) | whisper 991, 2209, 3351, 3801 | `"` ignored, nothing sent |
| unknown command answered by `0x0106` [4] | commands-and-emote 327 | nothing sent |
| emote: `0x005D` [template, `0x010D`, `0x100`+id] + `0x005E` [id, 6]; `0x009F` attr `0x1C`/`0x16` and attr 8 = 1, attr 8 = 0 on move or after a bow | commands-and-emote 804-807, 1336, 1482-1485, 1545 | nothing sent |
| throttle: from the 4th quick line, `0x005D [0x086E, key]` + `0x005E [id, 13]`, no echo; lifted within 8.5 s | throttle 160-248, 357 | no throttle |

## Open questions

1. The `type` dword of the four `0x000E` answers - an echo (2) or "not online" (54) - is lost to the
   sanitiser, which drops the whole record as a name header. Test 2 needs either a sanitiser that
   keeps `0x000E`'s two leading dwords, or a re-record.
2. `0x0106` [4]: what it is. Unnamed in every source and seen once.
3. The texts of `#1915` (`0x087B`), `#1916` (`0x087C`), `#1902` (`0x086E`) and the refusal's three-word
   key: why the outpost and the explorable get different notices, and whether `0x087C` says that Trade
   is not heard there.
4. The throttle's actual rule: the window (4 lines in 3.08 s triggered it), and when it lifts (somewhere
   at or below 8.5 s after the last refused line, or 10.6 s after the first). A run that waits 2, 4 and
   6 s after the refusal would bound it. Does a refused line extend the block?
5. The value of `0x009F` attr `0x1C` (dance, `0x31939CBB`) and attr `0x16` (bow, `0x3003D184`); attr
   `0x16` also appears on NPCs. Whether the value is per-emote constant or varies per use needs a
   second `/bow`.
6. The Global-channel line `0x0817` about another player at commands-and-emote seq 1657, with that
   player's `0x009F` attrs `0x14` = 7 and `0x15` = `0x99`: what it announces.
7. Team chat with other players in the party, and Trade/All read by a second client, were not
   recorded: who receives each line is still not on the wire.

## Proposed `recordings/index.jsonl` lines

```json
{"source":"client","kind":"feature","subject":"chat","path":"client/feature/chat/channels-outpost.jsonl","recorded":"2026-12-03T02:13:19.248850+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["chat","all","trade","team","advisory","notice"],"note":"the retail client in an outpost with other players, 50 s: !all, $trade and #team, each echoed as 0x005D + 0x0061 [36, 3/12/11] (seq 370-371, 716-717, 1137-1138); the Team line alone adds the notice 0x005D [0x087B] + 0x005E [36, 13] (seq 1139-1140)."}
{"source":"client","kind":"feature","subject":"chat","path":"client/feature/chat/whisper.jsonl","recorded":"2026-12-03T02:16:41.401423+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["chat","whisper","friendlist-message"],"note":"the retail client in an outpost, 123 s: four masked whispers (0x8064 seq 985, 2208, 3350, 3799), each answered by one 1036-byte 0x000E (seq 991, 2209, 3351, 3801) whose content the sanitiser dropped, so online, offline and unknown cannot be told apart."}
{"source":"client","kind":"feature","subject":"chat","path":"client/feature/chat/commands-and-emote.jsonl","recorded":"2026-12-03T02:19:24.966613+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["chat","command","emote","dance","bow","agent-property"],"note":"the retail client in an outpost, 52 s: /nonsense answered only by 0x0106 [4] (seq 327); /dance and /bow answered by 0x005D [0x079D/0x0797, 0x010D, 0x0134] + 0x005E [52, 6] and 0x009F attr 0x1C/0x16 and attr 8 = 1 (seq 804-807, 1482-1485); attr 8 = 0 on the move at seq 1336 and after the bow at seq 1545."}
{"source":"client","kind":"feature","subject":"chat","path":"client/feature/chat/throttle.jsonl","recorded":"2026-12-03T02:21:56.042083+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["chat","throttle","advisory","notice"],"note":"the retail client alone in an outpost, 47 s: seven quick All lines, the first three echoed with the 0x087B notice (seq 39-132), the 4th to 7th refused with 0x005D [0x086E + a three-word key] + 0x005E [1, 13] and no echo (seq 160-248); a line 8.5 s later is accepted (seq 357-360)."}
{"source":"client","kind":"feature","subject":"chat","path":"client/feature/chat/trade-explorable.jsonl","recorded":"2026-12-03T02:24:07.630383+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["chat","trade","explorable","advisory","notice"],"note":"the retail client alone in an explorable, 36 s: $hello is accepted and echoed on Trade, 0x0061 [1, 12] (seq 47-48), and !hello on All (seq 147-148), each followed by the notice 0x005D [0x087C] + 0x005E [1, 13] (seq 49-50, 149-150)."}
```
