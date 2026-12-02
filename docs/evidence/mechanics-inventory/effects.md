# Effects on a body - inventory from the Guild Wars Wiki scrape

Source: `github.com/frenkey-derp/scraped_wiki`, folder `pages/`. Every entry names the page file(s)
it was read from. Text in double quotes is the page's own wording. Where a field says "the page does
not say", the page was read and holds nothing on it. Nothing here comes from memory.

How the pages were read: the prose, characteristics, mechanics, notes, bug, anomaly and trivia
sections of every page named below were read in full. The long per-skill tables on those pages
(hundreds of skill rows) were not read row by row, except where an entry quotes rows from them.
The wiki writes fractions twice (for example "0.75" followed by the three-quarter sign); this file
writes the decimal once.

Order of this file:

1. General rules about effects (Effect, Effect stacking, Duration, Initial / End / Removal / Renewal
   effect, Cover, Deep removal, Effects monitor, Skill type)
2. Conditions (the kind, the ten conditions, Fleshy, immunities, removal, duration modifiers)
3. Hexes
4. Enchantments (plain, maintained, flash, Dervish, teardown, removal)
5. Effects a skill puts on its own user or on allies (Stance, Shout, Chant, Echo / Refrain / Finale,
   Weapon spell, Preparation, Glyph, Form, Signet, Pet attack buff, Party Bonus)
6. Effects tied to a place or a created object (Ward, Well, Trap, Spirit and the rituals, Item spell,
   Bundle)
7. Effects not from a skill bar (Environment effect, Flux, Blessing, Bounty, Bounty-like blessing,
   Title effect, Disguise, Consumable effect, monster passive skills, Celestial skill)
8. The values these effects move most often (Health degeneration, Health regeneration, Pip)
9. Cross-cutting rules
10. Mechanics found but not read
11. Pages given that do not exist under the given name

---

## 1. General rules about effects

### 1.1 Effect

- **Pages**: `Effect.html`
- **What it is**: "An effect is a visual representation of a skill's lasting results in the effects
  monitor. Most effects are applied by activating a skill, such as enchantments, hexes, shouts,
  stances and wards. Other effects are applied by different game mechanics, like environment effects,
  blessings, disguises, title effects and conditions."
- **What kind of thing**: an effect on a body (the general kind).
- **What it reads**: the page does not say.
- **What it changes**: the page does not say (each effect has its own).
- **How long it lasts and how it ends**: "There are several game mechanics that can cause effects to
  end:"
  - "The duration of the effect expires."
  - "A bundle created by an item spell is dropped."
  - "The effect is removed by a removal skill."
  - "The affected creature dies."
  - "The caster dies. This will only end maintained enchantments and some hexes that affect the
    caster (e.g. Life Transfer)."
  - "The same effect is renewed or reapplied, usually because a skill is activated again before the
    duration expires. Some effects renew themselves on specific conditions, like Lyssa's Aura."
  - "The effect has a specific condition that will cause it to end, e.g. Illusion of Weakness or Dark
    Escape."
- **How it stacks**: see 1.2. On this page: order of removal and order of calculation (below).
- **What triggers it, and what it triggers**: "Some effects cause further actions when they end, e.g.
  Patient Spirit. Unless specified in the skill description, these usually trigger on all ends except
  renewal; exceptions to this rule are noted on the respective skill pages."
- **Limits and caps**: the page does not say.
- **Interactions**:
  - Removal order: "When a skill removes one or multiple effects of a particular type, such as
    Enchantments, the most recently applied effect is always the first one to be removed, followed by
    the second most recently applied effect and so forth. This also applies to effects that remove all
    effects of a certain type." Example given: Meditation, Faithful Intervention, Eternal Aura, then
    Contemplation of Purity: it "will remove all enchantments instantly, but will first remove Eternal
    Aura, then Faithful Intervention and then finally Meditation in that order rather than removing
    all enchantments simultaniously. This will trigger Meditation's energy gain from losing an
    enchantment 2 times, even though Meditation also is removed at the same instant as the other 2
    enchantments."
  - Calculation order: "When the game calculates the final outcome of a series of effects, the effect
    that was first placed on the target in question is usually the first effect to be calculated,
    followed by the effect that was second to come in effect and so forth." Example given: a
    character with 100 health and 7 Protection Prayers under Protective Spirit and Shielding Hands:
    "If Protective Spirit was the first enchantment to be used, any damage that this player takes
    will first be reduced to 10 by Protective Spirit, and then reduced by 10 by Shielding Hands,
    guaranteeing that any damage taken by this player will be reduced to 0. If Shielding Hands was
    the first enchantmet to be cast however, the two enchantments do not stack, so any damage above
    10 dealt to this player will result in health loss."
- **Exceptions and anomalies**: "Not all skills follow this rule. For example, a player affected by
  both Protective Spirit and Frenzy will still never lose more than 10% of their maximum health, even
  if Protective Spririt was used before Frenzy". Notes: "All effects are internally implemented as
  skills, with the possible exception of the hard mode icon." and "Not all skills with lasting results
  have a corresponding effect, skills like Fire Storm are instead visualized in the game world."
- **Where the wiki is unsure**: the page carries the banner "Key elements of this terminology-related
  article are incomplete." The calculation-order rule is hedged with "usually".

### 1.2 Effect stacking

- **Pages**: `Effect_stacking.html`; `Stacking.html`, `Stack.html`, `Stackable.html` (all three are
  the same disambiguation page: Item stacking, Effect stacking, Event stack).
- **What it is**: "Effect stacking refers to the combined impact on a single effect from multiple
  sources, including equipment, skills, and environment. Typically, effects stack by adding the totals
  from all sources, however some effects are capped, some sources have their contribution capped, and
  other effects might combine under a more complex formula."
- **What kind of thing**: a rule (how several effects combine).
- **What it reads**: every source of the same property: equipment, skills, environment.
- **What it changes**: the final value of the property.
- **How long it lasts / how it ends**: not applicable.
- **How it stacks** (the rules themselves):
  - Equipment: "Most armor bonuses stack, but a few upgrades do not; these are labeled as
    'non-stacking'." "The strongest non-stacking bonus takes precedence over the others, but all the
    penalties are applied." Example: "an elementalist equipped with runes of Superior and Major Energy
    Storage will receive only +3 to their Energy Storage attribute (the maximum bonus), but will lose
    110 of their base health (the sum of the -35 and -75 health penalties)." "Headgear attribute
    bonuses always stack." "Armor rating and damage reduction bonuses from insignia on body armor do
    not stack; they are considered local upgrades and apply only to the part of the body protected by
    the piece of armor." "Health and energy bonuses on armor stack, except for Runes of Vigor (which
    are non-stacking)." "Runes and inscriptions that provide condition reduction stack with each
    other. Runes that provide the same condition reduction do not stack." "Health and energy bonuses
    on weapons stack". "Weapon upgrades that affect casting and recharge times stack, but are capped".
  - Skill effects: "Most skill effects do not stack - the most recent or the most powerful application
    takes precedence."
  - "Effects that stack": "The beneficial effects of hex spells on different targets stack. Life
    Siphon cast on two foes will provide twice as much health regeneration to the spellcaster compared
    to only one Life Siphon." "The beneficial effects of hex spells on the same target stack. Assassin's
    Promise provides each spellcaster the energy gain and skill recharge when the foe dies."
  - "Effects that do not stack": "Some skills will not stack with others of the same type: a character
    can only be affected by one stance, one preparation, one party bonus, one glyph, one weapon spell,
    and one form at a time. Activating a new one of the same type will override any existing ones."
    "Animal companions can only be under the effects of a single Pet Attack buff." "Characters can
    only hold one bundle at a time, so each new casting of an Item Spell causes the first urn to be
    dropped (triggering the when dropped effects)." "Armor rating bonuses from all skills are capped
    to a maximum of 25, however there are several bugs associated with this." "Each Binding Ritual
    will result in the death of any allied spirit of the same type. Similarly, Nature Rituals will
    kill existing allied and enemy spirits of the same type."
  - "Non-additive stacking": "Random chances stack multiplicatively rather than additively. For
    example, a character enchanted with both Aegis and Guardian (each giving 50% block chance) will
    have a 75% chance to block rather than a 100% chance." "Attack speed and movement speed stack
    multiplicatively. For example, a character affected by Flail and 'Fall Back!' will have 89.1%
    movement speed rather than 100%." "Percentage modifiers stacking multiplicatively tend to be the
    rule rather than the exception (for example: healing, adrenaline gain, recharge time, and damage
    multipliers also)."
- **Limits and caps** ("Effect caps" table; "The game limits the maximum bonus or penalty that can be
  accrued from multiple sources; the effects stack, but only to a specified amount. In most cases,
  this cap can be exceeded by a single source."):

  | Property | Positive | Negative | Page's note |
  |---|---|---|---|
  | Attack speed | +33% | -50% | "Effects that increase/decrease attack speed actually decrease/increase the time taken to attack, resulting in a significantly greater change than stated in skill descriptions." |
  | Movement speed | +34% | -50% | none |
  | Chance to block or miss | 100% | (blank) | "Stacks multiplicatively. There are effects that prevent blocking or missing, but none that reduce the chances to block or miss." |
  | Healing | (blank) | -40% | none |
  | Adrenaline gain | +100% | -50% | none |
  | Health or energy regeneration | +10 | -10 | "These caps also apply to single effects (not just multiple sources)." |
  | Recharge time | (blank) | -50% | "A single skill's effect can bypass this limit; item mods cannot stack beyond this limit." |
  | Activation time | +150% | -25% | "Fast Casting does not count toward this cap." |
  | Armor rating | +25 | 60 AR | "The positive cap is only applied to bonus armor. Core and special armor are uncapped. Negative bonus armor can only reduce your armor to 60, or to your core armor rating if that is below 60. See armor calculation for the full formulas." |
  | Attribute | 20 | 0 | "These caps also apply to single effects (not just multiple sources). 21 can be reached using weapons with a chance of boosting an attribute." |
  | Damage multipliers | (blank) | (blank) | none |
  | Projectile travel-speed | +100% | -50% | none |
  | Maximum health | (blank) | 1 | "The minimum cap also apply to single effects (not just multiple sources)." |
  | Condition duration | (blank) | 0s | "The cap only applies to the remaining duration; conditions can be re-applied indefinitely (although there is some evidence that suggests this is capped at 12 hours, on a practical level, there is no maximum). A zero-second duration condition will trigger Fragility only once (not twice, as expectable if it was on application and on end)." |
  | Combat experience | 350% | (blank) | none |

- **Interactions**: maintained enchantments and energy regeneration: "The maximum number of
  maintained enchantments is limited only by your energy regeneration; you can never have your net
  energy regeneration at less than -10 (any maintained enchantments in excess of that cap will be
  lost). For example, a Monk can maintain a maximum of 14 enchantments."
- **Exceptions and anomalies**: "Health and energy bonuses on weapons stack (although: see the bug
  notes below)" - the page as scraped has no such bug notes. Armor cap: "there are several bugs
  associated with this".
- **Where the wiki is unsure**: "there is some evidence that suggests this is capped at 12 hours";
  the Damage multipliers row is empty.

### 1.3 Duration

- **Pages**: `Duration.html`, `Enchanting.html`, `Unnatural_Resistance.html`, `Chaotic_Ward.html`,
  `Extend_Conditions.html`, `Enduring_Harmony.html`
- **What it is**: "Duration is the amount of time an effect lasts. Duration is always specified in
  skill descriptions and is measured in seconds. The amount can be fixed or vary with a skill's
  attribute; it can also be increased or decreased by other factors. Duration applies to effects such
  as conditions, enchantments, wards, hexes, and shouts."
- **What kind of thing**: a property of an effect (and of the skill that makes it).
- **What it reads**: the skill's attribute rank ("Variable durations are usually show in this form:
  0...12...15." - value at attribute 0, at 12, at 15); duration modifiers from skills, conditions and
  equipment.
- **What it changes**: how long the effect stays.
- **How it ends**: "In addition, some effects can be canceled or renewed by skills or changing
  circumstances. For example, some shouts are completely renewed when a chant or another shout is
  applied, while engaging a stance automatically ends any existing one."
- **How it stacks**: `Enchanting.html`: "When combined with other skills or effects that lengthen or
  shorten the duration of enchantments, there is no universal order in which the effects are
  calculated, but rather corresponds to the order in which the effects were applied to the character.
  Though the weapon modifier does not grant a visible effect in the effects monitor it behaves like
  one. Equipping or re-equipping a weapon as your active weapon set makes the weapon effect apply
  after other effects that were already active on the character and accordingly before effects that
  are applied later." And: "In more cases you will gain +1 duration through rounding by casting
  Blessed aura first compared to when you would gain +1 duration by casting Blessed Aura while already
  having your enchanting weapon equipped."
- **Limits and caps / rounding**: "Increased or decreased durations are rounded to a whole number of
  seconds. Testing reveals that the rounding method for most effects is half to even." "These
  increases and decreases are always measured in percentages." Of Enchanting "increases the duration
  by at least one second, which is not stated in game."
- **Interactions** (the page's full modifier lists, quoted):
  - Increase, conditions: "Archer's Signet - by 100% while wielding a bow"; "Plague Signet - by
    100...180...200%"; "Extend Conditions - by 5...81...100%".
  - Increase, enchantments: "Blessed Aura - by 10...30...35%, only Monk enchantments"; "Extend
    Enchantments - next Dervish enchantment by 10...122...150%, cast on you".
  - Increase, hex spells: "Mantra of Persistence - by 10...34...40%, Illusion hexes only"; "Chilling
    Winds - by 25...85...100%, Water hexes only"; "Anguished Was Lingwah - by 33%, Ritualist hexes
    only".
  - Increase, preparations: "Practiced Stance - by 30...126...150%".
  - Increase, shouts and chants: "Vocal Was Sogolon - by 20...44...50%"; "Enduring Harmony - by 50%".
  - Increase, stance: "Dwarven Stability - by 55...100%, PvE only".
  - Decrease, conditions: "Purifying Veil - by 5...41...50%"; "Peace and Harmony - by 90 %"; "Pure
    Was Li Ming - by 10...42...50%, on self"; "Recovery - by 20...44...50%"; "Featherfoot Grace - by
    25%, on self".
  - Decrease, enchantments: "Tranquility - by 20...44...50%, on everyone in spirit range"; "Air of
    Disenchantment - by 150...270...300%"; "Mark of Insecurity - by 30...70...80%".
  - Decrease, hexes: "Peace and Harmony - by 90%".
  - Decrease, stance: "Mark of Insecurity - by 30...70...80%".
  - Not skills: "Some common armor runes and off-hand inscriptions can reduce the duration of a
    specific condition by 20%." "Some weapon prefixes can increase certain condition duration by
    33%." "Of Enchanting is a weapon upgrade that lengthens the duration of enchantments you cast by
    10-20%." "Warrior's Lieutenant's Insignia reduces Hex durations on the wearer by 20%, at a cost of
    20 less armor rating and damage dealt by the wearer is reduced by 5%." "Ritualists' Primary
    Attribute can increase the duration of weapon spell by 4% for every point into that attribute
    line."
  - Blessings (own pages): Unnatural Resistance: "For 20 minutes, Conditions you receive end 20%
    sooner." Chaotic Ward: "For 20 minutes, Hexes cast on you end 20% sooner." (`Hex.html` words it:
    "Chaotic Ward (a blessing) reduces the duration of hexes by 20%.")
  - Extend Conditions (own page): "Spread all conditions from target foe to foes near your target.
    The durations of those conditions are increased by 5...81...100% (maximum 30 seconds)." Notes:
    "This does not increase the duration of conditions on your target." "The duration cap is applied
    before other extending effects. Upgrade components (e.g. Silencing prefixes) can be used to
    increase durations beyond 30 seconds."
  - Enduring Harmony (own page): "Only the shouts/chants you activate after activating Enduring
    Harmony are affected." "Shouts/chants that you activate while under Enduring Harmony continue to
    have the extended duration if Enduring Harmony ends."
