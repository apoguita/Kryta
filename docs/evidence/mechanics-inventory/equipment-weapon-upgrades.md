# Equipment: weapon upgrades and inscriptions, read from the wiki

Group: weapon upgrades and inscriptions. Read under `BRIEF-equipment.md` on 2026-12-02 from the scrape
`frenkey-derp/scraped_wiki`, folder `pages/`. Every fact below names the page file it came from (the
`.html` suffix is left off). Numbers and texts are quoted as the pages give them; where two pages
disagree, both are quoted and the disagreement is marked **DISAGREE**.

Page files read in full (some are the same page under several names; the scrape stores a redirect as a
full copy of its target):

- `Weapon_upgrade` = `Upgrade` = `Upgrades` = `Upgrade_component` = `Weapon_modifier` (same text)
- `List_of_weapon_upgrades` = `Weapon_bonus` (same text)
- `Inscription` = `Inscriptions` = `Inscription.1` = `Off-hand_inscriptions`, and all 52
  `%22<inscription name>%22` pages (each is a full copy of `Inscription`; checked byte for byte)
- `Inherent_mod` = `Inherent_modifier`
- `Customization` = `Customized_weapon`
- `Item_spell` = `Item_spells`
- `Item_stacking`, `Stacking`, `Effect_stacking`
- prefixes: `Barbed`, `Crippling`, `Cruel`, `Heavy`, `Poisonous`, `Silencing`, `Ebon`, `Fiery`, `Icy`,
  `Shocking`, `Furious`, `Sundering`, `Vampiric`, `Zealous`, `Adept`, `Defensive`, `Hale`, `Insightful`,
  `Swift`
- suffixes: `Of_Defense`, `Of_Shelter`, `Of_Warding`, `Of_Enchanting`, `Of_Fortitude`, `Of_Devotion`,
  `Of_Endurance`, `Of_Valor`, `Of_Attribute`, `Of_Mastery`, `Of_Swiftness`, `Of_Aptitude`,
  `Of_Quickening`, `Of_Memory`, `Of_slaying` = `Of_Charrslaying` = `Of_Deathbane`,
  `Of_the_(Profession)`
- inherent-only: `Zealous_strength`, `Vampiric_strength`, `15^50`,
  `Gallery_of_non-unique_weapons_with_inherent_prefixes`
- component pages: `Axe_Haft`, `Axe_Grip`, `Sword_Hilt`, `Sword_Pommel`, `Dagger_Tang`,
  `Dagger_Handle`, `Hammer_Haft`, `Hammer_Grip`, `Scythe_Snathe`, `Scythe_Grip`, `Bow_String`,
  `Bow_Grip`, `Spearhead`, `Spear_Grip`, `Staff_Head`, `Staff_Wrapping`, `Wand_Wrapping`,
  `Shield_Handle`, `Focus_Core`
- cross-cutting: `HCT`, `HSR`, `20^20`, `Perfect`, `Requirement`, `Damage_calculation`,
  `Armor_calculation`, `Armor_penetration`, `Life_Draining`, `Adrenaline`, `Energy_gain` (weapon rows
  and notes), `Activation_time` (cap and upgrade sections), `Recharge_time` (cap section),
  `Weapon_set`, `Weapon_swapping`, `Salvage`, `Highly_salvageable`, `Inscribable`, `Unique_item` (first
  paragraphs), `Damage_type`

---

## Part 1 - the inventory

### A. The framework

#### A1. Upgrade component (weapon upgrade, weapon modifier)
- Pages: `Weapon_upgrade` (= `Upgrade_component`, `Weapon_modifier`).
- What it is: "Upgrade components are items that are used to upgrade existing armor or weapons. They
  are applied by double clicking the upgrade item and then clicking once on the target item."
- Reads: the item type, which decides the component kind:

  | Item type | Prefix | Suffix | Inscriptions |
  |---|---|---|---|
  | Armor | Insignia | Rune | - |
  | Axe | Axe Haft | Axe Grip | Equippable item, Weapon, Martial weapon |
  | Hammer | Hammer Haft | Hammer Grip | (as Axe) |
  | Sword | Sword Hilt | Sword Pommel | (as Axe) |
  | Daggers | Dagger Tang | Dagger Handle | (as Axe) |
  | Scythe | Scythe Snathe | Scythe Grip | (as Axe) |
  | Bow | Bow String | Bow Grip | (as Axe) |
  | Spear | Spearhead | Spear Grip | (as Axe) |
  | Staff | Staff Head | Staff Wrapping | Equippable item, Weapon, Spellcasting weapon |
  | Wand | - | Wand Wrapping | (as Staff) |
  | Shield | - | Shield Handle | Equippable Item, Shield |
  | Focus item | - | Focus Core | Equippable Item, Focus item |

- Changes: the item gains the component's bonus. Naming: "Prefix upgrades will add their own adjective
  before the name of the item"; "Suffix upgrades will add their own adjective after the name"; "Items
  dropped or upgraded with two components will display both names at once ... a Fiery Sword Hilt and a
  Sword Pommel of Fortitude, it would become a Fiery Sword of Fortitude." "While inscriptions do not
  affect the name of the item they modified, the inscription will be shown complete with its own name in
  the item's hover display."
- When it applies and how it ends: the page does not say beyond application by double-click.
- How it stacks: the page does not say.
- Limits: "Only items with an item rarity of blue or greater drop with upgrade components; the original
  item must be identified before any upgrades can be applied or salvaged." "Green weapons from any
  campaign cannot be upgraded with mods at all (exception: Keiran's Bow)." "Noninscribable Wands, Foci
  and Shields from the Prophecies and Factions campaigns cannot be upgraded with any kinds of mods at
  all." "Most other items can be upgraded using a suffix component ... Those same items can usually also
  be upgraded with a prefix component, if they exist". "Weapons from Nightfall, Eye of the North, from
  the end-chests in elite missions in Factions and the Hall of Heroes chest, and all PvP weapons are
  inscribable."
- Interactions: PvP: "Weapons found by role-playing characters that are at least uncommon will have at
  least one upgrade component attached. When these items are identified, their upgrade components are
  unlocked for PvP on your account."
- Exceptions: none stated.

#### A2. Inscription (the slot)
- Pages: `Inscription` (and its copies, see above), `Inscribable`.
- What it is: "An inscription is a salvageable upgrade component that can be applied to equippable
  primary or off-hand weapons with an inscription slot."
- Reads: inscription colour against item kind:

  | Colour | Equippable item |
  |---|---|
  | Teal | All weapons |
  | Blue | Martial weapons |
  | Green/Yellow | Spellcasting weapons |
  | Bronze | Focus items or shields |
  | Lilac/Yellow | Focus items |
  | Gold | All equippable items |

- Changes: see the inscriptions in section D.
- When / ends: the page does not say beyond being applied.
- Stacks: the page does not say for inscriptions in general (see `Effect_stacking`, section F).
- Limits: "In inscribable items, the inscription takes the place of the inherent mod on martial weapons
  and staves and one of the two inherent mods on wands, shields, and focus items." "You can replace the
  inscriptions on Destroyer, Imperial and Tormented martial weapons and staves." "You can upgrade the
  empty inscription slot of the unique Keiran's Bow." "You cannot replace the "embedded" inscriptions in
  The Bison Cup and Sharptooth's Shield." `Inscribable`: "The text "Inscription: None" or "Inscription:
  <Inscription name>" in the weapon description reveals that an item is inscribable. If the description
  does not contain this text, the weapon cannot be inscribed."
- Interactions: acquisition lists (Nightfall/EotN blue, purple or gold drops "has a chance of carrying
  an inscription slot and inscription"; Urgoz's and Kanaxai's elite chests "guaranteed"; Chest of Woe and
  Underworld Chest "guaranteed"; Hall of Heroes elite chest "has a chance"). "Some inscriptions cannot be
  unlocked at Priests of Balthazar unless your account includes Nightfall."
- Exceptions: "[Anomaly] An extremely small number of weapons in circulation carry an inherent
  inscription and an inscription slot. Currently, all known exploits or game errors that produced them
  have been resolved." "[Anomaly] Identifying the inscribable item with no merchant value which has been
  upgraded with the Show me the money! inscription may reveal the non-zero value; however, such item
  cannot be sold to a merchant."

#### A3. Inherent modifier
- Pages: `Inherent_mod` (= `Inherent_modifier`).
- What it is: "An inherent modifier is an item upgrade that cannot be changed or salvaged; they are part
  of the weapon itself. The term is used strictly to indicate a built-in inscription, but can also be
  used loosely to describe invariable modifiers (e.g. the prefix on a Fiery Gladius) or universal
  bonuses (e.g. the +10 energy available to any staff with maximum stats)."
- Reads: item source and type:

  | Item source/type | Inherent | Inscription | Suffix |
  |---|---|---|---|
  | Prophecies / Factions weapon [1] | 1 | 0 | 1 |
  | Prophecies / Factions off-hand [1] | 2 | 0 | 0 |
  | Nightfall / Eye of the North weapon | 0 | 1 | 1 |
  | Nightfall / Eye of the North off-hand | 0 | 1 | 1 [2] |

  [1] "Exceptions may exist in post-Nightfall update content. Such items would have the same properties
  as Nightfall/EotN items." [2] "Salvaged off-hand components can only be re-applied to inscribable items
  and therefore cannot be used with Prophecies/Factions items".
- Changes: the same bonuses as the inscriptions (section D) and the inherent-only list (section E).
- When / ends: the page does not say.
- Stacks: "An important functional difference between inherent modifiers and inscriptions is that
  inscriptions providing armor are calculated as part of the core armor in the armor calculation, while
  inherent modifiers are calculated as part of the bonus armor, which is capped." Example quoted: "ward
  against elements (+24 vs elemental damage) with an off-hand with the inscription "Leaf on the Wind"
  (+10 armor vs cold damage) will provide +34 vs cold damage, however the same ward with an off-hand
  providing armor +10 vs cold damage inherently will only offer +25 armor vs cold damage (since both the
  +24 and +10 are counted as bonus armor and bonus armor is capped at 25)."
- Limits: "Inherent modifiers with attribute-specific bonuses can be found in items with a non-matching
  attribute, e.g. shields with a chance to boost rank in a spellcaster attribute." Example item: "Wooden
  Buckler / Armor: 16 (Requires 13 Tactics) / Health +43 (while Enchanted) / Illusion Magic +1 (19%
  chance while using skills)".
- Interactions: "Weapons using inherent modifiers are often referred to as old school."
- Exceptions: "[Anomaly] An extremely small number of weapons in circulation carry an inherent mod and
  an inscription slot."

#### A4. Customization
- Pages: `Customization` (= `Customized_weapon`), `Damage_calculation`.
- What it is: "To customize something in Guild Wars means to attune an item to a specific character.
  This makes the item only usable by that specific character or their heroes. The process cannot be
  reversed."
- Reads: the character the item is customized for.
- Changes: "When a weapon is customized for a character, it deals 20% more base damage."
  `Damage_calculation`: "Weapon customization increases Base Damage by 20%, or a 1.20 multiplier."
- When / ends: while the customized weapon is wielded by that character or "any hero bound to that
  character; that hero gains the 20% damage bonus." Never ends: "The process cannot be reversed."
- Stacks: `Zealous_strength`, `Vampiric_strength`: "The effects of this enhancement stack with the 20%
  damage bonus received from a customized weapon." `15^50`: "stack with other damage bonuses, including
  the 20% damage bonus received from customization."
- Limits: "Off-hand items (shields and focus items) cannot be customized by weaponsmiths." Cost "always
  costs 10 [Gold]". "Any weapon you create on a PvP-only character will be automatically customized".
  A hero's weapon "cannot be customized while the hero wields it."
- Interactions: a character cannot use an item customized for another; "if you have an item customized
  for character A ... delete character A and make new character B with the exact same name, the new
  character B still cannot use the customized item." "PvP reward weapons are the sole exception to this
  rule: when equipped by PvP heroes, the customization will update to match the current PvP character."
  Hall of Monuments "Valor" monument customizes. Off-hands customized on acquisition "suffer the same
  limits as primary hand weapons, but without any in-game advantages."
- Exceptions: none beyond the above.

#### A5. Perfect (maximum values)
- Pages: `Perfect`.
- What it is: "Perfect is an unofficial term used to describe items with the maximum possible stats".
- Changes (the maximum each roll can reach):
  - Weapons: Axe 6-28; Daggers 7-17; Hammer 19-35; Scythe 9-41; Sword 15-22; Bow 15-28; Spear 14-27;
    Staff "11-22, HSR 20%, Energy +10"; Wand 11-22; Focus item "Energy +12"; Shield "16 armor rating".
  - Prefixes: Furious 10%; Sundering 20%; Adept 20%; Defensive 5; Hale 30; Insightful 5; Swift 10%;
    Vampiric "5 (on Hammer, Bow, and Scythe); 3 (on Axe, Sword, Dagger, & Spear)"; Zealous 1.
  - Suffixes: of Defense 5; of Shelter 7; of Warding 7; of Enchanting 20%; of Swiftness 10%; of Aptitude
    20%; of Fortitude 30; of Devotion 45; of Endurance 45; of Valor 60; of <Attribute> 20%; of Mastery
    20%; of Quickening 10%; of <Creature Type> slaying 20%; of Memory 20%; of the (Profession) 5.
  - Inscriptions: "Strength and Honor" 15%; "Guided by Fate" 15%; "Dance with Death" 15%; "To the Pain!"
    15%; "Brawn over Brains" 15%; "Too Much Information" 15%; "Vengeance is Mine" 20%; "Don't Fear the
    Reaper" 20%; "Don't Think Twice" 10%; "I Have the Power" 5; "Let the Memory Live Again" 10%;
    "Aptitude not Attitude" 20%; "Seize the Day" 15; "Hale and Hearty" 5; "Have Faith" 5; "Don't Call it
    a Comeback!" 7; "I am Sorrow" 7; "Serenity Now" 10%; "Forget Me Not" 20%; "Live for Today" 15;
    "Faith is My Shield" 5; "Ignorance is Bliss" 5; "Life is Pain" 5; "Man for All Seasons" 5; "Survival
    of the Fittest" 5; "Might Makes Right" 5; "Knowing is Half the Battle" 5; "Down But Not Out" 10;
    "Hail to the King" 5; "Be Just and Fear Not" 10; "Luck of the Draw" 20%; "Sheltered by Faith" 2;
    "Nothing to Fear" 3; "Run For Your Life!" 2; "Master of My Domain!" 20%; "Not the Face!" 10; "Leaf on
    the Wind" 10; "Like a Rolling Stone" 10; "Riders on the Storm" 10; "Sleep Now in the Fire" 10;
    "Through Thick and Thin" 10; "The Riddle of Steel" 10; "Swift as the Wind" 20%; "Fear Cuts Deeper"
    20%; "Strength of Body" 20%; "Cast Out the Unclean" 20%; "Pure of Heart" 20%; "Soundness of Mind"
    20%; "I Can See Clearly Now" 20%; "Only the Strong Survive" 20%.
- Reads / when / stacks: the page does not say.
- Limits: "Perfect weapons generally require a rank of 9 or higher of the appropriate attribute ... On
  very rare occasions the requirement can be 8 or as low as 7. However, such weapons will not output
  perfect damage with an attribute rank less than 9."
- Exceptions: the 20% figures for "Luck of the Draw" and the condition inscriptions are a chance and a
  reduction respectively; the page lists them in one column without saying which.

#### A6. Weapon requirement and the upgrades
- Pages: `Requirement`, `Damage_calculation`.
- What it is: the attribute rank a weapon asks for; what is lost when it is not met.
- Reads: the wielder's rank in the item's attribute against the item's requirement.
- Changes, when not met (`Requirement`): "Base weapon damage is reduced by approximately two-thirds."
  "Shield base armor rating is reduced to 8 if the shield was either: any randomly generated drop (8-16
  base armor), or if it is a 16 armor shield that is not randomly generated. You will gain only 5 armor
  if that shield was not a randomly generated drop and was below 16 base armor rating." "The base energy
  from a focus item is reduced to +6 if the focus item was a randomly generated drop with +7 to +12 base
  energy. You will gain only +3 energy if that focus item was not a randomly generated drop".
  `Damage_calculation`: "If you do not meet the requirement of the weapon, the weapon will still keep all
  modifiers, including internal modifiers such as built-in additions to damage, but it will only deal 1/3
  of its stated damage."
