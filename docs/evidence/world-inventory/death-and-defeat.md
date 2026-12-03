# World inventory: death, resurrection and defeat

Group: DEATH, RESURRECTION AND DEFEAT. Read from the scraped Guild Wars Wiki
(`frenkey-derp/scraped_wiki`, `pages/`), on 2026-12-02, following `BRIEF.md`. Facts only, in the
pages' own words; "the page does not say" where a page is silent. Ledger numbers are from
`docs/game-rules.md`. Terms are from `config/flavors/Vanilla/World/skills/terms.json`, written
`field:term`.

Pages read (page file names, `.html` dropped): Death (= Dead), Corpse (= Corpse_exploitation,
Exploitable_corpse), Resurrection (= Resurrection_skill), Resurrection_Shrine
(= Resurrection_Shrines), Resurrection_Signet, Party_wipe, Resign, Death_Penalty, Morale
(= Morale_boost), Observer_mode, Respawn, Survivor, Mission (= Missions), Hard_mode, Hero, Henchman,
Henchmen, Pet, Disabled, Spirit, Untouchable, Resurrect_Party, Curse_of_Dhuum, Touch_of_Dhuum,
Scroll_of_Resurrection, Seed_of_Resurrection, Resurrection_Orb, Experience, Allies, Elite_Mission,
Cinematic, Special_command (= deaths), Adrenaline, Death_leveling, Explorable_area, Instance,
Allegiance, Quest, Party_window (= Compass, Chat: the scrape serves the user-interface page for all
three), Zoning, Map_travel, Sulfurous_Haze, Boulder, Vengeance, Death_Pact_Signet, Unyielding_Aura,
Rebirth, Light_of_Dwayna, Brawling, Effect, Recharge, Skill, Hero_AI, Minion, Masterless_minion,
Bundle, Disconnect (= Reconnect_after_disconnect), Forgotten_Vale, Reversal_of_Death,
Spirit_Form_(Underworld), Fissure_of_Woe, The_Underworld, Party, Target, Boss, Kill_Count,
Frozen_Soil, Soul_Reaping, Lively_Was_Naomei, Eternal_Aura, Fail, Nolani_Academy,
The_Great_Northern_Wall, Dzagonur_Bastion, Minister_Cho's_Estate, Thirsty_River, Junundu.

---

## Part 1: the inventory

### 1. Death (the event)

- **Pages**: Death, Effect, Adrenaline.
- **What it is**: "Death occurs whenever a creature's health drops to zero."
- **What starts it**: a creature's Health reaching zero, by "damage, degeneration, or sacrifice"
  (Survivor), or an instant-death effect (entry 34). Brawling replaces it with a knock-out (entry 40).
- **What it reads**: Health; the mode of play (whether Death Penalty applies, entry 7).
- **What it changes** (Death): "In some modes of gameplay, whenever a character dies, they incur a
  -15% Death Penalty which reduces their maximum health and energy." "Death also causes the loss of
  all energy and adrenaline, removes most effects and prevents energy regeneration." Adrenaline:
  "All adrenaline is lost on death". The corpse is left (entry 5). Bundles are dropped (entry 33).
  A minion master's minions become masterless (entry 32).
- **Who it belongs to**: the one creature that died.
- **How long / what ends it**: the dead state lasts until a resurrection (entries 10-16), a zone
  change (entry 23), a cinematic's end (entry 24), or a hero's line of dialogue (entry 29).
- **Interactions**: Death page lists skills keyed to it - "Skills that cause the death of an
  affected/target ally when it ends": Unyielding Aura (PvP), Vengeance, "By Ural's Hammer!";
  "Skills with effects that trigger from damage that would cause death": Divine Intervention,
  Judge's Intervention, Angelic Bond; "Skills with effects that trigger upon the death of..." a
  non-spirit creature: Edge of Extinction, Pestilence; an ally: Dwayna's Sorrow, Death Nova, Death
  Pact Signet; an allied minion: Feast for the Dead, Jagged Bones, Putrid Flesh; a spirit: Gaze of
  Fury, Reclaim Essence (your spirits), Spirit to Flesh (allied spirit), Feast of Souls (allied
  spirits), Rupture Soul (allied spirit); a foe: Blood Bond, Icy Veins, Malign Intervention, Putrid
  Bile, Reaper's Mark, Incendiary Bonds, Assassin's Promise, Asuran Scan; the summoned creature the
  skill itself created: Lacerate, Animate Shambling Horror, Destruction, Life, Restoration. "Hexes
  that are automatically removed when the caster dies": Insidious Parasite, Life Siphon, Life
  Transfer, Parasitic Bond, Spinal Shivers/Shivers of Dread, Mind Wrack, Expose Defenses, Siphon
  Speed, Siphon Strength. Soul Reaping: "you gain 1 Energy whenever a non-Spirit creature near you
  dies. You may only gain Energy in this way 3 times every 15 seconds", within "2508 gwinches".
  Fail page: some skills "do not fail when target foe dies during activation" (Breath of Fire,
  Celestial Storm, ...).
- **Exceptions / unsure**: the hex list is marked "Warning: This key section of the article is
  incomplete." "Not all kinds of death increment the counter and break the title" (entry 27).
- **Ledger**: E94 (death is bit `0x10` of the effects word `0x00F1`), E95 (the death batch order),
  E112 (death as `241 {0x12 -> 0x10}`, 156, 68 effects dropped, `38 UpdateFlags {4}`). These are
  wire facts the wiki does not state; no disagreement. E96 says the death "zeroes both regeneration
  rates while dead"; the wiki says only that death "prevents energy regeneration" - agrees for
  energy, the page does not say for health.

### 2. The dead state: what a dead body can and cannot do

- **Pages**: Death, Target, Party_window, Experience, Spirit.
- **What it is**: the rules that hold for a creature while it is dead.
- **What starts it**: death (entry 1).
- **What it reads**: whether the creature is dead; the skill's target type.
- **What it changes**:
  - Targeting: "A dead character is not a valid target for any skills except for resurrection skills
    and skills which specifically state that they target a corpse." Target lists the target kinds
    "Corpse", "Exploitable Corpse (mostly Necromancer skills)", "Dead party member (all Resurrection
    skills)".
  - Experience: "Dead characters do not gain their share of party experience." (Pets are the
    exception, entry 30.)
  - Energy: "loss of all energy" and no energy regeneration (entry 1).
  - Display: party window and target display "display an empty health bar for dead allies"; names
    of dead allies "are already displayed in gray". The damage monitor: "If the player dies, the
    damage monitor will be frozen until the player is resurrected."
  - View: entry 25 (spectating).
- **Who it belongs to**: the dead creature; for the view, the player.
- **How long / what ends it**: until resurrected or zoned.
- **Interactions**: Spirit: "Spirits created outside of the player's range ... will not attack until
  they are viewed - this can be done by entering radar range or by viewing from the point-of-view of
  a hero or henchman within its range (while the player's character is dead, clicking on a party
  member shows the game from their viewpoint)."
- **Exceptions / unsure**: whether a dead player can chat, move, use items or trade: the pages do not
  say (searched Death, Dead, Chat, Party_window; entry list at the end).
- **Ledger**: E22 records `IsDead` "via health epsilon 1/400" in the client model; the wiki does not
  state it. No disagreement.

### 3. Effects ending on death

- **Pages**: Death, Effect.
- **What it is**: which lasting effects a death removes, and which it keeps.
- **What starts it**: the bearer dies, or the caster dies.
- **What it reads**: the effect's kind and source.
- **What it changes**: Effect, "Causes for effects to end": "The affected creature dies." "The caster
  dies. This will only end maintained enchantments and some hexes that affect the caster (e.g. Life
  Transfer)." Death: "Upon death, all effects gained from skills or consumables are removed except
  for certain consumable effects: Green, Blue, and Red Rock Candy Rush. Consumable set effects (i.e.
  Armor of Salvation, Essence of Celerity, and Grail of Might). Lunar Fortune effects (i.e. Lucky
  Aura, Lunar Blessing, and Spiritual Possession)." Death Penalty and Morale Boost are kept (entries
  7, 9). Effect: "Some effects cause further actions when they end, e.g. Patient Spirit. Unless
  specified in the skill description, these usually trigger on all ends except renewal".
- **Who it belongs to**: the dead creature (bearer), and the dead caster's maintained enchantments
  on others.
- **How long / what ends it**: instantaneous at death.
- **Interactions**: Unyielding Aura ending by the caster's death resurrects another (entry 13);
  Eternal Aura "If ended by the caster's death, this skill also resurrects the caster." Disconnect:
  "While disconnected ... All maintained enchantments will remain in place."
- **Exceptions / unsure**: "removes most effects" (Death) - the exact list beyond the consumables
  above is not given.
- **Ledger**: E95 and E112 ("effects dropped", "the effect strips") - agree.

### 4. Adrenaline and energy lost on death

- **Pages**: Adrenaline, Death.
- **What it is**: the dead creature's adrenaline and energy go to zero.
- **What starts it**: death.
- **What it reads**: nothing.
- **What it changes**: "All adrenaline is lost on death"; "loss of all energy and adrenaline".
- **Who it belongs to**: the dead creature.
- **How long**: until resurrection sets new values (entry 10).
- **Interactions**: Resurrection notes: "Players that swap weapons frequently might have trouble
  managing energy after being resurrected by a skill that only restores a fraction of their energy,
  especially if they were wielding their high energy set when dying."
- **Exceptions**: Resurrection page says shrine resurrection returns "the energy they had when they
  died" (see entry 15 for the disagreement).
- **Ledger**: E96 (regeneration zero while dead) - agrees.

### 5. Corpse

- **Pages**: Corpse, Death, Boss, Pet.
- **What it is**: "Most fleshy creatures leave a corpse when they die."
- **What starts it**: a creature's death.
- **What it reads**: the creature's kind (fleshy or not, boss or not, player side or NPC).
- **What it changes**: places a corpse at the body. "Corpses do not cause body blocking."
- **Who it belongs to**: the copy of the map (a corpse is a thing in the world); the player's corpse
  is the player's body.
- **How long / what ends it**: "Corpses of non-boss NPCs generally vanish after a while. Non-fleshy
  non-boss creatures' corpses generally disappear within a few seconds, while fleshy non-boss NPCs'
  corpses last much longer (approximately 45 seconds), and player character, henchman, hero and boss
  corpses remain indefinitely, as do the corpses of NPCs who start dead, such as the dead troops in
  the Consulate Docks mission." Boss: "Boss corpses persist indefinitely, although for some, such as
  Ghost and Nightmare bosses, the corpses will be invisible."
