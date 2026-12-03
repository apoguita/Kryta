# What happens in a running map besides combat: an inventory

**Status (2026-12-02):** research. It reads from the wiki what happens inside a running copy of a
map that none of the world simulation's six parts covers (`docs/port/25-world-simulation.md`, "The
whole picture"): quests and missions, drops, experience and progress, death and defeat, and how a
copy starts, lives and ends. **It designs nothing**, and nothing here is built. It is issue 65 of
`docs/port/20-open-issues.md`.

## The source, and how far it was read

The scrape of the whole Guild Wars Wiki (`docs/research-sources.md`), read on 2026-12-02 by five
readers at the owner's word ("research the missing parts on the wiki"), each against the owner's
ledger `docs/game-rules.md` for its subject. For every entry each reader wrote what starts it, what
it reads and changes, whom it belongs to, what ends it, and the ledger rules on the same thing; and
then where it sits: the part of the simulation, the events of the mechanics model it waits for or
causes (as `terms.json` names them), and what it keeps. Their instructions are
`docs/evidence/world-inventory/BRIEF.md`; their files are the inventory, and this page is the way in.
Where this page and a file differ, the file is the record.

| group | file | entries |
|---|---|---|
| quests, missions and objectives | `docs/evidence/world-inventory/quests-and-missions.md` | 45 |
| drops, loot and chests | `docs/evidence/world-inventory/drops.md` | 45 |
| experience, levels, faction and titles | `docs/evidence/world-inventory/progress.md` | 52 |
| death, resurrection and defeat | `docs/evidence/world-inventory/death-and-defeat.md` | 39 |
| how a copy starts, lives and ends, and travel | `docs/evidence/world-inventory/maps-and-travel.md` | 37 |

## Where the entries sit

Each entry counted once, under the first part its reader named:

| part | quests | drops | progress | death | maps | all |
|---|---|---|---|---|---|---|
| the running copy of a map | 8 | 30 | 5 | 7 | 12 | 62 |
| scheduling many copies | 8 | 0 | 0 | 2 | 10 | 20 |
| map content | 8 | 7 | 0 | 6 | 5 | 26 |
| the enemy AI | 0 | 0 | 0 | 1 | 0 | 1 |
| the mechanics model | 1 | 0 | 14 | 20 | 2 | 37 |
| outside the running map (the character, the account, an outpost) | 20 | 8 | 33 | 3 | 8 | 72 |
| | 45 | 45 | 52 | 39 | 37 | 218 |

## What the inventory shows

**Every entry has a home among the parts that exist.** No entry needed a seventh part of the
simulation. A third of them are not the running map's at all but the character's or the account's
(the quest log, titles, faction, unlocks), changed by what happens in the map.

**The reference keeps each of these in a noun of its own, and this tree has the directories:**

| what | in the reference | here |
|---|---|---|
| a quest: offered, taken, its objectives counted, rewarded | `Quests/QuestDef.h`; `Player::KilledMonsterCredit` (`Entities/Player/PlayerQuest.cpp:2011`), `Player::RewardQuest` (`:677`) | `game/src/Quests/` |
| a drop: what a body or chest gives, to whom | `Loot/LootMgr.h`; `Loot::FillLoot` (`Loot/LootMgr.cpp:540`) | `game/src/Drops/` |
| experience from a kill, shared by the party | `Player::GiveXP` (`Entities/Player/Player.cpp:2411`), `Player::RewardPlayerAndGroupAtKill` (`:13059`) | the character |
| faction and reputation | `Reputation/ReputationMgr.h`; `Player::RewardReputation` (`Player.cpp:6138`) | `game/src/Reputation/` |
| titles, counted from what happens | `Achievements/AchievementMgr.h`; `AchievementMgr::UpdateAchievementCriteria` (`Achievements/AchievementMgr.cpp:822`) | `game/src/Achievements/`, the character's titles |
| a mission's or dungeon's progress, held by the copy | `Instances/InstanceScript.h`; `InstanceScript::SetBossState` (`Instances/InstanceScript.cpp:406`) | the running copy |
| death, release and resurrection | `Player::BuildPlayerRepop` (`Player.cpp:4526`), `Player::RepopAtGraveyard` (`:5024`), `Player::ResurrectPlayer` (`:4574`) | the mechanics model and the running copy |
| a copy's life and end | `InstanceMap::Update` (`Maps/Map.cpp:2155`), `InstanceMap::Reset` (`:2233`), `InstanceMap::UnloadAll` (`:2318`) | the running copy and scheduling |

