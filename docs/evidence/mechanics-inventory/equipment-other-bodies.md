# Inventory: bodies that are not characters, and what other bodies wear

Source: the scrape `frenkey-derp/scraped_wiki`, folder `pages/`. Every entry names the page file(s)
it was taken from. Text in double quotes is the wiki's own wording, with non-ASCII characters written
in ASCII (the wiki's multiplication sign as `x`, its square-root sign as `sqrt`, its dashes as `-`).
Where a field says "the page does not say", the page(s) read for that entry do not state it. Nothing
here is from memory. This file designs nothing and recommends nothing.

Notes on the scrape that affect this file:

- Redirects confirmed by fetching both and getting the same text: `Pet.html` = `Pets.html` =
  `Animal_companion.html` = `Animal_companion.1.html` = `Animal_companions.html`; `Minion.html` =
  `Minions.html`; `Hero.html` = `Heroes.html`; `Henchman.html` = `Henchmen.html`; `Hero_armor.html` =
  `Hero_armour.html`; `Boss.html` = `Bosses.html` = `Boss_aura.html` (the "boss aura" is the "Aura"
  section of `Boss.html`). `Allies.html` is empty in the scrape; `Ally.html` holds the text.
- `Minion_List.html` is the "User interface" page; only its "Minions window" section is about this
  group.
- Profession columns of several tables are icons. Their order was read from the icon titles in the
  HTML (`Hero_armor.html`, `Creature.html`).
- Footnote markers run into the numbers in the scraped text of `Level.html` ("1004" is 100 with
  footnote 4, "205" is level 20 with footnote 5, "1706" is 170 with footnote 6, "15,0007" is 15,000
  with footnote 7, "33 8" is level 33 with footnote 8). The tables below give the numbers with the
  footnotes separated.

On part 2 for this group: the brief's three routes (flat, lasting, clause) are for what a body
wears. Most entries here are about the body itself. Where an entry is a body of its own, as decision
8 of `docs/port/31-mechanics-model.md` makes spirits bodies, its route is written **body**: a body
with its own values (Health, armour, energy, level), not a modifier on another body. Terms were
looked up by name and definition in `config/flavors/Vanilla/World/skills/terms.json`.

---------------------------------------------------------------------------------------------------

# Part 1 - the inventory

## A. Animal companions (pets)

### A1. The animal companion as a body

**Pages:** `Pet.html` (= `Animal_companion.html`), `Ally.html`, `Infusion.html`.

**What it is:** "An animal companion (colloquial: pet) is an ally that can follow and fight alongside a
ranger in combat zones." "Animal companions brought by party members are allies, but not party
members." (`Ally.html`)

**What it reads:** its master's skill bar: "Pets will appear as long as their master has any of the
ranger skills Charm Animal, Comfort Animal (PvE), or Heal as One (PvE) equipped when entering a
combat zone." The zone: "A character's pet appears in instances that are not a guild hall, outpost or
town".

**What it changes / what it holds:** a level, Health, armour, a damage type and damage range (A3-A5);
"Animal companions are treated as allies, so they are unaffected by skills that affect party
members."

**How many may exist:** "Each character may have only one pet at a time, which belongs to them whether
or not they equip one of the three pet-bringing skills." "PvP-only characters start already owning a
level 20 Elder Wolf (which they can later trade), but roleplaying characters must charm their own."
Heroes: "Heroes can also tame and own pets, if you order them to activate Charm Animal while
targeting a valid animal."

**When it applies and how it ends:** appears on entering a combat zone with a pet-bringing skill on
the bar. `Charm_Animal.html`: "Even if you replace this skill with another (e.g. a mission-specific
skill such as Disarm Trap), your pet will remain with you. If you rezone and retain the replacement
skill, the pet will not zone with you." It ends as an owned body only when released at a tamer (A10).

**What it wears:** the page does not say that a pet wears anything. `Infusion.html`: "Pets are always
infused." `Pet.html`: "Animals are naturally infused against the Mursaat's Spectral Agony".

**Interactions:** "Pet attacks and shouts only work if the pet is in party range of the user."
"Heroes' pets will inherit the same combat mode as their owner, unless you manually change it after
setting the hero's behavior. Unlike heroes, you cannot control pets using flags." Pet Control panel
modes: Attack ("Attack my Target"), Guard ("Protect Me"), Heel ("Return to Me"). Naming: "/petname
<name> or /namepet <name>" ... "Pet names must be 3 to 12 characters and may only consist of letters
and (non-consecutive) spaces." "Pets controlled by heroes cannot be named."

**Exceptions and anomalies:** "Anomaly. A pet in Heel mode will be changed back to Guard mode after
zoning." "Bug. A pet returning from Attack mode to Heel mode after its target is killed actually
behaves as in Guard mode". "Anomaly. When riding Junundu in the Desolation, pets immediately die upon
entering the wurm and are resurrected at your location once you exit. They continue to gain
experience. The exception is in the Gate of Desolation mission, pets receive their own wurm, but
cannot use skills."

### A2. Pet level and experience

**Pages:** `Pet.html`, `Zaishen_Menagerie_Grounds.html`, `Hard_mode.html`.

**What it is:** the pet's level, grown by experience.

**What it reads:** experience earned in combat.

**What it changes:** "Like all creatures, pets gain experience, to a maximum level of 20. Their
appearance is based on which species of charmable animal they are and their level, which determines
their size." Level decides base armour and Health (A3) and base damage (A5).

**When it applies:** "Animal companions earn experience during combat, even while dead and out of range
of the party." "A pet can gain experience even while its owner is dead, and thus achieve a higher level
than its owner (though it can be easily surpassed)." "Dead pets will still gain XP even when out of
compass range, provided they are less than 6 levels higher than the foes."

**Limits:** "Like player characters, their level is capped at level 20." "Charmable animal levels are
not affected by hard mode." (`Hard_mode.html`)

**Where the wiki is unsure:** "Like all creatures, their experience gain scales with their level.
[verification requested]" "They do not earn the bonus experience from missions, quests, or experience
scrolls. [verification requested]" "Some players believe that pets share experience earned with other
pets in the party; however, no one has offered experimental evidence one way or the other.
[verification requested]" `Zaishen_Menagerie_Grounds.html`: "All charmable animals of the same species
are members of the same party and will thus share experience for the purposes of death leveling."

**Anomaly:** "Pets grow in size as they level up, but the difference only displays after changing
zones."

### A3. Pet armour and Health

**Pages:** `Pet.html`, `Charmable_animal.html`.

**What it changes:** "Animals have base armor rating of level*3+20 and base health of level*20+80.
Thus all level 20 pets have 80 armor rating. Amount of health also depends on pet's evolution; a table
below shows the health of level 20 evolved pet."

| Evolution | Hearty | Playful | Elder | Aggressive | Dire |
|---|---|---|---|---|---|
| Health | 540 | 510 | 480 | 450 | 420 |

Evolution modifiers to Health (the "Evolution effects" table, A4): Dire -60, Aggressive -30,
"Unevolved" base, Elder base, Playful +30, Hearty +60.

**Interactions:** "Beast Mastery shouts specifically affect the pet's speed, armor rating, health, or
damage." "The pet's evolution and level, as well as the owner's rank in the ranger attribute Beast
Mastery, determine base damage and health."

**Hard mode:** `Charmable_animal.html` (of wild charmable animals): "Even though still remaining their
base level, their armor is increased to 100-101 in HM."

**Where the wiki is unsure:** the "Evolution effects" table is under the banner "This info is a
temporary placemarker in place of official information. Use at your own discretion. Caveat lector."

### A4. Pet evolution

**Pages:** `Pet.html`, `Zaishen_Menagerie_Grounds.html`.

**What it is:** "A pet automatically evolves as it levels up, and its specific evolution depends on the
kind of fighting it gains experience from. Average evolutions go from Unevolved to Elder, but pets
usually evolve from the defensive Playful to Hearty or from the offensive Aggressive to Dire."

**What it reads:** the pet's damage dealt to damage received ratio, by level band.

**What it changes:** Health and damage:

| Evolution | Health | Damage |
|---|---|---|
| Dire | -60 | +15% |
| Aggressive | -30 | +5% |
| "Unevolved" | base | base |
| Elder | base | base |
| Playful | +30 | -5% |
| Hearty | +60 | -15% |

Evolution chart (level 3-10 -> level 11-14 -> level 15+), every row as the page gives it:

| Level 3-10 | -> Level 11-14 | -> Level 15+ |
|---|---|---|
| high damage dealt to damage received ratio | Aggressive; high damage dealt to damage received ratio | Dire |
| (same row) | Aggressive; low damage dealt to damage received ratio (1) | Elder |
| low damage dealt to damage received ratio | Playful; high damage dealt to damage received ratio (1) | (Elder, footnote 1) |
| (same row) | Playful; low damage dealt to damage received ratio | Hearty |
| no damage dealt or received | None (2); no damage dealt or received | None |
| (same row) | None; low to high damage dealt to damage received ratio | Hearty |

The scraped table's cells, in order: "None / high damage dealt to damage received ratio -> Aggressive /
high damage dealt to damage received ratio -> Dire / low damage dealt to damage received ratio1 ->
Elder / low damage dealt to damage received ratio -> Playful / high damage dealt to damage received
ratio1 -> / low damage dealt to damage received ratio -> Hearty / no damage dealt or received -> None2
/ no damage dealt or received -> None / low to high damage dealt to damage received ratio -> Hearty".
The footnote texts 1 and 2 of this chart are not in the scraped text; the page says below it: "In the
wild, it is difficult to evolve an aggressive pet into an elder [verification requested] and nearly
impossible to evolve a playful one into an elder."

**Ends:** "Pets cannot be retrained, but if a player wants a different evolution, they may charm the
same one again or request one of a specific evolution at the Zaishen Menagerie Grounds."

**Where the wiki is unsure:** "This info is a temporary placemarker in place of official information."
"Some reports indicate that it is possible to evolve mid-level pets into Elder pets, but there is not
much data available." "The pet's evolution may also be affected by the damage dealt to its owner."
"Heroes' pets evolve in the same way." "Bug. Sometimes when a pet evolves, its name will not update
until it is reset with the /petname (or /namepet) command." "Bug. Striders might be bugged so that
they do not evolve into aggressive/dire as of 2014 and stay unevolved, even when death-leveled."

**Menagerie tiers** (`Pet.html`, `Zaishen_Menagerie_Grounds.html`), every row:

| Tier | Minimum level | Evolution requirement | Unlocked pets |
|---|---|---|---|
| 1 | n/a | n/a | Level 5 unevolved |
| 2 | 12 | n/a | Level 12 unevolved |
| 3 | 12 | evolved (1) | Level 12 evolved |
| 4 | 15 | n/a | Level 15 Elder (2) |
| 5 | 15 | evolved | Level 15 evolved |
| 6 | 20 | n/a | Level 20 Elder |
| 7 | 20 | evolved | Level 20 evolved |

"1 Aggressive and Playful (levels 12 to 14) or Aggressive, Dire, Hearty and Playful (levels 15 to
20)." "2 Same stats as unevolved."

### A5. Pet damage

**Pages:** `Pet.html`, `Beast_Mastery.html`, `Critical_hit.html`.

**What it reads:** level, owner's Beast Mastery, evolution. "The multiplier for a pet's base damage is
determined by its level and its owner's Beast Mastery. Species makes no difference."
`Beast_Mastery.html`: "The pet's base damage also increases with rank in the same way that mastering a
weapon attribute does; see Damage calculation and pet damage for details." "Each rank of Beast Mastery
increases the pet's chance to land a critical hit by about 1% (if both attacker and target are level
20)."

**What it changes:** "The values stated below do not take into account the 33% damage boost in PvE"
(level 20 pet, Beast Mastery 12):

| Evolution | Hearty | Playful | Elder | Aggressive | Dire |
|---|---|---|---|---|---|
| Damage range | 15-35 | 17-? | 17-41 | 18-? | 20-46 |
| Non-critical damage range (1) | 15-25 | 17-27 | 17-29 | 18-30 | 20-32 |
| Estimated critical damage range | 21-35 | 24-38 | 24-41 | 25-42 | 28-46 |
| Observed critical damage range | ?-35 | ?-? | ?-41 | ?-? | 26-46 |
| Average (mean) damage (2) | 21.1 | ? | 24.4 | ? | 28.1 |

"1 As mentioned in Wynn's dialogue." "2 Average damage is based on the data in this thread." "Note:
Damage is calculated for 12 Beast Mastery and a level 20 animal companion".

**Critical hits:** "Pets can inflict critical hits, but unlike weapons, they do not inflict maximum
damage before the multiplier. The damage multiplier for an animal companion's critical hits is not
known, but is suspected to be approximately sqrt2 (~141%) before rounding." `Critical_hit.html`:
"Anomaly. Critical hits do not cause Animal companions and minions to hit for maximum damage, but they
do get the same bonus factor (1.414...)."

**Damage type:** "Pets are mostly identical aside from their physical appearance. Their main difference
lies in their damage type, which is either slashing or piercing damage, except for the Hound of
Balthazar, which deals fire damage." Every species, by type:

- Slashing: Albino Rat (1), Black Bear, Black Moa, Black Wolf, Crocodile (1), Hyena, Iguana (1), Jahai
  Rat, Jingle Bear, Lion, Lioness, Lurker, Lynx, Melandru's Stalker, Moss Spider, Panda, Polar Bear,
  Racing Beetle, Reef Lurker, Tiger, Warthog (2), White Tiger, White Wolf, Wolf.
