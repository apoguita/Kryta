# World inventory: drops, loot and chests

Group: DROPS, LOOT AND CHESTS. Read from the scrape of the Guild Wars Wiki
(`frenkey-derp/scraped_wiki`, `pages/`), following `BRIEF.md`. Facts only; this file designs nothing
and recommends nothing.

Two notes on reading the scrape, which apply to every quote below:

- The scrape strips the gold and platinum coin icons. A number that stood beside an icon is quoted
  as the scrape gives it; where the unit matters, the bracket says which icon the page's own text
  implies (for example the Gold page: "1000 [gold] equals 1 [platinum]"). Where two table cells ran
  together in the scrape (the Rare_material "Artisan cost" column), the run-together text is quoted
  and marked.
- En dashes in ranges ("25-100") are written as `-`; the numbers are unchanged.

---

## Part 1 - the inventory

### 1. Foe drop (what a dying foe leaves)

- **Pages:** `Drop.html` (also reached as `Drops.html`, `Loot.html`), `Item.html`, `Trophy.html`
  (`Collectible_drop.html`), `Boss.html`.
- **What it is:** "A drop or loot is anything that falls from a creature that dies in PvE, from a
  chest, or from a present." Inventory items "are usually found as a drop, from a dead foe in PvE or a
  chest ... which is assigned to one player" (Item).
- **What starts it:** a foe dies in PvE.
- **What it reads:** whether the foe is a boss; whether a special event is running; whether the foe
  had been resurrected; the party (for assignment, entry 3); hard mode (entry 31); loot scaling
  (entry 6); favor of the gods (entry 32).
- **What it changes:** places items and/or a pile of gold on the ground. Counts, quoted:
  - "Non-boss foes usually drop a single item or pile of gold, while bosses can drop up to four items
    and a pile of gold."
  - "In addition, seasonal items can also drop from foes (including charmable animals and practice
    targets) during special events (e.g. a non-boss foe can drop a single item and a seasonal item at
    the same time)."
  - "Items dropped by foes are assigned to a single ally and gold coin drops are unassigned."
  - Trophies: "Trophies are only dropped singly by non-boss foes, while bosses can drop stacks of up
    to three trophies."
- **Who it belongs to:** the copy of the map (the item on the ground), assigned to one party member.
- **How long it lasts:** the page does not say how long an item stays on the ground; the assignment
  lasts ten minutes (entry 3).
- **Interactions:**
  - "Occasionally an NPC foe will be seen carrying an item not standard for them and when killed they
    have a chance to drop that item. Observed easily with non-human foes like dryders who can be seen
    carrying focus items on one of their legs which is non-standard."
  - "When active, Favor of the Gods increases the drop rate of rare items."
  - "Foes that have been resurrected (such as Roaring Ethers) do not drop items nor gold when killed."
  - Loot scaling and the anti-farm code (entries 6, 7).
- **Exceptions and doubt:**
  - "Some players believe that the drop rate is lower if an entire mob of enemies is killed at the
    same time, but there is little published evidence to support this (see Anti-farm code for
    details and other theories)."
  - "Anomaly. Occasionally players may observe a drop animation for a drop assigned to heroes,
    henchmen, or other NPCs. These drops do not appear as a bundle on the map and cannot be picked up
    nor highlighted."
  - "Sometimes you may find an unassigned item lying on the ground, such as a Red Iris Flower, they are
    randomly spawned at predesignated locations upon a party member arrival." (Item)
- **Ledger:** E19 ("Bosses ... drop better loot") agrees. No rule states foe drop counts.

### 2. Boss loot

- **Pages:** `Boss.html`, `Drop.html`, `Trophy.html`, `Passage_Scroll.html` (`Scroll.html`),
  `Skill_tome.html`, `Hard_mode.html`, `Item_rarity.html`, `Green_item.html`.
- **What it is:** the larger and better drop of a boss.
- **What starts it:** a boss dies.
- **What it reads:** the boss trait; hard mode; the boss's profession (tomes); the boss's own unique
  item.
- **What it changes:**
  - "A boss usually drops up to four times more and better loot than non-boss creatures. Notably,
    bosses drop experience scrolls (excluding Scroll of the Lightbringer), Elite Skill Tomes (in Hard
    mode), and many also drop their own unique item." (Boss)
  - "bosses can drop up to four items and a pile of gold" (Drop); "bosses can drop stacks of up to
    three trophies" (Trophy).
  - Common XP scrolls "are available as loot from bosses"; rare XP scrolls "are available as loot
    from bosses, from certain collectors, and from rare scroll traders" (Passage_Scroll).
  - Passage scrolls to the Fissure of Woe and the Underworld: "With the exception of the Fissure of
    Woe and the Underworld, Passage Scrolls to the Fissure of Woe and the Underworld can drop from
    bosses only in hard mode." (Hard_mode)
  - Tomes: "Creatures (one tome per creature, Hard mode only)": tomes from "Non-boss foes of
    corresponding profession", elite tomes from "Bosses of the corresponding profession"
    (Skill_tome).
  - Unique items are "Generally obtained as loot from bosses, although some non-boss monsters can drop
    unique items." (Item_rarity)
- **Also on the death of a boss (same page, not loot):** "Killing a boss yields twice the experience
  compared to non-bosses of the same level." "The party receives a +2% Morale Boost and all skills are
  instantly recharged." "Boss corpses persist indefinitely".
- **Who it belongs to:** the copy of the map; items assigned as in entry 3.
- **How long:** the page does not say.
- **Interactions:** "Several blessings (e.g. Blessing of the Kurzicks, Boss Bounty, and Insect Hunt),
  scrolls (i.e. Scroll of Hunter's Insight and Scroll of Slayer's Insight) will grant more benefit or
  extend their duration upon killing a boss." Signet of Capture on the corpse.
- **Exceptions:** "Most bosses in Prophecies share spawning locations with other bosses - you might
  have to rezone several times to find a specific boss." Boss allies: "When they die, the party
  receives a standard morale boost and you can capture their skills" (the page does not say whether
  they drop).
- **Ledger:** E19 and E109 (+2 morale to every party member on a boss death) agree.

### 3. Item assignment, and when an item becomes free

- **Pages:** `Assign.html`, `Drop.html`, `Chest.html`, `Item.html`.
- **What it is:** "Items (other than gold coins and quest items) that drop from foes in PvE are
  randomly assigned to a specific party member, including henchmen and heroes."
- **What starts it:** an item drops from a foe or a chest.
- **What it reads:** the party members (players, heroes, henchmen) and allied NPCs that took part;
  for chests, who opened the chest, or (unlocked chests) who is "within compass range".
- **What it changes:**
  - "The chance of being assigned any one drop is equal for each party member; for example, if you
    venture out with three henchmen, an average 25% of dropped items will be assigned to you."
  - "Assigned items can only be collected by the owning player, and unassigned items can be collected
    by any player."
  - "Item assignments made to player characters last either for ten minutes, until the owning
    character leaves the instance, or until the item is picked up, whichever comes first. When the
    assignment expires, the item is up for grabs." Drop: "Unclaimed drops become unassigned after ten
    minutes or if the assigned character leaves the area; unassigned drops can be picked up by
    anyone."
  - "Items randomly assigned to a henchman or hero are functionally nonexistent as they do not
    actually appear in the game world." Drop: "Drops assigned to heroes, henchmen, and other NPCs are
    invisible."
  - Display: "When you hover over an item with the mouse, the item's detail box will specify the
    item's owner, if it has one. If an item is assigned to another player, its name does not
    automatically display on the nearby ground and the text is gray instead of white."
  - Chests: "Items that drop from a locked chest and some unlocked chests are assigned to the player
    who opened it. Assignable items that come out of other unlocked chests are assigned to a random
    party member." Drop: "Those chests that do not require a key (e.g. Wreckage or those that spawn
    after completing quests in the Fissure of Woe or the Underworld) will randomly assign their drops;
    this does not include dungeon chests, hidden treasures, and treasures."
- **Who it belongs to:** one party member (or an allied NPC), for the item in the copy of the map.
- **How long:** ten minutes, or until the owner leaves the instance, or until picked up.
- **Interactions:**
  - "Hotkeys which select or cycle through nearby objects always ignore items currently assigned to
    other players."
  - "If an allied NPC that is not a member of the party (such as Prince Rurik and Vabbian Guard)
    assist in killing the foe, they also have a chance of being assigned any drops, similar to
    henchmen and heroes."
  - Gold coins and quest items are not assigned (entries 4, 44). Map pieces "are never assigned"
    (entry 36).
  - Golden Egg: "A player picking up an egg assigned to them also receives 1 point towards the
    Treasure Hunter title." (Golden_Egg)
- **Exceptions:** "Bug. On very rare occasions, one character will get two drops from a chest while
  another in the party will get none. Most often seen with stackable items, like tomes." (Drop; also
  Chest.)
- **Ledger:** E48 ("`309` reserves a ground item for a player: item id, owner (u16) and seconds
  (f32). The client owns the countdown timer and the server sends only the start; `345 Pickup` also
  ends the reservation") is the wire for this; it agrees in kind (an owner and a timed reservation)
  and the wiki gives the length, ten minutes. E48's open question (whether the timer is the only end)
  is answered by the wiki: pickup and the owner leaving the instance also end it. R115/R116 speak of
  an item a player drops (entry 41), not a foe drop; they do not conflict.

### 4. Gold coin drops and how gold is shared

- **Pages:** `Drop.html`, `Gold.html` (title "Currency"; same as `Money.html`), `Assign.html`,
  `Henchmen.html`.
- **What it is:** gold falls as "Gold Coin(s)" and is shared out when picked up.
- **What starts it:** a foe dies (or a chest is opened) and the drop is gold; then a character picks
  it up.
- **What it reads:** party membership at pickup.
- **What it changes:**
  - "gold coin drops are unassigned." (Drop)
  - "Gold is not distributed until a character picks it up, after which it is evenly divided among
    party members (the amount assigned to heroes and henchmen is removed from the game)." (Drop)
  - "Gold Coins dropped by enemies in an explorable area are not assigned; anyone can pick them up,
    and the cash is divided among party members (including henchmen and Heroes)." (Gold)
  - Henchmen "also take their share of any gold and items you find on your adventures (Although items
    which drop for them do not appear)." (Henchmen)
  - Limits (Gold): "1000 [gold] equals 1 [platinum]. A Vault box can hold up to 1000 [platinum], and
    each character can hold up to 100 [platinum] in their inventory." "The maximum amount of gold an
    account can store is 4600 [platinum]. 1000 [platinum] in storage. 100 [platinum] on each of 36
    characters".
- **Who it belongs to:** the coins on the ground belong to the copy of the map; the gold, once picked
  up, to each party member's character.
- **How long:** the page does not say how long coins stay on the ground.
- **Interactions:** "Any unclaimed gold will be lost." (Unclaimed_Items, entry 39). Hidden Treasure
  and Treasure gold go straight to the inventory and are not shared (entries 29, 30).
- **Exceptions:** none stated.
- **Ledger:** E9 (100 platinum per character, 1000 platinum in the vault) agrees. E56 (client limits
  "100 000 character gold, 1 000 000 storage gold") agrees. E49 (gold dropped by a player becomes a
  new item record and ground agent; pickup adds it back) is the player-drop wire and does not speak of
  the party split.

### 5. Party size and drops: heroes, henchmen and allied NPCs

- **Pages:** `Assign.html`, `Henchmen.html`, `Drop.html`, `Anti-farm_code.html`, `Chest.html`,
  `Farming.html`.
