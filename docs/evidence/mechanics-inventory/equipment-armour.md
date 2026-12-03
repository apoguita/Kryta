# Equipment: armour, runes, insignias and headgear, read from the wiki

Group: ARMOUR, RUNES, INSIGNIAS AND HEADGEAR. Brief: `BRIEF-equipment.md`. Source: the scrape
`frenkey-derp/scraped_wiki`, folder `pages/`, read on 2026-12-02. Every entry names the page files
it was read from (`<Title>.html`). Facts only; nothing here designs or recommends.

Reading notes that apply to the whole file:

- Several pages are redirects that the scrape stores as full copies: `Headgear.html`, `Armors.html`
  and `Armor.html` carry the same text; `Armor_level.html` = `Armor_rating.html`;
  `Insignias.html` = `Insignia.1.html` = `Insignia.html`; `Runes.html` = `Rune.html`;
  `Attribute_armor.html` =
  `Attribute_bonus.html`; `Infused.html` = `Infusion.html`; `Rune_of_Minor_Vigor.html`,
  `Rune_of_Major_Vigor.html`, `Rune_of_Superior_Vigor.html` = `Rune_of_Vigor.html`;
  `Rune_of_Minor_Absorption.html`, `Rune_of_Superior_Absorption.html` and the three
  `Warrior_Rune_of_*_Absorption.html` = `Rune_of_Absorption.html`; each `Rune_of_Minor_<X>.html`
  = `Rune_of_<X>.html` (checked by identical text).
- The wiki shows profession names in tables as icons; where the text scrape lost them, the table
  was read again from the page's raw HTML (`title=` of the icon). This is said where it happened.
- Every formula on `Armor_rating.html`, `Armor_calculation.html` and `Damage_calculation.html` is an
  image (`Armor rating formula.png`, `Damage calculation formula22.png`, ...). The scrape's
  `images/` folder does not hold them, so no formula is quoted here; the tables and worked
  examples the pages print are quoted instead.

---

## Part 1 - the inventory

### A. Armour itself

#### A1. Armour pieces and the armour set

- **Pages**: `Armor.html` (also `Headgear.html`, `Armors.html`), `Damage_calculation.html`.
- **What it is**: "Armor is worn by a character to partially protect them from damage. Every
  character starts with a weakest-level set." "A character may wear up to five pieces of armor at a
  time": "Helm/headgear (often shared between basic armor sets)", "Chest armor", "Hand armor",
  "Leg armor", "Footwear". "Armor has three properties: Armor art - the appearance ...; Armor
  rating - the numerical value that determines damage protection; Armor bonus - other bonuses on
  each piece, both profession-specific and by upgrades."
- **What it reads**: which piece sits in which of the five slots.
- **What it changes**: the armour rating of the location it covers (A3); its bonuses (A7-A9).
- **When it applies and how it ends**: while worn. "Armor pieces cannot be swapped in a PvP match,
  after the October 25, 2006 update."
- **How it stacks**: per location, not summed: quoted from the Tablet of Wisdom on the page: "each
  piece of armor you wear on a different body location is used to determine how much damage you
  take when that specific body location is struck by an attack ... Only your headgear is taken into
  account for that particular blow. Note that some defenses, such as shields, absorption runes, item
  upgrades, and spells will give you additional armor on all body locations simultaneously.
  Furthermore, effects that reduce a target's armor, reduce it on all armor locations
  simultaneously."
- **Limits and caps**: five pieces.
- **Interactions**: "Certain salvage items are also labeled as armor, but they can't be equipped or
  upgraded. They symbolically represent the armor that enemies wear. They are the source of runes and
  insignias, though the creatures that drop these items do not directly benefit from them." Walking
  sound: "The sound is determined by the top or leg armor with the highest sound, and any costume
  body will override the sound of the armor if shown."
- **Exceptions, anomalies, unsure**: "Anomaly. Armor inventory icons depend on the viewing
  character's gender, not the gender of the character to which they are customized." "Bug.
  Switching the feet armor piece can cause a visual bug where the UV Map and dye color of the feet
  armor piece is applied to the legs armor piece instead. This is only temporary, as this does not
  persist through zoning or logging out."

#### A2. Armour rating and the damage multiplier

- **Pages**: `Armor_rating.html` (also `Armor_level.html`), `Armor-respecting_damage.html`,
  `Armor-ignoring_damage.html`, `Damage_calculation.html`.
- **What it is**: "Armor rating (AR) is a statistic that determines how much damage a creature will
  take from most sources of physical damage and elemental damage."
- **What it reads**: the armour rating of the struck location against the damage type, after
  armour calculation (A4); for non-attacks, the page says "The damage multiplier can also be found
  for non attack skills if the attacker is the same level as you with the equation" (the equation
  is an image, not in the scrape). `Damage_calculation.html`: "Armor level is the final armor rating
  obtained after Armor calculation"; its formula is an image.
- **What it changes**: the damage taken from armour-respecting damage. "In broad terms, every gain
  of 40 points of armor rating cuts 50% of non-armor-ignoring damage and every 40 points lost of AR
  doubles that same kind of damage. For example, creatures with an AR of 100 take half as much
  damage as those with AR 60 and twice as much as those with AR 140." "Having 60 armor rating is
  regarded as the baseline, so a spell that reads "Deals 100 fire damage to target foe" would deal
  the full 100 damage to a foe with 60 armor but only 50 damage to a foe with 100 armor."
  Creature armour: "The armor rating for creatures in PvE is dependent on level where the actual
  armor rating can be typically calculated by (creature AR = 3 * Level + Armor bonus), where armor
  bonus is profession specific. Many creatures in PvE do not follow this formula and may be
  significantly resistant or vulnerable to certain types of damage."

  Table 1, "how much damage you should take from normal attacks and spells" (armour = multiplier),
  every row:

  ```
  0=2.828, 5=2.594, 10=2.378, 15=2.182, 20=2.000, 25=1.834, 30=1.682, 35=1.542, 40=1.414, 45=1.297
  50=1.189, 55=1.091, 60=1.000, 65=0.917, 70=0.841, 75=0.771, 80=0.707, 85=0.648, 90=0.595, 95=0.545
  100=0.500, 105=0.459, 110=0.420, 115=0.386, 120=0.354, 125=0.324, 130=0.297, 135=0.273, 140=0.250, 145=0.229
  150=0.210, 155=0.193, 160=0.177, 165=0.162, 170=0.149, 175=0.136, 180=0.125, 185=0.115, 190=0.105, 195=0.096
  ```

  Table 2, "based on a change in armor rating (e.g. if you had 60 armor and were taking spell damage
  of 100, how much damage would you take if your armor was reduced by 20? 100 * 1.4142)", every row:

  ```
  -40=2.0000, -39=1.9656, -38=1.9319, -37=1.8987, -36=1.8661, -35=1.8340, -34=1.8025, -33=1.7715, -32=1.7411, -31=1.7112
  -30=1.6818, -29=1.6529, -28=1.6245, -27=1.5966, -26=1.5692, -25=1.5422, -24=1.5157, -23=1.4897, -22=1.4641, -21=1.4389
  -20=1.4142, -19=1.3899, -18=1.3660, -17=1.3426, -16=1.3195, -15=1.2968, -14=1.2746, -13=1.2527, -12=1.2311, -11=1.2100
  -10=1.1892, -9=1.1688, -8=1.1487, -7=1.1290, -6=1.1096, -5=1.0905, -4=1.0718, -3=1.0534, -2=1.0353, -1=1.0175
  +1=0.9828, +2=0.9659, +3=0.9493, +4=0.9330, +5=0.9170, +6=0.9013, +7=0.8858, +8=0.8706, +9=0.8556, +10=0.8409
  +11=0.8265, +12=0.8123, +13=0.7983, +14=0.7846, +15=0.7711, +16=0.7579, +17=0.7448, +18=0.7320, +19=0.7195, +20=0.7071
  +21=0.6950, +22=0.6830, +23=0.6713, +24=0.6598, +25=0.6484, +26=0.6373, +27=0.6263, +28=0.6156, +29=0.6050, +30=0.5946
  +31=0.5844, +32=0.5743, +33=0.5645, +34=0.5548, +35=0.5453, +36=0.5359, +37=0.5267, +38=0.5176, +39=0.5087, +40=0.5000
  ```

  Table 3, "an extended version of the first table, listed to show how the extremes of armor affect
  damage", every row (AR 0 to 279, step 1):

  ```
  0=2.8284, 1=2.7798, 2=2.7321, 3=2.6851, 4=2.6390, 5=2.5937, 6=2.5491, 7=2.5053, 8=2.4623, 9=2.4200
  10=2.3784, 11=2.3376, 12=2.2974, 13=2.2579, 14=2.2191, 15=2.1810, 16=2.1435, 17=2.1067, 18=2.0705, 19=2.0350
  20=2.0000, 21=1.9656, 22=1.9319, 23=1.8987, 24=1.8661, 25=1.8340, 26=1.8025, 27=1.7715, 28=1.7411, 29=1.7112
  30=1.6818, 31=1.6529, 32=1.6245, 33=1.5966, 34=1.5692, 35=1.5422, 36=1.5157, 37=1.4897, 38=1.4641, 39=1.4389
  40=1.4142, 41=1.3899, 42=1.3660, 43=1.3426, 44=1.3195, 45=1.2968, 46=1.2746, 47=1.2527, 48=1.2311, 49=1.2100
  50=1.1892, 51=1.1688, 52=1.1487, 53=1.1290, 54=1.1096, 55=1.0905, 56=1.0718, 57=1.0534, 58=1.0353, 59=1.0175
  60=1.0000, 61=0.9828, 62=0.9659, 63=0.9493, 64=0.9330, 65=0.9170, 66=0.9013, 67=0.8858, 68=0.8706, 69=0.8556
  70=0.8409, 71=0.8265, 72=0.8123, 73=0.7983, 74=0.7846, 75=0.7711, 76=0.7579, 77=0.7448, 78=0.7320, 79=0.7195
  80=0.7071, 81=0.6950, 82=0.6830, 83=0.6713, 84=0.6598, 85=0.6484, 86=0.6373, 87=0.6263, 88=0.6156, 89=0.6050
  90=0.5946, 91=0.5844, 92=0.5743, 93=0.5645, 94=0.5548, 95=0.5453, 96=0.5359, 97=0.5267, 98=0.5176, 99=0.5087
  100=0.5000, 101=0.4914, 102=0.4830, 103=0.4747, 104=0.4665, 105=0.4585, 106=0.4506, 107=0.4429, 108=0.4353, 109=0.4278
  110=0.4204, 111=0.4132, 112=0.4061, 113=0.3991, 114=0.3923, 115=0.3856, 116=0.3789, 117=0.3724, 118=0.3660, 119=0.3597
  120=0.3536, 121=0.3475, 122=0.3415, 123=0.3356, 124=0.3299, 125=0.3242, 126=0.3186, 127=0.3132, 128=0.3078, 129=0.3025
  130=0.2973, 131=0.2922, 132=0.2872, 133=0.2822, 134=0.2774, 135=0.2726, 136=0.2679, 137=0.2633, 138=0.2588, 139=0.2544
  140=0.2500, 141=0.2457, 142=0.2415, 143=0.2373, 144=0.2333, 145=0.2293, 146=0.2253, 147=0.2214, 148=0.2176, 149=0.2139
  150=0.2102, 151=0.2066, 152=0.2031, 153=0.1996, 154=0.1961, 155=0.1928, 156=0.1895, 157=0.1862, 158=0.1830, 159=0.1799
  160=0.1768, 161=0.1737, 162=0.1708, 163=0.1678, 164=0.1649, 165=0.1621, 166=0.1593, 167=0.1566, 168=0.1539, 169=0.1512
  170=0.1487, 171=0.1461, 172=0.1436, 173=0.1411, 174=0.1387, 175=0.1363, 176=0.1340, 177=0.1317, 178=0.1294, 179=0.1272
  180=0.1250, 181=0.1229, 182=0.1207, 183=0.1187, 184=0.1166, 185=0.1146, 186=0.1127, 187=0.1107, 188=0.1088, 189=0.1069
  190=0.1051, 191=0.1033, 192=0.1015, 193=0.0998, 194=0.0981, 195=0.0964, 196=0.0947, 197=0.0931, 198=0.0915, 199=0.0899
  200=0.0884, 201=0.0869, 202=0.0854, 203=0.0839, 204=0.0825, 205=0.0811, 206=0.0797, 207=0.0783, 208=0.0769, 209=0.0756
  210=0.0743, 211=0.0730, 212=0.0718, 213=0.0706, 214=0.0693, 215=0.0682, 216=0.0670, 217=0.0658, 218=0.0647, 219=0.0636
  220=0.0625, 221=0.0614, 222=0.0604, 223=0.0593, 224=0.0583, 225=0.0573, 226=0.0563, 227=0.0554, 228=0.0544, 229=0.0535
  230=0.0526, 231=0.0517, 232=0.0508, 233=0.0499, 234=0.0490, 235=0.0482, 236=0.0474, 237=0.0466, 238=0.0458, 239=0.0450
  240=0.0442, 241=0.0434, 242=0.0427, 243=0.0420, 244=0.0412, 245=0.0405, 246=0.0398, 247=0.0391, 248=0.0385, 249=0.0378
  250=0.0372, 251=0.0365, 252=0.0359, 253=0.0353, 254=0.0347, 255=0.0341, 256=0.0335, 257=0.0329, 258=0.0324, 259=0.0318
  260=0.0313, 261=0.0307, 262=0.0302, 263=0.0297, 264=0.0292, 265=0.0287, 266=0.0282, 267=0.0277, 268=0.0272, 269=0.0267
  270=0.0263, 271=0.0258, 272=0.0254, 273=0.0249, 274=0.0245, 275=0.0241, 276=0.0237, 277=0.0233, 278=0.0229, 279=0.0225
  ```

