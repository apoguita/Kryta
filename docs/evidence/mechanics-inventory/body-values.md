# Inventory: what a body holds (the values a creature or character has)

Source: the scrape `frenkey-derp/scraped_wiki`, folder `pages/`. Every entry names the page file(s)
it was taken from. Text in double quotes is the wiki's own wording. Where a field says "the page does
not say", the page(s) read for that entry do not state it. Nothing here is from memory.

Notes on the scrape that affect this file:

- Several page names are redirects and return the same text as another page. These were confirmed by
  fetching both: `Maximum_health.html` = `Health.html`; `Energy_regeneration.html`,
  `Energy_degeneration.html`, `Energy_gain.html`, `Energy_recovery.html` = `Energy.html`;
  `Overcast.html` = `Exhaustion.html`; `IAS.html` = `Attack_speed.html`; `Morale_boost.html` =
  `Morale.html`; `Secondary_profession.html` = `Profession.html`; `Speed_boost.html` =
  `Movement_speed.html`; `Armor_level.html` = `Armor_rating.html`; `Customized_weapon.html` =
  `Customized.html`; `Natural_regeneration.html` = the "Automatic regeneration" section of
  `Health_regeneration.html`.
- Two formulas are pictures in the wiki and have no text in the scrape: the armor penetration formula
  on `Armor_calculation.html` (image "Damage calculation formula22.png") and the armor/damage
  equation on `Armor_rating.html` (image "Armor rating formula.png"). Only the tables next to them
  could be read.
- Profession columns in some tables are icons; the profession order was read from the icon titles in
  the HTML.

---------------------------------------------------------------------------------------------------

## 1. Health

**Pages:** `Health.html` (also served as `Maximum_health.html`), `Health_gain.html`,
`Health_loss.html`, `Death.html`.

**What it is:** "Health represents the amount of damage a creature can take before death."

**What kind of thing:** a value a body holds (a current value and a maximum value).

**What it reads:** level, equipment, runes, insignias, consumables, Morale Boost, Death Penalty,
skills (see Maximum health, entry 2).

**What it changes:** "When a character's health reaches zero, that character will die."

**How long it lasts and how it ends:** the page does not say (it is permanent while the creature
exists).

**How it stacks:** not applicable.

**What triggers it, and what it triggers:** reaching zero triggers death (`Health.html`,
`Death.html`: "Death occurs whenever a creature's health drops to zero.").

**Limits and caps:** maximum health cannot go below 1 (entry 2).

**Interactions:**

- Ways health goes up (`Health_gain.html`): "Health gain can be caused by six different mechanics:
  Healing; Health regeneration; Life stealing and Life Draining; Resurrection; Health increase due to
  an increase in maximum health; Direct health gain through skills or effects".
- "Direct health gain is not healing. It is unaffected by healing modifiers and does not trigger
  skills that trigger on healing (e.g. Scourge Healing). Unlike healing, skills that cause health gain
  can increase a spirit's health."
- "An increase of your health or an increase of health caused by your skills is displayed as a blue
  number. This does not include health increases by regeneration or increases in maximum health."
- Ways health goes down (`Health_loss.html`): "Health loss can be caused by seven different
  mechanics: Damage; Health degeneration; Sacrifice; Life stealing and Life Draining; Health decrease
  due to a decrease in maximum Health; The loss of all health due to an instant death effect; Direct
  health loss which does not fit into any of the above categories". "Often health loss is used to
  refer specifically to this final category of health loss. When a skill's description refers to
  health loss, this is the type of health loss it refers to."
- Sacrifice (`Health_sacrifice.html`, lead only): "After successfully activating these skills, you
  forfeit a fraction of your maximum health, making it possible to sacrifice yourself to death."
  "Sacrifice counts as health loss and cannot be eliminated by any means, although you can reduce
  sacrifice costs by lowering your maximum health. Similar to Life Stealing, if a character uses a
  skill or effect that would sacrifice more Health than it actually has, it will lose all of its
  health plus 1. Health sacrifice also ignores the short span after resurrection during which
  accumulating of Death Penalty would be prevented."
- Health-bar colouring (`Health.html`): "Disease/poison coloration overrides bleeding coloration, and
  hex coloration overrides bleeding and disease/poison coloration. Deep Wound coloration is shown
  alongside other health bar coloration effects."
- Skills keyed on health fractions, listed by `Health.html` by threshold: ally 80% or less; ally less
  than 75%; ally less than 50%; ally less than 25%; foe more than 90%; foe more than 50%; foe less
  than 50%; foe less than 33%; non-spirit creature less than 90%; user more than 50%; user less than
  75%; user less than 50%; user less than 25%; "target has more health than you"; "foe has less
  health than you".
- Adrenaline is gained from the share of maximum health lost to damage (entry 11).

**Exceptions and anomalies:** none listed on `Health.html`.

**Where the wiki is unsure:** `Health_gain.html` and `Health_loss.html` both carry "Warning: Key
elements of this terminology-related article are incomplete."

---------------------------------------------------------------------------------------------------

## 2. Maximum health

**Pages:** `Health.html` (section "Maximum health"), `Level.html`, `Creature.html`,
`Effect_stacking.html`, `Deep_Wound.html` (lead and mechanics only).

**What it is:** the top of the health value; for player characters it is set by level and then
modified.

**What kind of thing:** a value a body holds.

**What it reads:**

- Level: "Roleplaying characters start at level 1 with 100 health. This increases at 20 health per
  level up to a maximum of 480 health at level 20."
- "This total can be modified by equipment, runes, insignias, consumables, Morale Boosts, Death
  Penalty, and skills."
- For creatures (`Creature.html`): "Most creature's maximum health follows the simple formula
  level*20+80. In Hard mode, foes have an extra 20 health for each level above 20. Enemy Dervishes in
  PvE do not have an additional 25 health."
- `Health.html`: "In hard mode, foes have 20 additional maximum health for every level above 20."

**What it changes:** current health moves with it: "Any effects that increase or decrease maximum
health temporarily also have an effect on that character's current health. For instance, if a
character has 400 of 500 health, and switches to shield with an of Fortitude suffix, then that
character will have 430 of 530 health."

**How long it lasts and how it ends:** each modifier lasts as long as its source (equipment while
worn, skill while active); the page gives no general rule.

**How it stacks:** see the sources below; `Effect_stacking.html`: "Health and energy bonuses on armor
stack, except for Runes of Vigor (which are non-stacking)." "Health and energy bonuses on weapons
stack (although: see the bug notes below)." (The scrape's page shows no bug notes below that line.)

**What triggers it, and what it triggers:** a change of maximum health changes current health by the
same amount (quote above).

**Limits and caps:**

- "Although it is possible to reduce health in this way, a character cannot decrease their maximum
  health below 1, and decreases in maximum health will never reduce current health below 1."
- `Effect_stacking.html` cap table: Maximum health, negative cap "1"; "The minimum cap also apply to
  single effects (not just multiple sources)."
- "With maximum runes and insignias an additional 130 health can be gained, making the maximum health
  for all professions other than Dervish 610; Dervish basic armor includes a 25 health bonus, making
  the maximum 635. Weapons and skills can then increase the maximum health even further."

**Interactions (sources that raise or lower it):**

- "The Rune of Vigor, Rune of Vitae and Survivor Insignia armor upgrade components increase maximum
  health. Some consumables (i.e. Birthday Cupcake, Candy Apple, Grail of Might, and Pahnai Salad) and
  blessings (i.e. Blessing of the Kurzicks/Luxons, Holy Blessing, and Strength of the Oak) increase
  maximum health."
- "Major and superior attribute runes, and Deep Wound decrease maximum health."
- Weapons table (`Health.html`): martial weapon suffix +30; staff prefix +30, suffix +30; wand none
  ("Wands have no upgrades that increase maximum health"); focus item suffix "+30", "+45 (while
  enchanted or in a stance)", "+60 (while hexed)", inscription "-20 (+5 armor)"; shield suffix "+30",
  "+45 (while enchanted or in a stance)", "+60 (while hexed)". "There are no inscriptions that
  increase maximum health".
- Skills that raise it (from the page's table, values as printed): "To the Limit!" +10...50...60;
  Avatar of Melandru +150 (PvP +100); Defy Pain +90...258...300; Dragon Empire Rage "200 maximum
  health (15 seconds)"; Empowerment "Allies in range holding an item gain 15...39...45 maximum Health
  and 10 maximum Energy"; Endure Pain +90...258...300; Energy Boon "Maximum Health for you and target
  ally is increased by 1...3...3 for each point of maximum Energy"; Eternal Aura +100; Feel No Pain
  "+200...300 maximum Health if you are drunk when activating this skill"; Fertile Season "Creatures
  in range have +50...130...150 maximum health and +8 armor. Does not affect spirits."; Generous Was
  Tsungrai +50...122...140; Great Dwarf Armor +60; Heart of the Norn "+50...100 maximum Health in
  Norn territory"; Intimidating Aura +40...88...100; Signet of Stamina +50...250...300 ("Ends if you
  hit with an attack"); Symbiosis "+27...125...150 maximum health for each enchantment on them. Does
  not affect spirits."; Vital Blessing +40...168...200; Vital Boon +40...88...100; Vital Weapon
  +40...148...175.
- Skills that set it outright: Raven Blessing "you have 80 armor, 660...700 Health"; Ursan Blessing
  "you have 100 armor and 750...790...800 Health"; Volfen Blessing "80 armor, 660...700 Health and
  2...4 Health regeneration" (each: "All your attributes are set to 0").
- Deep Wound (`Deep_Wound.html`): "Deep wound is a condition that lowers the affected character's
  maximum health by 20%, and reduces healing effectiveness by the same amount." "Deep wound will never
  reduce your maximum health by more than 100 health, even if your maximum health was more than 500.
  The health lost is also removed from your current health". "Deep wound can never kill you by itself;
  the 'health loss' will not take effect until it is triggered through gaining or losing health
  (excluding health regeneration). If deep wound would bring you below 0 health, you will not die
  unless it is triggered; if triggered by health gain, then you will only die if that health gain does
  not bring your health above zero." "Characters who are at full health with a deep wound are still
  considered to be at full health, so skills such as Edge of Extinction will not trigger." "Skills
  with effects on targets that have lower health (like Thrill of Victory) are calculated based on the
  reduced health amount caused by deep wound."
- Morale Boost raises base health only; Death Penalty lowers maximum health (entries 31 and 32).
- Journey to the North: "grants characters a base health of 480" (entry 47).
- GvG: holding the flag stand "grants the team's Guild Lord an additional +300 maximum Health for the
  rest of the match" (`Morale.html`).
- Pre-Searing (`Level.html` footnote 4): "In Pre-Searing, most level 1 foes have a lower 80 health
  instead. Exception to this are River Skale with 70 and Bandit Firestarters with 100".

**Exceptions and anomalies:** the level-to-health link does not hold for "spirits, bosses, and
boss-like foes" (`Level.html`).

**Where the wiki is unsure:** `Creature.html` says "Most creature's maximum health follows the simple
formula" - "most", not all. Note that `Level.html` gives base health 100 at level 1 and 480 at level
20 for both characters and NPCs, which matches level*20+80.

---------------------------------------------------------------------------------------------------

## 3. Health regeneration (and the shared regeneration/degeneration scale)

**Pages:** `Health_regeneration.html`, `Health.html`, `Pip.html`, `Regeneration.html`
(disambiguation), `Effect_stacking.html`.

**What it is:** "Health regeneration represents the ability of characters and NPCs to rebuild their
health over time. It is represented pips next to (or on) the Health Bar; each arrow means 2 health
per second."

**What kind of thing:** a value a body holds (a signed rate, in pips), fed by effects on the body.

**What it reads:** every active effect that grants regeneration or degeneration; natural
regeneration (entry 4); innate regeneration of some NPCs (bosses, entry 44).

**What it changes:** health, at 2 per second per pip. `Pip.html`: "Health Bar: Each pip denotes 2
Health gained or lost each second (maximum 10 pips)."

**How long it lasts and how it ends:** as long as its sources last.

**How it stacks:** additive across sources, then capped: "Regeneration caps at +10 and degeneration
at -10. For example, if you under the effects of a skill that grants +6 regeneration and another that
offers +5, your total regeneration will be limited to +10. However, the cap is applied after all
calculations are made, so if, in the same example, you are hexed for -3 degeneration, your net
regeneration will be +8 (= +6 + 5 -3)."

**What triggers it, and what it triggers:** "Health regeneration does not count as healing and
degeneration does not count as damage, so they do not trigger effects from skills that depend on
direct health gains or damage losses."

**Limits and caps:** +10 / -10 net (`Health.html`: "Health regeneration/degeneration does not stack
more than +10 or -10."). `Effect_stacking.html`: "Health or energy regeneration: +10 / -10. These
caps also apply to single effects (not just multiple sources)."

**Interactions:**

- Degeneration is the same scale: "All effects that cause health degeneration stack and are negated
  1:1 by health regeneration." (`Health_degeneration.html`)
- Deep Wound's healing reduction "does not affect life stealing, health gain, and health regeneration
  skills (i.e. Troll Unguent and Healing Breeze) or natural regeneration." (`Deep_Wound.html`)
- Deep Wound's deferred health loss is not triggered by regeneration ("excluding health
  regeneration").
- Sources listed on the page (skill text as printed; pattern is "+N Health regeneration"): flat
  values (e.g. Healing Breeze +4...8...9, Mending +1...3...4, Troll Unguent +3...9...10, Restful
  Breeze +10 "Ends if target ally attacks or uses a skill"); per-condition values ("I Will Survive!"
  "+3 Health regeneration for each condition on you"; Conviction "1...3...3 Health regeneration for
  each condition you have"; Melandru's Resilience "+4 Health regeneration and +1 Energy regeneration
  for each condition and hex on you"; Resilient Was Xiko "+3 Health regeneration for each hex or
  condition on you"); per-enchantment (Mystic Regeneration "+1...3...4 Health regeneration for each
  enchantment (maximum of 8) on you", PvP "maximum of 3"); conditional on health (Shroud of Distress
  "No effect unless your Health is below 50%"; "Never Surrender!" "Only affects party members below
  75% Health"); conditional on Overcast (Ice Spear "+1...3...4 Health regeneration for 5 seconds if
  Overcast"); paired with degeneration on a foe (Life Siphon, Life Transfer); area sources (wells,
  wards, spirits: Well of Blood, Ward Against Harm, Recuperation "Non-spirit allies within range");
  environment (Fount Of Maguuma "+1 Health regeneration while standing in the magical waters",
  Healing Fountain "+3 Health regeneration to all non-undead").
- "The Armor of Salvation, Bowl of Skalefin Soup, and War Supplies consumables provide health
  regeneration." "The Aura of Light, Blessing of the Kurzicks/Luxons, and Holy Blessing blessings
  provide health regeneration."
- The page's table of total healing: 1 second at +1 = 2 hp ... at +10 = 20 hp; the second row reads
  50, 100, ... 500 hp for +1 ... +10 (its duration label was a number-only cell; 25 seconds is the
  duration that gives those totals at 2 health per pip per second, but the scrape text for that cell
  was not captured).

**Exceptions and anomalies:** `Health_degeneration.html`: "Anomaly. The descriptions of the majority
of skills causing health degeneration use the double negative phrasing of -[n] health degeneration
rather than the more technically correct, -[n] health regeneration."

**Where the wiki is unsure:** nothing marked.

---------------------------------------------------------------------------------------------------

## 4. Natural (automatic) health regeneration

**Pages:** `Health_regeneration.html` (section "Automatic regeneration"; also served as
`Natural_regeneration.html`), `Health.html` (section "Natural regeneration").

**What it is:** regeneration a body gets by itself when out of active combat.

**What kind of thing:** an effect on a body, driven by a rule about timing.

**What it reads:** whether the body is "in active combat", time since that stopped, and current
health below maximum.

**What it changes:** adds pips of health regeneration.

- `Health.html`: "If a character is at less than full health, is not attacking, not taking damage
  from attacks, not using offensive skills, not being targeted by offensive skills, and has not lost
  health for 5 seconds, their health will begin to regenerate slowly, at a rate that increases the
  longer the above conditions are met." Table: time (seconds) 5, 7, 9, 11, 13, 15, 17 gives health
  regeneration +1, +2, +3, +4, +5, +6, +7.
- `Health_regeneration.html`: "For player characters, automatic health regeneration begins with 1 pip
  of regeneration after a few seconds and will increase every few seconds to a max of 7 pips of
  regeneration (i.e. 14 health per second). This adds to any existing regeneration, so a character
  with any other effect granting +3 health regeneration can get up to +10 just by not engaging in
  active combat."

**How long it lasts and how it ends:** until active combat resumes. The page's list:

- "Players are considered 'not in active combat', while not currently losing health nor attacking or
  targeting spells or signets on enemies or having signets and spells targeted on them."
- "Sacrificing health will end automatic regeneration."
- "Carrying a weapon with a vampiric property will prevent automatic regeneration if no other effect
  counteracts the health loss. If any other effect brings health regeneration to 0 or more (e.g.
  Fount Of Maguuma), the automatic health regeneration may start."
- "Activating healing skills that target yourself will not interfere with automatic regeneration."
- "Effects that increase health regeneration can offset conditions that cause health degeneration. If
  the balance of all such conditions is +0 or better, you will gain automatic regeneration."
- "Being targeted by enemy spells or signets will end your automatic health regeneration even if the
  skills are not successfully activated e.g. cancelled."
- "Targeting spells or signets on enemies will end your automatic health regeneration even if the
  skills are not successfully activated e.g. cancelled."
- "Receiving non-zero damage, or attacking or activating a skill that targets an enemy will end
  automatic regeneration."
- "Activating shouts on enemies or PBAoE spells (e.g. Shockwave) or well spells will not stop your
  automatic health regeneration."
- "This means that characters can stay in the middle of a combat, attacked by many enemies, and still
  gain the automatic health regeneration as long as they do not lose health, do not activate spells
  and signets that target enemies and are not targeted by enemy spells or signets."
- `Health_degeneration.html`: "Characters suffering health degeneration do not automatically
  regenerate health."

**How it stacks:** "This adds to any existing regeneration"; the +10 cap applies to the sum.

**Limits and caps:** maximum 7 pips.

**Interactions:** as listed above (sacrifice, vampiric weapons, degeneration, being targeted,
damage).

**Exceptions and anomalies:** "For NPCs, regeneration exists in a per-case basis. Some NPCs have
innate regeneration, others gain regeneration when passive like players do, others depend solely on
skills to gain health regeneration, while others doesn't have any kind of regeneration at all."
"Both playing characters and most NPCs will receive health regeneration when not in active combat."

**Where the wiki is unsure:** the two pages differ in precision: `Health.html` gives exact seconds (5,
7, ... 17); `Health_regeneration.html` says "after a few seconds" and "every few seconds".

---------------------------------------------------------------------------------------------------

## 5. Health degeneration

**Pages:** `Health_degeneration.html`, `Infusion.html`.

**What it is:** "Health degeneration is the constant loss of a creature's health caused by various
effects, notably conditions and hexes."

**What kind of thing:** an effect on a body feeding the same signed rate as health regeneration.

**What it reads:** the sources active on the body.

**What it changes:** "If the total degeneration is stronger than total health regeneration, it is
represented by left-facing pips on the health bar; each pip represents a loss of two health per
second."

**How long it lasts and how it ends:** as long as its sources.

**How it stacks:** "All effects that cause health degeneration stack and are negated 1:1 by health
regeneration."

**Limits and caps:** "The maximum degeneration is capped at 10 pips (i.e. a net loss of 20 health per
second)." `Infusion.html`: "The game caps health degeneration at -10; any degeneration beyond -10
hinders health regeneration, but does not result in additional loss of health."

**What triggers it, and what it triggers:** it does not count as damage (entry 3).

**Interactions (sources):**

- Conditions: "Four of the ten conditions cause health degeneration." Bleeding 3 pips, Burning 7,
  Disease 4, Poison 4.
- Hexes and other skills listed, with printed values: Conjure Phantasm -5; Conjure Nightmare -8;
  Life Siphon -1...3...3 (and +1...3...3 regeneration to the caster); Life Transfer -3...7...8 (and
  the same as regeneration to the caster); Faintheartedness -0...2...3; Suffering -0...2...3;
  Parasitic Bond -1; Malaise "Causes -1 Energy degeneration ... You have -1 Health degeneration";
  Wither "-2...4...4 Health degeneration and -1 Energy degeneration"; Migraine -1...7...8; Crippling
  Anguish -1...7...8 (PvP -1...4...5); Illusion of Pain -3...9...10; Holiday Blues "-15 Health
  degeneration (30 seconds)"; Tongue Lash "-12 Health degeneration"; Spectral Agony "-1...30 Health
  degeneration"; Life Drain (environment) "-15 Health degeneration".
- Conditional on another state: Lacerate "Bleeding creatures in range have -2 Health degeneration";
  Toxicity "Poisoned or Diseased creatures within range have -2 Health degeneration"; Ulcerous Lungs
  "-4 Health degeneration to any of these foes that are Bleeding"; Teinai's Prison "Foes with Cracked
  Armor have 5...8...9 Health degeneration"; Aspect of Decay "if you are Poisoned or Bleeding, you
  suffer an additional -4 Health degeneration".
- Scaling with another value: Ether Nightmare "-1 Health degeneration for each point of Energy lost
  (10 seconds)".
- Accumulating: Extensive Plague Exposure "causes accumulated -1 Health degeneration every 60
  seconds".
- "Weapons with a Vampiric or Vampiric strength modifier cause 1 pip of degeneration each."
- "Minions have inherent health degeneration."
- "Drink from the Chalice of Corruption causes your character to suffer 2 pips of degeneration until
  the quest is resolved."
- "Characters suffering health degeneration do not automatically regenerate health."
- Health bar: "The pink color change of the health bar when suffering from degeneration from a hex
  will appear even if the health degeneration value is 0."
- Infusion (`Infusion.html`): Spectral Agony on a body by number of infused armor pieces 0/1/2/3/4/5:
  health degeneration 30/13/9/7/5/3; damage per second 81/42/29/22/16/9; total health loss
  505/310/235/180/130/75; slow effect 80%/33%/23%/18%/12%/7%. "Heroes are always infused", "Pets are
  always infused", "Summoning stone allies are not infused", henchmen are infused except in listed
  missions.

**Exceptions and anomalies:** the "double negative" anomaly quoted in entry 3. Several listed skill
values exceed the -10 cap on their own (Holiday Blues -15, Tongue Lash -12, Life Drain -15, Spectral
Agony up to 30); the cap rule above is what the wiki says applies.

**Where the wiki is unsure:** nothing marked.

---------------------------------------------------------------------------------------------------

## 6. Energy

**Pages:** `Energy.html` (also served as `Energy_regeneration.html`, `Energy_degeneration.html`,
`Energy_gain.html`, `Energy_recovery.html`), `Death.html`.

**What it is:** "Energy is the main resource cost used to pay skill costs."

**What kind of thing:** a value a body holds (current and maximum).

**What it reads:** profession armor, weapons, attributes (Energy Storage), Morale Boost, Death
Penalty, Overcast, consumables, blessings, skills.

**What it changes:** pays skill energy costs.

**How long it lasts and how it ends:** `Death.html`: "Death also causes the loss of all energy and
adrenaline, removes most effects and prevents energy regeneration."

**Limits and caps:** current energy can be negative: "Anything that changes maximum energy will also
have an effect on current energy - in this way, it is possible for characters to have negative
energy, although the UI will still indicate 0 energy. Energy will continue to regenerate at the same
rate while it is below 0. This mechanic can be used to avoid energy denial."

**Interactions:**

- Rounding of percentage energy effects (`Energy.html` notes; the section is flagged incomplete):
  "Similar to duration effects, the percentage energy effects of Attuned Was Songkai are rounded up
  from 0.5." "Unlike duration effects, the percentage energy effects of Auspicious Incantation,
  Elemental Attunement, Master of Magic, and Quickening Zephyr are rounded down from 0.5." "The
  percentage of energy recovered through Elementalist attunements, except Elemental Attunement, are
  rounded half to even, e.g. 2 energy is recovered from a 5 energy spell, but 6 energy is recovered
  from a 15 energy spell and so on."
- Energy gained from attributes: Soul Reaping, Critical Strikes, Leadership (entries 21, 24, 26);
  Zealous weapons (entry 40).
- Energy cost reduced by Expertise and Mysticism (entries 19, 27).
- Weapon swapping changes maximum and therefore current energy (entry 42).

**Exceptions and anomalies:** none listed.

**Where the wiki is unsure:** the notes block containing the rounding rules is headed "Warning: This
key section of the article is incomplete."

---------------------------------------------------------------------------------------------------

## 7. Maximum energy

**Pages:** `Energy.html`, `Creature.html`, `Basic_armor.html`, `Energy_Storage.html`, `Morale.html`.

**What it is:** the top of the energy value.

**What kind of thing:** a value a body holds.

**What it reads and what it changes:**

- "All professions, regardless of level, have an innate capacity of 20 energy, and 2 pips of energy
  regeneration. This can be increased using armor, weapons, or in the case of elementalists,
  attributes. Nearly all professions' basic armor provides extra energy, and this can be further
  increased using Runes of Attunement and Radiant Insignias."
- "Energy Storage, the Elementalist's primary attribute, can also increase maximum Energy by 3 per
  attribute rank. Maximum energy can also be increased by a Morale Boost, consumables (i.e. Birthday
  Cupcake, Candy Apple, and Grail of Might), blessings (i.e. Chaotic Power and Disciple of Energy),
  and selective skills (i.e. Edification)."
- "Overcast and Death Penalty decrease characters' maximum energy."
- Basic armor table (profession: additional regeneration, additional energy, total regeneration,
  total energy): Warrior +0, 0, +2, 20. Ranger +1, 5, +3, 25. Dervish +2, 5, +4, 25. Assassin +2, 5,
  +4, 25. Paragon +0, 10, +2, 30. Elementalist, Monk, Mesmer, Necromancer, Ritualist +2, 10, +4, 30.
- Weapons table (item: inherent / prefix / suffix / inscription): Martial weapon: - / - / - / +5.
  Staff: +10 / +5 / - / "+5 (conditional), +7 (conditional), +15 (-1 energy regeneration)". Wand: - /
  - / - / "+5 (conditional), +7 (conditional), +15 (-1 energy regeneration)". Focus item: "+6
  (unconditional), +12 (with attribute requirement)" / - / - / "+15 (-1 energy regeneration)".
  Shield: none.
- Creatures (`Creature.html`): "A creature's energy is based on their profession and is usually as
  follows": Warrior 20, Ranger 30, Monk 40, Necromancer 40, Mesmer 40, Elementalist 40, Assassin 30,
  Ritualist 40, Paragon 30, Dervish 30.
- Skills: Empowerment "10 maximum Energy" to allies holding an item (`Health.html` table).

**How it stacks:** additive across the sources; Runes of Attunement stack with each other
(`Rune_of_Attunement.html`: "The energy bonus from two or more Runes of Attunement will stack.").

**Limits and caps:** "It is possible for an elementalist to reach 136 maximum energy without using
any skills, consumables, titles or effects; by utilizing a combination of beneficial consumables,
skills, and effects, energy can reach a maximum of 214." The page's sum without temporary effects:
base 20 + 10 class armor = +30; Energy Storage total rank 16 = +48; 5 Radiant Insignias = +8; 4 Runes
of Attunement = +8; wand "Seize the Day" = +15; focus with 12 energy and "Live for Today" = +27;
total 136. Unrestricted: +30; Energy Storage total rank 20 = +60; +8; 5 Runes of Attunement = +10;
+15; +27; Chaotic Power +26; Grail of Might +10; Candy Apple +10; Birthday cupcake +10; total 206;
with "10% Morale Boost" 214. Footnote: "The 10% bonus from a Morale Boost is 10% of (20 + 60) based
on the base energy and the energy granted by Energy Storage ranks; all other sources do not get
increased by 10%."
- Overcast "can reduce your maximum energy below zero" (entry 9).

**Interactions:** current energy follows changes of maximum (entry 6). "Unlike in many other
role-playing games, energy regeneration is not based on maximum energy." (`Energy_Storage.html`)

**Exceptions and anomalies:** the "Seize the Day" and "Live for Today" inscriptions "both incur a -1
energy regeneration".

**Where the wiki is unsure:** creature energy is "usually" as tabled.

---------------------------------------------------------------------------------------------------

## 8. Energy regeneration and energy degeneration

**Pages:** `Energy.html`, `Pip.html`, `Upkeep.html`, `Effect_stacking.html`, `Creature.html`,
`Basic_armor.html`, `Zealous.html`.

**What it is:** "Energy regeneration, also known as energy recovery, is the rate at which a character
regains energy. Each pip of Energy regeneration generates 1 Energy every 3 seconds."

**What kind of thing:** a value a body holds (a signed rate, in pips).

**What it reads:** base 2 pips; profession armor (table in entry 7; `Basic_armor.html` shows the
"Energy recovery +1" bonuses sitting on particular armor pieces); weapon and focus drawbacks; upkeep
of maintained enchantments; skills.

**What it changes:** energy, 1 per 3 seconds per pip.

**How it stacks:** additive, then capped.

**Limits and caps:** "Though the conditions are rarely met, there is a regeneration/degeneration cap
of 10 for energy. Although there is generally no additional penalty for energy degeneration beyond
10 pips, if you are maintaining enchantments, having 11 or more pre-cap energy degeneration will
cause you to lose maintained enchantments until your pre-cap degeneration is brought down to 10."

**Interactions:**

- "All characters have a base Energy regeneration of 2, that may be modified by each profession's
  armor as described above. Hostile NPCs typically follow the same rule but have an additional pip of
  regeneration." `Creature.html`: "Monsters also generally have one additional pip of energy
  regeneration."
- "Some weapons and focus items cause energy degeneration as a drawback of their bonuses. Some
  Enchantments also cause Energy degeneration in the form of an Upkeep cost, which must be paid in
  order to maintain them."
- Upkeep (`Upkeep.html`): "Each upkeep requires 1 pip of energy regeneration to keep it up."
  "Once an Upkeep skill is active, it can be sustained indefinitely as long as these conditions are
  met: The number does not exceed -10 pips of energy regeneration, or otherwise cause the caster's
  energy to fall below zero. The target(s) are separated with a distance no-greater than compass
  range." "If the user's energy reaches zero while under the effects of energy degeneration, the user
  will lose as many maintained enchantments until the caster's energy regeneration is zero or
  higher." "If you cannot afford the upkeep cost (and your energy reaches zero), the most recent
  maintained enchantments are cancelled until you aren't losing energy anymore". "The total number of
  maintained enchantments is limited to current energy regeneration + 10. Skills like Ether Prodigy
  and Blood is Power can increase a character's energy regeneration above the usual limit, allowing
  for additional upkeep to be maintained. If the total energy degeneration exceeds 10, maintained
  enchantments will be cancelled until your energy degeneration is 10. There is no grace period for
  this." "There is a brief grace period after an ally leaves compass range ... during which upkeep
  will not be dropped."
- `Effect_stacking.html`: "The maximum number of maintained enchantments is limited only by your
  energy regeneration; you can never have your net energy regeneration at less than -10 (any
  maintained enchantments in excess of that cap will be lost). For example, a Monk can maintain a
  maximum of 14 enchantments."
- Death "prevents energy regeneration" (`Death.html`).
- Energy keeps regenerating at the same rate below 0 (entry 6).
- Zealous weapons: "-1 energy regeneration" (entry 40).
- Skills seen granting or removing energy regeneration in the pages read: "Tango Down!" "+1 Energy
  regeneration"; Cry of Madness "+1 Energy regeneration"; Melandru's Resilience "+1 Energy
  regeneration for each condition and hex on you"; Succor "+1 Energy regeneration"; Well of Power "+2
  Energy regeneration"; Ether Prodigy "+6 Energy regeneration"; Malaise and Wither "-1 Energy
  degeneration"; Crystal Haze "-1 Energy degeneration".

**Exceptions and anomalies:** "The term Energy recovery is shown in the description of armor pieces,
while the identical term Energy regeneration is used in the description of weapons and skills."

**Where the wiki is unsure:** "Hostile NPCs typically follow the same rule"; "Monsters also
generally have".

---------------------------------------------------------------------------------------------------

## 9. Overcast (formerly Exhaustion)

**Pages:** `Exhaustion.html` (also served as `Overcast.html`).

**What it is:** "Overcast is a resource cost required by some elementalist skills and by some effects
(usually triggered by skill usage). It is the energy equivalent of a Deep Wound, reducing your
maximum energy by a fixed amount (3, 5 or 10), and is cumulative with prior overcast."

**What kind of thing:** a value a body holds (an amount of maximum energy currently locked out), and
also a property of a skill (a cost).

**What it reads:** the overcast cost of the skill or effect.

**What it changes:** maximum energy, down by the overcast amount. "Overcast has no effect on your
available energy unless your post-overcast maximum energy is less than your current energy. For
example, if your base energy is 30, Shocking an opponent drops your available energy to 20, while
using some other 5 energy skill would reduce it to 25. In contrast, after a weapon swap, your
available energy can change."

**How long it lasts and how it ends:** "dissipates over time at the rate of 1 maximum energy regained
every 3 seconds". "Overcast can only be reduced by waiting it out; it persists even after death. It
can be removed entirely by zoning." "Whether dead or alive, your maximum energy restores at the same
rate of 1 energy per 3 seconds, which means it takes 30 seconds to completely eliminate the impact of
10 points of overcast."

**How it stacks:** "cumulative with prior overcast".

**What triggers it, and what it triggers:** "The effect is triggered at the start of activation, so
the user is overcast even if the skill is canceled or interrupted." Skills with a bonus "if Overcast"
read whether any overcast is present (list on the page: Arc Lightning, Flare, Ice Spear, Lava Font,
Lightning Strike, Magnetic Aura, Magnetic Surge, Phoenix, Rust, Shell Shock, Smoldering Embers, Stone
Daggers, Swirling Aura, Whirlwind); Second Wind: "You gain 1 Energy and 5 Health for each point of
Overcast."

**Limits and caps:** "Repeated use of skills that cause overcast can reduce your maximum energy below
zero."

**Interactions:**

- "Unlike Deep Wound, Overcast is not a condition; it does not trigger skills depending on conditions
  and cannot be removed by generic condition removal skills."
- Caused on others: Arcane Languor "Target foe's spells cause 10 Overcast"; Crystal Haze "Causes 10
  Overcast whenever foes use an Energy skill"; Equinox "Overcast-causing spells cast within range
  cause an additional 10 Overcast"; Exhausting Assault "Inflicts 10 Overcast if the interrupted action
  was a spell"; Iron Mist "you are Overcast by 3 points"; Over the Limit "Continuously gain Overcast
  while active"; "Aspect of Exhaustion inflicts 10 overcast every 30 seconds."; "Sheer Exhaustion
  causes all spells to inflict 10 overcast."
- Prevented: Glyph of Energy "Your next 1...3...3 spell[s] do[es] not cause Overcast".
- Overcast costs seen in the page's skill table: 5 or 10 (for example Chain Lightning 5, Meteor 10,
  Shock 10, Obsidian Flame 5).

