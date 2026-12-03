# What the game's skills do: a census

**Status (2026-12-01):** research, and the second step toward the mechanics model
(`docs/port/20-open-issues.md`, issue 64), after the inventory of the general mechanics
(`docs/port/29-mechanics-inventory.md`). It designs nothing and recommends nothing.

The inventory read the wiki's pages on mechanics, which describe the general rules. A mechanic that
only one skill has is not on those pages. The owner, on hearing the skills had not been read
(2026-12-01): "there are over 3000 skills and ytoure telling me you have not read them? well ,tahts
our next task".

## What was read

The 2,320 skills whose skill file holds a wiki record, in 58 blocks of 40, one reader to a block.
Each block holds, for each skill, its client record, HeroAI's record and its wiki page without the
"Acquisition" and "Related skills" sections (`kryta-skill-digest`, `tools/skill-seed/src/digest.rs`).
Each reader wrote every skill as four lists:

- **actions**: what the skill makes happen;
- **conditions**: what must be true for it to happen, or to happen more strongly;
- **triggers**: what starts it, when that is not simply its use;
- **reads**: what its size depends on.

Each item is a term from a starting list - about 90 actions, 40 conditions and 30 triggers, taken
from the inventory - or a term the reader coined because none fitted, flagged as new. Readers were
told to work only from the block and not to fill a gap from what they know of the game.

The record is `docs/evidence/skill-census/`:

| file | what it is |
|---|---|
| `BRIEF.md` | the instructions the readers were given, with the starting lists of terms |
| `results/block-NNN.json` | every skill, with its four lists and, where it has one, a note on what is unusual about it |
| `term-counts.json` | every term used, with how many skills used it |
| `terms.txt` | the totals, and every coined term with its meaning and an example skill |
| `unusual.json` | the skills a reader marked unusual, with the reason |
| `coined-terms.tsv` | every coined term as each reader reported it: its meaning, an example skill and its block |
| `coined-terms-merged.json` | the coined terms merged into distinct mechanics, with the merging reader's doubts |
| `coined-mechanics.json` | the merged mechanics, each with every skill that uses it |

This first pass read the 2,320 skills the seeding tool had a wiki record for. The second pass, the
clauses below, also reads the 731 whose page was found afterwards in the scrape of the whole wiki.

## The totals

| | |
|---|---|
| skills read | 2,320 in 58 blocks; every block's file was written and reads |
| skills whose page states no effect | 60 |
| terms used | 490: 164 of the starting list, 326 coined |
| terms of the starting list no skill used | 2: `steal_enchantment`, `per_effect` |
| coined terms used by one skill only | 216 |
| skills marked unusual | 1,064 |

### What most skills are made of

The commonest terms, by the number of skills that use them:

| triggers | | actions | | conditions | |
|---|---|---|---|---|---|
| on_use | 1,616 | deal_damage | 537 | foes_in_range | 319 |
| while_active | 634 | apply_condition | 346 | attack_hits | 317 |
| on_attack_hit | 262 | apply_enchantment | 283 | weapon_equipped | 207 |
| on_effect_end | 154 | make_attack | 273 | target_creature_kind | 187 |
| on_next_n | 146 | apply_hex | 226 | allies_in_range | 160 |
| on_skill_use | 97 | extra_weapon_damage | 220 | position_relative | 107 |
| periodic | 93 | heal | 157 | target_has_condition | 81 |
| on_damage_taken | 80 | energy_gain | 148 | target_is_casting | 61 |

The whole list is `term-counts.json`.

### What the starting list did not have

326 coined terms: 133 actions, 145 conditions, 48 triggers. Each is a thing some skill does or
depends on that the general mechanics pages did not name. They are the part of this census the
model has to be tested against hardest. Examples, each from `terms.txt`:

