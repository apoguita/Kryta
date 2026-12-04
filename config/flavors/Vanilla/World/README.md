# Vanilla

The faithful base pack: the client's own vocabulary and the values a faithful world runs on.

```text
Vanilla/
  titles.json         vanilla title IDs and editable custom titles
  vanilla-title-wire.json   captured vanilla title packet records
  character_spawn.json      the map a new character is created in, per campaign
  health-rules.json   the health rules every body runs by: base maximum health by level, the pip
                      and its caps, natural regeneration (docs/decisions/0020; read at start-up)
  energy-rules.json   the energy rules every body runs by: base energy and regeneration, the pip
                      and its caps, overcast recovery (docs/decisions/0020; read at start-up)
  hard-mode-rules.json  what hard mode changes while a party is in it (docs/decisions/0020; read at start-up)
  chat.json           the chat throttle and the emotes a slash command performs (game/src/Chat/Rules.rs)
  items.json          the numbers items run by: where a dropped item lands and how long a pickup
                      holds the character (game/src/Items/Settings.rs)
  effects.json        how a client is shown a lasting effect: each class's and each skill's marks
                      and status bits (game/src/Agents/Effects.rs)
  combat.json         the numbers a player's attack runs by: foes, swing timings, adrenaline, the
                      weapons and the damage arithmetic (game/src/Combat/Rules.rs)
  maps/               one folder per map, by campaign, area, kind and id:
                        <campaign>/<area>/<kind>/<map id>/basic.json    the map's own record
                        <campaign>/<area>/<kind>/<map id>/spawns.json   where a character may stand
                        <campaign>/<area>/<kind>/<map id>/portals.json  arches and arrival points
                        <...>/<map id>/effect_areas.json          places that put an effect on a player
                        <...>/<map id>/resurrection_points.json   where a dead player returns
                        <...>/<map id>/npc_combat.json            its bodies' armour and return in a fight,
                                                                  and the Master of Damage's test
                        <campaign>/<area>/<kind>/<map id>/agents.json   the map's NPCs, gadgets, map
                                                                        objects and ground items, and the
                                                                        ranges a client is told them at
                                                                        (game/src/Maps/Population.rs)
                        <...>/<map id>/dialogues.json             what the map's NPCs say when talked to: pages,
                                                                        buttons and choices (game/src/Maps/Dialogues.rs)
                        <...>/<map id>/gadgets.json   what the map's gadgets do when used: their
                                                      states, uses, bundles, timers, shots and pulses
                                                      (game/src/Maps/Gadgets.rs)
                        unplaced/<map id>/...                           a map with no campaign folder
  skills/             one folder for each skill, holding skill.json (skills/README.md)
  creation/
    inventory.json    the bags and the items a creation screen is given, before a profession is chosen
    equipment.json    what a new character wears, one set per (campaign, profession)
    worn_slots.json   where a worn item sits: the cell inside the equipped bag, and its position in the
                      agent's nine-dword visual list
```

- `maps/` is the world itself: 265 map records, 138 entry lists and 17 doorway files, copied from
  ASURA's pack of the same name. One file differs from ASURA's: map 148's `spawns.json` holds a third
  entry point here. The world reads the tree at start-up (`WorldPack`) and refuses a
  folder whose name is not the `map_id` its record states. A record that states a `map_type` and a
  `map_file_id` is a map this world can host; one that states only an `instance_value` is a destination
  the client can name and this world cannot load (`docs/decisions/0014-the-world-content-is-a-pack.md`).
- `creation/` is one subject: everything the character-creation screen is built from and everything a
  new character leaves with. Its three files are read together at start-up (`InventoryFile`,
  `EquipmentFile` and `EquippedSlotsFile` in `worldserver.json`), and the world logs what it read.
- `inventory.json` and `equipment.json` are imported, not written by hand: `tools/import-creation-inventory.py`
  regenerates them from ASURA's generated equipment table, which came from GWPS's own
  `GetDefaultEquipments`. `worn_slots.json` is written by hand, because its order is a measurement and
  its two numberings must agree with a capture (`docs/game-rules.md` E234).
- `character_spawn.json` is the map each campaign's new character is created in (`docs/game-rules.md`
  E232), copied from ASURA's pack. Only the panel reads it today, for its character creation
  (`tools/manage/src/pages/players.rs`); a null map refuses that creation. The world's own creation
  confirm does not read it.

- `body.json` is every number a body's Health and Energy run by, from the wiki as
  `docs/evidence/mechanics-inventory/body-values.md` quotes it; its `information` block names the page
  for each. Which values a body has, and the order a maximum is worked out in, are the engine's
  (`game/src/Agents/StatSystem.rs`, the reference's `StatSystem.cpp`); the numbers are this file's.

- `effects.json` is how a client is shown each lasting effect, read from the retail recordings of
  2026-12-02 (`docs/evidence/recordings-2026-12-02/isle-conditions-torches-death.md`). What an effect
  changes is its skill's own file; where and for how long the world puts it on a player is a map's
  `effect_areas.json` (map 280: the ten Students and the three torches), and where a dead player
  returns is a map's `resurrection_points.json`. All three are read at start-up (`World::load_life`).
  A skill a player uses has its lasting effect applied only when this file holds a row for it (Putrid
  Bile and Seven Weapon Stance from `docs/evidence/recordings-2026-12-02/isle-attacks-and-skill.md`);
  every other skill's cast runs without its effect, and the log says so.

- `combat.json` is what a player's attack runs by, read from the retail recordings of 2026-12-02
  (`docs/evidence/recordings-2026-12-02/isle-attacks-and-skill.md`) and Rurik's measured damage
  formula; a map's `npc_combat.json` says what its bodies are in a fight (map 280: the suits' armour,
  the practice targets' 30 s return, the masters' two minutes, the Master of Damage's test). Both are
  read at start-up (`World::load_combat`).

Every file carries a `note` and an `information` block saying what a row means and where the numbers
came from, so a reader does not have to open the code to know what they are looking at.

`titles.json` lists vanilla title IDs. Kryta reads their captured rank
references, thresholds, and stock text references from `vanilla-title-wire.json`.
Vanilla records without explicit points use one test point at rank zero.
Records with points and a current threshold replay a captured display state.
The `custom_tracks` list defines custom names, descriptions, metric keys,
short wire names, and thresholds. Hog Jumper uses ID 48 and Embiggener uses ID 49.
The test does not write character progress. The portal publishes only custom
text and its lookup keys, and the official client retrieves it at runtime.
Edit this file and restart Kryta to change the text without rebuilding the client.

To create another custom title, add a row under `custom_tracks`. Use a
unique ID of 48 or higher and two rank IDs that do not appear in
`vanilla-title-wire.json`'s `ranks` array or another custom row. Set `name` and `description`
to the text players should see, `short_name` and `next_short_name` to stock
wire fallbacks of at most four characters, and `metric` to the server metric
key. `points`, `current_minimum`, and `next_minimum` describe the display
test state. Set `selected` to 1 on at most one row for the initial
displayed title. Reload the character after restarting the stack.
Both the auth and world services validate the title files before listening.
If a title record is invalid, its startup error appears in `Auth.log` or
`Server.log`.
