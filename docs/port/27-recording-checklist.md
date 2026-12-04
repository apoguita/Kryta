# The recordings the ledger is waiting for: a checklist

Each test is: **start a recording, do one small thing in the game, stop the recording.** The file
that comes out is what the server is then built from. What the recorded files hold is
`docs/evidence/recordings-2026-12-02/`, and they are indexed in `recordings/index.jsonl`.

## Done

- [x] Test 1 - talking on three channels in a town
- [x] Test 2 - whispering (to record again once the capture tool keeps the whisper answer, `0x000E`)
- [x] Test 3 - a wrong command, and emotes
- [x] Test 4 - talking too fast
- [x] Test 5 - Trade chat outside a town
- [x] Test 6 - moving, splitting and joining items
- [x] Test 7 - trying to drop, and destroying
- [x] Test 8 - changing what the character wears, in a town
- [x] Test 9 - dropping an item and picking it up
- [x] Test 10 - picking up with no room
- [x] Test 11 - changing what the character wears, outside a town
- [x] Test 12 - walking instead of running
- [x] Test 13 - clicking somewhere the character cannot go
- [x] Test 14 - strafing, backing up and turning
- [x] Test 22 - arriving on the isle and walking past everyone
- [x] Test 23 - killing a practice target and watching it come back
- [x] Test 24 - one hit on each armour suit
- [x] Test 25 - the students, one condition at a time
- [x] Test 26 - the three torches
- [x] Test 27 - the Master of Damage
- [x] Test 28 - talking to a master and choosing every answer
- [x] Test 29 - being hexed, and dying
- [x] Test 30 - the Master of Items' gadgets
- [x] Test 31 - one skill of your own on a target
- [x] Test 33 - the live game: the bars across map changes, and energy refilling
- [x] Test 34 - this server: the bars across map changes

## How to make one recording

1. Log the client in and go where the test says. Every open test is on the **live game**, except test 35, which is on **this server**.
2. Open an elevated shell in the repository folder and start the recording with the test's file
   name:

   ```text
   python tools/client/sniff-capture.py --dir both --seconds 0 --out <the test's file>
   ```

3. Wait five seconds doing nothing.
4. Do the test's steps **in the order written**, and **wait about five seconds after each step**
   doing nothing. The pauses are how each step is found in the file afterwards.
5. Press Ctrl+C in the shell to stop the recording.

Rules for every test:

- Do not move, chat or click anything the steps do not ask for.
- Do not add `--raw` to the command. It keeps character names in the file.
- If the game will not let a step be done, that is an answer too. Write next to the box what the
  game did, and carry on with the next step.
- With two clients open the tool has to be told which one to record: add `--pid <number>` with the
  process id of the watcher's `Gw.exe` (Task Manager shows it).

## Words used below

| word | meaning |
|---|---|
| **outpost** | a town, where other players are visible and nothing can attack: Ascalon City, for example |
| **explorable** | the area outside a town's gate, with monsters: Lakeside County, outside Ascalon City, for example |
| **the watcher** | in a two-account test, the account whose client is being recorded. It stands still and looks at the other one |
| **the actor** | in a two-account test, the other account. It does the steps |
| **a stack** | several of the same item in one inventory slot, shown with a number on it |

## Health and energy

- [ ] **Test 37 - the live game: what a working client holds across a map change.** The same tool
  as test 36, on retail. On this server Py4GW's readers find parts of the client's state empty - the
  player is never counted as loaded, even where the bars show - so its readings there mean little
  alone. This run is what they look like when everything works: the party, the player number, the
  agent and its health and energy, before and after a gate. Test 36 is then read against it. It reads
  only. Start it with the character list on screen, in an elevated shell:

  ```text
  py tools/client/vitals-watch.py --out recordings/client/feature/vitals/retail-vitals-map-change.jsonl
  ```

  1. Enter the game with the character, into an outpost with a gate to an explorable. Wait ten seconds.
  2. Walk through the gate into the explorable. Wait ten seconds.
  3. Use a skill that costs energy, and let a monster hit you if one is near. Wait ten seconds.
  4. Walk back into the outpost. Wait ten seconds.
  5. Press Ctrl+C.

- [ ] **Test 36 - this server: what the client holds for health and energy across a map change.**
  Not a packet capture: `tools/client/vitals-watch.py` reads the client's own memory twice a second -
  the player's health and energy, as the client stores them, beside the map it is on - and writes a
  line each time they change. It shows whether the client has the numbers after a map change and only
  fails to draw them, or does not have them at all. **On this server, not the live game.** Rebuild and
  restart the stack first. It reads only; it can run alongside a sniffer capture.
  Start it with the character list on screen, in an elevated shell:

  ```text
  py tools/client/vitals-watch.py --out recordings/client/feature/vitals/kryta-vitals-map-change.jsonl
  ```

  1. Enter the game with the character, into an outpost. Wait ten seconds.
  2. Type `/modify health 50`. Wait ten seconds.
  3. Walk through the gate into the explorable. Wait ten seconds.
  4. Walk back into the outpost. Wait ten seconds.
  5. Press Ctrl+C.