- Piercing: Black Widow, Crane (3), Dune Lizard, Flamingo (3), Moa Bird (3), Mountain Eagle (3, 4),
  Phoenix (3), Rainbow Phoenix (3, 4), Raven (4), White Crab (4), White Moa (4), White Jingle Moa (4).
- Fire: Hound of Balthazar.
- Notes: "1 These pets deal piercing damage when unevolved." "2 The warthog deals blunt damage when
  unevolved." "3 These pets deal slashing damage when unevolved." "4 These pets deal slashing damage
  when evolved to Dire."

**Profession (for There Can Be Only One / Amateur Hour):** Warrior: Hound of Balthazar, Wolf. Ranger:
every other species listed (Albino Rat, Black Bear, Black Moa, Black Widow, Black Wolf, Crane,
Crocodile, Dune Lizard, Flamingo, Hyena, Iguana, Jahai Rat, Jingle Bear, Lion, Lioness, Lurker, Lynx,
Melandru's Stalker, Moa Bird, Moss Spider, Mountain Eagle, Panda, Phoenix, Polar Bear, Racing Beetle,
Rainbow Phoenix, Raven, Reef Lurker, Tiger, Warthog, White Crab, White Jingle Moa, White Moa, White
Tiger, White Wolf); the page also lists "'I Will Avenge You' Warriors' Elder Wolves", "Master of
Interrupts' Elder Wolf" and "Squeakers" in this table. "Based on Amateur Hour and There Can Be Only
One."

**Exceptions:** "The Black Bear deals less damage per second than all other pets, because it routinely
stops to activate its Brutal Mauling attack skill".

### A6. Pet PvE damage modifiers (33% / 33%)

**Pages:** `Pet.html`, `Pet_attack.html`.

**What it changes:** "In PvE they take 33% less damage and deal 33% more damage compared to a regular
ally. The damage increase applies to the pet's base damage, bonus damage from pet attacks, and other
sources, such as Splinter Weapon." "Animals ... have a 33% damage reduction in PvE (since the August 6,
2009 update)." `Pet_attack.html`: "All damage from pet attacks (bonus damage but also regular damage in
the particular case of Melandru's Assault) benefit from the 33% damage boost of pets in PvE".

**When:** in PvE, always. **Stacking:** the page does not say.

### A7. Pet movement and attack speed

**Pages:** `Pet.html`.

**What it changes:** "All pets move 25% faster than regular NPCs, except the Moss Spider, Racing Beetle
and Tiger. The Racing Beetle compensates by having a higher attack speed. This bonus is not counted
against their max movement or attack speed." "Although pets are subject to usual AI issues, they have
a faster movement or attack speed to compensate."

**Limits:** "not counted against their max movement or attack speed".

### A8. Pet death, corpse, and the owner's disabled skills

**Pages:** `Pet.html`, `Beast_Mastery.html`, `Death_Penalty.html`, `Exploitable_corpse.html`.

**What it is:** "Like all creatures in the game, animal companions die when they reach 0 health."

**What it changes:** "Dead pets do not leave exploitable corpses and do not appear as grey dots on the
compass." `Exploitable_corpse.html`: "Players killed by Unyielding Aura (PvP), and pets leave
pre-exploited corpses." Two effects at death: "In PvP-arenas where their owner can suffer Death
Penalty, the pet suffers 15% Death Penalty." "In PvE and in PvP-arenas where their owner can suffer
Death Penalty, the owner's skills are disabled for 10...4...3 seconds based on their rank in Beast
Mastery. The exception to this is when the owner is not primary or secondary ranger (i.e., before they
choose their secondary profession)."

Owner's skills disabled after the pet dies (seconds), by Beast Mastery rank:

| BM | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| s | 10 | 10 | 9 | 9 | 8 | 8 | 7 | 7 | 6 | 6 | 5 | 5 | 4 | 4 | 3 | 3 | 3 | 2 | 2 | 1 | 1 |

`Beast_Mastery.html`: "Skills are only disabled in PvP-arenas where the owner can suffer Death Penalty
and in all forms of PvE (except for non-Ranger primaries who have yet to choose a secondary profession,
and for characters in pre-searing)." "Anomaly. The attribute's in-game description does not mention
this effect." `Pet.html` notes: "For characters and heroes in zones without Death Penalty or who are
not primary nor secondary rangers, skills are not disabled when their pet dies."
`Death_Penalty.html`: "Pets in PvP suffer DP, but not those in PvE." "Death Penalty does not affect
PvE enemies, minions, spirits, or pets (with some exceptions), though pets can accumulate Death Penalty
in PvP."

**Ends (resurrection):** "Dead pets can be resurrected using Comfort Animal, Revive Animal, or Heal as
One; after a wipe, they also resurrect with the owner at resurrection shrines." (A9.)

**Interactions:** `Pet.html` lists Signet of Sorrow: "Recharges instantly if target foe is near a
corpse or has a dead pet." `Comfort_Animal.html`: "Anomaly. If this skill is cast at the exact moment
of your pet's death, the pet will be resurrected without any of your skills being disabled."

### A9. Pet resurrection and healing (Comfort Animal, Revive Animal, Heal as One)

**Pages:** `Comfort_Animal.html`, `Revive_Animal.html`, `Heal_as_One.html`, `Pet.html`.

**What it changes:** Comfort Animal: "You heal your animal companion for 20...87...104 Health. If your
companion is dead, it is resurrected with 10...48...58% Health. If you have Comfort Animal equipped,
your animal companion will travel with you." Comfort Animal (PvP): "Your pet gains 20...87...104
Health. Resurrects your pet (10...48...58% Health.)" Revive Animal: "Resurrects all nearby allied
pets (10...77...94% Health)." Heal as One: "(15 seconds.) Your pet's attacks steal 1...16...20
Health. Initial effect: heals you and your pet for 20...87...104; resurrects your pet (50% Health) if
dead. If you have this equipped, your pet will travel with you." Heal as One (PvP): "Heals you and your
pet for 25...121...145. If your pet is dead, it is resurrected with 50% Health. No effect if neither
you nor your pet are below 75% Health."

**Limits and anomalies:** Comfort Animal: "This skill's maximum range is slightly larger than compass
range." "Anomaly. Using this skill without a pet will still use the energy and return the message 'Your
pet is out of range.'" "Anomaly. This skill bypasses the effects of Frozen Soil". Revive Animal: "The
range for this skill is much shorter than the resurrection range of Comfort Animal and one must
practically stand on the dead pet for it or others to revive". Heal as One: "The life stealing effect
is applied first, and therefore has an effect only if your pet is alive at casting." "This skill can be
activated without having a pet. It then acts as a simple self heal."

### A10. Charming and releasing a pet

**Pages:** `Charm_Animal.html`, `Pet.html`, `Pet_tamer.html`, `Charmable_animal.html`.

**What it reads:** whether the user has a pet, the target's kind and level. "You cannot charm an
animal that is more than 4 levels above you." "This skill will activate only if you do not have an
animal companion and the target is a charmable animal." "It can target friendly and hostile
creatures, but not allies nor animals already charmed to be pets."

**What it changes:** "If the pet is alive when the skill finishes activating, the animal becomes
friendly and bound to the character as their companion." `Charmable_animal.html`: "Nearly all
charmable animals are hostile, but remain passive until they take damage or life steal, are targeted
by a skill that can target a foe, or an attempt to charm them occurs."

**Ends:** `Pet_tamer.html`: "Once an animal is charmed, this is the only way to get rid of a pet.
Before acquiring a new pet, the old one must be given to a pet tamer. The pet must be present (i.e.,
Charm Animal equipped) to be released." "If the pet is level 20 when given away, player will receive
100. Pet tamer gives no gold if the pet is below level 20 or was summoned by the Zaishen Trainer
Captain." `Pet.html`: "If the animal is at level 20 and was charmed outside the Menagerie, tamers will
pay 100 for them." "If a pet named by the player is released to a tamer, the next charmable animal
that character charms will use the same name."

**Anomaly:** "Although technically considered a pet, occasionally a charmed animal will retain the red
wording associated with a hostile enemy just after completing the charm animal skill." Trivia: "Before
the Fourth Anniversary Update, you could charm animals of any level."

### A11. Pet attack (the buff on the pet)

**Pages:** `Pet_attack.html`.

**What it is:** "A pet attack provides a buff on your animal companion, which activates on its next
attack, unlike other attack skill types. The buff lasts ten seconds, which is not listed in skill
descriptions. You must have a pet with you to activate them."

**Stacking:** "You can only have one pet attack buff on your pet at a time."

**Ends:** on the pet's next attack, or after ten seconds. "Successful Clumsiness will not remove the
pet attack buff."

**Interactions:** "It is not possible to interrupt a pet attack by interrupting the owner, one needs to
interrupt the pet directly". "The buff effect applied by Pet attacks is not considered an attack skill,
and as such Strength and skills such as Anthem of Weariness do not trigger. However, activating a pet
attack is considered as using an attack skill for the purpose of Zealous Anthem and Anthem of Fury, and
pet attacks are melee attacks on the skillbar for the purpose of skills such as Defensive Stance or
Deadly Paradox." "Anomaly. Using a pet attack while enchanted with Assassin's Remedy doesn't remove a
condition." "They are not considered shouts, however, and will not interact with Echoes."

---------------------------------------------------------------------------------------------------

## B. Minions

### B1. The minion as a body

**Pages:** `Minion.html` (= `Minions.html`), `Ally.html`, `Summoned_creature.html`, `Fleshy.html`,
`Infusion.html`, `Death_Penalty.html`.

**What it is:** "A minion is an animated undead NPC created by a Necromancer skill, usually from an
exploitable corpse." "Minions are considered summoned allies (not party members) bound to the
Necromancer."

**What it holds:** "Minions have energy, even though they don't use it." "They can gain experience and
level up." Level is set by the creating skill and Death Magic (B4).

**Traits:** "Minions are not fleshy, except Flesh Golems." "They are not infused." "They can be
knockdowned." "They can be affected by environment effects such as Fount Of Maguuma and Aura of the
Bloodstone." "They will teleport with their master when using a teleporter, but they are not
teleported during cinematics." Counters: "They take double damage from holy damage." "They are
affected by anti-summon skills." "They never use skills". "They do not flee from area of effect
damage." `Death_Penalty.html`: Death Penalty does not affect "minions".

**What it wears:** the page does not say a minion wears anything.

**AI:** "Minions will usually follow their master, except if a foe enters their Danger Zone or their
master attacks a foe, in which case they will prioritize attacking this foe, not retreating from battle
until it dies, regardless of their master's actions." "Minions do not consider skills, even offensive
spells, as 'attacks'. They also will not attack when a target is called."

**Ends:** decomposition (B3), death, or the master's death (B6). `Minion_master.html`: "Dying minions
trigger the energy bonus from Soul Reaping".

**Other:** "Minions, like Spirits, do not count as foes during vanquishes." "In PvP, minions appear as
green triangles on the compass just before they become masterless." `Experience.html`: "You do not gain
experience for killing summoned allies (such as minions or spirits)".

### B2. Minion armour and Health

**Pages:** `Minion.html`, `Bone_Horror.html`, `Bone_Fiend.html`, `Bone_Minion.html`,
`Flesh_Golem.html`, `Jagged_Horror.html`, `Shambling_Horror.html`, `Vampiric_Horror.html`,
`Candy_Golem.html`, `Celestial_Horror.html`.

**What it changes:** `Minion.html`: "They have an armor rating of 3.75 x level + 5, which would give
them an armor rating of 80 at level 20. Bone Fiends are an exception to this, which instead have an
armor of 2.84 x level + 3.1, which would give them an armor rating of 60 at level 20". "Minions are
usually below level 14-18 even with maximum investment, and as such will usually have a lower armor
rating." Per minion page:

- Bone Horror: "Like most creatures, Bone Horrors have levelx20 + 80 health, and approximately
  levelx3.75+5 armor rating (rounded half to even)." Levels "1...23".
- Bone Fiend: "Like most creatures, Bone Fiends have levelx20 + 80 health." "Bone Fiends have
  approximately 2.84xlevel + 3.1 armor rating (rounded half to even)." Levels "1...23".
- Bone Minion: "Like most creatures, Bone Minions have levelx20+80 health." "Bone Minions have
  approximately 2.9xlevel + 1.25 armor rating." Levels "0...17".
- Flesh Golem: "Flesh Golems use the standard health formula: 20xlevel + 80." "Flesh Golems have an
  armor rating of 3.75xlevel + 5 (rounded half to even)." Levels "3...34".
- Jagged Horror: "Like most creatures, Jagged Horrors have levelx20+80 health." "approximately
  levelx3.75+5 armor rating (rounded half to even)". Levels "0...21".
- Shambling Horror: "standard health (levelx20+80), and approximately levelx3.75+5 armor rating
  (rounded half to even)." Levels "1...23".
- Vampiric Horror: "standard health (levelx20+80) and approximately levelx3.75+5 armor rating (rounded
  half to even)." Levels "1...23".
- Candy Golem: level "20"; "They deal roughly 41-105 damage against a target with 60 armor rating,
  have 480 health and 80 armor rating."
- Celestial Horror: level "25"; "Celestial Horrors deal roughly 26-69 damage against a target with 60
  armor rating, have 580 health and 99 armor rating."