In the reference one kill is one call - `RewardPlayerAndGroupAtKill` - that gives experience,
reputation, quest credit and achievement progress to the party; the drop is filled when the body is
looted. The wiki's game is the same shape: a foe's death is the event that experience, faction,
bounties, quest counts, the vanquish count and drops all wait for.

**What the terms do not yet say.** `terms.json` names what a skill waits for; most of what these
entries wait for is not a skill's. Every group listed the same kind of phrase with no term: *the
party enters the map*, *the last player leaves it*, *a quest is accepted or completed*, *an NPC is
spoken to*, *a mission is completed* (and its bonus, Expert's and Master's), *the party is wiped*,
*the party resigns*, *the party enters an outpost*, *the area is vanquished*, *a chest is opened*,
*an item is picked up*, *a level is gained*, *a title rank is reached*, *a cinematic starts or is
skipped*. These are the copy's and the character's events, not a skill's, as the reference's quest,
loot and achievement hooks are not spell triggers. Each file lists all of its own.

**What is kept, and for how long.** The files agree on four lifetimes:

| lifetime | examples |
|---|---|
| a moment | a drop's assignment (ten minutes, the owner leaving, or pickup, "whichever comes first"); a wipe's 10-second countdown |
| the run of the copy | objective progress, the vanquish count, dungeon keys and chests opened, quest spawns, shrines activated, corpses |
| until an outpost | death penalty and morale; party bonuses end on a change of zone |
| the character or the account | experience and level, quests done, missions and their rewards, titles, faction (Kurzick and Luxon per account), unlocks, hard mode |

## Where the ledger and the wiki disagree

Recorded by the readers; settled by nobody. The ledger is the owner's (`docs/game-rules.md`).

| ledger | the ledger says | the wiki says |
|---|---|---|
| R11, R92 | a disconnected character is held 15 minutes | ten minutes |
| R13 | a party appears at a random spawn point | a resigned party returns next to the portal it came through |
| R17, R55 | the party persists across travel; a quest never travels a character | solo quests and mini-missions move the character and separate it from its party (the ledger's C4 already notes it) |
| R18 | leadership never changes | when two parties join, the larger party's leader leads |
| R19, R94 | an absent member's heroes leave with it | they stay under the leader's control until the area changes |
| R51 | attributes change only in an outpost | unused points may be spent outside, not in PvP; E14 agrees with the wiki |
| R56 | a mission outpost always shows Enter Mission | Nightfall and Eye of the North missions start from an NPC's dialogue |
| R76, R84 | a party is cut to the cap on a portal walk or scripted arrival | a larger party may walk into a smaller outpost; scripted transports into Kamadan carry 8 |
| R85 | no countdown for one real player | 4 seconds for one human with henchmen entering a mission |
| E71 | Abandon is active in an explorable (a capture) | Abandon is "only available in towns and outposts" |
| E109 | a boss's death is the only thing short of a zone that recharges Resurrection Signet | other skill-recharging morale boosts do the same |
| E102, E105 | full energy after a shrine resurrection | the wiki's Death and Resurrection pages disagree with each other |

The wiki also disagrees with itself on which shrine takes a wiped party (nearest activated, last
activated, or last visited), the experience a level costs (`2,000 + 600[X - 1]` or `1400 + 600 *
Current level`), whether hard mode doubles every mission reward, and the Kurzick blessing's values.

## Where the wiki cannot answer

- The base chance of a drop by rarity, and loot scaling as a formula: player tests only.
- How kill experience is shared by a party larger than two, and how near a member must be.
- How long an empty copy of an outpost lives.
- Whether every foe exists when a copy is made: no page says it in words (R29 says yes).
- Whether a dead player may chat, move or use items.

## What was not read

Each file ends with the pages it met and did not read: the per-campaign quest and mission lists,
each dungeon and elite-area page, the chest and key pages by region, the PvP formats, and the
single-skill pages. And the client's side of all of it - what each event sends - is not in the wiki;
it comes from sources and recordings under Rule 0.