| kind | term | what it means, in the reader's words | example |
|---|---|---|---|
| action | change_projectile_speed | changes how fast the attack's projectile flies | Quick Shot |
| action | renew_effect | the effect reapplies itself at full duration when an event happens | Vow of Piety |
| action | convert_damage_to_healing | damage the target would take is replaced by healing of the same amount, up to a maximum | Mark of Protection |
| action | pay_or_end | each time the effect triggers it costs energy; if it cannot be paid, the effect ends | Distortion |
| action | cap_damage_per_hit | the target cannot lose more than a stated fraction of its maximum health from one hit | Protective Spirit |
| action | substitute_attribute | a skill is computed with another attribute than its own | Signet of Illusions |
| action | change_minion_master | a minion's bond to its master is broken, or the caster becomes its master | Verata's Gaze |
| action | return_to_stored_location | when the effect ends, the caster returns to where it was when the skill was used | Shadow Walk |
| action | attacks_neither_hit_nor_miss | the user's attacks have no hit or miss outcome at all | Illusionary Weaponry |
| action | chain_to_targets | a spell strikes its target, then bounces to further foes, each after a delay | Deathly Swarm |
| action | waive_death_penalty | deaths under the effect give no death penalty | Vengeance |
| condition | removal_succeeded | a follow-up happens only if the skill's own removal removed something | Strip Enchantment |
| condition | damage_would_be_fatal | the incoming damage would kill the target | Divine Intervention |
| condition | per_recharging_skill | scales with how many of the caster's skills of a kind are recharging | Blades of Steel |
| condition | per_equipped_skill | scales with how many skills of a kind are on the skill bar | Mantra of Signets |
| condition | title_displayed | holds while the character displays a given title | Heart of the Norn |
| trigger | on_morale_boost | the skill recharges only when the user gains a morale boost | Resurrection Signet |
| trigger | on_death_in_area | any creature dies within the spirit's range | Edge of Extinction |
| trigger | on_creature_created | whenever the caster creates a creature | Explosive Growth |
| trigger | activation_midpoint | the effect lands half-way through the activation | Giant Stomp |
| trigger | skill_equipped | an effect that holds because the skill is on the bar, not because it is used | Charm Animal Codex |

## The coined terms, merged

Each reader coined its own terms, so one idea often had several names (`interact_object`,
`interact_with_object`, `interact_world_object`). One reader merged the 326 coined terms on
2026-12-01 by what their readers said they mean, not by their names, keeping apart two mechanics
that only sound alike ("the next skill fails" is not "the skill is interrupted").

| | |
|---|---|
| distinct mechanics the starting list did not have | **188**: 86 actions, 73 conditions, 29 triggers |
| of those, used by one skill only | 87 |
| coined terms that turned out to be a starting term | 1 (`transform_into_creature` is `transform_body`) |
| coined terms that changed kind | 2, both conditions that are triggers (`on_objective_captured`, `on_consumable_used`) |
| coined terms in two groups, because their readers meant two things | 5 (`cap_damage_taken`, `change_condition_duration`, `change_interruptibility`, `cause_skill_failure`, `per_spirit`) |

Checked afterwards, apart from the reader: every one of the 326 coined terms is placed, none
twice except those five, and no group is left without a skill.

So the skills read use **164 terms of the starting list and 188 more**, about 350 distinct things
a skill does, depends on or waits for.

The largest groups, by the skills under them:

| group | kind | skills |
|---|---|---|
| skill_kind_is - the skill being used or affected is of a stated type, attribute or profession | condition | 79 |
| on_bundle_dropped | trigger | 33 |
| damage_type_is | condition | 20 |
| attack_kind - melee, projectile, attack skill or plain attack | condition | 18 |
| removal_succeeded - a follow-up only if the skill's own removal removed something | condition | 17 |
| projectile_hits | condition | 16 |
| easily_interrupted | action | 14 |
| change_projectile_speed | action | 14 |
| interact_world_object | action | 14 |
| after_delay | trigger | 14 |
| renew_effect | action | 12 |
| passive - in effect without being used | trigger | 12 |

