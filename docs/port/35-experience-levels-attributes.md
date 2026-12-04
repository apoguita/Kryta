# 35 - Experience, levels and attributes: the research

Research for the next mechanics after health and energy. Nothing here is designed or built: it is what
the sources say, where they agree and disagree, what this tree does today, and what is still missing.
Each piece is to be explained and agreed with the owner, one at a time, before any code
(`docs/port/34-world-simulation.md`, "How the work is done").

The evidence, each file citing its own sources line by line:

| file | what it holds |
|---|---|
| `docs/evidence/experience/wiki.md` | the game's experience rules from the wiki: level costs, XP per foe, every other source of XP, multipliers, after level 20, every Zaishen reward |
| `docs/evidence/experience/levels-and-attributes-wiki.md` | levels and attributes from the wiki: the level table 0-42, points per level, rank costs, runes and headgear, every primary attribute, weapon requirements, the skill progression rule |
| `docs/evidence/experience/azerothcore.md` | how AzerothCore builds experience: formulas, the XP table, `GiveXP`, `KillRewarder`, settings, hooks, messages, the order of a kill |
| `docs/evidence/experience/azerothcore-levels-and-talents.md` | how AzerothCore builds levels, per-level stats and talents (the closest thing it has to attributes) |
| `docs/evidence/experience/wire-and-sources.md` | the experience and level messages on the wire, what each research project does, what the client stores, what the recordings show |
| `docs/evidence/experience/attributes-wire.md` | the attribute messages both ways, each project's handling, the client's attribute records, the recordings |

## 1. Experience

**The numbers** (wiki, `wiki.md` sections 1, 3, 5, 6):

- The next level costs `1400 + 600 * level`: 2,000 at level 1, 13,400 at level 20. Level 20 is reached
  at 140,600 and is the cap (R48). After 20 experience keeps counting and each skill point costs the
  next level's amount - 13,400, 14,000, 14,600 - then 15,000 each from 182,600 on (E13).
- A kill is worth an amount by the foe's level minus the character's: 100 at the same level; 16 more
  per level above, to 280 at +11 or more; 80 at one below, 16 less per level after, 0 at six below.
  Level-0 foes have their own small table. The 280 cap is before multipliers.
- The amount is divided among the party members near the kill, heroes and henchmen included, dead
  members not.
