# Brief: what each skill does, as clauses (read fully first)

Context. Kryta (C:\Users\Apo\Documents\GitHub\Kryta) is a Rust private server for the Guild Wars 1
client. Before any game mechanic is built, its owner wants one shared model that every mechanic
plugs into. A first census of the skills recorded each one as flat labels, and that lost how the
parts fit together. This pass records each skill as a STRUCTURE: what it does, to whom, how much,
for how long, under what conditions, and what lives inside the lasting things it creates.

This is a description of what each skill does, from its page. You design nothing, you recommend
nothing, and you do not judge whether a skill is good.

## Your input

One block file, named in your task, under `research/skill-census/blocks/`. For each skill it holds
the client's record (type, target code, costs, timings, and the three scaled amounts - scale, bonus
scale and duration - each at rank 0 and rank 15), HeroAI's record where there is one, and the wiki
page: either as fields (description, concise description, number table, causes / removes / requires
lists, sections) or, for a page from the scrape of the whole wiki, as its text ("page text", "page
infobox", "page section"). Read ALL of it for every skill: Notes and anomaly lines often state a
mechanic the description leaves out. Monster skills and environment effects are often described
more thinly; record what the page says and no more.

Use only the block. Never add from your own knowledge of the game. Where the page does not say,
write "the page does not say" or leave the field empty, as the field allows.

## The form

One object per skill. Every field below is present on every skill; an empty list or null is fine.

```json
{ "id": 1, "name": "...",
  "kind": "...", "costs": [], "targets": "...",
  "variant": null, "applies_when": [],
  "clauses": [], "lasting": [], "self_rules": [],
  "page_disagrees": [], "heroai_disagrees": [], "ai_usage": [], "versions": [],
  "unused_client_amounts": [], "unusual": null }
```

### Skill-level fields

- **kind**: what the skill is, in the page's words ("attack skill", "hex spell", "stance",
  "environment effect", "bounty", "monster skill", ...).
- **costs**: what using it costs, as stated: `["5 Energy", "1/4 second activation" is NOT a cost]` -
  energy, adrenaline, sacrifice, upkeep, overcast, exhaustion, an item. Conditional changes to a cost
  go in `self_rules`.
- **targets**: what it is aimed at when used ("target foe", "target ally", "self", "ground",
  "no target", "granted by an NPC").
- **variant**: when one page describes several rows of the client's table (regions, levels, hard
  mode, PvP), which one THIS row is, decided by matching the record's numbers to the page:
  `{ "is": "Vabbi, hard mode", "matched_by": "scale 7 = Vabbi hard mode points" }`; if no part of the
  page matches the record's numbers, `{ "is": "the page does not say", "matched_by": "scale 7
  matches nothing on the page" }`. null when the page describes one skill.
- **applies_when**: conditions on the WHOLE skill, not one clause: "in hard mode", "in Kourna",
  "in PvP", "during the Trial of Eternity".
- **self_rules**: what the skill changes about its OWN use, each as
  `{ "rule": "...", "if": [...], "amount": [...] }`: "no Health sacrifice", "recharges 75% faster",
  "cannot be used while moving", "only one Asura summon at a time", "elite", "50% chance to fail".
- **page_disagrees**: every place the page contradicts itself, each a sentence naming both sides
  ("the description says 'if it hits'; the Notes say it also happens on a miss").
- **ai_usage**: the "Hero Usage" section and any line about how the game's AI uses the skill, quoted.
- **versions**: other versions of the skill the page mentions (a PvP version, an older version).
- **unusual**: one or two sentences when the skill does something you have not seen another skill
  do, or the page states an anomaly or bug; otherwise null. Do not mark an ordinary skill unusual.

### Clauses: every separate thing that HAPPENS

One thing per clause, in the order the page gives them. "Deals 30 damage and causes Bleeding" is two.