- **What it is:** heroes, henchmen and helping allied NPCs take shares of item drops and gold.
- **What starts it:** each foe drop (items), each gold pickup (gold).
- **What it reads:** the number of party members; allied NPCs that "assist in killing the foe".
- **What it changes:** an equal chance per member ("if you venture out with three henchmen, an average
  25% of dropped items will be assigned to you"); hero/henchman shares vanish (entries 3, 4).
  Henchmen: "Remember that henchman [sic] take their share of the spoils of each mission, including
  experience points and loot." Total drop count by party size: "Farming alone will yield fewer total
  items than farming with a full party, though more items per individual character."
  (Anti-farm_code, "Official facts")
- **Who it belongs to:** the party.
- **How long:** per drop.
- **Interactions:** for unlocked chests that assign randomly, "To ensure that drops are assigned to a
  player character, flag any henchmen and heroes out of compass range before opening it." (Chest).
  Group farming: "the drops are shared among the entire group rather than just one person" and "the
  end chest or vanquish reward are not divided among party members" (Farming).
- **Exceptions:** none beyond entry 3.
- **Ledger:** no R or E number on drop shares.

### 6. Loot scaling

- **Pages:** `Loot_scaling.html`, `Anti-farm_code.html`, `Farming.html`, `Seasonal_item.html`.
- **What it is:** "The number of drops you get are scaled to your party size and to the speed at
  which enemies are killed." "introduced in the April 20, 2007 game update."
- **What starts it:** every foe drop.
- **What it reads:** party size; the speed of kills.
- **What it changes:** "The following are affected by loot scaling: Common (white) items; Gold". "The
  following are exempt from loot scaling: Skill Tomes; Scrolls; Dye; Rare materials, such as
  Ectoplasm; Gemstones from the Domain of Anguish; All other rare (gold) items; All unique (green)
  items; Special event items". Farming's list is the same: "Skill tomes; Scrolls; Dye; Rare crafting
  materials, such as Glob of Ectoplasm or Obsidian Shard; Gemstones from the Domain of Anguish; All
  other rare (gold) items like Icy Dragon Swords; All unique (green) items; Special event items".
  Anti-farm_code "Official facts": "Certain items are not affected: Skill tomes, Scrolls, Dye, Rare
  materials, All rare (gold colored) items, All unique (green) items, Special event items".
- **Who it belongs to:** the party in the copy of the map.
- **How long:** the page does not say.
- **Interactions:** "Seasonal items that drop from PvE foes are exempt from loot scaling, and can be
  solo-farmed very effectively." (Seasonal_item)
- **Exceptions and doubt:** "Warning: Key elements of this article are incomplete." The page gives no
  numbers or formula; it points to "Anti-farm code for specifics about the implementation of loot
  scaling". Note the Loot_scaling page also says "For the mechanic that reduces the quality of
  treasure, see Treasure#Notes" (entry 30).
- **Ledger:** none.

### 7. Anti-farm code

- **Pages:** `Anti-farm_code.html`, `Hidden_Stash.html`, `Treasure.html`.
- **What it is:** "the part of Guild Wars software used to reduce the benefits of repeatedly farming
  a single location, quest, or other objective. ANet has published few details about how it works".
- **What starts it:** foe kills in a copy of a map.
- **What it reads:** (as tested by players) time since entry and number of kills.
- **What it changes, by the page's own grading:**
  - Official: "Farming alone will yield fewer total items than farming with a full party, though more
    items per individual character." The exempt list (entry 6). "Repeated map entry does not reduce
    loot (source)."
  - Accepted (player tests): "The drop rate from the first foes killed in the area is less than
    normal; after several kills, the rate returns to normal." "Some believe that the governing factor
    is time; some believe it is both time and number of kills." "it can be seen near any portal (even
    if there are no bosses)."
  - Disputed: "Killing too many foes too quickly results in lost drops." "The drops are seeded when
    the party enters an area." "Repeated farming of the same area results in a progressive reduction
    of drops."
  - Speculative: "The drop rate is affected by external factors: Too many players farming the same
    area. Time of day (e.g. peaking or hitting minimums every three hours)." "The drop rate decreases
    if your character or account does a lot of farming. This clearly affects drop rates for Treasure.
    This cannot be confirmed for foe drops".
- **Who it belongs to:** the copy of the map (and, speculatively, the character or account).
- **How long:** "after several kills, the rate returns to normal."
- **Interactions:** Hidden Stash: "Hidden Stashes appear to be subject to the same rules as
  creatures, certain aspects of the anti-farming code, in that they often will not produce anything
  when opened soon after entering an instance." Treasure quality falls per character (entry 30).
- **Exceptions and doubt:** "Warning: Key elements of this article are incomplete." Everything but
  the "Official facts" is player testing, graded by the page as accepted, disputed or speculative.
- **Ledger:** none.

### 8. Creatures that drop nothing (resurrected foes, animals, practice targets)

- **Pages:** `Drop.html`, `Resurrected.html`, `Charmable_animal.html`, `Practice_target.html`,
  `Seasonal_item.html`, `Map_piece.html`.
- **What it is:** kinds of death that yield no loot.
- **What starts it:** such a creature dies.
- **What it reads:** whether the foe was resurrected; whether it is a charmable animal or practice
  target; whether a special event runs; whether the map is Eye of the North.
- **What it changes:**
  - "Foes that have been resurrected (such as Roaring Ethers) do not drop items nor gold when killed."
    (Drop) "In PvE, resurrected foes will not yield experience, loot, and will not count towards
    bounties." (Resurrected)
  - "When killed, charmable animals do not drop any items, with these exceptions: During special
    events, they will drop seasonal items (with the same frequency that foes do). In Eye of the North,
    they drop map pieces." (Charmable_animal)
  - "Killing practice targets does not yield experience or loot; however, they will drop seasonal
    items, such as Candy Cane Shards, during events." (Practice_target)
- **Who it belongs to:** the creature, in the copy of the map.
- **How long:** for that death.
- **Interactions:** seasonal items (entry 34); map pieces (entry 36).
- **Exceptions:** "Anomaly. Charmable animals and practice targets, who usually do not drop items,
  can drop seasonal items during special events." (Seasonal_item)
- **Ledger:** none.

### 9. Rarity of a dropped item

- **Pages:** `Item_rarity.html` (same text as `Rarity.html`, `Purple.html`), `Requirement.html`,
  `Inscription.html`, `Green_item.html`.
- **What it is:** "a characteristic of an item that suggests its value, potential power, and
  drop-rate frequency; the rarer an item is, the more valuable and powerful it's likely to be."
- **What starts it:** an item is created as a drop.
- **What it reads:** the page does not give the chance of each rarity.
- **What it changes (what each rarity means for a drop), every row:**
  - Levels: "Common: common items without any upgrades or modifiers. Magical: magical items with
    low-range modifications. Uncommon: uncommon items with mid-range upgrades. Rare: rare items with
    maximum or near-max improvements." "Unique: unique items; with very few exceptions, these have
    perfect stats and modifiers and they drop from dungeon chests, bosses, or as a special reward."
    "PvP: PvP rewards".
  - Armor: Common "Gives no bonuses other than additional Energy." Magical "Gives bonuses other than
    additional Energy, like additional Energy regeneration." PvP "Purchased from Tolkano with
    Tournament Reward Points or Zaishen Coins."
  - Miniatures: "Common miniatures are white." "Uncommon miniatures are purple. In some cases,
    promotional miniatures are also purple." "Rare miniatures are gold. In some cases, promotional
    miniatures are also gold. In some cases, common miniatures such as the Pig are also gold."
    "Generally, the rarest miniatures in the game are green."
  - Salvage items: Common "Only contains crafting materials. Salvaging all upgrade components from a
    blue, purple, or gold salvage item will sometimes turn the salvage item white." Magical "Contains
    a minor Rune and/or an Insignia." Uncommon "Contains (or originally contained) a major Rune and/or
    an Insignia. Bloodstained Insignia have only been observed in purple and gold salvage items." Rare
    "Contains (or originally contained) a superior Rune and/or an Insignia. Lieutenant's Insignia and
    Sentinel's Insignia have only been observed in gold salvage items."
  - Weapons and offhands: Common "No bonuses or inscription slots. If a white item has an upgrade
    component applied to it, the item will become blue. A blue, purple or gold item with all bonuses
    salvaged from it will generally retain its original color instead of becoming white." Magical
    "Initially has at least one bonus. On items obtained as loot, all variable bonuses have values
    within the lower half of the variable's range. If it has no inherent bonus and all upgrades are
    removed, the item will become white." "Unlike blue items obtained as loot, these items [crafted,
    collector, PvP, bonus] can, and often do, have bonuses with the highest possible variable."
    Uncommon "Initially has at least one bonus. Values for variable bonuses are within the second
    highest quarter of their range, rounded up, which means that bonuses with narrow ranges can be
    found on purple items." Rare "In most cases, initially has at least one bonus. Values for variable
    bonuses are within the top quarter of their range, rounded up, which means that bonuses with
    narrow ranges can be found on rare items. Vampiric and Zealous prefix upgrades and the +5 Energy
    inherent bonuses are typically only available on gold items. Available almost exclusively as
    loot, the only exceptions are Tormented weapons, Oppressor's weapons, Destroyer weapons, Deldrimor
    weapons, Imperial weapons, Wintergreen weapons, Envoy weapons, Anniversary weapons, Balthazar's
    weapons, Bonus Mission Pack reward items and some Eye of the North quest rewards." Unique
    "Generally have an attribute requirement of 9 and the maximum number of bonuses, each of which has
    the maximum value. ... Generally obtained as loot from bosses, although some non-boss monsters can
    drop unique items." PvP "Generally red items have inscription slots, max stats and attribute
    requirements of 9."
  - Other, every row: Common "Crafting materials; both rare and common. Inscriptions. Trophies. Reward
    trophies (excluding end-game trophies and Zaishen Coins). Normal Skill Tomes. Quest items. Common
    Polymock pieces: Fire Imp, Gargoyle, Ice Imp, Mergoyle, and Skale. Anything not otherwise listed."
    Magical "Common experience scrolls". Uncommon "Uncommon Polymock pieces: Aloe Seed, Earth
    Elemental, Fire Elemental, Ice Elemental, Kappa". Rare "Anguish Gemstones; Passage Scrolls; Elite
    Skill Tomes; Tournament Tokens; Monumental Tapestry; Rare Polymock pieces: Gaki, Mantis
    Dreamweaver, Mirage Iboga, Mursaat Elementalist, Naga Shaman, Ruby Djinn, Stone Rain, Wind Rider;
    Rare presents: Coffer of Whispers, Gift of the Huntsman, Gift of the Traveler, Gladiator's Zaishen
    Strongbox, and Paper Wrapped Parcel; Rare experience scrolls; Perfect Salvage Kit; Charr Salvage
    Kit; Crafted consumables: Powerstone of Courage, Grail of Might, Essence of Celerity, Armor of
    Salvation, Scroll of Resurrection, and Star of Transference; Some summoning stones: Automaton,
    Celestial, Demonic, Frosty, Ghastly, Imperial Guard, Legionnaire, Mercantile, Mischievous,
    Mysterious, Mystical, Tengu, Zaishen; Bonus Mission Pack storybook, authorized by Durmand; Several
    items from the Gift of the Traveler: Disco Ball, Keg of Aged Hunter's Ale, Moss Spider Egg". Unique
    "Armbrace of Truth; End-game reward trophies: Amulet of the Mists, Book of Secrets, Deldrimor
    Talisman, Droknar's Key; Hero armor upgrades: Ancient Armor Remnants, Cloth of the Brotherhood,
    Deldrimor Armor Remnant, Mysterious Armor Piece, Primeval Armor Remnants, and Stolen Sunspear
    Armor; Some everlasting tonics: Cottontail, Frosty, Henchman, and Mischievous; Charr Bag;
    Everlasting Crate of Fireworks; Igneous Summoning Stone".
  - Requirement: "In PvE when dropped as loot, it is possible to acquire perfect inscribable swords,
    shields, and focus items with only a requirement of 8. At one time, perfect non-inscribable items
    could be found in Prophecies and Factions with a requirement as low as 7." Randomly generated
    drops: "Shield base armor rating is reduced to 8 if the shield was either: any randomly generated
    drop (8-16 base armor) ..."; "The base energy from a focus item is reduced to +6 if the focus item
    was a randomly generated drop with +7 to +12 base energy."
  - Inscriptions: "Nightfall and Eye of the North: Any drop of item rarity blue, purple or gold has a
    chance of carrying an inscription slot and inscription." (chest rows in entry 28).
- **Who it belongs to:** the item.
- **How long:** for the life of the item.
- **Interactions:** "Item rarity does not, by itself, determine an item's merchant or trade value."
  "Technically speaking, both common and magical items are considered the same rarity 'class'. The
  font color will merely change from white to blue if a bonus is active." "uncommon and rare items
  will retain their font color even if no bonuses are left once all upgrades are removed."
- **Exceptions and doubt:** the page gives no drop chance per rarity. Chests tie rarity to the key
  (entry 19). Hard mode raises "The average number of uncommon and rare item drops" (entry 31).
- **Ledger:** none.

### 10. Unique (green) items

- **Pages:** `Green_item.html` (same as `Unique_item.html`), `Item_rarity.html`.
- **What it is:** "an item considered special and difficult to obtain. Most uniques are weapons,
  shields, or focus items, usually named after and dropped by a specific boss. Some unique items are
  drops from certain non-boss foes in specific areas, or rewards for finishing a campaign."
- **What starts it:** a boss (or a named non-boss foe) dies; a chest; a reward.
- **What it reads:** the page lists uniques by campaign, profession, weapon type and design family;
  the drop chance is not given.
- **What it changes:** "Unique weapons and focus items have the maximum possible values for their
  bonuses (except the Ogre-Slaying Knife and those from Shing Jea Island and Istan). They can be
  customized and identified, but neither upgraded nor salvaged (except Keiran's Bow) nor dyed (except
  the Straw Effigy, Torivos' Rage, and Traveler's Bo Staff). Most of them, including all dropped
  items, have a merchant value of 35 before identification".
- **Who it belongs to:** the assigned character.
- **How long:** permanent item.
- **Interactions:** exempt from loot scaling (entry 6). Can be "obtained from collectors in Divine
  Path in exchange for an Amulet of the Mists, in Throne of Secrets in exchange for a Book of Secrets,
  in Droknar's Forge in exchange for a Deldrimor Talisman, in Epilogue in exchange for a Droknar's Key
  and in Kaineng Center in exchange for an Imperial Dragon's Tear." (Item_rarity)
- **Exceptions:** "Unique items were first introduced in the September 7th, 2005 update."
- **Ledger:** none.

### 11. Unidentified items and identification

- **Pages:** `Identification.html` (same text as `Unidentified.html`).
- **What it is:** "Identification reveals the hidden properties of an item, which are defined when the
  item is dropped."
- **What starts it:** a kit is used on an item (in the inventory, anywhere).
- **What it reads:** an identification kit and its uses; whether the item is identifiable.
- **What it changes:**
  - Kits: "Identification Kits for 100 come with 25 uses (4/use). Some collectors in Shing Jea and
    Istan offer versions with 10 uses. Superior Identification Kits for 500 come with 100 uses
    (5/use)." "Kits aren't stackable, and can't be refilled. Once the kit has no uses left, it is
    automatically destroyed."
  - Reveals "Upgrade components ... These components also become salvageable. Weapon upgrade
    components cannot be applied to unidentified weapons." "An unidentified weapon that dropped with a
    salvageable elemental damage upgrade component (i.e. Ebon, Fiery, Icy or Shocking) will not
    display any damage type until the weapon is identified ...; however, the weapon deals one type of
    elemental damage (the same as its elemental damage upgrade component when identified) instead of
    the weapon's default physical damage type." "Inherent modifiers". "Item value for merchants and
    rune traders."
  - "Identifying items that hold upgrade components will unlock those upgrades for use in PvP. A
    notification appears whenever a character identifies an item with an upgrade the account doesn't
    have unlocked."
  - Cannot be identified: "Quest items; Stackable items; Items from armorers, collectors, and
    weaponsmiths; Default hero armor and weapons". "If an attempt of identification was unsuccessful,
    the error message That item is already identified is shown on the screen and the resource of the
    kit remains unchanged."
- **Who it belongs to:** the item; the unlock belongs to the account.
- **How long:** once identified, permanently.
- **Interactions:** "The Wisdom title counts how many gold rarity items an account has identified."
  (entry 12). "Since there is a minimum 50% chance of retaining an item" when salvaging upgrades.
- **Exceptions:** "Anomaly. Identifying certain items with no merchant value (i.e. Backpacks,
  miniatures, storybooks, and weapons, such as Serrated Shield) has no effect besides consuming one use
  of a kit."
- **Ledger:** none.

### 12. Wisdom title (identifying gold drops)

- **Pages:** `Wisdom.html`, `Identification.html`.
- **What it is:** "an account-based title indicating how many rare items a player has identified."
- **What starts it:** "One point is added to the title track after using an identification kit on an
  unidentified gold item."
- **What it reads:** the item's rarity (gold) and that it was unidentified.
- **What it changes:** table, every row (Tier / Title / Rare items identified / Salvage bonus):
  1 Seeker of Wisdom 100 +3%; 2 Collector of Wisdom 250 +6%; 3 Devotee of Wisdom 550 +9%; 4 Devourer
  of Wisdom 1,200 +12%; 5 Font of Wisdom 2,500 +15%; 6 Oracle of Wisdom 5,000 +18%; 7 Source of Wisdom
  10,000 +21%. "The salvage bonus in the table above is added to base chance (50%) of retaining the
  base item when salvaging upgrades from it."
- **Who it belongs to:** the account.
- **How long:** never resets.
- **Interactions:** "The salvage bonus from this title stacks with the similar bonus from the Treasure
  Hunter title track." "Items located in storage when identified will count towards this title."
  Source of Wisdom counts for favor of the gods (entry 32).
- **Exceptions:** "Superior runes that were salvaged from an identified salvage item are treated as
  being identified themselves. Although you can identify these runes again ..., this will not add a
  title point."
- **Ledger:** none on Wisdom.

### 13. Trophies (collectable drops)

- **Pages:** `Trophy.html` (same as `Collectible_drop.html`), `Festival_trophy.html` (redirects to
  Reward trophy), `Anguish_Gemstone.html`.
- **What it is:** "a type of item dropped by enemies that can be sold to merchants for gold or traded
  to certain NPCs (called collectors) for other item rewards."
