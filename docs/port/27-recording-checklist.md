# The recordings the ledger is waiting for: a checklist

## What this is for

On 2026-11-29 the owner described how the game behaves (`docs/game-rules.md`, R95-R130). For many
of those rules this server has to send the client something - "this player changed its sword", "an
item is lying here", "you are talking too fast" - and nobody knows what the real server sends for
it. A recording of the real game doing that one thing shows it.

So each test below is: **start a recording, do one small thing in the real game, stop the
recording.** The file that comes out is what the server is then built from.

There are 31 tests. Tests 1 to 15 and 22 to 31 need one account. Tests 16 to 21 need two accounts
logged in at the same time on two clients.

## Words used below

| word | meaning |
|---|---|
| **outpost** | a town, where other players are visible and nothing can attack: Ascalon City, for example |
| **explorable** | the area outside a town's gate, with monsters: Lakeside County, outside Ascalon City, for example |
| **the watcher** | in a two-account test, the account whose client is being recorded. It stands still and looks at the other one |
| **the actor** | in a two-account test, the other account. It does the steps |
| **a stack** | several of the same item in one inventory slot, shown with a number on it |

## How to make one recording

Every test is made the same way.

1. Log the **retail client** into the **live game** (not this server) and go where the test says.
2. Open an elevated shell in the repository folder and start the recording with the command the
   test gives. It looks like this:

   ```text
   python tools/client/sniff-capture.py --dir both --seconds 0 --out recordings/client/feature/chat/channels-outpost.jsonl
   ```

   Only the last part, the file name, changes from test to test.
3. Wait five seconds doing nothing.
4. Do the test's steps **in the order written**, and **wait about five seconds after each step**
   doing nothing. The pauses matter: the tool hides chat text and names, so the gaps are how each
   step is found in the file afterwards.
5. Press Ctrl+C in the shell to stop the recording.

Rules for every test:

- Do not move, chat or click anything the steps do not ask for.
- Do not add `--raw` to the command. It keeps character names in the file.
- If the game will not let a step be done - a button is grey, a message appears, nothing happens -
  that is an answer too. Write next to the box what the game did, and carry on with the next step.
- With two clients open the tool has to be told which one to record: add `--pid <number>` with the
  process id of the watcher's `Gw.exe` (Task Manager shows it).

## Tests with one account

### Chat

How to speak on a channel: press Enter, then type the channel's mark before the text. `!` is All,
`$` is Trade, `#` is Team, `"` starts a whisper.

- [x] **Test 1 - talking on three channels in a town.**
  Shows what the server sends back for each channel, and what it says to a player who uses Team
  chat with nobody in the party (R108, R109, R110).
  Where: any outpost, alone - not in a party with anyone.
  File: `recordings/client/feature/chat/channels-outpost.jsonl`
  1. Say `hello` on All.
  2. Say `hello` on Trade.
  3. Say `hello` on Team.

- [x] **Test 2 - whispering.**
  Shows how a private message is sent, and what the game answers when the other player is offline
  or does not exist (R106, R107).
  Where: any outpost. Needed: the name of one character that is online right now in a different
  town (a second account, or a friend), and the name of one character that exists and is offline.
  File: `recordings/client/feature/chat/whisper.jsonl`
  1. Whisper `hello` to the character that is online.
  2. Whisper `hello` to the character that is offline.
  3. Whisper `hello` to a made-up name that nobody has.

- [x] **Test 3 - a wrong command, and emotes.**
  Shows whether the game answers a command it does not know, and what an emote sends (R111, R112).
  Where: any outpost.
  File: `recordings/client/feature/chat/commands-and-emote.jsonl`
  1. Type `/nonsense` and press Enter.
  2. Type `/dance` and press Enter. Let the character dance five seconds, then take one step so it
     stops.
  3. Type `/bow` and press Enter.

- [x] **Test 4 - talking too fast.**
  Shows what the game does when a player floods the chat, and when it lets the player talk again
  (R113).
  Where: any outpost.
  File: `recordings/client/feature/chat/throttle.jsonl`
  1. Say six short lines on All, one straight after the other, as fast as possible. No pause
     between these six.
  2. Wait five seconds, then say one more line.
  3. Wait thirty-five seconds, then say one more line.

- [x] **Test 5 - Trade chat outside a town.**
  Shows whether Trade chat exists outside an outpost (R109).
  Where: any explorable.
  File: `recordings/client/feature/chat/trade-explorable.jsonl`
  1. Try to say `hello` on Trade. If the game will not let you pick that channel, note it.
  2. Say `hello` on All.

### Items in a town

"Items in a town" means: standing in an outpost with the inventory window open, moving the things
the character carries. Nothing here needs another player.

- [x] **Test 6 - moving, splitting and joining items.**
  Shows what the game sends when an item changes slot, when a stack is split in two, and when two
  stacks are joined (R119).
  Where: any outpost. Needed in the bags: one stack of at least four of something, a second,
  separate stack of the same thing, two different single items, and two empty slots.
  File: `recordings/client/feature/items/move-split-merge.jsonl`
  1. Drag a single item to an empty slot.
  2. Hold Shift and drag the stack of four to an empty slot; choose 2 when asked how many.
  3. Drag one stack onto the other stack of the same thing, so they join.
  4. Drag a single item onto a slot that already holds a different item.