- **When it applies and how it ends**: to "armor-respecting damage": "Armor-respecting damage
  includes all damage from attacks and most spells dealing elemental damage. Exact armor depends on
  the damage type, but also in the player's and heroes' case, on the piece of the armor that is
  hit." Not to armour-ignoring damage (A5).
- **How it stacks**: "Each piece of armor protects only one part of a character: a character with
  4 pieces with AR 80 and headgear with AR 40 will take double damage any time they take a hit to the
  head; they will not have AR 360. However, bonuses from skills or weapons are global; those will
  affect every hit, no matter where it strikes." Skill bonuses: "Armor enhancing skills do not stack
  beyond +25 armor ... A single skill can still bypass this cap, but using further armor-enhancing
  skills will have no effect. If several skills are used which bypass this cap (for example Kinetic
  Armor and Armor of Earth at high attribute ranks), only the skill with the highest armor bonus will
  apply." The full rule is A4.
- **Limits and caps**: see A4.
- **Interactions**: "Note that some effects increase (e.g. Frenzy) or decrease damage without
  modifying armor; these are effective against all damage regardless of whether it respects armor."
  "Armor penetration directly reduces the effective armor rating of the target ... hitting a 60 AR
  target with 25% armor penetration will reduce the effective armor rating of the target to 45, thus
  increasing damage by approximately 30%." "All bonus damage from attack skills is armor-ignoring,
  so all Warrior and Ranger skills that confer +XX damage deal the specified damage regardless of
  armor rating; the base attack damage inflicted at the same time as these skills is affected by
  armor." The page lists every skill that changes armour (`Armor_rating.html`, "Skills that affect
  armor rating"); those belong to the skills, which are read.
- **Exceptions, unsure**: the multiplier equation is not in the scrape (image). "Armor ratings and
  stats vary according to a creature's profession."

#### A3. Hit location

- **Pages**: `Armor_rating.html`, `Damage_calculation.html`.
- **What it is**: an attack strikes one armour location, and only that piece's rating is used.
- **What it reads**: for melee, the attacker's height.
- **What it changes**: which piece's armour rating, and which local insignia bonus, apply.
  `Armor_rating.html`: "The chest has the highest chances (three out of every eight attacks),
  followed by the legs (two out of eight); the feet, hands, and head have the lowest chances (one in
  eight). Armor costs and bonuses reflect this, with the material costs and insignia bonuses
  typically tripled for the chest and doubled for the legs." Table: Chest 3/8 37.5%; Legs 2/8 25%;
  Feet 1/8 12.5%; Hands 1/8 12.5%; Head 1/8 12.5%.
  `Damage_calculation.html`: "as far as melee attacks are concerned, the visual height of an
  attacking monster actually has an influence on the probability: small monsters or those close to
  the ground have higher chances to hit the legs or feet, while very tall or flying monsters have
  higher chances to hit the head or chest." Table "Hit Location Percentages" (Low Attack / Normal or
  Ranged Attack / High Attack): Head 0% / 12.5% / 27.3%; Chest 18.2% / 37.5% / 40.9%; Hands 13.6% /
  12.5% / 13.6%; Legs 40.9% / 25% / 18.2%; Feet 27.3% / 12.5% / 0%.
