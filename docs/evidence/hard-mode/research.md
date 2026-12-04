# Hard mode: what the sources say

Gathered 2026-12-03 from the Guild Wars wiki (the scrape `frenkey-derp/scraped_wiki`, folder `pages/`,
under `research/scraped-wiki/`), the research projects under `research/`, and the recordings in
`recordings/`. Text in double quotes is the source's own wording. Header numbers are Kryta's
(`game/src/Server/Protocol/Tables.rs`) unless a build is named.

How this page is split, by the owner's rule (2026-12-03): **hard mode is a system other features build
on; it never decides what is done with it.** Section 1 is the system: its state and the messages that
show it. Section 2 is what other systems do when it is on - their amounts belong in each system's own
flavor file. Section 3 is the game rules that *use* hard mode - who may have it, when it unlocks, who
may switch it - which belong to other features or to the operator (the unlock is state kept by the
server and administered from the control manager, never JSON and never a constant). Section 4 is the
reward data, which belongs to the rewards systems.

---------------------------------------------------------------------------------------------------

## 1. The system: the state and its messages

### What Kryta has today

- `0x0070` hard-mode-unlocked, sent with a constant 1 in the items answer (`game/src/Agents/Player.rs:63`).
- `0x809B` (155), the client's switch, is a table row (`Tables.rs:171`); nothing handles it.
- `0x01BF` (447), the difficulty, is a table row (`Tables.rs:657`, status Observed); nothing sends it.
- `0x0094`'s two hard-mode lists are sent as 31 zero words each (`MiscPackets.rs:188-200`).

### The messages