Data tables (Death Magic rank of the creator -> level, damage vs. AR 60, Health, AR), every column:

Bone Horror

| DM | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 10 | 11 | 12 |
| Dmg vs AR 60 | 1 | 1-2 | 2-5 | 3-7 | 3-9 | 4-11 | 5-12 | 6-15 | 8-22 | 9-23 | 10-27 |
| Health | 100 | 120 | 140 | 160 | 180 | 200 | 220 | 240 | 280 | 300 | 320 |
| AR | 9 | 12 | 16 | 20 | 24 | 28 | 31 | 35 | 42 | 46 | 50 |

| DM | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 |
| Dmg vs AR 60 | 11-31 | 12-34 | 13-35 | 13-41 | 15-43 | 17-49 | 18-52 | 20-56 | 21-59 | 22-65 | 23-69 |
| Health | 340 | 360 | 380 | 400 | 420 | 440 | 460 | 480 | 500 | 520 | 540 |
| AR | 54 | 58 | 61 | 65 | 69 | 72 | 76 | 80 | 84 | 88 | 92 |

Bone Fiend

| DM | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 10 | 11 | 12 |
| Dmg vs AR 60 | 1 | 1-3 | 2-4 | 3-5 | 3-9 | 4-11 | 5-13 | 6-16 | 8-22 | 9-24 | 10-28 |
| Health | 100 | 120 | 140 | 160 | 180 | 200 | 220 | 240 | 280 | 300 | 320 |
| AR | 6 | 9 | 12 | 14 | 17 | 20 | 23 | 26 | 32 | 34 | 37 |

| DM | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 |
| Dmg vs AR 60 | 11-30 | 12-35 | 13-36 | 14-41 | 15-44 | 17-49 | 18-52 | 20-56 | 21-59 | 22-65 | 23-69 |
| Health | 340 | 360 | 380 | 400 | 420 | 440 | 460 | 480 | 500 | 520 | 540 |
| AR | 40 | 43 | 46 | 49 | 51 | 54 | 57 | 60 | 63 | 66 | 69 |

Bone Minion

| DM | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 0 | 1 | 2 | 2 | 3 | 4 | 5 | 6 | 6 | 7 | 8 |
| Dmg vs AR 60 | 0 | 1 | 1-2 | 1-2 | 1-3 | 2-4 | 2-6 | 3-8 | 3-8 | 3-9 | 4-11 |
| Health | 80 | 100 | 120 | 120 | 140 | 160 | 180 | 200 | 200 | 220 | 240 |
| AR | 1 | 4 | 7 | 7 | 10 | 13 | 16 | 19 | 19 | 22 | 25 |

| DM | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 9 | 10 | 10 | 11 | 12 | 13 | 14 | 14 | 15 | 16 | 17 |
| Dmg vs AR 60 | 5-12 | 6-15 | 6-15 | 6-16 | 7-19 | 7-21 | 8-23 | 8-23 | 9-25 | 10-27 | 11-29 |
| Health | 260 | 280 | 280 | 300 | 320 | 340 | 360 | 360 | 380 | 400 | 420 |
| AR | 27 | 30 | 30 | 33 | 36 | 39 | 42 | 42 | 45 | 48 | 51 |

Flesh Golem

| DM | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 3 | 4 | 6 | 7 | 9 | 10 | 12 | 13 | 15 | 16 | 18 |
| Dmg vs AR 60 | 5-10 | 8-16 | 10-19 | 12-27 | 16-34 | 19-42 | 23-46 | 26-50 | 32-69 | 34-74 | 39-89 |
| Health | 140 | 160 | 200 | 220 | 260 | 280 | 320 | 340 | 380 | 400 | 440 |
| AR | 16 | 20 | 28 | 31 | 39 | 42 | 50 | 54 | 61 | 65 | 72 |

| DM | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 19 | 21 | 22 | 24 | 25 | 26 | 28 | 29 | 31 | 32 | 34 |
| Dmg vs AR 60 | 41-96 | 50-105 | 53-110 | 54-124 | 56-126 | 58-131 | 67-144 | 72-153 | 76-158 | 85-171 | 94-184 |
| Health | 460 | 500 | 520 | 560 | 580 | 600 | 640 | 660 | 700 | 720 | 760 |
| AR | 76 | 84 | 88 | 95 | 99 | 102 | 110 | 114 | 121 | 125 | 132 |

Jagged Horror

| DM | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
| Dmg vs AR 60 | 0 | 1 | 1-2 | 2-3 | 2-5 | 3-5 | 4-6 | 4-8 | 4-9 | 6-11 | 6-17 |
| Health | 80 | 100 | 120 | 140 | 160 | 180 | 200 | 220 | 240 | 260 | 280 |
| AR | 5 | 9 | 12 | 16 | 20 | 24 | 28 | 31 | 35 | 39 | 42 |

| DM | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 |
| Dmg vs AR 60 | 7-18 | 8-22 | 9-25 | 10-27 | 11-32 | 13-35 | 14-41 | 16-43 | 17-49 | 21-52 | 22-58 |
| Health | 300 | 320 | 340 | 360 | 380 | 400 | 420 | 440 | 460 | 480 | 500 |
| AR | 46 | 50 | 54 | 58 | 61 | 65 | 69 | 73 | 77 | 81 | 85 |

Shambling Horror (the second table's damage row is headed "AR 60" in the scrape)

| DM | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 10 | 11 | 12 |
| Dmg vs AR 60 | 1 | 1-2 | 1-4 | 2-4 | 3-5 | 3-6 | 4-11 | 5-12 | 6-17 | 7-20 | 8-21 |
| Health | 100 | 120 | 140 | 160 | 180 | 200 | 220 | 240 | 280 | 300 | 320 |
| AR | 9 | 12 | 16 | 20 | 24 | 28 | 31 | 35 | 42 | 46 | 50 |

| DM | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 |
| Dmg vs AR 60 | 10-26 | 11-29 | 12-33 | 13-36 | 15-39 | 16-46 | 18-51 | 19-56 | 21-61 | 22-64 | 24-69 |
| Health | 340 | 360 | 380 | 400 | 420 | 440 | 460 | 480 | 500 | 520 | 540 |
| AR | 54 | 58 | 61 | 65 | 69 | 72 | 76 | 80 | 84 | 88 | 92 |

Vampiric Horror

| DM | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 10 | 11 | 12 |
| Dmg vs AR 60 | 1 | 1-3 | 2-5 | 3-7 | 3-9 | 4-8 | 5-10 | 7-14 | 8-23 | 9-24 | 11-26 |
| Health | 100 | 120 | 140 | 160 | 180 | 200 | 220 | 240 | 280 | 300 | 320 |
| AR | 9 | 12 | 16 | 20 | 24 | 28 | 31 | 35 | 42 | 46 | 50 |

| DM | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Level | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 |
| Dmg vs AR 60 | 11-30 | 12-31 | 13-35 | 15-42 | 15-44 | 17-47 | 19-50 | 21-56 | 21-59 | 22-65 | 23-69 |
| Health | 340 | 360 | 380 | 400 | 420 | 440 | 460 | 480 | 500 | 520 | 540 |
| AR | 54 | 58 | 61 | 65 | 69 | 72 | 76 | 80 | 84 | 88 | 92 |

**Rounding:** "rounded half to even" for the armour formulas, as quoted above.

### B3. Minion decomposition (Health degeneration over time)

**Pages:** `Minion.html`, `Minion_master.html`, `Celestial_Horror.html`.

**What it changes:** "They suffer increasing health degeneration that mimics decomposition, starting
at 1 pip at creation and increasing by 1 pip every 20 seconds." "Although this is capped to 10 pips,
their inherent degeneration appears to be able to increase indefinitely (nullifying attempts to use
health regeneration after time)." "For example, at level 18, minions will live for 1 minute 24 seconds
before dying due to decomposition." `Minion_master.html`: "They have natural health degeneration,
which gets worse as time progresses." `Celestial_Horror.html`: "They also suffer from usual minion
decomposition rate".

**Limits:** "capped to 10 pips" for the displayed degeneration; the wiki's words for the rest as above.

**Ends:** the minion dies.

**Anomaly:** "A minion will regain full health and stop degenerating health for a couple of seconds if
it is forced masterless. This may be a visual bug, as the minions die before their health reaches 0
after this occurs."

### B4. Minion offence

**Pages:** `Minion.html`, `Bone_Fiend.html`, the minion pages, `Critical_hit.html`.

**What it changes:** "Melee minions attack once per 3.10 seconds and Bone Fiends attack once per 1.86
seconds." "The minion's auto-attack damage is based on some kind of attribute that is based on level."
"Wail of Doom reduces their damage by a large amount whereas Heroic Refrain increases their damage."
`Bone_Fiend.html`: "They attack once per 1.86 seconds (which is the usual 3.10 of other minions with
40% IAS) and inflict piercing damage." "Their attack range is half that of a longbow." "A level 20
Bone Fiend, attacking a level 20, 60 armor target, has an observed non-critical damage range of
20-40." Damage types: Bone Horror blunt; Bone Fiend piercing; Bone Minion blunt; Flesh Golem slashing;
Jagged Horror blunt, "inflict bleeding for 25 seconds"; Shambling Horror slashing; Vampiric Horror
blunt. `Bone_Horror.html`: "Level 18 Bone Horrors deal 17-49 damage, including both critical and
non-critical hits, against a 60 armor rating target, with a mean damage of 27.5, and a damage per
second of 8.7." "Level 21 Bone Horrors deal 21-59 damage ... with a mean damage of 35.5, and a damage
per second of 11.2."

**Critical hits:** "Anomaly. Critical hits do not cause minions to hit for maximum damage. They do
however get the bonus damage factor (1.414...)".

**Profession (There Can Be Only One / Amateur Hour):** Bone Horror, Flesh Golem, Jagged Horror,
Shambling Horror, Vampiric Horror: "the game regards them as primary Necromancers". Bone Fiend:
"primary Rangers". Bone Minion: "primary Warriors".

### B5. Minion control limit

**Pages:** `Minion.html`, `Death_Magic.html`, `Minion_master.html`, `Celestial_Horror.html`,
`Ebon_Vanguard_Assassin_Support.html`.

**What it reads:** the master's Death Magic rank. "Without Death Magic, you can control no more than
two undead servants. For every two ranks of Death Magic, you can control one additional undead
servant." (`Death_Magic.html`, in-game description)

| Death Magic | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Maximum minions | 2 | 2 | 3 | 3 | 4 | 4 | 5 | 5 | 6 | 6 | 7 | 7 | 8 | 8 | 9 | 9 | 10 | 10 | 11 | 11 | 12 |

**What it changes:** "When a character creates more minions than they can manage, the lowest health
minions will die to balance the number."

**When it applies:** "Anomaly. The minion control limit is only checked when a new minion is
acquired." "A drop in rank will not kill any excess minions (e.g. due to Weakness), until the character
creates more (which is when the game checks to see if the limit has been exceeded)."

**Per-kind limits:** Flesh Golem: "each character can only have one existing at a time" (`Minion.html`);
Animate Flesh Golem: "You can have only one flesh golem at a time." Candy Golem: "each character can
only have one existing at a time." Celestial Horror: "each primary Necromancer can only have one
existing at a time"; "They are subject to the minion cap imposed by their owner's rank in Death Magic
and will become masterless if their summoner dies." (`Celestial_Horror.html`)

**Exceptions:** "Anomaly. Though Ebon Vanguard Assassin Support does not count towards the minion cap,
summoning one will cause the game to check the players minion control limit." (`Minion.html`; on
`Ebon_Vanguard_Assassin_Support.html` as a Bug: "potentially destroying any minions over the limit.")
`Minion_master.html`: "Necromancers can maintain 11 minions by combining Masochism and a Superior Rune
of Death Magic to reach a rank of 18." "Since Ritualists are limited to rank 12, they can usually manage
8 minions (or 9 if they use Masochism)." Trivia: "Up until the April 26, 2006 update, there was no
limit to the number of minions that could be controlled by one character."

### B6. Masterless minions (the master dies)

**Pages:** `Minion.html`, `Minion_master.html`, `Anti-summon.html`, `Ally.html`,
`Shambling_Horror.html`, `Vampiric_Horror.html`.

**What it changes:** "In various occurrences, notably if the Necromancer dies, the minions become
hostile to all creatures (except other minions that became hostile at the same time), including the
party, a state referred to as 'masterless'. These minions remain masterless even if the former master
is resurrected." `Minion_master.html`: "the death of a minion master is always a risk to the whole
party since the minions are set loose and will attack everything in sight." Verata's Aura /
Verata's Gaze (`Anti-summon.html`): "Become master of all hostile undead servants in the area. End
effect: your undead servants become masterless." / "Make target undead servant masterless. If it is
already masterless, you become its master." `Shambling_Horror.html`: "If the Shambling Horror has no
master, no Jagged Horror is spawned upon death." `Vampiric_Horror.html`: "Vampiric Horrors will not
provide healing if they are masterless."

**Anomalies:** "Minions who are enchanted before being turned masterless will keep their enchantments
but the effects of the enchantment vary depending on the skill itself (example: Jagged Bones will not
spawn another minion, however, Vigorous Spirit will heal the minion every time it auto-attacks).
Minions who are hexed and become allied will keep their hexes and trigger the hex effects. Shouts will
also trigger on them after turning hostile". "Bug. Minions set free before a cinematic will often run
free".

