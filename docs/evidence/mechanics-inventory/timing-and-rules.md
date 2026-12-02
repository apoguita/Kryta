# Rules of timing, order and skill use - an inventory from the Guild Wars Wiki scrape

Source: `https://github.com/frenkey-derp/scraped_wiki`, folder `pages/`. Every entry names the page
file(s) it was read from. Quoted text is the page's own wording. "The page does not say" means the
page read does not state it. Nothing here is from memory. Fractions the scrape renders as HTML
entities are written out (1/4, 1/2, 3/4, 1/3). `[sic]` marks are the wiki's own.

Field labels used in every entry:
Is / Kind / Reads / Changes / Lasts-ends / Stacks / Triggers / Limits / Interactions / Exceptions /
Unsure.

---------------------------------------------------------------------------------------------------

## PART 1 - SKILL USE: COSTS, TIMING, QUEUE

### 1. Skill (the basic unit) and its properties
Pages: `Skill.html`.

- Is: "Skills are the basic gameplay unit in Guild Wars." "In staging areas, a player can choose to
  equip skills in their skill bar, to a maximum of 8 skills (including at most one elite skill) at a
  time."
- Kind: a property set of a skill (the page lists the properties every skill has).
- Reads: "Universal properties - All skills have these two properties: Skill type - The skill's
  category. Some effects are only triggered by specific skill types. Skills of the same type share
  mechanics. Linked profession, campaign, and attribute - ... A skill's effectiveness scales with the
  number of points the player puts into its linked attribute. Exceptions: most PvE-only skills are
  linked to a title track instead of an attribute, and some skills have no attribute."
- Changes (the property list, quoted):
  - "Activation time - How long the skill takes, in seconds, to activate. Shouts, stances, and a few
    other types lack activation times. Some skills affect other skills' activation time, and some
    weapons and offhands can halve activation time. Also referred to as 'warmup'."
  - "Recharge time - The time it takes for a skill to become ready to use again once activated (even
    if interrupted, although when a skill fails, it does not need to recharge). Some skills, notably
    Adrenal skills, have no recharge time. Some skills affect other skills' recharge time, and some
    upgrade components and staves can halve recharge times of spells."
  - "Energy cost - The amount of energy required to activate the skill. The energy is spent when the
    skill starts activation. Energy costs are 5, 10, 15 or 25 (a few skills cost 1, but have a
    sacrifice cost as well). Signets and adrenal skills have no energy cost, as do many festival
    skills, celestial skills, and monster skills."
  - "Adrenaline cost - An alternate cost used by some Warrior, Paragon, and Dervish skills instead of
    energy. Each adrenal skill has an independent adrenaline pool, filled one stroke at a time by
    attacking. When an adrenal skill is used, its pool is emptied and all other skills' pools
    decrease by one strike."
  - "Upkeep - Each enchantment with upkeep costs 1 pip of energy regeneration to maintain. It's
    possible to get negative regeneration this way. If a player can't support the cost anymore, the
    most recent enchantments get canceled until they can."
  - "Sacrifice - A cost in health, measured as a percentage of maximum health. Players can kill
    themselves by sacrifice."
  - "Overcast - Each use of a relevant skill temporarily reduces the user's maximum energy by 5 or
    10. Over-use can result in the character having a negative amount of energy."
  - "Elite status - ... A player can only equip one elite skill at a time (except when having used a
    Signet of Capture, and before changing zone; when a player zones, all elite skills except the
    rightmost one are removed)."
  - "PvE or PvP distinguished - Some skills cannot be used in PvP; you can only equip three of these
    PvE skills at a time. Other skills have split versions for PvE and PvP, and update automatically
    when in each respective zone."
- Lasts-ends / Stacks: the page does not say.
- Triggers: "The energy is spent when the skill starts activation."
- Limits: 8 skills on a bar; at most one elite; at most three PvE-only skills.
- Interactions: acquisition and unlocking - a skill has one of four states: "Locked and unknown to
  both the account, and to any character (initial state). Locked for the account, but known to the
  current character (PvE-only skills). Unlocked for the account, but unknown to the current
  character (PvE characters only). Unlocked and known to both the account, and the current
  character." "When a skill is unlocked on an account, it can be used by all PvP-only characters and
  heroes of the account."
- Exceptions: see above ("a few skills cost 1").
- Unsure: nothing marked.

### 2. Skill bar
Pages: `Skill_bar.html` (the scrape serves the "User interface" page under this name; so does
`Compass.html`).

- Is: "The skill bar is a part of the user interface that displays skill icons of the skills
  currently equipped. The skill slots are numbered from 1 to 8 ... If no skill is equipped in a
  slot, it will be shown as a blank. Skills that are being used or queued will pulse."
- Kind: a value a body holds (its list of 8 skill slots).
- Reads / Changes: "The skills on the skill bar can only be modified in a town or outpost, though
  their order can be changed at any time by opening the Skills and Attributes Panel."
- Other fields: the page does not say.
- Related (same page): "Effects monitor - displays skill icons for all effects that the player
  character is currently affected by, e.g. enchantments, hexes, conditions or environmental
  effects. Below each icon is a small bar which indicates how long the effect will last." "Skill
  monitor - shows the usage of skills by the current target ... During activation, this bar is shown
  in green color. It will turn yellow upon completion or purple if the skill is interrupted."
  "Upkeep monitor - ... Double-clicking an icon will dismiss the enchantment." "Energy bar - ... One
  pip of regeneration is equivalent to 0.33 energy per second. ... although a character can have
  negative energy, the energy bar will not display energy values under 0."

### 3. Elite skill
Pages: `Elite_skill.html`.

- Is: "Elite skills are skill types that have been specially designated by the designers as being
  more significant than non-elites. Players may only include one elite skill in their build."
- Kind: a property of a skill.
- Reads: the page does not say.
- Changes: limits the bar to one elite.
- Lasts-ends: "After zoning, only the right-most elite skill will remain on the skill bar."
- Stacks: "Although characters can only equip a single elite, there are skills that temporarily
  allow additional elite skills to be on a single skill bar": Arcane Echo ("duplicate skills,
  including elites"), Arcane Mimicry, Arcane Larceny / Arcane Thievery / Simple Thievery / Smooth
  Criminal, Inspired / Revealed Enchantment, Inspired / Revealed Hex, and "Signet of Capture, using
  multiple copies of Signet of Capture, players can learn up to three additional elites."
- Triggers: skills that read elite status - Price of Pride ("Causes 1...6...7 Energy loss the next
  time target foe uses an elite skill"), Signet of Humility ("Disables elite skill (1...13...16
  second[s])"), Symbols of Inspiration, Arcane Mimicry ("No effect if target's elite skill is a
  form"), Signet of Capture ("If that skill was elite, gain 250 XP for every level you have
  earned").
- Limits: one per bar for players.
- Interactions: "Elite skills cannot be learned or unlocked at skill trainers or through skill
  quests, except for certain elite PvE-only skills". "There are elite monster skills; however, from
  the point of game mechanics, there is no difference with non-elite monster skills (unlike players,
  NPCs do not have the elite-specific limits)."
- Exceptions: as above.
- Unsure: nothing marked.

### 4. Activation time (casting time)
Pages: `Activation_time.html` (also served as `Casting_time.html`, `Activation.html`,
`Activate.html`).

- Is: "Activation time is a resource cost, the length of time it takes a skill to be executed after
  a character has selected it. In Guild Wars, the term is synonymous with casting time."
- Kind: a rule about timing; a property of a skill.
- Reads: the skill's stated time; for attack skills the weapon's attack interval and any effect that
  alters attack speed; Fast Casting; half-casting-time weapon upgrades; skills and effects that name
  it.
- Changes / the rule, quoted:
  - "A skill's activation time begins as soon as a character selects that skill; if the period
    elapses successfully, the skill is executed. The activation time is halted and the skill fails
    if it is interrupted or canceled."
  - "Like many things in the game, activation is handled by the game's servers rather than the
    player's computer, making skill use subject to lag. Often players will not notice any resultant
    latency, since it is typically less than 400 milliseconds."
  - "After the activation time of a skill with a stated activation time, there will almost always
    also be an aftercast delay of 3/4s before the skill user can act again."
  - Attack skills: "Attack skills follow two different timing rules, depending on whether or not the
    skill explicitly states an activation time. For skills with unstated amounts, the skill will use
    the first half of the character's next attack interval (the remaining half will be the time it
    takes the character to return to the neutral state). For example, an axe-wielding character will
    take half of 1.33 seconds to activate Body Blow; it will take them half of 1.75 seconds to
    activate the same skill while swinging a hammer."
  - "Skills with an explicit activation time work similarly: half-way through the interval, a melee
    attack will connect with its target and a ranged attack will launch its projectile; the
    remaining half will be used to return the character to a neutral state. For example, a Savage
    Shot is fired after 1/4 seconds after it is initiated (half the stated 1/2 second) and Belly
    Smash will connect after 1/2 seconds, rather than the stated 1 second. These skills also bypass
    the return-to-neutral delay from the previous attack (assuming it did not have an aftercast
    delay)."
  - "Activation times for all attack skills are affected by any effect that alters attack speeds.
    For example: Using Protector's Strike while in a Frenzy reduces the attack interval to 1/3 second
    and the attack connects after ~0.166 second after activation. Devastating Hammer while hexed
    with Faintheartedness connects after 1.3 seconds (with a full interval of about 2.6 seconds)."
  - "Pet attacks function more like shouts that affect the pet's next attack."
  - "Effects and skills (such as Migraine) that affect the activation time of any skill, does not
    affect the activation time of attack skills."
  - "All other skills use their stated activation time (after modifications) unless otherwise noted
    below."
  - "Spells and Signets use the stated activation time. Spell casting time can be modified by half
    casting time weapon upgrades, Fast Casting, and skills or effects that explicitly reduce it
    (e.g. Healer's Boon). Signets are also affected by Fast Casting and a different set of skills or
    effects. In addition, all signets and nearly all spells suffer from aftercast delay."
  - "Flash enchantment spells have no activation time or aftercast delay, but cannot be activated
    while activating other skills or while knocked down."
  - "Dolyak Signet and Signet of Suffering activate instantly, but cannot be activated in mid-action
    or while knocked down. Although they do not have stated activation time, they work within the
    skill queue; they will overwrite any previously queued actions, including movement."
  - "Asuran Scan is the only hex without a specified activation time. It casts instantly, but it has
    an aftercast delay and cannot be used in mid-action."
  - "Spells under the effects of Glyph of Sacrifice cast nearly at once and instantly for Glyph of
    Essence, but still suffer aftercast delay and are subject to queuing."
  - "Preparations use their stated activation times after any modifiers. However, preparations from
    Factions and Nightfall also suffer aftercast delay (those from Prophecies or Core do not)."
  - "Trapper's Speed is the only skill that specifically modifies trap activation time."
  - "Shouts, Pet attacks, and Stances activate immediately, outside the queue; they can be activated
    in the middle of other actions or while knocked down."
  - "Some skills have no stated activation time, but suffer aftercast delay, notably: Celestial
    Stance, Scavenger's Focus, Angelic Protection, and Air of Superiority."
  - "Some skills without a listed activation time cannot be activated in mid-action, even though
    they do not have an aftercast delay: Protector's Defense, Feral Aggression, Inspirational
    Speech."
- Lasts-ends: ends by elapsing (skill executes), by interrupt, or by cancel.
- Stacks / Limits: "Skills and effects can influence non-attack skill activation times; times are
  capped at -25% and +150% of the original amount." "The Mesmer's Fast Casting primary attribute
  reduces the activation time of spells and signets and is not affected by the cap." "Dazed
  increases casting time."
- Triggers: selection of the skill starts it; elapsing executes the skill.
- Interactions:
  - "Any skill with an explicit activation time can be used to bypass the second half of a previous
    attack interval (after that attack has hit). For example, a Warrior using Executioner's Strike
    after Eviscerate at normal speed will land Executioner's Strike 1.33 seconds after Eviscerate,
    while a Warrior using Agonizing Chop instead of Executioner's will land it 1/2 second after
    Eviscerate, which is almost three times as fast."
  - "Ranger skills with activation times have an aftercast delay to hinder damage compression."
  - Reducers listed: Healer's Boon (Healing Prayers spells), Holy Haste, Jaundiced Gaze, Celestial
    Haste (spells, PvE only), Stolen Speed, Time Ward, Glyph of Essence ("next spell activates
    instantly, you lose all energy"), Glyph of Sacrifice ("next spell activates instantly, increases
    recharge time"), Iron Mist, Over the Limit, Deadly Haste (half-ranged spells), Deadly Paradox
    (Assassin skills), "Help Me!", Natural Healing, Signet of Mystic Speed, "There's not enough
    time!!" ("affects all skills"), Mindbender.
  - Increasers listed: Nature's Renewal (hexes and enchantments), Arcane Conundrum (spells),
    Confusing Images (non-attack skills), Enchanter's Conundrum, Frustration (spells), Migraine (all
    skills), Shared Burden and Sum of All Fears ("movement, spells and attacks"), Stolen Speed,
    Holy Veil, Rust (signets), Corrupted Dragon Spores, Spectral Agony, Snaring Web.
  - Other: consumables (Blue/Green/Red Rock Candy, Essence of Celerity, Slice of Pumpkin Pie),
    environment effect Cower in Fear, focus cores of Aptitude / of Swiftness, inscriptions "Aptitude
    not Attitude" / "Don't Think Twice", staff heads Adept / Swift, Bloodstained Insignia.
- Exceptions: listed above.
- Unsure: the section "Other effects that influence activation time" carries "Warning: This key
  section of the article is incomplete."

### 5. Aftercast delay
Pages: `Aftercast.html` (also `Aftercast_delay.html`).

- Is: "Aftercast delay is the period after successfully activating certain skills, during which
  players cannot move or activate other skills. Aftercast delay, which is almost always 3/4 second
  ('s'), is common for skills that have an activation time, but otherwise uncommon."
- Kind: a rule about timing.
- Reads: the skill's type, whether it has an activation time, the weapon (for attack skills).
- Changes: "If a skill causes an aftercast delay, then A) your character cannot move or auto-attack
  until the end of the aftercast period, and, B) the skill must be queued, so it cannot be used
  while knocked down."
- Which skills have it: "These skill types always have an aftercast delay of 3/4 (unless noted
  further below): All chants, echoes, glyphs, and rituals. All spells (unless listed below). Five
  skills without activation times: Air of Superiority, Burning Shield, Feral Aggression,
  Inspirational Speech and Ursan Force; All forms, except for the elite Norn ones (Raven, Ursan, and
  Volfen Blessing); All signets except Dolyak Signet; All other skills, unless listed below."
- Which do not: "The following skills do not have an aftercast delay, even though they fit one or
  more of the categories above: Dwarven Stability, Scorpion Wire (a hex spell with a situational
  Shadow Step), Spiritual Healing, Grapple (though the knockdown on the user must be prevented to
  observe it), Verata's Gaze." "These skill types do not have an aftercast delay (unless noted
  above): All skills without an activation time, including flash enchantment spells, shouts,
  stances, and some others; Attack skills with specified activation time (noticeably interrupts and
  some daggers skills); Ranger preparations from Prophecies or Core; Shadow steps that cannot target
  a foe."
- Animation delay: "Attack skills without an activation time have an effective delay, similar to
  aftercast, caused by weapon animation timing: Bow, dagger and hammer attack skills have a 3/4 s
  animation. Other weapon-based attack skills are on a 1/2 s timing. Melee generic skills use the
  current weapon equipped in term of timing. These delays are accounted for in Attack speed: chained
  attack skills have the same attack interval as auto-attacks."
- "Bow attack skills with 1/2 s activation times display in a particular way: as the projectile is
  fired 1/4 s after the initiation of the skill (still following the default length of the
  animation, yet allowing shorter skill chains)."
- Lasts-ends: 3/4 second; "In certain cases the aftercast delay can be canceled by situational
  triggers, e.g. by a change of form."
- Stacks: the page does not say.
- Triggers: successful activation (a cancelled skill has none - see Cancel).
- Limits: "There are no other known mechanisms to reduce or cancel aftercast delay. In particular,
  the Mesmer's Fast Casting attribute has no effect on the aftercast delay of spells or signets."
- Interactions: knockdown (a skill with aftercast cannot be used while knocked down); skill queue;
  movement; auto-attack; "Assassin dagger attack skills with activation times that are shorter than
  the typical dagger animation delay can be used to hasten combo attacks."
- Exceptions: as listed. Trivia: "Prior to the March 6th, 2008 update, point blank area of effect
  spells had an aftercast delay of 1.75 seconds."
- Unsure: nothing marked.

### 6. Recharge time
Pages: `Recharge.html` (also `Recharge_time.html`).

- Is: "Recharge time is the minimum period that a character must wait after using a skill before
  they can attempt to activate it again."
- Kind: a rule about timing; a property of a skill.
- Reads: the skill's stated recharge, effects in force when the skill completes, weapons (HSR),
  environmental effects.
- Changes / the rule, quoted:
  - "Skills that are interrupted or disrupted by knock down also have to wait to be recharged.
    Failed skills are ready immediately; they do not need to recharge."
  - "When a skill has a recharge time, it begins recharging at the exact moment the skill is
    completed or prevented."
  - "A skill that requires adrenaline cannot gain adrenaline while it is recharging."
  - "When a skill completes activation, its recharge time can be increased or reduced by various
    effects from other skills, environmental effects or weapons (HSR)."
  - "Recharge time can be altered during skill activation. For instance, activating the stance
    Serpent's Quickness before completing a casting of Meteor will reduce the recharge time."
- Stacks / Limits: "Several effects that reduce the recharge time of skills stack multiplicatively,
  up to a maximum of 50% reduced recharge time. However, a single skill's effect can bypass this
  limit. In PvE, Fast Casting also bypasses this limit for mesmer spells." "The Essence of Celerity
  consumable reduces recharge times by 20%."
