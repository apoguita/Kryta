# Recordings of 2026-12-02: items and movement (checklist tests 6 to 14)

What the nine retail recordings of `docs/port/27-recording-checklist.md` tests 6-14 show, step by
step, and how this tree differs from them.

## How these were read

- Files: `recordings/client/feature/items/*.jsonl` and `recordings/client/feature/movement/*.jsonl`
  named below. All nine headers carry the same client: `Gw.exe` 1.0.0.1, sha256
  `3aa5dcde58da08230c7fbff03320086cfd422c63a025822020aea3ecd1d511c4`, layer `struct`,
  `header_len` 4, both directions, sanitised.
- **The struct layer pads every field to four bytes.** A `Word` or a `Byte` takes a whole dword:
  `0x0072` is 16 bytes in the file (header, item, bag, slot), where the wire row is 9
  (`game/src/Server/Protocol/Tables.rs`, row `0x8072`). Every decode below reads the row's field
  order from `Tables.rs` and takes one dword per field.
- Client headers are written here with the `0x8000` bit, as `Tables.rs` and the audit name them
  (the file stores `0x72`, the audit row is `0x8072`).
- Field meanings come from the sources named at each point: this tree's builders
  (`game/src/Server/Packets/`), `research/Headquarter/code/client/opcodes.h`, Rurik
  (`research/Rurik/toolkit/authsrv/authsrv.py`, `research/Rurik/PLAN-LOG.md`), aeratemark's fork
  (`research/Kryta-aeratemark/game/src/Handlers/ItemHandler.rs`) and `docs/game-rules.md` E46-E52.
  Where none gives a meaning, the raw values are shown and said to be unnamed.
- The decoding scripts were throwaway Node scripts in the session scratchpad; nothing here depends
  on them beyond the seq numbers, which anyone can check against the files.
- **The item-family key.** Every item message's first field is the per-connection inventory key
  `0x0144` registered (Rurik, `PLAN-LOG.md` WEAPONS-W9). It is **21** in the outpost recordings and
  **1** in the explorable ones. This tree sends `ITEM_STREAM = 1` everywhere
  (`game/src/Server/Packets/ItemPackets.rs:43`), which is the same arrangement with another number.
- **Two numbers that are not what the tool calls them.** The tool names client `0x80C1`
  "TRAVEL_INIT"; Rurik names it `TARGET_SELECT [effective selection, auto selection]`, measured on
  363 sends (`authsrv.py:13638-13647`). In every recording here it goes out as `[agent, 0]` when the
  player's selection changes and `[0, 0]` when it clears (ground-explorable seq 65, 93, 1071, 1095,
  1181, 1230). The tool names server `0x0162` "ITEM_REUSE_ID"; `Tables.rs` calls it
  `GAME_SMSG_ITEM_UPDATE`.

---

## Test 6 - moving, splitting and joining items

`recordings/client/feature/items/move-split-merge.jsonl`; started_at `2026-12-03T02:29:31.373956+00:00`;
222 records; 46.7 s. An outpost; item key 21; the player's agent is not named by any item message.

### The steps as found

| step | seq, t | client | server, in order |
|---|---|---|---|
| 1. single item to an empty slot | 22-23, 11.77-11.87 | `0x8072` item 89, bag 43, slot 7 | `0x014B` [21, 89, 43, 7] |
| 2. Shift-drag the stack, choose 2 | 90-95, 25.11-25.16 | `0x8075` item 93, count 2, bag 44, slot 5 | `0x0139` [93, 248]; `0x0162` new item 415 (file `0x80004cd8`, type 11, flags `0x20080221`, value 5, model 948, **quantity 2**, a coded name); `0x013E` [21, 415, 44, 5] |
| 3. stack onto the other stack | 135-137, 31.45-31.50 | `0x8072` item 93, bag 44, slot 5 (the cell item 415 is in) | `0x014D` [21, 93]; `0x0139` [415, 250] |
| 4. single item onto a different item | 194-195, 42.47-42.57 | `0x8072` item 95, bag 43, slot 5 | `0x0152` [21, 95, 96] |

Everything else in the file is the outpost's background (`0x001E`, `0x002E`, `0x009F`, pings).

### What it answers

- **R119, a split is Shift-drag: yes.** The split is its own client message, `0x8075 {item, count,
  bag, slot}` (seq 90), and it names the destination cell. The server answers the source stack's new
  quantity (`0x0139`), a new item record for the split-off part (`0x0162`, a new id 415, quantity 2)
  and its placement (`0x013E`, the "add"; E52 calls `0x013E` the add and `0x014B` the move).
- **R119's open half, whether two stacks merge: they do.** Dragging stack 93 (248) onto stack 415
  (2) is answered with the dragged stack **removed** (`0x014D` [21, 93]) and the target's quantity
  set to the sum (`0x0139` [415, 250]) (seq 135-137). The surviving item is the one that was
  dropped on, not the one dragged.
- A move to an empty cell is answered with `0x014B`, the "move" (seq 23), not `0x013E`.
- A move onto an occupied cell holding another kind of item is a **swap**, answered with one
  `0x0152` [key, dragged item, occupant] (seq 195). Rurik read the client's handler: `0x0152`
  exchanges the two items' bag and slot and nothing else (`PLAN-LOG.md` WEAPONS-W9).
- Nothing was refused.

### Against this tree