- **Interactions**: Boss: "Once killed, the corpse of a boss becomes a valid target for Signet of
  Capture". Corpses "may be used to resurrect dead allies". Skills "that trigger when a corpse is
  within a certain area of effect": "I Will Avenge You!" (ally corpses only), "Retreat!" (ally
  corpses only), Signet of Sorrow, Lamentation, "Tango Down!". Recharge: Signet of Sorrow
  "Recharges instantly if target foe is near a corpse or has a dead pet." Pet: "Dead pets do not
  leave exploitable corpses and do not appear as grey dots on the compass."
- **Exceptions / unsure**: "approximately 45 seconds"; "generally". Minister_Cho's_Estate anomaly:
  "Although Minister Cho turns into the Diseased Minister at the end of the mission, he leaves behind
  a human corpse when he dies."
- **Ledger**: E95 mentions "the corpse's chain-icon zeros"; E114 the corpse's movement records. No
  lifetime in the ledger. No disagreement.

### 6. Corpse exploitation

- **Pages**: Corpse, Death.
- **What it is**: using up a fresh corpse with a skill.
- **What starts it**: a skill that "exploits" a corpse is used.
- **What it reads**: whether the corpse is fresh; the corpse's kind; for "exploit the nearest
  corpse", "the closest corpse to the caster within spell range".
- **What it changes**: "Each fresh corpse may only be exploited once. Corpses that have been
  exploited will appear darker." Skills that exploit corpses: Animate Bone Fiend, Animate Bone
  Horror, Animate Bone Minions, Animate Flesh Golem (elite), Animate Shambling Horror, Animate
  Vampiric Horror, Aura of the Lich, Consume Corpse, Necrotic Traversal, Putrid Explosion, Soul
  Feast, Well of Blood, Well of Darkness, Well of Power (elite), Well of Ruin, Well of Silence, Well
  of Suffering, Well of the Profane, Well of Weariness, Animate Candy Golem, Junundu Feast, Siege
  Devourer Feast.
- **Who it belongs to**: the corpse (the copy of the map).
- **How long**: until the creature is resurrected and dies again: "If a fleshy creature is
  resurrected from an exploited corpse, then dies again, that creature will leave another
  exploitable corpse."
- **Interactions**: "Having your corpse exploited does not mean that you cannot be resurrected."
  "Players killed by Unyielding Aura (PvP), and pets leave pre-exploited corpses." "Some creatures,
  including most animates, constructs, ghosts, spirits and elementals, leave corpses that can never
  be exploited." "Other spells that require a corpse in some range, like Nibble [verification
  requested] or Signet of Sorrow, still work with an exploited corpse."
- **Exceptions / unsure**: "Nibble [verification requested]".
- **Ledger**: none.

### 7. Death Penalty: acquisition

- **Pages**: Death_Penalty, Death, Touch_of_Dhuum, Sulfurous_Haze, Boulder, Vengeance,
  Death_Pact_Signet, Resign.
- **What it is**: "an effect that decreases a character's maximum health and energy by 1-60%."
  Effect text: "You have been weakened by death."
- **What starts it**: "Each time a character dies they suffer a 15% DP in post-Searing PvE and many
  PvP areas." Also: "The monster skill Touch of Dhuum inflicts 15% Death Penalty."
- **What it reads**: the area and mode (exceptions below); time since the last resurrection.
- **What it changes**: maximum Health and maximum Energy, "-15%" per death; "Consecutive deaths
  stack, up to a maximum of 60%." Touch of Dhuum: "Steal 100 Health from target touched foe. That
  foe receives 15% Death Penalty. If Touch of Dhuum steals health from a foe with 60% Death Penalty,
  that foe dies."
- **Who it belongs to**: one character (and heroes: Hero, "you can see the hero's Morale Boost or
  Death Penalty"). "Pets in PvP suffer DP, but not those in PvE." "Death Penalty does not affect PvE
  enemies, minions, spirits, or pets (with some exceptions)".
- **How long / what ends it**: entry 8.
- **Exceptions** ("Certain types of death never result in DP"): "Deaths in towns during Special
  events." "Non-damage based PvE deaths due to game mechanics, e.g. due to Sulfurous Haze, crushing
  machines (e.g. in Sorrow's Furnace), or being hit by Boulders." "Deaths in pre-Searing Ascalon."
  "Deaths due to the effects of Vengeance, Unyielding Aura (PvP), "By Ural's Hammer!", or Death Pact
  Signet." "Dying shortly after resurrection (5 seconds in PvP, 14 in PvE)." "Deaths in these PvP
  arenas or missions: The Crag, Alliance Battles, the Jade Quarry, and Fort Aspenwood." Resign: "there
  is no associated Death Penalty". Death: "There is a short grace period from Death Penalty after
  resurrection, dying quickly after being revived will grant no penalty. This period lasts 14 seconds
  in PvE and 5 seconds in PvP."
- **Interactions**: Morale Boost counters it (entry 9). Hard mode wipes at 60% (entry 18).
  Resurrection notes: "Resurrection skills that return the target to 50% health (or less) will fail
  if the target's modified health is 1 point. For example, a 55 Monk with 60% Death Penalty cannot
  reliably be brought back to life by Light of Dwayna."
- **Exceptions / unsure**: "with some exceptions" for pets/minions, not listed.
- **Ledger**: R44 (pre-Searing never causes DP) agrees. E12 agrees. E96/E97 ("15 percent of base")
  - the wiki says "-15%" of maximum Health and Energy and does not say of base; E98 says morale
  scales base only, which the Morale page states for the boost (entry 9) and the DP page does not
  state for the penalty. Not a disagreement, an addition. E99 (-15 to -60, held at -60) agrees.
  E100 agrees (14 s / 5 s grace, pre-Searing, 60 cap).

### 8. Death Penalty: reduction and reset

- **Pages**: Death_Penalty, Experience, Morale, Zoning, Resign, Reversal_of_Death.
- **What it is**: how DP goes away.
- **What starts it**: entering an outpost; a resign; the end of a PvP match; gaining experience;
  PvP kills; morale boosts; consumables; skills.
- **What it reads**: the experience gained; the boost amount.
- **What it changes**: "Death Penalty is reset when the party enters an outpost. when the party
  resigns, even if the resign doesn't move the party to an outpost. between PvP matches." "In PvP,
  killing an enemy player removes 2% DP for each living teammate." "In PvE, gaining 75 experience
  will remove 1% DP: killing enemies (bosses give double XP plus a 2% morale boost), completing a
  vanquish or quest all count." Experience: "Should you have accrued any, you will lose 1% of your
  Death Penalty for every 75 XP gained." Consumables removing DP from the user: "15%: Refined Jelly,
  Shining Blade Rations, Wintergreen Candy Cane"; "All DP: Peppermint Candy Cane". For the party:
  "5-15%: Four-Leaf Clover (amount is random and applies to the entire party)"; "15%: Oath of
  Purity"; "All DP, adds 10% Morale Boost: Powerstone of Courage". Skills: "Asuran Scan can remove 5%
  Death Penalty from the caster if its target dies while hexed with the skill." "During The Nightman
  Cometh, players in Spirit Form can use Reversal of Death to remove 5% Death Penalty from another
  party member."
- **Who it belongs to**: one character; the consumables above marked "entire party" reach the party.
- **How long**: Zoning: "Morale Boosts and Death Penalty are retained (when entering a new combat
  area)." Resign in an Eye of the North mission started from an explorable: the party is placed
  "back in the explorable area ... and remove all Death Penalty."
- **Interactions**: "Gaining experience and certain consumables will remove Death Penalty, but will
  not provide or increase your Morale Boost."
- **Exceptions / unsure**: Reversal_of_Death: "Anomaly. Contrary of what the description says, this
  skill actually gives a 5% morale boost."
- **Ledger**: E12 agrees (outpost, resign, between PvP matches, 75 XP, 2% per kill per living
  teammate). E100 agrees. E113 ("The penalty clears on an outpost load") agrees.

### 9. Morale Boost

- **Pages**: Morale, Death_Penalty, Boss, Energy_regeneration (via Morale), Recharge.
- **What it is**: "an effect that increases your base Energy and Health by one to ten percent. It is
  not applied to energy or health from equipped armor or weapon sets, but is applied to the bonus
  energy from Energy storage." Effect text: "Your Health and Energy are boosted by high morale."
- **What starts it** (PvE, "grants a Morale Boost to all party members unless otherwise noted"):
  skill-recharging boosts: "2%, whenever any boss dies." "2%, receiving the Favor of the Gods
  (character that paid) or "To courage" blessing from an avatar of a god." "2-5%, certain events
  during missions (e.g. slaying a Stone Summit Engineer)." "10%, Seal of the Dragon Empire (user
  only)." "Removes all Death Penalty; adds 10% boost: Powerstone of Courage." Non-recharging: "5%:
  Rainbow Candy Cane, Honeycomb." "10%: Pumpkin Cookie (user only), Elixir of Valor." "7% in normal
  mode or 5% in hard mode for every 25 kills while under the effects of Dwarven Raider. Heroes and
  henchmen gain 7% after every 25 kills, regardless of difficulty mode." PvP: GvG "Holding the Tower
  Flag Stand in GvG for 2 minutes gives a 10% Morale Boost. The Morale Boost also grants the team's
  Guild Lord an additional +300 maximum Health for the rest of the match." Heroes' Ascent: "Morale
  Boost based on time spent killing all foes in The Elite Zaishen Battle arena"; "killing the enemy
  Ghostly Hero will give a Morale Boost."
- **What it reads**: the current Death Penalty: "Morale boosts will counter the amount of Death
  Penalty. If the boost amount is greater than the penalty, the difference is added as a Morale
  Boost."
- **What it changes**: base max Health and Energy, "+10%" cap. Recharge: "Morale Boost usually
  trigger an instant recharge." "Although not stated explicitly in their descriptions, both a
  Powerstone of Courage and a Seal of the Dragon Empire recharge all skills when used due to their
  Morale Boosts." "Resurrection Signet, Sunspear Rebirth Signet, and Celestial skills require a
  Morale Boost to recharge."
- **Who it belongs to**: each character of the party (or the user only, where marked).
- **How long / what ends it**: "Both Morale Boosts and Death Penalties remain until the party enters
  an outpost." Kept on zoning into a combat area (Zoning).
- **Interactions**: "Energy Storage passive does count towards Morale's total effect". "While in a
  form, disguise or under an effect which change the max health, max energy and skillbar, like Siege
  Devourer, Desert Wurm or Yuletide, the Morale Boost does not increase the health and energy, only
  the skills will be recharged." "Morale Boosts do not affect minions, spirits, or pets (with some
  exceptions)". Energy_regeneration footnote: "The 10% bonus from a Morale Boost is 10% of (20 + 60)
  based on the base energy and the energy granted by Energy Storage ranks; all other sources do not
  get increased by 10%."
- **Exceptions / unsure**: "with some exceptions" (not listed). Morale page: "There are several ways
  to boost morale, but only one way to suffer Death Penalty, with the exception of Touch of Dhuum."
- **Ledger**: E98 (base-only scaling) agrees. E100 (cap +10, morale 40 to 110) agrees. E109 says a
  boss's death "is a +2 morale boost to every party member and the only thing that recharges
  Resurrection Signet short of a zone" - **disagrees** with the Morale page, which lists other
  skill-recharging boosts (Favor of the Gods / "To courage" blessing 2%, mission events 2-5%, Seal of
  the Dragon Empire 10%, Powerstone of Courage); the +2 at a boss death agrees. E110, E111 are wire
  facts; E111's "102 for all four at a boss kill" agrees with "+2%".

### 10. Resurrection (general rules)

- **Pages**: Resurrection, Death, Target, Experience, Unyielding_Aura, Rebirth.
- **What it is**: "any mechanism that brings a being back into life after it dies."
- **What starts it**: a resurrection skill, a shrine (entry 14), an item (entries 33, 37), a zone
  change (entry 23), a cinematic (entry 24), "Event-driven resurrection: During Halloween and
  Wintersday finales. After a cinematic." "Success-driven resurrection: In PvP, the dead members of
  victorious teams are brought back to life. In PvE, after completing certain missions or quest
  objectives." "In certain PvP arenas, base resurrection."
- **What it reads**: the target is a dead party member (Target: "Dead party member (all Resurrection
  skills)"); range; suppressing effects (entry 35).
- **What it changes**: the creature is alive with the Health and Energy the source states (table in
  entry 11). "Hard resurrection (AKA hard res) refers to reusable skills. Soft resurrection (AKA soft
  res) refers to the two resurrection skills that cannot be reused until recharged by a morale boost
  or by zoning."