### B7. Per-minion rules (what a kind adds to the body)

**Pages:** `Minion.html`, `Flesh_Golem.html`, `Animate_Flesh_Golem.html`, `Shambling_Horror.html`,
`Jagged_Horror.html`, `Vampiric_Horror.html`, `Celestial_Horror.html`, `Candy_Golem.html`.

- Flesh Golem: "Unlike other minions, a Flesh Golem is considered fleshy: it is affected by all
  conditions and leaves an exploitable corpse." "Their size increases by their level."
- Shambling Horror: "Upon death, a Jagged Horror will spawn where the Shambling Horror fell. Two will
  spawn if the Shambling Horror was enchanted with Jagged Bones." "Despite their appearance, Shambling
  Horrors are not fleshy creatures."
- Jagged Horror: "Jagged Horrors spawn immediately at the same location upon the death of the
  Shambling Horror, a minion enchanted with Jagged Bones or both." "A Jagged Horror that dies while
  enchanted with Jagged Bones will automatically spawn another Jagged Horror in its place."
- Vampiric Horror: "When one of them does damage, the creature who controls them is healed by the same
  amount." "Skills that increase the damage of this minion, such as Splinter Weapon, also serve to
  increase the healing this minion gives."
- Celestial Horror: "Their melee attacks steal 25 health and 3 energy when they hit, which all party
  members also gain."
- Candy Golem: "This minion has the same size and model as the Miniature Mad King's Guard."

### B8. The minions window

**Pages:** `Minion_List.html` (the "User interface" page), `Summoned_creature.html`.

**What it is:** "The minions window (referred to as Minion List in the control options) is a window
that lists minions and spirits controlled by the player, in chronological order." "The names of
minions and spirits will change from white to gray when they are outside the party area of your player
character." The compass "displays ... allied minions/pets/spirits as green triangles, and neutral
minions as gray circles."

---------------------------------------------------------------------------------------------------

## C. Spirits

### C1. The spirit as a body

**Pages:** `Spirit.html`, `Fleshy.html`, `Death_Penalty.html`, `Summoned_creature.html`.

**What it is:** "Spirits are a type of summoned creature that are created by Rituals, certain monster
skills, or that appear as a hostile creature during particular missions, quests, or in the Depths of
Tyria." "Spirits are allies, not party members; they are not affected by party skills such as 'Watch
Yourself!'."

**Core properties:** "Non-fleshy." "Attacks deal armor-ignoring damage."

**Immunities:** "Enchantments, hexes, the passive effects of other spirits, weapon spells, wards, and
all conditions-except burning." "Cannot be targeted by hex or enchantment spells, even if those spells
have an initial effect separate to the Hex or Enchantment that would otherwise affect them (i.e. Icy
Veins or Magnetic Surge)." "All forms of healing, including Divine Favor." "Skills which cause the
target to gain health will work on spirits, including Spirit's Gift and Spirit Boon Strike." "Skills
with a healing component cannot target spirits, with the exception of Dismiss Condition, Empathic
Removal, and Ghostmirror Light." "When a player casts a spell to which spirits are immune, it will fail
with the message, 'Spell failed. Spirits are not affected by this spell.'"

**Vulnerabilities:** "Critical hits, since spirits tend to be lower level than their foes." "They can
cause critical hits, but they don't deal extra damage." "Can be affected by knock down." "Anti-summon
skills; including Gaze of Fury and Signet of Binding."

**Skills:** "Are affected by chant and shout skills unless they specifically state that 'Does not
affect Spirits.'" "Four chants that affect spirits are: Anthem of Envy, Anthem of Disruption, Anthem
of Weariness, and Crippling Anthem."

**Environment:** "Can be affected by environment effects such as Fount Of Maguuma and Aura of the
Bloodstone." "Are not infused against Spectral Agony." "Can attack hidden foes such as Snow Wurms and
Stormcloud Incubi."

**What it wears:** the page does not say a spirit wears anything.

**Death:** "Spirits do not drop any items." `Death_Penalty.html`: Death Penalty does not affect
"spirits". "Before spirits die in PvP, they become green triangles on the compass." "Minions, like
Spirits, do not count as foes during vanquishes." `Exploitable_corpse.html`: spirits "leave corpses
that can never be exploited."

**Exceptions:** "Jack Frost is a unique spirit in that it is fleshy, vulnerable to hexes, has more
health than a typical level 5 spirit, and has a different naming convention." "Spirits (including
Binding rituals) receive +30% damage only from primary Rangers under the effects of There Can Be Only
One and they also receive +30% damage only from Ranger skills used by secondary Rangers under the
effects of Amateur Hour, which suggests that the game mechanics regards them as primary Rangers."
"Spirits that appear without being summoned by a player skill can be identified because they can be
targeted with skills that affect only spirits."

### C2. Spirit Health, armour and energy

**Pages:** `Spirit.html`, `Spawning_Power.html`.

**What it changes:** "In Normal mode, spirits have approximately level*20 health and approximately 2 +
level*6 armor rating. In Hard mode, hostile spirits have 100 armor, and the armor of friendly spirits
is unknown." "All spirits created by rituals have 31 energy (hostile spirits in Hard mode have 41
energy), independent of level and Spawning Power rank, and have four pips of energy regeneration.
However, none of their attacks actually use energy."

| Level | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Armor | 8 | 14 | 20 | 26 | 32 | 38 | 44 | 50 | 56 | 62 | 68 | 74 | 80 | 86 | 92 | 98 | 104 | 110 | 116 | 122 | 128 | 134 | 140 | 146 | 152 | 158 |
| Base Health | 20 | 40 | 60 | 80 | 100 | 120 | 140 | 160 | 180 | 200 | 220 | 240 | 260 | 280 | 300 | 320 | 340 | 360 | 380 | 400 | 420 | 440 | 460 | 480 | 500 | 520 |

Health by Spawning Power rank (rows) and level 1-26 (columns), every row as the page gives it:

| SP | L1 | L2 | L3 | L4 | L5 | L6 | L7 | L8 | L9 | L10 | L11 | L12 | L13 | L14 | L15 | L16 | L17 | L18 | L19 | L20 | L21 | L22 | L23 | L24 | L25 | L26 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 20 | 40 | 60 | 80 | 100 | 120 | 140 | 160 | 180 | 200 | 220 | 240 | 260 | 280 | 300 | 320 | 340 | 360 | 380 | 400 | 420 | 440 | 460 | 480 | 500 | 520 |
| 1 | 21 | 42 | 62 | 83 | 104 | 125 | 146 | 166 | 187 | 208 | 229 | 250 | 270 | 291 | 312 | 333 | 354 | 374 | 395 | 416 | 437 | 458 | 478 | 499 | 520 | 541 |
| 2 | 22 | 43 | 65 | 86 | 108 | 130 | 152 | 173 | 194 | 216 | 238 | 259 | 281 | 302 | 324 | 346 | 367 | 389 | 410 | 416 | 436 | 475 | 497 | 518 | 540 | 562 |
| 3 | 22 | 45 | 67 | 90 | 112 | 134 | 157 | 179 | 202 | 224 | 246 | 269 | 291 | 314 | 336 | 358 | 381 | 403 | 426 | 448 | 470 | 493 | 515 | 538 | 560 | 582 |
| 4 | 23 | 46 | 70 | 93 | 116 | 139 | 162 | 186 | 209 | 232 | 255 | 278 | 302 | 325 | 348 | 371 | 394 | 418 | 441 | 464 | 487 | 503 | 534 | 557 | 580 | 603 |
| 5 | 24 | 48 | 72 | 96 | 120 | 144 | 168 | 192 | 216 | 240 | 264 | 288 | 312 | 336 | 360 | 384 | 408 | 432 | 456 | 480 | 504 | 528 | 552 | 576 | 600 | 624 |
| 6 | 25 | 50 | 74 | 99 | 124 | 150 | 174 | 198 | 223 | 248 | 273 | 298 | 322 | 347 | 372 | 397 | 422 | 446 | 471 | 496 | 521 | 546 | 570 | 595 | 620 | 645 |
| 7 | 26 | 51 | 77 | 102 | 128 | 154 | 179 | 205 | 230 | 256 | 282 | 307 | 333 | 358 | 384 | 410 | 435 | 461 | 486 | 512 | 538 | 563 | 589 | 614 | 640 | 666 |
| 8 | 26 | 53 | 79 | 106 | 132 | 158 | 185 | 211 | 238 | 264 | 290 | 317 | 343 | 370 | 396 | 422 | 449 | 475 | 502 | 528 | 554 | 581 | 607 | 634 | 660 | 686 |
| 9 | 27 | 54 | 82 | 109 | 136 | 163 | 190 | 218 | 245 | 272 | 299 | 326 | 354 | 381 | 408 | 435 | 462 | 490 | 517 | 544 | 571 | 598 | 626 | 653 | 680 | 707 |
| 10 | 28 | 56 | 84 | 112 | 140 | 168 | 196 | 224 | 252 | 280 | 308 | 336 | 364 | 392 | 420 | 448 | 476 | 504 | 532 | 560 | 588 | 616 | 644 | 672 | 700 | 728 |
| 11 | 29 | 58 | 86 | 115 | 144 | 173 | 202 | 230 | 259 | 288 | 317 | 346 | 374 | 403 | 432 | 461 | 490 | 518 | 547 | 576 | 605 | 634 | 662 | 691 | 720 | 749 |
| 12 | 30 | 59 | 89 | 118 | 148 | 178 | 207 | 237 | 266 | 296 | 326 | 355 | 385 | 414 | 444 | 474 | 503 | 533 | 562 | 592 | 622 | 651 | 681 | 710 | 740 | 770 |
| 13 | 30 | 61 | 91 | 122 | 152 | 182 | 213 | 243 | 274 | 304 | 334 | 365 | 395 | 426 | 456 | 486 | 517 | 547 | 578 | 608 | 638 | 669 | 699 | 730 | 760 | 790 |
| 14 | 31 | 62 | 94 | 125 | 156 | 187 | 218 | 250 | 281 | 312 | 343 | 374 | 406 | 437 | 468 | 499 | 530 | 562 | 593 | 624 | 655 | 686 | 718 | 749 | 780 | 811 |
| 15 | 32 | 64 | 96 | 128 | 160 | 192 | 224 | 256 | 288 | 320 | 352 | 384 | 416 | 448 | 480 | 512 | 533 | 576 | 608 | 640 | 672 | 704 | 736 | 768 | 800 | 832 |
| 16 | 33 | 66 | 98 | 131 | 164 | 197 | 230 | 262 | 295 | 328 | 361 | 394 | 426 | 459 | 492 | 525 | 558 | 590 | 623 | 656 | 689 | 722 | 754 | 782 | 820 | 852 |
| 17 | 34 | 67 | 101 | 134 | 168 | 202 | 235 | 269 | 302 | 336 | 370 | 403 | 437 | 470 | 504 | 538 | 571 | 605 | 638 | 672 | 706 | 739 | 773 | 806 | 840 | 873 |
| 18 | 34 | 69 | 103 | 138 | 172 | 206 | 241 | 275 | 310 | 344 | 378 | 413 | 447 | 482 | 516 | 550 | 585 | 619 | 654 | 688 | 722 | 757 | 791 | 826 | 860 | 894 |
| 19 | 35 | 70 | 106 | 141 | 176 | 211 | 246 | 282 | 317 | 352 | 387 | 422 | 458 | 493 | 528 | 563 | 598 | 634 | 669 | 704 | 739 | 774 | 810 | 845 | 880 | 915 |
| 20 | 36 | 72 | 108 | 144 | 180 | 216 | 252 | 288 | 324 | 360 | 396 | 432 | 468 | 504 | 540 | 576 | 612 | 648 | 684 | 720 | 756 | 792 | 828 | 864 | 900 | 936 |

**Where the wiki is unsure:** the section is under "This info is a temporary placemarker in place of
official information. Use at your own discretion. Caveat lector." The table holds values that do not
follow the row's pattern as printed (row 2, levels 20-22: 416, 436, 475; row 4, level 22: 503; row
15, level 17: 533; row 16, level 24: 782); they are quoted as printed, not corrected.

**Interactions:** `Level.html`: the level-linked values of NPCs have "Exceptions to this are spirits,
bosses, and boss-like foes." `Binding_ritual.html`: "Spawning Power will increase the health of spirits
created with binding rituals." Level is set by the creating skill (e.g. Gaze of Fury: "Creates a
level 1...11...14 spirit (30...54...60 second lifespan)").

### C3. Spawning Power on created creatures

**Pages:** `Spawning_Power.html`, `Asura_summon.html`, `Ebon_Vanguard_Assassin_Support.html`.

**What it changes:** "For each rank of Spawning Power you have, creatures you create (or animate) have
4% more Health, and weapon Spells you cast last 4% longer." Progression (rank -> increased health and
weapon spell duration %): 0 -> 0, 1 -> 4, 2 -> 8, 3 -> 12, 4 -> 16, 5 -> 20, 6 -> 24, 7 -> 28, 8 -> 32,
9 -> 36, 10 -> 40, 11 -> 44, 12 -> 48, 13 -> 52, 14 -> 56, 15 -> 60, 16 -> 64, 17 -> 68, 18 -> 72,
19 -> 76, 20 -> 80, 21 -> 84.

**Rounding:** for weapon spells only: "Weapon spell duration is rounded to the nearest second, duration
values ending in .5 are rounded down." For creature Health the page does not say.