- Requirement table (max damage by requirement 0..9): Wand 7-11, 7-11, 8-13, 9-14, 10-16, 10-18, 11-19,
  11-20, 11-21, 11-22; Staff 7-11, 7-11, 8-13, 9-14, 9-16, 10-18, 10-19, 11-20, 11-21, 11-22; Spear 8-12,
  8-13, 10-15, 11-17, 11-19, 12-21, 13-23, 13-25, 14-26, 14-27; Sword 8-10, 8-11, 9-12, 11-14, 12-16,
  13-18, 14-19, 14-20, 15-22, 15-22; Axe 6-12, 6-12, 6-14, 6-17, 6-19, 6-22, 6-24, 6-25, 6-27, 6-28;
  Hammer 11-15, 11-16, 12-19, 14-22, 15-24, 16-28, 17-30, 18-32, 18-34, 19-35; Bow 9-13, 9-14, 10-16,
  11-18, 12-20, 13-22, 14-24, 14-25, 14-27, 15-28; Daggers 4-8, 4-8, 5-9, 5-11, 6-12, 6-13, 7-14, 7-15,
  7-16, 7-17; Scythe 8-17, 8-17, 9-21, 10-24, 10-27, 10-32, 10-35, 9-37, 9-40, 9-41; Shield 8, 9, 10,
  11, 12, 13, 14, 15, 16, 16; Focus 6, 6, 7, 8, 9, 10, 11, 11, 12, 12.
- Interactions with upgrades: "The bonus provided by the "Aptitude not Attitude", "Forget Me Not", and
  "Master of My Domain" inscriptions are affected by the requirement of the weapon it is on." (The page
  does not say how.) `Weapon_swapping`: a defensive set "grants an additional 30 health and 13 AL (or 60
  health and 8 AL), even if you do not meet the requirement of the shield."
- Exceptions: `Damage_calculation` says weapons keep "all modifiers"; `Requirement` says three
  inscriptions are affected. **DISAGREE** in scope, not resolved by either page.

#### A7. Salvaging upgrades (only where it changes the item)
- Pages: `Salvage`, `Weapon_upgrade`, `Highly_salvageable`.
- What it is: taking an upgrade component off an item.
- Reads: kit kind; titles Treasure Hunter and Wisdom.
- Changes: the component leaves the item (the item loses its bonus). "These components can only be
  salvaged by using Expert, Superior, Charr, and Perfect Salvage Kits." "The salvage process always
  successfully produces the salvage component; only the salvaged item has a chance of being destroyed".
  "there is a 50% base chance of destroying the item, which can be lowered by the Treasure Hunter and
  Wisdom titles. When using a Perfect Salvage Kit, it is reduced to 0% chance." Retention "improved by
  3% per rank each in the Treasure Hunter and Wisdom title tracks" (table 50% at 0/0 to 92% at 7/7). "An
  item can be salvaged more than once if it still has salvageable components remaining and is not
  destroyed".
- Limits: inherent mods "cannot be changed or salvaged" (`Inherent_mod`). Unique items cannot be
  salvaged "(except Keiran's Bow)". "Upgrade components" themselves cannot be salvaged. Unidentified
  items: "you may lose these components."
- Exceptions: "[Anomaly] When an item of blue, purple, or gold rarity without salvageable components is
  being salvaged with an expert or superior salvage kit, the salvage component selection window also
  appears".

#### A8. Item stacking
- Pages: `Item_stacking`, `Stacking`.
- What it is: inventory stacks, not bonus stacking: "A stack is a group of identical items that can be
  stored in a single inventory space. If an item is stackable, up to 250 copies of it can be held in one
  stack." Upgrade components are listed "Stackable | No" on every component page. `Stacking` points to
  `Item_stacking`, `Effect_stacking` and "Event stack".
- Reads / changes on a body: none; the page does not speak of upgrades.
- Limits: 250 a stack.

#### A9. Item spell
- Pages: `Item_spell` (= `Item_spells`).
- What it is: "Skill type. An item spell is a skill that creates a bundle, represented by an urn, that
  is held in the caster's hands. They cause an effect while held and/or when dropped." It is a skill,
  not an equipment upgrade; "Only Ritualists have item spells."
- Changes: per skill, all 19 rows listed on the page (quoted with their ranges): Anguished Was Lingwah
  "(10...50...60 seconds.) Your Ritualist hexes cost 1...4...5 less energy and last 33% longer. Drop
  effect: all your Ritualist hexes are recharged."; Attuned Was Songkai "(45 seconds.) Your spells and
  binding rituals cost -5...41...50% of the base Energy."; Blind Was Mingson "(15...51...60 seconds.) Drop
  effect: inflicts Blindness condition (3...7...8 seconds) on all nearby foes."; Courageous Was Saidra
  "Hold Saidra's Ashes for up to 300 seconds. While you hold her ashes, you gain +30 maximum Energy. When
  you drop her ashes, all party members are healed for 200 Health."; Cruel Was Daoshen "(15...51...60
  seconds.) Your Ritualist skills have 10% armor penetration. Drop effect: deals 15...71...85 lightning
  damage to all nearby foes."; Defiant Was Xinrae "(15...51...60 seconds.) You cannot lose more than 20%
  of your max Health from a single hit. Drop effect: steal 5...41...50 Health from nearby foes.";
  Destructive Was Glaive "(30...54...60 seconds.) Your Ritualist skills have 20% armor penetration. Drop
  effect: deals 15...71...85 lightning damage to all foes in the area."; Destructive Was Glaive (PvP)
  same with "10% armor penetration"; Energetic Was Lee Sa "(5...13...15 seconds.) You have +2 Energy
  regeneration. Drop effect: you gain +1...8...10 Energy."; Generous Was Tsungrai "(15...51...60
  seconds.) You have +50...122...140 maximum Health. Drop effect: you gain 100...244...280 Health.";
  Grasping Was Kuurong "(15...51...60 seconds.) Drop effect: deal 15...63...75 damage and knocks-down all
  nearby foes."; Lively Was Naomei "(45 seconds.) Drop effect: resurrects party members in the area
  (15...63...75% Health and zero Energy)."; Mighty Was Vorizun "(15...51...60 seconds.) You have +15 armor
  and +30 maximum Energy."; Protective Was Kaolai "(15...51...60 seconds.) You have +10 armor. Drop
  effect: all party members are healed for 10...70...85."; Pure Was Li Ming "(5...17...20 seconds.)
  Conditions on you expire 10...42...50% faster. Drop effect: removes 1...3...4 condition[s] from allies
  in earshot."; Resilient Was Xiko "(5...17...20 seconds.) You have +3 Health regeneration for each hex or
  condition on you. Drop effect: you lose 1...3...4 condition[s]."; Tranquil Was Tanasen "(5...17...20
  seconds.) You have +10...22...25 armor. You cannot be interrupted."; Vengeful Was Khanhei "(5...10...11
  seconds.) You steal 5...29...35 Health from every foe that hits you with an attack."; Vocal Was Sogolon
  "(60 seconds.) Shouts and chants you use last 20...44...50% longer."
- When / ends: "When the duration of an item spell ends or the holder dies or casts another item spell,
  the ashes being held will automatically drop and trigger its drop effect (if it has one)."
- Stacks: `Effect_stacking`: "Characters can only hold one bundle at a time, so each new casting of an
  Item Spell causes the first urn to be dropped".
- Limits: "Ashes have similar characteristics as bundles, except holding ashes does not impose a 25%
  penalty to movement speed."
- Interactions: "Renewing Memories is the only skill that specifically affects item spells." Bundles
  such as "the Urn of Saint Viktor has a drop effect."
- Exceptions: "[Bug] If you die while holding ashes, your maximum energy will be treated as if you are
  still holding them. On very rare occasions, this can also happen after dropping the ashes normally.
  Both problems can be reset by dying again or rezoning."

### B. Prefix upgrades on martial weapons

Which weapon takes each prefix (`List_of_weapon_upgrades`, columns Axe, Hammer, Sword, Daggers, Scythe,
Bow, Spear, Staff; Y = available):

| Prefix | Axe | Hammer | Sword | Daggers | Scythe | Bow | Spear | Staff |
|---|---|---|---|---|---|---|---|---|
| Barbed | Y | N | Y | Y | Y | Y | Y | N |
| Crippling | Y | N | Y | Y | Y | Y | Y | N |
| Cruel | Y | Y | Y | Y | Y | N | Y | N |
| Heavy | Y | Y | N | N | Y | N | Y | N |
| Poisonous | Y | N | Y | Y | Y | Y | Y | N |
| Silencing | N | N | N | Y | N | Y | Y | N |
| Ebon | Y | Y | Y | Y | Y | Y | Y | N |
| Fiery | Y | Y | Y | Y | Y | Y | Y | N |
| Icy | Y | Y | Y | Y | Y | Y | Y | N |
| Shocking | Y | Y | Y | Y | Y | Y | Y | N |
| Furious | Y | Y | Y | Y | Y | N | Y | N |
| Sundering | Y | Y | Y | Y | Y | Y | Y | N |
| Vampiric | Y | Y | Y | Y | Y | Y | Y | N |
| Zealous | Y | Y | Y | Y | Y | Y | Y | N |
| Adept, Defensive, Hale, Insightful, Swift | N | N | N | N | N | N | N | Y |

The component pages (`Axe_Haft`, `Hammer_Haft`, `Sword_Hilt`, `Dagger_Tang`, `Scythe_Snathe`,
`Bow_String`, `Spearhead`) list the same sets as the table, except `Sword_Hilt` writes Sundering as
"Armor penetration 20% (Chance: 10...20%)" without "+".