- **What starts it:** a foe dies.
- **What it reads:** the foe's kind (the trophy is the foe's); boss or not.
- **What it changes:** "Trophies are only dropped singly by non-boss foes, while bosses can drop
  stacks of up to three trophies." Quest reward trophies "can only be obtained as quest rewards" and
  "cannot themselves be sold to merchants". Festival trophies "can generally be obtained as both loot
  and quest rewards, but only during festivals ... There is a chance any kind of monster can drop
  these trophies." Reward trophies "cannot be sold to merchants, salvaged, and most do not drop from
  foes." Challenge mission armor remnants "can be earned by completing tasks in a challenge, killing
  certain enemies and through a chest drop (only with Primeval Armor Remnant(s) and Deldrimor Armor
  Remnant(s))." Exchange tables (Item / Amount Needed / Kit Uses / NPC / Location / Region), every
  row: Kits - Kappa Hatchling Shell 3 10 Hai Lae Sunqua Vale Shing Jea Island; Mantid Pincer 3 10 Marik
  Kuri Sunqua Vale Shing Jea Island; Oni Talon 1 25 Hao Zhang Shing Jea Monastery Shing Jea Island;
  Vermin Hide 3 25 Bae Kwon Wajjun Bazaar Kaineng City; Sentient Seed 3 25 Sehyal Sunspear Great Hall
  Istan; Chunk of Drake Flesh 1 25 Sheltah Mehtani Keys Istan; Sentient Root 3 10 Adhitok Plains of
  Jarin Istan; Skeleton Bone 3 25 Danton Jokanur Diggings (outpost) Istan. Bags (Item / Amount Needed /
  NPC / Location / Region) - Leathery Claw 3 Dael Ascalon Foothills Ascalon; Gruesome Ribcage 9 Nazag
  Fenn Dragon's Gullet Ascalon; Oni Talon 1 Hao Zhang Shing Jea Monastery Shing Jea Island; Vermin Hide
  3 Bae Kwon Wajjun Bazaar Kaineng City; Sentient Seed 3 Sehyal Sunspear Great Hall Istan; Chunk of
  Drake Flesh 1 Sheltah Mehtani Keys Istan; Skeleton Bone 3 Danton Jokanur Diggings (outpost) Istan.
- **Who it belongs to:** assigned to one party member.
- **How long:** a permanent item.
- **Interactions:** "By repeatedly exiting the area and coming back in and kill that one group, your
  party will usually acquire that trophy". Trophies are common rarity and stack (Item_rarity,
  Item_stacking).
- **Exceptions:** "Warning: Key elements of this item-related article are incomplete."
- **Ledger:** E17 and E219 (collector exchanges a specific trophy type and count; quest-reward
  collectors take quest trophies rather than loot) agree.

### 14. Salvage item drops

- **Pages:** `Salvage_item.html`, `Item_rarity.html`, `Crafting_material.html`.
- **What it is:** "items that can be salvaged but not be used, although they can be sold to
  merchants." Two subtypes: armor salvage items and stackable salvage items.
- **What starts it:** a foe dies (or a chest; "The loot can be a skill tome, weapon, or salvage
  armor", Chest).
- **What it reads:** the foe's level.
- **What it changes:** armor salvage items "can be identified and salvaged for runes, insignias,
  common and rare crafting material. They are not stackable ... White/common rarity armor salvage
  items can only be salvaged for crafting materials. Blue, purple, and gold rarity armor salvage items
  may contain one rune and/or one insignia." "Salvage armor has an armor rating of up to 40, which is
  related to its salvage yield and vendor value. Higher level monsters tend to drop salvage armor with
  higher armor ratings." Stackable salvage items "are stackable in the inventory, cannot be
  identified, and can only be salvaged for crafting materials. They have white rarity, fixed sale
  value, and no armor rating."
- **Who it belongs to:** the assigned character.
- **How long:** a permanent item.
- **Interactions:** "Unlike other items, the runes and insignias on salvage armor do not necessarily
  match that of the foe dropping the item, e.g. Warriors can drop Ranger-specific insignia."
- **Exceptions:** "Bug. There is an extremely low chance that purple salvage armor items will contain
  neither a rune nor an insignia." "Charr Hide is the only salvage item that can be traded to a
  collector".
- **Ledger:** E61 is the salvage session wire, not the drop; no conflict.

### 15. Crafting material drops (common and rare)

- **Pages:** `Crafting_material.html`, `Rare_material.html` (title "Rare crafting material").
- **What it is:** materials used by crafters; some drop directly.
- **What starts it:** a foe dies; a chest; a Hidden Treasure.
- **What it reads:** the foe type and region.
- **What it changes:** "Many common crafting materials also drop frequently from certain types of
  monsters (e.g. Chitin Fragments from devourers); see a particular material's article for details.
  Some rare crafting materials drop as well, although fewer creatures drop rare materials in Tyria than
  in Cantha or Elona. Most rare crafting materials can also be obtained from Hidden Treasures."
  Common list: Bolt of Cloth, Bone, Chitin Fragment, Feather, Granite Slab, Iron Ingot, Pile of
  Glittering Dust, Plant Fiber, Scale, Tanned Hide Square, Wood Plank. Rare table (Rare crafting
  material / Artisan cost / Merchant value / Crafting uses; the artisan-cost cell ran together in the
  scrape and is quoted as given): Amber Chunk - 100 Kurzick armor; Bolt of Damask 55200 15 various
  armor; Bolt of Linen 5200 15 various armor; Bolt of Silk 1010250 15 various armor; Deldrimor Steel
  Ingot 1015200 30 various armor Deldrimor Weapons; Diamond - 250 Destroyer weapons; Elonian Leather
  Square 5550 30 various armor; Fur Square - 10 various armor; Glob of Ectoplasm - 100 Obsidian armor
  Chaos Gloves; Jadeite Shard - 100 Luxon armor; Leather Square 550 30 various armor; Lump of Charcoal
  10200 30 Deldrimor Steel Ingot various armor Sparkler; Monstrous Claw - 100 various armor; Monstrous
  Eye - 100 various armor Evil Eye Staff; Monstrous Fang - 100 various armor; Obsidian Shard - 100
  Obsidian armor; Onyx Gemstone - 250 Destroyer weapon; Roll of Parchment 520 20 Monk armor Necromancer
  armor Bottle Rocket; Roll of Vellum 5520 20 Monk armor Necromancer armor; Ruby - 250 Vabbian armor;
  Sapphire - 250 Vabbian armor; Spiritwood Plank 510100 20 Sparkler Incubator Kit; Steel Ingot 101200
  30 various armor; Tempered Glass Vial 520 30 Factions Elementalist headgear Spectacles Vial of Ink
  Champagne Popper; Vial of Ink 4120 20 various armor.
- **Who it belongs to:** the assigned character.
- **How long:** a permanent item.
- **Interactions:** rare materials are exempt from loot scaling (entry 6). Wreckage drops "Bones,
  Chitin Fragments, Scales" in normal mode and "Lump of Charcoal" in hard mode (entry 25).
- **Exceptions:** none stated about drops.
- **Ledger:** none.

### 16. Glob of Ectoplasm and Obsidian Shard (rare drops)

- **Pages:** `Glob_of_Ectoplasm.html` (same as `Ectoplasm.html`), `Obsidian_Shards.html`.
- **What it is:** two rare crafting materials that drop only in named areas.
- **What starts it:** a foe in those areas dies; an end chest is opened.
- **What it reads:** the area and the creature.
- **What it changes:**
  - Ectoplasm: "Random drop from creatures in Ruins of the Tomb of the Primeval Kings, Scarred Psyche,
    The Fissure of Woe (Banshee), and The Underworld. For known creatures that drop Globs of
    Ectoplasm see Category:Drops ectoplasm." "Always drops from the Underworld Chest." "No salvage
    items, trophies, or weapons currently appear to contain Globs of Ectoplasm."
  - Obsidian Shard: "Random drop from creatures in The Fissure of Woe. For known creatures that drop
    Obsidian Shards see Category:Drops obsidian shard." "Always drops from the Chest of Woe." "No
    salvage items, trophies or weapons currently appear to contain Obsidian Shards."
- **Who it belongs to:** the assigned character.
- **How long:** a permanent item.
- **Interactions:** exempt from loot scaling (entry 6). Hidden Treasure: "Five rare materials have
  never been observed to drop: Amber Chunks, Elonian Leather Squares, Globs of Ectoplasm, Jadeite
  Shards, or Obsidian Shards." "Globs of Frozen Ectoplasm, a Wintersday item, cannot be converted into
  regular Globs of Ectoplasm under any circumstances."
- **Exceptions:** none.
- **Ledger:** none.

### 17. Dye drops

- **Pages:** `Dye.html` (same text as `Vial_of_Dye.html`, `White_Dye.html`; `Black_Dye.html`
  redirects to the same page).
- **What it is:** vials of dye that "drop randomly from most foes".
- **What starts it:** a foe dies.
- **What it reads:** the colour.
- **What it changes:** "All dyes have a merchant value of 1 and a trader minimum of 10 (except as noted
  below)". "Two types of dye can only be acquired from NPCs; they do not ever drop from foes: Gray dye
  ... Vials of Sadie's Dye [Pink]". "Black and white dyes drop less frequently and are more popular;
  they are by far the most expensive."
- **Who it belongs to:** the assigned character.
- **How long:** a permanent item.
- **Interactions:** exempt from loot scaling (entry 6).
- **Exceptions:** "Dyes acquired prior to the current system ... have a merchant value of 25 and do not
  stack with the current dyes."
- **Ledger:** none.

### 18. Skill tome drops

- **Pages:** `Skill_tome.html` (same as `Elite_Skill_Tome.html`), `Hard_mode.html`,
  `Locked_Chest.html`.
- **What it is:** a consumable to learn one skill already unlocked on the account.
- **What starts it:** a foe dies in hard mode; a Locked Chest in hard mode or the Zaishen Chest is
  opened.
- **What it reads:** hard mode; the foe's profession; boss or not.
- **What it changes:** Acquisition table (Source / Tomes / Elite tomes): "Chests: Zaishen Chest, and
  Locked Chests in Hard mode"; "Creatures (one tome per creature, Hard mode only): Non-boss foes of
  corresponding profession / Bosses of the corresponding profession"; "Zaishen Coin collectors: Pokhe:
  one non-elite tome for 1 [silver coin] 50 / Jessie Llam: one elite tome for 1 [gold coin] 100".
  Hard_mode: "Skill tomes are a hard mode-exclusive drop from foes."
- **Who it belongs to:** the assigned character.
- **How long:** a permanent item.
- **Interactions:** "Skill tomes from a Locked Chest drop is not determined by the foes in the area
  (e.g. an Elite Ranger Tome can drop from a Locked Chest in Griffon's Mouth, which does not have
  ranger foes)." Exempt from loot scaling (entry 6). Elite tomes are rare rarity, normal tomes common
  (entry 9).
- **Exceptions:** "Bug. On rare occasions, if multiple players are in the party, Locked Chests can
  drop 2 or 3 elite skill tomes at once, but other party members might then lose their turn in opening
  that particular chest."
- **Ledger:** none.

### 19. Locked chests: spawning and opening

- **Pages:** `Chest.html` (same text as `Dungeon_Chest.html`, `Chest_drop.html`), `Key.html`,
  `Hard_mode.html`.
- **What it is:** "Locked chests require a key or lockpick to unlock and drop uncommon or rare loot for
  the individual which opened the chest."
- **What starts it:** spawn - "Locked chests spawn when a player enters a zone." "Chests can also spawn
  after triggering a quest-related popup". Opening - a character uses the chest with a key or lockpick.
- **What it reads:** the key or lockpick held; whether this character has already opened it; the
  chest's region (key cost); hard mode.
- **What it changes:**
  - "Each chest in an instance can only be opened once per individual." "Once every player character
    has opened a chest, it will display as an open lid." "When opened, chest contents are dropped on
    the ground, assigned to the character who opened the chest."
  - "The loot can be a skill tome, weapon, or salvage armor. The weapon or salvage armor will be one
    that can also be dropped by a foe near that chest."
  - "The rarity of the item is tied to the value of the key that opens it: 80 keys never return gold
    (i.e. rare) items, 600 keys tend to release max weapons, and Locked Chests in Hard mode are the
    most likely to drop gold items."
  - "Opening a chest that requires a Lockpick or a key worth at least 600 contributes one point to the
    Treasure Hunter title track."
  - Spawn: "Chests spawn within a radius centered on a specific spot within the zone; they can spawn
    anywhere within that radius (including behind a portal)." "Up to five chests can spawn in a zone,
    although some zones will never have more than one." "Chests never spawn immediately near the
    party's entry point on the map." "Chests that appear unguarded are a good indication that popup
    foes might trigger when approached."
  - Naming: regional names in normal mode (Prophecies, Factions, Nightfall); "Locked Chests: chests
    found in Eye of the North areas, and in all regions in Hard mode, are always called Locked Chests
    regardless of the region and always require a Lockpick."
  - Key table (Name / Cost / Used in), every row. Prophecies: Ascalonian 50 Ascalon; Steel 80
    Northern Shiverpeaks; Krytan 200 Kryta; Maguuma 300 Maguuma Jungle; Elonian 450 Crystal Desert;
    Shiverpeak 600 Southern Shiverpeaks (except: Sorrow's Furnace); Darkstone 600 Ring of Fire Island
    Chain; Miner's 750 Sorrow's Furnace. Factions: Shing Jea 80 Shing Jea Island; Canthan 450 Kaineng
    City (except: Raisu Palace mission and explorable area); Kurzick 600 Echovald Forest (except:
    Urgoz's Warren); Stoneroot 1 250 Urgoz's Warren; Luxon 600 The Jade Sea (except: The Deep); Deep
    Jade 1 250 The Deep; Forbidden 600 Raisu Palace, Raisu Palace (explorable area). Nightfall: Istani
    80 Istan; Kournan 450 Kourna; Vabbian 600 Vabbi; Ancient Elonian 600 The Desolation; Margonite 750
    Realm of Torment (except: Domain of Anguish); Demonic 1 250 Domain of Anguish. Core: Phantom 750
    The Underworld, Scarred Earth, The Courtyard, The Hall of Heroes; Obsidian 1 250 The Fissure of Woe;
    Lockpick 1 500 Charr Homelands, Depths of Tyria, Far Shiverpeaks, Tarnished Coast, All regions in
    hard mode; Zaishen Key "5,000 Balthazar faction or 5 Tournament Reward Points or 1 Gold Zaishen
    Coin and 100" The Battle Isles.
  - Chest list: Prophecies Ascalonian, Steel, Krytan, Maguuma, Elonian, Shiverpeak, Darkstone, Miner's;
    Factions Shing Jea, Canthan, Kurzick, Luxon, Forbidden, Deep Jade, Stoneroot; Nightfall Istani,
    Kournan, Vabbi, Ancient Elonian, Margonite, Demonic; Core Locked Chest, Phantom Chest, Obsidian
    Chest, Zaishen Chest (opened with Zaishen Key).
- **Who it belongs to:** the chest is in the copy of the map; each opening belongs to one character.
- **How long:** for the copy of the map ("once per individual" per instance).
- **Interactions:** "The costs of keys, and the value of the loot they unlock, varies with the
  difficulty of the region in which they are used. However, the merchant value of chest contents is
  almost always less than that of the key itself." (Key) Hard mode: "Chests opened by keys are
  replaced by Locked Chests (requiring Lockpicks); in Eye of the North, the Locked Chests are more
  likely to break picks."
- **Exceptions:** "Anomaly. Chests spawn in some missions, but not others. For example, they do not
  spawn at all in Nightfall Cooperative Missions. They also will not spawn in areas that require an
  active quest to enter, e.g. a mini-mission." Key: "Anomaly. Chests do not spawn in Nightfall
  Cooperative Missions or Riverside Province." "Bug. NPCs can get stuck on chests". Trivia: "At launch,
  all chests in Prophecies opened without a key and would produce a selection of randomly-assigned
  items. ... This was replaced with the current key system in the September 7, 2005 update."
- **Ledger:** none.

### 20. The chest-opening dialogue

- **Pages:** `Chest.html`.
- **What it is:** the message shown when a character tries to open a locked chest.
- **What starts it:** a character uses a locked chest "(except Zaishen Chest)".
- **What it reads:** whether the inventory holds the matching key, a lockpick, both or neither; the
  retention chance.
- **What it changes (every case, quoted):**
  - Key and lockpick: "Would you like to use a(n) [key name] or a lockpick to unlock the [chest
    name]? You have a X% chance to retain the lockpick." Buttons "Use Key / Use Lockpick / Cancel".
  - Only a lockpick: "Would you like to use a lockpick to unlock the [chest name]? You have a X%
    chance to retain the lockpick." Buttons "Use Lockpick / Cancel".
  - Only a key: "Would you like to use a(n) [key name] to unlock the [chest name]?" Buttons "Use Key /
    Cancel".
  - Neither: "This chest is locked. You must use a correct key or a lockpick to open it."
  - A Locked Chest without a lockpick: "This chest is locked. You must use a lockpick to open it."
- **Who it belongs to:** one character.
- **How long:** one interaction.
- **Interactions:** retention (entry 22); the Zaishen Chest skips it (entry 33).
- **Exceptions:** none.
- **Ledger:** E84 (an interaction is a streamed dialog of body text and buttons) is the general dialog
  wire; not specific to chests; no conflict.

### 21. Locked Chest (hard mode and Eye of the North)

- **Pages:** `Locked_Chest.html`, `Skill_tome.html`, `Key.html`.
- **What it is:** "chests found in hard mode instances in Prophecies, Factions, and Nightfall and in
  all explorable areas (including normal mode) in Eye of the North. They can only be opened using a
  lockpick. Opening a Locked Chest adds one point to the Treasure Hunter title track in both cases."
- **What starts it:** as entry 19.
- **What it reads:** the area; the foes around it.
- **What it changes:** "The skins of weapons that drop from these chests are relative to the area the
  chest is in and also can be influenced by the mobs or the creature type/affiliation of foes around
  the chest itself." Loot: "Skill tome(s) (hard mode only); Elite skill tome(s) (hard mode only);
  Observed drops".
- **Who it belongs to:** the opener.
- **How long:** for the copy of the map.
- **Interactions:** retention rate "1 500 (hard mode) 0%" chest rate, and "600 (EotN NM) 30%" (entry
  22).
- **Exceptions:** "Bug. Locked Chests can drop 2 or 3 elite skill tomes at once, but other party
  members might then lose their turn in opening that particular chest."
- **Ledger:** none.

### 22. Lockpick retention

- **Pages:** `Lockpick.html`, `Treasure_Hunter.html`, `Lucky.html`, `Chest.html`.
- **What it is:** "Lockpicks are not always consumed upon use but have a chance of being retained."
- **What starts it:** a chest is opened with a lockpick.
- **What it reads:** the chest's base rate (by its key's price), the character's level, the account's
  Treasure Hunter and Lucky ranks.