- `0x8072`: `answer_item_move` (`game/src/Handlers/ItemHandler.rs:32`) through
  `World::move_item` (`game/src/Items/Rules.rs:148`). Audit row `0x8072`: ported (from ASURA).
  Differences:
  - a move to an empty cell is answered with `0x013E` (`ItemHandler.rs:80`,
    `item_move_to_location`); retail sends `0x014B` (seq 23). E52 says the two must not be mixed.
  - a move onto an occupied cell is **refused** (`Refused::Occupied`,
    `game/src/Characters/Repository.rs:978-980`) and answered with the item's old place; retail
    merges a like stack (`0x014D` + `0x0139`, seq 136-137) or swaps (`0x0152`, seq 195).
  - this tree has no builder for `0x0139` or `0x0152`; neither is in the audit's server table.
- `0x8075` (split): **not handled** - no dispatch arm in `game/src/Server/WorldSession.rs`; the
  row is `Status::Known` only. Retail's answer is `0x0139`, `0x0162`, `0x013E` (seq 93-95).
- `0x0162`: no builder here (the audit has no row for it). Its body is laid out like `0x0161`
  (compare seq 94 here with `pickup-full-inventory.jsonl` seq 103).

### Open questions

1. Why the split-off record is `0x0162` here (seq 94) and `0x0161` in test 10's split
   (`pickup-full-inventory.jsonl` seq 103), for the same material (file `0x80004cd8`). The bodies
   differ only in id, quantity, and bytes inside the name buffer and one dword after the modifiers.
   Is it the map kind, or the new id (415 here, 575 there)?
2. Which item of a swap `0x0152` names first: here the dragged item (95) comes first; in test 8's
   equip the worn item comes first (seq 42: [21, 114, 112], 112 being the item equipped). Rurik
   says the handler is symmetric; no recording settles whether the order matters.

---

## Test 7 - trying to drop, and destroying, in an outpost

`recordings/client/feature/items/drop-and-destroy-outpost.jsonl`; started_at
`2026-12-03T02:32:09.531217+00:00`; 141 records; 36.1 s. Item key 21.

### The steps as found

| step | seq, t | client | server |
|---|---|---|---|
| 1. try to drop an item | none | **nothing is sent** | nothing |
| 2. destroy, then cancel | none | **nothing is sent** | nothing |
| 3. destroy, confirm | 126-127, 33.29-33.34 | `0x8069` item 93 | `0x014D` [21, 93] |

The only client message in the whole file is seq 126; the rest is background.

### What it answers

- **R114, nothing can be dropped in an outpost: yes, and it is the client that refuses.** No
  `0x802C` leaves the client in step 1, and the server says nothing. This matches E51 (the client
  does not offer a drop outside an explorable).
- **R122, destroy asks first: yes, and the question is the client's.** The cancelled destroy sends
  nothing; the confirmed one sends `0x8069 {item}` and is answered with `0x014D` alone, within
  50 ms. No chat line, no other message.

### Against this tree

- `0x802C` in an outpost: `World::drop_item` refuses silently (`game/src/Items/Rules.rs:335`).
  Agrees with the recording; retail's client never sends it there.
- `0x8069`: **not handled**. `WorldSession.rs:135` says so ("There is no handler for
  `GAME_CMSG_ITEM_DESTROY`"); the row is `Status::Known` only. Retail answers `0x014D` [key, item]
  (seq 127). aeratemark's fork answers the same (`answer_destroy_item`,
  `research/Kryta-aeratemark/game/src/Handlers/ItemHandler.rs:316`).

### Open questions

3. Item 93 is destroyed here, though test 6 ended with item 93 removed by the merge (seq 136). The
   ids are the retail server's; whether it reused 93, or this is another session's item 93, the
   files do not say.

---

## Test 8 - changing what the character wears, in an outpost

`recordings/client/feature/items/equip-swap.jsonl`; started_at `2026-12-03T02:34:28.153464+00:00`;
210 records; 42.5 s. Item key 21; the player's agent is **36**.

### The steps as found

| step | seq, t | client | server, in order |
|---|---|---|---|
| 1. second weapon in place of the first | 41-45, 15.40-15.51 | `0x8030` item 112 | `0x0152` [21, 114, 112]; `0x00F1` [36, `0x60000`]; `0x003B` [36, 6, 0, 5]; `0x00A2` [43, 36, `0x3ce147af` = 0.0275] |
| 2. second gloves in place of the first | 80-87, 21.94-21.99 | `0x8030` item 154 | `0x0152` [21, 118, 154]; `0x006F` [36, 6, 154]; `0x009F` [42, 36, 460]; `0x003B` [36, 20, 0, 1], [36, 17, 12, 15], [36, 20, 0, 4], [36, 17, 12, 12] |
| 3. take the gloves off into the bag | 131-137, 29.39-29.49 | `0x804F` [4, 46, 3] | `0x014B` [21, 154, 46, 3]; `0x006F` [36, 6, 0]; `0x009F` [42, 36, 455]; `0x003B` [36, 20, 0, 3], [36, 20, 0, 0]; `0x009F` [42, 36, 530] |
| 4. put them back on | 179-185, 37.81-37.91 | `0x8030` item 154 | `0x014B` [21, 154, 47, 4]; `0x006F` [36, 6, 154]; `0x009F` [42, 36, 535]; `0x003B` [36, 20, 0, 1], [36, 20, 0, 4]; `0x009F` [42, 36, 460] |

Field names: `0x003B` is `[agent, attribute, base, effective]` (Rurik, `authsrv.py:6035`);
`0x009F` property 42 is health and `0x00A2` property 43 is energy regeneration in this tree's own
constants (`game/src/Server/Packets/AgentPackets.rs:47-59`); `0x006F` is `[agent, visual position,
item or 0]` (audit row `0x006F`). `0x00F1`'s word `0x60000` has no meaning in any source read.