**Exceptions and anomalies:** "Bug. While viewing a skill that costs overcast from a Priest of
Balthazar or skill trainer, the popup that appears when you position your cursor over the overcast
icon will display '...'."

**Where the wiki is unsure:** nothing marked. History: "Prior to the January 5, 2012 update, overcast
always affected 10 points of energy".

---------------------------------------------------------------------------------------------------

## 10. (reserved number - see entry 8 for Upkeep)

Upkeep is recorded inside entry 8 because the page read (`Upkeep.html`) describes it only through its
effect on energy regeneration. `Pip.html`: "Upkeep: A resource cost that reduces a player's energy
regeneration rate by 1 pip."

---------------------------------------------------------------------------------------------------

## 11. Adrenaline

**Pages:** `Adrenaline.html`, `Death.html`, `Effect_stacking.html`.

**What it is:** "Adrenaline is a resource cost of certain Warrior, Paragon, and Dervish skills; there
are also a few PvE skills that require it."

**What kind of thing:** a value a body holds - one pool per adrenal skill on the bar ("Each adrenal
skill has its own pool of adrenaline and each pool grows simultaneously.").

**What it reads:** hits landed; share of maximum health lost to damage; adrenaline-gain modifiers.

**What it changes:**

- "You gain 25 units of adrenaline (=one strike) each time you successfully hit an opponent with a
  weapon."
- "You gain 1 unit of adrenaline for each 1% of your (current) maximum health you lose when taking
  damage. This is rounded down, so taking less than 1% of your maximum health causes you to gain no
  adrenaline. This is counted before damage reduction such as Shield of Absorption and Shielding
  Hands so those will not affect adrenaline gain."
- In-game text quoted on the page: "One strike of adrenaline is gained every time a Warrior
  successfully lands an attack on an opponent, or when a Warrior takes one quarter of his total Health
  in damage."

**How long it lasts and how it ends:**

- "When you activate any adrenal skill, its pool is reset to zero and all other skills lose one strike
  (25 units) of adrenaline, whether or not the skill is interrupted or it fails. If an attack from an
  attack skill succeeds, it will add to the adrenaline pool (even if the skill did not trigger)."
- "When a fully charged adrenaline skill is used, all of that skill's adrenaline is lost, and that
  skill goes on recharge if it has a recharge time. If that skill was an attack skill with no recharge
  time, all the strikes of adrenaline obtained from the attack will start refilling that skill's
  adrenaline".
- "All adrenaline is lost on death or after 25 seconds of non-combat (i.e. not attacking, not taking
  damage, even zero damage, or failing to gain adrenaline)."
- "Disabled skills also lose all their adrenaline while recharging skills cannot rebuild adrenaline."

**How it stacks:** "Adrenaline gain multipliers are capped at +100%, although this can be bypassed by
Focused Anger (given a high enough rank in Leadership)." `Effect_stacking.html` cap table: Adrenaline
gain +100% / -50%; "Percentage modifiers stacking multiplicatively tend to be the rule rather than
the exception (for example: healing, adrenaline gain, recharge time, and damage multipliers also)."

**What triggers it, and what it triggers:** triggered by a successful hit and by damage taken;
"Attack skills that deal multiple attacks grant one strike for each hit."

**Limits and caps:** gain multiplier cap above; the page gives no number for the size of a pool other
than each skill's own cost.

**Interactions:**

- "Furious weapon upgrades provide a chance to double the adrenaline gain." (`Weapon_bonus.html`:
  "Furious: Double Adrenaline on hit (Chance: 2-10%)"; `Martial_weapon.html`: "adds a 10% chance to
  double your adrenaline gain whenever you gain adrenaline, including skills".)
- "Some skills, such as Hammer Bash or Sympathetic Visage causes to lose all adrenaline. When such a
  skill takes effect, all other skills on the skill bar lose all adrenaline progression. In the case
  of an attack skill, this effect is applied after any strike obtained from the attack."
- "Some skills can halt adrenaline gain, or slow down adrenaline gain."
- "Rage of the Ntouka, 'Make Your Time!', Inspirational Speech, and Signet of Aggression are skills
  that can help maintain adrenaline out of combat."
- Skill effects seen: "gain adrenaline 25% faster" (Avatar of Balthazar), "gain 33% more adrenaline
  if under the effects of a shout or chant" (Soldier's Fury), "you gain one strike of adrenaline for
  each foe within earshot" ("To the Limit!"), "Foes in the area lose 10 Energy and all adrenaline"
  (Cry of Madness).
- Death "causes the loss of all energy and adrenaline" (`Death.html`).

**Exceptions and anomalies:** none marked.

**Where the wiki is unsure:** the page gives two descriptions of gain from damage - "1 unit ... for
each 1% of your (current) maximum health" in the mechanics section and "one quarter of his total
Health" in the quoted in-game text; these agree (25 units = one strike) but the page does not
reconcile them itself.

---------------------------------------------------------------------------------------------------

## 12. Level

**Pages:** `Level.html`, `Experience.html`, `Skill_point.html`, `Hard_mode.html`, `Normal_mode.html`.

**What it is:** "Level is a numerical indicator of how powerful a creature, player character or
non-player character (NPC), is."

**What kind of thing:** a value a body holds.

**What it reads:** experience (for creatures that level); a set spawn level for NPCs; hard mode.

**What it changes:** "The level increases the base health, the number of available attribute points
(for a player character) and the damage multiplier of armor-respecting skills." "A character's base
health, damage multiplier, experience total, experience needed to next level, and character's base
attribute points are directly linked to their current level." "For most NPCs their base health, hard
mode bonus health, armor, damage multiplier, and experience needed to next level (in cases where the
NPC is lower than level 20) are also directly linked to their current level." "The base damage
multiplier increases by about 5.3% for each level. See damage calculation for the exact formula."

The page's table (level: base health / NPC hard mode bonus health / NPC base armor / damage
multiplier / total XP / additional XP needed / character cumulative attribute points):

```
 0: -   / -    /   0 / 0.354 / -       / -      / 0
 1: 100 / -    /   3 / 0.372 / 0       / 2,000  / 0
 2: 120 / -    /   6 / 0.392 / 2,000   / 2,600  / 5
 3: 140 / -    /   9 / 0.413 / 4,600   / 3,200  / 10
 4: 160 / -    /  12 / 0.435 / 7,800   / 3,800  / 15
 5: 180 / -    /  15 / 0.459 / 11,600  / 4,400  / 20
 6: 200 / -    /  18 / 0.483 / 16,000  / 5,000  / 25
 7: 220 / -    /  21 / 0.509 / 21,000  / 5,600  / 30
 8: 240 / -    /  24 / 0.536 / 26,600  / 6,200  / 35
 9: 260 / -    /  27 / 0.564 / 32,800  / 6,800  / 40
10: 280 / -    /  30 / 0.595 / 39,600  / 7,400  / 45
11: 300 / -    /  33 / 0.626 / 47,000  / 8,000  / 55
12: 320 / -    /  36 / 0.660 / 55,000  / 8,600  / 65
13: 340 / -    /  39 / 0.695 / 63,600  / 9,200  / 75
14: 360 / -    /  42 / 0.732 / 72,800  / 9,800  / 85
15: 380 / -    /  45 / 0.771 / 82,600  / 10,400 / 95
16: 400 / -    /  48 / 0.812 / 93,000  / 11,000 / 110
17: 420 / -    /  51 / 0.856 / 104,000 / 11,600 / 125
18: 440 / -    /  54 / 0.901 / 115,600 / 12,200 / 140
19: 460 / -    /  57 / 0.949 / 127,800 / 12,800 / 155
20: 480 / -    /  60 / 1.000 / 140,600 / 13,400 / 170
21: 500 / +20  /  63 / 1.053 / -       / 14,000 / -
22: 520 / +40  /  66 / 1.110 / -       / 14,600 / -
23: 540 / +60  /  69 / 1.169 / -       / 15,000 / -
24: 560 / +80  /  72 / 1.230 / - / - / -
25: 580 / +100 /  75 / 1.300 / - / - / -
26: 600 / +120 /  78 / 1.366 / - / - / -
27: 620 / +140 /  81 / 1.439 / - / - / -
28: 640 / +160 /  84 / 1.516 / - / - / -
29: 660 / +180 /  87 / 1.597 / - / - / -
30: 680 / +200 /  90 / 1.682 / - / - / -
31: 700 / +220 /  93 / 1.772 / - / - / -
32: 720 / +240 /  96 / 1.866 / - / - / -
33: 740 / +260 /  99 / 1.966 / - / - / -
34: 760 / +280 / 102 / 2.071 / - / - / -
36: 800 / +320 / 108 / 2.297 / - / - / -
38: 840 / +360 / 114 / 2.549 / - / - / -
40: 880 / +400 / 120 / 2.828 / - / - / -
42: 920 / +440 / 126 / 3.138 / - / - / -
```

