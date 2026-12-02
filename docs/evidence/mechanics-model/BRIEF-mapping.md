# Brief: map the skill census onto the reference's mechanics model (read fully first)

Context. Kryta ports AzerothCore's structure to Rust for the Guild Wars 1 client; the reference
decides design (`AGENTS.md`, rule 1). The mechanics model - what a body holds and how mechanics
change it and each other - is about to be designed with the owner (issue 64). Five readers have
described the reference's model: `research/mechanics-model/reference-1.md` to `reference-5.md`
(spell definition, casting, instant effects, auras, units). The game's 3,051 skills have been
written as clauses and every phrase merged by meaning into groups:
`docs/evidence/skill-census/merged/<field>.json` (fields: do, when, if, to, ends, change,
lasting_kind, kind, targets, self_rule, applies_to, applies_when), with counts in
`docs/evidence/skill-census/group-counts.json`. Also read `docs/port/29-mechanics-inventory.md`
(the game's general mechanics: attributes, armour, damage types, conditions, death, morale, ...).

Your task: for every census group, find the element of the reference's model that expresses it,
and for the reference's elements, say which the game uses. You describe; you do not design.

## What to produce

`research/mechanics-model/mapping.json`, ASCII:

```json
{ "groups": [
    { "field": "do", "group": "deal_damage", "skills": 1010,
      "reference": [ "SPELL_EFFECT_SCHOOL_DAMAGE (SharedDefines.h:NNN)" ],
      "fit": "same" | "close" | "partial" | "none",
      "difference": "what the game's group has that the reference's element does not, or the reverse" } ],
  "reference_unused": [ { "element": "SPELL_AURA_MOD_RATING", "why": "no census group needs it" } ],
  "game_only": [ { "what": "...", "groups": [ "field:group", ... ], "skills": 0 } ] }
```

- `fit`: `same` - the reference's element does what the group does; `close` - it does, with a
  difference of detail (written in `difference`); `partial` - it covers part; `none` - nothing in the
  reference expresses it.
- Every group of every field gets an entry. Check the count against `group-counts.json`.
- `game_only`: the game's mechanics with no reference counterpart, gathered into themes (for
  example adrenaline, Energy as a pool with regeneration pips, attribute ranks scaling amounts,
  conditions and hexes as kinds of effect, morale, exhaustion, signets, spirits as bodies), with the
  groups and the skills under each.
- Then write `research/mechanics-model/mapping.md`: totals by fit, the reference's structure in a few
  lines, what carries over whole, what carries over with changes, what the game has that the
  reference does not, and the questions the design must answer. Cite `file:line` from the reports.

## Rules

Facts from the reports and the census. Write only your two files. No git command that changes
anything; no other agents; no network.