```json
{ "n": 2, "when": "the attack hits", "if": [], "do": "apply condition: Bleeding", "to": "target foe",
  "amount": [], "for": [ { "part": "base", "value": "5...25 seconds", "from": "duration" } ],
  "applies_to": null, "modifies_clause": null, "inside": null, "note": "", "uncertain": null }
```

- **when**: what starts it: "on use", "the attack hits", "when this enchantment ends", "every
  second", "when target foe casts a spell", "on the next 3 hits". Plain words.
- **if**: conditions that must hold for this clause, as plain phrases, including "for each ..."
  ("for each adjacent foe", "for each enchantment on you").
- **do**: what happens, beginning with a short verb phrase, written the SAME way each time:
  "deal damage", "deal fire damage", "heal", "gain health", "gain energy", "lose energy",
  "apply condition: Burning", "remove condition: one", "remove hex: all", "knock down", "interrupt",
  "put lasting effect: <name>", "summon creature: <name>", "shadow step to: target", "resurrect".
  Keep the page's own distinctions: "heal" (healed) is not "gain health"; "lose health" is not
  "take damage".
- **to**: who or where ("target foe", "adjacent foes", "party members in earshot", "you",
  "the attacker", "this attack", "the area around target").
- **amount** and **for**: a LIST of parts, each
  `{ "part": "base" | "per each" | "cap" | "minimum" | "maximum" | "percent", "value": "<as written>",
  "from": "scale" | "bonus" | "duration" | "fixed" | "code" | "other" }`. "from" names which client
  amount the numbers match; "fixed" when the page's number does not scale; "code" when the client's
  value is a code and not a number of seconds or points (a duration of 65536 or more); "other" when
  it matches none. "2 Energy for each enchantment, up to 2...7" is two parts: per each 2 (fixed), cap
  2...7 (bonus).
- **applies_to**: what the amount is limited to, when it is not a condition: "physical damage",
  "elemental damage", "spells", "attack skills". null otherwise.
