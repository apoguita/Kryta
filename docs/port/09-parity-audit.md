# The protocol audit: every packet, both directions, against ASURA

The ledger of Rule 0 (`AGENTS.md`). **Scope: the protocol and the packets only** - the wire, the
messages, their fields, their builders, their handlers and the order they go in. This tree's own
structure is not audited here and does not need to be: it is AzerothCore's.

When another research project appears to show additional behavior, use the packet-sequence
completeness criterion in `docs/research-sources.md` before adding a subject here. The source's
adapter, architecture, or client build does not disqualify its packet evidence; the question is whether
it completes a packet contract Kryta does not. A larger table or an isolated packet builder is not, by
itself, a missing Kryta function.

The numbers below were first measured on 2026-11-12 by reading ASURA's table and this tree's tables
with the same script and diffing them row by row (`target/diff-tables.py`, `target/diff-headers.py`;
the scripts are scratch and are not committed, the findings are). Section 1's table comparison (782
rows, no row missing on either side, no difference in size, name, fields or status) and ASURA's 36
`Handled` and 87 `Emitted` status rows were re-measured on 2026-11-23. The per-message verdicts in
sections 2 to 5 are as of 2026-11-12, plus the title rows added on 2026-11-21; section 6 counts the
tables as they stand.

This audit is the record of the port from ASURA, which was the source of truth until parity with it
was reached. Since parity every research project and every live recording is a source (`AGENTS.md`,
Rule 0), so a row names the source it came from, and the ASURA columns below are the ASURA port's.

Verdicts: **ported** (the source's bytes and behaviour, translated, cited) - **ported thin** (ported,
but only part of what the source gives the same message) - **missing** (a source has it, this tree
sends or handles nothing). Anything this tree sends or handles with no source at all is a defect of
Rule 0 and is named as one.

## 1. The packet table

| | ASURA | this tree |
|---|---|---|
| the game connection | 682 rows | 682 rows |
| the auth connection | 100 rows | 100 rows |
| rows in ASURA's table and not here | - | **0** |
| rows here and not in ASURA's table | - | **0** |
| rows whose `size`, `name` and field list differ | - | **0** of the 742 compared |

The table is copied whole and it agrees: 782 rows, the same headers, the same declared sizes, the
same names, the same field kinds and lengths. **That sentence was false until round 20**: this tree
carried 683 game rows against ASURA's 682, and the extra was `0x00B1` read as a client-to-server row
named `GAME_CMSG_PARTY_TRAVEL` - the very mistake the code comments record ("this tree listened for
`0x00B1`, which is the *server's* party message, until 2026-11-12"). A header-for-header comparison of
the two tables found it; the row is gone, one session test that had been written around it now sends
the client's real frame (`B1 80`, nine bytes), and the two tables now agree exactly. Forty of the 782 rows are written with an evidence
string my comparison script cannot read as fields (`0x0026`, `0x0035`, `0x003C`, `0x0067`, `0x006F`,
`0x007C`, `0x007D`, `0x008A`, `0x008B`, `0x008C`, `0x008D`, `0x009C`, `0x00A7`, `0x00B5`, `0x00CF`,
`0x00D0`, `0x00EF`, `0x0107`, `0x0115`, `0x011B`, `0x011C`, `0x011F`, `0x012E`, `0x012F`, `0x015B`,
`0x015E`, `0x0168`, `0x016E`, `0x0194`, `0x0196`, `0x01A0`, `0x01AE`, `0x01BE`, `0x01BF`, `0x800A`,
`0x800B`, `0x8092`, `0x8093`, `0x80B1`, `0x80C1`); those are compared by hand only, and three of them
(`0x009C`, `0x015E`, `0x0196`) were checked by hand during the loads.

**The field vocabulary is the same fifteen kinds** (`MsgHeader`, `MsgHeaderGame`, `AgentId`, `Float`,
`Vect2`, `Vect3`, `Byte`, `Word`, `Dword`, `Blob`, `String16`, `Array8`, `Array16`, `Array32`,
`NestedStruct`), and the walker that turns a row into a frame length is the same walk
(`shared/src/Packets/Frame.rs` from `ASURA/crates/asura-protocol/src/client/frame.rs`).

## 2. The wire beneath the messages

| subject | ASURA | this tree | verdict |
|---|---|---|---|
| the frame: no length field, the row decides | `client/frame.rs` (30 KB) | `shared/src/Packets/Frame.rs` (11 KB) | ported |
| a counted field: `u16` count then that many units, capacity bounds and never pads | `frame.rs` `Shape::Counted` | same | ported |
| a nested struct: a `u8` count and that many repeats | `frame.rs` `Shape::Nested` | same | ported |
| `MsgHeaderGame`: four bytes on the wire | `frame.rs` | same | ported |
| the 21-byte file check and its 32-byte answer | `client/filecheck.rs`, `config/Server/file_check.json` | `authserver/src/Server/file_check.rs`, constants | ported |
| the seed exchange and the key derivation | `client/handshake.rs` (20 KB) | `shared/src/Cryptography/Handshake.rs` (15 KB) | ported thin: one derivation path only |
| the cipher | `client/arc4.rs` | `shared/src/Cryptography/AuthCrypt.rs` | ported |
| the 64-byte version message | `client/game_version.rs` (8.9 KB) | `game/src/Server/Protocol/mod.rs` | ported |
| the connection's first four bytes | `client/version.rs` (11 KB) | `authserver/src/Server/stream.rs`, `front_door.rs` | ported thin |
| the reference client (a test double that speaks the wire) | `client/reference_client.rs` (17 KB) | nothing | **missing**: no test proves a whole conversation against an independent speaker |
| the trace of every byte | `client/trace.rs` | `shared/src/Network/` trace + logs | ported thin |

## 3. Client -> server: the 37 messages ASURA's code handles, and 6 of this tree's

ASURA's table marks 36 rows `Handled`; its dispatch also answers `0x80C1`, which the table marks
`Observed` (`dispatch.rs:73`), so its code handles 37.

### 3.1 The auth connection (15)

| header | message | ASURA handler | this tree | verdict |
|---|---|---|---|---|
| `0x8000` | `AUTH_CMSG_HEARTBEAT` | `lib.rs:307-312` | `HEARTBEAT`: `heartbeat(16)` | ported |
| `0x8001` | `AUTH_CMSG_SEND_COMPUTER_INFO` | `lib.rs:250-254` | `COMPUTER_INFO`: recorded, answered with nothing | ported |
| `0x8002` | `AUTH_CMSG_SEND_COMPUTER_HASH` | `lib.rs:256-275` | `COMPUTER_HASH`: the session info, with the salt already on the wire | ported |
| `0x8007` | `AUTH_CMSG_DELETE_CHARACTER` | `lib.rs:409-474` | `DELETE_CHARACTER`: by name on the account, status 0 / 23 / 2 | ported |
| `0x8009` | `AUTH_CMSG_UPDATE_CHARACTER_SETTINGS` | `lib.rs:369-382` | `session.rs`: acknowledged with status 0 | ported |
| `0x800A` | `AUTH_CMSG_CHANGE_PLAY_CHARACTER` | `lib.rs`, `decode_change_character` | `session.rs`, recorded on the session | ported |
| `0x800D` | `AUTH_CMSG_DISCONNECT` | `lib.rs` | `session.rs` | ported |
| `0x800E` | `AUTH_CMSG_SET_PLAYER_STATUS` | `lib.rs` | `session.rs` | ported |
| `0x801C` | `AUTH_CMSG_ADD_ACCESS_KEY` | `lib.rs:384-406` | `session.rs`: the units counted, status 0, nothing kept | ported |
| `0x8020` | `AUTH_CMSG_SETTING_UPDATE_CONTENT` (522) | aeratemark's fork, `research/Kryta-aeratemark/authserver/src/Server/session.rs:867-914`, `1482-1492` (its port of ASURA `77b0ff8`, which this machine's `ca9f532` does not hold; `ca9f532` only acknowledged it, `lib.rs:369-382`). Measured in `docs/evidence/ui-settings-persistence.md` | `session.rs` `SETTING_UPDATE_CONTENT`: chunks of the open upload appended, the completed blob stored on `account.settings` (`data/sql/base/db_auth/account_settings.sql`), status 0 for every chunk. **Sources disagree**: Rurik (`research/Rurik/toolkit/authsrv/authsrv.py:48432-48459`) answers an upload once, after its last chunk, and stores nothing; aeratemark answers the size message and every chunk. aeratemark's is the one ported because it carries both directions of the store (the upload and the login that returns it) and Rurik sends an empty `0x0016`. Which answer count the client requires is not measured | ported |
| `0x8021` | `AUTH_CMSG_SETTING_UPDATE_SIZE` | aeratemark's fork, `research/Kryta-aeratemark/authserver/src/Server/session.rs:819-865`, `1474-1480` (its port of ASURA `77b0ff8`; `ca9f532` only acknowledged it, `lib.rs:369-382`) | `session.rs` `SETTING_UPDATE_SIZE`: opens an upload of 1..=2048 bytes, status 0. **Sources disagree**: Eden's reading of the client (`research/Eden/docs/re/configuration.md` 7, "A zero-byte blob still sends one `CtoA 32` with `chunk == 0`") says a total of 0 is a real upload; aeratemark refuses a total of 0 and keeps the stored blob, and that is what is ported. No recording holds a zero-byte upload | ported |
| `0x8026` | `AUTH_CMSG_ACCEPT_EULA` | `lib.rs:487`, `decode_eula` | `session.rs`, recorded | ported |
| `0x8029` | `AUTH_CMSG_REQUEST_GAME_INSTANCE` | `lib.rs:507`, `travel::answer` | `session.rs` `answer_game_instance` | ported thin: no lease, no capacity, no world probe, and the outpost rule of `asura-rules` ported but not in force while the caller passes `destination_type` as `None` (`session.rs:1076`) - see 7a |
| `0x8035` | `AUTH_CMSG_ASK_SERVER_RESPONSE` | `lib.rs` | `session.rs` | ported |
| `0x8038` | `AUTH_CMSG_PORTAL_ACCOUNT_LOGIN` | `lib.rs:572-680` | `session.rs` `answer_login`: the named character is recorded, or the account's first | ported |

### 3.2 The game connection (22, and 9 of this tree's)