The merged list is `coined-terms-merged.json`; the same list with every skill under each group
is `coined-mechanics.json`. The reader marked its doubts in each group's `doubt`: chiefly that
`skill_kind_is` joins skill type, attribute and profession because readers mixed them within one
entry, and that some small groups may be two mechanics (`attack_hits_nearby_foes`,
`change_allegiance`, `prevent_death`). Four groups may yet be starting terms (`visual_effect_only`
and `no_effect_stated`, `apply_echo` and `apply_other_effect`, `creature_is_boss` and
`target_creature_kind`); they are kept apart until read again.

## What has to be done with it before the design reads it

- **"Unusual" was used broadly.** 1,064 of 2,320 skills were marked, many for an ordinary note.
  It is a list to read from, not a count of special cases.
- **The readers' work was not checked.** No second reader compared a block with its result. A term
  given to a skill is one reader's reading of the page.
- **The rest of the rows**, as in "The rows of the client's table and their pages" below.

## The rows of the client's table and their pages

The seeding tool (`tools/skill-seed`) gives a skill file its wiki page from two places: the wiki's
skill pages fetched in source form (`--wiki`), and, for the rows those do not reach, the scrape of
the whole wiki (`--scrape`, `tools/skill-seed/src/scrape.rs`; `docs/research-sources.md`). A page
from the scrape is kept whole in the skill file's `wiki` section as `rendered page`: its infobox,
its text before the first heading and every section, with `found by` saying how it was matched.

| the client's 3,499 rows | |
|---|---|
| with a skill page fetched in source form | 2,320 |
| with a page from the scrape of the whole wiki | 731: 127 by the id on the page's skill picture, 550 by name, 54 by the first words of the name, where one page stands for a family of rows ("Henchman Form", "Combat Costume", "Disguised") |
| named, but matched to no page by this tool | 28 |
| with no name in this tree, and an icon of their own | 209 |
| with no name in this tree, and the blank icon 12394 | 211 |

Matching by name strips what the client's names add and the wiki's titles do not: a leading
"UNUSED" or "REMOVE", a trailing number, "Level N", and qualifiers such as "Celestial Summoning".