- [x] **Test 7 - trying to drop, and destroying.**
  Shows what the game does when a player tries to drop an item in a town, and what destroying an
  item sends (R114, R122).
  Where: any outpost. Needed: one item you do not mind losing.
  File: `recordings/client/feature/items/drop-and-destroy-outpost.jsonl`
  1. Try to drop an item on the ground, the way it is done outside a town. Note what the game does.
  2. Use the destroy button on an item, and when the game asks to confirm, cancel.
  3. Use the destroy button on the same item again, and confirm.

- [x] **Test 8 - changing what the character wears, in a town.**
  Shows what the game sends when a weapon or an armour piece is changed (R117, R118).
  Where: any outpost. Needed in the bags: a second weapon, and a second armour piece for one body
  part (a second pair of gloves, for example).
  File: `recordings/client/feature/items/equip-swap.jsonl`
  1. Put on the second weapon in place of the first.
  2. Put on the second armour piece in place of the first.
  3. Take that armour piece off, into the bag, leaving the body part bare.
  4. Put it back on.

### Items outside a town

- [x] **Test 9 - dropping an item and picking it up.**
  Shows how an item lying on the ground is sent to the client, and what picking it up sends
  (R115, R116).
  Where: any explorable, somewhere no monster will interrupt. Needed: one single item, and one
  stack of at least four.
  File: `recordings/client/feature/items/ground-explorable.jsonl`
  1. Drop the single item on the ground.
  2. Walk a few steps away, then walk back.
  3. Pick the item up.
  4. Drop two off the stack of four.
  5. Pick those two up.

- [x] **Test 10 - picking up with no room.**
  Shows what the game says when the bags are full (R120).
  Where: any explorable. Needed: bags with every slot full.
  File: `recordings/client/feature/items/pickup-full-inventory.jsonl`
  1. Drop one item on the ground. The bags now have one empty slot.
  2. Fill that empty slot: take off a piece of armour or the weapon so that it goes into the bag.
  3. Try to pick up the item on the ground.

- [x] **Test 11 - changing what the character wears, outside a town.**
  Shows whether anything is different from test 8 when it is done in an explorable (R118).
  Where: any explorable. Needed: the same second weapon and second armour piece as test 8.
  File: `recordings/client/feature/items/equip-swap-explorable.jsonl`
  1. Put on the second weapon in place of the first.
  2. Put on the second armour piece in place of the first.

### Movement

- [x] **Test 12 - walking instead of running.**
  Shows what the walk keybind sends and how the server changes the character's speed
  (R99, R104).
  Where: any outpost, with a clear straight path.
  File: `recordings/client/feature/movement/walk-toggle.jsonl`
  1. Hold the forward key for three seconds, then let go.
  2. Press the key that switches to walking.
  3. Hold the forward key for three seconds, then let go.
  4. Press the walk key again to go back to running.
  5. Hold the forward key for three seconds, then let go.

- [x] **Test 13 - clicking somewhere the character cannot go.**
  Shows what the game does with a click on unreachable ground (R100).
  Where: any outpost.
  File: `recordings/client/feature/movement/click-unwalkable.jsonl`
  1. Click on open ground a short way off, and wait until the character has stopped there.
  2. Click on something that cannot be walked on: a roof, a wall, or water.

- [x] **Test 14 - strafing, backing up and turning.**
  Shows what the client sends for each kind of keyboard movement (R97, R103).
  Where: any outpost, with room around the character.
  File: `recordings/client/feature/movement/strafe-and-turn.jsonl`
  1. Strafe left for two seconds, then let go.
  2. Strafe right for two seconds, then let go.
  3. Walk backwards for two seconds, then let go.
  4. Turn a full circle on the spot with the turn key.

### Logging out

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

## The Isle of the Nameless

These tests are for the first map with NPCs (`docs/port/33-isle-of-the-nameless.md`). Each is made in
the PvE Isle of the Nameless: travel to the Great Temple of Balthazar, walk north over the bridge and
through the portal. Go alone, with no heroes or henchmen. Each test starts **after** the isle has
loaded and the character is standing still, unless it says otherwise.

- [x] **Test 22 - arriving on the isle and walking past everyone.**
  Shows every NPC, creature and gadget the server creates, in its order, and where each stands.
  **Start the recording in the Great Temple, before walking through the portal.**
  File: `recordings/client/feature/isle/arrive-and-tour.jsonl`
  1. Walk through the portal onto the isle.
  2. Walk slowly once around the whole isle, passing close to every NPC, target, torch and gadget.
     Attack nothing and talk to nobody.

- [x] **Test 23 - killing a practice target and watching it come back.**
  Shows an attack, the damage numbers, the target's Health, its death and its return after 30 seconds.
  File: `recordings/client/feature/isle/practice-target.jsonl`
  1. Target a Practice Target and attack it with your weapon until it dies.
  2. Stand still and wait 40 seconds.