- **Who it belongs to**: the resurrected creature; the caster pays the skill's cost.
- **How long**: permanent until the next death.
- **Interactions**: "In PvE, resurrected foes will not yield experience, loot, and will not count
  towards bounties." Experience: "You do not gain experience for killing ... PvE foes that have been
  resurrected (such as Roaring Ethers)." DP grace period after a resurrection (entry 7). Unyielding
  Aura: "The resurrected party member cannot activate skills with a cast time for 1 second, although
  they can still move and use skills with no cast time." Rebirth: "Disables target's skills (10...4...3
  seconds)". Resurrection notes on 1-HP failure (entry 7).
- **Exceptions / unsure**: "Bug. Resurrection skills can fail under a very narrow set of
  circumstances in which all of the following conditions are met: The party has recently zoned into
  a new area. Some of the players have not yet appeared due to lag. Those present resign before the
  absent players appear. Those players attempt to resurrect the team members who had resigned."
  "Bug. The teleportation effect of a hero maintaining Unyielding Aura will work after the party dies
  due to resignation."
- **Ledger**: E103, E104, E108 (the rise on the wire; the one-tick defer; ally rise flags 9). The
  wiki does not describe the wire; no disagreement. Rules-ledger gap (line 659): "resurrection skills
  outside the signet" - entry 11 is the wiki's list.

### 11. Resurrection skills: the page's tables (general rules only, every row kept)

- **Pages**: Resurrection (= Resurrection_skill).
- **What it is**: the list of every resurrection source and the state each raises to.
- **What starts it**: the skill's use or its end.
- **What it reads / changes**, "Skills that resurrect party members" (description as on the page):
  - "By Ural's Hammer!": "Shout. (30 seconds.) Resurrect all dead party members in earshot with full
    Health and Energy. Affected party members deal 25...33% more damage. Affected party members die
    when it ends, but do not receive a death penalty."
  - "We Shall Return!": "All party members in earshot are resurrected (25...45...50% Health and
    5...17...20% Energy)."
  - Death Pact Signet / (PvP): "Resurrects target party member with your current Health and
    15...83...100% maximum Energy. For 120 seconds, you die the next time this party member dies."
  - Eternal Aura: "You have +100 max Health. End effect: all party members in the area are
    resurrected with 40...50% Health and 20...30% Energy."
  - Flesh of My Flesh / (PvP): "Resurrect target party member (half your current Health and
    5...17...20% Energy). Lose half your Health."
  - Junundu Wail: "Resurrect all dead junundu in earshot. If there are no enemies in earshot, gain 500
    Health for each junundu in range."
  - Light of Dwayna: "Resurrects all dead party members in the area. (25% Health, zero Energy)."
  - Lively Was Naomei: "Item Spell. (45 seconds.) Drop effect: resurrects party members in the area
    (15...63...75% Health and zero Energy)."
  - Rebirth: "Resurrects target party member (25% Health, 0 Energy). Teleports target to you.
    Disables target's skills (10...4...3 seconds). You lose all Energy."
  - Renew Life: "Resurrects target party member (50% Health and 5...17...20% Energy). Heals allies
    within earshot for 55...115...130."
  - Restoration / (PvP): "Creates a level 1...11...14 spirit (30 second lifespan). End effect:
    resurrects party members in the area with 5...41...50% Health and zero Energy." (PvP spirit level
    1...8...10.)
  - Restore Life: "Resurrects target party member (20...56...65% Health, 42...80...90% Energy)."
  - Resurrect: "Resurrects target party member (25% Health, 0 Energy)."
  - Resurrection Chant: "Resurrects target party member at your current Health and with 5...29...35%
    Energy."
  - Resurrection Signet: "Resurrects target party member (100% Health, 25% Energy). This signet only
    recharges when you gain a morale boost."
  - Seed of Resurrection: "Resurrect all allies within range."
  - Signet of Return / (PvP): "Resurrects target party member (5...13...15% Health and 1...3...4%
    Energy for each party member in earshot)."
  - Sunspear Rebirth Signet: "Resurrect target dead ally [sic] at your location (full Health and 10%
    Energy for each Sunspear Rank attained). This signet only recharges when you gain a morale boost."
  - Unyielding Aura: "Your Monk spells heal for +15...51...60%. End effect: a random other party
    member is resurrected with full Health and Energy and teleported to your location."
  - Unyielding Aura (PvP): "Resurrects target party member (full Health, full Energy). End effect:
    this ally dies and leaves an exploited corpse. Does not incur a death penalty. 50% failure chance
    unless Divine Favor 5 or more."
  - Vengeance: "(30 seconds.) Resurrects target party member (full Health, full Energy). This ally
    deals 25% more damage and does not incur death penalty. End effect: this ally dies."
  - "Skills that resurrect pets": Comfort Animal "Your pet gains 20...87...104 Health. Resurrects your
    pet (10...48...58% Health.)"; Comfort Animal (PvP) the same; Heal as One "Initial effect: heals
    you and your pet for 20...87...104; resurrects your pet (50% Health) if dead."; Heal as One (PvP)
    "If your pet is dead, it is resurrected with 50% Health. No effect if neither you nor your pet are
    below 75% Health."; Revive Animal "Resurrects all nearby allied pets (10...77...94% Health)."
  - "Monster-only resurrection skills": Animate Undead "All Palawa Joko's minions are resurrected
    with 100% Health and 50% Energy."; False Death "Insects have a 25% chance of resurrecting when
    killed. Insects are resurrected with 25% Health and Energy."; Restore Life (monster) "Target party
    member is returned to life with 26...45% Health and 42...80% Energy."; Resurrect (Gargoyle)
    "Resurrect target (25% Health and zero Energy.)"; Resurrect (monster) "Resurrect target (25%
    Health and zero Energy.) [sic]"; Unyielding Anguish "Caster resurrects the nearest Anguished
    Soul."
  - "Skills that improve the effect of resurrection skills": "We Shall Return!" (PvP) "(10 seconds.)
    Whenever party members in earshot use a resurrection skill, their fallen allies return with
    10...62...75% more Health and 5...41...50% more Energy."
  - "Skills that suppress resurrection" and "worsen": entry 35. "Skills related to Resurrection
    shrine": entries 14, 16.
- **Who it belongs to**: the target party member (pets: the owner's pet).
- **Interactions**: Death_Pact_Signet: "Death from this skill will not cause the user to incur Death
  Penalty nor impede their Survivor title track progress." "PvE foes that die from this skill do not
  yield Experience or Loot". Vengeance: "Dying while enchanted by this skill does not count as a
  death; teams on Kill Count and Alliance Battle maps will not be awarded points". Unyielding Aura:
  "The resurrected party member must be within casting range." "If maintaining this skill when you
  die, another dead party member will resurrect at your corpse. However, if the resurrected party
  member is a hero or henchman with no resurrection skills, your death counts toward the party wipe."
  "If a party resigns while one or more of them are maintaining this skill, the enchantments will end
  and resurrect players even after they have resigned." "This skill, Eternal Aura, "By Ural's
  Hammer!", and "We Shall Return!" are the fastest resurrection skills." Eternal Aura: "Unlike Lively
  Was Naomei, Eternal Aura revives instantly and is the only skill that can prevent a wipe." Lively
  Was Naomei: "There is a 3 second delay between dropping the ashes and resurrection." "If you are
  holding this when you die, you drop it and are resurrected." "Your team will wipe in PvE and still
  lose an annihilation round even if your last remaining party member is holding the ashes after
  being killed."
- **Exceptions / unsure**: "Anomaly. The tiny delay between the target being teleported to the
  casters location and being resurrected is long enough for an AI to possibly use "We Shall
  Return!"". "Bug. If you are moving when it ends, the resurrected party member will be teleported to
  where you started running or where you last changed direction".
- **Ledger**: E108 records "f is 1.0 on 34 and 0.5892 on 2" for ally rises - not comparable to a
  named skill; no disagreement.

### 12. Resurrection Signet (soft resurrection)

- **Pages**: Resurrection_Signet, Morale, Recharge, Skill.
- **What it is**: "Signet. Resurrect target party member. That party member is returned to life with
  100% Health and 25% Energy. This signet only recharges when you gain a morale boost." Cast 3 s
  ("3", "morale boost" in the box).
- **What starts it**: use on a dead party member.
- **What it reads**: whether it is recharged.
- **What it changes**: target to 100% Health, 25% Energy; the signet stays unrecharged until a morale
  boost or a zone change.
- **Who it belongs to**: the caster's skill bar.
- **How long / what ends it**: recharged by a skill-recharging morale boost (entry 9) or zoning:
  "Anomaly. This skill, along with all other skills, recharges when zoning, despite the description
  text stating it requires a morale boost."
- **Interactions**: "As with any other skill, a morale boost will not recharge the signet if it is
  hidden while you are under the effect of a form with form-specific skill bar, e.g. if you kill a
  boss while under the effects of Ursan Blessing." Skill: "Resurrection Signet is the only common
  (non-profession) skill available for PvP characters." Party_wipe: the wipe timer "can be stopped
  and wipe cancelled if the surviving party members become able to resurrect others. For example, if
  they manage to kill a boss and recharge their Resurrection Signets." Minister_Cho's_Estate (Yijo
  Tahn): "This will even allow us to recharge our Resurrection Signets!"