**Interactions:** "The Ritualist of Grenth blessing increases Spawning Power by 1, even if your
character's primary profession is not Ritualist." Asura summons: "They benefit from the caster's
Spawning Power." Ebon Vanguard Assassin: "it does not count as a summoned creature and is not affected
by Spawning Power."

### C4. One spirit of a type in range (replacement)

**Pages:** `Spirit.html`, `Nature_ritual.html`.

**What it changes:** "Two allied spirits of the same type cannot exist within each other's (passive
spirit) range; if a second spirit is summoned by any ally within the spirit's range, it will destroy
and replace the first spirit, triggering any end effects of those spirits." Tablet of Wisdom quote:
"Two of the same type of spirit cannot be summoned within the same area; if a second spirit is
summoned, it will destroy and replace the first spirit. The effects of different kinds of spirits,
however, will stack together."

**Range:** "Unless specified in its description, the effective radius of passive spirits is roughly 2.7
Danger Zone radii (approximate to Soul Reaping)." `Nature_ritual.html`: "a radius equal to spirit
range (roughly the same distance used by Soul Reaping or 2.5 times the radius of the Danger Zone)".
The two pages give 2.7 and 2.5; both are quoted.

**Sides:** `Nature_ritual.html`: "Unlike Binding Rituals, Nature Rituals affect everyone in their range,
enemies and allies alike." `Binding_ritual.html`: "Unlike Nature rituals, binding rituals affect either
allies or foes, but not both."

**Ends:** a spirit dies "after a period of time, dependent on the caster's skill"; can be destroyed by
attacking it "like any normal foe"; "some spirits cause effects when they die or are destroyed."

**History:** "When nature rituals were changed to create physical spirits, there was initially no limit
on the number of copies of a spirit that could be on the field. At that time spirits also affected the
physical forms of each other, and not just players. ... Both of these features were removed in the
August 25th, 2005 update".

### C5. Spirit attacks, creation and activation

**Pages:** `Spirit.html`, `Binding_ritual.html`.

**What it changes:** "All attack spirit attacks are ranged attacks with no costs or recharge time, an
activation time of 2 seconds, and a range of 1.35 Danger Zone radii (the same range as Longbows)."
`Binding_ritual.html`: "All attacks used by spirits can be blocked, have projectile range equal to that
of a longbow or a flatbow, are affected by height and deal untyped armor-ignoring damage."

**Creation:** "When a spirit is created, it has an about 1 second spawning animation after the binding
ritual is complete. For passive spirits, this is merely an animation and does not delay the spirit's
effects. During the animation, spirits do exist for the purpose of skills requiring a spirit.
Attacking spirits will not attack during this time." "When a spirit is first summoned, they always face
east."

**Activation by view:** "Spirits created outside of the player's range (e.g. created by a distant Hero)
will not attack until they are viewed - this can be done by entering radar range or by viewing from the
point-of-view of a hero or henchman within its range". "Spirits 'activated' in this manner will
continue to attack regardless of whether or not the player is still viewing that spirit."

**Anomalies:** "Bug. Heroes in Guard Mode will target non-attacking spirits; both heroes and henchmen
will go out of their way to attack spirits." "Anomaly. Foes are able to discover the current location
of spirit creator, who is out of their aggro area but within spirit range". "Anomaly. Spirits will
sometimes lose aggro if they or the one who summoned them aren't attacked."

---------------------------------------------------------------------------------------------------

## D. Other summoned bodies

### D1. The summoned-creature trait

**Pages:** `Summoned_creature.html`, `Ally.html`, `Anti-summon.html`.

**What it is:** "A summoned creature is a creature trait of an NPC that is typically brought into being
by a character or NPC, including: Minions animated by Necromancers. Spirits invoked by Ritualist
binding rituals or Ranger nature rituals. The four Asura summons. The creatures summoned by two of the
Celestial skills, Star Strike and Celestial Summoning." "These creatures are flagged (by the game's
mechanics) with a separate trait, called summoned creature." `Ally.html`: "Summons, such as minions
and spirits, will be allied to the party of the summoner and hostile to their foes."

**Exceptions:** "Some creatures are flagged by the game mechanics as summoned, although they are
present as part of the environment and were not brought into being by a character or NPC, e.g. the
spirits in Slavers' Exile." "The Assassin summoned by Ebon Vanguard Assassin Support is not considered
by the game as a summoned creature. However, it will still trigger Spirit's Gift, Explosive Growth,
and Boon of Creation." "Signet of Creation will not generate energy in the presence of the Asuran
Summons, the Ebon Vanguards, or any summoning stone creatures. These NPCs are considered linked rather
than controlled by the summoner." `Anti-summon.html`: "Anti-summons skills do not affect Asura summons;
they are considered to be animated Polymock pieces, constructed by Asuran technology."

**Other:** "The summoner can see the amount of damage the summoned creature is dealing to foes."

### D2. Asura summons

**Pages:** `Asura_summon.html`, `Summoned_creature.html`.

**What it is:** "There are four skills linked to the Asura Title Track that summon an Elementalist
ally. Unlike minions or spirits, they are fleshy, do not appear on the minion UI panel, and stay linked
to the caster, even if the caster dies."

**Values:**

| Property | Range |
|---|---|
| Level | 14...20 |
| Attribute | 12...15 |
| Duration | 40...60 |
| Health | 360...480 |
| Armor | 42...60 |
| AI behavior | Aggressive |

Summons and their attribute / skill: Naga Shaman - "Earth Magic, Earth damage", Stoning; Ruby Djinn -
"Fire Magic, Fire damage", Immolate; Ice Imp - "Water Magic, Cold damage", Ice Spikes; Mursaat - "Air
Magic, Lightning damage (suspected)", Enervating Charge.

**How many:** "Only 1 Asura Summon can be active a time." (each summoning skill's description)

**Ends:** lifespan "(40...60 lifespan)" or death. "Their death (or expiration) triggers the benefits of
Soul Reaping."

**Interactions:** "They benefit from the caster's Spawning Power." "A Mesmer using Signet of Illusions
can create a summon with a level above 20, without any Asura rank required."

### D3. Ebon Vanguard Assassin

**Pages:** `Ebon_Vanguard_Assassin_Support.html`.

**What it changes:** "Summon a level 14...20 Ebon Vanguard Assassin that has Iron Palm, Fox Fangs, and
Nine Tail Strike. This summoned Assassin Shadow Steps to target foe. If that foe is a Charr, the
Assassin lives for 24...30 seconds. If target foe is not a Charr, the Assassin lives for 12...15
seconds."

**How many:** "You can create multiple Assassins in an area."

**Body:** "It is not infused nor does it leave an exploitable corpse." "It will be higher than level 20
if cast under the effects of Signet of Illusions with an Illusion Magic rank 17 or more." "All its
skills are unblockable".

**Ends:** "When its summoning period ends, it appears to Shadow Step into nothingness."

**Anomalies:** "The Assassin is counted as a created creature for Spirit's Gift, Explosive Growth, and
Boon of Creation. However, it does not count as a summoned creature and is not affected by Spawning
Power. Despite this classification, it is not affected by sulfur." "Bug. Though the Assassin does not
count towards the minion cap, summoning one will cause the game to check the players minion control
limit, potentially destroying any minions over the limit." "Anomaly. The Assassin doesn't shadow step;
it is spawned directly next to the target." "Bug. Very rarely, the assassin may survive indefinitely.
This can occur if resurrected by an enemy-created Restoration spirit".

### D4. Summoning-stone allies and Summoning Sickness

**Pages:** `Summoning_stone.html`, `Summoning_Sickness.html`, `Infusion.html`.

**What it changes:** "The ally will be at the player character's level and last for 30 minutes (with the
exception of the Igneous Summoning Stone, whose Fire Imp lasts for 60 minutes) or until slain in
combat." "If the summoner is buffed by Journey to the North, the ally will be summoned at the
character's actual level, not the buffed level of 20."

**How many:** "There can only be one summoned ally in an instance at a time." Summoning Sickness: "For
10 minutes, you are unable to use summoning stones." "This effect won't wear off from dying." "Most
summoning stones can be used only once; however, there are two with infinite uses: the Igneous
Summoning Stone and Legionnaire Summoning Crystal."

**Where usable:** "Although the in-game descriptions of all summoning stones indicate that they 'can
only be used in explorable areas', they can also be used in missions and dungeons. Summoning stones
cannot be used during solo quests or Augury Rock; however, they can be used during Tihark Orchard."

**Body:** "Summons are immune to the poisoned Swamp water in Kryta and Sulfurous Haze." "Summons are not
infused." "Summons can gain levels." AI: "This ally will follow the summoner, similar to minions, but
they almost never break off combat".

**Every stone and its ally:** Amber - Juggernaut; Arctic - Kveldulf; Automaton - Golem; Celestial -
Celestial Dog, Dragon, Horse, Monkey, Ox, Pig, Rabbit, Rat, Rooster, Sheep, Snake, Tiger; Chitinous -
Devourer; Demonic - Oni; Fossilized - Raptor; Frosty - Snowman; Gelatinous - Ooze; Ghastly - Dream
Rider; Igneous - Fire Imp; Imperial Guard Reinforcement Order - "3x Imperial Guard Allies"; Jadeite -
Siege Turtle; Legionnaire Summoning Crystal - Legionnaire; Mercantile - Merchant; Mischievous -
Grentch; Mysterious - Black Beast of Aaaaarrrrrrggghhh, Crystal Guardian, Crystal Spider, Devourer,
Fire Imp, Gaki, Golem, Grentch, Juggernaut, Kveldulf, Oni, Ooze, Raptor, Restless Corpse, Saltspray
Dragon, Siege Turtle, Smoke Phantom, Snowman, Swarm of Bees, White Rabbit; Mystical - Gaki; Shining
Blade War Horn - "3x Shining Blade Allies"; Tengu Support Flare - "3x Angchu Tengu Allies"; Zaishen -
Archer, Priest of Balthazar, Guild Lord, Avatar of Balthazar, Footman, Champion of Balthazar.

**Anomalies:** "Bug. Like other allies and miniatures, summons will remain stuck on the other side
after the party has passed through a teleporter". "Bug. A Spirit of Restoration will resurrect
creatures created via summoning stones." "Bug. In extremely rare circumstances, drops can be assigned
to a summoned creature and cannot be picked up by anyone." Trivia: "The Igneous Summoning Stone [was
introduced] to help players level up new characters so it can only be used by characters under level
20." Summoning Sickness trivia: "The May 5, 2011 update changed the duration from 60 minutes to 10
minutes."

### D5. Celestial and monster summons (listed on Summoned_creature)

**Pages:** `Summoned_creature.html`.

**Values as the skill descriptions state them:** Star Servant: "Summon a level 25 celestial horror. Your
party members gain 25 Health and 3 Energy each time the celestial horror lands an attack." Star Strike:
"(10 seconds.) Party-wide effect. Every successful attack summons a level 20 celestial attacker
(maximum of 6)." Celestial Summoning: "Archemorous and Saint Viktor are summoned from the spirit
realm." Mad King Pony Support: "Summon a level 20 Invisible Pony. ... This pony lasts 60 seconds."
Corrupted Dragon Scales / Spores: "(30 seconds.) Create 6 corrupted scale creatures" / "Create 6
corrupted spore creatures". Call to the Torment: "End effect: a duplicate of the creature is summoned
to this location." Spawn Pods: "Summons 2 Destroyer Spawns in the area." Murakai's Call: "summons 3
undead servants." Signet of Ghostly Might (PvP): "Target allied summoned creature deals +5...29...35
damage. That creature is destroyed after 10 seconds." (These are skill pages' texts; the skills
themselves are in the skill census, not here.)

---------------------------------------------------------------------------------------------------

## E. Heroes

### E1. The hero as a body, and how many

**Pages:** `Hero.html`, `Minion_List.html`, `Infusion.html`.

**What it is:** "A hero is an NPC who can be added to a party to act in place of a player. They can be
considered as an enhanced, fully customizable version of henchmen." "A hero can level up. The player
can customize a hero's skills (using the pool of skills unlocked on the account), its attribute points
investment, and its equipment."

**How many:** "A character can add up to seven heroes to the party, dependent on the party's maximum
size and how many others are in it." `Minion_List.html`: "You can add no more than 7 heroes per
character in a party." Trivia: "Prior to the March 3, 2011 update, each character was limited to
adding three heroes to their party." "If a hero of the same name is added twice, only one of the NPCs
gets the unique name, any others are renamed to another generic name."

**Body:** `Infusion.html`: "Heroes are always infused, although their armor does not state it."
"Whenever a hero has a line of dialogue, if that hero is dead, they will resurrect at 100% Health and
Energy." "Although Razah is not considered human in lore, the game treats it as a human for all game
mechanics; in particular, it will transfer disease to humans."

**Cannot be customized:** "The primary profession (except for Razah). The color of the armor. Heroes
cannot wear costumes. The hero's name or their animal companion's name. These can be customized for
Mercenary heroes upon creation, but not afterwards."

### E2. Hero equipment

**Pages:** `Hero.html`, `Hero_armor.html`, `Guide_to_Hero_Basics_and_Optimization.html`.