| header | message | ASURA handler | this tree | verdict |
|---|---|---|---|---|
| `0x8008` | `GAME_CMSG_DISCONNECT` | `dispatch.rs:86` | ends the connection, in every phase (`WorldSession::dispatch`) | ported |
| `0x8009` | `GAME_CMSG_PING_REPLY` | `dispatch.rs:119`, discarded | discarded | ported |
| `0x800C` | `GAME_CMSG_HEARTBEAT` | `dispatch.rs:122`, discarded | discarded | ported |
| `0x800D` | `GAME_CMSG_PING_REQUEST` | `connection.rs:579-587`, `handle_ping_request` | `0x000D` and `World.PingValue` | ported |
| `0x8026` | `GAME_CMSG_ATTACK_AGENT` (7): target, a byte | none in ASURA | `answer_attack_agent` (`game/src/Handlers/CombatHandler.rs`): a worn weapon `combat.json` knows, a living NPC of a foe team, and a recorded swing timing start the attack (`game/src/Combat/Fight.rs`, section 4.5); a move (`0x803D`, `0x803E`) or an emote stops it | ported thin, from the retail recordings of 2026-12-02 (`practice-target.jsonl` seq 128-131): the approach walk retail sends when the target is out of reach (`0x002A`, `isle-attacks-and-skill.md` test 27 seq 11) is not sent, an unarmed attack is not answered (no recording), and the weapon is read from the load's inventory, not from what is worn after it |
| `0x8028` | `GAME_CMSG_CANCEL_MOVEMENT` | `agent.rs:1062` | `answer_cancel_movement` | ported |
| `0x802C` | `GAME_CMSG_DROP_ITEM` (7 bytes) | `item.rs:187`, `handle_drop_item` | `answer_drop_item` (`game/src/Handlers/ItemHandler.rs`): a whole stack in an explorable is `0x014D`, the ground agent `0x0020` (type 4, the item id as its model), the drop line `0x005D` and its tag `0x005E [player, 10]`, and the item is kept on the running copy's ground (`Districts/Ground.rs`) - the retail answer, `recordings/client/feature/items/ground-explorable.jsonl` seq 59-64, 1175-1180. In an outpost the drop is refused and nothing is sent (R114). Where it departs from ASURA (which takes the stack and sends nothing, because its own guesses crashed a client): the recording is the source. Thin: only the dropper is told, no range streaming (seq 455, 641); a part-stack drop is not recorded and is not done | ported thin, from the retail recording |
| `0x8030` | `GAME_CMSG_EQUIP_ITEM` | `item.rs:314`, `equip_item` | `answer_equip_item`: onto a worn piece one `0x0152` (worn first, new second), into an empty cell `0x014B`, then `0x006F [agent, position, item]` - for a weapon only in an explorable (`recordings/client/feature/items/equip-swap.jsonl` seq 41-45, 80-82, 179-181; `equip-swap-explorable.jsonl` seq 63-65). ASURA's whole-list `0x006E` is no longer sent for an equip. Thin: the retail re-send of the body's stats (`0x003B`, `0x009F` 42, `0x00A2` 43, `0x00F1`) is not, because this tree holds no item's effect on a body; the off-hand's `0x006F` is not recorded | ported thin, from the retail recording |
| `0x803D` | `GAME_CMSG_POSITION_UPDATE` (26) | `agent.rs:887`, then `dispatch.rs:44-54` | `answer_position_update`, then `cross_portal` | ported (the doorway its step crosses is judged since round 18) |
| `0x803E` | `GAME_CMSG_MOVE_TO_COORD` (14) | `agent.rs:710` | `answer_move_to_coord` | ported; **a click the finder refuses is retail's, not ASURA's** (which sends nothing): one `0x0029` on the straight line toward the click, cut where the ground ends (`directional::trace_to_wall`), then `0x0028` when the leg is walked, or `0x0028` alone when that line has no ground (`recordings/client/feature/movement/click-unwalkable.jsonl` seq 407-469, 528-533). The edge point is this tree's graph's; retail's own rule for it is seen once (seq 413, on the line at 0.341 of the way). A map with no graph still sends nothing. A found walk is still divided into 145-unit points: no recording shows a found walk the tree divides (test 13, question 15) |
| `0x8040` | `GAME_CMSG_ROTATE_PLAYER` (10): `[angle, amount]`, floats carried as dwords | none: the row only | `answer_rotate_player` (`MovementHandler.rs`) through `RunningCopy::turn`: the facing is kept in the copy, and the turner is answered `0x002E` `[agent, the same angle, 2.0944]` | ported thin, from the retail recording (`recordings/client/feature/movement/strafe-and-turn.jsonl` seq 1548 -> 1555 for the `+inf` start, 1661 -> 1667 for the final angle). Thin: the other players in the copy are told nothing, because what they are sent needs a two-client recording (`docs/evidence/recordings-2026-12-02/items-and-movement.md`, question 17) |
| `0x8046` | `GAME_CMSG_USE_SKILL` (15): skill, copy, target, call | none in ASURA | `answer_use_skill` (`game/src/Handlers/SpellHandler.rs`) through `RunningCopy::use_skill` and `game/src/Skills/Spell.rs`: checked against the bar (the load's, `LOAD_SKILLBAR`, which is empty: the tree keeps no bar of a character's own), the recharge, the cast in progress, the Energy and a living target; then the cast's steps of 4.4a | ported thin, from `recordings/client/feature/isle/own-skill.jsonl` seq 50 and `practice-target.jsonl` seq 98: a refused use sends nothing (retail's answer is not recorded on this build), and with the load's empty bar every use is refused until a bar is held |
| `0x8027` | an attack skill (15, unnamed): skill, copy, target, call - the table's row corrected, disagreement #7 of `28-skill-system.md` settled by `master-of-damage.jsonl` seq 45, 85, 108 | none in ASURA | `answer_use_attack_skill`: read and logged, nothing sent | ported thin: an attack skill rides a weapon's hit and spends adrenaline, and this tree keeps neither |
| `0x8047` | `GAME_CMSG_LAST_POS_BEFORE_MOVE_CANCELED` | `agent.rs:1117`, then `dispatch.rs:60-68` | `answer_last_position`, then `cross_portal` | ported (a taken correction crosses a doorway like a step) |
| `0x8045` | the character's preferences (262; unnamed in the table, `CharMsgSendOrderStorePrefs` in the client, `research/Eden/docs/re/configuration.md` 7.1) | none: the row only. No research project handles it | `CLIENT_STORE_PREFERENCES` -> `answer_store_preferences` (`game/src/Handlers/CharacterHandler.rs`): the counted blob is kept on `characters.preferences` (`data/sql/base/db_characters/0007-character-preferences.sql`) and nothing is sent back | ported from retail recordings of 2026-11-24: two uploads of 50 bytes differing in one byte, with only world updates after each (`recordings/client/feature/preferences/weapon-sets-toggle-20261124.jsonl` seq 476, 696), and an upload whose bytes the next load returns (`recordings/client/feature/preferences/weapon-sets-travel-20261124.jsonl` seq 466, 1608). |
| `0x804F` | `GAME_CMSG_UNEQUIP_ITEM` (6): equipped slot (byte), bag (word), slot (byte) | `item.rs:555`, `handle_unequip_item` | `answer_unequip_item`: `0x014B` to the named cell and `0x006F [agent, position, 0]` (`recordings/client/feature/items/equip-swap.jsonl` seq 131-133; the fields as aeratemark's fork reads them, `research/Kryta-aeratemark/game/src/Handlers/ItemHandler.rs:215`). ASURA answered with a log line; the recording is the source. Thin as `0x8030`: no stat re-send | ported thin, from the retail recording |
| `0x8057` | `GAME_CMSG_EQUIP_VISIBILITY` (10): the inventory panel's display mode for the cape, the headgear and the two costume slots, a value and its mask | none: the row only. Rurik implements it (`research/Rurik/toolkit/authsrv/visstatus.py` and `authsrv.py:36904-36951`, `handle_visibility_flags`), as a reconstruction with no retail capture | `CLIENT_EQUIP_VISIBILITY` -> `answer_equip_visibility` (`game/src/Handlers/CharacterHandler.rs`), the rule in `game/src/Characters/Visibility.rs`: the byte is kept on `characters.visibility_flags`, the client is answered `0x00EF` with the same two dwords and `0x006F` for each kind whose shown state on this kind of map changed | ported thin, from Rurik, whose reply the retail server's own confirms in a town (`recordings/client/raw/creation-armor-in-game-setting-unfiltered.jsonl` seq 482-1164, the headgear's four choices). Thin: nothing is told to the other players in the map; the cape's mode is stored and never reaches `0x0048`; no capture shows a choice made in an explorable area. The creation screen's own Show box is not this and reaches no server: a character created with it unticked loads with `FF, FF` and its head in `0x006E` (`recordings/client/raw/creation-armor-head-hidden-unfiltered.jsonl` seq 2383, 2827; the owner saw the head shown on live, `recordings/client/raw/creation-armor-head-hidden-from-login-unfiltered.jsonl`) |
| `0x8058` | `GAME_CMSG_TITLE_DISPLAY` (6) | none: the row only (`packets.rs:422`) | `WorldSession.rs:1577`: the selectable rank, `0x00F4` to the player and its peers | ported thin, from the retail and Preforged recordings (section 5, the title block) |
| `0x8059` | `GAME_CMSG_TITLE_HIDE` (2) | none: the row only (`packets.rs:423`) | `WorldSession.rs:1577`: rank zero, `0x00F4` to the player and its peers | ported thin, from the retail and Preforged recordings (section 5, the title block) |
| `0x8060` | `GAME_CMSG_CHAR_CREATION_CHANGE_PROF` (4) | `creation.rs:275` | handled | ported: the body is `chapter, profession`, chapter `0` for a PvP character and `1`-`3` for Prophecies, Factions, Nightfall (`docs/game-rules.md` E226); the client sends it on entry, on every campaign change and on every profession change, and follows each one with seven `0x8084` |
| `0x8064` | `GAME_CMSG_SEND_CHAT_MESSAGE` (286) | `chat.rs:193`, `handle_chat_message` | `answer_chat_message`, with what the retail recordings of 2026-12-02 add (`docs/evidence/recordings-2026-12-02/chat.md`): an unknown slash command is answered by `0x0106 [4]` alone, not the source's "Unknown command" line (`commands-and-emote.jsonl` seq 326-327); a Trade line outside an outpost is echoed on 12 (`trade-explorable.jsonl` seq 46-48); the throttle refuses the 4th quick All line with `#1902` on channel 13 and no echo (`throttle.jsonl` seq 159-161), its window bounded by that recording and set in `chat.json`; the Advisory notice `#1915` (outpost) or `#1916` (explorable) follows a line nobody else hears (`chat::rules::notice_after`); `/dance` and `/bow` play as recorded (`chat.json`). Not ported: whispers (the `0x000E` answer's type was dropped by the capture tool), who else receives a line or an emote (one client recorded), and Team to the party alone (no parties in this tree: a Team line is still told to the whole copy) | ported thin |
| `0x8072` | `GAME_CMSG_ITEM_MOVE` (9) | `item.rs:255`, `move_item` | `answer_item_move`: to an empty cell `0x014B` (not ASURA's `0x013E`), a stack onto a stack of the same item `0x014D` + `0x0139` up to 250, onto another item one `0x0152`, dragged item first (`recordings/client/feature/items/move-split-merge.jsonl` seq 22-23, 135-137, 194-195); a drag into or out of the equipped bag still sends `0x006E` as ASURA did. Thin: a merge past 250 is not recorded and is refused | ported thin, from the retail recording |
| `0x8075` | `GAME_CMSG_ITEM_SPLIT_STACK` (13): item, count, bag, slot | none | `answer_split_item`: `0x0139` (the stack's new quantity), the new stack's record - `0x0162` in an outpost, `0x0161` in an explorable - under an id from `item_id_seq` (`data/sql/base/db_characters/0010-item-id-sequence.sql`), and `0x013E` (`recordings/client/feature/items/move-split-merge.jsonl` seq 90-95; `pickup-full-inventory.jsonl` seq 101-104). Which of the two records the map kind selects is the reading that fits both recordings, not a measured rule (`docs/port/20-open-issues.md`, issue 67) | ported thin, from the retail recording |
| `0x8069` | `GAME_CMSG_ITEM_DESTROY` (6): item | none | `answer_destroy_item`: `0x014D` alone (`recordings/client/feature/items/drop-and-destroy-outpost.jsonl` seq 126-127) | ported, from the retail recording |
| `0x803F` | `GAME_CMSG_INTERACT_ITEM` (7): ground agent, a byte | none in ASURA; Rurik's `handle_pickup` (`research/Rurik/toolkit/authsrv/authsrv.py:24051`) | `answer_pick_up`: `0x009F [8, me, 1]`, `0x009F [39, me, agent]`, the pickup line and `0x005E [player, 10]`, `0x0159 [item, me]`, `0x013E` under the item's own id, `0x0021`, and `0x009F [8, me, 0]` one second on by the copy's clock (`recordings/client/feature/items/ground-explorable.jsonl` seq 1083-1097, 1215-1232); with no free slot `0x009F` 8, `0x013C [9, agent]`, the line `08AA` on channel 7, the release, and the item stays (`pickup-full-inventory.jsonl` seq 130-148). Thin: Rurik's walk to an item out of reach (`0x002A`) is not ported - every pickup is answered as within reach | ported thin, from the retail recording |
| `0x803F` (a bundle) | `GAME_CMSG_INTERACT_ITEM` (7) for an agent the map's `gadgets.json` names a bundle (the isle's repair kit and flag) | none | `answer_pick_up_bundle` (`game/src/Handlers/GadgetHandler.rs`, `RunningCopy::pick_up_bundle`): `0x009F [8, me, 1]`, `0x009F [39, me, agent]`, the pickup line and `0x005E`, the bundle's further lines (the flag's `07FA E108 EDFF 7770`), `0x0159 [item, me]`, `0x0151 [1, item]`, `0x006F [me, 1, 0]`, `0x006F [me, 0, item]`, `0x00F1 [me, 0]`, `0x003B [me, 6, 0, 0]`, `0x0021`, `0x0027 [me, 230.4]`, and `0x009F [8, me, 0]` a second on (`recordings/client/feature/isle/gadgets.jsonl` seq 136-152, 504-523, 721-745; tested field by field, `the_repair_kit_repairs_the_trebuchet_which_is_loaded_and_fired_as_recorded`, `the_flag_captures_the_obelisk_which_turns_and_strikes_as_recorded`). The `0x00F1` and `0x003B` values are the recorded ones, raw, from the map's file | ported thin: answered as within reach, as an item's pickup; a population bundle leaves the other clients by sight, a dropped or respawned one is the user's alone (issue 67) |
| `0x8051` | `GAME_CMSG_INTERACT_GADGET` (7): gadget, a byte (Headquarter `code/client/agent.c:1095-1110`) | none | `answer_interact_gadget` (`GadgetHandler.rs`, `RunningCopy::use_gadget`): farther than `use_reach` (2.0, Rurik's `PICKUP_REACH`) `0x002B [me, 1.0, 1]` when the movement changes and `0x002A [me, point, plane, plane, gadget]`, and the use on arrival; the use the gadget's state and the held bundle name in the map's `gadgets.json` (the lever: nothing while broken, the repair, the load, the fire; the Obelisk Flag Stand: the capture), and nothing for a use the file does not state (`recordings/client/feature/isle/gadgets.jsonl` seq 31-34, 76, 180-211, 246-249, 315-317, 758-817; tested field by field) | ported thin: a straight walk where retail pathed a leg first (seq 762); no use after the shot, of the captured stand or of the enemy-held stand is recorded |
| `0x802E` | no fields: the carried bundle dropped | none | `answer_drop_bundle` (`GadgetHandler.rs`, `RunningCopy::drop_bundle`): the drop line and `0x005E`, `0x0020` of a new ground agent with the same item where the body stands, `0x0151 [1, 0]`, the two weapons `0x006F`, `0x00F1 [me, 393216]`, `0x003B [me, 6, 0, 5]`, `0x0027` back to the body's speed (`recordings/client/feature/isle/gadgets.jsonl` seq 689-699; tested field by field) | ported thin: only a bundle the map marks droppable (the flag); the new agent is the dropper's alone (issue 67) |

| `0x8088` | `GAME_CMSG_INSTANCE_LOAD_REQUEST_SPAWN` | `agent.rs:1219`, `map.rs:13-20` | `load_map`, the entry position | ported: one `0x0196` frame, which is `spawn_block` whole (the answer used to append a first `0x001E` of its own; the ticker sends the ticks) |
| `0x8089` | `GAME_CMSG_CHAR_CREATION_REQUEST_PLAYER` (2) | `creation.rs:190` | handled | ported |
| `0x808A` | `GAME_CMSG_CHAR_CREATION_REQUEST_ARMORS` (2) | `creation.rs:259` | handled | ported |
| `0x8084` | `GAME_CMSG_ITEM_UPDATE_EQUIPPED_COLOR` (4) | none: the row only. GWPS's handler is an empty function (`research/OpenTyria/code/OpenTyria/GameSrv.c:1684-1690`) and no other project answers it | `CHAR_CREATION_ITEM_COLOR` -> `answer_creation_item_color` (`game/src/Handlers/CharacterHandler.rs`), on the creation screen only: the item in the named slot is sent again as `0x0161` with the colour as its dye colours, then `0x015A` with the profession on screen, then `0x015B` with the item's id twice; the colour is kept and written onto the created character's item (`Repository.rs`, `dye_item`) | **ported thin**, from a retail recording of 2026-11-24 (`recordings/client/feature/character_creation/creation-armor-color-20261124.jsonl` seq 1272-1287 for four changes by hand, 1226-1240 for the seven after a profession change, 1314-1330 for the colours on the created character). An item whose flags carry `0x200` is not answered: the Warrior's head (`0x20001006`) is re-sent and the Elementalist's (`0x20001202`) is not (`recordings/client/raw/creation-armor-head-color-unfiltered.jsonl` seq 1132-1140 against 1218), and the client's dye rule refuses the same bit (`research/preforged-source/src/runtime/gw_dye_transactions.h:20-30`). The answer to `0x8060` around it is the retail server's too (section 5, the creation conversation). Outside the creation screen the message is not answered |
| `0x808B` | `GAME_CMSG_CHAR_CREATION_CONFIRM` (58) | `creation.rs:346` | handled | **ported thin**: the counted name and the appearance word are read and written (the row writer is shared with the management panel, while starting inventory and unlock initialization remain in the handler); the next dword (8 bytes of which only the first 4 are the appearance's unused half) and the trailing `createFlags` - Reforged `0x1`, Dhuum `0x2`, Melandru `0x4` (`docs/game-rules.md` E222-E223) - are read by neither this tree nor ASURA, and no column stores them |
| `0x8090` | `GAME_CMSG_INSTANCE_LOAD_REQUEST_PLAYERS` (19) | `player.rs:430` | handled | ported |
| `0x8091` | `GAME_CMSG_INSTANCE_LOAD_REQUEST_ITEMS` (4) | `item.rs:448` | handled | ported: ASURA sends no `0x015E` either |
| `0x80B1` | `GAME_CMSG_PARTY_TRAVEL` (9) | `travel.rs:279`, `handle_party_travel` | `answer_party_travel` and `begin_transfer` | ported |
| `0x80C1` | `GAME_CMSG_TARGET_SELECT` (10) - ASURA's `TRAVEL_INIT` | `travel.rs:147`, `handle_travel_init` (`dispatch.rs:73`): read as a travel touch, logged, starts nothing | `answer_target_select` (`game/src/Handlers/MiscHandler.rs`): `[effective selection, auto selection]` kept on the connection, nothing sent | ported from Rurik (`authsrv.py:13638-13647`, `:45660-45690`) and the retail recordings: `[agent, 0]` when the selection changes, `[0, 0]` when it clears, never answered (`recordings/client/feature/items/ground-explorable.jsonl` seq 65, 93, 1071, 1095; `click-unwalkable.jsonl` seq 435; `isle-attacks-and-skill.md` seq 124, 314). ASURA's reading is dropped: it started no travel, and a doorway is crossed from the step (`cross_portal`) |
| `0x8039` | `GAME_CMSG_INTERACT_LIVING` (7): an agent, a byte | ASURA `approach.rs:274-301` through aeratemark (`research/Kryta-aeratemark/game/src/Handlers/NpcHandler.rs:156-184`) | `answer_interact_living` (`game/src/Handlers/NpcHandler.rs`): a living agent of the map's population is walked to - `0x002B [me, 1.0, 1]` when the movement type or factor changes, then `0x002A [me, its place, its plane, my plane, it]` to the walker and the copy - and, when its definition has a page 0 in the map's `dialogues.json`, that page follows and the dialogue is open (`game/src/Agents/GossipDef.rs`) | **ported thin**, from `recordings/client/feature/isle/master-of-combat-dialogue.jsonl` seq 31-43: the page is sent at once, not on arrival (ASURA's walk to an agent, `approach.rs`, is not ported); the Master of Combat's `0x002E` after a first page (seq 45, 124, 186, 255) is not sent, no source says what decides its angle |
| `0x803B` | `GAME_CMSG_SEND_DIALOG` (6): the dialog id | ASURA `vendor/mod.rs:723-900` through aeratemark (`NpcHandler.rs:508-684`): `page`, `close`, refused when not offered | `answer_send_dialog`: the page the id opens, the dialogue open on it; a choice the open page does not offer by a button or by its body's links is refused and answers nothing; a closing choice (128) answers nothing (the owner, 2026-12-02) | **ported thin**, from `recordings/client/feature/isle/master-of-combat-dialogue.jsonl` seq 50-253: pages only; what a choice does besides a page (quests, trainers, travel) is in no recording |

**Score: 37 of ASURA's ported or ported thin (15 auth + 22 game), 0 missing; 6 more from recordings
(`0x8045` ported, `0x8026`, `0x8057`, `0x8058`, `0x8059` and `0x8084` ported thin).**

## 4. Server -> client: the 87 messages ASURA emits, and 12 of this tree's

### 4.1 The auth connection (8)

| header | message | ASURA builder | this tree | verdict |
|---|---|---|---|---|
| `0x0000` | `AUTH_SMSG_HEARTBEAT` | `client/messages.rs:540` | `login_reply::heartbeat` | ported |
| `0x0001` | `AUTH_SMSG_SESSION_INFO` | `messages.rs:532` | `login_reply::session_info` | ported |
| `0x0003` | `AUTH_SMSG_REQUEST_RESPONSE` | `RequestResponse::frame` | `login_reply::request_response` | ported |
| `0x0007` | `AUTH_SMSG_CHARACTER_INFO` (138) | `messages.rs:498`; the settings block's armour pieces as in aeratemark's fork (`research/Kryta-aeratemark/game/src/Characters/Repository.rs:1480-1521`), its port of the ASURA test fork (`research/ASURA_testfork/crates/asura-db/src/game.rs:229-241`) | `login_reply::character_info`; the block's five pieces are the equipped bag's slots 2..=6 (body, legs, head, boots, gloves), read from the item rows on every list (`Repository.rs`, `pieces_worn_by`), the file id cut to 16 bits and an unworn piece left out. The bag's id is the login program's `EquippedBag` setting (5), where aeratemark reads the world's creation inventory from the login program; this tree's login program reads no world content (`docs/decisions/0010-auth-and-the-game-library.md`), so the owner made it a setting on 2026-11-24. **Sources differ on where the pieces live**: GWPS keeps them as columns on the character row, written at the creation confirm (`research/OpenTyria/code/OpenTyria/GameSrv.c:1728-1760`); the bytes sent are the same. Until 2026-11-24 this tree sent every character with no pieces and the client drew them naked | ported |
| `0x0009` | `AUTH_SMSG_GAME_SERVER_INFO` (42) | `messages.rs:690`, `host_for` | `login_reply::game_server_info`, `host_blob` | ported |
| `0x0011` | `AUTH_SMSG_ACCOUNT_INFO` (275) | `messages.rs:593` | `login_reply::account_info`; the count of feature 1 in the feature list is the account's number of character slots less 2 (`account.character_slots`, 2 to 32; an account is created with 6, and it is changed on the account's page in the control panel), where ASURA and GWPS send a fixed 4. No setting states it. The client shows that count plus 2 slots (`research/Eden/docs/re/char-select.md:316-317`), so an account as it is created sends GWPS's own bytes | ported (the EULA byte was ours until 2026-11-12) |
| `0x0014` | `AUTH_SMSG_FRIEND_STREAM_END` | `messages.rs:524` | `login_reply::friend_stream_end` | ported |
| `0x0016` | `AUTH_SMSG_ACCOUNT_SETTINGS` (2058) | `messages.rs:572`; the blob chosen as in aeratemark's fork, `research/Kryta-aeratemark/authserver/src/Server/session.rs:244-284`, `1234-1246` | `login_reply::account_settings_frame`, carrying the account's stored upload, or the committed 591-byte block when it has none (`session.rs` `settings_for_login`; `docs/evidence/ui-settings-persistence.md`) | ported |

### 4.2 The game connection (79, and 7 of this tree's)

| header | message | ASURA builder | this tree | verdict |
|---|---|---|---|---|
| `0x000C` | ping request | `ping_request` | `misc_packets::ping_request` | ported |
| `0x000D` | ping reply | `ping_reply` | `misc_packets::ping_reply` | ported |
| `0x000F` | account feature | `account_feature` | `misc_packets::account_feature` | ported |
| `0x0018` | PvP heroes | `pvp_update_unlocked_heroes` | same | ported |
| `0x001A` | PvP item add | `pvp_item_stream_add` | same | ported |
| `0x001B` | PvP item stream end | `pvp_item_stream_end` | same | ported |
| `0x001D` | PvP skills | `pvp_update_unlocked_skills` | same | ported |
| `0x001E` | simulation tick | `world_simulation_tick(delta_ms)` | same | ported (ours until 2026-11-12: a counter) |
| `0x001F` | load time | `world_update_load_time` | same | ported |
| `0x0020` | create agent (99) | `world_create_agent`, `CreateAgent` | same, with the four fields ASURA wrote as constants carried in `CreateAgent` (`h000b`, `h001e`, `h0023`, `h0027`; aeratemark `AgentPackets.rs:114-178`): the player's bytes unchanged (`CreateAgent::LIVING`), and an NPC (`h000b` 9), a gadget (type 2, `h000b` 1, its own float), a map object (type 3) and a ground item (type 4, the model its item id) with the values of all 129 first creates of `recordings/client/feature/isle/arrive-and-tour.jsonl` (`game/src/Districts/Sight.rs`); and `item_packets::ground_item_agent`, an item on the ground: type 4, the item id as model, every other field the recording's (`recordings/client/feature/items/ground-explorable.jsonl` seq 62, 1178) | ported |
| `0x0021` | remove agent | `world_remove_agent` | `agent_packets::world_remove_agent`, six bytes (OpenTyria `msgdefs.c:5418`; Rurik `schema/overrides.json` GAME_SMSG.33, read from the client) | ported; ASURA's eight bytes were the struct layer and crashed the client at `Array.h(587)` (corrected 2026-12-03, `docs/evidence/isle-of-the-nameless/crash-2026-12-03.md`) |
| `0x0022` | controlled agent | `world_update_controlled_agent` | same | ported |
| `0x0025` | agent update direction (15) | `agent_update_direction` / `_live` | `agent_packets::agent_update_direction`, both forms | ported |
| `0x0028` | agent stop moving | `agent_stop_moving` | `agent_packets::agent_stop_moving` | ported; also the answer to a click with no path, at once or when its cut-short leg is walked (row `0x803E`) |
| `0x0029` | agent move to point (18) | `agent_move_to_point` / `_live` | `agent_packets::agent_move_to_point`, both forms | ported |
| `0x002B` | agent update speed (11) | `agent_update_speed` / `_live` | `agent_packets::agent_update_speed`, both forms | ported |
| `0x002C` | agent update position (16) | `agent_update_position` | `agent_packets::agent_update_position` | ported |
| `0x002E` | `GAME_SMSG_AGENT_UPDATE_ROTATION` (14): agent, angle, 2.0944 | none | `agent_packets::agent_update_rotation`, the answer to `0x8040` | ported thin, from the retail recording (`strafe-and-turn.jsonl` seq 1555, 1667); the second field `0x40060A92` is every `0x002E`'s in all nine recordings and its meaning is open (question 16). Sent to the turner only, and never for a body the server turns |
| `0x0030` | character update info (94) | `character_update_info(name)` | `character_packets::character_update_info("")` | ported |
| `0x0037` | attribute points | `agent_update_attribute_points` | same | ported |
| `0x003A` | attributes (202) | `agent_update_attributes` | same | ported |
| `0x003C` | player flags | `player_update_flags` | same | ported |
| `0x0048` | display cape | `agent_display_cape` | same | ported |
| `0x0059` | player create (91) | `player_create` | same | ported |
| `0x005A` | player destroy | `player_destroy` | `character_packets::player_destroy`, six bytes (OpenTyria `msgdefs.c:5475`; Rurik GAME_SMSG.90) | ported; ASURA's eight bytes were the struct layer (corrected 2026-12-03) |
| `0x005D` | chat: the body, one fragment | `chat_message_core` | `chat_packets::chat_message_core` over `all_chat_body`, fragmented at 121 | ported: the body is a **coded string** (`0x0108 0x0107 text 0x0001`, `GmText.c:43-57` and `Rurik/studies/chat/FINDINGS.md:263`) and long text is fragmented, not truncated. ASURA's table and this tree before 0012 wrote bare text capped at 122, which is what left `/maps` past one frame |. Also sent as retail's server lines: the Advisory notices `[0x087B]` and `[0x087C]`, the throttle refusal `[0x086E 0xBC62 0xA705 0x385C]` and the emote line `[#id, 0x010D, player]` (`chat_packets::advisory_frames`, `emote_line_frames`; tests in `ChatPackets.rs` `recorded_tests` compare each with its record of `recordings/client/feature/chat/`)
| `0x005E` | chat: the server speaking | `chat_message_server` | `chat_packets::chat_message_server(player, channel)` | ported: `[u16 player, u8 channel]`, **5 bytes** (`msgdefs.info` `GAME_SMSG_0094`; bytes `5e00 0100 06`, `FINDINGS.md:264`). ASURA wrote two dwords; **it is sent now** (`answer_line`, `Channel_Global`) as `GmChat.c:116-143` sends it, and the owner's live client read `/maps`'s answer off the screen - the first authored text rendered on this channel in either server |. Also on channel 13 Advisory (notices and throttle refusal, `throttle.jsonl` seq 42, 161) and 6 Emote (`commands-and-emote.jsonl` seq 805, 1483)
| `0x0061` | chat: which player spoke | `chat_message_local` | `chat_packets::chat_message_local(player, channel)` | ported: `[u16 player, u8 channel]`, **5 bytes** (`msgdefs.info` `GAME_SMSG_0097`; bytes `6100 0100 03`). ASURA wrote two dwords |
| `0x006E` | visual equipment | `update_agent_visual_equipment` | same, with each position the character's display mode hides on this kind of map sent as zero (`characters::visibility::strip_visual`, from Rurik's; no capture shows a load under a hiding mode) | ported |
| `0x006F` | `GAME_SMSG_UPDATE_AGENT_VISUAL_EQUIPMENT_SLOT` (14): the agent, a position of the visual list, the item id or 0 | none: the row only | `misc_packets::update_agent_visual_equipment_slot`, sent after a display mode change (row `0x8057`), an equip and an unequip (rows `0x8030`, `0x804F`) | ported thin, from the retail recording (`recordings/client/raw/creation-armor-in-game-setting-unfiltered.jsonl` seq 490: `6f000000 b3020000 06000000 00000000`). Sent nowhere else: an equip still sends the whole `0x006E` |
| `0x0070` | hard mode | `hard_mode_unlocked` | same | ported |
| `0x008A` | cartography data (262) | `cartography_data` | `instance_packets::cartography_data` | ported |
| `0x008B` | map init start (14) | `map_init_start` | `instance_packets::map_init_start` | ported |
| `0x0094` | unlocked lists (662) | `map_update_unlocked_list` | same | ported |
| `0x0099` | map update current | `map_update_current` and its redirect form | both forms | ported |
| `0x009C` | morale | `agent_update_morale` | same | ported |
| `0x009F` | agent property, int | `agent_property_update_int` | same | ported: also an emote's animation - property `0x1C` looped (`/dance`) or `0x16` once (`/bow`), entice's `AgentProperty` - and property 8 = 1 while it holds the player, 8 = 0 on a move (`0x803D`, `commands-and-emote.jsonl` seq 806-807, 1336) or after the `/bow`'s 1000 ms (seq 1484-1485, 1545); a click to walk (`0x803E`) ends it too, which is not recorded |
| `0x0106` | unnamed (262), `[Dword]` | none | `chat_packets::unknown_command_answer(4)` | ported: retail's whole answer to an unknown slash command, value 4, the only recording of the header (`recordings/client/feature/chat/commands-and-emote.jsonl` seq 327); what it is, no source names |
| `0x00A2` | agent property, float | `agent_property_update_float` | same | ported |
| `0x00B0` | a player's party size | `player_update_party_size` | `party_packets::player_update_party_size`: word, byte, five bytes (OpenTyria `msgdefs.c:2972-2976`; Headquarter `packets.c:2975-2979`) | ported; ASURA's twelve bytes were the struct layer (corrected 2026-12-03) |
| `0x00B1` | a player's party | `player_update_party` | `party_packets::player_update_party`: two words, six bytes (OpenTyria `msgdefs.c:2978-2982`; Rurik GAME_SMSG.177) | ported; ASURA's twelve bytes were the struct layer (corrected 2026-12-03) |
| `0x00B5` | `GAME_SMSG_PREFERENCES_BLOB` (262) | none: ASURA does not send it (`docs/evidence/ui-settings-persistence.md` 3), and no research project does | `character_packets::preferences_blob`, in `Player::load_block` directly before `0x00DB`, carrying the blob the character's `0x8045` stored | **ported thin**, from retail recordings: the message sits between `0x008A` and `0x00DB` in a load and carries a count and that many bytes (`recordings/client/session/login-to-spawn-20261124-180308.jsonl` seq 1252-1254), and they are the bytes the client last uploaded (`recordings/client/feature/preferences/weapon-sets-travel-20261124.jsonl` seq 466, 1608). Thin in two ways. **A character that has never uploaded is sent no `0x00B5`**, where retail sends one on every recorded load: what retail sends a new character is not recorded - the only blob seen with every setting at its usual state is the 50 bytes of seq 1253, the same 50 Rurik recorded on another account (`research/Rurik/studies/newopcodes/FINDINGS.md:1846`). And this tree's exploration grid (`0x008B`, `0x008A`) is sent earlier in the load than retail's, so `0x00B5` follows `0x00DA` here and `0x008A` there |
| `0x00B6` | unlocked professions | `player_update_unlocked_professions` | same | ported |
| `0x00B7` | profession | `player_update_profession` | same | ported |
| `0x00DA` | skillbar (79) | `skillbar_update` | eight empty slots and eight zero masks, as ASURA sends them | ported |
| `0x00DB` | unlocked skills (518) | `update_unlocked_skills` | empty, as ASURA sends it | ported |
| `0x00E9` | the progress record (62) | `character_update_factions` | same | ported |
| `0x00EA`-`0x00ED` | the four faction caps | `faction_max` | same | ported |
| `0x00EF` | visibility flags | `char_visibility_flags`, always `FFFFFFFF, FFFFFFFF` | the character's display-mode byte under the mask `FF` at a load, and the echo of a `0x8057` | ported. The retail load is `FF, FF` (`recordings/client/raw/creation-armor-head-hidden-unfiltered.jsonl` seq 2383), not ASURA's `FFFFFFFF, FFFFFFFF`; a stored byte goes out in the same shape, as Rurik's `load_message` |
| `0x00F0` | initial effects | `agent_initial_effects` | same | ported |
| `0x00F2` | instance loaded | `instance_loaded` | same | ported |
| `0x00F3` | title rank data (34) | none: the row only (`packets.rs:771`) | `title_packets::rank_data`, out of `Titles.rs:371` during the load | ported thin, from the retail and Preforged recordings (section 5, the title block) |
| `0x00F4` | title rank display (8) | none: the row only (`packets.rs:772`) | `title_packets::rank_display`, after the load and on `0x8058`/`0x8059` (`WorldSession.rs:1525,1567,1577`) | ported thin, from the retail and Preforged recordings (section 5, the title block) |
| `0x00F6` | title track info (82) | none: the row only (`packets.rs:774`) | `title_packets::track_info`, out of `Titles.rs:379` during the load | ported thin, from the retail and Preforged recordings (section 5, the title block) |
| `0x013E` | item moved to a location | `item_move_to_location` | same; also the new stack of a split and an item picked up (rows `0x8075`, `0x803F`) | ported |
| `0x0139` | `GAME_SMSG_ITEM_UPDATE_QUANTITY` (10): item, quantity | none | `item_packets::item_update_quantity`, after a split and a merge (`recordings/client/feature/items/move-split-merge.jsonl` seq 93, 137) | ported, from the retail recording |
| `0x013C` | unnamed (7): a byte code, a dword | none | `item_packets::item_refused`, code 9 and the ground agent, for a pickup with no free slot (`recordings/client/feature/items/pickup-full-inventory.jsonl` seq 132) | ported thin, from the retail recording: only code 9 is recorded |
| `0x0152` | unnamed (12): stream, two items | none | `item_packets::item_swap_locations`, for a drag onto another item and an equip onto a worn piece (`recordings/client/feature/items/move-split-merge.jsonl` seq 195, `equip-swap.jsonl` seq 42) | ported, from the retail recording |
| `0x0159` | unnamed (8): item, agent | none | `item_packets::item_picked_up`, in a pickup (`recordings/client/feature/items/ground-explorable.jsonl` seq 1088) | ported, from the retail recording |
| `0x0162` | `GAME_SMSG_ITEM_UPDATE`: the named item record | none | `item_packets::item_update`, the new stack of a split in an outpost (`recordings/client/feature/items/move-split-merge.jsonl` seq 94) | ported thin, from the retail recording: the outpost-or-explorable selector is a reading (row `0x8075`) |
| `0x014B` | `GAME_SMSG_ITEM_CHANGE_LOCATION` (11) | none: the row only | `item_packets::item_change_location`, which moves each piece of a creation screen's new set from the backpack's slot 0 to its slot of the equipped bag | ported thin, from the retail recording (`recordings/client/raw/creation-armor-head-color-unfiltered.jsonl` seq 1205: `4b010000 0d000000 f3040000 22000000 02000000`). Sent nowhere else |
| `0x013F` | inventory create bag | `inventory_create_bag` | same | ported |
| `0x0141` | gold | `update_gold_storage` | same | ported |
| `0x0144` | item stream create | `item_stream_create` | same | ported |
| `0x0147` | weapon set | `item_weapon_set` | same | ported |
| `0x0148` | active weapon set | `item_set_active_weapon_set` | same | ported |
| `0x014D` | item remove | `item_remove` | same | ported |
| `0x015A` | item set profession | `item_set_profession` | same | ported |
| `0x015F` | create unnamed item (25) | `create_unnamed_item` | `item_packets::create_unnamed_item` | ported |
| `0x0161` | create named item | `create_named_item` | same | ported |
| `0x017C` | instance load head | `instance_load_head(pve, pvp)` | `(0x3F, 0x3F)` - ASURA's own default | ported |
| `0x017D` | the player's name | `instance_load_player_name` | same | ported |
| `0x0186` | player-data start | `instance_player_data_start` | same | ported |
| `0x015B` | unnamed in the table (10): an item id, twice | none: the row only | `item_packets::item_creation_redyed`, the third message of the answer to a creation-screen colour (`0x8084`) | ported thin, from the retail recording (`recordings/client/feature/character_creation/creation-armor-color-20261124.jsonl` seq 1275: `5b010000 20000000 20000000`). What the client does with it is not known; it is sent because the retail server sends it |
| `0x0188` | creation success (1092) | `char_creation_success` | same; its settings block carries **no armour pieces** (`CharacterHandler.rs`), where the login's `0x0007` now does and the retail server's `0x0188` does too (`recordings/client/raw/creation-armor-head-color-unfiltered.jsonl` seq 1298, five pieces with the chosen colours, each five bytes - file id, colours, a zero, and the item's dye tint - in slot order 4, 2, 6, 3, 5, which is how `0x0007` now sends them; the same message in `creation-armor-color-20261124.jsonl` lost those bytes to the cleaning of 2026-11-24). Not ported for the pieces. The projects disagree: GWPS builds the whole block (`GameSrv.c:1788-1798`), the ASURA test fork sends an empty one (`asura-world/src/creation.rs:476`) | ported: the u16 after the name is a **map id** - the capture carries the creation instance `416` there, and two lineages name the field `mapId`; OpenTyria's `0x2211` is its own filler (`docs/game-rules.md` E231) |
| `0x0189` | creation start | `char_creation_start` | same | ported |
| `0x018A` | player-data done | `instance_player_data_done` | same | ported |
| `0x018B` | creation error | `char_creation_error` | same | **ported thin**: the body is a `u32` code, and the code this tree sends is `0x0106` (262), which appears in no reading of the client's own create-error table - 25 "already have a character with the name", 29 "already in use", 31 "not permitted" per the binary read, 39 per a second client-table read (`docs/game-rules.md` E230) - so a refused name shows the client's generic network error instead of the name message |
| `0x018E` | the load is over | `instance_load_finish` | same | ported |
| `0x0196` | the entry position (26) | `instance_load_spawn_point` | same | ported |
| `0x0198` | manifest done | `instance_manifest_done(phase, map_id)` | the 877 sentinel then the map, as ASURA sends them | ported |
| `0x0199` | manifest phase | `instance_manifest_phase` | same | ported |
| `0x019A` | instance load info | `instance_load_info` | same | ported |
| `0x01A0` | the instance table (102) | `instance_table` | `instance_packets::instance_table` | ported: ASURA's shape, and the content is every map record (`basic.json`) with an `instance_value` - 137 pairs in ten batches |
| `0x01A6` | transfer game server info (46) | `transfer_game_server_info` (`game/mod.rs:839`) | `misc_packets::transfer_game_server_info` | ported |
| `0x01AC` | ready for a spawn | `ready_for_map_spawn` | same | ported |
| `0x01B3` | which party the character is in | `character_update_party` | same | ported |
| `0x01CC` | party player add | `party_player_add` | same | ported |
| `0x01D3` | party create | `party_create` | same | ported |
| `0x01D4` | party member stream end | `party_member_stream_end` | same | ported |
| `0x0056` | NPC definition | none: aeratemark `npc_update_properties` (`research/Kryta-aeratemark/game/src/Server/Packets/AgentPackets.rs:526-560`) | `npc_packets::npc_update_properties`, once per definition per connection, every field from the map's `agents.json` as `recordings/client/feature/isle/arrive-and-tour.jsonl` recorded it (seq 1158 on) | ported |
| `0x0057` | NPC model files | none: aeratemark `npc_update_model` (`AgentPackets.rs:562-575`) | `npc_packets::npc_update_model`, right after its `0x0056`; none for a definition with no files | ported |
| `0x009B` | NPC agent's own name | none: aeratemark `agent_update_npc_name` (`AgentPackets.rs:577-590`) | `npc_packets::agent_update_npc_name`, on every create of an agent with a name of its own (seq 1160, 3330) | ported |
| `0x006D` | NPC weapons | none: aeratemark `npc_update_weapons` (`AgentPackets.rs:592-608`) | `npc_packets::npc_update_weapons`, on every NPC create, `[agent, 0, 0]` for the unarmed (seq 1163, 1171) | ported |
| `0x0107` | gadget model declared | none | `agent_packets::gadget_declare`, once per model per connection, before its first gadget; the fields after the model carried raw (`recordings/client/feature/isle/arrive-and-tour.jsonl` seq 1100, 1486) | ported thin: no source names the fields |
| `0x0108` | gadget model declared by model alone | none | `agent_packets::gadget_declare_model` (seq 1500) | ported thin: as `0x0107` |
| `0x0115` | gadget flags | none | `agent_packets::gadget_set_flags`, after every gadget's `0x0020` (seq 1102, 1801) | ported; a use's or a timer's later flags are sent as the map's `gadgets.json` states them (the lever 4 and 3, the stand 11, 9; `recordings/client/feature/isle/gadgets.jsonl` seq 249, 317, 812-813, 1029) |
| `0x0111` | map object state | none | `agent_packets::manipulate_map_object2`, after a map object's `0x0020` (seq 1089) | ported thin: the create's values only; the shrine's later states and the skip's are not |
| `0x010E` | map object state | none | `agent_packets::manipulate_map_object`, after its `0x0111` (seq 1090); the load's lone `0x010E [37381, 1, 0]` (seq 1154) is not sent | ported thin: as `0x0111` |
| `0x010F` | map object byte | none | `agent_packets::map_object_0x010f`, after `0x010E` for the objects that had one (seq 1109) | ported thin: no source names it |
| `0x002A` | the walk to an agent | ASURA `game/mod.rs:2311-2336` (aeratemark `VendorPackets.rs:196-213`) | `agent_packets::agent_update_destination`, a talk's walk (seq 34) | ported thin: sent once at the talk, not repeated as the target moves (ASURA's approach is not ported) |
| `0x0080` | dialogue body | ASURA `dialog.rs:22-43` (aeratemark `DialogPackets.rs:43-58`) | `npc_packets::dialog_body`: one string id per page, never split (seq 37) | ported |
| `0x0081` | dialogue sender | `dialog.rs:45-50` | `npc_packets::dialog_sender` (seq 38) | ported |
| `0x007E` | dialogue button | `dialog.rs:52-61` | `npc_packets::dialog_button`, with the page's skill field (0xFFFFFFFF on every recorded button, where aeratemark sends 0 on one) (seq 39-42) | ported |
| `0x007A` | unnamed: a dword, three string ids, five dwords | none | `npc_packets::dialog_notice`, raw, before the body of the Master of Combat's attacking page (seq 134) | ported thin: the unprompted one at seq 260 is not sent, no source says what sends it |
| `0x010E`, `0x010F` (a use) | a map object's state changed by a gadget | none | `RunningCopy::use_gadget` and the timers (`game/src/Districts/Gadgets.rs`): the trebuchet `[55387, 2, 2]`, `[17, 2]`, `[12, 2]`; the obelisk `[6059, 1, 0]` with `0x010F` 6, then 2 (`recordings/client/feature/isle/gadgets.jsonl` seq 204, 248, 316, 815-816, 1031-1032), raw from the map's file, to the user and every other client that was created the object | ported thin: a client that creates the object later is told its create's state, not its present one |
| `0x002A` | agent sent walking at a point and an agent | none | `gadget_packets::agent_update_destination`, the walk to a gadget out of reach (`recordings/client/feature/isle/gadgets.jsonl` seq 34, 183) | ported thin: as `0x8051` |
| `0x003B` | an agent and three bytes, raw | none | `gadget_packets::agent_0x003b`, `[me, 6, 0, 0]` while carrying and `[me, 6, 0, 5]` after (`recordings/client/feature/isle/gadgets.jsonl` seq 146, 209) | ported thin: the recorded values, whatever the character; no source names the field |
| `0x0047` | two dwords, a point and a word, raw | none | `gadget_packets::shot_0x0047`, `[16.0, 0.25, impact, 0]` when the trebuchet's shot lands (`recordings/client/feature/isle/gadgets.jsonl` seq 400) | ported thin: raw |
| `0x00A1` | an effect at a point | none | `gadget_packets::play_effect_at`, the shot's effect 151 at its impact 5.076 s after the fire (`recordings/client/feature/isle/gadgets.jsonl` seq 342), to every client in the copy | ported |
| `0x00CF` | an agent and a dword, raw | none | `gadget_packets::agent_0x00cf`, `[me, 6]` opening each Obelisk Lightning strike, with `0x009F [10, me, 499]`, `0x00A2 [17, me, -0.0592784]` and `0x009F [20, me, 396]` (`recordings/client/feature/isle/gadgets.jsonl` seq 1037-1040), every 2.5 s while the player stands within earshot of the enemy-held obelisk; the body loses that share of its maximum Health | ported thin: raw; the strike's target is the first player in range, where the wiki says one chosen at random |
| `0x0112` | a gadget and a byte, raw | none | `gadget_packets::gadget_0x0112`, the stand's 6 at the capture and 2 when it turns (`recordings/client/feature/isle/gadgets.jsonl` seq 814, 1030) | ported thin: raw |
| `0x0151` | a word and the bundle held, raw | none | `gadget_packets::bundle_held`, `[1, item]` at a pickup, `[1, 0]` at a release (`recordings/client/feature/isle/gadgets.jsonl` seq 142, 205) | ported thin: raw |

The isle's NPCs carry two messages more, already ported above: `0x0161` for each held item and ground item (once per item per connection; the sniffer cut the last modifier dword of every `0x0161` in `recordings/client/feature/isle/arrive-and-tour.jsonl`, and Preforged's logger of the same map, `research/preforged/bin/PacketLogger/packets-1360-15821281.jsonl.part001`, gives the whole list for 24 item kinds - the rest are sent with the recorded prefix, `modifiers_complete: false` in the file: **ported thin**) with `0x015A` for an item made for a profession; and `0x009F 36`, the level, before `0x00F0` for the two NPCs that had one (seq 1333, 1339), with `0x009F 11` and `0x00A2 44` after `0x006D` where recorded. Left out, with no meaning in any source: `0x00A6 [56, 8, 0]` (seq 1335), the students' conditions (`0x009F 6`, `0x00F1`, `0x00A2 44` as they changed), `0x009F 21/48/58/60`, the pet's `0x002F`, and the three spirits a cast summoned (A108, A112, A115).

**Score: 79 of ASURA's ported or ported thin, 0 missing; 12 more from recordings (`0x006F`, `0x00B5`,
`0x00F3`, `0x00F4`, `0x00F6`, `0x014B`, `0x015B`, `0x0139`, `0x013C`, `0x0152`, `0x0159`, `0x0162`).**