- **Exceptions**: "Anomaly. When used on an invalid target, this skill incorrectly gives the "Invalid
  spell target." message rather than the generic "Invalid target." message."
- **Ledger**: E107 agrees (single use; recharges on morale boost or zone change). E109 disagrees on
  "only" (entry 9).

### 13. Hard and soft resurrection by heroes and henchmen (AI)

- **Pages**: Hero_AI, Henchman, Unyielding_Aura.
- **What it is**: how AI party members resurrect.
- **What starts it**: a party member dies.
- **What it reads**: dead allies; whether they carry resurrection skills.
- **What it changes**: "All heroes with resurrection skills will attempt to resurrect fallen party
  members; the fastest one will succeed (unless interrupted), which means the others will have wasted
  energy and time." "NPCs will first use resurrection skills on dead allies that also posses
  resurrection skills." "Multiple NPCs will attempt to resurrect the same ally." "Heroes dismiss
  Unyielding Aura the instant a party member dies in range to resurrect them." Henchman: "They'll
  also heal your party and resurrect fallen party members if possible."
- **Who it belongs to**: the hero or henchman.
- **Interactions**: "Healers often attempt to resurrect in mid-combat." "They will not prioritize the
  interruption of resurrection skills." Light of Dwayna: "Heroes don't use this spell very well." A
  hero or henchman with a usable resurrection skill keeps the party from wiping (entry 16).
- **Ledger**: none.

### 14. Resurrection Shrine

- **Pages**: Resurrection_Shrine, Resurrection, Explorable_area, Party_wipe, Mission, Quest,
  Elite_Mission, Resurrect_Party.
- **What it is**: "a small glowing altar at which dead player parties resurrect, under the correct
  conditions."
- **What starts it** (activation): "Shrines are not active by default, but most explorable areas
  include a shrine close enough to each entrance portal that it is activated as soon as the party
  enters the area. Further shrines can be activated by approaching them, a white ball of light will
  appear as they activate. Most will activate near aggro range."
- **What it reads**: which shrines are active; the party's distance; allegiance control in Factions;
  in some cases payment or persuasion.
- **What it changes**: on a wipe, "the nearest activated shrine will receive the wiped party for
  resurrection" (entry 16). Party_wipe: "the entire group will respawn at the last activated friendly
  Resurrection Shrine"; and notes "the party is resurrected at the last visited shrine or at the
  shrine near the entry point to the area." Explorable_area: "Unlike missions, you are automatically
  resurrected upon death at the nearest active Resurrection Shrine." "When resurrected, all shrines
  provide you with Untouchable." (entry 15).
- **Who it belongs to**: the copy of the map (which shrines are active is per party copy).
- **How long**: the active state lasts for the copy; the page does not say it is ever lost.
- **Campaign differences** (every row): "Prophecies: Some also contain a statue to a god, allowing
  players to receive blessings. Most of these activate when within party range." "Factions: Most also
  contain statues. In faction-controlled explorable areas, Kurzick and Luxon Priests will dispense
  bounty-like blessings. Most of these activate when within spirit range." "Nightfall: All contain
  statues (except the ones in the Realm of Torment), as well as a NPC who will give a bounty. Most of
  these activate when within earshot." "Eye of the North: No statues, with a Norn, Ebon Vanguard, or
  Asuran NPC, depending on the region, who will give a bounty-like blessing. Most of these activate
  when within earshot." "Guild versus Guild: Resurrects all team members that aren't at maximum Death
  Penalty every 2 minutes by the match clock." "Heroes' Ascent: Resurrects players on Relic Run maps
  and in the Hall of Heroes at specific intervals." "Arenas: Shrines are available on some maps, some
  require surviving priests to function." "Alliance battles: Resurrects players twenty seconds after
  death. Shrines not guarded by a Base Defender must be captured."
- **Interactions**: "Shrines are generally inactive during missions. Most mission areas that do not
  double as explorable areas (e.g., missions in Prophecies) do not have shrines at all." Resurrection:
  "Resurrection shrines are found in nearly all explorable areas and missions, with the exception of
  certain PvP arenas and Elite Missions." Quest: some quests "take place in their own zone which lacks
  resurrection shrines." "In some cases you must persuade or pay the keepers of shrine to activate it.
  If you don't, and you don't find a free shrine before a party wipe, you will be sent back to the
  last town or outpost you visited. This is generally a faction allegiance issue in Factions." "A few
  shrines exist that have been completely destroyed, and therefore can never be used." Beacon of
  Droknar: "an object-like NPC that appears as a free-floating ball of "active shrine resurrection
  light", provides both resurrection and Deldrimor blessing services." Statues indicate Favor of the
  Gods. Resurrect_Party (environment effect): "The Priest periodically resurrects your entire party to
  the Resurrection Shrine." - "May be the effect used in Priest Annihilation battles."
- **Exceptions / unsure**: the pages disagree on which shrine: "nearest activated" (Resurrection_
  Shrine, Explorable_area, Death "nearest resurrection shrine") against "last activated friendly"
  (Party_wipe) and "last visited shrine or ... the shrine near the entry point" (Party_wipe notes).
  Resurrection says shrines are "found in nearly all explorable areas and missions", while Mission,
  Death and Resurrection_Shrine say missions have none. "Bug. Some shrines do not show the animation
  no matter the distance". "Each resurrection shrine has a different distance your party can be from
  it to show the "lighting" animation."
- **Ledger**: E105 (wipe is a placement at the shrine) agrees. The rules-ledger gap "which shrine a
  normal death is raised at" (line 659): the wiki itself is not consistent (above).

### 15. Untouchable (shrine resurrection protection)

- **Pages**: Untouchable, Death, Resurrection.
- **What it is**: "Skill. You are invulnerable for 5 seconds after being resurrected by the
  Resurrection Shrine."
- **What starts it**: resurrection by a shrine.
- **What it reads**: nothing.
- **What it changes**: "While under this effect, conditions inflicted and hex spells cast on you will
  not be applied on you, and you cannot lose health." Death: "Being resurrected at a Resurrection
  Shrine leaves a character untouchable for 5 seconds."
- **Who it belongs to**: each resurrected character.
- **How long**: 5 seconds.
- **Exceptions**: "This does not show up in the effects monitor." "This is an invisible, passive
  effect".
- **Ledger**: not in the ledger.

### 16. Party wipe in an explorable area, and the resurrection countdown

- **Pages**: Death, Party_wipe, Resurrection, Pet, Unyielding_Aura, Lively_Was_Naomei, Eternal_Aura.
- **What it is**: Party_wipe: "A wipe occurs once all players are dead and no surviving heroes or
  henchmen have usable resurrection skills (excluding Lively Was Naomei and Restoration)."
- **What starts it**: Death: "If all player-controlled characters are killed in an explorable area
  and there are no henchmen nor heroes traveling with the party who are capable of resurrection, then
  a timer until resurrection will begin." Also the death of a mission-critical NPC (entry 20).
- **What it reads**: every player dead; whether a living hero or henchman has a usable resurrection
  skill; whether the party is "eligible for resurrection by a Resurrection Shrine".
- **What it changes**: "a countdown will appear in the status/score area of the screen." "Once the
  timer reaches zero the entire party (both living and dead characters) will vanish and reappear at
  the nearest resurrection shrine. Henchmen and heroes who were still alive will retain their current
  health and energy levels, but resurrected characters will come back to life with full health and
  energy." Resurrection: "In PvE, 10 seconds after a party wipe, all members are teleported to the
  shrine and (if dead) brought back to life at full health, but with the energy they had when they
  died." Party_wipe: "the resurrection timer (which counts down from 10 seconds)". Pet: dead pets
  "after a wipe, they also resurrect with the owner at resurrection shrines." Untouchable for 5 s
  (entry 15).
- **Who it belongs to**: the party.
- **How long / what ends it**: "the resurrection timer ... can be stopped and wipe cancelled if the
  surviving party members become able to resurrect others." "There is no limit to the number of
  times this can happen, except in Hard Mode."
- **Interactions**: Unyielding Aura's death-resurrection of a hero or henchman with no resurrection
  skills "counts toward the party wipe". Eternal Aura "is the only skill that can prevent a wipe".
  Lively Was Naomei: the team "will wipe in PvE ... even if your last remaining party member is
  holding the ashes". Party_wipe: "Sometimes, especially in the Northlands, it may be worthwhile to
  wipe in order to get resurrected near the entrance to the zone, allowing to rezone easily."
- **Exceptions / unsure**: the energy on shrine resurrection - Death says "full health and energy",
  Resurrection says "full health, but with the energy they had when they died". The pages disagree.
- **Ledger**: E105 ("both stand at full health with the maxima kept", delays 10.0, 12.2, 12.8, 10.6 s)
  and E106 (`0x0180 INSTANCE_COUNTDOWN` kind 5, 10000 ms) agree with "10 seconds". E102 shows "the
  energy gain `0x00A2 [52, 27, 1.0]`", which agrees with the Death page's full energy and disagrees
  with the Resurrection page's "energy they had when they died". E105 says the hero's body "is
  deleted and re-created" and stands at full health; the Death page says heroes still alive keep
  their current health and energy - the ledger row does not say whether that hero was alive, so the
  two are not compared.

### 17. Wipe with no usable shrine: return to the last outpost

- **Pages**: Party_wipe, Resurrection_Shrine, Death_Penalty, Hard_mode, The_Underworld, Fissure_of_Woe,
  Elite_Mission.
