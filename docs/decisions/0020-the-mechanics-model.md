# 0020 - The mechanics model: the reference's model, and the game's rule where it has none

Status: taken by the owner on 2026-12-02: "if everythign is based on azerothcore, i guess theres not
much to decide now, just stay within the same boundaries and methodology".

## The question

What a body holds and how the game's mechanics change it (issue 64). The model is
`docs/port/31-mechanics-model.md`; the reference's own is its spell, aura and unit code at
`30a36ec4d` (`docs/evidence/mechanics-model/reference-1.md` to `reference-5.md`).

## The decision

The reference's model, with its parts: a definition with effects (`SpellInfo`), a use (`Spell`),
instant effects (`SpellEffects.cpp`), lasting effects with standing changes (`Aura`,
`AuraEffect`), a body that reads its modifiers when a value is needed (`Unit`), triggers (procs),
and the rules between effects. Where the game differs and the reference has no answer, the game's
documented rule is taken (`docs/port/29-mechanics-inventory.md`, `docs/game-rules.md`).

## The departures, and why

Each is the game's own rule where the reference's content is Azeroth's; the numbers are those of
the decisions table in `docs/port/31-mechanics-model.md`.

| # | the reference | here | why |
|---|---|---|---|
| 1 | dispel types, exclusivity classes and spell groups | a kind on every lasting effect, with a JSON table of each kind's rules | the game decides removal, replacement and order by kind |
| 2 | a dispel picks an aura at random | the newest is removed first | the game's rule |
| 3 | one rage pool | adrenaline, one counter for each bar slot | the game gains and spends it per skill |
| 4 | periodic ticks of each aura | regeneration and degeneration summed in pips, capped at plus or minus 10 | the game's rule |
| 7 | the school lockout | recharge and disabling per bar slot, no lockout | the game has no schools |
| 10 | seven schools and resistances | a JSON table of nested damage types, armour by type and body part | the game's types nest |
| 11 | none | morale, a percentage on base Health and Energy for the instance | `docs/game-rules.md`, E98-E100 |
| 12 | one heal and one damage event | damage, Health loss, life stealing and sacrifice as four events | skills react to one and not the others |
| 13 | threat | dropped | the enemy AI is HeroAI (owner, 2026-11-28) |
| 14 | chances added; Azeroth's caps | one JSON table of caps; chances multiply | the game's rule |

Three more, taken when what a body holds was built (2026-12-02, `game/src/Agents/Unit.rs`), each the
game's rule as `docs/evidence/mechanics-inventory/body-values.md` quotes it:

| the reference | here | why |
|---|---|---|
| a lowered maximum clamps the current value; a raised one leaves it (`Unit::SetMaxHealth`, `Unit.cpp:12003`) | the current value moves by as much as its maximum, and a living body keeps at least 1 Health | entry 2: "400 of 500 ... 430 of 530"; entry 6 for Energy |
| out-of-combat regeneration from a stat, every 2 seconds (`Player::RegenerateHealth`, `Player.cpp:2031`) | natural regeneration of 1 to 7 pips by how long the body has been calm, added to the other sources when they sum to 0 or better | entry 4 |
| none | overcast: maximum Energy held back, recovering a point every 3 seconds, alive or dead | entry 9 |

Decisions 5, 6, 8 and 9 take the reference's own shape (a value step, a stun-like standing change,
a totem-like body, a world object) and are not departures.