### What it answers

- **R118, gear can be changed in an outpost: yes**, all four steps accepted.
- **R117, the change updates the character.** To its own client: an equip onto an occupied slot is
  one `0x0152` swap - the old piece goes to the **cell the new one came from**, not to a free slot -
  then, for the gloves, `0x006F` with the new piece at visual position 6. The **weapon change in
  the outpost sends no `0x006F` at all** (seq 41-45), only the swap and the character's stats.
  Every change re-sends what it alters: attributes (`0x003B`), health (`0x009F` 42, sent twice on a
  gloves change: 455 then 530, 535 then 460), energy regeneration for the weapon (`0x00A2` 43).
  What other players are told cannot be seen in a one-client recording.
- **The unequip message carries where it goes.** `0x804F` is `[equipped slot, bag, slot]`: here
  slot 4 of the equipped bag to bag 46 slot 3 (seq 131), answered with `0x014B` to that cell and
  `0x006F` with 0. Re-equipping into the now empty slot is `0x014B` to bag 47 slot 4 (seq 180), so
  bag 47 is the equipped bag and its slot 4 holds gloves, while the visual list's position for
  gloves is 6 - two numberings, as Rurik found (`PLAN-LOG.md` around line 6680).
- A two-handed weapon or an off-hand was not involved.

### Against this tree

- `0x8030`: `answer_equip_item` (`ItemHandler.rs:97`) through `World::equip_item`
  (`Rules.rs:199`). Audit row: ported (from ASURA). Differences:
  - the worn piece is moved to the **first free carrying slot** (`Rules.rs:254`) and both moves are
    told with `0x013E`; retail sends one `0x0152` swap (seq 42, 81) and the old piece takes the new
    one's former cell.
  - the whole `0x006E` list is sent (`ItemHandler.rs:84`); retail sends one `0x006F` for armour
    (seq 82, 181) and nothing for a weapon in an outpost (seq 41-45).
  - an equip into an empty slot is answered with `0x013E`; retail sends `0x014B` (seq 180).
  - nothing of `0x003B`, `0x009F` 42, `0x00A2` 43 or `0x00F1` is sent after a change.
- `0x804F`: answered with a log line only (`ItemHandler.rs:207`, audit row "ported" from ASURA,
  which says the message "carries no item id and no capture shows what it means"). **This
  recording is that capture**: `[equipped slot 4, bag 46, slot 3]` (seq 131), answered with
  `0x014B` + `0x006F` [agent, 6, 0] + stats (seq 132-137). aeratemark's fork reads the same three
  fields (`answer_unequip_item`, its `ItemHandler.rs:215`).
- Rurik's rule "an outpost's own-agent equip carries no `0x006F` (0 of 5)" (`PLAN-LOG.md` ~6684)
  holds for the weapon here and **not for the gloves**, which carry it in the outpost three times
  (seq 82, 133, 181).

### Open questions

4. Why health is sent twice per gloves change, with different values (seq 134 then 137; 182 then
   185). Two causes in a row (the armour's own value, then something else), or a rounding pass?
5. What `0x00F1` [36, `0x60000`] (seq 43) is, sent only on the weapon change.

---

## Test 9 - dropping an item and picking it up, in an explorable

`recordings/client/feature/items/ground-explorable.jsonl`; started_at
`2026-12-03T02:37:22.467551+00:00`; 1,278 records; 75.7 s. Item key 1; the player's agent is
**25**; most of the file is the explorable's other bodies arriving and leaving as the player walks.

### The steps as found

| step | seq, t | client | server, in order |
|---|---|---|---|
| 1. drop the single item | 59-65, 16.60-16.80 | `0x802C` item 224, count 1 | `0x014D` [1, 224]; `0x0020` agent **66**, model **224**, type **4**, at (-5993.6, -2519.2) plane 0, direction (1, 0), speed 0; `0x005D` the drop line (coded prefix `07F2 ACB4 A704 314B`, then the item's coded name); `0x005E` [1, 10]. Then the client: `0x80C1` [66, 0] |
| 2. walk away and back | 75-1072, 17.77-55.63 | 30-odd `0x803D` keyboard reports, ending with `0x8047` at (-5858.4, -2520.4) | `0x0021` [66] at seq 455 (t 32.23), the player then about 5,150 units away (last report seq 456, (-997.7, -1247.6)); `0x0020` agent 66 again at seq 641 (t 41.36), **byte-identical** to seq 62, the player then about 4,950 units away |
| 3. pick the item up | 1083-1097, 56.55-57.66 | `0x803F` [66, 0] | `0x009F` [8, 25, 1]; `0x009F` [39, 25, 66]; `0x005D` the pickup line (prefix `07FC C559 A2E7 05E3`, the same coded name); `0x005E` [1, 10]; `0x0159` [224, 25]; `0x013E` [1, 224, 2, 0]; `0x0021` [66]; about 1.0 s later `0x009F` [8, 25, 0] (seq 1097) |
| 4. drop two off the stack of four | 1175-1181, 65.75-65.95 | `0x802C` item 220, **count 4** | `0x014D` [1, 220]; `0x0020` agent 96, model 220, type 4, at (-5809.2, -2511.5); `0x005D` the drop line, whose coded tail differs (`... 0A35 0101 0104 ...`); `0x005E` [1, 10] |
| 5. pick those up | 1215-1232, 70.53-71.60 | `0x803F` [96, 0] | `0x009F` [8, 25, 1]; `0x009F` [39, 25, 96]; `0x005D` pickup line; `0x005E` [1, 10]; `0x0159` [220, 25]; `0x013E` [1, 220, 2, 7]; `0x0021` [96]; `0x009F` [8, 25, 0] about 1.0 s later |

Field names: `0x0159` is `ITEM_PICKED_UP [item, agent]` (Rurik, `authsrv.py:1908`); `0x009F`
properties 8 and 39 are the action hold and its target (aeratemark, `ItemHandler.rs` around 803,
`AGENT_PROPERTY_ACTION` / `_TARGET`); the `0x0020` fields follow `world_create_agent`'s order
(`game/src/Server/Packets/AgentPackets.rs:102`); `0x005E` is `[subject player, channel]` (audit row
`0x005E`; Rurik `authsrv.py` chat family). The prefixes of both lines are byte for byte the ones
aeratemark's fork cites from an older live recording (`DROP_LINE`, `PICKUP_LINE`, its
`ItemHandler.rs:987-990`).

### What it answers

- **R115, a dropped item lies on the ground with no owner.** The bag's record is removed
  (`0x014D`) and an agent of type 4 is created whose model field **is the item's own id** (224 at
  seq 62, 220 at seq 1178) - E46. No `0x0135` reservation follows (E48), so nothing reserves it.