Shared by B1-B6 (the condition prefixes), from each page: "This affects <condition> inflicted by any
skill, not just from attack skills, as long as the weapon is equipped when the <condition> is
inflicted." Each has the anomaly: "Despite the in-game description, this upgrade will also increase the
duration of any self-inflicted <condition>". The in-game text on each page ends "(Stacking)". Prefix
availability on unique and non-unique items: "They are also available as inherent bonuses on certain
unique items and non-unique items." (`List_of_weapon_upgrades`).

#### B1. Barbed
- Pages: `Barbed`, `List_of_weapon_upgrades`, component pages.
- What it is: "a weapon upgrade that lengthens the duration of the Bleeding condition that you inflict
  upon your foes and yourself by 33%."
- Reads: whether the weapon is equipped when Bleeding is inflicted.
- Changes: "Lengthens Bleeding duration on foes by 33% (Stacking)" (in-game). No range: fixed 33%.
- When / ends: while equipped, at the moment Bleeding is inflicted.
- Stacks: the in-game text says "(Stacking)"; the page does not say with what.
- Limits: the page does not say.
- Interactions: any skill that inflicts Bleeding, including self-inflicted ("i.e. from Signet of
  Agony").
- Exceptions: "[Bug] The barbed bow string is bugged; it increases the bleeding duration not by 33%, but
  by 33% and one bonus second." Collector Louise Haup's sword salvages for a Barbed Sword Hilt.
- Takes it: Axe Haft, Sword Hilt, Dagger Tang, Scythe Snathe, Bow String, Spearhead.

#### B2. Crippling
- Pages: `Crippling`, `List_of_weapon_upgrades`, component pages.
- What it is: lengthens "the duration of the Crippled condition that you inflict upon your foes and
  yourself by 33%."
- Changes: "Lengthens Crippled duration on foes by 33% (Stacking)".
- Reads / when / stacks / limits: as B1.
- Interactions: self-inflicted "(i.e. from Illusion of Haste)".
- Takes it: Axe Haft, Sword Hilt, Dagger Tang, Scythe Snathe, Bow String, Spearhead.

#### B3. Cruel
- Pages: `Cruel`, `List_of_weapon_upgrades`, component pages.
- Changes: "Lengthens Deep Wound duration on foes by 33% (Stacking)".
- Interactions: self-inflicted "(e.g. from Draw Conditions)".
- Other fields: as B1.
- Takes it: Axe Haft, Sword Hilt, Hammer Haft, Dagger Tang, Scythe Snathe, Spearhead.

#### B4. Heavy
- Pages: `Heavy`, `List_of_weapon_upgrades`, component pages.
- Changes: "Lengthens Weakness duration on foes by 33% (Stacking)".
- Interactions: self-inflicted "(i.e. from Wearying Spear)".
- Exceptions: "There is no unique one-handed weapon that provides the heavy bonus."
- Other fields: as B1.
- Takes it: Axe Haft, Hammer Haft, Scythe Snathe, Spearhead.

#### B5. Poisonous
- Pages: `Poisonous`, `List_of_weapon_upgrades`, component pages.
- Changes: "Lengthens Poison duration on foes by 33% (Stacking)".
- Interactions: self-inflicted "(i.e. from Chilblains)".
- Exceptions: "[Bug] The Poisonous bow string increases the bleeding duration."
- Other fields: as B1.
- Takes it: Axe Haft, Sword Hilt, Dagger Tang, Scythe Snathe, Bow String, Spearhead.

#### B6. Silencing
- Pages: `Silencing`, `List_of_weapon_upgrades`, component pages.
- Changes: "Lengthens Dazed duration on foes by 33% (Stacking)".
- Interactions: self-inflicted "(i.e. from Headbutt)".
- Other fields: as B1.
- Takes it: Dagger Tang, Bow String, Spearhead.

Shared by B7-B10 (the elemental prefixes): in-game description "(In place of Piercing damage:
minimum-maximum, Slashing damage: minimum-maximum, or Blunt damage: minimum-maximum)". Takes it: Axe
Haft, Sword Hilt, Hammer Haft, Dagger Tang, Scythe Snathe, Bow String, Spearhead. `Damage_type`: Cold,
Earth, Fire and Lightning are "Elemental damage"; Blunt, Piercing, Slashing are "Physical damage".

#### B7. Ebon
- Pages: `Ebon`.
- What it is: "a weapon upgrade that changes the damage type of a weapon to earth damage."
- Reads: nothing.
- Changes: "Earth Dmg: [minimum]-[maximum]" in place of the physical type; the range is unchanged.
- When / ends: while wielded; the page does not say more.
- Stacks / limits: the page does not say.
- Interactions: "commonly used against warriors, who have far less armor against elemental damage than
  physical damage; Earth is chosen because it is the rarest form of elemental damage".
- Exceptions: none stated.

#### B8. Fiery
- Pages: `Fiery`, `Gallery_of_non-unique_weapons_with_inherent_prefixes`.
- Changes: "Fire Dmg: [minimum]-[maximum]".
- Interactions: collector Nicanor Gannel's axe salvages for a Fiery Axe Haft. Non-unique weapons with
  an inherent Fiery prefix: Fiery Gladius, Fiery Dragon Sword, Fiery Blade Axe, Fiery Embersteel Blade.
- Exceptions: `Vampiric` and `Zealous` cite Fiery as a "bonus-on-attack ranged weapon" (see B13).
- Other fields: as B7.

#### B9. Icy
- Pages: `Icy`, `Gallery_of_non-unique_weapons_with_inherent_prefixes`.
- Changes: "Cold Dmg: [minimum]-[maximum]".
- Interactions: inherent on Icy Dragon Sword, Icy Blade Axe.
- Other fields: as B7.

#### B10. Shocking
- Pages: `Shocking`.
- Changes: "Lightning Dmg: [minimum]-[maximum]".
- Interactions: collectors Saba Blackstone and Ashram Fenn offer weapons that salvage for a Shocking Bow
  String or Sword Hilt.
- Other fields: as B7.

#### B11. Furious
- Pages: `Furious`, `List_of_weapon_upgrades`, `Adrenaline`, component pages.
- What it is: a chance to double adrenaline gained.
- Reads: a chance roll; hitting.
- Changes: in-game "Double adrenaline gain (Chance: 2...10%)"; list: "Double Adrenaline on hit (Chance:
  2-10%)"; component pages: "Double adrenaline on hit (Chance: 2...10%)". `Adrenaline`: "You gain 25
  units of adrenaline (=one strike) each time you successfully hit an opponent with a weapon."
- When / ends: on hit while wielded.
- Stacks: `Adrenaline`: "Adrenaline gain multipliers are capped at +100%, although this can be bypassed
  by Focused Anger".
- Limits: perfect 10% (`Perfect`).
- Interactions: the page does not say.
- Exceptions: Bows cannot take it (table). Trivia: a "Rage" name was found in Gw.dat.
- Takes it: Axe Haft, Hammer Haft, Sword Hilt, Dagger Tang, Scythe Snathe, Spearhead.

#### B12. Sundering
- Pages: `Sundering`, `List_of_weapon_upgrades`, `Armor_penetration`, `20^20`, `Damage_calculation`.
- What it is: a chance of added armor penetration.
- Reads: a chance roll per attack.
- Changes: in-game "Armor penetration +20% (Chance: 10...20%) or Armor penetration +10% (Chance:
  5...20%)". "The current maximum for a Sundering upgrade is "+20% (Chance: 20%)", it used to be "+10%
  (Chance: 10%)"."
- When / ends: on attacks while wielded.
- Stacks: `Armor_penetration`: bonus armor penetration ("armor penetration +20%") "do stack (adding them
  together) and add to the largest base armor penetration. - Sundering weapon upgrades have a 10-20%
  chance to give attacks an additional 20% AP." `Damage_calculation` example: "Strength grants 12%
  penetration, the axe grants 20% penetration (20% of the time) ... The sum of the armor penetrations".
- Limits: the page does not say.
- Interactions: armor penetration is applied at step 3 of the armor calculation (`Armor_calculation`).
- Exceptions: `Armor_penetration`: "[Anomaly] Armor Penetration does not simply subtract the listed
  percentage of armor, sometimes it subtracts slightly more."
- Takes it: Axe Haft, Hammer Haft, Sword Hilt, Dagger Tang, Scythe Snathe, Bow String, Spearhead.

#### B13. Vampiric
- Pages: `Vampiric`, `Life_Draining`, `List_of_weapon_upgrades`, component pages.
- What it is: "a weapon modifier that grants the wielder 1 to 5 Life Draining on every hit. The drawback
  is that the wielder suffers 1 pip of health degeneration."
- Reads: hitting; the weapon type sets the range.
- Changes: Axes, daggers, spears, swords: "Life Draining 1...3; Health regeneration -1". Bows, hammers,
  scythes: "Life Draining 1...5; Health regeneration -1". `Life_Draining` effect: "You steal 1...5 Health
  each time you hit."
- When / ends: the drain on each hit; the degeneration while wielded ("Since you continue to lose health
  unless you are successfully hitting a foe, switch to an alternative weapon").
- Stacks: the page does not say.
- Limits: perfect 5 / 3 (`Perfect`).
- Interactions: "The health drained by a Vampiric weapon is added to your other damage ... However, for
  the purposes of triggering other skills, life drain is not considered the same as damage." "Life
  Draining from a Vampiric weapon is the only non-skill source that is displayed in the damage monitor;
  however, for the purposes of game mechanics, it is not considered damage." Daggers: "double strikes
  (including those from dual attacks) allow you to steal 6 health from your foe in a single attack."
  "Vampiric mods cause the wielder to lose 2 health every second". Efficiency table: Axe, Daggers, Sword
  2.25 / 0.25 / 89%; Hammer 2.86 / 0.86 / 70%; Scythe 3.33 / 1.33 / 61%; Spear 2.00 / 0.00 / 100%;
  Hornbow 1.85 / -0.15 / N/A; Flatbow, Shortbow 2.50 / 0.50 / 80%; Longbow, Recurve Bow 2.08 / 0.08 / 96%
  (life stealing per second / net health per second / hit rate to break even). Dark Aura blessing "gives
  a bonus of 3 life stealing per hit, without the -1 health degeneration."
- Exceptions: "[Bug] Since the Vampiric bonus is applied on hit, if you swap to a Vampiric weapon from a
  bonus-on-attack ranged weapon (e.g. Fiery) while a projectile is in flight, you can get both bonuses."
  `Life_Draining`: "[Anomaly] Despite stating Life Stealing, this effect is not reduced by Shielding
  Hands, making it function more like Health loss and gain." "In PvE, foes that inflict this are
  guaranteed to drop a gold Vampiric weapon." `Vampiric` intro says "1 to 5" for all.
- Takes it: Axe Haft, Sword Hilt, Dagger Tang, Spearhead (1...3); Hammer Haft, Bow String, Scythe Snathe
  (1...5).

#### B14. Zealous
- Pages: `Zealous`, `List_of_weapon_upgrades`, component pages.
- What it is: energy on each hit, at the cost of one pip of energy regeneration.
- Reads: hitting.
- Changes: "Energy gain on hit: 1; Energy regeneration -1". No range.
- When / ends: the gain on each hit; the -1 while wielded.
- Stacks: the page does not say.
- Limits: perfect 1.
- Interactions: "One hit per second builds energy at the equivalent of three pips of regeneration for a
  net improvement of two pips." "The break even point is hitting once every three seconds". Net energy
  per second table (standard / 25% IAS / 33% IAS): Scythe (3 foes) 1.714 / 2.286 / 2.559; Scythe (2 foes)
  1.143 / 1.524 / 1.706; Daggers (16 Dagger Mastery) 0.992 / 1.323 / 1.481; Axe, Daggers (0 Dagger
  Mastery), Sword 0.752 / 1.002 / 1.123; Spear 0.667 / 0.889 / 0.995; Hammer, Scythe (1 foe) 0.571 /
  0.762 / 0.853; Flat-, Shortbow 0.500 / 0.667 / 0.746; Long-, Recurve Bow 0.417 / 0.556 / 0.622; Hornbow
  0.370 / 0.494 / 0.553; Non-zealous weapon 0.333 / 0.333 / 0.333. "Skills that result in multiple hits
  from a single attack (such as Barrage or Triple Chop) dramatically increase the benefits". Blind and
  Blurred Vision reduce it.
- Exceptions: "[Bug] Since the Zealous bonus is applied on hit, if you swap to a Zealous weapon from a
  bonus-on-attack ranged weapon (e.g. Fiery) while a projectile is in flight, you can get both bonuses."
- Takes it: Axe Haft, Hammer Haft, Sword Hilt, Dagger Tang, Scythe Snathe, Bow String, Spearhead.

### C. Staff heads (prefixes on staves)

From `Staff_Head`: "Rarity | Varies". Notes: "1 Uninscribable staves dropped in Prophecies or Factions
will never contain these staff heads [Adept, Swift]; however, the staff heads can be applied to such
staves." "2 Priests of Balthazar will not have this staff head [Swift] available for unlocking on
accounts without Nightfall." Takes it: Staff Head only.

#### C1. Adept
- Pages: `Adept`, `Staff_Head`, `HCT`.
- Changes: "Halves casting time of [Attribute] spells (Chance: 10...20%)"; list: "Halves casting time of
  spells of item's attribute (Chance: 10-20%)".
- Reads: the spell's attribute equals the item's; a chance roll per spell.
- When: on casting a spell of that attribute while wielded.
- Stacks: `Effect_stacking`: "Weapon upgrades that affect casting and recharge times stack, but are
  capped". `20^20`: two chances "32% of receiving either bonus, 4% of receiving both, and 64% of
  receiving no bonus" (stated for one HCT and one HSR).
- Limits: `Activation_time`: "times are capped at -25% and +150% of the original amount. The Mesmer's
  Fast Casting primary attribute ... is not affected by the cap." (The page lists Adept among upgrades
  that influence activation time; it does not reconcile "halves" with the -25% cap.)
