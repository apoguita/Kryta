# Brief: merge one vocabulary of the clause census by meaning (read fully first)

Context. Kryta (C:\Users\Apo\Documents\GitHub\Kryta) is a Rust private server for the Guild Wars 1
client. Every skill of the game has been written as a structure of clauses
(`docs/evidence/skill-census/BRIEF-clauses.md` is the form; `docs/evidence/skill-census/clauses/`
holds the 3,051 results). 77 readers each wrote one block, so the same idea is often written in
several ways ("fail skill", "cause to fail", "make fail: that spell"). The owner wants categories
built from this data. The first step is to merge each field's phrases into the distinct ideas they
stand for. You do this for the fields named in your task.

This is research: you describe what the data holds. You design no system and recommend nothing.

## Your input

`research/skill-census/vocab/<field>.tsv`, one per field named in your task. Each line is:
`count <TAB> phrase <TAB> up to three example skills`. Read every line of every file you are given.
When a phrase is unclear, open the skill's object in `docs/evidence/skill-census/clauses/` (search
for its id) and read the clause it came from.

## What to produce

For each field, groups of phrases that mean the same thing:

```json
{ "field": "do",
  "groups": [
    { "name": "deal_damage",
      "definition": "the target loses Health as damage; armour and damage type apply",
      "parameters": [ "damage type: fire | cold | lightning | earth | holy | shadow | ... | unstated" ],
      "members": [ "deal damage", "deal fire damage", "deal cold damage", "..." ],
      "skills": 1234,
      "doubt": "" } ],
  "kept_apart": [ "lose health / deal damage: the wiki distinguishes Health loss, which ignores armour" ] }
```

- **members**: phrases copied EXACTLY as they appear in the tsv (the second column), character for
  character. Every phrase of the file goes in exactly one group. A phrase that is two ideas at once
  goes in the group of its main idea, and you say so in that group's `doubt`.
- **parameters**: what varies inside the group and is not a different idea - a damage type, a
  condition's name, a creature's name, a count, a body part of the phrase after the colon. Keep the
  object of a verb ("apply condition: Burning") as a parameter, not as a group of its own.
- **name**: short snake_case. **definition**: one sentence from what the phrases and their skills
  say.
- **skills**: the sum of the counts of the members.
- **doubt**: where you are unsure that members belong together, or a group may be two ideas.
- **kept_apart**: pairs of groups that sound alike and that you kept apart, each with why. Keep the
  game's own distinctions: healing is not Health gain; Health loss is not damage; an interrupt is
  not a skill failing; removing is not ending; a hex is not a condition.

Merge by MEANING, not by wording. Do not merge two ideas because they share a word. Do not split
one idea because readers worded it differently.

## Your output

Write one JSON file per field, to `research/skill-census/merged/<field>.json`, ASCII only. Check
that it parses and that the number of members equals the number of lines of the tsv. Then return
the summary your task asks for.

## Rules

Facts from the data only. Write only your output files. No git command that changes anything; no
other agents; no network.