### 4.3 Builders ASURA has that no message above covers

`map_update_current_redirect` (`0x0099` in its four-byte-header form), `map_init_start` and
`cartography_data` (counted above), `create_unnamed_item`, `agent_update_effects` (`0x00F1`,
which ASURA's table marks `Known` and its travel sends), `agent_update_direction`/`_speed`/`_position` and their `_live` forms, and
`equipped_slot` (the item-kind to slot table, which this tree has as
`creation::equipped_slot`). The `_live` forms exist because the live client's structs differ from the
sniffer's; this tree has both forms of each movement builder (`agent_packets`, 4.2) and
`agent_update_effects` (`AgentPackets.rs:334`).

### 4.4 A player's effects, Health, death and return (from the retail recordings of 2026-12-02)

ASURA sends none of these. Each is ported from a retail recording on map 280
(`recordings/client/feature/isle/students.jsonl`, `torches.jsonl`, `master-of-hexes-death.jsonl`;
decoded in `docs/evidence/recordings-2026-12-02/isle-conditions-torches-death.md`, tests 25, 26, 29),
with aeratemark's fork as the second source for the effect, death and resurrection messages
(`research/Kryta-aeratemark/game/src/Server/Packets/SkillPackets.rs:362-386`,
`InstancePackets.rs:244-262`, `game/src/Skills/Wire.rs:378-490`). Every one goes to the body's own
client only: no recording shows what another player in the copy is told.

| header | message | recording | this tree | verdict |
|---|---|---|---|---|
| `0x0042` | effect put on [agent, skill, rank, id, seconds] | students seq 175, torches seq 76; practice-target seq 104 | `effect_packets::effect_applied`, from `Effects.rs` `BodyEffects::apply` | ported thin: the effects map 280's areas put on, and a player's own skill's on itself (4.4a); never for a creature (own-skill seq 68-71, `BodyEffects::apply_to_creature`); the id is this copy's lowest free one, retail's scheme is not known |
| `0x0043` | effect renewed [agent, rank, id, seconds] | students seq 191 (47 in the file) | `effect_packets::effect_renewed`, on each pulse of an area | ported |
| `0x0044` | effect taken off [agent, id] | students seq 338, death seq 334, 340 | `effect_packets::effect_removed` | ported |
| `0x009F` 6 / 7 | a mark on / off: the class's with the first / last of it, the skill's own with each | students seq 176, 339; torches seq 77-78, 323-324, 1024 | `effects.json` marks, sent by `BodyEffects` | ported |
| `0x00F1` | the status word, when the effects change it | students seq 177, 340; death seq 329, 343, 401 | `agent_packets::agent_update_effects` | ported thin: retail's base bits 0x60000 of that session are not sent (no source names them) |
| `0x009F` 42 | maximum Health, when an effect lowers it and at a death | students seq 2266, 2478; death seq 337 | `agent_property_update_int` | ported |
| `0x00A2` 44 | Health regeneration rate, pips x 2 over maximum Health, when it changes | students seq 178, 341, 402-486, 2267 | `effects::regeneration_frame` | ported; natural regeneration's first pip 5 s after a degeneration ends (Burning's 2 s, seq 1850, unexplained) |
| `0x009F` 32 | natural regeneration has brought Health to its top | students seq 574, 1266, 2474 | `Life.rs`, in place of a 44 of zero | ported (meaning in no source) |
| `0x0027` | walking speed, when an effect changes it | students seq 1387, 1569 | `effect_packets::agent_update_speed_base` | ported |
| `0x003B` | an attribute's rank [agent, attribute, base, effective], when an effect raises or lowers it | practice-target seq 105-111, 326-332 (Seven Weapon Stance); students seq 644-646, 875-877 (Weakness) | `skill_packets::agent_update_attribute`, from `BodyEffects` for an effect whose skill names the attributes it raises; the ranks are `Unit`'s, which a load leaves at 0 | ported thin: Weakness's lowering names no attributes in its file and is not held; a character's own ranks are not stored, so a live body raises from 0 |
| `0x009C` | morale at a death | death seq 330 | `agent_update_morale` | ported (sent only when the death cost morale: aeratemark) |
| `0x00EE` | attribute 10, morale, by -15 | death seq 331 | `death_packets::character_attribute_delta` | ported |
| `0x009F` 3 | [agent, 0] at a death | death seq 332 | `Life.rs` | ported (meaning in no source) |
| `0x00D0` | [agent] at a death | death seq 333 | `death_packets::agent_death_0x00d0` | ported (meaning in no source) |
| `0x009F` 41, `0x00A2` 43 | maximum Energy and a zero Energy rate at a death | death seq 335-336 | `Life.rs` | ported |
| `0x002D` | the player is dead | death seq 345 | `death_packets::agent_player_die` | ported |
| `0x0026` | flags 4 at a death, 5 at the return | death seq 346, 408 | `death_packets::agent_update_flags` | ported |
| `0x0180` | the countdown: 0x0575, 5, 0, 10000 | death seq 348 | `death_packets::instance_countdown`, aeratemark's wire form | ported |
| `0x017E` | the countdown stops | death seq 380 | `death_packets::instance_countdown_stop` | ported |
| `0x00BA` | mission stream start | death seq 381 | `death_packets::mission_stream_start` | ported |
| `0x0025`, `0x002C` | the facing and the place at the resurrection point | death seq 383, 393 | `agent_update_direction`, `agent_update_position`; the point is `resurrection_points.json` | ported |
| `0x00A2` 43, `0x009F` 8, `0x00A2` 52, `0x009F` 54, `0x00A2` 55 | the return's Energy rate, [8, 0], Energy given (1.0), "+21", Health given (1.0) | death seq 402-406 | `Life.rs` | ported thin: the Energy rate is `body.json`'s 2/3 a second over the maximum, where retail sends 0.66 over it |