- **When**: each attack ("Any given attack on a player will hit one of these five locations, and
  only the armor rating of this location is considered"). For spells the pages do not say which
  location is used.
- **How it stacks / limits**: the page does not say more.
- **Interactions**: local insignias apply only when their piece is hit (see B, "This bonus is not
  global"); `Stonefist_Insignia.html` notes: "Insignias that give special armor bonuses, such as the
  Stalwart Insignia, require that the blow hit the armor piece they're attached to in order to take
  effect."
- **Exceptions**: "Each player and hero can wear up to five pieces of armor" (`Damage_calculation.html`);
  for other creatures the page does not say.

#### A4. Armour calculation (core, bonus, penetration, special) and the armour cap

- **Pages**: `Armor_calculation.html`, `List_of_armor_effects_by_category.html`,
  `Effect_stacking.html`, `Cracked_Armor.html`, `Mysticism.html`, `Armor_penetration.html`.
- **What it is**: the order in which armour bonuses and penalties are combined into the effective
  armour rating.
- **What it reads**: every armour source, sorted into three categories.
  "Core armor, consisting of: Basic armor, Insignia, Mysticism, Base Shield armor, and Inscriptions
  (actual inscriptions, not inherent mods that can be reproduced with inscriptions)."
  "Bonus armor, consisting of: All other weapon mods, Inherent mods, including Unique (Green) item
  mods, Non-skill effects (Consumables, Blessings and Titles), and Almost all skills, with the
  exception of those in the Special armor category. Any penalties from Cracked Armor. The penalty from
  Anniversary Shield "Curtain" in PvP."
  "Special armor, consisting of: Bonuses: "I Am Unstoppable!", Illusionary Weaponry and Mantra of
  Signets, and Penalties: Critical hits, Barbed Arrows, Healing Signet, Shadowy Burden and the Flux
  effect Massive Damage."
  `List_of_armor_effects_by_category.html`, every row (category marked):
  Effects - Bonus: Armor of Salvation (effect), Cloak of Faith, Drake Kabob (effect), Rebel Yell,
  Shielding Branches, War Supplies (effect).
  Equipment - Core: Basic armor, Inscriptions, Insignia, Mysticism, Shield ("Only the base armor");
  Bonus: Defensive ..., Inherent mods ("Includes Unique (Green) item mods"), ... of Defense, ... of
  Shelter, ... of Warding.
  Skills - Special: "I Am Unstoppable!", Illusionary Weaponry, Mantra of Signets; Bonus: "Save
  Yourselves!", "Shields Up!", "Stand Your Ground!", "Stand Your Ground!" (PvP), "Watch Yourself!",
  "Watch Yourself!" (PvP), Armor of Earth, Armor of Frost, Armor of Mist, Avatar of Balthazar,
  Avatar of Melandru, Bladeturn Refrain (PvP), Convert Hexes (3), Conviction, Critical Agility, Defy
  Pain, Defy Pain (PvP), Disciplined Stance, Dolyak Signet, Dryder's Defenses, Dwarven Battle Stance,
  Ebon Battle Standard of Courage (3), Elemental Resistance (4), Feigned Neutrality, Fertile Season,
  Frigid Armor, Great Dwarf Armor (3), Kinetic Armor, Mighty Was Vorizun, Obsidian Flesh, Otyugh's
  Cry, Physical Resistance (4), Protective Was Kaolai, Resilient Weapon, Shadow Sanctuary, Shield of
  Deflection, Shield of Regeneration, Stone Sheath, Tranquil Was Tanasen, Vow of Piety, Ward Against
  Elements, Ward Against Harm. Footnotes: "3 Note the bug at this skill's article page." "4 Note the
  difference between the armor bonus and armor penalty of this skill."
  Penalties - Effects: Cracked Armor (Bonus, "5 Note the bugs and mechanics of this effect."),
  Massive Damage (Special). Skills: Aggressive Refrain (Bonus), Barbed Arrows (Special), Elemental
  Resistance (Bonus), Healing Signet (Special), Physical Resistance (Bonus), Shadowy Burden (Special),
  Soldier's Fury (Bonus); "6 Note that this penalty might not always function properly."
  Special cases: "The Bison Cup's armor bonus looks like a "real" inscription, but it can't be
  changed. As a result, it functions as an inherent mod, not as an inscription. It falls under the
  bonus armor category." "The promotional version of the Chimeric Prism is a focus with armor bonuses
  that have a requirement. Therefore, those bonuses function like base shield armor and fall under
  the core armor category."
- **What it changes**: the effective armour rating, by these steps, quoted:
  "Step 1: Core armor. Add everything from the Core category."
  "Step 2: Bonus armor. Calculate your net Bonus armor by adding all bonuses and subtracting all
  penalties from this category, including the penalty from Cracked Armor. If the net Bonus is 26 or
  above, add 25 armor or the highest flat bonus provided by a single effect (if higher than 25).
  This mechanic results in the bug where armor reduction effects will be ignored when a single effect
  higher than +25 exists and the net bonus is calculated to be 26 or above. If the net Bonus is 25 or
  lower, add that value. If the net Bonus is negative, it can only decrease your armor to 60, or to
  your Core armor, if that is lower than 60."
  "Step 3: Armor Penetration. Armor penetration reduces the armor by a percentage. For instance, an
  attack with 10% armor penetration on a target with an armor rating of 100 against that damage type
  will deal damage as if the target had an armor rating of 90 instead." (formula is an image). Table
  "Effect of Armor Penetration" (armour level: 0% / 5% / 10% / 25% / 50% penetration), every row:
  40: 141% / 146% / 152% / 168% / 200%; 50: 119% / 124% / 130% / 148% / 183%; 60: 100% / 105% / 111% /
  130% / 168%; 70: 84.1% / 89.3% / 94.9% / 114% / 154%; 80: 70.7% / 75.8% / 81.2% / 100% / 141%;
  90: 59.5% / 64.3% / 69.5% / 87.8% / 130%; 100: 50% / 54.5% / 59.5% / 77.1% / 119%.
  "Step 4: Special armor. Finally, add all the bonuses and subtract the penalties from the skills in
  the Special armor category. The result is your effective armor rating."
  Worked examples, quoted in short: Example 1 (paragon, max armour 80, Centurion's 10, Forgotten
  Shield 16 -> core 106; bonus 10 + 5 - 20 - 20 = -25 -> 81; Lightning Orb 25% penetration: "81 x
  0.75 = 60.75, rounded to 61"; "I Am Unstoppable!" +24 -> 85). Example 2 (mesmer, armour 30 +
  Sentry's 10 = core 40; Elemental Resistance -17 -> 23, but "Bonus armor can only lower your armor
  to 60, or to your Core armor, if that is below 60. In this case, the Core armor is 40" -> 40;
  Illusionary Weaponry +25 -> 65). Example 3 (elementalist, 60 + Blessed 10 + "Riders on the Storm"
  10 + Strength Shield requirement not met 8 = 88; bonus 43 + 5 - 20 = 28, "Because the net Bonus
  armor is over 25, check whether the highest Bonus armor bonus is higher than 25. Armor of Earth is,
  with 43" -> 131; "131 x 0.75 = 98.25, rounded to 98").
- **When it applies**: on each hit, per location.
- **How it stacks**: as the steps. `Effect_stacking.html`: "Armor rating: +25 / 60 AR. The positive
  cap is only applied to bonus armor. Core and special armor are uncapped. Negative bonus armor can
  only reduce your armor to 60, or to your core armor rating if that is below 60."
  `Mysticism.html`: "In PvE, you have +1 armor per rank of Mysticism while you are enchanted." "The
  armor bonus stacks; it does not count towards the armor cap." `Armor_penetration.html`: "The armor
  provided by "I Am Unstoppable!", Illusionary Weaponry and Mantra of Signets is not reduced by armor
  penetration: it is only applied at the end of the armor calculation. As such, it is not counted in
  the bonus armor cap of +25."
- **Limits and caps, rounding**: the +25 cap on net bonus armour; the 60 (or core) floor for
  negative bonus armour; penetration result rounded to the nearest whole number in the examples
  (60.75 -> 61, 98.25 -> 98). "Since the introduction of the Flux effect Massive Damage, Special armor
  penalties (including the Flux effect) can lower your effective armor below 0."
- **Interactions**: Cracked Armor (`Cracked_Armor.html`): "While suffering from this Condition, you
  have -20 armor (minimum 60)." "Cracked Armor takes effect before the armor cap." "It almost always
  reduces protections offered by armor-boosting equipment mods, such as of Defense or Shaman's
  Insignia." "Opponents suffering the full effect of cracked armor will take 41% more damage."
  "There are no upgrade components that influence the duration of cracked armor, as there are for
  most other conditions."
- **Exceptions, unsure**: "The actual effective armor rating after calculation may be one lower
  than expected if Armor Penetration is involved, because its exact mechanics are unknown."
  `Cracked_Armor.html`: "Bug. Cracked armor will reduce armor ratings as low as that of the target's
  Core armor, if that value is below 60." "Bug. Cracked armor has no effect if you use a skill or
  combination of skills or effects that boosts your armor by +46 or more." The page lists as bugs to
  read first: "Cracked Armor, Anniversary Shield "Curtain"", "Elemental and Physical Resistance,
  Aggressive Refrain and Soldier's Fury", ""I Am Unstoppable!", Illusionary Weaponry and Mantra of
  Signets", "Barbed Arrows, Healing Signet and Shadowy Burden".

#### A5. Armour penetration (as it meets armour)

- **Pages**: `Armor_penetration.html`, `Armor_calculation.html`.
- **What it is**: "the amount of armor that an attack or spell ignores when calculating damage."
  "There are two different types of armor penetration: base armor penetration and bonus armor
  penetration."
- **What it reads**: the attacker's sources of penetration; the target's armour.
- **What it changes**: "an Air Magic spell that grants 25% armor penetration treats a foe with an
  armor rating of 80 as if it had only 60 armor, i.e. 80 - 25%*80. This would cause approximately
  ~41% more damage". Base penetration table, every row: Strength "1% per rank", "When using attack
  skills"; Air Magic spells 25% "Each one that deals lightning damage"; Penetrating Blow, Penetrating
  Chop 20%; Penetrating Attack, Sundering Attack 10%; Cruel Was Daoshen 10% "Affects only Ritualist
  skills and only while ashes are held"; Destructive Was Glaive 20% (same note); Destructive Was
  Glaive (PvP) 10% (same note); Sundering Weapon 10%; Spear of Lightning 25%. Bonus penetration:
  "Sundering weapon upgrades have a 10-20% chance to give attacks an additional 20% AP." "Hornbows
  have an additional 10% AP on their attacks." "Judge's Insight gives an additional 20% to attacks."
  "The blessing Warrior's Might grants an additional 10% AP to attacks."
- **When**: per hit, step 3 of A4.
- **How it stacks**: "Base armor penetration is the non-stackable, fixed amount ... If there is more
  than one source, only the highest value is used." "Bonus armor penetration ... These do stack
  (adding them together) and add to the largest base armor penetration."
- **Limits**: the page does not say.
- **Interactions**: special armour is not penetrated (A4). Armour-ignoring damage "Does not benefit
  from base or bonus armor penetration" (`Armor-ignoring_damage.html`).
- **Unsure**: "Anomaly. Armor Penetration does not simply subtract the listed percentage of armor,
  sometimes it subtracts slightly more. The exact mechanics are unknown."

#### A6. Armour-respecting and armour-ignoring damage, and damage types vs. armour

- **Pages**: `Armor-respecting_damage.html`, `Armor-ignoring_damage.html`.
- **What it is**: which damage armour reduces. `Armor-respecting_damage.html`: "All damage has a
  specific type. This classification is used by many skills and armor insignia to determine when
  their effects come into play." Types listed: Elemental damage (Cold, Earth, Fire, Lightning),
  Physical damage (Blunt, Piercing, Slashing), Chaos, Dark, Holy, Shadow; "If a skill's description
  does not specify a damage type, it generally inflicts typeless damage."
- **What it reads**: the damage type and source.
- **What it changes**: armour-ignoring damage: "always the same amount regardless of the target's
  armor rating or level"; "Ignores character level"; "Does not benefit from base or bonus armor
  penetration"; "can still be affected by damage modifiers which affect all damage". Sources:
  "Typeless damage; Some typed damage from specific skills, specifically Dust Trap and several skills
  that deal physical damage. Shadow damage (but not Dark damage); Most Holy damage; However, holy
  damage from weapons does not ignore armor (e.g. from wands, staves, or any weapon enchanted to deal
  holy damage); Bonus damage from attack skills; Damage from skills that explicitly ignore armor".
- **When / stacks / limits**: the pages do not say more.
- **Interactions**: every "vs. <type> damage" insignia (B) reads this classification.
- **Unsure**: the skill list "is known or strongly suspected to be incomplete or missing data."

#### A7. Maximum armour rating by profession

- **Pages**: `Max_armor.html` (table read from raw HTML for the profession icons), the profession
  pages `Warrior_armor.html`, `Ranger_armor.html`, `Monk_armor.html`, `Necromancer_armor.html`,
  `Mesmer_armor.html`, `Elementalist_armor.html`, `Assassin_armor.html`, `Ritualist_armor.html`,
  `Paragon_armor.html`, `Dervish_armor.html`, `Prestige_armor.html`, `Collector_armor.html`.
- **What it is**: "Max armor refers to armor with the maximum armor rating available for an specific
  profession."
- **What it reads**: primary profession (armour is the primary's).
- **What it changes**: rating per piece: Warrior 80, Paragon 80; Ranger 70, Assassin 70, Dervish 70;
  Monk 60, Necromancer 60, Mesmer 60, Elementalist 60, Ritualist 60.
- **When**: worn. "PvP-only characters are automatically equipped with max armor, and can create it
  free of charge at the PvP Equipment panel."
- **Stacks / limits**: one piece per location.
- **Interactions**: prestige armour: "Prestige armor is no different from any other max armor apart
  from its appearance and cost." The profession pages say of their prestige sets "All have an armor
  rating of 80" (Warrior, Paragon), "70" (Ranger, Assassin, Dervish), "60" (Monk, Necromancer, Mesmer,
  Elementalist, Ritualist). Collector armour: "armor collectors will offer armor pieces with an armor
  rating which scale depending on the region ... it is possible to get armor with maximum armor rating
  from collectors, but this armor cannot be upgraded with an insignia".
- **Exceptions**: the pages do not say.

#### A8. Basic armour (each profession's inherent armour bonus)

- **Pages**: `Basic_armor.html` (table read from raw HTML for its spans), the ten profession armour
  pages, `Energy.html` (table read from raw HTML), `Health.html`, `Armor_bonus.html`.
- **What it is**: "Basic armor is an armor function that provides extra energy, energy recovery,
  health or armor depending on profession. Basic armor does not include stats gained from insignia,
  runes, or attributes from headgear."
- **What it reads**: profession of the armour; which piece.
- **What it changes**, every row (Armor range / Head / Chest / Arms / Legs / Feet):
  - Warrior, Inherent, 25...80; all five pieces: "Armor +20 (vs. physical damage)".
  - Ranger, Inherent, 10...70; Head n/a; Chest Energy +5; Arms n/a; Legs Energy recovery +1; Feet
    n/a; and all five pieces: "Armor +30 (vs. elemental damage)".
  - Monk, Necromancer, Mesmer, Elementalist, Inherent, 5...60; Head n/a; Chest Energy +5; Arms Energy
    +5; Legs Energy recovery +1; Feet Energy recovery +1.
  - Assassin, Inherent, 10...70; Head n/a; Chest Energy +5; Arms n/a; Legs Energy recovery +1; Feet
    Energy recovery +1.
  - Ritualist, Inherent, 5...60; Head n/a; Chest Energy +5; Arms Energy +5; Legs Energy recovery +1;
    Feet Energy recovery +1.
  - Dervish, Inherent, 10...70; Head n/a; Chest Health +25; Arms Energy +5; Legs Energy recovery +1;
    Feet Energy recovery +1.
  - Paragon, Inherent, 20...80; Head n/a; Chest Energy +5; Arms Energy +5; Legs n/a; Feet n/a.
  The profession pages state the totals: Warrior "up to a maximum of 80 armor and 20 extra armor
  against physical damage"; Ranger "70 armor, 5 extra energy, 1 extra energy recovery and 30 extra
  armor against elemental damage"; Monk, Necromancer, Mesmer, Elementalist, Ritualist "60 armor, 10
  extra energy and 2 extra energy recovery"; Assassin "70 armor, 5 extra energy and 2 extra energy
  recovery"; Paragon "80 armor and 10 extra energy"; Dervish "70 armor, 5 extra energy, 25 extra
  health and 2 extra energy recovery".
  `Energy.html`, basic armour table (additional regeneration / additional energy / total
  regeneration / total energy): Warrior +0 / 0 / +2 / 20; Ranger +1 / 5 / +3 / 25; Dervish, Assassin
  +2 / 5 / +4 / 25; Paragon +0 / 10 / +2 / 30; Elementalist, Monk, Mesmer, Necromancer, Ritualist
  +2 / 10 / +4 / 30. "All professions, regardless of level, have an innate capacity of 20 energy,
  and 2 pips of energy regeneration." "Each pip of Energy regeneration generates 1 Energy every 3
  seconds." "The term Energy recovery is shown in the description of armor pieces, while the identical
  term Energy regeneration is used in the description of weapons and skills."
- **When**: while the piece is worn.
- **How it stacks**: summed across pieces (the profession totals above). The Warrior "+20 (vs.
  physical damage)" and Ranger "+30 (vs. elemental damage)" are per piece, as armour is per location.
- **Limits**: "Basic armor bonuses are inherent to the armor and thus cannot be salvaged or replaced."
- **Interactions**: "Armor comes with the basic armor bonus and an empty insignia slot". "Headgear
  comes with the basic armor bonus and an empty slot for an Insignia. Most headgear also includes an
  inherent +1 attribute bonus." `Health.html`: "Dervish basic armor includes a 25 health bonus, making
  the maximum 635." `Armor_bonus.html`: "for some professions armor for the legs and feet provide
  energy recovery".
- **Exceptions**: "Chainmail Helm for warriors does not come with the Armor +20 (vs. physical
  damage) bonus." "Recruit's starter armor for warriors comes with an Armor +10 (vs. physical damage)
  bonus instead of Armor +20". "Istani starter armor for warriors comes with an Armor +10 (vs.
  physical damage) bonus instead of Armor +20".

#### A9. Hero armour rating

- **Pages**: `Hero_armor.html` (table rows read from raw HTML for the profession icons).
- **What it is**: "A hero's armor rating is dependent solely on their profession and level".
- **What it reads**: hero profession and level.
- **What it changes**, every row (level 1 to 20):
  - Warrior, Paragon: 23, 26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 80.
  - Ranger, Assassin, Dervish: 13, 16, 19, 22, 25, 28, 31, 34, 37, 40, 43, 46, 49, 52, 55, 58, 61,
    64, 67, 70.
  - Monk, Necromancer, Mesmer, Elementalist, Ritualist: 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33,
    36, 39, 42, 45, 48, 51, 54, 57, 60.
- **When**: always. "Players can also update most hero armor to one of two other models; this has no
  effect on the the hero's armor rating or on the applied upgrades."
- **Interactions**: "Every hero's headpiece comes with an inherent <Item's Attribute + 1>." "each
  hero armor piece can be upgraded with a rune and insignia. These can be safely salvaged from the
  hero using an Expert Salvage Kit, since, unlike player character armor, hero armor cannot be removed
  or broken." Whether heroes have the basic armour bonuses (A8) the page does not say.
- **Exceptions**: the page does not say.

#### A10. Headgear attribute bonus, and "item's attribute +1"

- **Pages**: `Attribute_bonus.html` (also `Attribute_armor.html`), `Armor_bonus.html`,
  `Hero_armor.html`, `Rune.html`, `Effect_stacking.html`.
- **What it is**: "An attribute bonus is an armor function that provides an attribute +1 bonus. This
  bonus is only available on headgear." "Additionally some headgear, labelled "item's attribute +1
  (Stacking)", has a bonus of +1 to the attribute of whichever attribute rune is applied to them, or
  no attribute bonus if the headgear has no rune or a non-attribute rune. All hero and Eye of the
  North headgear possesses this bonus."
- **What it reads**: the headgear's attribute; for "item's attribute", the rune in that headgear.
- **What it changes**: "Attribute +1" (Type Head, Inherent, All campaigns). Name variations, every
  row (PvP names in brackets where the page gives them): Warrior helms - Strength, Axe Mastery,
  Hammer Mastery, Swordsmanship, Tactics: "No name variations" in Prophecies, Factions, Nightfall,
  Core; PvP Brute's, Executioner's, Dwarven, Duelist's, Gladiator's. Ranger masks - Expertise,
  Marksmanship, Wilderness Survival, Beast Mastery: Prophecies Hunter, Hunter, Traveler, Tamer;
  Factions, Nightfall no variations; PvP Hunter's, Archer's, Traveler's, Tamer's. Monk scalp designs -
  Divine Favor, Healing Prayers, Protection Prayers, Smiting Prayers: PvP Divine, Healer, Protector,
  Smiting. Necromancer scar patterns - Soul Reaping, Blood Magic, Curses, Death Magic: PvP Devilish,
  Ragged, Wicked, Vile. Mesmer masks - Fast Casting, Inspiration Magic, Domination Magic, Illusion
  Magic: PvP Sleek, Animal, Imposing, Costume. Elementalist eyes and auras - Energy Storage, Fire
  Magic, Water Magic, Air Magic, Earth Magic: Prophecies All-Seeing Eye, Flame Eye, Glacial Eye,
  Storm Eye, Stone Eye; Factions Everlasting Aura, Flame Aura, Glacial Aura, Storm Aura, Stone Aura;
  Nightfall All-Seeing Eye, Flame's Eye, Glacier's Eye, Storm's Eye, Stone's Eye and Everlasting
  Eye, Flame Eye, Glacial Eye, Storm Eye, Stone Eye; PvP All-Seeing Eye, Flame's Eye, Glacier's Eye,
  Storm's Eye, Stone's Eye. Assassin masks - Critical Strikes, Dagger, Deadly Arts, Shadow Arts: PvP
  Keen, Bladed, Deadly, Shadowy. Ritualist headwraps - Spawning Power, Channeling Magic, Communing,
  Restoration Magic: PvP Summoner's, Channeler's, Communer's, Restorer's. Paragon crests - Leadership,
  Spear, Command, Motivation: Nightfall Chieftain's, Spearman's, Commander's, Captain's. Dervish
  hoods - Mysticism, Scythe, Wind Prayers, Earth Prayers: PvP Mystic's, Reaper's, Windwalker's,
  Dunewalker's.
- **When**: while worn. "characters can only obtain attribute headgear for their primary
  profession's attributes" (`Armor_bonus.html`).
- **How it stacks**: `Rune.html`: "Attribute-enhancing runes stack with bonuses from headpieces but
  not with each other." `Effect_stacking.html`: "Headgear attribute bonuses always stack."
- **Limits**: "The attribute bonus is inherent to the armor and thus cannot salvaged or replaced."
  Attribute cap: `Effect_stacking.html` "Attribute 20 / 0. These caps also apply to single effects
  (not just multiple sources). 21 can be reached using weapons with a chance of boosting an
  attribute."
- **Interactions**: `Armor_bonus.html`: "Some headgear common to all professions, such as the Norn
  Woad and the Dread Mask have a "Item attribute +1" bonus, which adds +1 to the respective rune
  attached to it".
- **Exceptions**: Eye of the North headgear "has no attribute-based name variations".

#### A11. Insignia slot

- **Pages**: `Insignia_slot.html`, `Basic_armor.html`, `Attribute_bonus.html`, `Collector_armor.html`.
- **What it is**: "An insignia slot gives an armor piece the ability to support an insignia. As of
  the May 24th, 2007 update, all armor crafted by an armorer has an empty insignia slot. Collector
  armor also comes with an empty insignia slot but only if it has less than the maximum armor rating
  for your profession."
- **What it reads**: how the piece was obtained.
- **What it changes**: whether an insignia (B) can be applied.
- **When / ends**: permanent property of the piece.
- **Stacks / limits**: one insignia per piece ("Applying a new insignia will overwrite the existing
  ones", `Insignia.html`).
- **Interactions**: "Armor with an empty insignia slot does not have this fact listed in its
  mouse-over description. However, armor without an insignia slot includes the line "Cannot be
  upgraded with an insignia" in its description." `Attribute_bonus.html`: "Headgear, as with other
  armor (except collector armor acquired in Prophecies or Factions), come with a slot for an
  insignia."
- **Exceptions**: for armour obtained before the update: "Maximum armor rating armor had the armor
  bonus converted into the corresponding insignia. This insignia can be over-ridden by any of your
  choice. Armor with lower than maximum armor rating had the bonus removed, and an empty insignia slot
  added. Maximum armor rating collector armor had the armor bonus removed, but were not given an
  insignia slot."

#### A12. Insignias in general

- **Pages**: `Insignia.html` (also `Insignias.html`, `Insignia.1.html`), `Upgrade_component.html`,
  `Armor_bonus.html`, `Effect_stacking.html`.
- **What it is**: "Insignias are a prefix armor upgrade component that can boost health, increase
  armor rating, reduce damage, or provide some other profession-specific benefit." "there are
  profession-specific and profession-independent insignias. The former can only be applied to armor
  pieces of that profession, while the latter can be applied to armor of any profession."
- **What it reads**: per insignia (B).
- **What it changes**: per insignia (B). Naming: "Prefix upgrades will add their own adjective
  before the name of the item you're upgrading ... adding a Radiant Insignia would change its name to
  Radiant Tyrian Armor."
- **When / ends**: while the piece is worn. "Applying a new insignia will overwrite the existing
  ones, but the original can be salvaged first."
- **How it stacks**: "Insignias only affect the armor rating of the piece to which it is applied."
  `Effect_stacking.html`: "Armor rating and damage reduction bonuses from insignia on body armor do
  not stack; they are considered local upgrades and apply only to the part of the body protected by
  the piece of armor." "Health and energy bonuses on armor stack, except for Runes of Vigor (which are
  non-stacking)." Insignia armour is Core armour (A4), so uncapped.
- **Limits**: one per piece.
- **Interactions**: "They do not drop directly from foes or chests; they must be extracted from
  armor salvage items." "Profession-specific insignias drop only in campaigns to which the profession
  is native."
- **Exceptions**: "Insignias were introduced with Guild Wars Nightfall." The pages `Warrior_Insignia.html`,
  `Monk_Insignia.html`, `Mesmer_Insignia.html`, `Ritualist_Insignia.html` (and the other
  `<Profession>_Insignia.html`) are Factions quests, not upgrades.

#### A13. Runes in general

- **Pages**: `Rune.html`, `Effect_stacking.html`, `Upgrade_component.html`.
- **What it is**: "A rune is a type of upgrade component for armor and bags." "Runes (with one
  exception) are suffix upgrade components which can be used to upgrade armor, to provide a passive
  benefit to the character wearing the armor. Some of the more powerful runes also possess a
  downside - they reduce a character's maximum health." Two varieties: profession-specific and
  profession-independent.
- **What it reads**: per rune (C).
- **What it changes**: per rune (C). Summary table, every row: "<Profession> Rune of Minor
  <Attribute>" Minor / Blue "<Attribute> +1 (Non-stacking)"; "<Profession> Rune of Major <Attribute>"
  Major / Purple "<Attribute> +2 (Non-stacking) Health -35"; "<Profession> Rune of Superior
  <Attribute>" Superior / Gold "<Attribute> +3 (Non-stacking) Health -75"; Warrior Rune of Minor
  Absorption Minor / Blue "Reduces physical damage by 1 (Non-stacking)"; Warrior Rune of Major
  Absorption Major / Purple "Reduces physical damage by 2 (Non-stacking)"; Warrior Rune of Superior
  Absorption Superior / Gold "Reduces physical damage by 3 (Non-stacking)"; Rune of Minor Vigor Minor
  / Blue "Health +30 (Non-stacking)"; Rune of Major Vigor Major / Purple "Health +41 (Non-stacking)";
  Rune of Superior Vigor Superior / Gold "Health +50 (Non-stacking)"; Rune of Attunement Minor / Blue
  "Energy +2"; Rune of Vitae Minor / Blue "Health +10"; Rune of Clarity Major / Purple "Reduces Blind
  duration on you by 20% (Non-stacking) Reduces Weakness duration on you by 20% (Non-stacking)"; Rune
  of Purity Major / Purple "Reduces Disease duration on you by 20% (Non-stacking) Reduces Poison
  duration on you by 20% (Non-stacking)"; Rune of Recovery Major / Purple "Reduces Dazed duration on
  you by 20% (Non-stacking) Reduces Deep Wound duration on you by 20% (Non-stacking)"; Rune of
  Restoration Major / Purple "Reduces Bleeding duration on you by 20% (Non-stacking) Reduces Crippled
  duration on you by 20% (Non-stacking)". Naming: "adding a Rune of Minor Vigor to Canthan Armor
  would change its name to Canthan Armor of Minor Vigor."
- **When / ends**: while the piece is worn. "Runes can overwrite each other."
- **How it stacks**: "The positive effects of such runes do not stack with the effects of runes of
  the same attribute - the larger effect takes precedence. The negative effects of equipping several
  runes of the same attribute do stack. ... two Superior Vigor runes on two different pieces of
  armor: the bonus to Health is still +50, not +100. Two Superior Communing runes would reduce the
  player's health by 150, whilst only providing +3 Communing. On the other hand, two Runes of Vitae
  would stack for a net bonus of +20." "The effect of Runes of Vitae and Attunement stacks."
  `Effect_stacking.html`: "The strongest non-stacking bonus takes precedence over the others, but all
  the penalties are applied. For example, an elementalist equipped with runes of Superior and Major
  Energy Storage will receive only +3 to their Energy Storage attribute (the maximum bonus), but will
  lose 110 of their base health". Rune effects are global (not per location), except as stated.
- **Limits, rounding**: condition runes: "All condition-reducing runes stack with other
  condition-reducing effects (such as insignia and certain skills). The reductions are each applied
  separately and each rounded separately." Worked example: "if a character has two 20% reduction
  modifiers against blindness and an 8-second long blindness is inflicted, each modifier reduces the
  duration by 2 seconds (1.6 rounded up to 2), thus reducing the total duration to 4 seconds. If the
  blind was only 7 seconds long, each modifier would reduce it by 1 second (1.4 seconds rounded down
  to 1) for a total reduction of 2 seconds (resulting in a 5-second blindness)." Table (original s /
  20% reduction s / result s), every row: 0/0/0, 1/0/1, 2/0/2, 3/1/2, 4/1/3, 5/1/4, 6/1/5, 7/1/6,
  8/2/6, 9/2/7, 10/2/8, 11/2/9, 12/2/10, 13/3/10, 14/3/11, 15/3/12, 16/3/13, 17/3/14, 18/4/14,
  19/4/15, 20/4/16, 21/4/17, 22/4/18, 23/5/18, 24/5/19, 25/5/20. `Effect_stacking.html`: "Maximum
  health 1. The minimum cap also apply to single effects".