- **Exceptions and anomalies**: "Enchantments with an upkeep do not have a fixed duration. Neither do
  skills that have a conditional duration." Display: "For effects which last indefinitely or until a
  specific action occurs a certain number of times, no bar is displayed."
- **Where the wiki is unsure**: "Testing reveals that the rounding method for most effects is half to
  even" (says "most", not all). Air of Disenchantment is listed as decreasing "by 150...270...300%",
  a figure above 100% that the page does not explain.

### 1.4 Initial effect

- **Pages**: `Initial_effect.html`
- **What it is**: "An Initial effect is a skill effect that takes place when a skill is activated
  and/or before a skill's primary duration effect triggers."
- **What kind of thing**: something that happens (an event tied to an effect's start).
- **What it reads / changes**: per skill; the page lists the skills that have one: "Charge!", "Fear
  Me!", "Help Me!", "To the Limit!", Air of Disenchantment, Aura of Thorns, Balthazar's Rage, Bestial
  Fury, Chilling Winds, Deadly Paradox, Death's Retreat, Dust Cloak, Ebon Dust Aura, Enchanter's
  Conundrum, Energy Boon, Flame Djinn's Haste, Grenth's Aura, Grenth's Fingers, Guiding Hands, Gust,
  Harrier's Grasp, Heal as One, Heart of Holy Flame, Images of Remorse, Lamentation, Life Sheath,
  Lyssa's Haste, Mend Ailment, Mirage Cloak, Mystic Corruption, Phase Shield, Phoenix, Rending Aura,
  Shadow Walk, Shove, Snow Flurry, Staggering Force, Stone Sheath, Tiger's Fury, Veil of Thorns, Web of
  Disruption, Zealous Renewal.
- **Duration / stacking / caps**: the page does not say.
- **Interactions**: see Spirit (6.4): a hex or enchantment spell cannot target a spirit "even if
  those spells have an initial effect separate to the Hex or Enchantment that would otherwise affect
  them".
- **Exceptions and anomalies**: "Despite using the 'removal effect' term in its concise description,
  Mend Ailment does not actually have an effect when it removes a condition. Its healing effect only
  triggers for each remaining condition, similar to Envenom Enchantments with enchantments. Because of
  this anomaly, a more accurate concise description would be: Heals for 5...57...70 for each remaining
  condition. Initial effect: removes a condition."
- **Where the wiki is unsure**: nothing marked.

### 1.5 End effect

- **Pages**: `End_effect.html`
- **What it is**: "An end effect is a type of effect triggered by the expiration of an existing
  effect, such as an enchantment, hex, or stance."
- **What kind of thing**: something that happens (an event tied to an effect's end).
- **What triggers it**: the page sorts the ways an effect ends:
  - "Natural ending": "Drop effect: dropping an item (deliberately or due to the ending of a skill's
    duration)"; "The duration of the skill expires."
  - "Premature ending": "Removed by a skill (e.g. enchantment removal, hex removal)."; "The affected
    creature dies."; "Maintained enchantments will end when the caster dies."; "A small subset of
    hexes end when the caster dies (e.g. Life Transfer)."; "When the skill is reapplied. This can
    cause a renewal effect, an end effect, or a removal effect, depending on the skill."
- **Interactions / rule**: "Not all of these causes will trigger the end effect; which causes do and
  don't is different with each skill. In some cases, it's mentioned in the skill description, in
  others it can only be deduced from the intended skill function. See each skill's article for
  details." (Compare `Effect.html`: "Unless specified in the skill description, these usually trigger
  on all ends except renewal".)
- **Exceptions and anomalies**:
  - "Skills with end effects that do not trigger if it is removed": Incendiary Bonds, Lightning
    Strike, Lightning Surge, Patient Spirit, Wastrel's Worry.
  - "Skills that end when a condition is met" ("Skills that have a specific ends early or ends after
    property."): "Can't Touch This!", Faithful Intervention, Glyph of Elemental Power, Glyph of
    Energy, Glyph of Immolation, Glyph of Lesser Energy, Glyph of Sacrifice, Glyph of Swiftness,
    Harrier's Grasp, Illusion of Weakness, Keystone Signet, Sand Shards, Signet of Illusions, Soul
    Twisting, Splinter Weapon, Wastrel's Demise, Wastrel's Worry, Watchful Healing, Watchful
    Intervention.
- **Where the wiki is unsure**: page banner "This article needs to be cleaned up"; both lists above
  carry "Warning: This key section of the article is incomplete."

### 1.6 Removal effect

- **Pages**: `Removal_effect.html`, `Teardown.html`
- **What it is**: "A removal effect is a type of effect triggered by the removal of an existing
  effect, such as a condition, enchantment or hex."
- **What kind of thing**: something that happens (an event tied to a removal).
- **What triggers it**: a skill removing a condition, enchantment or hex. Skills the page lists as
  having one: "It's Just a Flesh Wound.", Cautery Signet, Contemplation of Purity, Convert Hexes,
  Corrupt Enchantment, Crystal Wave, Cure Hex, Divert Hexes, Drain Delusions, Drain Enchantment,
  Extinguish, Feedback, Hex Eater Signet, Hex Eater Vortex, Inspired Enchantment, Inspired Hex,
  Jaundiced Gaze, Mend Condition, Mending Touch, Pain of Disenchantment, Reap Impurities, Release
  Enchantments, Restore Condition, Revealed Enchantment, Revealed Hex, Reverse Hex, Rip Enchantment,
  Shatter Delusions, Shatter Enchantment, Shatter Hex, Smite Condition, Smite Hex, Strip Enchantment.
- **Interactions**: Teardown (`Teardown.html`): "Teardown skills consume a Dervish enchantment for a
  stronger effect. An enchantment used to fuel a teardown skill is called a feeder enchantment."
  "These skills still work if you do not remove an enchantment". "The Dervish enchantment is removed
  before the teardown skill's effects take place." "The game always removes the most recently applied
  enchantment, so feeder enchantments will generally be the last applied before use of a teardown."
  Similar mechanics named: Contemplation of Purity, Release Enchantments (monk enchantments); Drain
  Delusions, Shatter Delusions (mesmer hexes); Feast for the Dead, Putrid Flesh, Taste of Death
  (minions); Feast of Souls, Reclaim Essence, Rupture Soul (spirits).
- **Exceptions and anomalies**: the Mend Ailment anomaly quoted in 1.4.
- **Where the wiki is unsure**: `Teardown.html` carries "Key elements of this article are incomplete."

### 1.7 Renewal effect (reapply, refresh)

- **Pages**: `Renewal_effect.html`, `Reapplied.html` (same page), `Enchantment.html`,
  `Condition.html`, `Echo_(skill_type).html`
- **What it is**: "A renewal effect is a game mechanic that resets the duration of relevant effects
  under certain conditions. Some skill descriptions use the terms reapply or refresh."
- **What kind of thing**: something that happens to an effect already on a body.
- **What it changes**: the effect's duration is reset; its place in the order changes: "A skill that
  renews itself becomes the newest effect in the effects monitor when its renewal effect triggers,
  which can make enchantments and hexes that can renew themselves difficult to cover."
- **How it stacks / the reapplication rules**:
  - "A skill that renews (itself or by recasting it) does not end, so skills such as Meditation or
    Vow of Piety will not trigger when an enchantment is renewed."
  - Enchantments (`Enchantment.html`): "When an enchantment is reapplied before expiring: If the
    current attribute rank would lower the values, the enchantment will continue at the higher values
    until the original enchantment expires. If the current attribute rank is the same or higher than
    the original, the enchantment will behave as if newly cast at that value."
  - Conditions (`Condition.html`): "Reapplied conditions will last the original time period, unless
    the reapplied duration is greater than the remaining amount of time."
  - Chants and shouts (`Echo_(skill_type).html`): "Most chants or shouts do not end if they are
    reapplied before they expire".
- **What triggers it**: skills the page lists as renewing themselves: Aggressive Refrain, Bladeturn
  Refrain, Burning Refrain, Critical Agility, Critical Defenses, Enduring Toxin, Hasty Refrain, Heroic
  Refrain, Kinetic Armor, Lyssa's Aura, Mending Refrain, Mental Block, Recurring Insecurity, Storm's
  Embrace, Vow of Piety, Vow of Revolution. "Refrains always renew whenever a chant or shout ends on
  the affected target." Quoted rows: Vow of Piety "Renewal: Whenever an enchantment on you ends.";
  Vow of Revolution "Renewal: whenever you use a non-Dervish skill."; Aggressive Refrain "Renewal:
  whenever a chant or shout ends on you."
- **Exceptions and anomalies**: "Lyssa's Aura, Vow of Revolution, Kinetic Armor renew themselves
  before any enchantment would be applied, and as such can be covered when using those." "Illusion of
  Pain (PvP) ends if reapplied." "'Can't Touch This!' and 'I Am the Strongest!' end if they are
  reapplied before they expire, triggering echoes." Fragility (`Fragility.html`): "Fragility deals no
  damage upon reapplying a condition."
- **Where the wiki is unsure**: nothing marked. Trivia: "The term renew is also associated with energy
  gain, instant recharge, and/or an end effect."

### 1.8 Cover, and deep removal

- **Pages**: `Cover.html`, `Cover_hex.html` (same page), `Deep_removal.html`
- **What it is**: "A cover is a skill that causes an effect that is applied on top of an existing,
  desired effect in order to prevent the original from being removed. Covers can be applied to
  conditions, enchantments, or hexes since the game always removes the most recently applied effect.
  A cheap cover is a fast-activating, long-lasting, low-cost skill used and reused as a cover."
  Deep removal: "refers to a skill that removes multiple or all effects of a particular type, such as
  enchantments, hexes or conditions. It is of particular interest as counter-tactics to covers."
- **What kind of thing**: a rule about order (last applied is first removed), seen from the player.
- **What it reads**: the order in which effects of one kind were applied to the body.
- **Interactions**: examples given: Ether Phantom covers Illusion of Pain; Vigorous Spirit covers
  maintained enchantments such as Protective Bond; "Apply Poison can cover Daze from Broad Head Arrow
  or Cripple from Crippling Shot"; Parasitic Bond covers Soul Barbs or Spiteful Spirit. Deep removal
  examples: Deny Hexes, Rend Enchantments, "Shatter Storm: Unconditional removal of all enchantments",
  "Strip Enchantment: Can remove two or three enchantments with a sufficient Blood Magic rank, thus
  get past one or two cover enchantments." Renewal moves an effect to newest (1.7).
- **Other fields**: the pages do not say.

### 1.9 Effects monitor and upkeep monitor

- **Pages**: `Effects_monitor.html` (this file is the whole user-interface page; only its "Effects
  monitor" and "Upkeep monitor" sections were read), `Cover.html`
- **What it is**: "The effects monitor displays skill icons for all effects that the player character
  is currently affected by, e.g. enchantments, hexes, conditions or environmental effects. Below each
  icon is a small bar which indicates how long the effect will last. Shortly before an effect wears
  off, the icon will start blinking. Clicking a maintained enchantment will cause your target display
  to switch to the source." `Cover.html` calls it "Visual overview of current skill effects in order
  of application." Upkeep monitor: "It display icons for enchantments that you are maintaining, and
  who it is affecting when hovering over each one. Single-clicking an icon will cause your target
  display to switch to who it is affecting. Double-clicking an icon will dismiss the enchantment."
- **What kind of thing**: other - the client's display of the effects on one's own body.
- **Interactions** (border colours stated on other pages): conditions "a gold colored icon with an
  arrow pointing downwards" (`Condition.html`); environment effects "a green border"
  (`Environment_effect.html`); flash enchantments "a cyan border instead of the usual lime border that
  regular enchantments have" (`Flash_enchantment.html`); "Dervish enchantments have a unique outline in
  the effects monitor" (`Enchantment.html`).

### 1.10 Skill type (what counts as what)

- **Pages**: `Skill_type.html`, `Spell.html`, `Skill.html` (top only), `Monster_skill.html` (top only),
  `Elite_skill.html` (top only), `Touch_skill.html`
- **What it is**: "Every skill has a skill type. This classification determines what other skills may
  interact with it. For instance, some skills affect only signets. Additionally, skills of the same
  type shares many characteristics, though this is by design rather than a game mechanic."
- **What kind of thing**: a property of a skill (and so of the effect it makes).
- **The hierarchy as the page nests it**:
  - Skill (untyped)
    - Attack skill
      - Melee attack: Pet attack, Axe attack, Dagger attack (Lead attack, Off-hand attack, Dual
        attack), Hammer attack, Scythe attack, Sword attack
      - Ranged attack: Bow attack, Spear attack
    - Blessing, Chant, Condition, Disguise, Echo, Elite skill, Environment effect, Form, Glyph, Party
      Bonus, Preparation
    - Ritual: Binding ritual, Nature ritual, Ebon vanguard ritual
    - Shout, Signet
    - Spell: Enchantment spell (Flash enchantment spell), Hex spell, Item spell, Ward spell, Weapon
      spell, Well spell
    - Stance, Title, Touch skill, Trap
- **Rules**: "Skill types form a hierarchy, and subtypes will be affected by skills that affect skills
  with a skill type higher up in the hierarchy. But this is not true for all characteristics, so for
  instance, while Spells always have an instant effect, and there exist spells that affect both friend
  and foe, Hex Spells always have an effect over time and can only target foes." And: "Some skill
  types share a slot on the list of skills a creature is under effect of, so that they may only ever
  be under the effect of one skill of that type."
- **Spell** (`Spell.html`): "Spell costs are paid when casting begins and energy/adrenaline is not
  refunded should the spell fail, be cancelled or interrupted." "All spells have an aftercast delay
  except for flash enchantment spells." "All spells require activation time, except for Asuran Scan and
  flash enchantments." "Warriors, Rangers and Paragons have no spells; they are not considered to be
  'Spellcasters'."
- **Monster skill** (`Monster_skill.html`): "A monster skill is a skill that can only be used by NPCs
  ... Monster skills cannot be captured or copied (e.g. via Arcane Thievery); Inspired/Revealed
  Enchantment and Inspired/Revealed Hex are particularly effective at removing monster skills that are
  enchantment or hex spells".
- **Touch skill** (`Touch_skill.html`): "Touch skills have slightly less range than adjacent...
  86.746987951% to be exact." "Some touch skills are also spells, so they will be affected by daze and
  effects that affect spell activation time." "Touch skills that are not spells or attacks will bypass
  targeting prevention and certain 'unkillable' foes' defenses (i.e. Kanaxai)."
- **Where the wiki is unsure**: nothing marked.

---

## 2. Conditions

### 2.1 Condition (the kind)

- **Pages**: `Condition.html`, `Effect_stacking.html`, `Fragility.html`
- **What it is**: "A condition is a type of negative effect that is caused by a skill. Each condition,
  sometimes known as an injury or ailment, is applied via skills, either on the skill user's foes or
  on the skill user as a way to balance the skill. All conditions wear off in time, but can also be
  removed by a number of skills."
- **What kind of thing**: an effect on a body. `Skill_type.html` lists Condition as a skill type.
- **What it reads**: nothing about its source: "Conditions, on the other hand, always have the same
  effect regardless of how they were applied. For example, health degeneration is constant for burning
  (-7), bleeding (-3), poison (-4) and disease (-4)." Whether it applies reads the creature's
  immunities (2.12).
- **What it changes**: per condition (2.2 to 2.11). The list as this page words it: Bleeding "you lose
  Health over time"; Blind "your melee and missile attacks have 90% chance to 'miss.' Your projectiles
  also have a greater chance to stray from their intended target."; Burning "you lose Health over
  time"; Cracked Armor "you have -20 armor (minimum 60)"; Crippled "you move 50% slower"; Dazed "you
  take twice as long to cast spells, and all your spells are easily interrupted"; Deep Wound "your
  maximum Health is reduced by 20% and you receive less benefit from healing"; Disease "you lose
  Health over time. Disease is contagious between creatures of the same kind."; Poison "you lose
  Health over time"; Weakness "you deal less damage (66%) with attacks and all of your attributes are
  reduced by 1."
- **How long it lasts and how it ends**: "All conditions wear off in time, but can also be removed by
  a number of skills." Quote from the in-game teacher: "All Conditions wear off eventually, but they
  can also be removed or transferred with special skills." "Conditions have a maximum duration of
  about 12 hours (see the test result)."
- **How it stacks**: "Reapplied conditions will last the original time period, unless the reapplied
  duration is greater than the remaining amount of time." (That is the only rule the page gives for
  the same condition applied twice. The page states no rule that lets one condition be on a body more
  than once.) Different conditions sit together; degeneration from each adds (8.1).
- **What triggers it**: skills; and "Corresponding conditions can be inflicted by the environment
  itself upon triggering an environment effect : Lava for example will almost always inflict burning
  and cripple on contact; Swamps will sometimes inflict poison on contact. A variety of traps have
  also been known to be able to inflict conditions".
- **Limits and caps**: remaining duration cannot go below 0s; maximum "about 12 hours"
  (`Effect_stacking.html`, `Condition.html`).
- **Interactions**:
  - Equipment table on the page: columns "Weapon prefix +33%", "Off-hand inscription -20% on self",
    "Rune -20% on self", one row per condition (the cells are icons and did not survive the scrape;
    the per-condition pages name the items - see 2.2 to 2.11).
  - "Runes and inscriptions that provide condition reduction stack with each other. Runes that provide
    the same condition reduction do not stack." (`Effect_stacking.html`)
  - Duration: skills in 1.3; blessing Unnatural Resistance.
  - Fragility: "target and adjacent foes take 5...17...20 damage each time they suffer or recover from
    a new condition"; "Fragility deals no damage upon reapplying a condition."; "A zero-second
    duration condition will trigger Fragility only once"; `Event_stack.html`: "Fragility deals damage
    after the application and removal of conditions."
  - Covers: conditions are removed newest first (1.8).
  - Conditions versus hexes, the page's comparison: hexes scale with attribute, conditions do not;
    "Conditions can be easily inflicted by attack skills whereas hexes are almost exclusively applied
    by spellcasters."
  - The page's lists of related skills (names only read): removing on allies, on self, on foes;
    "Skills benefiting from conditions on foes"; "...on allies"; increasing duration (Archer's Signet
    "if wielding a bow", Plague Signet "when conditions are transferred", Extend Conditions "on foes
    nearby your target"); decreasing duration (Peace and Harmony, Purifying Veil, Pure Was Li Ming "on
    oneself", Recovery "on all allies within spirit range", Featherfoot Grace "on oneself"); skills
    that inflict a condition on oneself; skills that inflict two or more.
- **Exceptions and anomalies**: "Some creatures are immune to certains conditions. For example,
  non-fleshy creatures such as undeads are immune to poison, bleeding and disease, but are immune to
  only one hex (Malign Intervention). Destroyers and titans are also immune to burning."
- **Where the wiki is unsure**: "Conditions have a maximum duration of about 12 hours (see the test
  result)" - an estimate from a test. Weakness is given here as "(66%)" less damage reading as a
  remaining share, while `Weakness.html` says "66% less damage"; the two pages do not agree in wording.

### 2.2 Bleeding

- **Pages**: `Bleeding.html`
- **What it is**: "Condition. While suffering from this injury, you lose Health over time." Concise:
  "You have -3 Health degeneration."
- **What kind of thing**: an effect on a body (condition).
- **What it reads**: whether the creature is fleshy: "Like poison and disease, bleeding only affects
  fleshy creatures."
- **What it changes**: "causes 3 pips of health degeneration on a character."
- **Duration and end**: set by the applying skill; modifiers: "Barbed weapon upgrades lengthen the
  duration of bleeding on your targets by 33%." "All condition-related prefixes lengthen the duration
  of bleeding on your targets by 1 second (applied after the 33% bonus from Barbed mods)." "All
  condition-related runes reduce the duration of bleeding on yourself and your targets by 20%." "The
  inscription 'Fear Cuts Deeper' can be used to reduce the duration of bleeding on yourself by 20%."
  "All condition-related inscription reduce the duration of bleeding on yourself and your targets by 1
  second (applied after the 20% reduction from 'Fear Cuts Deeper')".
- **How it stacks**: the page does not say (see 2.1 and 8.1).
- **Interactions**: health bar colour: pale pink; "If the affected character is also suffering from
  either disease or poison, or from a health degeneration hex, his health bar will be either green or
  purple, respectively, rather than pink." "It can be used as a pressure and/or cover condition. There
  are a few skills that require it on a target for additional effects."
- **Where the wiki is unsure**: nothing marked. (The "1 second" lines contradict the "20%" and "33%"
  lines of the other condition pages and are stated only here.)

### 2.3 Blind

- **Pages**: `Blind.html`
- **What it is**: "Condition. While suffering from this ailment, your melee and missile attacks have
  90% chance to 'miss.' Your projectiles also have a greater chance to stray from their intended
  target." Concise: "Your melee and missile attacks have a 90% chance to miss. Your projectile spells
  also have a greater chance to stray from their intended target."
- **What it changes**: attacks: "they only have a one in ten chance of hitting with attacks".
  Projectiles: "Your projectiles may stray slightly off course while blinded. This can be seen while
  blinded and using a projectile weapon (bow, staff) or projectile spell (Flare, Crippling Dagger) on a
  target. They sometimes lean to the left or right side of a target, if the target moves or stop moving
  this can cause 'stray' or 'dodge'. Other misses will simply display as the word 'miss'."
- **Duration modifiers**: "A Rune of Clarity and the inscription 'I Can See Clearly Now' can be used to
  reduce Blind duration by 20% each."
- **Stacking, caps, exceptions**: the page does not say. No weapon prefix that lengthens Blind is
  named on this page.
- **Where the wiki is unsure**: the size of the "greater chance to stray" is not given.

### 2.4 Burning

- **Pages**: `Burning.html`, `Burning_Immunity.html`
- **What it is**: "Condition. While suffering from this Condition, you lose Health over time." Concise:
  "You have -7 Health degeneration."
- **What it changes**: -7 health degeneration.
- **Interactions**: "Despite this language and imagery, burning does not cause any fire damage.
  Consequently, skills that affect fire damage (e.g. Winter) have no effect on this condition."
  "Burning does not change the color of the health bar (unlike other conditions that cause
  degeneration)." "It is the only condition that affects spirits." "It is one of the few conditions
  without any weapon or armor upgrades that alter its duration." "Almost every skill that mentions this
  condition uses the term set on fire (rather than burning) in the non-concise description."
- **Exceptions and anomalies**: "Only a few creatures are immune to burning: some Titans, Burning
  Spirits, Flowstone Elementals, Magma Blisters, and all Destroyers (except for the The Great
  Destroyer)." `Burning_Immunity.html`: a monster passive skill, "Caster is immune to Burning.", "Used
  by Burning Spirit, Flowstone Elemental, Magma Blister, Magmus, Charr Effigy, and all Destroyers."
- **Stacking, duration rules, caps**: the page does not say.

### 2.5 Cracked Armor

- **Pages**: `Cracked_Armor.html`
- **What it is**: "Condition. While suffering from this Condition, you have -20 armor (minimum 60)."
- **What it reads**: the body's armor rating.
- **What it changes**: armor -20, not below 60. "Opponents suffering the full effect of cracked armor
  will take 41% more damage." "targets with AR 80 (the lowest rating that receives the full effect)
  will suffer the highest amount of increased damage."
- **Limits and caps**: minimum 60. "Cracked Armor takes effect before the armor cap." "For a maximum
  level character, an AR of 60 is considered the zero point".
- **Interactions**: "It almost always reduces protections offered by armor-boosting equipment mods,
  such as of Defense or Shaman's Insignia." "It almost always reduces the bonuses of armor-boosting
  skills like Armor of Frost." "There are no upgrade components that influence the duration of cracked
  armor". Skills that benefit from it named: Body Shot, Body Blow.
- **Exceptions and anomalies**: "Bug. Cracked armor will reduce armor ratings as low as that of the
  target's Core armor, if that value is below 60." "Bug. Cracked armor has no effect if you use a skill
  or combination of skills or effects that boosts your armor by +46 or more." "Cracked Armor uses the
  same animation as weakness."
- **Stacking**: the page does not say.

### 2.6 Crippled

- **Pages**: `Crippled.html`
- **What it is**: "Condition. While suffering from this injury, you move 50% slower."
- **What it changes**: movement speed: "makes a character move half as fast as normal."
- **Duration modifiers**: "Crippling upgrade components for weapons increase the crippled duration by
  33%." "A Rune of Restoration and the inscription 'Swift as the Wind' can be used to reduce the
  duration of crippled by 20%."
- **Interactions**: "Because most sources of crippled are attacks, protection from attacks will
  usually protect you from getting crippled." "Certain skills refer to this condition as Crippling,
  instead of Crippled." Movement speed stacks multiplicatively and is capped at -50% (1.2).
- **Stacking, exceptions**: the page does not say.

### 2.7 Dazed

- **Pages**: `Dazed.html`
- **What it is**: "Condition. While Dazed, you take twice as long to cast spells, and all your spells
  are easily interrupted."
- **What it changes**: spell activation time doubled; spells "easily interrupted". "A dazed target can
  be almost completely shutdown by characters with sufficiently high attack speeds."
- **Duration modifiers**: "Silencing upgrade components for weapons increase Dazed duration by 33%."
  "A Rune of Recovery and the inscription 'Soundness of Mind' can be used to reduce Dazed duration by
  20%."
- **What it triggers**: "Bug. Dazed will interrupt spells upon application, regardless of the source of
  the condition."
- **Interactions**: touch skills that are spells are affected (1.10). Activation time cap +150% (1.2).
- **Exceptions**: trivia: "This condition was named Silenced during beta testing".
- **Stacking**: the page does not say.

### 2.8 Deep Wound

- **Pages**: `Deep_Wound.html`
- **What it is**: "Condition. While suffering from this injury, your maximum Health is reduced by 20%
  and you receive less benefit from healing." Concise: "Your maximum Health is reduced by 20% and you
  receive 20% less benefit from healing."
- **What it reads**: maximum health.
- **What it changes**: "lowers the affected character's maximum health by 20%, and reduces healing
  effectiveness by the same amount." "The health lost is also removed from your current health which
  is why a deep wound can be seen as damage of 20% of maximum health until it is removed."
- **Limits and caps**: "Deep wound will never reduce your maximum health by more than 100 health, even
  if your maximum health was more than 500." "Healing reduction from multiple sources stacks up to
  -40%."
- **Duration modifiers**: "Cruel upgrade components for weapons increase deep wound duration by 33%."
  "A Rune of Recovery or the inscription 'Strength of Body' can be used to reduce deep wound duration
  by 20%."
- **Interactions**: "Deep wound healing reduction does not affect life stealing, health gain, and
  health regeneration skills (i.e. Troll Unguent and Healing Breeze) or natural regeneration."
  "Characters who are at full health with a deep wound are still considered to be at full health, so
  skills such as Edge of Extinction will not trigger." "Skills with effects on targets that have lower
  health (like Thrill of Victory) are calculated based on the reduced health amount caused by deep
  wound."
- **Exceptions and anomalies**: "Deep wound can never kill you by itself; the 'health loss' will not
  take effect until it is triggered through gaining or losing health (excluding health regeneration).
  If deep wound would bring you below 0 health, you will not die unless it is triggered; if triggered
  by health gain, then you will only die if that health gain does not bring your health above zero."
  "If deep wound is removed before the affected creature is healed or takes any damage, it won't have
  done anything as it doesn't do any permanent damage in itself."
- **Stacking with itself**: the page does not say.

### 2.9 Disease

- **Pages**: `Disease.html`
- **What it is**: "Condition. While suffering from this ailment, you lose Health over time. Disease is
  contagious between creatures of the same kind." Concise: "You have -4 Health degeneration. Disease is
  contagious between creatures of the same kind".
- **What it reads**: fleshy or not; the creature type of adjacent creatures.
- **What it changes**: "causes 4 pips of health degeneration"; health bar turns green.
- **What it triggers**: "Unlike poison, it can spread between creatures of the same creature type which
  are adjacent to each other." "It is the only condition that transfers between creatures." "In most
  circumstances, an application of Disease affects each creature only once."
- **Duration modifiers**: "A Rune of Purity or the inscription 'Cast Out the Unclean' will reduce
  disease duration by 20%."
- **Interactions**: "Like poison and bleeding, disease only affects fleshy creatures." Tainted Flesh
  makes party members immune; "Mystic Corruption with a teardown specifically removes disease";
  non-human heroes and henchmen do not catch it from humans (the page lists Jora, M.O.X, Ogden
  Stonehealer, Pyre Fierceshot, Vekk, Zhed Shadowhoof; henchmen Brutus, Sheena, Talon Silverwing).
- **Where the wiki is unsure**: "In most circumstances" - the exceptions are not given. The duration of
  a spread copy is not stated.

### 2.10 Poison

- **Pages**: `Poison.html`
- **What it is**: "Condition. While suffering from this injury, you lose Health over time." Concise:
  "You have -4 Health degeneration."
- **What it changes**: "causes 4 pips of health degeneration"; health bar turns pale green.
- **What it reads**: "Like disease and bleeding, poison only affects fleshy creatures."
- **Duration modifiers**: "Poisonous weapon upgrades lengthen the duration of poison by 33%." "A Rune
  of Purity or the Inscription 'Pure of Heart' can be used to reduce poison duration by 20% each."
- **Other fields**: the page does not say (its Notes section is empty in the scrape).

### 2.11 Weakness

- **Pages**: `Weakness.html`
- **What it is**: "Condition. While suffering from this Condition, you deal less damage with attacks
  and all of your attributes are reduced by 1." Concise: "You deal 66% less damage with attacks and
  your attributes are reduced by 1."
- **What it changes**: "Weakness is a condition that reduces the equipped weapon's base damage by
  66%." "Bonus damage (e.g. from attack skills or 'I Am The Strongest!') is not reduced." "Weakness
  also reduces all attributes by 1."
- **Limits and caps**: "Attributes at rank 0 are not affected, even when boosted to a higher value by
  runes or skills such as Master of Magic."
- **Interactions**: "Title skills, being tied to Title ranks instead of attributes, are not affected."
  "This can cause a character to no longer meet the requirements of their weapon (or certain skills)".
- **Duration modifiers**: "Heavy weapon upgrades extend the duration by 33%." "A Rune of Clarity and
  the inscription 'Only the Strong Survive' reduce the duration by 20% each."
- **Exceptions**: "Weakness has the same animation as Cracked Armor."
- **Stacking**: the page does not say.

### 2.12 Fleshy, and immunity to conditions

- **Pages**: `Fleshy.html`, `Spirit.html`, `Condition.html`, `Burning_Immunity.html`
- **What it is**: "Fleshy is a creature trait that indicates that they are susceptible to Bleeding,
  Disease, and Poison; it also means that they will leave exploitable corpses. Most creatures in the
  game are fleshy."
- **What kind of thing**: a value a body holds (a trait) that decides whether an effect applies.
- **Non-fleshy types listed**: Celestial creatures; Constructs; Elementals (excluding Roaring Ethers);
  Enchanted armors and weapons (excluding Forgotten Avengers, Forgotten Champions, and some bosses in
  the Crystal Desert and Perdition Rock); Golems (Asuran); Ghosts; Jade constructs; Jellies; Minions
  (excluding Flesh Golems); Monoliths; Nightmares; Phantoms (excluding Krakens); Reed Stalkers; Skeletons
  (excluding Evil Corpses, Relentless Corpses, and Restless Dead); Siege Devourers; "Spirits (are also
  immune to hexes and all conditions except Burning)"; "Titans (however, some Titans are Fleshy)".
