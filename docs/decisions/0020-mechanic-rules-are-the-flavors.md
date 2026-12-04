# 0020 - A mechanic's rules are the flavor's, one file per feature for every body

Status: taken by the owner on 2026-12-03.

## The question

Health on the body is the first mechanic of the world simulation (`docs/port/34-world-simulation.md`),
energy and hard mode follow it. Their amounts - maximum health by level, the size of a pip and its caps,
natural regeneration's timing, base energy, hard mode's level shifts - are not dictated by the client.
Where do they live?

## The decision

- **Every amount of a mechanic is JSON in the server flavor**, so each flavor sets its own: one file per
  feature in `config/flavors/<flavor>/World/`, named `<feature>-rules.json`, holding the feature's
  generalities. The owner: "config/flavors/vanilla/world/health-rules.json"; and for hard mode, "this
  will need to get handled in a json file hard-mode-rules.json since they are generalities of the
  feature that apply globally, as with the health as well". Today: `health-rules.json`,
  `energy-rules.json`, `hard-mode-rules.json`. Vanilla's files hold the Guild Wars wiki's values.
- **One ruleset for every body.** The flavor's rules apply the same way to players, heroes, henchmen
  and foes. A body that needs a different rule - a boss, a spirit, a Pre-Searing foe - defines its own
  privately, on its own declaration. The owner, on natural regeneration: "everyone gets the same
  treatment, if an enemy needs a different ruleset it will handle that per enemy basis"; and for every
  feature after it: "the server flavor will rule it, the one that needs it different will define it
  privately".
- **A system does not decide what is done with it.** Who may use a feature and when it unlocks are game
  rules of other features, or state the server keeps. Whether hard mode is unlocked is kept by the
  server and changed from the control manager, never JSON and never a constant (owner: "hard mode
  should be, as life is, a system that we build upon, never decide what to do with it").
- **What stays in code** is what is the same on every server: that a body holds a current and a maximum
  health, that maximum health is never below 1 and a drop of it never brings current health below 1
  (`docs/evidence/mechanics-inventory/body-values.md:128`), and what the client dictates on the wire.

## What it is not

AzerothCore keeps base health and mana by level in database tables an operator edits: one for players,
`player_class_stats` (`src/server/game/Globals/ObjectMgr.cpp:4791`), and one for creatures,
`creature_classlevelstats` (`ObjectMgr.cpp:10686`). This tree departs from it twice: the tables are
JSON files in the flavor, by rule 7 (`AGENTS.md`), and each is one table for every body, by the owner's
rule above, with a body that differs stating its own.