Footnotes as printed: "1 Two exceptions to this are martial weapons, which also incorporate a
weapon-specific multiplier, and armor-ignoring effects, which always use a multiplier of 1. This
multiplier applies for a level 20 target." "2 For each new level, you would need an additional (2,000
+ 600[X - 1]) experience points, where X is your current level." "3 At any given level, a character
will have between (2,000[X - 1] + 300[X - 1][X - 2]) and (2,000X + 300X[X - 1] - 1) experience
points." "5 An experience level cap of 20 is imposed on any entity. NPCs, however, may have a set
level as they spawn that is higher than this." "7 Each further cycle consists of 15,000 experience
points." "8 There are no NPCs in the game with an odd level higher than 33."

**How long it lasts and how it ends:** permanent; "Once gained, experience cannot be lost."
(`Experience.html`)

**How it stacks:** not applicable.

**What triggers it, and what it triggers:** gaining enough experience raises the level; after level
20 each "level cycle" gives one skill point instead ("they will gain one skill point for every level
cycle"). `Experience.html`: "The basic formula for gaining a level is: 1400 + 600 * Current level.
After reaching 182,600 experience points, the threshold is capped at 15,000."

**Limits and caps:** "All roleplaying characters begin at level 1 and ... can gradually gain levels
up to a maximum level of 20." "PvP-only characters are level 20 by default. NPCs can spawn at a
higher or lower level, ranging from 0 to 42. Much like player characters, NPCs can gain experience
and level up, but not higher than 20."

**Interactions:**

- Critical hit chance depends on "The target's level compared to the attacker's level"
  (`Critical_hit.html`).
- Experience per kill depends on "The character's level relative to that of the foe killed"
  (`Experience.html`): monster level minus character level +11 or more = 280; +10 = 264; +9 = 248;
  +8 = 232; +7 = 216; +6 = 200; +5 = 184; +4 = 168; +3 = 152; +2 = 136; +1 = 120; same level = 100;
  -1 = 80; -2 = 64; -3 = 48; -4 = 32; -5 = 16; -6 or more = 0. "experience gain is capped at 280
  points per foe before applying any multipliers." Multipliers: "Boss kills double the experience
  gain. Hard mode kills grant 1.5 times the experience. Kills while under the influence of experience
  scrolls increase the experience gained by 1.5 to 3 times. Nightfall bounties double the experience
  gained from killing foes. These bonuses stack multiplicatively and are capped at 3.5x."
  (`Effect_stacking.html` lists "Combat experience 350%".) "You do not gain experience for killing
  summoned allies (such as minions or spirits) nor PvE foes that have been resurrected". "Dead
  characters do not gain their share of party experience." (`Death.html`)
- Experience removes Death Penalty: "you will lose 1% of your Death Penalty for every 75 XP gained."
- Hard mode changes levels (entry 45).
- Journey to the North treats a lower character "as a level 20 character" (entry 47).

**Exceptions and anomalies:** "Exceptions to this are spirits, bosses, and boss-like foes." (to the
level-linked NPC values).

**Where the wiki is unsure:** "The base damage multiplier increases by about 5.3% for each level" -
approximate; the exact formula is on a page not read (`Damage_calculation.html`).

---------------------------------------------------------------------------------------------------

## 13. Attribute (rank)

**Pages:** `Attribute.html`, `Effect_stacking.html`, `Primary_attribute.html`, `Weakness.html`,
`Weapon_bonus.html`.

**What it is:** "Attributes are the statistical descriptors for all creatures (including player
characters) in Guild Wars. Most skills have an associated attribute that governs the effectiveness of
that skill. Most weapons and offhands require a minimum investment in a specific attribute to
function at their full capacity. Some attributes also have an inherent effect. The value of an
attribute is known as 'rank'."

**What kind of thing:** a value a body holds (one rank per attribute).

**What it reads:** attribute points spent; runes; headgear; weapon upgrades; skills; consumables;
blessings; conditions and hexes.

**What it changes:** skill effect sizes; weapon/shield/focus requirement checks; inherent effects of
primary attributes (entries 18-27); "Dagger Mastery increasing the rate of double striking with
daggers."; "Death Magic increases the maximum number of minions allowed."

**How it stacks:**

- Points: "An attribute can be raised to a maximum of 12 by spending progressively increasing numbers
  of attribute points."
- Runes: "Runes add 1-3 ranks to an attribute, though the 2 and 3 rank runes come with a cost in
  maximum health. Only the most powerful rune on the character is considered for each attribute - the
  bonuses do not stack, but the health penalties do. As runes are restricted to the armor of their
  profession, only a character's primary profession attributes can be boosted in this manner".
- Headgear: "Headgear can also provide a +1 bonus to one of its profession's attributes." "Headgear
  attribute bonuses always stack." (`Effect_stacking.html`); "Attribute-enhancing runes stack with
  bonuses from headpieces but not with each other." (`Rune.html`)
- "In PvE, a weapon with an of the (Profession) suffix increases a specific primary attribute to 4 or
  5 if it's lower than that, even if it's not the primary attribute of the wielder's primary
  profession."
- Chance per skill use: "'Master of My Domain' inscription or equivalent inherent mod: Item's
  attribute +1 (Chance: 10...20%)"; "of <Attribute> suffixes: Attribute +1 (10...20% chance while
  using skills)"; "of Mastery suffixes: Item's attribute +1 (10...20% chance while using skills)".
  `Weapon_bonus.html` footnote: "Only for the purposes of a skill's green numbers, the inherent
  effects of primary attributes are not affected." `Fast_Casting.html`: "as with all Of Mastery
  effects, the +1 does not affect Fast Casting's inherent benefits."

**How long it lasts and how it ends:** per source; blessings "cost 150 and last 20 minutes or until
you zone"; consumables 30 minutes (Golden Egg, Candy Corn, Grail of Might); Lunar Blessing "lasts in
area until you zone".

**What triggers it, and what it triggers:** a drop in rank can make equipment requirements fail
(`Requirement.html`: "Weakness, Atrophy and Wail of Doom have the ability to lower the target's
attributes and if this causes an item's requirement to no longer be met, the item will behave as such
until the condition or hex expires.").

**Limits and caps:** "Attributes are capped at rank 20, the maximum that can be reached through runes
and skill effects; however, items that offer a 20% chance of boosting skills by +1 can temporarily
bypass this cap." "Attributes cannot be reduced below 0." `Effect_stacking.html`: Attribute cap 20 /
0, "These caps also apply to single effects (not just multiple sources). 21 can be reached using
weapons with a chance of boosting an attribute."

**Interactions (raise):** Trapper's Focus "+0...2...2 to Wilderness Survival"; Awaken the Blood "+2
to Blood Magic and Curses"; Aura of the Lich "+1 to Death Magic"; Armor of Frost "+1 to Water Magic";
Elemental Attunement "+2 to all elemental attributes"; Glyph of Elemental Power "+2 to all elemental
attributes for the next 10 spells for 25 seconds"; Glyph of Energy "+1...2...2 to all elemental
attributes for the next 1...3...3 spells"; Master of Magic "All elemental attributes set to
8...13...14"; Ritual Lord "+2...4...4 to all ritualist attributes ... for one skill"; Expert's
Dexterity "+2 to Marksmanship" (PvP +1); Masochism "+2 to Death Magic and Soul Reaping"; Shadow Theft
"+1...4...5 to all attributes (except attributes provided by attribute blessings or Seven Weapons
Stance)"; Elemental Lord "+1 to all elemental attributes"; Heroic Refrain "+1...3...3 to all
attributes (except ...)"; Seven Weapons Stance "+1...12...15 to all seven martial weapon mastery
attributes, regardless of active secondary profession"; four consumables "increase all attributes by
one (except attributes provided by attribute blessings or Seven Weapons Stance ...)".

**Interactions (lower):** "Atrophy (hex): Sets the primary attribute to 0 for 3...6...7 seconds."
"Wail of Doom (hex): Sets all attributes to 0 for 1...3...4 seconds." "Master of Magic (enchantment):
Will decrease any high-rank elementalist attributes to 8...13...14 (e.g. from 15)". "Shadow Theft
(skill): -1...4...5 to all attributes." "Paranoid Indignation (hex): Decreases all non-zero attributes
by 2 for 20 seconds." "Touch of Aaaaarrrrrrggghhh (skill): Sets all attributes to 0 for 20 seconds."
"Stone Spores (environment effect): Decreases all attributes by 2." "Weakness (condition): Decreases
all attributes by 1." Primary attribute set to 0 under "Desert Wurm disguise; Raven Blessing, Ursan
Blessing, Volfen Blessing; Siege Devourer; Spirit of the Festival; Yuletide and Godly Yuletide".

- Weakness detail (`Weakness.html`): "Weakness also reduces all attributes by 1. Attributes at rank 0
  are not affected, even when boosted to a higher value by runes or skills such as Master of Magic.
  Title skills, being tied to Title ranks instead of attributes, are not affected."
- "Signet of Illusions, Symbolic Celerity, and Symbols of Inspiration causes certain skills to use the
  rank of a certain attribute."
- "'Elemental attributes' includes Air, Earth, Fire and Water Magic, but does not include Energy
  Storage, Earth Prayers nor Wind Prayers."
- Blessings: Warrior of Balthazar, Ranger of Melandru, Monk of Dwayna, Necromancer of Grenth, Mesmer
  of Lyssa, Disciple of Energy, Assassin of Lyssa, Ritualist of Grenth, Paragon of Leadership, Dervish
  of the Mystic "can increase a certain primary attribute by 1, even if your character's primary
  profession does not correspond to that blessing's profession" (`Primary_attribute.html`).
- Journey to the North overrides all ranks and nullifies attribute runes (entry 47).

**Exceptions and anomalies:** "Hero headgear, Eye of the North common headgear and the headgear
offered by Professor Yakkington in pre-Searing will add to the attribute of whatever rune is applied
to it, and will add nothing without a rune."

**Where the wiki is unsure:** "If the requirement is not met, the benefit tied to the attribute will
be greatly reduced, though the exact penalty rules are unconfirmed."

---------------------------------------------------------------------------------------------------

## 14. Attribute points

**Pages:** `Attribute_point.html`, `Hero.html` (grep of relevant lines only).

**What it is:** "Attribute points are used to improve attributes in either your primary or secondary
profession via the Skills and Attributes Panel."

**What kind of thing:** a value a body holds (a budget that is spent into attribute ranks).

**What it reads:** level; two attribute quests.

**What it changes:** attribute ranks. Cost to raise one rank / running total: rank 1: 1 / 1; 2: 2 /
3; 3: 3 / 6; 4: 4 / 10; 5: 5 / 15; 6: 6 / 21; 7: 7 / 28; 8: 9 / 37; 9: 11 / 48; 10: 13 / 61; 11: 16 /
77; 12: 20 / 97. "Attribute rank 12 is the highest rank obtainable by spending points. You can exceed
this only with +attribute items."

Points gained on reaching each level (points + / total): level 1: 0 / 0; levels 2-10: 5 each (totals
5, 10, 15, 20, 25, 30, 35, 40, 45); levels 11-15: 10 each (55, 65, 75, 85, 95); levels 16-20: 15 each
(110, 125, 140, 155, 170).

**How long it lasts and how it ends:** "In an outpost or town, attribute points can be freely
re-assigned at any time. Outside of an outpost or town, you can assign any unused points (except
during PvP matches), but you cannot lower the rank for any attribute."

**How it stacks:** not applicable.

**What triggers it, and what it triggers:** "Attribute points increase each time you go up a level in
PvE."

**Limits and caps:** "The maximum is a total of 200 after reaching level 20 and completing both of
the quests that reward 15 attribute points each." "Each campaign has two special quests ... that each
reward a character with 15 additional attribute points".

**Interactions:** `Hero.html`: "Heroes gain attribute points at the same rate as a player character,
except they receive 15 additional points at level 10 and at level 15." Journey to the North: "you
will be unable to modify your attribute levels".

**Exceptions and anomalies:** none listed.

**Where the wiki is unsure:** nothing marked.

---------------------------------------------------------------------------------------------------

## 15. Profession and secondary profession

**Pages:** `Profession.html` (also served as `Secondary_profession.html`), `Primary_attribute.html`.

**What it is:** "Professions define a character's skill set, attributes, and armor ... A character
starts with a primary profession and is also able to obtain a secondary profession."

**What kind of thing:** a value a body holds (two slots: primary, secondary).

**What it reads:** character creation; quests; a Profession Changer; campaign ownership.

**What it changes:** which attributes and skills are available; which armor (and therefore which
runes) can be worn; basic armor values (entry 33); for NPCs, armor bonus and energy (entry 43).

- "A character's secondary profession (or secondary) provides them with a second set of attributes
  and skills to complement the first. However, a character does not have access to their secondary
  profession's primary attribute, severely limiting the use of skills linked to that attribute
  (although characters may still obtain skills from the primary attribute of their secondary.) In
  addition, a character cannot use runes from their secondary profession, so their secondary
  attributes cannot normally increase beyond a rank of 12."
- `Primary_attribute.html`: "although a character may lack the primary attribute of its secondary
  profession, skills from that attribute line may still be used, though their effectiveness will be
  reduced in most cases. For example, an Elementalist will not be able to increase the duration of
  Sprint, a Warrior skill from the Strength attribute line."

**How long it lasts and how it ends:** primary is fixed (the page gives no way to change it);
secondary: "Once a secondary profession has been unlocked, that character can freely switch between
all the unlocked secondary professions via the Skills and Attributes Panel in any town or outpost".

**How it stacks:** one primary, one secondary.

**Limits and caps:** ten professions: Warrior, Ranger, Monk, Necromancer, Mesmer, Elementalist
(core); Assassin, Ritualist (Factions); Paragon, Dervish (Nightfall).

**Interactions:** "The vast majority of NPCs combatants in Prophecies, Factions and Nightfall only
use skills from a single profession; however, many NPCs in Eye of the North and a few NPCs in the
campaigns have skills from two or more professions. There are also a few NPCs with their own monster
skills that do not belong to any profession." "Heroes can switch to any secondary profession from any
campaign, even if not linked to the account."

**Exceptions and anomalies:** none listed.

**Where the wiki is unsure:** nothing marked.

---------------------------------------------------------------------------------------------------

## 16. Primary attribute (the rule)

**Pages:** `Primary_attribute.html`, `Attribute.html`.

**What it is:** "Each profession has a primary attribute which also always has an inherent effect ...
and is only available to a character who takes it as their primary profession."

**What kind of thing:** a rule about what counts as what, plus one inherent effect per profession.

**The page's table (profession, attribute, inherent effect):**

- Warrior, Strength: "Attack skills that don't already have armor penetration will gain 1% armor
  penetration per rank."
- Ranger, Expertise: "Reduces energy cost of attack skills, rituals, touch skills and all Ranger
  skills by 4% per rank."
- Monk, Divine Favor: "Monk spells that target an ally heal the primary target for an additional 3.2
  health per rank, rounded down."
- Necromancer, Soul Reaping: "Gain 1 energy per rank whenever a non-spirit creature dies within range
  (2.5~3 Danger Zone radii) triggering up to 3 times per 15 seconds."
- Mesmer, Fast Casting: "Divides casting time of spells by 2(Fast Casting/15) (or multiplies casting
  time by roughly 0.955(Fast Casting)), and decreases the activation time of signets by 3% per rank
  (except non-Mesmer spells/signets with an activation time less than two seconds). In PvE, decreases
  the recharge time of Mesmer spells by 3% per rank." (The exponents are superscripts on the wiki:
  2^(Fast Casting/15), 0.955^(Fast Casting).)
- Elementalist, Energy Storage: "Increases maximum energy by 3 per rank."
- Assassin, Critical Strikes: "Increases critical hit rate by 1% per rank. For each critical hit
  inflicted, 1 Energy is gained at ranks 3-7, 2 energy is gained at ranks 8-12, 3 energy is gained at
  ranks 13-17 and 4 energy is gained at ranks 18 and above."
- Ritualist, Spawning Power: "Increases the health of creatures you create (spirits and minions) by
  4% per rank. Increases the duration of weapon spells by 4% per rank."
- Paragon, Leadership: "Gain 2 energy for each ally affected by your shouts and chants, up to a
  maximum of 1 energy per 2 ranks."
- Dervish, Mysticism: "Reduces the cost of your dervish enchantments by 4% per rank. Gain +1 armor
  rating per rank while enchanted in PvE."

**Where the wiki is unsure / disagrees with itself:** Divine Favor is "rounded down" on
`Primary_attribute.html` but "Healing is rounded to the nearest whole number" on `Divine_Favor.html`
(entry 20). Fast Casting on signets is "3% per rank" here, while `Fast_Casting.html` puts spells and
signets in one table using the 0.955^rank curve (entry 22).

---------------------------------------------------------------------------------------------------

## 17. Breakpoint (a property of how rank-driven values step)

**Pages:** `Breakpoint.html`.

**What it is:** "A breakpoint is a point at which a mathematical function jumps from one value to
another. In Guild Wars, this is almost exclusively used to describe the attribute rank at which skill
effects become substantially more useful."

**What kind of thing:** other - a consequence of rounding rank-driven values to whole numbers.

**Interactions:** "Expertise reduces the energy cost of 5 energy skills by 1 at rank 3, but the next
breakpoint doesn't come until rank 8". "Weakness has a powerful impact on builds that are based
around breakpoints". "Critical Strikes has breakpoints affecting the energy gained per critical;
Leadership has breakpoints affecting the maximum energy gained from Shouts or Chants." "If their
minimum requirement is met, primary weapons do more damage, shields provide better armor rating, and
foci provide more energy." Example: Shield of Absorption durations of 4, 5, 6, 7 seconds at
Protection Prayers 2, 6, 10, 14.

All other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 18. Strength (Warrior primary)

**Pages:** `Strength.html`, `Armor_penetration.html`.

**What it is / kind:** an attribute rank with an inherent effect on the holder's attack skills.

**What it reads:** Strength rank; whether the action is an attack skill; whether that skill already
has armor penetration.

**What it changes:** "Strength adds 1% of armor penetration for each rank to attack skills that don't
already have a higher amount of armor penetration." Table: rank 0-20 gives 0-20%.

**How it stacks:** it is "base armor penetration": "If there is more than one source, only the highest
value is used." (`Armor_penetration.html`). "The inherent effect does not apply to attack skills
which already have a higher amount of armor penetration such as Penetrating Chop. Penetrating Attack
and Sundering Attack can still be affected with 11 or more Strength."

**Interactions:** "Strength is one of the attributes that are used as requirement for shields." "The
Warrior of Balthazar blessing increases Strength by 1, even if your character's primary profession is
not Warrior." Rule of thumb on the page: "each point roughly equates to 1% bonus weapon damage when
using an attack skill (+damage from attack skills ignore armor). Slightly more at higher levels
against 60-80AL targets, slightly less at lower levels against +100AL targets. Peak damage is reached
against 60AL, with effectiveness dropping off against lower armor in the same manner as higher
armor."

**Limits, duration, triggers, anomalies, uncertainty:** the page does not say more; the two wordings
"don't already have armor penetration" (`Primary_attribute.html`) and "don't already have a higher
amount of armor penetration" (`Strength.html`) differ.

---------------------------------------------------------------------------------------------------

## 19. Expertise (Ranger primary)

**Pages:** `Expertise.html`.

**What it reads:** Expertise rank; skill type and profession.

**What it changes:** energy cost: "For each rank of Expertise, the Energy cost of all of your attacks,
Rituals, touch skills and Rangers [sic] skills are decreased by 4%." Table: rank 0-20 gives cost 100%
down to 20% in steps of 4%. Resulting costs by rank 0..20:

- Base cost 1: 1,1,1,1,1,1,1,1,1,1,1,1,1,0,0,0,0,0,0,0,0
- Base cost 5: 5,5,5,4,4,4,4,4,3,3,3,3,3,2,2,2,2,2,1,1,1
- Base cost 10: 10,10,9,9,8,8,8,7,7,6,6,6,5,5,4,4,4,3,3,2,2
- Base cost 15: 15,14,14,13,13,12,11,11,10,10,9,8,8,7,7,6,5,5,4,4,3
- Base cost 25: 25,24,23,22,21,20,19,18,17,16,15,14,13,12,11,10,9,8,7,6,5

**Interactions:** "The effects of Expertise are calculated after the effects of some or all other cost
modification effects." "Expertise only affects these non-Ranger skills: Attack skills; Rituals
(binding rituals and Winds); Touch skills". "The Ranger of Melandru blessing increases Expertise by
1".

**Where the wiki is unsure:** "after the effects of some or all other cost modification effects".

Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 20. Divine Favor (Monk primary)

**Pages:** `Divine_Favor.html`.

**What it reads:** Divine Favor rank; whether a Monk spell is cast; the spell's target.

**What it changes:** health of the target: "For each rank of Divine Favor, allies are healed for 3.2
whenever you cast Monk spells on them." Table rank: healing - 0: 0; 1: 3; 2: 6; 3: 10; 4: 13; 5: 16;
6: 19; 7: 22; 8: 26; 9: 29; 10: 32; 11: 35; 12: 38; 13: 42; 14: 45; 15: 48; 16: 51; 17: 54; 18: 58;
19: 61; 20: 64; 21: 67.

**What triggers it, and what it triggers / order:** "The Divine Favor heal effect takes place after
the spell's triggered effect (e.g. Word of Healing, Zealous Benediction, etc.)." "Spells that remove
Deep Wound and/or Weakness do so before applying the Divine Favor heal."

**Limits and caps / rounding:** "Healing is rounded to the nearest whole number."