- Interactions: `HCT` lists it with "Aptitude not Attitude", "Don't Think Twice", Swift, of Aptitude,
  of Swiftness.
- Exceptions: none stated.

#### C2. Defensive
- Pages: `Defensive`, `Staff_Head`.
- Changes: "Armor +4...5".
- Reads: nothing. When: while wielded.
- Stacks: as bonus armor (it is a weapon mod, not an inscription): `Armor_calculation` "Bonus armor,
  consisting of: All other weapon mods" capped at +25.
- Limits: perfect 5.

#### C3. Hale
- Pages: `Hale`, `Staff_Head`.
- Changes: "Health +10...30".
- When: while wielded. Stacks: `Effect_stacking`: "Health and energy bonuses on weapons stack". Perfect
  30.

#### C4. Insightful
- Pages: `Insightful`, `Staff_Head`, `Energy_gain`.
- Changes: "Energy +1...5".
- When: while wielded. Stacks: as C3. Perfect 5. `Energy_gain` weapon table: Staff prefix maximum "+5".

#### C5. Swift
- Pages: `Swift`, `Staff_Head`, `HCT`.
- What it is: "a weapon upgrade that grants a 2-10% chance that any spell will cast twice as fast."
- Changes: "Halves casting time of spells (Chance: 2...10%)".
- Reads: a chance roll per spell; any spell.
- Stacks / limits: as C1. Perfect 10%.

### D. Suffix upgrades

Which item takes each suffix (`List_of_weapon_upgrades`; Y = available):

| Suffix | Martial weapons | Wands | Staves | Shields | Focus items |
|---|---|---|---|---|---|
| of Defense | Y | N | Y | N | N |
| of Shelter | Y | N | Y | N | N |
| of Warding | Y | N | Y | N | N |
| of Enchanting | Y | N | Y | N | N |
| of Swiftness | N | N | N | N | Y |
| of Aptitude | N | N | N | N | Y |
| of Fortitude | Y | Y (note 4) | Y | Y | Y |
| of Devotion | N | N | Y | Y | Y |
| of Endurance | N | N | Y | Y | Y |
| of Valor | N | N | Y | Y | Y |
| of <Attribute> | Y (note 1) | N | Y (note 1) | N | N |
| of Mastery | N | N | Y | N | N |
| of Quickening | N | Y | N | N | N |
| of Memory | N | Y | N | N | N |
| of <affiliation or creature type>slaying | Y (note 3) | N | Y | N | N |
| of the (Profession) | Y | Y | Y | N | N |

List notes, quoted: "Versions for martial weapons always correspond to the weapon's own attribute (e.g.
Axe Haft of Axe Mastery)." "Inherent versions for shields have been observed with caster attributes
(e.g. a Tactics shield with a chance to boost Illusion Magic)." "Staves have been observed with this
suffix for all spellcaster attributes except for Fast Casting, Energy Storage, and Spawning Power."
Note 3: "Only for axes, bows, hammers, and swords (i.e. excludes items introduced with Factions and
Nightfall: daggers, scythes, and spears). Daggers, scythes, and spears are only available with inherent
of Charrslaying from Jonathan Blunt." Note 4: "Available only as inherent bonus from the Prophecies
collectors Nicanor Gannel and Ouran Odwin and as reward for quest White Mantle Wrath: Demagogue's
Vanguard." The list heading: "Suffix bonuses are available as inherent bonuses on Prophecies and
Factions wands, shields and focus items, and through upgrades for Nightfall and PvP wands, shields and
focus items."

Component notes: grips, pommels, handles and the staff wrapping: "Priests of Balthazar will never have
these available for unlocking" (of the Profession); "No effect in PvP" (of the Profession). Shield
Handles "may be applied only to inscribable shields"; Focus cores "may be applied only to inscribable
offhands"; Wand wrappings "may be applied only to inscribable wands". Staff Wrapping: "Uninscribable
staves dropped in Prophecies or Factions will never contain these staff wrappings [of Devotion,
Endurance, Valor, Mastery]; however, the staff wrappings can be applied to such staves."

#### D1. of Defense
- Pages: `Of_Defense`, component pages.
- Changes: "Armor +4...5".
- When: while wielded. Stacks: bonus armor (`Armor_calculation`), capped +25; `Of_the_(Profession)`:
  "Unlike other suffixes like of Defense, the bonus armor from a weapon upgrade of the Dervish will stack
  beyond +25." Perfect 5.
- Interactions: `Armor_calculation` example 1: "Of Defense mod from the Spear: 5" counted in bonus armor.
- Takes it: Axe Grip, Hammer Grip, Sword Pommel, Dagger Handle, Scythe Grip, Bow Grip, Spear Grip, Staff
  Wrapping.

#### D2. of Shelter
- Pages: `Of_Shelter`, component pages.
- Changes: "Armor +4...7 (vs. physical damage)".
- Reads: the incoming damage is physical (Blunt, Piercing, Slashing per `Damage_type`).
- Stacks: bonus armor, capped. Perfect 7.
- Takes it: as D1.

#### D3. of Warding
- Pages: `Of_Warding`, component pages.
- Changes: "Armor +4...7 (vs. elemental damage)".
- Reads: the incoming damage is elemental (Cold, Earth, Fire, Lightning).
- Stacks: bonus armor, capped. Perfect 7.
- Interactions: collector Valeria Benes's longbow salvages for a Bow Grip of Warding.
- Takes it: as D1.

#### D4. of Enchanting
- Pages: `Of_Enchanting`, component pages, `Weapon_swapping`.
- Changes: "Enchantments last 10...20% longer".
- Reads: the enchantments the wielder casts (the page does not say "cast by" or "on"; the swap page
  speaks of casting).
- When: while wielded at the time the enchantment is applied.
- Stacks / order: "When combined with other skills or effects that lengthen or shorten the duration of
  enchantments, there is no universal order in which the effects are calculated, but rather corresponds
  to the order in which the effects were applied to the character. Though the weapon modifier does not
  grant a visible effect in the effects monitor it behaves like one. Equipping or re-equipping a weapon
  as your active weapon set makes the weapon effect apply after other effects that were already active
  on the character and accordingly before effects that are applied later."
- Limits / rounding: "In more cases you will gain +1 duration through rounding by casting Blessed aura
  first compared to when you would gain +1 duration by casting Blessed Aura while already having your
  enchanting weapon equipped." Perfect 20%.
- Interactions: `Weapon_swapping`: keep an Enchanting weapon on another set and "switch to the
  Enchanting weapon when it is time to cast a long lasting enchantment".
- Takes it: as D1.

#### D5. of Fortitude
- Pages: `Of_Fortitude`, component pages.
- Changes: "Health +10...30" (in-game). Ranges per component page: Axe Grip "Health +15...30"; Sword
  Pommel "Health +20...30"; Dagger Handle "Health +20...30"; Hammer Grip "Health +10...30"; Scythe Grip
  "Health +20...30"; Bow Grip "Health +10...30"; Spear Grip "Health +20...30"; Staff Wrapping "Health
  +10-30"; Shield Handle "Health +10-30"; Focus Core "Health +10-30".
- When: while wielded. Stacks: "Health and energy bonuses on weapons stack" (`Effect_stacking`). Perfect
  30.
- Interactions: `Weapon_swapping` defensive swap "grants an additional 30 health and 13 AL (or 60 health
  and 8 AL)".
- Exceptions: **DISAGREE**: lower bound 10 on the suffix page, 15 or 20 on several component pages.
- Takes it: Axe Grip, Sword Pommel, Hammer Grip, Dagger Handle, Scythe Grip, Bow Grip, Spear Grip, Staff
  Wrapping, Shield Handle, Focus Core; wands only inherently (note 4).

#### D6. of Devotion
- Pages: `Of_Devotion`, `Staff_Wrapping`, `Shield_Handle`, `Focus_Core`.
- Changes: "Health +30...45 (while Enchanted)".
- Reads: the wielder is enchanted. Stacks: as D5. Perfect 45.
- Interactions: `Inherent_mod` example "Health +43 (while Enchanted)" on a shield.
- Takes it: Staff Wrapping, Shield Handle, Focus Core.

#### D7. of Endurance
- Pages: `Of_Endurance`, same components.
- Changes: "Health +30...45 (while in a Stance)".
- Reads: the wielder is in a stance. Perfect 45. Focus Core note: "Priests of Balthazar will not have
  these available for unlocking on accounts without Nightfall."
- Takes it: Staff Wrapping, Shield Handle, Focus Core.

#### D8. of Valor
- Pages: `Of_Valor`, same components.
- Changes: "Health +45...60 (while Hexed)".
- Reads: the wielder is hexed. Perfect 60.
- Takes it: Staff Wrapping, Shield Handle, Focus Core.

#### D9. of <Attribute> (of Axe Mastery, of Swordsmanship, of Marksmanship, ...)
- Pages: `Of_Attribute`, component pages, `List_of_weapon_upgrades`.
- Changes: "<Attribute> +1 (10...20% chance while using skills)". Component wording: Axe Grip "of Axe
  Mastery | Axe Mastery +1 (10...20% chance while using skills)"; Sword Pommel "of Swordsmanship";
  Dagger Handle "of Dagger Mastery"; Hammer Grip "of Hammer Mastery"; Scythe Grip "of Scythe Mastery";
  Bow Grip "of Marksmanship"; Spear Grip "of Spear Mastery"; Staff Wrapping "of <Attribute> |
  <Attribute> +1 (10-20% chance while using skills)".
- Reads: a chance roll each time a skill is used; the skill's attribute.
- When: while using skills.
- Limits: "This weapon upgrade (as well as of Mastery Staff Wrapping and "Master of My Domain"
  inscription) is the only way to temporarily exceed the hard cap of 20 in attribute rank, while using
  skills." "The +1 bonus only applies to the skill being used; it will not boost the wielder's attribute
  for any other purposes. Specifically, it cannot raise the attribute to meet requirements and it will
  not raise any secondary effects of attributes (like Divine Favor's healing)." `Effect_stacking`:
  Attribute cap 20; "21 can be reached using weapons with a chance of boosting an attribute." Perfect
  20%.
- Interactions: "Attribute increase from Of Attribute dagger handles have separate chances to trigger on
  multi-hits from Dual Attack skills." List footnote: "Only for the purposes of a skill's green numbers,
  the inherent effects of primary attributes are not affected."
- Exceptions: **DISAGREE** on staff attributes: `Of_Attribute` "Versions for all Monk, Necromancer,
  Mesmer, Elementalist and Ritualist attributes except for Divine Favor, Soul Reaping, Fast Casting and
  Energy Storage have been confirmed for staves"; `Staff_Wrapping` "Versions for all Monk, Necromancer,
  Mesmer, Elementalist and Ritualist attributes except for Fast Casting are confirmed"; list "all
  spellcaster attributes except for Fast Casting, Energy Storage, and Spawning Power".

#### D10. of Mastery
- Pages: `Of_Mastery`, `Staff_Wrapping`.
- Changes: "Item's attribute +1 (Chance: 10...20%)"; list: "Item's attribute +1 (10-20% chance while
  using skills)".
- Reads, limits, interactions: as D9 ("The +1 bonus only applies to the skill being used ...").
  ""Master of My Domain" provides the same bonus but is an inscription instead."
- Exceptions: "[Bug] Under unknown circumstances certain skills that should be affected will never
  trigger the effect."
- Takes it: Staff Wrapping.

#### D11. of Swiftness
- Pages: `Of_Swiftness`, `Focus_Core`, `HCT`.
- Changes: "Halves casting time of spells (Chance: 5...10%)".
- Reads, stacks, limits: as C5. Perfect 10%.
- Takes it: Focus Core.

#### D12. of Aptitude
- Pages: `Of_Aptitude`, `Focus_Core`, `HCT`.
- Changes: "Halves casting time on spells of item's attribute (Chance: 10...20%)"; Focus Core:
  "Halves casting time of item's attribute spells (Chance: 10-20%)".