**What it wears:** "Players can customize heroes in four ways: By choosing the inventory used by the
hero, specifically runes, insignias, and weapons. By choosing the skills the hero uses. By customizing
any offensive weapon, so that it deals 20% more damage. By upgrading the armor of the hero."
"The player character and the Heroes share the inventory." "For some heroes, their default weapons
cannot be placed into storage." Guide: "You have seven equipment slots: 1 Weapon 1 Offhand item 5
pieces of armour". "Armour can be upgraded with one insignia and one rune per piece. Weapons that are
wielded with two hands will cover both the weapon and offhand item slot". "Weapons and offhand items
can be upgraded with modifications of three types, but only one modification of the same type per
item: A) Prefix, Inscription, Suffix: Axe, Bow, Hammer, Spear, Staff, Sword B) Inscription, Suffix:
Wand, Focus, Shield". "Heroes can be equipped with weapons just like a player to benefit from weapon
modifiers and better base statistics."

**Customization rule:** "Heroes can use weapons customized to the character that controls them, but not
those customized to any other character (not even Mercenary Heroes named after that character). By
default, heroes come equipped with weapons customized in this way."

**Armour:** "Hero armor does not need to be crafted or replaced. It is set at an armor rating suitable
for the hero's level and automatically increases in armor rating with the hero level. The armor cannot
be destroyed by salvaging, so any runes or insignias put into the armor will always be recoverable."
`Hero_armor.html`: "Every hero's headpiece comes with an inherent <Item's Attribute + 1>. Similar to
player character armor, each hero armor piece can be upgraded with a rune and insignia. These can be
safely salvaged from the hero using an Expert Salvage Kit, since, unlike player character armor, hero
armor cannot be removed or broken." Appearance: "Players can also update most hero armor to one of two
other models; this has no effect on the the hero's armor rating or on the applied upgrades."

**Ends:** worn items stay while equipped; the page does not state an end other than unequipping.

### E3. Hero armour rating by level

**Pages:** `Hero_armor.html`, `Guide_to_Hero_Basics_and_Optimization.html`.

**What it reads:** "A hero's armor rating is dependent solely on their profession and level". Profession
rows read from the icon titles.

| Profession | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Warrior, Paragon | 23 | 26 | 29 | 32 | 35 | 38 | 41 | 44 | 47 | 50 | 53 | 56 | 59 | 62 | 65 | 68 | 71 | 74 | 77 | 80 |
| Ranger, Assassin, Dervish | 13 | 16 | 19 | 22 | 25 | 28 | 31 | 34 | 37 | 40 | 43 | 46 | 49 | 52 | 55 | 58 | 61 | 64 | 67 | 70 |
| Monk, Necromancer, Mesmer, Elementalist, Ritualist | 3 | 6 | 9 | 12 | 15 | 18 | 21 | 24 | 27 | 30 | 33 | 36 | 39 | 42 | 45 | 48 | 51 | 54 | 57 | 60 |

Guide: "Their base armour rating grows with their level, reaching the maximum armour rating at level
20. There are hero armor pieces but they only change its visual appearance, not the statistics."
"Heroes can use Junundu before level 20 without any health or energy penalties; however, their armor
ratings will be lower, and they will deal less damage with skills that are affected by armor."

### E4. Hero attribute points and skills

**Pages:** `Hero.html`, `Mercenary_Hero.html`, `Hero_skill_point.html`.

**What it changes:** "Heroes gain attribute points at the same rate as a player character, except they
receive 15 additional points at level 10 and at level 15." `Mercenary_Hero.html`: "All level 20
heroes, including mercenaries: Start with no insignias or runes attached to their armor. ... Have
access to all the unlocked skills on your account; heroes (including mercenaries) cannot use PvE-only
skills. Start out with 200 attribute points." Skills: "heroes only have access to skills that you have
unlocked on your account, including elite skills. Similarly, they cannot use PvE-only skills."

**Message:** "The following dialogue will appear in team chat for each hero in your party that has over
half of their total attribute points unspent ... '<Hero name>: I have <number> unspent attribute
points. ...'"

**Hero skill points** (a character's purchase currency, `Hero_skill_point.html`): "Each character can
earn up to 33 hero skill points in Nightfall and 40 in Eye of the North". "There is no limit to the
number of points that can be purchased."

### E5. Hero level and experience

**Pages:** `Hero.html`, `Guide_to_Hero_Basics_and_Optimization.html`.

**What it changes:** "A hero can level up." Guide: "Some heroes obtained in PvE may not start off at the
maximum level and need to be included in a party and gain experience just like a player character.
Heroes will also gain experience if they are in the party when experience is rewarded for completing a
quest. Similar to henchmen, heroes take a portion of the loot." "all heroes in Eye of the North and
Beyond already are level 20 at recruiting." "Heroes can enter hard mode without being level 20".

### E6. Mercenary heroes

**Pages:** `Mercenary_Hero.html`.

**What it is:** a hero whose name, profession and appearance are copied from a registered level 20
character of the account. "Purchase one or more mercenary hero slots at the Online Store (maximum 8)."
"You only need to register a character as a mercenary once; it will then be available to every
character except the one that registered it."

**What it wears:** "Mercenaries will use the same armor art, costumes, and festival hats that your
character was wearing during registration." "The armor will be labeled as [profession]'s Mercenary
Armor." "Absent armor components will be treated as invisible armor, but, function normally."
"Mercenaries do not start out equipped with default skills or weapons." "Tonic forms are not part of
armor; they will not be copied during mercenary registration."

**Ends:** "Deleting a mercenary from a slot will remove it entirely from your account ... You will lose
any items (including weapons, runes, and insignias) that any of the associated mercenaries are using
across all of your characters." "You will lose the profession-specific armor upgrades if the new
mercenary has a different primary profession; you will lose the weapons and common armor upgrades if
you change districts, characters, or outposts before re-adding a mercenary hero in that slot."

**Notes:** "The only differences between mercenary and standard heroes are that players have full
control over their names and appearances." "They can use customized items for the current character,
not items customized for their parent characters."

---------------------------------------------------------------------------------------------------

## F. Henchmen

### F1. Henchman level and equipment

**Pages:** `Henchman.html` (= `Henchmen.html`), `Guide_to_Hero_Basics_and_Optimization.html`,
`Infusion.html`, `Exploitable_corpse.html`.

**What it reads:** the location. "The level of a 'henchie' depends on your current location. When you
map travel to another town or outpost, henchmen who aren't available in that location drop from your
team. The ones who remain will have the same level they normally would if you recruited them from the
new location."

**What it wears:** Guide: henchmen have "Fixed set of skills." "Unmodified equipment." "No micro
management of skills possible." The pages read do not state a henchman's armour rating, weapons or
attributes.

**Body:** `Infusion.html`: "Henchmen are infused except in the following situations that might involve
Mursaat or Jade constructs: During Ice Caves of Sorrow. During Iron Mines of Moladune, they are not
infused until a Spectral Essence is brought to the Seer. In the Frozen Forest and Ice Floe, unless
bringing them from Marhan's Grotto or Thunderhead Keep." "Anomaly. Henchmen move at 104% the speed of
player characters and heroes. Most Eye of the North henchmen move faster than heroes - a notable
exception to this is Eve, who moves at the same pace as heroes." `Exploitable_corpse.html`: "player
character, henchman, hero and boss corpses remain indefinitely".

**Rewards:** "They also take their share of any gold and items you find on your adventures (Although
items which drop for them do not appear)."

**Where usable:** "Henchmen are not available in Ascalon (pre-Searing) in Prophecies. They are also not
available in elite mission outposts and cannot be taken into The Underworld and The Fissure of Woe."

**How many:** "You may continue to add henchmen until your party is full." "Attempting to add a
henchman to your party that is already in your party will display the message 'That henchman is
already in your party.'"

---------------------------------------------------------------------------------------------------

## G. Creatures in general: level, bosses, hard mode

### G1. Level and what it sets on a body

**Pages:** `Level.html`, `Experience.html`.

**What it is:** "Level is a numerical indicator of how powerful a creature, player character or
non-player character (NPC), is." "NPCs can spawn at a higher or lower level, ranging from 0 to 42.
Much like player characters, NPCs can gain experience and level up, but not higher than 20."

**What it changes:** "The level increases the base health, the number of available attribute points
(for a player character) and the damage multiplier of armor-respecting skills." "For most NPCs their
base health, hard mode bonus health, armor, damage multiplier, and experience needed to next level (in
cases where the NPC is lower than level 20) are also directly linked to their current level.
Exceptions to this are spirits, bosses, and boss-like foes." "The base damage multiplier increases by
about 5.3% for each level."

| Level | Base health | NPC Hard mode bonus health | NPC base armor | Damage multiplier (1) | Total XP (2) | Additional XP needed (3) | Character cumulative Attribute Points |
|---|---|---|---|---|---|---|---|
| 0 | - | - | 0 | 0.354 | - | - | 0 |
| 1 | 100 (4) | - | 3 | 0.372 | 0 | 2,000 | 0 |
| 2 | 120 | - | 6 | 0.392 | 2,000 | 2,600 | 5 |
| 3 | 140 | - | 9 | 0.413 | 4,600 | 3,200 | 10 |
| 4 | 160 | - | 12 | 0.435 | 7,800 | 3,800 | 15 |
| 5 | 180 | - | 15 | 0.459 | 11,600 | 4,400 | 20 |
| 6 | 200 | - | 18 | 0.483 | 16,000 | 5,000 | 25 |
| 7 | 220 | - | 21 | 0.509 | 21,000 | 5,600 | 30 |
| 8 | 240 | - | 24 | 0.536 | 26,600 | 6,200 | 35 |
| 9 | 260 | - | 27 | 0.564 | 32,800 | 6,800 | 40 |
| 10 | 280 | - | 30 | 0.595 | 39,600 | 7,400 | 45 |
| 11 | 300 | - | 33 | 0.626 | 47,000 | 8,000 | 55 |
| 12 | 320 | - | 36 | 0.660 | 55,000 | 8,600 | 65 |
| 13 | 340 | - | 39 | 0.695 | 63,600 | 9,200 | 75 |
| 14 | 360 | - | 42 | 0.732 | 72,800 | 9,800 | 85 |
| 15 | 380 | - | 45 | 0.771 | 82,600 | 10,400 | 95 |
| 16 | 400 | - | 48 | 0.812 | 93,000 | 11,000 | 110 |
| 17 | 420 | - | 51 | 0.856 | 104,000 | 11,600 | 125 |
| 18 | 440 | - | 54 | 0.901 | 115,600 | 12,200 | 140 |
| 19 | 460 | - | 57 | 0.949 | 127,800 | 12,800 | 155 |
| 20 (5) | 480 | - | 60 | 1.000 | 140,600 | 13,400 | 170 (6) |
| 21 | 500 | +20 | 63 | 1.053 | - | 14,000 | - |
| 22 | 520 | +40 | 66 | 1.110 | - | 14,600 | - |
| 23 | 540 | +60 | 69 | 1.169 | - | 15,000 (7) | - |
| 24 | 560 | +80 | 72 | 1.230 | - | - | - |
| 25 | 580 | +100 | 75 | 1.300 | - | - | - |
| 26 | 600 | +120 | 78 | 1.366 | - | - | - |
| 27 | 620 | +140 | 81 | 1.439 | - | - | - |
| 28 | 640 | +160 | 84 | 1.516 | - | - | - |
| 29 | 660 | +180 | 87 | 1.597 | - | - | - |
| 30 | 680 | +200 | 90 | 1.682 | - | - | - |
| 31 | 700 | +220 | 93 | 1.772 | - | - | - |
| 32 | 720 | +240 | 96 | 1.866 | - | - | - |
| 33 (8) | 740 | +260 | 99 | 1.966 | - | - | - |
| 34 | 760 | +280 | 102 | 2.071 | - | - | - |
| 36 | 800 | +320 | 108 | 2.297 | - | - | - |
| 38 | 840 | +360 | 114 | 2.549 | - | - | - |
| 40 | 880 | +400 | 120 | 2.828 | - | - | - |
| 42 | 920 | +440 | 126 | 3.138 | - | - | - |

Footnotes: "1 Two exceptions to this are martial weapons, which also incorporate a weapon-specific
multiplier, and armor-ignoring effects, which always use a multiplier of 1. This multiplier applies for
a level 20 target." "2 For each new level, you would need an additional (2,000 + 600[X - 1])
experience points, where X is your current level." "3 At any given level, a character will have
between (2,000[X - 1] + 300[X - 1][X - 2]) and (2,000X + 300X[X - 1] - 1) experience points." "4 In
Pre-Searing, most level 1 foes have a lower 80 health instead. Exception to this are River Skale with
70 and Bandit Firestarters with 100" "5 An experience level cap of 20 is imposed on any entity. NPCs,
however, may have a set level as they spawn that is higher than this." "6 Total Attribute points by
level 20 without attribute point quests." "7 Each further cycle consists of 15,000 experience points."
"8 There are no NPCs in the game with an odd level higher than 33."

`Experience.html`: "The basic formula for gaining a level is: 1400 + 600 * Current level." The two
pages state the per-level experience differently (`Level.html` footnote 2: "2,000 + 600[X - 1]";
`Experience.html`: "1400 + 600 * Current level"); both are quoted, not reconciled.

**Trivia:** "Foes (normal mode): 34 - Alpha Tyrannus. Foes (hard mode): 42 - Armageddon Lords, Arms of
the Titans and Fists of the Titans. Allies (non-festival): 30 - Captain Greywind, Evennia, and King
Adelbern. Allies (festival): 40 - KT29-Moahawk during April Fools' Day 2011."

### G2. Creature armour, Health and energy (non-player creatures)