**Interactions:** "If a spell affects multiple allies, Divine Favor only heals the target of the
spell." "Untargeted spells heal the caster. This includes spells which do not affect allies (e.g.
Kirin's Wrath)." "The Monk of Dwayna blessing increases Divine Favor by 1".

**Where the wiki is unsure:** rounding wording differs from `Primary_attribute.html` ("rounded
down"); the table values (3, 6, 10, 13 ...) match nearest-whole rounding of 3.2 per rank.

---------------------------------------------------------------------------------------------------

## 21. Soul Reaping (Necromancer primary)

**Pages:** `Soul_Reaping.html`.

**What it reads:** Soul Reaping rank; deaths of non-spirit creatures within range; own energy versus
maximum; count of triggers in the last 15 seconds.

**What it changes:** energy: "For each point of Soul Reaping, you gain 1 Energy whenever a non-Spirit
creature near you dies. You may only gain Energy in this way 3 times every 15 seconds." Table: rank n
gives n energy per death, maximum 3n every 15 seconds (rank 21: 21 and 63).

**Limits and caps:** "You only gain energy when your energy is below maximum. Deaths while at maximum
energy do not count towards the limit of 3 triggerings per 15 seconds." Range: "within 2508 gwinches,
which is roughly equivalent to spirit range or 2.5 Danger Zone radii."

**Interactions:** "The Necromancer of Grenth blessing increases Soul Reaping by 1". Masochism "+2 to
Death Magic and Soul Reaping" (`Attribute.html`).

**Exceptions and anomalies:** "Bug. Sometimes it's possible to see energy gain on foes."

**Where the wiki is unsure:** range is "roughly equivalent"; `Primary_attribute.html` says "2.5~3
Danger Zone radii".

---------------------------------------------------------------------------------------------------

## 22. Fast Casting (Mesmer primary)

**Pages:** `Fast_Casting.html`, `Effect_stacking.html`.

**What it reads:** Fast Casting rank; whether the skill is a spell or signet; whether it is a Mesmer
skill; its base activation time; PvE or PvP.

**What it changes:**

- Activation time: "Fast Casting decreases the activation time of your Spells and Signets. (No effect
  for non-Mesmer skills with an activation time less than 2 seconds.)" "Spell and signet casting time
  is reduced to 0.955^Rank = 0.5^(Rank/15)." "Fast Casting increases casting speed by ~4.73% per rank,
  increasing exponentially so that at rank 15, Mesmers take only half the time". Table rank 0..20,
  casting time: 100%, 95%, 91%, 87%, 83%, 79%, 76%, 72%, 69%, 66%, 63%, 60%, 57%, 55%, 52%, 50%, 48%,
  46%, 44%, 42%, 41%.
- Recharge (PvE): "In PvE, each rank of Fast Casting decreases the recharge time for your Mesmer
  Spells by 3%." Table rank 0..20: 100% down to 40% in steps of 3%.

**Limits and caps / rounding:** "The percentages used in the table above have been rounded to whole
numbers; the game mechanics uses full precision when calculating the casting times, rounding the
results to the nearest millisecond." "Recharge times are rounded half to even." Also: "Recharge time
reduction rounds to the nearest decimal number, e.g. at Rank 12, recharge time for a spell with a base
15 second Recharge becomes 9.6 which rounds to 10, while at Rank 13, a base 15 second Recharge becomes
9.15 which rounds to 9."

**How it stacks:** "Items and skills that improve skill activation time cannot stack higher than 25%.
Single effects that improve skill activation over 25% can exceed this cap. (Fast Casting is not
included in this cap.)" "Fast Casting isn't taken into account in the 50% recharge time reduction
cap."

**Interactions:** "Fast Casting applies to all Mesmer-specific PvE-only skills ... and as expected to
any other PvE-skills (i.e. only to those with activations times of at least two seconds)." "The Mesmer
of Lyssa blessing increases Fast Casting by 1". Fast Casting is a shield requirement attribute for one
item only (Anniversary Shield "Curtain", `Shield.html`).

**Where the wiki is unsure:** signet reduction is stated two ways (see entry 16).

---------------------------------------------------------------------------------------------------

## 23. Energy Storage (Elementalist primary)

**Pages:** `Energy_Storage.html`, `Morale.html`.

**What it changes:** "For each rank of Energy Storage, your maximum Energy raises by 3." Table: rank n
gives 3n (rank 21: 63).

**Interactions:** "energy regeneration is not based on maximum energy. Thus increasing Energy Storage
is not in itself a form of energy management." Morale Boost applies to this bonus ("It is not applied
to energy or health from equipped armor or weapon sets, but is applied to the bonus energy from Energy
storage." "Energy Storage passive does count towards Morale's total effect, regardless of where the
points come from."). "The Disciple of Energy blessing increases Energy Storage by 1". Energy Boon:
"You gain +1 Energy for every 2 points of Energy Storage."

Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 24. Critical Strikes (Assassin primary)

**Pages:** `Critical_Strikes.html`, `Critical_hit.html`.

**What it changes:** "For each rank of Critical Strikes you have, you gain an additional 1% chance to
critical hit." Energy per critical hit by rank 0..20: 0,0,0,1,1,1,1,1,2,2,2,2,2,3,3,3,3,3,4,4,4.

**Interactions:** "Critical Strikes affects any weapon, not just Daggers". Combination rule on
`Critical_hit.html` (entry 29). "The Assassin of Lyssa blessing increases Critical Strikes by 1".

**Exceptions and anomalies:** the in-game description quoted omits the 4-energy tier ("3 energy at 13
ranks above. [sic]").

Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 25. Spawning Power (Ritualist primary)

**Pages:** `Spawning_Power.html`.

**What it changes:** "For each rank of Spawning Power you have, creatures you create (or animate) have
4% more Health, and weapon Spells you cast last 4% longer." Table: rank n gives 4n% (rank 21: 84).

**Limits and caps / rounding:** "Weapon spell duration is rounded to the nearest second, duration
values ending in .5 are rounded down."

**Interactions:** "The Ritualist of Grenth blessing increases Spawning Power by 1". Related pages
named but not read: "Break points for weapon spell durations", "Spirit health and armor".

Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 26. Leadership (Paragon primary)

**Pages:** `Leadership.html`.

**What it changes:** "You gain 2 Energy for each ally affected by one of your Shouts or Chants
(maximum 1 Energy for every 2 ranks)." Maximum energy gained by rank 0..20:
0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10.

**What triggers it:** "Paragons gain energy instantly whenever they activate a chant or friendly
shout."

**Interactions:** "Animal companions and summoned creatures also trigger the energy gain." "In
contrast, Miniatures have no effect on the energy gain, because they are never affected by shouts or
chants." "Leadership is one of the attributes that are used as requirement for shields." "The Paragon
of Leadership blessing increases Leadership by 1". Focused Anger can bypass the adrenaline-gain cap
"given a high enough rank in Leadership" (`Adrenaline.html`).

Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 27. Mysticism (Dervish primary)

**Pages:** `Mysticism.html`, `Armor_calculation.html`.

**What it changes:** "Each rank in Mysticism reduces the cost of your Dervish enchantments by 4%. In
PvE, you have +1 armor per rank of Mysticism while you are enchanted." Energy cost table identical in
shape to Expertise (100% to 20%); base cost 5, 10, 15 rows identical to the Expertise rows above. "+
Armor" row: rank n gives n.

**How it stacks:** "The armor bonus stacks; it does not count towards the armor cap."
(`Armor_calculation.html` puts Mysticism in the Core armor category.)

**Interactions:** "The Dervish of the Mystic blessing increases Mysticism by 1". "A weapon of the
Dervish can raise your Mysticism to 5 in PvE, even if your character's primary profession is not
Dervish."

Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 28a. Armor (the worn pieces)

**Pages:** `Armor.html`, `Armor_bonus.html`, `Armor_types.html` (disambiguation).

**What it is:** "Armor is worn by a character to partially protect them from damage. Every character
starts with a weakest-level set."

**What kind of thing:** other - equipment a body wears; it carries values the body then holds.

**What it reads:** profession (armor is profession-specific); the piece's slot.

**What it changes:** "Armor has three properties: Armor art - the appearance ...; Armor rating - the
numerical value that determines damage protection; Armor bonus - other bonuses on each piece, both
profession-specific and by upgrades". `Armor_bonus.html`: "An armor bonus adds a variety of effects
to a character's armor including: additional energy, additional energy recovery, additional health, a
reduction in physical damage, and an increase in armor rating."

**How it stacks:** five slots: "Helm/headgear ...; Chest armor; Hand armor; Leg armor; Footwear". Per
the in-game text quoted on the page: "each piece of armor you wear on a different body location is
used to determine how much damage you take when that specific body location is struck by an attack
... Only your headgear is taken into account for that particular blow. Note that some defenses, such
as shields, absorption runes, item upgrades, and spells will give you additional armor on all body
locations simultaneously. Furthermore, effects that reduce a target's armor, reduce it on all armor
locations simultaneously."

**Limits and caps:** "A character may wear up to five pieces of armor at a time". "Armor pieces cannot
be swapped in a PvP match, after the October 25, 2006 update."

**Interactions:** "Certain salvage items are also labeled as armor, but they can't be equipped or
upgraded. They symbolically represent the armor that enemies wear. They are the source of runes and
insignias, though the creatures that drop these items do not directly benefit from them."

**Exceptions and anomalies:** "Anomaly. Armor inventory icons depend on the viewing character's
gender, not the gender of the character to which they are customized."

Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 28b. Armor rating

**Pages:** `Armor_rating.html` (also served as `Armor_level.html`), `Creature.html`,
`Cracked_Armor.html` (lead and notes only).

**What it is:** "Armor rating (AR) is a statistic that determines how much damage a creature will
take from most sources of physical damage and elemental damage."

**What kind of thing:** a value a body holds - evaluated per hit, because it depends on the damage
type and, for players and heroes, on the piece hit.

**What it reads:** "Exact armor depends on the damage type, but also in the player's and heroes' case,
on the piece of the armor that is hit." For creatures: level and profession (entry 43).

**What it changes:** the damage multiplier of armor-respecting damage. "In broad terms, every gain of
40 points of armor rating cuts 50% of non-armor-ignoring damage and every 40 points lost of AR doubles
that same kind of damage. For example, creatures with an AR of 100 take half as much damage as those
with AR 60 and twice as much as those with AR 140." (The second half of that sentence is as printed.)
"Having 60 armor rating is regarded as the baseline, so a spell that reads 'Deals 100 fire damage to
target foe' would deal the full 100 damage to a foe with 60 armor but only 50 damage to a foe with 100
armor."

Table (armor: damage multiplier): 0: 2.828; 5: 2.594; 10: 2.378; 15: 2.182; 20: 2.000; 25: 1.834; 30:
1.682; 35: 1.542; 40: 1.414; 45: 1.297; 50: 1.189; 55: 1.091; 60: 1.000; 65: 0.917; 70: 0.841; 75:
0.771; 80: 0.707; 85: 0.648; 90: 0.595; 95: 0.545; 100: 0.500; 105: 0.459; 110: 0.420; 115: 0.386;
120: 0.354; 125: 0.324; 130: 0.297; 135: 0.273; 140: 0.250; 145: 0.229; 150: 0.210; 155: 0.193; 160:
0.177; 165: 0.162; 170: 0.149; 175: 0.136; 180: 0.125; 185: 0.115; 190: 0.105; 195: 0.096. Extended
table sample: 200: 0.0884; 240: 0.0442. Change table sample: -40: 2.0000; -20: 1.4142; +1: 0.9828;
+10: 0.8409; +15: 0.7711; +20: 0.7071; +21: 0.6950; +25: 0.6484; +30: 0.5946.

The equation itself is an image on the page and is not in the scrape: "The damage multiplier can also
be found for non attack skills if the attacker is the same level as you with the equation [image]".

**Hit location:** "Each location has different odds to be hit." Chest 3/8 (37.5%); Legs 2/8 (25%);
Feet 1/8 (12.5%); Hands 1/8 (12.5%); Head 1/8 (12.5%). "a character with 4 pieces with AR 80 and
headgear with AR 40 will take double damage any time they take a hit to the head; they will not have
AR 360. However, bonuses from skills or weapons are global; those will affect every hit, no matter
where it strikes." `Critical_hit.html`: "Critical hits do not target any specific armor piece,
contrary to some users' belief."

**How it stacks / limits and caps:** "Armor enhancing skills do not stack beyond +25 armor ... A
single skill can still bypass this cap, but using further armor-enhancing skills will have no effect.
If several skills are used which bypass this cap (for example Kinetic Armor and Armor of Earth at high
attribute ranks), only the skill with the highest armor bonus will apply." Full procedure in entry
28c.

**Interactions:**

- What respects armor: "Armor-respecting damage includes all damage from attacks and most spells
  dealing elemental damage." "a number of skills, especially under the Mesmer, Necromancer, and Monk
  lines, deal damage that ignores armor. All bonus damage from attack skills is armor-ignoring, so all
  Warrior and Ranger skills that confer +XX damage deal the specified damage regardless of armor
  rating; the base attack damage inflicted at the same time as these skills is affected by armor."
- "some effects increase (e.g. Frenzy) or decrease damage without modifying armor; these are effective
  against all damage regardless of whether it respects armor."
- Armor penetration "directly reduces the effective armor rating of the target" (entry 28d).
- Skills changing it, as printed in the page's tables: Fertile Season "+8 armor"; Shadowy Burden "20
  less armor against your attacks. Armor reduction only affects this foe while it has no other hexes";
  "I Am Unstoppable!" +24; "Save Yourselves!" "+100 armor"; "Shields Up!" "+60 armor against projectile
  attacks"; "Stand Your Ground!" "+24 armor when not moving"; "Watch Yourself!" +5...21...25 ("Ends
  after 10 incoming attacks"); Armor of Earth "+24...53...60 armor. You move 50...21...14% slower";
  Armor of Frost "+40 armor against physical damage"; Armor of Mist "+10...34...40 armor and move 33%
  faster"; Avatar of Balthazar "+20 armor against physical damage"; Avatar of Melandru "+30 elemental
  armor"; Bladeturn Refrain (PvP) "+10...34...40 armor against slashing damage"; Convert Hexes "+10
  armor for each Necromancer hex removed"; Conviction "+10 armor while conditioned". Penalties:
  Aggressive Refrain "You have -20 armor"; Barbed Arrows "You have -40 armor while activating this
  skill"; Elemental Resistance "+40 armor against elemental damage. You have -24...14...12 armor
  against physical damage"; Physical Resistance (mirror); Healing Signet "You have -40 armor while
  using this skill"; Soldier's Fury "You have -20 armor".
- Cracked Armor (`Cracked_Armor.html`): "While suffering from this Condition, you have -20 armor
  (minimum 60)." "Cracked Armor takes effect before the armor cap." "Opponents suffering the full
  effect of cracked armor will take 41% more damage." "Bug. Cracked armor will reduce armor ratings as
  low as that of the target's Core armor, if that value is below 60." "Bug. Cracked armor has no effect
  if you use a skill or combination of skills or effects that boosts your armor by +46 or more."
- Critical hits negate "20 points of armor rating" (entry 29).
- Creature armor: "The armor rating for creatures in PvE is dependent on level where the actual armor
  rating can be typically calculated by (creature AR = 3 * Level + Armor bonus), where armor bonus is
  profession specific. Many creatures in PvE do not follow this formula and may be significantly
  resistant or vulnerable to certain types of damage."

**Exceptions and anomalies:** see the bugs above and in 28c.

**Where the wiki is unsure:** creature armor "can be typically calculated"; "Many creatures in PvE do
not follow this formula".

---------------------------------------------------------------------------------------------------

## 28c. Armor calculation (the order in which armor sources combine)

**Pages:** `Armor_calculation.html`, `List_of_armor_effects_by_category.html`,
`Inherent_modifier.html`, `Effect_stacking.html`.

**What it is:** the wiki's step-by-step rule for one body's effective armor rating against one hit.

**What kind of thing:** a rule about order.

**Categories:**

- "Core armor, consisting of: Basic armor, Insignia, Mysticism, Base Shield armor, and Inscriptions
  (actual inscriptions, not inherent mods that can be reproduced with inscriptions)."
- "Bonus armor, consisting of: All other weapon mods, Inherent mods, including Unique (Green) item
  mods, Non-skill effects (Consumables, Blessings and Titles), and Almost all skills, with the
  exception of those in the Special armor category. Any penalties from Cracked Armor. The penalty from
  Anniversary Shield 'Curtain' in PvP".
- "Special armor, consisting of: Bonuses: 'I Am Unstoppable!', Illusionary Weaponry and Mantra of
  Signets, and Penalties: Critical hits, Barbed Arrows, Healing Signet, Shadowy Burden and the Flux
  effect Massive Damage."
- `List_of_armor_effects_by_category.html` adds, by name: Bonus-category effects Armor of Salvation
  (effect), Cloak of Faith, Drake Kabob (effect), Rebel Yell, Shielding Branches, War Supplies
  (effect); equipment "Defensive ...", "... of Defense", "... of Shelter", "... of Warding" are Bonus;
  "Shield (Only the base armor)" is Core; Bonus-category skills include "Save Yourselves!", "Shields
  Up!", "Stand Your Ground!", "Watch Yourself!", Armor of Earth, Armor of Frost, Armor of Mist, Avatar
  of Balthazar, Avatar of Melandru, Bladeturn Refrain (PvP), Convert Hexes, Conviction, Critical
  Agility, Defy Pain, Disciplined Stance, Dolyak Signet, Dryder's Defenses, Dwarven Battle Stance, Ebon
  Battle Standard of Courage, Elemental Resistance, Feigned Neutrality, Fertile Season, Frigid Armor,
  Great Dwarf Armor, Kinetic Armor, Mighty Was Vorizun, Obsidian Flesh, Otyugh's Cry, Physical
  Resistance, Protective Was Kaolai, Resilient Weapon, Shadow Sanctuary, Shield of Deflection, Shield
  of Regeneration, Stone Sheath, Tranquil Was Tanasen, Vow of Piety, Ward Against Elements, Ward
  Against Harm. Penalties in Bonus: Cracked Armor, Aggressive Refrain, Elemental Resistance, Physical
  Resistance, Soldier's Fury ("Note that this penalty might not always function properly"). Penalties
  in Special: Massive Damage, Barbed Arrows, Healing Signet, Shadowy Burden.
- Special cases: "The Bison Cup's armor bonus looks like a 'real' inscription, but it can't be changed.
  As a result, it functions as an inherent mod ... It falls under the bonus armor category." "The
  promotional version of the Chimeric Prism is a focus with armor bonuses that have a requirement.
  Therefore, those bonuses function like base shield armor and fall under the core armor category."

**Steps (quoted):**

- "Step 1: Core armor. Add everything from the Core category."
- "Step 2: Bonus armor. Calculate your net Bonus armor by adding all bonuses and subtracting all
  penalties from this category, including the penalty from Cracked Armor. If the net Bonus is 26 or
  above, add 25 armor or the highest flat bonus provided by a single effect (if higher than 25). This
  mechanic results in the bug where armor reduction effects will be ignored when a single effect
  higher than +25 exists and the net bonus is calculated to be 26 or above. If the net Bonus is 25 or
  lower, add that value. If the net Bonus is negative, it can only decrease your armor to 60, or to
  your Core armor, if that is lower than 60."
- "Step 3: Armor Penetration. Armor penetration reduces the armor by a percentage. For instance, an
  attack with 10% armor penetration on a target with an armor rating of 100 against that damage type
  will deal damage as if the target had an armor rating of 90 instead. Armor penetration follows the
  formula: [image, not in the scrape]".
- "Step 4: Special armor. Finally, add all the bonuses and subtract the penalties from the skills in
  the Special armor category. The result is your effective armor rating."

**Worked examples on the page:** (1) Core 80 + 10 + 16 = 106; net Bonus 10 + 5 - 20 - 20 = -25; 106 -
25 = 81; "Lightning Orb has 25% Armor Penetration: 81 x 0.75 = 60.75, rounded to 61"; + 24 ("I Am
Unstoppable!") = 85. (2) Core 30 + 10 = 40; net Bonus -17; "Bonus armor can only lower your armor to
60, or to your Core armor, if that is below 60. In this case, the Core armor is 40, and Bonus armor
can only lower your armor to 40"; + 25 (Illusionary Weaponry) = 65. (3) Core 60 + 10 + 10 + 8 = 88;
Bonus 43 + 5 - 20 = 28; "Because the net Bonus armor is over 25, check whether the highest Bonus armor
bonus is higher than 25. Armor of Earth is, with 43. Adding that value to the Core armor gives 131";
"131 x 0.75 = 98.25, rounded to 98". In example 3 the page notes "Lightning Orb inflicts Cracked Armor
before doing its damage".

**Armor penetration effect table (armor level: damage at 0% / 5% / 10% / 25% / 50% penetration):** 40:
141% / 146% / 152% / 168% / 200%. 50: 119% / 124% / 130% / 148% / 183%. 60: 100% / 105% / 111% / 130%
/ 168%. 70: 84.1% / 89.3% / 94.9% / 114% / 154%. 80: 70.7% / 75.8% / 81.2% / 100% / 141%. 90: 59.5% /
64.3% / 69.5% / 87.8% / 130%. 100: 50% / 54.5% / 59.5% / 77.1% / 119%.

**Limits and caps:** `Effect_stacking.html`: "Armor rating: +25 / 60 AR. The positive cap is only
applied to bonus armor. Core and special armor are uncapped. Negative bonus armor can only reduce your
armor to 60, or to your core armor rating if that is below 60." "Since the introduction of the Flux
effect Massive Damage, Special armor penalties (including the Flux effect) can lower your effective
armor below 0."

**Interactions:** inscription versus inherent (`Inherent_modifier.html`): "inscriptions providing
armor are calculated as part of the core armor in the armor calculation, while inherent modifiers are
calculated as part of the bonus armor, which is capped. For instance, ward against elements (+24 vs
elemental damage) with an off-hand with the inscription 'Leaf on the Wind' (+10 armor vs cold damage)
will provide +34 vs cold damage, however the same ward with an off-hand providing armor +10 vs cold
damage inherently will only offer +25 armor vs cold damage".

**Exceptions and anomalies:** the page lists bug groups by name: "Cracked Armor, Anniversary Shield
'Curtain'"; "Elemental and Physical Resistance, Aggressive Refrain and Soldier's Fury"; "'I Am
Unstoppable!', Illusionary Weaponry and Mantra of Signets"; "Barbed Arrows, Healing Signet and Shadowy
Burden". `Effect_stacking.html`: "Armor rating bonuses from all skills are capped to a maximum of 25,
however there are several bugs associated with this."

**Where the wiki is unsure:** "The actual effective armor rating after calculation may be one lower
than expected if Armor Penetration is involved, because its exact mechanics are unknown."

---------------------------------------------------------------------------------------------------

## 28d. Armor penetration

**Pages:** `Armor_penetration.html`, `Armor_calculation.html`, `Weapon.html`, `Weapon_bonus.html`.

**What it is:** "Armor penetration (often abbreviated as AP) is the amount of armor that an attack or
spell ignores when calculating damage."

**What kind of thing:** a property of an attack or skill (sometimes granted by a value the attacker
holds: Strength, a weapon, an effect).

**What it reads:** the skill's own stated penetration; Strength rank; weapon type and upgrades; active
effects.

**What it changes:** the target's effective armor for that hit: "an Air Magic spell that grants 25%
armor penetration treats a foe with an armor rating of 80 as if it had only 60 armor, i.e. 80 -
25%*80. This would cause approximately ~41% more damage".

**How it stacks:** "There are two different types of armor penetration: base armor penetration and
bonus armor penetration."

- "Base armor penetration is the non-stackable, fixed amount of penetration listed in a skill's
  description ... If there is more than one source, only the highest value is used." Sources table:
  Strength "1% per rank - When using attack skills"; "Air Magic spells 25% - Each one that deals
  lightning damage"; Penetrating Blow, Penetrating Chop 20%; Penetrating Attack, Sundering Attack 10%;
  Cruel Was Daoshen 10% ("Affects only Ritualist skills and only while ashes are held"); Destructive
  Was Glaive 20% (PvP 10%), same restriction; Sundering Weapon 10%; Spear of Lightning 25%.
- "Bonus armor penetration is an additional amount of armor penetration, such as 'armor penetration
  +20%'. These do stack (adding them together) and add to the largest base armor penetration."
  Sources: "Sundering weapon upgrades have a 10-20% chance to give attacks an additional 20% AP."
  "Hornbows have an additional 10% AP on their attacks." "Judge's Insight gives an additional 20% to
  attacks." "The blessing Warrior's Might grants an additional 10% AP to attacks."

**What triggers it:** applied in step 3 of the armor calculation, after Core and Bonus armor and
before Special armor.

**Limits and caps:** the page states no cap.

**Interactions:** "The armor provided by 'I Am Unstoppable!', Illusionary Weaponry and Mantra of
Signets is not reduced by armor penetration: it is only applied at the end of the armor calculation.
As such, it is not counted in the bonus armor cap of +25."

**Exceptions and anomalies:** "Anomaly. Armor Penetration does not simply subtract the listed
percentage of armor, sometimes it subtracts slightly more. The exact mechanics are unknown."

**Where the wiki is unsure:** the anomaly above.

---------------------------------------------------------------------------------------------------

## 29. Critical hit (chance held by the attacker; effect on a hit)

**Pages:** `Critical_hit.html`, `Critical_Hit_Probability.html`, `Critical_Strikes.html`,
`Weapon.html`.

**What it is:** "A critical hit is a successful attack that deals additional damage, by negating 20
points of armor rating. In addition, player characters deal maximum damage with their weapons."

**What kind of thing:** something that happens (an outcome of an attack); the chance is a value a body
holds.

**What it reads:** "The chance of scoring a critical hit depends on these factors: The target's level
compared to the attacker's level. For martial weapons, the attacker's rank in the weapon's attribute.
For assassins, their rank in Critical Strikes. Skills and active effects can improve or reduce the
likelihood. For animal companions, the owner's Beast Mastery rank is the only factor."

**What it changes:** damage: "critical hits by players using weapons always deal maximum damage ... In
addition, critical hits also do additional damage due to armor penetration. The exact formula is:
[maximum damage] * 1.414". "Scythes do less damage (about [maximum damage] * 1.1)." "The bonus factor
of 1.414 is based on the square root of two, which is the amount of extra damage done by lowering
armor by 20 points." In the armor calculation, critical hits are a Special-armor penalty (entry 28c).

**How it stacks:** "Critical hit chance is additive between skills, but multiplicative between the
effects of base crit rate, Critical Strikes rank, and the combined effect of skills. The base crit
rate depends on the weapon's mastery attribute and the levels of both the attacker and defender."

**What triggers it, and what it triggers:** "Moving targets always suffer critical hits when attacked
from behind by a melee weapon." Triggers on critical hit listed: Critical Strikes energy; Critical Eye
"gain 1 energy"; Critical Chop and Disrupting Accuracy "interrupt"; Keen Arrow "+5...21...25 damage";
Critical Agility and Critical Defenses "reapplies itself"; Dark Apostasy "remove enchantment"; Way of
Perfection "gain 10...34...40 health"; Vicious Attack "Deep Wound"; "Find Their Weakness!" (PvP) "Deep
Wound"; Stun on Critical Hit "Knock down".

**Limits and caps:** the page does not state a cap on chance.

**Interactions:**

- Chance increases: "Fear Me!" "+5...25...30% melee attacks on non-moving targets"; Critical Eye
  "+3...13...15%"; Siphon Strength "+33% on target"; Way of the Assassin "+5...29...35%, if wielding
  daggers"; Way of the Master "+3...27...33%, if wielding a non-dagger weapon"; "Go for the Eyes!"
  "+30...86...100%, (PvP) +30...66...75%".
- Forced: "Automatic critical hit" (Critical Strike, Decapitate), "Always a critical hit" (Keen Chop,
  Wild Blow), Malicious Strike "If target foe has a condition, this attack ... is a critical hit".
- Prevented: "Stoneflesh Aura - to user (does not prevent extra effects from 'on critical hit'
  skills)"; "Stone Sheath - to user and target ally"; "Armor of Unfeeling - to controlled spirits";
  "Dulled Weapon - from foe". "Balanced Stance - prevents extra damage from critical hits". "The Armor
  of Salvation consumable provides immunity to 50% of critical hits."
- "The Holy Staff offered by the collector Saba Blackstone is the only weapon that decreases critical
  hit chance, by 5%."
- "Spirit attacks can cause critical hits, but they don't deal extra damage."
- Staves and wands: "Extremely low critical hit rate"; "their damage scales with attacker level, not
  weapon attribute" (`Weapon.html`).
- Minions "are especially vulnerable to critical hits, as they tend to be lower level than foes"
  (`Minion.html`).

**Exceptions and anomalies:** "Anomaly. Critical hits do not cause Animal companions and minions to
hit for maximum damage, but they do get the same bonus factor (1.414...)."

**Where the wiki is unsure:** the base chance formula is not on the page: "Isaiah Cartwright posted an
excel formula for base critical hits on his talk page." `Critical_Hit_Probability.html` is a monster
passive skill page whose description is only "(monster only)": "This skill is a passive, continuously
active effect, making it invisible to players." - no numbers.

---------------------------------------------------------------------------------------------------

## 29b. Double strike (daggers)

**Pages:** `Double_strike.html`, `Attack_speed.html`, `Weapon.html`.

**What it is:** "A double strike is a form of attack made by assassins, in which both daggers strike
at once."

**What kind of thing:** something that happens; the chance is a value a body holds.

**What it reads:** Dagger Mastery rank; whether the attack is a normal attack, a dual attack or another
attack skill.

**What it changes:** "The chance of performing a double strike with a normal attack is increased by 2%
with each rank in Dagger Mastery. Locust's Fury ... increases the chance of such a double strike by
50%." "Dual attacks automatically double strike, while all other attack skills are incapable of double
striking."

Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 30a. Movement speed

**Pages:** `Movement_speed.html` (also served as `Speed_boost.html`), `Snare_(tactic).html`,
`Movement.html`, `Effect_stacking.html`, `Hard_mode.html`, `Animal_companion.html` and `Henchman.html`
(relevant lines only).

**What it is:** "A character's movement speed can be increased through the use of various skills, and
occasionally by environmental effects or consumable items." The pages give no base speed number.

**What kind of thing:** a value a body holds (a rate, expressed as a percentage change from normal).

**What it reads:** active speed boosts and snares; creature kind; hard mode.

**What it changes:** how fast the body moves; whether the body counts as "moving" or "moving faster
than normal" for other skills.

**How it stacks:** "Speed boosts can be stacked, but movement rate is capped at 34% faster than
normal." `Effect_stacking.html`: "Attack speed and movement speed stack multiplicatively. For example,
a character affected by Flail and 'Fall Back!' will have 89.1% movement speed rather than 100%."
Snares (`Snare_(tactic).html`): "Snares can be stacked, but movement rate is capped at -50% slower
than normal; however, a single skill that causes more than -50% slower movement can override the -50%
cap, such as Winter's Embrace."

**Limits and caps:** +34% / -50% (`Effect_stacking.html` table). "The skills Burning Speed, Pious
Haste, Junundu Tunnel and Dash break this rule, allowing a character to move faster than the 34% cap."

**Interactions:**

- "The Nature Ritual, Muddy Terrain, is the only skill that negates speed boosts."
- "Aggro will be lost more quickly when a character has multiple effects on them that stack to the cap
  of 34% vs when they have a single +33% effect, even though the movement speed is nearly the same due
  to the cap."
- Hard mode: "In Hard mode, foes move 33-50% faster than normal." (`Movement_speed.html`); "Move about
  33% faster." (`Hard_mode.html`).
- Pets: "All pets move 25% faster than regular NPCs, except the Moss Spider, Racing Beetle and Tiger.
  ... This bonus is not counted against their max movement or attack speed." (`Animal_companion.html`)
- Henchmen: "Henchmen move at 104% the speed of player characters and heroes." "Most Eye of the North
  henchmen move faster than heroes - a notable exception to this is Eve".
- Sources by kind: stances, shouts, pet skills, enchantment spells, environmental effects (Battle Cry),
  consumables (Sugar Jolt, Sugar Rush, Birthday Cupcake, Rock Candy, Essence of Celerity), an echo
  (Hasty Refrain), a hex (Shameful Fear "moves 10% faster"). Values printed: 10%, 11% ("HYAHHHHH! ...
  Use this skill up to 3 times to gain an additional 11% faster movement each time"), 25%, 33%, 50%
  ("Kilroy Stonekin", Chimera of Intensity), 66% (Junundu Tunnel), 100% ("There's not enough time!!":
  "Creatures in earshot attack, move, and activate skills 100% faster").
- Snare sources named: the Crippled condition (image caption: "A crippled Warrior limps at 50%
  speed"), hexes that slow, knock downs ("Knock downs last two seconds (unless otherwise noted)"),
  body blocking. Values printed in pages read: 10...90% slower (Shadowy Burden 25%, Siphon Speed 33%,
  Crippling Anguish 50%, Teinai's Prison 66%, Winter's Embrace 66%, Spectral Agony 80%, Binding Chains
  90%, Mind Freeze 90%, Weight of Dhuum 90%); Armor of Earth "You move 50...21...14% slower".
- Skills that read movement (`Movement.html`): effects "while moving" (health gain, damage per
  second, energy loss), "if target foe is moving" (knock-down, Crippled, bonus damage, Dazed), "when
  not moving" ("Stand Your Ground!" armor), "against stationary foes" ("Fear Me!" critical chance,
  Cruel Spear, Wanderlust), "moving faster than normal" (Churning Earth knock-down), "Ends if you move"
  (Protector's Defense), "Ends if ... stop moving" (HYAHHHHH!). "These skills also trigger on a moving
  foe, since a moving foe cannot use/cast a skill/spell with an activation time nor attack without
  stopping their movement."
- "In PvE, foes will automatically move away if they are the target of an AoE skill."

**Exceptions and anomalies:** the cap-breaking skills listed above.

**Where the wiki is unsure:** hard mode speed is "about 33%" on one page and "33-50%" on another.
`Movement.html` is flagged "Key elements of this terminology-related article are incomplete."

---------------------------------------------------------------------------------------------------

## 30b. Attack speed (IAS / DAS)

**Pages:** `Attack_speed.html` (also served as `IAS.html`), `Effect_stacking.html`, `Weapon.html`,
`Hard_mode.html`.

**What it is:** "Attack speed depends on the type of weapon wielded or on a creature's type (for pets,
minions, spirits, and foes that don't wield weapons)."

**What kind of thing:** a value a body holds (seconds per attack), modified by effects.

**What it reads:** weapon type or creature type; attack-speed effects.

**What it changes:** the duration of each attack: "These skills actually modify the duration of each
attack, not the rate of attacks per second". "A skill which states that a creature 'attacks X% faster'
reduces the duration of each of that creature's attacks by that percentage. For example, your attack
rate with a scythe is usually one attack every 1.5 seconds ... If you 'attack 33% faster', that 1.5
second duration is reduced by 33%. You now attack at a rate of one attack every 1.005 seconds".

Table ("All values are listed as seconds between attacks. These are the exact values used by the
game."): weapon/creature: normal / +25% / +33% / -30% / -50%.

- Axe, Daggers, Sword, Racing Beetle: 1.33 / 0.9975 / 0.8911 / 1.729 / 1.995
- Scythe, Spear: 1.5 / 1.125 / 1.005 / 1.95 / 2.25
- Hammer, Staff, Wand: 1.75 / 1.3125 / 1.1725 / 2.275 / 2.625
- Bone Fiend: 1.86 / 1.395 / 1.2462 / 2.418 / 2.79
- Attack spirit, Pet ("All pets except the Racing Beetle"): 2 / 1.5 / 1.34 / 2.6 / 3
- Flatbow, Shortbow: 2.025 / 1.51875 / 1.35675 / 2.6325 / 3.0375
- Longbow, Recurve Bow: 2.475 / 1.85625 / 1.65825 / 3.2175 / 3.7125
- Hornbow: 2.7 / 2.025 / 1.809 / 3.51 / 4.05
- Melee minion: 3.1 / 2.325 / 2.077 / 4.03 / 4.65

Stated versus actual: stated +25% is actual +33%; stated +33% is actual +49%; stated -30% is actual
-23%; stated -50% is actual -33%.

**How it stacks:** multiplicatively (`Effect_stacking.html`, quoted in 30a).

**Limits and caps:** "IAS and DAS are capped at +33% and -50% of the normal attack speed
respectively."

**Interactions:**

- "Certain attack skills (such as Mystic Sweep and Jagged Strike) have an activation time and usually
  activate more quickly than the normal attack speed ... These skills are still affected by IAS and
  DAS. Some of them, notably ranged attacks (such as Ranger interrupts) have an aftercast delay".
  "Mighty Throw and Unblockable Throw take twice as long to activate as normal attacks."
- "Reckless Haste is the only skill that increases attack speed on foes."
- "Assassin's dagger auto attacks are effectively faster than those listed in the table above: each
  point of Dagger Mastery adds 2% to the chance that regular attacks will hit twice and dual attacks
  always hit twice."
- Consumables "Blue/Green/Red Rock Candy, Essence of Celerity, and Slice of Pumpkin Pie"; blessing
  "Battle Fervor"; environment "Battle Cry".
- Hard mode foes "Have about 25% attack speed boost, resulting in 33% more hits in the same time
  frame." and "Will not activate skills that increase attack speed with no other benefit."
  (`Hard_mode.html`)
- Pets: the Racing Beetle "compensates by having a higher attack speed. This bonus is not counted
  against their max movement or attack speed." (`Animal_companion.html`)
- Values printed for skills: +25% ("I Will Avenge You!", "Tango Down!", Aggressive Refrain, Never
  Rampage Alone), +33% (Soldier's Fury, Motivating Insults, Call of Haste), 5...17...20% (Way of the
  Assassin), 100% ("There's not enough time!!"); slower: 33% (Teinai's Heat on Weakened foes), 50%
  (Faintheartedness, Crippling Anguish, Corrupted Dragon Scales), 80% (Spectral Agony), 90% (Weight of
  Dhuum).

**Exceptions and anomalies:** `Weapon.html` prints slightly different seconds for some weapons in its
comparison tables: Daggers "1.333", Flatbow and Shortbow "2.0", Longbow and Recurve Bow "2.4", Hornbow
2.7, Spear 1.5, Staff and Wand 1.75; its DPS section says "assume ... that axe, sword and dagger
attack speeds are exactly 1 1/3 seconds". `Attack_speed.html` calls its own values "the exact values
used by the game".

**Where the wiki is unsure:** the disagreement above is not resolved on either page.

---------------------------------------------------------------------------------------------------

## 31. Morale Boost

**Pages:** `Morale.html` (also served as `Morale_boost.html`), `Death_Penalty.html`, `Boss.html`,
`Energy.html`.

**What it is:** "A Morale Boost is an effect that increases your base Energy and Health by one to ten
percent."

**What kind of thing:** an effect on a body (a signed percentage shared with Death Penalty).

**What it reads:** the body's base health and base energy, and the Energy Storage bonus.

**What it changes:** "It is not applied to energy or health from equipped armor or weapon sets, but is
applied to the bonus energy from Energy storage." "Energy Storage passive does count towards Morale's
total effect, regardless of where the points come from." Worked figure on `Energy.html`: "The 10%
bonus from a Morale Boost is 10% of (20 + 60) based on the base energy and the energy granted by
Energy Storage ranks; all other sources do not get increased by 10%."

**How long it lasts and how it ends:** "Both Morale Boosts and Death Penalties remain until the party
enters an outpost."

**How it stacks:** with Death Penalty on one scale: "Morale boosts will counter the amount of Death
Penalty. If the boost amount is greater than the penalty, the difference is added as a Morale Boost."
(`Death_Penalty.html`)

**What triggers it, and what it triggers:**

- "Skill recharging Morale Boosts ... also recharge skills: 2%, whenever any boss dies. 2%, receiving
  the Favor of the Gods (character that paid) or 'To courage' blessing from an avatar of a god. 2-5%,
  certain events during missions (e.g. slaying a Stone Summit Engineer). 10%, Seal of the Dragon
  Empire (user only). Removes all Death Penalty; adds 10% boost: Powerstone of Courage."
- "Non-skill recharging Morale Boosts ... do not recharge skills: 5%: Rainbow Candy Cane, Honeycomb.
  10%: Pumpkin Cookie (user only), Elixir of Valor. 7% in normal mode or 5% in hard mode for every 25
  kills while under the effects of Dwarven Raider. Heroes and henchmen gain 7% after every 25 kills,
  regardless of difficulty mode."
- PvP: "Holding the Tower Flag Stand in GvG for 2 minutes gives a 10% Morale Boost." Heroes' Ascent:
  "killing the enemy Ghostly Hero will give a Morale Boost."
- `Boss.html`: "The party receives a +2% Morale Boost and all skills are instantly recharged."
- "Resurrection Signet, Sunspear Rebirth Signet, and Celestial skills require a Morale Boost to
  recharge."

**Limits and caps:** "Morale Boosts are capped at +10%; Death Penalty at -60%."

**Interactions:** "Morale Boosts do not affect minions, spirits, or pets (with some exceptions);
though pets can accumulate Death Penalty in PvP." "While in a form, disguise or under an effect which
change the max health, max energy and skillbar, like Siege Devourer, Desert Wurm or Yuletide, the
Morale Boost does not increase the health and energy, only the skills will be recharged." "The
following grants a Morale Boost to all party members unless otherwise noted."

**Exceptions and anomalies:** "Although Death Penalty is countered by Morale Boosts, they are not
strictly opposites: There are several ways to boost morale, but only one way to suffer Death Penalty,
with the exception of Touch of Dhuum."

**Where the wiki is unsure:** "(with some exceptions)" is not expanded.

---------------------------------------------------------------------------------------------------

## 32. Death Penalty

**Pages:** `Death_Penalty.html`, `Death.html`, `Morale.html`, `Experience.html`, `Hard_mode.html`.

**What it is:** "Death Penalty (DP) is an effect that decreases a character's maximum health and
energy by 1-60%."

**What kind of thing:** an effect on a body.

**What it reads:** number of deaths; experience gained; kills in PvP; consumables; Morale Boosts.

**What it changes:** maximum health and maximum energy, by the percentage. (The page does not say
whether it applies to base values only, as it does for Morale Boost.)

**How long it lasts and how it ends:** "Death Penalty is reset when the party enters an outpost. when
the party resigns, even if the resign doesn't move the party to an outpost. between PvP matches."
Reduced: "In PvP, killing an enemy player removes 2% DP for each living teammate. In PvE, gaining 75
experience will remove 1% DP: killing enemies (bosses give double XP plus a 2% morale boost),
completing a vanquish or quest all count." Skills: "Asuran Scan can remove 5% Death Penalty from the
caster if its target dies while hexed with the skill."; Reversal of Death removes 5%. Consumables:
"15%: Refined Jelly, Shining Blade Rations, Wintergreen Candy Cane. All DP: Peppermint Candy Cane.
... 5-15%: Four-Leaf Clover (amount is random and applies to the entire party). 15%: Oath of Purity.
All DP, adds 10% Morale Boost: Powerstone of Courage."

**How it stacks:** "Each time a character dies they suffer a 15% DP in post-Searing PvE and many PvP
areas. Consecutive deaths stack, up to a maximum of 60%."

**What triggers it:** death; "The monster skill Touch of Dhuum inflicts 15% Death Penalty."

**Limits and caps:** maximum 60%. "In Hard mode, Resurrection Shrines will not work if every party
member has 60% Death Penalty; a wipe will return your team to the last town or outpost."

**Interactions:**

- "Gaining experience and certain consumables will remove Death Penalty, but will not provide or
  increase your Morale Boost."
- "Death Penalty does not affect PvE enemies, minions, spirits, or pets (with some exceptions), though
  pets can accumulate Death Penalty in PvP." "Pets in PvP suffer DP, but not those in PvE."
- Grace period: "Dying shortly after resurrection (5 seconds in PvP, 14 in PvE)" gives no DP.
  `Health_sacrifice.html`: "Health sacrifice also ignores the short span after resurrection during
  which accumulating of Death Penalty would be prevented."

**Exceptions (deaths with no DP):** "Deaths in towns during Special events. Non-damage based PvE
deaths due to game mechanics, e.g. due to Sulfurous Haze, crushing machines ..., or being hit by
Boulders. Deaths in pre-Searing Ascalon. Deaths due to the effects of Vengeance, Unyielding Aura
(PvP), 'By Ural's Hammer!', or Death Pact Signet. Dying shortly after resurrection ... Deaths in
these PvP arenas or missions: The Crag, Alliance Battles, the Jade Quarry, and Fort Aspenwood."

**Where the wiki is unsure:** "(with some exceptions)" is not expanded. A page
`Monster_doesn't_get_death_penalty.html` exists in the scrape and was not read.

---------------------------------------------------------------------------------------------------

## 33. Basic armor (what a profession's armor gives)

**Pages:** `Basic_armor.html`, `Energy.html`, `Armor_bonus.html`.

**What it is:** "Basic armor is an armor function that provides extra energy, energy recovery, health
or armor depending on profession. Basic armor does not include stats gained from insignia, runes, or
attributes from headgear."

**What kind of thing:** a value a body holds through worn equipment.

**What it reads:** profession; which piece.

**What it changes (table, as far as the scrape's text shows it):**

- Warrior: armor 25...80; "Armor +20 (vs. physical damage)".
- Ranger: armor 10...70; "Energy +5"; "Energy recovery +1"; "Armor +30 (vs. elemental damage)".
- Monk (row shared with Necromancer, Mesmer, Elementalist): armor 5...60; "Energy +5", "Energy +5";
  "Energy recovery +1", "Energy recovery +1".
- Assassin: armor 10...70; "Energy +5"; "Energy recovery +1", "Energy recovery +1".
- Ritualist: armor 5...60; "Energy +5", "Energy +5"; "Energy recovery +1", "Energy recovery +1".
- Dervish: armor 10...70; "Health +25"; "Energy +5"; "Energy recovery +1", "Energy recovery +1".
- Paragon: armor 20...80; "Energy +5", "Energy +5".

The table's columns are Head, Chest, Arms, Legs, Feet; the scrape's text does not keep which bonus
sits in which column. The totals agree with the `Energy.html` armor table (entry 7).
`Armor_bonus.html`: "for some professions armor for the legs and feet provide energy recovery".

**How it stacks:** part of Core armor (entry 28c). "Basic armor bonuses are inherent to the armor and
thus cannot be salvaged or replaced."

**Exceptions and anomalies:** "Chainmail Helm for warriors does not come with the Armor +20 (vs.
physical damage) bonus." "Recruit's starter armor for warriors comes with an Armor +10 (vs. physical
damage) bonus instead of Armor +20". "Istani starter armor for warriors comes with an Armor +10 (vs.
physical damage) bonus instead of Armor +20".

Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 34. Rune

**Pages:** `Rune.html`, `Vigor.html`, `Rune_of_Vitae.html`, `Rune_of_Attunement.html`,
`Rune_of_Absorption.html`, `Effect_stacking.html`.

**What it is:** "Runes (with one exception) are suffix upgrade components which can be used to upgrade
armor, to provide a passive benefit to the character wearing the armor. Some of the more powerful
runes also possess a downside - they reduce a character's maximum health."

**What kind of thing:** an effect on a body from worn equipment.

**What it reads:** which runes are on the worn armor; the wearer's primary profession (for
profession-specific runes).

**What it changes (table):**

- "<Profession> Rune of Minor <Attribute>: <Attribute> +1 (Non-stacking)".
- "<Profession> Rune of Major <Attribute>: <Attribute> +2 (Non-stacking), Health -35".
- "<Profession> Rune of Superior <Attribute>: <Attribute> +3 (Non-stacking), Health -75".
- Warrior Rune of Minor / Major / Superior Absorption: "Reduces physical damage by 1 / 2 / 3
  (Non-stacking)". `Rune_of_Absorption.html`: "The damage reduction is non-stacking and is applied to
  every source of damage, regardless of which piece of armor it hits." "The Major and Superior versions
  of this Rune do not give a health penalty".
- Rune of Minor / Major / Superior Vigor: "Health +30 / +41 / +50 (Non-stacking)".
- Rune of Attunement: "Energy +2". Rune of Vitae: "Health +10".
- Rune of Clarity: "Reduces Blind duration on you by 20% (Non-stacking), Reduces Weakness duration on
  you by 20% (Non-stacking)". Rune of Purity: Disease and Poison. Rune of Recovery: Dazed and Deep
  Wound. Rune of Restoration: Bleeding and Crippled (each 20%, non-stacking).

**How it stacks:** "The positive effects of such runes do not stack with the effects of runes of the
same attribute - the larger effect takes precedence. The negative effects of equipping several runes
of the same attribute do stack." "having two Superior Vigor runes on two different pieces of armor:
the bonus to Health is still +50, not +100. Two Superior Communing runes would reduce the player's
health by 150, whilst only providing +3 Communing. On the other hand, two Runes of Vitae would stack
for a net bonus of +20." "The effect of Runes of Vitae and Attunement stacks." "Attribute-enhancing
runes stack with bonuses from headpieces but not with each other." `Effect_stacking.html`: "an
elementalist equipped with runes of Superior and Major Energy Storage will receive only +3 to their
Energy Storage attribute (the maximum bonus), but will lose 110 of their base health (the sum of the
-35 and -75 health penalties)."

**Condition-duration runes - rounding:** "All condition-reducing runes stack with other
condition-reducing effects (such as insignia and certain skills). The reductions are each applied
separately and each rounded separately. For example, if a character has two 20% reduction modifiers
against blindness and an 8-second long blindness is inflicted, each modifier reduces the duration by 2
seconds (1.6 rounded up to 2), thus reducing the total duration to 4 seconds. If the blind was only 7
seconds long, each modifier would reduce it by 1 second (1.4 seconds rounded down to 1) for a total
reduction of 2 seconds". Table, original time 0..25 s: effect of one 20% reduction
0,0,0,1,1,1,1,1,2,2,2,2,2,3,3,3,3,3,4,4,4,4,4,5,5,5; resulting time
0,1,2,2,3,4,5,6,6,7,8,9,10,10,11,12,13,14,14,15,16,17,18,18,19,20. `Effect_stacking.html`: "Runes and
inscriptions that provide condition reduction stack with each other. Runes that provide the same
condition reduction do not stack."

**Limits and caps:** one rune per armor piece ("Runes can overwrite each other."); "a character can
only use runes of their primary profession, since they can only wear the armor of their primary
profession."

**Interactions:** Journey to the North nullifies attribute runes including their health penalty
(entry 47). "Runes are not included when a skill template is pinged". The low-health use: "This
reduction to player health from wearing redundant runes in this way is the basis of the 55 monk series
of builds."

**Exceptions and anomalies:** the "one exception" to runes being suffix components is not named in
the text read. Bag runes (Rune of Holding and others) are a different kind of item.

**Where the wiki is unsure:** nothing marked.

---------------------------------------------------------------------------------------------------

## 35. Insignia

**Pages:** `Insignia.html`, `Survivor_Insignia.html`, `Radiant_Insignia.html`,
`Effect_stacking.html`.

**What it is:** "Insignias are a prefix armor upgrade component that can boost health, increase armor
rating, reduce damage, or provide some other profession-specific benefit."

**What kind of thing:** an effect on a body from worn equipment, most of them conditional on a state
of the body.

**What it reads:** the piece it is on; the condition named in its text (damage type, attacking,
enchanted, hexed, holding an item, in a stance, health fraction, number of recharging skills, number
of minions or spirits controlled, pet alive, attribute rank, and so on).

**What it changes (as printed):**

- Common: Survivor "Health +15 (on chest armor), Health +10 (on leg armor), Health +5 (on other
  armor)" (total +40 over five pieces); Radiant "Energy +3 (on chest armor), Energy +2 (on leg armor),
  Energy +1 (on other armor)" (total +8); Stalwart "Armor +10 (vs. physical damage)"; Brawler's "Armor
  +10 (while attacking)"; Blessed "Armor +10 (while affected by an Enchantment Spell)"; Herald's "Armor
  +10 (while holding an item)"; Sentry's "Armor +10 (while in a stance)".
- Warrior: Dreadnought "Armor +10 (vs. elemental damage)"; Knight's "Received physical damage -3";
  Lieutenant's "Reduces Hex durations on you by 20% and damage dealt by you by 5% (Non-stacking), Armor
  -20"; Sentinel's "Armor +20 (Requires 13 Strength, vs. elemental damage)"; Stonefist "Increases
  knockdown time on foes by 1 second. (Maximum: 3 seconds)".
- Ranger: Frostbound "Armor +15 (vs. Cold damage)"; Pyrebound "(vs. Fire damage)"; Stormbound "(vs.
  Lightning damage)"; Earthbound "(vs. Earth damage)" (each +15); Scout's "Armor +10 (while using a
  Preparation)"; Beastmaster's "Armor +10 (while your pet is alive)".
- Monk: Wanderer's "Armor +10 (vs. elemental damage)"; Disciple's "Armor +15 (while affected by a
  Condition)"; Anchorite's "Armor +5 (while recharging 1 or more skills), Armor +5 (while recharging 3
  or more skills), Armor +5 (while recharging 5 or more skills)".
- Necromancer: Blighter's "Armor +20 (while affected by a Hex Spell)"; Bloodstained "Reduces casting
  time of spells that exploit corpses by 25% (Non-stacking)"; Bonelace "Armor +15 (vs. Piercing
  damage)"; Minion Master's "Armor +5 (while you control 1 or more minions), +5 (3 or more), +5 (5 or
  more)"; Tormentor's "Holy damage you receive increased by 6 (on chest armor), ... by 4 (on leg
  armor), ... by 2 (on other armor), Armor +10"; Undertaker's "Armor +5 (while health is below 80%),
  +5 (below 60%), +5 (below 40%), +5 (below 20%)".
- Mesmer: Virtuoso's "Armor +15 (while activating skills)"; Artificer's "Armor +3 (for each equipped
  Signet)"; Prodigy's same text as Anchorite's.