- **Interactions**: "a character can only use runes of their primary profession, since they can
  only wear the armor of their primary profession. Runes for one profession cannot be applied on
  another profession's armor piece." "Runes are not included when a skill template is pinged, so the
  attributes are shown at their base level. However, runes are considered part of equipments and so
  are shown when a PvP equipment template is pinged." "There are some farming builds that require low
  health, like the 55 builds. Superior attribute runes are used to decrease the character's health
  to use such builds effectively."
- **Exceptions**: the bag runes (C9) are runes but not armour suffixes.

#### A14. Infusion

- **Pages**: `Infusion.html` (also `Infused.html`).
- **What it is**: "Infusing armor is the only reliable protection against Spectral Agony, the
  monster skill used by the Mursaat and their Jade constructs." Infused at an Ancient Seer with a
  Spectral Essence; "Each piece of armor can only be infused once".
- **What it reads**: the count of infused pieces worn.
- **What it changes**: the Spectral Agony effect. Table (infused pieces 0 / 1 / 2 / 3 / 4 / 5):
  Health degeneration 30 / 13 / 9 / 7 / 5 / 3; Damage per second 81 / 42 / 29 / 22 / 16 / 9; Total
  health loss 505 / 310 / 235 / 180 / 130 / 75; Slow effect 80% / 33% / 23% / 18% / 12% / 7%.
  "The game caps health degeneration at -10; any degeneration beyond -10 hinders health regeneration,
  but does not result in additional loss of health." "Total health loss caused by the direct effects
  of Spectral Agony."
