# Agent visibility and the 2026-12-03 crash: the client's side

Research of 2026-12-03, read-only. Question: why walking near an isle NPC crashes build 39167 with
`Assertion: index < m_count  P:\Code\Base\rtl\Array.h(587)`, and what the client itself does about
the distance at which agents exist and are drawn.

Sources read: Py4GW_Reforged (`C:\Users\Apo\Py4GW_Reforged`, its `Py4GWCoreLib` and
`docs\game-client\research\`), Py4GW_Reforged_Native (`C:\Users\Apo\Py4GW_Reforged_Native`,
`include/GW`, `src/GW`, `offsets/`), Headquarter (`research/Headquarter`), this tree's
`docs/port/22-client-platform.md`, `docs/port/33-isle-of-the-nameless.md`,
`game/src/Districts/Sight.rs`, and the client executable itself.

Facts carry a file and line, or an address in the executable. A guess is marked **guess**.

## 0. How the crash addresses were mapped

- The executable read is `F:\GW\GW1\Gw.exe`, SHA-256
  `3aa5dcde58da08230c7fbff03320086cfd422c63a025822020aea3ecd1d511c4`. Its PE header: preferred
  image base `0x00400000`, DllCharacteristics `0x8140` (DYNAMIC_BASE set, so Windows relocates it),
  sections `.text` at RVA `0x1000`, `.rdata` `0x538000`, `.data` `0x7F0000`, `.reloc` `0xF01000`.
  `Gw.custom.exe` has the same sections plus `.kryta` (the patch only adds a section and an import),
  so code addresses are the same in both.
- The crash report gives BaseAddr `006A0000`. Every address in the trace is therefore the static
  address plus `0x2A0000`. This tree has seen the same relocation before: "it loaded `Kryta.dll` by
  itself at a relocated base (`0x006E0000`)" (`docs/port/22-client-platform.md:301`).
- No source gives absolute addresses for build 39167. Py4GW's tables are for other builds (EXE builds
  "05-30-2026" and "06-14-2026", `Py4GW_Reforged/docs/game-client/research/cpp-wasm-mapping.md:261-272`,
  `reverse-engineering-reference.md:1721-1726`), and Py4GW_Native keeps byte patterns, not addresses
  (`Py4GW_Reforged_Native/offsets/agent.json`). So the frames were mapped by disassembling the
  stock file at the static addresses (a one-off scratch disassembly with capstone, not kept) and
  reading the assert strings each function passes, which are the client's own source file names.

| trace address | static address | function (static) | what it is, from its own strings |
|---|---|---|---|
| eip `00727C3B` | `0x487C3B` | `0x487C20` | the assertion reporter. Every assert calls it with ecx = message, edx = file, pushed line. eip is inside it (it captures its own eip), not the fault |
| `0089B52F` | `0x5FB52F` | `0x5FB4F0` | **the `0x0021` handler** of `P:\Code\Engine\Agent\AgMsg.cpp` (section 1). Its pushed argument `0x24B` = 587 = the reported Array.h line |
| `00A7A796` | `0x7DA796` | `0x7DA320` | the message receiver of `P:\Code\Net\Msg\MsgConn.cpp`; at `0x7DA794` it calls the handler of the table entry (`call [entry+8]`) with the unpacked message |
| `00A7AC54` | `0x7DAC54` | `0x7DABB0` | the MsgConn frame loop that feeds `0x7DA320` |
| `00731D6B` | `0x491D6B` | `0x491C00` | `P:\Code\Gw\Net\Cli\GcGameCmd.cpp` (the game server's command channel) |
| `0073240D` | `0x49240D` | `0x492180` | `P:\Code\Gw\Net\Cli\GcSrv.cpp` (switch on `protocol`) |
| `008CC068` | `0x62C068` | `0x62BE70` | `P:\Code\Engine\Event\EvtDispatch.cpp` |
| `008C8872`, `008C7E38` | `0x628872`, `0x627E38` | `0x628410`, `0x627A30` | no strings; between the event dispatch and the event API |
| `008C9F5F` | `0x629F5F` | `0x629D40` | `P:\Code\Engine\Event\EvtApi.cpp` |
| `00721620` | `0x481620` | `0x481340` | `P:\Code\Base\rtl\PriQ.h` users (a timer/priority queue) |
| `00722CA8` | `0x482CA8` | `0x482950` | `P:\Code\Base\Os\Win32\Exe\Nt\Nt.cpp` (`NtConnCompleteOp`, socket completion) |
| `00720D82` | `0x480D82` | `0x480D60` | List.h only (thread loop) |
| `00859DEE` | `0x5B9DEE` | - | outside a function the walker found; the thread start |

So the chain is: socket completion -> event dispatch -> GcSrv -> GcGameCmd -> MsgConn receive ->
the AgMsg handler at `0x5FB4F0` -> `Array.h(587)`.

## 1. Question 1: how the client holds agents, and what failed

### The handler at `0x5FB4F0` is the one for `0x0021`

- The agent engine's message table is in `.rdata` at `0xA562D8`, entries of 12 bytes
  `{field-format pointer, field count, handler}`; `0x7DA794` calls `[entry+8]`, which fixes the
  layout. The entries, in order:

  | table address | fields | handler | message (by fit with the field count) |
  |---|---|---|---|
  | `0xA562D8` | 2 | `0x5FB170` | `0x001E` movement tick (header + 1) |
  | `0xA562E4` | 2 | `0x5FB210` | `0x001F` instance timer (header + 1) |
  | `0xA562F0` | 24 | `0x5FB280` | `0x0020` agent create (header + 23 fields; it asserts `message.position != AGENT_INVALID_POSITION`, AgMsg.cpp line `0xFC`) |
  | `0xA562FC` | 2 | **`0x5FB4F0`** | **`0x0021` agent remove** (header + agent id) |
  | `0xA56308` | 3 | `0x5FB580` | `0x0022` set player agent (id 0 clears it, `0x5FB5D4`) |
  | `0xA56314` | 3 | `0x5FB5F0` | `0x0023` allegiance |

  The field counts match Py4GW_Native's structs: `AgentAdd` 23 fields after the header,
  `AgentRemove` one (`Py4GW_Reforged_Native/include/GW/common/stoc.h:128-154`), and the names
  `GAME_SMSG_AGENT_SPAWNED 0x0020`, `GAME_SMSG_AGENT_DESPAWNED 0x0021`
  (`include/GW/common/opcodes.h:19-20`). Headquarter names them `WORLD_CREATE_AGENT` /
  `WORLD_REMOVE_AGENT` (`research/Headquarter/code/client/opcodes.h:169`, `game.c:574-575`).
- The trace confirms it: the 0x21 on the `00A7A796` frame is the unpacked message's header.
  **Guess:** the `0000003F` beside it is the message's agent id, i.e. the client was told to remove
  agent 63.

### What `0x5FB4F0` does (disassembly, static addresses)

```
5FB4F7  call 47F6D0            ; the thread's agent context
5FB501  ctx = [eax+8]
5FB4FC  ebx = 2                ; for world 0 and world 1
5FB507  esi = ctx+0xE8         ; context->world[0].agentArray (m_buffer, m_capacity, m_count)
5FB513  edi = [message+4]      ; the agent id of 0x0021
5FB516  cmp edi,[esi+8]        ; index < m_count ?
5FB51B  else assert Array.h(0x24B=587) "index < m_count"          <- THE CRASH
5FB531  edi = buffer[id]
5FB536  if null: assert AgMsg.cpp(0x13C=316) "ptr"
5FB54E  call 5FD7B0            ; take the agent out of the world
5FB553  esi += 0x64 ; loop     ; context->world[1].agentArray
5FB567  call 601B90            ; flush context+0x94 (the notify queue)
```

The array is named by the client itself: `context->world[m_world].agentArray[agent] == this`
(string `0xA567B8`, asserted at `0x5FC99F`, AgAgent.cpp line `0x138`). Two worlds, `0x64` bytes
apart, each with an agent array indexed directly by agent id.

### How that array grows and never shrinks

- **Create** (`0x5FC040`, AgAgent.cpp, called twice by the `0x0020` handler at `0x5FB3F7`, once
  per world): if `id + 1 > m_count`, the array is grown and `m_count = id + 1` (`0x5FC2FB-0x5FC326`);
  then `assert(!array[agent])` (AgAgent.cpp `0xA2`=162, `0x5FC350`); then `array[id] = this`
  (`0x5FC37E`). Creating an id whose slot is still occupied therefore asserts `!array[agent]`,
  not Array.h.
- **Remove** (`0x5FD7B0`): returns at once if flag `0x10000` (destroying) is already set
  (`0x5FD7BE`, `0x5FD7D1`), unbinds what is bound to the agent, clears the in-world flag `0x20000`
  (`0x5FD947`), queues a notification (`0x5FD9BC`, code 1), sets `0x10000` (`0x5FD9C1`).
- **Destructor** (`0x5FC890`): asserts `INTERNAL_FLAG_DESTROYING` and not `IN_WORLD`, checks
  `agentArray[agent] == this`, then `array[id] = 0` (`0x5FC9DC`). **Nothing lowers `m_count`.**
- Headquarter keeps the same shape: `ensure_agent_exist` resizes the array to `id + 1`
  (`research/Headquarter/code/client/agent.c:70-85`), `remove_agent` frees the slot and keeps the
  size (`agent.c:87-95`), and its `0x0021` handler simply returns for an unknown id
  (`agent.c:286-287`) - the real client asserts instead.

### So what makes `index < m_count` fail in `0x0021`

`m_count` is one more than the highest agent id ever created by `0x0020` in that world since the
world was set up. The assertion at `0x5FB51B` fires only when **`0x0021` names an agent id higher
than every id the client has been sent a `0x0020` for**. A remove of a lower id that was created
and already removed fails differently (`ptr`, AgMsg.cpp 316); a remove of an id still being
destroyed is ignored (`0x5FD7D1`).

It is not a definition id (`0x0056`), an item id, a model file index or a player number: the
handler reads only `message+4` and indexes only the two agent arrays.

**Guess**, for the caller to check against the server's log: the server sent `0x0021` for agent 63
without the client ever having received the `0x0020` for agent 63 (or for any id >= 63) - for
example an agent the server's own "created" set holds but whose create was never sent or was sent
to a world the client later reset.

### The other arrays, for reference

- Game-layer agent table (the one GWCA and Py4GW read): `GWArray<Agent*>` indexed by agent id
  (`Py4GW_Reforged_Native/include/GW/context/agent.h:375`; `GetAgentByID`,
  `src/GW/agent/agent_methods.cpp:73-75`; the game's own lookup rule "within the table bounds and
  the slot non-null", `src/GW/agent/agent.cpp:113-125`). In build 39167 its pattern
  `8B 0C 90 85 C9 74 19` (`offsets/agent.json:11-15`) matches once, at `0x800F5D`, and resolves
  to buffer `0xBFD7D4`, count `0xBFD7DC` (static).
- NPC definitions (`0x0056`/`0x0057`): `WorldContext::npcs`, a `GWArray<NPC>` of 0x30-byte records
  (model file id, scale, flags, profession, level, encoded name, model file list) indexed by the
  NPC id (`include/GW/context/npc.h:11-36`, `include/GW/context/world.h:277`,
  `GetNPCByID`, `src/GW/agent/agent_methods.cpp:126-128`). A living agent reaches it through
  `player_number` (`agent_methods.cpp:47`, `:286`); `AgentLiving.player_number` and
  `agent_model_type` 0x2000 = NPC (`include/GW/context/agent.h:194-196`).
- Items: `ItemContext::item_array`, `GWArray<Item*>` indexed by item id
  (`include/GW/context/item.h:303`; `GetItemById`, `src/GW/item/item_methods.cpp:109-111`). A
  living agent's worn and held items hang off `AgentLiving.equip` (`agent.h:39-82`, `:197`).
- Players: `WorldContext::players` (`world.h:278`). Per-agent names: `agent_infos` indexed by agent
  id (`world.h:274`, `agent_methods.cpp:280-287`).

All four are separate from the engine's two agent arrays; none of them is what failed.

## 2. Question 2: at what distance the client draws agents

- **The client does not decide which agents exist; the server does.** The agent engine is code
  shared with the server, and it carries per-agent visibility radii (`m_visibilityRadius`,
  `m_visibilityDefMask`, `m_visibilityRadiusCount`, strings `0xA56574-0xA566F4`). When an agent is
  built on the client, `0x5FC44F` asserts `context->contextType.IsServer() || !visibilityRadius[0]`
  (AgAgent.cpp line `0xD0`): a visibility radius is allowed only in the server's context. On the
  client every agent it was sent is in its arrays until `0x0021` removes it.
- The client can only draw an agent it holds. Name labels read the agent's position fields
  (`name_tag_x/y/z`, `include/GW/context/agent.h:130-132`) on the held agent.
- No client-side draw distance or name-label distance was found in any source read. The executable
  holds no string for one (searched `.rdata` for nametag, cull, far clip, draw distance, range: only
  the compass UI sources `P:\Code\Gw\Ui\Game\Compass\*.cpp` and `GrCull.cpp` appear). **Not found;
  the label distance is not known from these sources.**
- The named ranges every source uses are distances the players' tools measure, not client
  settings: Compass 5000, Spirit 2500, Longbow 1498, Spellcast 1248, Earshot 1012
  (`Py4GW_Reforged/Py4GWCoreLib/enums_src/GameData_enums.py:5-15`; Headquarter
  `include/client/constants.h:176-182`, `Range_Compass 5000.f`). Py4GW marks a party member as
  "outside compass range" at Compass + 10 (`Py4GWCoreLib/HeroAI/ui.py:1459`,
  `Examples and tests/tests/HeroAI_UI.py:77-79`) and reads that member from shared memory instead of
  the game's agent array - **guess**: because the local client no longer holds it.
- GWCA's comments on the structs say the same: `0x0020` is "Called when the client needs to add an
  agent to memory (i.e. agent appeared within compass range)" and `0x0021` "(e.g. out of range)"
  (`Py4GW_Reforged_Native/include/GW/common/stoc.h:127`, `:150`).
- This tree's own retail recording measured retail's create and remove distances: largest create
  5,028 / 5,043 / 5,009 for living, gadget and ground item, 9,998 for map objects; smallest remove
  5,003 / 5,027 / 4,990 and 10,051 (`config/flavors/Vanilla/World/maps/unplaced/280/agents.json:5`,
  from `docs/evidence/recordings-2026-12-02`, A.5; summarised in
  `docs/port/33-isle-of-the-nameless.md:57-60`).

So by every source read, retail creates and removes living agents at the compass radius, about
5,000. The client draws what it holds. If the owner sees enemies drawn further away on retail than
here, the client sources do not explain it. **Guess**, to check before changing the range: the
distance this server measures (player position the server believes, the point it measures from, or
the unit) differs from the client's view, so agents are created later than retail would create
them; or the agents compared were map objects (10,000), not living agents.

## 3. Question 3: removal and re-creation

- On `0x0021` the engine marks the agent destroying, unbinds it, takes it out of the world and
  queues a notification (`0x5FD7B0`); the destructor nulls the slot (`0x5FC9DC`). The slot is then
  free for a new `0x0020` of the same id; an id still occupied asserts `!array[agent]`
  (AgAgent.cpp 162, `0x5FC34B`).
- **Guess:** the notify queue flushed at the end of the handler (`0x5FB567`, `call 0x601B90` on
  `context+0x94`) is where the destructor runs, so the slot is free when the `0x0021` handler
  returns. Not traced further.
- The NPC definition array (`world.h:277`) and the item array (`item.h:303`) are separate
  world-level arrays indexed by NPC id and item id. Nothing in `0x5FB4F0` or `0x5FD7B0` touches
  them. **Guess:** a definition and an item survive the agent's removal, which is what retail's
  recording shows: a re-creation carries no `0x0056`/`0x0057` and no `0x0161`/`0x015A`
  (`docs/port/33-isle-of-the-nameless.md:62-64`; test in `game/src/Districts/Sight.rs:570-616`,
  retail seq 3185 remove and 3330-3334 re-create).
- Headquarter on remove: clears the agent's link from its ground item, frees the agent, keeps the
  item (`research/Headquarter/code/client/agent.c:288-295`).

## 4. Question 4: everything at load, or streamed

- Streamed, by the server, in every source: the client engine refuses visibility radii outside the
  server context (section 2); GWCA's comments (`stoc.h:127`, `:150`); Py4GW's out-of-compass
  handling (section 2); and retail's recording of the isle: at arrival map objects and gadgets in
  range, the player, `0x018E`, then NPCs in range, everything else created and removed while
  walking (`docs/port/33-isle-of-the-nameless.md:57-60`).
- Headquarter only consumes `0x0020`/`0x0021` as they come (`agent.c:182-300`); it has no range of
  its own. Py4GW's research documents (`packet-sniffers-reference.md`,
  `reverse-engineering-reference.md`, `rosetta-stone.txt`, `struct-identification-methodology.md`
  and the others in that folder) say nothing about agent creation or removal ranges.

## 5. The other log line

`binary material 0x5e6fe lacks effect entry for 0x1`: the format string is in the executable at
file offset `0x67B4D2` (the word "lacks") (UTF-16, "binary material 0x%x lacks effect entry for for 0x%x"), next to
`ClusterModel` and renderer strings. **Guess:** a renderer warning about a model's material, not
connected with the assertion.

## 6. Unexplained

- The stack word `800060E3` repeated in the dump was not identified.
- The engine's second agent world (`context->world[1]`, created and removed in step with world 0 by
  the `0x0020`/`0x0021` handlers) was not identified.