- Elementalist: Aeromancer "Armor +10 (vs. elemental damage), Armor +10 (vs. Lightning damage)";
  Geomancer (Earth); Hydromancer (Cold); Pyromancer (Fire); Prismatic "Armor +5 (requires 9 Air
  Magic), Armor +5 (requires 9 Earth Magic), Armor +5 (requires 9 Fire Magic), Armor +5 (requires 9
  Water Magic)".
- Assassin: Infiltrator's "Armor +10 (vs. physical damage), Armor +10 (vs. Piercing damage)";
  Saboteur's (Slashing); Vanguard's (Blunt); Nightstalker's "Armor +15 (while attacking)".
- Ritualist: Ghost Forge "Armor +15 (while affected by a Weapon Spell)"; Mystic's "Armor +15 (while
  activating skills)"; Shaman's "Armor +5 (while you control 1 or more Spirits), +5 (2 or more), +5 (3
  or more)".
- Paragon: Centurion's "Armor +10 (while affected by a Shout, Echo, or Chant)".
- Dervish: Forsaken "Armor +10 (while not affected by an Enchantment Spell)"; Windwalker "Armor +5
  (while affected by 1 or more Enchantment Spells), +5 (2 or more), +5 (3 or more), +5 (4 or more)".

**How it stacks:** "Insignias only affect the armor rating of the piece to which it is applied."
`Effect_stacking.html`: "Armor rating and damage reduction bonuses from insignia on body armor do not
stack; they are considered local upgrades and apply only to the part of the body protected by the
piece of armor." Health and energy insignia bonuses add across pieces (Survivor total +40, Radiant
total +8). Insignia armor is Core armor (entry 28c).