- **Exceptions**: fleshy bosses of non-fleshy species: Eidolons, Harn Coldstone, Qwytzylkak; non-fleshy
  bosses of fleshy species: Priest of Dagnar and Shalis Ironmantle, Unthet Rotwood.

### 2.13 Condition removal and transfer

- **Pages**: `Condition_Removal.html` (headings and intro read; the tables not row by row),
  `Condition.html` (its removal lists, names and remarks read)
- **What it is**: "The following list of skills will remove (or transfer) one or multiple conditions
  from an ally or foe." Sections: "Skills that remove any condition", "Skills that remove a specific
  condition", "Skills that transfer conditions", "Skills that remove two or more conditions".
- **What kind of thing**: something that happens to effects on a body.
- **The removal rule**: newest first: "the game always removes the most recently applied effect"
  (`Cover.html`); "the most recently applied effect is always the first one to be removed ... This
  also applies to effects that remove all effects of a certain type" (`Effect.html`).
- **Shapes of removal the `Condition.html` list shows** (remarks quoted from that list): remove one;
  remove all ("Purge Conditions - all conditions"); remove only one named condition ("'Charge!' ...
  only removes crippled", "Sight Beyond Sight - only removes blind; prevents blind", "Tainted Flesh
  ... only removes disease; prevents disease"); transfer to oneself ("Draw Conditions - all
  conditions; transferred to oneself", "Martyr ... all conditions from all allies; transferred to
  oneself"); transfer to a foe ("Plague Touch - transfers to foe", "Plague Signet (elite) - transfers
  all conditions to foe"); transfer to a minion ("Infuse Condition - transfers to closest minion when
  inflicted"); removal on a timer ("Spotless Soul - every 3 seconds"); removal on a trigger ("Purifying
  Finale - when a Shout or Chant ends on target", "Weapon of Remedy ... when target takes damage or
  life stealing", "Avatar of Melandru ... when you lose a dervish enchantment", "Conviction - when it
  ends", "Enchanted Haste - if it ends prematurely"); removal with a price ("Purge Signet - all
  conditions, you lose 10 energy for each condition and hex removed"); removal from foes
  ("Hypochondria - all conditions on foes in the area; transferred to target foe", "Reap Impurities -
  struck foes lose 1 condition").
- **Interactions**: transfer lengthening: Plague Signet "by 100...180...200%" (1.3). Removal effects
  (1.6). Fragility triggers on loss (2.1).
- **Where the wiki is unsure**: the pages state no rule for the duration a transferred condition keeps.

---

## 3. Hexes

### 3.1 Hex spell

- **Pages**: `Hex.html`, `Effect_stacking.html`, `Hex_removal.html`
- **What it is**: "Skill type. A hex spell is a spell that bestows a negative effect on a foe for a
  period of time." (209 skills, 52 elite; supertype Spell.)
- **What kind of thing**: an effect on a body, made by a spell.
- **What it reads**: "Hexes' effects almost always scale with the investment in the relevant attribute
  or rank (for PvE-only skills)" (`Condition.html`).
- **What it changes**: per hex. Characteristics: "Has a finite duration." "Have a combination of
  initial effect, continuous effect and end effect, with at least one continuous or one end effect."
  "Are applied on foes." "Sometimes involves other trade-offs (e.g. Necromancer hexes can require
  sacrifice, Elementalist hexes can cause overcast)." "Like all spells, they: Require energy (except
  for Vial of Purified Water). Have both an activation (except for Asuran Scan) and recharge time.
  Suffer a 0.75 second aftercast delay."
- **How long it lasts and how it ends**: finite duration; removed by hex removal; ends on the affected
  creature's death; "some hexes that affect the caster (e.g. Life Transfer)" end when the caster dies
  (`Effect.html`).
- **How it stacks**: the same hex twice on one body: `Hex.html` states no rule. `Effect_stacking.html`:
  "Most skill effects do not stack - the most recent or the most powerful application takes
  precedence."; "The beneficial effects of hex spells on different targets stack."; "The beneficial
  effects of hex spells on the same target stack. Assassin's Promise provides each spellcaster the
  energy gain and skill recharge when the foe dies." `Renewal_effect.html`: "Illusion of Pain (PvP)
  ends if reapplied."
- **Removal rule**: newest first (1.1, 1.8). `Hex_removal.html`: "The following list of skills will
  remove one or multiple hexes." in two sections, "On ally" and "On foe" (tables not read row by row).
- **Limits and caps**: the page does not say.
- **Interactions**: "Lieutenant's Insignia reduces the duration of hexes by 20%." "Weapons can be
  upgraded to deal up to an additional 15% more damage towards hexed foes, or deal up to 20% more
  damage while the wielder is hexed." "Chaotic Ward (a blessing) reduces the duration of hexes by 20%."
  Display: "Most hexes that cause health degeneration will cause your health bar to turn pink";
  `Health_degeneration.html`: "The pink color change of the health bar when suffering from degeneration
  from a hex will appear even if the health degeneration value is 0." Spirits are immune (6.4).
  Non-fleshy creatures "are immune to only one hex (Malign Intervention)" (`Condition.html`).
  Mesmer conjure hexes (`Conjure_spell.html`): "Conjure Nightmare causes -8 degeneration and costs 15
  energy; Conjure Phantasm causes -5 degeneration and costs 10 energy", "last 2...13...16 seconds".
- **Exceptions and anomalies**: the in-game teacher quoted on the page says a hex "will turn your
  Health Bar purple" while the page body says pink.
- **Where the wiki is unsure**: nothing marked.

---

## 4. Enchantments

### 4.1 Enchantment spell

- **Pages**: `Enchantment.html` (`Maintained_enchantment.html` is the same page), `Conjure_spell.html`
- **What it is**: "Skill Type. An enchantment spell is a type of spell that creates a positive effect
  with a duration." (235 skills, 61 elite; supertype Spell; subtype Flash enchantment spell.)
- **What kind of thing**: an effect on a body, made by a spell.
- **What it reads**: the caster's attribute rank at cast (see the reapplication rule).
- **What it changes**: per enchantment. "Enchantments always: Have a duration. ... Have a combination
  of initial effect, continuous effect and end effect, with at least one continuous or one end effect.
  Are applied on allies, in opposition to hexes which always are applied on foes."
- **How long it lasts and how it ends**: "Usually the duration is finite, in rare cases with a renewal
  condition, except the following skills that have infinite duration : Enchantments with upkeep
  (ending if energy reaches 0). Faithful Intervention and Illusion of Weakness (ending if the user's
  health drops below a certain threshold). Eternal Aura (only ending if changing area, if removed or
  by the caster's death)".
- **How it stacks (same enchantment reapplied)**: "When an enchantment is reapplied before expiring:
  If the current attribute rank would lower the values, the enchantment will continue at the higher
  values until the original enchantment expires. If the current attribute rank is the same or higher
  than the original, the enchantment will behave as if newly cast at that value." Different
  enchantments sit together; their results are calculated in the order applied (1.1).
- **Removal rule**: newest first (1.1, 1.8); see 4.5.
- **Limits and caps**: the page does not say (no stated maximum number of enchantments).
- **Interactions**: "Weapons upgraded with an of Enchanting suffix increase by 10-20% the duration of
  enchantment spells cast by the wielder." "Mysticism (the Dervish primary attribute) reduces the costs
  of Dervish enchantments." Equipment that benefits from being enchanted: Windwalker Insignia, Blessed
  Insignia, "of Devotion", "Guided by Fate", "Sheltered by Faith", "Faith is My Shield". Spirits cannot
  be enchanted (6.4). Blessings "do not satisfy the while enchanted requirement" (7.3). Weapon spells
  "are not enchantments in terms of both glossary and mechanics" (5.5). Elementalist conjures
  (`Conjure_spell.html`): "self-targeting enchantments (costing 10 energy and last 60 seconds) that add
  bonus damage to weapons causing damage that matches the element of the skill"; "Dagger double strikes
  and scythes will activate the elemental conjures for each hit they cause. In addition, attack skills
  that can deal multiple attacks will also trigger the conjure effects more than once."
- **Exceptions and anomalies**: "Aura of Displacement, Ice Spear, Jaundiced Gaze, Magnetic Surge, and
  Vampiric Spirit target a foe as a part of the user's enchantment." "The elite Shadow Form and Mist
  Form ... are both enchantment spells, not forms" (`Form.html`).
- **Where the wiki is unsure**: nothing marked.

### 4.2 Maintained enchantment (upkeep)

- **Pages**: `Upkeep.html`, `Enchantment.html`, `Effect_stacking.html`, `Pip.html`, `Effect.html`
- **What it is**: "Upkeep cost is a sustained resource cost of certain skills without a specified
  duration. Each upkeep requires 1 pip of energy regeneration to keep it up." "Enchantments created by
  maintained enchantments do not expire, but they require an upkeep of one pip (i.e. an energy
  degeneration rate of 0.33 energy per second)."
- **What kind of thing**: an effect on a body whose life is paid for by a second body (the caster).
- **What it reads**: the caster's energy, the caster's energy regeneration, the distance between
  caster and target, whether the caster is alive.
- **What it changes**: the caster's energy regeneration, -1 pip each; plus the enchantment's own
  effect on the target.
- **How long it lasts and how it ends**: "Once an Upkeep skill is active, it can be sustained
  indefinitely as long as these conditions are met: The number does not exceed -10 pips of energy
  regeneration, or otherwise cause the caster's energy to fall below zero. The target(s) are separated
  with a distance no-greater than compass range." Ends also: "Upkeep skills can be removed by the
  caster by double-clicking on the associated icon in the Upkeep Monitor"; by enchantment removal;
  "Maintained enchantments will end when the caster dies" (`End_effect.html`); and by the skill's own
  clause (rows quoted on the page: Life Barrier "If your Health is below 50% when target takes damage,
  Life Barrier ends."; Protective Bond "Each time damage is reduced you lose 6...4...3 Energy or this
  spell ends.").
- **How it stacks / which is dropped**: "If you cannot afford the upkeep cost (and your energy reaches
  zero), the most recent maintained enchantments are cancelled until you aren't losing energy anymore
  (your energy will stabilize at zero) due to energy degeneration. The corresponding message will be
  shown in the chat window: Your spell <spell name> on <ally name> was lost because you were not able
  to pay the upkeep cost."
- **Limits and caps**: "If the user's energy reaches zero while under the effects of energy
  degeneration, the user will lose as many maintained enchantments until the caster's energy
  regeneration is zero or higher. Additionally, if maintaining an enchantment would raise the caster's
  pre-cap energy degeneration beyond 10, the caster will lose maintained enchantments until pre-cap
  energy degeneration is brought down to 10 or lower." "The total number of maintained enchantments is
  limited to current energy regeneration + 10. Skills like Ether Prodigy and Blood is Power can
  increase a character's energy regeneration above the usual limit, allowing for additional upkeep to
  be maintained. If the total energy degeneration exceeds 10, maintained enchantments will be
  cancelled until your energy degeneration is 10. There is no grace period for this." "For example, a
  Monk can maintain a maximum of 14 enchantments." (`Effect_stacking.html`)
- **Range**: "You cannot maintain enchantments on distant allies (outside the compass range). There is
  a brief grace period after an ally leaves compass range (i.e. when their name is greyed-out in the
  party window) during which upkeep will not be dropped. This prevents losing upkeep due to minor lag
  or mechanics such as teleports which can separate the party temporarily".
- **Interactions**: "There are other mechanics that can cause energy degeneration, including energy
  denial tactics and various Weapon modifications." The page's upkeep list (-1 each): Aura of
  Displacement, Balthazar's Spirit, Blessed Aura, Divine Boon, Essence Bond, Healer's Covenant, Holy
  Veil, Life Attunement, Life Barrier, Life Bond, Live Vicariously, Mending, Over the Limit, Protective
  Bond, Purifying Veil, Recall, Retribution, Shadow Meld, Strength of Honor, Succor, Unyielding Aura,
  Vital Blessing, Watchful Spirit; monster: Bit Golem Rectifier. End effects on that list: Holy Veil
  "End effect: removes a hex."; Purifying Veil "End effect: removes a condition."; Recall "End effect:
  Shadow Step to target ally. Cannot self-target and disables all of your skills for 10 seconds when it
  ends."; Watchful Spirit "End effect: heals for 30...150...180."
- **Exceptions and anomalies**: the page also lists, without an upkeep, skills with no fixed duration
  (Boon Signet, Eternal Aura, Faithful Intervention, Glyph of Energy, Hidden Rock, Illusion of
  Weakness, Signet of Illusions, Signet of Stamina, Signet of Strength, Signet of Suffering, Yellow
  Snow; monster: Enraged) and adds: "'I Am the Strongest!' has a duration of 7 hours and 30 minutes,
  making it an honorary member of this list." `Blessing.html`: "Maintained enchantments are also
  referred to as 'blessings' in some tooltips."
- **Where the wiki is unsure**: the length of the "brief grace period" is not given.

### 4.3 Flash enchantment spell

- **Pages**: `Flash_enchantment.html`
- **What it is**: "A flash enchantment spell is a type of enchantment spell that casts instantly. They
  are exclusive to the Dervish profession". (31 skills, 5 elite; supertype Enchantment spell.)
- **What kind of thing**: an effect on a body (an enchantment) with different casting rules.
- **Rules**: "Flash enchantments behave exactly like other enchantment spells, with the following
  exceptions: They appear in the effects monitor with a cyan border instead of the usual lime border
  that regular enchantments have. They do not require activation or suffer from aftercast delay.
  (However, like enchantment spells, they cannot be activated while knocked down or while waiting for
  another skill to activate.) They do not stop movement or non-skill attacks when they are activated.
  They disable other flash enchantments for 1 second when activated. They are untargeted skills; the
  enchantment is always applied to the caster."
- **Interactions**: Signet of Mystic Speed row: "Your next 1...3...3 self-targeted enchantments [sic]
  cast instantly. Flash enchantments do not consume uses of this skill." Stacking, removal and
  duration: as enchantments (4.1).
- **Where the wiki is unsure**: nothing marked.

### 4.4 Dervish enchantment, and teardown

- **Pages**: `Dervish_enchantment.html` (a skill table with no prose; rows read), `Teardown.html`,
  `Enchantment.html`
- **What it is**: the page is the Dervish skill list. No definition is given on it. `Enchantment.html`
  says "Dervish enchantments have a unique outline in the effects monitor."
- **What kind of thing**: an enchantment with a further property (being a Dervish one) that other
  skills read.
- **Interactions** (skill rows that read or remove "a Dervish enchantment", quoted):
  - Forms: Avatar of Balthazar "you inflict Burning (1...3...3 second[s]) on nearby foes whenever you
    lose a Dervish enchantment"; Avatar of Dwayna "Heal allies in earshot for 5...41...50 Health when
    you lose a Dervish enchantment"; Avatar of Grenth "Apply Disease to all adjacent foes (3 seconds)
    when you lose a Dervish enchantment"; Avatar of Lyssa "Your Dervish enchantments recharge 50%
    faster ... Steal 1 Energy from nearby foes when you lose a Dervish enchantment"; Avatar of
    Melandru "Cure 1 condition from all party members in earshot whenever you lose a Dervish
    enchantment".
  - Aura of Holy Might "Whenever you lose a Dervish enchantment, adjacent foes take 20...25 holy
    damage."
  - Teardowns: Eremite's Attack "removes a Dervish enchantment. Removal Effect: Deals +1...8...10
    damage and strikes all adjacent foes."; Pious Fury "remove 1 of your Dervish enchantments. Removal
    effect: this stance lasts twice as long."; Pious Concentration "Prevents interrupts. Prevention
    cost: you lose one Dervish enchantment or Pious Concentration ends."; Wearying Strike "Remove 1
    Dervish Enchantment. Removal Effect: Inflicts Deep Wound condition (3...9...10 seconds). You are
    Weakened (10 seconds) if an enchantment is not lost."; Rending Sweep "You lose 1 Dervish
    enchantment. Removal effect: struck foes lose an enchantment."; Winds of Disenchantment "Remove
    one of your Dervish enchantments. Removal effect: all nearby foes lose 1 enchantment and take
    20...68...80 cold damage."
  - Counting enchantments: Arcane Zeal "You gain 1 Energy (maximum 1...6...7) for each enchantment on
    you whenever you cast a spell."; Mystic Regeneration "+1...3...4 Health regeneration for each
    enchantment (maximum of 8) on you" (PvP: "maximum of 3"); Mystic Vigor "3...13...15 Health (maximum
    25) for each enchantment on you whenever you hit"; Meditation "Gain 1...3...4 Energy whenever an
    enchantment on you ends."
  - Ending early: Enchanted Haste "Lose 1 condition if this enchantment ends prematurely."; Zealous
    Renewal "Gain 1...4...5 Energy if this enchantment ends early."; Pious Renewal "End Effect:
    recharges itself and you gain 0...4...5 Energy and 0...24...30 Health."
  - Ending by count: Sand Shards "Ends after 1...4...5 hit[s]."; Harrier's Grasp "Ends after you apply
    Cripple 1...3...3 times."; Fleeting Stability "Ends if knockdown prevented."; Guiding Hands "Your
    next 0...2...3 attack[s] cannot be blocked."; Shield of Force "Blocks the next 1 attack against
    you."
  - Lengthening: Extend Enchantments "Skill. (10 seconds.) Your next Dervish enchantment lasts
    10...122...150% longer."; Mystic Corruption "Double duration if you are already enchanted."
  - Teardown rules: 1.6.
- **Where the wiki is unsure**: the page gives no rule text; everything above is skill wording.

### 4.5 Enchantment removal

- **Pages**: `Enchantment_removal.html` (headings, intro and the two quoted rows read; tables not row
  by row), `Deep_removal.html`, `Effect.html`
- **What it is**: "The following skills will remove one or multiple enchantments from either yourself,
  a foe/foes, or both." Sections: "On foe" ("Skills that prevent foes from being the target of further
  enchantments", "Skills that can remove enchantments on foes", "Skills that can remove enchantments
  that prevent spell targeting"), "On self" ("See also: Teardown"), "On foe and self".
- **What kind of thing**: something that happens to effects on a body.
- **The removal rule**: newest first, one at a time even when all are removed, each removal firing
  what listens for it (the Contemplation of Purity example in 1.1).
- **Interactions**: preventing enchantment: Shadow Shroud "Elite Hex Spell. (3...8...9 seconds.) Target
  foe cannot be the target of enchantments."; Well of the Profane "Well Spell. (8...18...20 seconds.)
  Foes in this well lose all enchantments and cannot be the target of further enchantments. Exploits a
  fresh corpse. 50% failure chance unless Death Magic 5 or more." "These skills can be used to remove
  enchantment(s) that protect the target against spells." (first row: Assault Enchantments.) Monster
  enchantments: Inspired/Revealed Enchantment "will recharge instantly" since the skill cannot be
  copied (`Monster_skill.html`). Removal effects: 1.6. Renewal does not count as an end (1.7).
- **Where the wiki is unsure**: nothing marked.

---

## 5. Effects a skill puts on its own user or on allies

### 5.1 Stance

- **Pages**: `Stance.html`, `Event_stack.html`, `Effect_stacking.html`
- **What it is**: "A Stance is a type of skill that has no activation time and benefits the user. Each
  character can only have one stance in effect at a time. A small number of stances also have a
  detrimental effect, e.g. Frenzy also causes one to take double damage."
- **What kind of thing**: an effect on a body (the user's own), one slot.
- **What it changes**: "Typical effects for stances include: Blocking; Speed boosts; Increased attack
  rate; Increased armor rating (usually for a specific type of damage); An end effect, such as Shadow
  stepping; Improved skill recharge rate".
- **How it stacks**: "Only one Stance can be active at any time, so if you are under the effects of a
  Stance, using a new Stance will replace the previous one." (in-game teacher quote on the page.)
  "a character can only be affected by one stance ... Activating a new one of the same type will
  override any existing ones." (`Effect_stacking.html`)
- **How long it lasts and how it ends**: its duration; replaced by another stance: "Stance canceling
  refers to the practice of replacing the current stance with a new one, in order to speed-up
  application of an end effect or remove a harmful side-effect. ... Mechanically, the original stance
  ends just before the new stance takes effect."; ended by skills: "Grapple: touch skill. Ends user's
  stance."; "Shove: touch skill. If target foe is moving, ends target foe's stance."; "Some attack
  skills will end a stance after a successful hit. These attacks cannot be blocked and all but three
  include the keyword 'Wild' in their name." (Forceful Blow, Whirling Axe, Wild Blow, Wild Smash, Wild
  Strike, Wild Throw are named.) Dervish rows: Irresistible Sweep "Removal effect: unblockable, removes
  a stance".
- **Interactions**: "Mark of Insecurity: is a hex that reduces the duration of stances and enchantments
  by up to 80%." Dwarven Stability lengthens stances "by 55...100%, PvE only" (1.3). Equipment: Sentry's
  Insignia, "Of Endurance", "Dance with Death", "Run For Your Life!". Pious Fury and Pious Haste are
  stances whose strength reads a Dervish enchantment removal (4.4).
- **Limits and caps**: the page does not say.
- **Where the wiki is unsure**: nothing marked.

### 5.2 Shout

- **Pages**: `Shout.html`
- **What it is**: "Skill type. Shouts have no activation time; they can be used during the activation
  of another skill or when knocked down. Multiple shouts of different types can be active at the same
  time." (99 skills, 15 elite; supertype Skill.)
- **What kind of thing**: an effect on bodies in range (when it has a duration) or an instant event.
- **What it reads**: who is in range: "Untargeted shouts affect allies, animal companions, party
  members or foes within earshot, unless the skill description specifies another range or area of
  effect." "Targeted shouts have spell range by default. Unlike with most other skills, if the target
  is not within range, the character will not try to get closer to use the skill, and the skill will
  simply not activate, showing a 'Target is out of range' warning."
- **How it stacks**: "Multiple shouts of different types can be active at the same time." Same shout
  again: "Most chants or shouts do not end if they are reapplied before they expire"
  (`Echo_(skill_type).html`); exceptions "'Can't Touch This!' and 'I Am the Strongest!' end if they
  are reapplied before they expire".
- **How it ends**: the page gives no removal skill for a shout on a body; it lists "Skills that counter
  shouts": Roaring Winds, Cacophony, Ulcerous Lungs, Vocal Minority, Well of Silence (how each counters
  is not stated on this page).
- **Interactions** (lists on the page): buff shouts: Enduring Harmony, Energizing Chorus, Vocal Was
  Sogolon. Trigger while under a shout: Soldier's Speed, Soldier's Defense, Soldier's Stance, Soldier's
  Strike, Soldier's Fury, Signet of Aggression. Trigger when using a shout: Chorus of Restoration. Renew
  when a shout ends: the six Refrains. Trigger when a shout ends: Blazing Finale, Energizing Finale,
  Finale of Restoration, Purifying Finale. Spirits "Are affected by chant and shout skills unless they
  specifically state that 'Does not affect Spirits.'" (`Spirit.html`). Party skills such as "Watch
  Yourself!" do not affect spirits (`Spirit.html`).
- **Exceptions**: "Shouts that have their skill name in quotation marks will generate a speech balloon
  above the user's head when activated (but it will not appear in the chat window)." Pet attacks "were
  once shouts ... They are not considered shouts, however, and will not interact with Echoes."
- **Where the wiki is unsure**: nothing marked.

### 5.3 Chant

- **Pages**: `Chant.html`, `Anthem.html` (fetched; only its existence checked, its content not read)
- **What it is**: "Skill type. A chant gives a one-time benefit either to all of the members of the
  party within earshot range or all allies in earshot. Chants belong to the Paragon's line of skills.
  A chant is similar to a shout in that it is also earshot range, but shouts activate instantly." (28
  skills, 8 elite.)
