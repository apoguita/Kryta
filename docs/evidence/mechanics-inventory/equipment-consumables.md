# Consumables and items that give an effect when used, read from the wiki

Group: consumables and items that give an effect when used. Brief:
`docs/evidence/mechanics-inventory/BRIEF-equipment.md`. Source: the scrape
`github.com/frenkey-derp/scraped_wiki`, folder `pages/`; every entry names the page files it was read
from. Quotes are the wiki's own words, with non-ASCII letters written in ASCII (Creme Brulee, the
arrow written `->`, the infinity sign written "infinite (the wiki shows an infinity sign)"). Where a
page does not say something, the entry says "the page does not say". Nothing here is designed or
recommended.

Redirect and duplicate files: `Consumables.html` and `Consumable_item.html` are the same text as
`Consumable.html`; `Alcohols.html` = `Alcohol.html`; `Sweets.html` = `Sweet.html`; `Tonics.html` =
`Tonic.html`; `Disguises.html` = `Disguise.html`; `Costumes.html` = `Costume.html`;
`Item_spells.html` = `Item_spell.html`; `Honeycombs.html` = `Honeycomb.html`; `Lunar_Fortune.1.html`
= `Lunar_Fortune.html`; `Morale.html` = `Morale_boost.html`; `Golden_Egg_(item_effect).html` =
`Golden_Egg_(skill).html`; `Pahnai_Salad_(item_effect).html` = `Pahnai_Salad_(skill).html`;
`Armor_of_Salvation_(item_effect).html` = `Armor_of_Salvation_(skill).html`;
`Essence_of_Celerity_(item_effect).html` = `Essence_of_Celerity_(skill).html`;
`Grail_of_Might_(item_effect).html` is a redirect to `Grail_of_Might_(skill).html`;
`Candy_Apple_(item_effect).html` in the scrape is a "The Guild Wars Wikis are undergoing
maintenance" page with no content, and `Candy_Apple_(skill).html` was read instead.

A note on the "30 minutes" durations: eleven effect pages carry the same trivia line, "The duration
of this effect was increased from 10 to 30 minutes with the April 15, 2025 update. The update
increased the duration of eleven common consumable effects to 30 minutes, and was part of the changes
introduced with the 20th anniversary celebration." (the old value differs: 10, 5 or 20 minutes; each
entry quotes its own). The durations below are the current ones the pages state.

---

## Part 1 - the inventory

### A. Consumables in general

#### 1. Consumable (the item class)

- **Pages**: `Consumable.html` (= `Consumables.html`, `Consumable_item.html`).
- **What it is**: "A consumable is any item that has a special effect when used."
- **What it reads**: the item's own kind (stackable single use, multi-use kit, unlimited use); the
  area kind (PvP or not).
- **What it changes**: by type, the page's list, every row:
  - "Alcohol causes drunkness, which can add points to the Drunkard title."
  - "Dye changes the color of specific items, usually weapons or armor."
  - "Festive items create a visible animation on use and add points to the Party Animal title."
  - "Kits, having two types, either identify or salvage other items in the inventory."
  - "Presents grant one of several things depending on the consumable and random chance, including
    items, gold, or blessings."
  - "Scrolls create a Party Bonus that increases the experience gained per kill."
  - "Skill tomes are used to learn profession-specific skills unlocked on the account."
  - "Summoning stones summon a temporary ally for the party."
  - "Sweets usually cause a speed boost in towns or outposts and add point to the Sweet Tooth title."
  - "Tonics change the appearance of the user to a tonic-specific model."
  - "Some miscellaneous consumables include those from Eye of the North crafters, which grant Morale
    Boosts, buffs to health, energy, and speed, and even resurrection."
- **When it applies and how it ends**: "All consumables require the player to double-click the icon
  to activate. Regular consumables are stackable and disappear after one use; some have multiple uses
  and don't stack, such as kits. Some have unlimited uses, such as everlasting tonics."
- **How it stacks**: "Consumables that grant a buff don't stack if used twice."
- **Limits and caps**: "Consumables cannot be used in PvP." (Alcohol is an exception, see entry 5.)
- **Interactions**: the trivia names the "consumable set" (Grail of Might, Essence of Celerity,
  Armor of Salvation) and "pcons, short for Personal Consumables", the player term that replaced
  "food".
- **Exceptions, unsure**: the page does not say what "don't stack if used twice" does to the
  duration (renew, refuse, or nothing).

#### 2. Consumable effect (the effect class, and its list)

- **Pages**: `Consumable_effect.html`.
- **What it is**: "A consumable effect is the temporary benefit from using a consumable item."
- **What it changes**: the page's table, every row (name, description, consumable):
  - Alkar's Concoction - "Skill. You may only use Alkar's Concoction once every minute." - Alkar's
    Concoction
  - Armor of Salvation - "Skill. You receive immunity to 50% of critical hits, +10 armor, +1 Health
    regeneration, and damage dealt to you is reduced by 5 for the next 30 minutes." - Armor of
    Salvation
  - Birthday Cupcake - "Skill. For 30 minutes, your maximum Health is increased by 100, your maximum
    energy [sic] is increased by 10, and your movement speed is increased by 25%." - Birthday Cupcake
  - Blue Rock Candy Rush - "Skill. You move and attack 25% faster and your skill activation times are
    reduced by 20% for the next 30 minutes." - Blue Rock Candy
  - Candy Apple - "Skill. For 30 minutes, your maximum Health is increased by 100 and your maximum
    Energy is increased by 10." - Candy Apple
  - Candy Corn - "Skill. For 30 minutes, all of your attributes are raised by 1." - Candy Corn
  - Drake Skin - "Skill. For 30 minutes you have +5 armor." - Drake Kabob
  - Essence of Celerity - "Skill. You move and attack 20% faster and your skill activation and
    recharge times are reduced by 20% for the next 30 minutes." - Essence of Celerity
  - Golden Egg - "Skill. For 30 minutes, all of your attributes are raised by 1." - Golden Egg
  - Grail of Might - "Skill. You receive +100 maximum Health, +10 maximum Energy, and +1 to all of
    your attributes for 30 minutes." - Grail of Might
  - Green Rock Candy Rush - "Skill. You move and attack 15% faster and your skill activation times are
    reduced by 15% for the next 30 minutes." - Green Rock Candy
  - Lucky Aura - "Skill. A mysterious aura surrounds you. Perhaps the fates have smiled upon you this
    day...." - Lunar Fortune
  - Lunar Blessing - "Skill. The blessing of the New Year is upon you. All of your attributes are
    boosted by 1 while in this area." - Lunar Fortune
  - Pahnai Salad - "Skill. For 30 minutes after eating Pahnai Salad, you have +20 maximum Health." -
    Pahnai Salad
  - Pie Induced Ecstasy - "Skill. You attack 25% faster and your skill activation times are reduced by
    15% for the next 30 minutes." - Slice of Pumpkin Pie
  - Red Rock Candy Rush - "Skill. You move and attack 33% faster and your skill activation times are
    reduced by 25% for the next 30 minutes." - Red Rock Candy
  - Skale Vigor - "Skill. For 30 minutes you have +1 Health regeneration." - Bowl of Skalefin Soup
  - Spiritual Possession - "Skill. Maddening voices whisper in your ear. The world swirls around you as
    the voices grow louder...." - Lunar Fortune
  - Sugar Jolt - "Enchantment Spell. For 5 minutes, you move 50% faster." - Chocolate Bunny
  - Sugar Jolt - "Enchantment Spell. For 2 minutes, you move 50% faster." - Delicious Cake
  - Sugar Rush - "Enchantment Spell. For 10 minutes, you move 25% faster." - Creme Brulee
  - Sugar Rush - "Enchantment Spell. For 5 minutes you run 25% faster." - Red Bean Cake
  - Sugar Rush - "Enchantment Spell. For 3 minutes you run 25% faster." - Mandragor Root Cake
  - Well-Supplied - "Skill. A well-supplied soldier is a more effective soldier. For 30 minutes, you
    have +5 armor and +1 Health Regeneration." - War Supplies
  - Yo Ho Ho and a Bottle of Grog - "Skill. You are drunk on pirate grog. WARNING: ..." - Bottle of
    Grog
- **When it applies and how it ends**: per effect, below. The effects are carried as the skill types
  "Skill" or "Enchantment Spell" (the Sugar effects).
- **How it stacks**: the page does not say.
- **Exceptions, unsure**: the page lists one source per row; other pages give more sources for the
  same effect (Sugar Jolt (short) from Delicious Cake, Minis-treat of Purity and Sugary Blue Drink;
  Sugar Rush (long) from Creme Brulee, Jar of Honey and Krytan Lokum; Sugar Rush (medium) from Red
  Bean Cake and Fruitcake).

#### 3. Consumable set (conset)

- **Pages**: `Consumable_set.html`.
- **What it is**: "an unofficial term for one of each of the following three consumables: Grail of
  Might, Essence of Celerity, and Armor of Salvation."
- **What it changes**: "Used together, a full conset provides the entire party with the following
  benefits: +100 maximum health, +10 Maximum energy, +1 to all attributes, 20% faster movement, attack
  speeds, skill activation, and skill recharges, immunity to 50% of critical hits, +10 armor, +1 Health
  regeneration, and damage reduction of 5 for 30 minutes."
- **What it reads**: to craft, title rank: "your character must be at least rank three in the
  Asuran, Deldrimor, and Norn title tracks." Table, every row (item - required title - outpost -
  crafter - materials): Grail of Might - Slayer of Nightmares - Gunnar's Hold - Eyja - "250 50 50 1";
  Essence of Celerity - Not Too Clumsy - Rata Sum - Kwat - "250 50 50 1"; Armor of Salvation - Gutsy
  Delver - Central Transfer Chamber - Alcus Nailbiter - "250 50 50 1"; Complete conset - "750 100 100
  50 50 3" (the material icons are not in the text).
- **When / ends / stacks**: per item, entries 32 to 34.
- **Interactions**: "Powerstone of Courage is generally not included in a consumable set."

### B. Alcohol and being drunk

#### 4. Alcohol (the drink items)

- **Pages**: `Alcohol.html` (= `Alcohols.html`), `Drunkard.html` (read for points only).
- **What it is**: "Alcohol is a type of consumable ... Drinking them causes the character to become
  drunk. Each drink consumed contributes to the player's Drunkard title track, depending on the
  strength of the alcohol."
- **What it reads**: the drink's strength (its points).
- **What it changes**: Drunkard points and the drunk level (entry 5). The table, every row (name -
  points): Bottle of Rice Wine 1; Eggnog 1; Dwarven Ale 1; Hard Apple Cider 1; Hunter's Ale 1; Bottle
  of Juniberry Gin 1; Shamrock Ale 1; Bottle of Vabbian Wine 1; Vial of Absinthe 1; Witch's Brew 1;
  Zehtuka's Jug 1; Aged Dwarven Ale 3; Aged Hunter's Ale 3; Bottle of Grog 3; Flask of Firewater 3;
  Keg of Aged Hunter's Ale 3; Krytan Brandy 3; Spiked Eggnog 3; Battle Isle Iced Tea 50.
  The page's navigation box groups them with a time: "1 Drunkard point(1 minute)", "3 Drunkard
  points(5 minutes)", "50 Drunkard points(5 minutes)".
- **When it applies and how it ends**: "A character is not considered drunk until they are at level 3.
  Once a character reaches level 5, they are at the maximum tier of drunkenness and consuming further
  drinks will have no effect." "One minute after a drink has been consumed, the character will begin
  to "recover" and will lose one level of drunkenness."
- **How it stacks**: drinks add levels (entry 5); the page does not say more.
- **Limits**: level 5 maximum. "Unlike other consumables, alcohol can be used in PvP (except for the
  ones with a visual effect, like Absinthe)." "At levels 1 and 2, players will not emote."
- **Interactions**: Drunkard title: "players now gain points towards the title immediately after
  drinking" (since March 3, 2011). `Drunkard.html`: "each of which adds either 1 or 3 points to the
  title, with the exception of Battle Isle Iced Tea, which adds 50 points."
- **Exceptions, unsure**: see entry 5 on Spiked Eggnog.

#### 5. Drunk (the intoxication state)

- **Pages**: `Drunk.html`.
- **What it is**: "A player becomes drunk by consuming alcohol. This in-game intoxication is visually
  obvious: drunken characters will begin to act irrationally, randomly emoting and spewing various
  quotations. In addition, players will see their own display become warped and blurry (and certain
  alcohol will also change the screen color)."
