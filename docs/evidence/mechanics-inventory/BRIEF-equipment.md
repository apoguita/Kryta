# Brief: what a body wears and uses, read from the wiki into the mechanics model (read fully first)

Context. Kryta (C:\Users\Apo\Documents\GitHub\Kryta) is a Rust server for the Guild Wars 1 client,
built on AzerothCore's structure. Its mechanics model is designed (`docs/port/31-mechanics-model.md`)
and every skill states what it does in the model's shared terms
(`config/flavors/Vanilla/World/skills/terms.json`). Decision 15 of that page places equipment in the
model, by the reference's three routes:

- **flat**: an item's own fixed numbers (a weapon's damage range and type, armour's rating, energy
  on a staff) are flat modifiers on the body while it is worn;
- **lasting**: each upgrade, inscription, rune and insignia is a lasting effect with standing
  changes, its source the item, applied when worn and removed when taken off;
- **clause**: a chance-on-hit or on-event upgrade is a clause started by that event.

The skills are read. Equipment is not: the wiki's pages on weapons, upgrades, inscriptions, runes,
insignias, armour and consumables were never read (`docs/port/29-mechanics-inventory.md`, "What was
not read"). This research reads them. It designs nothing new and recommends nothing.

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
(27,677 lines): search it with the Grep tool to find exact file names and the pages your pages link
to. The wiki is complete: a page you cannot find is a search that failed; look for it by other
names (plural, `.1` variants, "(item)" suffixes) before saying it is not in the scrape.

## What to produce

**Part 1, the inventory.** For every mechanic in your group, and every further one the pages lead
to that belongs to your group, one entry, answered from the page's own words:

- **Name**, and the page file(s) read.
- **What it is**, in one or two sentences.
- **What it reads**: which values or states decide its size or whether it applies.
- **What it changes**: values and states, with the wiki's numbers and formulas quoted exactly,
  including every row of any table of values or variants (every upgrade, every rune tier, every
  inscription with its text and its range). Never drop a row.
- **When it applies and how it ends**: worn, held, wielded, used; conditions ("while enchanted",
  "while health is above 50%", "vs. Fire damage"); duration for consumables.
- **How it stacks**: with itself, with others of its kind, with skills - the wiki's exact rule.
- **Limits and caps**, rounding.
- **Interactions** with other mechanics, each in the wiki's words. Be exhaustive.
- **Exceptions, anomalies, and where the wiki is unsure** (quote the wording).

**Part 2, in the model's terms.** For every entry of part 1, one line:

- its **route**: flat, lasting or clause (above), or "none of the three", with the reason in one
  sentence;
- the **terms** it would use from `terms.json` - the field (`change`, `when`, `if`, `do`, `ends`,
  ...) and the term's name - each looked up in that file by reading it; where no term says it,
  write `no term` and the phrase the wiki uses.

Then, at the end of your file:

- **Cross-cutting rules** you met that are not about one item: stacking of equipment bonuses, which
  bonus wins, order of calculation, rounding, how a weapon set swap works.
- **Pages met and not read**, by name.
- **Pages asked for that you could not find**, with what you searched.

## Rules

- Facts only, from pages you fetched and read; every entry names its page files. Never fill a field
  from memory: if the page does not say, write "the page does not say".
- Quote numbers and formulas exactly. Do not round, simplify or "correct" them.
- Read-only everywhere except your own results file. Edit no other file in the Kryta repository.
  No git command that changes anything. Do not clone the scrape. Do not spawn agents.
- Plain words, ASCII only in your file (write `-`, `->`, `'`, `"`, `...`). A long file is fine; an
  incomplete one is not. If you run out of room, say exactly which pages you did not reach.

## What to return

Write the whole result to the file named in your task. Reply with its path, a 15-line summary, the
count of entries by route (flat, lasting, clause, none), the `no term` phrases, and the pages you did
not reach or could not find.