- **What it is**: the wipe that sends the party out of the area instead of to a shrine.
- **What starts it**: a wipe (entry 16) where "there are no shrines (such as in the Underworld) or if
  the only shrine is controlled by a hostile Faction (in Guild Wars Factions)", or in Hard mode at 60%
  for every member (entry 18), or a shrine whose keeper was not persuaded or paid.
- **What it reads**: active friendly shrines; DP of every member in Hard mode.
- **What it changes**: "the team will instead be brought back to the last town or outpost visited."
  The_Underworld: "If your party wipes, you will be kicked out of the area. This will also happen if
  certain allies die." Elite_Mission: "there are no Resurrection Shrines and you will be returned to
  the last visited outpost or lobby should the party wipe." Fissure_of_Woe: "If all members of your
  party die; there are no resurrection shrines, so a wipe results in mission failure." "In Hard mode,
  if everyone in the party has a Death Penalty of 60%."
- **Who it belongs to**: the party; the copy of the map ends for it.
- **How long**: once.
- **Interactions**: entering an outpost resets DP and morale (entries 8, 9).
- **Exceptions**: the page does not say whether the return is automatic or by the leader's button
  here (Party_window: "When a party wipes or resigns, party leaders can return the party to the
  outpost from whence they came"; Nolani_Academy bug: "if you wipe, you will not receive an option to
  return to the outpost").
- **Ledger**: R32 ("An instance lives only while a party is inside it") agrees. E106 (client leaves
  the instance itself 9.8 s after the last death when told nothing) - not on the wiki.

### 18. Hard mode and death

- **Pages**: Hard_mode, Death, Death_Penalty, Party_wipe, Brawling, Experience, Morale.
- **What it is**: the Hard-mode rule for wipes.
- **What starts it**: a wipe in Hard mode.
- **What it reads**: every member's Death Penalty.
- **What it changes**: "Resurrection Shrines will not work if every party member has 60% Death
  Penalty; a wipe will return your party to the last town or outpost." Death: "In Hard Mode, the
  entire party will be returned to the outpost if every member reaches the maximum of -60% Death
  Penalty." Morale: Dwarven Raider gives "5% in hard mode". Brawling: "In Hard Mode, Maximum Health
  is 600, and health gain per enemy defeated is 300."
- **Who it belongs to**: the party.
- **Exceptions**: the page does not say whether heroes and henchmen count as "every party member".
- **Ledger**: none.

### 19. Mission defeat (party wipe in a mission)

- **Pages**: Death, Mission, Party_wipe, Elite_Mission, Survivor.
- **What it is**: the mission is failed when the party wipes.
- **What starts it**: "If all player-controlled characters are killed during a mission, and there are
  no henchmen nor heroes traveling with the party who are capable of resurrection, then the mission
  is failed."
- **What it reads**: as entry 16.
- **What it changes**: "There are no resurrection shrines in mission areas; the only option available
  to a defeated party is to return to the outpost and try again." Party_wipe: "A party wipe will cause
  the mission to fail and end, and players will be brought back to the mission outpost." Mission
  (Tablet of Wisdom): "Should your entire party die while in a mission, you will fail that mission
  and be returned to the mission's outpost or town."
- **Who it belongs to**: the party; the mission copy.
- **How long**: ends the copy for the party.
- **Interactions**: "if player-controlled characters remain alive, even if they are unable to
  resurrect the fallen party members, they can try to complete the mission. If they succeed, then
  everyone in the party (both living and dead characters) is considered to have completed the
  mission." Survivor: "Deaths due to mission failure (i.e. due to loss of mission-critical NPCs or
  locations)" do not reset the title.
- **Ledger**: E15 agrees.

### 20. Defeat by the death of a mission-critical ally

- **Pages**: Party_wipe, Allies, Nolani_Academy, Dzagonur_Bastion, Minister_Cho's_Estate,
  Thirsty_River, The_Underworld, Hero_AI.
- **What it is**: an NPC that must survive; its death ends the attempt.
- **What starts it**: the death of that NPC.
- **What it reads**: whether the named NPC is alive.
- **What it changes**: Party_wipe: "In missions and some quests, allowing an important NPC, such as
  those that appear in the "Allies" section of the Party window, to die will cause a party wipe."
  Examples: Nolani_Academy "Remember the Prince's death will cause mission failure." Dzagonur_Bastion
  "If Prince Ahmtur dies, the mission fails." Minister_Cho's_Estate objectives "Master Togo must
  survive to reach the Minister's Estate. Yijo Tahn must survive to reach the Minister's Estate."
  Thirsty_River "Remember that if the Ghostly Hero dies, the mission is over." The_Underworld: quests
  "require defending certain NPCs, whose death will result in an instant wipe."
- **Who it belongs to**: the copy of the map (the objective).
- **How long**: ends the copy for the party (mission) or wipes it (quest).
- **Interactions**: Hero_AI: heroes "will not protect goal-critical non-party NPCs (e.g. Prince Rurik
  or Master Togo)." Party: NPCs "that appear in the Allies section are not considered party members by
  consumables (such as Armor of Salvation and Scroll of Resurrection)". The_Underworld anomaly: "Allies
  created by summoning stones are not teleported with the party when talking to a Reaper. This can
  cause wipes on certain quests."
- **Exceptions**: Nolani_Academy anomaly: an opened gate lets Charr "rush Prince Rurik, risking his
  death (and mission failure)". Thirsty_River's bonus fails if King Khimaar dies or "if you take more
  than ten minutes to clear the area, the king will leave".
- **Ledger**: none on mission-critical NPCs.

### 21. Defeat by a mission timer, and timed foe resurrection

- **Pages**: The_Great_Northern_Wall, Thirsty_River, Zoning.
- **What it is**: a mission clock that ends in the party's death or a foe group's return.
- **What starts it**: the clock reaching its mark.
- **What it reads**: the mission clock; whether a named foe (the priest) is alive.
- **What it changes**: The_Great_Northern_Wall: "the mission timer will still tick down and eventually
  kill the party, thus having failed the mission." Thirsty_River: "A timer starts and at every two
  minutes mark, if the priest of a group is still alive, all defeated foes are resurrected"; "Between
  sections, the timer stops and will reset when the next gate is opened". Ghostly Hero: "Your
  opponents will be resurrected every two minutes unless you destroy the priest who tends their
  shrine."
- **Who it belongs to**: the copy of the map.
- **How long**: for the mission.
- **Interactions**: resurrected foes yield no experience or loot (entry 10).
- **Exceptions**: the Northern Wall page does not give the timer's length.
- **Ledger**: E62-E70 are named in the gap list as "clock" messages; not compared here.

### 22. Resign

- **Pages**: Resign, Special_command, Map_travel, Party, Death_Penalty, Survivor, Unyielding_Aura,
  Resurrection.
- **What it is**: "a player-controlled mechanism that allows the party to leave a mission or
  explorable area as a group and without additional penalty."
- **What starts it**: "All player members of the party must use the special command, /resign or
  /giveup before the party leader receives the prompt to return the group to the last visited
  outpost/town."
- **What it reads**: every player member has resigned; in PvP, match time.
- **What it changes**: "In PvE, party members (including heroes) will appear to die. However, there is
  no associated Death Penalty and resignation never affects progress towards the Survivor title."
  Special_command: "If all members of a party use this command in PvE, their party dies and the party
  leader receives the Return to Outpost button on their screen. Doing this will not increase the
  death count displayed by /deaths." DP is reset "when the party resigns, even if the resign doesn't
  move the party to an outpost." "While in an Eye of the North mission which starts from an
  explorable area, resigning will place the party back in the explorable area (near the NPC that sent
  the party into the mission) instead of an outpost/town and remove all Death Penalty." PvP: "the
  /resign and /giveup commands will not work for the first five minutes of a match" ("You cannot
  resign from this PvP match until enough time has elapsed."). "Leaving via resigning from Alliance
  Battles or Rollerbeetle Racing automatically results in dishonor points." Alliance Battles, Fort
  Aspenwood, Jade Quarry: "the resigning party is still awarded an amount of Imperial faction based
  on their score at the time of resignation."
- **Who it belongs to**: each player votes; the party resigns; the leader returns it.
- **How long**: once.
- **Interactions**: Party: "will not be considered a death for the members killed this way; however,
  in some cases it might." Resign notes: after rezoning through a portal once, "your party will spawn
  next to that portal in the outpost/town every time the party resigns until the party map travels."
  Unyielding Aura and resign (entry 11). Resurrection bug (entry 10).
- **Exceptions**: "Bug. Resigning doesn't work during the 1-minute "time to start" countdown of
  challenge missions, and trying to resign during that countdown also stops the command from working
  after the countdown ends, until you rezone." Party's "in some cases it might" is unsure.
- **Ledger**: E12 ("on resign") agrees.

### 23. Zoning and rezoning bring the dead back

- **Pages**: Zoning, Death, Pet, Resurrection_Signet, Bundle, Minion.
- **What it is**: entering a new zone, or leaving and re-entering.
- **What starts it**: a portal, map travel, an NPC's dialogue, a timer, or a resign.
- **What it reads**: nothing about death.
- **What it changes**: "Health and energy are fully restored. Any dead party member or pets are
  resurrected. All bundles are removed. Any minions are destroyed. Both zones are recreated (which
  re-populates foes, redistributes bosses and chests, and resets any unfinished quests). All effects
  (hexes, conditions, etc.) are removed from all characters, with two exceptions: Morale Boosts and
  Death Penalty are retained (when entering a new combat area). A character in a Siege Devourer will
  remain with it". Death: "Upon leaving an explorable area and entering a mission area or another
  explorable area via a portal or NPC ... any dead party members and animal companions will be alive
  again when the party appears in the new area." All skills recharge (entry 12).
- **Who it belongs to**: the party.
- **Interactions**: Zoning: "Just zone, all the dead players will come back to life."
- **Ledger**: R70 ("of members far away or dead: "everyone goes"") and R9/R68 agree. R31/R32/R73
  ("a new instance wipes their state"; "new copy every time") agree with "Both zones are recreated".

### 24. Cinematic: the dead appear, and are raised with 1 Health

- **Pages**: Cinematic, Resurrection, Survivor.
- **What it is**: resurrection after a cutscene.
- **What starts it**: a cinematic during a mission or quest.
- **What it changes**: "During a cinematic, all party members will appear in the cinematic, even the
  ones that were dead prior to the start of the cinematic." "After a cinematic, all dead party members
  will be resurrected with 1 health." "Minions do not lose health during cinematics."