- **What it changes:**
  - "Each chest has a base retention rate that depends on the price of the equivalent key associated
    with this type of chest. In addition, a bonus inherent rate is applied, that depends on the
    character's level and the account's rank in the Treasure Hunter and Lucky title tracks."
  - Formula: "Bonus Rate = ( 0.5 * Level + 3 * Treasure Hunter rank + 2 * Lucky rank ) / 100"
  - Chest-specific rate (Key Cost / Chest Rate), every row: 50 55%; 80 54%; 200 50%; 300 45%; 450
    35%; 600 (EotN NM) 30%; 750 25%; 1 250 10%; 1 500 (hard mode) 0%.
  - "NM EotN chests in normal mode do not have a key, but offer a 30% bonus, which would be the
    equivalent of a 600g key."
  - Inherent rate at level 20 (rows Treasure Hunter 0-6, columns Lucky 0-7), every cell: TH0: 10% 13%
    16% 19% 22% 25% 28% 31%; TH1: 12% 15% 18% 21% 24% 27% 30% 33%; TH2: 14% 17% 20% 23% 26% 29% 32%
    35%; TH3: 16% 19% 22% 25% 28% 31% 34% 37%; TH4: 18% 21% 24% 27% 30% 33% 36% 39%; TH5: 20% 23% 26%
    29% 32% 35% 38% 41%; TH6: 22% 25% 28% 31% 34% 37% 40% 43%.
  - Worked example: "without any bonuses from titles, the retention rate for Jade Sea chests at level
    20 is 40% (30% from the chest itself, as the equivalent key costs 600 gold, plus 10% from the
    character being at level 20). With a rank 2 in the treasure hunter title (+6%) and Lucky title
    (+4%), the retention rate becomes 50%."
  - "One lockpick is expected to open an average of 1/(1-RR) chests, with RR the total retention
    rate." Example: "with rank 2 in both Lucky and Treasure Hunter (RR=20%), one lockpick is expected
    to open 1,25 chests, so four lockpicks are expected to open five locked chests ( = 4*1/(1-0.2) =
    4*1/0.8 = 4*1.25 )."
  - Break-even tables (Key cost / Base Rate). At 1 500: 50 42%; 80 41%; 200 37%; 300 35%; 450 35%;
    600 30%; 750 25%; 1 250 7%. At 1 250: 50 41%; 80 40%; 200 34%; 300 31%; 450 29%; 600 22%; 750
    15%; 1 250 0%. At 1 200: 50 41%; 80 40%; 200 34%; 300 30%; 450 28%; 600 20%; 750 13%; 1 250 0%.
  - Title side: "Retention is considered as a game of chance for the purpose of the Lucky and Unlucky
    titles. Successfully retaining will count as winning 250 tickets, breaking will count as losing
    2.5 games of chance for every 1% of the retention rate of the chest." (entry 24)
- **Who it belongs to:** the character (level) and the account (title ranks).
- **How long:** per opening.
- **Interactions:** the chest dialogue shows "You have a X% chance to retain the lockpick." Treasure
  Hunter: "Characters also increase the chance of retaining lockpicks by 3% per Treasure Hunter rank."
  Lucky: "Lockpick retention bonus" 2% per tier (entry 24).
- **Exceptions:** the Lockpick page's level-20 table uses Lucky ranks 0-7 while the Lucky page's
  track has six tiers; the page does not explain the column 7.
- **Ledger:** none.

### 23. Treasure Hunter title

- **Pages:** `Treasure_Hunter.html`, `Key.html`, `Golden_Egg.html`, `Chest.html`.
- **What it is:** "an account-based title that is earned by opening high-end locked chests."
- **What starts it:** "You add one point to the title for each high-end chest opened by any character
  on your account. A chest is considered "high-end" if the key required to open it costs 600 or more;
  Locked Chests count for this title". Golden Eggs: "you earn one point towards the title for each
  Golden Egg that any of your characters picks up while it is still assigned to them."
- **What it reads:** the chest type; the key used.
- **What it changes:** table (Tier / Title / High-end chests opened / Salvage bonus / Lockpick
  retention bonus), every row: 1 Treasure Hunter 100 +3% +3%; 2 Adept Treasure Hunter 250 +6% +6%; 3
  Advanced Treasure Hunter 550 +9% +9%; 4 Expert Treasure Hunter 1,200 +12% +12%; 5 Elite Treasure
  Hunter 2,500 +15% +15%; 6 Master Treasure Hunter 5,000 +18% +18%; 7 Grandmaster Treasure Hunter
  10,000 +21% +21%. Footnotes: "The chances to preserve armor or weapons after salvaging upgrades
  increases by 3% per title rank; this applies to all characters on your account." "Characters also
  increase the chance of retaining lockpicks by 3% per Treasure Hunter rank."
  Keys that count: "Shiverpeak key (Southern Shiverpeaks) Darkstone key (Ring of Fire Islands) Miner's
  key (Sorrow's Furnace); Kurzick key (Echovald Forest) Luxon key (The Jade Sea) Forbidden key (Raisu
  Palace) Stoneroot key (Urgoz's Warren) Deep Jade key (The Deep); Vabbian key (Vabbi) Ancient Elonian
  key (Desolation) Margonite key (Realm of Torment) Demonic key (Domain of Anguish); Obsidian key (The
  Fissure of Woe) Phantom key (The Underworld, Scarred Earth, The Courtyard, The Hall of Heroes);
  Lockpicks on any Locked Chest or on chests in the zones above." Key: "Luxon and Kurzick Keys which
  are bought from Faction merchants also count towards the title."
- **Who it belongs to:** the account.
- **How long:** never resets.
- **Interactions:** "This title synergizes with Lucky and Unlucky titles, if using lockpicks to open
  the chests. It also contributes indirectly to Wisdom, since you can expect to find unidentified gold
  items." "The salvage bonus from this title stacks with the similar bonus from the Wisdom title
  track." Grandmaster counts for favor of the gods (entry 32).
- **Exceptions:** "These types of chests do not count towards the title: Zaishen Chests, Treasures
  (Nightfall), Hidden Treasures (Eye of the North dungeons), and any Reward chests (after completing
  elite missions and Eye of the North dungeons)." "Using Zaishen Keys does not give points towards the
  Treasure Hunter title." (Key)
- **Ledger:** none.

### 24. Lucky and Unlucky titles (the lockpick side)

- **Pages:** `Lucky.html` (same as `Unlucky.html`), `Lockpick.html`, `Weekly_bonus.html`,
  `Four-Leaf_Clover.html`.
- **What it is:** "two account-wide title tracks that together measure a player's luck in games of
  chance or in using lockpicks to open chests."
- **What starts it:** a lockpick is retained or broken (also boardwalk games, the Wintersday finale,
  a Four-Leaf Clover removing 15% death penalty - not drops).
- **What it reads:** the retention rate RR.
- **What it changes:**
  - Lucky track (Tier / Title / Tickets won / Lockpick retention bonus), every row: 1 Charmed 50,000
    2%; 2 Lucky 100,000 4%; 3 Favored 250,000 6%; 4 Prosperous 500,000 8%; 5 Golden 1,000,000 10%; 6
    Blessed by Fate 2,500,000 12%.
  - Unlucky track (Tier / Title / Games of chance lost), every row: 1 Hapless 5,000; 2 Unlucky 10,000;
    3 Unfavored 25,000; 4 Tragic 50,000; 5 Wretched 100,000; 6 Jinxed 250,000; 7 Cursed by Fate
    500,000.
  - "retained picks will earn 250 points of Lucky track progress; lost picks will give you 2.5 points
    for every 1% chance of retention." "If your retention rate is RR, on average, one chest will
    reward 250*RR Lucky or 250 * RR * (1-RR) Unlucky at a cost of (1-RR) lockpicks." "at the lowest
    possible RR of 10%, you have a 10% chance to earn 250 Lucky points and a 90% chance to earn 25
    Unlucky points (25 = 250*10%)".
  - Lockpick table (Retention Rate / Lucky chests / Lucky gold / Unlucky chests / Unlucky gold), every
    row: 10% 100,000 112,500,000 22,222 25,000,000; 25% 40,000 37,500,000 10,667 10,000,000; 50%
    20,000 12,500,000 8,000 5,000,000; 75% 13,333 4,166,667 10,667 3,333,333; 90% 11,111 1,388,889
    22,222 2,777,778. "Assumes lockpicks are purchased at 1 250 each".
  - "During the Extra Luck weekly bonus, you earn double the points." Weekly_bonus: "Extra Luck Bonus:
    Keys and lockpicks drop at four times the usual rate and double Lucky and Unlucky title points".
- **Who it belongs to:** the account.
- **How long:** never resets.
- **Interactions:** "Lockpicks were updated to contribute to these title tracks from the April 26,
  2007 update. Since then these titles have had good synergy with the Treasure Hunter title track."
  Blessed by Fate and Cursed by Fate count for favor of the gods (entry 32).
- **Exceptions:** the Lockpick page lists Lucky ranks 0-7 in its table; the Lucky page has six tiers.
- **Ledger:** none.

### 25. Generic unlocked chests (Hidden Stash, Wreckage, Wrecked Catapult)

- **Pages:** `Chest.html`, `Hidden_Stash.html`, `Wreckage.html`, `Key.html`.
- **What it is:** "In pre-Searing Ascalon and Ascalon there are some chest-like items that a player can
  click on. They return a number of white items or gold coins."
- **What starts it:** a player clicks it.
- **What it reads:** who is "within compass range".
- **What it changes:** "These items are randomly assigned to a party member within compass range,
  including henchmen and heroes." Hidden Stash: "the barrel releases zero to three weapons, up to
  magical (blue) rarity. Stashes found in The Northlands may also produce gold coins in addition to or
  instead of weapons." "Hidden Stashes can drop items that no other mob in pre-searing Ascalon drop,
  such as Serpent Axes and Summit Hammers." Wreckage drops - "Normal mode: Bones, Chitin Fragments,
  Scales. Hard mode: Lump of Charcoal. Quest items: Kilnn Testibrie's Crest, Kilnn Testibrie's Cuisse,
  Kilnn Testibrie's Greaves, Kilnn Testibrie's Pauldron".
- **Who it belongs to:** the copy of the map; drops to a random member.
- **How long:** the page does not say whether it can be opened twice.
- **Interactions:** anti-farm: Hidden Stashes "often will not produce anything when opened soon after
  entering an instance." Key: "The update did not change Hidden Stashes, Wreckages, Wrecked Catapults,
  and Chests in the Fissure of Woe and the Underworld, which are the only non-quest item chests that
  continued to not require keys to open."
- **Exceptions:** none further.
- **Ledger:** none.

### 26. Quest and mission item chests

- **Pages:** `Chest.html`, `Quest_item.html`.
- **What it is:** chests that hold a quest or mission item.
- **What starts it:** a player opens the chest.
- **What it reads:** the quest (some appear only while a quest is active).
- **What it changes:** "When the chest is opened it (typically) drops sufficient quest items for the
  party to each have the necessary quest item to complete the quest." Table (Chest name / Location /
  Requirements), every row: Chest, Lakeside County, "Permanent feature, but only used for a quest.";
  Chest, Gates of Kryta, "Holds Orrian Text quest bonus item."; Chest, Barbarous Shore, "Holds the item
  Preserved Red Iris Flower which, when given to Gwen, will allow access to the Fire and Pain quest.";
  Corsair Chest, Plains of Jarin, "Holds the item Notched Sword, an item needed in order to complete the
  quest Proof of Courage. Only appears when this quest is active."; Old Chest, Wajjun Bazaar, "It holds
  the Tattered Bear, an item needed in order to complete the quest Little Lost Bear."; Chest, Alcazia
  Tangle, "Holds the Grimoire Arcanum book, which is required in order to complete the quest Turning
  the Page." Mission chests (Chest name / Location / Contents): Chest (various), Raven's Point,
  "Contains an Unlit Torch"; Chest (various), Shards of Orr, "Contains an Unlit Torch". "When the chest
  is opened it drops an item for the party to progress a mission or dungeon."