- Reads, stacks, limits: as C1. Perfect 20%.
- Interactions: `Weapon_swapping` "40/40 swap": wand of Memory with "Aptitude not Attitude" and focus of
  Aptitude with "Forget Me Not" "for a combined double 20% chance to both cast ... faster, and have them
  recharge faster."
- Takes it: Focus Core.

#### D13. of Quickening
- Pages: `Of_Quickening`, `Wand_Wrapping`, `HSR`.
- Changes: "Halves skill recharge of spells (Chance: 5...10%)".
- Reads: a chance roll per spell.
- Stacks: "Weapon upgrades that affect casting and recharge times stack, but are capped"
  (`Effect_stacking`).
- Limits: `HSR`: "HSR is capped at 50%, i.e. the skill recharge time of an appropriate skill can only be
  halved at best." `Recharge_time`: "Several effects that reduce the recharge time of skills stack
  multiplicatively, up to a maximum of 50% reduced recharge time. However, a single skill's effect can
  bypass this limit." `Effect_stacking`: recharge "-50% ... item mods cannot stack beyond this limit."
  Perfect 10%.
- Exceptions: trivia "Quick" name in Gw.dat. `Wand_Wrapping`: "Priests of Balthazar will have both of
  these available for unlocking on any account."
- Takes it: Wand Wrapping.

#### D14. of Memory
- Pages: `Of_Memory`, `Wand_Wrapping`, `HSR`.
- Changes: "Halves skill recharge on spells of item's attribute (Chance: 10...20%)"; Wand Wrapping:
  "Halves skill recharge of spells of item's attribute (Chance: 10...20%)".
- Reads: spell of the item's attribute; a chance roll.
- Stacks / limits: as D13. Perfect 20%.
- Takes it: Wand Wrapping.

#### D15. of <affiliation or creature type>slaying
- Pages: `Of_slaying` (= `Of_Charrslaying`, `Of_Deathbane`), `Damage_calculation`, component pages.
- What it is: "series of weapon upgrade which grant a 10-20% attack damage bonus against creatures of a
  specific affiliation or creature type."
- Changes: "Dmg +10...20% (vs. <affiliation or creature type>)". Variants: Charr: of Charrslaying;
  Demons: of Demonslaying; Dragons: of Dragonslaying; Dwarves: of Dwarfslaying; Giants: of Giantslaying;
  Ogres: of Ogreslaying; Plants: of Pruning; Tengu: of Tenguslaying; Trolls: of Trollslaying; Undead: of
  Deathbane; Skeletons: of Skeletonslaying.
- Reads: the target's affiliation or creature type.
- When: attacks with the weapon. `Damage_calculation`: "the suffix of <affiliation or creature
  type>slaying can be used to further increase Base Damage by +10-20%".
- Stacks: `Damage_calculation` says "further increase" after customization and an inscription bonus; the
  page does not give the combining formula in text (it is an image).
- Limits: perfect 20%. "There are no of Slaying mods for Daggers, Scythes, Spears, or Wands (other than
  the aforementioned ones from Jonathan Blunt)." "These cannot be unlocked." "You can find weapons with
  salvageable of Charrslaying upgrades; however, those on weapons supplied by Jonathan Blunt are not
  removable."
- Interactions: "Effective of Slaying weapons also take into account the most effective damage type
  against the specific creatures". Off-hand counterpart: "can have an inherent modifier that provides
  armor +5...10 vs. the same eleven affiliations/creature types" (see E6).
- Exceptions: trivia: before the April 19, 2007 update Ascalon collector weapons gave "salvageable 25%
  Charrslaying suffix mods instead. The update did not affect any existing 25% versions". "of
  Snakeslaying" in Gw.dat "was not implemented". `Damage_calculation` calls staves "(oddly enough)"
  carriers.
- Takes it: Axe Grip, Bow Grip, Hammer Grip, Sword Pommel, Staff Wrapping.

#### D16. of the (Profession)
- Pages: `Of_the_(Profession)`, component pages.
- Changes: in-game "<Attribute>: 4...5 (if your rank is lower. No effect in PvP.)"; list "Attribute 4-5
  (non-stacking, PvE only)". Effects at rank 4-5:

  | Profession | Primary | Effect at rank 4-5 |
  |---|---|---|
  | Warrior | Strength | Adds +4...5% armor penetration to all attack skills that don't already have armor penetration |
  | Ranger | Expertise | Reduces energy cost of ranger skills, attack, touch, and ritual skills by 16...20% |
  | Monk | Divine Favor | Adds bonus 13...16 healing when a monk spell is cast on an ally |
  | Necromancer | Soul Reaping | Gives 4...5 energy every time a creature in range dies (maximum 3 times every 15 seconds) |
  | Mesmer | Fast Casting | Decreases the activation time of all spells and signets by 17...21% (No effect for non-Mesmer skills with an activation time less than 2 seconds) and decreases the recharge time of Mesmer spells by 12...15% |
  | Elementalist | Energy Storage | Adds +12...15 maximum energy |
  | Assassin | Critical Strikes | Adds +4...5% critical hit chance and causes critical hits to give +1 energy |
  | Ritualist | Spawning Power | Increases duration of weapon spells and the health of all summoned creatures by +16...20% |
  | Paragon | Leadership | Gives 2 energy when using a shout or chant that affects an ally |
  | Dervish | Mysticism | Reduces energy cost of dervish enchantments by 16...20% and increases armor rating by 4...5 while enchanted |

- Reads: the wielder's own rank in that attribute; PvE or PvP.
- When: while wielded, in PvE.
- Stacks: "This effect will give up to 4...5 ranks of the listed primary attribute to any wielder,
  regardless of their primary or secondary profession. - Adding attribute points is still limited to
  the primary profession having that attribute, who will get the higher value between that of the mod
  and that determined by normal effects." "Effects like Heroic Refrain will not increase it nor will
  Weakness reduce it, but items that grant a 10-20% chance of adding +1 to a primary attribute still
  function normally, which enables reaching 6." "Unlike other suffixes like of Defense, the bonus armor
  from a weapon upgrade of the Dervish will stack beyond +25."
- Limits: perfect 5. "The profession is not linked to the type of weapon the upgrade is for."
- Interactions: "Weapons with this upgrade leave a trail of particles in a color corresponding with the
  profession."
- Exceptions: "This is not 'unlocked' for your account once identified, since it cannot be used in
  PvP." Introduced "in the 20th Anniversary Celebration".
- Takes it: Axe Grip, Sword Pommel, Hammer Grip, Dagger Handle, Scythe Grip, Bow Grip, Spear Grip, Staff
  Wrapping, Wand Wrapping.

### E. Inscriptions

Common facts (`Inscription`, `List_of_weapon_upgrades`, `Perfect`):
- Footnote on the eight damage inscriptions (`Inscription` note 2): "This inscription increases base
  damage from attacks made with the weapon; it does not increase damage from other sources."
- "1 This inscription cannot be unlocked at Priests of Balthazar unless your account includes Nightfall"
  - marked below as [NF].
- Armor-giving inscriptions are core armor, not capped bonus armor (`Inherent_mod`, `Armor_calculation`:
  "Inscriptions (actual inscriptions, not inherent mods that can be reproduced with inscriptions)").
- "Runes and inscriptions that provide condition reduction stack with each other." (`Effect_stacking`).
- "Most of these bonuses are also available as inherent bonuses." The "Inherent bonus for" column of
  the list is given per row. `Damage_calculation` gives the damage rows' inherent column as "Martial
  weapons (Prophecies, Factions), any inscribable weapon" - **DISAGREE** with the list's "Martial weapons
  (Core)".
- When / ends for every inscription: while the item is wielded (equipped in the active set); no page
  states more.
- Stacking between two inscriptions of the same kind: no page says; one weapon has one inscription slot.

#### E1. Damage inscriptions (attach to: Weapons, teal)

| # | Name | Text and range | Reads | Inherent bonus for (list) | Perfect |
|---|---|---|---|---|---|
| E1a | "Strength and Honor" | Damage +10...15% (while Health is above 50%) | own Health above 50% | Martial weapons (Core), weapons (Nightfall) | 15% |
| E1b | "Guided by Fate" | Damage +10...15% (while Enchanted) | own enchanted | Martial weapons (Core) | 15% |
| E1c | "Dance with Death" | Damage +10...15% (while in a Stance) | own stance | Martial weapons (Core) | 15% |
| E1d | "To the Pain!" | Damage +14...15%; Armor -10 (while attacking) | attacking (the armor cost) | Martial weapons (Core) | 15% |
| E1e | "Brawn over Brains" | Damage +14...15%; Energy -5 | none | Martial weapons (Core) | 15% |
| E1f | "Too Much Information" | Damage +10...15% (vs. Hexed foes) | target hexed | Martial weapons (Core) | 15% |
| E1g | "Vengeance is Mine" | Damage +10...20% (while Health is below 50%) | own Health below 50% | Martial weapons (Core) | 20% |
| E1h | "Don't Fear the Reaper" | Damage +10...20% (while Hexed) | own hexed | Martial weapons (Core) | 20% |

- Changes: base damage of the weapon's attacks only (footnote above). `Damage_calculation`: "Base Damage
  can further be increased by one of the following inscription bonuses".
- Stacks: `15^50`: "The effects of this enhancement stack with other damage bonuses, including the 20%
  damage bonus received from customization." The words "one of the following" (`Damage_calculation`)
  say only one applies at a time; the page does not say what happens with two (not possible on one
  weapon).
- Interactions: "Brawn over Brains" in `Weapon_swapping`: keep a weapon with it and a shield to hide
  energy from energy denial; "The weapon set with a shield ... will grant a total of -5 energy".
  `Damage_calculation` example 1: an axe "with +15% while in stance modifier".
- Exceptions: "To the Pain!" in the List writes the cost as "Armor -10 (while attacking)"; the
  `Inscription` page splits it as "Damage +14...15% | Armor -10 (while attacking)". The `Inscription`
  page groups "Too Much Information" under "Damage +10...15%".

#### E2. "Don't Think Twice" (attach to: Weapons, teal) [NF]
- Changes: "Halves casting time of spells (Chance: 5...10%)". Inherent for: "Spellcasting weapons (Core),
  weapons (Nightfall)". Perfect 10%.
- Reads, stacks, limits: as C5.

#### E3. Martial weapon inscriptions (blue)

| # | Name | Text and range | Inherent bonus for (list) | Perfect |
|---|---|---|---|---|
| E3a | "I have the power!" | Energy +5 | Martial weapons (Prophecies, Nightfall), Runic Shield (Prophecies) | 5 |
| E3b | "Let the Memory Live Again" [NF] | Halves skill recharge of spells (Chance: 5...10%) | Martial weapons (Nightfall) | 10% |

- E3a interactions: `Energy_gain`: "use a one-handed martial weapon (i.e. spear) in combination with the
  focus item, and use the "I Have the Power!" inscription, as this gives the increase of 5 energy with no
  conditional requirements." Martial weapon inscription maximum "+5".
- E3b: `HSR` "Generic (10% max)"; stacks and limits as D13.

#### E4. Spellcasting weapon inscriptions (green/yellow)

| # | Name | Text and range (`Inscription`) | Range in the List | Inherent bonus for (list) | Perfect |
|---|---|---|---|---|---|
| E4a | "Aptitude not Attitude" | Halves casting time of spells of item's attribute (Chance: 10...20%) | same | Spellcasting weapons (Core) | 20% |
| E4b | "Seize the Day" | Energy +10...15; Energy regeneration -1 | same | Wands (Core), spellcasting weapons (Nightfall) | 15 |
| E4c | "Hale and Hearty" | Energy +1...5 (while Health is above 50%) | Energy +4...5 | Wands (Core) | 5 |
| E4d | "Have Faith" [NF] | Energy +1...5 (while Enchanted) | Energy +4...5 | Wands (Core) | 5 |
| E4e | "Don't call it a comeback!" [NF] | Energy +2...7 (while Health is below 50%) | Energy +5...7 | Wands (Core) | 7 |
| E4f | "I am Sorrow." [NF] | Energy +2...7 (while Hexed) | Energy +5...7 | Wands (Core) | 7 |

- **DISAGREE**: lower bounds of E4c-E4f differ between `Inscription` and `List_of_weapon_upgrades`.
- E4a: `Requirement`: affected by the weapon's requirement. Stacks and limits as C1.
- E4b: `Energy_gain`: ""Seize the Day" inscription required for the maximum energy increase on the wand
  ... incur[s] a -1 energy regeneration." `Weapon_swapping`: wand and focus "with Seize the Day and Live
  for Today inscriptions (or their inherent equivalents), which will give you up to 30 more energy for a
  price of -2 energy regeneration." `Energy_gain` table: Staff and Wand inscription "+5 (conditional);
  +7 (conditional); +15 (-1 energy regeneration)".
- Health and energy stacking: "Health and energy bonuses on weapons stack (although: see the bug notes
  below)" (`Effect_stacking`; the page carries no such bug notes - see section H).

