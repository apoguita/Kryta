# Brief: what happens in a running map besides combat, read from the wiki (read fully first)

Context. Kryta (C:\Users\Apo\Documents\GitHub\Kryta) is a Rust server for the Guild Wars 1 client,
built on AzerothCore's structure. Its world simulation is six parts (`docs/port/25-world-simulation.md`,
"The whole picture"): the running copy of a map (its bodies, clock, movement), the simulation
contract, scheduling many copies, map content, the enemy AI, and the mechanics model (what a body
holds and how skills, equipment and effects change it; `docs/port/31-mechanics-model.md`). What else
happens inside a running map - quests and objectives, drops, experience and progress, death and
defeat, how a copy of a map starts and ends - is in none of them. This research reads it from the
wiki so that it can be placed. It designs nothing and recommends nothing.

## The source

A scrape of the whole Guild Wars Wiki, read on GitHub (do NOT clone it):
`https://github.com/frenkey-derp/scraped_wiki`, folder `pages/`, one HTML file a page, named by the
title with spaces as underscores. Fetch one page as text with:

```
gh api -H "Accept: application/vnd.github.raw" "repos/frenkey-derp/scraped_wiki/contents/pages/<Title>.html" | sed -e 's/<[^>]*>//g' | grep -v '^\s*$'
```

URL-encode what GitHub needs (`%22` for a double quote, `%28` `%29` for brackets if a plain one
fails). The page's text starts after "Jump to navigationJump to search" and ends before "Navigation
menu". The list of every page path is at
`C:\Users\Apo\AppData\Local\Temp\claude\7c8997748a4f3abd\fef00cd6-5a01-4aea-aeea-bb6a5275328a\scratchpad\scraped_wiki_paths.txt`
(27,677 lines): search it with the Grep tool for exact file names and for the pages yours link to.
The wiki is complete: a page you cannot find is a search that failed; try other names (plural, `.1`
variants, "(game mechanic)" suffixes) before saying it is not in the scrape.

Also read, for your subject only, the owner's ledger `docs/game-rules.md` (rules R1-R130, evidence
E1-E250, by subject). Where a wiki page and a rule or evidence line speak of the same thing, name the
rule or evidence number and say whether they agree.

## What to produce

**Part 1, the inventory.** For every mechanic of your group, and every further one the pages lead to
that belongs to it, one entry, answered from the page's own words:

- **Name**, and the page file(s) read.
- **What it is**, in one or two sentences.
- **What starts it**: the event or action ("a foe dies", "the party enters the map", "an NPC is
  spoken to", "all party members are dead").
- **What it reads**: values or states that decide whether it happens and how much.
- **What it changes**: values and states, with the wiki's numbers and formulas quoted exactly, every
  row of every table. Never drop a row.
- **Who it belongs to**: one character, the party, the copy of the map, the account.
- **How long it lasts, and what ends or resets it**: death, leaving the map, entering an outpost,
  logging out, never.
- **Interactions** with other mechanics, each in the wiki's words. Be exhaustive.
- **Exceptions, anomalies, and where the wiki is unsure** (quote the wording).
- **The owner's ledger**: the R or E numbers on the same thing, and whether they agree.

**Part 2, where it sits.** For every entry, one line:

- the **part of the simulation** it belongs to, from the six above, or "outside the running map"
  (an outpost, the account, the character between maps), with one sentence of reason;
- the **events of the mechanics model** it waits for or causes - a body dies, damage is dealt, a
  skill is used, a body enters an area - named as the terms of
  `config/flavors/Vanilla/World/skills/terms.json` name them (field and term, looked up by reading
  the file), or `no term` and the wiki's phrase;
- what it **keeps**: state for the run of the copy, state saved with the character or account, or
  nothing.

Then, at the end of your file:

- **Cross-cutting rules**: order, timing, who-gets-what rules that are not about one entry.
- **Pages met and not read**, by name.
- **Pages asked for that you could not find**, with what you searched.

## Rules

- Facts only, from pages you fetched and read and from `docs/game-rules.md`; every entry names its
  pages. Never fill a field from memory: if the page does not say, write "the page does not say".
- Quote numbers and formulas exactly. Do not round, simplify or "correct" them.
- Read-only everywhere except your own results file. Edit no other file in the Kryta repository.
  No git command that changes anything. Do not clone the scrape. Do not spawn agents.
- Plain words, ASCII only in your file (write `-`, `->`, `'`, `"`, `...`). A long file is fine; an
  incomplete one is not. If you run out of room, say exactly which pages you did not reach.

## What to return

Write the whole result to the file named in your task. Reply with its path, a 15-line summary, the
count of entries by part of the simulation, the `no term` phrases, the ledger numbers that disagree
with the wiki, and the pages you did not reach or could not find.