- **Who it belongs to:** the party / copy of the map.
- **How long:** the page does not say.
- **Interactions:** quest items (entry 44).
- **Exceptions:** "Warning: This key section of the article is incomplete." (Mission chests)
- **Ledger:** none.

### 27. Single-item reward chests with random assignment

- **Pages:** `Chest.html`, `Chest_(Fissure_of_Woe).html`, `Chest_(The_Underworld).html`,
  `Chest_(Sorrow's_Furnace).html`.
- **What it is:** chests that "contain purple items that are randomly assigned to a party member within
  compass range, including henchmen and heroes."
- **What starts it:** a quest is completed (the chest spawns); a player opens it.
- **What it reads:** who is within compass range.
- **What it changes:** table (Chest name / Location / Requirements): Chest, The Fissure of Woe,
  "Complete Tower of Courage Complete Defend the Temple of War"; Chest, Sorrow's Furnace, "Spawned 3
  times during Kilroy Stonekin. Drops 2 or 3 items."; Chest, The Underworld, "Spawned the first time a
  quest is completed for a given Reaper". The FoW chest page lists "Defend the Temple of War, Tower of
  Courage, The Wailing Lord". The UW chest page lists "Imprisoned Spirits, The Four Horsemen, Wrathful
  Spirits, Servants of Grenth, Terrorweb Queen, Demon Assassin" and "The chest always drops a purple
  item, which is assigned to a random party member within compass range of the chest." "Upon
  completion of any of those quests, a charmable fully evolved Black Widow will appear with the
  chest." Sorrow's Furnace: "This Chest contains two to three purple items assigned to a random party
  member within compass range of the chest."
- **Who it belongs to:** the party; one random member.
- **How long:** the page does not say.
- **Interactions:** "To ensure that drops are assigned to a player character, flag any henchmen and
  heroes out of compass range before opening it."
- **Exceptions:** the Chest page lists two FoW quests, the FoW chest page three; the UW chest page
  says "each of some of the five reapers quests" and lists six quests.
- **Ledger:** none.

### 28. End chests: quest-end, elite mission and dungeon reward chests

- **Pages:** `Chest.html`, `Chest_of_Woe.html`, `Underworld_Chest.html`, `Urgoz's_Chest.html`,
  `Chest_(Hall_of_Heroes).html`, `Hard_mode.html`, `Inscription.html`, `Glob_of_Ectoplasm.html`,
  `Obsidian_Shards.html`.
- **What it is:** "These chests drop items assigned to each player that opens them."
- **What starts it:** the chest spawns on an objective (all quests done, a boss defeated, a match won);
  each player opens it.
- **What it reads:** hard mode; the player opening.
- **What it changes:**
  - Lists (Chest name / Location / Requirements or After defeating), every row. Core: Chest of Woe,
    The Fissure of Woe, Complete all quests in the Fissure of Woe; Underworld Chest, The Underworld,
    Complete all quests in the Underworld; Chest, The Hall of Heroes, Win a match in the Hall of
    Heroes; Wintersday Chest, Secret Lair of the Snowmen, "Wintersday only: Complete Straight to the
    Heart or the Strength of Snow". Factions: Urgoz's Chest, Urgoz's Warren, Urgoz; Kanaxai's Chest,
    The Deep, Kanaxai. Nightfall: Stygian Chest, Stygian Veil, Dreadspawn Maw; Titan Chest, The Foundry
    of Failed Creations, the Fury; Torc'qua Chest, City of Torc'qua, Lord Jadoth; Ravenheart Chest,
    Ravenheart Gloom, The Greater Darkness; Citadel Chest, The Ebony Citadel of Mallyx, Mallyx the
    Unyielding. Dungeon reward chests: Arachni's Spoils, Arachni's Haunt: Level 3, Arachni; Bogroot
    Chest, Bogroot Growths: Level 2, Khabuus or Z'him Monns; Chest of Burrows, Frostmaw's Burrows:
    Level 5, Frostmaw the Kinslayer; Chest of Kathandrax, Catacombs of Kathandrax: Level 3, Ilsundur,
    Lord of Fire; Chest of Wintersday Past, Secret Lair of the Snowmen, Freezie; Destroyer Chest,
    Raven's Point: Level 3, Plague of Destruction; Dragrimmar Chest, Sepulchre of Dragrimmar: Level 2,
    Remnant of Antiquities; Eldritch Chest, Bloodstone Caves: Level 3, Eldritch Ettin; Fendi's Chest,
    Shards of Orr: Level 3, Fendi Nin; Havok's Chest, Darkrime Delves: Level 3, Havok Soulwail;
    Hidesplitter's Chest, Rragar's Menagerie: Level 3, Hidesplitter and Rragar Maneater; Irontoe's
    Chest, Fronis Irontoe's Lair, Fronis Irontoe; Mountain Heart Chest, Heart of the Shiverpeaks: Level
    3, Cyndr the Mountain Heart; Murakai's Chest, Cathedral of Flames: Level 3, Murakai, Lady of the
    Night; Oola's Chest, Oola's Lab: Level 3, TPS Regulator Golem; Prismatic Chest, Ooze Pit, All three
    Prismatic Oozes; Zoldark's Chest, Vloxen Excavations: Level 3, Zoldark the Unholy; Chest of the
    Slaver, Slavers' Exile: Forgewight, Forgewight and its party; Slavers' Exile: Justiciar Thommis,
    Justiciar Thommis; Slavers' Exile: Justiciar Thommis, Rand Stormweaver; Slavers' Exile: Selvetarm,
    Selvetarm; Hierophant's Chest, Slavers' Exile: Duncan the Black, Duncan the Black.
  - Chest of Woe: spawns "near the Eternal Forgemaster after completing all eleven quests there. Each
    player in the party may open the chest, and will receive four items from the following list (seven
    in Hard mode)." "These items are always awarded: Obsidian Key; Obsidian Shard; Onyx Gemstone;
    Lockpick (hard mode only); Passage Scroll to the Fissure of Woe (hard mode only). Plus one (two in
    Hard mode) of the following: A random inscribable rare item. A Diamond, Obsidian Shard, Onyx
    Gemstone, Ruby or Sapphire. Passage Scroll to the Fissure of Woe".
  - Underworld Chest: spawns "in the Hall of Judgment after completing all 10 quests there and
    defeating Dhuum. Each player in the party may open the chest". "These items are always awarded:
    Diamond; Ghastly Summoning Stone (two in hard mode); Glob of Ectoplasm; Lockpick (hard mode only);
    Passage Scroll to the Underworld (hard mode only); Phantom Key. Plus one (two in hard mode) of the
    following: A random inscribable rare item. A Diamond, Glob of Ectoplasm, Ruby or Sapphire. Passage
    Scroll to the Underworld. Dhuum's Soul Reaper. Miniature Dhuum. Miniature Smite Crawler." "These
    items are unique to this chest" (the footnoted ones).
  - Urgoz's Chest: "will spawn in Urgoz's Warren, near Urgoz, after his death. Each player in the party
    can open the chest once and will receive the following items." "Three Amber Chunks (6 Amber Chunks
    in Hard mode); One Mystical Summoning Stone; One Passage Scroll to Urgoz's Warren (Hard mode only);
    One of the following (two in Hard mode): A rare inscribable item, which may be one of the following
    items that are only available from this chest or Kanaxai's Chest: Ceremonial Spear, Crab Claw Maul,
    Draconic Scythe, Pronged Fan, Serpentine Scepter. A unique item unique to this chest: Urgoz's
    Flatbow, Urgoz's Longbow, Urgoz's Shortbow".
  - Hall of Heroes chest: "always drops gold items." "For each player, one Proof of Steel during the
    Anniversary Celebration and one Zaishen Key is awarded in addition to one other item from the
    following: Items exclusive to this chest: Miniature Ghostly Hero. The following items can also be
    acquired from traders: Flame of Balthazar, Celestial Sigil, Superior runes (in the form of "gold
    armor"), Item skins that drop from foes in PvE, but aren't Canthan Elite Mission skins." Exceptions
    that may still drop: "Crystalline Sword, Stygian Reaver, Legendary Sword, Exalted Aegis".
  - Hard mode: "rewards from chests at the end of dungeons and elite missions are doubled; this
    includes the number of gemstones from chests in the Domain of Anguish."
  - Inscriptions: "Factions: Any equippable non-unique item that drops from the Urgoz's elite chest or
    Kanaxai's elite chest is guaranteed to carry an inscription slot and inscription. Core: Any weapon
    that drops from the Chest of Woe or Underworld Chest is guaranteed to carry an inscription slot and
    inscription. PvP: Any equippable non-unique item that drops from the Hall of Heroes elite chest has
    a chance of carrying an inscription slot and inscription."
  - Glob of Ectoplasm "Always drops from the Underworld Chest"; Obsidian Shard "Always drops from the
    Chest of Woe".
- **Who it belongs to:** each player who opens it.
- **How long:** the page does not say how long the chest stays.
- **Interactions:** these chests do not count for Treasure Hunter (entry 23). Group farming: "the end
  chest or vanquish reward are not divided among party members" (Farming).
- **Exceptions and doubt:** "Drop research is ongoing" (Chest of Woe, Underworld Chest, Urgoz's Chest).
  "Warning: Key elements of this article about an interactive map object are incomplete." (Chest of
  Woe). Underworld Chest: "Before this update, the chest spawned near the Reaper of the Labyrinth."
- **Ledger:** none.

### 29. Hidden Treasure (Eye of the North dungeons)

- **Pages:** `Hidden_Treasure.html`, `Light_of_Deldrimor.html`, `Dungeon_Map.html`, `Chest.html`.
- **What it is:** "invisible chests in dungeons that can only be revealed by using the Light of
  Deldrimor. They contain gold, a rare crafting material, a Dungeon Map, or a Lockpick." "while they
  look like chests, they are actually NPCs." (Chest)
- **What starts it:** Light of Deldrimor reveals it; a player uses it.
- **What it reads:** the dungeon level's depth; hard or normal mode; whether this character has used
  it this visit.
- **What it changes:**
  - "Similar to chests, each player character can use a treasure once per visit. Unlike Treasures,
    these chests do not have a reset time."
  - "First level treasures contain dungeon maps or gold only. Treasure on deeper levels add a rare
    crafting material or a lockpick to the list of possible drops."
  - "The amount of cash varies from as little as 25-100 (in normal mode on the first level) to as high
    as 100-300 (deeper levels in hard mode). Gold is always deposited directly into a character's
    inventory, and is not shared with the party."
  - Dialogue: "You take what was hidden." / "You have already taken the treasure."
  - Skill on the NPC: "Invulnerability (monster skill)". Stats "Level(s) 1 (20)".
  - Light of Deldrimor: "The location of hidden objects are briefly indicated on your Compass. Any
    hidden objects in the area are revealed." "Using the skill will expose any nearby hidden objects;
    any remaining ones within compass range will ping yellow on the compass and be marked by a green
    shimmer over its location." "This light disappears after around a minute, but you can re-expose the
    location by re-using the skill." (Hidden_Treasure)
- **Who it belongs to:** each character.
- **How long:** per visit.
- **Interactions:** "Hidden Treasures on deeper levels appear to be larger." Dungeon Map: "Dungeon
  maps sometimes also drop out of Hidden Treasure chests." Not counted for Treasure Hunter.
- **Exceptions and doubt:** "Five rare materials have never been observed to drop: Amber Chunks,
  Elonian Leather Squares, Globs of Ectoplasm, Jadeite Shards, or Obsidian Shards." Locations: "All
  dungeons except Slavers' Exile and Fronis Irontoe's Lair; there is no Hidden Treasure in the Secret
  Lair of the Snowmen either". "Each treasure spawns randomly within a short radius of a fixed point".
  Trivia: "The November 3, 2011 game update fixed a bug that prevented hidden treasures from appearing
  under various circumstances ... Since the fix, all possible treasures now spawn".
- **Ledger:** none.

### 30. Treasure (Nightfall)

- **Pages:** `Treasure.html`, `Treasure_Chest.html`, `Loot_scaling.html`.
- **What it is:** "a special type of unlocked chest found in the Nightfall campaign." Names: "Buried
  Treasure; Do Not Touch; Treasure Chest".
- **What starts it:** a player opens it.
- **What it reads:** the region; the count of treasures this character has revealed; the time since
  this character last opened this treasure.
- **What it changes:**
  - "Opening treasure yields both a single item (dropped on the ground) and some gold (added directly
    to your character's inventory). The item will be either a weapon or a salvage item (of gold or
    purple rarity), or a gem (diamond, ruby or sapphire)." "The initial cash value ranges from about
    500 in Istan to 3,000 in the Realm of Torment. A player might expect to receive 20 [platinum] on
    the first few times they open every treasure for each character."
  - Table (Region / Buried Treasure / Do Not Touch / Treasure Chest / Initial gold), every row: Istan,
    Issnur Isles, -, Mehtani Keys, 500; Kourna, Arkjok Ward, Bahdok Caverns, Jahai Bluffs, 1,000;
    Vabbi, The Mirror of Lyss, Forum Highlands, The Hidden City of Ahdashim, 2,000; The Desolation, The
    Ruptured Heart, -, The Sulfurous Wastes, 2,000; Realm of Torment, -, Domain of Pain, 3,000;
    Nightfallen Jahai (the Treasure_Chest page lists "Nightfallen Jahai" among Treasure Chest
    locations).
  - Quality: "Gold quantities are linked to the rarity of items drops: purple item drops reward about
    0.66 2/3 [the scrape gives "0.66" followed by the fraction glyph for two-thirds] the amount of gold as compared to gold item drops." "Quality decreases
    permanently for a character each time they reveal any treasure." "The lower gold limits appear to
    be as little as 100 in Istan and 700 in the Realm of Torment, or around 20% of the original value
    on average once the scaling reaches its lowest point." "Scaling of the rewards only kicks in after a
    particular number of treasures (significantly more than three) have been revealed, and levels out
    after another number of the treasures have been opened." "As a rule of thumb, in the beginning all
    weapon and salvage item drops are gold rarity, and once the minimum treasure quality has been
    reached all are purple." "Hard mode does not appear to affect the values."
  - Availability: "Each character can receive loot only once during a certain period, believed to be
    around 30 days per treasure. Opening the chest too soon means that there will be no treasure; some
    evidence suggests that this resets the waiting period." Treasure_Chest: "Treasure Chests can still
    be seen even after opening, rezoning, and returning. However, they will be shown as "Empty" when
    tried to open."
- **Who it belongs to:** each character (quality and the 30-day wait are per character).
- **How long:** quality decrease is permanent; availability around 30 days per treasure.
- **Interactions:** "Treasures labeled Do Not Touch often are guarded by several hidden Immolated or
  Ruby Djinn that will popup when the treasure is opened." Not counted for Treasure Hunter.
- **Exceptions and doubt:** "The factors governing quality are not entirely understood". "believed to
  be around 30 days". "Anomaly. Sometimes opening treasure yields a single gold rarity item but no
  gold."
- **Ledger:** none.

### 31. Hard mode drop changes

- **Pages:** `Hard_mode.html`, `Lockpick.html`, `Key.html`, `Skill_tome.html`, `Chest_of_Woe.html`,
  `Underworld_Chest.html`, `Urgoz's_Chest.html`, `Wreckage.html`.
- **What it is:** the drop side of hard mode, which "Any level 20 character on that account can choose
  ... in exchange for increased rewards, more valuable drops".
- **What starts it:** the party enters a map in hard mode.
- **What it reads:** the hard mode flag of the copy of the map.
- **What it changes:**
  - "Chests opened by keys are replaced by Locked Chests (requiring Lockpicks); in Eye of the North, the
    Locked Chests are more likely to break picks."
  - "Foes are more likely to drop rare items and have a chance to drop tomes of their profession."
  - "The average number of uncommon and rare item drops has been increased in hard mode. Additionally,
    rewards from chests at the end of dungeons and elite missions are doubled; this includes the number
    of gemstones from chests in the Domain of Anguish."
  - "Skill tomes are a hard mode-exclusive drop from foes. With the exception of the Fissure of Woe and
    the Underworld, Passage Scrolls to the Fissure of Woe and the Underworld can drop from bosses only
    in hard mode. Likewise, with the exception of Eye of the North foes, Lockpicks only drop from foes
    in hard mode."
  - Lockpick acquisition: "Random drop in hard mode"; "Chest of Woe and Underworld Chest (hard mode
    only; always drops)"; Eye of the North "Random drop in normal mode". Chest rate "1 500 (hard mode)
    0%".
  - End chests: Chest of Woe "four items ... (seven in Hard mode)"; Underworld Chest "Ghastly Summoning
    Stone (two in hard mode)", "Plus one (two in hard mode)"; Urgoz's Chest "6 Amber Chunks in Hard
    mode", "two in Hard mode".
  - Keys: "Keys for chests drop from foes in the associated explorable areas and missions in normal
    mode".
  - Wreckage: "Hard mode: Lump of Charcoal".
  - Treasure: "Hard mode does not appear to affect the values." Hidden Treasure cash "as high as
    100-300 (deeper levels in hard mode)".
