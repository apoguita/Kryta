# 36 - How a character gets skills and puts them on its bar: the research

Research for the skill bar and the skills window. Nothing here is designed or built. What a skill is and
what a cast sends are `docs/port/28-skill-system.md`; the skill points a character earns are
`docs/port/35-experience-levels-attributes.md`. This page is what comes between them: how a skill
becomes a character's, how the client is told, and how the bar is changed. Each piece is explained and
agreed with the owner, one at a time, before any code.

The evidence, each file citing its own sources line by line:

| file | what it holds |
|---|---|
| `docs/evidence/skill-assignment/wiki.md` | the game's rules from the wiki: acquiring skills, costs, unlocked against learned, the skills window, the bar's rules, secondary professions; appendix A every trainer's list, appendix B every skill quest |
| `docs/evidence/skill-assignment/wire.md` | the messages both ways, what each research project does, what the client stores, what the recordings show |
| `docs/evidence/skill-assignment/azerothcore.md` | AzerothCore's spell book, trainers and action bar: classes, tables, handlers, hooks, messages, order |

## 1. The rules (`wiki.md`)

**The bar:**

- Eight slots; at most one elite.
- A skill must be of the character's primary or secondary profession, or one of the two common skills
  (Resurrection Signet, Signet of Capture), and its campaign must be on the account.
- At most three PvE-only skills (since 23 August 2007); Kurzick and Luxon skills are not mixed.
- Signet of Capture is the only skill allowed more than once, up to three copies. Several elites can
  end up on a bar (captures, an elite tome, copying skills); on zoning only the right-most is kept.
- Skills change only in a town or outpost; their order can change anywhere.
- Heroes use only skills unlocked on the account, never PvE-only skills.
- Some states replace the whole bar: the Junundu, the Norn blessings, environment effects.

**Getting skills:**

- A new roleplaying character starts with none and gets them from its tutorial and starting quests
  (each campaign's starting set is tabled), from skill quests (free), and from trainers.
- A trainer charges 1 skill point and gold by how many skills the character has bought, not by level:
  50, 60, 70 ... 900 gold for skills 1 to 20, then 1,000 each (6,450 for the first twenty). Reforged
  Mode halves it.
- Signet of Capture takes an elite from a dead boss of the character's profession (250 experience per
  level for an elite). Tomes give only skills already unlocked on the account, in a town or outpost,
  never PvE-only. PvE-only skills come from title and faction NPCs (an allegiance skill: 3,000 faction,
  rank 1, level 20).
- A new secondary profession: 500 gold, or a Prophecies quest.

**Unlocked against learned:** a skill unlocked is the account's - PvP characters, heroes, tomes and the
trainers' offers use those; a skill learned is one character's. The wiki names four states. Unlocking
with Balthazar faction: 1,000 a skill, 3,000 an elite.

## 2. On the wire (`wire.md`, checked against `recordings/client/feature/vitals/retail-map-change.jsonl`)

**At a load** (retail's order: `0x0037`, `0x00B7`, `0x00B6`, `0x00DA`, the vitals pair, morale, ...,
`0x00DB`, `0x00DD`):

- `0x001D` the account's unlocks, a bitmap by skill id (`u16 n`, `n` words), trimmed after its last set
  word; sent once a session, not every load.
- `0x00DB` the character's learned skills, the same shape (seq 833).
- `0x00DA` the bar: the agent, eight skill ids, eight words of a second array, and a byte. The capture
  writes a count of 8 before each array. Retail's player bar, agent 31 (seq 826): 396, 394, 431, 1, 446,
  436, 411, 2, with the second array all zeros; a second, one-skill bar (511) for another body, agent 32
  (seq 893). What the second array means is not settled.
- `0x00DD` `[skill, count]` copies, e.g. Signet of Capture's.

**Changing the bar**, client to server - none handled by this tree:

- `0x805C` set one slot `[agent, slot, skill, copy]` (skill 0 clears it);
- `0x805D` load the whole bar `[agent, n <= 8, skills]`;
- `0x805E` swap two slots, named by skill and copy; `0x805F` move a bar skill into an empty slot;
- `0x8019` a hero's slot on or off; `0x8041` the secondary profession; `0x806D` a tome.