- **The ground item obeys the same view range as bodies**: removed at about 5,150 units and created
  again, unchanged, at about 4,950 (seq 455, 641) - E250's 5,000.
- **R116, anyone in the party sees it**: not testable with one client; the drop's agent and chat
  line reached this client only.
- **A pickup within reach** is answered at once, with no walk: hold on, hold target, the line,
  `0x0159`, the item added back under its **own id** (`0x013E`, the add), the ground agent removed,
  and the hold released about one second later. Here the player had walked up by keyboard
  (`0x8047` at seq 1072), so retail's walk-to-the-item (`0x002A`, Rurik `handle_pickup`) does not
  appear.
- **Step 4**: the owner dropped two off the stack of four (owner, 2026-12-02). The client's
  `0x802C` carries 4 in the field read as the count (seq 1175) and the server answers `0x014D`, removing
  the record, so either that field is not the count or what was dropped was not what the field says;
  open. aeratemark's part-stack path (`0x0139` + `0x0162`) does not appear.

### Against this tree

- `0x802C` in an explorable: `answer_drop_item` (`ItemHandler.rs:142`) takes the stack off and
  **sends nothing** (audit row `0x802C`, ported from ASURA, which says no capture showed a drop and
  that its two attempts crashed a client). **This recording is that capture**: retail sends
  `0x014D`, `0x0020` (type 4, model = item id), `0x005D` + `0x005E` (seq 60-64). aeratemark's fork
  sends the same four (`answer_drop_item`, its `ItemHandler.rs:595`).
- `0x803F` (pick up): **not handled**; row `Status::Known` only. Retail's answer is seq 1084-1097.
- `0x80C1`: handled as a travel touch, logged and ignored (`WorldSession.rs:1098-1103`,
  `answer_travel_init`; audit row "ported ... starts no transfer"). In these recordings it is the
  target selection Rurik names; ignoring it changes nothing on the wire, but the name and the
  audit row are wrong.
- `0x0159` has no builder here and no audit row; `0x0020` has no item form (this tree's
  `CreateAgent` is for living bodies; aeratemark has `item_agent`, its `AgentPackets.rs:186`).

### Open questions

6. What the drop line's tail encodes: the single item's line has `8101 194B B54B 9808 28CE`, the
   stack's has `0A35 0101 0104 ... 22F0 832C D6A3 1382`. Probably a quantity, but no source read
   here says how.
7. Step 4's drop of two sends 4 in the field read as the count, and the server removes the whole record: which field is the count.

---

## Test 10 - picking up with no room

`recordings/client/feature/items/pickup-full-inventory.jsonl`; started_at
`2026-12-03T02:40:34.484927+00:00`; 183 records; 29.0 s. An explorable; item key 1; player agent 25.

### The steps as found

| step | seq, t | client | server, in order |
|---|---|---|---|
| (not in the test) | 28-42, 12.23-12.33 | `0x807E` item 226 | thirteen `0x0138` [7, 0..12, then three coded strings and a fourth] (seq 29-41); `0x0137` [226, 0] |
| 1. drop one item | 71-77, 16.59-16.80 | `0x802C` item 224, count 1 | `0x014D` [1, 224]; `0x0020` agent 97, model 224, type 4; drop line `0x005D` + `0x005E` [1, 10]. Client `0x80C1` [97, 0] |
| 2. fill the empty slot | 101-104, 20.96-21.06 | **`0x8075`** item 229, count 1, bag 2, slot 0 - a split, not an armour piece taken off | `0x0139` [229, 230]; **`0x0161`** new item 575, quantity 1; `0x013E` [1, 575, 2, 0] |
| 3. try to pick it up | 130-148, 22.99-24.05 | `0x803F` [97, 0] | `0x009F` [8, 25, 1]; **`0x013C` [9, 97]**; `0x005D` with the single unit `08AA`; `0x005E` [1, **7**]; `0x009F` [8, 25, 0] at 24.05, one second on |

Seq 156-157 (24.76) are a server line `[0, 10]` with no client cause in the file.

### What it answers