- **Who it belongs to:** the copy of the map.
- **How long:** while the map is in hard mode.
- **Interactions:** "Party members are automatically granted a buff that boosts earned experience by
  50%." (not drops)
- **Exceptions:** none further on drops.
- **Ledger:** none.

### 32. Favor of the Gods (rare-drop increase)

- **Pages:** `Favor_of_the_Gods.html`, `Drop.html`.
- **What it is:** a world-wide state: "While the world has favor of the gods, statues to the gods are
  animated, the drop rate of rare items increases, and Silver Vaettir can spawn."
- **What starts it:** "After twenty announcements, the gods will grant favor for 60 minutes." An
  announcement happens "each time" a character obtains "the maximum rank in a qualifying title".
- **What it reads:** the count of announcements.
- **What it changes:** "the drop rate of rare items increases" (no number given). "While the world has
  favor, each additional announcement extends the duration by three more minutes." Qualifying titles
  (with the page's numbers): Character-based - Connoisseur of Confectionaries (2), Incorrigible
  Ale-Hound (2), Legendary Cartographer (1), Legendary Defender of Ascalon (1), Legendary Guardian (1),
  Legendary Master of the North (6), Legendary Skill Hunter (1), Legendary Survivor (3), Legendary
  Vanquisher (1), Life of the Party (2); Account-wide - God Walking Amongst Mere Mortals (6), Blessed by
  Fate (6), Cursed by Fate (7), Gamer (12), Grandmaster Treasure Hunter (7), Legendary Champion (12),
  Legendary Gladiator (12), Legendary Hero (15), Legendary Hero of the Zaishen (12), Savior of the
  Kurzicks (12), Savior of the Luxons (12), Source of Wisdom (7).
- **Who it belongs to:** the whole game world.
- **How long:** 60 minutes plus 3 per announcement; "Favor is capped at 34,999 minutes (~24 days), the
  equivalent of 11,667 achievements."
- **Interactions:** "The September 26, 2013 update increased the drop rate of rare items when favor of
  the gods is active." Announcements appear "in the three outposts that provide access to the Fissure
  of Woe and the Underworld (i.e. Chantry of Secrets, Temple of the Ages, and Zin Ku Corridor) and the
  four intercontinental ports." The special command "/favor displays the amount of time remaining".
- **Exceptions:** "Bug. Use of the /favor command immediately before favor of the gods ends may
  incorrectly state that 71,582,788 minutes of favor remain." "Bug. "The world no longer has the favor
  of the gods." sometimes appears twice." The page gives no size for the rare-drop increase.
- **Ledger:** none.

### 33. Zaishen Chest

- **Pages:** `Zaishen_Chest.html`, `Zaishen_Key.html`.
- **What it is:** "a special chest which can only be opened with a Zaishen Key." Locations: "The Battle
  Isles; Isle of the Nameless; Isle of the Nameless (PvP)".
- **What starts it:** a player with a Zaishen Key activates it.
- **What it reads:** a Zaishen Key in the inventory; the account's count of keys used.
- **What it changes:**
  - "One Blessing of War drops after every 25 Zaishen Keys are used to open the Zaishen Chest. This is
    account-based and the counter does not reset when leaving the Isle of the Nameless".
  - "Randomly drops one of the following: Inscribable rare weapon (not all skins are available);
    Lockpick; Consumables: Creme Brulee (very common), Flask of Firewater (very common); Skill tomes:
    Elite tome, Non-elite tome; Tonics: Beetle Juice Tonic, Transmogrifier Tonic, Yuletide Tonic,
    Everlasting Beetle Juice Tonic (very rare), Everlasting Transmogrifier Tonic (very rare),
    Everlasting Yuletide Tonic (very rare), Everlasting Frosty Tonic (Very rare. Contrary to popular
    belief, it does drop year round.), Everlasting Mischievous Tonic (Very rare. Contrary to popular
    belief, it does drop year round.), Everlasting Sinister Automatonic (very rare)". Monthly tonic
    with everlasting counterpart (rare), every row (Month / Tonic / Everlasting): January Cerebral
    Tonic / Everlasting Cerebral Tonic (rare); February Searing Tonic / Everlasting Searing Tonic
    (rare); March Abyssal Tonic / Everlasting Abyssal Tonic (rare); April Unseen Tonic / Everlasting
    Unseen Tonic (rare); May Phantasmal Tonic / Everlasting Phantasmal Tonic (rare); June Automatonic /
    Everlasting Automatonic (rare); July Boreal Tonic / Everlasting Boreal Tonic (rare); August
    Trapdoor Tonic / Everlasting Trapdoor Tonic (rare); September Macabre Tonic / Everlasting Macabre
    Tonic (rare); October Skeletonic / Everlasting Skeletonic (rare); November Gelatinous Tonic /
    Everlasting Gelatinous Tonic (rare); December Abominable Tonic / Everlasting Abominable Tonic
    (rare).
  - "Opening this chest adds 5 points to the Zaishen title track." "All weapons that drop from this
    chest have a value of 50 when unidentified."
- **Who it belongs to:** the character opening; the Blessing of War counter belongs to the account.
- **How long:** the counter never resets.
- **Interactions:** "you cannot open it with a Lockpick; it can be opened more than once without
  zoning; and, if you have a key, it automatically opens when activated (without the standard key-use
  dialogue)." "When using multiple keys, you can end up with more drops than your inventory can
  carry." Not counted for Treasure Hunter.
- **Exceptions:** "on rare occasions, it can also drop non-inscribable weapons or those with
  below-maximum stats". "This chest was accidentally added to the Isle of the Nameless in the November
  29, 2007 update where it could be opened without a key".
- **Ledger:** none.

### 34. Seasonal and festival drops

- **Pages:** `Seasonal_item.html`, `Special_event.html` (same as `Festival.html`), `Drop.html`,
  `Lucky_weekend.html` (Lucky Treats Week), `Golden_Egg.html`, `Four-Leaf_Clover.html`,
  `Trophy.html`, `Festival_trophy.html`.
- **What it is:** items that drop only during special events.
- **What starts it:** a foe (also a charmable animal or practice target) dies while an event runs.
- **What it reads:** the event calendar; the time the instance was entered.
- **What it changes:**
  - "seasonal items can also drop from foes (including charmable animals and practice targets) during
    special events (e.g. a non-boss foe can drop a single item and a seasonal item at the same time)."
    (Drop) "Non-boss foes can drop one of each seasonal item at the same time (e.g. a Chocolate Bunny
    and Golden Egg during Sweet Treats Week)." (Seasonal_item)
  - Event table (Event / Introduced / Annual start date / Size / special drops), every row: Canthan
    New Year, 2007, January 31, 20:00, Major, "Special drop: Lunar Token."; Lucky Treats Week, 2007,
    March 14, 19:00, Minor, "Special drops: Four-Leaf Clover and Shamrock Ale."; April Fools' Day, 2007,
    April 1, 07:01, Minor, "Quests."; Sweet Treats Week, 2007, April 10, 19:00, Minor, "Special drops:
    Chocolate Bunny and Golden Egg."; Anniversary Celebration, 2006, April 22, 19:00, Minor, "Special
    drops: Battle Isle Iced Tea, Birthday Cupcake, Bottle Rocket, Champagne Popper, Delicious Cake, Hard
    Apple Cider, Honeycomb, Hunter's Ale, Krytan Brandy, Party Beacon, Sparkler, Sugary Blue Drink, and
    Victory Token."; Dragon Festival, 2006, June 27, 19:00, Major, "Special drop: Victory Token.";
    Wintersday in July, 2008, July 24, 19:00, Minor, "Special drops: Eggnog, Frosty Tonic, Fruitcake,
    Mischievous Tonic, and Snowman Summoner."; Wayfarer's Reverie, 2012, August 25, 19:00, Minor,
    "Special drop: Wayfarer's Mark."; Pirate Week, 2008, September 13, 19:00, Minor, "Special drop:
    Bottle of Grog."; Breast Cancer Awareness Month, 2010, October 1, 07:01, Minor, "Sadie Salvitas
    appears."; Halloween, 2005, October 18, 19:00, Major, "Special drops: Trick-or-Treat Bags.";
    Special Treats Week, 2007, November 21, 20:00, Minor, "Special drops: Hard Apple Cider and Slice of
    Pumpkin Pie."; Wintersday, 2005, December 19, 20:00, Major, "Special drops: Candy Cane Shard,
    Eggnog, Frosty Tonic, Fruitcake, Mischievous Tonic, and Snowman Summoner." "All times are UTC".
  - Lucky Treats Week: "Four-Leaf Clovers and Shamrock Ales will randomly drop from PvE foes." "In Guild
    versus Guild, the opposing Guild Lord drops either 10 Four-Leaf Clovers or 10 Shamrock Ales for
    each player of the winning team when he dies. To prevent exploitation, no rewards are offered if
    (a) the match ends after 28 minutes without either side killing a Guild Lord or (b) the battle ends
    in under 5 minutes".
  - Golden Egg: "a sweet that drops during the Sweet Treats Week from foes and charmable animals in
    PvE." "A player picking up an egg assigned to them also receives 1 point towards the Treasure
    Hunter title."
  - Festival trophies: "There is a chance any kind of monster can drop these trophies."
- **Who it belongs to:** the copy of the map (the event is world-wide).
- **How long:** "After the end of a special event, seasonal items will continue to drop in instances
  that were entered before the end of that event."
- **Interactions:** "Seasonal items that drop from PvE foes are exempt from loot scaling". "In PvP,
  Guild Lords always drop seasonal items during certain special events."
- **Exceptions:** "Warning: Key elements of this item-related article are incomplete."
  (Seasonal_item). "Anomaly. Charmable animals and practice targets ... can drop seasonal items".
- **Ledger:** none.

### 35. Key and lockpick drops (and the Extra Luck bonus)

- **Pages:** `Key.html`, `Lockpick.html`, `Weekly_bonus.html`, `Hard_mode.html`.
- **What it is:** chest keys and lockpicks as loot.
- **What starts it:** a foe dies.
- **What it reads:** the area; normal or hard mode; the weekly bonus.
- **What it changes:** "Keys for chests drop from foes in the associated explorable areas and missions
  in normal mode". "Kurzick Keys and Luxon Keys can also drop from the Echovald Forest foes and the
  Jade Sea foes, respectively, that spawn in Pongmei Valley, even though only Canthan Chests spawn in
  Pongmei Valley." Lockpicks: "Random drop in hard mode"; Eye of the North "Random drop in normal mode";
  "with the exception of Eye of the North foes, Lockpicks only drop from foes in hard mode." Weekly
  bonus 1 "Extra Luck Bonus: Keys and lockpicks drop at four times the usual rate and double Lucky and
  Unlucky title points". "Weekly bonuses change on Mondays at 15:00 GMT/UTC".
- **Who it belongs to:** the assigned character; the bonus is world-wide.
- **How long:** the bonus lasts the week.
- **Interactions:** keys and lockpicks stack (Item_stacking).
- **Exceptions:** "Anomaly. Forbidden Keys also drop from the Assassin's and Ritualist's Construct
  regardless of where they spawn."
- **Ledger:** none.

### 36. Map pieces (Eye of the North)

- **Pages:** `Map_piece.html`, `Charmable_animal.html`.
- **What it is:** four quest items ("Top Left Map Piece, Top Right Map Piece, Bottom Left Map Piece,
  Bottom Right Map Piece") that "suggest that "Koris Deeprunner may be interested in this"".
- **What starts it:** a creature dies in the Far Shiverpeaks or Grothmar Wardowns.
- **What it reads:** the area.
- **What it changes:** "These drop at random from foes, charmable animals, and even allied NPCs in the
  Far Shiverpeaks (including its associated dungeons) and Grothmar Wardowns." "Creatures that are
  killed by other creatures can still drop a map piece." "Map pieces are never assigned; they can be
  picked up by any player." "Map pieces of the same type stack."
- **Who it belongs to:** the copy of the map; unassigned.
- **How long:** the page does not say.
- **Interactions:** charmable animals "In Eye of the North, they drop map pieces."
- **Exceptions:** "Bug. A stack of two or more map pieces appears singular in its description".
- **Ledger:** none.

### 37. Zaishen Coins (not a foe drop)

- **Pages:** `Zaishen_coin.html`, `Zaishen_Strongbox.html`, `Weekly_bonus.html`.
- **What it is:** "a reward trophy obtained by completing Zaishen Challenge Quests, as a random drop
  from Zaishen Strongboxes or as a reward for completing certain non-Zaishen Challenge quests".
- **What starts it:** a Zaishen quest is completed; a Zaishen Strongbox (a PvP present) is opened.
- **What it reads:** the page does not say for strongboxes.
- **What it changes:** "There are three types: Copper, Silver (worth 50 [copper]), and Gold (worth 10
  [silver])." "The cost of 1 [icon stripped] is effectively 500 [icon stripped] and 150 [icon stripped]."
  The collector tables (Tesla, Pokhe, Jessie Llam) are exchanges, not drops; the scrape strips their
  coin icons, so the cost columns cannot be read reliably and are not repeated here.
- **Who it belongs to:** the character.
- **How long:** a permanent item.
- **Interactions:** Weekly bonuses "Zaishen Bounty Bonus", "Zaishen Mission Bonus", "Zaishen Vanquishing
  Bonus": "Double copper Zaishen Coin rewards".
- **Exceptions:** no page read says a foe drops Zaishen Coins.
- **Ledger:** none.

### 38. Domain of Anguish gemstones

