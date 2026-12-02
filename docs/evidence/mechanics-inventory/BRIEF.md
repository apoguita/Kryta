# Brief: an inventory of Guild Wars game mechanics (read fully first)

Context. Kryta (C:\Users\Apo\Documents\GitHub\Kryta) is a Rust private server for the Guild Wars 1
client. Before any game mechanic is built, its owner wants ONE shared model that every mechanic
plugs into, because mechanics act on each other and a server may add its own. To design that model
we first need an inventory: every mechanic the game has, what it reads, what it changes, and what
it interacts with. This is RESEARCH ONLY. You design nothing and you recommend nothing.

## The source

A scrape of the whole Guild Wars Wiki, read on GitHub (do NOT clone it):
`https://github.com/frenkey-derp/scraped_wiki`, folder `pages/`, one HTML file for each wiki page,
named by the page title with spaces as underscores (for example `pages/Damage_calculation.html`,
`pages/Wastrel's_Demise.html`).

Fetch one page and read it as text with:

```
gh api -H "Accept: application/vnd.github.raw" "repos/frenkey-derp/scraped_wiki/contents/pages/<Title>.html" | sed -e 's/<[^>]*>//g' | grep -v '^\s*$'
```

URL-encode characters GitHub needs encoded in the path (a space never occurs; `'` works as is; use
`%22` for a double quote, `%28` `%29` for brackets if a plain one fails). The page's own text starts
after "Jump to navigationJump to search" and ends before the "Navigation menu" block; ignore the
scripts above it and the menus below it.

The list of every page title is already saved, one path a line, at
`C:\Users\Apo\AppData\Local\Temp\claude\7c8997748a4f3abd\fef00cd6-5a01-4aea-aeea-bb6a5275328a\scratchpad\scraped_wiki_paths.txt`
(27,677 lines). Search it (Grep tool) to find a page's exact file name, or to find related pages you
were not given. If a page you were asked for does not exist, say so and look for the page it goes by.

## What to produce

For every mechanic in your group - and every further mechanic you find those pages linking to that
belongs to your group - one entry with these fields, each answered from the page's own words:

- **Name**, and the wiki page(s) read (file names).
- **What it is**: one or two sentences.
- **What kind of thing**: a value a body holds / an effect on a body / something that happens (an
  event or action) / a rule about timing or order / a property of a skill / other (say what).
- **What it reads**: which other values or states decide its size or whether it applies.
- **What it changes**: which values or states it changes, by how much, with the wiki's own numbers
  and formulas quoted exactly.
- **How long it lasts and how it ends**: duration, what removes it, what happens at the end.
- **How it stacks**: with itself and with others of its kind - the wiki's exact rule.
- **What triggers it, and what it triggers**: "when hit", "when a spell is cast", "on end", ...
- **Limits and caps**: minimums, maximums, rounding, as the wiki states them.
- **Interactions**: every other mechanic the page says it affects or is affected by, each with the
  rule in the wiki's words. This field matters most. Be exhaustive.
- **Exceptions and anomalies** the page lists.
- **Where the wiki is unsure**: anything the page marks as unverified, estimated, disputed or
  "needs research". Quote the wording.

Then, at the end of your file:

- **Cross-cutting rules**: any general rule you met that is not about one mechanic - an order in
  which things are resolved, a rule about what counts as what, a rule about rounding.
- **Mechanics you found but did not read**, with their page names.
- **Pages you were given that do not exist** in the scrape.

## Rules

- Facts only, from pages you fetched and read. Every entry names its page file(s). Never fill a
  field from memory or from general knowledge of the game: if the page does not say, write
  "the page does not say".
- Quote numbers and formulas exactly. Do not round, simplify or "correct" them.
- Do not design, group into a model, or recommend. No "this suggests the system should ...".
- Read-only everywhere except your own results file. Do not edit any file in the Kryta repository
  other than your results file. Do not run any git command that changes anything. Do not clone the
  scrape. Do not spawn other agents.
- Do not read `docs/port/28-skill-system.md` or anything under `research/skill-mechanics/`; this
  inventory must rest on the wiki pages alone.
- Plain words, ASCII only in your file. A long file is fine; an incomplete one is not. If you run
  out of room, say exactly which pages you did not reach.

## What to return

Write the full inventory to the results file named in your task. Then reply with: the path, a
15-line summary of what you found, and the list of pages you did not reach or that did not exist.