| dir | header | layout | sources | notes |
|---|---|---|---|---|
| C->S | `0x809B` / 155 `PARTY_SET_DIFFICULTY` | `u16 header, u8 mode` (0 normal, 1 hard), 3 bytes | Headquarter sends it: `code/client/party.c:570-584`, enum `include/client/constants.h:48-51`, `api.c:1308-1317`; defined in `Headquarter/code/client/opcodes.h:127`, `OpenTyria/opcodes.h:127`, `msgdefs.c:1548-1551`, `Rurik/schema/messages.json:5120`, `ASURA/crates/asura-protocol/src/packets.rs:489` | every source agrees on the layout. **No server source handles it.** No capture contains one |
| S->C | `0x0070` / 112 `HARD_MODE_UNLOCKED` | `u16 header, u8 unlocked`, 3 bytes | OpenTyria `GameMsg.h:317-320`, `GmPlayer.c:60-66` (always true), sent at `GameSrv.c:1519`; ASURA `item.rs:92` (1); Kryta-aeratemark `game/src/Agents/Player.rs:82-88` (1 when any of three per-character campaign booleans is set; no source cited); Headquarter defines it only (`opcodes.h:219`) | retail sends 1 (`recordings/client/feature/preferences/weapon-sets-travel-20261124.jsonl` seq 1544); GWPS `70 00 01` (`recordings/gwps/world/load-stream.log:236`); Rurik skips it on purpose (`toolkit/authsrv/authsrv.py:45196`). One byte: no per-campaign unlock travels here |
| S->C | `0x01BF` / 447 `PARTY_SET_DIFFICULTY` | `u16 header, u8 mode`, 3 bytes | Headquarter receives it (`party.c:83-116`: asserts the size, accepts only 0 and 1, writes the party's `difficulty`); OpenTyria `opcodes.h:363`, `msgdefs.c:4830-4833` (and `GmParty.h:36 difficulty`, never sent); GWCA `Opcodes.h:194`; GWLP-R `P431_PartyToggleHardMode` (`isHardModeEnabled`); preservation sends it as `0x1bd` with false (`gameservice/StoC.go:345-348`, `player.go:357-359`) | layout agrees everywhere. `Tables.rs:657`'s evidence ("one dword", 1/0/1/0 while the panel toggled, then 0 at every load) names no file, and no file in `recordings/` holds a 1 in this message |
| S->C | `0x01BE` / 446, unnamed | `u16 header, u32` (always 0) | OpenTyria `msgdefs.c:4825-4828`; GWLP-R `P430`; preservation `0x1bc` with 0 (`player.go:366-368`) | sent right after the difficulty at every load. `Tables.rs:656`'s note that "the source table numbers a henchman add at 0x01BF" is stale: OpenTyria numbers henchman-add 448 (`msgdefs.c:4835`) |
| S->C | `0x0094` / 148 `MAP_UPDATE_UNLOCKED_LIST` | five lists, each a count then up to 32 u32; max 662 bytes | OpenTyria `GameMsg.h:356-368`, `GmPlayer.c:206-233`: missions, bonuses, missions HM, bonuses HM, unlocked maps; GWCA `Context/WorldContext.h:236-239` same order; Headquarter `player.c:192-218` reads only the fifth | preservation orders it bonus, finished, bonus HM, finished HM, maps (`StoC.go:253-259`). Retail sends counts 25, 18, 25, 18, 0 (`recordings/client/session/login-to-spawn-20261124-180308.jsonl` seq 1215); GWPS 0, 0, 31, 31, 0 |
| S->C | `0x01DF` / 479 `PARTY_SEARCH_ADVERTISEMENT` | ... `u8 type, u8 hardmode` ... | Headquarter `party.c:656-702`; GWLP-R `P462`; GWCA `GameEntities/Party.h:73` | no server emits it with a hard-mode value |
| S->C | `0x01E3` / 483 `PARTY_SEARCH_TYPE` | `u16 ps_id, u8 type, u8 hardmode` | Headquarter `party.c:772-798`; GWLP-R `P466` | the seek request `0x80AA` has no hard-mode field |
| S->C | `0x00FB` / 251 | `u16, u32, u32`, 12 bytes | Kryta calls it VANQUISH_COMPLETE (`Tables.rs:461`); Rurik HARD_MODE_SUCCESS_BANNER (`schema/overrides.json:2386-2390`, medium confidence) | names disagree, shape agrees |

### Client-side facts

- The party flag word's bit `0x10` is hard mode (GWCA `Context/PartyContext.h:24`, `:40`, `InHardMode()`).
- `WorldContext.h:248`: `is_hard_mode_unlocked` at `+0x684`; `UIMessages.h:422`: `kPartyHardModeChanged`.
- `docs/game-rules.md` E41: the client writes the bit locally when it sends 155, but its own UI is told
  only by the server's difficulty message, which also arrives with every new party and every map load.
  E44: 155 is answered by the difficulty message in 30 ms; a leave ends in a fresh party with
  difficulty 0. **E41-E44 use the numbering one lower than Kryta's**: their "446 HardMode" is Kryta's
  `0x01BF`, as E44's invite answer "466, 459, 467, 452" is Kryta's `0x01D3`, `0x01CC`, `0x01D4`,
  `0x01C5`. Rurik's schema (client build 38797) and the sniffer's labels in `recordings/client` use the
  same lower numbering; preservation numbers it `0x01BD`.

### Sequences

- **Items answer:** faction maxima `0xEA`-`0xED`, `0x0070 {1}`, `0x0030`, `0x0099`, `0x01AC`, `0x0199`
  (retail `weapon-sets-travel-20261124.jsonl` seq 1540-1548; OpenTyria `GameSrv.c:1512-1523`; GWPS
  `load-stream.log:228-240`). Kryta's place agrees.
- **Party block at every load (retail):** `0x00B0`, `0x00B1`, `0x01D3`, `0x01CC`, `0x01D4`, `0x01B3`,
  `0x01E0`, **`0x01BF {0}`**, **`0x01BE {0}`**, `0x01E0`, `0x016E`, `0x018E`
  (`weapon-sets-travel-20261124.jsonl` seq 3060-3071; the same run in `feature/travel/doors-20261031-095754.jsonl`
  seq 322-325, 759-762, 2835-2838, `feature/isle/arrive-and-tour.jsonl` seq 1147-1150,
  `raw/northlands-live-20261106-014922.jsonl` seq 578-579, `session/login-to-spawn-20261124-180308.jsonl`
  seq 1813-1816; Rurik `studies/cmsg/FINDINGS.md:2538-2547`). Preservation sends the difficulty before its
  `0x01B3` equivalent (`player.go:339-374`) - it disagrees with retail.
- **The switch:** no source implements the reply and no recording holds one. E44 is the only description.

### What no source has

- A handler for 155, a reply to it, or any refusal.
- A server that sends difficulty 1, or that changes instance creation, districts or map loading for it.
- A recording of the switch. **Needed before porting it:** a retail capture of toggling hard mode in an
  outpost (both directions), with a party of two, and a travel while it is on.

---------------------------------------------------------------------------------------------------

## 2. What other systems do while it is on (their amounts, each in its own flavor file)

From `Hard_mode.html` unless named. `docs/evidence/mechanics-inventory/body-values.md` entry 45 holds
the first reading.

- **Levels.** "NPC levels in hard mode generally conform to the pattern below; however, there are a
  number of exceptions. Charmable animal levels are not affected by hard mode." The tables, row by row
  from the raw HTML (the overlaps and gaps are the wiki's own, in `Hard_mode.html`, `Normal_mode.html`
  and the `wiki-whole` copy alike):
  - Allies: 0...20 -> 20; 20...30 -> no change. ("Friendly NPCs are set to level 20",
    `Guide_to_hard_mode.html`.)
  - Non-boss foes: 0 -> 20; 0...4 -> 22; 3...9 -> 23; 10...14 -> 24; 15...19 -> 25; 20...24 -> 26;
    26 -> 29; 26...28 -> 30; 29...30 -> 32; 31 -> 33; 34 -> 36...40.
  - Bosses: 5...8 -> 26; 9...15 -> 27; 14...18 -> 28; 19...22 -> 29; 24...28 -> 30; 30 -> 32;
    34 -> 36; 38 -> 40.
  - `Level.html`: foes reach 42 in hard mode ("Armageddon Lords, Arms of the Titans and Fists of the
    Titans"); 34 in normal mode. `Domain_of_Anguish.html`: foes "range from level 24 to 32 (depending on
    whether it is normal mode or hard mode)".
- **Health.** "Every level gained translates to 20 more health"; "Have 20 more maximum health for every
  level above 20, in addition to the health bonus mentioned above." `Level.html` column: +20 at 21 up
  to +440 at 42 - in `config/flavors/Vanilla/World/health-rules.json` as `hard_mode_bonus`.
  `The_Underworld.html`, `The_Fissure_of_Woe.html`: "In Hard mode, foes have a constant seven pips of
  health regeneration"; the Underworld's "May 21, 2010 game update increased health regeneration and
  lowered the default health of foes in hard mode."
- **Damage.** "roughly 5% more skill damage" per level gained (`Level.html` damage multiplier column).
- **Armour.** "Foes that are below level 20 in normal mode will have a base armor of 60 in hard mode.
  Foes that are above level 20 in normal mode will have the same armor in both modes." Hostile spirits:
  100 armour, 41 energy (`Spirit.html`). Charmable animals: "their armor is increased to 100-101 in HM"
  (`Charmable_animal.html`).
- **Attributes.** "Have higher attributes." (no number)
- **Speed.** "Move about 33% faster" - `Movement_speed.html` says "33-50% faster": **the two disagree**.
  "Have about 25% attack speed boost, resulting in 33% more hits in the same time frame." "Reckless
  Haste loses its IAS, as foes are already attacking at maximum attack speed" (guide).
- **Skills.** "Have halved activation times for skills that normally take more than 2 seconds to
  activate." "Non-boss foes get an elite skill and may have additional non-elite skills." Bosses "have
  the same skills as they would in Normal Mode" (guide; `Boss.html`).
- **NPC buffs** (monster-only passive skills, no description or numbers on the wiki):
  Hard Mode NPC Buff ("placed on all creatures hostile to the player's party in most zones when in Hard
  mode. It buffs attack rate, activation time, and movement speed."), Lesser Hard Mode NPC Buff, Greater
  Hard Mode NPC Buff ("an always active, unseen buff ... Buff applied to several NPCs in Hard mode"),
  Hard Mode Dungeon Boss ("not sure what this does", talk page). Skill ids: GWCA `Constants/Skills.h`
  (`:1708-1711`, `:1840`, `:2311`, `:2715`); entice `Hardmode = 1912`, `LesserHardModeNPCBuff = 3064`
  (`gw-interface/GuildWarsInterface/Declarations/Skill.cs:1599`, `:2396`); the wiki's icons read 1915,
  3064, 2047, 2547 (an inference).
- **Behaviour (AI).** "Respond more quickly to area damage over time. Are more likely to fight for
  longer periods of time. Are less likely to ball around a single target if more targets are available.
  Are more likely to kite for long periods of time. Will not activate skills that increase attack speed
  with no other benefit." `Foe_behavior.html`: "In Hard mode, AI will only use some skills that inflict
  Blind ... on a martial primary profession foe wielding a martial weapon" - the only hard-mode game
  logic in any source: preforged-source `src/runtime/gw_npc_skill_ai.h:16`, `:35-41`,
  `docs/npc-skill-ai.txt:33-36` (`begin_npc_spell`'s `hard_mode` is passed only by tests). Rurik:
  `--scatter-after 1` is "the hard-mode-like floor" (`authsrv.py:38966-38979`).
- **Spawns.** "Some foes will only spawn in hard mode (e.g. during the War in Kryta), and some will have
  an increased quantity of spawns (like the Spectral Vaettir in Jaga Moraine)." "Enemy reinforcements
  can spawn more quickly (e.g. during Assault on the Stronghold)." Quest foes: "increasing the quantity
  and stats of any added quest-related foes". Slavers' Exile: some Restless Dead spawn with Forgewight
  only in hard mode; foe levels 28 -> 30 and 22 -> 26.
- **Experience.** "Party members are automatically granted a buff that boosts earned experience by
  50%." `Experience.html`: "Hard mode kills grant 1.5 times the experience"; per-foe cap 280 before
  multipliers; multipliers "stack multiplicatively and are capped at 3.5x". Rurik: "wiki-only and not
  modelled" (`content/world.toml:1231`).
- **Death.** "Resurrection Shrines will not work if every party member has 60% Death Penalty; a wipe
  will return your party to the last town or outpost" (`Death_Penalty.html`, `Wipe.html`; the timer
  "counts down from 10 seconds"). Fissure of Woe: kicked out "In Hard mode, if everyone in the party has
  a Death Penalty of 60%."
- **Morale.** "7% in normal mode or 5% in hard mode for every 25 kills while under the effects of
  Dwarven Raider. Heroes and henchmen gain 7% after every 25 kills, regardless of difficulty mode."
- **Missions.** "the time limit for mission rewards is extended in hard mode for most timed missions"
  (no amounts).
- **Chests and drops.** "Chests opened by keys are replaced by Locked Chests (requiring Lockpicks); in
  Eye of the North, the Locked Chests are more likely to break picks." "Foes are more likely to drop
  rare items and have a chance to drop tomes of their profession." "The average number of uncommon and
  rare item drops has been increased." Skill tomes are hard-mode-only drops ("one tome per creature";
  elite tomes from bosses). Passage Scrolls to the Fissure and the Underworld drop from bosses only in
  hard mode (outside those areas); Lockpicks drop from foes only in hard mode (except Eye of the North
  foes). Lockpick retention: "Bonus Rate = ( 0.5 * Level + 3 * Treasure Hunter rank + 2 * Lucky rank )
  / 100"; chest rate by key cost 50g 55%, 80g 54%, 200g 50%, 300g 45%, 450g 35%, 600g (EotN normal)
  30%, 750g 25%, 1p250g 10%, "1p500g (hard mode) 0%". Locked Chests "in Hard mode are the most likely to
  drop gold items"; can drop "2 or 3 elite skill tomes at once" (bug). `Treasure.html`: "Hard mode does
  not appear to affect the values" (uncertain).
- **Map.** Hard-mode icons per campaign (`World_map.html`); vanquishable areas show a helmet "while the
  hard mode option has been selected in the Party Formation panel".

---------------------------------------------------------------------------------------------------

## 3. Game rules that use hard mode (not the system's to decide)

- **Unlock** (`Hard_mode.html`): "You unlock a campaign's hard mode for your account by completing that
  campaign's final mission with any character. Once unlocked, hard mode for this campaign is available
  to every level 20 character on the same account." Missions: Prophecies Hell's Precipice, Factions
  Imperial Sanctum, Nightfall Abaddon's Gate, Eye of the North A Time for Heroes.
  `Party_Formation_panel.html`: "When you have completed the final mission in a campaign, an option for
  hard mode will appear." `Pre-Searing.html`: "There is no hard mode and no death penalty".
  In Kryta: state the server keeps, changed from the control manager (owner, 2026-12-03).
- **Switching:** "two new buttons at the top of your Party Formation panel".
- **Party:** "if a character who is not eligible for hard mode joins your party, your party will
  receive the following message: "Hard mode has been disabled. <Character name> does not meet the
  requirements for Hard Mode." The ineligible character will need to leave your party before you can
  re-enable hard mode." Party Search shows a "[Hard Mode]" tag.
- **Hard mode quests** (`Hard_mode_quest.html`): "To be offered a hard mode quest, you must first
  complete the original quest"; "You can only complete the Hard Mode quest while in hard mode; the
  relevant foes (and other spawns) will not appear in normal mode."; "You do not need to be in hard mode
  to take the quest nor to claim its rewards."; "In outposts, you can be in either mode to take the
  quest; in explorable areas, you must be in hard mode before the NPC will offer you the second
  version."; party members without it "will not be able to claim the reward". Uncertain: Galrath's
  quest and the campaign prerequisite.
- **Titles:** Vanquisher (Tyria 54, Cantha 33, Elona 34 areas; Legendary at 3), Guardian (Tyria 25
  "Primary objectives and bonus", Cantha 13 and Elona 20 "Master's reward"; Legendary Guardian 6 with
  the three Protector titles, which "must be completed in normal mode"). Normal-mode limits
  (`Normal_mode.html`): Sunspear, Asura, Deldrimor, Ebon Vanguard and Norn "only ... up to rank eight";
  Master of the North 335 points (rank 2); "players can only max 16 PvE titles". Sunspear: past rank 6
  no Istan bounties and past rank 8 none without hard mode.
- **Vanquishing** (`Vanquisher.html`): what counts (not summoned creatures, passive charmable animals
  unless hostile, untriggered popups, resurrected foes); the counter in the effects monitor ("the red
  bar can shrink"); party-wide 60% Death Penalty fails it; credit kept after completion; repeatable; map
  icon red -> gold; counts all deaths, not only the party's; chat lines "We have vanquished 0 foe[s]!"
  and "We have vanquished every foe in the area!". Shing Jea: "maximum party size of 4 or 6". Caravan
  party sizes: Yak's Bend 6; Temple of the Ages, Camp Rankor / Deldrimor War Camp, Mouth of Torment,
  Beknur Harbor / Blacktide Den 8; Dajkah Inlet 8 ("all players, any henchmen available in Kamadan, and
  up to three heroes per player (maximum of six, for two players)").
- **Zaishen:** 136 vanquish areas (54 + 34 + 33, "remaining 15 areas will contribute 225 points toward
  the Master of the North title"); quests repeat every 136 days, at most 3 per type; the mission
  bonus objective is separate from the hard-mode objective.
- **Storybooks:** hard-mode copies "only ... to level 20 characters on an account with [campaign] hard
  mode unlocked"; Young Heroes of Tyria has only a hard-mode version.

---------------------------------------------------------------------------------------------------

## 4. Reward data (for the rewards systems)

- **Missions** (`Cooperative_mission.html`): "With the exception of skill points, the rewards are
  doubled in hard mode." Prophecies normal completion 1,000 XP + 1 skill point, bonus 1,000 XP; hard
  completion "2,000 XP, 500 gold and 1 skill point", bonus the same. Factions and Nightfall normal
  1,000/100, Expert 1,500/150, Master 2,000/200 (XP/gold, each +1 skill point); hard 1,000/200,
  2,000/300, 3,000/500. Eye of the North normal first "2,500 XP, 1,000-5,000 reputation", repeat 100-300;
  hard first "1,500-7,500 reputation points (1.5 times ...)", repeat 150-450. **The page contradicts
  itself**: "doubled" against the printed numbers.
- **Vanquish:** "experience and gold equal to 5 times the number of foes defeated"; Kurzick/Luxon 50x
  (Echovald / Jade Sea); Sunspear / Lightbringer 5x (Istan-Kourna / Vabbi-Desolation); Norn, Vanguard,
  Asura 5x (Far Shiverpeaks, Charr Homelands, Tarnished Coast; none for Deldrimor). Kill counts per area
  (average/min/max) are in `Vanquisher.html`; the full list was read on 2026-12-03 and is to be copied
  from the page when vanquishing is designed.
- **Experience multipliers:** hard mode 1.5, boss 2, scrolls 1.5-3, Nightfall bounties 2; capped 3.5x.
- **Bounties** (`Bounty.html`): "maxes at 7 points per kill in normal mode and 8 points per kill in hard
  mode". Sunspear per kill normal / hard (boss cap): Istan 1 / 4 (100), Kourna 4 / 4 (100), Vabbi 7 / 8
  (200), Desolation 7 / 8 (200). Lightbringer normal / hard / boss cap: Kourna 1/4/100, Vabbi 2/6/150,
  Desolation 2/6/150, Realm of Torment 2/6/150, Domain of Anguish 2/8/-.
- **Blessings** (`Bounty-like_blessing.html`): Factions 10 normal / 20 hard, boss cap 125 / 250, "Level
  20+ creatures"; Eye of the North per kill by rank 1-4 normal "1 3 4 5", hard "2 4 5 6", "Level 15+
  creatures"; boss bonus by kills normal/hard 0-49 50/75, 50-99 100/150, 100-149 150/225, 150-199
  200/300, 200-249 250/375, 250+ 300/450.
- **Dwarven Raider** (`Dwarven_Raider.html`), reputation per 25 kills normal -> hard: 25 "10, 15, 20" ->
  "20,25,30"; 50 "30, 35, 40" -> "50,60"; 75 "30, 35, 40" -> "50,55"; 100 "50, 55, 60" -> 80; 125 50 ->
  "85,90"; 150 ? -> 110; 175 70 -> 110; 200 ? -> 150; 225 ? -> ?; 250 120 -> 170. Hunt Point Bonus
  normal/hard: 100 none/+5; 125 +4/+5; 150 and 175 none/+10; 250 +10/+15. Shrine bonus normal -> hard:
  25-49 20 -> 30; 50-74 40 -> "50, 60"; 75-99 40 -> 60; 100-124 60 -> "80, 90"; 125-149 60 -> ?; 150+
  100 -> "110, 150". Boss bonus as the blessing table.
- **Ranks:** Master's reward Sunspear 585 normal / 2,340 hard; Lightbringer 855 / 2,025; Domain of
  Anguish "2 points per foe in normal mode and 8 per foe in hard mode".
- **Dungeons** (`Dungeon.html`): "Completing a dungeon in Hard mode gives 50% more reputation points";
  chests at the end of dungeons and elite missions doubled. Slavers' Exile Norn "First time: 5,000
  (7,500 in hard mode)", "On repeat: 2,500 (3,750 in hard mode)"; hard credit by killing Duncan.
  The Deep: Aspects of Kanaxai "50 (100 in Hard Mode)", The Leviathan "250 (500 ...)", Kanaxai "5000
  (10000 ...)"; chest "Three Jadeite Shards (6 ... in Hard mode)", "One Passage Scroll to the Deep (Hard
  Mode only)", "One of the following (two in Hard mode)". Urgoz's Warren the same with Kurzick and Amber
  Chunks. Chest of Woe "four items ... (seven in Hard mode)", "Lockpick (hard mode only)", "Passage
  Scroll to the Fissure of Woe (hard mode only)", "Plus one (two in Hard mode)". Underworld Chest
  "Ghastly Summoning Stone (two in hard mode)", lockpick and passage scroll hard mode only, "Plus one
  (two in hard mode)". Chest of the Slaver, Hierophant's Chest "(2 in hard mode)".
- **Master of the North:** repeatable primary quest 5 x 11 = 55 normal, 10 x 11 = 110 hard; dungeon
  10 x 18 = 180 / 20 x 18 = 360; vanquished area none / 15 x 15 = 225.
- **Hard mode quests:** 47 (6 Prophecies, 41 Beyond), rewards per quest in
  `List_of_hard_mode_quests.html` and each `*(Hard_mode).html` (e.g. The Titan Source 75,000 XP, 10,000
  gold, 1 Gold Zaishen Coin; The Villainy of Galrath 30,000 / 5,000, foes level 30, Galrath 40).
- **Storybooks:** hard-mode pages give 1.5x the normal XP, gold and reputation (Flameseeker Prophecies,
  Night Falls, Hero's Handbook, Master Dungeon Guide) and 3x allegiance / 1.5x XP and gold (Shiro's
  Return); per-page tables in each storybook page.

### Hard mode quests (`List_of_hard_mode_quests.html`, each `*(Hard_mode).html`)

All Secondary; each follows its normal-mode version and the previous hard-mode quest of its chain.
Givers: Prophecies, Vision of Glint in Droknar's Forge (Galrath: Firstwatch Sergio, Lion's Arch);
Beyond, Initiate Zei Ri, Lei Jeng and Guardsman Qao Lin (Kaineng Center), Initiate Tsuriai (Seitung
Harbor), Herald of Purity (Kaineng Center), Soar Honorclaw (Kinya Province), Xan Hei (Xaquang Skyway),
Miku (Shenzun Tunnels). First hard mode quest 28 April 2011. Zei Ri is unlocked by "Winds of Change
(completion of the Hard Mode version)" (`Hero.html`). IGRO = Imperial Guard Requisition Order.

| quest | XP | gold | other |
|---|---|---|---|
| The Villainy of Galrath | 30,000 | 5,000 | none; foes level 30 bandits, Galrath 40 |
| Defend Denravi | 50,000 | 7,500 | 1 Gold Zaishen Coin |
| Defend Droknar's Forge | 50,000 | 7,500 | 1 Gold Zaishen Coin |
| Defend North Kryta Province | 50,000 | 7,500 | 1 Gold Zaishen Coin |
| The Last Day Dawns | 50,000 | 7,500 | 1 Gold Zaishen Coin |
| The Titan Source | 75,000 | 10,000 | 1 Gold Zaishen Coin |
| A Chance Encounter | 6,000 | 3,000 | 2 Ministerial Commendation |
| A Favor Returned | 5,000 | 2,000 | 2 IGRO, 1 Imperial Commendation |
| A Treaty's a Treaty | 10,000 | 5,000 | Gold Zaishen Coin, Ruby, Sapphire, Lockpick |
| Architect of Corruption | 5,000 | 2,000 | 2 Ministerial Commendation |
| Calling All Thugs | 5,000 | 2,000 | 2 IGRO, 1 Imperial Commendation |
| Cantha Courier Crisis | 5,000 | 2,000 | 2 Imperial Commendation |
| Cleansing Bukdek Byway | 5,000 | 1,000 | 2 Ministerial Commendation |
| Cleansing Haiju Lagoon | 5,000 | 1,000 | 2 Ministerial Commendation |
| Cleansing Morostav Trail | 10,000 | 5,000 | 2 Ministerial Commendation |
| Cleansing Pongmei Valley | 5,000 | 1,000 | 2 Ministerial Commendation |
| Cleansing Rhea's Crater | 5,000 | 1,000 | 2 Ministerial Commendation |
| Cleansing Shadow's Passage | 5,000 | 1,000 | 2 Ministerial Commendation |
| Cleansing Shenzun Tunnels | 5,000 | 1,000 | 2 Ministerial Commendation |
| Cleansing Zen Daijun | 5,000 | 1,000 | 2 Ministerial Commendation |
| Cleansing the Silent Surf | 5,000 | 1,000 | 2 Ministerial Commendation |
| Cleansing the Sunjiang District | 5,000 | 1,000 | 2 Ministerial Commendation |
| Cleansing the Undercity | 5,000 | 1,000 | 2 Ministerial Commendation |
| Deadly Cargo | 5,000 | 2,000 | 2 IGRO, 1 Imperial Commendation |
| Ever Closer to the Edge | 5,000 | 2,000 | 2,000 Luxon Faction, 2 IGRO, 1 Imperial Commendation |
| Family Matters | 5,000 | 2,000 | 1 IGRO, 1 Imperial Commendation |
| Finding Jinnai | 6,000 | 3,000 | 2 IGRO, 1 Imperial Commendation |
| Free Birds | 6,000 | 3,000 | Ruby, Diamond, Lockpick |
| Honorable Combat | 6,000 | 3,000 | Diamond, Sapphire, Lockpick |
| Intercepting the Am Fah | 5,000 | 1,000 | 2 Ministerial Commendation |
| Light My Fire | 5,000 | 2,000 | 2 Imperial Commendation |
| Ministry of Oppression | 5,000 | 2,000 | 2 IGRO, 1 Imperial Commendation |
| Raid on Kaineng Center | 10,000 | 5,000 | 6 IGRO |
| Raid on Shing Jea Monastery | 10,000 | 5,000 | 6 IGRO |
| Redemption for the Lost | 5,000 | 2,000 | 1 IGRO, 1 Imperial Commendation |
| Rescue at Minister Cho's Estate | 5,000 | 2,000 | 2 Ministerial Commendation |
| The Final Confrontation | 20,000 | none | 2 Imperial Dragon's Tear; "Initiate Zei Ri joins your party." |
| The Gangs of Kaineng | 5,000 | 2,000 | 2 Ministerial Commendation |
| The Rescue Attempt | 10,000 | 5,000 | Gold Zaishen Coin |
| There Goes the Neighborhood | 6,000 | 3,000 | 2 IGRO, 1 Imperial Commendation |
| Tracking the Corruption | 5,000 | 1,000 | 2 Ministerial Commendation |
| Trading Blows | 5,000 | 2,000 | 2,000 Kurzick Faction, 2 IGRO, 1 Imperial Commendation |
| Vassal States | 5,000 | 2,000 | 1 IGRO, 1 Imperial Commendation |
| Violence in the Streets | 5,000 | 2,000 | 2 IGRO, 1 Imperial Commendation |
| Warning the Angchu | 5,000 | 2,000 | Ruby, Onyx Gemstone, Lockpick |
| What Waits in Shadow | 10,000 | 5,000 | 2 Ministerial Commendation |
| When Kappa Attack | 5,000 | 2,000 | 2 Imperial Commendation |

### Vanquish kill counts (`Vanquisher.html`, average / min / max as printed)

- **Prophecies:** Grenth's Footprint 241/238/243; Perdition Rock 230/215/246; Diviner's Ascent
  135/108/159; Prophet's Path 300/214/317; Salt Flats 200/146/255; Skyward Reach 162/162/178; The Arid
  Sea 110/87/137; The Scar 250/233/274; Vulture Drifts 230/207/261; Dreadnought's Drift 115/111/124;
  Frozen Forest 310/304/323; Ice Floe 207/187/233; Icedome 130/120/141; Lornar's Pass 286/270/301;
  Mineral Springs 195/182/208; Snake Dance 350/300/418; Spearhead Peak 215/208/234; Talus Chute
  395/375/420; Tasca's Demise 93/78/109; Witman's Folly 100/88/112; Dry Top 55/50/62; Ettin's Back
  195/166/220; Majesty's Rest 65/44/85; The Falls 300/279/327; Tangle Root 210/191/239; Sage Lands
  240/176/296; Silverwood 210/185/221; Mamnoon Lagoon 58/55/60; Reed Bog 85/64/107; Cursed Lands
  76/72/83; Kessex Peak 190/156/205; Nebo Terrace 150/138/226; North Kryta Province 185/126/241;
  Scoundrel's Rise 68/63/105; Watchtower Coast 160/135/176; Stingray Strand 150/150/170; Tears of the
  Fallen 64/64/72; The Black Curtain 230/207/306; Twin Serpent Lakes 185/171/194; Anvil Rock
  233/209/252; Griffon's Mouth 45/42/53; Iron Horse Mine 180/160/194; Traveler's Vale 196/163/191;
  Deldrimor Bowl 185/150/210; Ascalon Foothills 55/51/59; Diessa Lowlands 350/271/393; Dragon's Gullet
  130/117/176; Eastern Frontier 190/180/216; Flame Temple Corridor 100/96/122; Old Ascalon 245/200/304;
  Regent Valley 150/129/178; Pockmark Flats 170/135/234; The Breach 130/100/134; Talmark Wilderness
  225/185/244. Gold total "about 49 platinum".
- **War in Kryta:** Cursed Lands 86/78/89; Kessex Peak 154/-/186; Nebo Terrace 240/205/272; North
  Kryta Province 190/166/213; Scoundrel's Rise 66-67/65/70; Talmark Wilderness 195/183/212; The Black
  Curtain 290/263/309; Twin Serpent Lakes 135/121/150; Watchtower Coast 155/120/234.
- **Factions:** Bukdek Byway 135/63/228; Zen Daijun 163/160/166; Sunqua Vale 135/98/152; Kinya Province
  115/83/146; Minister Cho's Estate 210/183/220; Saoshang Trail 33/28/37; Panjiang Peninsula
  183/131/235; Jaya Bluffs 195/163/202; Haiju Lagoon 160/158/205; Boreas Seabed 200/147/237; Unwaking
  Waters 146/134/158; Gyala Hatchery 195/183/209; Maishang Hills 185/150/274; Archipelagos 197/156/238;
  Mount Qinkai 140/110/190; Rhea's Crater 240/224/271; Silent Surf 259/235/283; Arborstone 309/245/372;
  The Eternal Grove 241/226/256; Drazach Thicket 225/207/281; Mourning Veil Falls 215/200/227; Ferndale
  245/225/346; Melandru's Hope 177/157/228; Morostav Trail 297/269/318; Pongmei Valley 146/127/175;
  Xaquang Skyway 161/153/168; Nahpui Quarter 110/96/112; Raisu Palace 255/242/264; Shadow's Passage
  14/6/39; Wajjun Bazaar 220/70/271; Shenzun Tunnels 240/180/256; Sunjiang District 205/195/210;
  Tahnnakai Temple 125/121/134. Gold total "about 30 platinum".
- **Winds of Change:** Bukdek 132/132/132; Haiju 75/56/94; Minister Cho's 200/182/243; Morostav
  272/268/275; Pongmei 124/120/127; Rhea's Crater 207/207/207; Shadow's Passage 31/22/39; Shenzun
  218/216/220; Silent Surf 225/225/225; Sunjiang 168/140/195; Zen Daijun 297/254/339.
- **Nightfall:** Plains of Jarin 209/188/229; Cliffs of Dohjok 121/113/201; Zehlon Reach 243/222/264;
  Fahranur 220/196/244; Lahtenda Bog 401/356/611; Issnur Isles 350/339/361; Mehtani Keys 246/210/281;
  Bahdok Caverns 281/258/304; Barbarous Shore 177/153/201; Arkjok Ward 324/279/368; Dejarin Estate
  249/230/268; Floodplain of Mahnkelon 232/200/281; Gandara 94/64/124; Jahai Bluffs 281/251/310; Marga
  Coast 292/254/330; Sunward Marches 297/267/327; Turai's Procession 195/163/219; Garden of Seborhin
  261/214/307; Holdings of Chokhin 234/220/248; Resplendent Makuun 182/150/206; Hidden City of Ahdashim
  231/205/257; Mirror of Lyss 204/158/261; Forum Highlands 289/243/334; Vehjin Mines 173/139/212;
  Vehtendi Valley 242/225/259; Yatendi Canyons 212/191/232; Wilderness of Bahdza 168/159/176; Crystal
  Overlook 196/190/201; Joko's Domain 382/326/438; Shattered Ravines 310/278/341; Alkali Pan
  300/281/326; Sulfurous Wastes 329/237/421; Poisoned Outcrops 227/176/277; Ruptured Heart 240/236/243.
  Gold total "about 42 platinum", plus "approximately 21k Sunspear points and 20k Lightbringer points".
- **Eye of the North** ("Warning: This key section of the article is incomplete"): Varajar Fells
  502/463/541; Jaga Moraine 271/251/290; Ice Cliff Chasms 152/141/163; Norrhart Domains 258/229/286;
  Bjora Marches 236/220/252; Drakkar Lake 429/330/527; Verdant Cascades 288/268/308; Sparkfly Swamp
  332/310/353; Sacnoth Valley 429/390/468; Magus Stones 389/367/409; Grothmar Wardowns 217/189/240;
  Dalada Uplands 292/278/306; Arbor Bay 469/375/563; Riven Earth 280/260/299; Alcazia Tangle
  229/220/237. Gold total "about 24 platinum".
- Bug: "The hard mode version of the World Map will mark all explorable areas in Tyria as if each is
  available for vanquishing, even if your character has only started either Prophecies or Eye of the
  North." Faction for vanquishing since "November 13, 2008".

### Storybooks, hard-mode pages (normal -> hard)

- **The Flameseeker Prophecies** (XP/gold): 9 8,000/800 -> 12,000/1,200; 10 12,000/1,200 ->
  18,000/1,800; 11 16,000/1,600 -> 24,000/2,400; 12 24,000/2,400 -> 36,000/3,600; 13 32,000/3,200 ->
  48,000/4,800; 14 40,000/4,000 -> 60,000/6,000; 15 48,000/4,800 -> 72,000/7,200; 16 56,000/5,600 ->
  84,000/8,400; 17 68,000/6,800 -> 102,000/10,200; 18 80,000/8,000 -> 120,000/12,000.
- **Shiro's Return** (allegiance/XP/gold): 6 10,000/10,000/1,000 -> 30,000/15,000/1,500; 7
  12,000/12,000/1,200 -> 36,000/18,000/1,800; 8 16,000/16,000/1,600 -> 48,000/24,000/2,400; 9
  22,000/22,000/2,200 -> 66,000/33,000/3,300; 10 30,000/30,000/3,000 -> 90,000/45,000/4,500; 11
  40,000/40,000/4,000 -> 120,000/60,000/6,000.
- **Night Falls** (promotion/XP/gold): 9 900/9,000/900 -> 1,350/13,500/1,350; 10 1,100/11,000/1,100 ->
  1,650/16,500/1,650; 11 1,400/14,000/1,400 -> 2,100/21,000/2,100; 12 1,800/18,000/1,800 ->
  2,700/27,000/2,700; 13 2,300/23,000/2,300 -> 3,450/34,500/3,450; 14 2,900/29,000/2,900 ->
  4,350/43,500/4,350; 15 3,600/36,000/3,600 -> 5,400/54,000/5,400; 16 4,500/45,000/4,500 ->
  6,750/67,500/6,750; 17 6,000/60,000/6,000 -> 9,000/90,000/9,000. Normal-mode book caps "Sunspear rank
  8 and Lightbringer rank 5".
- **Hero's Handbook** (reputation/XP/gold): 8 2,000/4,000/400 -> 3,000/6,000/600; 9 3,000/6,000/600 ->
  4,500/9,000/900; 10 4,000/8,000/800 -> 6,000/12,000/1,200; 11 6,000/12,000/1,200 ->
  9,000/18,000/1,800; 12 8,000/16,000/1,600 -> 12,000/24,000/2,400; 13 10,000/20,000/2,000 ->
  15,000/30,000/3,000; 14 12,000/24,000/2,400 -> 18,000/36,000/3,600; 15 15,000/30,000/3,000 ->
  22,500/45,000/4,500; 16 20,000/40,000/4,000 -> 30,000/60,000/6,000.
- **Master Dungeon Guide** (reputation/XP/gold): 9 11,000/22,000/2,200 -> 16,500/33,000/3,300; 10
  12,000/24,000/2,400 -> 18,000/36,000/3,600; 11 13,000/26,000/2,600 -> 19,500/39,000/3,900; 12
  14,000/28,000/2,800 -> 21,000/42,000/4,200; 13 16,000/32,000/3,200 -> 24,000/48,000/4,800; 14
  18,000/36,000/3,600 -> 27,000/54,000/5,400; 15 21,000/42,000/4,200 -> 31,500/63,000/6,300; 16
  25,000/50,000/5,000 -> 37,500/75,000/7,500; 17 30,000/60,000/6,000 -> 45,000/90,000/9,000; 18
  40,000/80,000/8,000 -> 60,000/120,000/12,000. Normal-mode books stop at rank 8.
- **Young Heroes of Tyria** (hard mode only; an account with Prophecies, Factions and Nightfall and
  hard mode unlocked in any) - allegiance / promotion / XP (others) / XP (Gordon Ecker) / gold (others)
  / gold (Gordon Ecker): 7 16,000/800/8,000/12,000/800/1,200; 8 20,000/1,000/10,000/15,000/1,000/1,500;
  9 24,000/1,200/12,000/18,000/1,200/1,800; 10 30,000/1,500/15,000/22,500/1,500/2,250; 11
  40,000/2,000/20,000/30,000/2,000/3,000; 12 60,000/3,000/30,000/45,000/3,000/4,500; 13
  90,000/4,500/45,000/67,500/4,500/6,750. Early missions, e.g. "The Great Northern Wall ... must be
  completed in hard mode for progress".

### Marked uncertain or incomplete by the wiki

`Normal_mode.html`, `Party_Formation_panel.html`, the Galrath note, the Eye of the North vanquish
section, Defend Denravi's walkthrough, the Dwarven Raider "?" cells, the Lesser and Dungeon Boss buffs,
`Treasure.html`'s "does not appear to affect", the hedged words on `Hard_mode.html` ("roughly 5%",
"about 33%", "about 25%", "generally conform"), and `Cooperative_mission.html`'s "doubled".