- **What it reads**: the drink's intoxication level; the time since the last drink.
- **What it changes**: "Intoxication works on a 5-tier system: each alcoholic drink in the game has its
  own intoxication level; consuming a drink will raise the character's current level of drunkenness by
  the amount that drink represents. For example, consuming a Hunter's Ale will raise your drunkenness by
  1 tier; consuming a Spiked Eggnog will raise it by 5 tiers. The higher the level of drunkenness a
  character is at, the more pronounced the blurry-screen effect becomes."
  Screen tint, "determined by which drink was consumed last and the effect might become stronger as
  you drink more of the same beverage", every row: Spiked Eggnog red; Brandy reddish; Cider light
  reddish-orange; Firewater light orange; Witch's Brew orange; Eggnog yellow; Shamrock Ale light green;
  Absinthe green.
  Quotes, every one: "I love you, man!"; "I think I'm gonna be sick."; "I'm the king of the world!";
  "Everyone stop shouting!"; "Oh no, not again."; "It's spinning..."; "I think I need to sit down."
  Emotes: /sit, /stand, /kneel, /moan, /bored; "Additional emotes, only observed when drunk on pirate
  grog: /flex /fistshake /roar".
- **When it applies and how it ends**: "One minute after a drink has been consumed, the character will
  begin to "recover" and will lose one level of drunkenness. Note, however, that a character is not
  considered officially "intoxicated" until they are at level 3 -- at levels 1 and 2, they will not
  emote. Once a character reaches level 5, they are at the maximum tier of drunkenness and consuming
  further drinks will have no effect."
  "Death and zoning do not affect your drunken level. Should you die or zone, your level of drunkenness
  will continue to progress as normal. Upon resurrection, drunken visual effects may disappear until
  your drunkenness level changes."
- **How it stacks**: drinks add tiers, up to 5.
- **Limits**: 5 tiers.
- **Interactions**: skills read it ("level 1 intoxication is sufficient"), every row:
  - Drunken Master: "Stance. (72...90 seconds.) You move and attack 10...15% faster if you are not
    drunk. You move and attack 25...33% faster if you are drunk."
  - Dwarven Stability: "Enchantment Spell. (24...30 seconds.) Your stances last 55...100% longer. You
    cannot be knocked-down if you activated this skill while drunk . [sic]"
  - Feel No Pain: "Skill. (30 seconds.) You have +2...3 Health regeneration. You have +200...300
    maximum Health if you are drunk when activating this skill."
  "Random kneeling from drunkenness while near a statue will summon the associated avatar if any."
  The drunk visuals can be removed by unchecking "Enable post process effects".
- **Exceptions, unsure**: "Warning: This key section of the article is incomplete." (screen colours).
  The tier example ("Spiked Eggnog will raise it by 5 tiers") disagrees with `Alcohol.html`, which
  gives Spiked Eggnog 3 points and groups it with "3 Drunkard points(5 minutes)"; the page does not
  reconcile tiers with points. Before March 3, 2011 the title "would progress by one point for every
  elapsed minute spent drunk".

#### 6. Yo Ho Ho and a Bottle of Grog (effect) and Bottle of Grog

- **Pages**: `Yo_Ho_Ho_and_a_Bottle_of_Grog.html`, `Bottle_of_Grog.html`.
- **What it is**: the effect a Bottle of Grog (3 Drunkard points) puts on the drinker: "Skill. You are
  drunk on pirate grog. WARNING: Drinking pirate grog can cause you to spontaneously spout piratical non
  sequiturs. Do not attempt to wield weapons or ride siege devourers while under the influence of grog
  as drinking and adventuring can be hazardous to your health."
- **What it changes**: a visible effect and pirate quotes (42 lines on the page, e.g. "Arrr! It's a
  pirate's life for me!", "I be feelin' a bit groggy."; the full list is on the page and has no game
  effect), and the extra emotes /flex /fistshake /roar (`Drunk.html`).
- **When it applies and how it ends**: "If you die, you will lose this effect, but not your
  drunkenness; if resurrected, you will resume the drunk emotes and phrases." The page does not give a
  duration.
- **Interactions**: "Grog is the only alcohol with an effect that allows you to determine whether you
  are drunk or not. This makes it easier to time the use of the three skills that benefit from
  drunkenness: Drunken Master, Dwarven Stability, and Feel No Pain."
- **Exceptions**: "The phrases for this alcohol differ from those of others."

#### 7. Battle Isle Iced Tea

- **Pages**: `Battle_Isle_Iced_Tea.html`.
- **What it is**: "an alcoholic drink that, when consumed, adds 50 points to Drunkard title. However,
  its effects last only five minutes." In-game: "Double-click to drink. Excessive alcohol consumption
  will result in intoxication. May or may not contain actual tea."
- **What it changes**: 50 Drunkard points; drunkenness; "Characters are knocked down when consuming
  this drink."
- **When / ends**: "its effects last only five minutes."
- **Exceptions**: "Bug. A stack of two or more Battle Isle Iced Teas appears singular in its
  description".

#### 8. Vial of Absinthe

- **Pages**: `Vial_of_Absinthe.html`.
- **What it changes**: "This provides one level of drunkenness"; "the game image has a green tint while
  under the effects of absinthe"; "A puff of green fire appears around a character when consuming one."
- **Limits**: "Unlike most other alcohol, this cannot be used in PvP or in PvP outposts."

### C. Sweets

#### 9. Sweet (the item class)

- **Pages**: `Sweet.html` (= `Sweets.html`), `List_of_consumables.html`, `Sweet_Tooth.html` (points
  only).
- **What it is**: "a type of consumable that is used to reach the Sweet Tooth title. Most sweets also
  have other advantages: some grant speed boosts within outposts while others grant bonuses during PvE
  combat; the former can only be used in town, the latter only in explorable areas."
- **What it changes**: the table, every row (item - points - area - "spam-mable" - duration in
  minutes - effect):
  - Candy Apple - 1 - PvE explorable areas - y - 30 - +100 max health, +10 max energy
  - Candy Corn - 1 - PvE explorable - y - 30 - +1 to all attributes
  - Fruitcake - 1 - Outposts - y - 5 - Run 25% faster
  - Golden Egg - 1 - PvE explorable - y - 30 - +1 to all attributes
  - Honeycomb - 1 - PvE explorable - Instant - 5% morale boost to party
  - Mandragor Root Cake - 1 - Outposts - y - 3 - Run 25% faster
  - Pumpkin Cookie - 1 - PvE explorable - Instant - 10% morale boost
  - Refined Jelly - 1 - PvE explorable - Instant - Remove 15% death penalty
  - Slice of Pumpkin Pie - 1 - PvE explorable - y - 30 - Attack speed +25%, reduce skill activation
    time by 15%
  - Sugary Blue Drink - 1 - Outposts - y - 2 - Run 50% faster
  - War Supplies - 1 - PvE explorable - y - 30 - +5 armor, +1 health regeneration
  - Wintergreen Candy Cane - 1 - PvE explorable - Instant - Remove 15% death penalty
  - Rainbow Candy Cane - 1 - PvE explorable - Instant - 5% morale boost to party
  - Peppermint Candy Cane - 2 - PvE explorable - Instant - Remove all death penalty
  - Birthday Cupcake - 2 - PvE explorable - y - 30 - Run 25% faster, +100 max health, +10 max energy
  - Chocolate Bunny - 2 - Outposts - y - 5 - Run 50% faster
  - Red Bean Cake - 2 - Outposts - y - 5 - Run 25% faster
  - Jar of Honey - 2 - Outposts - y - 10 - Run 25% faster
  - Creme Brulee - 3 - Outposts - y - 10 - Run 25% faster
  - Krytan Lokum - 3 - Outposts - y - 10 - Run 25% faster
  - Minis-treat of Purity - 3 - Outposts - y - 2 - Run 50% faster
  - Green Rock Candy - 3 - PvE explorable - y - 30 - Run 15% faster, attack speed +15%, reduce skill
    activation time by 15%
  - Blue Rock Candy - 5 - PvE explorable - y - 30 - Run 25% faster, attack speed +25%, reduce skill
    activation time by 20%
  - Red Rock Candy - 7 - PvE explorable - y - 30 - Run 33% faster, attack speed +33%, reduce skill
    activation time by 25%
  - Delicious Cake - 50 - Outposts - y - 2 - Run 50% faster
- **When / ends**: per item; "Instant" rows have no duration.
- **How it stacks**: the column "Spam-mable" is "y" for every timed sweet; the page does not define
  the column.
- **Limits**: town sweets only in outposts; combat sweets only in explorable areas.
- **Exceptions, unsure**: `List_of_consumables.html` gives Birthday Cupcake 1 sweet point; `Sweet.html`
  and `Birthday_Cupcake.html` give 2. "Regina Buenaobra confirmed that the inclusion of Birthday
  Cupcakes in the 2009 Dragon Festival was a mistake."

#### 10. In-town speed sweets: Sugar Rush (short, medium, long) and Sugar Jolt (short, long)

- **Pages**: `Sugar_rush.html`, `Sugar_Rush_(short).html`, `Sugar_Rush_(medium).html`,
  `Sugar_Rush_(long).html`, `Sugar_Jolt.html`, `Sugar_Jolt_(short).html`, `Sugar_Jolt_(long).html`,
  `Fruitcake.html`, `Mandragor_Root_Cake.html`, `Red_Bean_Cake.html`, `Jar_of_Honey.html`,
  `Creme_Brulee.html`, `Krytan_Lokum.html`, `Chocolate_Bunny.html`, `Delicious_Cake.html`,
  `Minis-treat_of_Purity.html`, `Sugary_Blue_Drink.html`, `List_of_consumables.html`.
- **What it is**: "Sugar Jolt is a group of speed boost skills activated by consuming sugary items."
  The in-game text of each town sweet: "Double-click to use while in town. Eating sweets may give you a
  Sugar Rush." (Sugary Blue Drink: "Double-click to use while in town."; Delicious Cake adds "You must
  eat it.")
- **What it changes**, every effect:
  - Sugar Rush (short): "Enchantment Spell. For 3 minutes you run 25% faster." Source Mandragor Root
    Cake.
  - Sugar Rush (medium): "Enchantment Spell. For 5 minutes you run 25% faster." Sources Red Bean Cake,
    Fruitcake.
  - Sugar Rush (long): "Enchantment Spell. For 10 minutes, you move 25% faster." Sources Creme Brulee,
    Jar of Honey, Krytan Lokum.
  - Sugar Jolt (short): "Enchantment Spell. For 2 minutes, you move 50% faster." Sources Delicious
    Cake, Minis-treat of Purity, Sugary Blue Drink.
  - Sugar Jolt (long): "Enchantment Spell. For 5 minutes, you move 50% faster." Source Chocolate Bunny.
  The list table, every row (item - speed - minutes - sweet points): Chocolate Bunny 50% 5 2; Creme
  Brulee 25% 10 3; Delicious Cake 50% 2 50; Fruitcake 25% 5 1; Jar of Honey 25% 10 2; Krytan Lokum 25%
  10 3; Mandragor Root Cake 25% 3 1; Minis-treat of Purity 50% 2 3; Red Bean Cake 25% 5 2; Sugary Blue
  Drink 50% 2 1.
- **When it applies and how it ends**: "These items provide a Sugar Rush or Sugar Jolt and can only be
  used in towns or outposts." Ends when the duration elapses; the pages do not say whether zoning ends
  it.
- **How it stacks**: the pages do not say.
- **Limits**: movement cap (entry 60).
- **Interactions**: the Sugar effects are Enchantment Spells (so, by their type, an enchantment; the
  pages do not discuss removal). Sugar Jolt (long) "has the same visual effect as Troll Unguent";
  Sugar Jolt (short) shows "the same animation as for Dash". `Sinister_Golem_Form.html`: "If you get a
  Sugar Rush while under the effect of this form, you float off the ground while moving."
  `Sugar_rush.html` also lists "Sugar Rush (Agent of the Mad King) - a stance available while under
  the Agent of the Mad King disguise" (a disguise skill, not a sweet).
- **Exceptions**: "Anomaly. This item produces Sugar Jolt (long) despite claiming to give the Sugar
  Rush effect." (Chocolate Bunny); the same anomaly for Delicious Cake and Minis-treat of Purity with
  Sugar Jolt (short). Chocolate Bunny: "Can also be used in outposts."

#### 11. Candy Apple (item and effect)

