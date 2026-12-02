# Brief: is each standing change good or bad for whoever carries it? (read fully first)

Context. Kryta is a Rust private server for the Guild Wars 1 client. Every skill has been written
as clauses; a lasting effect (enchantment, hex, stance, blessing, disguise, ...) lists the standing
changes it makes while it lasts. Each row of your file is one such change. HeroAI's record says of
a skill whether it is a buff or offensive; this pass says it of every standing change, so the
direction is known for every skill and not only HeroAI's 1,362.

## Your input

One file, `research/skill-census/direction/rows-N.tsv`, named in your task. Columns: row id, skill,
the lasting effect with its kind and whom it is on, the change, its value(s), what it applies to,
conditions, and the reader's note. Read every row.

## What to decide, for each row

`for_carrier`: what the change does for the creature (or place) carrying the lasting effect, read
from the row's own words:

- `helps`: the carrier is better off: "+20 armor", "damage taken reduced", "moves 33% faster",
  "can be knocked down = no", "health regeneration +3", "recharge 33% faster".
- `hurts`: the carrier is worse off: "armor -20", "moves 50% slower", "can attack = no",
  "health degeneration 1...4", "casting time twice as long", "miss chance 50%".
- `mixed`: the row itself states both, or depends on a condition stated in the row.
- `neither`: no better or worse is stated: appearance, animations, a skill set given by a disguise,
  a damage type, a scripted flag, visibility, allegiance, a display setting.
- `unclear`: the words do not say which way, and the row's note does not settle it. Say why.

Judge only from the row. Do not use what you know of the game to decide a direction the words do
not give. A degeneration on the carrier hurts it; a regeneration helps it; "maximum Health +"
helps; less of something good hurts. Experience, title points and drop rates count as helps when
they rise.

## Your output

Write `research/skill-census/direction/direction-N.tsv`: one line per row, in the same order,
`row id <TAB> for_carrier <TAB> reason` (reason may be empty for helps / hurts / neither; required
for mixed and unclear). ASCII only. Check the line count equals the input's rows. Return the summary
your task asks for.

## Rules

Write only your output file. No git command that changes anything; no other agents; no network.