| sequence | recording | this tree | verdict |
|---|---|---|---|
| a map's effect area | put on at once when the player is inside, renewed every 3000 ms pulse, taken off one duration after the last renewal; an end on the next pulse is a whole taking-off and putting-on in one batch (students seq 175-341, 1698-1705) | `Life.rs`, `CopyLife::step_player`; the areas and their bounded radius are map 280's `effect_areas.json` | ported |
| a player's death | the 17-message tick, seq 329-348 | `Life.rs`, `death`: Rurik's seven in order and retail's ten; the maximums after the first effect taken off, which is the recorded place for two effects | ported thin: the place of the maximums among three or more effects, and a death with no morale cost, are not recorded |
| the return | seq 380-408, 10.1 s after the death | `Life.rs`, `return_at`, at the countdown's end | ported thin: the area's agents retail streams between `0x0025` and `0x002C` (seq 384-400) are not sent |

### 4.4a A player using its own skills (from the retail recordings of 2026-12-02)

Ported from `recordings/client/feature/isle/own-skill.jsonl` (test 31, Putrid Bile on agent 29) and
`practice-target.jsonl` (test 23, Seven Weapon Stance), decoded in
`docs/evidence/recordings-2026-12-02/isle-attacks-and-skill.md`; where a kind of skill is recorded once,
Rurik's order of a cast (`docs/port/28-skill-system.md`, "The order of a cast"). Every frame goes to the
caster's own client: the recordings are that client, and what the copy's other players are told is not
recorded. Built in `game/src/Skills/Spell.rs`, `game/src/Districts/Running.rs` (`use_skill`,
`step_casts`) and `game/src/Server/Packets/SkillPackets.rs`.