- **Pages**: `Candy_Apple.html`, `Candy_Apple_(skill).html`.
- **What it is**: a sweet, 1 point: "Double-click to grant yourself +100 maximum health and +10 maximum
  energy for 30 minutes. This item cannot be used in PvP."
- **What it changes**: effect "Candy Apple": "Skill. For 30 minutes, your maximum Health is increased by
  100 and your maximum Energy is increased by 10."
- **When / ends**: 30 minutes; "Cannot be used in towns or outposts." Trivia: "increased from 10 to 30
  minutes with the April 15, 2025 update." The pages do not say whether death or zoning ends it.
- **How it stacks**: the pages do not say (see entry 1, "don't stack if used twice").
- **Interactions**: "Related items: Birthday Cupcake".

#### 12. Birthday Cupcake (item and effect)

- **Pages**: `Birthday_Cupcake.html`, `Birthday_Cupcake_(skill).html`.
- **What it is**: a sweet, 2 points: "Double-click to grant yourself +100 maximum health, +10 maximum
  energy, and 25% increased movement speed for 30 minutes. This item cannot be used in PvP."
- **What it changes**: "Skill. For 30 minutes, your maximum Health is increased by 100, your maximum
  energy [sic] is increased by 10, and your movement speed is increased by 25%."
- **When / ends**: 30 minutes (was 10, April 15, 2025). The pages do not say whether death or zoning
  ends it.
- **Interactions**: "This effect is one of the requirements to spawn the Silver Vaettir." "Eating
  cupcakes is the only way to obtain a speed boost in explorable areas of Ascalon (pre-Searing); none of
  the skills or other consumables will increase the player's speed." Related skill: Sugar Jolt.

#### 13. Candy Corn (item and effect)

- **Pages**: `Candy_Corn.html`, `Candy_Corn_(skill).html`.
- **What it is**: a sweet, 1 point: "Double-click to raise all of your attributes by 1 for 30 minutes.
  This item cannot be used in PvP."
- **What it changes**: "Skill. For 30 minutes, all of your attributes are raised by 1."
- **What it reads**: "Attribute-increasing consumables only increase the primary profession's primary
  attribute and primary and secondary profession's secondary attributes, they don't increase attributes
  obtained through blessings or Seven Weapons Stance."
- **When / ends**: 30 minutes (was 10). "Cannot be used in towns or outposts."
- **How it stacks**: with Lunar Blessing, Golden Egg and Grail of Might to +4 total (entry 26).
- **Limits**: attribute cap 20 (entry 60).

#### 14. Golden Egg (item and effect)

- **Pages**: `Golden_Egg.html`, `Golden_Egg_(skill).html` (= `(item_effect)`).
- **What it is**: a sweet, 1 point: "Double-click to raise all of your attributes by 1 for 30 minutes.
  This item cannot be used in PvP."
- **What it changes**: "Skill. For 30 minutes, all of your attributes are raised by 1."
- **What it reads**: the same attribute rule as Candy Corn (quoted in entry 13).
- **When / ends**: 30 minutes (was 5, April 15, 2025). "Eggs cannot be used in towns or outposts."
- **Interactions**: "A player picking up an egg assigned to them also receives 1 point towards the
  Treasure Hunter title."

#### 15. Slice of Pumpkin Pie and Pie Induced Ecstasy

- **Pages**: `Slice_of_Pumpkin_Pie.html`, `Pie_Induced_Ecstasy.html`.
- **What it is**: a sweet, 1 point: "Double-click to increase your attack speed by 25%, and to reduce
  your skill activation time by 15% for the next 30 minutes. This item cannot be used in PvP."
- **What it changes**: "Skill. You attack 25% faster and your skill activation times are reduced by 15%
  for the next 30 minutes."
- **When / ends**: 30 minutes (was 10). The pages do not say about death or zoning.
- **Limits**: attack speed cap +33%, activation -25% (entry 60).

#### 16. Rock candies: Green, Blue and Red Rock Candy and their Rushes

- **Pages**: `Green_Rock_Candy.html`, `Blue_Rock_Candy.html`, `Red_Rock_Candy.html`,
  `Green_Rock_Candy_Rush.html`, `Blue_Rock_Candy_Rush.html`, `Red_Rock_Candy_Rush.html`.
- **What it changes**, every row:
  - Green (3 points): "Skill. You move and attack 15% faster and your skill activation times are reduced
    by 15% for the next 30 minutes." (was 10 minutes)
  - Blue (5 points): "Skill. You move and attack 25% faster and your skill activation times are reduced
    by 20% for the next 30 minutes." (was 20 minutes)
  - Red (7 points): "Skill. You move and attack 33% faster and your skill activation times are reduced by
    25% for the next 30 minutes." (the page gives no former duration)
- **When it applies and how it ends**: 30 minutes; "This effect, Green Rock Candy Rush, and Red Rock
  Candy Rush do not end when you die unlike other effects gained from using a sweet." (each page names
  the other two).
- **How it stacks**: the pages do not say.
- **Exceptions**: text colours of the item names are unusual (blue, red); no game effect.

#### 17. War Supplies and Well-Supplied

- **Pages**: `War_Supplies.html`, `Well-Supplied.html`.
- **What it is**: a reward trophy and sweet, 1 point: "Trade to the Shining Blade for other items or
  double-click to use: Gain +5 armor and +1 health regeneration for 30 minutes."
- **What it changes**: "Skill. A well-supplied soldier is a more effective soldier. For 30 minutes, you
  have +5 armor and +1 Health Regeneration."
- **When / ends**: 30 minutes (was 5). The pages do not say about death or zoning.
- **Interactions**: "Bowl of Skalefin Soup offers the same health regeneration for 30 minutes, without
  the sweet points or armor benefits." Related skills: Drake Skin, Skale Vigor. Its armour is bonus
  armour under the +25 cap (entry 60; the page itself does not say so).

#### 18. Honeycomb and Rainbow Candy Cane (party morale)

- **Pages**: `Honeycomb.html`, `Rainbow_Candy_Cane.html`.
- **What it is**: sweets, 1 point each: "Double-click to give your party a 5% morale boost. This morale
  boost does not cause skills to instantly recharge. This item cannot be used in PvP."
- **What it changes**: a 5% Morale Boost to the party (entry 35).
- **When**: instant, on use.
- **Limits**: "This item cannot be consumed if every party member has 10% Morale Boost." (Rainbow:
  "when every party member has 10% Morale Boost").
- **Interactions**: Rainbow Candy Cane: "useful in hard mode to reduce any death penalty and prevent a
  party from becoming defeated". Honeycomb is "one of the 6 items required to fill an Incubator Kit."

#### 19. Pumpkin Cookie (user morale)

- **Pages**: `Pumpkin_Cookie.html`.
- **What it is**: a sweet, 1 point: "Double-click to gain a 10% morale boost. This morale boost does not
  cause skills to instantly recharge. This item cannot be used in PvP."
- **What it changes**: "The Morale Boost only affects you; it will not affect an entire party."
- **Limits**: "This item cannot be consumed when you already have 10% Morale Boost."

#### 20. Peppermint Candy Cane (user, all Death Penalty)

- **Pages**: `Peppermint_Candy_Cane.html`.
- **What it is**: a sweet, 2 points: "Double-click to remove all Death Penalty. This item cannot be used
  in PvP."
- **What it changes**: "This item will only clear the user's Death Penalty."
- **Limits**: "This item cannot be consumed when you don't have Death Penalty."

#### 21. 15% Death Penalty removers: Wintergreen Candy Cane, Refined Jelly, Shining Blade Rations

- **Pages**: `Wintergreen_Candy_Cane.html`, `Refined_Jelly.html`, `Shining_Blade_Rations.html`.
- **What it is**: each: "Double-click to remove 15% of your Death Penalty. This item cannot be used in
  PvP." Wintergreen and Refined Jelly are sweets (1 point); Shining Blade Rations "Does not give you
  sweet points".
- **Limits**: "This item cannot be consumed when you don't have Death Penalty" (all three).

### D. Other personal consumables (pcons)

#### 22. Drake Kabob and Drake Skin

- **Pages**: `Drake_Kabob.html`, `Drake_Skin.html`.
- **What it is**: "Double-click for an armor bonus. This item cannot be used in PvP." "Eating one grants
  you +5 armor for 30 minutes."
- **What it changes**: "Skill. For 30 minutes you have +5 armor."
- **When / ends**: 30 minutes (was 10). The pages do not say about death or zoning.
- **Exceptions**: "Bug. This effect only provides an armor bonus versus physical damage, not versus all
  armor-respecting damage, as the description implies." (on both pages).

#### 23. Bowl of Skalefin Soup and Skale Vigor

- **Pages**: `Bowl_of_Skalefin_Soup.html`, `Skale_Vigor.html`.
- **What it is**: "Double-click for a Health regeneration bonus. This item cannot be used in PvP." "You
  gain the Skale Vigor effect for 30 minutes when you consume one."
- **What it changes**: "Skill. For 30 minutes you have +1 Health regeneration."
- **When / ends**: 30 minutes (was 10); "The effect ends prematurely if you zone."
- **Interactions**: "Invaluable when used in Remains of Sahlahja ... to offset the effects of health
  degeneration, allowing the Junundu's natural regeneration to take over."

#### 24. Pahnai Salad (item and effect)

- **Pages**: `Pahnai_Salad.html`, `Pahnai_Salad_(skill).html` (= `(item_effect)`).
- **What it is**: "Double-click for a Health bonus. This item cannot be used in PvP."
- **What it changes**: "Skill. For 30 minutes after eating Pahnai Salad, you have +20 maximum Health."
  "Your screen has a warping effect similiar to being drunk."
- **When / ends**: 30 minutes (was 10). The pages do not say about death or zoning.

#### 25. Lunar Fortune (present)

- **Pages**: `Lunar_Fortune.html` (= `.1`).
- **What it is**: "Lunar Fortunes can only be used in an explorable area to receive a message and a
  blessing or an item."
- **What it reads**: chance. Contents table, every row (item or blessing - benefit - estimated rate):
  Lucky Aura - "One of the requirements to spawn the Silver Vaettir." - 9%; Lunar Blessing - "Boosts all
  attributes by 1 while in the area." - 10%; Spiritual Possession - "Changes display (similar to being
  Drunk)." - 10.5%; 100 gold - "Cash!" - 31%; Bottle Rocket - 1 Party Animal point - 14%; Champagne
  Popper - 1 Party Animal point - 13%; Sparkler - 1 Party Animal point - 13%; a year's Miniature
  (Miniature Pig 2007, Celestial Rat 2008/2020, Ox 2009/2021, Tiger 2010/2022, Rabbit 2011/2023, Dragon
  2012/2024, Snake 2013/2025, Horse 2014/2026, Sheep 2015/2027, Monkey 2016/2028, Rooster 2017/2029, Dog
  2018/2030, Pig 2019/2031) - Miniature - 0.5%.
  Footnotes: "Drop research is ongoing ... (Numbers add to more than 100% due to rounding.)"; "The drop
  rate for each miniature is presumed to be the same 0.5% ... within the range (0.45%-0.65%) confirmed by
  John Stumme".
- **What it changes**: one of the above, and a chat message, every one: "Something special is in your
  future!" (Lucky Aura); "You will celebrate a festive new year!" (Bottle Rocket, Sparkler or Champagne
  Popper); "You will find bad luck in this new year...or bad luck will find you!" (Spiritual
  Possession); "You will have a prosperous new year!" (100 gold); "Your new year will be a blessed one!"
  (Lunar Blessing); "Your new year will be blessed by the celestials themselves!" (miniature).
- **Exceptions**: "Unlike other presents, Lunar Fortune content items drop on the ground and are
  assigned to the character that used the fortune." "On average, each fortune adds 0.4 points towards
  the Party Animal title track".

#### 26. Lunar Blessing, Lucky Aura and Spiritual Possession (Lunar Fortune effects)

- **Pages**: `Lunar_Blessing.html`, `Lucky_Aura.html`, `Spiritual_Possession.html`.
- **What it changes**:
  - Lunar Blessing: "Skill. The blessing of the New Year is upon you. All of your attributes are boosted
    by 1 while in this area." Same attribute rule as entry 13.
  - Lucky Aura: "Skill. A mysterious aura surrounds you. Perhaps the fates have smiled upon you this
    day...." "This effect is one of the requirements to spawn the Silver Vaettir. Other than that, it has
    no known practical effect."
  - Spiritual Possession: "Skill. Maddening voices whisper in your ear. The world swirls around you as
    the voices grow louder...." "The resulting effect is similar to being drunk on Bottle of Grog, but it
    does not contribute to the Drunkard title." The character "randomly, and quite frequently, says one
    of the following lines" (39 quotes on the page; no game effect).