- **R120, a full inventory picks nothing up and the player gets a message: yes.** The pickup is
  answered with the hold, then `0x013C` [9, ground agent] - the item family's failure message, E47's
  `316 {code, value}` - and a chat line `08AA` committed on channel 7, then the hold released. No
  `0x0159`, no `0x013E`, and **no `0x0021`**: the item stays on the ground. No hold target
  (`0x009F` 39) is sent, unlike a pickup that succeeds.
- The step was done by splitting a stack into the empty slot instead of unequipping armour; the
  result (a full bag) is the one the test needed.

### Against this tree

- `0x803F`: not handled (as test 9); neither `0x013C` nor the `08AA` line exists here.
- `0x8075`: not handled (as test 6).
- `0x807E` (item use) and `0x0137` / `0x0138`: not handled and not named in any source read here;
  rows unnamed in `Tables.rs`.

### Open questions

8. What the owner did at seq 28 (`0x807E` on item 226), and what the thirteen `0x0138` records are
   (`[7, index, coded string x3, a fourth]`). It is outside the test's steps.
9. What `0x013C`'s code 9 means beyond "no room", and whether other codes are other refusals.
10. Why the split's new record is `0x0161` here and `0x0162` in test 6 (question 1).

---

## Test 11 - changing what the character wears, in an explorable

`recordings/client/feature/items/equip-swap-explorable.jsonl`; started_at
`2026-12-03T02:43:21.009929+00:00`; 145 records; 26.3 s. Item key 1; player agent 25.

### The steps as found

| step | seq, t | client | server, in order |
|---|---|---|---|
| 1. second weapon | 63-69, 17.01-17.06 | `0x8030` item 248 | `0x0152` [1, 245, 248]; **`0x006F` [25, 0, 248]**; `0x00F1` [25, `0x60000`]; `0x003B` [25, 6, 0, 5]; `0x00A2` [43, 25, 0.0275]; `0x009F` [42, 25, 460] |
| 2. second gloves | 108-115, 21.98-22.03 | `0x8030` item 246 | `0x0152` [1, 252, 246]; `0x006F` [25, 6, 246]; `0x009F` [42, 25, 455]; `0x003B` [25, 17, 12, 13], [25, 20, 0, 3], [25, 17, 12, 16], [25, 20, 0, 0] |

### What it answers

- **R118: gear changes in an explorable too**, answered as in test 8.
- **One difference from the outpost: the weapon change carries `0x006F`** at visual position 0
  (seq 65), where the outpost's carried none (test 8 seq 41-45). The gloves carry it in both.
  Rurik's rule - an explorable's own-agent equip carries `0x006F`, an outpost's does not - holds for
  the weapon and not for armour.
- Seq 83-88 (19.14) are an effect (`0x0042` [25, 160, 15, 16, 13.0]) and `0x0027` [25, 383.04]
  (288 x 1.33) with no client message: something the character carries or a party member did.
  It is not part of the test.

### Against this tree

As test 8: one `0x0152` swap and one `0x006F` where this tree sends `0x013E` twice and the whole
`0x006E`; and no stats after the change.

### Open questions

11. Whether the weapon's `0x006F` is decided by the map kind or by something else (Rurik says "the
    `0x0199` byte's rule").

---

## Test 12 - walking instead of running

`recordings/client/feature/movement/walk-toggle.jsonl`; started_at `2026-12-03T02:46:00.926442+00:00`;
1,580 records; 44.4 s. An outpost; the player's agent is **54** (it is the agent the server stops
at each `0x8047`'s own point).

### The steps as found

| step | seq, tick span | client | server for agent 54 |
|---|---|---|---|
| 1. forward, run | 187-458; 5.03 s | `0x803D` x4 (type 1, offset (510.2, -573.7)), then `0x8047` (-5745.6, -5713.2) | first report: `0x0025` [54, (0.7, -0.7), 1], `0x0029` [54, (-6225.8, -5204.8), 15, 0]; each later report: one `0x0029`; at a plane change `0x002B` [54, 0.754, 1] then [54, 1, 1] with two `0x0029` (seq 334-338); at the stop `0x002B` [54, 1, 9] and `0x0029` at the stop point (seq 457-458) |
| 2. press the walk key | none | **nothing is sent** | nothing |
| 3. forward | 593-979; 7.06 s | `0x803D` x5, type 1, the same offset; `0x8047` (-4391.8, -7204.5) | `0x0025`, `0x002B` [54, **1**, 1], `0x0029` (seq 600-602); later `0x0029` only; the stop as in step 1 (seq 978-979) |
| 4. press the walk key again | none | **nothing is sent** | nothing |
| 5. forward | 1121-1491; 7.72 s | `0x803D` x6, type 1, the same offset; `0x8047` (-2904.4, -8796.6) | as step 3 (seq 1131-1133, 1490-1491), and a plane change at seq 1292-1296 (`0x002B` 0.672 then 1) |

Ground speed measured from the client's own `tick` and its reports: step 1 1,428 units in 5.03 s
(284 u/s), step 3 2,014 in 7.06 s (285 u/s), step 5 2,178 in 7.72 s (282 u/s).

### What it answers

- **R104, walking is a keybind: not seen.** Pressing the key sends no message, and the movement
  after it is identical to running: the same move type 1, the same offset length (767.8), the
  server's same speed factor 1, and the same ground speed, about 285 u/s, in all three steps. Either
  the key did nothing in this client or walking never reaches the wire; the recording cannot tell
  which.
- **R99, a walk speed and a run speed: only the run is seen.** The speed factors seen at all are 1
  (run, type 1), 0.754 and 0.672 at plane changes, and 9 for a stop. Test 14 adds 0.75 and 0.66.