- [x] **Test 24 - one hit on each armour suit.**
  Shows the damage the same weapon does against 60, 80 and 100 armour.
  File: `recordings/client/feature/isle/armour-suits.jsonl`
  1. Attack the Suit of 60 Armor five times, then stop.
  2. Do the same to the Suit of 80 Armor.
  3. Do the same to the Suit of 100 Armor.

- [x] **Test 25 - the students, one condition at a time.**
  Shows who puts a condition on you, how often, how far the circle reaches, and how the condition ends.
  File: `recordings/client/feature/isle/students.jsonl`
  For each of the ten Students of a condition, in turn:
  1. Walk slowly toward the circle around the student and stop as soon as the condition appears.
  2. Stand there 10 seconds.
  3. Walk away and wait until the condition is gone from your effects bar.

- [x] **Test 26 - the three torches.**
  Shows the gadgets' effects and how often they are put on again.
  File: `recordings/client/feature/isle/torches.jsonl`
  For each torch, in turn:
  1. Stand next to it for 10 seconds.
  2. Walk away and wait until its effect is gone.

- [x] **Test 27 - the Master of Damage.**
  Shows a body that does not fight back, its damage report, and what /bow does.
  File: `recordings/client/feature/isle/master-of-damage.jsonl`
  1. Talk to the Master of Damage and start his test.
  2. Attack him for 15 seconds.
  3. Type `/bow`.

- [x] **Test 28 - talking to a master and choosing every answer.**
  Shows a dialogue, what each choice sends, and what the master answers.
  File: `recordings/client/feature/isle/master-of-combat-dialogue.jsonl`
  1. Talk to the Master of Combat.
  2. Choose the first answer and read the reply to its end.
  3. Talk to him again and choose the next answer. Repeat until every answer has been chosen once.

- [x] **Test 29 - being hexed, and dying.**
  Shows an NPC using skills on you, a hex on the player, the player's death and its return at a shrine.
  File: `recordings/client/feature/isle/master-of-hexes-death.jsonl`
  1. Attack the Master of Hexes and keep attacking until you die. Use no skills.
  2. Wait until the game brings you back, then stand still 10 seconds.

- [x] **Test 30 - the Master of Items' gadgets.**
  Shows what interacting with a gadget sends and what the server answers.
  File: `recordings/client/feature/isle/gadgets.jsonl`
  1. Pull the lever once. Wait. Pull it again.
  2. Load the trebuchet once. Wait. Fire it.
  3. Pick up the flag. Walk ten steps. Drop it.
  4. Capture the obelisk with the flag, then wait 40 seconds next to it.

- [x] **Test 31 - one skill of your own on a target.**
  Shows your own skill being used, its energy and recharge, and its effect on an NPC.
  File: `recordings/client/feature/isle/own-skill.jsonl`
  Put one hex or one condition skill on your bar first, in the town.
  1. Use it on a Practice Target.
  2. Wait until it has recharged and its effect has ended on the target.

## What each test makes possible

| tests | what can be built, or checked, once the files exist |
|---|---|
| 1 to 5, 19 | whisper, the Team-chat notice, emotes, the chat throttle. Also checks two changes already made: Trade chat only in towns, and no answer to an unknown command |
| 6, 7 | splitting and joining stacks, destroying an item. Also checks the change already made: a drop in a town is refused |
| 8, 11, 16 | telling the other players when someone changes equipment or hides a helmet or cape |
| 9, 10, 21 | items on the ground, picking up, the full-bags refusal |
| 12, 13, 14, 17 | walk speed and its keybind, what a moving client sends, what the others are told of it |
| 18 | the distance at which a player appears and vanishes |
| 15, 20 | logging out to the character list, and how arrivals and departures are told to the others |
| 22 | the Isle of the Nameless with its NPCs and gadgets standing: what is created, in what order, where |
| 23, 24, 27, 31 | an attack and its damage, an NPC's Health, death and return, a skill used on an NPC |
| 25, 26, 29 | conditions and hexes on the player, who puts them there, and the player's death and return |
| 28, 30 | dialogue with a master, and the gadgets |

## What came back (2026-12-02)

The owner recorded tests 1 to 14 and 22 to 31 on the live game. What each file holds, step by step
with sequence numbers, is `docs/evidence/recordings-2026-12-02/`; the files are indexed in
`recordings/index.jsonl`.

Every step was done as written (owner, 2026-12-02). Where a file seems to lack a step, the step is
one the client keeps to itself and the server never hears of: talking to the Master of Damage, who is
a foe, is the first attack; leaving a dialogue sends nothing.

Still to record:

- **Test 15** and the two-account **tests 16 to 21**.
- **Test 2 again, once the capture tool keeps the whisper answer.** The tool's sanitiser dropped every
  `0x000E` record whole as a name header, so whether a name was online, offline or unknown cannot be
  read (`chat.md`, test 2). The fault is the tool's, not the recording's.

If time is short, the order that unblocks the most is: 16, then 2 once the tool is fixed.