- **When**: while infused pieces are worn and Spectral Agony applies.
- **How it stacks**: scales per piece (table).
- **Limits**: once per piece.
- **Interactions**: "Henchmen are infused except" in the listed situations; "Heroes are always
  infused, although their armor does not state it."; "Pets are always infused."; "Summoning stone
  allies are not infused." "Armor which has been infused will be marked as Infused in the same way
  that weapons show customization; this property does not take up a rune or insignia slot."
- **Exceptions**: footnote marker "1" on the table; the page does not give its text beyond the two
  notes quoted.

#### A15. Festival hats and costumes

- **Pages**: `Festival_hat.html`, `Costume.html`.
- **What it is**: "Festival hats are costume headpieces"; "Costumes are decorative items that are
  equipped into a character's costume slots to change their appearance. They are worn over a
  character's existing armor, and do not affect any stats."
- **What it reads**: nothing in combat.
- **What it changes**: appearance only. "They have no armor rating and cannot be upgraded with runes
  or insignia." "Costumes will never have an armor rating. They cannot be upgraded, using runes or
  insignias." "They cannot be displayed during PvP combat." "Costumes are not disguises: players keep
  their profession-based emotes and Divine Auras remain visible."
- **Exceptions**: "Festival hats obtained before that update [December 17, 2009]: Use your character's
  helm slot instead of the costume headpiece slot. Have an armor rating of 0 and can be infused and
  upgraded with runes; some of them (i.e. Demon Mask, Dragon Mask, Grasping Mask, Imperial Dragon
  Mask, Mummy Mask, and Tengu Mask) have an insignia slot." "Any costume body will override the sound
  of the armor if shown."

### B. Insignias (each with its exact text)

Every insignia page below says of its bonus either "This bonus is not global and applies only to
the armor piece equipped with the insignia" (called **local** below) or "This bonus is global"
(called **global**). All are "Stackable: No" (inventory stacking), merchant value 25 unless noted.
None of the pages gives a duration: each holds while the piece is worn and the condition holds.
"Ends": when the condition stops holding, or the piece is taken off or the insignia overwritten
(A12). Stacking for all: insignia armour is Core armour (A4), uncapped, and local; two of the same
insignia on two pieces each protect their own piece (A12).

#### B1. Survivor Insignia
- **Page**: `Survivor_Insignia.html`. Any profession. Core.
- **Text**: "Health +15 (on chest armor) Health +10 (on leg armor) Health +5 (on other armor)".
- **Changes**: maximum Health. Stats table: Head +5, Chest +15, Arms +5, Legs +10, Feet +5, Total +40.
- **Reads**: which piece. **Stacks**: health bonuses on armour stack (`Effect_stacking.html`); the
  full set totals +40. `Health.html`: "With maximum runes and insignias an additional 130 health can be
  gained, making the maximum health for all professions other than Dervish 610".
- **Unsure**: the page does not say local or global.

#### B2. Radiant Insignia
- **Page**: `Radiant_Insignia.html`. Any. Core.
- **Text**: "Energy +3 (on chest armor) Energy +2 (on leg armor) Energy +1 (on other armor)".
- **Changes**: maximum Energy. Table: Head +1, Chest +3, Arms +1, Legs +2, Feet +1, Total +8.
- **Stacks**: energy bonuses on armour stack. `Energy.html` lists "5 Radiant Insignias +8".

#### B3. Stalwart Insignia
- **Page**: `Stalwart_Insignia.html`. Any. Core.
- **Text**: "Armor +10 (vs. physical damage)". Local.
- **Reads**: damage type physical. See also Infiltrator's, Knight's, Saboteur's, Vanguard's.

#### B4. Brawler's Insignia
- **Page**: `Brawler's_Insignia.html`. Any. Core.
- **Text**: "Armor +10 (while attacking)". Local: "an armor bonus of 10 extra armor while you are
  attacking".
- **Reads**: the wearer is attacking.

#### B5. Blessed Insignia
- **Page**: `Blessed_Insignia.html`. Any. Core.
- **Text**: "Armor +10 (while affected by an Enchantment Spell)". Local.
- **Reads**: the wearer is enchanted. Worked use in `Armor_calculation.html` Example 3: "the Blessed
  Insignia trigger under Armor of Earth: 10".

#### B6. Herald's Insignia
- **Page**: `Herald's_Insignia.html`. Any. Core.
- **Text**: "Armor +10 (while holding an item)". Local: "while you are holding a bundle".
- **Notes**: "This insignia can find use for a flag runner." "Ritualist primaries or secondaries
  using item spells might also consider using this insignia." "Can be used with Protective Was Kaolai
  to get an extra +20 armor rating."

#### B7. Sentry's Insignia
- **Page**: `Sentry's_Insignia.html`. Any. Core.
- **Text**: "Armor +10 (while in a stance)". Local.
- **Reads**: the wearer is under a stance. Used in `Armor_calculation.html` Example 2.

#### B8. Knight's Insignia
- **Page**: `Knight's_Insignia.html`. Warrior. Core.
- **Text**: "Received physical damage -3". Local: "provides reduction of physical damage. This bonus
  is not global and applies only to the armor piece equipped with the insignia."
- **Changes**: damage taken, physical, on hits to that piece.

#### B9. Dreadnought Insignia
- **Page**: `Dreadnought_Insignia.html`. Warrior. Core.
- **Text**: "Armor +10 (vs. elemental damage)". Local.

#### B10. Lieutenant's Insignia
- **Page**: `Lieutenant's_Insignia.html`. Warrior. Core.
- **Text**: "Reduces Hex durations on you by 20% and damage dealt by you by 5% (Non-stacking)" and
  "Armor -20".
- **Changes**: hex duration on the wearer -20%; damage dealt -5%; armour -20 on that piece. "The
  damage reduction applies to all types of damage you deal, but the armor penalty only applies to the
  piece to which it is applied."
- **Stacks**: the hex and damage parts are "(Non-stacking)".
- **Notes**: "Since the placement of this insignia only affects which location suffers the -20 armor
  penalty, you should use it on the hands, feet, or head, each of which has only a 12.5% chance of
  being struck (resulting in roughly 5% more damage on average)." "Unlike most other insignias, this
  one is only found on rare Salvage items, not uncommon or common ones.[verification requested]"
- **Unsure**: "[verification requested]" twice on the page. Trivia: under the old system it existed
  only on a Lieutenant's Helm "with an armor level of 60"; "This is likely the reason for the Armor -20
  penalty on top of the 5% damage reduction."