- **What kind of thing**: an effect on bodies in earshot that waits for a trigger.
- **How long it lasts and how it ends**: "Each chant has certain trigger conditions. Most chants only
  take effect when triggered, and end after they are triggered once. A few chants can be triggered
  multiple times before they end, and a few chants have an effect which ends when the chant is
  triggered."
- **What triggers it** ("There are 6 variations of chants, 7 including the monster-only Presence of the
  Skale Lord"):
  - Anthem: "Triggered by attack skills, exact triggering criteria varies." Anthem of Disruption (next
    hit, miss or block); Anthem of Envy (next hit on a target above 50% Health); Anthem of Flame (next
    hit); Anthem of Fury (next activation); Anthem of Guidance (next hit or miss); Anthem of Weariness
    (next activation); Crippling Anthem (next hit); Defensive Anthem (next hit, buff which lasts until
    triggered); Zealous Anthem (next activation).
  - Aria: "Triggered by spell activation." Aria of Restoration, Aria of Zeal, Hexbreaker Aria.
  - Ballad: "Triggered by taking damage." Ballad of Restoration.
  - Chorus: "Triggered by Chant or shout activation." Chorus of Restoration, Energizing Chorus.
  - Lyric: "Triggered by signet activation." Lyric of Purification, Lyric of Zeal.
  - Song: "Triggered by skill activation." Song of Concentration; Song of Purification (Ends after
    activating 1...3...3 skills); Song of Power (buff which lasts until triggered); Song of Restoration.
  - Miscellaneous: "No trigger condition, monster only." Presence of the Skale Lord.
- **How it stacks**: the page does not say. (Reapplication: see 5.2.)
- **Interactions**: the same six lists as on `Shout.html` (buffed by Enduring Harmony, Energizing
  Chorus, Vocal Was Sogolon; countered by Roaring Winds, Cacophony, Ulcerous Lungs, Vocal Minority,
  Well of Silence; Soldier's skills; Refrains; Finales). "Four chants that affect spirits are: Anthem
  of Envy, Anthem of Disruption, Anthem of Weariness, and Crippling Anthem." (`Spirit.html`) Pet
  attacks count "as using an attack skill for the purpose of Zealous Anthem and Anthem of Fury" but
  the buff itself does not trigger Anthem of Weariness (5.9).
- **Where the wiki is unsure**: "exact triggering criteria varies".

### 5.4 Echo (skill type): Refrain and Finale

- **Pages**: `Echo_(skill_type).html`, `Renewal_effect.html`, `Purifying_Finale.html`,
  `Heroic_Refrain.html`. There is no `Refrain.html`; `Finale.html` is a page about festival finales
  and says nothing on the skill family.
- **What it is**: "Skill type. An echo is a type of Paragon skill that provides a duration-limited
  benefit to a single non-spirit ally." (16 skills, 2 elite.) "All echoes have effects closely
  dependent on the use of chants and shouts (with a duration) on the affected target, sometimes having
  no effect at all without these." "With the exception of Enduring Harmony and Soldier's Fury, echoes
  belong to one of two families : Refrains have a continuous effect and renew themselves whenever a
  chant or shout ends on the affected target. Finales have a limited duration and an instant effect
  triggered when a chant or shout ends on the affected target".
- **What kind of thing**: an effect on a body that listens for another effect ending.
- **What triggers it**: "Only chants or shouts with a duration on the user do trigger echoes, since the
  chant/shout effect must actually end (i.e. appear and disappear from the Effects Monitor). Shouts
  that cause instant effects, for example 'Never Give Up!', will not trigger echoes."
- **How long it lasts and how it ends / removal rule**: "Echoes cannot be removed (ending only on
  expiration or death)." "Echoes have an energy cost, an activation time, and an aftercast delay."
- **How it stacks**: the page does not say.
- **Interactions**: "Most chants or shouts do not end if they are reapplied before they expire, so
  skills that increase their duration (i. e. Enduring Harmony and Vocal was Sogolon) can disrupt
  Refrains. Similarly, skills or consumables that reduce the recharge time of chants and shouts (such
  as Serpent's Quickness, Time Ward or Essence of Celerity) must be played around carefully to avoid
  this issue." "'Can't Touch This!' and 'I Am the Strongest!' end if they are reapplied before they
  expire, triggering echoes." Order against the attack (`Purifying_Finale.html`): "When using shouts or
  chants that end when using an attack skill, Purifying Finale will remove a condition : After the next
  attack if 'Find Their Weakness!', Anthem of Envy or Anthem of Flame ends. Before the next attack if
  'Go for the Eyes!', Anthem of Weariness or Anthem of Disruption ends." `Heroic_Refrain.html`: "This
  skill will increase the damage done by a minion, but not by an animal companion."; "At 16 Leadership,
  this skill may be cast by the player character on themselves to raise their Leadership attribute to
  19. This meets the threshold required for Heroic Refrain to provide a +4 boost to all attributes.
  Another subsequent casting on the player will then also raise their Leadership attribute to 20".
  Pet attacks do not interact with echoes (5.9).
- **Note on the name**: `Echo.html` is the Mesmer elite enchantment, not this type: "Elite Enchantment
  Spell. For 30 seconds, Echo is replaced with the next skill you use. Echo acts as this skill for 30
  seconds." Its notes: "If used to copy a skill that can copy another skill or spell, the copy duration
  of that skill is used and will bypass Echo's 30-second copy duration."; "Anomaly. Echo's description
  omits the fact that it cannot copy a Signet of Capture and itself."
- **Where the wiki is unsure**: nothing marked.

### 5.5 Weapon spell

- **Pages**: `Weapon_spell.html`
- **What it is**: "Skill Type. Weapon spells provide a persistent buff on a non-spirit ally. They
  represent enchanting the target's weapon to provide additional benefits." (24 skills, 6 elite;
  supertype Spell.)
- **What kind of thing**: an effect on a body, one slot.
- **What it reads**: the caster's Spawning Power for duration.
- **Rules**: "Always target an ally, (except Weapon of Aggression which only affects the caster)."
  "Always have normal range." "Always have a duration." "Like all spells, they Require energy. Have
  both an activation and recharge time. Incur a 0.75 second aftercast delay."
- **How it stacks**: "A target can only have one weapon spell active on them at a time and casting a
  weapon spell on a character already affected by a weapon spell will overwrite the previous one."
- **Removal rule**: "They cannot be removed and will last their full duration unless the target dies,
  has another weapon spell cast on them, or satisfies the spell's end condition (such as taking damage
  while Vengeful Weapon is active)."