- **Who it belongs to**: the party.
- **Interactions**: masterless minions during cinematics "will often attack and possibly kill
  defenseless allied non-player characters and characters." Survivor: "Dying during certain mission
  cinematics, most notably the one at the end of Vizunah Square" resets the title; "Cinematic deaths"
  are in the list that does not reset it.
- **Exceptions**: the two Survivor statements differ by kind of cinematic death; the page does not
  reconcile them.
- **Ledger**: none.

### 25. Spectating after death (the dead player's view)

- **Pages**: Death, Spirit, Observer_mode.
- **What it is**: a dead player watching through another party member.
- **What starts it**: the player's death; clicking a party member's name.
- **What changes** (client side): "A player who is dead can click on another character's name in the
  party window and see things from that character's point of view, much as the mechanics of observer
  mode. If resurrected during this time, their point of view immediately returns to their own
  character". "While dead, the screen is tinted gray if postprocessing effects are enabled. Also, the
  view starts to rotate around the dead character soon after death. Spectating another living party
  member or being resurrected will remove the gray tint. Rotating view only takes place when observing
  one's own dead character."
- **Who it belongs to**: the player's client.
- **Interactions**: viewing through a hero or henchman counts as viewing for spirits (entry 2).
- **Exceptions**: "Bug. Occasionally when watching another party member while dead, the camera will
  lock facing east." "Bug. Sometimes if resurrected quickly, the tinted gray and the rotating view will
  remain on the screen". Observer_mode is a different feature (PvP matches, from an outpost, delayed
  "by 15 minutes"); not part of death.
- **Ledger**: none.

### 26. The death counter (/deaths)

- **Pages**: Special_command, Death, Survivor, Resign.
- **What it is**: "/deaths displays the following message in your chat window: "You have died
  <number> time[s] and have gained <number> experience since death.""
- **What starts it**: a counted death increments it.
- **What it reads**: whether the death counts (entry 27).
- **Who it belongs to**: one character.
- **How long**: the page does not say it resets.
- **Interactions**: "Only deaths that increase the /deaths counter will halt progress in the Survivor
  title track." Resign "will not increase the death count".
- **Ledger**: none.

### 27. Survivor title (reset by death)

- **Pages**: Survivor, Death, Death_Pact_Signet, Sulfurous_Haze, Boulder, Resign, Disconnect.
- **What it is**: "a prestige title earned by avoiding death." "This title measures your greatest
  amount of consecutive experience gained without dying."
- **What starts it**: experience gained; a counted death resets current progress.
- **What changes**: tiers (every row): "1 Survivor 140,600"; "2 Indomitable Survivor 587,500"; "3
  Legendary Survivor 1,337,500". "If you die, the number in the hero panel will remain the same until
  your current progress surpasses the amount shown on the bar."
- **Deaths that do not reset**: "Cinematic deaths. Triggered deaths during the Factions and Nightfall
  tutorial quests. Instant death mechanics (e.g. due to crushing traps, the Sulfurous Haze, boulders,
  and skill triggers like Death Pact Signet)." "Deaths due to mission failure (i.e. due to loss of
  mission-critical NPCs or locations)" "Resignation (using /resign)." "Dying in towns and outposts
  (i.e. non-instanced areas)". "Dying in certain special event PvP contests, such as the Dragon Arena."
  "Deaths which occur during festival quests offered by the Rift Warden and first 2 Halloween quests in
  The Underworld from Mad King's Steward." "Losing all health while brawling (however, you will die if
  you fail to STAND UP or resign before passing out)." "Deaths incurred during missions from the Bonus
  Mission Pack."
- **Deaths that always reset**: "Losing all health due to damage, degeneration, or sacrifice; counts
  both in PvE and PvP", including "damage caused by an interactive object", the PvP portion of
  Ascalon Academy, "The Junundu you are in loses all health", and listed mini-games (Snowball
  Dominance; Polymock "if you are using your last available Polymock piece"; Brawling "if you fail to
  fill your energy bar for STAND UP! in time"; The Hearts of the North quests; Annihilator and
  Annihilator 2: Searing Day). "Death when not actively playing": certain mission cinematics; "If
  your character experiences one of the deaths which reset the progress ... while you are in a state
  of disconnection ... the death will still occur and reset the Survivor title."
- **Who it belongs to**: one character. "PvP-only characters cannot progress in this title".
  "Deaths and experience when adventuring with a Mercenary Hero with the same name as a Survivor
  candidate has no effect".