- **modifies_clause**: the `n` of another clause this one changes ("double damage against summoned
  creatures" modifies the damage clause), or null.
- **inside**: the name of the lasting effect this clause belongs to, or null.
- **uncertain**: null, or a sentence when the page leaves the reading open (it does not say "if it
  hits", for example) - write the reading you chose and why.

Changes to an attack itself - strikes twice, unblockable, a different damage type, cannot be
blocked - are clauses with `to: "this attack"`.

### Lasting: every lasting thing the skill creates, and what it CHANGES while it lasts

Enchantment, hex, stance, form, aura, spirit, ward, well, trap, area, minion, disguise, blessing,
buff, link between two bodies:

```json
{ "name": "...", "kind": "enchantment", "on": [ "target ally" ],
  "for": [ { "part": "base", "value": "...", "from": "duration" } ],
  "charges": [ { "part": "base", "value": "1...5 hits", "from": "bonus" } ],
  "counts": [ "skale slain while this lasts" ],
  "while_active": [
     { "change": "armor", "by": [ { "part": "base", "value": "+20", "from": "fixed" } ],
       "applies_to": "physical damage", "if": [], "note": "" },
     { "change": "your attacks' damage type", "by": [ { "part": "base", "value": "cold", "from": "fixed" } ],
       "applies_to": null, "if": [], "note": "" },
     { "change": "immunity", "by": [ { "part": "base", "value": "Disease", "from": "fixed" } ],
       "applies_to": null, "if": [], "note": "" } ],
  "ends": [ "after 10 seconds", "after it triggers once", "when the caster dies" ],
  "renews": null,
  "removable": "the page does not say",
  "stacking": "the page does not say" }
```

- **on**: who or where; a list, because a link can be on two bodies.
- **charges**: how many times it can trigger before it ends, as amount parts.
- **counts**: anything it keeps count of while it lasts.
- **while_active**: every STANDING change it makes while it lasts - armour, regeneration,
  degeneration, maximum health or energy, movement or attack speed, damage dealt or taken, block or
  miss chance, immunity, a changed damage type, activation or recharge of skills, attribute ranks.
  Things that HAPPEN at a moment (when hit, every second, when it ends) are clauses with `inside`.
- **ends**: every way it ends that the page states.
- **renews**: null, or what makes it renew itself.
- **removable**, **stacking**: as the page states, or "the page does not say".

## Rulings, for the cases where two ways of writing were possible

These settle the questions earlier readers met. Follow them so every block is written alike.

1. **An amount part says what it measures** when a clause has more than one quantity: add
   `"of": "energy"` (or "health", "damage", "seconds", "foes hit", ...) to the part. For "per each",
   `of` names what is counted: `{ "part": "per each", "of": "enchantment on you", "value": "3...15",
   "from": "scale" }`.
2. **"from" when the number does not scale.** If the page's number equals one of the client record's
   amounts (even one that is the same at rank 0 and 15), name that amount. Use "fixed" only when the
   number is in none of them. When two client amounts hold the same numbers, choose by the order the
   page states them and say so in `uncertain`.
3. **A threshold** in `when` or `if` ("when target drops below 25% Health") that matches a client
   amount: add `"thresholds": [ { "part": "base", "value": "25%", "from": "scale" } ]` to the clause.
4. **Client amounts the page does not use**: list them at skill level in
   `"unused_client_amounts": [ "duration 5/20" ]`.
5. **Replacing instead of adding.** When an amount replaces a value instead of adding to it (holy
   damage replaces the attack's base damage), write `"mode": "replaces"` on the clause; otherwise
   omit it.
6. **Transfer** is one clause: `do: "transfer condition: all"`, `to:` the receiver, and
   `note: "from you"`. Do not split it into remove and apply.
7. **"For each foe hit"** and similar are a "per each" amount part, not an `if`.
8. **Yes/no standing rules** ("attacks cannot be blocked", "cannot be the target of spells",
   "cannot cast spells") are `while_active` entries: `{ "change": "can be targeted by spells",
   "by": [ { "part": "base", "value": "no", "from": "fixed" } ] }`.
9. **A lasting thing the page does not say how it is put on** (environment effects, bounties,
   blessings): give the lasting entry `"granted_by": "the page does not say"` (or what the page
   says: "a Priest of Balthazar", "the mission") and do NOT write a placeholder clause to create it.
10. **Mode and region.** When they hold for the whole row (this row IS the hard-mode Vabbi bounty),
    they go in `applies_when`. When the page gives different clauses for each mode and the row does
    not choose between them, write each clause with its `if: ["in hard mode"]`.
11. **Ambiguous variants.** When two rows have the same numbers and the page does not tell them
    apart, `variant.is` is "ambiguous" and `matched_by` names the rows.
12. **The page against HeroAI.** Where HeroAI's record disagrees with the page (the page says only
    in combat; HeroAI says out of combat), add a sentence to `"heroai_disagrees": []` at skill level.
13. **Changed from outside.** A lasting thing whose size other events change ("10% weaker for each
    water pump turned off"): add `"changed_by": [ "..." ]` to the lasting entry.
14. **Verbs not in the examples.** Coin a short verb phrase in the same style ("cancel actions:
    all", "gain promotion points: Sunspear", "disable skill: this skill") and use it the same way
    every time it recurs in your block.
15. **"Disabled for N seconds" after use** is a `self_rules` entry.
16. **Sibling skills on one page** (a page that describes two different bounties): the sibling goes
    in `versions` with a sentence saying it is a sibling, not an older version.

## Your output

Write one JSON file to the path named in your task: `{ "block": "<file name>", "skills": [ ... ] }`,
one object per skill in the block's order. ASCII only. Then return the summary your task asks for.

## Rules

- Every skill in the block gets an object. Count them.
- Facts only, from the block. Quote numbers as written. Never fill a gap from memory.
- Write the same idea the same way every time; the phrases are what categories will be built from.
- Write only your results file. Do not edit any other file. Do not run any git command that changes
  anything. Do not spawn other agents. Do not contact the network.