- **Pages:** `Anguish_Gemstone.html`, `Hard_mode.html`, `Loot_scaling.html`.
- **What it is:** "the generic name given to the gems found in the Domain of Anguish ... They drop
  rarely as loot from monsters in the Domain of Anguish and are given as reward for completing the
  Mallyx the Unyielding quest." Types: "Margonite Gemstone; Stygian Gemstone; Titan Gemstone; Torment
  Gemstone".
- **What starts it:** a foe in the Domain of Anguish dies; a quest end chest.
- **What it reads:** the area; hard mode (chests).
- **What it changes:** "drop rarely" (no rate). Hard mode doubles "the number of gemstones from chests
  in the Domain of Anguish."
- **Who it belongs to:** the assigned character.
- **How long:** a permanent item.
- **Interactions:** exempt from loot scaling.
- **Exceptions:** none.
- **Ledger:** none.

### 39. Unclaimed Items

- **Pages:** `Unclaimed_Items.html`.
- **What it is:** "a user interface window that appears after your character has been automatically
  teleported (e.g. after successfully completing a mission, dungeon, or mini-mission quests); it
  contains any remaining item drops that were assigned to your character at the time of
  teleportation."
- **What starts it:** "Arriving at an outpost/town when there was a change in location due to game
  mechanics"; "Resigning or map traveling from the explorable area you were automatically teleported
  into due to game mechanics, such as after completion of a dungeon"; in PvP with Zaishen Strongboxes
  assigned, when map traveling during a countdown "[verification requested]".
- **What it reads:** the items still assigned to the character in the original area.
- **What it changes:** "There is a limit of 12 items; any beyond that amount will be lost.[verification
  requested]" "Any unclaimed gold will be lost." "It only covers unclaimed items from the original
  area". Items can be salvaged or identified in it; they cannot be rearranged, equipped or used there.
- **Who it belongs to:** one character.
- **How long:** "Once it appears, it will continue to reappear after you map travel to other outposts
  even if you close the window. It will also reappear for the same character even after switching
  characters or logging out. It will disappear after doing any of the following: Claiming all the
  contents. Zoning to any explorable area, mission, or dungeon."
- **Interactions:** "The window will not appear if you exit the original area using any method other
  than the ones listed above, including: Logging out. Failing a mission. In hard mode, all party
  members wiping with the maximum 60% Death Penalty in an explorable area or dungeon. Talking with an
  NPC to enter another area".
- **Exceptions:** two "[verification requested]" marks, quoted above. "Bug. The window will always be
  behind all other windows".
- **Ledger:** none.

### 40. Items that spawn into the inventory, and the full-inventory fallback

- **Pages:** `Drop.html`, `Present.html`, `Lunar_Fortune.html`, `Royal_Gift.html`,
  `Imperial_Guard_Lockbox.html`.
- **What it is:** presents give their contents into the inventory, except Lunar Fortunes.
- **What starts it:** a present is opened; a special event finale or a boardwalk game gives an item.
- **What it reads:** inventory space; where the character is.
- **What it changes:**
  - "Presents drop items that spawn directly into a character's inventory (excluding Lunar Fortunes,
    which drops the item on the ground)." (Drop)
  - "Items are dropped on the ground in a town when a character does not have enough inventory space
    for items that spawn directly into their inventory during special event finales and Shing Jea
    Boardwalk games. These drops are also assigned to the character." (Drop)
  - Present: "To open a stackable present, a character must have at least one inventory slot available
    and not be in a PvP outpost (with the exception of guild halls) or area ...; an exception to this
    are Lunar Fortunes, which can be opened without an inventory slot available and cannot be opened in
    a guild hall, outpost, PvP area or town."
  - Lunar Fortune: "Unlike other presents, Lunar Fortune content items drop on the ground and are
    assigned to the character that used the fortune." "Double-click to use while in an explorable
    area." Table (Item or blessing / Benefit / Estimated rate), every row: Lucky Aura, "One of the
    requirements to spawn the Silver Vaettir.", 9%; Lunar Blessing, "Boosts all attributes by 1 while
    in the area.", 10%; Spiritual Possession, "Changes display (similar to being Drunk).", 10.5%; 100
    [gold], "Cash!", 31%; Bottle Rocket, "1 Party Animal point", 14%; Champagne Popper, "1 Party Animal
    point", 13%; Sparkler, "1 Party Animal point", 13%; Miniature (the year's: Pig 2007, Celestial Rat
    2008/2020, Ox 2009/2021, Tiger 2010/2022, Rabbit 2011/2023, Dragon 2012/2024, Snake 2013/2025, Horse
    2014/2026, Sheep 2015/2027, Monkey 2016/2028, Rooster 2017/2029, Dog 2018/2030, Pig 2019/2031),
    0.5%. "(Numbers add to more than 100% due to rounding.)" "The drop rate for each miniature is
    presumed to be the same 0.5%; ... within the range (0.45%-0.65%) confirmed by John Stumme".
    Messages: "Something special is in your future!" (Lucky Aura); "You will celebrate a festive new
    year!" (Bottle Rocket, Sparkler or Champagne Popper); "You will find bad luck in this new year...or
    bad luck will find you!" (Spiritual Possession); "You will have a prosperous new year!" (100 gold);
    "Your new year will be a blessed one!" (Lunar Blessing); "Your new year will be blessed by the
    celestials themselves!" (miniature).
  - Royal Gift: "Opening a gift randomly adds one of the items below to the character's inventory with
    broad approximations of the probabilities": Consumables (38%) - Armor of Salvation, Essence of
    Celerity, Grail of Might, 1-5 Krytan Brandy, 1-5 Krytan Lokum, Powerstone of Courage, Scroll of
    Resurrection, 1-5 Shining Blade Rations, Star of Transference; Miniatures (0.6%) - Miniature
    Evennia, Miniature Livia, Miniature Princess Salma; Scrolls (25%) - Scroll of Adventurer's Insight,
    Berserker's, Hero's, Hunter's, Rampager's, Slayer's Insight; Summoning Stones (3%) - Shining Blade
    War Horn; Others (32%) - Expert Salvage Kit, 1-5 Lockpicks, Medal of Honor, Perfect Salvage Kit,
    Superior Identification Kit.
  - Imperial Guard Lockbox: "Opening a lockbox randomly adds one of the items below to the character's
    inventory": 1 Battle Isle Iced Tea (10.3% chance); 1 Delicious Cake (11.7% chance); 1 Party Beacon
    (12.2% chance); 1 Miniature Minister Reiko (0.9% chance); 1 Miniature Ecclesiate Xun Rao (0.9%
    chance); 3 Tengu Support Flares (13.6% chance); Unique Weapons (37.6% chance) - Bei Chi's Bulwark,
    Claw of the Whispered, Ganshu's Record, Oroku's Slicers, Phoenix's Retribution, Plague-Soaked
    Stave, Shattered Illusion, Unending Night's Grasp, Vision of Purity, Xun Rao's Absolution, Xun Rao's
    Command, Xun Rao's Justice, Xun Rao's Quill; 1 Imperial Panda License (0.3% chance); 10 Lockpicks
    (12.2% chance).
- **Who it belongs to:** one character.
- **How long:** a permanent item; a Lunar Fortune drop is assigned as other drops.
- **Interactions:** Lunar Fortune can only be opened in an explorable area, so its ground drop is in a
  running map.
- **Exceptions:** "Bug. The Identification Kits and Salvage Kits generated by this present do not
  display their merchant value in the tooltips." (Royal Gift). "Anomaly. Lockboxes are not tradeable"
  (Imperial Guard Lockbox).
- **Ledger:** R120 ("Picking up with a full inventory picks nothing up, and the player gets a message")
  is about pickup, not about items spawned into the inventory; the wiki's full-inventory fallback for
  finales (dropped on the ground, assigned) is a different case and does not conflict.

### 41. A player drops an item from the inventory

- **Pages:** `Drop.html`.
- **What it is:** "When not in a guild hall, outpost, town or PvP instance, players can drop any item
  (with some exceptions) from their character's inventory onto the ground."
- **What starts it:** the player drops an item.
- **What it reads:** the kind of map; the item ("with some exceptions", not listed on the page).
- **What it changes:** the item goes onto the ground. The page does not say who may pick it up.
- **Who it belongs to:** the character, then the copy of the map.
- **How long:** the page does not say.
- **Interactions:** none stated.
- **Exceptions:** "(with some exceptions)" - not listed.
- **Ledger:** R114 ("An item cannot be dropped in an outpost") agrees; the wiki adds guild halls, towns
  and PvP instances. R115 ("In an explorable a dropped item is spawned on the ground with no owner")
  and R116 ("Everyone in the party sees a dropped item, and anyone can pick it up"): the Drop page does
  not speak of the owner of a player-dropped item, so it neither agrees nor disagrees. E51 (the client
  refuses a drop outside an explorable map, during a cinematic, for flag bit `0x100`, for a non-empty
  bag) agrees with "When not in a guild hall, outpost, town or PvP instance" and gives the "some
  exceptions". E46, E47, E49, E50 are the wire of this and do not conflict.

### 42. Picking up a drop, and stacking on pickup

- **Pages:** `Assign.html`, `Item.html`, `Item_stacking.html`.
- **What it is:** taking an item off the ground into the inventory.
- **What starts it:** a character picks up an item.
- **What it reads:** the item's assignment; inventory space.
- **What it changes:** "Inventory items are added to your inventory when picked up". "When items are
  automatically added to a container - by picking them up off the ground, receiving them in a trade,
  or dragging them onto a bag icon or storage tab - partial stacks of that item in the container will
  be filled before an empty inventory slot is taken." "If an item is stackable, up to 250 copies of it
  can be held in one stack." Picking up ends the assignment (entry 3).
- **Who it belongs to:** the character.
- **How long:** -
- **Interactions:** hotkeys ignore items assigned to others (entry 3). Bundles "can only be carried in
  your character's hands, replacing any weapon and offhand item you have equipped" (Item).
- **Exceptions:** none.
- **Ledger:** R120 (full inventory picks nothing up, with a message) - the pages read do not say what
  happens on a full inventory; no conflict. R119 leaves open whether stacks merge when one is put on
  another; Item_stacking says "you can combine them by dragging one over the other; if there are more
  than 250 units total, the stack dragged into will be filled and overflow will remain in the original
  stack" - this answers R119's open point. E53 (the server performs a merge by a count change and a
  removal) agrees with it in kind. E50 and E56 (250 per stack) agree.

### 43. Unassigned items placed at fixed spots on arrival

- **Pages:** `Item.html`.
- **What it is:** "Sometimes you may find an unassigned item lying on the ground, such as a Red Iris
  Flower, they are randomly spawned at predesignated locations upon a party member arrival."
- **What starts it:** a party member arrives in the map.
- **What it reads:** predesignated locations.
- **What it changes:** an unassigned item appears on the ground.
- **Who it belongs to:** the copy of the map.
- **How long:** the page does not say.
- **Interactions:** none stated.
- **Exceptions:** none stated.
- **Ledger:** none.

### 44. Quest item drops

- **Pages:** `Quest_item.html`, `Assign.html`.
- **What it is:** items needed for a quest.
- **What starts it:** "They may be given out by the quest giver when the quest is accepted, dropped from
  an enemy that is killed, or retrieved from a specific NPC or interactive object."
- **What it reads:** "Most quest items are obtainable when the associated quest is active."
- **What it changes:** quest items are not assigned: "Items (other than gold coins and quest items) that
  drop from foes in PvE are randomly assigned". Quest items are common rarity and cannot be
  identified.
- **Who it belongs to:** the party / copy of the map.
- **How long:** the page does not say.
- **Interactions:** "Occasionally, you can get quest items even if you don't have the associated
  quest."
- **Exceptions:** none.
- **Ledger:** none.

### 45. Experience and passage scrolls as drops

- **Pages:** `Passage_Scroll.html` (same as `Scroll.html`), `Boss.html`, `Hard_mode.html`,
  `Chest_of_Woe.html`, `Underworld_Chest.html`.
- **What it is:** consumable scrolls that drop as loot.
- **What starts it:** a boss dies (XP scrolls; passage scrolls in hard mode); a foe in FoW/UW dies; an
  end chest is opened.
- **What it reads:** boss or not; the area; hard mode.
- **What it changes:** Common XP scrolls "are available as loot from bosses and (in the later parts of
  each campaign) from merchants": "Scroll of Adventurer's Insight - ... 1.5x experience gain for 10
  minutes. Scroll of Hunter's Insight - ... 1.75x experience gain, lasts until party fails to kill a
  boss for 5 minutes. Scroll of Rampager's Insight - ... 2x experience gain, lasts until party fails to
  kill an enemy for 30 seconds." Rare XP scrolls "are available as loot from bosses, from certain
  collectors, and from rare scroll traders": "Scroll of Hero's Insight - ... 2x experience gain for 10
  minutes. Scroll of Slayer's Insight - ... 2.5x experience gain, lasts until party fails to kill a
  boss for 5 minutes. Scroll of Berserker's Insight - ... 3x experience gain, lasts until party fails
  to kill an enemy for 30 seconds." Scroll of the Lightbringer is not boss loot ("excluding Scroll of
  the Lightbringer", Boss). Passage scrolls to FoW and UW: "available from Pokhe, rare scroll traders,
  from boss loot, or from their respective explorable areas (from the area's reward chest or as loot
  from any foe in the area)".
- **Who it belongs to:** the assigned character.
- **How long:** a permanent item until used.
- **Interactions:** scrolls are exempt from loot scaling. "The Scroll of Resurrection ... never drops as
  loot."
- **Exceptions:** none.
- **Ledger:** none.

---

## Part 2 - where it sits

Terms are from `config/flavors/Vanilla/World/skills/terms.json`, written `field:term`.