#### B11. Sentinel's Insignia
- **Page**: `Sentinel's_Insignia.html`. Warrior. Core.
- **Text**: "Armor +20 (Requires 13 Strength, vs. elemental damage)". Local.
- **Reads**: Strength rank 13 or more ("it requires the wearer to have an attribute rank of 13 or
  more in the Strength attribute"); damage type elemental.

#### B12. Stonefist Insignia
- **Page**: `Stonefist_Insignia.html`. Warrior. Core.
- **Text**: "Increases knockdown time of foes by 1 second. (Maximum: 3 seconds) (Non-stacking)".
  `Insignia.html` writes it "Increases knockdown time on foes by 1 second. (Maximum: 3 seconds)".
- **Changes**: duration of knock-downs the wearer causes, +1 second, to a maximum of 3 seconds.
  "This bonus is global."
- **Stacks**: "(Non-stacking)".
- **Anomaly**: "This insignia increases the length of the self-inflicted knockdown caused by
  Grapple. (It will not increase knockdowns caused by either Drunken Blow or Desperation Blow.)
  Although this behavior is intended, the description states that only foe-knockdowns are affected."

#### B13. Frostbound Insignia
- **Page**: `Frostbound_Insignia.html`. Ranger. Core.
- **Text**: "Armor +15 (vs. Cold damage)". Local.

#### B14. Pyrebound Insignia
- **Page**: `Pyrebound_Insignia.html`. Ranger. Core.
- **Text**: "Armor +15 (vs. Fire damage)". Local.

#### B15. Stormbound Insignia
- **Page**: `Stormbound_Insignia.html`. Ranger. Core.
- **Text**: "Armor +15 (vs. Lightning damage)". Local.

#### B16. Earthbound Insignia
- **Page**: `Earthbound_Insignia.html`. Ranger. Core (footnote 1).
- **Text**: "Armor +15 (vs. Earth damage)". Local.
- **Notes**: "1 Priests of Balthazar will not have this insignia available for unlocking on accounts
  without Nightfall, but it can appear on runed armor salvage item drops in other campaigns." (The
  same footnote is on Beastmaster's, Anchorite's, Undertaker's, Artificer's, Prodigy's, Prismatic.)

#### B17. Scout's Insignia
- **Page**: `Scout's_Insignia.html`. Ranger. Core.
- **Text**: "Armor +10 (while using a Preparation)". Local.
- **Unsure**: "The description is ambiguous: you receive the armor bonus while under the effects of
  a preparation, not while activating one."

#### B18. Beastmaster's Insignia
- **Page**: `Beastmaster's_Insignia.html`. Ranger. Core.
- **Text**: "Armor +10 (while your pet is alive)". Local.

#### B19. Wanderer's Insignia
- **Page**: `Wanderer's_Insignia.html`. Monk. Core.
- **Text**: "Armor +10 (vs. elemental damage)". Local.

#### B20. Disciple's Insignia
- **Page**: `Disciple's_Insignia.html`. Monk. Core.
- **Text**: "Armor +15 (while affected by a Condition)". Local.

#### B21. Anchorite's Insignia
- **Page**: `Anchorite's_Insignia.html`. Monk. Core.
- **Text**: "Armor +5 (while recharging 1 or more skills) Armor +5 (while recharging 3 or more
  skills) Armor +5 (while recharging 5 or more skills)". Local: "up to 15 extra armor rating while
  skills are recharging".
- **Reads**: the count of the wearer's skills recharging. See also Prodigy's.

#### B22. Blighter's Insignia
- **Page**: `Blighter's_Insignia.html`. Necromancer. Core.
- **Text**: "Armor +20 (while affected by a Hex Spell)". Local: "while you are affected by a hex".

#### B23. Bloodstained Insignia
- **Page**: `Bloodstained_Insignia.html`. Necromancer. Core.
- **Text**: "Reduces casting time of spells that exploit corpses by 25% (Non-stacking)". "This bonus
  is global."
- **Changes**: activation time of corpse-exploiting spells, -25%.
- **Anomalies**: "Despite being a common tier insignia, it can only be found on rare armor pieces."
  "Aura of the Lich is not affected by this insignia."

#### B24. Bonelace Insignia
- **Page**: `Bonelace_Insignia.html`. Necromancer. Core.
- **Text**: "Armor +15 (vs. Piercing damage)". Local.

#### B25. Minion Master's Insignia
- **Page**: `Minion_Master's_Insignia.html`. Necromancer. Core.
- **Text**: "Armor +5 (while you control 1 or more minions) Armor +5 (while you control 3 or more
  minions) Armor +5 (while you control 5 or more minions)". Local: "5 extra armor rating while
  controlling 1 or more minions, 10 ... 3 or more minions, or 15 ... 5 or more minions".

#### B26. Tormentor's Insignia
- **Page**: `Tormentor's_Insignia.html`. Necromancer. Core.
- **Text**: "Armor +10" and "Holy damage you receive increased by 6 (on chest armor) Holy damage you
  receive increased by 4 (on leg armor) Holy damage you receive increased by 2 (on other armor)".
- **Changes**: armour +10 on the piece (local); holy damage taken +6 / +4 / +2 by piece. Per-piece
  table: Head Armor +10, holy +2; Chest +10, +6; Arms +10, +2; Legs +10, +4; Feet +10, +2.
- **Stacks**: "The armor bonus is not global and applies only to the armor piece equipped with the
  insignia. The holy damage vulnerability is global and stacking."

#### B27. Undertaker's Insignia
- **Page**: `Undertaker's_Insignia.html`. Necromancer. Core.
- **Text**: "Armor +5 (while Health is below 80%) Armor +5 (while Health is below 60%) Armor +5
  (while Health is below 40%) Armor +5 (while Health is below 20%)". Local: "up to 20 extra armor".

#### B28. Virtuoso's Insignia
- **Page**: `Virtuoso's_Insignia.html`. Mesmer. Core.
- **Text**: "Armor +15 (while activating skills)". Local. See also Mystic's.

#### B29. Artificer's Insignia
- **Page**: `Artificer's_Insignia.html`. Mesmer. Core.
- **Text**: "Armor +3 (for each equipped Signet)". Local: "for each signet you have equipped on
  your skill bar".
- **Notes**: "Use together with Mantra of Signets for a further +3 armor for each equipped signet."
- **Limits**: the page gives no maximum.

#### B30. Prodigy's Insignia
- **Page**: `Prodigy's_Insignia.html`. Mesmer. Core.
- **Text**: "Armor +5 (while recharging 1 or more skills) Armor +5 (while recharging 3 or more
  skills) Armor +5 (while recharging 5 or more skills)". Local.
- **Exception**: "A disabled Resurrection Signet does not count as a recharging skill for this
  insignia."

#### B31. Aeromancer Insignia
- **Page**: `Aeromancer_Insignia.html`. Elementalist. Core.
- **Text**: "Armor +10 (vs. elemental damage) Armor +10 (vs. Lightning damage)". Local.

#### B32. Geomancer Insignia
- **Page**: `Geomancer_Insignia.html`. Elementalist. Core.
- **Text**: "Armor +10 (vs. elemental damage) Armor +10 (vs. Earth damage)". Local.
- **Notes**: "This insignia works well with the spell Stone Striker."

#### B33. Hydromancer Insignia
- **Page**: `Hydromancer_Insignia.html`. Elementalist. Core.
- **Text**: "Armor +10 (vs. elemental damage) Armor +10 (vs. Cold damage)". Local.

#### B34. Pyromancer Insignia
- **Page**: `Pyromancer_Insignia.html`. Elementalist. Core.
- **Text**: "Armor +10 (vs. elemental damage) Armor +10 (vs. Fire damage)". Local.

#### B35. Prismatic Insignia
- **Page**: `Prismatic_Insignia.html`. Elementalist. Core.
- **Text**: "Armor +5 (requires 9 Air Magic) Armor +5 (requires 9 Earth Magic) Armor +5 (requires 9
  Fire Magic) Armor +5 (requires 9 Water Magic)". Local: "5 extra armor for each attribute rank
  requirement you meet. It is possible to have the required 9 ranks in all four attributes at once,
  giving a total of 20 extra armor."
- **Interactions**: "Combines well with Master of Magic"; "You can also raise your elemental
  attributes with Glyph of Elemental Power, Elemental Attunement, Glyph of Energy, Elemental Lord
  and/or Heroic Refrain and get the armor bonuses if the attribute is more than 9." (The page writes
  "more than 9" against "requires 9" in the text.)

#### B36. Infiltrator's Insignia
- **Page**: `Infiltrator's_Insignia.html`. Assassin. Campaigns Factions, Eye of the North, PvP.
- **Text**: "Armor +10 (vs. physical damage) Armor +10 (vs. Piercing damage)". Local.
- **Notes**: "This insignia only drops in Factions and Eye of the North." "1 Priests of Balthazar
  will have this insignia available for unlocking on accounts without Factions even though such an
  account cannot create Assassin PvP characters." (Same notes on Nightstalker's, Saboteur's,
  Vanguard's; Ritualist ones say Ritualist.)

#### B37. Nightstalker's Insignia
- **Page**: `Nightstalker's_Insignia.html`. Assassin.
- **Text**: "Armor +15 (while attacking)". Local.

#### B38. Saboteur's Insignia
- **Page**: `Saboteur's_Insignia.html`. Assassin.
- **Text**: "Armor +10 (vs. physical damage) Armor +10 (vs. Slashing damage)". Local.

#### B39. Vanguard's Insignia
- **Page**: `Vanguard's_Insignia.html`. Assassin.
- **Text**: "Armor +10 (vs. physical damage) Armor +10 (vs. Blunt damage)". Local.

#### B40. Ghost Forge Insignia
- **Page**: `Ghost_Forge_Insignia.html`. Ritualist. Factions, Eye of the North, PvP.
- **Text**: "Armor +15 (while affected by a Weapon Spell)". Local.
- **Notes**: "Synergy with Resilient Weapon to get +39 armor rating."
- **Anomaly**: "Ghost Forge insignias were bugged in the June 15, 2007 update. The description was
  changed to "Armor +15 (while affected by a Chant)." While newer insignias have the correct
  description, existing bugged insignias were never retroactively fixed. Such bugged old insignias
  will be also refused by Rune Traders."

#### B41. Mystic's Insignia
- **Page**: `Mystic's_Insignia.html`. Ritualist.
- **Text**: "Armor +15 (while activating skills)". Local.

#### B42. Shaman's Insignia
- **Page**: `Shaman's_Insignia.html`. Ritualist.
- **Text**: "Armor +5 (while you control 1 or more Spirits) Armor +5 (while you control 2 or more
  Spirits) Armor +5 (while you control 3 or more Spirits)". Local: "5 extra armor rating for each
  spirit you control (maximum 15 extra armor rating)".
- **Notes**: "Synergy with Signet of Spirits to get the maximum (+15) armor." "Unlike most effects
  that require a spirit, it does not need to be within earshot. A controlled spirit anywhere on the
  map will grant the bonus."

#### B43. Centurion's Insignia
- **Page**: `Centurion's_Insignia.html`. Paragon. Nightfall, Eye of the North, PvP.
- **Text**: "Armor +10 (while affected by a Shout, Echo, or Chant)". Local.
- **Notes**: "This insignia only drops in Nightfall and Eye of the North." Used in
  `Armor_calculation.html` Example 1 ("the Centurion's Insignia trigger under Soldier's Fury: 10").

#### B44. Forsaken Insignia
- **Page**: `Forsaken_Insignia.html`. Dervish. Nightfall, Eye of the North, PvP.
- **Text**: "Armor +10 (while not affected by an Enchantment Spell)". Local.

#### B45. Windwalker Insignia
- **Page**: `Windwalker_Insignia.html`. Dervish. Nightfall, Eye of the North, PvP.
- **Text**: "Armor +5 (while affected by 1 or more Enchantment Spell) [sic] Armor +5 (while affected
  by 2 or more Enchantment Spells) Armor +5 (while affected by 3 or more Enchantment Spells) Armor +5
  (while affected by 4 or more Enchantment Spells)". Local: "5 extra armor rating for each
  enchantment spell on you (maximum 20 extra armor rating)".
- **Bug**: "Like Shadow Form, the +5 armor is active for the expected duration of each enchantment,
  not its actual duration. Refreshing an enchantment before it ends increases the armor bonus by an
  additional +5."

### C. Runes (each with its exact text)

All armour runes: suffix upgrade, global (not per location; `Rune_of_Absorption.html` says it
"is applied to every source of damage, regardless of which piece of armor it hits"), while the piece
is worn; overwritten by another rune (A13).

#### C1. Attribute runes (profession-specific, three tiers)