- The answer to a keyboard report is the one E248 and `MovementHandler.rs` describe:
  direction, speed and destination on the first report (`0x002B` is left out on the very first run,
  seq 193-194), one destination per later report, and type 9 plus a destination at the client's
  own stopping point after `0x8047`.
- `0x803D`'s third dword is not always 0: 15, 1 and 2 appear (seq 364, 818, 1351), and the
  `0x0029` answers carry matching numbers in their two trailing words. `MovementHandler.rs:117`
  reads it as the plane.

### Against this tree

- `0x803D` / `0x8047`: `answer_position_update` / `answer_last_position`
  (`game/src/Handlers/MovementHandler.rs:94`, `:208`), audit rows ported. The speed factor by move
  type (1 for 1, 0.75 for 7-8, 0.66 for 4-6) is `Agent::begin_manual_walk`
  (`game/src/Agents/mod.rs:203-205`), and the stop is `[1, 9]` + destination
  (`mod.rs:244`); both agree with the recording. Differences:
  - this tree sends `0x002B` whenever the type or speed changed (`mod.rs:218`); retail's first run
    sent none (seq 193-194) and every later run sent `[1, 1]` again (seq 601, 1132) - the stop
    leaves type 9, so a change is consistent with both; the very first run is the exception.
  - the mid-run `0x002B` dips at plane changes (0.754, 0.672) are not modelled here.
- Walking: nothing in this tree models it, and nothing in the recording asks for it.

### Open questions

12. Was the walk key bound and pressed? If it was, R104's walking does not exist on the retail
    wire; the owner's word is needed.
13. What the `0x002B` dips at plane changes are (0.754 at seq 334, 0.672 at seq 1292), each with a
    `0x0029` to the same point and both trailing words equal (15, 15 and 2, 2).

---

## Test 13 - clicking where the character cannot go

`recordings/client/feature/movement/click-unwalkable.jsonl`; started_at
`2026-12-03T02:48:06.584471+00:00`; 911 records; 28.3 s. An outpost; player agent 54. **Three
clicks** are recorded for two steps.

### The steps as found

| click | seq, t | client | server for agent 54 |
|---|---|---|---|
| A (step 1, open ground) | 139-143, 10.98-11.08 | `0x803E` (-2649.0, -8767.6) plane 0 | `0x002B` [54, 1, 1]; `0x0029` [54, **(-2649.0, -8767.6)**, 0, 0] - the clicked point itself; no other `0x0029` until the next click |
| B | 407-469, 17.27-18.34 | `0x803E` (-2280.2, -9491.3) | `0x0029` [54, **(-2523.2, -9014.5)**, 0, 0]; then `0x0028` [54] at 18.34, about 1.07 s later |
| C | 528-533, 20.83-20.88 | `0x803E` (-3136.3, -10908.1) | `0x0028` [54] alone |

Then (25.45-26.16, seq 676-803) a short keyboard move the test did not ask for: `0x803D` type 1
twice and `0x8047`, answered as in test 12, with `0x002B` factors 0.993 and 0.992.

### What it answers

- **R100, a click on unwalkable ground does nothing: partly.** Click C is answered with a bare stop
  (`0x0028`) and the character does not move. Click B is answered with a walk to a point that is
  **not** the click: (-2523.2, -9014.5) lies exactly on the straight line from the start to the click
  (both coordinates at 0.341 of the way), the character walks there (277 units at about 260 u/s),
  and the server stops it. Seq 676 later reports the player standing at that same point. So in one
  case retail walks toward the clicked point as far as it can and stops; in the other it does not
  move at all. Which of B and C the owner meant as step 2 the file cannot say.
- A walk to a reachable point is one leg straight to the clicked point (click A), with the speed
  set to `[1, 1]` first.

### Against this tree

- `0x803E`: `answer_move_to_coord` (`MovementHandler.rs:33`) through `RunningCopy::walk_to`
  (`game/src/Districts/Running.rs:204`), audit row ported. Differences:
  - a click with no path (`Walk::NoPath`) is answered with **nothing** (`Running.rs:237-240`,
    `MovementHandler.rs:75-83`); retail answers `0x0028` [agent] (seq 533).
  - a click past the walkable edge: retail walks straight to the edge on the line to the click and
    stops (seq 413, 469). This tree asks the path finder for a path to the clicked point; what it
    does with a destination off the mesh was not run for this report.
  - this tree divides a walk into points 145 units apart (`LIVE_CADENCE_STEP`,
    `game/src/Agents/mod.rs:412`) and announces each; retail's click A is one `0x0029` straight to
    the click with nothing more until the next click (seq 143 to 413). The walk's length is not
    known (the start point is not in the file), so this shows only that a short straight walk is
    one leg.

### Open questions

14. Which click the owner meant for step 2, and what was under clicks B and C.
15. What retail does with a long walk whose straight line is clear: one leg, or legs? A recording
    of a long click on open ground would settle the cadence question this tree's 145 units rests on.

---

## Test 14 - strafing, backing up and turning

`recordings/client/feature/movement/strafe-and-turn.jsonl`; started_at
`2026-12-03T02:50:03.012068+00:00`; 1,789 records; 61.4 s. An outpost; player agent 54.

### The steps as found