**Limits and caps:** one insignia per piece ("Applying a new insignia will overwrite the existing
ones"). "All armor pieces can be upgraded with insignias, except for certain collector armor."

**Interactions:** every condition named in the insignia texts above.

**Where the wiki is unsure:** nothing marked.

---------------------------------------------------------------------------------------------------

## 36. Headgear attribute bonus

**Pages:** `Attribute_bonus.html`, `Armor_bonus.html`, `Attribute.html`.

**What it is:** "An attribute bonus is an armor function that provides an attribute +1 bonus. This
bonus is only available on headgear."

**What it changes:** +1 to one attribute. "Additionally some headgear, labelled 'item's attribute +1
(Stacking)', has a bonus of +1 to the attribute of whichever attribute rune is applied to them, or no
attribute bonus if the headgear has no rune or a non-attribute rune. All hero and Eye of the North
headgear possesses this bonus."

**How it stacks:** "Headgear attribute bonuses always stack." (`Effect_stacking.html`); stacks with
one rune of the same attribute (entry 34).

**Limits:** "characters can only obtain attribute headgear for their primary profession's
attributes". "The attribute bonus is inherent to the armor and thus cannot salvaged or replaced."

Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 37. Weapon (what a wielded item gives a body)

**Pages:** `Weapon.html`, `Martial_weapon.html`, `Caster_weapon.html`, `Customized.html`.

**What it is:** "A weapon is a piece of equipment that can be equipped in a character's primary weapon
or off-hand inventory slots. ... In Guild Wars, shields and focus items are considered weapons,
although they are technically not armaments." Footnote: "The official in-game terminology excludes
offhand items when using the term 'weapon', whereas 'equipable item' is used to also refer to focus
items and shields."

**What kind of thing:** other - equipment; it gives the body a damage range, an attack speed, a damage
type, a range, and upgrade effects.

**Types:** martial melee one-handed: Axe, Sword; two-handed: Daggers, Hammer, Scythe. Martial ranged
one-handed: Spear; two-handed: Bow. Spellcasting ranged one-handed: Wand; two-handed: Staff. Off-hand:
Focus item, Shield.

**What it changes (tables):**

- Melee (weapon: hands / damage range / attack speed seconds / standard damage type / other): Axe: one
  / 6-28 / 1.33 / Slashing ("Some axes and hammers do piercing damage."). Hammer: two / 19-35 / 1.75 /
  Blunt. Sword: one / 15-22 / 1.33 / Slashing ("The Jitte deals blunt damage."). Daggers: two / 7-17 /
  1.333 ("Excluding double strikes.") / "Piercing or Slashing" ("Daggers of Purity deal blunt damage.")
  / "2% double strike chance per rank of Dagger Mastery". Scythe: two / 9-41 / 1.50 / Slashing / "Hits
  up to 2 additional foes adjacent to target".
- Ranged (weapon: damage / attack speed / range in aggro-circle radii / flight time at shortbow range
  / arc / type / other): Flatbow: 15-28 / 2.0 / 1.35 / 0.88 / High / Piercing. Hornbow: 15-28 / 2.7 /
  1.20 / 0.59 / Medium / Piercing / "10% armor penetration". Longbow: 15-28 / 2.4 / 1.35 / 0.59 /
  Medium / Piercing. Recurve Bow: 15-28 / 2.4 / 1.20 / 0.40 / Low / Piercing. Shortbow: 15-28 / 2.0 /
  1.00 / 0.59 / Medium / Piercing. Spear: 14-27 / 1.5 / 1.00 / 0.60 / Medium / Piercing. Staff: 11-22
  / 1.75 / 1.20 / 0.56 / Medium / "by attribute" / "+5...10 energy, 10...20% HSR, Extremely low
  critical hit rate". Wand: 11-22 / 1.75 / 1.20 / 0.56 / Medium / "by attribute" / "Extremely low
  critical hit rate". "Projectile weapons inflict more damage when fired at lower foes and less damage
  when fired at higher foes." "Range is approximate".
- "Staves and wands have an extremely low base critical hit rate; their damage scales with attacker
  level, not weapon attribute."

**Customization (`Customized.html`):** "When a weapon is customized for a character, it deals 20% more
base damage." "Weapons that have been customized for a character can be used by any hero bound to
that character; that hero gains the 20% damage bonus." "Off-hand items (shields and focus items)
cannot be customized by weaponsmiths."

**Interactions:** `Caster_weapon.html`: "Meeting a wand's requirement is only necessary for weapon
damage, but meeting a focus item's requirement is necessary to receive the full energy bonus."
"Meeting a staff's attribute requirement is only necessary for weapon damage." "Meeting a martial
weapon's attribute requirement is only necessary for weapon damage, but meeting a shield's requirement
is necessary to receive the full armor rating bonus." "Spellcasters wielding a martial weapon have the
benefit (or drawback) of causing the AI of foes and allies to not activate certain skills that target
them (e.g. Weapon spells, Backfire, etc.)."

**Where the wiki is unsure:** the DPS table marks "Scythe [verification requested]".
`Martial_weapon.html` is flagged incomplete.

---------------------------------------------------------------------------------------------------

## 38. Requirement (attribute requirement of an item)

**Pages:** `Requirement.html`, `Attribute.html`, `Shield.html`, `Focus_item.html`.

**What it is:** "Most items that can be equipped have a specific attribute requirement to fully
utilize that item. This includes weapons, shields, and focus items."

**What kind of thing:** a rule that gates an item's base value on a rank the body holds.

**What it reads:** the wielder's current rank in the item's attribute (including temporary
reductions).

**What it changes when not met:** "Base weapon damage is reduced by approximately two-thirds." "Shield
base armor rating is reduced to 8 if the shield was either: any randomly generated drop (8-16 base
armor), or if it is a 16 armor shield that is not randomly generated. You will gain only 5 armor if
that shield was not a randomly generated drop and was below 16 base armor rating." "The base energy
from a focus item is reduced to +6 if the focus item was a randomly generated drop with +7 to +12 base
energy. You will gain only +3 energy if that focus item was not a randomly generated drop".

**What is not affected:** "bonuses from upgrade components and inherent modifiers are not affected by
requirements". Exception: "The bonus provided by the 'Aptitude not Attitude', 'Forget Me Not', and
'Master of My Domain' inscriptions are affected by the requirement of the weapon it is on."

**Requirements table (requirement 0..9):** Wand 7-11, 7-11, 8-13, 9-14, 10-16, 10-18, 11-19, 11-20,
11-21, 11-22. Staff 7-11, 7-11, 8-13, 9-14, 9-16, 10-18, 10-19, 11-20, 11-21, 11-22. Spear 8-12, 8-13,
10-15, 11-17, 11-19, 12-21, 13-23, 13-25, 14-26, 14-27. Sword 8-10, 8-11, 9-12, 11-14, 12-16, 13-18,
14-19, 14-20, 15-22, 15-22. Axe 6-12, 6-12, 6-14, 6-17, 6-19, 6-22, 6-24, 6-25, 6-27, 6-28. Hammer
11-15, 11-16, 12-19, 14-22, 15-24, 16-28, 17-30, 18-32, 18-34, 19-35. Bow 9-13, 9-14, 10-16, 11-18,
12-20, 13-22, 14-24, 14-25, 14-27, 15-28. Daggers 4-8, 4-8, 5-9, 5-11, 6-12, 6-13, 7-14, 7-15, 7-16,
7-17. Scythe 8-17, 8-17, 9-21, 10-24, 10-27, 10-32, 10-35, 9-37, 9-40, 9-41. Shield 8, 9, 10, 11, 12,
13, 14, 15, 16, 16. Focus 6, 6, 7, 8, 9, 10, 11, 11, 12, 12.

**Triggers:** "Weakness, Atrophy and Wail of Doom have the ability to lower the target's attributes
and if this causes an item's requirement to no longer be met, the item will behave as such until the
condition or hex expires."

**Limits:** "PvP Equipment always comes with an attribute requirement of 9."

**Where the wiki is unsure:** "approximately two-thirds"; `Attribute.html`: "the exact penalty rules
are unconfirmed".

---------------------------------------------------------------------------------------------------

## 39. Shield and focus item (off-hand values)

**Pages:** `Shield.html`, `Focus_item.html`, `Requirement.html`, `Armor_calculation.html`.

**Shield - what it is:** "A shield is an off-hand weapon that provides a bonus to a character's
overall armor rating (AR)."

- "The maximum AR for a shield without any attribute requirement is 8; it can be as high as 16 with an
  appropriate rank in Strength, Tactics, Leadership, Command, Motivation or Fast Casting (in case of
  the Anniversary Shield 'Curtain')."
- "The maximum AR of shields will always be eight more than the attribute requirement, up to a maximum
  of 16. For example, the maximum AR for requirement 5 shields is 13."
- Requirement not met: "As a general rule, shields grant up to +8 AR for characters that do not meet
  the minimum requirements (shields without a requirement will always grant their stated AR)." Table:
  +8 for drops with shield AR up to 16 ("For example an Elementalist using an AR 16 Strength shield,
  whether requirement 8 or higher."); +8 for non-random shields of AR 16 ("Reward shields; from
  weaponsmith or collectors. Unique shields."); +5 for non-random shields of AR up to 15; +6 for
  Longtooth's Shield (AR 12): "The only shield with a requirement that grants +6 AR if its requirement
  is not met."
- "Shield mods always take effect, whether or not the wielder meets the shield's requirement."
- Base shield armor is Core armor; shield suffix and inherent armor mods are Bonus armor (entry 28c).
- "Burning Shield, Shield Bash, and Shield Stance are skills that require a shield to be equipped."
- "Bug. PvP Strength Shields offer +9 AR to characters that do not meet the requirements."
- "It is not possible for shields found as drops to grant '+X energy'."
- `Creature.html`: "Warriors and Paragons may or may not have shields when wielding a one-handed
  weapon."

**Focus item - what it is:** "A focus item is an off-hand weapon that grants an energy bonus to the
character wielding it." "Linked attributes: Any Monk, Necromancer, Mesmer, Elementalist, or Ritualist
attribute. Maximum energy: 12".

- "Focus items only provide the full amount of energy to characters meeting the item's attribute
  requirement. If that prerequisite is not met, then the amount of energy provided depends on the
  source of the item": +6 for "Any random drop that provides at least 6 energy", "Unique items from
  quest rewards", "Reward items from the Bonus Mission Pack", "Nightfall and Eye of the North: unique
  items with maximum stats and those from collectors and weaponsmiths"; +3 for "PvP reward items",
  "Non-green focus items from quest rewards", "Unique items from end-game rewards", "Prophecies and
  Factions: uniques and those from collectors and weaponsmiths", "Nightfall and Eye of the North:
  non-max unique items".
- `Caster_weapon.html`: "A focus item inscribed with 'Ignorance is Bliss' that you do not meet the
  attribute requirement for can lower your base energy by another 2 points."

**Where the wiki is unsure:** the shield rules are called "complicated"; `Requirement.html` and
`Shield.html` state the unmet-requirement shield rule in slightly different words (both quoted, here
and in entry 38).

---------------------------------------------------------------------------------------------------

## 40. Vampiric and Zealous weapon modifiers (equipment that changes regeneration)

**Pages:** `Vampiric.html`, `Zealous.html`, `Weapon_bonus.html`, `Health_degeneration.html`.

**Vampiric:** "Vampiric is a weapon modifier that grants the wielder 1 to 5 Life Draining on every
hit. The drawback is that the wielder suffers 1 pip of health degeneration." "Axes, daggers, spears,
and swords: Life Draining 1...3, Health regeneration -1". "Bows, hammers, and scythes: Life Draining
1...5, Health regeneration -1".

- "The health drained by a Vampiric weapon is added to your other damage ... However, for the purposes
  of triggering other skills, life drain is not considered the same as damage." "Life Draining from a
  Vampiric weapon is the only non-skill source that is displayed in the damage monitor; however, for
  the purposes of game mechanics, it is not considered damage."
- "Vampiric mods cause the wielder to lose 2 health every second".
- Prevents natural regeneration unless offset (entry 4).
- "double strikes (including those from dual attacks) allow you to steal 6 health from your foe in a
  single attack."
- "The Dark Aura, from a statue of Grenth, gives a bonus of 3 life stealing per hit, without the -1
  health degeneration."
- "Bug. Since the Vampiric bonus is applied on hit, if you swap to a Vampiric weapon from a
  bonus-on-attack ranged weapon (e.g. Fiery) while a projectile is in flight, you can get both
  bonuses."
- `Weapon_bonus.html` also lists an inherent "Damage +10...15%, Health regeneration -1 (AKA Vampiric
  strength)".

**Zealous:** "Zealous is a weapon mod that generates 1 energy every time you hit with an attack. It
has the drawback of taking a permanent -1 energy regeneration." "Energy gain on hit: 1, Energy
regeneration -1".

- "The break even point is hitting once every three seconds; this generates 1 pip, the amount lost by
  equipping a zealous weapon."
- "Skills that result in multiple hits from a single attack (such as Barrage or Triple Chop)
  dramatically increase the benefits of this mod."
- Same swap-in-flight bug as Vampiric.
- `Weapon_bonus.html` also lists an inherent "Damage +10...15%, Energy regeneration -1 (AKA Zealous
  strength)".

