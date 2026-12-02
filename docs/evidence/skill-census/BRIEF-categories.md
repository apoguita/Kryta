# Brief: categories for the game's skills, from the data (read fully first)

Context. Kryta (C:\Users\Apo\Documents\GitHub\Kryta) is a Rust private server for the Guild Wars 1
client. Skills are configured as JSON, one file a skill. Their record today carries HeroAI's
categorisation (SkillType, TargetAllegiance, Nature: `docs/port/28-skill-system.md`), and the owner
judged it not enough for the amount of data the census found. Every one of the 3,051 skills with a
wiki page has been written as clauses (`docs/evidence/skill-census/BRIEF-clauses.md` is the form),
and every phrase the readers wrote has been merged by meaning into groups. Your task: find the
categories the data holds.

You describe what the data holds. You do not design the server, its simulation or its code.

## Your input

- `research/skill-census/skills-normalized.json`: every skill rewritten in the merged groups:
  `kind`, `targets`, `applies_when`, `self_rules`, `clauses` (each `do`, `when`, `to`, `if`,
  `applies_to`, `inside`), `lasting` (each `kind`, `changes`, `ends`). A value is a group name.
- `research/skill-census/group-counts.json`: for each field, every group with the number of skills
  that use it.
- `research/skill-census/merged/<field>.json`: each group's definition, parameters, members and the
  merging reader's doubts. Read these before you rely on a group name.
- `docs/port/28-skill-system.md`, the part on HeroAI's record, so you know what the categories today
  are and do not simply rename them.
- When a group is unclear, open the skill's object in `docs/evidence/skill-census/clauses/`.

You may write short scripts in the scratchpad to count and cross-tabulate. Look at which groups
occur together, which skills share a shape, and which skills fit no shape.

## What to produce

A set of **axes**: independent questions every skill can be asked ("what does it do to a body?",
"what starts it?", "what lasting thing does it create?", "whom does it reach?"). Each axis has
**values**. A skill may take several values on one axis. Find the axes from the data: an axis earns
its place when its values split the skills in a way the other axes do not.

Each value is defined by a rule over the merged groups, so a script can apply it to every skill:

```json
{ "axes": [
  { "name": "effect_on_body",
    "question": "what does the skill change about a creature's vitals or state?",
    "values": [
      { "name": "damage", "definition": "...",
        "when_any": { "do": [ "deal_damage", "lose_health" ], "change": [] },
        "examples": [ "..." ], "doubt": "" } ],
    "why_an_axis": "..." } ],
  "notes": [ "..." ] }
```

`when_any` maps a field of the normalized skill (`do`, `when`, `to`, `if`, `applies_to`, `kind`,
`targets`, `applies_when`, `self_rules`, `lasting_kind`, `change`, `ends`) to group names; a skill
takes the value when any of its groups is listed. Use only group names that exist.

Every group of every field should be reachable from some value, or listed in `notes` with why it
is left out (for example, a group that only records that the page said nothing).

Then compare with HeroAI's record: say, for each of its three fields, which of your axes cover it
and what your axes separate that it does not.

## Your output

Write one JSON file to the path named in your task. ASCII only. Check it parses and that every group
name in it exists in `group-counts.json`. Then return the summary your task asks for.

## Rules

Facts from the data. Write only your output file and scratch files. No git command that changes
anything; no other agents; no network.