#### E5. Focus item inscriptions (lilac/yellow)

| # | Name | Text and range (`Inscription`) | Range in the List | Inherent bonus for (list) | Perfect |
|---|---|---|---|---|---|
| E5a | "Serenity Now" | Halves skill recharge of spells (Chance: 5...10%) | Chance: 7...10% | Focus items (Core) | 10% |
| E5b | "Forget Me Not" | Halves skill recharge of spells of item's attribute (Chance: 10...20%) | Chance: 15...20% | Focus items (Core) | 20% |
| E5c | "Live for Today" | Energy +10...15; Energy regeneration -1 | same | Focus items (Core) | 15 |
| E5d | "Faith is My Shield" | Armor +4...5 (while Enchanted) | same | Focus items (Core) | 5 |
| E5e | "Ignorance is Bliss" [NF] | Armor +4...5; Energy -5 | same | Focus items (Core) | 5 |
| E5f | "Life is Pain" [NF] | Armor +4...5; Health -20 | same | Focus items (Core) | 5 |
| E5g | "Man for All Seasons" [NF] | Armor +4...5 (vs. Elemental damage) | same | Focus items (Core), Ascalon Aegis shield (Prophecies) | 5 |
| E5h | "Survival of the Fittest" [NF] | Armor +4...5 (vs. Physical damage) | same | Focus items (Core) | 5 |
| E5i | "Might Makes Right" [NF] | Armor +4...5 (while attacking) | same | Focus items (Core), Bulwark of Balthazar shield (Prophecies) | 5 |
| E5j | "Knowing is Half the Battle." [NF] | Armor +4...5 (while casting) | Armor +5 (while casting) | Focus items (Core), Ascalon Battle Staff (Prophecies) | 5 |
| E5k | "Down But Not Out" [NF] | Armor +5...10 (while Health is below 50%) | same | Focus items (Core) | 10 |
| E5l | "Hail to the King" [NF] | Armor +4...5 (while Health is above 50%) | same | Focus items (Core) | 5 |
| E5m | "Be Just and Fear Not" [NF] | Armor +5...10 (while hexed) | same | Focus items (Core) | 10 |

- **DISAGREE**: E5a, E5b chance lower bound; E5j range. The List marks "Ignorance is Bliss" with a
  "Nightfall" campaign cell; the `Inscription` page marks the [NF] footnote on E5e-E5m.
- E5b: `Requirement`: affected by the weapon's requirement. `HSR`: "Attribute specific (20% max)".
- Armor rows: core armor (common facts).
- E5c: as E4b.

#### E6. Focus item or shield inscriptions (bronze)

| # | Name | Text and range (`Inscription`) | Range in the List | Inherent bonus for (list) | Perfect |
|---|---|---|---|---|---|
| E6a | "Luck of the Draw" | Received physical damage -4...5 (Chance: 10...20%) | Received physical damage -5 (Chance: 11...20%) | Shields (Core), focus items (Nightfall) | 20% |
| E6b | "Sheltered by Faith" | Received physical damage -1...2 (while Enchanted) | same | Shields (Core), focus items (Nightfall) | 2 |
| E6c | "Nothing to Fear" | Received physical damage -1...3 (while Hexed) | same | Shields (Core), focus items (Nightfall) | 3 |
| E6d | "Run For Your Life!" | Received physical damage -1...2 (while in a Stance) | same | Shields (Core), focus items (Nightfall), Longbow (Blankets for the Settlers) (Prophecies) | 2 |
| E6e | "Master of My Domain" [NF] | Item's attribute +1 (Chance: 10...20%) | Chance: 11...20% | Focus items and shields (Core) | 20% |
| E6f | "Not the face!" [NF] | Armor +5...10 (vs. Blunt damage) | same | Focus items and shields (Core) | 10 |
| E6g | "Leaf on the Wind" [NF] | Armor +5...10 (vs. Cold damage) | same | Focus items and shields (Core) | 10 |
| E6h | "Like a Rolling Stone" [NF] | Armor +5...10 (vs. Earth damage) | same | Focus items and shields (Core) | 10 |
| E6i | "Sleep Now in the Fire" [NF] | Armor +5...10 (vs. Fire damage) | same | Focus items and shields (Core) | 10 |
| E6j | "Riders on the Storm" [NF] | Armor +5...10 (vs. Lightning damage) | same | Focus items and shields (Core) | 10 |
| E6k | "Through Thick and Thin" [NF] | Armor +5...10 (vs. Piercing damage) | same | Focus items and shields (Core) | 10 |
| E6l | "The Riddle of Steel" [NF] | Armor +5...10 (vs. Slashing damage) | same | Focus items and shields (Core) | 10 |
| E6m | "Fear Cuts Deeper" [NF] | Reduces Bleeding duration on you by 20% (Stacking) | same | Focus items and shields (Core), staves (Factions) | 20% |
| E6n | "I Can See Clearly Now" [NF] | Reduces Blind duration on you by 20% (Stacking) | same | Focus items and shields (Core), staves (Factions) | 20% |
| E6o | "Swift as the Wind" [NF] | Reduces Crippled duration on you by 20% (Stacking) | same | Focus items and shields (Core), staves (Prophecies, Factions) | 20% |
| E6p | "Soundness of Mind" [NF] | Reduces Dazed duration on you by 20% (Stacking) | same | Focus items and shields (Core) | 20% |
| E6q | "Strength of Body" [NF] | Reduces Deep Wound duration on you by 20% (Stacking) | same | Focus items and shields (Core), staves (Factions) | 20% |
| E6r | "Cast Out the Unclean" [NF] | Reduces Disease duration on you by 20% (Stacking) | same | Focus items and shields (Core), staves (Prophecies, Factions) | 20% |
| E6s | "Pure of Heart" [NF] | Reduces Poison duration on you by 20% (Stacking) | same | Focus items and shields (Core), staves (Factions) | 20% |
| E6t | "Only the Strong Survive" [NF] | Reduces Weakness duration on you by 20% (Stacking) | same | Focus items and shields (Core), staves (Factions) | 20% |

- **DISAGREE**: E6a range and chance; E6e chance lower bound.
- E6a-E6d interactions: `Damage_calculation` example: a shield inscription "Run For Your Life!" "that
  reduces damage by 2 while in a stance"; the formula is an image. `Weapon_swapping`: "a simple "reduces
  physical damage" mod may be applied on shields for a more affordable general-purpose defense but this
  method of protection is often significantly inferior."
- E6e: footnote "The benefit is only applied to the skill being used; see also: Of Attribute, Of
  Mastery." `Requirement`: affected by the weapon's requirement. Limits as D9. The List: "Only for the
  purposes of a skill's green numbers, the inherent effects of primary attributes are not affected." A
  second List note, whose marker is not visible in the scraped text: "Available for all Monk and
  Ritualist attributes, as well as all Necromancer, Mesmer and Elementalist attributes except for Soul
  Reaping, Fast Casting and Energy Storage."
- E6f-E6l: core armor. `Inherent_mod` example "Leaf on the Wind" +10 with a +24 ward gives +34;
  `Armor_calculation` example 3: ""Riders on the Storm" triggers versus lightning damage: 10" counted
  in Core armor.
- E6m-E6t: "(Stacking)" in the text. `Effect_stacking`: "Runes and inscriptions that provide condition
  reduction stack with each other. Runes that provide the same condition reduction do not stack."
  Condition duration cap: "[Unknown] | 0s"; "The cap only applies to the remaining duration".
  `Weapon_swapping`: players carry shields "inscribed against each type of damage and condition ... and
  to switch the equipped shield depending on the incoming damage type or what conditions they are about
  to be afflicted with."

#### E7. General inscriptions (gold, any equippable item)

| # | Name | Text | Inherent bonus for (list) |
|---|---|---|---|
| E7a | "Measure for Measure" | Highly salvageable | Equippable items (Core) |
| E7b | "Show me the money!" | Improved sale value (+50..75 Gold) | Equippable items (Core) |

- E7a: "This inscription only affects dropped weapons, i.e. it will not allow you to salvage an
  otherwise unsalvageable item". `Salvage`: such items "yield a greater amount of crafting materials".
  `Highly_salvageable`: "Some players believe that highly salvageable weapons are more likely to return
  rare rather than common crafting materials, but no one has published sufficient supporting data."
- E7b: "only affects the items which have a merchant value ... "Show me the money!" inscriptions add up
  to 62 Gold of extra value to "blue" items; up to 70 Gold to "purple" items; and up to 75 Gold for
  "gold" items." Neither changes a body.

### F. Inherent-only modifiers (no removable equivalent)

From `Inherent_mod`, "Other inherent mods from Prophecies and Factions do not have an equivalent
removable mod", and `List_of_weapon_upgrades`. All are bonus (not core) for armor.

#### F1. Zealous strength
- Pages: `Zealous_strength`, `List_of_weapon_upgrades`.
- What it is: "an unofficial term for the inherent modifier that boosts damage by 14...15% at the expense
  of one pip of energy degeneration. It can only be found on weapons that drop in Prophecies or
  Factions."
- Changes: in-game "Damage +14...15%, -1 energy degeneration"; example "Jade Sword ... Damage +14% /
  Energy regeneration -1".
- Stacks: "The effects of this enhancement stack with the 20% damage bonus received from a customized
  weapon."
- Exceptions: **DISAGREE**: the List gives "Damage +10...15%; Energy regeneration -1".
- Takes it: "Martial weapons (Prophecies, Factions)".

#### F2. Vampiric strength
- Pages: `Vampiric_strength`, `List_of_weapon_upgrades`.
- Changes: "Damage +14...15%, -1 health degeneration". "Players usually refer to weapons with this mod
  as +15/-1."
- Stacks: as F1.
- Exceptions: **DISAGREE**: the List gives "Damage +10...15%; Health regeneration -1".
- Takes it: "Martial weapons (Prophecies, Factions)".

#### F3. Inherent Attribute +1 (unlinked attribute)
- Pages: `List_of_weapon_upgrades`, `Inherent_mod`.
- Changes: "Attribute +1 (Chance: 11...20%)"; `Inherent_mod`: "+1 to an unlinked attribute (10...20%
  chance while using skills)". Example "Illusion Magic +1 (19% chance while using skills)" on a Tactics
  shield.
- Takes it: "Focus items and shields (Prophecies, Factions)".
- Other fields: as D9.

#### F4. Inherent HCT / HSR of an unlinked attribute
- Pages: `Inherent_mod`, `HCT`, `HSR`.
- Changes: "Halves casting time of an unlinked attribute's spells (Chance: 10...20%)." "Halves skill
  recharge of an unlinked attribute's spells (Chance: 10...20%)." `HCT`: "Some items are found with an
  HCT bonus of up to 10% chance for all spells, but not tied to any specific attribute." `HSR`: unique
  wands with "HSR of any spells (Chance: 10%)" and "HSR of a specific attribute (Chance: 20%)" (lists of
  item names on the page).
- Stacks / limits: as C1 and D13.

#### F5. Staff inherent HSR and Energy +10
- Pages: `Inherent_mod`, `HSR`, `Perfect`, `Energy_gain`.
- Changes: "Most staves have an inherent HSR (Chance: 10...20%)." `HSR`: "All but a few Staves carry an
  inherent recharge reduction with a maximum chance of 20%." "Generic (20% max) - Inherent staff
  modification". `Perfect`: Staff "11-22, HSR 20%, Energy +10". `Energy_gain`: Staff inherent "+10";
  Focus item inherent "+6 (unconditional); +12 (with attribute requirement)".
- Exceptions: `Inherent_mod` calls the +10 energy a "universal bonus" on "any staff with maximum stats".

#### F6. Inherent armor vs. affiliation or creature type
- Pages: `List_of_weapon_upgrades`, `Inherent_mod`, `Of_slaying`.
- Changes: "Armor +5...10 (vs. <affiliation or creature type>)". "Available for Charr, Demons, Dragons,
  Dwarves, Giants, Ogres, Plants, Skeletons, Tengu, Trolls and Undead (the same affiliations and creature
  types as of slaying). The Ascalon Aegis shield (Prophecies) and focus items and shields from Jonathan
  Blunt (Eye of the North) come with Armor +10 (vs. Charr). Four green shields Aegis of Terror, Aegis of
  Aaaaarrrrrrggghhh, Stygian Defender and Stygian Aegis with inherent Armor +10 (vs. Demons) bonus are
  available as drop in Nightfall."
- Reads: the attacker's affiliation or creature type.
- Stacks: bonus armor, capped +25.
- Takes it: "Focus items and shields (Prophecies, Factions)".

#### F7. Inherent staff condition reduction
- Pages: `Inherent_mod`, `List_of_weapon_upgrades`.
- Changes: "Inherent staff inscriptions that reduce duration for a specific condition by 20%". Per the
  List, on staves (Factions) for Bleeding, Blind, Deep Wound, Poison, Weakness; on staves (Prophecies,
  Factions) for Crippled and Disease.
- Stacks: as E6m-E6t.