- **Duration**: "Weapon spells' durations are increased by 4% for every point in the caster's Spawning
  Power." The page gives a table of resulting durations for base durations 3 to 20 at Spawning Power 1
  to 17 (for example base 10: 10, 11, 11, 12, 12, 12, 12, 13, 13, 13, 14, 14, 15, 15, 16, 16, 16).
- **Interactions**: "Spirits cannot be the target of weapon spells." "Weapon spells still affect those
  holding bundles, even though visually they are not wielding a weapon." "The Ritualist Ghost Forge
  Insignia provides a benefit to the user if under a weapon spell." "Despite the name, weapon spells do
  not actually require a weapon to be equipped, nor do they change the stats of the target's weapon."
  "weapon spells are not enchantments in terms of both glossary and mechanics." "Weapon Spells are
  unique to the Ritualist profession, with the exception of the PvE-only skill Great Dwarf Weapon."
- **Exceptions and anomalies**: the table's base-10 row reads 10, 11, 11, 12, 12, 12, 12, 13 ... which
  is not a smooth 4% step at Spawning Power 4 to 7; the page does not comment on it.
- **Where the wiki is unsure**: nothing marked.

### 5.6 Preparation

- **Pages**: `Preparation.html`, `Event_stack.html`
- **What it is**: "A preparation is a Ranger skill type. Preparations generally alter bow attacks,
  allowing the fired arrows to cause additional effects." (18 skills, 5 elite.)