- **Pages**: one per attribute, each read: `Rune_of_Strength.html`, `Rune_of_Axe_Mastery.html`,
  `Rune_of_Hammer_Mastery.html`, `Rune_of_Swordsmanship.html`, `Rune_of_Tactics.html`,
  `Rune_of_Beast_Mastery.html`, `Rune_of_Expertise.html`, `Rune_of_Marksmanship.html`,
  `Rune_of_Wilderness_Survival.html`, `Rune_of_Divine_Favor.html`, `Rune_of_Healing_Prayers.html`,
  `Rune_of_Protection_Prayers.html`, `Rune_of_Smiting_Prayers.html`, `Rune_of_Blood_Magic.html`,
  `Rune_of_Curses.html`, `Rune_of_Death_Magic.html`, `Rune_of_Soul_Reaping.html`,
  `Rune_of_Domination_Magic.html`, `Rune_of_Fast_Casting.html`, `Rune_of_Illusion_Magic.html`,
  `Rune_of_Inspiration_Magic.html`, `Rune_of_Air_Magic.html`, `Rune_of_Earth_Magic.html`,
  `Rune_of_Energy_Storage.html`, `Rune_of_Fire_Magic.html`, `Rune_of_Water_Magic.html`,
  `Rune_of_Critical_Strikes.html`, `Rune_of_Dagger_Mastery.html`, `Rune_of_Deadly_Arts.html`,
  `Rune_of_Shadow_Arts.html`, `Rune_of_Channeling_Magic.html`, `Rune_of_Communing.html`,
  `Rune_of_Restoration_Magic.html`, `Rune_of_Spawning_Power.html`, `Rune_of_Command.html`,
  `Rune_of_Leadership.html`, `Rune_of_Motivation.html`, `Rune_of_Spear_Mastery.html`,
  `Rune_of_Earth_Prayers.html`, `Rune_of_Mysticism.html`, `Rune_of_Scythe_Mastery.html`,
  `Rune_of_Wind_Prayers.html`; the `Rune_of_Minor_*`, `Rune_of_Superior_*` and
  `*_Rune_of_<tier>_*` pages are copies of these.
- **What it is**: "Runes of <Attribute> are runes that provide an attribute bonus to <Attribute>.
  These runes are only usable by primary <profession>s."
- **What it changes**, every page uses the same three lines (quoted for Strength): "A Warrior Rune of
  Minor Strength provides a bonus of +1 Strength. A Warrior Rune of Major Strength provides a bonus of
  +2 Strength and a penalty of -35 health. A Warrior Rune of Superior Strength provides a bonus of +3
  Strength and a penalty of -75 health." Rarity Common / Uncommon / Rare; value 25 / 50 / 100.
  Every family, by profession (each with Minor +1, Major +2 and -35 health, Superior +3 and -75
  health):
  - Warrior: Strength, Axe Mastery, Hammer Mastery, Swordsmanship, Tactics.
  - Ranger: Beast Mastery, Expertise, Marksmanship, Wilderness Survival.
  - Monk: Divine Favor, Healing Prayers, Protection Prayers, Smiting Prayers.
  - Necromancer: Blood Magic, Curses, Death Magic, Soul Reaping.
  - Mesmer: Domination Magic, Fast Casting, Illusion Magic, Inspiration Magic.
  - Elementalist: Air Magic, Earth Magic, Energy Storage, Fire Magic, Water Magic.
  - Assassin (Campaigns Factions, PvP): Critical Strikes, Dagger Mastery, Deadly Arts, Shadow Arts.
  - Ritualist (Factions, PvP): Channeling Magic, Communing, Restoration Magic, Spawning Power.
  - Paragon: Command, Leadership, Motivation (Nightfall, PvP), Spear Mastery (campaign not given on
    the page).
  - Dervish (Nightfall, PvP): Earth Prayers, Mysticism, Scythe Mastery, Wind Prayers.
- **Reads**: the wearer's primary profession (armour of that profession only).
- **How it stacks**: "The <Attribute> bonus is non-stacking, but the health penalty stacks." (every
  page). Stacks with headgear (A10).
- **Limits**: attribute cap 20 (A10); maximum health minimum 1 (A13).
- **Exceptions**: `Rune_of_Earth_Magic.html` and `Rune_of_Water_Magic.html`: "Useless in
  pre-Searing, as there are no Earth Magic [Water Magic] skills that the user can obtain."

#### C2. Warrior Runes of Absorption
- **Pages**: `Rune_of_Absorption.html` (and its six copies).
- **Text**: "A Warrior Rune of Minor Absorption reduces physical damage by 1. A Warrior Rune of Major
  Absorption reduces physical damage by 2. A Warrior Rune of Superior Absorption reduces physical
  damage by 3." Value 25 / 50 / 100. "only usable by primary warriors."
- **Changes**: physical damage taken -1 / -2 / -3.
- **Stacks**: "The damage reduction is non-stacking and is applied to every source of damage,
  regardless of which piece of armor it hits."
- **Exception**: "The Major and Superior versions of this Rune do not give a health penalty, unlike
  most other runes." `Rune.html`: Warriors "get an additional type of rune, a Rune of Absorption,
  that does not enhance an attribute; it instead provides damage reduction."

#### C3. Runes of Vigor
- **Pages**: `Rune_of_Vigor.html` (and three copies).
- **Text**: "A Rune of Minor Vigor provides a bonus of +30 health. A Rune of Major Vigor provides a
  bonus of +41 health. A Rune of Superior Vigor provides a bonus of +50 health." Any profession. Value
  25 / 50 / 100.
- **Stacks**: "The health bonus does not stack; only the highest Rune of Vigor will take effect."
- **Notes**: "The quest reward for a Missing Shipment includes a Rune of Minor Vigor, however, it
  cannot be sold directly to the rune trader."

#### C4. Rune of Vitae
- **Page**: `Rune_of_Vitae.html`. Any. Common (blue). Value 25.
- **Text**: "+10 Health". "It stacks with itself and all other health boosting runes (unlike Runes of
  Vigor, which do not), and is thus commonly used on all pieces of armor not containing other runes."

#### C5. Rune of Attunement
- **Page**: `Rune_of_Attunement.html`. Any. Common (blue). Value 25.
- **Text**: "+2 Energy". "(Stacking): The energy bonus from two or more Runes of Attunement will
  stack." `Energy.html` lists "4 Runes of Attunement +8" and "5 Runes of Attunement +10" in its
  maximum-energy tables, with "reaching 20 Energy Storage without a Superior rune allows the equipment
  of another Rune of Attunement".

#### C6. Rune of Clarity
- **Page**: `Rune_of_Clarity.html`. Any. Uncommon (purple). Value 50. Core (footnote: "Priests of
  Balthazar will not have this rune available for unlocking on accounts without Nightfall.")
- **Text**: "-20% duration of Blind and Weakness". "(Non-stacking): The duration reduction from two
  or more Runes of Clarity will not stack." Rounding: A13.

#### C7. Rune of Purity
- **Page**: `Rune_of_Purity.html`. Any. Uncommon. Value 50.
- **Text**: "-20% duration of Disease and Poison". "(Non-stacking): The duration reduction from two
  or more Runes of Purity will not stack."

#### C8. Rune of Recovery
- **Page**: `Rune_of_Recovery.html`. Any. Uncommon. Value 50.
- **Text**: "-20% duration of Dazed and Deep Wound". "(Non-stacking): The duration reduction from
  two or more Runes of Recovery will not stack."

#### C8b. Rune of Restoration
- **Page**: `Rune_of_Restoration.html`. Any. Uncommon. Value 50.
- **Text**: "-20% duration of Bleeding and Crippled". "(Non-stacking): The duration reduction from
  two or more Runes of Restoration will not stack."
- For C6-C8b: "All condition-reducing runes stack with other condition-reducing effects (such as
  insignia and certain skills). The reductions are each applied separately and each rounded
  separately." (`Rune.html`, A13). `Effect_stacking.html`: "Runes and inscriptions that provide
  condition reduction stack with each other. Runes that provide the same condition reduction do not
  stack." Cracked Armor has no reducing upgrade (A4).

#### C9. Bag runes: Rune of Holding, Superior Rune of Holding, Rune of Belt Holding
- **Pages**: `Rune_of_Holding.html`, `Superior_Rune_of_Holding.html`, `Rune_of_Belt_Holding.html`,
  `Rune.html`.
- **Text**: "Double-click to increase the size of a bag from 5 to 10 slots." / "Double-click to
  increase the size of a bag to 15 slots." / "Double-click to increase the size of a belt pouch from
  5 to 10 slots."
- **Changes**: container capacity, not the body. "Unlike regular upgrade components, a Rune of
  Holding can't be salvaged again from the item it was used on."
- **Unsure / contradiction**: `Rune.html`: "Runes of Holding will only work on bags, not Charr Bags,
  nor Zehtuka's Pack"; `Superior_Rune_of_Holding.html`: "can be applied to bags, including Charr Bags
  and Zehtuka's Packs, to increase the storage capacity to 15 slots"; `Rune_of_Holding.html`: "Some
  bags already have 10 slots when acquired, such as Zehtuka's Packs or Charr Bags. Trying to use the
  rune on them will display a message "This bag was already improved"".

---

## Part 2 - in the model's terms