#### F8. Fixed bonus damage vs. a creature, and Decade festival damage
- Pages: `Damage_calculation`.
- Changes: "All Decade martial weapons (Decade Axes "Rival Skies", Decade Bow "Falling Star", Decade
  Scythe "Funeral Fang", Decade Sword "Distant Horizon", Decade Spear "Mist Piercer", Decade Hammer
  "Roaring Earth" and Decade Daggers "High Noon") have an inherent 20% damage during festival events."
  "Various weapons in Prophecies have additional fixed damage against a specific creature type: The
  Foehammer and Ascalon Longbow crafted by Arthur Ayala (pre-Searing) and Hala (post-Searing) deal 1
  damage against Charr. The Battle Axe from Hylas deal 2 damage against Dwarves. The Battle Axe from the
  collector Leighton Cranford, the axe, hammer and longbow crafted by Grahame deal 3 (4 for the hammer)
  damage against undead. The Long Sword crafted by Grahame deals 3 damage against Giants. The unique
  Ogre-Slaying Knife deals 9 damage against Ogres."
- Reads: festival event active; target creature type.
- Other fields: the page does not say.

#### F9. Inherent prefixes on non-unique weapons
- Pages: `Gallery_of_non-unique_weapons_with_inherent_prefixes`, `Inherent_mod`.
- Items listed: Fiery Gladius, Fiery Dragon Sword, Vampiric Dragon Sword, Icy Dragon Sword, Fiery Blade
  Axe, Icy Blade Axe, Fiery Embersteel Blade, Sunspear (promotional), Soulbreaker (promotional), Glacial
  Blade (promotional), Spiritbinder (promotional), Soul Shrieker, Death's Head (promotional), Hourglass
  Staff (promotional), Snake's Envy (promotional), Scorpion Bow (promotional), Nevermore Flatbow,
  Scorpion's Lust (promotional), Black Hawk's Lust (promotional), Rhino's Charge, Darksteel Longbow
  (promotional), Bear's Sloth (promotional), Bonecrusher (promotional), Dragon Fangs (promotional),
  Rhino's Sloth (promotional). The gallery does not state which prefix each carries beyond the name.