- Multipliers multiply and are capped at 3.5x: a boss 2x, hard mode 1.5x, the XP scrolls 1.5x to 3x,
  Nightfall bounties 2x, Reforged Mode +5% (the wiki's talk-page check: 264 x 2 x 3.5 = 1,848).
- Other sources: quests, missions, Signet of Capture (250 per level), storybooks, Zaishen rewards,
  vanquishes - each tabled in `wiki.md` section 4 and appendix A. Every 75 XP gained removes 1% of
  death penalty (E12).

**On the wire** (`wire-and-sources.md` section 1, checked against
`recordings/client/feature/vitals/retail-map-change.jsonl` seq 834):

- `0x00E9`, the progress record, at every load: fifteen dwords - 0 experience, 1-6 faction points, 7-8
  hero skill points, 9 level, 10 morale, 11-12 Balthazar, 13-14 skill points (current, total). Retail's
  level-13 character: experience 68,113, level 13, morale 100, skill points 12/12.
- `0x00EE` `[field, delta]` adds to one field. A kill is `[0, xp]`; a kill worth 0 sends nothing.
- A kill's order (Rurik, measured on retail): the 75-XP death-penalty tick when one is crossed
  (`0x009C` and `[10, d]`), then `[0, xp]`, then the foe's death flags `0x0026`.
- A level-up: `[0, xp]`, `[14, n]`, `[13, n]`, `[9, n]`, `0x0039` total attribute points, `0x0038`
  available points, `0x009F` property 37 (the new level), `0x009F` property 42 (the new maximum health).
- Most complete source: Rurik - every message, the order, and a kill formula that matches 49 of 49 retail
  awards (the level-difference table, x1.05 under Reforged, divided by party size).

**AzerothCore's shape** (`azerothcore.md`): the formulas in `Miscellaneous/Formulas`; the XP table
`player_xp_for_level` loaded by `ObjectMgr::LoadPlayerInfo`; `Player::GiveXP` grants, levels up through
`GiveLevel` and writes the fields; `KillRewarder` decides who is rewarded and splits a group's share by
distance (`MaxGroupXPDistance`); the rates and caps are settings (`Rate.XP.*`, `MaxPlayerLevel`); ten
`PlayerScript` hooks let a module change a grant. Its order: the gain message first, each level-up's
message as it happens, then the changed values together at the end of the map's update.

## 2. Levels

**The numbers** (`levels-and-attributes-wiki.md` section 1): levels 1 to 20; a level-up raises maximum
health (the per-level table is there, with the 480 at level 20 health-rules.json already holds), gives
attribute points and a skill point. Foes run to level 30 and beyond; the full level table 0-42 and the
hard-mode NPC level tables are in the file.

**On the wire:** the level is field 9 of `0x00E9` at the load and property 37 of `0x009F` for the
agent; a level-up is the burst above. Property 36 is the public level this tree already sends.

**AzerothCore's shape** (`azerothcore-levels-and-talents.md`): `Unit::SetLevel`, `Player::GiveLevel`
(sets the new base values from the per-level tables, then the talent points, then recomputes stats),
`player_class_stats` and `player_race_stats` loaded at start-up, the level on the `characters` row, the
`character level` and `levelup` commands in `cs_character`.

## 3. Attributes

**The numbers** (`levels-and-attributes-wiki.md` sections 2-6):

- Points: 5 per level from 2 to 10, 10 per level from 11 to 15, 15 per level from 16 to 20 - 170 at
  level 20. Two quests per campaign give 15 each, for 200, only to characters of that campaign.
- A rank costs `[1, 2, 3, 4, 5, 6, 7, 9, 11, 13, 16, 20]` for ranks 1 to 12 - 97 for rank 12, the most
  points can buy. Runes add 1, 2 or 3 (major and superior cost 35 and 75 maximum health), headgear 1;
  the absolute cap is 20. Rurik's cost curve is the same.
- Points move freely in towns and outposts; outside them unused points can be spent but no rank lowered,
  and not at all in PvP matches (since 2013).
- Each profession's attributes, its primary attribute and what that does by rank, weapon requirements,
  and the skill progression rule (value at rank r = v0 + r * (v15 - v0) / 15, rounded) are in the file.

**On the wire** (`attributes-wire.md`):

- Client to server: `0x800F` raise, `0x800E` lower `[agent, sequence, attribute]` - the client has
  already shown the change; `0x8010` load a template; `0x8041` change secondary profession.
- Server to client: `0x0036` `[agent, sequence]` acknowledges; `0x0037` `[agent, available, lifetime
  total]` at the load; `0x0038` available; `0x0039` total; `0x003A` the attribute list at the load -
  ids, then base ranks, then effective ranks, only attributes above 0; `0x003B` `[agent, attribute,
  base, effective]` for one.
- A spend is answered with `0x0036`, `0x0038`, `0x003B` in one frame, refused or not (Rurik, 14 of 14
  retail spends). Most complete source: Rurik.

**AzerothCore's shape** (`azerothcore-levels-and-talents.md`): talents - points per level
(`CalculateTalentsPoints`), `Player::LearnTalent` from the client's ask with its checks in order,
`resetTalents` and its cost, `SendTalentsInfoData`, the `character_talent` table, the hooks around them.

## 4. What this tree does today

- `0x00E9` sends level and morale; experience and skill points are 0 (`game/src/Agents/Player.rs:123-127`).
  The character's level is stated, nothing changes it.
- `0x0037` is a fixed 50 / 50 (`Player.rs:156`), `0x003A` 42 zeros, `0x00B7` secondary 0.
- No message for a gain, a level-up or a spend; no handler for the four client messages; nothing stores
  experience, attributes or skill points beyond the level.
- **The audit is wrong here:** `docs/port/09-parity-audit.md` marks `0x0037` and `0x003A` ported. It is
  corrected in the commit that touches them.

## 5. Where the sources disagree

- **The spend reply:** Rurik's triple against Preforged's bulk `0x003A` / `0x0038` / `0x0039` with no
  acknowledgement. Only Rurik cites retail.
- **What `0x003A` lists:** above 0 in base or effective (retail recordings) against base only (Rurik)
  against every attribute of the professions (Preforged).
- **`0x0037`'s second byte:** lifetime total (retail recordings, Rurik, Preforged) against "used" (this
  tree's builder, from ASURA and OpenTyria).
- **Where a spend is allowed:** the wiki's town rule; Preforged by instance type; Rurik none. Retail's
  own refusal is unrecorded.
- **The wiki against itself:** hard-mode mission rewards "doubled" against its own table; the bounty
  bonus in normal mode only or not; a 300% against a 350% cap; Signet of Capture counting the current
  level or one less.

## 6. Open points

What no source settles, each with the recording that would (`docs/port/27-recording-checklist.md`,
"Experience, levels and attributes"):

- a kill award and a level-up from kills, on our own recordings (Rurik's captures are not here);
- the party split: who counts, how far "near" is, how a split rounds;
- the level-20 skill point, and what fields 7-8 (hero skill points) are;
- several levels in one award;
- the boss and hard-mode multipliers on the wire;
- death-penalty recovery by experience;
- a spend, a fast spend, a refused spend, a spend outside a town;
- a template load and a secondary change;
- runes and headgear; an attribute quest's +15; a hero's spend;
- another player's level-up and spend, seen from outside;
- whether a pet's or minion's kill credits its owner (wiki silent);
- whether `[0, xp]` alone makes the client draw the floating +XP number - a test from this tree, not a
  recording.

## 7. What is to be decided with the owner, one at a time

Not proposals: the questions the research raises, in the order the subjects depend on each other.

1. Experience on the body and the character row: what is stored, and the load's `0x00E9` filled from it.
2. The amounts as the flavor's: the level costs, the per-foe table, the multipliers, the cap - and
   which of them are rules (`docs/decisions/0020-mechanic-rules-are-the-flavors.md`); where each file
   goes is decided first.
3. Granting experience and levelling up, AzerothCore's `GiveXP` / `GiveLevel`, and the burst the client
   is told. A command to grant it (AzerothCore's `cs_character` `level` / `levelup`) before any kill
   exists, since there are no foes yet.
4. Attributes: the character's ranks and points stored, the load's `0x0037` / `0x003A` from them, then
   the spend conversation.
5. Kill experience and the party split wait for foes and parties.
