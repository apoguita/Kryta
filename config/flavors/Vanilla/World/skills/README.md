# Skills

One folder for each skill, holding `skill.json`: the whole description of the skill
(`docs/decisions/0019-a-skill-is-a-folder.md`, `docs/port/28-skill-system.md`).

```text
skills/
  playable/<profession>/<id>-<name>/skill.json   a skill a player can put on a bar
  other/<profession>/<id>-<name>/skill.json      monster skills, PvP versions, item and environment effects
```

`categories.json`, beside the two folders, states the questions skills are categorised by and the
answers each question allows. `terms.json` states the terms a skill's `does` section is written in,
by field, each with its definition and its place in the reference's model.

The world reads `categories.json`, `terms.json` and every `skill.json` under this folder at
start-up, and stops if one does not read, a skill names a question or answer `categories.json` does
not have, or a skill names a term `terms.json` does not have. A
folder's name starts with its skill's id; the folders above it are for people and are not read, so a
skill of your own is one more folder, anywhere here, with an id no other skill states.

## The file

| section | what it is | where the game's skills got it |
|---|---|---|
| `id`, `name` | the skill's id and its name | the client's table; Py4GW's name list, then the wiki |
| `text` | the full and the concise description | the Guild Wars Wiki |
| `usage` | when a body uses the skill: HeroAI's record, with HeroAI's own field names - `SkillType`, `TargetAllegiance`, `Nature`, `Conditions`, and its four coordination flags. `null` where HeroAI has no record | HeroAI (Py4GW Reforged) |
| `categories` | for each question of `categories.json` the skill has an answer to, its answers: what puts it into play, what it is aimed at, whom it reaches, what it does to Health, Energy and effects, what starts it, what it leaves behind and how that ends, whether that helps or hurts its carrier, and so on - 23 questions. A question with no answer is left out | the skill census (`docs/port/30-skill-census.md`), written by `kryta-skill-categorise` |
| `does` | what the skill does, in the terms of the mechanics model (`docs/port/31-mechanics-model.md`): its `kind`, `aim`, `costs` and `rules`, its `clauses` (each thing that happens: when, if, what, to whom, how much, how long) and its `lasting` effects (kind, on whom, how long, the standing `changes` they make, how they end). Every word is a term of `terms.json`, written `{ "is", "with", "says" }`; every number names the client amount it comes from. A skill states only what it is and does: where and when the world puts it in force (a place, a mode, a quest, a festival, PvP, who grants it, a map's events) is the map's setup, not the skill's. `null` where the census did not read the skill | the skill census, written by `kryta-skill-does` |
| `effect` | what the wiki's fields say: `scale_means`, `bonus_scale_means` and `duration_means` name each of the client record's amounts, from the row of the wiki's number table with the same two ends; where no row names an amount, `scale_sentence`, `bonus_scale_sentence` and `duration_sentence` hold the one sentence of the description that states it, which is weaker; `causes`, `removes`, `requires`, `prevents` and `area` are lists of words | the wiki's number table, its description, and its `causes`, `removes`, `requires`, `prevents` and `aoe` fields |
| `wiki` | what the Guild Wars Wiki states about the skill, as the wiki writes it: type, target, range, costs, flags, and every row of its number table. Empty where the wiki has no page | the wiki |
| `client` | the client's own record, all 48 fields: type, target, costs, timings, amounts, visuals, icons, text ids | the skill table inside `Gw.exe` |

`usage` states only what differs from HeroAI's defaults, as HeroAI's records do. A field or a value
HeroAI does not define is refused. In `client`, a field whose name starts with `h` is a column no
source can explain; it is carried so that the record is whole.

## Where these came from

3,499 skills, written on 2026-12-01 by `kryta-skill-seed` (`tools/skill-seed/`) from the owner's
`Gw.exe` (stock build 39167), Py4GW Reforged at `007b71d6`, Py4GW Reforged Native at `82e4746` and
the 3,103 wiki pages saved on 2026-11-30, read whole from their raw text.

- 1,360 carry HeroAI's record.
- 2,320 carry a wiki record: 2,031 by the id the page states and 289 by name, for a page that
  states none. 54 wiki records have no skill to go to; the import lists them in its report.
- The `wiki` section holds everything a page has: every field of its skill form, every row and
  rank of its number table whether the page writes it with a template or by hand, every section
  (notes, anomalies, hero usage, acquisition, related skills, trivia), older forms kept on the
  page, the page's own text as `source`, and its "Skill history" page as `history source`.
- The wiki's table names the scale of 1,037 skills, the bonus scale of 460 and the duration of
  524; 1,269 skills have an amount found only in a sentence. Of the 1,334 playable skills, 881
  have a named scale, 261 a sentence for it, and 192 neither; most of those have no scale at all.
- The wiki and the client state a different cost or time for 25 skills, 32 values in all; the
  import's report lists each, and the file keeps both.

On 2026-12-01 the import was run again with the scrape of the whole wiki: 731 skills the saved pages
did not reach carry their page from it as `wiki."rendered page"`, whole.

On 2026-12-02 `kryta-skill-categorise` wrote `categories.json` and the `categories` of 3,050 skills,
from the skill census in `docs/evidence/skill-census/`. 441 skills answer `origin: monster_or_npc`;
420 of them because the wiki's "List of monster skills" links their page. The 449 skills with no
categories are those the census did not read: rows whose page this tree has not matched, and the
blank rows of the client's table.

On 2026-12-02 `kryta-skill-does` wrote `terms.json` and the `does` section of 3,051 skills, from
the same census and its mapping onto the reference's model (`docs/evidence/mechanics-model/`).
What the census read of where and when the world puts 1,219 of them in force is not in their files;
it is `docs/evidence/skill-census/world-placement.json`, for the map setup.

Running the import again overwrites these files with what the sources say, except `categories` and
`does`, which it keeps; a change made here by hand is lost unless the import is not run over it.