- **What kind of thing**: an effect on a body (the user's own), one slot.
- **How it stacks**: "Only one preparation can be active at a time. Activating another preparation
  will override the previous one."
- **Removal rule**: "A preparation cannot be removed by foes."
- **Order rule** (`Event_stack.html`): "Preparations are removed after the cast of a replacement
  preparation, but before the new preparation activates. For example, the +0...2...2 Wilderness
  Survival from Trapper's Focus will apply to a cast of Apply Poison."
- **Other rules**: "Preparations generally take 2 seconds to activate and have no aftercast delay."
  "Apply Poison is the only preparation that affects all weapons. Trapper's Focus affects only traps."
  "A Scout's Insignia gives +10 armor while using preparations." Practiced Stance lengthens
  preparations "by 30...126...150%" (1.3). AI: "AI will activate their preparation whenever the
  duration of their preparation has ended, even when they are being attacked."
- **Where the wiki is unsure**: nothing marked.

### 5.7 Glyph

- **Pages**: `Glyph.html`, `End_effect.html`
- **What it is**: "Skill type. A glyph is a type of skill which alters the effects of the next one or
  more spells cast." (13 skills, 2 elite.)
- **What kind of thing**: an effect on a body (the user's own), one slot, spent by use.
- **How it stacks**: "If a glyph is cast while another glyph is already active, the new one replaces
  the old one. The previous glyph's effects will still apply to the new glyph, in the case of Glyph of
  Elemental Power and Glyph of Energy."
- **Removal rule**: "Glyphs cannot be removed by foes once they have been activated."
- **How long it lasts and how it ends**: "Most glyphs have a duration of 15 seconds: If the glyph's
  'charge(s)' is not completely 'used up' within the timeframe, the glyph's effect ends. Spells will
  not generally consume a glyph's 'charge' if they are cancelled, the only exceptions are Glyph of
  Energy and Glyph of Lesser Energy."
- **Order rule**: "Glyph effects always occur before the effect of the spell where applicable, such as
  Glyph of Immolation and Glyph of Restoration."
- **Other rules**: "All Elementalist glyphs cost 5 energy to cast, have an activation time of one
  second, and provide at least 1 'charge'." "Glyphs are not spells, so they're not affected by bonuses
  that affect only spells." Spells under Glyph of Sacrifice or Essence "have no activation time"
  (`Spell.html`).
- **Exceptions**: "During Wintersday events, Hidden Rock is a glyph available for use in certain areas
  and has different properties than the standard glyphs."
- **Where the wiki is unsure**: nothing marked.

### 5.8 Form

- **Pages**: `Form.html`
- **What it is**: "Skill type. A Form is a type of skill type that temporarily transforms the user
  into a powerful figure with special abilities or qualities."
- **What kind of thing**: an effect on a body (the user's own), one slot (`Effect_stacking.html`: "one
  form at a time").
- **What it triggers at its end**: "When a form ends, any current actions are cancelled, i.e. auto
  attack and movement will cease and skills will stop activating and/or be removed from the skill
  queue."
- **How long it lasts and how it ends**: Dervish forms: "they can be maintained indefinitely, because
  they are disabled for 45 seconds after successful activation ... These forms change the appearance of
  the user. They will be removed when cutscenes start, but not recharged." (rows: "(10...74...90
  seconds.)", "This skill is disabled for 45 seconds.") Norn blessings: "Each form lasts for 60
  seconds, markedly improves health and armor, and transforms the user's skillbar into one appropriate
  for the form. Each can be manually ended by using the Totem of Man." Wintersday forms: "a fixed
  duration of 30 seconds and disable themselves for 60 seconds." "If you enter a cinematic while in a
  form, your form will be removed and will still need to be recharged."
- **Interactions**: "While in a form that replaces your skill bar, a Morale Boost will not recharge
  your Resurrection Signet." Dervish forms trigger on losing a Dervish enchantment (4.4). Celestial
  skill recharge does not apply while hidden by another skill bar "such as that provided by Ursan
  Blessing" (7.9).
- **Exceptions and anomalies**: "Bug. The Divine Halo, along with the effects from Lunatic Court Helm
  and Demonic Horns, can be seen while in a form." "The elite Shadow Form and Mist Form are the only
  player skills with the word 'form' in their names, but they are both enchantment spells, not forms."
  "The Norn blessings were changed into Forms as part of the August 7th, 2008 update."
- **Removal rule**: the page does not say whether a foe can remove a form.

### 5.9 Signet (as a source of lasting effects), Pet attack buff, Party Bonus

- **Pages**: `Signet.html`, `Pet_attack.html`, `Party_Bonus.html`, `Upkeep.html`
- **Signet**: "Skill type. A signet is a type of skill which has no energy or adrenaline cost, but
  comes with a high recharge or activation time or requires that certain conditions be met." The page
  states nothing on stacking or removal of the lasting effect a signet leaves. Rows quoted on
  `Upkeep.html` show signet effects that end by a count or an event: Signet of Stamina "You have
  +50...250...300 maximum Health. Ends if you hit with an attack."; Signet of Strength "Your attacks
  deal +5 damage. Ends after 1...13...16 attack[s]."; Signet of Illusions "Your next 1...3...3 spell[s]
  use your Illusion attribute instead of its normal attribute." Note: "Some signets with an activation
  time of less than 2 seconds cannot be canceled by moving after the skill begins warming up; however,
  you can still cancel them using the keyboard".
- **Pet attack buff**: "Skill type. A pet attack provides a buff on your animal companion, which
  activates on its next attack, unlike other attack skill types. The buff lasts ten seconds, which is
  not listed in skill descriptions. You must have a pet with you to activate them." Stacking: "You can
  only have one pet attack buff on your pet at a time." Interactions: "Successful Clumsiness will not
  remove the pet attack buff." "It is not possible to interrupt a pet attack by interrupting the owner,
  one needs to interrupt the pet directly". "The buff effect applied by Pet attacks is not considered
  an attack skill, and as such Strength and skills such as Anthem of Weariness do not trigger. However,
  activating a pet attack is considered as using an attack skill for the purpose of Zealous Anthem and
  Anthem of Fury, and pet attacks are melee attacks on the skillbar for the purpose of skills such as
  Defensive Stance or Deadly Paradox." "All damage from pet attacks ... benefit from the 33% damage
  boost of pets in PvE". "Anomaly. Using a pet attack while enchanted with Assassin's Remedy doesn't
  remove a condition."
- **Party Bonus**: "Skill type. This type of skill is activated for the entire party by one member
  using the relevant consumable, with two exceptions (Party Mode and Party Time!)." (9 skills.)
  Stacking: "This is one of the skill types where only one skill of the type can affect a creature at
  once. Should a new skill of the type be applied, the old is lost." Removal: "These skills have no
  other traits and effects from them cannot be removed."

---

## 6. Effects tied to a place or a created object

### 6.1 Ward spell

- **Pages**: `Ward.html` (`Ward_spell.html` is the same page)
- **What it is**: "Skill Type. A Ward spell is a type of spell that creates a long lasting, magical,
  area of effect centered at the caster's original position." (15 skills, 3 elite; supertype Spell.)
- **What kind of thing**: an effect on a place, which acts on the bodies standing in it.
- **Rules**: "Self-targeting and rangeless; the effect always appears at the caster's initial
  location." "The area of effect is in the area." "Always have an effect while active; some also have
  an end effect." "Affects either allies or foes, never both." "Like all spells, they Require energy.
  Have both an activation and recharge time. Suffer a 0.75 second aftercast delay."
- **Removal rule**: "wards cannot be removed once they take effect".
- **How it stacks**: the page does not say.
- **Interactions**: spirits are immune to wards (`Spirit.html`). In-game teacher quote: "A ward is a
  spell that affects a stationary area."
- **Exceptions**: "ward spells are no longer entirely defensive in nature."

### 6.2 Well spell

- **Pages**: `Well.html` (`Well_spell.html` is the same page)
- **What it is**: "Skill Type. A Well spell is a type of spell that exploits a corpse to cause an
  effect in the area around that corpse". (8 skills, 1 elite; supertype Spell.)
- **What kind of thing**: an effect on a place, bought with a corpse.
- **What it reads**: a nearby unexploited corpse.
- **Rules**: "Unique to the Necromancer profession." "Always exploits a corpse; the Area of Effect is
  in the area of the corpse." "Always have an effect while active; some also have an end effect."
  "Affects either allies or foes, never both." Teacher quote: "Using a corpse to conjure a well will
  'exploit' that corpse so that it may not be used to conjure additional wells or summon minions."
- **How it stacks**: "Overlapping wells of the same type do not stack."
- **Interactions**: "Degeneration from a well spell does not cause aggro and wells do not cause
  monsters to flee." "The Bloodstained armor bonus affects well spells as they are all corpse
  exploitation." Casting a well does not stop automatic health regeneration (8.2). Well of the Profane
  removes and bars enchantments (4.5). Well of Silence counters shouts and chants (5.2).
- **Removal rule**: the page does not say.

### 6.3 Trap

- **Pages**: `Trap.html`, `Snare.html`
- **What it is**: "Skill type. Trap is a skill type associated with the ranger profession. ... they are
  characteristically planted on the ground, and its effects will trigger if a foe walks in adjacent
  range of where it is placed. A trap is easily interruptible." (15 skills, 2 elite.)
- **What kind of thing**: an object in a place that waits for a trigger.
- **How long it lasts and how it ends**: "Except for Healing Spring, a trap always lasts for 90
  seconds, and will automatically trigger themselves once that time has passed. When this happens,
  they can still damage targets that are near the trap."
- **What triggers it**: a foe coming near: "Despite the area of effect of most, the trigger area for
  traps is slightly smaller than nearby range." (The body text says "adjacent range"; the note says
  "slightly smaller than nearby range".) "Healing Spring is the only trap that affects allies, and will
  always trigger as soon as the trap has been set".
- **What it changes**: "Most traps cause a small amount of damage and can inflict conditions towards
  nearby foes that trigger that trap." Example row (`Snare.html`): "Trap. (90 seconds.) Affects nearby
  foes. Inflicts Crippled condition (3...13...15 seconds). Easily interrupted."
- **Interactions**: "Any weapon upgrade that increases the duration of a condition will take effect
  when the trap triggers, not when it is set." Teacher quote: "anyone hitting you with an attack while
  you are trying to set a Trap will interrupt you". Trapper's Focus is a preparation that "affects
  only traps".
- **Stacking**: the page does not say.

### 6.4 Spirit

- **Pages**: `Spirit.html`, `Spirit_range.html`, `Summoned_creature.html`
- **What it is**: "Spirits are a type of summoned creature that are created by Rituals, certain
  monster skills, or that appear as a hostile creature during particular missions, quests, or in the
  Depths of Tyria."
- **What kind of thing**: a body in its own right, which carries an effect onto bodies in its range.
- **What it is immune to**: "Enchantments, hexes, the passive effects of other spirits, weapon spells,
  wards, and all conditions - except burning." "Cannot be targeted by hex or enchantment spells, even
  if those spells have an initial effect separate to the Hex or Enchantment that would otherwise
  affect them (i.e. Icy Veins or Magnetic Surge)." "All forms of healing, including Divine Favor."
  "Skills which cause the target to gain health will work on spirits, including Spirit's Gift and
  Spirit Boon Strike." "Skills with a healing component cannot target spirits, with the exception of
  Dismiss Condition, Empathic Removal, and Ghostmirror Light." Message: "Spell failed. Spirits are not
  affected by this spell."
- **What it is open to**: "Critical hits, since spirits tend to be lower level than their foes. They
  can cause critical hits, but they don't deal extra damage." "Can be affected by knock down."
  "Anti-summon skills; including Gaze of Fury and Signet of Binding." "Are affected by chant and shout
  skills unless they specifically state that 'Does not affect Spirits.'" "Can be affected by
  environment effects such as Fount Of Maguuma and Aura of the Bloodstone." "Are not infused against
  Spectral Agony."
- **Core properties**: "Non-fleshy." "Attacks deal armor-ignoring damage." "Spirits are allies, not
  party members; they are not affected by party skills such as 'Watch Yourself!'."
- **How it stacks**: three wordings on three pages:
  - `Spirit.html`: "Two allied spirits of the same type cannot exist within each other's (passive
    spirit) range; if a second spirit is summoned by any ally within the spirit's range, it will
    destroy and replace the first spirit, triggering any end effects of those spirits." Tablet quote:
    "The effects of different kinds of spirits, however, will stack together."
  - `Spirit_range.html`: "Two allied spirits created by the same skill cannot exist within each
    other's range; if a second spirit is summoned by any ally within the spirit's range, the oldest
    one will be destroyed. [verification requested]"
  - `Effect_stacking.html`: "Each Binding Ritual will result in the death of any allied spirit of the
    same type. Similarly, Nature Rituals will kill existing allied and enemy spirits of the same type."
- **How long it lasts and how it ends**: a lifespan set by the ritual (row example: "(30...54...60
  second lifespan)"); killed like a foe; destroyed by skills that say so; replaced as above. "some
  spirits cause effects when they die or are destroyed."
- **Range**: `Spirit.html`: "the effective radius of passive spirits is roughly 2.7 Danger Zone radii
  (approximate to Soul Reaping)." `Spirit_range.html`: "approximately 2.5 times the radius of the
  aggro bubble". Passive spirit exceptions: "Destruction and Preservation use in the area; Agony and
  Rejuvenation use earshot." Attack spirits: "ranged attacks with no costs or recharge time, an
  activation time of 2 seconds, and a range of 1.35 Danger Zone radii (the same range as Longbows)";
  "Like bows, their range is affected by their height relative to their target."
- **Values it holds**: "All spirits created by rituals have 31 energy (hostile spirits in Hard mode
  have 41 energy), independent of level and Spawning Power rank, and have four pips of energy
  regeneration. However, none of their attacks actually use energy." "In Normal mode, spirits have
  approximately level*20 health and approximately 2 + level*6 armor rating. In Hard mode, hostile
  spirits have 100 armor, and the armor of friendly spirits is unknown." (Table: level 1 armor 8,
  health 20; level 20 armor 122, health 400; level 26 armor 158, health 520. A second table by
  Spawning Power was not read.)
- **Interactions**: Tranquility shortens enchantments "on everyone in spirit range", Recovery shortens
  conditions (1.3). Skill rows read on the page: "Your spirits within earshot take 50% less damage and
  are immune to critical attacks."; "All friendly spirits within earshot gain +1 health regeneration
  for 3 seconds. All enemy spirits within earshot burn for 3 seconds."; "Gain control of target
  enemy-controlled spirit. 50% failure chance unless Spawning Power 5 or more." Summoned creature trait
  (`Summoned_creature.html`): "These creatures are flagged (by the game's mechanics) with a separate
  trait, called summoned creature." Banishing Strike "Deals double damage to summoned creatures."
