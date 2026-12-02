# Brief: read the reference's mechanics model (read fully first)

Context. Kryta (C:\Users\Apo\Documents\GitHub\Kryta) ports AzerothCore's server structure to Rust,
serving the Guild Wars 1 client (`AGENTS.md`). Its rule 1: the reference decides design. The next
design step is the **mechanics model**: what a body holds (health, energy, attributes, effects) and
how mechanics change it and each other (`docs/port/25-world-simulation.md`, "The whole picture";
`docs/port/20-open-issues.md`, issue 64). AzerothCore's spell, aura and unit code is the reference's
own mechanics model. Before anything is designed, it is read. You read one part of it.

The reference: `C:\Users\Apo\Documents\GitHub\WowWarband\src\server\`, commit `30a36ec4d`.

You describe the reference's model as a STRUCTURE: its nouns, what each holds, its enumerations,
the order of its work, and its rules. You do not port code, judge it, or say what Kryta should do.
Azeroth's content (particular spells, classes, talents) is not the subject; the machinery is.

## What to write

A Markdown report, ASCII only, to the path in your task, with these sections:

1. **The nouns.** Every class or struct of your part that holds mechanics state or definition
   (for example `SpellInfo`, `SpellEffectInfo`, `Aura`, `AuraEffect`, `AuraApplication`), with each
   field that matters to the mechanics, what it means, and `file:line`.
2. **The enumerations.** Every enum of your part that names kinds of mechanics (spell effects, aura
   types, targets, proc flags, remove modes, mechanics, dispel types, schools, powers, cast results,
   unit mods, stats, ...): its name, `file:line`, its number of values, and EVERY value name with a
   few words on what it does where the code shows it. Do not abbreviate the lists.
3. **The order of work.** The pipelines of your part, step by step, with `file:line`: for example
   cast -> checks -> target selection -> hit -> effect -> aura applied -> periodic -> removed.
4. **The rules.** How things interact: stacking and replacing, charges, durations, refreshing,
   immunity, dispel, procs and what may trigger what, modifiers and how they combine (flat, percent,
   total), caps, school/type checks, interruption. With `file:line`.
5. **Where the data comes from.** Which of it is read from tables or DBC stores (and which tables),
   which is in code, and where scripts hook in.
6. **Function by function.** For your largest file, each major function with its line range and one
   line on what it does.

Be exhaustive within your part. Read the files; do not guess from names.

## Rules

Write only your report. No git command that changes anything; no other agents; no network.