- **When it applies and how it ends**: all three: "This effect, Lucky Aura, and Spiritual Possession do
  not end when you die unlike most other effects gained from using a consumable." "The effect ends when
  you mount a Siege Devourer or a Junundu, or when you transform into Spirit Form." Lunar Blessing lasts
  "while in this area"; the list table gives its duration as infinite (the wiki shows an infinity sign).
  Spiritual Possession "does not wear off (and cannot be removed) unless you leave the area where you
  acquired it. Death does not remove this." On mounting or Spirit Form, for Spiritual Possession, "The
  visual effects remain."
- **How it stacks**: "The attribute bonus stacks with the bonus from Candy Corn, Golden Egg, and Grail of
  Might, allowing for a +4 bonus in total."
- **Interactions**: Spiritual Possession: "The blur effect is negated temporarily for about 2 seconds
  when consuming alcohol and when an alcoholic drink is wearing off."
- **Unsure**: Lucky Aura: "Some players maintain that this effect gives higher drop rates or chances for a
  gold item from chests; however, there is no solid evidence to support this claim."

#### 27. Four-Leaf Clover

- **Pages**: `Four-Leaf_Clover.html`.
- **What it is**: "Double-click to remove a random amount of DP (5%-15%) from your entire party. If 15% DP
  is removed, you gain 4 points towards the Lucky title track. This item cannot be used in PvP."
- **What it reads**: chance (5% to 15%).
- **Interactions**: "Since there is no Death Penalty in pre-Searing Ascalon, there is no functional use
  for them". List of "Other death-penalty removal items": Elixir of Valor, Honeycomb, Oath of Purity,
  Peppermint Candy Cane, Powerstone of Courage, Pumpkin Cookie, Rainbow Candy Cane, Refined Jelly,
  Wintergreen Candy Cane.
- **Exceptions**: the page does not say what happens when a party member has no DP, or whether the
  random amount is one roll for the party; `Death_Penalty.html`: "amount is random and applies to the
  entire party".

#### 28. Elixir of Valor

- **Pages**: `Elixir_of_Valor.html`.
- **What it is**: "A potion that offers a 10% morale boost to the entire party. This item cannot be used
  in PvP, and the morale boost does not cause skills to instantly recharge."
- **Interactions**: "Unlike Powerstone of Courage, it does not remove existing death penalty before
  applying the morale boost."
- **Limits**: the page does not say when it cannot be consumed.

#### 29. Seal of the Dragon Empire

- **Pages**: `Seal_of_the_Dragon_Empire.html`.
- **What it is**: "Double-click to gain a 10% morale boost. This item cannot be used in PvP."
- **What it changes**: a 10% Morale Boost on the user; "Powerstones of Courage and Seals of the Dragon
  Empire are the only two morale-boosting items that will recharge skills." (`Morale_boost.html`: "10%,
  Seal of the Dragon Empire (user only).")
- **Limits**: "This item cannot be consumed when you already have 10% Morale Boost."

#### 30. Powerstone of Courage

- **Pages**: `Powerstone_of_Courage.html`.
- **What it is**: "Double-click to remove all Death Penalty from your party. Your entire party then
  receives a 10% Morale Boost. This item cannot be used in PvP."
- **What it changes**: party DP to 0, then +10% morale; recharges skills (entry 29 quote).
- **Order**: DP removed first, then the boost (the in-game text's "then"; Elixir of Valor's page
  contrasts it).
- **Interactions**: "Honeycombs and Rainbow Candy Canes are cheaper alternatives for increasing
  party-wide morale (and thus, reducing Death Penalty)." Craft requires "Ebon Vanguard rank 3 (Stealth
  Agent)".

#### 31. Oath of Purity

- **Pages**: `Oath_of_Purity.html`.
- **What it is**: "Double-click to remove 15% of all party member's [sic] Death Penalty. This item cannot
  be used in PvP."
- **Limits**: the page does not say.

### E. The consumable set

#### 32. Armor of Salvation

- **Pages**: `Armor_of_Salvation.html`, `Armor_of_Salvation_(item_effect).html` (=
  `Armor_of_Salvation_(skill).html`).
- **What it is**: "Double-click to grant your party members immunity to 50% of critical hits, +10
  armor, +1 Health regeneration, and damage reduction of 5 for the next 30 minutes. This item cannot be
  used in PvP."
- **What it changes**: "Skill. You receive immunity to 50% of critical hits, +10 armor, +1 Health
  regeneration, and damage dealt to you is reduced by 5 for the next 30 minutes."
- **When it applies and how it ends**: on each party member, 30 minutes. "The effect does not go away
  when you die, but does when you travel to a new zone. (This is consistent with other consumables that
  do not provide Morale Boosts.)" "This effect, Essence of Celerity, and Grail of Might do not end on a
  party member when that member dies unlike most other effects gained from using a consumable."
- **Order of calculation**: "The -5 damage reduction is applied before any skill effects take place, but
  after armor calculation (including armor boosts from skills). This makes Armors of Salvation useless to
  55 Monks and similar builds with damage already reduced as low as possible."
- **Limits**: "Armor of Salvation is included in the +25 armor cap."
- **Reads**: crafting needs "Deldrimor rank 3 (Gutsy Delver)".

#### 33. Essence of Celerity

- **Pages**: `Essence_of_Celerity.html`, `Essence_of_Celerity_(item_effect).html` (=
  `(skill)`).
- **What it is**: "Double-click to grant your party members 20% faster movement and attack speeds, and to
  reduce their skill activation and recharge times by 20% for the next 30 minutes. This item cannot be
  used in PvP."
- **What it changes**: "Skill. You move and attack 20% faster and your skill activation and recharge
  times are reduced by 20% for the next 30 minutes."
- **When / ends**: as Armor of Salvation (not on death; yes on travel to a new zone).
- **Limits**: the caps of entry 60.
- **Exceptions**: "Before the November 6, 2008 update, this consumable granted 25% benefits (instead of
  the current 20%)." Crafting needs "Asura rank 3 (Not Too Clumsy)".

#### 34. Grail of Might

- **Pages**: `Grail_of_Might.html`, `Grail_of_Might_(skill).html` (and the redirect
  `Grail_of_Might_(item_effect).html`).
- **What it is**: "When used, this item grants your party members +100 maximum health, +10 maximum
  energy, and +1 to all of their attributes for 30 minutes. This item cannot be used in PvP."
- **What it changes**: "Skill. You receive +100 maximum Health, +10 maximum Energy, and +1 to all of your
  attributes for 30 minutes."
- **What it reads**: the attribute rule (entry 13).
- **When / ends**: as Armor of Salvation (not on death; yes on travel to a new zone).
- **How it stacks**: with Lunar Blessing, Candy Corn, Golden Egg to +4 (entry 26).
- **Reads**: crafting needs "Norn rank 3 (Slayer of Nightmares)".

### F. Morale and Death Penalty (what the boost items act on)

#### 35. Morale Boost

- **Pages**: `Morale_boost.html` (= `Morale.html`).
- **What it is**: "an effect that increases your base Energy and Health by one to ten percent. It is not
  applied to energy or health from equipped armor or weapon sets, but is applied to the bonus energy from
  Energy storage."
- **What it changes**: base Health and base Energy, +1% to +10%.
- **Sources**, every row. Skill recharging: "2%, whenever any boss dies."; "2%, receiving the Favor of the
  Gods (character that paid) or "To courage" blessing from an avatar of a god."; "2-5%, certain events
  during missions"; "10%, Seal of the Dragon Empire (user only)."; "Removes all Death Penalty; adds 10%
  boost: Powerstone of Courage." Not recharging: "5%: Rainbow Candy Cane, Honeycomb."; "10%: Pumpkin
  Cookie (user only), Elixir of Valor."; "7% in normal mode or 5% in hard mode for every 25 kills while
  under the effects of Dwarven Raider. Heroes and henchmen gain 7% after every 25 kills, regardless of
  difficulty mode." PvP: holding the Tower Flag Stand in GvG for 2 minutes gives 10% "The Morale Boost
  also grants the team's Guild Lord an additional +300 maximum Health for the rest of the match."; Heroes'
  Ascent boosts.
- **When it applies and how it ends**: "Both Morale Boosts and Death Penalties remain until the party
  enters an outpost."
- **How it stacks**: with Death Penalty, on one scale (entry 36).
- **Limits**: "Morale Boosts are capped at +10%; Death Penalty at -60%." "Morale Boosts do not affect
  minions, spirits, or pets (with some exceptions)".
- **Interactions**: "Energy Storage passive does count towards Morale's total effect, regardless of where
  the points come from." "While in a form, disguise or under an effect which change the max health, max
  energy and skillbar, like Siege Devourer, Desert Wurm or Yuletide, the Morale Boost does not increase
  the health and energy, only the skills will be recharged." "Resurrection Signet, Sunspear Rebirth
  Signet, and Celestial skills require a Morale Boost to recharge."

#### 36. Death Penalty (as the consumables act on it)

- **Pages**: `Death_Penalty.html`.
- **What it is**: "an effect that decreases a character's maximum health and energy by 1-60%. It is
  acquired by dying and can be reduced by gaining experience in PvE and killing enemies in PvP, countered
  by Morale Boosts, or removed by consumables."
- **What it changes**: "Each time a character dies they suffer a 15% DP in post-Searing PvE and many PvP
  areas. Consecutive deaths stack, up to a maximum of 60%."
- **Counters**: "Morale boosts will counter the amount of Death Penalty. If the boost amount is greater
  than the penalty, the difference is added as a Morale Boost." Consumables, every row: "15%: Refined
  Jelly, Shining Blade Rations, Wintergreen Candy Cane"; "All DP: Peppermint Candy Cane" (user); party:
  "5-15%: Four-Leaf Clover (amount is random and applies to the entire party)"; "15%: Oath of Purity";
  "All DP, adds 10% Morale Boost: Powerstone of Courage". "Gaining experience and certain consumables will
  remove Death Penalty, but will not provide or increase your Morale Boost." "In PvE, gaining 75
  experience will remove 1% DP".
- **Ends**: "Death Penalty is reset when the party enters an outpost. when the party resigns ... between
  PvP matches."
- **Interactions**: "In Hard mode, Resurrection Shrines will not work if every party member has 60% Death
  Penalty; a wipe will return your team to the last town or outpost." Exceptions to gaining DP are listed
  on the page (special-event towns, non-damage deaths, pre-Searing, Vengeance and others, "Dying shortly
  after resurrection (5 seconds in PvP, 14 in PvE)", named PvP areas).

### G. Summoning stones

#### 37. Summoning stone (the item class)

- **Pages**: `Summoning_stone.html`.
- **What it is**: "a type of consumable used to summon allies to assist the player. The ally will be at
  the player character's level and last for 30 minutes (with the exception of the Igneous Summoning
  Stone, whose Fire Imp lasts for 60 minutes) or until slain in combat."
- **What it reads**: the user's level ("If the summoner is buffed by Journey to the North, the ally will
  be summoned at the character's actual level, not the buffed level of 20."); Summoning Sickness on the
  user; the area kind.
- **What it changes**: creates an ally. The table, every row (stone - ally):
  Amber - Juggernaut; Arctic - Kveldulf; Automaton - Golem; Celestial - one of Celestial Dog, Dragon,
  Horse, Monkey, Ox, Pig, Rabbit, Rat, Rooster, Sheep, Snake, Tiger; Chitinous - Devourer; Demonic - Oni;
  Fossilized - Raptor; Frosty - Snowman; Gelatinous - Ooze; Ghastly - Dream Rider; Igneous - Fire Imp;
  Imperial Guard Reinforcement Order - "3x Imperial Guard Allies"; Jadeite - Siege Turtle; Legionnaire
  Summoning Crystal - Legionnaire; Mercantile - Merchant; Mischievous - Grentch; Mysterious - one of
  twenty (entry 42); Mystical - Gaki; Shining Blade War Horn - "3x Shining Blade Allies"; Tengu Support
  Flare - "3x Angchu Tengu Allies"; Zaishen - one of Archer, Priest of Balthazar, Guild Lord, Avatar of
  Balthazar, Footman, Champion of Balthazar.