- **How long**: progress resets to 0 at a counted death; the best rank is kept ("Prior to the March 3,
  2011 update ... That update made it so that progress would merely be reset to 0 instead").
- **Ledger**: E170 (Survivor is TitleID 9) and E171 (Survivor shows on the Hero Panel at level 5) -
  the Survivor page states neither; no disagreement.

### 28. Death leveling: a foe gains experience when it kills a player

- **Pages**: Death_leveling.
- **What it is**: "the process of leveling up a monster by dying repeatedly in its presence."
- **What starts it**: a player is killed by a foe.
- **What it reads**: the level difference: "Every time you die, the animal will gain XP according to
  the level difference between it and you."
- **What it changes**: the foe's experience and level. The table "assuming the player is level 20"
  (columns: monster level, exp to next level, exp gained per death, player deaths to next level,
  total deaths since level 5), every row: 5 4400 560 7.86 0; 6 5000 560 8.93 7.86; 7 5600 560 10
  16.79; 8 6200 560 11.07 26.79; 9 6800 560 12.14 37.86; 10 7400 528 14.02 50; 11 8000 496 16.13
  64.02; 12 8600 464 18.53 80.15; 13 9200 432 21.30 98.68; 14 9800 400 24.5 119.98; 15 10400 368
  28.26 144.48; 16 11000 336 32.74 172.74; 17 11600 304 38.16 205.48; 18 12200 272 44.85 243.64;
  19 12800 240 53.33 288.49; 20 0 0 0 341.82. "With optimal hero skill bars and party size 8, a
  charmable animal can level from 3 to 20 in as little as 8 minutes." The pre-Searing Charr tables
  (an obsolete method, per the page) were not transcribed - see "Pages met and not read".
- **Who it belongs to**: the foe in the copy of the map.
- **How long**: for the copy (a new copy re-populates foes, entry 23).
- **Interactions**: "For Charr groups ... multiply these numbers by the number of members in that
  group".
- **Ledger**: none.

### 29. Hero and henchman death and resurrection

- **Pages**: Death, Hero, Henchman, Party, Hero_AI, Sulfurous_Haze, Masterless_minion.
- **What it is**: AI party members die and are raised like players.
- **What starts it**: their death; a wipe; a line of dialogue; zoning.
- **What it changes**: on a wipe, "Henchmen and heroes who were still alive will retain their current
  health and energy levels" (Death). Hero: "Whenever a hero has a line of dialogue, if that hero is
  dead, they will resurrect at 100% Health and Energy." Hero panel shows "the hero's Morale Boost or
  Death Penalty". Resign: "party members (including heroes) will appear to die". Sulfurous Haze
  "Affects characters, henchmen, and heroes." Morale: "Heroes and henchmen gain 7% after every 25
  kills, regardless of difficulty mode" (Dwarven Raider).
- **Who it belongs to**: the hero to its owning player; the henchman to the party leader.
- **Interactions**: a living hero or henchman with a usable resurrection skill prevents the wipe
  (entry 16). Party: "Any heroes controlled by an absent member will be assigned to the party leader".
- **Exceptions**: the page does not say whether hero deaths count on any counter.
- **Ledger**: E105 (hero body deleted and re-created at the wipe) - see entry 16.

### 30. Pet death

- **Pages**: Pet, Disabled, Corpse, Death_Penalty, Resurrection, Zoning.
- **What it is**: an animal companion's death and its consequences for the owner.
- **What starts it**: "Like all creatures in the game, animal companions die when they reach 0
  health."
- **What it reads**: the area (whether the owner can suffer DP); the owner's Beast Mastery rank;
  whether the owner is a primary or secondary ranger.
- **What it changes**: "Dead pets do not leave exploitable corpses and do not appear as grey dots on
  the compass." "In PvP-arenas where their owner can suffer Death Penalty, the pet suffers 15% Death
  Penalty." "In PvE and in PvP-arenas where their owner can suffer Death Penalty, the owner's skills
  are disabled for 10...4...3 seconds based on their rank in Beast Mastery." Table "Beast Mastery /
  Disabled duration" (every row): 0 10; 1 10; 2 9; 3 9; 4 8; 5 8; 6 7; 7 7; 8 6; 9 6; 10 5; 11 5;
  12 4; 13 4; 14 3; 15 3; 16 3; 17 2; 18 2; 19 1; 20 1.
- **Who it belongs to**: the pet to its owner; the disable to the owner's skill bar.
- **How long**: dead until Comfort Animal, Revive Animal, Heal as One, a wipe ("they also resurrect
  with the owner at resurrection shrines") or zoning.
- **Interactions**: "Animal companions earn experience during combat, even while dead and out of range
  of the party." "A pet can gain experience even while its owner is dead". Disabled: "If an adrenal
  skill is disabled, that skill's adrenaline will be lost." Recharge: Signet of Sorrow recharges if
  the target "has a dead pet".
- **Exceptions**: "The exception to this is when the owner is not primary or secondary ranger (i.e.,
  before they choose their secondary profession)." "For characters and heroes in zones without Death
  Penalty or who are not primary nor secondary rangers, skills are not disabled when their pet dies."
  "Anomaly. When riding Junundu in the Desolation, pets immediately die upon entering the wurm and
  are resurrected at your location once you exit."
- **Ledger**: none.

### 32. Masterless minions on the master's death

- **Pages**: Masterless_minion, Minion, Allies, Cinematic.
- **What it is**: "a minion that is hostile to both allies and foes".
- **What starts it**: "The character that controlled the minion dies or, in the case of a player
  character, leaves the instance (e.g. via Log Out or map travel)." Also Verata's Aura ending, Verata's
  Gaze, Malign Intervention.
- **What it changes**: "it will attack anyone within its Danger Zone except other masterless
  minions." Minion: "These minions remain masterless even if the former master is resurrected."
- **Who it belongs to**: the copy of the map.
- **How long**: until the minion dies; zoning destroys minions (entry 23).
- **Exceptions**: "Anomaly. A minion will regain full health and stop degenerating health for a couple
  of seconds if it is forced masterless."
- **Ledger**: none.

### 33. Bundles dropped on death

- **Pages**: Bundle, Resurrection_Orb, Seed_of_Resurrection, Lively_Was_Naomei.
- **What it is**: a carried bundle leaves the hands at death.
- **What starts it**: "Bundles will also be dropped involuntarily: When the item spell's duration
  expires. After dying. When entering another zone."
- **What it changes**: drop effects fire: Resurrection Orb "Since characters drop bundles when killed,
  a character carrying this bundle will resurrect quickly after being killed." Seed of Resurrection
  "Resurrect all allies within range." - "The resurrection range is earshot." Orbs "resurrect all
  allies within earshot with about 25% health when dropped." Lively Was Naomei (entry 11).
- **Who it belongs to**: the carrier; the bundle lies in the copy of the map.
- **Exceptions**: Resurrection_Orb: "This doesn't resurrect allied dead NPCs, except henchmen and
  heroes of your own party in Unwaking Waters." "about 25%". Page marked incomplete.
- **Ledger**: none.

### 34. Instant and mechanical deaths

- **Pages**: Death, Sulfurous_Haze, Boulder, Vengeance, Death_Pact_Signet, Death_Penalty, Survivor.
- **What it is**: deaths not caused by losing Health to damage.
- **What starts it**: "the expiration of Vengeance, or being hit by an automatically lethal hazard in
  PvE, such as a boulder." "many instant death effects which only affect minions, spirits, or summoned
  creatures in general, such as Putrid Flesh or Reclaim Essence."
- **What it changes**: Sulfurous Haze: "No mortal can survive the Sulfurous Haze." "The effect is
  applied once every 2 seconds and affected characters will die if they are still standing on the
  sulfur when the effect is reapplied. This allows players to survive up to a duration of slightly
  less than four seconds on the sulfur." Boulder: "Causes instant death, which does not count towards
  Survivor." "When someone is enchanted with damage reduction enchantments 999 will come up as
  damage." DP and Survivor exceptions (entries 7, 27).
- **Who it belongs to**: the creature in the hazard.
- **Interactions**: Sulfurous Haze: "Characters in Junundu, pets, and summoned creatures are immune".
  Boulders "are invulnerable non-targetable NPCs that patrol along a specific path."
- **Exceptions**: "These area roughly cover the yellowy sands, but not exactly."
- **Ledger**: none.

### 35. Resurrection suppressed or slowed

- **Pages**: Resurrection, Frozen_Soil, Curse_of_Dhuum, Scroll_of_Resurrection.
- **What it is**: effects that stop or slow resurrection skills.
- **What changes**: Curse of Dhuum (environment effect): "Resurrection is disabled. Should you die,
  your spirit will travel to the Forgotten Vale." Frozen Soil: "Creatures in range cannot activate
  resurrection skills. Does not affect spirits." - "This spirit prevents creatures in its range from
  using resurrection skills, not resurrection itself. A creature outside the range of the spirit can
  resurrect a character inside its range, while a character inside its range cannot resurrect a
  character outside its range." Curse of the Bloodstone (environment effect, Prophecies):
  "Resurrection skills take 4 times as long to cast."
- **Who it belongs to**: creatures in range (Frozen Soil); the party (curses).
- **Exceptions**: Frozen Soil: "Unyielding Aura, Lively Was Naomei and Restoration will still
  resurrect when removed, dropped or destroyed respectively, but none of these can be cast while in
  range", "A Scroll of Resurrection will still work, as it is not a skill.", "Does not affect skills
  that resurrect pets." "Bug. Eternal Aura can be cast while under the effects of Frozen Soil." Curse
  of Dhuum: "Scrolls of Resurrection and "By Ural's Hammer!" still work, as does casting Lively Was
  Naomei, Unyielding Aura, or Restoration before entering the room."
- **Ledger**: none.

### 36. Spirit Form in the Underworld (death under Curse of Dhuum)

- **Pages**: Curse_of_Dhuum, Spirit_Form_(Underworld), Forgotten_Vale, Reversal_of_Death,
  Touch_of_Dhuum.
- **What it is**: dying during the Dhuum fight turns the character into a ghost instead of a corpse.
- **What starts it**: "If you die or reach 60% Death Penalty while under this effect you will be
  disguised as a Ghost." (Spirit Form: "Temporarily, applied to characters who die or reach 60%
  Death Penalty while under the effects of Curse of Dhuum in The Underworld.")
- **What it changes**: the Spirit Form disguise and its bar: Dhuum's Rest, Spiritual Healing, Encase
  Skeletal, Reversal of Death, Ghostly Fury, Blank, Blank, Blank. Forgotten_Vale: "Players killed by
  Dhuum during The Nightman Cometh quest will be teleported to this area in spirit form. Talk to Mayor
  Alegheri to return to the Hall of Judgment."
- **Who it belongs to**: one character.
- **How long**: "If you are killed in spirit form, you will die as normal and cannot be resurrected
  throughout the rest of the battle." "Those who are killed in Spirit Form cannot be resurrected."
- **Ledger**: none.

### 37. Scroll of Resurrection

- **Pages**: Scroll_of_Resurrection, Party.
- **What it is**: "Double-click to resurrect all dead party members within earshot at 25% Health and
  Energy. This item cannot be used in PvP."
- **What it reads**: party members within earshot (not Allies-section NPCs: Party).
- **Who it belongs to**: the user's inventory; the effect reaches the party.
- **Interactions**: "This can be used when affected by Frozen Soil."
- **Exceptions**: "Prior to the July 12, 2012 update, the affected party members were also teleported
  to the user but with zero energy."
- **Ledger**: none.

### 38. Death in PvP (only what the death pages say)

- **Pages**: Death, Death_Penalty, Resurrection_Shrine, Kill_Count, Vengeance, Party_wipe.
- **What it is**: "If a player is killed during a PvP battle, then their fate depends on the nature of
  the arena. In some arenas, resurrection shrines resurrect players just as in explorable areas. In
  other arenas, players must depend on their allies for resurrection. Some arenas do not apply Death
  Penalty to characters who die, and some even have resurrection points that can be controlled by one
  side or the other." Party_wipe: "A wipe will usually end in failure in most Annihilation maps."
- **Who it belongs to**: the match.
- **Ledger**: R41 places PvP out of the near term; not compared.

### 39. A disconnected character can still die

- **Pages**: Disconnect, Survivor, Party_window.
- **What it is**: "While disconnected your character will stand completely still as though the player
  were idle. All maintained enchantments will remain in place. The character can still be killed,
  healed, suffer from health degeneration or receive health regeneration while disconnected."
- **Who it belongs to**: the character in the copy of the map.
- **How long**: "within ten minutes" for a reconnect.
- **Interactions**: Survivor reset while disconnected (entry 27). "A disconnected player will have its
  health bar greyed out."
- **Ledger**: E111 ("100 on reconnect" for morale) - the wiki does not say what reconnect does to
  morale; no comparison.

### 40. Brawling knock-out instead of death

- **Pages**: Brawling, Survivor.
- **What it is**: "Instead of dying when you reach 0 Health, you are knocked out. While knocked out,
  use STAND UP to get back on your feet."
- **What changes**: "While brawling, your maximum Health is 500." "When you knock out a foe, you gain
  200 Health." Hard mode: "Maximum Health is 600, and health gain per enemy defeated is 300."
- **Exceptions**: Survivor: "you will die if you fail to STAND UP or resign before passing out".
- **Ledger**: none.

---

## Part 2: where it sits

Parts: (1) running copy, (2) simulation contract, (3) scheduling many copies, (4) map content,
(5) enemy AI, (6) mechanics model, or outside the running map.

| # | entry | part, and why | events (terms.json, or `no term`) | keeps |
|---|---|---|---|---|
| 1 | Death | (6) mechanics model: a body's Health reaching zero is a change to what a body holds | `when:self_dies`, `when:creature_dies`, `do:die`, `do:kill` | nothing beyond the body's dead state for the copy |
| 2 | Dead state | (6) mechanics model: what a dead body may do is a rule on the body | `if:is_alive`, `aim:target_dead_party_member`, `aim:corpse`, `change:experience`; `no term` "not a valid target" beyond `rule:target_restriction` | state for the run of the copy |
| 3 | Effects ending on death | (6) mechanics model: effect lifetimes | `ends:bearer_dies`, `ends:caster_dies`, `ends:does_not_end` (the consumable exceptions) | nothing |
| 4 | Adrenaline and energy lost | (6) mechanics model | `do:lose_adrenaline`, `do:lose_energy`, `change:energy_regeneration` | nothing |
| 5 | Corpse | (1) running copy: a corpse is a body left in the copy with a lifetime | `do:leave_corpse`, `if:corpse_available`, `if:creature_type`; `no term` "corpses vanish after approximately 45 seconds" | state for the run of the copy |
| 6 | Corpse exploitation | (6) mechanics model | `do:exploit_corpse`, `rule:corpse_requirement`, `if:corpse_available` | state for the run of the copy |
| 7 | DP acquisition | (6) mechanics model: a change to max Health and Energy | `do:death_penalty`, `change:death_consequences`, `change:maximum_health`, `change:maximum_energy` | state saved with the character until an outpost (the copy ends first; see 8) |
| 8 | DP reduction and reset | (6) for experience and kills; outside the running map for the outpost reset | `do:remove_death_penalty`, `do:gain_experience`, `when:self_kills`; `no term` "the party enters an outpost", "the party resigns" | state carried with the character between combat copies, cleared at an outpost |
| 9 | Morale Boost | (6) mechanics model | `do:morale_boost`, `do:recharge_skill`, `when:creature_dies` with `if:creature_type` boss, `do:deny_morale_boost` | as 7 and 8 |
| 10 | Resurrection (general) | (6) mechanics model | `do:resurrect`, `to:dead_allies`, `aim:target_dead_party_member`, `do:no_drops_or_experience`, `do:disable_skill` | nothing |
| 11 | Resurrection skill tables | (6) mechanics model (skill content) | `do:resurrect`, `ends:duration_elapses` with `do:die` (Vengeance, Ural), `do:teleport`, `when:own_effect_ends`, `when:bundle_dropped`, `when:self_dies` (Eternal Aura) | nothing |
| 12 | Resurrection Signet | (6) mechanics model | `rule:recharge_source`, `do:recharge_skill`, `do:morale_boost`; `no term` "recharges when zoning" beyond `ends:zoning` | nothing (zone recharges) |
| 13 | AI resurrection | (5) enemy AI (the same AI drives heroes and henchmen) | `if:allies_dead`, `do:resurrect` | nothing |
| 14 | Resurrection Shrine | (4) map content for where shrines are and how they activate; (1) running copy for which are active | `when:in_area` (activation by approach); `no term` "the nearest activated shrine will receive the wiped party" | state for the run of the copy (active shrines) |
| 15 | Untouchable | (6) mechanics model | `do:put_lasting_effect`, `change:can_be_harmed`, `ends:duration_elapses` | nothing |
| 16 | Party wipe and countdown | (1) running copy: a party-wide condition and a clock in the copy | `if:allies_dead`; `no term` "all player-controlled characters are killed", "a timer until resurrection", "vanish and reappear at the nearest resurrection shrine" (`do:teleport` names only the skill-driven move) | state for the run of the copy |
| 17 | Wipe without a shrine | (3) scheduling many copies: the copy ends for the party and the party is moved to an outpost | `no term` "brought back to the last town or outpost visited" | the character's last outpost (saved with the character) |
| 18 | Hard mode and death | (1) running copy (mode of the copy) | `no term` "every party member has 60% Death Penalty" | state for the run of the copy |
| 19 | Mission defeat | (1) running copy, with (3) for the return to the outpost | `no term` "the mission is failed" | nothing for the copy; mission progress stays as before (saved with the character) |
| 20 | Mission-critical ally death | (4) map content: which NPC must survive is per map | `when:creature_dies` with `if:creature_type` (a named creature); `ends:scripted_event`; `no term` "will cause a party wipe" | state for the run of the copy |
| 21 | Mission timer defeat | (4) map content (the clock and its marks), run by (1) | `when:pulse_interval` for the two-minute resurrection; `no term` "the mission timer will ... kill the party" | state for the run of the copy |
| 22 | Resign | (1) running copy (the vote and the party's death), (3) for the return | `no term` "/resign", "Return to Outpost button"; `do:die` | nothing; DP cleared |
| 23 | Zoning brings the dead back | (3) scheduling many copies: the move between copies | `ends:zoning`, `do:resurrect`, `do:destroy_creature` (minions), `do:bundle` | DP and morale carried with the character |
| 24 | Cinematic resurrection | (1) running copy (a scripted pause of the copy), content in (4) | `ends:scripted_event`; `no term` "resurrected with 1 health" after a cinematic | nothing |
| 25 | Spectating | outside the running map: client view only, the server sends nothing the page names | `no term` "see things from that character's point of view" | nothing |
| 26 | /deaths counter | outside the running map: a counter on the character | `change:death_consequences` ("counting as a death") | saved with the character |
| 27 | Survivor title | outside the running map: account-and-character title track | `do:title_points`, `change:death_consequences` | saved with the character |
| 28 | Death leveling | (6) mechanics model (experience a foe gains from a kill) | `when:self_kills`, `do:gain_experience` | state for the run of the copy |
| 29 | Hero and henchman death | (6) for the death; (5) for their resurrection behaviour; (4) for dialogue resurrection | `when:self_dies`, `do:resurrect`; `no term` "if that hero is dead, they will resurrect at 100% Health and Energy" on a line of dialogue | nothing |
| 30 | Pet death | (6) mechanics model | `if:animal_companion`, `do:disable_skill`, `rule:skill_disabled`, `do:leave_corpse` (none), `do:death_penalty` (PvP) | nothing (zone or wipe raises) |
| 32 | Masterless minions | (6) mechanics model (the bond), behaviour in (5) | `do:release_bond`, `if:has_master`, `when:self_dies` | state for the run of the copy |
| 33 | Bundles dropped on death | (6) mechanics model | `do:bundle`, `when:bundle_dropped`, `ends:bundle_dropped` | nothing |
| 34 | Instant and mechanical deaths | (4) map content for hazards (Sulfurous Haze, boulders), (6) for skill-driven deaths | `when:in_area`, `if:standing_on_terrain`, `lasting_kind:environment_effect`, `do:kill`, `change:death_consequences` | nothing |
| 35 | Resurrection suppressed | (6) mechanics model; curses are (4) map content | `do:block_resurrection`, `change:resurrection`, `change:activation_time`, `lasting_kind:environment_effect` | nothing |
| 36 | Spirit Form (Underworld) | (4) map content, with (6) for the disguise | `when:self_dies`, `lasting_kind:disguise`, `do:block_resurrection`, `do:teleport`, `do:remove_death_penalty` | state for the run of the copy |
| 37 | Scroll of Resurrection | (6) mechanics model (an item use) | `do:resurrect`, `do:inventory_item`, `to:dead_allies` | the item count (saved with the character) |
| 38 | Death in PvP | (4) map content (per-arena rules) | `no term` "depends on the nature of the arena" | nothing |
| 39 | Disconnected character dies | (1) running copy: the body stays in the copy | `no term` "can still be killed ... while disconnected" | state for the run of the copy |
| 40 | Brawling knock-out | (6) mechanics model (a disguise that replaces death) | `lasting_kind:disguise`, `when:health_changes`; `no term` "Instead of dying ... you are knocked out" | nothing |

Count by primary part (an entry placed in two parts is counted once, by the first part named; entry numbers skip 31):

- (1) running copy: 7 - entries 5, 16, 18, 19, 22, 24, 39
- (2) simulation contract: 0
- (3) scheduling many copies: 2 - entries 17, 23
- (4) map content: 6 - entries 14, 20, 21, 34, 36, 38
- (5) enemy AI: 1 - entry 13
- (6) mechanics model: 20 - entries 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 15, 28, 29, 30, 32, 33, 35, 37, 40
- outside the running map: 3 - entries 25, 26, 27

Total: 39 entries.

---

## Cross-cutting rules

- **Order at a death** (Death, Effect, Adrenaline, Bundle, Masterless_minion): Health reaches zero;
  energy and adrenaline are lost; most effects end, caster-maintained enchantments and caster-bound
  hexes end; DP is applied unless an exception holds; bundles drop (their drop effects fire); the
  dead character's minions become masterless; a corpse is left. The pages do not give the order of
  these steps among themselves; E95 gives the wire order of one recording.
- **Grace after resurrection**: no DP for a death within "14 seconds in PvE and 5 seconds in PvP"
  of a resurrection (Death, Death_Penalty); Untouchable for 5 seconds after a shrine (Untouchable).
- **What counts as a death** differs per ledger: DP exceptions (Death_Penalty), the /deaths counter
  and the Survivor title (Survivor), kill points in PvP (Vengeance). Resign is not a death for DP,
  /deaths or Survivor; Party says "however, in some cases it might."
- **Wipe test** (Party_wipe, Death): all players dead and no living hero or henchman with a usable
  resurrection skill; Lively Was Naomei and Restoration do not count; Eternal Aura alone can prevent
  it; a mission-critical NPC's death is a wipe. Then a 10-second countdown, cancelable if the
  survivors regain a resurrection.
- **Wipe outcome by place**: explorable with an active friendly shrine -> the whole party (living and
  dead) to the shrine, dead raised; mission, elite mission, Underworld, Fissure of Woe, no friendly
  shrine, or Hard mode with every member at 60% -> back to the last outpost (mission: the mission's
  outpost).
- **Who gets what**: DP and morale are per character but most boosts are given "to all party
  members"; experience is shared only among living members (Experience, Death), while pets earn even
  when dead (Pet); resurrected PvE foes give no experience, loot or bounty credit (Resurrection).
- **Persistence**: DP and morale survive zoning into combat areas and end at an outpost or a resign;
  dead members, dead pets and skill recharges are restored by any zoning; zoning recreates both
  copies (Zoning).
- **Wiki disagreements to carry**: shrine energy (Death "full health and energy" against Resurrection
  "the energy they had when they died"); which shrine (nearest active, last activated friendly, last
  visited or entry); whether missions have shrines (Resurrection against Mission/Death/
  Resurrection_Shrine); cinematic deaths and Survivor.
- **Ledger rows that disagree with the wiki**: E109 ("the only thing that recharges Resurrection
  Signet short of a zone" - the Morale page lists other skill-recharging boosts). E102/E105 on
  energy agree with Death and disagree with Resurrection (the wiki is split, not the ledger alone).

## Pages met and not read

Soul Reaping read only for its death clause. Not read: Death_Magic, Fail (only the list header),
Signet_of_Capture, Edge_of_Extinction, Divine_Intervention, Asuran_Scan, Dwarven_Raider,
Powerstone_of_Courage, Four-Leaf_Clover, Seal_of_the_Dragon_Empire, Elixir_of_Valor, Siege_Devourer,
Ursan_Blessing, Favor_of_the_Gods (fetched, no death lines), Dishonorable_Combatant_System,
Guild_versus_Guild, Alliance_Battles, Heroes'_Ascent, Hall_of_Heroes, Unwaking_Waters, Beacon of
Droknar, Kurzick and Luxon Priests, Isle_of_the_Nameless, The_Nightman_Cometh, Hall_of_Judgment,
Mayor_Alegheri, Vizunah_Square (mission), Sorrow's_Furnace, Desolation, Gate_of_Desolation,
Consulate_Docks, Ascalon_Academy, Polymock, Snowball_Dominance, The_Hearts_of_the_North, Annihilator,
Dragon_Arena, Rift_Warden, Mad_King's_Steward, Bonus_Mission_Pack, Guide_to_Legendary_Survivor,
Score_Chart (fetched, no death lines), Hall_of_Monuments (fetched, not read), Roaring_Ether,
Priest Annihilation, Lunar_Fortune, Rock_Candy, Consumable_set (fetched, not read beyond the Death
list), Missions_(Prophecies), Missions_(Nightfall) (fetched, listing only). The Death_leveling page:
its pre-Searing Charr tables were not transcribed (the page calls the method obsolete).

## Pages asked for that could not be found

- **Chat while dead, moving while dead, using items while dead**: no page found that states it.
  Searched Death, Dead, Chat (the scrape serves the user-interface page), Party_window, Target,
  Camera; paths searched for `Dead`, `Spectat`, `Ghost`, `Downed`, `Uncon`.
- **"Party_defeat", "Defeat", "Mission_failure", "Quest_failure", "Return_to_Outpost"**: no such
  page files; the content lives in Party_wipe, Death, Mission, Resign, Party_window, Special_command.
- **"Spirit of a resurrected body" (health and energy on resurrection)**: no page of that name; the
  values are on Resurrection, Death and each skill (entries 10, 11, 16).
- **"Spectating"**: `Spectator.html` is an Eye of the North NPC; the dead view is on Death and
  Observer_mode.
- **"Hero death", "Henchman death", "Skill_disable_on_death"**: no pages of those names; read from
  Hero, Henchman, Hero_AI, Pet, Disabled.
- **"Underworld_(explorable_area)"**: the fetch returned nothing under that exact name; The_Underworld
  was read instead.