| header | message | recording | this tree | verdict |
|---|---|---|---|---|
| `0x00E4` | the order is issued [caster, skill, copy] | own-skill seq 51; practice-target seq 99 | `skill_packets::skill_activate` | ported |
| `0x00A2` 62 | Energy spent, -cost over maximum Energy | own-skill seq 52; practice-target seq 100 | `Spell.rs`, `Casts::begin` | ported |
| `0x00A0` / `0x009F` 60 | a skill with an activation begins [caster, target, skill] | own-skill seq 53 | `skill_packets::agent_property_update_int_target`; `0x009F` without a target (Rurik) | ported; the form without a target is Rurik's, not recorded |
| `0x009F` 8 | 1 at the order, 0 and 1 after the landing, 0 at the aftercast's end | own-skill seq 54, 72-73, 82 | `Spell.rs` | ported (meaning in no source) |
| `0x00E5` | the recharge starts [caster, skill, copy, seconds], one activation after the order | own-skill seq 65; practice-target seq 101 | `skill_packets::skill_recharge`; none for a skill with no recharge (Rurik) | ported |
| `0x009F` 58 / 48 | finished [caster, 0] / an instant skill [caster, skill] | own-skill seq 66; practice-target seq 102 | `spell::landing_head` | ported |
| `0x009F` 21, `0x00A0` 20 | the visual on the caster (record +0x78), on the recipient (+0x7C, recipient first) | practice-target seq 103; own-skill seq 67 | `spell::landing_head`, from the skill's record | ported |
| the effect | a hex on a creature: marks 1 and 9, `0x00F1` 0x0C00, `0x00A2` 44 at the rank's pips; a stance on the caster: `0x0042`, `0x003B` | own-skill seq 68-71; practice-target seq 104-111 | `effects.json` rows 2058 and 3426 driving `BodyEffects`; a progression ("1...3") read at the caster's rank | ported thin: only a skill with an `effects.json` row has its effect applied (the log names every other); `0x009F [42, 25, 505]` with the stance (seq 112, 333) is in no source and not sent; the stance's attack speed is not held |
| `0x00E3` | the order is complete, one aftercast after the landing; in the batch for an instant skill | own-skill seq 81; practice-target seq 113 | `skill_packets::skill_activated` | ported |
| `0x00E6` | the recharge is over, exactly the recharge after `0x00E5` | own-skill seq 161; practice-target seq 374 | `skill_packets::skill_recharged` | ported |
| the effect's end | a creature: marks 7, `0x00F1`, 44 to 0, with no `0x0044`; the caster: `0x0044`, `0x003B` | own-skill seq 220-223; practice-target seq 325-332 | `CopyLife::step_creatures`, `CopyLife::step_player` | ported |

| sequence | recording | this tree | verdict |
|---|---|---|---|
| a skill with an activation | E4 batch -> E5 batch one activation later -> E3 batch one aftercast later -> E6 the recharge after E5 (own-skill seq 51-161) | `Spell.rs`, stepped by the copy's life clock | ported |
| an instant skill | one batch E4 ... E3, E6 the recharge later (practice-target seq 99-113, 374) | `Casts::land_at_once` | ported |
| a refused use | not recorded on this build | nothing is sent; the session logs the reason | missing (no source on this build) |
| an attack skill | E4, adrenaline, E5 at the hit (master-of-damage seq 45-63) | not used | missing: no attack and no adrenaline in this tree |

### 4.5 A player's attack on an NPC (from the retail recordings of 2026-12-02)

ASURA sends none of these. Each is ported from a retail recording on map 280
(`recordings/client/feature/isle/practice-target.jsonl`, `armour-suits.jsonl`, `master-of-damage.jsonl`,
`own-skill.jsonl`; decoded in `docs/evidence/recordings-2026-12-02/isle-attacks-and-skill.md`, tests 23,
24, 27), by `game/src/Combat/Fight.rs`; the numbers are `combat.json` and the map's `npc_combat.json`.
The tests are `game::combat::fight::tests`, frame for frame against those records. What a swing does goes
to the attacker's own client; an NPC's death and return to every connection that was told the NPC. No
recording shows what another player watching is told of a swing.