| step | seq, tick span | client | server for agent 54 |
|---|---|---|---|
| 1. strafe left | 914-1034; 3.00 s | `0x803D` (-2564.5, -8786.1), offset (-454.1, -619.1), **type 7**; again at seq 1011; `0x8047` (-2948.9, -9310.1) | `0x0025` [54, (-0.6, -0.8), 7]; `0x002B` [54, **0.75**, 7]; `0x0029` [54, (-3018.9, -9405.5)]; later `0x0029`; stop `0x002B` [1, 9] + `0x0029` at the point |
| 2. strafe right | 1068-1269; 4.41 s | `0x803D` offset (454.1, 619.1), **type 8**, twice; `0x8047` (-2384.3, -8540.3) | `0x0025` [(0.6, 0.8), 8]; `0x002B` [**0.75**, 8]; `0x0029`; stop as above |
| 3. backwards | 1326-1451; 2.91 s | `0x803D` offset (619.1, -454.1), **type 4**, twice; `0x8047` (-1941.3, -8853.2) | `0x0025` [(0.8, -0.6), 4]; `0x002B` [**0.66**, 4]; `0x0029` [(-1902.1, -8894.0)]; stop as above |
| 4. turn a full circle | 1548-1667; 2.86 s | `0x8040` [`0x7f800000` (+inf), `0x3f800000` (1.0)] at 55.30; `0x8040` [`0x400e994e` (2.2281), 1.0] at 58.20 | `0x002E` [54, +inf, `0x40060a92` (2.0944)] (seq 1555); `0x002E` [54, 2.2281, 2.0944] (seq 1667) |

Ground speeds from `tick`: strafe left 650.6 units in 3.00 s (217 u/s), strafe right 954.7 in 4.41 s
(217 u/s), backwards 542.5 in 2.91 s (187 u/s).

### What it answers

- **R103, what the client sends for keyboard movement.** Every keyboard movement is `0x803D` with
  the facing offset and a **move type**: 1 forward (test 12), 7 strafe left, 8 strafe right, 4
  backwards. The offset is the same length (767.8) for all; the server's answer sets the speed
  factor 1, 0.75, 0.75 and 0.66, and the measured ground speeds agree (288 x 0.75 = 216, 288 x 0.66
  = 190). The server's destination is the reported position plus the offset (seq 923: (-2564.5,
  -8786.1) + (-454.1, -619.1)), cut short where the ground ends (seq 1334, 1413 for backwards).