- **When it applies and how it ends**: 30 minutes (Igneous 60) "or until slain in combat". "Activating a
  summoning stone causes the player character to suffer from Summoning Sickness, which temporarily
  prevents them from using another summoning stone for 10 minutes."
- **How it stacks**: "There can only be one summoned ally in an instance at a time."
- **Limits**: "Most summoning stones can be used only once; however, there are two with infinite uses:
  the Igneous Summoning Stone and Legionnaire Summoning Crystal." Usable in explorable areas, missions
  and dungeons; "Summoning stones cannot be used during solo quests or Augury Rock; however, they can be
  used during Tihark Orchard."
- **Interactions**: "This ally will follow the summoner, similar to minions, but they almost never break
  off combat". "Summons are immune to the poisoned Swamp water in Kryta and Sulfurous Haze." "Summons are
  not infused." "Summons can gain levels."
- **Exceptions**: "Bug. Like other allies and miniatures, summons will remain stuck on the other side
  after the party has passed through a teleporter". "Bug. A Spirit of Restoration will resurrect
  creatures created via summoning stones." "Bug. In extremely rare circumstances, drops can be assigned
  to a summoned creature". "Bug. ... when using a summoning stone below a bridge, the summoned creature
  can sometimes spawn above it." "Anomaly. When dropped on the ground, non-crafted summoning stones do
  not emit the typical sparkle effect."

#### 38. Summoning Sickness

- **Pages**: `Summoning_Sickness.html`.
- **What it is**: "Skill. For 10 minutes, you are unable to use summoning stones."
- **When / ends**: "This skill is activated upon using a summoning stone." "This effect won't wear off
  from dying." `Igneous_Summoning_Stone.html`: "The ten minute "cooldown" debuff is removed upon changing
  zones".
- **Exceptions**: "The May 5, 2011 update changed the duration from 60 minutes to 10 minutes."

#### 39. Shining Blade War Horn

- **Pages**: `Shining_Blade_War_Horn.html`, `Shining_Blade_Ally.html` (met; not quoted beyond the list).
- **What it is**: "Double-click to summon 3 Shining Blade allies of your level that last for 30 minutes
  or until slain in combat. The War Horn and summoning stones can only be activated once every 10 minutes
  per character, and only one group of allies summoned from these items can be present in an instance at
  a time. This item can only be used in explorable areas."
- **What it reads**: chance: "Using this item will summon 3 random allies from the following list:
  Shining Blade Warrior, Shining Blade Ranger, Shining Blade Elementalist".
- **Effect**: Summoning Sickness. The summon table marks it "[verification requested]".

#### 40. Igneous Summoning Stone

- **Pages**: `Igneous_Summoning_Stone.html`.
- **What it is**: "Double-click to summon a Fire Imp of your level that lasts for 60 minutes or until
  slain in combat. ... This item has unlimited uses, cannot be used by level 20 characters, and can only
  be used in explorable areas."
- **What it reads**: level below 20.
- **Ends**: Sickness "removed upon changing zones". "The Imp is immune to Swamp Water."

#### 41. Legionnaire Summoning Crystal

- **Pages**: `Legionnaire_Summoning_Crystal.html`.
- **What it is**: "Double-click to summon an ally from the mists that lasts for 30 minutes or until slain
  in combat. ... This item costs 1 Skill Point to activate." Unlimited uses; "Cannot be traded."
- **Reads / changes**: costs 1 skill point per use; summons a Legionnaire.

#### 42. Imperial Guard Reinforcement Order, Tengu Support Flare, Mysterious Summoning Stone

- **Pages**: `Imperial_Guard_Reinforcement_Order.html`, `Tengu_Support_Flare.html`,
  `Mysterious_Summoning_Stone.html`.
- **What it changes**:
  - Reinforcement Order: "summon 3 Imperial Guard allies of your level that last for 30 minutes";
    random from Imperial Guard Warrior, Imperial Guard Ranger; "All Imperial Guard summons have 480
    health at level 20."
  - Tengu Support Flare: "summon 3 Tengu allies of your level that last for 30 minutes"; random from
    Angchu Warrior, Ranger, Monk, Necromancer, Mesmer, Elementalist, Assassin, Ritualist; "All Tengu
    summons have 480 health at level 20."
  - Mysterious Summoning Stone: "summon a random ally of your level"; from Juggernaut, Kveldulf, Restless
    Corpse, Devourer, Siege Turtle, Swarm of Bees, Snowman, Grentch, Crystal Spider, Crystal Guardian,
    Fire Imp, Ooze, Saltspray Dragon, Smoke Phantom, Oni, Raptor, White Rabbit, Gaki, Black Beast of
    Aaaaarrrrrrggghhh, Golem ("Restless Corpse, Swarm of Bees, Crystal Spider, Crystal Guardian,
    Saltspray Dragon, Smoke Phantom, White Rabbit, Black Beast" are "unique to this stone").
- **Limits**: once every 10 minutes per character; one group in an instance at a time.
- **Exceptions**: "Anomaly. The guards summoned by this item will trigger effects from skills affecting
  summoned creatures, such as Boon of Creation and Spirit's Gift."

### H. Tonics, disguises and costumes (only what they change on a body)

#### 43. Tonic (the item class)

- **Pages**: `Tonic.html` (= `Tonics.html`), `Party_Animal.html` (points only).
- **What it is**: "a type of consumable that activates a skill to change the appearance of a player's
  character."
- **What it changes**: appearance (a model per tonic). Non-monthly tonics, every row (tonic - model):
  Beetle Juice - Rain Beetle; Cottontail - Brown Rabbit / White Rabbit; Frosty - Snowman; Minutely Mad
  King - Miniature Mad King Thorn; Mischievous - Grentch; Mysterious - Varies; Sinister Automatonic -
  Sinister Golem; Spooky - Varies; Transmogrifier - Mad King's Steward; Yuletide - Unique (elf); Zaishen -
  Varies; Everlasting only: Avatar of Balthazar - Avatar of Balthazar; Balthazar's Champion - Champion of
  Balthazar; Henchman - Varies; Flame Sentinel - Lesser Flame Sentinel; Ghostly Hero - Ghostly Hero;
  Ghostly Priest - Ghostly Priest; Guild Lord - Guild Lord; Knight - Knight; Legionnaire - Legionnaire;
  Priest of Balthazar - Priest of Balthazar; Reindeer - Caribou / Kidnapped Reindeer / Rudi.
  Monthly tonics (month - tonic - model): January Cerebral - Asura; February Searing - Charr; March
  Abyssal - Abyssal; April Unseen - Mursaat; May Phantasmal - Rift Warden; June Automatonic - Golem; July
  Boreal - Norn; August Trapdoor - Armored Cave Spider; September Macabre - Awakened Head "(slightly
  different model)"; October Skeletonic - Hellhound; November Gelatinous - Ooze; December Abominable -
  Yeti.
  6th year (Birthday) everlasting tonics, by rarity: White - Acolyte Jin, Acolyte Sousuke, Dunkoro, Goren,
  Hayda, Kahmu, Livia, Margrid the Sly, Melonni, Morgahn, Norgu, Olias, Tahlkora, Vekk, Xandra, Zenmai;
  Purple - Anton, Jora, Koss, M.O.X., Master of Whispers, Ogden Stonehealer, Pyre Fierceshot, Queen
  Salma, Razah, Zhed Shadowhoof; Gold - Gwen, Keiran Thackeray, Miku, Shiro, Prince Rurik; Green -
  Destroyer, Kuunavang, Margonite, Slightly Mad King.
  Party Animal points: "Regular tonics can only be used once; each use adds 2 points towards the Party
  Animal title track, except for Minutely Mad King, Mysterious, Spooky, and Zaishen Tonics (which add 3,
  5, 25, and 3 points respectively)." "Everlasting tonics can be used an unlimited number of times but do
  not contribute to the title track."
- **When it applies and how it ends**: "If your character zones or changes districts, the tonic's effect
  ends." "Unlike the other tonics, 6th year birthday present tonic form effects don't wear off if the
  character dies." "Some cinematics will cause the 6th year birthday everlasting tonic effects to wear
  off." "If your character is moving when you activate a tonic, the transformation won't take place until
  your character stops or changes direction." Disguise durations: 50 minutes (entry 45).
- **How it stacks**: Tonic Tipsiness (entry 44); one disguise at a time (entry 48: "This item cannot be
  used if you are already disguised.").
- **Limits**: "The only tonics that can be used in explorable areas are the Birthday, Henchman, Minutely
  Mad King, Transmogrifier, Yuletide, and Zaishen varieties." "Tonics cannot be used in PvP outposts (with
  the exception of guild halls) nor arenas." Mysterious Tonic: "This item can only be used in a town or
  outpost."
- **Interactions**: "For many of the forms, emote animations are either different or do not activate."
  "Almost all tonics will perform an emote (typically of being knocked down) when using the "/Stand" emote
  while sitting." There are "65 different everlasting tonics in the game (20 white, 10 purple, 7 gold, and
  28 green)".
- **Exceptions**: "Bug. While tonics of the same type will stack, individual tonics may occasionally
  appear unstackable." (inventory stacking). "Prior to the October 18, 2012 update, a character could use
  a maximum of two tonics in each instance."

#### 44. Tonic Tipsiness

- **Pages**: `Tonic_Tipsiness.html`.
- **What it is**: "Skill. Too much tonic! You must wait before transforming again."
- **When it applies and how it ends**: "This effect is applied when using a tonic while already under the
  effects of another tonic. It lasts for 5 seconds after using a standard tonic and 30 seconds after using
  an everlasting tonic." (`Tonic.html`: "This effect prevents additional tonics being used while it is
  active.")
- **Interactions**: "This effect can be largely bypassed with Loose Magic. Loose Magic will instantly
  remove Tonic Tipsiness, allowing the player to consume tonics without the 5 second wait interval."
- **Exceptions**: `Tonic.html` says regular tonics "cause 5 seconds of Tonic Tipsiness" without the
  condition of already being under a tonic; the effect page states the condition.

#### 45. Disguised (the tonic effect) and the named tonic disguises

- **Pages**: `Disguised.html`, `Avatar_of_Sweetness.html`, `Avatar_of_Holiday_Cheer.html`,
  `Beetle_Metamorphosis.html`, `Sinister_Golem_Form.html`, `Yeti_Form.html`, `Snowman_Form.html`,
  `Transmogrifier_Tonic.html`, `Yuletide_Tonic.html`, `Zaishen_Tonic.html`, `Mysterious_Tonic.html`,
  `Minutely_Mad_King_Tonic.html`, `Everlasting_Gwen_Tonic.html`, `Everlasting_Henchman_Tonic.html`.
- **What it is**: "Disguise. Thanks to a tonic, you are disguised." "Most tonics apply this disguise
  effect although the appearance of the character is dependent on the tonic used."
- **What it changes**: appearance and the emote set only. Every named variant:
  - Avatar of Sweetness: "Disguise. For 50 minutes, you look like a servant of Mad King Thorn." "uses the
    female necromancer animations (e.g. emotes) regardless of the profession and gender".
  - Avatar of Holiday Cheer: "Disguise. For 50 minutes, you look like a Wintersday helper." "uses the male
    mesmer animations".
  - Beetle Metamorphosis: "Disguise. For 50 minutes, you look like a Rain Beetle." "character animations
    will be those of a Rollerbeetle Racer, and will use a special /dance emote."
  - Sinister Golem Form: "Disguise. For 50 minutes, you look like a Sinister Golem."
  - Yeti Form: "Disguise. For 50 minutes, you look like a Yeti." "/sit followed by /stand triggers Yeti's
    death animation."
  - Snowman Form: "Disguise. For 50 minutes, you look like a Snowman." "While walking backwards under the
    effects of this tonic, your character will moonwalk."
  - Minutely Mad King Tonic applies Disguised: "transforms the character into the miniature model of Mad
    King Thorn." "Warrior emotes can be used while in this disguise."
  - Historical forms (pages marked "removed or replaced"): Gwen Form, Archer Form, Guild Lord Form,
    Henchman Form, each "Disguise. For 50 minutes, you look like ..." with emote notes only.
  Which tonic gives which: "Transmogrifier Tonic and Yuletide Tonic still applies Avatar of Sweetness and
  Avatar of Holiday Cheer, respectively, instead of Disguised; however, Mysterious Tonic applies Disguised
  instead of Avatar of Sweetness or Avatar of Holiday Cheer." "Beetle Juice Tonic and Mysterious Tonic
  still applies Beetle Metamorphosis instead of Disguised." "Mysterious Tonic still applies Sinister Golem
  Form and Yeti Form instead of Disguised." "Oversized Tonic Warning still applies Avatar of Sweetness or
  Snowman Form instead of Disguised." Zaishen Tonic: "Double-click to transform yourself into a random
  form." (Archer, Avatar of Balthazar, Champion of Balthazar, Priest of Balthazar, Footman, Ghostly Hero,
  Guild Lord forms).