| header | message | recording | this tree | verdict |
|---|---|---|---|---|
| `0x0035` | attack speed [agent, base, modifier] at the order, only when it is not the one the client was last told | practice seq 129; armour seq 68, 99, none at 206 | `combat_packets::agent_update_attack_speed` | ported: the base is the weapon's `attack_seconds`, the modifier 1.0 - nothing in this tree changes it yet (Seven Weapon Stance's 0.67 is a skill's) |
| `0x00A0` 4 | a swing begins [4, me, target, 0] | practice seq 130, 149; armour seq 69 | `combat_packets::swing_begins` | ported: every `swings` interval of `combat.json` (1330 ms, 891 ms); an interval no recording measured is not started |
| `0x009F` 8 | [8, me, 1] at the order; [8, me, 0] at the next swing after the target died, and when a move or an emote stops it | practice seq 131, 315; armour seq 152, 256; master seq 341 | `Fight::start`, `Fight::stop` | ported |
| `0x009F` 3 | [3, me, 0] after [8, me, 0] when a swing had begun and not landed | armour seq 257; own-skill seq 20 | `Fight::stop` | ported (meaning in no source) |
| `0x009F` 1 | [1, me, 0] as a swing lands | practice seq 140 | `Fight`, `land` | ported (meaning in no source) |
| `0x00CF` | adrenaline gained [me, 25] as a swing lands | practice seq 141 | `combat_packets::adrenaline_gained`, `adrenaline_per_hit` | ported: what the player holds of it is not kept (skills) |
| `0x009F` 42 | the NPC's maximum Health with the first hit it takes on a connection, never again | practice seq 142; armour seq 211, none at 75 | `Fight`, `hit` | ported |
| `0x00A3` 16 / 17 | damage / a critical [kind, target, me, -points/max]; overkill sent whole | practice seq 143, 181, 307 | `combat_packets::damage` | **ported thin: no number is sent live.** The number is `game/src/Combat/Damage.rs` (Rurik's measured formula, its pinned bands passing), and it needs the weapon attribute's rank, which this tree does not hold (`Player.rs:197` sends 42 zeros). A live swing lands nothing; the tests hand in the recorded numbers |
| `0x00A2` 44 | an NPC's regeneration from 5 s after its last hit, one quantum more every 2 s; a hit on a regenerating NPC tells zero after its damage | armour seq 301, 318, 347 | `effects::regeneration_frame`, `Unit`'s natural regeneration | ported thin: what an NPC is told when it regenerates to its top is in no recording, so nothing is sent then |
| `0x00F1`, `0x0026` 8 | an NPC's death [npc, 0x10], [npc, 8], 250 ms after the lethal hit | practice seq 311-313 | `Fight`, `death_after_hit_ms` | ported |
| `0x00F1`, `0x00A2` 55, `0x0026` 9 | its return in place [npc, 0], [55, npc, 1.0], [npc, 9], Health full, the map's time after the death | practice seq 554-557 (30.000 s) | `npc_combat.json` `respawn_after_ms` | ported: 30 s recorded for the Suit of 60; the other targets' 30 s is Rurik's and the wiki's, the masters' 2 min the wiki's, unrecorded |
| `0x00A2` 55 | the Master of Damage's heal before a lethal hit, after the hit is sent whole: [55, 92, 1.0] | master seq 219-220 | `heals_before_lethal` | ported |
| `0x005D`, `0x005F` | the Master's lines on channel 11 under his name: the average every 5 s (string 49949), the total (49948) and the best second (49950) | master seq 103-104, 175-176, 259-260, 329-330, 349-350, 401-402 | `chat_packets::chat_message_npc`, `judges` in `npc_combat.json` | ported thin: the average divides by the seconds up to the last that held damage, the one reading that fits all four reports; a window with no damage says nothing (no recording); his idle end is not ported (no recording) |
| `0x009F` 65, `0x002F` | before each closing line [65, 92, 0]; his team 'nonc' after the total and 'mon1' after the best second, with a heal of what he lacked [55, 92, lacked/max] | master seq 348-353, 400-405 | `combat_packets::agent_update_allegiance` | ported (65's meaning in no source) |

| sequence | recording | this tree | verdict |
|---|---|---|---|
| the attack | order, swing, hit 344 ms (stanced) or 563 ms after it, next swing 891 or 1330 ms after the last, to the target's death | practice seq 128-315 | `Fight::step` | ported thin: the damage number (above) |
| a stop | a move or an emote: [8, me, 0] and [3, me, 0] inside a swing, before the move's answer or between the emote's line and its animation | armour seq 151-152, 255-257; master seq 339-343 | `stop_attack_on_move`, `perform_emote` | ported |
| the Master of Damage's test | his clock counts the player's damage by the second; reports every 5 s; `/bow` aimed at him closes it at his next second, the best second 8 s later | master seq 43-405 | `Fight`, `judge` | ported thin: the parts above |

## 5. The sequences - the protocol is also the order

| sequence | ASURA | this tree | verdict |
|---|---|---|---|
| the greeting before the login | `session_info` then `heartbeat` | same | ported |
| the login answer | one `character_info` per character, `account_settings`, `friend_stream_end`, `account_info`, `request_response` (`asura-auth/src/lib.rs:669-746`) | same five, same order | ported |
| the creation conversation | `0x8089` -> the player-data block; `0x808A` -> the PvP half; `0x8060` -> removals, `0x00DB`, `0x00B7`, the new set; `0x808B` -> `0x0188` + `0x0099` (`creation.rs:190-519`) | same | ported, with the answer to `0x8060` taken from the retail server instead (`recordings/client/raw/creation-armor-head-color-unfiltered.jsonl` seq 1194-1225): the removals, `0x00B7`, `0x00DB`, and for each new piece `0x0161`, `0x015A` with the profession on screen, `0x013E` into the backpack's slot 0, `0x014B` to the equipped bag. ASURA and GWPS send `0x00DB` before `0x00B7` and add each piece to the equipped bag directly with no `0x015A`. Two things follow from the retail order: the creation backpack must be empty, so the two stacks the reference seeds there are removed from `config/flavors/Vanilla/World/creation/inventory.json` (the retail backpack is empty on the creation screen and on the new character, seq 10-660 and 1308-1333); and `0x00DB` still carries this tree's empty list where the retail server sends 520 bytes. And one message more than ASURA answers: after each `0x8060` the client sends seven `0x8084` (`{u8 equipSlot, u8 colour}`, slots `4, 2, 3, 6, 5, 0, 1`) carrying the armour colours it picked, and one more for every colour changed by hand. ASURA ignores them; this tree answers each as the retail server does and keeps the colour on the created character (3.2, row `0x8084`) |
| the items ask | the stream, the bags and items, four weapon sets, the gold, four faction caps, the hard-mode flag, the character summary, the map, ready-for-spawn, the manifest (`item.rs:70`) | same, plus the reference's own `0x0196`-before-manifest order | ported |
| the spawn ask | the entry point (`agent.rs:1219`, `map.rs:13-20`) | the same one frame | ported |
| the players ask | 34 frames, in one order (`player.rs:382-388` for the party) | the same 34 in order, with the title definitions during load and the test display selection afterward | ported for the ASURA block |
| title definitions and selection (`0x00F3`, `0x00F6`, `0x8058`, `0x8059`, `0x00F4`) | `asura-protocol/src/packets.rs:422-423,771-774` defines the messages; ASURA has no title handler | The Northlands capture places the title block after progress and flags and before `0x018E` (seq 534-582). Kryta sends current and next ranks before their track and omits deprecated rows 11 and 12. Retail selection returns a single displayed rank (`login-unfiltered-9292.jsonl`, seq 659-775). Hide clears it with rank zero (Preforged `packets-1360-15821281.jsonl:36252`). The loaded district distributes this value to peers. | ported thin, from the recordings named here (ASURA has no title handler). The test states, selection, and clear are sent. Earning and persistence are outside this slice. [Title research](19-title-research.md) |
| custom title text (the client link) | ASURA `asura-webgate/src/lib.rs:136-195` has the stock login routes, and none for this | A patched client is given public custom text for rows numbered 48 and above, from the same world-pack catalog that supplies the gameplay title records. `Kryta.dll` receives it over the client link, a connection of its own to the login program (`authserver/src/Server/client_link.rs`, messages in `tools/client-link`). The stock login and title packet layouts stay the same, and nothing is added to the game connection. | no source: no project and no recording has it. Kryta's own custom-client feature, added and approved by the owner. Rebuilt on the DLL platform and tested by the owner on 2026-11-23. [The client platform](22-client-platform.md), [title research](19-title-research.md) |
| one login per account | OpenTyria `AuthSrv.c:792-796` meets the case, refuses the new login and leaves the kick as a note; `ENetError` 0x23, "another client has connected using your account", is in Headquarter `code/client/error.c:33` and Eden `docs/re/auth-messages-atoc.md` | A login closes the login connection that held its account (`authserver/src/Server/logins.rs`), and the world closes that client's gameplay connections when the new login reaches a map (`game/src/Accounts/Logins.rs`; the login's number travels on the travel row) - owner, 2026-11-23. The displaced client is sent nothing: no source shows the message that carries 0x23 to a client that asked nothing. | **ported thin** - the owner's rule in both programs, without retail's notice |
| the travel | `0x00F1` (`agent_update_effects`), `0x0028`, the redirect `0x01A6`, `0x0099` in its twelve-byte form, `0x00B0`, `0x00B1`, `0x005A`, `0x0021` (`travel.rs:480-518`) | the same eight, in the same order, out of `begin_transfer` | ported: the crossing starts it from a step (`cross_portal`) and hands its landing over; the seat reservation is 7.4's named difference |
| a player joining a map others are in | `introduction` (`0x0059`, `0x00B0`, `0x00B1`, `0x0020`) and `farewell` (`0x005A`, `0x0021`) (`instance.rs:432-473`, `player.rs:499-532`) | the same, plus the worn items in the unnamed form and the agent's look, out of `game/Districts/Peers.rs` | ported |
| chat | `0x005D` body plus `0x0061` who spoke, and every generated answer printed (`chat.rs:193-353`) | `0x005D`* then `0x0061`, broadcast to the map and district, and every generated answer **sent** as `0x005D`* + `0x005E` on `Channel_Global` | ported with one corrected divergence: ASURA prints the answers and its two tags are eight body bytes where the wire has three. The reference sends them (`GmChat.c:116-143`), the client renders the pair (`Rurik/studies/chat/FINDINGS.md:263-268`), and both frames go to the asker rather than the body to everyone plus a tag to one (`0012-chat-text-is-sent.md`) |
| a map's own agents (the isle, map 280) | none: ASURA creates no NPC | `recordings/client/feature/isle/arrive-and-tour.jsonl` (`isle-arrival-dialogue-gadgets.md` A.3-A.5): the map objects and gadgets in range after `0x001F` and before `0x0059` (seq 1088-1116), the rest of the load, `0x018E`, then the gadgets and NPCs in range (seq 1155-1375), in creation order; while walking, each agent created within its kind's range (5000; a map object 10000) and removed with a lone `0x0021` beyond it, re-created without its definition, gadget model or items (`RunningCopy::load_content`, `update_sight`; `game/src/Districts/Sight.rs`; tested field by field, `the_isle_s_load_is_retail_s_message_for_message`, `a_walk_past_an_npc_creates_removes_and_re_creates_it_as_retail_does`) | ported thin: nothing moves, fights or talks; patrollers stand where first created; `0x0194 [0]` and `0x010E [37381, 1, 0]` (seq 1153-1154) not sent |
| a talk to an NPC and its pages | ASURA's dialogue (`dialog.rs:357-371`, `Page::frames`, through aeratemark `NpcHandler.rs:423-439`): body, sender, buttons, `0x009F [12, npc, 0]`, all at once | `recordings/client/feature/isle/master-of-combat-dialogue.jsonl` (`isle-arrival-dialogue-gadgets.md` B): `0x8039` -> `0x002B`, `0x002A`, then the page; a page is `[0x007A]`, `0x0080`, `0x0081` at once, then each `0x007E` and the closing `0x009F [12, npc, 0]` 150 ms apart by the copy's clock (`RunningCopy::owe`); `0x803B` -> the page it opens. Tested field by field and spacing by spacing against the whole recorded conversation (`the_master_of_combat_s_conversation_is_retail_s_message_for_message`) | ported thin: the walk is not waited for; only the Master of Combat has pages (`maps/unplaced/280/dialogues.json`) |
| the Master of Items' gadgets (the isle, map 280) | none | `recordings/client/feature/isle/gadgets.jsonl` (`isle-arrival-dialogue-gadgets.md` section C), from the map's `gadgets.json` (`game/src/Maps/Gadgets.rs`, `game/src/Districts/Gadgets.rs`): the lever refuses while the trebuchet is broken; the repair kit carried to it repairs it (`0x010E [55387, 2, 2]`, the release); the lever loads (`[17, 2]`, `0x0115` 4) and fires (`[12, 2]`, `0x0115` 3); the shot's effect 5.076 s on and its landing 7.1 s on with its sixteen hits counted (`RunningCopy::shot_hits`); the flag carried, dropped and carried again; the stand captured with it, a new flag at its spawn point, the obelisk turning 30 s later and striking the player every 2.5 s within earshot (tested field by field: `the_lever_answers_nothing_while_the_trebuchet_is_broken`, `the_repair_kit_repairs_the_trebuchet_which_is_loaded_and_fired_as_recorded`, `the_flag_captures_the_obelisk_which_turns_and_strikes_as_recorded`) | ported thin: the shot's hits do nothing - the recorded `0x00A2 17`, `0x00F1 16`, `0x0026 8` kill (seq 384-441) and the targets' return 30 s later (seq 825-873) wait for an NPC's death; a gadget's present state is not given to a client that creates it later; the morale boost for holding a flag (not reached in the recording) is not built |
| the exploration grid | `0x008B` then `0x008A`, 0.58-0.73 s into the load, once per instance (`cartography.rs`, `map.rs:22-48`) | the same two, right after the instance's record, with every band empty (`maps::cartography::init_frames`) | ported |
| the instance table | `0x01A0` batches of fifteen pairs, in the same phase (`instance_table.rs`, `map.rs:49-58`) | the same batches, from every map record with a value (`maps::instance_table::table_for`) | ported |

## 6. What the protocol audit says, in numbers

| | count |
|---|---|
| messages ASURA's code handles (client -> server) | 37: 36 marked `Handled`, plus `0x80C1` |
| ... this tree handles as ASURA does | **35** |
| ... this tree handles, ported thin | **2** (`0x8029`, `0x808B`) |
| ... this tree does not handle | **0** |
| messages this tree handles that ASURA does not | **9**: `0x8045`, `0x8057`, `0x8058`, `0x8059`, `0x8084`, `0x8075`, `0x8069` and `0x803F` (from recordings, 3.2), and the district-count query `0x800B` on the auth connection, answered with that connection's `0x001A` (`authserver/src/Server/session.rs`, `QUERY_INSTANCE_COUNT`; in no table of section 3 or 4) |
| messages ASURA emits (server -> client) | 87 |
| ... this tree emits | **87** (8 auth, 79 game), one of them ported thin (`0x018B`) |
| ... this tree does not emit | **0** |
| messages this tree emits that ASURA does not have | 13: the district-count answer on the auth connection, and `0x006F`, `0x00B5`, `0x00F3`, `0x00F4`, `0x00F6`, `0x014B`, `0x015B`, `0x0139`, `0x013C`, `0x0152`, `0x0159`, `0x0162` (from recordings) |
| sequences | **13**: the 11 of ASURA's ported, none ported thin and none missing; the title block, ported thin from recordings; and the custom title text, which has no source |
| the packet table | identical, 782 rows (682 game + 100 auth) |
| `ASURA/crates/asura-world/src` | 35 files | all 35 have a verdict in 9: 28 ported (code or data), 4 this tree's arrangement, 3 ASURA's own harness |

## 7. The defects, in the order the client feels them

1. **The movement family walks on the map's own graphs, loaded from the shipped cache at start-up.** The five frames and their
   `_live` forms, `AgentState`, `densify`, the cadence, the tolerance and the four handlers are
   `ASURA`'s; the tick carries elapsed time. The **archive is ported** (`game/Pack/`): the index
   (`Gwdat.rs`) turns a file id into an entry - this machine's `Gw.dat` holds 156,315 of them - and the
   decoder (`FaCompress.rs`) turns a compressed entry into bytes, proved against three real map blobs
   that decode to exactly the size they announce and start with the RIFF signature `ffna`. The blob's
   parse (`Terrain/MapData.rs`, `map_data.rs`), the dumped form (`Terrain/GraphDump.rs`,
   `graph_dump.rs`), the table-driven arithmetic (`Terrain/PathTables.rs`: `PathReciproc` and
   `PathSqrt`) and the finder (`Terrain/Pathfind.rs` plus `Pathfind/Directional.rs`) are all in, and
   the world installs them before its listener opens (`worldserver/src/main.rs`, port of
   `ASURA/crates/asura-worldserver/src/main.rs:366-391`). Kryta deliberately omits ASURA's archive
   fallback: it loads the shipped `PathGraphs` cache, binds whichever maps it contains, and a map with
   no graph answers `NoGraph` and nothing on the wire (`docs/decisions/0015-headless-navigation-assets.md`).
   The importer remains an offline management capability. It was proved against this machine's archive:
   map 148 - entry
   `0x0001B97D`, whose path chunk is `0x20000008` (`0xEEFE704C` signature, version 12) - walks from its
   own spawn point `(9541.87, 4796.46)` to `(9600, 4850)` with `Found`.
   The three move handlers broadcast their answer to the other players in the copy before the walker
   itself (`agent.rs:849-855`, `1041-1042`, `1103-1104`, `1171-1174`), which is `RunningCopy::broadcast` here.

2. **The items block goes without `0x015E`** (the low-detail item), and so does ASURA's: the message is
   observed in a capture and emitted by neither implementation, so it is not this tree's to invent.
3. **The instance table carries the whole catalogue.** ASURA's batch shape goes on the wire and its
   content is every record the pack gives a value to: **137 pairs** in ten `0x01A0` batches - 17 of them
   hosted maps and 120 that are destinations only (`ASURA/crates/asura-world/src/instance_table.rs:63-71`
   keeps a record its own catalogue reader skips). A record with no type is a record like any other and
   `MapEntry::is_hostable` is the difference: a travel or a crossing that names one is refused, exactly
   as `catalogue::entry` answers `None` for it (`ASURA/crates/asura-world/src/catalogue.rs:54-63`).
4. **The travel is ported with its cycle and its doorway crossing; the seat reservation is not.** The
   eight frames, the two triggers (`/tp`, the world map's `0x80B1`; ASURA's third, the touch it read in `0x80C1`, is the player's selection and started nothing), the
   `is_explorable` switch and the hand-off row are ASURA's. Three parts are named, each with its reason:
   - **The seat reservation** (`travel.rs:419-431`, `placement::Placement::reserve`) is ASURA's own
     deployment accounting - a world registry, leases and a heartbeat, which is the multi-process
     arrangement this tree's structure does not have (rule 0's scope is the protocol; the arrangement
     is the reference's). The capacity it enforces has a counterpart here: a district holds
     `World.DistrictAllotment` players, a full outpost opens the next district and a named full district
     is refused (`game/Districts/mod.rs`, `enter`, R5/R22/R58).
   - **The entry's facing is pack data**: a spawn point states the direction a character entering there faces (the point's `angle` in its map's `spawns.json`, ASURA `agent.rs:460-476`, `Standing::at_spawn`), so the create message carries the point's own vector instead of the neutral +y, and map 148's three points are the pack's own (`Outposts/148/spawns.json`), two of them with an angle.
   - **The doorway crossing** is ported (round 18): `game/Maps/Portals.rs` is `portals.rs` whole - the
     wall test, the point box, `Crossed`, and the three lookups - with the data in each map's own
     `portals.json` in the world pack (`arches`, and `arrivals`, which carry the facing as `angle`;
     `game/src/Maps/Pack.rs`, `docs/decisions/0014-the-world-content-is-a-pack.md`), and `cross_portal` (`game/Handlers/TravelHandler.rs`) is `travel.rs:319-388`: the step between two reports,
     the map's own walls, an arch that names no destination doing nothing, the receiving map's arrival
     as the landing, and the same `begin_transfer` every trigger ends in. The landing travels on the
     hand-off row (`travel.landing_x/y/plane/from`) and the arriving connection stands on it and faces
     along the arrival's own angle. The pack states 28 arches on 11 maps and 28 arrivals.

**Two client-visible values this reading corrected.**

- `0x019A`'s explorable byte was `0` for an outpost here and is `1` for every load in ASURA: the
  reference hardcodes 1 with the comment `// what to put here?`
  (`ASURA/crates/asura-protocol/src/game/mod.rs:530-534`; its only caller passes 1,
  `ASURA/crates/asura-world/src/map.rs:34-42`). Corrected in round 17.
- `0x01A6`'s `is_explorable` was the destination's own kind here, which is ASURA's `auto` mode and not
  its default: ASURA sends **0 for every travel** unless `ASURA_TRAVEL_EXPLORABLE` says otherwise,
  because at 1 an explorable's load waited 5138 ms against 849 ms at 0 (`travel.rs:21-42`). It is now
  `World.TravelExplorable` (`0`, `1`, `auto`), defaulting to ASURA's `0`.




## 7a. The placement rule: ported whole, and the one datum it still wants

`game/Maps/Placement.rs` is now `ASURA/crates/asura-rules/src/lib.rs` (283 lines) whole: `Requested`,
`Character`, `Substituted` with its three reasons, `name_is_acceptable`, and `place` with all three of
its rules in their order - a creation visit is its own destination; the creation map named as a place
falls to the character's row, then its last outpost, then the caller's fallback; and **the outpost
rule** for every destination that is not a main town (`lib.rs:119-134`).

```text
3. The outpost rule, for every destination that is not a main town.
     destination_type is None                  -> the client's own map
     destination_type == main_town             -> the client's own map
     character.last_outpost == creation_map    -> the fallback outpost, NothingToPlace
     character.last_outpost == request.map_id  -> the client's own map
     otherwise                                 -> character.last_outpost, NotAnOutpost
```

**What is not settled is the datum, not the rule.** `destination_type` is the *catalogue's* type for
the map being asked for - the map's record in the world pack (`basic.json`), in this tree - and the login program holds no world
catalogue: its configuration opens the login and character databases only
(the flavor's `authserver.json`), and the reference's own auth server reads no world database either.
So the caller passes `None`, which is rule 3's own first branch ("the client's own map"), and the
program says so in its log. Nothing is invented to fill it.

Three ways to give it one, and the owner picks - this is a decision, not a piece of work:

1. **The login program reads the world database read-only** for a map's kind. Simple, and it makes the
   login depend on a third database the reference's login does not open.
2. **The character row carries the kind** of the map it stands in (a column, or the travel's own
   record), so the login answers from what it already reads.
3. **The rule is left out of the login** and applied where a catalogue exists - the world - which
   moves the substitution to the other side of the connection.

While the answer is `None`, a client that asks the login for an explorable is answered with that
explorable, and the world's load refuses a map it cannot host (`is_hostable`); the
substitution rule 3 describes is proved by `placement`'s own tests but is not in force.
## 7b. The walking subject, surveyed the way Rule 0a requires

The owner named walking. Under Rule 0a the survey comes before any estimate, so the four ASURA files
were opened and read for their shape, not their size:

| file | lines | what it is |
|---|---|---|
| `graph_dump.rs` | 473 | **the portable form of a path graph**: `DumpedGraph`, `encode`, `decode`, and its own little-endian container (`ASURAPG1`, version 1). ASURA's world loads this at start-up with `--path-graphs` so a server needs a few megabytes instead of a 3.6 GB archive. It carries **exactly what the reference's A\* consumes**: every plane, its trapezoids with neighbour and portal ids, its x/y split nodes and sink nodes, its portals with the paired portal on the other plane. It is deliberately our own format and not a `.pmap` reader, because a `.pmap` drops the portals and the node tree the finder needs. |
| `map_data.rs` | 1,196 | `PathStaticData` and the types the dump carries (`Plane`, `Trapezoid`, `XNode`, `YNode`, `SinkNode`, `Portal`, `NodeRef`, `Vec2f`), and the importer that builds them from one `Gw.dat` blob (`GmMapDataImport.c`, 590 lines, ported function for function, with three reference oddities kept on purpose). **Needed to *produce* a dump; not needed to walk from one.** |
| `pathfind.rs` | 1,794 | the finder over `PathStaticData`: `PathFindTrapezoid`, A\* over the trapezoid graph, the table-driven costs - `GmPaths.c`'s other half. |
| `pathfind/directional.rs` | 320 | the directional queries over the same graph. |

**What this corrects.** A previous session read `gwdat.rs` and built the archive reader in
`game/Pack/`, then reported that reading `Gw.dat` was the road to walking. It is not: ASURA's own
server walks from the dump, and the archive is the *dumper's* tool. The archive work stands on its own
(it proves a map's file id is real and lets a dump be produced here), but it is not on the walking
road.

**The order the subject therefore takes, largest-and-first:**

1. **(done)** **The types** `map_data.rs` defines - `Vec2f` (with `sub`/`cross`), `NodeRef`, `XNode`,
   `YNode`, `SinkNode`, `Trapezoid`, `Portal`, `Plane`, `PathStaticData` (with `plane_bounds`),
   `Bounds` (with `contains`), and the constants `PATH_DATA_SIGNATURE`, `PATH_DATA_VERSION`,
   `STAGE_SHIFT`, `STAGE_MAP`, the three node index bases and the three `NODE_TYPE_*` bytes - in
   `game/src/Terrain/MapData.rs`, same names, same fields, same order, proved by
   `terrain::map_data`'s three tests. The importer that fills them is step 4, below.
2. **(done)** **`graph_dump.rs`**, whole: the `ASURAPG1` container, `DumpedGraph`, `encode`, `decode`,
   `Cursor`, the three index/tag helpers, and its tests - in `game/src/Terrain/GraphDump.rs`, three
   tests green (a round trip of every field, a foreign or truncated or future-version file refused, an
   empty dump).
3. **(done)** **`pathfind.rs`** and **`pathfind/directional.rs`**, whole: the finder, with the
   reference's own quirks kept - `PathReciproc`/`PathSqrt` through the ported tables,
   `PathFindTrapezoid` by the same walk, no FPU substitutions, no tidying.
   Carried so far, in `game/src/Terrain/Pathfind.rs`: ASURA lines **33-454** - the vector helpers
   (`clampf`, `is_zero`, `equal`, `add`, `sub`, `dot`, `cross`, `div`, `vec2f_dist`, `vec2f_unit`),
   `Pos::v2`, `FindPoint`, `FindNode`, `HeapNode`, `BuildStep`, `heap_push`, `heap_pop` (the
   reference's own sift-down), `reverse_path_find_node`, `is_point_in_trap`, `closest_point_on_segment`
   (offset-not-point quirk kept), `dist_to_trap`, `find_point_on_next_trap`,
   `find_intersection_point`, `pick_next_point`, `precise_cross`; then lines **456-557** - `PathContext`
   with its `index`, `nodes`, `prioq` and `steps`, `new`, `trap`, `plane_of`, `neighbour`, `portal`,
   `portal_pair_traps`, `find_trapezoid`, `plane_at`; and from `map_data.rs` the two lookups the context
   is built on, `PathStaticData::trapezoid_at` (the `PathFindTrapezoid` split walk, `GmPaths.c:11`) and
   `trapezoids()`. Tests green: the heap's cost order, `precise_cross`'s near-parallel rule, the split
   walk down a plane's nodes to its leaf, and the pre-existing shim's. Trapezoid predicates are exercised
   by real graphs, not by invented ones; then lines **559-777** - the search's single expansion:
   `add_node`, `visit_trap` (the 0.01 estimate nudge kept), `visit_above`, `visit_bellow`, `visit_portal`
   (the pair's mirror asserted, the `0x4` flag refused, the corner choice by `left`, and the entry point
   from `pick_next_point`); then lines **921-1286** - `Bound`, `BuildHelper` and **its whole `impl`**:
   `run` (the corridor loop, the down-edge swap kept, MAX_LOOP asserted), `add_waypoint_and_reduce`
   (including the parallel-step case the reference leaves undefined, answered the way the one measured
   walk is answered), `add_waypoint`, `process_next`, `add_last`, `portal_adjacent`; and lines
   **779-918** - `PathFinding` (the A* loop: the same-trapezoid shortcut, the 10,000 cost ceiling, the
   four neighbour visits, the two portal visits, the closest-trapezoid fallback that still builds a
   path and still reports failure) and `PathCreateWaypoints`, which hands the chain to the corridor
   walk. **The finder's core is ported and proved**: six tests green, including two real walks over a
   two-trapezoid graph (one up into the neighbouring trapezoid, ending at the destination; and two
   points in one trapezoid being a single waypoint), and the split walk being the BSP's answer rather
   than a containment test - a point past a trapezoid's edge still lands in a leaf and still walks,
   exactly as the reference does; and lines **1484-1700** - `PathGraphs` and `PathGraphsInner` with
   `from_dump`, `bind`, `empty`, `imported`, `maps`, `walk`, `walk_any_plane` and `with_finder`. A
   test loads a graph from a real `ASURAPG1` dump, binds it to one of two maps, and walks: the bound
   map answers `Found`, the unbound one `NoGraph`, and `walk_any_plane` finds a destination on an
   unspecified plane; and **all 320 lines of `pathfind/directional.rs`** - `DirectionalSettings` (its
   two numbers are ASURA's `directional_movement.json`: `edge_tolerance` 0.01, `distance_slack` 0.5),
   the edge/coverage/neighbour helpers, and `walk` itself, with ASURA's own **PROVISIONAL / NOT
   ACCEPTED** caveat carried in the module header rather than tidied away - plus
   `PathGraphs::walk_direction` (1639) wired onto it. A test walks an upward offset across two
   stacked trapezoids and checks the map with no graph still answers `NoGraph`; and lines **1746-1794**
   - `find_path_blob`, the archive's bit-31 replacement rule (the configured id, then the plain one,
   then the flagged one), reporting a substitution with the working implementation's own line.
   **Left**: nothing. `PathGraphs::load`/`import` (1507-1592) and `import_graph` (1703-1744) are
   ported with `PathStaticData::import` in `map_data.rs` (step 4).
4. **(done)** **The importer** in `map_data.rs`, function by function (ASURA's line numbers):
   - **(done)** `Reader` and its `new`/`len`/`take`/`tagged` (336-383), the `u16_at`/`u32_at`/`f32_at`
     reads (385-396), `riff_type` (398), the RIFF container (`riff_type`, `RIFF_SIGNATURE`,
     `RIFF_TYPES` = 9, `MapChunk`, `Chunks::parse`/`get`/`iter`/`len`/`is_empty`, 408-455) and
     `node_ref` (457) - the dat node id to `NodeRef`, past the array's end answering `None`. All in
     `game/src/Terrain/MapData.rs`, with the `ImportError` they answer with and its `Display`.
   - **(done)** `trap_ref` (472) and, of the plane readers, `read_counts` (578), `skip_tag11` (606 -
     the `h000C * 8` of a `sub_length` section, the reference's own arithmetic kept with its
     measurement in the comment), `read_vectors` (618), `read_trapezoids` (639 - the `trap_id` counter
     and the four neighbour `trap_ref`s), `read_root_node` (681), `read_xnodes` (705), and the
     `vector_at` they all read through (911), with `Trapezoid::SIZE` = 44.
   - **(done)** `read_ynodes` (732), `read_sink_nodes` (753), `read_portal_traps` (786), `read_portals`
     (816 - the `(plane << 16) | shared_id` pairing), plus `ChunkId`/`PATH_CHUNK_ID`,
     `RIFF_MAP1`/`RIFF_MAP2`, `PathStaticData::import` (490), `read` (506 - the signature/version check
     and `PathImport_Step2`'s length read from byte 1 of five), `read_planes` (535) and `read_plane`
     (551). **The importer is ported.** Four tests: ASURA's container refusal (946), its record-past-the
     -blob case (971), its node-id ranges (994), and against this machine's real archive - map 148's
     blob imports, the graph has planes and trapezoids, and the map's own spawn point lands in a
     trapezoid, which is the check ASURA uses to know its import worked.
   - **(done)** The three callers: `import_graph`
     (pathfind.rs 1703-1744, with the working implementation's own log lines for a substituted id, an
     unimportable blob and an absent one), `PathGraphs::load` (1507) and `PathGraphs::import` (1562).
     A test loads map 148 from this machine's real `Gw.dat` through `PathGraphs::load`, binds it, and
     **the map walks from its own spawn point** - while map 146, unbound, still answers `NoGraph`.
     **The walking subject is ported end to end and wired in**: before its listener opens, the world
     program reads its required extracted `PathGraphs` cache (`worldserver/src/main.rs`). It never
     opens `Gw.dat`; the manager performs a selected-map export offline. `World` holds the resulting
     graphs and `WorldSession` answers `0x803E` and `0x803D` from them.
   - The three reference oddities the file's own header names are kept: `skip_tag11` advances
     `h000C * 8` bytes of a section measured as `sub_length` (the two differ in every plane of every
     map measured, 283 planes), `node_ref`/`trap_ref` answer `None` past their arrays instead of
     failing the import, and `read_plane` takes a length from byte **1** of a five-byte header.
   - ASURA's tests in `map_data.rs`: 946, 971 and 994 are ported (`game/src/Terrain/MapData.rs`
     tests at 1134, 1157, 1182), and 1201 imports map 148 from the real archive. **Not ported:** a
     trapezoid naming itself as its neighbour answering `None` (1025), the spawn points of the
     reference's configured maps landing inside the graphs in the archive (1045; only map 148's is
     checked here), and a plane walking to the position's trapezoid and stopping at a dead end (1146).
   `import_graph` (pathfind.rs 1703-1744) and `PathGraphs::load` / `PathGraphs::import`
   (1507-1592) remain archive-import tools; `worldserver` instead reads the extracted dump through
   `PathGraphs::from_dump`.

Nothing in 1-4 is restructured or improved. The types keep ASURA's names and field order; the search
keeps its traversal order, its tie-breaking and its quirks; the dump keeps its byte layout.

## 7c. The new character's cinematic (R67), surveyed and not ported

**Nothing here is ported.** `game/src/Cinematics/mod.rs` is three lines, and no research server sends
a cinematic: ASURA, its test fork and OpenTyria only carry the rows, and OpenTyria hardcodes
`is_cinematic = 0` (`research/OpenTyria/code/OpenTyria/GameSrv.c:1430`). The sources are the client,
read by Eden (`research/Eden/docs/re/cinematic.md`, 801 lines: section 2.1 the eight messages and
their order, section 4 the script container, section 7 the skip), and three retail recordings of a
new Prophecies character, all three skipped by the owner: `recordings/client/raw/creation-armor-head-hidden-unfiltered.jsonl` (the seq numbers below),
`recordings/client/raw/creation-armor-head-color-unfiltered.jsonl` and
`recordings/client/raw/creation-armor-head-hidden-from-login-unfiltered.jsonl`.

The binary's names (Eden 2.2) against this tree's table: `0x00FE` Abort, `0x00FF` AbortStatus,
`0x0100` ActivateChain, `0x0101` AlreadyPlaying, `0x0102` LabelCharacter, `0x0103` Play, `0x0104`
Script, `0x0105` Terminate; client `0x8063` AbortRequest.

| step | the retail server, seq | what this tree has |
|---|---|---|
| the load | the ordinary load of map 148; the character is created near the map's spawn point 1, at (9655.68, 7928.07) (seq 2826; `spawns.json` idx 1 is (9686.74, 7979.27)); `0x0022 [agent, 3]` (3600) | the load, without the `3` unverified |
| the script | `0x0133 [0x4000]` (3728), then `0x0104` three times in one tick - 1024 bytes, 397 bytes, and a zero count that builds it (3730-3732) - before the party block and `0x018E` load finish (3751). The 1421 bytes are identical in all three recordings | no builder; the bytes are content and belong in a world file |
| play | about 0.9 s after the load finish: `0x0194 [0]` (3768), `0x0103` (3785), `0x0067 [+Inf, +Inf, 0]` (3786), `0x0100 [0]`, `0x0100 [1]` (3787-3788) | no builder for `0x0103`, `0x0100`, `0x0067` |
| the world is rebuilt | every agent removed, the player's own included (`0x0021`, 3830); `0x0022 [0x26D, 1]`, an agent that is never created (3880); `0x0115 [6, 0]` and `[8, 0]`; every agent created again, the player at the same point with its dress (4121-4130) | `0x0021`, `0x0020`, `0x0022` exist; no NPC or gadget is spawned by this tree |
| the cast | `0x0102 [1, agent 0x59, encoded name]` and `[2, agent 0x4A, encoded name]` (4595-4596): two of the map's own NPCs, the same ids in all three recordings | no builder, and no NPC to name |
| during | a second instance manifest (`0x0199`, `0x0197`, `0x0198 [3, 148, ...]`, 4676-4681), ten `0x01A0`, the client's `0x8093 [148]` (4635) | not ported |
| the skip | client `0x8063` (4865); the server answers in one tick: `0x009F [8, agent, 1]` (4872), `0x0111` and `0x010E` for map object `0x6E86`, `0x0115` twice, every agent created again (the player at 5124), `0x0022 [agent, 1]` (5591), `0x00FE` (5592) | `0x8063` is unanswered |
| the spawn | after `0x00FE`: `0x002C [agent, 9250.0, -1200.0, 0]` (5713), `0x0027 [agent, 288.0]`, `0x009F [8, agent, 0]` (5721). The same point in all three recordings: this is where a new Prophecies character stands when the cinematic is over | `agent_update_position` exists; the point is nowhere in `config/` |

Not recorded, and needed before the port is whole: the cinematic played to its end (`0x0105`
Terminate, when it comes and what follows it - Eden saw 70.000 s for another script), and the other
campaigns' scripts and points.

## 8. The order this audit imposes

1. **(done)** The map's path graph: `map_data.rs` (the blob's own parse), `graph_dump.rs`,
   `path_tables.rs`, `pathfind.rs` and `pathfind/directional.rs`, on top of the archive - wired into the
   world and into the two handlers that ask for a walk. A walk is answered from the map's own graph, and
   a map with no graph is refused with `NoGraph`, the working implementation's own answer.
2. **(done)** The doorway crossing (`portals.rs`, whole) and the travel's cycle, so a step through a
   map's own wall starts a transfer that lands on the receiving map's arrival. What is not here is
   named in 7.4: ASURA's seat reservation, which is its own deployment accounting.
3. **(done)** The catalogue and the instance table's content: the world pack states every record ASURA's
   pack states (265 of them: 145 with a type and an archive file - the maps this world puts a client in -
   and 120 that state only an `instance_value`, which is a destination the client can resolve and this
   world cannot load), with 467 entry points, 28 arches and 28 arrivals from the same per-map files; an
   arrival names the map it comes from under the file's `from` key, and the receiving map owns it. A load
   sends **137** `{instance, value}` pairs in ten `0x01A0` batches. On this machine the world starts
   with `World of 265 map(s), 145 of them hosted` and loads the shipped path-graph cache. The cache is
   intentionally partial: each bound map can path, while a hosted or custom map without a graph reports
   `NoGraph`. `worldserver` never opens `Gw.dat`.

No subject is queued after these three. The owner names the next one once what already exists is
fixed (owner, 2026-11-23). Candidates this ledger already records, not a queue: `0x808B`'s unread `createFlags` (3.2), `0x018B`'s error code (4.2), the missing reference
client (2), the title block's earning and persistence (5), the custom titles feature, which the owner
names as unfinished (5), and ASURA's three unported `map_data.rs` tests (7b, step 4).

## 9. The world crate, file by file: what "ported" means here

`ASURA/crates/asura-world/src` is 35 files, 19,000-odd lines. Every one of them has a verdict, because
a claim that the port is done is only as good as the ledger under it. "Ported as data" means the file's
content is a file of the world pack or a settings file here (rule 7: what a world is lives in its
pack's files, a setting in its program's file); "this tree's arrangement" means the behaviour is here and the file's own shape is not,
because the reference's structure is this tree's authority for how a thing is arranged.

| ASURA file | lines | this tree | verdict |
|---|---|---|---|
| `default_equipment.rs` | 2,960 | `config/flavors/Vanilla/World/creation/equipment.json` | ported as data: 32 sets, 179 `ItemSpec`s, values checked against the file (map 0 / profession 1's first two items match field for field) |
| `pathfind.rs` | 1,794 | `game/Terrain/Pathfind.rs` | ported, and wired: a walk is answered from the map's own graph |
| `agent.rs` | 1,516 | `game/Agents/mod.rs`, the four handlers in `game/Handlers/MovementHandler.rs` | ported: `AgentState`, `Motion`, `Standing`, `densify`, the cadence, the tolerance and every handler |
| `map_data.rs` | 1,196 | `game/Terrain/MapData.rs` | ported whole, importer included; three of ASURA's six tests (1025, 1045, 1146) are not (7b) |
| `lib.rs` | 1,164 | `game/World/`, `game/Agents/`, the tick | this tree's arrangement: `GameError` is an error string here, `mark_redirect`/`stamp_ms` are the redirect's own log line |
| `pvp_items.rs` | 1,567 | `game/DataStores/PvpItems.rs` | ported as data: the same 387 `(id, params)` rows, streamed in the load |
| `main.rs` | 727 | `worldserver/src/main.rs` | this tree's arrangement: the same stages in the reference's order, with the reference's stage numbers in the comments |
| `player.rs` | 540 | `game/Agents/Player.rs` (the load's three answers' frames), the session's unlocked bitmap and peer join | ported: `PlayerBlock`, `player_block`'s frame order, `unlock_bitmap`, `handle_request_players` |
| `connection.rs` | 587 | `game/Server/WorldSession.rs`, `WorldSocketMgr` | this tree's arrangement: one session per connection, the ping interval and value as settings |
| `travel.rs` | 534 | `answer_party_travel`, `begin_transfer`, `cross_portal`, `answer_teleport_command` - `game/Handlers/TravelHandler.rs`; `handle_travel_init` is dropped, its message being the selection (`answer_target_select`, `game/Handlers/MiscHandler.rs`) | ported; the seat reservation is named in 7.4 |
| `item.rs` | 561 | `answer_item_move`, `answer_equip_item`, `CLIENT_DROP_ITEM`, `CLIENT_UNEQUIP_ITEM` - `game/Handlers/ItemHandler.rs` | ported |
| `instance.rs` | 528 | `game/Districts/` (`Districts`, `Running`, `Peers`, `Instances`) | `Instance` is `RunningCopy` (`Running.rs`): the slots, `with_slot`, `others`, `broadcast` and `step`, one for each district copy and stepped by the world's update rather than by a task of its own. Not carried: `next_agent_id` and the per-instance lowest-free player and agent ids (`instance.rs:122`, `:144-153`, `:205`) - this tree draws one id for both from a world counter - and `move_stats` |
| `creation.rs` | 519 | `confirm_creation`, `answer_creation_*` in `game/Handlers/CharacterHandler.rs` | ported |
| `portals.rs` | 503 | `game/Maps/Portals.rs` | **ported thin**: the wall test, the point box, `Crossed` and the `crossed` lookup are here; `Arrival` is in `Maps/mod.rs` and the file read in `Maps/Pack.rs`; `arrival_for`, `arrival_at` and the two arrival lookups are not ported (the file's own header lists each). The data is each map's `portals.json` in the world pack |
| `graph_dump.rs` | 473 | `game/Terrain/GraphDump.rs` | ported whole |
| `gwdat.rs` | 431 | `game/Pack/Gwdat.rs` | ported whole |
| `fa_compress.rs` | 402 | `game/Pack/FaCompress.rs` | ported whole |
| `chat.rs` | 354 | `game/Chat/`, `config/flavors/Vanilla/Server/commands.json`, and `answer_chat_message` + `answer_line` in `game/Handlers/ChatHandler.rs` | ported: the channel rule, `alias_key`; the command table is now **data** (`0011`); `/maps` uses a shared map-list function, with chat output unchanged. The three text frames are **not** ASURA's - they are the measured ones (`0012-chat-text-is-sent.md`) |
| `pathfind/directional.rs` | 320 | `game/Terrain/Pathfind/Directional.rs` | ported whole, its PROVISIONAL caveat kept |
| `replay.rs` | 302 | nothing | ASURA's own capture-replay harness; this tree's equivalent is `recordings/` and the `--ignored` end-to-end tests |
| `map_spawns.rs` | 264 | each map's `spawns.json` in the world pack (`config/flavors/Vanilla/World/maps/`, `docs/decisions/0014-the-world-content-is-a-pack.md`) | ported as data (467 points, with the facing each states) |
| `instance_table.rs` | 223 | `game/Maps/InstanceTable.rs` | ported; the content is every map record (`basic.json`) with an `instance_value` |
| `cartography.rs` | 219 | `game/Maps/Cartography.rs` | ported: the grid's announcement and its slices |
| `dispatch.rs` | 218 | the dispatch in `WorldSession` | ported: 22 arms, 37 messages |
| `spawns.rs` | 197 | `PathGraphs` setting, `World.SpawnScatter` | ported as configuration |
| `capture.rs` | 195 | nothing | ASURA's own capture reader (see `replay.rs`) |
| `character_defaults.rs` | 186 | `World.Appearance` | ported as configuration |
| `travel_targets.rs` | 166 | `game/Maps/TravelTargets.rs` | ported: the twenty aliases |
| `catalogue.rs` | 153 | the world pack's map records (`game/src/Maps/Pack.rs`), `MapEntry::is_hostable` | ported as data and one predicate |
| `agent_defaults.rs` | 133 | `World.Agent*` settings | ported as configuration |
| `map.rs` | 113 | the four unasked messages of a load | ported |
| `world.rs` | 93 | `game/World/` | ported |
| `path_tables.rs` | 77 | `game/Terrain/PathTables.rs` | ported: both 256-entry tables, checked entry for entry |
| `fa_compress_tables.rs` | 69 | `game/Pack/FaCompressTables.rs` | ported: six static tables, value for value |
| `harness_off.rs` | 104 | nothing | a switch for ASURA's own harness (see `replay.rs`) |

Two crates beside it carry rules the login and the world both use:

| ASURA file | lines | this tree | verdict |
|---|---|---|---|
| `asura-rules/src/lib.rs` | 283 | `game/Maps/Placement.rs` | ported whole; its one datum is 7a's decision |
| `asura-auth/src/lib.rs` + `travel.rs` | 933 + 339 | `authserver/src/Server/` | ported: the 15 auth messages, the file check, the portal login, the travel record |

**The catalogue, measured on this machine before the headless separation.** `cargo test -p game --lib every_hosted_map -- --ignored --nocapture`
formerly imported 144 graphs out of `Gw.dat` and asked every hosted map with a spawn point to walk from one of its
own points to a nearby one: **136 of 138 walked**, none answered `NoGraph`, and the two that refused were
`119` (Augury Rock mission) and `642` (Eye of the North outpost). Both are `unplaced` records whose
`spawns.json` states no plane, so the row says plane 0 while the point lies on plane 21 and 22
(`trapezoid_at` finds it there) - and ASURA reads the same 0 (`map_spawns.rs:36-38`,
`#[serde(default)]`), so it refuses at that point too. A spawn file that omits its plane is a pack
defect, not a rule to invent around.

**An entry's facing is `(1, 0)` when its point states no angle.** `map_spawns.rs:44-53`: a point with no
`angle` keeps `(1, 0)`, which is the vector `GAME_SMSG_WORLD_CREATE_AGENT` carries. This tree faced the
neutral `+y` until round 18; both the spawn's own direction and the agent's create message now use the
point's stated angle, or `(1, 0)`.

**A map that arrived with the import loads through the whole protocol.**
`cargo test -p worldserver --test end_to_end -- --ignored a_second_outpost` takes **163 The Barradin
Estate** - not the map the schema seeded by hand - through a creation screen, R12's unlock written as a
scripted travel would, the login's travel row and the connection that presents it: the load is 1,180
bytes, `0x019A` names 163 with the explorable byte 1, the instance table closes it with 137 pairs in ten
batches, the ping pair is `0x000C` then `0x000D` carrying 20, and `0x0196` carries 163's own file
(380713) and a point within `World.SpawnScatter` of one of its own (R13).

**One thing a reader of the table should know.** The `0x01A0` and `0x008A` rows describe their bodies as
a `NestedStruct`, which the shared walker reads as sixteen-byte units while the frames carry a `u8`
count and six-byte pairs (or a compressed band). Those rows are ASURA's own and it emits the same
bytes; the walker is only ever asked to read a *server-emitted* frame in a test, so the tests read those
two blocks by size instead (`worldserver/tests/end_to_end.rs`).

**A reconnect resumes where the character left (R14).** `Position`, `position`, `record_position` and
`forget_position` are `ASURA/crates/asura-store/src/state/character.rs:213-294` ported onto the
character row (`data/sql/base/db_characters/0006-character-position.sql`: `map_id`, `pos_x`, `pos_y`,
`pos_plane`, where a NULL plane is "never saved"), and the entry rule is `agent.rs:478-545`: a doorway
landing first, an **outpost** rolls one of its own spawn points (R13), and every other map resumes the
saved position when it belongs to that map and stands on the map's own first point otherwise. The
position is written when the connection ends - not when a travel moved it, and never from the creation
instance, which would strand a character there (`connection.rs:405-423`) - and a doorway crossing writes
its landing while every other travel **clears** the position (`travel.rs:446-468`), because a travel
does not preserve where a character was. Only an outpost updates `last_outpost` (`player.rs:447`).
`a_reconnect_to_an_explorable_resumes_where_the_character_left` proves it end to end: map 43
Silverwood, a position reported and saved on disconnect, and the second connection standing at exactly
that point rather than the map's own first spawn.

**An arriving character unlocks the map it reaches; the server does not gate on it.** This was wrong
until 2026-11-20, and it is what a client saw as `007` when it walked through a portal: the step started
the crossing, the redirect went out, the client reconnected onto the map it had just walked into - and
this world **closed the connection** because that map was not in the character's unlocks. A fresh
character has one unlock, so a doorway always landed somewhere unlisted. The rule is
`ASURA/crates/asura-world/src/player.rs:442-471` - "The instance the character is standing in is
reached, so it is unlocked - that is the whole rule: the walk sets the bit, the bit never gates the
walk" - and it is also R12's own second sentence. The map a load enters is now written into
`character_unlock` when the players ask is answered, the bitmap the client receives includes it even if
the read fails (`player.rs:463-471`), and the creation instance sets nothing.
`a_step_through_ascalon_citys_arch_crosses_to_lakeside_county` proves the whole journey: the step
across Ascalon City's arch (148) starts the crossing, the redirect carries map 146 and a token, and the
connection that follows loads **Lakeside County (146)** standing on map 146's own arrival for a
character from 148 - `(6602.0, 4485.0)` - then unlocks it.

**The map's clock is ASURA's, and so is the moment a doorway is decided.** Two timing defects were
still in this tree until 2026-11-20, and together they are why a portal felt late:

- **The tick was driven by the socket's read timeout.** Each arriving message restarted that wait, so
  exactly the traffic the clock should pace is what starved it: while a client walked and talked, ticks
  were squeezed out, and the next one then carried the whole accumulated elapsed time - a clock that
  jumps. `ASURA/crates/asura-world/src/instance.rs:394-403` is a task per map on its own interval,
  independent of anything a client sends ("a map still ticks every interval, it just no longer owns a
  task that sleeps"). The deadline here is now **absolute** - one period from the tick that fired,
  whatever arrives in between.
- **The doorway was only tested on the client's reports.** ASURA decides it in the map's own step:
  `Instance::step` advances each agent and tests `before -> after` - the segment **its own copy walked**
  - and pushes the crossing to the connection, where the session's select serves it biased ahead of
  everything else (`instance.rs:290-308`, `connection.rs:494-502`). Here the copy's clock does the same
  (`RunningCopy::step`): advance, test the segment, push the tick, then push the crossing, which the
  connection serves after the tick it followed. A
  click-walk into an arch therefore crosses when the walk reaches it, not when a report happens to
  straddle the wall. The report path stays, because ASURA has it too (`dispatch.rs:44-54`).

The tick's default is also ASURA's own number now: **100 ms** (`ASURA/config/Server/intervals.json`,
`tick_interval_ms`, measured from the live client), where this tree had 105.

**What is not ported, and why - all three are stops, not gaps:**

- **NPCs and monsters.** Surveyed on 2026-11-28: the retail order for one NPC, the five research
  projects that send it and where the two fullest disagree are
  `docs/port/25-world-simulation.md`, "How a non-player agent is told to a client"; nothing is ported
  (issue 58). ASURA creates exactly one agent per connection - the player's own
  (`agent.rs:1219`, `handle_request_spawn`; `world_create_agent` has one caller). GWPS's trace holds no
  agent but the player's either, so neither implementation sends one (`docs/port/07-manual-test.md`,
  "What is not expected to work yet"). The retail client's captures under `recordings/client/raw/` do
  record other agents being created (some 46 `0x0020` per login, struct layer): evidence with no ASURA
  counterpart, which is the owner's to schedule.
- **ASURA's seat reservation** (`travel.rs:419-431`, `placement::Placement::reserve`): its own
  deployment accounting - a world registry, leases and a heartbeat - which is the multi-process
  arrangement this tree's structure does not have. Its capacity counterpart here is the district
  allotment (R5/R22/R58).
- **ASURA's harness** (`replay.rs`, `capture.rs`, `harness_off.rs`): tools for replaying its own
  captures, with no counterpart to port - the recordings themselves are in `recordings/`.