- Changes: as the matching prefix in section B; cannot be removed (`Inherent_mod`: "invariable modifiers
  (e.g. the prefix on a Fiery Gladius)").

### G. Weapon sets and swapping

#### G1. Weapon set and weapon swap
- Pages: `Weapon_set`, `Weapon_swapping`, `Of_Enchanting`, `Vampiric`, `Zealous`.
- What it is: "Weapon sets allow a player to swap a combination of weapons and focus items or shields
  via the F1, F2, F3, and F4 hotkeys by default." "By default, only one weapon set is active in the
  interface."
- Reads: the active set.
- Changes: which item's upgrades are in force (only the active set's; see "Since you continue to lose
  health unless you are successfully hitting a foe, switch to an alternative weapon", `Vampiric`).
- When: "Weapon swaps are queued, like any other action; if you want the swap to take place sooner,
  press <escape> to clear the queue."
- Stacks / order: `Of_Enchanting`: "Equipping or re-equipping a weapon as your active weapon set makes
  the weapon effect apply after other effects that were already active on the character".
- Interactions: energy hiding: "Energy that is hidden in this way cannot be destroyed by foes using
  skills like Energy Burn or Debilitating Shot or by using skills like Purge Signet. This can also be
  used to prematurely end hexes with an 'ends if target foe's energy reaches zero' clause such as
  Malaise." `Energy_gain`: "Anything that changes maximum energy will also have an effect on current
  energy - in this way, it is possible for characters to have negative energy". Projectile in flight
  (`Vampiric`, `Zealous` bugs, B13, B14).
- Exceptions: "[Bug] Sometimes after a swap, weapons do not return to their originally placed inventory
  slot." Items in sets 2-4 take an inventory slot and show "a small 4-pointed star symbol".

---

## Part 2 - in the model's terms

Terms are from `config/flavors/Vanilla/World/skills/terms.json` (fields `kind`, `rule`, `when`, `if`,
`do`, `to`, `applies_to`, `lasting_kind`, `change`, `ends`), each looked up there. Two phrases recur and
have no term: the wearing condition - `no term` "while the item is wielded / in the active weapon set"
(the nearest, `when: while_equipped`, means "while the skill is on the skill bar"); and its end -
`no term` "when the item is unequipped or the weapon set is swapped". They are written below as
[worn] and [unworn].

| Entry | Route | Terms |
|---|---|---|
| A1 Upgrade component | none of the three - it is the slot and application rule, not an effect | `no term` "upgrade component / prefix / suffix slot" |
| A2 Inscription slot | none of the three - a slot rule | `no term` "inscription slot", "inscribable" |
| A3 Inherent modifier | lasting - a built-in upgrade, with the one difference that its armor is bonus armor | change: per bonus; `no term` "core armor vs bonus armor" |
| A4 Customization | flat - a fixed property of the item | change: damage_dealt; `no term` "base damage x1.20", "customized for <character>" |
| A5 Perfect | none of the three - a description of maximum rolls | `no term` "maximum roll" |
| A6 Requirement | flat - it scales the item's own numbers | rule: no rule term for items; if: attribute_rank; `no term` "requirement not met: base damage 1/3, shield armor 8 or 5, focus energy 6 or 3" |
| A7 Salvage of upgrades | none of the three - an item operation, not a body effect | change: item_rewards (for the retention chance); `no term` "salvage upgrade component" |
| A8 Item stacking | none of the three - inventory | `no term` "stack of 250" |
| A9 Item spell | none of the three - a skill, read with the skills | kind: no item-spell kind term; lasting_kind: item_spell; ends: bundle_dropped; when: bundle_dropped |
| B1 Barbed | lasting | change: duration_of_effects_applied; applies_to: conditions (Bleeding); when [worn]; ends [unworn] |
| B2 Crippling | lasting | change: duration_of_effects_applied; applies_to: conditions (Crippled); [worn]/[unworn] |
| B3 Cruel | lasting | change: duration_of_effects_applied; applies_to: conditions (Deep Wound); [worn]/[unworn] |
| B4 Heavy | lasting | change: duration_of_effects_applied; applies_to: conditions (Weakness); [worn]/[unworn] |
| B5 Poisonous | lasting | change: duration_of_effects_applied; applies_to: conditions (Poison); [worn]/[unworn] |
| B6 Silencing | lasting | change: duration_of_effects_applied; applies_to: conditions (Dazed); [worn]/[unworn] |
| B7 Ebon | lasting | change: damage_type; applies_to: attacks; [worn]/[unworn] |
| B8 Fiery | lasting | change: damage_type; applies_to: attacks; [worn]/[unworn] |
| B9 Icy | lasting | change: damage_type; applies_to: attacks; [worn]/[unworn] |
| B10 Shocking | lasting | change: damage_type; applies_to: attacks; [worn]/[unworn] |
| B11 Furious | clause - chance on hit | when: attack_hits; if: chance; do: gain_adrenaline, multiply_effect_amount; applies_to: adrenaline_gain; `no term` "double adrenaline gain" |
| B12 Sundering | clause - chance per attack | when: attacks; if: chance; do: armor_penetration; applies_to: attacks; `no term` "bonus armor penetration, added to the largest base" |
| B13 Vampiric | clause (drain on hit) plus a lasting part (degeneration) | when: attack_hits; do: steal_health; to: foes_hit; change: attack_life_stealing, health_degeneration; [worn]/[unworn]; `no term` "not counted as damage for triggering skills" |
| B14 Zealous | clause (energy on hit) plus a lasting part (degeneration) | when: attack_hits; do: gain_energy; to: you; change: energy_degeneration; [worn]/[unworn] |
| C1 Adept | clause - chance per spell | when: casts_spell; if: chance; applies_to: spells (of the item's attribute); change: activation_time; `no term` "halves casting time" |
| C2 Defensive | lasting | change: armor; [worn]/[unworn] |
| C3 Hale | lasting | change: maximum_health; [worn]/[unworn] |
| C4 Insightful | lasting | change: maximum_energy; [worn]/[unworn] |
| C5 Swift | clause - chance per spell | when: casts_spell; if: chance; applies_to: spells; change: activation_time; `no term` "halves casting time" |
| D1 of Defense | lasting | change: armor; [worn]/[unworn] |
| D2 of Shelter | lasting | change: armor; applies_to: damage (physical); [worn]/[unworn] |
| D3 of Warding | lasting | change: armor; applies_to: damage (elemental); [worn]/[unworn] |
| D4 of Enchanting | lasting | change: duration_of_effects_applied; applies_to: enchantments; [worn]/[unworn]; `no term` "applies in the order equipped among other duration effects" |
| D5 of Fortitude | lasting | change: maximum_health; [worn]/[unworn] |
| D6 of Devotion | lasting | change: maximum_health; if: is_enchanted; [worn]/[unworn] |
| D7 of Endurance | lasting | change: maximum_health; if: under_other_effect (stance); [worn]/[unworn] |
| D8 of Valor | lasting | change: maximum_health; if: is_hexed; [worn]/[unworn] |
| D9 of <Attribute> | clause - chance per skill use | when: uses_skill; if: chance; applies_to: attributes; change: attribute_ranks; `no term` "+1 for the skill being used only, may exceed 20" |
| D10 of Mastery | clause - chance per skill use | when: uses_skill; if: chance; applies_to: attributes (item's attribute); change: attribute_ranks; `no term` "+1 for the skill being used only" |
| D11 of Swiftness | clause - chance per spell | when: casts_spell; if: chance; applies_to: spells; change: activation_time; `no term` "halves casting time" |
| D12 of Aptitude | clause - chance per spell | when: casts_spell; if: chance; applies_to: spells (item's attribute); change: activation_time; `no term` "halves casting time" |
| D13 of Quickening | clause - chance per spell | when: casts_spell; if: chance; do: change_recharge; applies_to: spells; `no term` "halves skill recharge" |
| D14 of Memory | clause - chance per spell | when: casts_spell; if: chance; do: change_recharge; applies_to: spells (item's attribute); `no term` "halves skill recharge" |
| D15 of <creature>slaying | lasting | change: damage_dealt; if: creature_type; applies_to: attacks; [worn]/[unworn] |
| D16 of the (Profession) | lasting | change: attribute_ranks; applies_to: attributes (a primary attribute); [worn]/[unworn]; `no term` "set to 4...5 if lower; non-stacking; PvE only" |
| E1a "Strength and Honor" | lasting | change: damage_dealt; if: health_threshold (above 50%); applies_to: attacks; [worn]/[unworn]; `no term` "base weapon damage only" |
| E1b "Guided by Fate" | lasting | change: damage_dealt; if: is_enchanted; applies_to: attacks; [worn]/[unworn] |
| E1c "Dance with Death" | lasting | change: damage_dealt; if: under_other_effect (stance); applies_to: attacks; [worn]/[unworn] |
| E1d "To the Pain!" | lasting | change: damage_dealt, armor (-10); if: is_attacking (for the armor); applies_to: attacks; [worn]/[unworn] |
| E1e "Brawn over Brains" | lasting | change: damage_dealt, maximum_energy (-5); applies_to: attacks; [worn]/[unworn] |
| E1f "Too Much Information" | lasting | change: damage_dealt; if: is_hexed (the target foe); applies_to: attacks; [worn]/[unworn] |
| E1g "Vengeance is Mine" | lasting | change: damage_dealt; if: health_threshold (below 50%); applies_to: attacks; [worn]/[unworn] |
| E1h "Don't Fear the Reaper" | lasting | change: damage_dealt; if: is_hexed; applies_to: attacks; [worn]/[unworn] |
| E2 "Don't Think Twice" | clause - chance per spell | when: casts_spell; if: chance; applies_to: spells; change: activation_time; `no term` "halves casting time" |
| E3a "I have the power!" | lasting | change: maximum_energy; [worn]/[unworn] |
| E3b "Let the Memory Live Again" | clause - chance per spell | when: casts_spell; if: chance; do: change_recharge; applies_to: spells; `no term` "halves skill recharge" |
| E4a "Aptitude not Attitude" | clause - chance per spell | when: casts_spell; if: chance; applies_to: spells (item's attribute); change: activation_time; `no term` "halves casting time", "affected by the item's requirement" |
| E4b "Seize the Day" | lasting | change: maximum_energy, energy_degeneration; [worn]/[unworn] |
| E4c "Hale and Hearty" | lasting | change: maximum_energy; if: health_threshold (above 50%); [worn]/[unworn] |
| E4d "Have Faith" | lasting | change: maximum_energy; if: is_enchanted; [worn]/[unworn] |
| E4e "Don't call it a comeback!" | lasting | change: maximum_energy; if: health_threshold (below 50%); [worn]/[unworn] |
| E4f "I am Sorrow." | lasting | change: maximum_energy; if: is_hexed; [worn]/[unworn] |
| E5a "Serenity Now" | clause - chance per spell | when: casts_spell; if: chance; do: change_recharge; applies_to: spells; `no term` "halves skill recharge" |
| E5b "Forget Me Not" | clause - chance per spell | when: casts_spell; if: chance; do: change_recharge; applies_to: spells (item's attribute); `no term` "halves skill recharge", "affected by the item's requirement" |
| E5c "Live for Today" | lasting | change: maximum_energy, energy_degeneration; [worn]/[unworn] |
| E5d "Faith is My Shield" | lasting | change: armor; if: is_enchanted; [worn]/[unworn]; `no term` "core armor" |
| E5e "Ignorance is Bliss" | lasting | change: armor, maximum_energy (-5); [worn]/[unworn]; `no term` "core armor" |
| E5f "Life is Pain" | lasting | change: armor, maximum_health (-20); [worn]/[unworn]; `no term` "core armor" |
| E5g "Man for All Seasons" | lasting | change: armor; applies_to: damage (elemental); [worn]/[unworn]; `no term` "core armor" |
| E5h "Survival of the Fittest" | lasting | change: armor; applies_to: damage (physical); [worn]/[unworn]; `no term` "core armor" |
| E5i "Might Makes Right" | lasting | change: armor; if: is_attacking; [worn]/[unworn]; `no term` "core armor" |
| E5j "Knowing is Half the Battle." | lasting | change: armor; if: is_using_skill (casting); [worn]/[unworn]; `no term` "core armor" |
| E5k "Down But Not Out" | lasting | change: armor; if: health_threshold (below 50%); [worn]/[unworn]; `no term` "core armor" |
| E5l "Hail to the King" | lasting | change: armor; if: health_threshold (above 50%); [worn]/[unworn]; `no term` "core armor" |
| E5m "Be Just and Fear Not" | lasting | change: armor; if: is_hexed; [worn]/[unworn]; `no term` "core armor" |
| E6a "Luck of the Draw" | clause - chance on being hit | when: would_take_damage; if: chance; do: reduce_incoming_damage; applies_to: damage (physical) |
| E6b "Sheltered by Faith" | lasting | change: damage_taken; if: is_enchanted; applies_to: damage (physical); [worn]/[unworn] |
| E6c "Nothing to Fear" | lasting | change: damage_taken; if: is_hexed; applies_to: damage (physical); [worn]/[unworn] |
| E6d "Run For Your Life!" | lasting | change: damage_taken; if: under_other_effect (stance); applies_to: damage (physical); [worn]/[unworn] |
| E6e "Master of My Domain" | clause - chance per skill use | when: uses_skill; if: chance; applies_to: attributes (item's attribute); change: attribute_ranks; `no term` "+1 for the skill being used only", "affected by the item's requirement" |
| E6f "Not the face!" | lasting | change: armor; applies_to: damage (Blunt); [worn]/[unworn]; `no term` "core armor" |
| E6g "Leaf on the Wind" | lasting | change: armor; applies_to: damage (Cold); [worn]/[unworn]; `no term` "core armor" |
| E6h "Like a Rolling Stone" | lasting | change: armor; applies_to: damage (Earth); [worn]/[unworn]; `no term` "core armor" |
| E6i "Sleep Now in the Fire" | lasting | change: armor; applies_to: damage (Fire); [worn]/[unworn]; `no term` "core armor" |
| E6j "Riders on the Storm" | lasting | change: armor; applies_to: damage (Lightning); [worn]/[unworn]; `no term` "core armor" |
| E6k "Through Thick and Thin" | lasting | change: armor; applies_to: damage (Piercing); [worn]/[unworn]; `no term` "core armor" |
| E6l "The Riddle of Steel" | lasting | change: armor; applies_to: damage (Slashing); [worn]/[unworn]; `no term` "core armor" |
| E6m "Fear Cuts Deeper" | lasting | change: duration_of_effects_on_bearer; applies_to: conditions (Bleeding); [worn]/[unworn] |
| E6n "I Can See Clearly Now" | lasting | change: duration_of_effects_on_bearer; applies_to: conditions (Blind); [worn]/[unworn] |
| E6o "Swift as the Wind" | lasting | change: duration_of_effects_on_bearer; applies_to: conditions (Crippled); [worn]/[unworn] |
| E6p "Soundness of Mind" | lasting | change: duration_of_effects_on_bearer; applies_to: conditions (Dazed); [worn]/[unworn] |
| E6q "Strength of Body" | lasting | change: duration_of_effects_on_bearer; applies_to: conditions (Deep Wound); [worn]/[unworn] |
| E6r "Cast Out the Unclean" | lasting | change: duration_of_effects_on_bearer; applies_to: conditions (Disease); [worn]/[unworn] |
| E6s "Pure of Heart" | lasting | change: duration_of_effects_on_bearer; applies_to: conditions (Poison); [worn]/[unworn] |
| E6t "Only the Strong Survive" | lasting | change: duration_of_effects_on_bearer; applies_to: conditions (Weakness); [worn]/[unworn] |
| E7a "Measure for Measure" | none of the three - changes salvage yield of the item, not the body | `no term` "highly salvageable" |
| E7b "Show me the money!" | none of the three - changes the item's sale value | `no term` "improved sale value" |
| F1 Zealous strength | lasting | change: damage_dealt, energy_degeneration; applies_to: attacks; [worn]/[unworn] |
| F2 Vampiric strength | lasting | change: damage_dealt, health_degeneration; applies_to: attacks; [worn]/[unworn] |
| F3 Inherent Attribute +1 (unlinked) | clause - chance per skill use | when: uses_skill; if: chance; change: attribute_ranks; applies_to: attributes |
| F4 Inherent HCT / HSR (unlinked) | clause - chance per spell | when: casts_spell; if: chance; change: activation_time / do: change_recharge; applies_to: spells |
| F5 Staff inherent HSR and Energy +10 | flat (Energy +10, the item's own number) and clause (HSR chance) | change: maximum_energy; when: casts_spell; if: chance; do: change_recharge; applies_to: spells |
| F6 Inherent armor vs creature type | lasting | change: armor; if: creature_type (the attacker); [worn]/[unworn]; `no term` "bonus armor" |
| F7 Inherent staff condition reduction | lasting | change: duration_of_effects_on_bearer; applies_to: conditions; [worn]/[unworn] |
| F8 Fixed damage vs creature; Decade festival damage | flat - the item's own fixed numbers | change: damage_dealt; if: creature_type; `no term` "during festival events" |
| F9 Inherent prefixes on non-unique weapons | lasting - as the matching prefix | change: damage_type or as B; [worn]/[unworn] |
| G1 Weapon set and swap | none of the three - the switch that puts upgrades in or out of force | `no term` "active weapon set", "swap queued like an action" |

The count by route is the tally at the end of this file.

---

## Cross-cutting rules met

- **Bonus vs core armor.** Inscriptions giving armor are core armor; all other weapon mods and inherent
  mods are bonus armor (`Armor_calculation`, `Inherent_mod`). Bonus armor: "If the net Bonus is 26 or
  above, add 25 armor or the highest flat bonus provided by a single effect (if higher than 25)." "If the
  net Bonus is negative, it can only decrease your armor to 60, or to your Core armor, if that is lower
  than 60." Order: core, then bonus, then armor penetration, then special armor. Exception: "the bonus
  armor from a weapon upgrade of the Dervish will stack beyond +25" (`Of_the_(Profession)`).
- **Rounding of armor penetration.** "131 x 0.75 = 98.25, rounded to 98"; "The actual effective armor
  rating after calculation may be one lower than expected if Armor Penetration is involved, because its
  exact mechanics are unknown." (`Armor_calculation`).
- **Armor penetration stacking.** Base penetration: "If there is more than one source, only the highest
  value is used." Bonus penetration "do stack (adding them together) and add to the largest base armor
  penetration." (`Armor_penetration`).
- **Damage bonuses.** Customization x1.20 of base damage; "one of the following inscription bonuses";
  slaying "further increase"; all "stack with other damage bonuses, including the 20% damage bonus
  received from customization" (`15^50`, `Zealous_strength`, `Vampiric_strength`, `Damage_calculation`).
  "General damage modifiers ... are taken into account at the end of damage calculation for each packet
  of damage." `Effect_stacking`: "Percentage modifiers stacking multiplicatively tend to be the rule
  rather than the exception (for example: healing, adrenaline gain, recharge time, and damage
  multipliers also)." The combining formulas themselves are images on `Damage_calculation`.
- **Weapon health and energy.** "Health and energy bonuses on weapons stack" (`Effect_stacking`).
- **Casting and recharge mods.** "Weapon upgrades that affect casting and recharge times stack, but are
  capped". Recharge: "-50% ... A single skill's effect can bypass this limit; item mods cannot stack
  beyond this limit." Activation time: "+150% | -25% | Fast Casting does not count toward this cap."
  "Random chances stack multiplicatively rather than additively." Two 20% chances: "32% of receiving
  either bonus, 4% of receiving both, and 64% of receiving no bonus" (`20^20`).
- **Condition duration.** Prefixes lengthen conditions the wielder inflicts, from any skill, by 33%,
  "as long as the weapon is equipped when the <condition> is inflicted", self-inflicted included.
  Off-hand inscriptions reduce conditions on the wielder by 20% "(Stacking)"; "Runes and inscriptions
  that provide condition reduction stack with each other. Runes that provide the same condition
  reduction do not stack."
- **Order of duration effects.** `Of_Enchanting`: no universal order; it follows the order effects were
  applied; equipping the weapon places its effect after those already active.
- **Attribute.** Cap 20 on attribute rank, "21 can be reached using weapons with a chance of boosting an
  attribute" (`Effect_stacking`); `Of_the_(Profession)`: up to 6 with a +1 chance item. +1 chance
  bonuses act only "for the skill being used".
- **Adrenaline gain.** "Adrenaline gain multipliers are capped at +100%" (`Adrenaline`).
- **Regeneration.** "Health or energy regeneration | +10 | -10 | These caps also apply to single
  effects" (`Effect_stacking`); "Each pip of Energy regeneration generates 1 Energy every 3 seconds"
  (`Energy_gain`); Vampiric -1 "lose 2 health every second" (`Vampiric`).
- **On-hit bonuses and swaps.** Vampiric and Zealous apply on hit; elemental prefixes on a ranged
  weapon apply on attack; swapping while a projectile flies gives both (bug, B13/B14).
- **Weapon swap.** Swaps are queued like any action; only the active set's item is in force; equipping
  re-orders the item's duration effect (G1).
- **Requirement.** Not meeting it cuts base damage, shield armor and focus energy, keeps modifiers
  (`Damage_calculation`), but affects three inscriptions (`Requirement`).

## Pages met and not read

- `List_of_salvageable_upgrades_from_collector_rewards` (economy/source list)
- `Unique_item` beyond its first paragraphs; the per-campaign unique item lists
- `Bundle`, `Renewing Memories`, `Urn of Saint Viktor`
- `Critical hit`, `Strike level` images on `Damage_calculation` (formulas are images, not text)
- `List of armor effects by category`, `Armor rating`, `Armor bonus` (armor group)
- `Priests of Balthazar`, `Weaponsmith`, `Hall of Monuments`, `Jonathan Blunt`, the named collectors
- `Healer's Boon`, `Fast Casting`, `Blessed Aura` and other skills named only as examples
- `Effect stacking` "bug notes" referred to but absent from the page
- `Event stack`
- `Elemental_damage`, `Armor-ignoring damage`
- `Category:Unreplicable non-unique items`, `Category:Non-unique weapons with inherent prefixes`
- `Keiran's Bow`, `The Bison Cup`, `Sharptooth's Shield`

## Pages asked for that could not be found

- `40/20/20`, `40/40`, `60/60`: searched the path list for names starting `40` or `60`, for `^` and
  `%5E` (only `15^50` and `20^20` exist), for `%2F`, `40-40`, `40_40`, `/40`, `_40`, "forty", "sixty".
  No file. The `20^20` page links them; they are weapon-set names, not mechanics.
- `Old school` (named by `Inherent_mod` and `Inscribable`): searched `Old_school`, `old school`, `OS`;
  no page; the term is defined on `Inherent_mod` and `Inscribable` themselves.
- `Of_Royal_Blood` matched the `Of_` search but is a Factions monster skill, not an upgrade; not part of
  this group.
- The 52 single-inscription pages (`%22<name>%22.html`) exist but each is a copy of `Inscription`; no
  inscription has its own page text.

## Tally

Routes, one count per Part 2 row (106 rows; a row naming two routes is counted by the first named -
B13, B14 and F5):
- flat: 4 - A4, A6, F5, F8
- lasting: 72 - A3, B1-B10 (10), C2-C4 (3), D1-D8 (8), D15, D16, E1a-E1h (8), E3a, E4b-E4f (5),
  E5c-E5m (11), E6b-E6d (3), E6f-E6t (15), F1, F2, F6, F7, F9
- clause: 21 - B11-B14 (4), C1, C5, D9-D14 (6), E2, E3b, E4a, E5a, E5b, E6a, E6e, F3, F4
- none of the three: 9 - A1, A2, A5, A7, A8, A9, E7a, E7b, G1