**Pages:** `Creature.html`.

**Armour:** "Creatures other than player characters have their basic armor rating decided by their
level and profession." "The basic formula is: 3 * creature level + armor bonus". Armour bonus by
profession (icon order): Warrior 20, Ranger 10, Monk 0, Necromancer 0, Mesmer 0, Elementalist 0,
Assassin 10, Ritualist 0, Paragon 20, Dervish 10. "Most warrior creatures have an additional 20 armor
against physical damage and most ranger creatures have an additional 30 against elemental damage." "For
example, a level 24 Margonite Bowmaster would have 82 base armor rating (72 from being level 24 and 10
from being a ranger) and 112 armor against elemental damage." "Warriors and Paragons may or may not
have shields when wielding a one-handed weapon." "This may be tweaked in one way or another, such as
Wurms having very high armor, or changed versus certain types of damage".

**Health:** "Most creature's maximum health follows the simple formula level*20+80. In Hard mode, foes
have an extra 20 health for each level above 20. Enemy Dervishes in PvE do not have an additional 25
health."

**Energy:** "A creature's energy is based on their profession and is usually as follows": Warrior 20,
Ranger 30, Monk 40, Necromancer 40, Mesmer 40, Elementalist 40, Assassin 30, Ritualist 40, Paragon 30,
Dervish 30. "Monsters also generally have one additional pip of energy regeneration.1" (the footnote's
text is not in the scrape).

**Traits:** "Each creature has a list of traits that can be tweaked, such as health, armor rating,
attributes, being passive, fleshy, summoned, and being a boss." "Most bosses have Natural Resistance."
"Most Skeletons have -20 armor against blunt damage and +20 armor against piercing damage." "Undead
Sensitivity to Light is determined independently for each creature."

**Hard mode armour:** "In Hard mode, foes that are below level 20 in Normal mode generally have the
armor that they would have if they were level 20. Foes that are above level 20 in Normal mode have the
same armor in Hard mode as in Normal mode."

### G3. Boss

**Pages:** `Boss.html` (= `Bosses.html` = `Boss_aura.html`), `Experience.html`, `Exploitable_corpse.html`.

**What it is:** "A boss is a creature trait of an NPC. Bosses can be distinguished from other mobs by a
colored aura and in most cases a unique name."

**What it changes on the body:** "Bosses have innate +3 health regeneration." "In Prophecies and Eye of
the North, most bosses have Natural Resistance." "In Factions, Nightfall, and Eye of the North, bosses
deal double damage and have halved skill activation and recharge time." "Bosses are typically stronger
than average monsters, either due to their usually higher level and some special traits".

**What its death gives:** "Killing a boss yields twice the experience compared to non-bosses of the same
level." "The party receives a +2% Morale Boost and all skills are instantly recharged." "A boss usually
drops up to four times more and better loot than non-boss creatures." "Once killed, the corpse of a
boss becomes a valid target for Signet of Capture". "Boss corpses persist indefinitely, although for
some, such as Ghost and Nightmare bosses, the corpses will be invisible." Boss allies: "When they die,
the party receives a standard morale boost and you can capture their skills."

**Aura (colour by profession):** Warrior Yellow; Ranger Spring Green; Monk Blue; Necromancer Green;
Mesmer Magenta; Elementalist Red; Assassin Lavender; Ritualist Cyan; Paragon Gold; Dervish Grey. The
page states the aura only as a colour that identifies the boss and its profession; it states no
effect of the aura itself.

**Hard mode:** "Typically, hard mode bosses use the same builds as their normal mode counterparts."

**Other:** "Technobabble is a skill behaving differently depending on whether the target is a boss or
not." `Level.html`: level-linked values have "Exceptions to this are spirits, bosses, and boss-like
foes."

### G4. Boss-like foe

**Pages:** `Boss-like_foe.html`.

**What it changes:** "These foes ... possess some of the attributes of a boss, including double inflicted
damage in Nightfall and Eye of the North. However, they are not true bosses. They do not have innate
health regeneration. You cannot use a Signet of Capture to obtain skills from them. They do not have a
glowing aura."

### G5. Natural Resistance

**Pages:** `Natural_Resistance.html`.

**What it changes:** "This skill halves the duration of conditions and hexes applied to the creature
which uses it." "This skill is an always active, unseen buff; it cannot be prevented or disabled."

**Interactions:** "Wastrel's Worry will deal damage after only 1 second due to rounding, making it very
effective against foes using Natural Resistance." "Fragility triggers more frequently."

**Who has it:** "Almost all Prophecies and Eye of the North bosses. Some bosses and boss-like foes
outside of Prophecies. Ether Seals and most Wurms. Many creatures representing human souls ... Some
creatures carry this skill in hard mode, but not in normal mode." The list is marked "Warning: This key
section of the article is incomplete." Related: "Strong Natural Resistance (monster skill)" (not read).

### G6. Hard mode on creatures' values

**Pages:** `Hard_mode.html`, `Hard_Mode_NPC_Buff.html`, `Hard_Mode_Dungeon_Boss.html`, `Spirit.html`,
`Charmable_animal.html`.

**What it changes:** "Foes in hard mode are stronger than their normal mode counterparts: Are at higher
levels. Every level gained translates to 20 more health and roughly 5% more skill damage (see damage
calculation). They do not gain an armor rating bonus for their increased level: Foes that are below
level 20 in normal mode will have a base armor of 60 in hard mode. Foes that are above level 20 in
normal mode will have the same armor in both modes. Have 20 more maximum health for every level above
20, in addition to the health bonus mentioned above. Have higher attributes. Move about 33% faster.
Have about 25% attack speed boost, resulting in 33% more hits in the same time frame. Have halved
activation times for skills that normally take more than 2 seconds to activate. Non-boss foes get an
elite skill and may have additional non-elite skills." "In The Underworld and The Fissure of Woe, foes
can have greater innate health regeneration at the expense of lowered health."

`Hard_Mode_NPC_Buff.html` (monster passive skill): "This skill is placed on all creatures hostile to the
player's party in most zones when in Hard mode. It buffs attack rate, activation time, and movement
speed." `Hard_Mode_Dungeon_Boss.html`: a "(monster only)" passive skill; the page states no effect.

Spirits: "hostile spirits have 100 armor", "hostile spirits in Hard mode have 41 energy". Wild
charmable animals: "their armor is increased to 100-101 in HM" at base level.

**NPC levels in hard mode** ("generally conform to the pattern below; however, there are a number of
exceptions. Charmable animal levels are not affected by hard mode."), every row:

Allies: 0...20 -> 20; 20...30 -> No change.

Non-boss foes: 0 -> 20; 0...4 -> 22; 3...9 -> 23; 10...14 -> 24; 15...19 -> 25; 20...24 -> 26; 26 ->
29; 26...28 -> 30; 29...30 -> 32; 31 -> 33; 34 -> 36...40.

Bosses: 5...8 -> 26; 9...15 -> 27; 14...18 -> 28; 19...22 -> 29; 24...28 -> 30; 30 -> 32; 34 -> 36;
38 -> 40.

(The overlapping ranges, e.g. "0" and "0...4", "3...9" after "0...4", "26" and "26...28", "9...15"
and "14...18", are printed so.)

**Trivia:** "Hard mode foes' armor rating was reduced and their maximum health was raised in the January
5, 2012 update."

### G7. Fleshy and corpses

**Pages:** `Fleshy.html`, `Exploitable_corpse.html`.

**What it is:** "Fleshy is a creature trait that indicates that they are susceptible to Bleeding,
Disease, and Poison; it also means that they will leave exploitable corpses."

**Non-fleshy types:** "Celestial creatures; Constructs; Elementals (excluding Roaring Ethers); Enchanted
armors and weapons (excluding Forgotten Avengers, Forgotten Champions, and some bosses in the Crystal
Desert and Perdition Rock); Golems (Asuran); Ghosts; Jade constructs; Jellies; Minions (excluding Flesh
Golems); Monoliths; Nightmares; Phantoms (excluding Krakens); Reed Stalkers (all other plants are
considered Fleshy); Skeletons (excluding Evil Corpses, Relentless Corpses, and Restless Dead); Siege
Devourers; Spirits (are also immune to hexes and all conditions except Burning); Titans (however, some
Titans are Fleshy)". Exceptions by boss: fleshy - "Eidolons (Nightmare), Harn Coldstone (Enchanted),
Qwytzylkak"; non-fleshy - "Priest of Dagnar & Shalis Ironmantle (Dolyak), Unthet Rotwood (Pinesoul)".

**Corpse lifetime:** "Non-fleshy non-boss creatures' corpses generally disappear within a few seconds,
while fleshy non-boss NPCs' corpses last much longer (approximately 45 seconds), and player character,
henchman, hero and boss corpses remain indefinitely". "If a fleshy creature is resurrected from an
exploited corpse, then dies again, that creature will leave another exploitable corpse." "Corpses do
not cause body blocking."

### G8. Ally status

**Pages:** `Ally.html`.

**What it is:** "From the player's point of view, an ally is any creature who may be target of
non-offensive skills and can't be attacked."

**Rules:** "All party members are allies." "Animal companions brought by party members are allies, but
not party members." "Summons, such as minions and spirits, will be allied to the party of the summoner
and hostile to their foes." "Allies who are not party members will not be affected by spells or skills
that specify 'party members' instead of 'allies'. For some skills this isn't true, but such cases are
believed to be bugs in the skills' wording." "The foe/ally status is not definitely fixed. In some
situations, foes may become allies and vice-versa. Examples include ambushes ...; minions becoming
hostile when their master dies; or NPCs surrendering after being defeated." "While they are passive
and their names are colored green, charmable animals are considered foes for skills that target
creatures and all Point blank area of effect skills that affect foes, but allies for the 'select
nearest ally' key command and some point blank effects that affect allies."

### G9. Experience from and for non-character bodies

**Pages:** `Experience.html`, `Boss.html`, `Hard_mode.html`.

**What it changes:** "You do not gain experience for killing summoned allies (such as minions or
spirits) nor PvE foes that have been resurrected (such as Roaring Ethers)." "having a summoned ally
attack that foe" counts as taking part. "Boss kills double the experience gain." "Hard mode kills grant
1.5 times the experience." "These bonuses stack multiplicatively and are capped at 3.5x." "experience
gain is capped at 280 points per foe before applying any multipliers."

---------------------------------------------------------------------------------------------------

# Part 2 - in the model's terms

Route key: **body** = a body of its own (decision 8); **flat** / **lasting** / **clause** as in the
brief; **none** = none of the three, with the reason. Terms are `field:term`, looked up in
`terms.json`.

