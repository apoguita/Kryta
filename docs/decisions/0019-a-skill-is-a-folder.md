# 0019 - A skill is a folder holding one file

Status: taken by the session on 2026-12-01, for the owner to confirm or change. The owner asked the
question and left the choice open: "we have not decided on a json format, a single file? a file for
each skill? a forlkder per each skill? both?"

Asked again on 2026-12-01, the owner had not settled it: "i honestly dont know what is the best, we
not only need to suppor tthe current skills but plan for furutre user generated ones, per
proferssion might not be since we can add more professions down the line". That concern is met by
the rule below that the folders above a skill are not read: sorting by profession is a convenience
for the game's own skills, nothing in the server depends on it, and a new profession or a user's
skill needs no change to the layout.

## The question

Skills are configured in JSON (`docs/port/28-skill-system.md`, decision 1), and a user is to make
skills of their own with the same fields (decision 4). Where does a skill's JSON live: one file for
every skill, one file for each, or one folder for each?

## The decision

One folder for each skill, holding one file:

```text
config/flavors/<flavor>/World/skills/
  playable/<profession>/<id>-<name>/skill.json
  other/<profession>/<id>-<name>/skill.json
```

- **`skill.json` is the whole skill.** Its sections are `id`, `name`, `text` (the descriptions),
  `usage` (HeroAI's record: when a body uses it), `effect` (what it does) and `client` (the
  client's own record, all 48 fields). Nothing about a skill is kept anywhere else.
- **The folder's name starts with the skill's id**, then `-`, then its name. The world refuses a
  folder whose id is not its file's, as it refuses a map folder that is not its record's `map_id`.
- **The folders above it are for people and are not read.** A skill is found wherever its folder
  sits. The game's skills are sorted into `playable/` (a skill a player can put on a bar) and
  `other/` (monster skills, PvP versions, item and environment effects), then by profession. A
  user's skill is one more folder, anywhere under `skills/`.
- **An id stated twice stops the world**, so a user's skill cannot silently replace one of the
  game's.

## Why

| choice | what it costs |
|---|---|
| one file for every skill | 3,499 skills in one file of about 15 MB: nobody edits it by hand, two people cannot change two skills without a conflict, and a user's skill cannot be shared as its own thing |
| one file for each skill, in one folder | 3,499 files side by side; and a skill can never own a second file |
| **one folder for each skill** | more folders. A skill is shared by copying its folder, a change to one skill is a change to one file, and a skill of a user's own can later carry what the client needs beside its record - an icon, a text - in the same folder, the way a map made outside the game carries its map files beside `basic.json` |

It is the arrangement the map pack already uses: a tree of folders, one folder for each map, the
record inside it (`docs/decisions/0014-the-world-content-is-a-pack.md`).

"Both" - a folder for each skill and one file inside it - is what this is. A second form, where one
file may also hold many skills, is not taken: two ways to state a skill is two places to look.

## What it is not

The reference has no such tree; it reads spells from the client's `Spell.dbc` and from database
tables (`src/server/game/Spells/SpellMgr.cpp`). This tree's content is JSON files by rule 7
(`AGENTS.md`), so the layout is this tree's own, and this page is its record.

## Where it is

- the reader: `game/src/Skills/Catalog.rs` (`Catalog::load`), called by `World::load_skills` from
  the pack's `skills/` folder at start-up; a file that does not read stops the program
- the record and its checks: `game/src/Skills/Record.rs`
- the import that wrote the game's skills: `tools/skill-seed/` (`kryta-skill-seed`)
- the test that reads the shipped tree: `skills::catalog::tests::the_vanilla_skills_read`