Terms are from `config/flavors/Vanilla/World/skills/terms.json`, named `field.term`. Where a term
is missing, `no term` with the wiki's phrase. Common to every rune and insignia: `lasting_kind`
none fits exactly - closest `lasting_kind.passive_effect` ("a continuous, often invisible effect or
buff on the bearer, not cast"); the end on taking the piece off is `no term` ("applied when worn and
removed when taken off"; closest `ends.removed`, "by hand"). Per-location application of local
insignias is `no term` ("This bonus is not global and applies only to the armor piece equipped with
the insignia").

| Entry | Route | Terms |
|---|---|---|
| A1 Armour pieces | flat - each piece's own rating and bonuses, worn | `change.armor`; `no term` "five pieces", "Armor pieces cannot be swapped in a PvP match" |
| A2 Armour rating, multiplier | none of the three - the rule by which armour turns into damage, not an item | `change.damage_taken`; `applies_to.damage`; `no term` "every gain of 40 points of armor rating cuts 50%", "creature AR = 3 * Level + Armor bonus" |
| A3 Hit location | none of the three - a rule of the attack, not an item | `no term` "the attack strikes a specific location"; "Low Attack / High Attack" |
| A4 Armour calculation, cap | none of the three - the order of combination of all armour sources | `change.armor`; `no term` "Core armor", "Bonus armor", "Special armor", "+25 cap", "only decrease your armor to 60, or to your Core armor" |
| A5 Armour penetration | none of the three - an attack's property, read against armour | `do.armor_penetration`; `change.armor_penetration`; `no term` "base armor penetration" (highest only), "bonus armor penetration" (adds) |
| A6 Respecting / ignoring damage | none of the three - a property of damage | `do.ignore_armor`; `rule.damage_rule` ("ignores armor"); `applies_to.damage` |
| A7 Maximum armour | flat - the piece's own rating | `change.armor`; `if.profession` |
| A8 Basic armour | flat - inherent numbers of the piece | `change.armor` + `applies_to.damage` (vs. physical / elemental); `change.maximum_energy`; `change.energy_regeneration`; `change.maximum_health`; `if.profession` |
| A9 Hero armour | flat - rating set by the hero's level and profession | `change.armor`; `if.level_or_rank`; `if.profession` |
| A10 Headgear attribute +1 | flat - inherent number of the headgear | `change.attribute_ranks`; `applies_to.attributes`; `no term` "item's attribute +1" (follows the rune in the piece) |
| A11 Insignia slot | none of the three - an item property that allows an upgrade, no body effect | `no term` "insignia slot" |
| A12 Insignias in general | lasting - each insignia, source the item | as B |
| A13 Runes in general | lasting - each rune, source the item | as C; `no term` "Non-stacking" (strongest of the same kind applies, penalties all apply) |
| A14 Infusion | flat - a fixed property of each worn piece, counted | `change.damage_taken`, `change.health_degeneration`, `change.movement_speed` against one named effect (`applies_to.named_skill` Spectral Agony); `no term` "Infused armor pieces" count |
| A15 Festival hats, costumes | none of the three - no stats | `change.appearance` |
| B1 Survivor | lasting | `change.maximum_health`; `no term` "(on chest armor) / (on leg armor) / (on other armor)" |
| B2 Radiant | lasting | `change.maximum_energy`; `no term` "(on chest armor) ..." |
| B3 Stalwart | lasting | `change.armor`; `applies_to.damage` (physical) |
| B4 Brawler's | lasting | `change.armor`; `if.is_attacking` |
| B5 Blessed | lasting | `change.armor`; `if.is_enchanted` |
| B6 Herald's | lasting | `change.armor`; `if.holding_item` |
| B7 Sentry's | lasting | `change.armor`; `if.under_other_effect` (stance) |
| B8 Knight's | lasting | `change.damage_taken`; `applies_to.damage` (physical) |
| B9 Dreadnought | lasting | `change.armor`; `applies_to.damage` (elemental) |
| B10 Lieutenant's | lasting | `change.duration_of_effects_on_bearer` + `applies_to.hexes`; `change.damage_dealt`; `change.armor` (-20) |
| B11 Sentinel's | lasting | `change.armor`; `applies_to.damage` (elemental); `if.attribute_rank` (Strength 13) |
| B12 Stonefist | lasting | `change.duration_of_effects_applied` (knock-down); `no term` "(Maximum: 3 seconds)" |
| B13 Frostbound | lasting | `change.armor`; `applies_to.damage` (Cold) |
| B14 Pyrebound | lasting | `change.armor`; `applies_to.damage` (Fire) |
| B15 Stormbound | lasting | `change.armor`; `applies_to.damage` (Lightning) |
| B16 Earthbound | lasting | `change.armor`; `applies_to.damage` (Earth) |
| B17 Scout's | lasting | `change.armor`; `if.under_other_effect` (preparation) |
| B18 Beastmaster's | lasting | `change.armor`; `if.animal_companion` (alive) |
| B19 Wanderer's | lasting | `change.armor`; `applies_to.damage` (elemental) |
| B20 Disciple's | lasting | `change.armor`; `if.has_condition` |
| B21 Anchorite's | lasting | `change.armor`; `no term` "while recharging 1 / 3 / 5 or more skills" |
| B22 Blighter's | lasting | `change.armor`; `if.is_hexed` |
| B23 Bloodstained | lasting | `change.activation_time`; `applies_to.spells` (that exploit corpses) |
| B24 Bonelace | lasting | `change.armor`; `applies_to.damage` (Piercing) |
| B25 Minion Master's | lasting | `change.armor`; `if.has_master` ("you control a minion"); `no term` "1 / 3 / 5 or more minions" (count) |
| B26 Tormentor's | lasting | `change.armor`; `change.damage_taken` + `applies_to.damage` (Holy); `no term` "(on chest armor) ..." |
| B27 Undertaker's | lasting | `change.armor`; `if.health_threshold` (below 80 / 60 / 40 / 20%) |
| B28 Virtuoso's | lasting | `change.armor`; `if.is_using_skill` |
| B29 Artificer's | lasting | `change.armor`; `if.skill_bar` (signets); `no term` "for each equipped Signet" |
| B30 Prodigy's | lasting | `change.armor`; `no term` "while recharging 1 / 3 / 5 or more skills" |
| B31 Aeromancer | lasting | `change.armor`; `applies_to.damage` (elemental; Lightning) |
| B32 Geomancer | lasting | `change.armor`; `applies_to.damage` (elemental; Earth) |
| B33 Hydromancer | lasting | `change.armor`; `applies_to.damage` (elemental; Cold) |
| B34 Pyromancer | lasting | `change.armor`; `applies_to.damage` (elemental; Fire) |
| B35 Prismatic | lasting | `change.armor`; `if.attribute_rank` (9 in each of four) |
| B36 Infiltrator's | lasting | `change.armor`; `applies_to.damage` (physical; Piercing) |
| B37 Nightstalker's | lasting | `change.armor`; `if.is_attacking` |
| B38 Saboteur's | lasting | `change.armor`; `applies_to.damage` (physical; Slashing) |
| B39 Vanguard's | lasting | `change.armor`; `applies_to.damage` (physical; Blunt) |
| B40 Ghost Forge | lasting | `change.armor`; `if.under_other_effect` (weapon spell) |
| B41 Mystic's | lasting | `change.armor`; `if.is_using_skill` |
| B42 Shaman's | lasting | `change.armor`; `if.has_master`; `no term` "while you control 1 / 2 / 3 or more Spirits" (count, anywhere on the map) |
| B43 Centurion's | lasting | `change.armor`; `if.under_other_effect` (shout, echo or chant) |
| B44 Forsaken | lasting | `change.armor`; `if.is_enchanted` (not) |
| B45 Windwalker | lasting | `change.armor`; `if.is_enchanted` (count of enchantments) |
| C1 Attribute runes | lasting | `change.attribute_ranks`; `applies_to.attributes`; `change.maximum_health` (-35 / -75); `if.profession` (primary) |
| C2 Absorption | lasting | `change.damage_taken`; `applies_to.damage` (physical) |
| C3 Vigor | lasting | `change.maximum_health` |
| C4 Vitae | lasting | `change.maximum_health` |
| C5 Attunement | lasting | `change.maximum_energy` |
| C6 Clarity | lasting | `change.duration_of_effects_on_bearer`; `applies_to.conditions` (Blind, Weakness) |
| C7 Purity | lasting | `change.duration_of_effects_on_bearer`; `applies_to.conditions` (Disease, Poison) |
| C8 Recovery | lasting | `change.duration_of_effects_on_bearer`; `applies_to.conditions` (Dazed, Deep Wound) |
| C8b Restoration | lasting | `change.duration_of_effects_on_bearer`; `applies_to.conditions` (Bleeding, Crippled) |
| C9 Bag runes | none of the three - changes a container's capacity, not a body | `do.inventory_item` (closest); `no term` "increase the size of a bag" |

Count of entries by route, row by row: flat 6 (A1, A7, A8, A9, A10, A14); lasting 57 (A12, A13,
B1-B45, C1-C8b); clause 0; none of the three 8 (A2, A3, A4, A5, A6, A11, A15, C9).

No entry in this group is a clause: no rune or insignia page describes a chance-on-hit or an
on-event effect. The nearest are Stonefist (changes the length of knock-downs the wearer causes, a
standing change read when a knock-down is applied) and the Windwalker bug (armour counted per
enchantment's expected duration).

---

## Cross-cutting rules met

- **Local against global**: insignia armour and damage reduction are local to the piece and its hit
  location; rune effects, Stonefist, Bloodstained and the Tormentor's holy penalty are global; skill
  and weapon armour bonuses are global (`Armor_rating.html`, `Effect_stacking.html`, B pages).
- **Non-stacking upgrades**: "The strongest non-stacking bonus takes precedence over the others, but
  all the penalties are applied" (`Effect_stacking.html`). Same-attribute runes, Vigor, Absorption,
  the same condition rune, Lieutenant's, Stonefist, Bloodstained are non-stacking. Vitae,
  Attunement, Survivor, Radiant, headgear attribute bonuses stack. Different condition-reducing
  sources stack, each applied and rounded separately.
- **Order of armour calculation**: core (basic armour, insignia, Mysticism, base shield armour,
  inscriptions) -> net bonus armour with the +25 cap or the single highest effect, and the 60 / core
  floor -> armour penetration (percentage, rounded) -> special armour ("I Am Unstoppable!",
  Illusionary Weaponry, Mantra of Signets; critical hits, Barbed Arrows, Healing Signet, Shadowy
  Burden, Massive Damage) (`Armor_calculation.html`).
- **Penetration**: highest base value only; bonus values add to it; not applied to special armour
  nor to armour-ignoring damage (`Armor_penetration.html`, `Armor-ignoring_damage.html`).
- **Damage modifier order**: `Order_of_damage_modifiers.html` ("Note: The information on this page
  has several errors."): life steal / health loss; base weapon damage; linear elemental damage buffs
  (Flurry, Dual Shot (assumed), Triple Shot (assumed)); "Armor, armor penetration, character levels
  and other modifiers"; attack skill damage and linear non-elemental damage buffs; then the groups
  (Primal Rage, Frenzy, Frenzied Defense, Xinrae's Weapon, Defy Pain, Shield Inscriptions, Dark
  Escape, Reverse Hex, Shelter, Protective Bond), (Life Barrier, Life Bond, Protective Spirit,
  Lightbringer, "They're on Fire!"), (Mantra of Flame, Mantra of Frost (assumed), Mantra of Lightning
  (assumed), Mantra of Earth (assumed), Mark of Protection, Union), (Stoneflesh Aura, Shield of
  Absorption, Shielding Hands), (Reversal of Fortune, Life Sheath). Where the flat reductions of
  Knight's, Absorption and Tormentor's sit in this order the pages do not say.
- **Caps** (`Effect_stacking.html`): armour +25 bonus / 60 floor; attribute 20 (21 with weapons),
  0; maximum health minimum 1; health or energy regeneration +10 / -10; condition duration 0 s.
- **Requirements by profession**: profession insignias and runes only on that profession's armour;
  a character wears only its primary's armour (`Rune.html`, `Insignia.html`).
- **Weapon set swap**: not met on any page of this group (armour cannot be swapped in a PvP match,
  `Armor.html`).

## Pages met and not read

`Armor_art.html`, `Armor_art_comparison.html`, `Armor_crafter.html` / `Armorer.html`,
`Perfect.html` (the "Perfect/maxed armor" link), `Elite_armor.html`, the per-set armour pages (e.g.
`Warrior_Elite_Platemail_armor.html`, `Knight's_Armor.html`, `Radiant_armor.html`,
`Survivor_armor.html`, `Tormentor's_armor.html`, `Virtuoso's_armor.html`, `Windwalker_armor.html`,
`Bloodstained_armor.html` - pre-insignia named sets), `Rune_Trader.html`, `Salvage_item.html`,
`Insignia_quest.html`, the `<Profession>_Insignia.html` quest pages beyond the four opened,
`Default_hero_armor.html`, `Event_stack.html`, `Shield.html` (base shield armour: weapons group),
`Inscriptions` (weapons group), `Spectral_Agony`, `Massive_Damage` (Flux), and the skill pages
listed on `Armor_rating.html` and `Cracked_Armor.html` (read as skills elsewhere). `Health.html`,
`Energy.html`, `Mysticism.html`, `Damage_calculation.html` and `PvP_Equipment.html` were read only
for their armour, rune and insignia lines.

## Pages asked for that could not be found

- `Ghostly` insignia: no page by that name; searched the path list for "Ghostly" (only skills,
  creatures and weapons). The insignia navigation on every insignia page lists "Ghost Forge" in the
  Ritualist row, and `Ghost_Forge_Insignia.html` was read (B40).
- `Runes.html`: found; it is a copy of `Rune.html` (A13). A first fetch failed and a retry
  succeeded.
- `Dreadnought's`, `Windwalker's`, `Minion_Master's`: found under `Dreadnought_Insignia.html`,
  `Windwalker_Insignia.html`, `Minion_Master's_Insignia.html`.
- Every formula image (`Armor rating formula.png`, `Damage calculation formula*.png`): not in the
  scrape's `images/` folder (searched the path list for "formula" and the file names).