The 28 named rows carry names from the client's own table of names, as Py4GW prints them ("Master
of DPS", "Oni Health Lock", "Seadragon Health Trigger"); none of those names is written on any of
the scrape's 24,875 pages, so their pages are under other names this tool does not know. The 420
unnamed rows have names only as text in the owner's `Gw.dat`, most of which is encrypted. These
are rows this tool has not matched; their pages are on the wiki (owner, 2026-12-01: "every page is
in the wiki ... you must not assume information is missing from the wiki"). The report of the run
lists every one of them (`research/wiki-skills/wiki-against-client.txt`).

## The second pass: every skill as clauses

The first pass gave each skill flat lists of terms, which lose how the parts fit: which condition
goes with which action, on whom it lands, how much, for how long, and what lives inside a lasting
effect. The second pass writes each skill as a structure (`docs/evidence/skill-census/BRIEF-clauses.md`):

- **clauses**, one for each thing the skill makes happen: when, if, do, to whom, how much and for
  how long (each a list of parts - base, per each, cap, minimum, maximum - with the client amount it
  matches), what the amount applies to, the clause it modifies, and the lasting effect it is inside;
- **lasting effects**: kind, on whom, how long, charges, what it counts, every standing change it
  makes while it lasts (armour, regeneration, immunity, damage type, a yes-or-no rule such as
  "cannot be blocked"), every way it ends, renewal, removal, stacking, who grants it, what changes it
  from outside;
- **the skill's own rules**, the variant a row is when one page describes several, conditions on the
  whole skill (mode, region), where the page contradicts itself, where the page and HeroAI's record
  disagree, how the game's AI uses it, other versions, and client amounts the page does not use.

The form was piloted twice on two blocks, one of player skills and one of environment effects and
bounties, and revised after each; the readers' remaining doubts became the brief's sixteen rulings.

| | |
|---|---|
| blocks | 77: the 58 of the first pass and 19 for the pages from the scrape; every results file parses and holds exactly its block's skills |
| skills | 3,051 |
| clauses | 5,350 |
| lasting effects | 1,940, with 2,305 standing changes |
| distinct verbs (the head of `do`) | 327 |
| readers' remaining form problems | 255, in `form-problems.json` |

The commonest verbs: put lasting effect 1,163; deal damage 651; apply condition 470; gain promotion
points 205; heal 179; gain reputation points 176; gain energy 164; knock down 157; summon creature
137; interrupt 109; gain health 100.

What the remaining problems are mostly about: a number the page gives that matches the record's
area radius, which `from` cannot name; a threshold on how a lasting effect ends; a lasting effect on
a foe that also changes the caster; two clauses that share one cap; an either-or between two
clauses; and pages that do not say a kind or a duration.

The record is `docs/evidence/skill-census/`: `clauses/block-NNN.json` and `clauses/extra-NNN.json`,
`form-problems.json`, and `coined-verbs.json` (every verb a reader coined, with its blocks). As in
the first pass, no second reader checked a block, and each reader coined verbs for its own block, so
one idea can carry several verbs; merging them is the first step of building categories from this
data.

## The categories the data holds

Built in two steps from the census, then written into the skill files (below, "In the skill
files"). An axis is a question every skill can be asked; its values are the answers.

**1. The phrases merged.** The clause readers wrote 6,128 distinct phrases over twelve fields. Five
readers merged them by meaning (`BRIEF-merge.md`), keeping apart what the game distinguishes
(healing and Health gain, damage and Health loss, interrupt and failure, hex and condition). Checked
afterwards: every phrase is in exactly one group.

| field | phrases | groups |
|---|---|---|
| do | 1,690 | 122 |
| when | 787 | 66 |
| to | 632 | 34 |
| if | 628 | 50 |
| ends | 551 | 24 |
| change (a standing change while a lasting thing lasts) | 470 | 68 |
| self rule | 337 | 43 |
| kind | 310 | 41 |
| applies to | 225 | 10 |
| applies when | 207 | 13 |
| targets | 150 | 18 |
| lasting kind | 63 | 37 |

Every skill was then rewritten in these groups (`skills-normalized.json`; `group-counts.json`
counts the skills in each group).

**2. The axes.** Three readers, each alone, looked for the independent questions every skill can be
asked, each value defined by a rule over the groups (`BRIEF-categories.md`); a fourth combined
the three, deciding each disagreement by counting the data and recording it. The rules were then
applied to all 3,051 skills apart from the readers (`categories/skills-categorised.json`). Every
group is reached by some value except the seven that only record that a page said nothing.

22 axes, 197 values (four added to `action_scope` on 2026-12-02, for the groups that appear only
on standing changes):

| axis | the question |
|---|---|
| origin | what puts the entry into play: a bar, a monster, a shrine or NPC, an item, a disguise, the map, a Flux, a title, or is the entry itself an effect? |
| use_form | for a skill that is used, what kind of act is using it (spell, weapon attack, dagger chain, call, self state, ritual, ...)? |
| aim | what does the user choose when using it? |
| reach | on whom or what do its clauses act? |
| footprint | how many bodies does a clause reach, and around what point? |
| action_scope | which class of action or effect does a modifier or reaction concern? |
| vitals | what does a clause change at once about Health, Energy or adrenaline? |
| offence | how does a clause shape an attack, a projectile or its damage? |
| defence | how does a clause protect from harm or disruption? |
| control | does a clause stop a creature acting (knock-down, interrupt or failure, disabling)? |
| movement | does a clause change speed or move a creature? |
| skill_economy | does a clause act on skills as objects, or on another clause? |
| effect_traffic | what does a clause do to lasting effects on creatures? |
| creatures | does a clause create, end, raise, consume, transform or command a creature? |
| world_and_progression | does a clause act outside the fight: titles, morale, items, map objects, objectives, presentation? |
| trigger | what starts a clause? |
| condition_tested | what must be true for a clause to apply? |
| lasting_thing | what lasting thing does the skill leave, by the class the game removes or counts it as? |
| lasting_change | what about its bearer does a lasting effect change while it lasts? |
| ending | what ends the lasting thing? |
| context | where or when does the entry, or this version of it, hold? |
| use_rules | what rules govern using the skill, apart from what it does? |

The values, their rules, examples and doubts are `categories/categories.json`; the three proposals
are beside it.

**Against HeroAI's record.** HeroAI has a record for 1,362 bar skills; blessings, disguises,
environment effects, Fluxes, items and titles have none, which `origin` places. SkillType is covered
by `use_form` with `origin`. TargetAllegiance puts three questions into one value - whom the user
picks, whom the effect reaches, and what state the target must be in - which here are `aim`,
`reach` with `footprint`, and `condition_tested`: of 956 skills aimed at a foe, 244 also reach foes
in an area and 190 reach the user. Nature gives one value, which is also a priority; here a skill
holds several effects at once across the what-it-does axes, and a lasting effect is described by
what it is, what it changes and how it ends. What the axes do not give is HeroAI's Buff against
Offensive: whether a change helps or hurts is a parameter of a group, not a group.

**Two additions.**
- *Monster skills.* A skill page does not always say it is a monster skill; the wiki's "List of
  monster skills" does. Its 391 linked pages give 420 rows of the client's table, which take
  `origin: monster_or_npc` in place of `bar_skill`; 441 skills answer `monster_or_npc` in all, and no
  skill under `playable/` does.
- *Whom a lasting effect is good or bad for* (`for_its_carrier`), HeroAI's Buff against Offensive
  for every skill. Five readers judged each of the 2,305 standing changes from its own words
  (`BRIEF-direction.md`, `direction.tsv`): 1,081 help their carrier, 453 hurt, 12 are mixed, 565 are
  neither (appearance, a skill set, a flag), and 194 are unclear from the words. The sign of a number
  alone does not say it: "-20 armor" hurts and "-20% damage taken" helps.

**In the skill files.** `kryta-skill-categorise` (`tools/skill-seed/src/categorise.rs`) applies the
rules to the census and writes, on 2026-12-02:

- `config/flavors/Vanilla/World/skills/categories.json`: the 23 questions (22 axes and
  `for_its_carrier`), each answer with its definition;
- a `categories` section in 3,050 `skill.json` files, each question the skill has an answer to with
  its answers.

The census is also written into every skill it read as the `does` section, in terms
(`docs/port/31-mechanics-model.md`, "How a skill states what it does"); for that, the 216 phrases
no group held were placed, and `if` gained two groups, so the merged files hold 542 groups. 24 of
them are where and when the world puts a skill in force, not the skill's own, and are written to
`world-placement.json` instead of the skill files.

The world reads `categories.json` with the skills, and a skill naming a question or an answer it
does not have stops the load (`game/src/Skills/Categories.rs`). A pack can add its own questions and
answers there.

**What is left open.**
- `defence` (35 skills), `movement` (63) and `skill_economy` (56) are small, because their standing
  changes are in `lasting_change`.
- 21 entries have no clause and no lasting thing; they take no what-it-does value.
- 194 standing changes are unclear about whom they help.
- The groups carry the clause readers' unchecked readings, as above.

## How the run went

The census ran twice. The first run stopped at 16 of the 58 blocks on a usage limit; the second was
meant to keep those 16 and run the 42 that remained, but kept none of them, and read all 58 again,
five at a time (owner, 2026-12-01: "do not send so many agents, a bout 5 is okay"). The results are
the second run's.

The clause pass ran once over the 77 blocks, five at a time, after its two pilots; no reader
failed. It used about 8.7 million tokens.