- **When it applies and how it ends**: "Has a duration of 50 minutes." Ends on zoning or changing
  districts (entry 43); Loose Magic cancels disguises (entry 50).
- **How it stacks**: one at a time; a tonic cannot be used while disguised (entry 48).
- **Interactions**: "This was added as part of the October 18, 2012 update to replace the buffs for most
  tonics in the game. (The historical content nav has a full list of the removed effects.)" Gwen Form:
  "Divine Aura doesn't work when using this disguise."
- **Exceptions**: "A character says "I am disguised as a Disguised" when calling the Disguised icon in
  their effects monitor." Snowman Form from Everlasting Frosty Tonic is "[verification requested]".
  None of these pages states a change to Health, Energy, attributes or skills; morale's page says a
  Yuletide disguise is one under which "the Morale Boost does not increase the health and energy"
  (entry 35).

#### 46. Oversized Tonic Warning

- **Pages**: `Oversized_Tonic_Warning.html`.
- **What it is**: "Skill. Notice! While in this area, certain tonics will convert you into a more festive
  appearance. Affected tonics are: Abominable, Automatonic, Phantasmal, and Sinister Automatonic."
- **What it changes**: "Affected tonic forms will be converted to Snowman Form if the player approaches
  either Avatar during the Wintersday finale from 2008 onward." "... converted to Avatar of Sweetness if
  the player approaches Mad King Thorn during the Halloween finale from 2009 onward."

#### 47. Random-form tonics: Mysterious Tonic and Zaishen Tonic

- **Pages**: `Mysterious_Tonic.html`, `Zaishen_Tonic.html`.
- **What it is**: both: "Double-click to transform yourself into a random form." Mysterious Tonic:
  "This item can only be used in a town or outpost."; Zaishen Tonic: "This item cannot be used in PvP."
- **What it reads**: chance (which form).
- **What it changes**: appearance. Zaishen Tonic "Transformations include Archer Form, Avatar of
  Balthazar Form, Champion of Balthazar Form, Priest of Balthazar Form, Footman Form, Ghostly Hero Form,
  Guild Lord Form". Mysterious Tonic gives Disguised, Beetle Metamorphosis, Sinister Golem Form or Yeti
  Form among others (entry 45). Party Animal points: Mysterious 5 ("the only item that contributes 5
  points"), Zaishen 3.
- **Exceptions**: "Along with Zaishen Tonic and Spooky Tonic (which also have random forms), this is one
  of the tonics without an everlasting tonic partner." The full random list for Mysterious Tonic is not
  on its page.

#### 48. Disguise (the skill type, as a body change)

- **Pages**: `Disguise.html` (= `Disguises.html`).
- **What it is**: "A disguise always changes the appearance of characters, using a new model, just as
  Forms." "There are two types of disguises, those that only changes appearance and those that also
  alters the abilities of characters into that of a different creature. The latter may involve new skill
  bars, max health, max energy, attributes, and energy regeneration." "A majority of disguises are
  obtained from Tonics."
- **What it changes**: model; for the second kind, skill bar, max Health, max Energy, attributes, energy
  regeneration (the page gives no numbers).
- **Interactions**: "Rearranging the alternative skills gained while disguised will rearrange your own
  skill bar once you exit that disguise." "Attempting to use a tonic whilst disguised will cause the
  message "This item cannot be used if you are already disguised." to be displayed." "Desert Wurm is
  labelled as a disguise, but functions like a form ... Inconsistently, Siege Devourer, which behaves
  similarly, is considered a form."
- **Exceptions**: "Bug. The Divine Halo, along with the effects from Lunatic Court Helm and Demonic Horns,
  can be seen while in a disguise."

#### 49. Costume

- **Pages**: `Costume.html` (= `Costumes.html`).
- **What it is**: "decorative items that are equipped into a character's costume slots to change their
  appearance. They are worn over a character's existing armor, and do not affect any stats."
- **What it changes**: appearance and walking sound only. "Costumes will never have an armor rating. They
  cannot be upgraded, using runes or insignias. They cannot be salvaged for materials. They cannot be
  displayed during PvP combat. They can be dyed." "Costume bodies, similarly to top and leg armor, do
  affect the sound you do while walking. Any costume body will override the sound of the armor if shown."
- **When**: worn in the costume slots (head and body).
- **Interactions**: "Costumes are not disguises: players keep their profession-based emotes and Divine
  Auras remain visible."

#### 50. Loose Magic (as it acts on consumable effects)

- **Pages**: `Loose_Magic.html`.
- **What it is**: "Environment Effect. While under the effects of Loose Magic, all skills will fail."
- **Interactions**: "The effect also cancels active enchantments, disguises, and The Chalice of
  Corruption." "Anomaly. Loose Magic only prevents skills with an activation time from being used from
  the skill bar; stances and tonics can still be used, although they will end immediately." (and entry 44
  on Tonic Tipsiness).

### I. Festive (party) items and party bonuses

#### 51. Festive item (party item)

- **Pages**: `Party_item.html`, `Festive_item.html`, `Party_Animal.html`.
- **What it is**: "Festive items are a type of consumable that can contribute to the Party Animal title
  track. They each create a visual effect on use: tonics change a character's appearance and fireworks
  generate a special animation."
- **What it changes**: Party Animal points and a visual. Table, every row (item - points): Bottle Rocket
  1; Champagne Popper 1; Ghost-in-the-Box 1; Snowman Summoner 1; Sparkler 1; Squash Serum 1; Beetle Juice
  Tonic 2; Cottontail Tonic 2; Frosty Tonic 2; Mischievous Tonic 2; Sinister Automatonic 2;
  Transmogrifier Tonic 2; Yuletide Tonic 2; Cerebral 2; Searing 2; Abyssal 2; Unseen 2; Phantasmal 2;
  Automatonic 2; Boreal 2; Trapdoor 2; Macabre 2; Skeletonic 2; Gelatinous 2; Abominable 2; Crate of
  Fireworks 3; Minutely Mad King Tonic 3; Zaishen Tonic 3; Mysterious Tonic 5; Disco Ball 7; Party
  Beacon 50; Spooky Tonic 25.
- **Limits**: "Each can be used within outposts/towns and/or guild halls, but only some can be used in
  explorable areas. They cannot be used in PvP outposts or areas with the exception of guild halls."
  "Using everlasting tonics or everlasting crates of fireworks does not add points towards this title."
- **Interactions** (the items that touch the world, not only a picture):
  - Ghost-in-the-Box (`Ghost-in-the-Box.html`): "There is an unmentioned 10 second cooldown between uses,
    introduced in the January 22, 2015 update." "This cooldown does not persist between instances."
    "opening this item will create a creature." "The creature is untargetable, named Boo!, and has a level
    of 0." "The creature is not considered as player created by skills such as Boon of Creation and
    Spirit's Gift". "The creature is considered a ghost, and will trigger Edge of Extinction accordingly
    upon death. The death of the creature triggers the energy gain of Soul Reaping."
  - Snowman Summoner (`Snowman_Summoner.html`): "Double-click to create a snowman." "Unlike the
    Ghost-in-the-Box, this item does not trigger the Soul Reaping attribute." "The summoned snowmen always
    face north."
  - Squash Serum (`Squash_Serum.html`): "creates a ghostly pumpkin head over the character's head."
    "Using multiple amounts of this item at once will be visible as the animations overlap." "This item
    cannot be used in PvP."
  - Party Beacon (`Party_Beacon.html`): skill "Party Mode"; "A Ray of Judgment-like animation appears ...
    for 5 seconds. ... the animation does not deal damage nor inflict burning to foes." "this can be used if
    there is already a fireworks display active in the district or guild hall." "Anomaly. Party Beacons
    can be used in explorable areas, although the description states they are for in-town use."
  - Party Time!: "Players were able to achieve double points towards this title with the buff Party Time!
    during the Farewell to Gaile event" (`Party_Animal.html`).

#### 52. Party Bonus (the effect type) and experience scrolls

- **Pages**: `Party_Bonus.html`, `Scroll.html`, `List_of_consumables.html`.
- **What it is**: "This type of skill is activated for the entire party by one member using the relevant
  consumable, with two exceptions (Party Mode and Party Time!)."