- Order rule, quoted: "Additional recharge time and disabling duration are unaffected by skills that
  reduce recharge time. For instance, casting Meteor Shower (60s recharge time) after Glyph of
  Sacrifice (+30s recharge time) while under Serpent's Quickness (33% recharge time reduction) will
  lead to a 2/3*60s+30s=70s recharge time instead of 2/3*(60s+30s)=60s recharge time."
- Disable against recharge, quoted: "Disabling an already recharging skill can prolong its recharge
  time but cannot shorten it. For instance, Blackout disables any skill of its user for 5 seconds.
  If one particular skill was recharging and its remaining time was 3 seconds, then it will be
  prolonged to 5 seconds. If another skill had 30 seconds left until recharge, it will not be
  affected by Blackout and will continue recharge normally." "Some skills, such as the Dervish
  forms, are disabled upon ending and their recharge cannot be decreased."
- Triggers: completion or prevention of the skill starts recharge. Instant recharge: "Morale Boost
  usually trigger an instant recharge." "Although not stated explicitly in their descriptions, both
  a Powerstone of Courage and a Seal of the Dragon Empire recharge all skills when used due to their
  Morale Boosts."
- Interactions (lists on the page):
  - Reduce others: Serpent's Quickness 33% ("ends if under 50% maximum health"), Quickening Zephyr
    50% ("skills cost 30% more energy"), Mantra of Recovery 33% spells, Celestial Haste 25%, Time
    Ward 15...19...20%, Glyph of Swiftness 25% spells, Iron Mist "25%, spells (due to a bug), but
    gain Overcast each time", Over the Limit 15...43...50% spells, Ghostly Haste 25% spells, Weapon
    of Quickening 33% spells and Binding Rituals, Ebon Battle Standard of Wisdom "50%, randomly (max
    60% chance), spells".
  - Reduce specific: Trapper's Speed 25% traps, Practiced Stance 50% preparations, Mantra of
    Inscriptions 10...34...40% signets, Symbolic Posture 20...68...80% signets, Deadly Haste
    5...41...50% half-ranged spells, Deadly Paradox 33% assassin skills "but disables attack skills
    for 10s", Ritual Lord 10...50...60% binding rituals, Avatar of Lyssa 50% and Lyssa's Haste 33%
    dervish enchantments, Volfen Agility 66% Volfen skills.
  - Instant recharge of others: Determined Shot, Oath Shot, Persistence of Memory, Glyph of Renewal,
    Assassin's Promise, Moebius Strike, Air of Superiority ("all skills, 10% chance every time
    experience is earned from killing an enemy"), Flourish, "On Your Knees!", Keystone Signet,
    Anguished Was Lingwah, Reclaim Essence, Soul Twisting.
  - "Skills that recharge by a morale boost": Storm of Swords, Celestial Stance, Star Shine, Star
    Servant, Celestial Haste, Celestial Storm, Star Strike, Celestial Summoning, Resurrection
    Signet, Sunspear Rebirth Signet.
  - Increase: Rage of the Ntouka ("adrenaline skills have a 5 second recharge"), Energizing Wind
    ("all skills by 25%"), Auspicious Incantation ("next spell for an additional 10...6...5
    seconds"), Diversion ("next skill used by a foe"), Glyph of Sacrifice ("next spell by 30
    seconds"); own recharge: Withdraw Hexes, Word of Censure, Shatter Storm, Repeating Strike.
- Exceptions: "Skills with no recharge time nor adrenaline cost" are listed in a table (for example
  Arcane Larceny, Arcane Thievery, Balthazar's Spirit).
- Unsure: "Instantly recharges other skills" and "Skills that increase recharge time" each carry
  "Warning: This key section of the article is incomplete."

### 7. HSR - halves skill recharge
Pages: `HSR.html`. (No page named `Half_skill_recharge`.)

- Is: "HSR is a shorthand for the 'halves skill recharge' modification that can be found on any
  weapon; it affects only spells."
- Kind: an effect of an item on a rule of timing (a chance roll on a spell's recharge).
- Reads: the spell's attribute for attribute-specific versions; the stated chance.
- Changes: halves the recharge of the spell when the chance succeeds.
- Limits / Stacks: "All but a few Staves carry an inherent recharge reduction with a maximum chance
  of 20%. Wands and focus items can carry HSR for a specific attribute, which also maxes out at a
  20% chance. Any weapon can carry a generic HSR inscription that affects all spells; this maxes out
  at 10%." "HSR is capped at 50%, i.e. the skill recharge time of an appropriate skill can only be
  halved at best."
- Lasts-ends / Triggers / Exceptions / Unsure: the page does not say when the roll is made.
- Interactions: spells only; see Recharge ("weapons (HSR)" alter recharge "when a skill completes
  activation").

### 8. HCT - halves casting time
Pages: `HCT.html`. (No page named `Half_casting_time`.)

- Is: "HCT is a shorthand for 'halves casting time'. It is used to refer to the 'Halves casting time
  of <attribute> spells' item modification found on weapons and focus items. The '<attribute>' part
  can be one of any spellcaster's attributes or it may be omitted, in which case it will apply to
  all spells."
- Kind: an effect of an item on a rule of timing (a chance roll on a spell's activation time).
- Changes: "gives a chance to halve a spell's casting time".
- Limits: "Some items are found with an HCT bonus of up to 10% chance for all spells, but not tied
  to any specific attribute." Attribute-based uniques are listed at 20%.
- Other fields: the page does not say (how several HCT items combine, when the roll is made).
- Interactions: the Cancel page notes cancelling can be used "to trigger weapon set effects, such
  as, 'Aptitude not Attitude' for a quicker cast."

### 9. Disable
Pages: `Disable.html` (also `Disabled.html`). (No page named `Skill_disable`.)

- Is: "To disable a skill is to make that skill unavailable to use by adding recharge time to it. A
  skill can be disabled permanently or temporarily based on the skill's description and your
  circumstances."
- Kind: an effect on a skill slot (a timed lock expressed as recharge).
- Reads: the disabling skill's stated duration; the target skill's remaining recharge.
- Changes: "Disable is a specific term that differs from other similar terms (such as fail,
  interrupt, and the term cannot)." "A quick note: skills that decrease recharge time do not affect
  disabled skills."
- Causes, quoted: "A skill can be disabled due to the following: Circumstances or location (you);
  Effects of a skill on a foe; Effects of a skill on your other skills; Effects of a skill on
  itself."
  - "If your skill bar contains a PvE-only skill and you enter a PvP arena, that skill will appear
    grayed out."
  - "If an adrenal skill is disabled, that skill's adrenaline will be lost. While an adrenal skill is
    disabled, it cannot gain adrenaline until it has recharged."
  - "If you equip a skill that requires a specific weapon and do not equip the correct weapon, that
    skill will be grayed out. ... This is different than the normal 'disable' mechanic, as such
    skills do not enter recharge and do not lose accumulated adrenaline. This is used by Warriors to
    build adrenaline for their melee skills using a spear, for instance."
  - "In PvE and in PvP-arenas where their owner suffers Death Penalty, the owner's skills are
    disabled for a duration based on their Beast Mastery rank when their animal companion dies. The
    exception to this is when the owner is not primary or secondary ranger (i.e., before they choose
    their secondary profession)."
  - "Some skills cause a foe's skills to be disabled for a certain amount of time. If the skill
    specifically mentions that it will disable a foe's skill for an 'additional amount of time,'
    then that time will be added to the normal recharge time of the disabled skill."
  - "Some skills, notably Dervish Avatars, will disable themselves for a certain amount of time
    after they are activated. This differs from normal skill recharge in that it is not subject to
    reduction by other effects (e.g. Quickening Zephyr), but does not trigger if the skill does not
    successfully activate."
- Lasts-ends: the stated duration.
- Stacks: against recharge, the Recharge page's rule applies ("can prolong its recharge time but
  cannot shorten it").
- Triggers: a skill being disabled while it is activating makes it fail (see Fizzle).
- Limits / Exceptions: "Skills that cannot be disabled" (section marked incomplete): Create Light of
  Seborhin, Hunger's Bite, Impossible Odds (monster skills whose text says "This skill cannot be
  disabled" for the first two).
- Interactions: example skill texts on the page - Blackout ("Disables skills. Your skills are
  disabled (5 seconds)"), Complicate ("disables interrupted skill (+5...11...12 seconds) for target
  foe and all foes in the area"), Disrupting Chop ("interrupted skill is disabled for +20 seconds"),
  Disarm, Arcane Larceny / Thievery ("Disables one random spell"), Rebirth ("Disables target's
  skills (10...4...3 seconds)"), Dervish avatars ("This skill is disabled for 45 seconds").
- Unsure: "Skills that cannot be disabled" carries the incomplete-section warning.

### 10. Cancel
Pages: `Cancel.html`.

- Is: "Most skills have an activation time. During this time, it is possible to cancel such skills by
  pressing a movement key. The 'Cancel Action' hotkey (default: 'Escape' key) can also be used and is
  usually faster and more reliable."
- Kind: something that happens (an action by the skill's user) with a rule about what is and is not
  paid.
- Changes, quoted: "Cancelling has the following results: The cancelled skill does not activate. The
  skill's initial costs (e.g. energy, adrenaline and overcast) are still incurred. Health Sacrifice
  costs are normally not incurred. The skill does not need to recharge. The skill's aftercast delay
  will not activate."
- Triggers: a movement key, the Cancel Action key, or a weapon swap: "Most quick attack skills cannot
  be canceled by use of the Cancel Action hotkey; however, it is still possible to cancel these
  skills by swapping weapons from within your inventory during use of the skill."
- Interactions: Diversion (cancelling avoids it); interrupts; weapon-set effects ("You are trying to
  trigger weapon set effects, such as, 'Aptitude not Attitude' for a quicker cast"); natural health
  regeneration (targeting an enemy with a spell or signet ends it "even if the skills are not
  successfully activated e.g. cancelled" - `Health_regeneration.html`).
- Other fields: the page does not say.
- Unsure: "Health Sacrifice costs are normally not incurred" - the page does not say when they are.

### 11. Skill queue
Pages: `Skill_queue.html`.

- Is: "The skill queue is a game mechanic that keeps track of skills that you attempt to activate
  before completing your current action."
- Kind: a rule about order.
- Changes, quoted: "Only one skill can be queued at a time; attempting another skill will drop the
  first from the queue." "Queued skills will begin activating as soon as activation completes for
  the first skill or after any aftercast delay ends." "If you try to use a skill on a target that is
  out-of-range, the skill will queue and you will move towards the target; the skill will begin
  activating as soon as you are within range. However, shouts will fail if target is out-of-range."
- Limits: one queued skill.
- Interactions: from `Activation_time.html`: shouts, pet attacks and stances "activate immediately,
  outside the queue"; Dolyak Signet and Signet of Suffering "work within the skill queue; they will
  overwrite any previously queued actions, including movement"; from `Aftercast.html`: a skill with
  aftercast "must be queued, so it cannot be used while knocked down".
- Other fields: the page does not say.

### 12. Fizzle
Pages: `Fizzle.html`.

- Is: "A fizzle is the term used to describe when skill activation begins, but that skill does not
  successfully finish. A fizzle is the opposite of an execute or successful execution."
- Kind: something that happens (an outcome of an activation).
- Causes and what each costs, quoted:
  - "Interrupts are a common cause of fizzles. ... Interrupts generally discharge the skill, forcing
    the user to wait for recharge or longer to use it again."
  - "Cancellation is another common cause of fizzles. ... Cancels do not discharge the skill."
  - "The target becoming invalid during casting will also fizzle a skill, also known as fail, though
    the fizzle will not occur until the casting time is complete. This is frequently caused by the
    target dying during activation, but can also occur in the opposite: the target was already
    resurrected before a resurrection skill is complete. This does not discharge the skill."
  - "Invalid target fizzle can also be caused by the target completing an 'untargetability' skill
    like Shadow Form or Vow of Silence while your skill is activating."
  - "If the skill becomes disabled while it is being activated via Blackout or a similar skill, also
    known as fail, will fizzle."
- Other fields: the page does not say.

### 13. Fail (skill failure)
Pages: `Fail.html`.

- Is: "A skill can fail if some of its requirements are not met or if failure is triggered by another
  skill's effect. When a skill fails, its activation is disrupted, it recharges instantly and the
  skill cost (i.e. adrenaline, energy, overcast and/or health sacrifice) used on its activation is
  lost."
- Kind: something that happens (an outcome of an activation).
- Reads, quoted: "The different situations when a skill user does not meet the skill's requirements
  and will therefore experience skill failure are: The user having a low rank in a certain
  attribute. In this case, the skill usually still has a 50% chance of success. The user activating a
  skill specifically requiring a previous Lead, Off-hand or Dual attack on the target, a Knockdowned
  or hexed foe or an enchanted user. See also skill chain. The target of the skill dying (or casting
  a spell targeting prevention skill) during the activation. Some AoE skills will still activate
  successfully because they actually consider the target's location and not the target itself".
- Changes: instant recharge; cost lost.
- Interactions: "Like block or miss, a failed attack skill is still considered attack (even if the
  target suffers no damage) and will still trigger effects from skills such as Empathy." "The Loose
  Magic environment effect causes failure of all skills." Skills that cause failure (texts on the
  page): "Can't Touch This!", Aegis (PvP) ("Attacks against this party member fail"), Guilt, Mark of
  Subversion, Mistrust, Riot Shield ("Spells targeting you fail"), Shadow Form (PvP), Shame. Skills
  that can fail at low rank: Charm Animal (Codex) ("Failure unless Beast Mastery 8 or higher"), Dark
  Fury and Earth Shaker ("50% failure chance unless ... 5 or more"), Gale and others.
- Limits: "Unlike interruption and knock down, there are currently no effects which prevent skill
  failure."
- Exceptions: "Despite Hex Breaker's description stating that the next hex against the user will
  fail, the hex is actually cast successfully (it is however not applied)."
- Unsure: the page opens with "Warning: Key elements of this terminology-related article are
  incomplete."
- Note on the three outcomes as the pages word them: Fail - "recharges instantly", cost lost.
  Interrupt - recharge runs ("Skills that are interrupted or disrupted by knock down also have to
  wait to be recharged", `Recharge.html`). Cancel - cost paid except sacrifice, no recharge, no
  aftercast (`Cancel.html`).

### 14. Energy and energy cost
Pages: `Energy.html` (also served as `Energy_regeneration.html`, `Energy_degeneration.html`). (No
page named `Energy_cost`.)

- Is: "Energy is the main resource cost used to pay skill costs."
- Kind: a value a body holds (current energy, maximum energy, a regeneration rate in pips).
- Reads: "All professions, regardless of level, have an innate capacity of 20 energy, and 2 pips of
  energy regeneration. This can be increased using armor, weapons, or in the case of elementalists,
  attributes." "Energy Storage ... can also increase maximum Energy by 3 per attribute rank. Maximum
  energy can also be increased by a Morale Boost, consumables ..., blessings ..., and selective
  skills (i.e. Edification). Overcast and Death Penalty decrease characters' maximum energy."
- Changes: "Each pip of Energy regeneration generates 1 Energy every 3 seconds. All characters have
  a base Energy regeneration of 2, that may be modified by each profession's armor as described
  above. Hostile NPCs typically follow the same rule but have an additional pip of regeneration."
- Basic armor table (the scrape drops the profession icons; the rows read): additional regeneration
  +0 / additional energy 0 / total regeneration +2 / total energy 20; +1 / 5 / +3 / 25; +2 / (blank)
  / +4 / (blank); +0 / 10 / +2 / 30; +2 / (blank) / +4 / (blank). Which profession each row belongs
  to is not readable from the scrape.
- Negative energy, quoted: "Anything that changes maximum energy will also have an effect on current
  energy - in this way, it is possible for characters to have negative energy, although the UI will
  still indicate 0 energy. Energy will continue to regenerate at the same rate while it is below 0.
  This mechanic can be used to avoid energy denial."
- Limits: "Though the conditions are rarely met, there is a regeneration/degeneration cap of 10 for
  energy. Although there is generally no additional penalty for energy degeneration beyond 10 pips,
  if you are maintaining enchantments, having 11 or more pre-cap energy degeneration will cause you
  to lose maintained enchantments until your pre-cap degeneration is brought down to 10."
- Rounding rules, quoted: "Similar to duration effects, the percentage energy effects of Attuned Was
  Songkai are rounded up from 0.5." "Unlike duration effects, the percentage energy effects of
  Auspicious Incantation, Elemental Attunement, Master of Magic, and Quickening Zephyr are rounded
  down from 0.5." "The percentage of energy recovered through Elementalist attunements, except
  Elemental Attunement, are rounded half to even, e.g. 2 energy is recovered from a 5 energy spell,
  but 6 energy is recovered from a 15 energy spell and so on."
- Interactions: weapons (staff +10 inherent, focus +6 unconditional / +12 with attribute
  requirement, inscriptions "+15 (-1 energy regeneration)"); upkeep; overcast; Death Penalty; Morale
  Boost ("The 10% bonus from a Morale Boost is 10% of (20 + 60) based on the base energy and the
  energy granted by Energy Storage ranks; all other sources do not get increased by 10%").
- When the cost is paid: "The energy is spent when the skill starts activation" (`Skill.html`);
  "Spell costs are paid when casting begins and energy/adrenaline is not refunded should the spell
  fail, be cancelled or interrupted" (`Spell.html`).
- Unsure: the Notes section carries "Warning: This key section of the article is incomplete."

### 15. Adrenaline and adrenaline cost
Pages: `Adrenaline.html`. (No page named `Adrenaline_cost`.)

- Is: "Adrenaline is a resource cost of certain Warrior, Paragon, and Dervish skills; there are also
  a few PvE skills that require it."
- Kind: a value a body holds, per skill ("Each adrenal skill has its own pool of adrenaline and each
  pool grows simultaneously").
- Unit: "You gain 25 units of adrenaline (=one strike) each time you successfully hit an opponent
  with a weapon."
- Gain, quoted: "Adrenaline is gained by attacking or taking damage." "You gain 1 unit of adrenaline
  for each 1% of your (current) maximum health you lose when taking damage. This is rounded down, so
  taking less than 1% of your maximum health causes you to gain no adrenaline. This is counted before
  damage reduction such as Shield of Absorption and Shielding Hands so those will not affect
  adrenaline gain." "Attack skills that deal multiple attacks grant one strike for each hit." (The
  in-game text quoted on the same page says: "One strike of adrenaline is gained every time a Warrior
  successfully lands an attack on an opponent, or when a Warrior takes one quarter of his total
  Health in damage.")
- Limits: "Furious weapon upgrades provide a chance to double the adrenaline gain. Adrenaline gain
  multipliers are capped at +100%, although this can be bypassed by Focused Anger (given a high
  enough rank in Leadership)."
- Spend and loss, quoted:
  - "When you activate any adrenal skill, its pool is reset to zero and all other skills lose one
    strike (25 units) of adrenaline, whether or not the skill is interrupted or it fails. If an
    attack from an attack skill succeeds, it will add to the adrenaline pool (even if the skill did
    not trigger)."
  - "When a fully charged adrenaline skill is used, all of that skill's adrenaline is lost, and that
    skill goes on recharge if it has a recharge time. If that skill was an attack skill with no
    recharge time, all the strikes of adrenaline obtained from the attack will start refilling that
    skill's adrenaline".
  - "Some skills, such as Hammer Bash or Sympathetic Visage causes to lose all adrenaline. When such
    a skill takes effect, all other skills on the skill bar lose all adrenaline progression. In the
    case of an attack skill, this effect is applied after any strike obtained from the attack."
  - "All adrenaline is lost on death or after 25 seconds of non-combat (i.e. not attacking, not
    taking damage, even zero damage, or failing to gain adrenaline)."
  - "Disabled skills also lose all their adrenaline while recharging skills cannot rebuild
    adrenaline."
- Stacks: each pool separate; multipliers capped as above.
- Interactions: recharge ("A skill that requires adrenaline cannot gain adrenaline while it is
  recharging", `Recharge.html`); disable; death; the wrong-weapon grey-out (no loss, `Disable.html`);
  Rage of the Ntouka, "Make Your Time!", Inspirational Speech, Signet of Aggression "can help
  maintain adrenaline out of combat"; "For Great Justice!"; Dark Fury ("gain one strike of
  adrenaline each time they hit with an attack"); Balthazar's Spirit ("Target ally gains adrenaline
  and 1 Energy when taking damage").
- Exceptions / Unsure: the wiki's own statement (1 unit per 1% of maximum health) and the in-game
  quote (one strike per quarter of health) are both on the page; they agree (25 units = 25%).

### 16. Sacrifice cost
Pages: `Sacrifice.html`. (No page named `Sacrifice_cost`.)

- Is: "Sacrifice cost is a resource cost required by a few skills, mostly from the necromancer
  profession. After successfully activating these skills, you forfeit a fraction of your maximum
  health, making it possible to sacrifice yourself to death."
- Kind: a property of a skill (a cost) that produces a health loss.
- Reads: maximum health ("you can reduce sacrifice costs by lowering your maximum health").
- Changes: "Sacrifice counts as health loss and cannot be eliminated by any means". "Similar to Life
  Stealing, if a character uses a skill or effect that would sacrifice more Health than it actually
  has, it will lose all of its health plus 1."
- Triggers: paid "After successfully activating" (and see Cancel: "Health Sacrifice costs are
  normally not incurred" on cancel; and Fail: the cost "used on its activation is lost").
- Interactions: "Health sacrifice also ignores the short span after resurrection during which
  accumulating of Death Penalty would be prevented." Awaken the Blood ("Sacrifice 50% more Health
  than normal"), Scourge Sacrifice ("Doubles Health sacrifice"), Dark Aura ("Deals 5...41...50
  damage to adjacent foes whenever target ally sacrifices Health"), Masochism, Masochism (PvP) ("You
  gain 1...3...3 Energy whenever you sacrifice Health"), Contagion, Soul Taker, Blood of the Master
  ("+2% Health sacrifice per servant healed"). Natural regeneration: "Sacrificing health will end
  automatic regeneration" (`Health_regeneration.html`).
- Limits / Stacks: the page does not say how Awaken the Blood and Scourge Sacrifice combine.
- Unsure: nothing marked. Trivia: in beta "sacrifice skills applied a fixed health cost".

### 17. Upkeep cost / maintained enchantment
Pages: `Upkeep.html`, `Maintained_enchantment.html` (the latter serves the "Enchantment spell"
page).

- Is: "Upkeep cost is a sustained resource cost of certain skills without a specified duration. Each
  upkeep requires 1 pip of energy regeneration to keep it up."
- Kind: a property of a skill (a cost) that is an effect on the caster's energy regeneration while
  the skill's effect stands.
- Changes: -1 pip of energy regeneration per maintained enchantment ("an energy degeneration rate of
  1/3 energy per second", Enchantment spell page).
- Lasts-ends, quoted: "Once an Upkeep skill is active, it can be sustained indefinitely as long as
  these conditions are met: The number does not exceed -10 pips of energy regeneration, or otherwise
  cause the caster's energy to fall below zero. The target(s) are separated with a distance
  no-greater than compass range." "Upkeep skills can be removed by the caster by double-clicking on
  the associated icon in the Upkeep Monitor."
- Order of loss, quoted: "If the user's energy reaches zero while under the effects of energy
  degeneration, the user will lose as many maintained enchantments until the caster's energy
  regeneration is zero or higher. Additionally, if maintaining an enchantment would raise the
  caster's pre-cap energy degeneration beyond 10, the caster will lose maintained enchantments until
  pre-cap energy degeneration is brought down to 10 or lower." "If you cannot afford the upkeep cost
  (and your energy reaches zero), the most recent maintained enchantments are cancelled until you
  aren't losing energy anymore (your energy will stabilize at zero)".
- Limits: "The total number of maintained enchantments is limited to current energy regeneration +
  10. Skills like Ether Prodigy and Blood is Power can increase a character's energy regeneration
  above the usual limit, allowing for additional upkeep to be maintained. If the total energy
  degeneration exceeds 10, maintained enchantments will be cancelled until your energy degeneration
  is 10. There is no grace period for this."
- Range rule: "You cannot maintain enchantments on distant allies (outside the compass range). There
  is a brief grace period after an ally leaves compass range (i.e. when their name is greyed-out in
  the party window) during which upkeep will not be dropped."
- Interactions: Blessed Signet ("You gain 3 Energy for each enchantment you are maintaining"),
  Nature's Renewal ("it costs twice as much Energy to maintain enchantments"). Enchantment rules on
  the Enchantment spell page: "When an enchantment is reapplied before expiring: If the current
  attribute rank would lower the values, the enchantment will continue at the higher values until
  the original enchantment expires. If the current attribute rank is the same or higher than the
  original, the enchantment will behave as if newly cast at that value."
- Exceptions: "Skills that last indefinitely without an upkeep" - Boon Signet, Eternal Aura,
  Faithful Intervention, Glyph of Energy, Illusion of Weakness, Signet of Illusions, Signet of
  Stamina, Signet of Strength, Signet of Suffering and others listed; monster skill Enraged.
- Unsure: the length of the "brief grace period" is not given on this page (`Range.html` says 5
  seconds; see entry 27).

### 18. Overcast (exhaustion)
Pages: `Overcast.html` (also `Exhaustion.html`). The full entry is number 38. `Skill.html` words it:
"Each use of a relevant skill temporarily reduces the user's maximum energy by 5 or 10. Over-use can
result in the character having a negative amount of energy."

### 19. Attribute, attribute rank, breakpoint
Pages: `Attribute.html` (also `Attribute_cap.html`), `Attribute_point.html`, `Breakpoint.html`.
(No page named `Skill_progression`, `Progression` or `Attribute_rank` exists in the scrape; see the
end of this file.)

- Is: "Attributes are the statistical descriptors for all creatures (including player characters) in
  Guild Wars. Most skills have an associated attribute that governs the effectiveness of that skill.
  ... The value of an attribute is known as 'rank'."
- Kind: a value a body holds.
- Reads: attribute points spent, runes, headgear, weapon upgrades, skills, consumables, blessings.
- Changes: the numbers of every linked skill. The scaling formula is NOT on any page read. What the
  pages do show is the notation: skill texts give three numbers "a...b...c" (for example
  "5...41...50"), and `Breakpoint.html` gives one full table - Shield of Absorption duration by
  Protection Prayers rank 0 to 21: 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 6, 6, 6, 6, 7, 7, 7, 8, 8, 8, 8, 9 -
  with "Set the rank to 2, 6, 10, or 14 (for durations of 4, 5, 6, or 7 seconds, respectively)".
- Breakpoint: "A breakpoint is a point at which a mathematical function jumps from one value to
  another. In Guild Wars, this is almost exclusively used to describe the attribute rank at which
  skill effects become substantially more useful. For example, Expertise reduces the energy cost of
  5 energy skills by 1 at rank 3, but the next breakpoint doesn't come until rank 8, when the cost is
  reduced by two."
- Rank cost: points to raise by one rank, ranks 1 to 12: 1, 2, 3, 4, 5, 6, 7, 9, 11, 13, 16, 20;
  totals 1, 3, 6, 10, 15, 21, 28, 37, 48, 61, 77, 97. "Attribute rank 12 is the highest rank
  obtainable by spending points." Points by level: +5 per level for levels 2-10, +10 for 11-15, +15
  for 16-20, total 170 at level 20; two quests of 15 each make "a total of 200".
- When ranks may change: "In an outpost or town, attribute points can be freely re-assigned at any
  time. Outside of an outpost or town, you can assign any unused points (except during PvP matches),
  but you cannot lower the rank for any attribute."
- Stacks: "Only the most powerful rune on the character is considered for each attribute - the
  bonuses do not stack, but the health penalties do." "Headgear can also provide a +1 bonus".
- Limits: "Attributes are capped at rank 20, the maximum that can be reached through runes and skill
  effects; however, items that offer a 20% chance of boosting skills by +1 can temporarily bypass
  this cap." "Attributes cannot be reduced below 0."
- Triggers: "Weapons can have upgrade components which give a chance to use a skill at a higher
  attribute rank each time a skill is used" ("Attribute +1 (10...20% chance while using skills)").
- Interactions: inherent effects of primaries (Strength "Adds armor penetration to all attack
  skills"; Expertise "Reduces energy cost of ranger, attack, touch, and ritual skills"; Divine Favor;
  Soul Reaping "Gives energy every time a nearby creature dies"; Fast Casting "Decreases the
  activation time of all spells and signets; in PvE decrease the recharge time of Mesmer spells";
  Energy Storage; Critical Strikes; Spawning Power "Increases duration of weapon spells and the
  health of all summoned creatures"; Leadership; Mysticism "Reduces energy cost of dervish
  enchantments. Increases armor rating while enchanted in PvE"). Secondary exceptions: "Dagger
  Mastery increasing the rate of double striking with daggers. Death Magic increases the maximum
  number of minions allowed." Decreases: Weakness ("Decreases all attributes by 1"), Atrophy, Wail of
  Doom, Paranoid Indignation, Stone Spores, Shadow Theft, Master of Magic; forms and disguises that
  set the primary attribute to 0. "Signet of Illusions, Symbolic Celerity, and Symbols of
  Inspiration causes certain skills to use the rank of a certain attribute." Breakpoint page:
  "Weakness has a powerful impact on builds that are based around breakpoints".
- Exceptions: "While adventuring in Eye of the North, your character is treated as being level 20 if
  it is below level 20 by Journey to the North, which sets one attribute to rank 12 and three
  additional attributes to rank 9. ... Any runes on your armor which boost attributes are
  nullified." "In PvE, a weapon with an of the (Profession) suffix increases a specific primary
  attribute to 4 or 5 if it's lower than that".
- Unsure: "If the requirement is not met, the benefit tied to the attribute will be greatly reduced,
  though the exact penalty rules are unconfirmed."

### 20. Pip (the unit of regeneration and degeneration)
Pages: `Pip.html`.

- Is: "A pip or arrow is a small pointed shape used in various parts of the user interface to denote
  a rate of change, usually some form of regeneration or degeneration."
- Kind: a rule about timing (a unit).
- The unit, quoted: "Health Bar: Each pip denotes 2 Health gained or lost each second (maximum 10
  pips). Energy Bar: Each pip denotes 1 Energy gained or lost every 3 seconds (maximum 10 pips).
  Upkeep: A resource cost that reduces a player's energy regeneration rate by 1 pip. Capture Points:
  Each pip denotes a 1 player advantage or disadvantage at the capture point (maximum 4 pips)."
- Other fields: the page does not say (it does not say on what tick health or energy is actually
  applied; no page read names a server tick).

### 21. Health regeneration, natural regeneration, health degeneration
Pages: `Health_regeneration.html`, `Natural_regeneration.html` (same text as the "Automatic
regeneration" section), `Health_degeneration.html`, `Health.html`. `Regeneration.html` and
`Degeneration.html` are a disambiguation ("There are two types of regeneration in Guild Wars: Health
regeneration, Energy regeneration").

- Is: "Health regeneration represents the ability of characters and NPCs to rebuild their health over
  time. It is represented pips next to (or on) the Health Bar; each arrow means 2 health per second."
  "Health degeneration is the constant loss of a creature's health caused by various effects,
  notably conditions and hexes."
- Kind: a value a body holds (a net rate), fed by effects.
- Stacks and order of the cap, quoted: "Regeneration caps at +10 and degeneration at -10. For
  example, if you under the effects of a skill that grants +6 regeneration and another that offers
  +5, your total regeneration will be limited to +10. However, the cap is applied after all
  calculations are made, so if, in the same example, you are hexed for -3 degeneration, your net
  regeneration will be +8 (= +6 + 5 -3)." "All effects that cause health degeneration stack and are
  negated 1:1 by health regeneration." "The maximum degeneration is capped at 10 pips (i.e. a net
  loss of 20 health per second)."
- What it is not: "Health regeneration does not count as healing and degeneration does not count as
  damage, so they do not trigger effects from skills that depend on direct health gains or damage
  losses."
- Condition pips: Bleeding 3, Burning 7, Disease 4, Poison 4.
- Natural (automatic) regeneration, two statements:
  - `Health.html`: "If a character is at less than full health, is not attacking, not taking damage
    from attacks, not using offensive skills, not being targeted by offensive skills, and has not
    lost health for 5 seconds, their health will begin to regenerate slowly, at a rate that
    increases the longer the above conditions are met." Table: time (seconds) 5, 7, 9, 11, 13, 15,
    17 -> health regeneration +1, +2, +3, +4, +5, +6, +7.
  - `Health_regeneration.html`: "For player characters, automatic health regeneration begins with 1
    pip of regeneration after a few seconds and will increase every few seconds to a max of 7 pips
    of regeneration (i.e. 14 health per second). This adds to any existing regeneration, so a
    character with any other effect granting +3 health regeneration can get up to +10 just by not
    engaging in active combat."
- "Not in active combat", quoted: "Players are considered 'not in active combat', while not currently
  losing health nor attacking or targeting spells or signets on enemies or having signets and spells
  targeted on them." Examples: "Sacrificing health will end automatic regeneration." "Carrying a
  weapon with a vampiric property will prevent automatic regeneration if no other effect counteracts
  the health loss." "Activating healing skills that target yourself will not interfere". "Effects
  that increase health regeneration can offset conditions that cause health degeneration. If the
  balance of all such conditions is +0 or better, you will gain automatic regeneration." "Being
  targeted by enemy spells or signets will end your automatic health regeneration even if the skills
  are not successfully activated e.g. cancelled." "Receiving non-zero damage, or attacking or
  activating a skill that targets an enemy will end automatic regeneration." "Activating shouts on
  enemies or PBAoE spells (e.g. Shockwave) or well spells will not stop your automatic health
  regeneration." And `Health_degeneration.html`: "Characters suffering health degeneration do not
  automatically regenerate health."
- NPCs: "For NPCs, regeneration exists in a per-case basis. Some NPCs have innate regeneration,
  others gain regeneration when passive like players do, others depend solely on skills to gain
  health regeneration, while others doesn't have any kind of regeneration at all." Bosses: "innate
  +3 health regeneration" (`Boss.html`).
- Maximum health facts on `Health.html`: "Roleplaying characters start at level 1 with 100 health.
  This increases at 20 health per level up to a maximum of 480 health at level 20." "In hard mode,
  foes have 20 additional maximum health for every level above 20." "Any effects that increase or
  decrease maximum health temporarily also have an effect on that character's current health. For
  instance, if a character has 400 of 500 health, and switches to shield with an of Fortitude
  suffix, then that character will have 430 of 530 health. ... a character cannot decrease their
  maximum health below 1, and decreases in maximum health will never reduce current health below 1."
  "When a character's health reaches zero, that character will die."
- Exceptions: "The pink color change of the health bar when suffering from degeneration from a hex
  will appear even if the health degeneration value is 0." "Anomaly. The descriptions of the majority
  of skills causing health degeneration use the double negative phrasing".
- Unsure: "after a few seconds ... every few seconds" on one page against the 5/7/9... table on the
  other; neither page marks itself unverified.

---------------------------------------------------------------------------------------------------

## PART 2 - OUTCOMES THAT STOP AN ACTION, AND HOW EFFECTS COMBINE

### 22. Interrupt
Pages: `Interrupt.html`. (Read for the order rules; the full skill lists were not transcribed.)

- Is: "Interruption is a core game mechanic. It is also a tactic and an action that prevents a foe
  from completing their current action. An interrupt can be triggered by a skill or an effect."
- Kind: something that happens.
- Reads: "Actions that can be interrupted include any skill with an activation time and all attacks.
  Interrupts will only trigger if they successfully interrupt a skill or action. You cannot interrupt
  a character who is running, using an emote, or activating a skill without an activation time."
- Changes, quoted: "If you are interrupted: Your character staggers back for a split second, your
  activation bar halts and flashes purple, and your casting symbol 'pops'. Your current skill ends
  and it cannot be activated again until it has recharged. Any skills waiting to be activated will
  be un-queued."
- What is not an interrupt: "Knock downs, death, skill failure, and skill disabling (e.g. Blackout)
  can stop an action from completing, but they are not considered interrupts; skills that prevent
  interrupts (such as Mantra of Resolve) are ineffective against these actions."
- Triggers: "The dazed condition interrupts the target's spells on application, and a dazed target's
  spells are interrupted by any successful attacks."
- Timing note: "Attack skills can be interrupted: Keep in mind that their effects are triggered
  halfway into the casting time." "Projectile interrupts (e.g. Savage Shot) need time to travel to
  your target".
- Interrupt effects (secondary effects), quoted: "Any spell or signet that causes direct
  interruption and has an effect in addition to its interruption will trigger that additional effect
  so long as the condition for interruption is met and so long as that additional effect is not a
  knockdown. This means that, if Power Spike is used on a target who is casting a spell or chant,
  and that spell or chant is not interrupted, that target will still take damage. However, skills
  such as Psychic Instability and Signet of Clumsiness will not knockdown a target who is not
  interrupted." "Any attack skill which causes direct interruption will also cause its additional
  effects so long as the condition for interruption is met and so long as that additional effect is
  not an increased disable time. In the case of Exhausting Assault, a target who is casting a spell
  yet is not interrupted will still suffer overcast. In the case of Distracting Shot, a target who
  is using a skill yet is not interrupted will not have that skill become disabled. In the case of
  Savage Slash, a target who is casting a spell yet is not interrupted will still receive additional
  damage." "There are five hex skills which conditionally cause an interruption. Clumsiness and
  Wandering Eye are immune to all forms of interruption prevention."
- Other fields: not transcribed (the rest of the page is tips and lists).

### 23. Easily interrupted
Pages: `Easily_interrupted.html`.

- Is: "Easily interruptible is a property of some skills that means that any successful attack will
  interrupt the skill during its activation."
- Kind: a property of a skill.
- Rules: "All traps are easily interruptible, unless the target is under the effects of Trapper's
  Focus. The Dazed condition causes the target's spells to become easily interruptible."
- Other fields: the page does not say.

### 24. Knock down (only what bears on timing and order)
Pages: `Knock_down.html`. (Read in part; the skill lists were not transcribed.)

- Is: "A knock down or KD causes a target to temporarily fall down. Knocked down characters cannot
  move, activate skills with an activation time or aftercast delay, or switch weapons."
- Kind: an effect on a body; something that happens.
- Lasts-ends: "Unless otherwise stated, a knock down lasts 2 seconds; it can be extended to 3 seconds
  using Stonefist Insignias or certain skills. Junundu Tunnel and Reaper's Sweep can knock down for
  3 seconds; three other skills can knock down for 4 seconds (Choking Breath, Backbreaker, and
  Psychic Instability)." (The list also shows "Sugar Shock - for 10 seconds".)
- Stacks: "A knocked-down target cannot be knocked down again until they get up; however, they can
  be knocked down again the instant they begin to rise (see quarterknocking)."
- Limits: "Stonefist Insignia increases the duration of all knock downs inflicted by the Warrior by
  1 second. This upgrade cannot extend durations beyond 3 seconds." "The skill Earthbind sets a
  minimum duration of knock downs to 3 seconds. It also bypasses Stun Immunity, but has no effect on
  other skills that prevent knock downs."
- Interactions: "Knock downs mostly function the same as standard interrupts; however, since they
  are technically different game mechanics, KDs can interrupt through skills such as Mantra of
  Concentration." "Some foes carry Stun on Critical Hit ... Others carry Stun Immunity which
  prevents them from being knocked down. Characters inside a Siege Devourer or Desert Wurm are
  immune to knock downs." Shouts, pet attacks and stances can be used while knocked down
  (`Activation_time.html`). A knocked-down skill still recharges (`Recharge.html`).

### 25. Effect, and the order effects are removed and calculated in
Pages: `Effect.html`.

- Is: "An effect is a visual representation of a skill's lasting results in the effects monitor.
  Most effects are applied by activating a skill, such as enchantments, hexes, shouts, stances and
  wards. Other effects are applied by different game mechanics, like environment effects, blessings,
  disguises, title effects and conditions."
- Kind: an effect on a body (the general category).
- Lasts-ends, quoted: "There are several game mechanics that can cause effects to end: The duration
  of the effect expires. A bundle created by an item spell is dropped. The effect is removed by a
  removal skill. The affected creature dies. The caster dies. This will only end maintained
  enchantments and some hexes that affect the caster (e.g. Life Transfer). The same effect is
  renewed or reapplied, usually because a skill is activated again before the duration expires.
  Some effects renew themselves on specific conditions, like Lyssa's Aura. The effect has a specific
  condition that will cause it to end, e.g. Illusion of Weakness or Dark Escape."
- Triggers: "Some effects cause further actions when they end, e.g. Patient Spirit. Unless specified
  in the skill description, these usually trigger on all ends except renewal; exceptions to this
  rule are noted on the respective skill pages."
- ORDER OF REMOVAL, quoted: "When a skill removes one or multiple effects of a particular type, such
  as Enchantments, the most recently applied effect is always the first one to be removed, followed
  by the second most recently applied effect and so forth. This also applies to effects that remove
  all effects of a certain type. For example, suppose that a character uses Meditation, Faithful
  Intervention, Eternal Aura and Contemplation of Purity in that order. Contemplation of Purity will
  remove all enchantments instantly, but will first remove Eternal Aura, then Faithful Intervention
  and then finally Meditation in that order rather than removing all enchantments simultaniously.
  This will trigger Meditation's energy gain from losing an enchantment 2 times, even though
  Meditation also is removed at the same instant as the other 2 enchantments."
- ORDER OF CALCULATION, quoted: "When the game calculates the final outcome of a series of effects,
  the effect that was first placed on the target in question is usually the first effect to be
  calculated, followed by the effect that was second to come in effect and so forth. For example,
  suppose that a character with 100 health and 7 Protection Prayers enchants himself with with
  Protective Spirit and Shielding Hands. If Protective Spirit was the first enchantment to be used,
  any damage that this player takes will first be reduced to 10 by Protective Spirit, and then
  reduced by 10 by Shielding Hands, guaranteeing that any damage taken by this player will be
  reduced to 0. If Shielding Hands was the first enchantmet to be cast however, the two enchantments
  do not stack, so any damage above 10 dealt to this player will result in health loss."
- Exceptions: "Not all skills follow this rule. For example, a player affected by both Protective
  Spirit and Frenzy will still never lose more than 10% of their maximum health, even if Protective
  Spririt was used before Frenzy".
- Notes: "All effects are internally implemented as skills, with the possible exception of the hard
  mode icon." "Not all skills with lasting results have a corresponding effect, skills like Fire
  Storm are instead visualized in the game world."
- Unsure: the page carries "Warning: Key elements of this terminology-related article are
  incomplete"; the calculation rule is worded "usually".

### 26. Effect stacking and the table of caps
Pages: `Effect_stacking.html`.

- Is: "Effect stacking refers to the combined impact on a single effect from multiple sources,
  including equipment, skills, and environment. Typically, effects stack by adding the totals from
  all sources, however some effects are capped, some sources have their contribution capped, and
  other effects might combine under a more complex formula."
- Kind: a rule (about what counts as what and how sources combine).
- Rules, quoted:
  - "Most skill effects do not stack - the most recent or the most powerful application takes
    precedence."
  - "The beneficial effects of hex spells on different targets stack. Life Siphon cast on two foes
    will provide twice as much health regeneration to the spellcaster compared to only one Life
    Siphon." "The beneficial effects of hex spells on the same target stack. Assassin's Promise
    provides each spellcaster the energy gain and skill recharge when the foe dies."
  - "a character can only be affected by one stance, one preparation, one party bonus, one glyph,
    one weapon spell, and one form at a time. Activating a new one of the same type will override
    any existing ones."
  - "Animal companions can only be under the effects of a single Pet Attack buff."
  - "Characters can only hold one bundle at a time, so each new casting of an Item Spell causes the
    first urn to be dropped (triggering the when dropped effects)."
  - "Armor rating bonuses from all skills are capped to a maximum of 25, however there are several
    bugs associated with this."
  - "Each Binding Ritual will result in the death of any allied spirit of the same type. Similarly,
    Nature Rituals will kill existing allied and enemy spirits of the same type."
  - "Random chances stack multiplicatively rather than additively. For example, a character
    enchanted with both Aegis and Guardian (each giving 50% block chance) will have a 75% chance to
    block rather than a 100% chance."
  - "Attack speed and movement speed stack multiplicatively. For example, a character affected by
    Flail and 'Fall Back!' will have 89.1% movement speed rather than 100%."
  - "Percentage modifiers stacking multiplicatively tend to be the rule rather than the exception
    (for example: healing, adrenaline gain, recharge time, and damage multipliers also)."
  - Equipment: "The strongest non-stacking bonus takes precedence over the others, but all the
    penalties are applied." "Weapon upgrades that affect casting and recharge times stack, but are
    capped".
- Cap table, quoted ("The game limits the maximum bonus or penalty that can be accrued from multiple
  sources; the effects stack, but only to a specified amount. In most cases, this cap can be exceeded
  by a single source."):
  - Attack speed: +33% / -50%. "Effects that increase/decrease attack speed actually
    decrease/increase the time taken to attack, resulting in a significantly greater change than
    stated in skill descriptions."
  - Movement speed: +34% / -50%.
  - Chance to block or miss: 100%. "Stacks multiplicatively. There are effects that prevent blocking
    or missing, but none that reduce the chances to block or miss."
  - Healing: negative -40%.
  - Adrenaline gain: +100% / -50%.
  - Health or energy regeneration: +10 / -10. "These caps also apply to single effects (not just
    multiple sources)."
  - Recharge time: -50%. "A single skill's effect can bypass this limit; item mods cannot stack
    beyond this limit."
  - Activation time: +150% / -25%. "Fast Casting does not count toward this cap."
  - Armor rating: +25 / 60 AR. "The positive cap is only applied to bonus armor. Core and special
    armor are uncapped. Negative bonus armor can only reduce your armor to 60, or to your core armor
    rating if that is below 60."
  - Attribute: 20 / 0. "These caps also apply to single effects ... 21 can be reached using weapons
    with a chance of boosting an attribute."
  - Projectile travel-speed: +100% / -50%.
  - Maximum health: minimum 1. "The minimum cap also apply to single effects".
  - Condition duration: minimum 0s. "The cap only applies to the remaining duration; conditions can
    be re-applied indefinitely (although there is some evidence that suggests this is capped at 12
    hours, on a practical level, there is no maximum)." "A zero-second duration condition will
    trigger Fragility only once (not twice, as expectable if it was on application and on end)."
  - Combat experience: 350%.
  - "Damage multipliers" appears as a row with no values readable in the scrape.
- Note: "The maximum number of maintained enchantments is limited only by your energy regeneration;
  you can never have your net energy regeneration at less than -10 (any maintained enchantments in
  excess of that cap will be lost). For example, a Monk can maintain a maximum of 14 enchantments."
- Unsure: the 12-hour condition cap is given as "some evidence that suggests".

---------------------------------------------------------------------------------------------------

## PART 3 - SPACE: RANGE, AWARENESS, SIGHT, BLOCKING

### 27. Range (the distances the rules are stated in)
Pages: `Range.html`. (Also fetched: `Earshot.html`; only `Range.html` was used.)

- Is: "Range is a property of many skills that defines the distance at which a skill can
  successfully connect to its target."
- Kind: a property of a skill; a unit of distance.
- Unit: "In-game units of distance are internally measured in inches [citation needed], known to
  some players as 'gwinches' (short for 'Guild Wars inches') [citation needed]."
- The distances, quoted:
  - Touch and melee: "At 144 gwinches, this is the shortest unit of distance used in the game."
    "This is the targeting distance for touch and melee skills; it is the AoE range called adjacent
    to target." (`Touch_skill.html` adds: "Touch skills have slightly less range than adjacent...
    86.746987951% to be exact.")
  - Earshot: "Earshot is an area of effect range; it has the same radius as the Danger Zone.
    Targeted shouts use spell range instead."
  - Casting range: "1248 gwinches, just over 1.2 times the size of the Danger Zone. It is the
    default range for most skills, including generic skills, spells, signets, echoes, and targeted
    shouts. It is also the range of all caster weapons (i.e. staffs and wands)."
  - Projectile range: "Shortbows and spears can reach 1004 gwinches, very slightly smaller than the
    Danger Zone"; "Hornbows and recurve Bows reach 1273 gwinches"; "Flatbows and longbows have a
    range of 1498 gwinches, about 1.5 times the Danger Zone. Attack spirits also use this range."
    "The range of Bone Fiends is half the range of a longbow."
  - Half range: "For skills, signets and spells, this means half of spell range, i.e. 0.6 times the
    radius of the danger zone. For ranged attack skills, this means half projectile range".
  - Spirit range: "At 2512 gwinches, it is roughly 2.5 times the size of the Danger Zone". "Soul
    Reaping gathers energy from deaths within slightly less than spirit range, 2508 gwinches."
  - Compass and party range: "their size is 5020 gwinches, slightly larger than the area shown on
    the compass. This distance is also the visual range for creatures, bundles and objects; outside
    this range, they fade from sight and cannot be selected." "Party range applies to players within
    compass range."
- Timing rule on this page: "Maintained enchantments will be automatically dropped if the target
  ends up beyond this range. There is a grace period of 5 seconds - if the target is back in range
  after 5 seconds, the enchantment will not be dropped. Recall is an exception: ... the grace period
  is only 1 second."
- Behaviour out of range: "If the target is out of range when activating a skill, your character
  will path toward the target (rather than the closest location where the target would be in range),
  stopping to activate it shortly after entering range." "Characters attempting to use shouts
  outside the range will not attempt to close the distance". "Corpse-exploitation skills will not
  activate unless there is an exploitable corpse within spell range."
- Exceptions: "Cautery Signet and Mystic Healing are exceptions - they have unlimited range."
  "Skills with the same mentioned range may vary minutely in the actual activation distance."
- Unsure: the unit carries two "[citation needed]" marks.

### 28. Height advantage
Pages: no page named `Height_advantage` exists. The rule is on `Range.html`.

- Rule, quoted: "Projectile range is a targeting range that depends on the weapon used and is
  affected by height: the range increases when the target is below the attacker and decreases when
  it is above. This allows elevated targets to attack without retaliation." "Staffs, Wands, and
  projectile spells use spell range instead; they are not affected by height." Spirit monster skills
  "Like other projectile attacks, ... are affected by height."
- By how much: the page does not say.

### 29. Danger zone (aggro bubble) and compass
Pages: `Danger_Zone.html` (also `Aggro_bubble.html`), `Compass.html` (serves "User interface").

- Is: "The Danger Zone is more commonly known as the 'aggro bubble', the white translucent circle
  around your character on the radar. It determines when NPCs become aware of, and subsequently
  hostile to, their foes."
- Kind: a rule about awareness, stated as a distance around a body.
- Size: "In skill descriptions, earshot range is the approximate equivalent of the Danger Zone."
  (`Range.html` gives no gwinch figure for the Danger Zone itself; it gives casting range 1248 as
  "just over 1.2 times" it and shortbow range 1004 as "very slightly smaller" than it.)
- Exceptions: "Exceptions to subsequent hostility include most creatures with level 1-2 in starting
  areas, like Juvenile Bladed Termites in Normal mode." "Some creatures, such as Kournan Spotters,
  have an increased aggro range and will cause their mob to move and attack you from farther away."
- Compass: "The compass displays foes as red circles, allies as green circles, allied
  minions/pets/spirits as green triangles, and neutral minions as gray circles." "a translucent
  white circle known as the Danger Zone, in which all computer-controlled enemies become 'aware' of
  the player's existence".
- Other fields: the page does not say.

### 30. Aggro
Pages: `Aggro.html`.

- Is: "Aggravate (or Aggro) is the mechanic of whether or not a group of enemies is aware of your
  presence. When you do not have aggro, enemies will act as if they can't see you. Once you have
  aggro of a group, they will follow and attack you until either you die, they die, or your entire
  team breaks aggro."
- Kind: a state between a group of foes and a party (a rule about what starts and ends it).
- Triggers (gaining), quoted: "Enter a foe's danger zone AKA aggro bubble. Some foes (Siege Wurms,
  Siege Turtles, Kournan Spotters) have a larger aggro bubble than the one displayed on the compass.
  Very low level foes in starter zones have no aggro bubble at all. Enemy corpses also have an aggro
  bubble; entering it will aggro any living members of that foe's party. This is known as corpse
  aggro." "Damaging a foe. Pre-casting some skills such as Retribution will not cause aggro when
  they deal damage." "Attacking a foe. The attack can miss, be blocked, or be dodged, but if it is
  obstructed, the target will not aggro. Damaging a minion or spirit will aggro the foe that
  controls it." "Being hit by a foe's attack or taking damage." "Using a skill with a cast time on a
  foe." "Using a skill on an ally that already holds aggro. Skills with an instant cast time (e.g.
  'Make Haste!') will not take aggro." "If multiple groups of the same monster type are within
  fairly close range (slightly less than aggro range) of each other, aggroing one group will aggro
  the others. This is known as chain aggro." "Enemies Must Die! directly grants aggro to the
  target."
- Lasts-ends (breaking), quoted: "Moving faster in relation to a foe until the foe breaks off ...
  Ranged foes will continue to attack while the player is in range." "Leaving the foe's leash range.
  Most foes will only follow a certain distance from where they took aggro. This distance is longer
  if the group was patrolling - if they were standing still or balling up, they can only be pulled a
  short distance". "Creating a large gap (the required distance depends on the foe) between yourself
  and the foe. This is usually achieved by shadow stepping." "Dying."
- Stacks (shared aggro): "When two or more allies have aggro of a group, the enemies can switch
  between targeting each ally." "One ally running away will not be enough for them to lose aggro.
  Until the entire team breaks aggro, everyone who took aggro will retain it, unless they die."
- Limits: leash range - no number given.
- Interactions: experience ("To gain experience for a kill, you typically need to aggro that foe or
  any other member of its group", `Experience.html`); obstruction; minions and spirits; corpses.
- Unsure: target choice - "The target they choose to focus depends on a number of factors. Whilst
  these factors are not known, evidence suggests that they include armor rating, current health,
  movement speed, distance, using skills, whether you are wielding a caster or martial weapon, and
  how much damage you are dealing."

### 31. Line of sight, obstruction, stray, dodge
Pages: `Line_of_sight.html` (also `Obstructed.html`). (No page named `Obstruction`.)

- Is: "Line of sight (LoS) is the straight line path from you to your target. Projectile spells and
  ranged attacks require a clear line of sight (i.e., no obstacles) so that the projectile can hit
  the target; otherwise, the projectile has no effect."
- Kind: a rule about whether a projectile takes effect.
- Outcomes, quoted: "Obstructed: if the target was behind a physical barrier when the projectile was
  fired. Stray: if the target is moving toward an obstructed location. Dodge: if the target kites
  (changes direction), causing the projectile to land in the place where the target would have
  been."
- Rule: "Unlike blocking, failing, and missing, line of sight does not require skill-based
  interference."
- Interactions: aggro ("if it is obstructed, the target will not aggro", `Aggro.html`); experience
  (a ranged hit counts, "obstructed line of sight will not count", but "using a spell (even if it is
  a projectile spell and the line of sight is obstructed)" does, `Experience.html`).
- Exceptions, quoted: "Anomaly. Sometimes stray appears when the target appears to have dodged."
  "Bug. You can appear to have a visible line of sight and fail to hit a target. This is common when
  the target or the attacker is on a bridge." "Bug. You can hit a target even without a visible LoS,
  because the game mechanics ignore the vertical-axis (sometimes referred to as the Z-axis). For
  example, a melee attacker standing directly below an enemy behaves as if next to that foe."
- Unsure: nothing marked beyond the anomaly and bug notes.

### 32. Body block
Pages: `Body_block.html` (also `Body_blocking.html`).

- Is: "Foes and allies alike are physical presences on the battlefield - one cannot simply walk
  through another character. ... This is known as body blocking, a particular kind of snare that can
  be performed by any character."
- Kind: a rule about movement (collision between bodies).
- Rules, quoted: "Pets, minions, spirits, and NPCs have the same physical presence as other
  characters and so can participate in body blocking." "In outposts and PvE areas, friendly
  characters can be moved through without restriction (excluding some NPC allies that spawn due to a
  mission or quest, e.g. Kormir in Abaddon's Gate); however, in PvP matches, friendly characters
  (including pets and minions) can body block each other." "your teammates have smaller bounding
  boxes than your opponents. This can enable your teammates to go through some body blocks, while
  the enemy can not." "Guild Wars has no Z-axis, so body blocking is possible regardless of vertical
  positioning." "Corpses do not cause body blocking." (`Corpse.html`)
- AI use: "Melee enemies will attempt to surround a player and form a body block when initially
  engaging." "Some NPCs use this tactic to form a protective semi-circle around their monk".
- Interactions: "Keep in mind there is a 5 second time buffer in which your spells/attacks do not
  affect the newly resurrected players" (at a shrine); flags ("can lead to problems if (body)
  blocked", `Hero_flag.html`); monster targeting ("a tank can draw focus by body blocking them",
  `Foe_behavior.html`).
- Other fields: the page does not say. The page is marked "needs to be cleaned up".

### 33. Kiting, fleeing, dodging
Pages: `Kiting.html`. (`Flee.html` is a skill page - a stance, "For 10 seconds, you move 33%
faster" - not the mechanic.)

- Is: "To kite is to use movement to avoid enemy damage."
- Kind: a tactic; the page states two rules.
- Rules, quoted: "moving directly away from a melee enemy exposes a player's back to the enemy
  unless backpedaling. This status is known as fleeing and results in drastically more critical hits
  against melee." "many projectiles can be avoided via moving in a zig-zag pattern or rapidly
  strafing back and forth - this is known as dodging. Projectiles can be blocked by in-game objects
  (such as walls, rocks, the undersides of bridges, etc.)." "the movement speed penalty for
  sidestepping and backpedaling" (no number given). "Balanced Stance will also prevent critical hits
  from skills striking a fleeing character."
- Other fields: the page does not say.

### 34. Scatter (AI leaving area damage)
Pages: `Scatter.html`.

- Is: "Scattering refers to groups of enemy targets breaking aggro and/or moving out of an area of
  effect, usually to avoid further damage. It is common practise for AI targets to scatter when
  affected by large amounts of AoE damage and foes tend to cease all actions until they are in a
  safer location to use skills. This is also true for henchmen and heroes."
- Kind: something that happens (an AI reaction).
- Triggers, quoted: "As a rule of thumb, all AoE skills that cause damage over time also cause
  scatter (such as Savannah Heat). AoE skills with a single packet of damage do not cause scatter."
  "AoE skills that lack damage over time do not cause scatter, even if the effect could be reduced
  or avoided by scattering. Panic and Spiteful Spirit are prominent examples of this." Listed as not
  causing scatter: Double Dragon, Glimmering Mark, Wastrel's Demise; "Whirling Defense ... As it
  does not cause damage over time, it will not cause scatter, regardless of how often it is
  triggered."
- Changes, quoted: "All targets in a group will scatter at the same time, cancelling their current
  action to do so." "Targets will run from the epicenter of the skill that causes scatter, unless
  they would run into another skill that causes scatter in that direction."
- Reads: "While foes in normal mode do not scatter easily, foes in hard mode are more prone to do
  so. Heroes and henchmen have the same scatter rate in both modes." (`Hard_mode.html`: foes
  "Respond more quickly to area damage over time"; `Normal_mode.html`: "later updates made it so
  that foes would respond more slowly to Area of Effect skills".)
- Interactions: snares; Churning Earth in hard mode ("As all foes have a passive speed boost, they
  will immediately be knocked down"); stationary plants "sometimes move, particularly when taking
  area damage over time" (`Foe_behavior.html`).
- Unsure: "As a rule of thumb"; "After skill updates it is a common sight to see new AoE skills fail
  to scatter foes."

---------------------------------------------------------------------------------------------------

## PART 4 - SKILL KINDS THAT CARRY THEIR OWN RULES OF USE

### 35. Spell (spellcasting)
Pages: `Spell.html`. (No page named `Spellcasting`.)

- Is: "Skill type. Type representing most magic skills." Subtypes: enchantment spell, hex spell,
  item spell, ward spell, weapon spell, well spell.
- Kind: a property of a skill (its type) with rules of use.
- Rules, quoted: "Regular spells require energy to activate, except for three dervish spells that
  use adrenaline: Mystic Sandstorm, Mystic Twister and Test of Faith." "Spell costs are paid when
  casting begins and energy/adrenaline is not refunded should the spell fail, be cancelled or
  interrupted." "All spells have an aftercast delay except for flash enchantment spells." "Under the
  effects of Signet of Mystic Speed, self-targeting enchantments do not have aftercast delay;
  however, you will still cease movement (even if you are auto-running)." "All spells require
  activation time, except for Asuran Scan and flash enchantments." "Spells cast under the effects of
  Glyph of Sacrifice or Essence have no activation time." "Most spells require recharge." "There are
  about 30 spells that do not have a recharge time."
- Stacks: "Weapon spell: ... cannot be ended prematurely; can only be cast on allies and/or self.
  Each character can only have one active weapon spell at a time."
- Interactions: "Warriors, Rangers and Paragons have no spells; they are not considered to be
  'Spellcasters'." "Many equipment items have upgrade components that trigger on spell usage." Dazed
  (see Interrupt). Monster AI reads the weapon, not the bar: "AI will only cast skills that trigger
  on spell casting (such as Backfire) on targets wielding a spellcasting weapon"
  (`Foe_behavior.html`).
- Note against `Cancel.html`: this page says cost is "not refunded should the spell ... be
  cancelled"; `Cancel.html` says the same for energy, adrenaline and overcast and excepts sacrifice.
- Other fields: the page is mostly lists; not transcribed.

### 36. Touch skill
Pages: `Touch_skill.html`.

- Is: "Touch skills are skill types that require the user to be slightly closer than adjacent to
  target to be activated. If the character is not in touch range when a touch skill is used, the
  character will try to move to the target to use the skill."
- Kind: a property of a skill.
- Limits: "Touch skills have slightly less range than adjacent... 86.746987951% to be exact."
- Interactions: "The Ranger's Expertise attribute reduces the energy cost of touch skills." "Some
  touch skills are also spells, so they will be affected by daze and effects that affect spell
  activation time." "'Can't Touch This!'" (the next touch-range skills fail). "Touch skills that are
  not spells or attacks will bypass targeting prevention and certain 'unkillable' foes' defenses
  (i.e. Kanaxai)."
- Exceptions: "Anomaly. Contrary to what the concise description suggests, Spear Swipe is not a
  melee attack, but a spear attack with touch range. Skills such as Strength of Honor will not
  trigger. 'Can't Touch This!' will protect against Spear Swipe." Iron Palm "Counts as a lead
  attack."
- Other fields: the page does not say.

### 37. Attack skill, attack interval, auto-attack
Pages: `Attack_skill.html`, `Attack_speed.html`, `Auto_attack.html`, `Double_strike.html`.

- Is: "An attack skill is defined as 'an enhanced melee or projectile attack'." "When activated,
  they cause you to attack and provide a damage bonus or additional effect for that attack."
- Kind: a property of a skill; and (attack interval) a rule about timing.
- Timing, quoted: "If an attack skill does not specify an activation time, it takes as long to
  activate as it does to make an attack. If an attack skill does specify an activation time, the
  activation time is affected by any effect that alters attack speeds, and the attack occurs halfway
  through the activation."
- Attack durations ("All values are listed as seconds between attacks. These are the exact values
  used by the game."), normal / +25% / +33% / -30% / -50%:
  - Axe, Daggers, Sword, Racing Beetle: 1.33 / 0.9975 / 0.8911 / 1.729 / 1.995
  - Scythe, Spear: 1.5 / 1.125 / 1.005 / 1.95 / 2.25
  - Hammer, Staff, Wand: 1.75 / 1.3125 / 1.1725 / 2.275 / 2.625
  - Bone Fiend: 1.86 / 1.395 / 1.2462 / 2.418 / 2.79
  - Attack spirit, Pet ("All pets except the Racing Beetle"): 2 / 1.5 / 1.34 / 2.6 / 3
  - Flatbow, Shortbow: 2.025 / 1.51875 / 1.35675 / 2.6325 / 3.0375
  - Longbow, Recurve Bow: 2.475 / 1.85625 / 1.65825 / 3.2175 / 3.7125
  - Hornbow: 2.7 / 2.025 / 1.809 / 3.51 / 4.05
  - Melee minion: 3.1 / 2.325 / 2.077 / 4.03 / 4.65
- How speed changes apply: "A skill which states that a creature 'attacks X% faster' reduces the
  duration of each of that creature's attacks by that percentage." "IAS and DAS are capped at +33%
  and -50% of the normal attack speed respectively." "Mighty Throw and Unblockable Throw take twice
  as long to activate as normal attacks."
- Weapon requirement: "Attempting to use an attack skill with the wrong kind of weapon will result
  in red message stating the wrong weapon type is equipped." "Many monsters can ignore the weapon
  restrictions of their attack skills. The most prominent example is the Doppelganger".
- Damage rule on this page: "The + damage (also called bonus damage) from all attack skills ignore
  armor rating; however, the base damage of a weapon is still affected by armor rating. The damage
  type of the bonus damage is the same as the base damage."
- What counts as what: "The buff effect applied by Pet attacks is not considered an attack skill,
  and as such Strength and skills such as Anthem of Weariness do not trigger. However, activating a
  pet attack is considered as using an attack skill for the purpose of Zealous Anthem and Anthem of
  Fury, and pet attacks are melee attacks on the skillbar for the purpose of skills such as
  Defensive Stance or Deadly Paradox." "a failed attack skill is still considered attack"
  (`Fail.html`).
- Auto-attack: "When a character is ordered to attack or use an attack skill on a foe, the character
  will continue to attack automatically and indefinitely until the target dies or a different
  command is given." "Auto attacking can be cancelled by moving or using the 'Action: Cancel Action'
  keybinding".
- Double strike: "The chance of performing a double strike with a normal attack is increased by 2%
  with each rank in Dagger Mastery. ... Dual attacks automatically double strike, while all other
  attack skills are incapable of double striking."
- Other fields: the pages do not say.

### 38. Overcast (read after Part 1 was written; replaces entry 18's stub)
Pages: `Overcast.html` (also `Exhaustion.html`).

- Is: "Overcast is a resource cost required by some elementalist skills and by some effects (usually
  triggered by skill usage). It is the energy equivalent of a Deep Wound, reducing your maximum
  energy by a fixed amount (3, 5 or 10), and is cumulative with prior overcast."
- Kind: a property of a skill (a cost) that is an effect on maximum energy.
- Changes / timing: "dissipates over time at the rate of 1 maximum energy regained every 3 seconds."
  "Whether dead or alive, your maximum energy restores at the same rate of 1 energy per 3 seconds,
  which means it takes 30 seconds to completely eliminate the impact of 10 points of overcast."
- When paid: "The effect is triggered at the start of activation, so the user is overcast even if
  the skill is canceled or interrupted."
- Rules: "Overcast has no effect on your available energy unless your post-overcast maximum energy
  is less than your current energy. For example, if your base energy is 30, Shocking an opponent
  drops your available energy to 20, while using some other 5 energy skill would reduce it to 25."
  "Repeated use of skills that cause overcast can reduce your maximum energy below zero."
- Lasts-ends: "Overcast can only be reduced by waiting it out; it persists even after death. It can
  be removed entirely by zoning."
- What it is not: "Unlike Deep Wound, Overcast is not a condition; it does not trigger skills
  depending on conditions and cannot be removed by generic condition removal skills."
- Note: `Skill.html` says "by 5 or 10"; this page says "(3, 5 or 10)".

### 39. PvE-only skill
Pages: `PvE-only_skill.html`.

- Is: "PvE-only skills are only accessible to roleplaying characters and only usable in PvE areas.
  PvE-only skills can be learned by a roleplaying character, but cannot be unlocked for the account.
  A character can only equip three PvE-only skills at a time."
- Kind: a property of a skill.
- Rules: "Some titles provide passive PvE-only effects when selected in the hero panel." "Some
  special skills are available while playing in PvE areas. Although only available in PvE, those are
  not considered PvE skills by game mechanics." "PvE-only skills cannot be learned with tomes."
  Heroes "cannot use PvE-only skills" (`Hero.html`). In a PvP arena the skill "will appear grayed
  out" (`Disable.html`). Most are "linked to a title track instead of an attribute"
  (`Skill.html`).
- Anniversary elites: "can only be captured from bosses that spawn in certain areas when at least
  one party member has a Proof of Triumph"; "considered PvE-only".
- Other fields: the page does not say.

### 40. PvP versions of skills
Pages: `List_of_PvP_versions_of_skills.html`, `List_of_PvE_and_PvP_versions_of_skills.html`,
`PvP-only_skill.html` (empty in the scrape), `PvP.html`. (No page named `PvP_skill`.)

- Is: from `Skill.html`: "Other skills have split versions for PvE and PvP, and update automatically
  when in each respective zone." From `PvP.html`: "As balance is a concern in PvP, the PvP effect
  causes many skills to be weaker in competitive play than in PvE."
- Kind: a property of a skill (two definitions, chosen by the kind of zone).
- What differs: the two list pages are tables of skill texts only. Examples read: "Brace Yourself!"
  recharge 4 against 12 in PvP, and "all foes" against "one foe"; "Fall Back!" recharge 20 against
  25; "Can't Touch This!" "allies within earshot" against "you"; "Find Their Weakness!" a different
  effect. So a split may change numbers, cost or recharge, and the effect text.
- Other fields: the pages do not say (no rule text on the list pages).

### 41. Monster skill
Pages: `Monster_skill.html` (head only).

- Is: "A monster skill is a skill that can only be used by NPCs ... They include unique effects
  (e.g. Stun Immunity), skills needed for special circumstances (e.g. Claim Resource), and special
  versions of player skills".
- Rules: "Typically, they are not tied to an attribute or a particular profession. Monster skills
  cannot be captured or copied (e.g. via Arcane Thievery); Inspired/Revealed Enchantment and
  Inspired/Revealed Hex are particularly effective at removing monster skills that are enchantment
  or hex spells, respectively, since they cannot be copied the aforementioned skills will recharge
  instantly."

### 42. Signet of Capture (skill capture)
Pages: `Signet_of_Capture.html` (also `Capture.html`, `Skill_Capture.html`), `Boss.html`.

- Rule: "Signet. Choose one skill from a nearby dead Boss of your profession. Signet of Capture is
  permanently replaced by that skill. If that skill was elite, gain 250 XP for every level you have
  earned." "you can only capture skills from a boss of the same primary or secondary profession as
  yourself." "Once killed, the corpse of a boss becomes a valid target for Signet of Capture,
  allowing players to permanently replace the signet with any of the non-monster skills that boss
  possesses and the character hasn't obtained yet." "Boss corpses persist indefinitely".

### 43. Target, called target
Pages: `Target.html`, `Call_target.html`.

- Is: "Target, as a noun, refers to the creature, interactive object, bundle or item another
  creature has selected. The target will be the primary recipient of any attack or skill they use."
- Kind: a value a body holds (its selected target); a rule about what a skill may target.
- Rules, quoted: "Skills can only target creatures. Most targeted skills place additional
  restrictions on the kinds of targets they apply to." Restrictions listed: Ally; Other ally; Animal
  companion; Party member; Other party member; Foe; Charmable animal; Summoned creature; Minion;
  Spirit; Allied Spirit; "Fleshy creature (Only Malign Intervention. Other skills may not be
  effective against non-fleshy creatures, but they can still be targeted.)"; Corpse; Exploitable
  Corpse; Dead party member.
- "Untargeted skills will work even when a specific game mechanic prevents targeting, e.g. Aegis can
  enchant someone inside a Well of the Profane and Inferno can be use against someone using spell
  targeting prevention."
- Default targets: "If no suitable target has been selected, most targeted skills will fail to
  activate and display a warning message." Exceptions: auto-target options; "Skills that target an
  ally, excluding skills that target other ally (cannot self-target), will automatically target the
  user." "Skills that target allied minions, spirits or exploitable corpses will automatically be
  used on the closest fitting creature."
- Called target: "When a character priority targets a foe, that foe will become the party's priority
  target, and the foe's location will be automatically pinged red." "If a second character in the
  same party calls a target, it overrides the prior priority target". "Henchmen and heroes will
  instantly engage any priority target that is in range. ... Henchmen and heroes will also switch
  targets if a new priority target is called if already engaged."
- Dead bodies: "A dead character is not a valid target for any skills except for resurrection skills
  and skills which specifically state that they target a corpse." (`Death.html`)

---------------------------------------------------------------------------------------------------

## PART 5 - COMBAT STATE, AI

### 44. "In combat" and "out of combat"
Pages: no page named `Combat`, `Combat_mode`, `In_combat` or `Out_of_combat` exists in the scrape.
The pages read define the state separately for each rule that uses it:

- For natural health regeneration (`Health_regeneration.html`): "Players are considered 'not in
  active combat', while not currently losing health nor attacking or targeting spells or signets on
  enemies or having signets and spells targeted on them." (full list in entry 21). `Health.html`
  words it: "not attacking, not taking damage from attacks, not using offensive skills, not being
  targeted by offensive skills, and has not lost health for 5 seconds".
- For adrenaline (`Adrenaline.html`): "All adrenaline is lost on death or after 25 seconds of
  non-combat (i.e. not attacking, not taking damage, even zero damage, or failing to gain
  adrenaline)."
- For hero and henchman AI (`Hero_behavior.html`): no definition; the page says what heroes do "in
  combat" and "out of combat" (entry 47), and that spirits "will only be cast when the hero enters
  combat, not when the player does".
- For combat in general (`Game_mechanics.html`): "In Guild Wars, combat happens in real time, and is
  simultaneous for all characters, friend and foe alike. Combat is not time compressed, or turn
  based".
- The Hero page's "Combat modes" (Fight / Guard / Avoid Combat) are AI settings; see entry 47.

### 45. Foe, passive foe, hostility
Pages: `Foe_behavior.html` (also `Foe.html`). (`Allegiance.html` is about guild factions:
"Allegiance is a term that describes which faction your guild or alliance allies with. There are two
factions. Kurzick, Luxon" - it is not a hostility rule.)

- Is: "A foe is any creature that can be the target of an attack or an offensive skill."
- Kind: a relation between bodies (what counts as foe or ally).
- Rules, quoted: "Players can only target foes with attacks and offensive skills and only foes can
  likewise target the party or its allies." "Foes can be hostile to each other." "Any creature that
  is not a foe is treated by the game as an ally." "Hostile foes do not appear on the compass unless
  they are selectable, e.g. wurms cannot be selected until they popup."
- Changes of hostility: "Minions can be turned into allies (e.g. using Verata's Aura) or become
  hostile (e.g. if the owner dies)." "Various events will change the status". "The Mad King's
  Influence is the only skill available to players that allows to turn hostile foes into temporary
  allies."
- Passive foe: "A passive foe is any seemingly neutral creature that can be the target of an attack
  or offensive skill. They do not aggro unless they take damage or the party attacks or uses an
  offensive skill on them, which cause them to become hostile." "Henchmen and heroes will only
  attack and/or use offensive skills on a non-charmable animal passive foe if any party member calls
  it as a target or the foe becomes hostile. Summoned creatures and summoning stone creatures will
  attack a non-charmable animal passive foe once they aggro it."
- Exceptions: passive charmable animals - "From all targeted skills, only those that can target foes
  will consider them valid targets, but among untargeted skills, not only offensive ones will affect
  them, some that affect allies may affect them too." Water Buffalos "cannot be targeted, so they
  can only be damaged with some point blank area of effect skills ... won't retaliate when attacked,
  they will just try to run away."
- Parties of creatures (`Monster.html`): "All creatures in explorable areas are also grouped into
  parties. Although most creatures hostile to player characters work together, there are some groups
  that are hostile to each other."
- Unsure: "The mechanics that decide whether they are considered allies or foes by untargeted skills
  are currently unknown."

### 46. Monster AI (how monsters choose targets and skills)
Pages: `AI.html` (a disambiguation: "AI stands for artificial intelligence, which in Guild Wars
determines the behavior of: Henchmen and heroes ..., Animal companions (see Pet behavior), Monsters
(see Foe behavior), NPCs"), `Foe_behavior.html`, `Patrol.html`, `Pop-up.html`, `Hard_mode.html`,
`Game_mechanics.html`. (No page named `Pet_behavior`.)

- Kind: a rule set for bodies not driven by a player.
- Principles, quoted: "Most monsters obey the same AI. A few of the principles are: They wander back
  and forth, either in a small area or over a patrol range. If you get within the danger zone, they
  become aggressive and attack you. Passive monsters (usually levels 0-2 in explorable areas) won't
  attack your party unless an offensive action is taken upon them first. When fighting, they have
  two priorities of who to target: weakest foes (by health and armor rating) and closest foes. They
  only overpower each other at extremes; for example, they will target the characters with lowest
  armor rating but a tank can draw focus by body blocking them. They each have a set of skills to
  which they are limited. The way they use these skills is embedded into the skill itself, so
  monsters with the same skills use them the same way. Some monsters (such as Chromatic Drakes and
  Graven Monoliths) can change their set of skills. When that happens, their behavior also changes
  to match the skills (i.e., getting close to use point blank area of effect skills)."
- `Game_mechanics.html`: "AI foes will often fight the closest character first. ... AI will also
  tend to attack weaker party members first, when all bunched together."
- Non-standard AI: "Some Monk and Ritualist monsters may kite attackers." "Some monsters (such as
  Siege Wurms) are completely stationary". "Burrowing Wurms are stationary while out of the ground,
  but they move while burrowing. They burrow after being out of the ground for a while, and will
  also burrow if no targets are within range." "Special boss-like foes (such as Glint, Kuunavang,
  Shiro Tagachi, and the Undead Lich) have special AI".
- Skill usage, quoted: "AI will only cast skills that trigger on spell casting (such as Backfire) on
  targets wielding a spellcasting weapon". "In Normal mode, AI will only use skills that inflict
  Blind (such as Blinding Flash and Throw Dirt) on a foe wielding a martial weapon." "In Hard mode,
  AI will only use some skills that inflict Blind ... on a martial primary profession foe wielding a
  martial weapon." "AI will only use some skills that inflict Blind (such as Eruption) on a foe
  wielding a martial weapon, regardless of it being Normal or Hard mode." "AI will use skills that
  have no other effect other than inflicting a condition (such as Blinding Powder, Hunter's Shot,
  and Sever Artery) on spirits, even though they are immune to all conditions except burning."
- Hard mode AI (`Hard_mode.html`): "Respond more quickly to area damage over time. Are more likely
  to fight for longer periods of time. Are less likely to ball around a single target if more
  targets are available. Are more likely to kite for long periods of time. Will not activate skills
  that increase attack speed with no other benefit."
- Patrol: "an NPC or mob of NPCs, usually hostile, which moves along a set path rather than
  wandering around within a small radius or standing still." "Enemies on patrol will stop moving if
  there is no player within roughly a compass range and a half worth of distance of them, when
  arriving at their next point along their patrol route." "sometimes patrols will fight each other".
- Pop-up: "a foe (often an entire group) which is initially hidden, only spawning after a trigger
  condition (usually, entering aggro range) is met." "Popups are not required to be killed for
  vanquishing an area as long as they do not appear in compass range."
- Unsure: target choice among several holders of aggro (see entry 30).

### 47. Hero and henchman AI, combat modes, flags, forced skills
Pages: `Hero.html` (also `Target_lock.html`), `Hero_behavior.html` (also `Hero_AI.html`),
`Henchman.html` (also `Henchmen.html`), `Hero_flag.html`. `Unexpected_hero_behavior.html` and
`Behavior_mode.html` / `Hero_Control_panel.html` were fetched and not read in full.

- Is: "A hero is an NPC who can be added to a party to act in place of a player." "Henchmen are
  computer-controlled adventurers". "heroes and henchmen share the same AI."
- Kind: a rule set for party bodies not driven by a player.
- Target hierarchy, quoted: "Heroes will lock onto a target based on the following hierarchy: 1.
  Locked target (by the owner of the hero) ... 2. Called target ... 3. Attacked target - When a
  player attacks a target, all heroes will quickly lock on that target (assuming the other rules are
  not active). A hero will stay on this target as long as at least 1 player is attacking the same
  target, even if the first player who attacked the target switches. If their current target is no
  longer attacked by any player, they will switch target to a target that is attacked by a player."
  "All players appear to have the same influence on the AI".
- Combat modes, quoted:
  - Fight: "They will attack (in priority order) called targets, selected targets within spirit
    range of the hero, non-selected enemies actively engaged with the party, and non-selected
    enemies within the hero's aggro range. They prefer attacking foes with the lowest armor rating,
    and will prioritize foes with the lowest health over foes above 50% their maximum health. They
    will separate from the flag or the controlling player, if necessary."
  - Guard: "Heroes will guard the area near a flag or the controlling player (whichever is closer
    and within earshot), refraining from combat until actively engaged. They will not attack enemies
    unless (in priority order) forced to use a skill, the selected target is called, the selected
    enemy actively engages the party, or the non-selected enemy enters the party's aggro circle.
    They will not move beyond the guarded area unless forced to use a skill and the target is
    out-of-range. They will return to the guarded area after using a forced skill or the enemy moves
    far beyond spirit range. They will often go out of their way to attack a spirit".
  - Avoid Combat: "Heroes never attack and will attempt to avoid enemies when attacked, kiting as
    needed. They will not attack selected or called targets unless forced to use a skill. They
    generally will not use skills that directly target foes or cause point blank area of effect
    damage". They will use: damaging skills that target allies, wards and wells, traps, summoning
    skills, item spells, damaging flash enchantments "if an enemy is in the area of effect".
  - "Pets belonging to heroes will use the same combat mode as their heroes."
- Forced skill, quoted: "The skill is prioritized and a green check mark appears on the skill until
  it is activated. The hero will cancel the activation of any skill it was using, and will not use
  any other skills until successfully using that skill. The hero will however still attack. If the
  hero was already using the skill, he will consider the execution done". "the hero will attempt to
  use it on the selected target, foe or ally, if appropriate, bypassing any target lock". Suppress:
  "The hero will never use a suppressed skill unless forced to by the player." "Any maintained
  enchantment will not be dismissed as long as the enchantment is suppressed."
- What the AI knows, quoted: "Heroes can 'read' health bars, and can detect the presence of hexes,
  conditions and enchantments." "They will not try to apply an enchantment, hex, condition or weapon
  spell on someone who is already affected by the same". "Heroes can detect enemy skill activation,
  and will only use interrupts which are appropriate to the skill type. They have no reaction time;
  their interrupts are never late." "Heroes do not coordinate their actions with each other."
  "Heroes have no concept of the danger of hexes and conditions ... They will remove these seemingly
  at random." "They will not prioritize any skills for interruption."
- Default skill usage (selection, quoted): "AI won't pre-cast Avatars before engaging in combat ...
  Heroes will activate it soon after hitting their first foe." "Except for Life, AI does not use
  passive spirits outside of combat." "NPCs will use maintained enchantments during combat, but
  dismiss most maintained enchantments out of combat in order to regenerate energy." "NPCs maintain
  Blessed Aura, Divine Boon and Unyielding Aura out of combat." "NPCs will wait to start casting an
  order until the previous application has run out". "NPCs will only use Blood Ritual/Blood is Power
  on martial profession allies that are holding a bundle or a caster weapon; even then, they wait
  until energy drops to 50% or less". "NPCs reserve party-wide healing skills (e.g. Heal Party)
  until multiple party members require healing. They prioritize the ally with the lowest health and
  will not protect goal-critical non-party NPCs". "NPCs will not use protection skills if the NPC
  itself is not in aggro range of an enemy or receiving damage from within casting range." "NPCs
  will first use resurrection skills on dead allies that also posses resurrection skills." "Heroes
  will only use shouts when in combat. Except for Speed boost shouts". "NPCs maintain preparations
  outside of combat". "NPCs do not spread conditions." "NPCs will use AoE spells on single targets".
  "NPCs will invoke Wards and Wells when engaged in combat, regardless of the benefits."
- Formation (`Henchman.html`): "Martial weapons will position the player in the front row, whereas
  players wielding projectile weapons (or without a main hand weapon equipped) will be placed in the
  middle row." Fixed profession order: Warrior, Dervish, Assassin, Paragon, Ranger, then
  Necromancer / Mesmer / Elementalist / Ritualist, then Monk.
- Flags (`Hero_flag.html`): "The correct heroes and/or henchmen will start moving to that
  destination and stay there as long as the flag is active." "If you set a flag too far into
  previously not yet traversed parts of a map, the party members will start moving directly towards
  it, oblivious to the terrain". Control: "your own heroes; the heroes of anyone directly above you
  who have left the game; any henchmen if you are the person at the top of the party list."
- Pings: "Heroes and Henchmen ... will focus on called targets but will ignore all other kinds of
  pings. NPC allies will not respond to any pings at all." (`Ping.html`)
- Limits: "A character can add up to seven heroes to the party". Henchman level "depends on your
  current location". Rewards: henchmen "take their share of any gold and items you find".
- Exceptions: "Anomaly. Henchmen move at 104% the speed of player characters and heroes. Most Eye of
  the North henchmen move faster than heroes".
- Unsure: the Hero behavior page is flagged "has changed as of the February 05, 2019 update, and may
  need to be updated"; several sections carry the incomplete warning; one line carries
  "[verification requested]" (doublecast enchantments); Target lock section is marked incomplete.

### 48. Minion, pet and spirit behaviour and traits
Pages: `Minion.html`, `Pet.html` (also `Animal_companion.html`), `Spirit.html`,
`Summoned_creature.html`. (Read in part.)

- Summoned creature: "a creature trait of an NPC that is typically brought into being by a character
  or NPC, including: Minions ..., Spirits ..., The four Asura summons, The creatures summoned by two
  of the Celestial skills". "These creatures are flagged (by the game's mechanics) with a separate
  trait, called summoned creature." Conflicts: the Ebon Vanguard Assassin "is not considered by the
  game as a summoned creature. However, it will still trigger Spirit's Gift, Explosive Growth, and
  Boon of Creation." "These NPCs are considered linked rather than controlled by the summoner."
- Minion: "Minions are considered summoned allies (not party members) bound to the Necromancer. In
  various occurrences, notably if the Necromancer dies, the minions become hostile to all creatures
  (except other minions that became hostile at the same time), including the party ... These minions
  remain masterless even if the former master is resurrected."
  - AI: "Minions will usually follow their master, except if a foe enters their Danger Zone or their
    master attacks a foe, in which case they will prioritize attacking this foe, not retreating from
    battle until it dies". "Minions do not consider skills, even offensive spells, as 'attacks'.
    They also will not attack when a target is called." "They do not flee from area of effect
    damage."
  - Timed decay: "They suffer increasing health degeneration that mimics decomposition, starting at
    1 pip at creation and increasing by 1 pip every 20 seconds. Although this is capped to 10 pips,
    their inherent degeneration appears to be able to increase indefinitely (nullifying attempts to
    use health regeneration after time)."
  - Numbers: armor "3.75 x level + 5"; Bone Fiends "2.84 x level + 3.1"; "Melee minions attack once
    per 3.10 seconds and Bone Fiends attack once per 1.86 seconds." Maximum minions by Death Magic
    rank 0..20: 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12. "Anomaly. The
    minion control limit is only checked when a new minion is acquired."
  - Traits: "Minions are not fleshy, except Flesh Golems." "Minions are undead summoned creatures:
    They take double damage from holy damage." "Minions have energy, even though they don't use it."
    "Anomaly. Critical hits do not cause minions to hit for maximum damage."
- Pet: "Pets follow their owners and use standard melee attacks. The pets' AI behavior is similar to
  that of minions: they attack and move to the owner's target, but have difficulty changing target
  and are easily bodyblocked." "All pets move 25% faster than regular NPCs, except the Moss Spider,
  Racing Beetle and Tiger." "A character's pet appears in instances that are not a guild hall,
  outpost or town".
- Spirit: "Non-fleshy. Attacks deal armor-ignoring damage." Immune to "Enchantments, hexes, the
  passive effects of other spirits, weapon spells, wards, and all conditions - except burning."
  "Cannot be targeted by hex or enchantment spells, even if those spells have an initial effect
  separate". Immune to "All forms of healing, including Divine Favor. Skills which cause the target
  to gain health will work on spirits". "Can be affected by knock down." "Are affected by chant and
  shout skills unless they specifically state" otherwise. "Spirits are allies, not party members".
  - Timing and range: "All attack spirit attacks are ranged attacks with no costs or recharge time,
    an activation time of 2 seconds, and a range of 1.35 Danger Zone radii (the same range as
    Longbows)." "the effective radius of passive spirits is roughly 2.7 Danger Zone radii".
  - Replacement: "Two allied spirits of the same type cannot exist within each other's (passive
    spirit) range; if a second spirit is summoned by any ally within the spirit's range, it will
    destroy and replace the first spirit, triggering any end effects of those spirits."
  - Activation: "Spirits created outside of the player's range (e.g. created by a distant Hero) will
    not attack until they are viewed".
  - Energy: "All spirits created by rituals have 31 energy (hostile spirits in Hard mode have 41
    energy) ... and have four pips of energy regeneration."
- Disagreement between pages: `Spirit.html` gives 2.7 and 1.35 Danger Zone radii; `Range.html` gives
  spirit range "roughly 2.5 times" and longbow range "about 1.5 times" the Danger Zone.

---------------------------------------------------------------------------------------------------

## PART 6 - WHAT A BODY IS: CREATURE TRAITS, LEVEL, MODES

### 49. Creature (monster), level, armor, health, energy
Pages: `Monster.html` (serves "Creature"), `Level.html`, `NPC.html`.

- Is: "A creature is one of the basic entities in the game world of Guild Wars. It is used to
  represent almost all living and animated beings, and even a few inanimate things, such as Xunlai
  Chests." NPC: "a creature that is not under the control or management of any player ... NPCs can
  be friendly or hostile." "Technically, henchmen, heroes and pets are NPCs".
- Kind: a body and the values it holds.
- Traits: "Each creature has a list of traits that can be tweaked, such as health, armor rating,
  attributes, being passive, fleshy, summoned, and being a boss." "these traits may be strongly
  associated with a particular type or affiliation, they are not rigidly tied to creature
  classification. ... Undead Sensitivity to Light is determined independently for each creature."
- Classification: three overlapping systems - creature type, affiliation, species (lore).
- Formulas, quoted: armor "The basic formula is: 3 * creature level + armor bonus" (bonus by
  profession, table values 20, 10, 0, 0, 0, 0, 10, 0, 20, 10 with the profession icons lost in the
  scrape); "Most warrior creatures have an additional 20 armor against physical damage and most
  ranger creatures have an additional 30 against elemental damage." Health: "Most creature's maximum
  health follows the simple formula level*20+80. In Hard mode, foes have an extra 20 health for each
  level above 20." Energy by profession: table values 20, 30, 40, 40, 40, 40, 30, 40, 30, 30 (icons
  lost); "Monsters also generally have one additional pip of energy regeneration."
- Level (`Level.html`): "NPCs can spawn at a higher or lower level, ranging from 0 to 42. Much like
  player characters, NPCs can gain experience and level up, but not higher than 20." "The level
  increases the base health, the number of available attribute points (for a player character) and
  the damage multiplier of armor-respecting skills." "The base damage multiplier increases by about
  5.3% for each level." Table (level: base health / NPC base armor / damage multiplier): 0: - / 0 /
  0.354; 1: 100 / 3 / 0.372; 5: 180 / 15 / 0.459; 10: 280 / 30 / 0.595; 15: 380 / 45 / 0.771; 20:
  480 / 60 / 1.000; 24: 560 / 72 / 1.230; 28: 640 / 84 / 1.516; 30: 680 / 90 / 1.682. "Exceptions to
  this are spirits, bosses, and boss-like foes."
- Unsure: `NPC.html` carries the incomplete warning.

### 50. Creature type, species, fleshy, corpse
Pages: `Creature_type.html`, `Species.html` (lore list only), `Fleshy.html`, `Corpse.html` (also
`Exploitable_corpse.html`), `Undead.html` (head only).

- Creature type: "a way of grouping creatures based on common responses to certain game mechanics,
  notably Disease, Miasma, Edge of Extinction, Charm Animal, creature hunts (except Undead Hunt and
  Skree Battle), and weapon slaying mods (except Charrslaying and Deathbane)." "Each instance of a
  creature can only have one type". "Not every creature has a creature type. Creatures without a
  type don't spread Disease and are unaffected by Edge of Extinction." "Family is the 'in-house
  terminology' used by ArenaNet for an NPC's creature type."
- Fleshy: "a creature trait that indicates that they are susceptible to Bleeding, Disease, and
  Poison; it also means that they will leave exploitable corpses. Most creatures in the game are
  fleshy." Non-fleshy types listed: Celestial creatures; Constructs; Elementals (excluding Roaring
  Ethers); Enchanted armors and weapons (with exceptions); Golems (Asuran); Ghosts; Jade constructs;
  Jellies; Minions (excluding Flesh Golems); Monoliths; Nightmares; Phantoms (excluding Krakens);
  Reed Stalkers ("all other plants are considered Fleshy"); Skeletons (with exceptions); Siege
  Devourers; "Spirits (are also immune to hexes and all conditions except Burning)"; Titans
  ("however, some Titans are Fleshy").
- Corpse: "A fresh corpse is the corpse of a fleshy creature which has not been exploited by a
  skill. Each fresh corpse may only be exploited once." "Skills that 'exploit the nearest corpse'
  refer to the closest corpse to the caster within spell range." "If a fleshy creature is
  resurrected from an exploited corpse, then dies again, that creature will leave another
  exploitable corpse." "Players killed by Unyielding Aura (PvP), and pets leave pre-exploited
  corpses." Timing: "Non-fleshy non-boss creatures' corpses generally disappear within a few
  seconds, while fleshy non-boss NPCs' corpses last much longer (approximately 45 seconds), and
  player character, henchman, hero and boss corpses remain indefinitely".
- Undead: the page read is lore plus a list; mechanics on it: "Weapons that deal extra damage to
  undead include ... any weapon with an of Deathbane upgrade."
- Unsure: `Creature_type.html` list section is marked incomplete; `Corpse.html` has "Nibble
  [verification requested]".

### 51. Boss
Pages: `Boss.html`.

- Is: "A boss is a creature trait of an NPC."
- Kind: a trait of a body that changes its values and what its death gives.
- Changes, quoted: "Bosses have innate +3 health regeneration." "In Prophecies and Eye of the North,
  most bosses have Natural Resistance." "In Factions, Nightfall, and Eye of the North, bosses deal
  double damage and have halved skill activation and recharge time."
- On death: "Killing a boss yields twice the experience compared to non-bosses of the same level."
  "The party receives a +2% Morale Boost and all skills are instantly recharged." "A boss usually
  drops up to four times more and better loot". "Once killed, the corpse of a boss becomes a valid
  target for Signet of Capture". Allied bosses: "When they die, the party receives a standard morale
  boost and you can capture their skills."
- Interactions: "Technobabble is a skill behaving differently depending on whether the target is a
  boss or not." Blessings and scrolls that "grant more benefit or extend their duration upon killing
  a boss". "Typically, hard mode bosses use the same builds as their normal mode counterparts."
- Other fields: the page does not say.

### 52. Hard mode and normal mode
Pages: `Hard_mode.html`, `Normal_mode.html`.

- Is: "Hard mode is a more challenging version of Guild Wars that is unlocked for an account when
  any character completes a campaign, for that campaign."
- Kind: a setting of an instance that changes the values of foes.
- Changes, quoted: foes "Are at higher levels. Every level gained translates to 20 more health and
  roughly 5% more skill damage". "They do not gain an armor rating bonus for their increased level:
  Foes that are below level 20 in normal mode will have a base armor of 60 in hard mode. Foes that
  are above level 20 in normal mode will have the same armor in both modes." "Have 20 more maximum
  health for every level above 20". "Have higher attributes." "Move about 33% faster." "Have about
  25% attack speed boost, resulting in 33% more hits in the same time frame." "Have halved
  activation times for skills that normally take more than 2 seconds to activate." "Non-boss foes
  get an elite skill and may have additional non-elite skills." AI changes: entry 46.
- Other rules: "Resurrection Shrines will not work if every party member has 60% Death Penalty; a
  wipe will return your party to the last town or outpost." "Party members are automatically granted
  a buff that boosts earned experience by 50%." "In The Underworld and The Fissure of Woe, foes can
  have greater innate health regeneration at the expense of lowered health."
- Level map (normal -> hard), non-boss foes: 0 -> 20; 0...4 -> 22; 3...9 -> 23; 10...14 -> 24;
  15...19 -> 25; 20...24 -> 26; 26 -> 29; 26...28 -> 30; 29...30 -> 32; 31 -> 33; 34 -> 36...40.
  Bosses: 5...8 -> 26; 9...15 -> 27; 14...18 -> 28; 19...22 -> 29; 24...28 -> 30; 30 -> 32; 34 ->
  36; 38 -> 40. Allies: 0...20 -> 20; 20...30 no change. "Charmable animal levels are not affected".
- Eligibility: "available to every level 20 character on the same account"; one ineligible member
  disables it for the party.
- Unsure: "generally conform to the pattern below; however, there are a number of exceptions";
  `Normal_mode.html` carries the incomplete warning.

### 53. Environment effect
Pages: `Environmental_Effect.html` (also `Environment_effect.html`, `Environment_skill.html`). The
list was read in part.

- Is: "An environment effect is a type of skill that is triggered rather than activated; it cannot
  be learned or used by any creature. Triggers include certain types of terrain, proximity to an
  NPC, certain locations, and holding specific bundles."
- Kind: an effect on a body, applied by place.
- Lasts-ends: "They cannot be removed and can only be prevented by avoiding the relevant trigger."
- Other: "Flux effects affect all PvP areas."
- Timed examples from the list (texts as given): Acid Trap "you take 20 damage each second"; Aspect
  of Depletion "every 30 seconds, you lose 10 Energy and take 8 points of damage for every point of
  Energy lost this way"; Aspect of Exhaustion "10 Overcast every 30 seconds"; Aspect of Torment "50
  damage every 3 seconds if you don't use a skill"; Aspect of Failure "all of your spells fail";
  Aspect of Soothing "it takes you twice as long to gain adrenaline"; Blessed Water "Enchantment
  durations are increased by 20%"; Cower in Fear "Players move, attack, and activate skills 15%
  slower"; Curse of the Bloodstone "Resurrection skills take 4 times as long to cast"; Curse of
  Silence "shout and chant skills cannot be used"; Defiled Water "condition durations are increased
  by 20%"; Dreadful Pain "Players take 20 damage when they activate a skill". (`Fail.html`: "The
  Loose Magic environment effect causes failure of all skills.")
- Other fields: the page does not say.

---------------------------------------------------------------------------------------------------

## PART 7 - DEATH, MORALE, REWARDS

### 54. Death
Pages: `Death.html`.

- Is: "Death occurs whenever a creature's health drops to zero."
- Kind: something that happens.
- Changes, quoted: "Death also causes the loss of all energy and adrenaline, removes most effects
  and prevents energy regeneration. A dead character is not a valid target for any skills except for
  resurrection skills and skills which specifically state that they target a corpse." "Upon death,
  all effects gained from skills or consumables are removed except for certain consumable effects"
  (rock candy rushes, consumable set effects, Lunar Fortune effects). "Dead characters do not gain
  their share of party experience." Overcast "persists even after death" (`Overcast.html`).
- Timing rules: "Being resurrected at a Resurrection Shrine leaves a character untouchable for 5
  seconds." "There is a short grace period from Death Penalty after resurrection ... This period
  lasts 14 seconds in PvE and 5 seconds in PvP."
- Triggers on death (lists on the page): of a non-spirit creature - Edge of Extinction, Pestilence;
  of an ally - Dwayna's Sorrow, Death Nova, Death Pact Signet; of an allied minion - Feast for the
  Dead, Jagged Bones, Putrid Flesh; of a spirit - Gaze of Fury, Reclaim Essence, Spirit to Flesh,
  Feast of Souls, Rupture Soul; of a foe - Blood Bond, Icy Veins, Malign Intervention, Putrid Bile,
  Reaper's Mark, Incendiary Bonds, Assassin's Promise, Asuran Scan. "Skills with effects that
  trigger from damage that would cause death": Divine Intervention, Judge's Intervention, Angelic
  Bond. "Hexes that are automatically removed when the caster dies" (section marked incomplete):
  Insidious Parasite, Life Siphon, Life Transfer, Parasitic Bond, Spinal Shivers / Shivers of Dread,
  Mind Wrack, Expose Defenses, Siphon Speed, Siphon Strength.
- Instant death: "the expiration of Vengeance, or being hit by an automatically lethal hazard in
  PvE, such as a boulder"; effects that only affect minions, spirits or summoned creatures.
- Zoning: "Upon leaving an explorable area and entering a mission area or another explorable area
  via a portal or NPC ..., any dead party members and animal companions will be alive again".

### 55. Party wipe, resurrection shrine, resurrection
Pages: `Party_wipe.html` (also `Wipe.html`), `Resurrection_Shrine.html`, `Resurrection.html` (head).

- Wipe: "A wipe occurs once all players are dead and no surviving heroes or henchmen have usable
  resurrection skills (excluding Lively Was Naomei and Restoration). If the party is eligible for
  resurrection by a Resurrection Shrine, a countdown will appear".
- Timing: "the resurrection timer (which counts down from 10 seconds) can be stopped and wipe
  cancelled if the surviving party members become able to resurrect others." "In PvE, 10 seconds
  after a party wipe, all members are teleported to the shrine and (if dead) brought back to life at
  full health, but with the energy they had when they died." (`Death.html` says instead "resurrected
  characters will come back to life with full health and energy" - the two pages differ on energy.)
- Where: "the entire group will respawn at the last activated friendly Resurrection Shrine. If there
  are no shrines ... the team will instead be brought back to the last town or outpost visited."
  "Missions: A party wipe will cause the mission to fail". "allowing an important NPC ... to die
  will cause a party wipe."
- Shrine: "Shrines are not active by default ... Further shrines can be activated by approaching
  them ... Most will activate near aggro range." "Guild versus Guild: Resurrects all team members
  that aren't at maximum Death Penalty every 2 minutes by the match clock." "Alliance battles:
  Resurrects players twenty seconds after death." "When resurrected, all shrines provide you with
  Untouchable."
- Resurrection: "Hard resurrection ... refers to reusable skills. Soft resurrection ... refers to
  the two resurrection skills that cannot be reused until recharged by a morale boost or by zoning."
  "In PvE, resurrected foes will not yield experience, loot, and will not count towards bounties."

### 56. Death Penalty and Morale Boost
Pages: `Death_Penalty.html`, `Morale.html` (also `Morale_boost.html`).

- Is: "Death Penalty (DP) is an effect that decreases a character's maximum health and energy by
  1-60%." "A Morale Boost is an effect that increases your base Energy and Health by one to ten
  percent. It is not applied to energy or health from equipped armor or weapon sets, but is applied
  to the bonus energy from Energy storage."
- Kind: an effect on a body (one signed value).
- Changes: "Each time a character dies they suffer a 15% DP in post-Searing PvE and many PvP areas.
  Consecutive deaths stack, up to a maximum of 60%." "The monster skill Touch of Dhuum inflicts 15%
  Death Penalty."
- Stacks: "Morale boosts will counter the amount of Death Penalty. If the boost amount is greater
  than the penalty, the difference is added as a Morale Boost." "Morale Boosts are capped at +10%;
  Death Penalty at -60%."
- Lasts-ends: "Death Penalty is reset when the party enters an outpost; when the party resigns, even
  if the resign doesn't move the party to an outpost; between PvP matches." "In PvP, killing an
  enemy player removes 2% DP for each living teammate. In PvE, gaining 75 experience will remove 1%
  DP". "Both Morale Boosts and Death Penalties remain until the party enters an outpost."
- Triggers of a boost: "2%, whenever any boss dies"; "2%, receiving the Favor of the Gods ... or 'To
  courage' blessing"; "2-5%, certain events during missions"; consumables. Skill-recharging and
  non-recharging sources are listed separately. "Holding the Tower Flag Stand in GvG for 2 minutes
  gives a 10% Morale Boost."
- What a boost triggers: instant recharge of skills (for the recharging sources); "Resurrection
  Signet, Sunspear Rebirth Signet, and Celestial skills require a Morale Boost to recharge."
- Exceptions (no DP): "Deaths in towns during Special events. Non-damage based PvE deaths due to
  game mechanics, e.g. due to Sulfurous Haze, crushing machines ..., or being hit by Boulders.
  Deaths in pre-Searing Ascalon. Deaths due to the effects of Vengeance, Unyielding Aura (PvP), 'By
  Ural's Hammer!', or Death Pact Signet. Dying shortly after resurrection (5 seconds in PvP, 14 in
  PvE). Deaths in these PvP arenas or missions: The Crag, Alliance Battles, the Jade Quarry, and
  Fort Aspenwood."
- Who: "Death Penalty does not affect PvE enemies, minions, spirits, or pets (with some exceptions),
  though pets can accumulate Death Penalty in PvP." "While in a form, disguise or under an effect
  which change the max health, max energy and skillbar ... the Morale Boost does not increase the
  health and energy, only the skills will be recharged."
- Interactions: "Health sacrifice also ignores the short span after resurrection during which
  accumulating of Death Penalty would be prevented" (`Sacrifice.html`).

### 57. Experience and skill point
Pages: `Experience.html`, `Skill_point.html`.

- Is: "Experience is a measure of a character's prowess; it is awarded for killing most foes,
  completing missions and quests, capturing elite skills, and turning in storybooks. Once gained,
  experience cannot be lost."
- Kind: a value a body holds.
- Formula, quoted: "The basic formula for gaining a level is: 1400 + 600 * Current level. After
  reaching 182,600 experience points, the threshold is capped at 15,000." Totals: level 2 at 2,000
  ... level 20 at 140,600; "23+: 182,600 + (level - 23) * 15,000".
- Per foe, quoted: "The amount of experience gained from killing creatures depends on three factors:
  The character's level relative to that of the foe killed. The number of nearby party members.
  Under certain circumstances, nearby NPCs can also share. Various experience multipliers". "In
  addition, experience gain is capped at 280 points per foe before applying any multipliers." Table
  (monster level minus character level -> experience): +11 or more 280; +10 264; +9 248; +8 232; +7
  216; +6 200; +5 184; +4 168; +3 152; +2 136; +1 120; same 100; -1 80; -2 64; -3 48; -4 32; -5 16;
  -6 or more 0. "Divided between two party members" column is exactly half. Level 0 foe: character
  level 5 -> 5; 4 -> 10; 3 -> 15; 2 -> 20; 1 -> 25.
- Multipliers: "Boss kills double the experience gain. Hard mode kills grant 1.5 times the
  experience. Kills while under the influence of experience scrolls increase the experience gained
  by 1.5 to 3 times. Nightfall bounties double the experience gained from killing foes. These
  bonuses stack multiplicatively and are capped at 3.5x." (`Effect_stacking.html` lists "Combat
  experience 350%".)
- Who qualifies, quoted: "To gain experience for a kill, you typically need to aggro that foe or any
  other member of its group if it is in one" - by having it in aggro radius ("the foe needs to be
  hostile. Passive foes will not count"), hitting from range, "using a spell (even if ... the line
  of sight is obstructed)", using a skill on a team member already in the fight, or "having a
  summoned ally attack that foe". "Skills having an effect during the fight but used before the
  fight such as Retribution will not make you eligible". "You do not gain experience for killing
  summoned allies (such as minions or spirits) nor PvE foes that have been resurrected".
- Interactions: "you will lose 1% of your Death Penalty for every 75 XP gained." Dead characters get
  none (`Death.html`).
- Skill point: "One skill point each time a character levels up; after reaching Level 20, they are
  awarded for every 15,000 experience points gained." "One skill point for completion of a
  Cooperative Mission. In Factions and Nightfall, one additional skill point is awarded each for
  Expert's and Master's completion." (`Experience.html`: "It takes only 13,400 xp to gain the first
  skill point after maxing levels, incrementing by 600 xp until reaching the maximum 15,000".)
- Limits: "Before the April 8, 2024 update, if a character gained more than 4,294,967,294
  experience, the game client would crash ... Now, instead, they no longer gain XP."

### 58. Loot assignment (the rule only)
Pages: `Loot.html` (also `Drop.html`), `Loot_scaling.html`, `Anti-farm_code.html`,
`Unclaimed_Items.html`. (No page named `Drop_assignment`.)

- Rule, quoted: "Non-boss foes usually drop a single item or pile of gold, while bosses can drop up
  to four items and a pile of gold." "Items dropped by foes are assigned to a single ally and gold
  coin drops are unassigned." "Items that drop from unlocking a chest are assigned to the party
  member that opened it." "Drops assigned to heroes, henchmen, and other NPCs are invisible." "Gold
  is not distributed until a character picks it up, after which it is evenly divided among party
  members (the amount assigned to heroes and henchmen is removed from the game)."
- Timing: "Unclaimed drops become unassigned after ten minutes or if the assigned character leaves
  the area; unassigned drops can be picked up by anyone."
- "Foes that have been resurrected (such as Roaring Ethers) do not drop items nor gold when killed."
- Loot scaling: "The number of drops you get are scaled to your party size and to the speed at which
  enemies are killed." Affected: common (white) items, gold. Exempt: skill tomes, scrolls, dye, rare
  materials, gemstones, rare (gold) items, unique (green) items, special event items.
- Unsure: `Anti-farm_code.html` separates "Official facts" from player tests marked "Accepted",
  "Disputed" and "Speculative"; `Unclaimed_Items.html` has "There is a limit of 12 items; any beyond
  that amount will be lost. [verification requested]".

---------------------------------------------------------------------------------------------------

## PART 8 - PLACES, PVP, CONNECTION

### 59. Zone, instance, zoning
Pages: `Zoning.html`, `Instance.html`.

- Is: "An instance is a game location that is specifically generated by the game for a party." A
  zone has "A number that determines whether the instance is a staging or a combat area - staging
  areas are persistent, massively multiplayer, and can have multiple districts; combat areas are
  instanced and contain only the player characters that entered at creation of the instance."
- Kind: something that happens (zoning) with a fixed list of resets.
- Changes on zoning, quoted: "Health and energy are fully restored. Any dead party member or pets
  are resurrected. All bundles are removed. Any minions are destroyed. Both zones are recreated
  (which re-populates foes, redistributes bosses and chests, and resets any unfinished quests). All
  effects (hexes, conditions, etc.) are removed from all characters, with two exceptions: Morale
  Boosts and Death Penalty are retained (when entering a new combat area). A character in a Siege
  Devourer will remain with it".
- Interactions: elite skills ("After zoning, only the right-most elite skill will remain"); overcast
  ("can be removed entirely by zoning"); soft resurrection skills recharge "by zoning"; attribute
  blessings "last 20 minutes or until you zone".

### 60. PvP rules that change mechanics (brief)
Pages: `PvP.html`, plus lines on the pages above.

- "the PvP effect causes many skills to be weaker in competitive play than in PvE" (split skills,
  entry 40). PvE-only skills are greyed out (entry 9). "PvP-only characters are level 20 by default"
  (`Level.html`) and "always have the maximum possible armor rating" (`Game_mechanics.html`).
- Body blocking between allies applies only in PvP (entry 32).
- Death Penalty: removed 2% per living teammate on a kill; grace period 5 seconds instead of 14;
  pets accumulate it; some arenas apply none (entry 56).
- Fast Casting's recharge effect and its bypass of the 50% recharge cap are "In PvE" only
  (`Attribute.html`, `Recharge.html`). Mysticism's armor is "in PvE".
- Attribute points cannot be assigned during PvP matches (`Attribute_point.html`).
- Low-level arenas: "elite skills are banned".
- Latency: "player inputs such as movement and skill activation, are server sided. Latency combined
  with server sided movement means Bull's Strike and Enraged Smash will knock you down, even though
  your character stopped moving client side."
- Heroes "can no longer be used in PvP (with the exception of Isle of the Nameless (PvP) and
  Training Arena)".

### 61. Ping, latency, and the game's unit of time
Pages: `Ping.html`, `Latency.html` (also `Lag.html`). (No page named `Tick`.)

- `Ping.html` is about compass pings: "A ping is a small colored circle with an expanding 'ripple'
  flash which appears briefly in the Compass". Red (player or called target), yellow (mission), blue
  (mission-critical bundle).
- Latency: "the time and delay between client-server requests, usually measured in milliseconds."
  "According to NCsoft, the performance monitor is not an accurate measurement".
- Server authority, quoted: "activation is handled by the game's servers rather than the player's
  computer, making skill use subject to lag. Often players will not notice any resultant latency,
  since it is typically less than 400 milliseconds." (`Activation_time.html`)
- The unit of time: no page read names a server tick or frame rate. Every rate is stated in seconds
  or per second: health pips "2 Health gained or lost each second", energy pips "1 Energy gained or
  lost every 3 seconds", overcast recovery "1 maximum energy regained every 3 seconds", minion decay
  "increasing by 1 pip every 20 seconds", natural regeneration steps at 5, 7, 9, 11, 13, 15, 17
  seconds, adrenaline loss "after 25 seconds of non-combat", aftercast "3/4 second", knock down "2
  seconds". Whether health changes once a second in a lump or continuously, the pages do not say.

---------------------------------------------------------------------------------------------------

## CROSS-CUTTING RULES

Orders in which things are resolved (each quoted in its entry above):

1. Cost timing. Energy "is spent when the skill starts activation" (`Skill.html`). Overcast "is
   triggered at the start of activation" (`Overcast.html`). Sacrifice is forfeited "After
   successfully activating" (`Sacrifice.html`). Adrenaline: on activation "its pool is reset to zero
   and all other skills lose one strike (25 units) of adrenaline, whether or not the skill is
   interrupted or it fails" (`Adrenaline.html`).
2. The life of an activation. Selection starts the activation time; elapsing executes the skill;
   then aftercast (3/4 second where it applies); recharge "begins recharging at the exact moment the
   skill is completed or prevented"; a queued skill starts "as soon as activation completes for the
   first skill or after any aftercast delay ends".
3. Four ways an activation ends without executing, and what each costs:
   - cancel: cost paid (sacrifice "normally not"), no recharge, no aftercast;
   - interrupt: skill "cannot be activated again until it has recharged", queue emptied;
   - fail: "recharges instantly", cost lost; an invalid-target fail "will not occur until the
     casting time is complete";
   - knock down: recharge applies; not an interrupt, so interrupt prevention does not stop it.
4. Attack skills land at the half-way point: the hit or the projectile launch is "half-way through
   the interval"; the second half returns to neutral; a skill with an explicit activation time may
   skip the second half of the previous attack.
5. Recharge modifiers: reductions multiply together, capped at 50% in total (one skill may exceed
   it); added recharge and disable time are added after the reduction ("2/3*60s+30s=70s"). Disable
   on a recharging skill takes the longer of the two times.
6. Effects of one type are removed newest first, one at a time, each removal able to trigger effects
   still present.
7. Effects are calculated oldest first ("usually"), with stated exceptions.
8. Regeneration and degeneration are summed first and capped at +10 / -10 afterwards.
9. Maintained enchantments are dropped newest first when energy reaches zero or when pre-cap energy
   degeneration passes 10.
10. On an attack with an adrenaline-clearing skill, "this effect is applied after any strike obtained
    from the attack".
11. Hero targeting priority: locked target, then called target, then the target a player attacks.
    Fight mode: called targets, selected targets within spirit range, enemies engaged with the
    party, enemies in the hero's aggro range.
12. Loot: items are assigned to one ally at the drop; after ten minutes, or when the assignee leaves
    the area, they are free for anyone.

What counts as what:

- "Health regeneration does not count as healing and degeneration does not count as damage".
- "Sacrifice counts as health loss".
- "Overcast is not a condition".
- Knock down, death, failure and disabling "are not considered interrupts".
- "a failed attack skill is still considered attack" (as are blocked and missed ones).
- A pet attack's buff "is not considered an attack skill", yet activating one counts as using an
  attack skill for Zealous Anthem and Anthem of Fury.
- "Any creature that is not a foe is treated by the game as an ally."
- Spirits and minions are "allies, not party members".
- "All effects are internally implemented as skills, with the possible exception of the hard mode
  icon."
- A skill greyed out for the wrong weapon is not "disabled": it does not recharge and keeps its
  adrenaline.
- Special skills available only in PvE "are not considered PvE skills by game mechanics".
- "Minions do not consider skills, even offensive spells, as 'attacks'."
- The vertical axis is ignored for melee reach, line of sight and body blocking ("Guild Wars has no
  Z-axis"), but projectile range of bows and spears "is affected by height".

Rounding:

- Adrenaline from damage: 1 unit per 1% of maximum health lost, "rounded down".
- Percentage energy effects: Attuned Was Songkai "rounded up from 0.5" ("Similar to duration
  effects"); Auspicious Incantation, Elemental Attunement, Master of Magic and Quickening Zephyr
  "rounded down from 0.5" ("Unlike duration effects"); other Elementalist attunements "rounded half
  to even".
- Skill numbers by attribute rank: no formula or rounding rule is on any page in the scrape that was
  found; only the notation "a...b...c" and the one worked table on `Breakpoint.html`.

Caps met (see entry 26 for the full table): regeneration +10 / -10; recharge reduction 50%;
activation time -25% / +150% (Fast Casting outside the cap); attack speed +33% / -50%; movement
+34% / -50%; adrenaline gain +100% / -50%; attributes 0 to 20; Morale +10%; Death Penalty -60%;
experience multiplier 3.5x; experience per foe 280 before multipliers; skill armor bonus +25.

Disagreements between pages (reported, not resolved):

- Overcast size: "5 or 10" (`Skill.html`) against "3, 5 or 10" (`Overcast.html`).
- Spirit ranges: 2.7 and 1.35 Danger Zone radii (`Spirit.html`) against 2.5 and 1.5
  (`Range.html`).
- Energy after a shrine resurrection: "the energy they had when they died" (`Resurrection.html`)
  against "full health and energy" (`Death.html`).
- Natural regeneration onset: a 5/7/9/11/13/15/17 second table (`Health.html`) against "after a few
  seconds ... every few seconds" (`Health_regeneration.html`).
- Maintained-enchantment range grace: "a brief grace period" (`Upkeep.html`) against "5 seconds"
  (`Range.html`).

---------------------------------------------------------------------------------------------------

## MECHANICS FOUND BUT NOT READ (or read only in part)

Fetched, not read or only skimmed:
- `Unexpected_hero_behavior.html` - skill-by-skill hero AI faults.
- `Behavior_mode.html` / `Hero_Control_panel.html` - the hero control panel guide (only the combat
  mode lines were checked; they repeat `Hero.html`).
- `Tanking.html` - aggro management tactics.
- `Movement.html`, `Movement_speed.html`, `Running.html`, `Double_running.html` - movement and speed.
- `Critical_hit.html`, `Attack.html`, `Miss.html`, `Block.html` - attack resolution.
- `Party.html` (also `Party_member.html`, `Group.html`), `Ally.html`, `Party_range.html`.
- `Earshot.html`, `Skill_type.html`, `Skill_(skill_type).html`, `Adrenal_skill.html`,
  `Passive_skill.html`, `Duplicate_skill.html`, `Skill_template.html`, `Skill_nomenclature.html`
  (head only), `Skill_quick_reference.html` (head only), `Concise_description.html` (read; it lists
  the terms Block effect, Drop effect, Easily interrupted, End effect, Initial effect, Interrupt
  effect, Negation effect, Prevention cost, Removal cost, Removal effect, Renewal effect,
  Unblockable).
- `Secondary_profession.html`, `Primary_attribute.html`, `Attribute_bonus.html`, `Unlock.html`.
- `Weapon_swap.html` (head only), `Weapon_set.html`.
- `Plant.html`, `Undead.html` (head only), `Species.html` (lore list only), `Pet.html` (behaviour
  section only), `Spirit.html` and `Minion.html` (mechanics sections only).
- `Interrupt.html`, `Knock_down.html`, `Resurrection.html`, `Environmental_Effect.html`,
  `Fail.html`, `Recharge.html`, `Disable.html`, `Upkeep.html`, `Sacrifice.html`, `Spell.html`,
  `Touch_skill.html`, `Attack_skill.html`, `PvE-only_skill.html`, the two PvE/PvP list pages and
  `Monster_skill.html`: rule text read, long skill tables not transcribed.
- `Game_mechanics.html` (also `Game_mechanic.html`): an overview; the Survival, Combat,
  Resurrection, Upgrades and Requirements sections were read, the rest not.

Seen in the path list or linked, not fetched:
- `Damage_calculation.html`, `Order_of_damage_modifiers.html`, `Armor_calculation.html`.
- `Natural_Resistance.html`, `Dazed` (linked from Interrupt), `Quarterknocking` (linked from Knock
  down), `Spell targeting prevention`, `Shutdown`, `Positioning`, `Priority target`.
- `Flash_enchantment.html`, `Skill_chaining.html`, `Attack_Chain.html`, `Doublecast.html`.
- `Target_Acquisition.html`, `Targeting.html`, `Called_target.html`.
- `Pet_Control_panel.html`, `Charmable_animal.html`.
- `Dishonorable_Combatant_System.html`, `Dishonor.html`.
- `Health_gain.html`, `Health_loss.html`, `Health_sacrifice.html`, `Energy_management.html`.
- `Area_of_effect.html`, `Adjacent.html`, `Nearby.html`, `In_the_area.html`, `Spirit_range.html`,
  `Half_range.html`, `Projectile.html`.
- `Stacking.html`, `Duration.html`, `Bundle.html`, `Base_resurrection.html`.
- `Affiliation` (the classification `Creature_type.html` and `Monster.html` point to),
  `Affiliation_rank.html`, `Allegiance_rank.html`.
- `Title (skill type)`, `List of temporary skills`, `Passive skills` of monsters.

## PAGES GIVEN THAT DO NOT EXIST IN THE SCRAPE

- `Skill_progression` (also `Progression`, `Attribute_rank`): no page. No page found states the
  formula or rounding by which a skill's numbers scale with rank. The nearest are
  `Attribute.html`, `Attribute_point.html` and `Breakpoint.html` (entry 19).
- `Half_skill_recharge`, `Half_casting_time`: no page; `HSR.html` and `HCT.html` read instead.
- `Skill_disable`: no page; `Disable.html` read instead.
- `Skill_activation`: no page; `Activation.html` serves Activation time.
- `Spellcasting`: no page; `Spell.html` read instead.
- `PvP_skill` / "PvP skill version": no page; `List_of_PvP_versions_of_skills.html` and
  `List_of_PvE_and_PvP_versions_of_skills.html` read. `PvP-only_skill.html` exists but is empty in
  the scrape.
- `Energy_cost`, `Adrenaline_cost`, `Sacrifice_cost`, `Upkeep_cost`: no pages; `Energy.html`,
  `Adrenaline.html`, `Sacrifice.html`, `Upkeep.html` read instead.
- `Obstruction`: no page; `Obstructed.html` serves Line of sight.
- `Height_advantage`: no page; the rule is on `Range.html`.
- `Combat`, `Combat_mode`, `In_combat`, `Out_of_combat`: no pages (entry 44).
- `Natural_health_regeneration`: no page; `Natural_regeneration.html` read.
- `Tick`: no page.
- `Drop_assignment`: no page; `Loot.html` / `Drop.html` read.
- `Pet_behavior` (linked from `AI.html`): no page; `Pet.html` read in part.
- `Skill_bar` and `Compass` exist only as copies of the "User interface" page.
- `Allegiance` exists but is about Kurzick / Luxon guild allegiance, not hostility between bodies.
- `Species` exists but is a lore list; the mechanic is on `Creature_type.html`.