- **Exceptions and anomalies**: "Spirits created outside of the player's range (e.g. created by a
  distant Hero) will not attack until they are viewed"; "Jack Frost is a unique spirit in that it is
  fleshy, vulnerable to hexes, has more health than a typical level 5 spirit"; "Spirits (including
  Binding rituals) receive +30% damage only from primary Rangers under the effects of There Can Be Only
  One ... which suggests that the game mechanics regards them as primary Rangers."; "Bug. Heroes in
  Guard Mode will target non-attacking spirits"; "Anomaly. Foes are able to discover the current
  location of spirit creator ..."; "Anomaly. Spirits will sometimes lose aggro ...". Summoned-trait
  conflicts: the spirits in Slavers' Exile are flagged summoned though not summoned; the Ebon Vanguard
  Assassin "is not considered by the game as a summoned creature. However, it will still trigger
  Spirit's Gift, Explosive Growth, and Boon of Creation."
- **Where the wiki is unsure**: health and armor: "This info is a temporary placemarker in place of
  official information. Use at your own discretion. Caveat lector."; "approximately"; "the armor of
  friendly spirits is unknown"; "[verification requested]" on the replacement rule; 2.7 against 2.5
  radii for spirit range.

### 6.5 Ritual: Binding ritual, Nature ritual, Ebon Vanguard ritual

- **Pages**: `Ritual.html`, `Binding_ritual.html`, `Nature_ritual.html`, `Ebon_Vanguard_Ritual.html`
- **What it is**: "A ritual is a type of skill that summons a spirit. Rituals characteristically have
  a long activation time and recharge time." (75 skills, 10 elite.) Three types: Nature rituals
  (Rangers), Binding rituals (Ritualists), and "a single Ebon Vanguard ritual (Winds) ... It has an
  appearance of a Nature Ritual, but functions like a Binding Ritual."
- **What kind of thing**: a property of a skill; the effect it makes is carried by a spirit (6.4).
- **Who is affected**: Binding: "Unlike Nature rituals, binding rituals affect either allies or foes,
  but not both." Nature: "These skills summon a spirit that provides a global effect to all those in
  its area of effect ... Unlike Binding Rituals, Nature Rituals affect everyone in their range, enemies
  and allies alike." Ebon Vanguard: "always only affect enemies in their range, similar to passive
  Binding Rituals."
- **Binding ritual rules**: "Binding rituals are not spells; they are not affected by Fast Casting,
  weapon upgrades affecting activation or recharge times, or other effects that work only on spells."
  "Expertise will reduce the cost of binding rituals." "Spawning Power will increase the health of
  spirits created with binding rituals." Creation: "When a spirit is created, it has an about 1 second
  spawning animation after the binding ritual is complete. For passive spirits, this is merely an
  animation and does not delay the spirit's effects. During the animation, spirits do exist for the
  purpose of skills requiring a spirit. Attacking spirits will not attack during this time." "All
  attacks used by spirits can be blocked, have projectile range equal to that of a longbow or a
  flatbow, are affected by height and deal untyped armor-ignoring damage." Two looks: attack spirits
  and passive spirits.
- **How it stacks**: see 6.4.
- **History the page records** (`Nature_ritual.html`): "At the original release of Prophecies, a nature
  ritual approximated an environment effect that was cast by a player and lasted for the ritual's
  duration. Only one nature ritual could be in effect at a time, with the most recently cast ritual
  replacing any earlier one." Changed in "the August 25th, 2005 update".
- **Where the wiki is unsure**: nature ritual range "roughly the same distance used by Soul Reaping or
  2.5 times the radius of the Danger Zone".

### 6.6 Item spell (ashes) and Bundle

- **Pages**: `Item_spell.html` (`Ashes.html` and `Urn.html` are the same page), `Bundle.html`
  (`Bundle_skill.html` is the same page), `Effect_stacking.html`
- **What it is**: "Skill type. An item spell is a skill that creates a bundle, represented by an urn,
  that is held in the caster's hands. They cause an effect while held and/or when dropped." (19 skills,
  7 elite; supertype Spell.) Bundle: "A bundle is a large object that a character holds in both hands."
- **What kind of thing**: an effect on a body that exists while an object is held, with an event when
  it is dropped.
- **What it changes while held** (`Bundle.html`): "Your weapons are disabled: you cannot use them to
  attack (nor use attack skills) and you do not gain any of their benefits. For example, you lose the
  energy bonuses of focuses, the armor rating of shields, and the reduced spell recharge time of
  staves." "Some bundles (not item spells) reduce movement speed." "Ashes have similar characteristics
  as bundles, except holding ashes does not impose a 25% penalty to movement speed." Plus the item
  spell's own effect.
- **How it stacks**: "You can only hold one bundle at a time." "Characters can only hold one bundle at
  a time, so each new casting of an Item Spell causes the first urn to be dropped (triggering the when
  dropped effects)."
- **How long it lasts and how it ends**: "When the duration of an item spell ends or the holder dies
  or casts another item spell, the ashes being held will automatically drop and trigger its drop effect
  (if it has one)." Ways to drop (`Bundle.html`): "Pressing the Drop Item button. Pressing the target
  lock button on the Hero Panel. Switching between weapon sets. Picking up another bundle or casting
  another item spell. Shadow stepping. The bundle is dropped before, not after, the step." Involuntary:
  "When the item spell's duration expires. After dying. When entering another zone." "Many bundles,
  including all those generated by item spells, are destroyed when dropped".
- **Interactions**: "Although shadow stepping forces the caster to drop their bundle, teleportation
  does not." "Herald's Insignias add +10 armor when a character is holding an item." "any change in
  movement speed from carrying a bundle stacks with any other speed effects." "Weapon spells still
  affect those holding bundles" (5.5). "Some Ritualist skills have an effect based on whether the
  caster or allies is holding a bundle." Item spells that change durations: Vocal Was Sogolon, Anguished
  Was Lingwah, Pure Was Li Ming (1.3). "A few bundles found in missions behave similarly to item
  spells. For example, the Urn of Saint Viktor has a drop effect." Holding specific bundles can
  trigger environment effects (7.1).
- **Exceptions and anomalies**: "Bug. If you die while holding ashes, your maximum energy will be
  treated as if you are still holding them. On very rare occasions, this can also happen after dropping
  the ashes normally. Both problems can be reset by dying again or rezoning." "Anomaly. While carrying
  a bundle and moving, switching to a different item set will not halt movement but switching to the
  current weapon set or pressing the Drop Item button will." Trivia: "Before April 25, 2006, enemy AI
  focused aggro on anyone carrying a bundle."
- **Removal rule (by a foe)**: the pages do not say.

---

## 7. Effects not from a skill bar

### 7.1 Environment effect, and Flux

- **Pages**: `Environment_effect.html` (`Environment_skill.html` is the same page; intro and section
  headings read, the lists not row by row), `Flux.html` (intro only), `Condition.html`
- **What it is**: "An environment effect is a type of skill that is triggered rather than activated;
  it cannot be learned or used by any creature. Triggers include certain types of terrain, proximity
  to an NPC, certain locations, and holding specific bundles. Some environmental effects vary,
  depending on the area of mission".
- **What kind of thing**: an effect on a body that a place, a neighbour or a held object puts there.
- **Removal rule**: "Environmental effects are shown with a green border in the effects monitor ...
  They cannot be removed and can only be prevented by avoiding the relevant trigger."