| # | entry | part of the simulation, and why | events (terms) | keeps |
|---|---|---|---|---|
| 1 | Foe drop | the running copy of a map: a body dies there and items appear on its ground | waits for `when:creature_dies`; reads `if:creature_type` (boss), `if:chance`; no term "an item falls to the ground" | state for the run of the copy (the ground item) |
| 2 | Boss loot | the running copy of a map: the boss's death and its ground items | `when:creature_dies` with `if:creature_type` (boss); `do:morale_boost` (same death); no term "drops up to four items and a pile of gold" | state for the run of the copy |
| 3 | Item assignment | the running copy of a map: an owner and a ten-minute clock on a ground item | waits for `when:creature_dies`; reads `if:proximity_to_creature` (compass range, chests); no term "assigned to a single ally" / "assignment expires" | state for the run of the copy |
| 4 | Gold drops and sharing | the running copy of a map (coins on the ground, split at pickup); the gold then lands on the character | `when:creature_dies`; no term "picks it up ... evenly divided among party members" | the coins: state for the run; the gold: saved with the character |
| 5 | Party size and drops | the running copy of a map: shares are drawn among the party present | `when:creature_dies`; no term "chance of being assigned ... equal for each party member" | nothing beyond entry 3 |
| 6 | Loot scaling | the running copy of a map: scales drops by party size and kill speed in the copy | `when:party_kills`; no term "scaled to your party size and to the speed at which enemies are killed" | state for the run of the copy (kill pace) |
| 7 | Anti-farm code | the running copy of a map (first kills after entry); speculatively the character or account | `when:party_kills`; no term "drop rate from the first foes killed in the area is less than normal" | state for the run of the copy; possibly saved per character/account (speculative) |
| 8 | No drops (resurrected, animals, targets) | the running copy of a map: a property of the dying body | `do:no_drops_or_experience`; `when:creature_dies` | nothing |
| 9 | Rarity of a drop | the running copy of a map creates the item; the item's properties then live in the item record | no term "rarity ... values within the lower half / second highest quarter / top quarter of their range" | saved with the item (character) |
| 10 | Unique items | the running copy of a map (a boss's drop) | `when:creature_dies` with `if:creature_type` (boss); no term "unique item" | saved with the item |
| 11 | Identification | outside the running map: an inventory action on the character, anywhere | `when:item_used` (identified); no term "unlock those upgrades for use in PvP" | saved with the item; the unlock saved with the account |
| 12 | Wisdom title | outside the running map: the account's title | `when:item_used`, `if:identification`, `do:title_points` (Wisdom), `kind:title` (account); `change:item_rewards` (salvage keep chance) | saved with the account |
| 13 | Trophies | the running copy of a map (foe death) | `when:creature_dies`, `if:creature_type` (boss: up to three) | saved with the item |
| 14 | Salvage item drops | the running copy of a map (foe death, chest) | `when:creature_dies`; no term "Higher level monsters tend to drop salvage armor with higher armor ratings" | saved with the item |
| 15 | Crafting material drops | the running copy of a map; map content says which foe drops which material | `when:creature_dies`; no term "drop frequently from certain types of monsters" | saved with the item |
| 16 | Ectoplasm and Obsidian Shard | map content (which areas and creatures drop them) acted on in the running copy | `when:creature_dies`; no term "Random drop from creatures in ..." / "Always drops from the ... Chest" | saved with the item |
| 17 | Dye drops | the running copy of a map | `when:creature_dies`; no term "Black and white dyes drop less frequently" | saved with the item |
| 18 | Skill tome drops | the running copy of a map (hard mode, by foe profession) | `when:creature_dies`, `if:profession`, `if:creature_type` (boss: elite) | saved with the item |
| 19 | Locked chests | map content places them (radius around a spot, up to five) and the running copy holds who opened each | no term "a player enters a zone" (spawn); no term "a chest is opened"; `if:holding_item` (key or lockpick); `do:title_points` (Treasure Hunter) | state for the run of the copy (opened-by set); title saved with the account |
| 20 | Chest-opening dialogue | the running copy of a map: the interaction with a chest object | no term "attempts to open a chest"; `if:holding_item` | nothing |
| 21 | Locked Chest (HM, EotN) | map content and the running copy (hard mode flag) | no term "a chest is opened"; `if:holding_item` (lockpick) | state for the run of the copy |
| 22 | Lockpick retention | the running copy of a map at the opening; reads the character and the account | `if:chance`, `if:level_or_rank` (level, Treasure Hunter rank, Lucky rank); `do:inventory_item` (lockpick used up) | nothing new (reads saved titles) |
| 23 | Treasure Hunter title | outside the running map: the account's title, fed by openings inside it | `do:title_points`, `kind:title` (account); `change:item_rewards` (salvage), no term "lockpick retention bonus" | saved with the account |
| 24 | Lucky and Unlucky (lockpicks) | outside the running map: the account's titles, fed by openings inside it | `if:chance`, `do:title_points`, `kind:title` (account) | saved with the account |
| 25 | Generic unlocked chests | map content places them; the running copy assigns drops by compass range | no term "a player clicks on it"; `if:proximity_to_creature` (compass range) | state for the run of the copy |
| 26 | Quest and mission item chests | map content, tied to a quest; acted on in the running copy | no term "the chest is opened"; no term "Only appears when this quest is active" | state for the run of the copy |
| 27 | Single-item random reward chests | the running copy of a map: spawned on a quest's completion | no term "a quest is completed"; `if:proximity_to_creature` (compass range) | state for the run of the copy |
| 28 | End chests | the running copy of a map: spawned on an objective or boss death, opened once per player | `when:creature_dies` (Urgoz, Dhuum, dungeon bosses); no term "complete all quests" / "win a match" | state for the run of the copy (who opened) |
| 29 | Hidden Treasure | map content (fixed points, random radius) revealed in the running copy | `do` of Light of Deldrimor is a skill; no term "hidden objects ... revealed"; no term "use a treasure once per visit" | state for the run of the copy (who took it); gold saved with the character |
| 30 | Treasure (Nightfall) | the running copy of a map for the opening; quality and the ~30-day wait belong to the character | no term "opening treasure"; no term "Quality decreases permanently for a character" | saved with the character (count revealed, last opening per treasure) |
| 31 | Hard mode drops | the running copy of a map: a flag of the copy chosen at entry | no term "hard mode"; `when:creature_dies` | state for the run of the copy (the flag) |
| 32 | Favor of the Gods | outside the running map: a world-wide state, read by every copy | `change:item_rewards` (rare drops); `ends:period_ends` (favor of the gods); no term "twenty announcements" | world state, kept by the game world |
| 33 | Zaishen Chest | the running copy of a map (Isle of the Nameless), with an account counter | `if:holding_item` (Zaishen Key); `do:title_points` (Zaishen) | per-account counter (keys used), saved with the account |
| 34 | Seasonal and festival drops | the running copy of a map, reading the event calendar fixed at the copy's entry | `when:creature_dies`; `ends:period_ends`; no term "special event" | the event state at entry, for the run of the copy |
| 35 | Key and lockpick drops | the running copy of a map; the weekly bonus is world state | `when:creature_dies`; `ends:period_ends` (the week); no term "Extra Luck Bonus" | nothing beyond the item |
| 36 | Map pieces | the running copy of a map; map content (which areas) | `when:creature_dies` (also by other creatures); no term "never assigned" | state for the run of the copy |
| 37 | Zaishen Coins | outside the running map: quest rewards and PvP presents | no term "completing Zaishen Challenge Quests" | saved with the character |
| 38 | Anguish gemstones | the running copy of a map (Domain of Anguish) | `when:creature_dies`; no term "complete the Mallyx the Unyielding quest" | saved with the item |
| 39 | Unclaimed Items | outside the running map: kept with the character after the copy is left by a forced move | no term "automatically teleported"; `ends:zoning` (disappears on zoning to an explorable) | saved with the character (survives logout) |
| 40 | Items spawned into the inventory | outside the running map for presents; the Lunar Fortune drop and the finale fallback are in a running map or town | `when:item_used` (present opened); `do:inventory_item`; no term "drops the item on the ground" | saved with the character |
| 41 | A player drops an item | the running copy of a map: the item becomes a ground body | no term "drop any item ... onto the ground"; nearest is `do:bundle` (bundles only) | state for the run of the copy |
| 42 | Pickup and stacking | the running copy of a map (ground to inventory); the stack then lives with the character | no term "picked up"; `do:inventory_item` (gained) | saved with the character |
| 43 | Unassigned items at fixed spots | map content, placed in the running copy on a party member's arrival | no term "upon a party member arrival"; `when:in_area` is for skills, not map arrival | state for the run of the copy |
| 44 | Quest item drops | the running copy of a map, reading the party's active quests | `when:creature_dies`; no term "when the associated quest is active" | state for the run of the copy |
| 45 | Scroll drops | the running copy of a map (boss death, FoW/UW foes, end chests) | `when:creature_dies`, `if:creature_type` (boss); the scrolls' own effects use `when:party_fails_to_kill` / `ends:party_fails_to_kill` and `applies_to:combat_xp` | saved with the item |

Count by part of the simulation, by the first part each line names (45 entries):

- the running copy of a map: 30 (1-10, 13-15, 17, 18, 20, 22, 27, 28, 30, 31, 33-36, 38, 41, 42, 44,
  45)
- map content: 7 (16, 19, 21, 25, 26, 29, 43); 19, 21, 25, 26 and 29 also keep state in the running
  copy
- outside the running map: 8 (11, 12, 23, 24, 32, 37, 39, 40)
- the simulation contract, scheduling many copies, the enemy AI, the mechanics model: 0.

---

## Cross-cutting rules

- **Who gets an item drop.** Foe item drops: one random party member, equal chance each, heroes,
  henchmen and assisting allied NPCs included; shares that fall to heroes, henchmen or NPCs do not
  appear in the world (Assign, Drop, Henchmen). Locked chests and quest-end/elite/dungeon chests: the
  opener, once per character per instance (Chest). Unlocked generic and single-item reward chests: a
  random party member "within compass range", heroes and henchmen included (Chest, chest subpages).
  Gold coins, quest items and map pieces: not assigned (Assign, Map_piece). Hidden Treasure and
  Treasure gold: straight into the opener's inventory, not shared (Hidden_Treasure, Treasure).
- **When an assigned item becomes free.** Ten minutes, the owner leaving the instance, or pickup,
  "whichever comes first" (Assign); "Unclaimed drops become unassigned after ten minutes or if the
  assigned character leaves the area" (Drop).
- **Gold is split at pickup, not at drop**, evenly over party members including heroes and henchmen,
  whose part "is removed from the game" (Drop, Gold).
- **One death, several drop rolls.** A non-boss foe: one item or one pile of gold, plus seasonal items
  ("one of each seasonal item at the same time") during an event. A boss: up to four items and a pile
  of gold; trophies in stacks up to three (Drop, Seasonal_item, Trophy).
- **What scales and what does not.** Common (white) items and gold scale with party size and kill
  speed; tomes, scrolls, dye, rare materials, DoA gemstones, gold items, green items and event items
  do not (Loot_scaling, Anti-farm_code, Farming, Seasonal_item).
- **Modifiers on the chance of better drops.** Hard mode ("more likely to drop rare items"; "average
  number of uncommon and rare item drops has been increased"); favor of the gods ("the drop rate of
  rare items increases"); the key's value for chest rarity ("80 keys never return gold ... 600 keys tend
  to release max weapons"); the Extra Luck weekly bonus for keys and lockpicks ("four times the usual
  rate"). None of the pages gives a base chance per rarity.
- **What is decided when.** "Identification reveals the hidden properties of an item, which are
  defined when the item is dropped." (Identification) Whether drops are "seeded when the party enters
  an area" is disputed (Anti-farm_code). Seasonal drops follow the event state at the instance's entry
  ("seasonal items will continue to drop in instances that were entered before the end of that event").
- **Chest spawn timing.** "Locked chests spawn when a player enters a zone"; some spawn on quest popups;
  never near the entry point; up to five per zone; none in Nightfall cooperative missions, Riverside
  Province or quest-entry instances (Chest, Key).
- **Hard mode replaces chests and gates some drops.** Keyed chests become Locked Chests; tomes from foes
  only in hard mode; lockpicks from foes only in hard mode outside Eye of the North; FoW/UW passage
  scrolls from bosses only in hard mode outside FoW/UW; end-of-dungeon and elite-mission chest rewards
  doubled (Hard_mode).
- **On leaving.** Assigned items still on the ground when a character is moved by the game go to the
  Unclaimed Items window (up to 12, gold lost); leaving any other way loses them (Unclaimed_Items).
- **Titles fed by drops and chests (account):** Treasure Hunter (high-end chest openings, assigned
  Golden Eggs), Lucky/Unlucky (lockpick kept/broken), Wisdom (identifying unidentified gold items),
  Zaishen (5 per Zaishen Chest). Treasure Hunter and Lucky raise lockpick retention; Treasure Hunter
  and Wisdom raise the chance to keep an item when salvaging, and the two stack.

## Pages met and not read

Category:Drops ectoplasm; Category:Drops obsidian shard; Category:Trophies; Category:Seasonal items;
List of Wintersday items; Treasure Hunter/Cost analysis; Chest run; Royal Gift/Drop rate; "Drop rates
for the Zaishen Chest"; Imperial Guard Lockbox "Drop rate data"; Kanaxai's Chest; Stygian Chest; Titan
Chest; Torc'qua Chest; Ravenheart Chest; Citadel Chest; Wintersday Chest; each dungeon reward chest by
name (Arachni's Spoils, Bogroot Chest, Chest of Burrows, Chest of Kathandrax, Chest of Wintersday Past,
Destroyer Chest, Dragrimmar Chest, Eldritch Chest, Fendi's Chest, Havok's Chest, Hidesplitter's Chest,
Irontoe's Chest, Mountain Heart Chest, Murakai's Chest, Oola's Chest, Prismatic Chest, Zoldark's
Chest, Chest of the Slaver and its four variants, Hierophant's Chest); Wrecked Catapult; Corsair
Chest; Old Chest; the regional chest pages (Ascalonian Chest ... Demonic Chest, Phantom Chest,
Obsidian Chest); the regional key pages; Boss Key; Dungeon Key; Golden Egg (item effect); Shamrock
Ale; Chocolate Bunny; Candy Cane Shard; Lunar Token; Victory Token; Trick-or-Treat Bag; Wayfarer's
Mark; Reward trophy sections other than "Special event" and "Notes"; Coffer of Whispers; Zaishen
Strongbox variants (Champion's, Gladiator's, Hero's, Strategist's); Present (bundle); Polymock piece;
Mission rewards; Vanquishing (read only for drop lines; none on drops beyond lockpick and merchant
advice); Morale boost; Boss Bounty; Blessing of the Kurzicks; Insect Hunt; Signet of Capture;
ArenaNet:Developer updates/20070420; Item rarity sections on PvP items; Salvage (read only for drop
lines); Perfect/Max (read only its head); Weapon (no drop lines found); Party (no drop lines beyond
item spells); Hero (no drop lines); Collector; Nicholas the Traveler; Thackeray's Scavenger Hunt;
Shing Jea Boardwalk; Guild Lord; Silver Vaettir; Red Iris Flower; Koris Deeprunner; Light of Deldrimor
quest "Destructive Research".

## Pages asked for that could not be found under that name

- `Item_assignment` - no such page; the mechanic is `Assign.html` (searched the path list for
  "assign"; found `Assign.html`, read).
- `Item_drop`, `Drop_rate`, `Drop_rates` - no such pages (searched "drop_rate", "item_drop", "loot_");
  the subject is `Drop.html`, `Loot_scaling.html`, `Anti-farm_code.html`, all read.
- `Gold_coins` / `Gold_Coin` - no such pages (searched "gold_coin"); `Gold.html` (titled "Currency",
  same as `Money.html`) read.
- `Unidentified_item` - no such page; `Unidentified.html` and `Identification.html` (same text) read.
- `Party_size` - no such page (searched "party_size"); covered by `Assign.html`, `Anti-farm_code.html`,
  `Loot_scaling.html`.
- `Junk` - no page on junk drops (searched "junk"; only `Sack_of_Random_Junk.html`, a present, and
  `Bejunkan_Pier.html`); `Sack_of_Random_Junk` was not read.
- `Obsidian_Shard.html` - in the scrape this file is a maintenance page ("The Guild Wars Wikis are
  undergoing maintenance."); read `Obsidian_Shards.html` instead.
- `Black_Dye.html` - the fetch returned empty through the text filter; the file's title is "Dye - Guild
  Wars Wiki", the same page as `Dye.html`, which was read.
- `Dungeon_Chest.html` and `Chest_drop.html` - both are the `Chest` page; read once.
- `Festival_trophy.html` - redirects to the Reward trophy page; its special-event and notes sections
  were read.