**What kind of thing:** an effect on a body from wielded equipment, with a trigger "on hit".

**How it stacks:** `Health_degeneration.html`: "Weapons with a Vampiric or Vampiric strength modifier
cause 1 pip of degeneration each."

Other fields: the pages do not say.

---------------------------------------------------------------------------------------------------

## 41. Upgrade components, inherent modifiers and weapon bonuses

**Pages:** `Upgrade_component.html`, `Inherent_modifier.html`, `Weapon_bonus.html`.

**What it is:** "Upgrade components are items that are used to upgrade existing armor or weapons."
"An inherent modifier is an item upgrade that cannot be changed or salvaged; they are part of the
weapon itself."

**What kind of thing:** other - the slots through which equipment changes a body's values.

**Slots:** armor: prefix = Insignia, suffix = Rune. Axe: Haft / Grip. Hammer: Haft / Grip. Sword: Hilt
/ Pommel. Daggers: Tang / Handle. Scythe: Snathe / Grip. Bow: String / Grip. Spear: Spearhead / Grip.
Staff: Head / Wrapping. Wand: - / Wrapping. Shield: - / Handle. Focus item: - / Core. Inscriptions by
item class. Slot counts (`Inherent_modifier.html`): Prophecies / Factions weapon: inherent 1,
inscription 0, suffix 1; Prophecies / Factions off-hand: 2, 0, 0; Nightfall / Eye of the North weapon:
0, 1, 1; Nightfall / Eye of the North off-hand: 0, 1, 1.

**What the bonuses change (from `Weapon_bonus.html`, values as printed):**

- Damage: "Damage +10...15% (while Health is above 50%)"; "(while Enchanted)"; "(while in a Stance)";
  "Damage +14...15%, Armor -10 (while attacking)"; "Damage +14...15%, Energy -5"; "Damage +10...15%
  (vs. Hexed foes)"; "Damage +10...20% (while Health is below 50%)"; "Damage +10...20% (while Hexed)";
  "of <affiliation or creature type>slaying: Damage +10-20% (vs. <affiliation or creature type>)".
- Energy: "Energy +5"; "Energy +10...15, Energy regeneration -1"; "Energy +4...5 (while Health is
  above 50%)"; "Energy +4...5 (while Enchanted)"; "Energy +5...7 (while Health is below 50%)"; "Energy
  +5...7 (while Hexed)"; prefix Insightful "Energy +1-5".
- Health: prefix Hale "Health +10-30"; suffix of Fortitude "Health +10-30"; of Devotion "Health +30-45
  (while Enchanted)"; of Endurance "Health +30-45 (while in a Stance)"; of Valor "Health +45-60 (while
  Hexed)"; inscription "Life is Pain": "Armor +4...5, Health -20".
- Armor: prefix Defensive "Armor +4-5"; suffix of Defense "Armor +4-5"; of Shelter "Armor +4-7 (vs.
  physical damage)"; of Warding "Armor +4-7 (vs. elemental damage)"; inscriptions "Armor +4...5 (while
  Enchanted)", "Armor +4...5, Energy -5", "Armor +4...5 (vs. Elemental damage)", "(vs. Physical
  damage)", "(while attacking)", "Armor +5 (while casting)", "Armor +5...10 (while Health is below
  50%)", "Armor +4...5 (while Health is above 50%)", "Armor +5...10 (while hexed)", "Armor +5...10
  (vs. Blunt / Cold / Earth / Lightning / Fire / Piercing / Slashing damage)", inherent only "Armor
  +5...10 (vs. <affiliation or creature type>)".
- Damage taken: "Received physical damage -5 (Chance: 11...20%)"; "-1...2 (while Enchanted)"; "-1...3
  (while Hexed)"; "-1...2 (while in a Stance)".
- Casting and recharge: "Halves casting time of spells (Chance: 5...10%)"; "Halves skill recharge of
  spells (Chance: 5...10%)"; "Halves casting time of spells of item's attribute (Chance: 10...20%)";
  "Halves skill recharge of spells (Chance: 7...10%)"; "Halves skill recharge of spells of item's
  attribute (Chance: 15...20%)"; prefix Adept, Swift; suffix of Swiftness, of Aptitude, of Quickening,
  of Memory. `Effect_stacking.html`: "Weapon upgrades that affect casting and recharge times stack,
  but are capped".
- Attributes: "Item's attribute +1 (Chance: 11...20%)"; "of <Attribute>: Attribute +1 (10-20% chance
  while using skills)"; "of Mastery: Item's attribute +1 (10-20% chance while using skills)"; "of the
  (Profession): Attribute 4-5 (non-stacking, PvE only)".
- Conditions the wielder inflicts: Barbed, Crippling, Cruel, Heavy, Poisonous, Silencing "Lengthens
  <condition> duration on foes by 33%".
- Conditions the wielder suffers: inscriptions "Reduces <Bleeding / Blind / Crippled / Deep Wound /
  Disease / Poison / Dazed / Weakness> duration on you by 20% (Stacking)".
- Damage type: Ebon (Earth), Fiery (Fire), Icy (Cold), Shocking (Lightning).
- Other: Furious "Double Adrenaline on hit (Chance: 2-10%)"; Sundering "Armor penetration +20%
  (Chance: 10-20%)"; Vampiric; Zealous; of Enchanting "Enchantments last 10-20% longer".

**How it stacks:** "Health and energy bonuses on weapons stack" (`Effect_stacking.html`).
Inscription armor is Core, inherent armor is Bonus (entry 28c).

**Limits:** "Green weapons from any campaign cannot be upgraded with mods at all (exception: Keiran's
Bow)." "Noninscribable Wands, Foci and Shields from the Prophecies and Factions campaigns cannot be
upgraded with any kinds of mods at all."

**Exceptions and anomalies:** "Anomaly. An extremely small number of weapons in circulation carry an
inherent mod and an inscription slot."

**Where the wiki is unsure:** nothing marked.

---------------------------------------------------------------------------------------------------

## 42. Weapon swapping (changing the equipped set changes the body's values at once)

**Pages:** `Weapon_swapping.html`, `Caster_weapon.html`, `Exhaustion.html`.

**What it is:** "To weapon swap refers broadly to the action of changing your current weapon set,
usually by pressing F1 to F4."

**What kind of thing:** something that happens (an action).

**What it changes:** maximum energy and with it current energy ("Swapping up or swapping down to hide
energy ... Energy that is hidden in this way cannot be destroyed by foes"); maximum health and with it
current health; armor; regeneration drawbacks; enchantment duration at cast time ("switch to the
Enchanting weapon when it is time to cast a long lasting enchantment"); casting and recharge chances.

**Rule about timing:** "Weapon swaps are queued, like any other action; if you want the swap to take
place sooner, press <escape> to clear the queue."

**Interactions:** "The player may now choose to switch to a weapon with Vampiric modifier, in order to
die on purpose before shrine resurrection." Overcast: "after a weapon swap, your available energy can
change" (`Exhaustion.html`). `Caster_weapon.html` figures: "The highest energy combination is +42 in
PvP and +57 in PvE."; "The lowest energy combination is -7"; defensive set "an unconditional +13 armor
rating (+21 if requirement of the shield is met) and +30 health"; "two of Fortitude upgrades for an
unconditional +60 health bonus".

**Limits:** "Players can carry up to 4 different weapon sets" (`Martial_weapon.html`). Armor pieces
cannot be swapped in a PvP match (entry 28a).

Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## 43. Creature (how a non-player body gets its values)

**Pages:** `Creature.html`, `Level.html`, `Creature_trait.html`, `Armor_rating.html`.

**What it is:** "A creature is one of the basic entities in the game world of Guild Wars. It is used
to represent almost all living and animated beings, and even a few inanimate things, such as Xunlai
Chests. Although player characters are creatures, this article focuses on non-player characters."

**What kind of thing:** other - the body itself; the page says which values it has and how they are
set.

**What it reads:** level; profession; per-creature tweaks; hard mode.

**What it changes (the values a creature holds):** "Each creature has a list of traits that can be
tweaked, such as health, armor rating, attributes, being passive, fleshy, summoned, and being a
boss."

- Armor: "Creatures other than player characters have their basic armor rating decided by their level
  and profession. ... The basic formula is: 3 * creature level + armor bonus". Armor bonus by
  profession: Warrior 20, Ranger 10, Monk 0, Necromancer 0, Mesmer 0, Elementalist 0, Assassin 10,
  Ritualist 0, Paragon 20, Dervish 10. "Most warrior creatures have an additional 20 armor against
  physical damage and most ranger creatures have an additional 30 against elemental damage. For
  example, a level 24 Margonite Bowmaster would have 82 base armor rating (72 from being level 24 and
  10 from being a ranger) and 112 armor against elemental damage." (`Level.html` lists "NPC base
  armor" as 3 per level: 0 at level 0, 60 at level 20, 126 at level 42.)
- Health: "Most creature's maximum health follows the simple formula level*20+80. In Hard mode, foes
  have an extra 20 health for each level above 20. Enemy Dervishes in PvE do not have an additional 25
  health."
- Energy: by profession - Warrior 20, Ranger 30, Monk 40, Necromancer 40, Mesmer 40, Elementalist 40,
  Assassin 30, Ritualist 40, Paragon 30, Dervish 30. "Monsters also generally have one additional pip
  of energy regeneration."
- Damage-type armor: "Creatures may have altered armor against damage types. Examples: Many plant
  creatures are vulnerable to fire damage and slashing damage. Most Skeletons have -20 armor against
  blunt damage and +20 armor against piercing damage. Many ghosts have increased armor against physical
  damage. Many fire elementals are strong against fire damage and weak against cold damage."
- Passive skills: "Some creatures have skills which give them extra abilities, such as Stun Immunity,
  which prevents knockdown." "Most bosses have Natural Resistance."
- Health regeneration: per case (entry 4).

**Classification (three overlapping systems):** "Creature type is a classification that corresponds
to the physical and biological form of creatures." "Affiliation is general term for an organized group
with something in common that fights together for a cause." "Species is the lore classification of
creatures."

**Interactions:**

- Traits are per creature, not per class: "although these traits may be strongly associated with a
  particular type or affiliation, they are not rigidly tied to creature classification. One example is
  the trait of taking double damage from holy damage. Despite being widely prevalent among the undead,
  Undead Sensitivity to Light is determined independently for each creature. Contrary to the
  implications of in-game descriptions it may not strictly match any other identifier for the undead
  including general lore, the deathbane mod, or the Undead Hunt bounty."
- Parties: "All creatures in explorable areas are also grouped into parties. Although most creatures
  hostile to player characters work together, there are some groups that are hostile to each other."
- Shields: "Warriors and Paragons may or may not have shields when wielding a one-handed weapon."
- Hard mode armor rule (entry 45).
- Death Penalty and Morale Boost do not apply to PvE enemies, minions, spirits or pets "(with some
  exceptions)" (entries 31, 32).
- Dropped "armor" salvage items do not benefit the creature (entry 28a).

**Exceptions and anomalies:** "This may be tweaked in one way or another, such as Wurms having very
high armor, or changed versus certain types of damage, such as lower armor against fire damage."
Level-linked values do not hold for "spirits, bosses, and boss-like foes" (`Level.html`).

**Where the wiki is unsure:** "There is no classification system officially given as canon that
completely covers all creatures." "Most", "usually", "generally" qualify every formula on the page.
`Creature_trait.html` has one sentence only: "These are some special creature traits that lie outside
of the major classification systems of creature type and affiliation."

---------------------------------------------------------------------------------------------------

## 44. Boss, boss-like foe, and Natural Resistance

**Pages:** `Boss.html`, `Boss-like_foe.html`, `Natural_Resistance.html`.

**What it is:** "A boss is a creature trait of an NPC."

**What kind of thing:** a trait a body holds that changes several of its values.

**What it changes:**

- "Bosses have innate +3 health regeneration."
- "In Prophecies and Eye of the North, most bosses have Natural Resistance."
- "In Factions, Nightfall, and Eye of the North, bosses deal double damage and have halved skill
  activation and recharge time."
- "Bosses are typically stronger than average monsters, either due to their usually higher level and
  some special traits".

**What it triggers (on the boss's death):** "Killing a boss yields twice the experience compared to
non-bosses of the same level." "The party receives a +2% Morale Boost and all skills are instantly
recharged." "Once killed, the corpse of a boss becomes a valid target for Signet of Capture". "Boss
corpses persist indefinitely".

**Natural Resistance:** "This skill halves the duration of conditions and hexes applied to the
creature which uses it." "This skill is an always active, unseen buff; it cannot be prevented or
disabled." "Wastrel's Worry will deal damage after only 1 second due to rounding". "Fragility triggers
more frequently." Holders: "Almost all Prophecies and Eye of the North bosses. Some bosses and
boss-like foes outside of Prophecies. Ether Seals and most Wurms. Many creatures representing human
souls ... Some creatures carry this skill in hard mode, but not in normal mode." A related monster
skill "Strong Natural Resistance" is named and was not read.

**Boss-like foe:** "possess some of the attributes of a boss, including double inflicted damage in
Nightfall and Eye of the North. However, they are not true bosses. They do not have innate health
regeneration. You cannot use a Signet of Capture to obtain skills from them. They do not have a
glowing aura."

**Interactions:** "Technobabble is a skill behaving differently depending on whether the target is a
boss or not." "Typically, hard mode bosses use the same builds as their normal mode counterparts."
Boss allies exist: "When they die, the party receives a standard morale boost and you can capture
their skills." Hard mode: "Non-boss foes get an elite skill" (entry 45).

**Where the wiki is unsure:** the Natural Resistance holder list is flagged "Warning: This key section
of the article is incomplete." and includes "possibly Leah Stone".

---------------------------------------------------------------------------------------------------

## 45. Hard mode (what it changes about a creature's values)

**Pages:** `Hard_mode.html`, `Normal_mode.html`, `Creature.html`, `Level.html`, `Health.html`,
`Movement_speed.html`.

**What it is:** "Hard mode is a more challenging version of Guild Wars".

**What kind of thing:** other - a mode of the instance that rewrites foes' values.

**What it changes ("Foes in hard mode are stronger than their normal mode counterparts"):**

- "Are at higher levels. Every level gained translates to 20 more health and roughly 5% more skill
  damage (see damage calculation)."
- "They do not gain an armor rating bonus for their increased level: Foes that are below level 20 in
  normal mode will have a base armor of 60 in hard mode. Foes that are above level 20 in normal mode
  will have the same armor in both modes." (`Creature.html`: "foes that are below level 20 in Normal
  mode generally have the armor that they would have if they were level 20.")
- "Have 20 more maximum health for every level above 20, in addition to the health bonus mentioned
  above." (`Level.html` column "NPC Hard mode bonus health": +20 at level 21 up to +440 at level 42.)
- "Have higher attributes."
- "Move about 33% faster."
- "Have about 25% attack speed boost, resulting in 33% more hits in the same time frame."
- "Have halved activation times for skills that normally take more than 2 seconds to activate."
- "Non-boss foes get an elite skill and may have additional non-elite skills."
- "In The Underworld and The Fissure of Woe, foes can have greater innate health regeneration at the
  expense of lowered health."
- Spirits (`Spirit.html`): "hostile spirits in Hard mode have 41 energy"; "In Hard mode, hostile
  spirits have 100 armor".

**Level mapping ("NPC levels in hard mode generally conform to the pattern below; however, there are a
number of exceptions. Charmable animal levels are not affected by hard mode."), as the scrape's text
gives it:** Allies: normal 0...20 becomes 20; 20...30 no change. Non-boss foes: normal 0 becomes 20;
0...4 becomes 22; 3...9 becomes 23; 10...14 becomes 24; 15...19 becomes 25; 20...24 becomes 26; 26
becomes 29; 26...28 becomes 30; 29...30 becomes 32; 31 becomes 33; 34 becomes 36...40. Bosses: normal
5...8 becomes 26; 9...15 becomes 27; 14...18 becomes 28; 19...22 becomes 29; 24...28 becomes 30; 30
becomes 32; 34 becomes 36; 38 becomes 40. (Ranges overlap as printed.)

**What it changes for players:** "Party members are automatically granted a buff that boosts earned
experience by 50%." "Resurrection Shrines will not work if every party member has 60% Death Penalty; a
wipe will return your party to the last town or outpost." Dwarven Raider morale: "7% in normal mode or
5% in hard mode".

**Behaviour changes listed (not values):** "Respond more quickly to area damage over time. Are more
likely to fight for longer periods of time. Are less likely to ball around a single target if more
targets are available. Are more likely to kite for long periods of time. Will not activate skills that
increase attack speed with no other benefit."

**Limits:** "Any level 20 character on that account can choose" it.

**Where the wiki is unsure:** "roughly 5%", "about 33%", "about 25%", "generally conform"; movement is
"33-50% faster" on `Movement_speed.html`. History: "Hard mode foes' armor rating was reduced and their
maximum health was raised in the January 5, 2012 update."

---------------------------------------------------------------------------------------------------

## 46. Other kinds of body: spirits, minions, animal companions, henchmen, heroes (partial read)

**Pages:** `Spirit.html`, `Minion.html`, `Animal_companion.html`, `Henchman.html`, `Hero.html`. Only
the lines of these pages that mention armor, health, energy, level, regeneration, degeneration, attack
speed or movement were read (by search), not the whole pages. Everything below is quoted from those
lines.

- Spirits: "All spirits created by rituals have 31 energy (hostile spirits in Hard mode have 41
  energy), independent of level and Spawning Power rank, and have four pips of energy regeneration.
  However, none of their attacks actually use energy." "In Normal mode, spirits have approximately
  level*20 health and approximately 2 + level*6 armor rating. In Hard mode, hostile spirits have 100
  armor, and the armor of friendly spirits is unknown." "Attacks deal armor-ignoring damage." Spirits
  are hit by "Critical hits, since spirits tend to be lower level than their foes." Attack interval 2
  seconds (`Attack_speed.html`, "Attack spirit").
- Minions: "They have an armor rating of 3.75 x level + 5, which would give them an armor rating of 80
  at level 20. Bone Fiends are an exception to this, which instead have an armor of 2.84 x level +
  3.1, which would give them an armor rating of 60 at level 20". "They suffer increasing health
  degeneration that mimics decomposition, starting at 1 pip at creation and increasing by 1 pip every
  20 seconds. Although this is capped to 10 pips, their inherent degeneration appears to be able to
  increase indefinitely (nullifying attempts to use health regeneration after time). For example, at
  level 18, minions will live for 1 minute 24 seconds before dying due to decomposition." "The
  minion's auto-attack damage is based on some kind of attribute that is based on level." "Minions
  have energy, even though they don't use it." "They can gain experience and level up." "Anomaly. A
  minion will regain full health and stop degenerating health for a couple of seconds if it is forced
  masterless. This may be a visual bug". Attack interval: melee minion 3.1 seconds, Bone Fiend 1.86
  (`Attack_speed.html`). Number allowed: "You can control two minions plus one additional minion for
  every two ranks of Death Ma[gic]" (line cut in the read).
- Animal companions: "In PvE they take 33% less damage and deal 33% more damage compared to a regular
  ally." "Like all creatures, pets gain experience, to a maximum level of 20." "All pets move 25%
  faster than regular NPCs, except the Moss Spider, Racing Beetle and Tiger. The Racing Beetle
  compensates by having a higher attack speed. This bonus is not counted against their max movement or
  attack speed." "The pet's evolution and level, as well as the owner's rank in the ranger attribute
  Beast Mastery, determine base damage and health." Critical chance: "the owner's Beast Mastery rank
  is the only factor" (`Critical_hit.html`). "Like all creatures in the game, animal companions die
  when they reach 0 health."
- Henchmen: "The level of a 'henchie' depends on your current location." "Henchmen move at 104% the
  speed of player characters and heroes."
- Heroes: "Hero armor does not need to be crafted or replaced. It is set at an armor rating suitable
  for the hero's level and automatically increases in armor rating with the hero level." "Heroes gain
  attribute points at the same rate as a player character, except they receive 15 additional points at
  level 10 and at level 15." "A hero can level up."
- Spawning Power raises the health of created creatures by 4% per rank (entry 25).

**Where the wiki is unsure:** "the armor of friendly spirits is unknown"; "approximately" for spirit
health and armor; "appears to be able to increase indefinitely"; "some kind of attribute"; "This may
be a visual bug"; "Like all creatures, their experience gain scales with their level. [verification
requested]" (`Animal_companion.html`).

---------------------------------------------------------------------------------------------------

## 47. Journey to the North (an effect that overrides a body's level-linked values)

**Pages:** `Journey_to_the_North.html`, `Attribute.html`.

**What it is:** "While in Eye of the North, you'll be treated as a level 20 character; however, you
will be unable to modify your attribute levels." Effect type: environment effect.

**What kind of thing:** an effect on a body.

**What it reads:** the character's level (applies below 20); the wielded weapon's attribute; the
primary attribute; the off-hand's attribute; skills on the bar.

**What it changes:** "This buff grants characters a base health of 480 and bonuses to their
attributes, and replaces their current armor rating with the max armor rating for that profession
until they reach level 20." "This buff sets one attribute to rank 12 and three additional attributes
to rank 9. The effect overrides the character's current ranks in all attributes and places 12 ranks in
the attribute of the weapon the character is wielding, 9 ranks in that character's primary attribute,
9 ranks based on the attribute of the focus or shield the character had equipped (if applicable), and
9 ranks based on the skills on the character's skill bar until the character has three attributes with
9 ranks in them." "If the attribute of the weapon the character is wielding isn't available to that
character, no attribute will be set to 12 and instead you will get four attributes with 9 ranks in
each."

**How long it lasts and how it ends:** "Upon reaching level 20, this buff goes away the next time that
character enters a new zone."

**Interactions:** "Runes on your armor which boost attributes have no effect, including any potential
penalty such as the -75 health for a superior rune." "Skills which boost your attributes such as Glyph
of Elemental Power or Awaken the Blood have no effect on your attributes while under the effects of
this buff." "Heroes are not affected by this buff." "Weakness does not reduce your attributes when you
are buffed by this."

**Exceptions:** "Despite the description saying you will be treated as a level 20 character: You
still gain experience as if you were your actual, lower level. Summoning Stones use your actual
level."

**Where the wiki is unsure:** nothing marked.

---------------------------------------------------------------------------------------------------

## 48. Death (what it does to the values a body holds)

**Pages:** `Death.html`, `Adrenaline.html`, `Exhaustion.html`.

**What it is:** "Death occurs whenever a creature's health drops to zero."

**What kind of thing:** something that happens; then a state of the body.

**What it changes:** "Death also causes the loss of all energy and adrenaline, removes most effects
and prevents energy regeneration." "In some modes of gameplay, whenever a character dies, they incur a
-15% Death Penalty which reduces their maximum health and energy." "A dead character is not a valid
target for any skills except for resurrection skills and skills which specifically state that they
target a corpse."

**What survives death:** "Upon death, all effects gained from skills or consumables are removed
except for certain consumable effects: Green, Blue, and Red Rock Candy Rush. Consumable set effects
(i.e. Armor of Salvation, Essence of Celerity, and Grail of Might). Lunar Fortune effects (i.e. Lucky
Aura, Lunar Blessing, and Spiritual Possession)." Overcast "persists even after death" and keeps
restoring at the same rate (entry 9). Morale Boost and Death Penalty persist until an outpost (entries
31, 32).

**How it ends:** resurrection. "resurrected characters will come back to life with full health and
energy" (shrine resurrection in an explorable area). "Being resurrected at a Resurrection Shrine
leaves a character untouchable for 5 seconds." "There is a short grace period from Death Penalty after
resurrection ... This period lasts 14 seconds in PvE and 5 seconds in PvP." "Upon leaving an
explorable area and entering a mission area or another explorable area via a portal or NPC ..., any
dead party members and animal companions will be alive again when the party appears in the new area."
Eternal Aura (seen on `Health.html`): "all party members in the area are resurrected with 40...50%
Health and 20...30% Energy."

**What it triggers:** "Upon death, characters will leave behind an exploitable corpse". "Dead
characters do not gain their share of party experience." Hexes removed when their caster dies (list
flagged incomplete): Insidious Parasite, Life Siphon, Life Transfer, Parasitic Bond, Spinal Shivers /
Shivers of Dread, Mind Wrack, Expose Defenses, Siphon Speed, Siphon Strength. Skills triggering on a
death are listed by category on the page (a non-spirit creature, an ally, an allied minion, a spirit,
a foe, the summoned creature the skill itself created).

**Instant death:** "A few effects can cause instant death, such as the expiration of Vengeance, or
being hit by an automatically lethal hazard in PvE, such as a boulder. Additionally, there are many
instant death effects which only affect minions, spirits, or summoned creatures in general".

**Where the wiki is unsure:** the list of hexes removed on the caster's death is flagged "Warning:
This key section of the article is incomplete."

---------------------------------------------------------------------------------------------------

## 49. Damage reduction a body holds from equipment (partial)

**Pages:** `Damage_reduction.html` (the page mostly lists skills; only the equipment and rule lines
are recorded here), `Rune_of_Absorption.html`, `Insignia.html`.

**What it is:** "Damage reduction or damage mitigation refers to any of three methods of reducing
incoming or outgoing damage. Subtractive (or Absorption) reduces or prevents damage by a fixed amount.
Percentage (or Fixed Fraction) reduces damage by a percentage of the total incoming damage. Threshold
(or Damage Cappers) prevents the damage from exceeding a percentage of a certain threshold, almost
always the target's health."

**From equipment ("reduce all incoming physical damage"):** "Runes of Absorption: -1 (minor), -2
(major), -3 (superior); these do not stack." Inscriptions for shields and focus items: "'Run for your
Life!': -1...2 while in a stance"; "'Sheltered by Faith!': -1...2 while under the effects of an
enchantment"; "'Nothing to Fear': -1...3 while Hexed"; "'Luck of the Draw': -5 (11...20% chance)".
"Knight's Insignia: -3 (local protection only, i.e. to the specific area protected by the armor to
which it is applied)". Percentage, from equipment: "Lieutenant's Insignia" (listed under "Other";
"damage dealt by you by 5%" in the insignia text).