Retail answers an edit with the changed slots, `0x00D9` `[agent, slot, skill, copy]` - one for a set,
two for a swap - and `0x0065` for a hero (Rurik's recordings). Not the whole bar.

**Buying and unlocking:** a trainer purchase and a Balthazar unlock go through the dialog message
`0x803B` with `0x0A000000 | skill` and `0x10000000 | skill`. A skill gained is `0x00DC` (learned, the
new-skill notice), `0x00D9` (into an empty slot), `0x001C` (an account unlock). The trainer's list is
`0x00E0` / `0x00E1`.

**Most complete sources:** Rurik for the replies, checked against retail; Preforged for the checks -
learned, copies, profession, campaign, one elite, three PvE-only, outpost only.

## 3. AzerothCore's shape (`azerothcore.md`)

- The spell book: `PlayerSpell` / `PlayerSpellMap` on `Player`, `addSpell`, `learnSpell`,
  `removeSpell`, `HasSpell`; the `character_spell` table; the whole book sent at login
  (`SMSG_INITIAL_SPELLS`), one spell when learned (`SMSG_LEARNED_SPELL`).
- Trainers: the `Trainer` class (`Entities/Creature/Trainer`) with its spells, states and refusal
  reasons; the `trainer`, `trainer_spell` and `creature_default_trainer` tables loaded by `ObjectMgr`;
  the list and the purchase in `Handlers/NPCHandler.cpp`, checked in order, answered on success and on
  failure. The price is the table's, changed only through a hook.
- The action bar: `ActionButton` / `ActionButtonList` on `Player`, `addActionButton` with
  `IsActionButtonDataValid`, the `character_action` table, sent at login (`SMSG_ACTION_BUTTONS`). The
  client's change is stored and not answered.
- Hooks: `CanLearnSpell`, `LearnSpell`, `ForgotSpell`, the trainer's list and state, `AfterTrainSpell`.
- Commands: `.learn`, `.reset spells`.

## 4. What this tree does today

- `0x001D` empty on every load; `0x00DB` empty; `0x00DA` eight zeros, eight zero words and byte 1; no
  `0x00DD`; no hero or pet bars (`game/src/Agents/Player.rs`, `load_block`).
- No handler for the bar's client messages, no trainer, nothing stored: a character has no skills.

## 5. Where the sources disagree

- **The answer to an edit:** retail's per-slot `0x00D9` (Rurik) against a whole `0x00DA` after every
  edit (Preforged, aeratemark).
- **Where edits are allowed:** outposts only (Preforged, aeratemark, the wiki) against no check (Rurik).
  Retail's own refusal is unrecorded.
- **What is checked:** the library of own and account skills (Rurik) against learned, copies,
  profession, campaign, elite and PvE-only (Preforged).
- **The second array of `0x00DA`:** zeros, a copy index, or `0xFFFFFFFF` beside a PvP-substituted skill
  in a guild hall recording.
- **One bitmap or two:** OpenTyria sends one set twice; Rurik, Preforged and the recordings two sets.
- **`0x001D` on every load** (this tree, ASURA) against once a session (retail).

## 6. Open points

Each with its recording (`docs/port/27-recording-checklist.md`, "Skills: the bar and the skills
window"): the player's own edits and their answers; a refused edit; an edit in an explorable; a template
load; a secondary change with its skills on the bar; buying from a trainer; a Balthazar unlock; a tome;
a hero's bar; a skill gained mid-map; the second array; when `0x001D` is sent. From the wiki: the exact
words of the unlock dialog and the trainer's refusals, and what happens to the old secondary's skills.

## 7. What is to be decided with the owner, one at a time

Not proposals: the questions, in the order they depend on each other.

1. The character's learned skills and bar, stored on the character (AzerothCore's `character_spell`,
   `character_action`), and the account's unlocks on the account; the load's `0x00DB`, `0x00DA` and
   `0x001D` filled from them - so the bar a character holds is drawn.
2. Where the starting skills come from (each campaign's starting set) and how a command grants one
   (AzerothCore's `.learn`), before any trainer or quest exists.
3. The bar's edits from the client, their checks and their answers.
4. Trainers: the skills they sell and the price - which are the flavor's amounts and which are rules.
5. Capture, tomes, heroes' bars and secondary changes, each on its own.