- **What it changes**, every row: Adventurer's Insight "(10 minutes.) Your party gains +50% XP from
  combat."; Berserker's Insight "Your party gains triple XP from combat. Ends if your party fails to kill
  a foe for 30 seconds."; Hero's Insight "(10 minutes.) Your party gains double XP from combat.";
  Hunter's Insight "Your party gains 175% XP from combat. Ends if your party fails to kill a boss for 5
  minutes."; Lightbringer's Insight "(10 minutes.) Your party gains triple XP from combat."; Party Mode
  "Ain't no time like party time."; Party Time! "(3 minutes.) Excellent! You gain double points towards
  the Party Animal title track when using festive items."; Rampager's Insight "Your party gains double XP
  from combat. Ends if your party fails to kill a foe for 30 seconds."; Slayer's Insight "Your party
  gains 250% XP from combat. Ends if your party fails to kill a boss for 5 minutes."
  List table (scroll - XP bonus - minutes): Adventurer's 150% 10; Berserker's 300% "0.5 +" ("Renews
  with any foe death that generates experience."); Hero's 200% 10; Hunter's 175% "5 ++" ("Renews with any
  boss death."); Rampager's 200% 0.5 (renews on foe death); Slayer's 250% 5 (renews on boss death);
  Lightbringer 300% 10.
- **When it applies and how it ends**: "The effect remains active until the duration expires, a new
  scroll is activated, or the party changes zones."
- **How it stacks**: "only one skill of the type can affect a creature at once. Should a new skill of the
  type be applied, the old is lost." "These skills have no other traits and effects from them cannot be
  removed." "Scrolls stack multiplicatively with Nightfall bounties and the hard mode experience bonus;
  however, the experience multiplier is capped at 350%."
- **Limits**: "These scrolls cannot be used in PvP; when you attempt to use them, you receive the message
  "This item cannot be used in competitive missions"." Combat experience cap 350% (entry 60).
- **Exceptions**: Adventurer's Insight is "+50% XP" on the skill page and "150%" / "1.5x" on the list
  and scroll pages (the same thing stated two ways).

### J. Other items used for an effect

#### 53. Alkar's Concoction

- **Pages**: `Alkar's_Concoction.html`, `Alkar's_Concoction_(item_effect).html`.
- **What it is**: "Double-click Alkar's Concoction to do 100 damage to nearby Destroyers."
- **What it reads**: Destroyers nearby: "Each player can use them once per minute, but only when
  Destroyers are nearby."
- **What it changes**: 100 damage to nearby Destroyers; puts the effect "Skill. You may only use Alkar's
  Concoction once every minute." "For 60 seconds after each use".
- **Interactions**: received from The Destroyer Challenge quest.

#### 54. Scroll of Resurrection

- **Pages**: `Scroll_of_Resurrection.html`.
- **What it is**: "Double-click to resurrect all dead party members within earshot at 25% Health and
  Energy. This item cannot be used in PvP."
- **Interactions**: "This can be used when affected by Frozen Soil." "Prior to the July 12, 2012 update,
  the affected party members were also teleported to the user but with zero energy."

#### 55. Star of Transference

- **Pages**: `Star_of_Transference.html`.
- **What it is**: "Double-click to gain a skill point." Crafting it costs a skill point; "its intended use
  is to transfer skill points between characters."

#### 56. Item spell (Ritualist skill type; not an inventory item)

- **Pages**: `Item_spell.html` (= `Item_spells.html`).
- **What it is**: "Skill type. An item spell is a skill that creates a bundle, represented by an urn,
  that is held in the caster's hands. They cause an effect while held and/or when dropped."
- **When it applies and how it ends**: "When the duration of an item spell ends or the holder dies or
  casts another item spell, the ashes being held will automatically drop and trigger its drop effect (if
  it has one)."
- **How it stacks**: `Effect_stacking.html`: "Characters can only hold one bundle at a time, so each new
  casting of an Item Spell causes the first urn to be dropped (triggering the when dropped effects)."
- **Limits**: "Ashes have similar characteristics as bundles, except holding ashes does not impose a 25%
  penalty to movement speed." "Only Ritualists have item spells."
- **What it changes**: the page lists 19 skills (Anguished Was Lingwah ... Vocal Was Sogolon); these are
  skills already in the skill census and are not repeated here.
- **Exceptions**: "Bug. If you die while holding ashes, your maximum energy will be treated as if you are
  still holding them. ... Both problems can be reset by dying again or rezoning."

#### 57. Jar of Healing Salve and Jar of Invigoration (world bundles, met)

- **Pages**: `Jar_of_Healing_Salve.html`, `Jar_of_Invigoration.html`.
- **What it is**: Healing Salve: "Picking up this this item offers no immediate effect, but when dropped
  heals adjacent creatures for 300 health each." "As with Heal Area, this will heal all adjacent allies
  and foes." Invigoration: "a bundle that will give all adjacent creatures 30 energy when dropped." "This
  item will not transport through one explorable area to another."
- **Note**: these are bundles found in the world, not inventory consumables.

### K. Rules met on the way

#### 58. Speed boost (as consumables reach it)

- **Pages**: `Speed_boost.html`.
- **What it is**: "A character's movement speed can be increased through the use of various skills, and
  occasionally by environmental effects or consumable items. Speed boosts can be stacked, but movement
  rate is capped at 34% faster than normal. The skills Burning Speed, Pious Haste, Junundu Tunnel and Dash
  break this rule".
- **Consumables**: "Some speed boost sweets can only be used in outposts/towns and cause Sugar Jolt or
  Sugar Rush. Birthday Cupcake, Blue/Green/Red Rock Candy, and Essence of Celerity provide speed boosts in
  PvE."
- **Interactions**: "The Nature Ritual, Muddy Terrain, is the only skill that negates speed boosts."
  "Aggro will be lost more quickly when a character has multiple effects on them that stack to the cap of
  34% vs when they have a single +33% effect".
- **Exceptions**: Sugar Jolt's 50% exceeds the 34% cap; `Effect_stacking.html` says "In most cases, this
  cap can be exceeded by a single source." The speed-boost page does not mention the Sugar Jolts.

#### 59. Drunk-dependent and form-ending rules for consumable effects (gathered)

- "Death and zoning do not affect your drunken level." (`Drunk.html`)
- Armor of Salvation, Essence of Celerity, Grail of Might: not ended by death; ended by travel to a new
  zone, "consistent with other consumables that do not provide Morale Boosts".
- Rock Candy Rushes: not ended by death, "unlike other effects gained from using a sweet."
- Lunar Blessing, Lucky Aura, Spiritual Possession: not ended by death, "unlike most other effects gained
  from using a consumable"; ended by mounting a Siege Devourer or Junundu, or Spirit Form.
- Skale Vigor: "The effect ends prematurely if you zone."
- Tonics: "If your character zones or changes districts, the tonic's effect ends."; Birthday tonic forms
  do not wear off on death.
- Summoning Sickness: not removed by dying; removed by changing zones (Igneous page).
- Yo Ho Ho: lost on death; drunkenness kept.
- Party Bonus: ends on zone change.

#### 60. Effect caps (as consumables reach them)

- **Pages**: `Effect_stacking.html`.
- The caps table, every row (property - positive - negative - notes): Attack speed +33% / -50% ("Effects
  that increase/decrease attack speed actually decrease/increase the time taken to attack, resulting in a
  significantly greater change than stated in skill descriptions."); Movement speed +34% / -50%; Chance to
  block or miss 100% ("Stacks multiplicatively. ..."); Healing -40%; Adrenaline gain +100% / -50%; Health
  or energy regeneration +10 / -10 ("These caps also apply to single effects (not just multiple
  sources)."); Recharge time -50% ("A single skill's effect can bypass this limit; item mods cannot stack
  beyond this limit."); Activation time +150% / -25% ("Fast Casting does not count toward this cap.");
  Armor rating +25 / 60 AR ("The positive cap is only applied to bonus armor. Core and special armor are
  uncapped. Negative bonus armor can only reduce your armor to 60, or to your core armor rating if that is
  below 60."); Attribute 20 / 0 ("These caps also apply to single effects (not just multiple sources). 21
  can be reached using weapons with a chance of boosting an attribute."); Damage multipliers (no value
  given); Projectile travel-speed +100% / -50%; Maximum health - / 1 ("The minimum cap also apply to
  single effects"); Condition duration - / 0s; Combat experience 350%.
- "Attack speed and movement speed stack multiplicatively. For example, a character affected by Flail and
  "Fall Back!" will have 89.1% movement speed rather than 100%." "Percentage modifiers stacking
  multiplicatively tend to be the rule rather than the exception (for example: healing, adrenaline gain,
  recharge time, and damage multipliers also)."

---

## Part 2 - in the model's terms

Route words: **lasting** = a lasting effect with standing changes whose source is the item (here
started on use, not on wearing); **clause** = a one-time action started by the use event; **flat** is
not met in this group (no consumable is a worn item's fixed number); **none** = a class page, a rule,
or a state with no single effect. Terms are from `config/flavors/Vanilla/World/skills/terms.json`.

1. Consumable (class) - none: a class of items, each item its own entry. Terms: kind:consumable;
   rule:usage_condition (not in PvP); `no term` "Consumables that grant a buff don't stack if used twice".
2. Consumable effect (class) - none: a list; each effect is its own entry. Terms:
   lasting_kind:consumable_effect; kind:consumable (carried as: skill | enchantment spell).
3. Consumable set - none: a player term for three items (entries 32-34). Terms: if:level_or_rank (title
   rank 3, for crafting).
4. Alcohol (drinks) - clause: each drink, on use, adds drunk levels and title points. Terms:
   when:on_use; do:title_points (title: `no term` "Drunkard"); change:named_state (drunk);
   rule:usage_condition; `no term` "raise the character's current level of drunkenness by the amount
   that drink represents".
5. Drunk (state) - lasting: a standing state that decays one level a minute. Terms:
   change:named_state (drunk); change:visual_effects; change:emotes_and_animations; do:say_message;
   if:drunk (read by Drunken Master, Dwarven Stability, Feel No Pain); ends:does_not_end (death,
   zoning); `no term` "5-tier system", "lose one level of drunkenness" one minute after a drink.
6. Yo Ho Ho and a Bottle of Grog - lasting: the effect shown while grog-drunk. Terms: kind:consumable;
   lasting_kind:consumable_effect; do:say_message; change:emotes_and_animations; ends:bearer_dies;
   change:effect_display (the drunk state is visible).
7. Battle Isle Iced Tea - clause. Terms: when:on_use; do:knock_down; to:you; do:title_points; ends:
   duration_elapses (five minutes).
8. Vial of Absinthe - clause. Terms: when:on_use; change:visual_effects; do:play_animation;
   rule:usage_condition (not in PvP or PvP outposts).
9. Sweet (class) - none: class page. Terms: rule:usage_condition (outposts | explorable areas);
   do:title_points (`no term` "Sweet Tooth"); `no term` "Spam-mable".
10. Sugar Rush / Sugar Jolt - lasting. Terms: kind:enchantment_spell (user: consumable);
    lasting_kind:enchantment; change:movement_speed (25% | 50%); ends:duration_elapses (2 | 3 | 5 | 10
    minutes); rule:usage_condition (in town); do:play_animation.
11. Candy Apple - lasting. Terms: lasting_kind:consumable_effect; change:maximum_health (+100);
    change:maximum_energy (+10); ends:duration_elapses (30 minutes); rule:usage_condition (explorable
    only, not PvP).
12. Birthday Cupcake - lasting. Terms: lasting_kind:consumable_effect; change:maximum_health (+100);
    change:maximum_energy (+10); change:movement_speed (25%); ends:duration_elapses (30 minutes);
    change:scripted_flag (Silver Vaettir spawn requirement).
13. Candy Corn - lasting. Terms: lasting_kind:consumable_effect; change:attribute_ranks (all, +1);
    applies_to:attributes (rule naming primary and secondary attributes); ends:duration_elapses.
14. Golden Egg - lasting. Terms: as Candy Corn; plus do:title_points (`no term` "Treasure Hunter", on
    pick-up).
15. Pie Induced Ecstasy - lasting. Terms: lasting_kind:consumable_effect; change:attack_speed (25%);
    change:activation_time (15%); ends:duration_elapses.
16. Rock Candy Rushes - lasting. Terms: lasting_kind:consumable_effect; change:movement_speed;
    change:attack_speed; change:activation_time; ends:duration_elapses; ends:does_not_end (death).
17. Well-Supplied - lasting. Terms: lasting_kind:consumable_effect; change:armor (+5);
    change:health_regeneration (+1); ends:duration_elapses.
18. Honeycomb, Rainbow Candy Cane - clause. Terms: when:on_use; do:morale_boost; to:allies_around_you
    (who: party members, area: the whole party); rule:usage_condition (`no term` "cannot be consumed if
    every party member has 10% Morale Boost"); `no term` "does not cause skills to instantly recharge".
19. Pumpkin Cookie - clause. Terms: when:on_use; do:morale_boost; to:you; rule:usage_condition (not at
    10%).
20. Peppermint Candy Cane - clause. Terms: when:on_use; do:remove_death_penalty; to:you;
    rule:usage_condition (`no term` "cannot be consumed when you don't have Death Penalty").
21. Wintergreen / Refined Jelly / Shining Blade Rations - clause. Terms: when:on_use;
    do:remove_death_penalty (`no term` "15%"); to:you; rule:usage_condition.
22. Drake Skin - lasting. Terms: lasting_kind:consumable_effect; change:armor (+5, against: physical per
    the bug note); ends:duration_elapses.
23. Skale Vigor - lasting. Terms: lasting_kind:consumable_effect; change:health_regeneration (+1);
    ends:duration_elapses; ends:zoning.
24. Pahnai Salad - lasting. Terms: lasting_kind:consumable_effect; change:maximum_health (+20);
    change:visual_effects; ends:duration_elapses.
25. Lunar Fortune - clause: a random outcome on use. Terms: when:on_use; if:chance (random);
    do:gain_random_bonus; do:put_lasting_effect (Lucky Aura | Lunar Blessing | Spiritual Possession);
    do:inventory_item; do:say_message; rule:usage_condition (explorable area).
26. Lunar Blessing / Lucky Aura / Spiritual Possession - lasting. Terms: lasting_kind:consumable_effect;
    change:attribute_ranks (+1, Lunar Blessing); change:scripted_flag (Lucky Aura, Silver Vaettir);
    change:visual_effects and do:say_message (Spiritual Possession); ends:leaves_area_or_range (named
    area); ends:mount_or_transform (mount, Spirit Form); ends:does_not_end (death).
27. Four-Leaf Clover - clause. Terms: when:on_use; if:chance; do:remove_death_penalty (`no term` "5%-15%");
    to:allies_around_you (party); do:title_points (`no term` "Lucky", 4 points if 15%).
28. Elixir of Valor - clause. Terms: when:on_use; do:morale_boost (10%); to:allies_around_you (party).
29. Seal of the Dragon Empire - clause. Terms: when:on_use; do:morale_boost; do:recharge_skill (all);
    to:you; rule:usage_condition (not at 10%).
30. Powerstone of Courage - clause. Terms: when:on_use; do:remove_death_penalty; do:morale_boost;
    do:recharge_skill (all); to:allies_around_you (party).
31. Oath of Purity - clause. Terms: when:on_use; do:remove_death_penalty (`no term` "15%");
    to:allies_around_you (party).
32. Armor of Salvation - lasting. Terms: lasting_kind:consumable_effect; to:allies_around_you (party);
    change:armor (+10); change:health_regeneration (+1); change:damage_taken (-5) or do:reduce_incoming_damage
    (reduce); change:damage_taken (from: critical hits) with `no term` "immunity to 50% of critical hits";
    ends:duration_elapses; ends:zoning; ends:does_not_end (death); `no term` "applied ... after armor
    calculation" (order of calculation).
33. Essence of Celerity - lasting. Terms: lasting_kind:consumable_effect; to:allies_around_you (party);
    change:movement_speed; change:attack_speed; change:activation_time; change:recharge (20%);
    ends:duration_elapses; ends:zoning; ends:does_not_end (death).
34. Grail of Might - lasting. Terms: lasting_kind:consumable_effect; to:allies_around_you (party);
    change:maximum_health; change:maximum_energy; change:attribute_ranks; applies_to:attributes;
    ends:duration_elapses; ends:zoning; ends:does_not_end (death).
35. Morale Boost - none: a character-wide scale that many sources move, not one item's effect. Terms:
    do:morale_boost; do:recharge_skill; change:modifiers_apply (Morale Boost, under a form or disguise);
    `no term` "capped at +10%", "remain until the party enters an outpost", "not applied to energy or
    health from equipped armor or weapon sets".
36. Death Penalty - none: same scale, negative side. Terms: do:death_penalty; do:remove_death_penalty;
    change:death_consequences; `no term` "If the boost amount is greater than the penalty, the difference
    is added as a Morale Boost", "75 experience will remove 1% DP".
37. Summoning stone (class) - clause: on use, creates an ally and puts Summoning Sickness. Terms:
    when:on_use; do:summon_creature; lasting_kind:summoned_creature; ends:creature_lifetime_elapses (30
    | 60 minutes); rule:summon_limit (`no term` "one summoned ally in an instance"); if:level_or_rank
    (ally at the user's level); rule:usage_condition (explorable, not solo quests); to:you.
38. Summoning Sickness - lasting. Terms: lasting_kind:consumable_effect; change:item_use (summoning
    stones); ends:duration_elapses (10 minutes); ends:does_not_end (death); ends:zoning (per the Igneous
    page).
39. Shining Blade War Horn - clause. Terms: as 37; if:chance (random of three); do:summon_creature (3).
40. Igneous Summoning Stone - clause. Terms: as 37; rule:usage_condition (`no term` "cannot be used by
    level 20 characters"); `no term` "unlimited uses".
41. Legionnaire Summoning Crystal - clause. Terms: as 37; `no term` "costs 1 Skill Point to activate".
42. Reinforcement Order / Tengu Flare / Mysterious Stone - clause. Terms: as 37; if:chance (random).
43. Tonic (class) - clause: on use, puts a disguise. Terms: when:on_use; do:transform;
    do:put_lasting_effect (Disguised or a named disguise); do:title_points (`no term` "Party Animal");
    rule:usage_condition (town | explorable for named kinds; not PvP outposts or arenas); `no term`
    "won't take place until your character stops or changes direction".
44. Tonic Tipsiness - lasting. Terms: lasting_kind:consumable_effect; change:item_use (tonics);
    ends:duration_elapses (5 | 30 seconds); ends:removed (remover: Loose Magic).
45. Disguised and named tonic disguises - lasting. Terms: kind:disguise (source: tonic);
    lasting_kind:disguise; change:appearance; change:emotes_and_animations; when:emote (the /sit, /stand,
    walking-backwards animations); ends:duration_elapses (50 minutes); ends:zoning; ends:removed (Loose
    Magic); ends:does_not_end (death, birthday tonics); change:item_use (no tonic while disguised).
46. Oversized Tonic Warning - lasting (an area effect that rewrites a tonic's result). Terms:
    when:in_area; applies_to:items (tonics: Abominable, Automatonic, Phantasmal, Sinister Automatonic);
    if:proximity_to_creature (named creature: an Avatar, Mad King Thorn); do:transform.
47. Mysterious / Zaishen Tonic - clause. Terms: when:on_use; if:chance (random); do:transform (into: a
    named form); do:put_lasting_effect; rule:usage_condition (town or outpost | not PvP).
48. Disguise (skill type) - none: a type page. Terms: kind:disguise; lasting_kind:disguise;
    change:appearance; change:skill_set; change:maximum_health; change:maximum_energy;
    change:attribute_ranks; change:energy_regeneration.
49. Costume - none of the three: worn, but changes no number; appearance only. Terms: change:appearance;
    `no term` "costume slots", "override the sound of the armor".
50. Loose Magic - none here (an environment effect, its own group). Terms: kind:environment_effect;
    do:remove_enchantment; do:leave_disguise (all); ends:removed (remover: Loose Magic) on Tonic
    Tipsiness.
51. Festive items - clause: on use, a visual and title points; two create a creature. Terms:
    when:on_use; do:play_animation; do:title_points (`no term` "Party Animal"); do:summon_creature
    (Ghost-in-the-Box "Boo!", Snowman Summoner); rule:use_limit (`no term` "10 second cooldown" for
    Ghost-in-the-Box); do:put_lasting_effect (Party Mode).
52. Party Bonus / XP scrolls - lasting. Terms: kind:party_bonus; lasting_kind:party_bonus;
    when:item_used (Scroll of Insight); change:experience; applies_to:combat_xp; to:allies_around_you
    (party); ends:duration_elapses; ends:party_fails_to_kill; ends:zoning; ends:replaced_or_recast
    (reapply); `no term` "effects from them cannot be removed", "renews with any foe death".
53. Alkar's Concoction - clause, then a lasting lockout. Terms: when:on_use; if:proximity_to_creature
    (Destroyers nearby); do:deal_damage (100); to:creatures_of_a_kind (Destroyers); rule:use_limit (once
    per minute); lasting_kind:consumable_effect; ends:duration_elapses (60 seconds).
54. Scroll of Resurrection - clause. Terms: when:on_use; do:resurrect (Health, Energy 25%); to:dead_allies
    (all dead party members in earshot).
55. Star of Transference - clause. Terms: when:on_use; `no term` "gain a skill point".
56. Item spell - none: a Ritualist skill type already in the skill census. Terms: kind:item_spell;
    lasting_kind:item_spell; when:bundle_dropped; ends:bundle_dropped; ends:replaced_or_recast.
57. Jars (world bundles) - none: not inventory consumables. Terms: kind:bundle; when:bundle_dropped;
    do:heal; do:gain_energy; to:creatures_any_side.
58. Speed boost - none: a cap rule. Terms: change:movement_speed; applies_to:speed_boosts; `no term`
    "capped at 34% faster than normal".
59. Ending rules (gathered) - none: a summary of entries above. Terms: ends:zoning; ends:bearer_dies;
    ends:does_not_end; ends:mount_or_transform.
60. Effect caps - none: a rule. Terms: `no term` for every cap ("Armor rating +25", "Movement speed
    +34%", "Attack speed +33%", "Activation time -25%", "Recharge time -50%", "Attribute 20", "Combat
    experience 350%"); `no term` "stack multiplicatively".

Count by route (60 entries): flat 0; lasting 22 (5, 6, 10, 11, 12, 13, 14, 15, 16, 17, 22, 23, 24,
26, 32, 33, 34, 38, 44, 45, 46, 52); clause 24 (4, 7, 8, 18, 19, 20, 21, 25, 27, 28, 29, 30, 31, 37,
39, 40, 41, 42, 43, 47, 51, 53, 54, 55; 53 also puts a lasting lockout); none 14 (1, 2, 3, 9, 35, 36,
48, 49, 50, 56, 57, 58, 59, 60).

---

## Cross-cutting rules

- **Use**: "All consumables require the player to double-click the icon to activate." Most are single
  use and stack in the inventory; kits are multi-use; everlasting items are unlimited (`Consumable.html`).
- **Where**: "Consumables cannot be used in PvP." Exceptions: alcohol ("can be used in PvP (except for
  the ones with a visual effect, like Absinthe)"). Town sweets only in towns/outposts; combat sweets only
  in explorable areas (`Sweet.html`). Tonics: only six kinds in explorable areas (`Tonic.html`).
  Summoning stones in explorable areas, missions, dungeons, not solo quests or Augury Rock.
- **Refusals before use**: an item that would do nothing refuses to be consumed: DP removers without
  DP; morale items at 10% (self, or "every party member" for party items); tonic while disguised ("This
  item cannot be used if you are already disguised."); tonic under Tonic Tipsiness; summoning stone under
  Summoning Sickness; Alkar's Concoction without Destroyers nearby or within the minute.
- **Same buff twice**: "Consumables that grant a buff don't stack if used twice." (`Consumable.html`);
  the pages do not say whether the timer renews. The Sweet table's "Spam-mable" column is "y" for every
  timed sweet, undefined.
- **Different buffs stack**: Lunar Blessing + Candy Corn + Golden Egg + Grail of Might = "+4 bonus in
  total" (`Lunar_Blessing.html`), so attribute consumables of different names add. Party bonuses do
  not: one at a time, the new one replaces the old (`Party_Bonus.html`).
- **Death**: "most other effects gained from using a consumable" end on death; the named exceptions are
  Armor of Salvation, Essence of Celerity, Grail of Might, the three Rock Candy Rushes, Lunar Blessing,
  Lucky Aura, Spiritual Possession, Summoning Sickness, the birthday tonic forms, and the drunk level.
  The conset pages tie this to morale: "This is consistent with other consumables that do not provide
  Morale Boosts." (the wiki does not explain the link).
- **Zoning**: ends the conset effects, Skale Vigor, tonic disguises, party bonuses and (by the Igneous
  page) Summoning Sickness; does not end drunkenness; Lunar Blessing and Spiritual Possession end on
  leaving their area. Morale Boost and Death Penalty "remain until the party enters an outpost".
- **Forms end consumable effects**: Lunar effects end on mounting a Siege Devourer or Junundu or on
  Spirit Form; under a form or disguise that changes max Health, max Energy and the skill bar, Morale
  Boost changes no Health or Energy (`Morale_boost.html`).
- **Order of calculation**: Armor of Salvation's -5 "is applied before any skill effects take place, but
  after armor calculation (including armor boosts from skills)". Powerstone of Courage removes DP before
  adding morale; morale greater than DP leaves the difference as a boost.
- **Caps** (`Effect_stacking.html`): bonus armour +25 ("Armor of Salvation is included in the +25 armor
  cap"); movement +34%; attack speed +33%; activation -25%; recharge -50% ("item mods cannot stack beyond
  this limit"); attribute 20; regeneration +10; combat experience 350%; morale +10%; DP -60%. Speed and
  most percentages stack multiplicatively; "In most cases, this cap can be exceeded by a single source."
- **Attribute consumables** raise only "the primary profession's primary attribute and primary and
  secondary profession's secondary attributes", not attributes from blessings or Seven Weapons Stance.
- **Weapon set swap**: not met on these pages.

## Pages met and not read

Drunkard (read for points only), Sweet_Tooth (points only), Party_Animal (points only), Festive_item
(table only, it repeats Party_item), Shining_Blade_Ally (fetched, not quoted), Troll Unguent, Dash,
Drunken Master, Dwarven Stability, Feel No Pain, Silver Vaettir, Dwarven Raider, Journey to the North,
Spirit Form, Siege Devourer, Junundu, Desert Wurm, Seven Weapons Stance, Frozen Soil, Sulfurous Haze,
Swamp water, Spirit of Restoration, Boon of Creation, Spirit's Gift, Edge of Extinction, Soul Reaping,
Agent of the Mad King, Sugar Rush (Agent of the Mad King), Combat Costume, Costume Brawl, Polymock forms,
Corsair (disguise), every Everlasting tonic page other than Gwen and Henchman, every summoned ally page
(Juggernaut, Kveldulf, Fire Imp, Legionnaire, Merchant, ...), every alcohol item page other than Bottle of
Grog, Battle Isle Iced Tea and Vial of Absinthe, Zaishen tonic form pages other than Archer and Guild
Lord, Crate of Fireworks, Disco Ball, Bottle Rocket, Champagne Popper, Sparkler, Spooky Tonic, Present,
Dye, Kit (identification and salvage), Skill tome, Passage scrolls, Incubator Kit, Treasure Hunter,
Lucky (title), Drunkard history, Death Penalty removal (a section link), Attack speed, Armor calculation,
Morale Shrine, Consumable crafter pages, Party Time!, Party Mode, Henchman Skill Bar Contest.

## Pages asked for that could not be found

- `Summoning_stone` - found as `Summoning_stone.html` (lower-case s).
- `Lunar_Fortunes` - not a file; found as `Lunar_Fortune.html` and `Lunar_Fortune.1.html`.
- `Rainbow_Candy` - not a file; the item is `Rainbow_Candy_Cane.html`.
- `Morale_boost items` - no such page; the items are listed on `Morale_boost.html`.
- `Consumable_effect` for Candy Apple: `Candy_Apple_(item_effect).html` in the scrape is a wiki
  maintenance page with no content; `Candy_Apple_(skill).html` was read instead.
- `Sweet` was found as `Sweet.html`; `Party_item` as `Party_item.html`.
- No page asked for is missing from the scrape.