| # | Entry | Route | Terms |
|---|---|---|---|
| A1 | Animal companion | body (the pet is its own creature with Health, armour, level) | `lasting_kind:pet`; `do:bring_companion`; `rule:companion_and_form_persistence`; `when:while_equipped`; `to:animal_companion`; `change:companion`; `change:allegiance` (ally, not party member); no term: "one pet at a time" per character (`rule:summon_limit` lists only summons) |
| A2 | Pet level / experience | none: a body value grown by experience, not worn | `change:level`; `do:gain_experience`; no term: "gain experience even while dead and out of range", "level is capped at level 20" |
| A3 | Pet armour and Health | none: the body's own base values by formula | `change:armor`, `change:maximum_health`; no term: "base armor rating of level*3+20 and base health of level*20+80" |
| A4 | Pet evolution | none: a body state chosen by its combat record | `change:maximum_health`, `change:damage_dealt`; no term: "evolution depends on the kind of fighting it gains experience from" (damage dealt to damage received ratio) |
| A5 | Pet damage | none: the body's own attack, set by level and owner's Beast Mastery | `change:damage_dealt`; `change:critical_hits`; `if:attribute_rank` (Beast Mastery); no term: "do not inflict maximum damage before the multiplier" on a critical hit; damage type per species (`change:damage_type` exists for changes, not for a body's own type) |
| A6 | Pet PvE 33% / 33% | none: a standing rule of the pet kind in PvE; the page does not call it an effect | `change:damage_taken`, `change:damage_dealt`; no term: "in PvE" as a condition |
| A7 | Pet +25% movement | none: a standing rule of the pet kind | `change:movement_speed`, `change:attack_speed`; no term: "not counted against their max movement or attack speed" |
| A8 | Pet death | clause (a clause started by the pet's death, acting on the owner) | `when:creature_dies` (who: ally) or no term "your animal companion dies"; `do:disable_skill` (which: all); `if:attribute_rank` (Beast Mastery); `do:death_penalty` (PvP); `do:leave_corpse` (pre-exploited); `if:profession` (owner primary or secondary ranger) |
| A9 | Pet resurrection / heal | clause (skills) | `do:resurrect`, `do:heal`; `to:animal_companion`; `if:animal_companion` (state: dead); `do:bring_companion`; `when:while_equipped` |
| A10 | Charm / release | clause (skill) and none (release is a service) | `do:charm_animal`; `aim:target_animal`; `if:animal_companion` (state: none); `if:creature_type` (charmable animal); no term: "more than 4 levels above you"; no term: release "to a pet tamer" |
| A11 | Pet attack buff | lasting (a buff on the pet, ended by its next attack or 10 s) | `kind:pet_attack`; `do:pet_attack`; `ends:after_triggers`, `ends:duration_elapses`; no term: "only one pet attack buff on your pet at a time" |
| B1 | Minion body | body | `lasting_kind:minion`; `change:allegiance`; `if:creature_type` (undead, summoned, fleshy: is not); `change:immunity` (no infusion); `do:no_drops_or_experience` |
| B2 | Minion armour / Health | none: the body's values by level formula and table | `change:armor`, `change:maximum_health`, `change:level`; `if:attribute_rank` (Death Magic, through the skill); no term: "3.75 x level + 5 ... rounded half to even" |
| B3 | Decomposition | lasting (a standing degeneration growing with time on the minion) | `change:health_degeneration`; no term: "increasing by 1 pip every 20 seconds"; `ends:bearer_dies` |
| B4 | Minion offence | none: the body's own attack | `change:attack_speed`, `change:damage_dealt`; `change:critical_hits`; no term: "once per 3.10 seconds" as a base attack interval |
| B5 | Minion control limit | none: a cap held by the master, read when a minion is created | `rule:summon_limit`; `if:attribute_rank` (Death Magic); `when:creature_created`; `do:destroy_creature` (which: minion; lowest health); no term: "only checked when a new minion is acquired" |
| B6 | Masterless | clause (started by the master's death) | `when:creature_dies` / `when:self_dies` of the master - no exact term for "the master dies"; `do:become_hostile`; `if:has_master` (has no); `to:minions_and_summons` (whose: masterless); `do:take_control` (Verata) |
| B7 | Per-minion rules | clause (Shambling/Jagged spawn, Vampiric heal, Celestial steal) and body (Flesh Golem fleshy) | `when:summoned_creature_dies` (shambling horror); `do:summon_creature`; `when:deals_damage` + `do:heal` (master); `do:steal_health`, `do:steal_energy`; `do:leave_corpse`; `rule:summon_limit` (one Flesh Golem, one Candy Golem, one celestial horror) |
| B8 | Minions window | none: user interface | no term: "lists minions and spirits controlled by the player" |
| C1 | Spirit body | body (decision 8) | `lasting_kind:spirit`; `change:immunity`; `change:healing_received` (no); `change:targetability` (by: enchantments, hexes); `if:creature_type` (spirit, fleshy: is not); `do:no_drops_or_experience` |
| C2 | Spirit Health / armour / energy | none: the body's values by level and Spawning Power | `change:maximum_health`, `change:armor`, `change:maximum_energy`, `change:energy_regeneration`, `change:level`; no term: "approximately level*20 health and approximately 2 + level*6 armor rating" |
| C3 | Spawning Power on created creatures | lasting (an attribute's standing change on what the creator makes) | `change:maximum_health` (percent); `if:attribute_rank` (Spawning Power); no term: "creatures you create (or animate) have 4% more Health" (the term has no "of created creatures" subject) |
| C4 | One spirit of a type in range | clause (started by creating a spirit, destroying the old one) | `ends:replaced_or_recast` (by: new spirit); `do:destroy_creature` (target spirit); `when:creature_created` (spirit); `if:near_spirit` (same type, spirit range) |
| C5 | Spirit attacks / creation | none: the body's own attack and creation timing | `change:damage_dealt`; `do:ignore_armor`; `change:attack_range`; no term: "will not attack until they are viewed" |
| D1 | Summoned-creature trait | none: a creature flag | `if:creature_type` (summoned); `to:minions_and_summons`; no term: "linked rather than controlled" |
| D2 | Asura summons | body | `lasting_kind:summoned_creature`; `rule:summon_limit` (one Asura Summon); `ends:creature_lifetime_elapses`; `ends:does_not_end` (caster's death) ; `change:level` |
| D3 | Ebon Vanguard Assassin | body | `do:summon_creature`; `ends:creature_lifetime_elapses`; `if:creature_type` (Charr); `rule:summon_limit` (many Assassins); `do:leave_corpse` (does not) |
| D4 | Summoning-stone ally | body; Summoning Sickness is lasting | `kind:consumable`; `do:summon_creature`; `ends:creature_lifetime_elapses`; `ends:does_not_end` (Sickness: dying); `rule:use_limit` (single-use); no term: "one summoned ally in an instance at a time"; no term: "at the player character's level" |
| D5 | Celestial / monster summons | body | `do:summon_creature`; `rule:summon_limit` (one celestial horror); no term: "maximum of 6" celestial attackers |
| E1 | Hero body | body (a party member with its own values) | `change:allegiance`; no term: "up to seven heroes"; `do:resurrect` (on dialogue) - no term for "whenever a hero has a line of dialogue" |
| E2 | Hero equipment | flat (weapon and armour numbers) and lasting (runes, insignias, inherent headpiece +1, inscriptions, mods) | `change:armor`, `change:attribute_ranks`, `change:damage_dealt`; no term: "customized to the character that controls them" |
| E3 | Hero armour by level | flat (the armour's rating, set by profession and level) | `change:armor`; `change:level`; no term: "armor rating dependent solely on their profession and level" |
| E4 | Hero attribute points | none: points the body holds, not worn | `change:attribute_ranks`; no term: "15 additional points at level 10 and at level 15", "Start out with 200 attribute points" |
| E5 | Hero level | none: experience growth | `change:level`; `do:gain_experience` |
| E6 | Mercenary heroes | none: an account service that shapes a hero's appearance | `change:appearance`; no term: "Absent armor components will be treated as invisible armor, but, function normally" |
| F1 | Henchman level / equipment | none: level set by location; equipment fixed | `change:level`; no term: "level depends on your current location", "Unmodified equipment" |
| G1 | Level | none: a body value that sets others | `change:level`, `change:maximum_health`, `change:armor`; no term: "damage multiplier" by level |
| G2 | Creature armour / Health / energy | none: the body's base values | `change:armor`, `change:maximum_health`, `change:maximum_energy`, `change:energy_regeneration`; `if:profession` |
| G3 | Boss | lasting (innate standing changes on the body) | `lasting_kind:passive_effect`; `change:health_regeneration`, `change:damage_dealt`, `change:activation_time`, `change:recharge`; `if:creature_type` (boss); `when:self_kills`/`when:party_kills` (victim kind: boss) + `do:morale_boost`, `do:recharge_skill`, `do:gain_experience` (double); `change:item_rewards` |
| G3a | Boss aura | none: a colour only; the page states no effect | no term: "colored aura" (`lasting_kind:aura` is "a named aura on a creature", an effect) |
| G4 | Boss-like foe | lasting (some boss standing changes) | `change:damage_dealt`; `if:creature_type` (boss: is not) |
| G5 | Natural Resistance | lasting (an always-active unseen buff) | `lasting_kind:passive_effect` (invisible); `change:duration_of_effects_on_bearer` (conditions, hexes; percent); `rule:cannot_be_disabled` |
| G6 | Hard mode on creatures | lasting (Hard Mode NPC Buff, a passive skill) and none (levels and health are the body's values in that mode) | `lasting_kind:passive_effect`; `change:attack_speed`, `change:activation_time`, `change:movement_speed`, `change:level`, `change:maximum_health`, `change:armor`; no term: "in hard mode" as a condition |
| G7 | Fleshy / corpses | none: a creature trait | `if:creature_type` (fleshy); `do:leave_corpse`; `change:immunity` (Bleeding, Disease, Poison); no term: corpse lifetime "approximately 45 seconds" |
| G8 | Ally status | none: a side | `change:allegiance`; `if:allegiance` |
| G9 | Experience from these bodies | none: a reward rule | `change:experience`; `do:no_drops_or_experience`; `do:gain_experience` (double) |

**Counts by route** (47 rows; a row with two routes is counted under each): body 9 (A1, B1, B7, C1,
D2, D3, D4, D5, E1); flat 2 (E2, E3); lasting 9 (A11, B3, C3, D4 Summoning Sickness, E2, G3, G4, G5,
G6); clause 6 (A8, A9, A10, B6, B7, C4); none 25 (A2, A3, A4, A5, A6, A7, A10 release, B2, B4, B5,
B8, C2, C5, D1, E4, E5, E6, F1, G1, G2, G3a, G6 values, G7, G8, G9).

---------------------------------------------------------------------------------------------------

# Cross-cutting rules met

- **Base values by level, not by gear, for most NPC bodies.** `Creature.html`: armour "3 * creature
  level + armor bonus" by profession; Health "level*20+80". `Level.html`: "For most NPCs their base
  health, hard mode bonus health, armor, damage multiplier, and experience needed ... are also directly
  linked to their current level. Exceptions to this are spirits, bosses, and boss-like foes." Pets
  (level*3+20, level*20+80), minions (3.75 x level + 5, Bone Fiend 2.84 x level + 3.1, Bone Minion
  2.9xlevel + 1.25), spirits (approximately 2 + level*6, approximately level*20) and heroes (a table by
  profession and level) each have their own armour rule.
- **What non-character bodies wear.** Only heroes wear equipment among these bodies: weapon, offhand,
  five armour pieces with a rune and insignia each, and weapon upgrades as a player does (`Hero.html`,
  `Hero_armor.html`, the guide). Henchmen have "Unmodified equipment". The pages for pets, minions,
  spirits and summons state nothing worn.
- **Rounding.** Minion armour formulas are "rounded half to even" (minion pages). Weapon spell duration
  under Spawning Power "is rounded to the nearest second, duration values ending in .5 are rounded
  down" (`Spawning_Power.html`). Pet critical multiplier "approximately sqrt2 (~141%) before rounding".
- **Caps.** Level cap 20 for "any entity" by experience (`Level.html` footnote 5); pets capped at 20;
  minion degeneration "capped to 10 pips" while its inherent degeneration "appears to be able to
  increase indefinitely"; experience multipliers "capped at 3.5x"; minion count by Death Magic; one
  pet, one Asura Summon, one summoning-stone ally per instance, one Flesh Golem / Candy Golem /
  Celestial Horror; up to seven heroes.
- **When a cap is checked.** The minion cap "is only checked when a new minion is acquired"; excess
  minions die lowest health first.
- **Owner's death.** Minions become masterless and hostile; Asura summons "stay linked to the caster,
  even if the caster dies"; Celestial Horror "will become masterless if their summoner dies".
- **Spawning Power** adds 4% Health a rank to "creatures you create (or animate)"; spirits' energy is
  "independent of level and Spawning Power rank".
- **Critical hits of non-weapon bodies.** Pets and minions do not hit for maximum damage on a critical
  but get the 1.414... factor; spirits "can cause critical hits, but they don't deal extra damage".
- **Hard mode** changes foes' level, Health and armour by table and formula, adds the Hard Mode NPC
  Buff, gives hostile spirits 100 armour and 41 energy, wild charmable animals armour "100-101", and
  does not change charmable animals' levels.
- **Weapon set swap:** not met on the pages of this group.

# Pages met and not read

`Death_leveling.html` (fetched, not read beyond its link from the pet pages), `Pet_Commander.html`
(fetched, not read), `Zaishen_Menagerie_Grounds.html` (read only for levels and tiers),
`Hero_behavior.html` (read only where it names spirits, pets or bodies), `Damage_calculation.html`
(searched for pet and minion damage; it has no such section), `Critical_hit.html` (read only for pets,
minions, spirits), `Death_Magic.html`, `Beast_Mastery.html`, `Spawning_Power.html` (read for their
inherent effects, not their skill lists), `Ritual.html`, `Binding_ritual.html`, `Nature_ritual.html`
(read for body rules, not their skill lists). Linked and not fetched: `Spirit_range.html`,
`Masterless` (no page; see below), `Strong_Natural_Resistance`, `Junundu.html`, `Positioning`, `Hero
flag`, `Hero_Control_panel.html`, `Hero_armorer.html`, `Mercenary_Hero_Slot.html`,
`Mercenary_Hero/Dialogue`, `Hero_skill_trainer.html`, `List_of_minion_skills.html`, `Corpse_control`,
`Undead Sensitivity to Light`, `Soul Reaping`, `Signet of Capture`, `Morale`, `Infusion` (read for
allies only), each pet species page, each Asura summon NPC page, each summoning-stone ally page, each
spirit's page (excluded by the task), `Animate_*` skill pages other than Flesh Golem and Bone Horror.

# Pages asked for that could not be found

- **Pet evolution, pet level** - no page of their own; searched `Pet_evolution`, `Evolution`,
  `Evolve`, `Pet_level`. Their content is the "Evolution" and "Behavior" sections of
  `Animal_companion.html` (= `Pet.html`), and the tiers on `Zaishen_Menagerie_Grounds.html`.
- **Hero_equipment** - no page; searched `Hero_equip`, `Hero_weapon`, `Hero_gear`, `Hero_inventory`.
  Hero equipment is the "Customization" section of `Hero.html`, `Hero_armor.html`, and the "Equipping
  Heroes" section of `Guide_to_Hero_Basics_and_Optimization.html`.
- **Henchman equipment / level** - no page; searched `Henchm[ae]n_(armor|armour|equip|weapon|level)`.
  `Henchman.html` "Levels" and the guide's "Unmodified equipment" are all the pages read state.
- **Creature level** - no page; searched `Creature_level`. Read `Level.html` and `Creature.html`.
- **Boss aura** - `Boss_aura.html` is the same text as `Boss.html`; its "Aura" section is colours only.
- **Summoned creature / summoning-stone creatures** - found as `Summoned_creature.html` and
  `Summoning_stone.html`.
- **Masterless minion** - `Masterless_minion.html` is empty in the scrape; the rule is on `Minion.html`.
- **Allies** - `Allies.html` is empty in the scrape; read `Ally.html`.