**How it stacks:** "Percentage damage reduction ... stacks multiplicatively." Threshold: "prevent all
damage above a certain threshold (generally a percentage of the target's maximum health), while having
no effect on damage below that threshold."

**Interactions:** Weakness is listed under "Percentage attack damage reduction" (condition). Adrenaline
from damage "is counted before damage reduction" (entry 11).

**Where the wiki is unsure:** the page is flagged "Key elements of this terminology-related article
are incomplete."

---------------------------------------------------------------------------------------------------

## 50. The cap table (every per-body cap the wiki gathers in one place)

**Pages:** `Effect_stacking.html`.

"The game limits the maximum bonus or penalty that can be accrued from multiple sources; the effects
stack, but only to a specified amount. In most cases, this cap can be exceeded by a single source."

| Property | Positive | Negative | Notes (quoted) |
|---|---|---|---|
| Attack speed | +33% | -50% | "Effects that increase/decrease attack speed actually decrease/increase the time taken to attack, resulting in a significantly greater change than stated in skill descriptions." |
| Movement speed | +34% | -50% | |
| Chance to block or miss | 100% | (none) | "Stacks multiplicatively. There are effects that prevent blocking or missing, but none that reduce the chances to block or miss." |
| Healing | (none) | -40% | |
| Adrenaline gain | +100% | -50% | |
| Health or energy regeneration | +10 | -10 | "These caps also apply to single effects (not just multiple sources)." |
| Recharge time | (none) | -50% | "A single skill's effect can bypass this limit; item mods cannot stack beyond this limit." |
| Activation time | +150% | -25% | "Fast Casting does not count toward this cap." |
| Armor rating | +25 | 60 AR | "The positive cap is only applied to bonus armor. Core and special armor are uncapped. Negative bonus armor can only reduce your armor to 60, or to your core armor rating if that is below 60." |
| Attribute | 20 | 0 | "These caps also apply to single effects (not just multiple sources). 21 can be reached using weapons with a chance of boosting an attribute." |
| Damage multipliers | (empty) | (empty) | (the row has no values) |
| Projectile travel-speed | +100% | -50% | |
| Maximum health | (none) | 1 | "The minimum cap also apply to single effects (not just multiple sources)." |
| Condition duration | (none) | 0s | "The cap only applies to the remaining duration; conditions can be re-applied indefinitely (although there is some evidence that suggests this is capped at 12 hours, on a practical level, there is no maximum). A zero-second duration condition will trigger Fragility only once (not twice, as expectable if it was on application and on end)." |
| Combat experience | 350% | (none) | |

**Where the wiki is unsure:** "there is some evidence that suggests this is capped at 12 hours"; the
"Damage multipliers" row is empty.

===================================================================================================

# Cross-cutting rules

Each is quoted from the page named.

**How things combine**

- `Effect_stacking.html`: "Typically, effects stack by adding the totals from all sources, however
  some effects are capped, some sources have their contribution capped, and other effects might combine
  under a more complex formula."
- `Effect_stacking.html`: "Most skill effects do not stack - the most recent or the most powerful
  application takes precedence."
- `Effect_stacking.html`: "a character can only be affected by one stance, one preparation, one party
  bonus, one glyph, one weapon spell, and one form at a time. Activating a new one of the same type
  will override any existing ones." "Animal companions can only be under the effects of a single Pet
  Attack buff." "Characters can only hold one bundle at a time".
- `Effect_stacking.html`: "The beneficial effects of hex spells on different targets stack." "The
  beneficial effects of hex spells on the same target stack."
- `Effect_stacking.html`: "Random chances stack multiplicatively rather than additively. For example,
  a character enchanted with both Aegis and Guardian (each giving 50% block chance) will have a 75%
  chance to block rather than a 100% chance."
- `Effect_stacking.html`: "Percentage modifiers stacking multiplicatively tend to be the rule rather
  than the exception (for example: healing, adrenaline gain, recharge time, and damage multipliers
  also)."
- `Effect_stacking.html`: equipment "non-stacking" rule - "The strongest non-stacking bonus takes
  precedence over the others, but all the penalties are applied."
- `Critical_hit.html`: "Critical hit chance is additive between skills, but multiplicative between the
  effects of base crit rate, Critical Strikes rank, and the combined effect of skills."
- `Armor_penetration.html`: base penetration - highest only; bonus penetration - summed and added to
  the largest base.
- `Health_regeneration.html`: the regeneration cap "is applied after all calculations are made".

**What counts as what**

- `Health_regeneration.html`: "Health regeneration does not count as healing and degeneration does not
  count as damage".
- `Health_gain.html`: "Direct health gain is not healing."
- `Vampiric.html`: life drain "is not considered damage" for game mechanics.
- `Health_sacrifice.html`: "Sacrifice counts as health loss".
- `Exhaustion.html`: "Overcast is not a condition".
- `Armor_rating.html`: "All bonus damage from attack skills is armor-ignoring".
- `Weapon.html`: shields and focus items "are considered weapons", but "The official in-game
  terminology excludes offhand items when using the term 'weapon'".
- `Attribute.html`: which attributes are "elemental attributes".
- `Creature.html`: creature traits "are not rigidly tied to creature classification".
- `Deep_Wound.html`: a body at full reduced health "are still considered to be at full health".
- `Movement.html`: a moving foe counts as not using a skill and not attacking.

**Order in which things are resolved**

- `Armor_calculation.html`: Core armor, then Bonus armor (net, capped), then armor penetration
  (percentage), then Special armor.
- `Cracked_Armor.html`: "Cracked Armor takes effect before the armor cap."
- `Armor_calculation.html`, example 3: "Lightning Orb inflicts Cracked Armor before doing its damage".
- `Adrenaline.html`: adrenaline from damage "is counted before damage reduction"; a "lose all
  adrenaline" attack skill applies the loss "after any strike obtained from the attack".
- `Exhaustion.html`: overcast "is triggered at the start of activation".
- `Divine_Favor.html`: the bonus heal "takes place after the spell's triggered effect"; removal of
  Deep Wound or Weakness happens "before applying the Divine Favor heal".
- `Expertise.html`: "calculated after the effects of some or all other cost modification effects."
- `Vampiric.html` / `Zealous.html`: those bonuses are "applied on hit", while others (e.g. Fiery) are
  "bonus-on-attack" - the pages use this to explain the swap-in-flight bug.
- `Weapon_swapping.html`: "Weapon swaps are queued, like any other action".

**A change of a maximum moves the current value**

- `Health.html`: "Any effects that increase or decrease maximum health temporarily also have an effect
  on that character's current health." Floor: current health is never reduced below 1 this way.
- `Energy.html`: "Anything that changes maximum energy will also have an effect on current energy",
  and current energy may go negative.
- `Exhaustion.html`: Overcast is the stated exception for energy - it "has no effect on your available
  energy unless your post-overcast maximum energy is less than your current energy."
- `Deep_Wound.html`: its health loss is deferred until triggered by a health gain or loss.

**Rounding**

- `Adrenaline.html`: gain from damage "is rounded down".
- `Divine_Favor.html`: "Healing is rounded to the nearest whole number." (`Primary_attribute.html`
  says "rounded down".)
- `Fast_Casting.html`: casting times use "full precision ... rounding the results to the nearest
  millisecond"; "Recharge times are rounded half to even."
- `Spawning_Power.html`: "Weapon spell duration is rounded to the nearest second, duration values
  ending in .5 are rounded down."
- `Energy.html`: three different rounding rules for percentage energy effects (quoted in entry 6).
- `Rune.html`: condition-duration reductions "are each applied separately and each rounded
  separately" (1.6 rounds up to 2; 1.4 rounds down to 1).
- `Armor_calculation.html`: after penetration, "60.75, rounded to 61" and "98.25, rounded to 98".
- `Expertise.html` / `Mysticism.html`: cost tables (for example base 5 at 4% per rank: rank 3 gives 4,
  rank 8 gives 3, rank 13 gives 2, rank 18 gives 1); the page states no rounding rule in words.
- `Natural_Resistance.html`: a halved duration can become 1 second "due to rounding".

**Local versus global**

- `Armor_rating.html` / `Effect_stacking.html`: armor rating and damage reduction from a piece's base
  value and insignia apply only to hits on that piece; "bonuses from skills or weapons are global";
  Runes of Absorption apply "regardless of which piece of armor it hits"; health and energy bonuses on
  pieces add up across the body.

**Scope of an instance**

- Morale Boost and Death Penalty "remain until the party enters an outpost"; Overcast "can be removed
  entirely by zoning"; attribute blessings "last 20 minutes or until you zone"; attribute points can
  be re-assigned only "In an outpost or town".

**PvE and PvP differ in the values themselves**

- Fast Casting recharge reduction and Mysticism armor are PvE only; "of the (Profession)" weapon
  suffix is "PvE only"; Death Penalty rules, grace periods (14 s PvE, 5 s PvP) and pet Death Penalty
  differ; many skills have separate "(PvP)" numbers.

===================================================================================================

# Mechanics found but not read

Pages that exist in the scrape, are linked from the pages above, and were not read (or were read only
in the part stated):

- `Damage_calculation.html` - the exact damage formula, the level multiplier, weapon requirement
  penalties ("Damage calculation#Weapon requirements").
- `Order_of_damage_modifiers.html`.
- `Life_stealing.html`, `Lifesteal.html`, `Life_steal.html` - life stealing and "Life Draining".
- `Health_sacrifice.html` / `Sacrifice.html` - only the lead of `Health_sacrifice.html` was read.
- `Upkeep.html` - mechanics section read; skill lists not read.
- `Energy_management.html`, `Energy_denial.html`.
- `Casting_time.html`, `Activation_time.html`, `Recharge_time.html`, `Aftercast.html`,
  `Aftercast_delay.html`.
- `Knockdown.html`, `Block.html`.
- `Weakness.html`, `Deep_Wound.html`, `Cracked_Armor.html` - lead, mechanics and notes read; skill
  lists not read. The other conditions (Bleeding, Burning, Disease, Poison, Crippled, Dazed, Blind)
  were not read.
- `Damage_reduction.html` - read, but its skill lists are only summarised.
- `Damage_type.html`, `Damage_per_second.html`.
- `Spirit.html`, `Minion.html`, `Animal_companion.html`, `Pet.html`, `Henchman.html`, `Hero.html`,
  `Hero_armor.html` - only lines matching health, armor, energy, level, regeneration, speed were read
  (entry 46).
- `Creature_type.html`, `Species.html`, `Monster.html`, `NPC.html`, `Monster_skill.html`.
- `Monster_doesn't_get_death_penalty.html`.
- `Resurrection.html`.
- `Experience.html` - read to the end of its notes; `Skill_point.html` - lead only;
  `Attribute_quest.html` - not read.
- `Inscription.html`, `Weapon_upgrade.html`, `List_of_weapon_upgrades.html`, `Weapon_set.html`,
  `Perfect.html`, `Salvage.html`, `Consumable.html`.
- Individual weapon pages: `Bow.html`, `Staff.html`, `Wand.html`, `Off-hand.html`, `Offhand.html`,
  `Attack_rate.html`.
- Individual rune and insignia pages other than Vigor, Vitae, Attunement, Absorption, Survivor and
  Radiant (`Rune_of_Clarity.html` and the per-attribute `Rune_of_<Attribute>.html` pages).
- `Fortitude.html`, `Enchanting.html`, `Shelter.html` (upgrade or skill pages by those names).
- `Customized.html` - read; `Customize.html`, `Customization.html`, `Customise.html` not fetched
  separately.
- `Health_bar.html`, `Experience_bar.html`.
- `Degeneration.html` - fetched; same length as the `Regeneration.html` disambiguation, not read
  separately.
- `Double_strike.html` - read; `Dual_attack.html` not read.
- `Critical_Hit_Probability.html` - read (no numbers on it); "Strong Natural Resistance", "Stun
  Immunity", "Undead Sensitivity to Light" - named, not read.
- Named on `Spawning_Power.html` and not looked up: "Break points for weapon spell durations", "Spirit
  health and armor".
- `Snare.html` is the Ranger trap skill (read, not a mechanic of this group); the mechanic is
  `Snare_(tactic).html` (overview and counters read; its skill lists not read).

# Pages given in the task that do not exist in the scrape

- `Maximum_Health.html` - does not exist; `Maximum_health.html` exists and returns the `Health.html`
  text.
- `Speed.html`, `Run_speed.html` - do not exist; the page is `Movement_speed.html` (also
  `Speed_boost.html`). `Movement.html` exists and is a different page (controls and skills that read
  movement).
- `Increased_Attack_Speed.html` - does not exist; `IAS.html` exists and returns `Attack_speed.html`.
- `Death_penalty.html` - does not exist under that capitalisation; the page is `Death_Penalty.html`.
- Also looked for and not present: `Max_Health.html`, `Maximum_Energy.html`, `Maximum_energy.html`,
  `Armor_ignoring.html`, `Health_stealing.html`, `Energy_loss.html`, `Energy_drain.html`,
  `Downed.html`, `Movement_speed_boost.html`, `Weapon_mastery.html`, `Superior_rune.html`,
  `Creature_Health.html` / `Creature_health.html` (`Health.html` links "Creature Health"; the content
  is the "Health" section of `Creature.html`), `Level_20.html`.

All other pages named in the task exist and were read: Health, Health regeneration, Health
degeneration, Energy (with its regeneration and degeneration redirects), Exhaustion, Overcast,
Adrenaline, Attribute, Attribute point, Level, Armor, Armor rating, Armor penetration, Movement speed,
Attack speed, Morale boost, Death Penalty, Profession, Secondary profession, Primary attribute and the
ten primary attribute pages, Rune, Insignia, Weapon, Shield, Focus item, Inherent modifier, Upgrade
component, Creature, Hard mode. For pages that are mostly skill tables (the ten attribute pages,
Health regeneration, Health degeneration, Movement speed, Attack speed, Armor rating, Critical hit,
Exhaustion), the mechanics sections were read in full. The skill tables of the ten attribute pages and
the "On allies", "On self" and "On foes" skill tables of Movement speed and Attack speed were not read
row by row; the skill tables of the other pages were read for the wording of effects and are
summarised, not reproduced.