- **Sections of the page**: "List of environmental effects"; "List of disguise-like effects" - "These
  effects are applied to the characters in certain areas, mostly during the special events. They
  change skill bars, max health, max energy, attributes and energy regeneration."; "List of title-like
  effects" - "Like the titles, these effects are tied to a character rather than a specific location.
  The buffs they grant may or may not affect other party members."; "List of environmental skills"
  (first row: Battle Cry "Spell. (60 seconds.) Players in range move 25% faster, attack 15% faster,
  and recharge skills 33% faster.").
- **Interactions**: can inflict conditions (2.1: lava, swamps). Spirits "Can be affected by
  environment effects such as Fount Of Maguuma and Aura of the Bloodstone." Fount Of Maguuma can raise
  regeneration to 0 or more (8.2). Flux: "Flux effects affect all PvP areas."; `Flux.html`: "Flux is an
  environment effect present in Player versus Player areas that changes on the first of every month at
  07:00 UTC ... Flux affects player characters and NPCs that are party members".
- **Stacking, duration, caps**: the page does not say.

### 7.2 Passive monster skill

- **Pages**: `Passive_skill.html`, `Burning_Immunity.html`, `Immunity_to_Critical_Hits.html` (fetched,
  not read), `Monster_skill.html`
- **What it is**: `Passive_skill.html` in full: "Unseen, allways active monster buffs."
  `Burning_Immunity.html`: "This skill is a passive monster skill, which means it is always in effect."
- **What kind of thing**: an effect on a body that is always on.
- **Other fields**: the pages do not say. Example named on `Monster_skill.html`: Stun Immunity.

### 7.3 Blessing

- **Pages**: `Blessing.html`, `Unnatural_Resistance.html`, `Chaotic_Ward.html`
- **What it is**: "Skill Type. Blessings are often a special temporary skill bonus granted by an NPC."
  (48 skills.) Granted by avatars of gods, Luxon and Kurzick Priests, and the Nightfall and Eye of the
  North shrine NPCs, "typically requiring a payment in gold".
- **What kind of thing**: an effect on a body, bought from an NPC.
- **Removal rule**: "Blessings cannot be removed or abused by foes; they do not satisfy the while
  enchanted requirement of upgrade components or skills."
- **How it stacks**: "Blessings of the same type do not stack." But: "You can acquire both blessings in
  contested zones (i.e. currently crossed by the Kurzick-Luxon border), resulting in +50 maximum health
  and +6 health regeneration."
- **How long it lasts and how it ends**: "They end when you zone, but not when you die." "Blessings
  granted by avatars of the gods last 20 minutes except for Holy Blessing."
- **Who gets it**: "Most blessings are only applied to individual player characters; the exceptions
  are Holy Blessing and the Morale Boost from 'To courage'. Holy Blessing is also applied to all living
  party members (i.e. all heroes, henchmen, and player characters). The Morale Boost from 'To courage'
  is also applied to all party members (living or dead); however, the Morale Boost from Favor of the
  Gods in Factions and Nightfall is not granted to all party members."
- **What it changes** (rows read): Holy Blessing "You have +25 maximum Health and +3 Health
  regeneration." (50 gold); Morale Boost "All party members (living or dead) gain a 2% morale boost and
  their skills are recharged. (Not technically a blessing.)" (100); Blessing of the Kurzicks / Luxons
  "You have +25 maximum Health and +3 Health regeneration. You gain ... faction for hunting in this
  area. Boss creatures provide bonus faction." (100); Favor of the Gods "You gain a 2% morale boost.
  (Your skills are also recharged. Not technically a blessing.)" (75); Battle Fervor "For 20 minutes,
  you attack 10% faster."; Warrior's Might "your attacks have +10% armor penetration"; Disciple of Fire
  "your Fire Magic attribute is raised by 1"; Warrior of Balthazar "all your Warrior attributes are
  raised by 1"; Aura of Light "you have +1 health regeneration"; Cloak of Faith "you have +10 armor";
  Unnatural Resistance "Conditions you receive end 20% sooner"; Chaotic Ward "Hexes cast on you end 20%
  sooner". The rows after "Dark Aura" (rest of Grenth, Lyssa, Melandru, Lunar Fortune, Unseen Ones)
  were not read.
- **Interactions**: "Using Avatar Blessings, it is possible to have rank 1 of any attribute regardless
  of your profession and whether or not your account has access to it." "Although kill-counts accrue
  separately for each bounty, you will lose the faction benefits from one when you turn in the points
  from the other."
- **Where the wiki is unsure**: `Bounty-like_blessing.html` gives the Kurzick / Luxon blessing as "a
  bonus of 100 health and one pip of health regeneration", against "+25 maximum Health and +3 Health
  regeneration" here. The two pages disagree.

### 7.4 Bounty, and bounty-like blessing

- **Pages**: `Bounty.html`, `Bounty-like_blessing.html`
- **What it is**: "Bounties are blessings that you can get in Guild Wars Nightfall from certain NPCs
  found at most resurrection shrines in the campaign. They supply you with double experience (in
  normal mode) and a certain amount of title points (for Sunspear/Lightbringer titles) per kill of a
  special type of creature in the area." Bounty-like: "effects that share characteristics of Nightfall
  bounties ... these effects grant your character reputation or faction points for each foe killed;
  unlike bounties, the benefits do not depend on the type of creature and do not grant additional
  experience."
- **What kind of thing**: an effect on a body that turns kills into points.
- **What it reads**: the family or army of the creature killed (Corsair Bounty "Army: Corsairs", Giant
  Hunt "Family: Giants", Insect Hunt "Family: Insects and Family: Arachnids", Undead Hunt "Army:
  Undead", Demon Hunt "Family: Demons", and so on); the player's title rank; normal or hard mode; the
  running kill count (boss bonus).
- **What it changes**: Sunspear points per kill by region: normal / hard: Istan "13" / 4 (the scraped
  cell reads "13"; it is most likely 1 followed by footnote mark 3, the footnote being "4 points during
  A Land of Heroes", but the scrape does not separate them); Kourna 4 / 4; Vabbi 7 / 8; The Desolation
  7 / 8. Lightbringer points normal / hard: Kourna 1 / 4; Vabbi 2 / 6; The Desolation 2 /
  6; Realm of Torment 2 / 6; Domain of Anguish 2 / 8. Boss bonus caps 100 to 200. Bounty-like: Kurzick
  / Luxon faction "10 points in normal mode and 20 in hard mode", boss bonus cap 125 / 250, targets
  "Level 20+ creatures (excluding animals and summoned creatures)"; Eye of the North reputation per
  kill "1 3 4 5" normal, "2 4 5 6" hard by blessing rank, targets "Level 15+ creatures"; boss bonus by
  total kills: 0-49: 50 / 75; 50-99: 100 / 150; 100-149: 150 / 225; 150-199: 200 / 300; 200-249: 250 /
  375; 250+: 300 / 450.
- **Limits and caps**: "You only get title points for the first time you kill each enemy. If an enemy
  you already killed becomes resurrected, you will not gain title points for killing it again."
  Rank caps: "In normal mode, bounties in that region are no longer available once your character
  achieves the listed rank." (Istan: Sunspear Commander (6); others: Sunspear Castellan (8).)
- **Duration, stacking, removal**: as blessings (7.3); these pages add nothing.
- **Exceptions and anomalies**: "Anomaly. Lightbringer Bounty is not available after having achieved
  Lightbringer rank 1 until you talk to the Seeker of Whispers".
- **Where the wiki is unsure**: the icon's runic word: "Its meaning and significance are unknown."

### 7.5 Title effect

- **Pages**: `Title_effect.html`, `Environment_effect.html`, `Weakness.html`
- **What it is**: "Skill type. This type of skill is unique in that they are activated not from the
  skill bar, but by selecting the corresponding title to be displayed. Once selected, they grant a
  passive effect that cannot be removed." (5 skills.)
- **What kind of thing**: an effect on a body, chosen by the player, always on.
- **How it stacks**: "Only one can be active at a time as it is only possible to pick one title to
  display".
- **Who gets it**: "they will not only affect its activator but also all their heroes."
- **What it reads**: "titles are all tied to their respective title tracks, rather than profession
  attribute rank."; the area or the foe's kind.
- **What it changes** (rows): Edification "You have +5...15 maximum Energy in Asura territory."; Heart
  of the Norn "You have +50...100 maximum Health in Norn territory."; Lightbringer "For each rank of
  Lightbringer, you deal 5% more damage to and have +1 damage reduction against Abaddon and his demonic
  servants."; Rebel Yell "You have +5...10 armor against Charr. You gain +25...100% adrenaline when you
  hit a Charr. You gain 2 Energy when you kill a Charr."; Stout-Hearted "Whenever you use a skill
  against a Destroyer, it takes 5...15 damage and you gain 5...15 Health."
- **Removal rule**: "cannot be removed".
- **Interactions**: Weakness does not lower title-based skills (2.11).

### 7.6 Disguise

- **Pages**: `Disguise.html` (`Disguise_skill.html` is the same page), `Disguised.html`
- **What it is**: "Skill type. A disguise always changes the appearance of characters, using a new
  model, just as Forms. There are two types of disguises, those that only changes appearance and those
  that also alters the abilities of characters into that of a different creature. The latter may
  involve new skill bars, max health, max energy, attributes, and energy regeneration." (71 skills.)
- **What kind of thing**: an effect on a body.
- **How it stacks**: "Attempting to use a tonic whilst disguised will cause the message 'This item
  cannot be used if you are already disguised.' to be displayed."
- **How long it lasts**: Disguised (the tonic effect): "Has a duration of 50 minutes." Others: the
  page does not say.
- **Interactions**: "A majority of disguises are obtained from Tonics." "Rearranging the alternative
  skills gained while disguised will rearrange your own skill bar once you exit that disguise."
  Temporary skills come with the fixed build of a disguise (`Monster_skill.html`).
- **Exceptions and anomalies**: "Desert Wurm is labelled as a disguise, but functions like a form in
  that it changes the user's attributes and abilities. Inconsistently, Siege Devourer, which behaves
  similarly, is considered a form." "Bug. The Divine Halo ... can be seen while in a disguise."
- **Removal rule**: the page does not say.

### 7.7 Consumable effect

- **Pages**: `Consumable_effect.html` (intro and first rows read)
- **What it is**: "A consumable effect is the temporary benefit from using a consumable item."
- **What kind of thing**: an effect on a body from an item.
- **What it changes** (rows read): Alkar's Concoction "Skill. You may only use Alkar's Concoction once
  every minute."; Armor of Salvation "Skill. You receive immunity to 50% of critical hits, +10 armor,
  +1 Health regeneration, and damage dealt to you is reduced by 5 for the next 30 minutes."
- **Stacking, removal**: the page does not say. See Party Bonus (5.9) for the party-wide kind.

### 7.8 Morale boost and death penalty (met, not read)

`Blessing.html` and `Form.html` mention Morale Boost as something a body holds ("a 2% morale boost and
their skills are recharged"). The pages for it were not read; see section 10.

### 7.9 Celestial skill

- **Pages**: `Celestial_skill.html`
- **What it is**: "Celestial skills can be temporarily acquired by player characters and henchmen in
  the Imperial Sanctum mission, Raisu Palace mission and explorable area. They are acquired by talking
  to the dragon Kuunavang. The skill differs between primary professions."
- **What kind of thing**: a temporary skill on a body's bar.
- **Exceptions and anomalies**: "Anomaly. Celestial skills' descriptions omit that they can only be
  recharged when gaining a Morale Boost." "Bug. The Celestial skill recharge gained from Morale Boosts
  will not take effect if the Celestial skill is hidden by another skill bar, such as that provided by
  Ursan Blessing."

---

## 8. The values these effects move most often

### 8.1 Health degeneration

- **Pages**: `Health_degeneration.html` (prose and notes; skill tables not read), `Degeneration.html`
  (disambiguation: health degeneration, energy degeneration)
- **What it is**: "Health degeneration is the constant loss of a creature's health caused by various
  effects, notably conditions and hexes."
- **What kind of thing**: a value a body holds (a rate).
- **How it stacks**: "All effects that cause health degeneration stack and are negated 1:1 by health
  regeneration."
- **What it changes**: "each pip represents a loss of two health per second."
- **Limits and caps**: "The maximum degeneration is capped at 10 pips (i.e. a net loss of 20 health per
  second)."
- **Sources**: conditions: Bleeding 3, Burning 7, Disease 4, Poison 4 ("Four of the ten conditions
  cause health degeneration."). Other: "Weapons with a Vampiric or Vampiric strength modifier cause 1
  pip of degeneration each." "Minions have inherent health degeneration." "Drink from the Chalice of
  Corruption causes your character to suffer 2 pips of degeneration until the quest is resolved."
- **Interactions**: "Characters suffering health degeneration do not automatically regenerate health."
  "degeneration does not count as damage" (`Health_regeneration.html`).
- **Anomaly**: "The descriptions of the majority of skills causing health degeneration use the double
  negative phrasing of -[n] health degeneration rather than the more technically correct, -[n] health
  regeneration."

### 8.2 Health regeneration

- **Pages**: `Health_regeneration.html` (prose and notes; tables not read), `Regeneration.html`
  (disambiguation)
- **What it is**: "Health regeneration represents the ability of characters and NPCs to rebuild their
  health over time. ... each arrow means 2 health per second."
- **Limits and caps / order**: "Regeneration caps at +10 and degeneration at -10. For example, if you
  under the effects of a skill that grants +6 regeneration and another that offers +5, your total
  regeneration will be limited to +10. However, the cap is applied after all calculations are made, so
  if, in the same example, you are hexed for -3 degeneration, your net regeneration will be +8 (= +6 +
  5 -3)."
- **Interactions**: "Health regeneration does not count as healing and degeneration does not count as
  damage, so they do not trigger effects from skills that depend on direct health gains or damage
  losses."
- **Automatic regeneration**: "Both playing characters and most NPCs will receive health regeneration
  when not in active combat." "Players are considered 'not in active combat', while not currently
  losing health nor attacking or targeting spells or signets on enemies or having signets and spells
  targeted on them." "Sacrificing health will end automatic regeneration." "Carrying a weapon with a
  vampiric property will prevent automatic regeneration if no other effect counteracts the health
  loss." "Effects that increase health regeneration can offset conditions that cause health
  degeneration. If the balance of all such conditions is +0 or better, you will gain automatic
  regeneration." "Being targeted by enemy spells or signets will end your automatic health regeneration
  even if the skills are not successfully activated e.g. cancelled." "Receiving non-zero damage, or
  attacking or activating a skill that targets an enemy will end automatic regeneration." "Activating
  shouts on enemies or PBAoE spells (e.g. Shockwave) or well spells will not stop your automatic health
  regeneration." "For player characters, automatic health regeneration begins with 1 pip of
  regeneration after a few seconds and will increase every few seconds to a max of 7 pips of
  regeneration (i.e. 14 health per second). This adds to any existing regeneration". "For NPCs,
  regeneration exists in a per-case basis."
- **Where the wiki is unsure**: "after a few seconds", "every few seconds" - no numbers.

### 8.3 Pip

- **Pages**: `Pip.html`
- "Health Bar: Each pip denotes 2 Health gained or lost each second (maximum 10 pips)." "Energy Bar:
  Each pip denotes 1 Energy gained or lost every 3 seconds (maximum 10 pips)." "Upkeep: A resource cost
  that reduces a player's energy regeneration rate by 1 pip." "Capture Points: Each pip denotes a 1
  player advantage or disadvantage at the capture point (maximum 4 pips)."

---

## 9. Cross-cutting rules

Each line is a rule met on the pages above that is not about one mechanic.

1. **Removal is newest first.** "the most recently applied effect is always the first one to be
   removed ... This also applies to effects that remove all effects of a certain type" (`Effect.html`).
   Removing all is a sequence of single removals, each seen by whatever listens (Meditation example).
   Upkeep that cannot be paid drops "the most recent maintained enchantments" first (`Upkeep.html`).
2. **Calculation is oldest first, usually.** "the effect that was first placed on the target in
   question is usually the first effect to be calculated" (`Effect.html`), with stated exceptions
   (Protective Spirit and Frenzy). Duration modifiers follow the same order of application, and an
   equipped weapon mod takes its place in that order at the moment it is equipped (`Enchanting.html`).
3. **Renewal is not an end.** "A skill that renews (itself or by recasting it) does not end"; a renewed
   effect "becomes the newest effect" (`Renewal_effect.html`). End effects "usually trigger on all ends
   except renewal" (`Effect.html`). Named exceptions: Illusion of Pain (PvP), "Can't Touch This!", "I Am
   the Strongest!".
4. **Reapplying keeps the better of the two.** Enchantment: lower new values wait until the old one
   expires; same or higher values replace (`Enchantment.html`). Condition: keeps the original time
   "unless the reapplied duration is greater than the remaining amount of time" (`Condition.html`).
   General: "the most recent or the most powerful application takes precedence" (`Effect_stacking.html`).
5. **One-slot kinds.** "one stance, one preparation, one party bonus, one glyph, one weapon spell, and
   one form at a time. Activating a new one of the same type will override any existing ones." Also one
   pet attack buff per pet, one bundle per body, one displayed title, one disguise.
   `Skill_type.html`: "Some skill types share a slot on the list of skills a creature is under effect
   of".
6. **Replacement order inside a slot.** Stance: "the original stance ends just before the new stance
   takes effect." Preparation: "removed after the cast of a replacement preparation, but before the new
   preparation activates." Glyph: the old glyph's effects "will still apply to the new glyph" for Glyph
   of Elemental Power and Glyph of Energy. Bundle: "dropped before, not after, the step". Teardown:
   "The Dervish enchantment is removed before the teardown skill's effects take place." Glyph: "Glyph
   effects always occur before the effect of the spell".
7. **What a foe cannot remove.** Weapon spells ("cannot be removed"), echoes ("cannot be removed
   (ending only on expiration or death)"), preparations ("cannot be removed by foes"), glyphs ("cannot
   be removed by foes once they have been activated"), wards ("cannot be removed once they take
   effect"), environment effects ("cannot be removed"), blessings ("cannot be removed or abused by
   foes"), party bonuses ("cannot be removed"), title effects ("cannot be removed"). Removable by
   skills: conditions, hexes, enchantments, stances; spirits can be killed.
8. **Multiplicative stacking.** "Random chances stack multiplicatively"; "Attack speed and movement
   speed stack multiplicatively"; "Percentage modifiers stacking multiplicatively tend to be the rule
   rather than the exception".
9. **Caps apply to the sum, after all terms.** Regeneration: "the cap is applied after all calculations
   are made" (+6 +5 -3 = +8). The effect-caps table (1.2). "In most cases, this cap can be exceeded by
   a single source", except where the table says the cap also binds single effects (regeneration,
   attribute, maximum health minimum of 1).
10. **Non-stacking equipment.** "The strongest non-stacking bonus takes precedence over the others, but
    all the penalties are applied."
11. **Rounding of durations.** "rounded to a whole number of seconds ... the rounding method for most
    effects is half to even" (`Duration.html`). Of Enchanting adds "at least one second".
12. **Conditions do not scale; hexes do.** "Conditions ... always have the same effect regardless of
    how they were applied."
13. **Regeneration and degeneration are neither healing nor damage** (`Health_regeneration.html`); Deep
    Wound's healing cut does not touch them (`Deep_Wound.html`).
14. **Kinds are nested.** "subtypes will be affected by skills that affect skills with a skill type
    higher up in the hierarchy" (`Skill_type.html`). Blessings are not enchantments; weapon spells are
    not enchantments; glyphs and binding rituals are not spells; pet attack buffs are not attack
    skills and not shouts.
15. **Who can be affected at all.** Fleshy decides Bleeding, Disease, Poison. Spirits take no
    enchantment, hex, weapon spell, ward, other spirits' passive effects, healing, or condition except
    Burning; they do take shouts, chants, knock down and environment effects. Allies are not party
    members: party skills skip spirits.
16. **Effects that end with someone else.** Maintained enchantments and "some hexes that affect the
    caster (e.g. Life Transfer)" end when the caster dies; every effect ends when the affected creature
    dies (`Effect.html`), except blessings, which "end when you zone, but not when you die".
17. **Event order** (`Event_stack.html`): "In general, the order in which an event occurs directly
    relates to the order it resolves." "Fragility deals damage after the application and removal of
    conditions." "Spirit Bond triggers on the original damage amount before Protective Spirit reduces
    the damage." The page is marked incomplete.
18. **All effects are skills inside the game.** "All effects are internally implemented as skills, with
    the possible exception of the hard mode icon."

---

## 10. Mechanics found but not read

Pages that exist in the scrape, were met through links or lists, and were not read (or only their
existence was checked):

- `Event_stack.html` was read (it is short); the pages it points to were not: "Order of damage
  modifiers", "Armor calculation".
- `Morale.html`, `Morale_boost.html`, `Death_Penalty.html` - morale boost and death penalty as things a
  body holds.
- `Knockdown.html` and its aliases, `Interrupt.html`, `Disable.html` / `Disabled.html` - knock down,
  interruption, skill disabling.
- `Hard_mode.html` - the hard mode icon the Effect page calls a possible non-skill effect.
- `Health_bar.html` (fetched, not read) - the bar's colours and markers for conditions, hexes,
  enchantments and weapon spells.
- `Item_stacking.html` - the other meaning of "stacking".
- `Anthem.html`, `Monster_skill.html` (lists), `Elite_skill.html` (below the intro), `Skill.html`
  (below the intro), `Spell.html` (below the mechanics section), `Immunity_to_Critical_Hits.html`.
- `Minion.html`, `Summoned_creature.html` beyond its notes - minions' inherent degeneration.
- `Area_of_effect.html`, `Touch_range.html`, `Earshot`-type range pages - the ranges effects use.
- `Tonic.html`, `Consumable.html`, `Consumables.html` - the items behind disguises and party bonuses.
- The per-skill pages of every effect named above (for example `Lyssa's_Aura.html`, fetched but not
  read; each spirit's page `Spirit_of_*.html`; each refrain and finale; each blessing other than
  Unnatural Resistance and Chaotic Ward; Plague Signet, Archer's Signet, Mark of Insecurity, Tranquility,
  Air of Disenchantment, Peace and Harmony, Tainted Flesh, Well of the Profane, Shadow Shroud).
- The test result linked from `Condition.html` for the "about 12 hours" maximum - a link to a user or
  talk page not followed.
- Energy degeneration, overcast / exhaustion, adrenaline - named on these pages, belonging elsewhere.
- Long tables inside read pages that were not read row by row: `Condition_Removal.html`,
  `Hex_removal.html`, `Enchantment_removal.html`, `End_effect.html` ("Skills with end effects"),
  `Initial_effect.html` and `Removal_effect.html` (names read, descriptions not), `Stance.html`,
  `Shout.html`, `Chant.html`, `Signet.html`, `Weapon_spell.html`, `Binding_ritual.html`,
  `Nature_ritual.html`, `Trap.html`, `Item_spell.html`, `Glyph.html`, `Preparation.html`, `Form.html`,
  `Flash_enchantment.html`, `Environment_effect.html` (all four lists), `Blessing.html` (after Dark
  Aura), `Consumable_effect.html` (after the second row), `Health_degeneration.html`,
  `Health_regeneration.html`, `Spirit_range.html`, `Spirit.html` (hostile NPC list, Spawning Power
  health table), `Touch_skill.html`, `Bleeding.html` to `Weakness.html` ("Skills that cause ..." and
  "Related skills" tables).

## 11. Pages given that do not exist under the given name

| Asked for | In the scrape |
|---|---|
| `Flash_Enchantment` | no such file; read `Flash_enchantment.html` |
| `Refrain` | no such file and no page for the family; it is described in `Echo_(skill_type).html` and `Renewal_effect.html` |
| `Weapon_Spell` | no such file; read `Weapon_spell.html` |
| `Binding_Ritual` | no such file; read `Binding_ritual.html` |
| `Nature_Ritual` | no such file; read `Nature_ritual.html` |
| `Item_Spell` | no such file; read `Item_spell.html` |
| `Condition_removal` | no such file; read `Condition_Removal.html` |
| `Echo` | exists, but is the Mesmer elite skill; the skill type is `Echo_(skill_type).html` |
| `Maintained_enchantment` | exists, and is a copy of `Enchantment.html`; the mechanic is on `Upkeep.html` |
| `Stacking` | exists, a disambiguation page only |
| `Finale` (followed from Echo) | exists, but is about festival finales, not the skill family |
