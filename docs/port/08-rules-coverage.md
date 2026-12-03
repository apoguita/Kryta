# Rule coverage: where each of the owner's rules stands in this tree

The owner's ledger (`docs/game-rules.md`) is what this port is measured against: 130 numbered rules
(R1-R130, with R27b correcting R27). This
file answers, for each one, one question - what is there today? It is a statement of today, and it is
updated in the same commit as the change that moves a rule.

The states are:

- **in** - implemented and proven (the test or the live run is named).
- **partial** - some behavior exists, but the whole rule or its acceptance is outstanding.
- **data** - the rows or the setting exist, and the behaviour that consumes them waits on a capture or
  on a later step.
- **blocked** - the next piece needs a measurement this tree does not have; `docs/port/06-world-plan.md`
  says which piece and why it is not invented.
- **not started** - nothing exists.

## Districts and instances

| rule | state | where, and what proves it |
|---|---|---|
| R1 a map is a definition, an instance is a running copy | in | `game/Districts/`: `Districts::enter` opens and hands out a copy; `game/Maps/` holds the definition |
| R2 outposts are shared copies | in | the same copy is handed out while it has room (`a_filled_district_is_left_for_the_first_with_room`) |
| R3 explorables are private per party | partial | with no parties, one connection is one party, so each entry opens a copy (`an_explorable_gets_a_copy_of_its_own`) |
| R4 an outpost has numbered districts | in | copies are numbered and the load reports the number in `0x019A` |
| R5 a new district opens at the allotment | in | `World.DistrictAllotment` (100) and the first-with-room rule; `a_filled_district_is_left_for_the_first_with_room` |
| R16 one district is enough to begin | in | the first entry opens district 1 and the login answers the district list with exactly one (`authserver/tests/end_to_end.rs` checks the 29-byte answer at the program level: the transaction echoed, eleven language pairs, language 0 with one district) |
| R22 default assignment takes the first district with room | in | `Districts::enter` with no named district |
| R57 a named district is honoured | in | `enter` with a hint opens or joins that number; `a_named_district_is_honoured_even_before_it_exists` |
| R58 a full district cannot be entered | data | `enter` refuses and the connection closes; the refusal's own wire is not captured |
| R37/R38/R39/R40 teardown and the disconnect hold | partial | an empty copy is held 900 s and disposed by the world's tick; a socket that ends is a disconnect (`a_copy_is_held_for_the_hold_and_then_disposed`). The reconnection itself is not built |
| R11 explorable teardown: 15 minutes after a disconnect, at once when everyone travels out | partial | an empty copy is held 900 s whatever emptied it, outpost and explorable alike (`game/src/Districts/mod.rs:14-15`, `leave`, `sweep`); disposal at once when everyone travels out, and reappearing at the last outpost after the hold, are not built |
| R35 one party per instance, except PvP | partial | with no parties, one connection is one party, so each explorable entry opens its own copy (`an_explorable_gets_a_copy_of_its_own`); the PvP exception is not built |
| R36 a party always shares one instance | not started | `game/Parties/` is a stub |
| R41 PvP is in scope, built last | not started | no PvP instance rule exists in `game/Districts/` |
| R42 a disconnect is any end without a clean shutdown; the member is held soft-disconnected | partial | `GAME_CMSG_DISCONNECT` (`0x8008`) ends the connection in every phase (`WorldSession::dispatch`, ASURA `dispatch.rs:86`), and a socket that ends without it ends it too; the two are not told apart, and with no parties no member is held soft-disconnected |
| R32 an instance lives while a party is inside | partial | empty copies are disposed by the sweep; full party and re-entry behavior still needs implementation and verification |
| R33 ticking is configurable | partial | `World.InstanceTick` controls the world's instance sweep; `World.SimulationTickMs` sets how far apart a running copy's steps are (100 ms in the distributed configuration). The world's update steps every copy somebody is inside whatever `World.InstanceTick` says, so this setting does not establish that all instance simulation can be disabled. `World.SweepIntervalMs` sets the sweep interval |
| R20/R12 world-map travel reaches unlocked outposts; the walk sets the unlock | partial, and in conflict with R12 - open, to be resolved later (owner, 2026-11-23): R12 says unlocks gate travel and the code below never gates (`docs/game-rules.md`, "Travel gating") | `character_unlock` rows with the starting unlock written at the confirm, and the map a character **arrives in** unlocked when its players ask is answered (`ASURA/crates/asura-world/src/player.rs:442-471`: "the walk sets the bit, the bit never gates the walk", which is R12's own "a scripted/forced travel unlocks at arrival"). The server never refuses a load for an unlock - it did until 2026-11-20, and that refusal is what a doorway crossing met as the client's `007`. Proved by `a_step_through_ascalon_citys_arch_crosses_to_lakeside_county` (a walk through 148's arch redirects to 146, the arriving connection stands on map 146's arrival and unlocks it) and by `an_arrival_unlocks_the_map_it_reaches` (a load of a map outside the set proceeds and writes the bit). R20's own travel list still needs the answer's wire |
| R47 "history" means the campaign history | not started | no campaign history is recorded; R67's per-campaign starter map is absent for the same reason |
| R21 a portal crossing lands on the destination's arrival point | in | the arrivals are the world pack's `portals.json`, read by `game/src/Maps/Pack.rs`; `a_step_through_ascalon_citys_arch_crosses_to_lakeside_county` exercises the crossing and destination arrival |
| R13 entry takes a random spawn point, scattered | in, with one open point | `WorldSession::entry_point` and the load's `0x0196`; `An outpost connection is loaded with its entry point`. Open (owner, 2026-11-23): R13 names the radius as `config/Server/spawns.json`'s `spawn_scatter`, and this tree has no such file - the value is `World.SpawnScatter` (250) in the flavor's `worldserver.json`. Whether it must move to the file R13 names is the owner's to settle |
| R14 a load places the character at its last outpost | partial | an **outpost** writes `last_outpost` (an explorable must not overwrite it, ASURA `player.rs:447`) and the login's list reports it; a map that is not an outpost resumes the saved position instead, written when the connection ends and cleared by a travel that is not a doorway crossing (`ASURA` `character.rs:213-294`, `agent.rs:531-545`) - proved by `a_reconnect_to_an_explorable_resumes_where_the_character_left` |

## The travel unit: party, heroes, henchmen

| rule | state | where, and what proves it |
|---|---|---|
| R6, R7, R8, R9, R10 the party travels as one, the leader drives it | not started | `game/Parties/` is a stub |
| R17, R18, R19 party persistence and leadership | not started | the same |
| R23, R24, R25, R27 (as R27b corrects it), R28 heroes and henchmen | not started | `game/Heroes/` is a stub |
| R15 the party cap is not a constant | data | `World.PartySizeCap` (8) in `game/World/WorldConfig.rs`; no per-map cap is read at run time, and nothing applies the cap yet |
| R26, R83, R84 an arrival at a smaller cap truncates the party: each player kept with its heroes in party order, henchmen last, and every player lands | not started | needs parties; R76 confirms it for a party sent to a smaller map and for one that walks through a portal into one: the disband is to the cap |
| R73, R74 every entry into an explorable is a new copy; two parties never share one | in, for a party of one | with no parties, one connection is one party, and each entry opens its own copy (`an_explorable_gets_a_copy_of_its_own`) |
| R68, R69, R70, R71, R72 a portal crossing takes the whole party, at once, and lands it in formation | not started | a step through a doorway moves the one connection that made it (`game/src/Handlers/TravelHandler.rs`); `game/Parties/` is a stub |
| R75, R76, R77, R78, R82 leader-only outpost travel with its confirmation, the refusal of a willing travel to a smaller party size, the mission's Enter button and countdown, the member asked to leave - in an outpost and in an explorable | not started | needs parties; a travel request moves the connection that sent it, whoever it is |
| R79 an arrival from an explorable goes to the last district and language visited, lower districts first | not started | an arrival names district 0 and language 0 and takes the first district with room (`World::start_travel`, `game/src/Maps/Rules.rs`) |
| R85 a countdown after the leader accepts, none for one real player | not started | a travel request is answered at once, with no confirmation and no countdown |
| R86 a party is placed in one district | not started | needs parties |
| R87 languages have their own districts | partial | a district is keyed by map and number, and the language a travel names is carried into `Districts::enter` and stored with the copy; one language's districts are not numbered apart from another's, and the login answers language 0 with one district (R16's row) |
| R88, R89 the leader decides where the party arrives; a member who cannot travel is left behind after the leader is told | not started | needs parties |
| R90 one connection for each account, the newer wins | in | a new login closes the connection that held the account, on the login program and on the world (`authserver/src/Server/logins.rs`, `game/src/Accounts/Logins.rs`) |
| R91, R92, R94 a clean logout leaves the party; a network drop keeps the member until it is kicked or its disconnect times out, 15 minutes in an explorable and shorter in an outpost; the second player leads when the leader leaves | not started | needs parties; a clean logout and a dropped socket are not told apart (R42's row) |
| R93 a login lands in the lowest district with room | in | `Districts::enter` with no named district takes the first with room, which is R22's row |
| R80 a disconnected member reconnects into the same instance or is removed | not started | needs parties; the reconnection into a held copy is not built either |
| R81 `/tp` travels as an outpost travel does | partial | `/tp` moves the one who typed it (`World::teleport_target`); nothing asks and nothing takes a party |

## Character creation

The owner's description of the live creation screens is `docs/game-rules.md` R59-R67, with its own
caveat that the screens are the client's and may send only once. `docs/port/02-wire.md`, "The creation
screen's conversation", is the frames.

| rule | state | where, and what proves it |
|---|---|---|
| R59 a character is created from an empty slot | in | the confirm writes the character against the account, and the list the slot belongs to is answered at login (`a_creation_confirm_writes_a_character_row`); the slot screen is the client's |
| R60 role-playing or PvP is the first choice | partial | `characters.is_pvp` is written as the campaign byte being 0, which is E225's own split (a PvP create's `0x60` chapter byte is 0 and its three flags are absent); nothing else branches on it - no level 20, no Great Temple of Balthazar start (E225) |
| R61 a role-playing character chooses a campaign | in | `0x8060`'s first byte is read into the creation state and written to `characters.campaign` |
| R62 the campaign decides the profession list | data | `config/flavors/Vanilla/World/creation/equipment.json` holds exactly the lists R62 names - campaign 1 (Prophecies) with professions 1-6, 2 (Factions) with 1-8, 3 (Nightfall) with 1-6, 9 and 10 (Paragon and Dervish), and the PvP campaign 0 with 1-10 - imported from the reference's `GetDefaultEquipments` (`tools/import-creation-inventory.py`); the list the screen draws is the client's own table, and its rule is "profession chapter 0 or the chosen chapter" (`docs/game-rules.md` E221) |
| R63 the screens run in one order | not started | the server sees `0x8089`, `0x8060`, seven `0x8084` and `0x808B` and nothing else; the order is the client's, so nothing here enforces or observes it |
| R64 two appearance screens, five armour colours and height | partial | the packed appearance word is read and stored whole (`sex`, `height`, `skin`, `hair colour`, `face`, `profession`, `campaign` - the height a signed -8..7, E228); **the five armour colours are lost**: the client sends them as seven `0x8084` after every profession preview (E226-E227) and this tree does not read that message, so the armour keeps the colours the equipment data names |
| R65 the name is unique, 19/3, letters, first name and surname | partial | a taken name is refused and no row is written (the `characters.name` unique index, `game/Handlers/CharacterHandler.rs:30-37,302-310`), but the code sent is `0x0106` (262), which is in no reading of the client's own error table, so the client shows its generic network error (E230); the length, alphabet and capitalisation rule is the client's (`E229`) and the server does not re-check it, and no source states that a surname is required on the wire |
| R66 three flags beside the name | not started | the bits are known - Reforged `0x1`, Dhuum `0x2`, Melandru `0x4` in the confirm's last dword (E222-E223) - and no column stores them and nothing reads the dword |
| R67 a cinematic, then the starter map its campaign history dictates | not started | the confirm answers `0x0188` and then `0x0099`, and that map is `World.StartingOutpost`, or the lowest-id outpost the world hosts when the row is absent (`WorldSession::starting_outpost`) - the same map for every campaign. The per-campaign table is evidenced and absent here: 148 / 212 / 449 (or 490, contested) / 642 (E232) |

## Characters, skills, movement

| rule | state | where, and what proves it |
|---|---|---|
| R29, R30, R31 what is in a map before anyone arrives | blocked | live initialization captures contain agent-creation observations (`docs/port/12-research-and-control-panel.md`); the map NPC population and its spawn rows are not implemented |
| R34 the compass range gates spawns and ticks | blocked | needs agents; the range is a setting (`World.CompassRange` 10,000) |
| R95 an arrival is seen at once | in | a join tells every player already in the copy in the same call (`RunningCopy::join`, `game/src/Districts/Running.rs`) |
| R96 the others see the walk the walker sees | in | the others are told a walk's start, its stop, a reported position and every waypoint crossed on the way (`RunningCopy::step`; `a_step_walks_every_told_body_and_tells_everyone_the_waypoint_it_crossed`). Not judged by two clients yet |
| R97 the server keeps every position; a player does not transmit its own | against | the server walks every body on its own clock, and it also takes the position a client reports and tells it to the others (`RunningCopy::report_position`, `game/src/Handlers/MovementHandler.rs`) |
| R98 collision by the kind of map | not started | nothing collides: a walk is path-found over the terrain alone, and no body is in the way of another |
| R99 a walk speed and a run speed, modified by skills or buffs | partial | every body moves at one speed; nothing walks, and nothing modifies a speed (`game/Skills/` is a stub) |
| R100 a click on unwalkable terrain does nothing | in | a click with no path is not answered and moves nothing (`RunningCopy::walk_to`) |
| R101 a player who leaves vanishes for the others | in | a leave tells every other player in the copy, whatever ended the connection (`RunningCopy::leave`) |
| R102 nothing farther than 10,000 units is visible | not started | every player in a copy is told of every other, at any distance; the range is a setting (`World.CompassRange`, R34's row) |
| R103 the others see keyboard movement as it happens | partial | a position a client reports is told to the others (`RunningCopy::report_position`); a strafe or a turn has no message of its own here, and whether the sources carry one has not been read |
| R104 walking is a keybind; no encumbrance | not started | every body runs (R99's row) |
| R105 a body that comes within range just appears | not started | needs R102: nothing is hidden by distance, so nothing appears by it |
| R43 aggro is a bubble | not started | needs agents |
| R44 death and the death penalty | not started | `game/Combat/` is a stub |
| R46 pre-Searing level convention | not started | no levelling beyond the row's `level` 1 |
| R48 level 20 and experience | not started | `characters.level`/`experience` columns exist; nothing changes them |
| R50 skills: quests, trainers, capture | not started | `game/Skills/` is a stub |
| R51 attribute points from level-ups | not started | |
| R55 a quest affects only the log | not started | `game/Quests/` is a stub |
| R45 gold is per character; the bank holds gold and materials | data | `characters.gold` is written 0 at creation and drawn into the load's `0x0141` from the row (`a_travel_record_decides_the_map_and_the_district`, gold 1234); nothing changes it yet, and no bank rows exist |
| R49 Xunlai storage is per account | not started | |

## Items and commerce

| rule | state | where, and what proves it |
|---|---|---|
| R45 items a character holds are the character's | in | `item_instance` rows written at the confirm, drawn by the load (`a_creation_confirm_writes_a_character_row`) |
| moving, wearing and dropping an item | in for move, equip and drop; destroying not started | `0x8072`/`0x8030` move the row and answer with the change (`a_travel_record_decides_the_map_and_the_district`); a drop (`0x802C`) lowers or removes the stack and sends nothing, as ASURA does, and is refused in an outpost (R114); destroying (`0x8069`) has no handler here or in ASURA; the slot a kind is worn in is content (`config/flavors/Vanilla/World/creation/worn_slots.json`, E234), not a compiled table |
| R114 no drop in an outpost | in | a drop (`0x802C`) in an outpost leaves the stack as it is and sends nothing (`World::drop_item`, `game/src/Items/Rules.rs`; `a_drop_in_an_outpost_is_refused`) |
| R115, R116 a dropped item lies on the ground with no owner; the party sees it and anyone picks it up | not started | a dropped item is gone: nothing is spawned, nobody is told and nothing is picked up |
| R117, R118 a change of equipment is seen by everyone, and is allowed anywhere | partial | an equip changes the row and answers the player who made it, in any map (`World::equip_item`); the others in the copy are not told (`game/src/Handlers/ItemHandler.rs` tells no one else) |
| R119 a stack is split with Shift | not started | a move takes the whole stack |
| R120 a pick-up with a full inventory is refused with a message | not started | nothing is picked up |
| R121 the others see a player's show or hide setting | partial | the setting is kept and answered to the player who changed it (`World::change_display_mode`); the others are not told |
| R122 destroying asks for confirmation | not started | destroying (`0x8069`) has no handler; the confirmation is the client's |
| item definitions are world data | in | the world pack's creation files (`config/flavors/Vanilla/World/creation/*.json`), held in memory (`Creation::Tables`, `worldserver/src/main.rs:546-549`); nothing is seeded, and `item_template` is empty by design (`0013-content-is-the-pack.sql`) |
| R54 merchant NPCs hold a fixed list | not started | `game/Trader/` is a stub |

## Missions, quests, chat, guilds, titles

| rule | state | where, and what proves it |
|---|---|---|
| R52 missions are instances with success/failure | not started | |
| R56 a mission outpost presents the Enter Mission button | data | `World.MissionButton` setting; the button is the client's |
| R55 quests | not started | |
| R106, R107 a whisper reaches its player anywhere, and cannot be sent to one who is offline | not started | the whisper channel (`"`) is read and ignored (`game/src/Handlers/ChatHandler.rs`) |
| R108 Team chat works alone, with a notice that no one hears | partial | the notice is sent as retail sends it: `#1915` on channel 13 after a Team line in an outpost (`channels-outpost.jsonl` seq 1139-1140; `game/src/Chat/Rules.rs`, `notice_after`). The line itself is still told to everyone in the copy: there are no parties (`game/src/Parties/` is not ported) |
| R109 Trade chat only in outposts, per instance | partial | retail contradicts the rule for the speaker: a Trade line in an explorable is echoed on channel 12 and followed by the notice `#1916` (`trade-explorable.jsonl` seq 46-50), and this tree now does the same. Whether others outside an outpost receive it is not recorded; they are told it as an All line is |
| R110 All chat is heard by the whole instance | in | a line is told to every player in the speaker's copy (`RunningCopy::broadcast`) |
| R111 an unknown slash command gets nothing | in | no chat line is sent, but retail is not silent: it answers `0x0106 [4]` (`commands-and-emote.jsonl` seq 327), and so does this tree. GWPS's "Unknown command" line (`GmChat.c:130-140`) is left out. `/tp` with no map name still answers that line (`game/src/Handlers/TravelHandler.rs`) |
| R112 an emote is seen in range and writes a chat line | partial | `/dance` and `/bow` write their line on channel 6 and play their animation on the player, held by property 8 until a move or, for the bow, 1000 ms (`commands-and-emote.jsonl` seq 804-807, 1336, 1482-1485, 1545; `config/flavors/Vanilla/World/chat.json`). Other emotes need their line's string id recorded; who else sees an emote is not recorded and nobody else is told |
| R113 five messages in close succession throttle to one every 30 seconds | partial | retail refuses the 4th quick All line, not the 6th, with `#1902` on channel 13 and no echo, and lifted the block within 8.5 s, not 30 (`throttle.jsonl` seq 35-360). This tree counts All lines by `chat.json` (3 lines, a window of 8484 ms, which the recording bounds and does not fix) and sends the recorded refusal |
| the chat and social wire | the channel rule and the commands in; guilds, friends and alliance not started | `game/Chat/` holds the reference's three commands and `/maps`' table, and the connection answers `0x8064` with the measured pair (`0x005D`, `0x0061`, `docs/decisions/0012-chat-text-is-sent.md`; the handler is ported from `ASURA/crates/asura-world/src/chat.rs`), and `worldserver/tests/end_to_end.rs` speaks a line and types the commands against the program; `game/Guilds/` is a stub |
| guilds, friends, alliance | not started | `game/Guilds/` is a stub |
| R123 a delete is confirmed, mostly by the client | in | the login connection deletes the character the client names (`0x8007`, `authserver/src/Server/session.rs`); the confirmation is the client's |
| R124 a deleted name is held one week for its owner | in | a removal writes the name and its account into `character_name_hold` (`data/sql/base/db_characters/0009-character-name-hold.sql`), and a creation answers a held name as a taken one to any other account for `World.DeletedNameHoldDays` (7) days (`World::create_character`, `DatabaseCharacters::name_held_from`; `a_character_is_removed_with_its_own_records`) |
| R126 logging out to character select needs no new login | not checked | not read against this rule when the row was written |
| R127 a change of character is a clean logout and arrives in an outpost | partial | needs parties; a clean logout and a dropped socket are not told apart (R42's row) |
| R128, R129 one title displayed, seen by everyone | in | one displayed title is kept for a character and told to the others in its copy (`RunningCopy::set_displayed_rank`) |
| R130 six slots for a new account, up to 32 | in | `account.character_slots` defaults to 6 and is checked 2 to 32 (`data/sql/base/db_auth/account_character_slots.sql`), and the login tells the client the count |
| titles and character slots | partial - the test display sends 33 captured rank-zero rows and 12 captured earned states. Metrics report zero. Character slots have not started | `titles.json` lists the vanilla IDs and custom definitions. `vanilla-title-wire.json` holds captured metadata for the stock packets. The patched client fetches the custom text from Kryta. [Title research](19-title-research.md) |

## Every number

| rule | state | where, and what proves it |
|---|---|---|
| R53 every number and threshold stays configurable, with the game's value as the default | partial | `game/World/WorldConfig.rs` reads the implemented world settings from `worldserver.json`; this does not establish coverage for every future mechanic |