- [ ] **Test 35 - this server: a load where the bars show, then one where they do not.** Test 34
  began after the character was already in the game, so it holds only loads where the bars fail. This
  one holds both, from the same session, so the two can be compared message by message. **On this
  server, not the live game.** Rebuild and restart the stack first. **Start the recording while the
  character list is on screen, before entering the game**, and check that the shell shows records
  arriving when the character enters.
  File: `recordings/client/feature/vitals/kryta-first-and-second-load.jsonl`
  1. Enter the game with the character, into an outpost. Note whether the bars show.
  2. Type `/modify health 50`. Note whether the health bar changes.
  3. Walk through the gate into the explorable. Wait ten seconds. Note whether the bars show.
  4. Type `/modify health 50`. Note whether anything changes.
  5. Walk back into the outpost. Wait ten seconds. Note whether the bars show.

## Logging out

- [ ] **Test 15 - going back to the character list and picking another character.**
  Shows how the game returns to character select without a new login (R126, R127).
  Needed: an account with two characters. **Start the recording at the login screen, before
  logging in.**
  File: `recordings/client/session/logout-to-character-select.jsonl`
  1. Log in and enter the game with the first character.
  2. Log out to the character list (not out of the game).
  3. Enter the game with the second character.

## Tests with two accounts

Both accounts are logged in at once, on two clients, in the **same town and the same district**,
standing next to each other and able to see each other. Only the watcher's client is recorded
(`--pid`, above). The watcher does nothing unless a step says so.

- [ ] **Test 16 - what the watcher is told when the other player changes its look.**
  This is the one thing a single account cannot show: what the server sends to *other* players
  when someone changes equipment or hides a helmet or cape (R117, R121).
  Needed on the actor: a second weapon and a second armour piece in the bags.
  File: `recordings/client/feature/items/equip-seen-by-another.jsonl`
  1. The actor puts on its second weapon.
  2. The actor puts on its second armour piece.
  3. The actor sets its helmet to hidden, then back to shown.
  4. The actor sets its cape to hidden, then back to shown.

- [ ] **Test 17 - what the watcher is told while the other player moves.**
  Shows how another player's movement is sent: a clicked path around a corner, running, and
  strafing (R96, R103).
  File: `recordings/client/feature/movement/walk-seen-by-another.jsonl`
  1. The actor clicks a spot that makes it go around a corner of a building, and waits there.
  2. The actor holds the forward key for three seconds and lets go.
  3. The actor strafes for two seconds and lets go.

- [ ] **Test 18 - how far away the other player stops being visible.**
  The rule says 10,000 units; the recordings so far say the server uses 5,000 (R102, R105). This
  settles it.
  Where: the largest town available, so the actor can get far away.
  File: `recordings/client/feature/movement/range.jsonl`
  1. The actor stands beside the watcher.
  2. The actor runs in a straight line as far as the town allows, and stops.
  3. The actor runs straight back to the watcher.

- [ ] **Test 19 - what the watcher is told when the other player talks.**
  Shows the receiving side of chat, an emote and a whisper (R107, R110, R112).
  File: `recordings/client/feature/chat/seen-by-another.jsonl`
  1. The actor says `hello` on All.
  2. The actor says `hello` on Trade.
  3. The actor types `/dance`.
  4. The actor whispers `hello` to the watcher.

- [ ] **Test 20 - what the watcher is told when the other player arrives and leaves.**
  Shows how a player appearing and disappearing is sent, for a travel and for a logout
  (R95, R101).
  File: `recordings/client/session/arrive-and-leave-seen.jsonl`
  1. The actor travels to another town by the map.
  2. The actor travels back, into the same district as the watcher.
  3. The actor logs out to the character list.
  4. The actor enters the game again, into the same district.

- [ ] **Test 21 - an item dropped by a party member.**
  Shows that an item one player drops is sent to the others in its party, and what picking up
  another player's dropped item sends (R116).
  Where: the two accounts form a party in a town, then walk out into an explorable together.
  File: `recordings/client/feature/items/ground-seen-by-party.jsonl`
  1. The actor drops an item on the ground.
  2. The watcher picks it up.

## Still to record, in the order that unblocks the most

1. Test 37, then test 36, then test 35: health and energy.
2. Test 16.
3. Test 2 again, once the capture tool keeps the whisper answer.
4. Test 15 and tests 17 to 21.