- **Turning by key is two messages, not a stream.** `0x8040 [angle, amount]`, both floats carried
  as dwords: `+inf` while turning, then the final angle when the key is let go. Rurik measured the
  same sentinel (`authsrv.py:13654-13663`: +inf / -inf, "turning continuously, sign gives the
  direction"). The server echoes each as `0x002E` [agent, the same angle, 2.0944]. 2.0944 is the
  second field of every `0x002E` in all nine recordings, for every agent.
- **R97**: the client reports its position while it moves by keyboard (as E248), and the server's
  answers are built from the report.

### Against this tree

- `0x803D`: as test 12; the factors 0.66 and 0.75 by type (`Agents/mod.rs:203-205`) and the order
  direction, speed, destination agree with seq 921-923, 1073-1075, 1332-1334.
- `0x8040`: **not handled** (no dispatch arm; row `Status::Known`), and this tree has **no builder
  for `0x002E`** and no audit row for it. Retail echoes each turn message within 50-100 ms
  (seq 1555, 1667).

### Open questions

16. What `0x002E`'s second field 2.0944 (2 pi / 3) is. A full turn took 2.86 s here, close to
    2 pi / 2.0944 = 3.0 s, so it may be a turn rate in radians per second; no source read here says.
17. What the server sends other players for a turn (needs a two-client recording).

---

## The differences from this tree, in one list

| client message | retail answer (seq) | this tree today |
|---|---|---|
| `0x8072` to an empty cell | `0x014B` (test 6 seq 23) | `0x013E` |
| `0x8072` onto a like stack | `0x014D` + `0x0139` (test 6 seq 136-137) | refused, item put back |
| `0x8072` onto another item | `0x0152` swap (test 6 seq 195) | refused, item put back |
| `0x8075` split | `0x0139`, `0x0162` or `0x0161`, `0x013E` (test 6 seq 93-95; test 10 seq 102-104) | not handled |
| `0x8069` destroy | `0x014D` (test 7 seq 127) | not handled |
| `0x8030` onto a worn piece | `0x0152`, `0x006F` (armour always, weapon in an explorable only), `0x003B`, `0x009F` 42, `0x00A2` 43, `0x00F1` (test 8, 11) | `0x013E` x2 (old piece to the first free slot), whole `0x006E` |
| `0x8030` into an empty slot | `0x014B`, `0x006F`, stats (test 8 seq 180-185) | `0x013E`, whole `0x006E` |
| `0x804F` unequip `[equipped slot, bag, slot]` | `0x014B`, `0x006F` [agent, position, 0], stats (test 8 seq 132-137) | log line only |
| `0x802C` in an explorable | `0x014D`, `0x0020` type 4 model = item id, drop line `0x005D` + `0x005E` (test 9 seq 60-64) | stack lowered, nothing sent |
| `0x803F` pick up | hold, target, line, `0x0159`, `0x013E`, `0x0021`, hold released after 1 s (test 9 seq 1084-1097) | not handled |
| `0x803F` with full bags | hold, `0x013C` [9, agent], line `08AA` on channel 7, hold released (test 10 seq 131-148) | not handled |
| `0x803E` to no path | `0x0028` [agent] (test 13 seq 533) | nothing |
| `0x803E` past the edge | a straight leg to the edge, then `0x0028` (test 13 seq 413, 469) | path finder's answer, not run here |
| `0x8040` turn | `0x002E` [agent, angle, 2.0944] echo (test 14 seq 1555, 1667) | not handled; no `0x002E` builder |
| `0x80C1` | none (a target selection, Rurik) | logged as a travel touch |

Agreements: the outpost drop is refused (the client never sends it), `0x803D`'s answer order and
speed factors, and the type-9 stop at `0x8047`'s point.

## Proposed `recordings/index.jsonl` lines

```json
{"source":"client","kind":"feature","subject":"items","path":"client/feature/items/move-split-merge.jsonl","recorded":"2026-12-03T02:29:31.373956+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["items","inventory","split","merge","swap","outpost"],"note":"the retail client in an outpost, 47 s, test 6: a move to an empty cell (0x72 -> 0x014B, seq 22-23), a split of 2 (0x75 -> 0x0139, 0x0162, 0x013E, seq 90-95), a merge of two stacks (0x72 -> 0x014D + 0x0139, seq 135-137) and a swap (0x72 -> 0x0152, seq 194-195)."}
{"source":"client","kind":"feature","subject":"items","path":"client/feature/items/drop-and-destroy-outpost.jsonl","recorded":"2026-12-03T02:32:09.531217+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["items","drop","destroy","outpost"],"note":"the retail client in an outpost, 36 s, test 7: a drop attempt and a cancelled destroy send nothing; the confirmed destroy is 0x69 answered with 0x014D alone (seq 126-127)."}
{"source":"client","kind":"feature","subject":"items","path":"client/feature/items/equip-swap.jsonl","recorded":"2026-12-03T02:34:28.153464+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["items","equip","unequip","visual","outpost"],"note":"the retail client in an outpost, 42 s, test 8: a weapon equip (0x30 -> 0x0152 and stats, no 0x006F, seq 41-45), a gloves equip (0x0152 + 0x006F + 0x003B, seq 80-87), an unequip (0x4F [4, 46, 3] -> 0x014B + 0x006F 0, seq 131-137) and a re-equip into the empty slot (0x014B + 0x006F, seq 179-185)."}
{"source":"client","kind":"feature","subject":"items","path":"client/feature/items/ground-explorable.jsonl","recorded":"2026-12-03T02:37:22.467551+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["items","drop","pickup","ground","explorable","view-range"],"note":"the retail client in an explorable, 76 s, test 9: two drops (0x2C -> 0x014D, 0x0020 type 4 with the item id as model, drop line; seq 59-64, 1175-1180), the ground item removed and re-created at about 5,000 units (seq 455, 641), and two pickups (0x3F -> hold, line, 0x0159, 0x013E, 0x0021; seq 1083-1097, 1215-1232). The stack drop sent the whole stack (count 4)."}
{"source":"client","kind":"feature","subject":"items","path":"client/feature/items/pickup-full-inventory.jsonl","recorded":"2026-12-03T02:40:34.484927+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["items","pickup","full-inventory","refusal","explorable"],"note":"the retail client in an explorable, 29 s, test 10: a drop (seq 71-76), a split filling the last slot (0x75 -> 0x0139, 0x0161, 0x013E, seq 101-104), and a pickup refused for full bags (0x3F -> hold, 0x013C [9, agent], line 08AA on channel 7, seq 130-148). Seq 28-42 are an unexplained item use (0x7E) answered with thirteen 0x0138 and 0x0137."}
{"source":"client","kind":"feature","subject":"items","path":"client/feature/items/equip-swap-explorable.jsonl","recorded":"2026-12-03T02:43:21.009929+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["items","equip","visual","explorable"],"note":"the retail client in an explorable, 26 s, test 11: a weapon equip that now carries 0x006F at position 0 (seq 63-69) and a gloves equip (seq 108-115), both answered with 0x0152 swaps."}
{"source":"client","kind":"feature","subject":"movement","path":"client/feature/movement/walk-toggle.jsonl","recorded":"2026-12-03T02:46:00.926442+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["movement","keyboard","walk","speed","outpost"],"note":"the retail client in an outpost, 44 s, test 12: three keyboard runs (seq 187-458, 593-979, 1121-1491), all type 1 at about 285 u/s; the walk key between them sends nothing and changes nothing on the wire. Shows the 0x2B [1, 9] + 0x29 answer to each 0x47."}
{"source":"client","kind":"feature","subject":"movement","path":"client/feature/movement/click-unwalkable.jsonl","recorded":"2026-12-03T02:48:06.584471+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["movement","click","pathing","unwalkable","outpost"],"note":"the retail client in an outpost, 28 s, test 13: three 0x3E clicks - open ground answered with 0x2B + one 0x29 to the click (seq 139-143); one answered with a straight leg cut short and 0x28 (seq 407-469); one answered with 0x28 alone (seq 528-533)."}
{"source":"client","kind":"feature","subject":"movement","path":"client/feature/movement/strafe-and-turn.jsonl","recorded":"2026-12-03T02:50:03.012068+00:00","tool":"tools/client/sniff-capture.py","client_build":"retail (sha256 3aa5dcde, Gw.exe 1.0.0.1)","tags":["movement","keyboard","strafe","backwards","rotate","outpost"],"note":"the retail client in an outpost, 61 s, test 14: strafe left (type 7, factor 0.75, seq 914-1034), strafe right (type 8, 0.75, seq 1068-1269), backwards (type 4, 0.66, seq 1326-1451), and a key turn as two 0x40 [+inf, 1] / [2.2281, 1] echoed as 0x2E (seq 1548-1667)."}
```
