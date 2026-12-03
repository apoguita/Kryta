# World inventory: quests, missions and objectives, read from the wiki

Group: QUESTS, MISSIONS AND OBJECTIVES. Research only, under `BRIEF.md` in this folder: it designs
nothing and recommends nothing. Every entry names the wiki pages it was read from (files of the
scrape `frenkey-derp/scraped_wiki`, folder `pages/`, read as text on 2026-12-02) and, where the
owner's ledger `docs/game-rules.md` speaks of the same thing, the R or E numbers and whether they
agree.

Reading conventions:

- Quotes are the page's own words, in double quotes. Typographic quotes and dashes of the page are
  written in ASCII.
- The scrape drops images. The wiki writes gold, platinum, skill points and some point kinds as an
  icon after a number. Where a number stood beside such an icon, this file writes it as
  `500 [icon]` and says what the page's prose makes of it; where the prose does not say, the unit
  is written as "unit not in the text".
- "The page does not say" means the page read does not say it; nothing is filled from memory.

---------------------------------------------------------------------------------------------------

## Part 1: the inventory

### Q1. Quest (the general mechanic)

- **Pages:** `Quest.html` (also served as `Quests.html` and `Repeatable_quest.html`, which return
  the same text), `Secondary_quest.html`, `Primary_quest.html`, `Quest_Log.html`.
- **What it is:** "Fundamentally, they consist of a series of objectives for the player's character
  to fulfill, and text that both explains the objectives and tells a story. Quests also often create
  spawns associated with the objectives, and sometimes provide transport to zone not accessible
  before or at all otherwise. Completion of all the objectives usually brings a reward."
- **What starts it:**
  - "Quests are almost always gained by talking to friendly NPCs. If they have at least one quest
    available, the quest name is a dialogue option. Selecting this displays a description of the
    quest, the reward, and options for accepting or declining the quest. Declined quests will still
    be available later. If a single quest is the only available option, it will be displayed
    immediately upon talking with the NPC."
  - "A small number of quests are automatically obtained upon reaching certain criteria, such as
    entering a specific zone."
  - Secondary quests "are usually given by NPCs in towns and outposts, but occasionally may be given
    by NPCs you meet in explorable areas."
- **What it reads:**
  - "some quests have formal requirements that must be met before the quest becomes available. A
    common requirement is completion of another quest; this is typical when quests form a chain
    that tells a story arc. Another common requirement is a character native to the campaign,
    usually used for quests meant as tutorials."
  - Secondary quests: "Often, a particular NPC will not have any secondary quests available until
    certain other conditions have been met (i.e. certain map areas unlocked, or quests active)."
  - Hero-required quests read the party: "Some quests in Guild Wars Nightfall, Eye of the North, and
    Beyond require a hero to be present in the party in order to be completed."
  - Hard Mode Only quests "can only be done in Hard Mode".
- **What it changes:**
  - Adds the quest to the character's quest log; "Meeting all objectives will complete the quest. A
    last objective to speak with a specific NPC will be added, and doing so will provide the final
    text of the quest, allowing formal acceptance of the reward. Doing so also removes the quest
    from the log. Completed quests cannot normally be obtained again."
  - "A small number of quests are automatically completed on meeting the final objective."
    Secondary_quest: "A small number of quest rewards are automatically acquired on meeting the
    quest's final objective."
  - Secondary_quest: "When completed, the quest will often be marked as (Completed) in the quest
    log and will direct the player to speak to a specific NPC to receive their reward."
  - The map's population: quests "often create spawns associated with the objectives" (see Q7).
  - Rewards: Q8.
- **Who it belongs to:** the character ("objectives for the player's character to fulfill"; the
  quest log is the character's). Some quests are limited per account: "The quests offered by Zenjal
  can only be completed once per account." and "Wayfarer's Reverie quests and festival quests that
  award a festival hat token ... or miniature token ... can only be completed once per account each
  festival (with an exception)." Whether progress is shared by a party is not stated on these pages;
  what the pages do say about the party is in Q7 and Q37 (a quest "active for any party member"
  changes a dungeon's boss).
- **How long it lasts, what ends it:** until completion and reward, or abandonment. "Quests can be
  abandoned by using the "Abandon" button in the log. This option is only available in towns and
  outposts, not combat areas. The quest can be in any state of completion. Abandoned quests can be
  reacquired the same way they were acquired the first time. A few automatically acquired quests
  cannot ever be abandoned, as there would be no way to regain them." Quest_Log: Abandon "when
  clicked in a town or outpost, will remove a quest and all progress in it from the quest log ...
  If a player wishes to continue with an abandoned quest, the player must visit the quest giver and
  restart the quest from the beginning."
  Festival quests: "completion of them is reset before the festival returns the next year (with an
  exception)."
- **Interactions:**
  - With rewards and quest items: "If you abandon a quest while the request reward dialog is
    offered and you then accept the quest, whatever required Quest Items in your inventory are
    removed, but you do not get the reward."
  - With spawns: "You can Farm quests that have increased spawns by abandoning and reacquiring
    them. A great example is The Siege at Tsumei Village."
  - With travel: solo quests transport the character (Q6); some quests "provide transport to zone
    not accessible before or at all otherwise".
  - With the quest log sections: "In the quest log, quests are grouped based on having something in
    common": Primary Quests; Festival Event Quests ("The NPC which provides these quests will only
    be available during some festivals"); Zaishen Combat Quests ("Available only on certain days.
    Always repeatable."); Zinn's Task Quest ("A special group for Zinn's Task and its three
    subquests."); "Most quests are found in sections named after the zone, region, or subregion they
    primarily take place in."
  - Escort objectives and portals: "When you are required to escort NPCs to a portal, do not enter
    the portal yourself until you are sure the objective has been completed. The NPCs will need to
    reach a certain spot close to the portal while you are still in the zone, and if you run
    through before they do, the quest will not complete. ... Watch your chat window for the quest
    update message, and listen for the chime of a new objective marker being set before
    proceeding."
- **Exceptions and anomalies:** the Bug note on gold (Q8). Repeatable quests "are not marked as
  repeatable in-game."
- **Ledger:** E21 (quests, primary and secondary, spawns, transport, compass marker) agrees and
  quotes the same page. R55 ("A quest affects only the quest log - it never travels the
  character") **disagrees** with the page's "sometimes provide transport" and with solo quests
  ("being transported to another zone alone"); the ledger already records this as C4. E62-E64,
  E66 and E70 (the client's quest messages) are consistent with the page: one log per character,
  an active quest, completion and removal. **E71 disagrees with the wiki** on where Abandon works:
  E71 records the button active in explorables by capture observation; the wiki (`Quest.html`,
  `Secondary_quest.html`, `Quest_Log.html`) says it is "only available in towns and outposts, not
  combat areas". The ledger's line 55 ("Quest placement") and S4 (quest-driven spawn placement)
  touch Q7.

### Q2. Quest giver and quest markers

- **Pages:** `Quest_giver.html`, `Quest.html`, `Compass.html`, `Quest_Log.html`. There is no page
  `Quest_marker` in the scrape (see the end of this file).
- **What it is:** "A quest giver is an NPC who offers one or more quests for you to complete. Most
  quest givers can be identified by a green exclamation point floating above their head. In Eye of
  the North, quests givers for primary repeatable quests have a green banner and quest givers for
  dungeons have a green door. Once a quest is accepted, the quest giver's name and location is
  displayed in the quest log below the objectives." Quest givers are not only NPCs: the Core list
  includes signposts (Zaishen Bounty, Zaishen Combat, Zaishen Mission, Zaishen Vanquish), the
  Eye of the North list includes "Inscription Stone" and "Corpse of Brave Brent Poltroon", the
  Beyond list "Broken Sword", "Embedded Arrowhead", "Shining Blade Cloak", "Tarnished Emblem",
  "Wanted by the Shining Blade".
- **What starts it:** a marker shows over an NPC that has a quest to offer; a destination marker
  shows for the quest selected in the log: Quest_Log "If you click on a quest in your quest log, it
  is activated and an arrow shows you the way."
- **What it reads:** whether the NPC has a quest available to this character (Q1 requirements); the
  quest selected in the log; the distance to the objective (compass range).
- **What it changes (display only):** Quest: "The quest-giver marker appears as an exclamation
  mark. The quest destination (or mid-point) marker appears as an arrow. ... If the quest marker
  is within compass range, it appears as a green star. If the quest marker is outside compass
  range, it appears as a green arrow pointing in its general direction." Compass: "If a quest is
  selected in the quest log, the location of the quest objective will show as a green starburst on
  your compass. If the objective is not within the compass range, a green arrow will appear in the
  general direction of that objective." and "Some quests and missions will also ping the compass
  with specific goal locations (usually in yellow)." "The quest markers float a fixed height above
  the ground."
- **Who it belongs to:** the character's view (the marker follows the quest the character
  selected).
- **How long it lasts:** while the quest is active and selected; the page does not say more.
- **Interactions:** with quest conflicts: "you may experience trouble with missing NPCs, weird NPC
  behavior, missing quest markers, or missing quest triggers" (Q7). Mission starters use a "green
  shield icon" instead (Q26).
- **Exceptions:** "For non-human quest givers, the exclamation point may clip inside the model";
  "Some non-human quest givers are so large that their bodies obscure the markers. Others, such as
  the Asura or the occasional quest-giving object, are far below their markers."
- **Ledger:** E64 (selecting a quest sends `CtoS 20 {id, flag}`, "the flag is 1 only when the client
  holds no marker for it") agrees that the marker belongs to the selected quest. No R rule.

### Q3. Quest log

- **Pages:** `Quest_Log.html`, `Quest.html`.
- **What it is:** "In the Quest Log the player is able to read the quest description, to switch
  between quests (anywhere) and to abandon quests (when in an outpost)." Its parts: "1) Quest
  Category ... (areas- Southern Shiverpeaks, Istan, Kaineng City, etc.)"; "2) Quest. If you click on
  a quest in your quest log, it is activated and an arrow shows you the way."; "3) What to do. This
  is a step-by-step description of the activated quest."; "4) Quest giver. This is the name and the
  location of the Quest giver."; "5) Quest description"; "6) Reward. The reward for completing the
  quest is displayed at the bottom of the quest description."; "7) Abandon".
- **What starts it:** a quest added (Q1). Opened with "L" ("press "L" to bring up your log" also
  for missions, `Mission.html`).
- **What it reads:** the character's active quests.
- **What it changes:** the active (selected) quest; Abandon removes "a quest and all progress in it".
- **Who it belongs to:** the character.
- **How long it lasts:** persistent with the character (quests are kept until completed or
  abandoned; Zaishen and Wanted quests may be kept "for as long as you want", Q14, Q20).
- **Interactions:** Abandon is used to fix spawns: "This can be useful as some quests modify spawn
  locations in explorable areas, and this can sometimes have a negative effect on other aspects,
  such as increasing quantities of foes or removing Nicholas the Traveler." Caps per type: 3 per
  Zaishen type (Q14), 3 Wanted (Q20), 1 Vanguard (Q21).
- **Exceptions:** Zaishen Challenge Quests "with all objectives completed are not indicated with a
  "(Completed)" beside the quest name in the Quest Log" (Bug, `Zaishen_Quest.html`).
- **Ledger:** E62-E64 (the log is one array by quest id with an active id kept apart) agree. E71
  disagrees with the wiki on Abandon in explorables (see Q1).

### Q4. Primary quest

- **Pages:** `Primary_quest.html`, `Quest.html`, `Mission.html`, `List_of_repeatable_quests.html`.
- **What it is:** "Primary quests, along with missions, are designed to advance the storyline of a
  particular campaign to the next step. In most cases, completing primary quests is the only way to
  progress the game since they unlock certain outposts and missions upon completion. Primary quests
  are listed under their own heading in the Quest Log".
- **What starts it / reads / changes:** as Q1; completion unlocks "certain outposts and missions".
  In Nightfall, missions "generally require the completion of primary quests" (`Mission.html`).
- **Who it belongs to:** the character.
- **How long:** until completed; in Eye of the North some primary quests are repeatable:
  "Primary quests in Eye of the North serve the same role as missions do in the other campaigns."
  (`List_of_repeatable_quests.html`, list in Q10).
- **Interactions:** with missions (Q25): "In Eye of the North, the "missions" (in many cases these
  technically are primary quests, but follow a similar structure as a mission) are acquired by
  completing earlier preceding quests, from the Scrying Pool, or merely from entering the quest's
  explorable area."
- **Exceptions:** the page does not say.
- **Ledger:** E21 agrees. R55 says quests come "from an NPC, through a quest chain, or after a
  mission"; the wiki adds "automatically obtained upon reaching certain criteria, such as entering a
  specific zone" and Eye of the North's "merely from entering the quest's explorable area" - an
  addition, not a contradiction.

### Q5. Secondary quest

- **Pages:** `Secondary_quest.html`.
- **What it is:** "A secondary quest, also known as a side quest, is a quest which is optional to
  complete. Secondary quests often have their own storyline, but unlike primary quests, secondary
  quests do not need to be completed to progress a campaign's story line."
- **What starts it:** NPCs in towns and outposts, "occasionally ... NPCs you meet in explorable
  areas".
- **What it reads:** "certain map areas unlocked, or quests active"; chains: "a quest leads through
  to other related quests available only after completing the preceding quest."
- **What it changes:** rewards: "Common rewards given for secondary quests include experience and
  gold, and may also include (but not limited to): Attribute points; Consumables; Crafting
  materials; Heroes; Quest items (to use in subsequent quests); Reward trophies; Skills (see skill
  quests); Title points; Weapons".
- **Who / how long / interactions:** as Q1. "Secondary quests are usually listed under a
  sub-heading in the Quest Log, divided by the region the quests were obtained in."
- **Ledger:** E21 agrees.

### Q6. Quest traits: solo quests, mini-missions, difficulty, Hard Mode Only, hero required, flashback

- **Pages:** `Quest.html`, `Mini-mission.html`, `Hard_mode.html`.
- **What it is:** "Some quests have standardized traits that affect the quest."
  - Solo quests: "These involves being transported to another zone alone, separated from any party
    one was in. Some abilities are disabled during solo quests, such as summoning stones. In later
    campaigns, solo quests are indicated by a [Solo Quest] tag at the start of the quest
    description."
  - Mini-missions: "These quests are similar to missions in that they take place in their own zone
    which lacks resurrection shrines. This is sometimes denoted as an extra objective, but this does
    not mean that there is another task to do." Mini-mission page: "A mini-mission is a quest that,
    like a mission, takes place in its own instance without any Resurrection Shrines; if you wipe,
    your party will be returned to the last visited outpost. Does not include repeatable Eye of the
    North primary quests, which some have Resurrection Shrines."
  - Difficulty: "Some quests of high difficulty have a [Difficulty: Master] tag, or rarely, a
    [Difficulty: Elite] tag. Such quests work like any other quests".
  - Hard Mode Only: "duplicates of regular quests that are redisigned [sic] to be far more
    difficult. ... These quests will have a [Hard Mode Only] tag." Hard_mode: "Hard mode quests can
    only be completed while playing in hard mode." and "Quests that are not specifically designed
    for Hard Mode are still impacted by the above changes. This can drastically increase the
    difficulty of quests, by increasing the quantity and stats of any added quest-related foes."
  - Hero required: "between the dialogue and reward, there will be a Hero required: <hero's name>
    tag."
  - Flashback: "The Memories of Purity quest has a [Flashback Quest] tag".
- **What starts it:** accepting the quest; a solo quest or mini-mission moves the character (solo)
  or the party (mini-mission) into its own instance.
- **What it reads:** the tag; the party's composition (hero required); the mode (Hard Mode Only).
- **What it changes:** location (transport), party membership for solo quests ("separated from any
  party one was in"), which abilities are usable ("summoning stones" disabled).
- **Who it belongs to:** the character (solo) or the party (mini-mission instance).
- **How long, what ends it:** a mini-mission wipe returns the party "to the last visited outpost".
- **The mini-mission list, every row** (Name / Section / Campaign): Annihilator / Festival Event
  Quests / April Fools' Day; Annihilator 2: Searing Day / Festival Event Quests / April Fools' Day;
  The Flight North / Ascalon Quests / Bonus Mission Pack; The Tengu Accords / Shing Jea Island
  Quests / Bonus Mission Pack; The Rise of the White Mantle / Kryta Quests / Bonus Mission Pack; The
  Battle of Jahai / Kourna Quests / Bonus Mission Pack; Kilroy's Punchout Tournament / Far
  Shiverpeaks Quests / Eye of the North; Kilroy Stonekin's Punch-Out Extravaganza! / Far
  Shiverpeaks Quests / Eye of the North; Service: In Defense of the Eye / Far Shiverpeaks Quests /
  Eye of the North; Service: Practice, Dummy / Far Shiverpeaks Quests / Eye of the North; The
  Throwdown in a Norn Town / Far Shiverpeaks Quests / Eye of the North; Attack on Jalis's Camp / Far
  Shiverpeaks Quests / Eye of the North; Cold as Ice / Far Shiverpeaks Quests / Eye of the North;
  The Great Norn Alemoot / Far Shiverpeaks Quests / Eye of the North; Mano a Norn-o / Far
  Shiverpeaks Quests / Eye of the North; Sunspears in Cantha / Kaineng City Quests / Factions;
  Something Wicked This Way Comes / Festival Event Quests / Halloween; Don't Fear the Reapers /
  Festival Event Quests / Halloween; Auspicious Beginnings / Primary Ebon Vanguard Quests / Hearts
  of the North; A Vengeance of Blades / Primary Ebon Vanguard Quests / Hearts of the North; Shadows
  in the Jungle / Primary Ebon Vanguard Quests / Hearts of the North; Rise / Primary Ebon Vanguard
  Quests / Hearts of the North; A Land of Heroes / Primary Quests / Nightfall; Bad Tide Rising /
  Primary Quests / Nightfall; All for One and One for Justice / Kryta Quests / Nightfall; Sunspears
  in Kryta / Kryta Quests / Prophecies; The Battle for Lion's Arch / Kryta Quests / War in Kryta;
  Trial of Zinn / Tarnished Coast Quests / War in Kryta; Cantha Courier Crisis / Kaineng City
  Quests / Winds of Change; Tracking the Corruption / Kaineng City Quests / Winds of Change; Deadly
  Cargo / Shing Jea Island Quests / Winds of Change; The Rescue Attempt / Kaineng City Quests / Winds
  of Change; The Final Confrontation / Kaineng City Quests / Winds of Change; Calling All Thugs /
  Kaineng City Quests / Winds of Change; Ministry of Oppression / Kaineng City Quests / Winds of
  Change; Finding Jinnai / Kaineng City Quests / Winds of Change; A Treaty's a Treaty / Shing Jea
  Island Quests / Winds of Change; A Chance Encounter / Kaineng City Quests / Winds of Change;
  Deactivating P.O.X. / Zinn's Task Quests / Zinn's Task; Deactivating N.O.X. / Zinn's Task Quests /
  Zinn's Task; Deactivating R.O.X. / Zinn's Task Quests / Zinn's Task.
- **Interactions:** chests "will not spawn in areas that require an active quest to enter, e.g. a
  mini-mission" (`Dungeon_Chest.html`); Unclaimed Items appear after mini-mission teleports (Q30).
- **Exceptions:** the Mini-mission page carries "Key elements of this terminology-related article
  are incomplete".
- **Ledger:** R55 (a quest never travels the character) **disagrees** with solo quests and
  mini-missions (C4). R52 (missions return the party to the outpost where initiated) agrees in
  spirit with "returned to the last visited outpost". R17 (party persists across travel) is
  contradicted for solo quests ("separated from any party one was in") - the ledger's R17 allows
  "a script says so".

### Q7. Quest-driven spawns and quest conflicts

- **Pages:** `Quest.html`, `Explorable_area.html`, `Quest_Log.html`, `Nicholas_the_Traveler.html`,
  `Vanquish.html`, `Dungeon.html`, `Wanted_by_the_Shining_Blade.html`, `The_Siege_at_Tsumei_Village.html`.
- **What it is:** an active quest changes what spawns in an explorable area. Explorable_area:
  "Because these areas are instanced, the set of NPCs and monsters may differ from time to time.
  Creature spawns will sometimes be regulated by quests, so going into an explorable area while
  trying to complete a quest may result in a different collection of enemies."
- **What starts it:** entering the area (or a quest step) while the quest is in the log.
- **What it reads:** which quests are active. Dungeon: "Cyndr the Mountain Heart is encountered if
  this quest is active for any party member. Magmus is encountered if this quest is not active."
  and "Khabuus is encountered if Giriff's War is active, Z'him Monns is encountered if Tekk's War is
  active." Tsumei: "You must complete the Sunqua Vale part of the quest first or else the final
  group in Panjiang Peninsula will not spawn."
- **What it changes:** "As some quests modify the type and number of NPCs and enemies that can be
  found in an explorable area"; Vanquish: "Quests often change the type and quantities of enemies in
  any given area, and can heavily change the number of kills required to vanquish an area."
- **Who it belongs to:** the copy of the map, decided by the quests of the party's members ("active
  for any party member", Dungeon).
- **How long:** for the copy; the page does not say whether a quest accepted inside a copy changes
  that copy.
- **Interactions:** "If you have more than one quest that take place in the same area, some of them
  may be mutually exclusive due to incompatible spawn point arrangements." "Sometimes having
  multiple quests for the same area will cause conflicts, instead of one overriding the other. ...
  This is most common with seasonal quests; the festival quests in Shing Jea Island, for example,
  are known to conflict with the region's primary quests. In these cases, one of the quests needs to
  be abandoned before either can be properly completed." Nicholas the Traveler: "The Traveler often
  will not appear if local spawns are affected by active quests and/or quest chains." Wanted:
  "Calamitous will not spawn in Watchtower Coast if the Halloween 2010 quest, Heirlooms of the Mad
  King is active." Vanquish: a vanquish completed before quest spawns are triggered is not undone
  (Q42). Farming: "You can Farm quests that have increased spawns by abandoning and reacquiring
  them"; Tsumei: "If you keep the quest active, the groups of Crimson Skulls can be farmed".
- **Exceptions:** Nicholas the Traveler also fails to spawn because of War in Kryta and Winds of
  Change (storyline state).
- **Ledger:** the "Quest placement" question (line 55) and S4 are open; R29 ("Everything exists
  before a player arrives ... unless a script makes them appear later") agrees with spawns decided
  by the quests present. R31/R73 (new copy on every entry, state wiped) agree with "differ from time
  to time".

### Q8. Quest reward

- **Pages:** `Quest_reward.html`, `Quest.html`, `Secondary_quest.html`, `Skill_point.html`,
  `The_Siege_at_Tsumei_Village.html`.
- **What it is:** "Quests offer a variety of rewards when completed."
- **What starts it:** accepting the reward from the named NPC (Q1), or automatically on the final
  objective for a few quests.
- **What it reads:** the character's campaign ("Each campaign offers two quests which provide 15
  attribute points each. These quests are only available to characters native to the campaign");
  the character's primary and secondary profession for skill rewards (Q9); free inventory slots.
- **What it changes:**
  - "Most quests reward a standard amount of gold and experience, depending on the campaign and the
    location. For example, almost all the quests in Factions given outside Shing Jea Island yield
    3,000 experience and roughly 200 gold."
  - Skill points: "A small number of quests reward a skill point." Skill_point: "14 skill points for
    Prophecies characters, 15 skill points for Factions characters or 13 skill points for Nightfall
    characters can be acquired by completing quests" (its list: Ascalon (pre-Searing): Tithe for
    Ashford Abbey (Prophecies characters only); Shing Jea Island: A Formal Introduction and To Zen
    Daijun (Factions characters only); Kaineng City: Welcome to Cantha (Prophecies or Nightfall
    characters only), Mayhem in the Market (Factions characters only), Battle in the Sewers, Closer
    to the Stars, Journey to Cavalon, Journey to House zu Heltzer, The Count's Daughter, To
    Tahnnakai Temple; Echovald Forest: The Convocation, The Defenders of the Forest, Into the
    Whirlpool; Jade Sea: Stolen Eggs, Journey to the Whirlpool, Taking Back the Palace).
  - Affiliation points: "Allegiance rank points: quests in Factions might provide Luxon or Kurzick
    allegiance points. Promotion rank points: quests in Nightfall might provide Sunspear or
    Lightbringer promotion points. Reputation rank points: quests in Eye of the North might provide
    Asura, Deldrimor, Ebon Vanguard, or Norn reputation points."
  - Attribute points: "two quests which provide 15 attribute points each ... each character can
    earn only 30 attribute points (in addition to those earned by increasing level)."
  - Skills, items ("Hunter's Ale or crafting materials. In certain quests early on, you may obtain
    bags or a belt pouch."), weapons ("whose complete properties have been identified"), reward
    trophies, heroes ("Completing some quests in Nightfall and Eye of the North allows you to recruit
    heroes"). Quest: "Gold and experience are the most common rewards. Others include faction,
    Zaishen Coins, and items." Example (Tsumei): "3,500 Experience; 175 Gold; Monastery Credit".
- **Who it belongs to:** the character who accepts it.
- **How long:** permanent.
- **Interactions:** Death Penalty: "In PvE, gaining 75 experience will remove 1% DP: killing
  enemies ..., completing a vanquish or quest all count." (`Death_Penalty.html`).
- **Exceptions:** Bug: "If your character does not have an inventory slot for a quest reward item,
  the NPC will not give the reward and inform you that an empty inventory slot is required. However,
  the NPC will not take into consideration if your character cannot hold any more gold; i.e. if a
  quest awards 1 [icon] and your character already has 99 [icon] in inventory, the NPC will give
  your character the quest's other rewards, but will award 0 even though your inventory can receive
  999 and the chat window displays "You receive 1,000 gold." This is inconsistent with merchants and
  traders". (The icons are the wiki's platinum/gold marks; the text's own figures are 1, 99, 999 and
  "1,000 gold".) Quest-reward weapons that are rare "will not contribute towards the Wisdom title".
- **Ledger:** E13 (skill points: "quests give 14 (Prophecies) / 15 (Factions) / 13 (Nightfall)")
  agrees. E14 (two attribute quests add 15 each) agrees. E9 and E10 (gold and XP from quests)
  agree. R50 (skills from completing quests) agrees. E69 (the reward frame, one chat line per
  reward row) is consistent with "the chat window displays "You receive 1,000 gold."".

### Q9. Skill quests

- **Pages:** `Skill_quest.html` (section "Quest availability" and its Notes), `Quest_reward.html`.
- **What it is:** "This is a list of all quests that provides skills as reward or part of the quest.
  This list also includes profession changers."
- **What it reads:** campaign of the character ("Tyrian characters only": Ascalon (pre-Searing),
  Ascalon (post-Searing), Northern Shiverpeaks, Northern Kryta (Malaquire's Test, The Ascalon
  Settlement, and The Last Hog only), Crystal Desert (The Misplaced Sword only); "Canthan
  characters only": All Factions skill quests; "Elonian characters only": All Nightfall skill
  quests, except Horde of Darkness; "Available to all": Core: Secondary profession change;
  Prophecies: Northern Kryta (with the Tyrian-only exceptions), Maguuma Jungle, Southern Kryta,
  Crystal Desert (except The Misplaced Sword); Factions: Secondary profession change; Nightfall:
  Horde of Darkness, Secondary profession change; Eye of the North: All skill quests); the
  character's professions: "You must have the relevant primary profession to take on quests marked
  with the red exclamation point, All other quests on this page are available to characters who
  have not yet chosen a secondary profession."
- **What it changes:** "Skills learned from such quests will be replaced by equivalent skills if you
  accept another such quest for a different profession. However, the skills remain unlocked for
  your character: you will have full use of them any time you change your secondary profession
  (including when you first choose one)." "Common quests that list skill rewards for all of a
  campaign's professions will only provide skills for your primary and secondary professions at the
  time of completion ... These quests are not repeatable". Quest_reward: "In Factions and
  Nightfall, skill quests are only offered as part of the earlier, training quests, i.e. only those
  on Shing Jea Island and Istan respectively. Skill quests are available in four Prophecies regions
  after leaving the pre-Searing training area." Eye of the North "offers quests that reward PvE-only
  skills that can be learned by any player-character".
- **Who:** the character. **How long:** permanent.
- **Exceptions:** "Prophecies characters can also learn (and therefore unlock) any skill normally
  available in pre-Searing from Halbrik in Ascalon City."
- **Ledger:** R50 agrees.

### Q10. Repeatable quests

- **Pages:** `List_of_repeatable_quests.html`, `Quest.html`.
- **What it is:** "These are quests that can be retaken after receiving the relevant reward and
  rezoning." Quest: "These quests are offered again by the quest giver NPC after the quest is
  completed. Re-zoning is often required to regain the quest after completing the previous one.
  These quests are not marked as repeatable in-game."
- **What starts / ends it:** as Q1; re-offered after the reward and a rezone. "Some quests are
  specific to an explorable area; they are available upon each visit, but need to be completed
  before exiting the area. They appear in the quest log in a section named after the zone."
  "Rotating quests are only available on certain days. PvE versions can be completed once on each
  day they appear and are not listed here. Rotating PvP quests can be repeated as often as desired."
  "Special event quests are only available during the relevant festival".
- **Who:** the character. **How long:** area-specific ones end when the character leaves the area
  (they "need to be completed before exiting the area").
- **The list, every row** (Quest (type) / given by / given at / preceded by / followed by, as the
  table has them; a blank cell is left out):
  - The Underworld ("area-specific quests in the Underworld, required for completion of the
    area"): Clear the Chamber (S) / Lost Soul / The Labyrinth / followed by Escort of Souls,
    Unwanted Guests and Restoring Grenth's Monuments; Demon Assassin (S) / Reaper of the Twin
    Serpent Mountains / Twin Serpent Mountains / Clear the Chamber; Escort of Souls (S) / Reaper of
    the Labyrinth / The Labyrinth / Clear the Chamber; Imprisoned Spirits (S) / Reaper of the Bone
    Pits / Bone Pits / Clear the Chamber; Restoring Grenth's Monuments (S) / Reaper of the
    Labyrinth / The Labyrinth / Clear the Chamber; Servants of Grenth (S) / Reaper of the Ice Wastes
    / Ice Wastes / Clear the Chamber; Terrorweb Queen (S) / Reaper of the Spawning Pools / Spawning
    Pools / Clear the Chamber; The Four Horsemen (S) / Reaper of the Chaos Planes / Chaos Planes /
    Clear the Chamber; The Nightman Cometh (S) / King Frozenwind / Hall of Judgment / All other
    Underworld quests; Unwanted Guests (S) / Reaper of the Labyrinth / The Labyrinth / Clear the
    Chamber; Wrathful Spirits (S) / Reaper of the Forgotten Vale / Forgotten Vale / Clear the
    Chamber.
  - The Fissure of Woe ("required for completion of the area"): A Gift of Griffons (S) / Wailing
    Lord / The Fissure of Woe / The Wailing Lord; Army of Darkness (S) / Kromril the Eternal / The
    Fissure of Woe; Defend the Temple of War (S) / Eternal Forgemaster / The Fissure of Woe / The
    Eternal Forgemaster / followed by Restore the Temple of War, Khobay the Betrayer, Tower of
    Strength; Khobay the Betrayer (S) / Eternal Forgemaster / The Fissure of Woe / Defend the Temple
    of War; Restore the Temple of War (S) / Eternal Forgemaster / The Fissure of Woe / Defend the
    Temple of War; Slaves of Menzies (S) / Miko the Unchained / Burning Forest; The Eternal
    Forgemaster (S) / Eternal Weaponsmith / The Fissure of Woe / Defend the Temple of War; The Hunt
    (S) / Nimros the Hunter / The Fissure of Woe; The Wailing Lord (S) / Rastigan the Eternal / The
    Fissure of Woe / Tower of Courage / A Gift of Griffons; Tower of Courage (S) / Rastigan the
    Eternal / The Fissure of Woe / The Wailing Lord; Tower of Strength (S) / Eternal Lord Taeres /
    Temple of War / Defend the Temple of War.
  - Zaishen Combat ("Although the Zaishen Combat quests are rotating quests, they can also be
    repeated multiple times on the day they're offered."): Alliance Battles, Codex Arena, Fort
    Aspenwood, Guild versus Guild, Heroes' Ascent, Jade Quarry, Random Arena - each (S) / Zaishen
    Combat / Great Temple of Balthazar.
  - Sorrow's Furnace ("required for completion of Sorrow's Furnace"): Cold One (S) / Krak Flamewhip;
    Fire in the Hole (S) / Krak Flamewhip; Gathering Resources (S) / Krak Flamewhip; Kilroy Stonekin
    (S) / Kilroy Stonekin; Noble Intentions (S) / Orozar Highstone / followed by Noble Intentions
    Plan B; Noble Intentions Plan B (S) / Orozar Highstone / preceded by Noble Intentions; Political
    Ramifications (S) / Tharn Stonerift; Subversive Ideas (S) / Molachev; Summit Slaves (S) / Galen
    Trask; Tasca's Reprise (S) / Marshall Whitman; The Final Assault (S) / Dwarven Prospector /
    Grenth's Footprint / To Sorrow's Furnace; The Forge Heart (S) / Ennis Granitestrider; Unruly
    Slaves (S) / Krak Flamewhip; Unspeakable, Unknowable (S) / High Priest Alkar; Wrenches In The
    Gears (S) / Krak Flamewhip - all given at Sorrow's Furnace unless named.
  - Factions ("area-specific quests in the Echovald Forest and the Jade Sea; historically, they were
    used for farming faction"): Duel of the Houses (S) / Duel Master Vaughn / Drazach Thicket; In the
    Army (Luxon) (S) / Recruiter Lysandra / Maishang Hills; In the Army Now (Kurzick) (S) / Recruiter
    Sigmund / Drazach Thicket; Kurzick Supply Lines (S) / Supplymaster Konrad / Ferndale; Luxon
    Supply Lines (S) / Supplymaster Keleos / Archipelagos; Scout the Coast (S) / Scoutmaster Aerios /
    Mount Qinkai / Sunjiang District; Scouting Ferndale (S) / Forestermaster Vasha / Ferndale;
    Scouting Maishang Hills (S) / Scoutmaster Theron / Maishang Hills; Securing Echovald Forest (S)
    / Scoutmaster Arne / Melandru's Hope; The Jade Arena (S) / Arena Master Portus / Archipelagos.
  - Domain of Anguish ("required for completion of the Domain of Anguish; they are all
    area-specific except for Mallyx the Unyielding"): Breaching the Stygian Veil (S) / Adept of
    Whispers / Stygian Veil / Brood Wars; Brood Wars (S) / Adept of Whispers / Stygian Veil /
    Breaching the Stygian Veil; Deathbringer Company (S) / Voice of Whispers / Ravenheart Gloom / The
    Rifts Between Us; Foundry Breakout (S) / Tekliss / The Foundry of Failed Creations / The Foundry
    of Failed Creations; Mallyx the Unyielding (S) / High Priest Zhellix / Gate of Anguish; The City
    of Torc'qua (S) / Captain Sulahresh / City of Torc'qua; The Foundry of Failed Creations (S) /
    Captain Jerazh / The Foundry of Failed Creations / Foundry Breakout; The Rifts Between Us (S) /
    Warden of Whispers / Ravenheart Gloom / To the Rescue! / Deathbringer Company; To the Rescue! (S)
    / Voice of Whispers / Ravenheart Gloom / The Rifts Between Us.
  - Nightfall, Other: Insatiable Appetite (S) / Chuno / Marga Coast / Feeding Frenzy.
  - Eye of the North, repeatable primary quests ("Primary quests in Eye of the North serve the same
    role as missions do in the other campaigns."): A Gate Too Far (P) / Olaf Olafson / Olafstead /
    Vision of the Raven Spirit / Shadows in the Night, The Great Norn Alemoot; A Time for Heroes (P)
    / High Priest Alkar / Central Transfer Chamber / Destruction's Depths; Against the Charr (P) /
    Vanguard Helmet / Grothmar Wardowns / Search for the Ebon Vanguard / The Dawn of Rebellion;
    Assault on the Stronghold (P) / Roan Fierceheart / Dalada Uplands / What Must Be Done / Be Very,
    Very Quiet..., Falling Out; Blood Washes Blood (P) / Bear Spirit / Jaga Moraine / Flames of the
    Bear Spirit / A Hunter's Pride; Curse of the Nornbear (P) / Sif Shadowhunter / Sifhalla /
    Tracking the Nornbear / Flames of the Bear Spirit, Vision of the Raven Spirit, Leader of the
    Pack, Truthseeker; Destruction's Depths (P) / Jalis Ironhammer / Battledepths / Heart of the
    Shiverpeaks / A Time for Heroes; Finding the Bloodstone (P) / Inscription Stone / Sparkfly Swamp
    / Finding Gadd / Crystal Method, The Arrow's Point, The Blade's Essence; Genius Operated Living
    Enchanted Manifestation (P) / Mamp / Rata Sum / A Little Help; The Beginning of the End (P) /
    Automatically / Beneath Lion's Arch or Tunnels Below Cantha or Caverns Below Kamadan / What Lies
    Beneath or I Feel the Earth Move Under Cantha's Feet or Hole of Istan / Against the Destroyers;
    The Elusive Golemancer (P) / Blimm / Magus Stones / Lab Space / Little Workshop of Horrors, O
    Brave New World; Warband of Brothers (P) / Gron Fierceclaw / Doomlore Shrine / The Dawn of
    Rebellion / What Must Be Done.
  - Eye of the North, dungeon quests ("Each of these quests lead players into a dungeon and are
    usually required to unlock the entire area."): Cold Vengeance (S) / Latham / Jaga Moraine;
    Crystal Method (S) / Saerin / Gadd's Encampment / Finding the Bloodstone; Defending the Breach
    (S) / Olrun Olafdottir / Varajar Fells / A Gate Too Far; Dredging the Depths (S) / Molenin /
    Umbral Grotto; Giriff's War (S) / Giriff / Sparkfly Swamp; Kathandrax's Crusher (S) / Swithin
    Nye / Sacnoth Valley; Kilroy Stonekin's Punch-Out Extravaganza! (S) / Kilroy Stonekin / Gunnar's
    Hold / Punch the Clown / The Throwdown in a Norn Town; Little Workshop of Horrors (S) / Blimm /
    Rata Sum / The Elusive Golemancer; Lost Souls (S) / Crewmember Shandra / Arbor Bay; Lost
    Treasure of King Hundar (S) / Koris Deeprunner / Umbral Grotto / Deeprunner's Map; Scrambled
    Reinforcements (S) / Commander Hixx / Magus Stones; Tekks's War (S) / Tekks / Sparkfly Swamp;
    Temple of the Damned (S) / Gron Fierceclaw / Doomlore Shrine; The Anvil of Dragrimmar (S) /
    Outrunner Remlok / Drakkar Lake; The Last Hierophant (S) / Veth the Storyteller / Slavers'
    Exile; The Misanthropic Jotun Principle (S) / Einarr Frostcleft / Bjora Marches; Veiled Threat
    (S) / Gron Fierceclaw / Doomlore Shrine; Watch it Jiggle (S) / Seer Fiercereign / Dalada Uplands
    / What Must Be Done.
  - Eye of the North, other: Final Round, Championship Edition: Fight! (S) / Magni the Bison /
    Gunnar's Hold / Round 5: Fight!; Kilroy's Punchout Tournament (S) / Kilroy Stonekin / Gunnar's
    Hold / The Throwdown in a Norn Town; Round 1: Fight! (S) / Magni the Bison / Gunnar's Hold /
    followed by Round 2: Fight!; Round 2: Fight! (S) / Magni the Bison / Gunnar's Hold / Round 1:
    Fight! / Round 3: Fight!; Round 3: Fight! (S) / ... / Round 2 / Round 4; Round 4: Fight! (S) /
    ... / Round 3 / Round 5; Round 5: Fight! (S) / ... / Round 4 / Final Round: Fight! (see notes),
    Final Round, Championship Edition: Fight!; Snowball Dominance / Festival / Casey Carpenter / Eye
    of the North / Charr-broiled Plans; Special Ops: Dragon's Gullet (S) / Captain Langmar /
    Grothmar Wardowns / The Missing Vanguard; Special Ops: Flame Temple Corridor (S) / Captain
    Langmar / Grothmar Wardowns / The Missing Vanguard; Special Ops: Grendich Courthouse (S) /
    Captain Langmar / Grothmar Wardowns / The Missing Vanguard; Straight to the Heart / Festival /
    Rift Warden / Lion's Arch or Kamadan, Jewel of Istan; The Strength of Snow / Festival / Rift
    Warden / Lion's Arch or Kamadan, Jewel of Istan.
  - Beyond ("part of the Hearts of the North storyline"): A Vengeance of Blades (P) / Automatically
    obtained / Hall of Monuments / The Tarnished Emblem / The Broken Sword; Auspicious Beginnings (P)
    / Scrying Pool / Hall of Monuments / The Arrowhead / The Tarnished Emblem; Rise (P) /
    Automatically obtained / Hall of Monuments / The Mantle's Guise / Reunion; Shadows in the Jungle
    (P) / Automatically obtained / Hall of Monuments / The Broken Sword / The Mantle's Guise.
  - Festival ("only available during their respective festival event"): Annihilator / Corporal
    Bane / Embark Beach; Annihilator 2: Searing Day / Corporal Bane / Embark Beach; Every Bit Helps /
    Mad King's Steward / Lion's Arch or Kamadan, Jewel of Istan / Stemming the Skeletal Tide; Evil
    Residents Code: Harmonica / The Countess of Hakewood / Lion's Arch / Evil Residents; Fighting in
    a Winter Wonderland / Priestess of Melandru / Lion's Arch or Kamadan, Jewel of Istan; In
    Grenth's Defense / Rift Warden / Lion's Arch or Kamadan, Jewel of Istan; Pilgrimage to the Hall
    of Heroes / Anzhaer, Hammer of Balthazar / Heroes' Ascent; Snowball Dominance / Casey Carpenter /
    Eye of the North / Charr-broiled Plans; Straight to the Heart / Rift Warden; The Strength of
    Snow / Rift Warden; You're a Mean One, Mr. Grenth / Rift Warden / Lion's Arch or Kamadan, Jewel
    of Istan.
- **Ledger:** no R or E number speaks of repeatable quests.

### Q11. Quest item

- **Pages:** `Quest_item.html` (also `Quest_items.html` met), `Dungeon_Chest.html`.
- **What it is:** "Quest items are a type of item used in missions and quests to fulfill some
  objective. They are white and have the words "Quest item" in their description. They occupy one
  slot in the inventory and cannot be salvaged or used in any other way. They can be destroyed using
  the bin in the character's inventory. They are worth 0 gold so they cannot be sold to NPC traders,
  though they can be traded to other players."
- **What starts it:** "Most quest items are obtainable when the associated quest is active. They may
  be given out by the quest giver when the quest is accepted, dropped from an enemy that is killed,
  or retrieved from a specific NPC or interactive object. Occasionally, you can get quest items even
  if you don't have the associated quest." Quest chests: "When the chest is opened it (typically)
  drops sufficient quest items for the party to each have the necessary quest item to complete the
  quest." (examples: Corsair Chest, Plains of Jarin, "Only appears when this quest is active.")
- **What it reads:** whether the associated quest is active.
- **What it changes:** an inventory slot; turned in, it is removed ("whatever required Quest Items
  in your inventory are removed", Q1).
- **Who:** the character holding it (tradeable to other players).
- **How long:** until turned in or destroyed.
- **Exceptions:** "Some quests involve trophies, untyped items, and/or bundles. These are not quest
  items in the technical sense, but are listed as such on the wiki." Anomaly: "Kilnn Testibrie's
  armor pieces have a value of 5 [icon] and can be sold to merchants." Dungeon and Boss Keys are
  quest items that take no slot (Q38).
- **Ledger:** E51 (the client refuses to drop an item whose flag bit `0x100` is set) - not about
  quest items by name; no ledger number names quest items.

### Q12. Bundle carried for a quest

- **Pages:** `Bundle.html`.
- **What it is:** "A bundle is a large object that a character holds in both hands. Bundles are
  found in both PvP and PvE, in one or more of the following situations: As needed to complete a
  quest or mission objective. Providing a bonus while being carried or an effect when they are
  dropped. As result of casting an item spell".
- **What starts it:** picking it up (or an item spell).
- **What it reads:** the page does not say for quest bundles.
- **What it changes:** "Your weapons are disabled: you cannot use them to attack (nor use attack
  skills) and you do not gain any of their benefits. ... You can only hold one bundle at a time.
  Some bundles (not item spells) reduce movement speed."
- **Who:** the character holding it.
- **How long, what ends it:** "Pressing the Drop Item button. Pressing the target lock button on the
  Hero Panel. Switching between weapon sets. Picking up another bundle or casting another item
  spell. Shadow stepping. The bundle is dropped before, not after, the step." Involuntarily: "When
  the item spell's duration expires. After dying. When entering another zone." "Many bundles,
  including all those generated by item spells, are destroyed when dropped".
- **Interactions:** with skills: "A bundle can be associated with up to two skills: one affecting
  the character who carries the bundle and one affecting targets in an area of effect around the
  bundle when it is dropped."
- **Ledger:** none.

### Q13. Zaishen Challenge Quests (the four daily types)

- **Pages:** `Zaishen_Quest.html` (= `Zaishen_Challenge_Quests` content), `Zaishen_Mission.html`,
  `Zaishen_Bounty.html`, `Zaishen_Vanquish.html`, `Zaishen_Combat.html`, `Zehnchu.html`,
  `Copper_Zaishen_Coin.html`, `Daily_activities.html`, `Daily.html`, `Quest_giver.html`.
- **What it is:** "Zaishen Challenge Quests are quests that are given out daily at 16:00 UTC (8:00
  AM Pacific Standard Time) at Embark Beach or Great Temple of Balthazar. There are four different
  types of quests available: Mission, Bounty, Vanquish, and Combat; and all quests give rewards that
  include Zaishen Coins, Experience, Gold, and Faction rewards." Each type is posted by a signpost
  NPC ("Type: Signpost; Service: Quest giver; Level(s): 24").
- **What starts it:** speaking to the signpost: "Click the signs to read the quest details and
  accept the challenge." Dialogue options on each quest: "Accept: "I can do that!"", "Decline: "No,
  I'm way too busy today."", "Ask: ...".
- **What it reads:**
  - the day: "The Zaishen Challenge Quests are available for one day according to a set rotation:
    Mission quests repeat every 69 days, Bounty quests every 66 days, Vanquish quests every 136
    days, and Combat quests follow a 28-day rotation."
  - the count already held: "Each character is limited to 3 active quests per challenge type."
  - whether the character already holds that quest: "You can keep any quest for as long as you want
    before doing it, but you will not be able to take it again until completing it."
  - whether the character is a PvP character (Mission and Bounty signposts): "The signpost speaks
    of far off lands which you have no interest in as a PvP Character." [sic]
- **What it changes:** a quest in the log; rewards from Zehnchu (Q18). "The different objectives in
  all quests can be fulfilled separately and in any frame of time. That means, for example: You can
  complete the Zaishen Mission quest itself in Hard mode and fulfill the bonus objectives in Normal
  mode. You can take as much time and as many rounds as you need to complete the bonus objectives of
  the Zaishen Combat quests."
- **Who it belongs to:** the character (limit "per character"; the rotation is world-wide).
- **How long, what ends it:** held until completed; "If you keep a Zaishen Mission, Bounty or
  Vanquish quest for the whole rotation and complete it on the day it repeats, it will not be offered
  again on that day." "Zaishen Combat quests can be repeated on the same day."
- **Interactions:** weekly bonuses: "You will get the expected benefits for turning in Zaishen
  Mission, Bounty, and Vanquish quests during certain weekly bonuses: double Sunspear and
  Lightbringer points during Elonian Support and double Eye of the North reputation points during
  Northern Support." "Consider completing Zaishen Mission, Bounty, and Vanquish quests before their
  corresponding double Copper Zaishen Coins weekly bonus and waiting until that week to turn them
  in." (the bonus applies at turn-in; table in Q23).
- **The overview table, every row the page holds** (Date / Zaishen Mission / Zaishen Bounty /
  Zaishen Combat / Zaishen Vanquish / Single reward (Copper Zaishen Coins)): 17 November 2025 /
  Sunjiang District / Murakai, Lady of the Night / Jade Quarry / Zehlon Reach / 150 + 140 + 105 + 50
  = 445; 18 November 2025 / Elona Reach / Rand Stormweaver / Random Arena / Tangle Root / 100 + 140
  + 105 + 150 = 495; 19 November 2025 / Gate of Pain / Verata / Fort Aspenwood / Silverwood / 150 +
  70 + 105 + 150 = 475; 20 November 2025 / Blood Washes Blood / Droajam, Mage of the Sands / Heroes'
  Ascent / Zen Daijun / 105 + 70 + 350 + 150 = 675; 21 November 2025 / Bloodstone Fen / Royen
  Beastkeeper / Alliance Battles / The Arid Sea / 100 + 70 + 175 + 150 = 495; 22 November 2025 /
  Jennur's Horde / Eldritch Ettin / Guild Versus Guild / Nahpui Quarter / 150 + 140 + 350 + 150 =
  790; 23 November 2025 / Gyala Hatchery / Vengeful Aatxe / Codex Arena / Skyward Reach / 150 + 140 +
  175 + 150 = 615; 24 November 2025 / Abaddon's Gate / Fronis Irontoe / Random Arena / The Scar /
  150 + 70 + 105 + 250 = 575; 25 November 2025 / The Frost Gate / Urgoz / Fort Aspenwood / The Black
  Curtain / 74 + 210 + 105 + 150 = 539; 26 November 2025 / Augury Rock / Fenrir / Alliance Battles /
  Panjiang Peninsula / 100 + 70 + 175 + 150 = 495; 27 November 2025 / Grand Court of Sebelkeh /
  Selvetarm / Jade Quarry / Snake Dance / 150 + 140 + 105 + 250 = 645; 28 November 2025 / Ice Caves
  of Sorrow / Mohby Windbeak / Codex Arena / Traveler's Vale / 150 + 70 + 175 + 150 = 545; 29
  November 2025 / Raisu Palace / Charged Blackness / Heroes' Ascent / The Breach / 150 + 140 + 350 +
  150 = 790. "The listed rewards are those you will get when you do the quests once with all bonus
  objectives."
- **Exceptions:** Bug: "A character will lose the opportunity to take a quest the next time it
  appears in the rotation if after accepting the quest reward and before the next time that quest
  appears in the rotation that character does not change districts, zone. This bug does not affect
  Zaishen Combat quests." Bug: "Zaishen Challenge Quests with all objectives completed are not
  indicated with a "(Completed)" beside the quest name in the Quest Log. The chat window does not
  display the usual "You receive <number> gold." message after accepting the reward for a Zaishen
  Challenge Quest." Bug: auto-running between the three signposts.
- **Ledger:** no R or E number speaks of daily quests.

### Q14. Zaishen Mission

- **Pages:** `Zaishen_Mission.html`, `The_Great_Northern_Wall_(Zaishen_quest).html`, `Zaishen_Quest.html`.
- **What it is:** a signpost "that offers a different daily Zaishen Challenge Quest for gold, title
  points, experience, and Copper Zaishen Coins. You can get the quest rewards from Zehnchu at the
  Great Temple of Balthazar or Embark Beach." Locations: Embark Beach, Great Temple of Balthazar.
- **What starts it:** talking to the signpost. Dialogue: "This is the signpost where Zaishen Mission
  quests are posted."; none left: "There are no more quests available here today, but other signs
  may have more postings from the Zaishen."; at the cap: "The Zaishen only allow 3 missions to be
  undertaken at one time."
- **What it reads / changes (example quest, The Great Northern Wall):** objectives "Scout the enemy
  territory north of the Great Northern Wall and assess the strength of the Charr army. *BONUS* Find
  and return the four pieces of Kilnn Testibrie's armor to his tomb. *BONUS* Complete the mission in
  Hard Mode. See Zehnchu [Zaishen Challenge] for your reward." Reward: "1,000 Experience; 250 Gold;
  Complete the Base Objective for 15 Zaishen Copper Coins. Complete the first *BONUS* Objective for
  an additional 22 Zaishen Copper Coins. Complete the second *BONUS* Objective for an additional 37
  Zaishen Copper Coins."
- **Notes:** "The bonus/master reward objective is separate from the Hard mode objective, which means
  you can complete the bonus/master reward in Normal mode and complete the mission without the
  bonus/master reward objective in Hard mode and still gain both bonus objectives for the quest."
- **Who / how long:** the character; as Q13. Bug: rotation re-offer lost unless the character
  "change districts, zone, or log out of the account and log back in. 1: Switching to the character
  selection screen won't count."
- **Ledger:** none.

### Q15. Zaishen Bounty

- **Pages:** `Zaishen_Bounty.html`, `Khabuus_(Zaishen_quest).html`.
- **What it is:** as Q14, for killing a named boss. At the cap: "Zaishen bounties are limited to 3
  at one time." Ask: "This despicable villain still stalks the land, preying on the innocent. ..."
- **Example (Khabuus):** objectives "Kill Khabuus in Bogroot Growths. *BONUS* Kill Khabuus in Hard
  Mode." Reward: "10,000 Experience; 1,500 Gold; 2,500 Asura reputation points; Complete the Base
  Objective for 40 Zaishen Copper Coins. Complete the *BONUS* Objective for an additional 100
  Zaishen Copper Coins." Note: "The Bogroot Chest will not appear, and this quest will not update,
  until Khabuus and the two Ophil allies with him are defeated."
- **What starts it:** a named foe dies (with its escort, in the example).
- **Ledger:** none.

### Q16. Zaishen Vanquish

- **Pages:** `Zaishen_Vanquish.html`, `Wajjun_Bazaar_(Zaishen_vanquish).html`.
- **What it is:** as Q14, for vanquishing an area (Q42). Locations: Embark Beach. "Zaishen Vanquish
  quests were added in the March 3, 2011 update."
- **Example (Wajjun Bazaar):** objective "Clear the Wajjun Bazaar in Kaineng City of all enemies in
  hard mode." Reward "10,000 Experience; 1,500 Gold; Complete the Base Objective for 150 Zaishen
  Copper Coins."
- **What it reads:** the vanquish of the named area in hard mode.
- **Exceptions:** Anomaly: "When a character already has 3 Zaishen Vanquish quests, the signpost will
  respond with the same dialogue as if the character had asked about a quest". "Vanquishing an
  explorable area in Vabbi awards Lightbringer Points; however, the corresponding Zaishen Vanquish
  quest awards Sunspear Promotion Points." Trivia: "With 136 total areas to vanquish ... 54 areas
  for Prophecies, 34 for Nightfall, 33 for Factions. The remaining 15 areas will contribute 225
  points toward the Master of the North title."
- **Ledger:** E174 (54 / 33 / 34 areas) agrees.

### Q17. Zaishen Combat

- **Pages:** `Zaishen_Combat.html`, `Zaishen_Quest.html`.
- **What it is:** a signpost (Great Temple of Balthazar only) "that offers a different daily Zaishen
  Challenge Quest for gold, faction, experience, and Copper Zaishen Coins." "Unlike the other Zaishen
  Challenge Quests, Zaishen Combat quests can be repeated on the same day." At the cap: "Zaishen
  battle assignments are limited to 3 at one time."
- **What starts / completes it:** victories in PvP formats ("Rewards victory in various forms of
  Player vs Player play", `Quest.html`).
- **The reward table, every row** (Name / Gold / Faction / Campaign / Copper Zaishen Coins: Base /
  1st bonus / 2nd bonus / Total): Alliance Battles / 1,000 / 7,500 Imperial / Factions / 25 / 50 /
  100 / 175; Codex Arena / 1,000 / 6,000 Balthazar / Core / 25 / 50 / 100 / 175; Fort Aspenwood /
  500 / 5,000 Imperial / Factions / 15 / 30 / 60 / 105; Guild Versus Guild / 1,500 / 9,000
  Balthazar / Core / 50 / 100 / 200 / 350; Heroes' Ascent / 1,500 / 9,000 Balthazar / Core / 50 /
  100 / 200 / 350; Jade Quarry / 500 / 5,000 Imperial / Factions / 15 / 30 / 60 / 105; Random
  Arena / 500 / 3,000 Balthazar / Core / 15 / 30 / 60 / 105.
- **Ledger:** R41 (PvP is last) - context only.

### Q18. Zehnchu (reward giver) and Copper Zaishen Coins

- **Pages:** `Zehnchu.html`, `Copper_Zaishen_Coin.html`.
- **What it is:** "Zehnchu gives rewards for completed Zaishen Challenge Quests." Locations: Embark
  Beach, Great Temple of Balthazar. Reward dialogue: "Excellent work! The Zaishen admire your
  dedication." Zehnchu on rewards: "each challenge offers notoriety, experiential, and monetary
  rewards based on varying degrees of difficulty. The exact amounts depend on several factors."
- **Copper Zaishen Coin:** "Rarity: Special; Type: Reward trophy; Value: Can't be sold; Stackable:
  Yes". "part of the reward of Zaishen Challenge Quests and can be used for different goals, such as
  unlocking pet tiers in the Zaishen Menagerie." Also "Random drop from Zaishen Strongboxes" and
  "Expert salvaged from Silver Zaishen Coins". "1 Gold Zaishen Coin costs 500 [icon] and 150 [icon]."
- **Who:** the character turning the quest in.
- **Ledger:** none.

### Q19. Wanted by the Shining Blade

- **Pages:** `Wanted_by_the_Shining_Blade.html` (= `Wanted.html`).
- **What it is:** a signpost in Lion's Arch Keep (Guild Wars Beyond, War in Kryta) "that offers a
  quest for gold, experience, and War Supplies. You can get the quest rewards from Princess Salma in
  Lion's Arch Keep."
- **What starts it:** talking to the signpost; "you must have witnessed dialogue 4 of the War in
  Kryta dialogues in the Shining Blade Camp, which, in turn, requires attending the Trial of Zinn."
- **What it reads:** "A character can only have 3 of these quests at a time." (dialogue "Shining
  Blade bounties are limited to 3 at one time."); "You cannot take a quest if you already have that
  quest in your log."; the day of the rotation ("change daily at 16:00 UTC").
- **What it changes, every row:**
  - Inquisitor bounties ("always available, non-repeatable, and are required for parts of the War
    in Kryta storyline"; Bounty / Location / Gold / War Supplies NM / HM): Inquisitor Bauer /
    Scoundrel's Rise / 1000 / 20 / 30; Inquisitor Lashona / North Kryta Province / 1000 / 20 / 30;
    Inquisitor Lovisa / Watchtower Coast / 1000 / 20 / 30; "Total 1: 3 [icon] 0 [icon] / 60 / 90".
    "1These are the rewards you will get when you complete the Bounties. War supply values represent
    the total war supplies gained for normal mode completion and hard mode completion respectively."
  - Rotating quests (# / Bounty / Location / Gold / NM / HM): 1 Insatiable Vakar / North Kryta
    Province / 500 / 7 / 10; 2 Amalek the Unmerciful / Watchtower Coast / 750 / 10 / 15; 3 Carnak the
    Hungry / The Black Curtain / 500 / 7 / 10; 4 Valis the Rampant / Twin Serpent Lakes / 250 / 3 /
    4; 5 Cerris / Nebo Terrace / 750 / 10 / 15; 6 Sarnia the Red-Handed / North Kryta Province / 250
    / 3 / 4; 7 Destor the Truth Seeker / Kessex Peak / 750 / 10 / 15; 8 Selenas the Blunt / Twin
    Serpent Lakes / 250 / 3 / 4; 9 Justiciar Amilyn / Kessex Peak / 750 / 10 / 15; 10 Maximilian the
    Meticulous / Nebo Terrace / 250 / 3 / 4; 11 Joh the Hostile / Scoundrel's Rise / 250 / 3 / 4; 12
    Barthimus the Provident / Cursed Lands / 750 / 10 / 15; 13 Calamitous / Watchtower Coast / 750 /
    10 / 15; 14 Greves the Overbearing / The Black Curtain / 500 / 7 / 10; 15 Lev the Condemned /
    North Kryta Province / 250 / 3 / 4; 16 Justiciar Marron / Kessex Peak / 750 / 10 / 15; 17
    Justiciar Kasandra / D'Alessio Seaboard / 1000 / 15 / 22; 18 Vess the Disputant / Divinity Coast
    / 750 / 10 / 15; 19 Justiciar Kimii / Riverside Province / 1000 / 15 / 22; 20 Zaln the Jaded /
    D'Alessio Seaboard / 750 / 10 / 15; 21 Justiciar Sevaan / Divinity Coast / 1000 / 15 / 22;
    "Total per cycle 2: 12 [icon] 750 [icon] / 174 / 255". "2These are the rewards you will get when
    you complete each of the bounties once."
- **Who:** the character. **How long:** held until done; "If you keep a bounty quest for the whole
  cycle and complete it on the day it repeats, it will not be offered again on that day." "Each
  bounty always becomes available on the same day of the week, because there are 21 total bounties,
  which is divisible by 7."
- **Interactions:** other quests prevent the target from spawning (Q7). Bug: accepting the reward of
  The Battle for Lion's Arch early marks The War in Kryta complete and can prevent the inquisitor
  Wanted quests.
- **Ledger:** none.

### Q20. Vanguard quests (Lieutenant Langmar, pre-Searing)

- **Pages:** `Vanguard_quest.html` (serves the Lieutenant Langmar page).
- **What it is:** "Lieutenant Samantha Langmar ... offers daily Vanguard Quests." Location: Ascalon
  City (pre-Searing). "Quests change at 16:01 UTC (8:01 AM Pacific Standard Time)." The nine, in
  rotation: Vanguard Annihilation: Bandits; Vanguard Bounty: Utini Wupwup; Vanguard Rescue: Save the
  Ascalonian Noble; Vanguard Annihilation: Undead; Vanguard Bounty: Blazefiend Griefblade; Vanguard
  Rescue: Farmer Hamnet; Vanguard Annihilation: Charr; Vanguard Bounty: Countess Nadya; Vanguard
  Rescue: Footman Tate.
- **What it reads:** "Langmar offers a rotating cycle of nine daily quests to characters that are at
  least level 10." "A character may only have one Vanguard Quest active at a time." "If a quest is
  left in the quest log until Langmar offers it again, she will not offer it to that character that
  day, even if the previous version is handed in." Dialogue when not eligible: "After you have some
  more experience under your belt, I may have some tasks for you."; while one is active: "you still
  have not completed the last assignment I gave you."
- **What it changes:** "Each quest awards 1,000 experience and 50 gold." "Characters with an active
  Vanguard Quest in their Quest Log will receive an armor boost while in any explorable area. Those
  traveling with quest takers will not have the bonus." Spawns Vanguard foes: "Their level is
  determined by the party member with the lowest level. If a party member is lower than level 10,
  they do not spawn at all. They do not drop any loot, even during special events. If you level up
  to level 14 or 17 while in an explorable area, you will have to rezone to spawn the higher-level
  foes."
- **Who:** the character (the armor boost is the quest taker's only); the foes are spawned into the
  party's copy.
- **How long:** "All quest objectives must be completed within the same instance; partial completion
  progress is not stored." "Vanguard Bounty targets keep their location if you rezone."
- **Exceptions:** the rotation-skip Bug, as Q13, with "switching characters, or logging out and back
  in, will not work if you do not return to your pre-searing character before the quest resets."
  "There is at least one Vanguard Quest for every pre-Searing explorable area except Lakeside
  County."
- **Ledger:** R73/R32 (every entry is a new copy, everything reset) agree with "partial completion
  progress is not stored". "Bounty targets keep their location if you rezone" is a fact the ledger
  does not hold.

### Q21. Nicholas the Traveler (weekly collector)

- **Pages:** `Nicholas_the_Traveler.html` (also `.1`), `Daily_activities.html`.
- **What it is:** "Nicholas the Traveler provides Gifts of the Traveler in exchange for various
  items to those that can find him. His location and requested item changes weekly, which occurs at
  15:00 UTC (7:00 AM Pacific Standard Time) on Monday." Service: Collector, not a quest giver.
- **What starts it:** talking to him in the explorable area he is in that week.
- **What it reads:** the count of the requested item carried; the account's gifts this week: "Each
  account is limited to 5 Gifts of the Traveler per week at each location; this resets every week on
  Monday, at the same time he moves."
- **What it changes:** "(You receive 1...5 Gifts of the Traveler.)"; the example week: "collecting 2
  Dessicated Hydra Claws per gift".
- **Who:** the account (the 5-gift limit).
- **How long:** a week.
- **Interactions:** quest spawns (Q7): "Active quests can alter spawns in the area. To fix this,
  complete or abandon the local quests before returning." War in Kryta and Winds of Change also
  remove him. "If you enter an area before Nick's scheduled move time, but do not reach him until
  afterward, Nick will not speak to you at all."
- **Ledger:** none.

### Q22. Nicholas Sandford (daily pre-Searing collector)

- **Pages:** `Nicholas_Sandford.html` (also `.1`).
- **What it is:** "a hunter who gives 1 Gift of the Huntsman in exchange for 5 trophies. The items
  he collects change daily at 07:00 UTC (11:00 PM Pacific Standard Time)." Location: Regent Valley
  (pre-Searing).
- **What it reads:** "There is a limit of five gifts per account per day. This limit is reset daily
  when the collected item changes. Any gifts received by any character on the account reduces the
  gift limit of all characters on the account."
- **What it changes:** "(You receive 1...5 Gifts of the Huntsman.)"; "Once you have exchanged 25 of
  an item, he says: Thank you, <character name>. May our paths cross again soon!"
- **Who:** the account. **How long:** a day.
- **Exceptions:** Bug: "On very rare occasions, Nick will offer zero to four gifts (rather than the
  usual five)." "He functions as a collector, although his location is not marked on the mission
  map".
- **Ledger:** E17/E219 (a collector exchanges a specific trophy in a specific number) agree.

### Q23. Weekly bonuses (as they change quest, mission and vanquish rewards)

- **Pages:** `Weekly_bonuses.html`.
- **What it is:** "A PvE and PvP weekly bonus occur at the same time. Weekly bonuses change on Mondays
  at 15:00 GMT/UTC (7:00 AM Pacific Standard Time)."
- **The PvE rotation, every row** (order / name / description): 1 Extra Luck Bonus / Keys and
  lockpicks drop at four times the usual rate and double Lucky and Unlucky title points; 2 Elonian
  Support Bonus / Double Sunspear and Lightbringer points; 3 Zaishen Bounty Bonus / Double copper
  Zaishen Coin rewards for Zaishen bounties; 4 Factions Elite Bonus / The Deep and Urgoz's Warren can
  be entered from Kaineng Center; 5 Northern Support Bonus / Double Asura, Deldrimor, Ebon Vanguard,
  or Norn reputation points; 6 Zaishen Mission Bonus / Double copper Zaishen Coin rewards for Zaishen
  missions; 7 Pantheon Bonus / Free passage to the Underworld and the Fissure of Woe; 8 Faction
  Support Bonus* / Double Kurzick and Luxon title track points for exchanging faction; 9 Zaishen
  Vanquishing Bonus / Double copper Zaishen Coin rewards for Zaishen vanquishes.
- **The PvP rotation, every row:** 1 Random Arenas Bonus / Double Balthazar faction and Gladiator
  title points in Random Arenas; 2 Guild Versus Guild Bonus / Double Balthazar faction and Champion
  title points in GvG; 3 Competitive Mission Bonus / Double Balthazar and Imperial faction in the
  Jade Quarry and Fort Aspenwood; 4 Heroes' Ascent Bonus / Double Balthazar faction and Hero title
  points in Heroes' Ascent; 5 Codex Arena Bonus / Double Balthazar faction and Codex title points in
  Codex Arena; 6 Alliance Battle Bonus / Double Balthazar and Imperial faction in Alliance Battles.
- **Who:** world-wide. **Interactions:** Q13, Q42 ("Specific weekly bonuses can increase these
  rewards"). Notes: during Wayfarer's Reverie four PvE bonuses are active at once; Bug: completed
  books during the support bonuses "will sometimes award double points" despite the announcement.
- **Ledger:** none.

### Q24. Mission (general)

- **Pages:** `Mission.html` (= `Missions.html`), `Explorable_area.html`, `Instance.html`,
  `Party_wipe.html`.
- **What it is:** "Missions are special zones of Guild Wars that have built-in objectives." Tablet of
  Wisdom: "Missions are typically more difficult and time-consuming than quests, and they do not have
  resurrection shrines. Should your entire party die while in a mission, you will fail that mission
  and be returned to the mission's outpost or town." Four categories: "Cooperative Missions move the
  character through the storyline. Parties may include heroes, henchmen, or other players, except for
  a few solo missions; a specific hero is required for almost every Nightfall mission. Competitive
  Missions are battles between Luxon and Kurzick teams. Heroes and henchmen are not permitted.
  Challenge Missions ask teams to earn as many points as possible ... Elite Missions are those that
  require a high amount of preparation, skill, and time commitment. Parties, which can sometimes
  include up to 12 members, may include heroes or other players, but most do not allow henchmen."
- **What starts it:** "In Prophecies and Factions, missions are entered through the Enter Mission
  button in the Party Formation panel. In Nightfall, missions are entered through dialogue with a
  mission starter NPC, and generally require the completion of primary quests. In Eye of the North,
  the "missions" ... are acquired by completing earlier preceding quests, from the Scrying Pool, or
  merely from entering the quest's explorable area." Details in Q25.
- **What it reads:** the party (size, heroes required), the storyline state.
- **What it changes:** the party is moved into its own instance with objectives (Q27); completion
  gives rewards (Q26) and moves the party on (Q28).
- **Who:** the party's copy; rewards per character.
- **What ends it:** success; "Should your entire party die"; Party_wipe: "Missions: A party wipe will
  cause the mission to fail and end, and players will be brought back to the mission outpost." and
  "In missions and some quests, allowing an important NPC, such as those that appear in the "Allies"
  section of the Party window, to die will cause a party wipe."; resign (Q45).
- **Exceptions:** the page carries "Key elements of this terminology-related article are
  incomplete".
- **Ledger:** E15 agrees (quotes this page). R52 agrees on success/fail conditions and the return to
  the outpost; R52's "only through the "Enter Mission" button in an outpost that offers it, or by
  talking to an NPC" agrees with this page. **R56 disagrees in part:** "A mission outpost always
  presents the "Enter Mission" button"; the wiki says Nightfall and Eye of the North missions are
  entered through a mission starter NPC's dialogue, not the button (and Eye of the North "missions"
  also from the Scrying Pool or by entering an area). R35/R36 (one party per instance) agree for
  Cooperative missions; Competitive missions put two teams in one instance (R41's PvP exception).

### Q25. Entering a mission: Enter Mission button, mission starter, countdown, mission outpost

- **Pages:** `Cooperative_mission.html`, `Mission_starter.html`, `Mission_outpost.html`,
  `Party_window.html`, `Map_travel.html`, `Storybook.html`, `Chahbek_Village.html`,
  `Minister_Cho%27s_Estate.html`.
- **What it is:** Cooperative_mission: "The mission is entered from an outpost of the same name as the
  mission. For Prophecies and Factions, the mission is available as soon as you reach the outpost for
  the mission. Once a party is ready to enter, the "Enter mission" button at the bottom of the party
  window is clicked to enter the mission. In Nightfall, an NPC needs to be talked to to enter the
  mission. This NPC is shown by having a green mission icon above their head. ... In Eye of the North,
  missions are also given by NPCs, as well as the Scrying Pool." "All missions may be accessed though
  Embark Beach, provided party members have been there prior."
- **What starts it:** the leader's button press, or the mission starter's dialogue: "When you talk to
  them they will ask if you are ready to begin the specific mission they are offering, which you may
  answer in the affirmative or negative to." Party_window: "In Prophecies and Factions only party
  leaders can start missions while in a party."
- **What it reads:** "If you or any of your party members doesn't meet the requirements to start the
  mission they will tell you what is needed." Examples: Chahbek Village "Nightfall characters must
  have accepted the reward for Into Chahbek Village or Take the Shortcut (Skip Tutorial). However,
  they can be ferried into the mission by another character, and will receive full credit for
  mission completion. Koss must be present in the party." Minister Cho's Estate: "if the party
  contains any Factions characters that have not completed A Formal Introduction (accepting the
  reward is not required), the gate from Sunqua Vale will be closed."
- **What it changes:** "Accepting to enter the mission starts a 10 second countdown to entering the
  mission for a party with more than one human, 4 second for a single human and henchman party."
  Then the party is moved to the mission instance. Storybook pages: "Clicking it will initiate a
  mission countdown that, at its end, will teleport the character's party (or solo if required by the
  mission) to the relevant mission area."
- **Who:** the party.
- **Exceptions:** Map_travel Bug: "When you try to enter an outpost while you already on the way to
  said outpost, a message pops up stating that your group already waits to enter the mission."
  Bonus Mission Pack: "If you attempt to equip a weapon while the timer for the mission is counting
  down, your character will die when the mission starts." Mission_outpost: "An outpost can hold a
  maximum of 100 characters. If full, additional characters are placed in a new district." and
  "Death Penalty, Morale Boost, and Blessings are lost when entering an outpost." Mission_starter
  carries "This key section of the article is incomplete".
- **Ledger:** R77 ("An Enter button appears for the leader only ...; clicked, a countdown starts on
  every party member, and when it ends all are directed to the mission") agrees; the wiki adds the
  lengths (10 s with more than one human, 4 s otherwise). R56 disagrees for Nightfall (Q24). R5/R16
  (district allotment starting at 100) agree with "maximum of 100 characters".

### Q26. Mission rewards: primary, bonus, Standard / Expert's / Master's

- **Pages:** `Cooperative_mission.html` (also served as `Master%27s_Reward.html`, which redirects
  here; `Bonus.html` serves the slash-command page instead), `The_Great_Northern_Wall.html`,
  `Minister_Cho%27s_Estate.html`, `Chahbek_Village.html`, `Hard_mode.html`, `Skill_point.html`.
- **What it is:** "A Cooperative Mission has a primary objective which must be met to complete the
  mission and move on. Often, a mission will have an additional objective or requirement to meet to
  obtain a bonus reward. Rewards in Prophecies, Factions and Nightfall are given once per character.
  Eye of the North missions have no bonus objectives, but can be repeated for a reduced reward. The
  bonus objectives can be based on completing the mission in a certain time limit (most common in
  Factions), or completing certain optional goals. Prophecies missions have two mission rewards
  (Primary and Bonus) while Factions and Nightfall have three mission rewards (Standard, Expert, and
  Master)."
- **What starts it:** completing the mission (the primary objective); the bonus level is decided by
  the bonus objective (Prophecies) or by time or a count at the end (Factions, Nightfall).
- **What it reads:** completion time (Minister Cho's Estate: Standard "> 25 minutes", Expert's "20 -
  25 minutes", Master's "< 20 minutes"); surviving NPCs (Chahbek Village: Standard "0 - 1", Expert's
  "2", Master's "3" surviving Sunspear Recruits); the mode; whether it is the first completion; the
  character's campaign ("Non-Prophecies characters will not receive any reward for completing this
  mission on normal mode."; "Non-Factions characters will not receive any reward for completing this
  mission on normal mode."). Hard_mode: "the time limit for mission rewards is extended in hard mode
  for most timed missions."
- **What it changes:** "Completion of a mission and its bonus objective(s) will reward a skill point, a
  certain amount of experience, gold (except normal mode Prophecies missions) per objective completed
  (exact amounts listed below). With the exception of skill points, the rewards are doubled in hard
  mode. Certain missions will also reward affiliation points - in Factions and Nightfall, these
  rewards are only given on the first completion. Along with this, completion of all primary and
  bonus objectives advances the Protector and Guardian titles." Every row (the number before "and 1
  skill point" is gold by the page's prose, written with an icon):
  - Prophecies, Normal mode: "Mission completion: 1,000 XP and 1 skill point. Bonus completion: 1,000
    XP." Hard mode: "Mission completion: 2,000 XP, 500 [icon] and 1 skill point. Bonus completion:
    2,000 XP, 500 [icon] and 1 skill point."
  - Factions ("Most missions are timed. Some missions reward Kurzick or Luxon points."), Normal mode:
    "Mission completion: 1,000 XP, 100 [icon] and 1 skill point. Expert's reward: 1,500 XP, 150
    [icon] and 1 skill point. Master's reward: 2,000 XP, 200 [icon] and 1 skill point." Hard mode:
    "Mission completion: 1,000 XP, 200 [icon] and 1 skill point. Expert's reward: 2,000 XP, 300
    [icon] and 1 skill point. Master's reward: 3,000 XP, 500 [icon] and 1 skill point."
  - Nightfall ("A number of Sunspear or Lightbringer points are awarded depending on the region and
    difficulty of the mission for each level of completion."), Normal mode: "Mission completion:
    1,000 XP, 100 [icon] and 1 skill point. Expert's reward: 1,500 XP, 150 [icon] and 1 skill point.
    Master's reward: 2,000 XP, 200 [icon] and 1 skill point." Hard mode: "Standard reward: 1,000 XP,
    200 [icon] and 1 skill point. Expert's reward: 2,000 XP, 300 [icon] and 1 skill point. Master's
    reward: 3,000 XP, 500 [icon] and 1 skill point."
  - Eye of the North ("No bonus goals."), Normal mode: "First time completion: 2,500 XP, 1,000-5,000
    reputation points with the associated group. Repeated completion: 2,500 XP, 100-300 reputation
    points." Hard mode: "First time completion: 2,500 XP, 1,500-7,500 reputation points (1.5 times the
    Normal mode rewards). Repeated completion: 2,500 XP, 150-450 reputation points (1.5 times the
    Normal mode rewards)."
  - Example tables. The Great Northern Wall: Normal: Mission "1,000 XP / 1 [icon]", Bonus "1,000 XP";
    Hard: Mission "2,000 XP / 500 [icon] / 1 [icon]", Bonus "2,000 XP / 500 [icon] / 1 [icon]".
    Minister Cho's Estate: Normal: Standard "> 25 minutes / 1,000 XP / 100 / 1", Expert's "20 - 25
    minutes / 1,500 XP / 150 / 1", Master's "< 20 minutes / 2,000 XP / 200 / 1"; Hard: Standard
    "1,000 XP / 200 / 1", Expert's "2,000 XP / 300 / 1", Master's "3,000 XP / 500 / 1". Chahbek
    Village ("This tutorial's normal mode rewards are substantially less than that of other
    missions"): Normal: Standard "0 - 1 / 250 XP / 20 / 1 / 5", Expert's "2 / 750 XP / 30 / 1 / 5",
    Master's "3 / 1,000 XP / 50 / 1 / 5"; Hard: Standard "0 - 1 / 1,000 XP / 200 / 1 / 50", Expert's
    "2 / 2,000 XP / 300 / 1 / 50", Master's "3 / 3,000 XP / 500 / 1 / 50" (the last column's unit is
    an icon; unit not in the text).
  - Skill_point: "One skill point for completion of a Cooperative Mission. In Factions and Nightfall,
    one additional skill point is awarded each for Expert's and Master's completion."
- **Who:** "given once per character"; a character carried by others receives "full credit"
  (Chahbek Village).
- **How long:** permanent; the world map shows completion: "A mission which has been completed will
  have a number of swords or spears through it indicating whether, or how many of, the bonus
  objectives were achieved for the mission."
- **Interactions:** "Since missions are repeatable, the player does not have to attain the bonus
  objectives or Master's reward on the first attempt." Protector and Guardian titles (Q29); storybook
  pages fill on completion (Q34, The Great Northern Wall: "Completion of this mission in Hard Mode
  will fill in page #2 of the Young Heroes of Tyria storybook."); Zaishen Mission quests (Q14).
- **Exceptions:** Trivia: "The November 13, 2008 update added Sunspear and Lightbringer title points as
  part of the rewards for completion of Nightfall missions."
- **Ledger:** E13 ("One per Cooperative Mission completion (bonus objectives add more in
  Factions/Nightfall)") agrees. E10 (experience from missions) agrees. E66 ("durable per-character
  completion is pushed once as a bit blob") and E169 (`148 MissionBitsInit`) agree with per-character
  completion. E69 (`78 ChallengeMissionReward`) is the reward frame. E170 (Protector of Tyria 25,
  Guardian of Tyria 25 missions) agrees.

### Q27. Mission objectives: primary, ADDED, BONUS, allies that must survive, timers, panels

- **Pages:** `The_Great_Northern_Wall.html`, `Minister_Cho%27s_Estate.html`, `Chahbek_Village.html`,
  `Party_window.html`, `Allies.html`, `Party_wipe.html`, `Dungeon_Key.html`, `Boss_Key.html`. There is
  no page `Objective` in the scrape.
- **What it is:** objective lines shown to the party. Examples, quoted: "Scout for Bonfaaz Burntfur's
  Charr forces. Search north of the Wall to find the Charr army. Report your findings to Captain
  Calhaan. ADDED: Find a new way back. Run to the Wall. *BONUS* Recover the four pieces of Kilnn
  Testibrie's armor and return them to his tomb." Minister Cho's Estate: "Find Minister Cho. Master
  Togo must survive to reach the Minister's Estate. Yijo Tahn must survive to reach the Minister's
  Estate. ADDED. [sic] Defeat the afflicted minister." Chahbek Village: "Save Chahbek Village.
  Destroy the corsairs occupying the village. Sink the corsair ship on the north side of the village.
  Sink the corsair ship on the south side of the village. *BONUS* Keep as many Sunspear Recruits alive
  as possible."
- **What starts it:** entering the mission; a step reached adds an objective ("ADDED"); a cinematic
  sits between steps (Q43).
- **What it reads:** positions reached, foes killed, objects used, items carried and returned, allies
  alive, time.
- **What it changes:** Party_window "Mission Goals panel: This panel appears in missions,
  mini-missions, and arenas; it shows the current objectives of the area, and appears every time those
  objectives change. Players that have reconnected while inside a mission or mini-mission will see all
  the objectives again in this panel. When entering certain outposts, this panel will also be used to
  give the player hints about what to do next." "Mission Progress panel: This panel contains one or
  more progress bars. ... In PvE they have a much wider range of applications. From progress to closing
  a Chaos Rift, to time to the activation of an environmental trap or proximity to a target that
  doesn't have a map marker." "Mission Status and Score Display panel: ... In dungeons, this panel
  shows the numbers of keys the party has found." "Notifications panel: ... Whenever you acquire a new
  quest. Whenever an Eye of the North boss is aggroed. Whenever progress to something has been
  completed." Keys: "Once a dungeon key is acquired, the words "Dungeon Key retrieved" and a blue
  dungeon key icon will appear on the left side of the UI's Mission Goals overlay."
- **Who:** the party's copy.
- **What ends it, failure:** Allies: "Some non party members, such as some mission specific NPCs, will
  appear in your party window, below all other party members in the "Allies" section." Party_wipe:
  allowing such an NPC "to die will cause a party wipe." The Great Northern Wall: "the mission timer
  will still tick down and eventually kill the party, thus having failed the mission." Survivor:
  "Deaths due to mission failure (i.e. due to loss of mission-critical NPCs or locations)".
- **Exceptions:** The Great Northern Wall: "Since no foes are required to be killed, this mission and
  the bonus can be completed by running."
- **Ledger:** E65 (mission objectives: `187 QuestGoalAdd`, `188 QuestGoalComplete`, `189
  QuestGoalUpdate`, no remove message) agrees with objectives added and completed and never removed.
  E67 (the server-driven instance clock) agrees with "the mission timer will still tick down". E68
  (progress bars `416`-`419`) agrees with the Mission Progress panel. E111 (`156 MoralePercent` ... "104
  at the objective") is a mission-objective event the wiki pages read here do not mention. The
  ledger's "Missions and story" gap row ("objectives content, bonus objectives, cutscenes, history
  flags and chaining are content and rules") is what this entry describes.

### Q28. Leaving a mission or a dungeon: success teleport, failure, Unclaimed Items

- **Pages:** `The_Great_Northern_Wall.html`, `Unclaimed_Items.html`, `Dungeon.html`, `Bonus_Mission.html`,
  `Storybook.html`, `Elite_Mission.html`, `Mini-mission.html`.
- **What it is:** at the end of a mission the game moves the party. "After completing this mission,
  the party will appear in Fort Ranik." Bonus Mission Pack: "Upon completing a Bonus Mission Pack
  mission, you will be returned to the port city you were in previously or to your character's home
  port city." Storybook missions: "Ending the mission, regardless of whether it was successful or if
  it was resigned from, will return the party to where it was started from." Failure: back to "the
  mission's outpost or town" (Q24); Elite missions: "you will be returned to the last visited outpost
  or lobby should the party wipe".
- **Unclaimed Items:** "a user interface window that appears after your character has been
  automatically teleported (e.g. after successfully completing a mission, dungeon, or mini-mission
  quests); it contains any remaining item drops that were assigned to your character at the time of
  teleportation." "There is a limit of 12 items; any beyond that amount will be lost.[verification
  requested] Any unclaimed gold will be lost. It only covers unclaimed items from the original area".
  It appears when "Arriving at an outpost/town when there was a change in location due to game
  mechanics (sometimes a countdown timer will appear before this happens)" or "Resigning or map
  traveling from the explorable area you were automatically teleported into due to game mechanics,
  such as after completion of a dungeon." It does not appear after "Logging out. Failing a mission.
  In hard mode, all party members wiping with the maximum 60% Death Penalty in an explorable area or
  dungeon. Talking with an NPC to enter another area". It persists across map travel and logout and
  disappears after "Claiming all the contents. Zoning to any explorable area, mission, or dungeon."
- **Who:** the character (its assigned drops).
- **Ledger:** R76 (a party "sent" to an outpost "at the end of a mission ... arrives and is
  disbanded" to the cap) is about the same arrival; the wiki pages do not speak of the party size at
  that arrival. R52 agrees on the failure return. R14 (a load places a character at its last outpost)
  is consistent with "last visited outpost".

### Q29. Protector and Guardian titles (mission completion tracks)

- **Pages:** `Protector.html`, `Guardian_(title).html`.
- **What it is:** Protector: "an indication of a character's completion of all primary and secondary
  objectives of all missions in a campaign. ... The missions must be completed in normal mode."
  Guardian: "awarded to characters who complete each Cooperative Mission (including any secondary
  objectives) in hard mode."
- **Tables, every row:** Protector (Title / Campaign / Missions completed / Required reward level):
  Protector of Tyria / Prophecies / 25 / Primary objectives and bonus; Protector of Cantha / Factions
  / 13 / Master's reward; Protector of Elona / Nightfall / 20 / Master's reward. Guardian (Title /
  Campaign / Missions completed in hard mode / Required reward level): Guardian of Tyria / Prophecies
  / 25 / Primary objectives and bonus; Guardian of Cantha / Factions / 13 / Master's reward; Guardian
  of Elona / Nightfall / 20 / Master's reward. Legendary Guardian: "Total maxed Protector and Guardian
  6".
- **What starts it:** "Prophecies: complete all mission and bonus objectives in normal mode (you may
  complete the bonus objectives separately). Factions and Nightfall: earn the Master's reward for all
  missions in normal mode." Guardian: "Characters earn one point of progress towards the campaign's
  Guardian title each time they complete a mission and its secondary bonus objectives in hard mode."
- **Who:** the character ("Title type: Character").
- **Exceptions:** Bug: "The descriptions for these titles omits the fact that the objectives must be
  completed in Normal Mode." Elite missions do not progress Protector (`Elite_Mission.html`).
- **Ledger:** E170 (Protector of Tyria 25 missions, Guardian of Tyria 25 missions) agrees. E175 agrees
  (separate tracks per campaign).

### Q30. Challenge mission

- **Pages:** `Challenge_Mission.html`.
- **What it is:** "special repeatable missions where a single player or a team of four to eight
  players (exact number is mission dependent) battle against either monsters or AI controlled players
  under special victory and failure conditions. Depending on a team's achievements in a mission, the
  team members are rewarded with various amounts of faction points, experience, gold, or armor pieces.
  Challenge mission ladders are maintained both by a records keeper NPC in the respective outposts ...
  as well as on an online ladder ... These ladders document daily, monthly, and quarterly scores."
- **Every listed mission:** Core ("take place on The Battle Isles and reward players with Balthazar
  faction"): Zaishen Challenge, Zaishen Elite. Factions ("reward successful players with gold and
  experience" and Kurzick or Luxon faction by location; "No faction is awarded in the Dragon's Throat
  mission"): Dragon's Throat (Kaineng City), Altrumm Ruins (Echovald Forest), Amatz Basin (Echovald
  Forest), Zos Shivros Channel (The Jade Sea), The Aurios Mines (The Jade Sea). Nightfall ("gold and
  experience, as well as armor pieces"): Dajkah Inlet (Kourna) for Stolen Sunspear Armor; Remains of
  Sahlahja (The Desolation) for Ancient Armor Remnants; The Shadow Nexus (Realm of Torment) for
  Mysterious Armor Pieces. Eye of the North: Glint's Challenge (Central Transfer Chamber) for Cloth of
  the Brotherhood, "and a Destroyer Core. This mission also rewards all players with 25 Deldrimor
  reputation points for each wave of Destroyers defeated." Festival: Scarred Psyche (during
  Halloween), "Trick-or-Treat Bags, gold, and Gamer points depending on how quickly it is completed."
- **Who:** the team members each.
- **Exceptions:** Resign Bug: "Resigning doesn't work during the 1-minute "time to start" countdown of
  challenge missions" (`Resign.html`).
- **Ledger:** E67 (score boxes and clocks in the Mission Status window) is consistent.

### Q31. Elite mission

- **Pages:** `Elite_Mission.html` (= `Elite_area.html`), `Mallyx_the_Unyielding.html`, `Hard_mode.html`.
- **What it is:** "difficult missions designed for high level and well organized parties. ... They play
  much like typical campaign missions, but they are not required to complete the campaign nor to
  progress the Protector titles. As with any mission, there are no Resurrection Shrines and you will be
  returned to the last visited outpost or lobby should the party wipe. Most elite missions have chests
  that drop high quality and often uniquely skinned items and have bosses that drop unique items".
- **What starts it, every listed place:** Core: the Underworld and the Fissure of Woe, "only for
  ascended (Prophecies) characters, Weh no Su (Factions) characters or Nightfall characters who have
  completed the Hunted! quest", by /kneel at the statues and buying access from the Voice of Grenth or
  the Champion of Balthazar, or a Passage Scroll. Prophecies: Sorrow's Furnace and Tomb of the Primeval
  Kings ("behave similarly"). Factions: The Deep (through Eurayle or a Passage Scroll), Urgoz's Warren
  (through Vash or a Passage Scroll). Nightfall: The Ebony Citadel of Mallyx ("players must first
  complete the Nightfall campaign ... then ... complete the first four parts of the quest Mallyx the
  Unyielding"). Eye of the North: Slavers' Exile, "a dungeon with a reward chest that spawns upon
  completing the Difficulty: Elite quest, The Last Hierophant."
- **What it changes:** end chests (Q37); Mallyx: "When Mallyx is defeated, two sets of four Margonites
  and torment creatures will spawn. The Citadel Chest and a Spirit of Truth spawn after Mallyx is
  defeated." Hard_mode: "rewards from chests at the end of dungeons and elite missions are doubled".
- **Who:** the party.
- **Ledger:** R15 (party sizes 8, 12, 25, configurable) agrees with "sometimes include up to 12".

### Q32. Bonus Mission Pack missions

- **Pages:** `Bonus_Mission.html` (the Bonus Mission Pack page), `Mini-mission.html`, `Survivor.html`.
- **What it is:** "four missions covering historical events": The Battle of Jahai (Turai's Story), The
  Flight North (Gwen's Story), The Rise of the White Mantle (Saul's Story), The Tengu Accords (Togo's
  Story).
- **What starts it:** "speak to Durmand [Historian] in any of the major port cities ... For each
  mission, you will receive a book ... To launch the mission, equip any provided weapons and click the
  "enter mission" button found inside the storybook."
- **What it changes:** "single-player adventures where you play as the characters from each
  storybook. You will become that character for the duration of the mission and your normal skill bar
  will be replaced with that character's set of skills." On completion: return to the port city; "Your
  storybook will have three new pages added"; "re-enter the mission to complete the discoveries,
  additional cash reward of 500 [icon] for each completion or ... take the completed book(s) back to
  Durmand to have the stories authorized", trade authorized stories to a scribe "for a customized
  weapon". "Completing each mission also unlocks "Discovery Mode" for that mission, adding three
  hidden, bonus goals for you to discover. For each bonus goal you complete, Durmand will give any one
  character on your account an additional authorized story. The additional stories can only be earned
  once for each account from discovery mode."
- **Who:** the account (pack access; discovery stories "once for each account"); the book can be
  traded "between your characters on your account".
- **Exceptions:** "If you attempt to equip a weapon while the timer for the mission is counting down,
  your character will die when the mission starts." "Enemies in these missions do not drop items or
  reward experience." Survivor: "Deaths incurred during missions from the Bonus Mission Pack" do not
  reset the title.
- **Ledger:** none.

### Q33. Storybook (mission pages and book rewards)

- **Pages:** `Storybook.html`, `Master_Dungeon_Guide.html`.
- **What it is:** "any item that opens up a window depicting a book of tasks. Each storybook contains
  multiple pages: some have buttons that can be used to trigger the start of a mission while most
  simply describe the story behind various accomplishments. In most books, the pages are initially
  empty, until the character completes or unlocks a particular task. Most storybooks can be submitted
  to a historian or scribe in exchange for rewards." List: Prophecies: The Flameseeker Prophecies;
  Factions: Shiro's Return; Nightfall: Night Falls; Trilogy: Young Heroes of Tyria; Expansion: Hero's
  Handbook, Master Dungeon Guide; Other: Bonus Mission Pack storybooks; Cross-campaign quests: Gwen's
  Story, Saul's Story, Togo's Story, Turai's Story, Zho's Journal, Golem User Manual.
- **What starts / reads:** completing a mission or dungeon while the book is carried; "Only the
  primary mission is required to add a page in each of the seven campaign-oriented books; you can skip
  any bonus or Master's Reward tasks." "If there are more than one of the same book in a player's
  inventory, only the one in the most lead spot will be filled out."
- **Who:** "Storybooks are automatically customized; only the named character can fill them out and
  receive credit for handing them in."
- **Interactions:** Survivor: "The seven campaign storybooks yield at least 495,000 experience,
  517,500 if Young Heroes of Tyria is given to Gordon Ecker."
- **Ledger:** E10 (experience from storybooks) agrees.

### Q34. Dungeon

- **Pages:** `Dungeon.html` (= `Dungeons.html`), `Mission_map.html`, `Party_window.html`, `Hard_mode.html`.
- **What it is:** "Found in the Depths of Tyria region of Guild Wars: Eye of the North, a dungeon is a
  series of locations bound together by a single quest; ArenaNet describes them as chained instances,
  in which you must complete the requirements of each lower level before proceeding to the next."
- **What starts it:** entering the entrance with the dungeon's quest (Q10 lists the dungeon quests;
  some by teleport: Cathedral of Flames "teleported by Gron Fierceclaw during quest", Fronis Irontoe's
  Lair "teleported by Kilroy Stonekin during the quest", Secret Lair of the Snowmen "teleported by
  Koris Deeprunner during quest").
- **What it reads:** the quest held by the party's members; keys found (Q35).
- **What it changes:** levels open in order; the end boss's death spawns the chest; "A three minute
  timer starts once everyone uses the chest at the end of the dungeon. When this timer expires, the
  party will be returned to the original location of the quest giver (except in parts of Slaver's
  Exile)." The world map: "If you have not completed a dungeon in either normal or Hard mode it will
  show up on your main map with a wooden door icon. After completion this icon will change to an
  opened treasure chest." "Completing a dungeon in Hard mode gives 50% more reputation points than in
  Normal mode."
- **Who:** the party's copies; completion and the map icon per character.
- **How long, what ends it:** "As with any linked explorable areas, characters maintain their Death
  Penalty/Morale Boost as they move lower down into the dungeon. Although you can choose to exit the
  first level through the entrance portal, once you reach the deeper levels, you must map travel or
  resign to leave. Exiting resets any progress you have made."
- **The list, every row** (# / Dungeon / Lvs / End boss / Chest / Entrance / Quest(s) / Faction /
  First / Next / Weapons exclusive to reward chest): 1 Catacombs of Kathandrax / 3 / Ilsundur, Lord of
  Fire / Chest of Kathandrax / Charr Homelands: Sacnoth Valley (Southeast) / Kathandrax's Crusher /
  Vanguard / 1500 / 750 / Astral Staff, Emerald Blade; 2 Rragar's Menagerie / 3 / Rragar Maneater,
  Hidesplitter / Hidesplitter's Chest / Charr Homelands: Sacnoth Valley (Southwest) / Veiled Threat,
  The Hunting of the Charr (note 5) / Vanguard / 3000 / 1500 / Dryad Bow, Goldhorn Staff; 3 Cathedral
  of Flames / 3 / Murakai, Lady of the Night / Murakai's Chest / Charr Homelands: Doomlore Shrine
  (teleported by Gron Fierceclaw during quest) / Temple of the Damned / Vanguard / 1500 / 750 /
  Notched Blade; 4 Ooze Pit / 1 / 3x Prismatic Ooze / Prismatic Chest / Charr Homelands: Grothmar
  Wardowns / Watch it Jiggle / Dwarf / 1000 / 500 / Cerulean Edge, Chrysocola Staff; 5 Darkrime
  Delves / 3 / Havok Soulwail / Havok's Chest / Far Shiverpeaks: Bjora Marches (North) / The
  Misanthropic Jotun Principle / Norn / 1500 / 750 / Cobalt Staff, Violet Edge; 6 Frostmaw's Burrows /
  5 / Frostmaw the Kinslayer / Chest of Burrows / Far Shiverpeaks: Jaga Moraine (North) / Cold
  Vengeance / Norn / 3000 / 1500 / Bonecage Scythe, Demoncrest Spear, Demon Fangs, Icicle Staff,
  Silverwing Recurve Bow, Tentacle Scythe; 7 Sepulchre of Dragrimmar / 2 / Remnant of Antiquities /
  Dragrimmar Chest / Far Shiverpeaks: Drakkar Lake (Northwest) / The Anvil of Dragrimmar, Anything You
  Can Do (note 3) / Dwarf / 1500 / 750 / Turquoise Staff; 8 Raven's Point / 3 / Plague of Destruction /
  Destroyer Chest / Far Shiverpeaks: Varajar Fells (Northwest) / Defending the Breach, Shadows in the
  Night (note 5) / Norn / 1500 / 750 / Aureate Blade, Eaglecrest Axe, Wingcrest Maul; 9 Vloxen
  Excavations / 3 / Zoldark the Unholy / Zoldark's Chest / Tarnished Coast: Umbral Grotto (Southwest)
  or Vlox's Falls (Northeast) / Dredging the Depths / Dwarf / 1500 / 750 / (none listed); 10 Bogroot
  Growths / 2 / Khabuus or Z'him Monns / Bogroot Chest / Tarnished Coast: Sparkfly Swamp (Northeast) /
  Giriff's War (note 1) or Tekks's War (note 1) / Asura / 1000 / 500 / Emerald Edge, Frog Scepter,
  Moldavite Staff; 11 Bloodstone Caves / 3 / Eldritch Ettin / Eldritch Chest / Tarnished Coast:
  Sparkfly Swamp (East) / Crystal Method, The Arrow's Point (note 2), The Blade's Essence (note 2) /
  Dwarf / 1500 / 750 / Ancient Moss Staff, Topaz Scepter; 12 Shards of Orr / 3 / Fendi Nin / Fendi's
  Chest / Tarnished Coast: Arbor Bay (South) / Lost Souls / Asura / 3000 / 1500 / Bone Dragon Staff,
  Golden Hammer, Suntouched Staff; 13 Oola's Lab / 3 / TPS Regulator Golem / Oola's Chest / Tarnished
  Coast: Magus Stones (West) / Little Workshop of Horrors / Asura / 500 / 250 / Clockwork Scythe,
  Crystal Flame Staff, Signet Shield, Steelhead Scythe, Storm Daggers; 14 Arachni's Haunt / 2 /
  Arachni / Arachni's Spoils / Tarnished Coast: Magus Stones (South West) / Scrambled Reinforcements /
  Asura / 1500 / 750 / Insectoid Scythe, Insectoid Staff; 15 Slavers' Exile (elite) / 5 / Forgewight,
  Selvetarm, Justiciar Thommis, Rand Stormweaver, Duncan the Black / 4x Chest of the Slaver,
  Hierophant's Chest / Tarnished Coast: Verdant Cascades (Southeast) / The Last Hierophant / Norn /
  5000 / 2500 / (none listed); 16 Fronis Irontoe's Lair / 1 / Fronis Irontoe / Irontoe's Chest / Far
  Shiverpeaks: Gunnar's Hold (teleported by Kilroy Stonekin during the quest) / Kilroy Stonekin's
  Punch-Out Extravaganza! / Dwarf / 500 / 250 / (none listed); 17 Secret Lair of the Snowmen / 1 /
  Freezie / Chest of Wintersday Past / Tarnished Coast: Umbral Grotto (teleported by Koris Deeprunner
  during quest) / Lost Treasure of King Hundar / Dwarf / 500 / 250 / (none listed); 18 Heart of the
  Shiverpeaks / 3 / Cyndr the Mountain Heart or Magmus / Mountain Heart Chest / Depths of Tyria:
  Battledepths (South) or Depths of Tyria: Bogroot Growths (East) / Heart of the Shiverpeaks (note 4)
  / Dwarf / 1500 / 750 / Embercrest Staff, Singing Blade. Notes: 1 "Only one of these quests is
  required to receive credit for completing the dungeon, and the two quests cannot be done at the same
  time, as Giriff and Tekks will not accompany the party at the same time."; 2 "The Arrow's Point and
  The Blade's Essence are non-repeatable, and do not require completion of the dungeon."; 3 "One of
  the objectives for Anything You Can Do is on the first level of this dungeon, but it is not relevant
  for the dungeon's completion."; 4 "The Heart of the Shiverpeaks quest is non-repeatable, but is not
  necessary to complete the dungeon afterward. Cyndr the Mountain Heart is encountered if this quest
  is active for any party member. Magmus is encountered if this quest is not active."; 5 "The
  objective for this quest appears on the first level of this dungeon when the quest is active, but it
  is not relevant for the dungeon's completion." "Other weapons from reward chests ... may be found in
  multiple dungeons: Legendary Sword, Runic Blade."
- **Interactions:** "Beacons of Droknar appear at nearly all Resurrection Shrines in dungeons and
  provides the Dwarven Raider blessing." Mission_map icons include "Dungeon boss", "Exit (dungeons)",
  "Boss Key", "Dungeon Key", "Boss Lock gates", "Dungeon Lock gates"; "While in an area that does not
  appear on World Map, such as the Realm of Torment or a dungeon, the Mission Map can be accessed by
  clicking the Mission Map button". Master Dungeon Guide (Q38).
- **Exceptions:** Bug: "If the party wipes after the three-minute timer starts, the timer will
  disappear from the screen. However, the party will be teleported on schedule."
- **Ledger:** R18 names "one focused dungeon that randomises party positions" - not on these pages.
  R73 (a new copy every time, everything reset) agrees with "Exiting resets any progress you have
  made". R11/R40 (instance disposal on leaving) consistent.

### Q35. Dungeon Key, Boss Key, Dungeon Lock

- **Pages:** `Dungeon_Key.html`, `Boss_Key.html`, `Dungeon_Lock.html`, `Party_window.html`.
- **What it is:** Dungeon Key: "Rarity: Common; Type: Quest item; Stackable; Disappears on pickup".
  "When a player fulfils a certain requirement, usually killing a boss in a dungeon, a key will appear
  on the ground. The key is color matched to its own door. You need to use a key on a Dungeon Lock near
  to door." Boss Key: "Many Eye of the North Dungeons have a Boss Lock that requires a Boss Key to
  open. These keys will drop from a specific boss when killed." Dungeon Lock: "Interactive object ...
  They require a Dungeon Key to open."
- **What starts it:** a named foe dies (key sources, every row): Dungeon Key: Arachni's Haunt Level 1:
  Spider Matriarch; Bloodstone Caves Level 1: Paranoia Ettin, Level 2: Crystal Ettin; Catacombs of
  Kathandrax Level 1: Infernal Siege Wurm, Level 2: Regent of Flame; Cathedral of Flames Level 1: Faze
  Magekiller, Level 2: Tyndir Flamecaller, Level 3: Keymaster of Murakai; Darkrime Delves Level 1: On
  the ground; Oola's Lab Level 1: Xien, Level 2: Malfunctioning Enduring Golem; Raven's Point Level 1:
  Reaper of Destruction, Level 2: On the ground; Rragar's Menagerie Level 1: Rragar Maneater, Level 2:
  On the ground; Secret Lair of the Snowmen: Angry Snowman; Shards of Orr Levels 1, 2, and 3: Cursed
  Brigand; Slavers' Exile Selvetarm's level: On the ground, Forgewight's Level: Dark Watcher; Vloxen
  Excavations Level 2: Taskmaster Bellok. Boss Key: Bogroot Growths Level 2: Gokir or Ophil Patriarch;
  Catacombs of Kathandrax Level 3: Flame Djinn; Cathedral of Flames Level 3: Murakai's Steward;
  Darkrime Delves Level 1: Havok-kin, Level 2: Grelk Icelash; Ooze Pit: Gloop; Rragar's Menagerie
  Level 2: Rragar Maneater, Level 3: Flesheater; Secret Lair of the Snowmen: Freezie; Vloxen
  Excavations Level 1: Taskmaster Durgon, Level 3: Sotanaht the Tomb Guardian. Dungeon Lock places:
  Arachni's Haunt (level 1); Bloodstone Caves (levels 1 and 2); Bogroot Growths (levels 1 and 2);
  Catacombs of Kathandrax (levels 1 and 2); Cathedral of Flames (levels 1, 2, and 3); Oola's Lab
  (levels 1 and 2); Raven's Point (level 1); Rragar's Menagerie (levels 2 and 3); Secret Lair of the
  Snowmen; Shards of Orr (levels 1, 2, and 3); Slavers' Exile (Selvetarm's and Forgewight's levels).
- **What it reads:** inventory space: "Although you can't pick a key up while your inventory is full,
  it will not take up a space in your inventory." "One open inventory slot is required to pick up the
  boss key, although it doesn't actually show up in your inventory."
- **What it changes:** the party's key count ("In dungeons, this panel shows the numbers of keys the
  party has found"); "Dungeon Key retrieved" / "Boss Key retrieved" on the Mission Goals overlay; a lock
  opens.
- **Who:** the party: "Any party member can use the key on the lock for which it is required,
  regardless of who picked it up."
- **How long:** for the level of the copy (the page does not say more).
- **Exceptions:** Anomaly: the "retrieved" message and image "cannot be switched off even if you have
  cleared all the interface options". Boss Key locations are shown "by red icons on the mini-map if an
  Area Map or Dungeon Map have been used."
- **Ledger:** none.

### Q36. Chests in missions, quests and dungeons (reward and quest chests)

- **Pages:** `Dungeon_Chest.html` (serves the Chest page), `Hard_mode.html`, `Treasure.html`.
- **What it is:** "A chest is an interactive object which, when used, drops items for members of the
  party to pick up. This can be random loot or items required for a quest." Locked chests: drops loot
  "for the individual which opened the chest"; unlocked: "mostly used for retrieving quest items or
  elite mission rewards".
- **Mechanics, quoted:** "Each chest in an instance can only be opened once per individual. Once every
  player character has opened a chest, it will display as an open lid. When opened, chest contents are
  dropped on the ground, assigned to the character who opened the chest." "Locked chests spawn when a
  player enters a zone. Chests can also spawn after triggering a quest-related popup, e.g. after a new
  wave of foes or a dungeon end-chest appears." "Up to five chests can spawn in a zone ... Chests never
  spawn immediately near the party's entry point on the map." Anomaly: "Chests spawn in some missions,
  but not others. For example, they do not spawn at all in Nightfall Cooperative Missions. They also
  will not spawn in areas that require an active quest to enter, e.g. a mini-mission."
- **Quest and mission item chests, every row:** Chest / Lakeside County / "Permanent feature, but only
  used for a quest."; Chest / Gates of Kryta / "Holds Orrian Text quest bonus item."; Chest / Barbarous
  Shore / "Holds the item Preserved Red Iris Flower which, when given to Gwen, will allow access to the
  Fire and Pain quest."; Corsair Chest / Plains of Jarin / "Holds the item Notched Sword ... Only
  appears when this quest is active."; Old Chest / Wajjun Bazaar / "It holds the Tattered Bear";
  Chest / Alcazia Tangle / "Holds the Grimoire Arcanum book". Mission chests: Chest (various) /
  Raven's Point / Contains an Unlit Torch; Chest (various) / Shards of Orr / Contains an Unlit Torch.
- **Reward chests, every row:** "Single item, random assignment" ("purple items that are randomly
  assigned to a party member within compass range, including henchmen and heroes"): Chest / The
  Fissure of Woe / "Complete Tower of Courage Complete Defend the Temple of War"; Chest / Sorrow's
  Furnace / "Spawned 3 times during Kilroy Stonekin. Drops 2 or 3 items."; Chest / The Underworld /
  "Spawned the first time a quest is completed for a given Reaper". "Quest-end reward chests" ("drop
  items assigned to each player that opens them"): Core: Chest of Woe / The Fissure of Woe / "Complete
  all quests in the Fissure of Woe"; Underworld Chest / The Underworld / "Complete all quests in the
  Underworld"; Chest / The Hall of Heroes / "Win a match in the Hall of Heroes"; Wintersday Chest /
  Secret Lair of the Snowmen / "Wintersday only: Complete Straight to the Heart or the Strength of
  Snow". Factions: Urgoz's Chest / Urgoz's Warren / Urgoz; Kanaxai's Chest / The Deep / Kanaxai.
  Nightfall: Stygian Chest / Stygian Veil / Dreadspawn Maw; Titan Chest / The Foundry of Failed
  Creations / the Fury; Torc'qua Chest / City of Torc'qua / Lord Jadoth; Ravenheart Chest / Ravenheart
  Gloom / The Greater Darkness; Citadel Chest / The Ebony Citadel of Mallyx / Mallyx the Unyielding.
  Dungeon reward chests: Arachni's Spoils / Arachni's Haunt: Level 3 / Arachni; Bogroot Chest / Bogroot
  Growths: Level 2 / Khabuus or Z'him Monns; Chest of Burrows / Frostmaw's Burrows: Level 5 / Frostmaw
  the Kinslayer; Chest of Kathandrax / Catacombs of Kathandrax: Level 3 / Ilsundur, Lord of Fire;
  Chest of Wintersday Past / Secret Lair of the Snowmen / Freezie; Destroyer Chest / Raven's Point:
  Level 3 / Plague of Destruction; Dragrimmar Chest / Sepulchre of Dragrimmar: Level 2 / Remnant of
  Antiquities; Eldritch Chest / Bloodstone Caves: Level 3 / Eldritch Ettin; Fendi's Chest / Shards of
  Orr: Level 3 / Fendi Nin; Havok's Chest / Darkrime Delves: Level 3 / Havok Soulwail; Hidesplitter's
  Chest / Rragar's Menagerie: Level 3 / Hidesplitter and Rragar Maneater; Irontoe's Chest / Fronis
  Irontoe's Lair / Fronis Irontoe; Mountain Heart Chest / Heart of the Shiverpeaks: Level 3 / Cyndr the
  Mountain Heart; Murakai's Chest / Cathedral of Flames: Level 3 / Murakai, Lady of the Night; Oola's
  Chest / Oola's Lab: Level 3 / TPS Regulator Golem; Prismatic Chest / Ooze Pit / All three Prismatic
  Oozes; Zoldark's Chest / Vloxen Excavations: Level 3 / Zoldark the Unholy; Chest of the Slaver /
  Slavers' Exile: Forgewight / Forgewight and its party; Slavers' Exile: Justiciar Thommis / Justiciar
  Thommis; Slavers' Exile: Justiciar Thommis / Rand Stormweaver; Slavers' Exile: Selvetarm /
  Selvetarm; Hierophant's Chest / Slavers' Exile: Duncan the Black / Duncan the Black.
- **What starts it:** a quest or all quests of an area completed, a named foe killed.
- **Who:** per individual opening (quest-end chests); one party member at random (single-item chests).
- **Interactions:** the dungeon three-minute timer starts "once everyone uses the chest" (Q34).
  Hard mode doubles end-chest rewards (Q31). Treasure (Nightfall, unlocked): "Opening treasure yields
  both a single item (dropped on the ground) and some gold (added directly to your character's
  inventory)."
- **Exceptions:** Bug: "On very rare occasions, one player will get two drops from a chest while
  another in the party will get none."
- **Ledger:** R115 (in an explorable a dropped item has no owner) is about player drops, not chests;
  the chest page assigns chest drops to "the character who opened the chest". Not a contradiction of
  R115's subject; noted because both speak of ownership on the ground.

### Q37. Hidden Treasure (dungeons)

- **Pages:** `Hidden_Treasure.html`.
- **What it is:** "invisible chests in dungeons that can only be revealed by using the Light of
  Deldrimor. They contain gold, a rare crafting material, a Dungeon Map, or a Lockpick. Similar to
  chests, each player character can use a treasure once per visit. Unlike Treasures, these chests do
  not have a reset time." Locations: "All dungeons except Slavers' Exile and Fronis Irontoe's Lair".
- **What it reads:** depth and mode: "First level treasures contain dungeon maps or gold only. Treasure
  on deeper levels add a rare crafting material or a lockpick to the list of possible drops. The amount
  of cash varies from as little as 25-100 [icon] (in normal mode on the first level) to as high as
  100-300 [icon] (deeper levels in hard mode). Gold is always deposited directly into a character's
  inventory, and is not shared with the party."
- **Who:** each character, once per visit. Dialogue: "You take what was hidden." / "You have already
  taken the treasure."
- **Ledger:** none.

### Q38. Master Dungeon Guide

- **Pages:** `Master_Dungeon_Guide.html`.
- **What it is:** a storybook that "provides lore of dungeons you have successfully completed. There are
  two separate versions of the book, blue and silver for normal mode and blue and gold for hard mode."
  Entries 1-18 are the 18 dungeons in Q34's order.
- **What it reads:** "Turning in a Master Dungeon Guide with at least half of its pages"; "You cannot
  turn this book in until you have at least 9 of the dungeons completed." Hard mode book: "only offer
  ... to level 20 characters on an account with Eye of the North hard mode unlocked."
- **What it changes, every row** (Pages / Reputation points / Experience / Gold): Normal mode: 9 /
  11,000 / 22,000 / 2,200; 10 / 12,000 / 24,000 / 2,400; 11 / 13,000 / 26,000 / 2,600; 12 / 14,000 /
  28,000 / 2,800; 13 / 16,000 / 32,000 / 3,200; 14 / 18,000 / 36,000 / 3,600; 15 / 21,000 / 42,000 /
  4,200; 16 / 25,000 / 50,000 / 5,000; 17 / 30,000 / 60,000 / 6,000; 18 / 40,000 / 80,000 / 8,000.
  Hard mode: 9 / 16,500 / 33,000 / 3,300; 10 / 18,000 / 36,000 / 3,600; 11 / 19,500 / 39,000 / 3,900;
  12 / 21,000 / 42,000 / 4,200; 13 / 24,000 / 48,000 / 4,800; 14 / 27,000 / 54,000 / 5,400; 15 /
  31,500 / 63,000 / 6,300; 16 / 37,500 / 75,000 / 7,500; 17 / 45,000 / 90,000 / 9,000; 18 / 60,000 /
  120,000 / 12,000. "1 The reputation points are added to the Asura Rank, Deldrimor Rank, Ebon
  Vanguard rank, or Norn Rank depending on the NPC that the book is given to."
- **Game mechanics, quoted:** "This item is automatically customized upon acquisition. You can request a
  second copy of this storybook if the first is placed in storage. Completing a dungeon when you have
  more than one copy will only add the entry in the first book. ... If you complete a dungeon without
  the book in your inventory, these NPCs will fill the associated page entry for a fee of 100 gold
  ... Your character cannot buy pages retroactively if that character goes 30 days without completing
  one of the missions listed in this book ... Once your character has achieved rank 8 (80,000
  reputation points) for a particular reputation title track, the relevant NPCs will no longer give
  out, accept, or retroactively fill in normal mode books. If your character has achieved rank 10 in
  the four reputation title tracks, you may still request hard mode books ... Despite what is written,
  killing Magmus will also fill in the Heart of the Shiverpeaks page entry."
- **Who:** the character. **Ledger:** none.

### Q39. Vanquish (clearing an area in hard mode)

- **Pages:** `Vanquish.html` (also `Vanquisher.html`, `Vanquishing.html`; the same page),
  `Death_Penalty.html`, `Hard_mode.html`.
- **What it is:** "To vanquish an area, you must defeat every primary foe that spawns in hard mode".
  "Only areas marked on the World Map with a small helmet (that appears while the hard mode option has
  been selected in the Party Formation panel) can be vanquished."
- **What starts it:** entering a vanquishable explorable area in hard mode; the counter appears: "You
  can track your progress via the hard mode indicator icon, which appears in your effects monitor
  whenever you enter an explorable area in hard mode."
- **What it reads (what counts):** "you do not have to kill any of the following (and killing them
  does not add to the kill count unless noted): Summoned creatures (such as spirits or minions).
  Includes summoned animal companions (e.g. Drakes summoned by Charm Drake). Passive charmable animals,
  unless they become hostile (e.g. animal companions that are charmed by foes), which will add to the
  kill count. ... Popups or other types of hidden foes, unless you trigger them, which will add to the
  kill count. Resurrected foes." "Unlike bounties, the Vanquisher kill counter will include all enemy
  deaths, even those not caused by the player's party." "Unspawned popup foes do not need to be killed
  to vanquish the area, but they must be killed once they have spawned. However, if a Wurm has been
  spawned but it is underground at the time when the last foe has been killed (except for the Wurm),
  you will have vanquished the area even though the Wurm will pop back up."
- **What it changes:** the counter: "In hard mode explorable areas that can be vanquished, the red bar
  stretches to reflect the fraction of already-spawned total; the number indicates the total killed so
  far; since the number you must kill is not fixed, the red bar can shrink even as the number killed
  increases." On completion: "a message will appear to notify you of your success. If this is the
  first time you vanquished that area, your title track progresses and the hard mode map icon for the
  vanquished area will change from a red color to a gold color. You will then be rewarded with both
  experience and gold equal to 5 times the number of foes defeated in the area." Regional points:
  "Guild Wars Factions: Kurzick or Luxon faction equal to 50 times the number of foes killed are awarded
  in areas in the Echovald Forest or the Jade Sea respectively, regardless of which nation controls the
  area at the time. Guild Wars Nightfall: Sunspear or Lightbringer points equal to 5 times the number of
  foes are awarded in areas in Istan/Kourna and Vabbi/the Desolation respectively. Guild Wars Eye of
  the North: reputation rewards are equal to 5 times the number of foes - Norn points are awarded in
  the Far Shiverpeaks, Vanguard in the Charr Homelands, and Asura on the Tarnished Coast. (There are no
  vanquishing rewards that progress the Deldrimor rank.)" Team chat: ""We have vanquished 0 foe[s]!"
  appears in team chat if you call the Vanquisher kill counter before the area has been vanquished. "We
  have vanquished every foe in the area!" appears ... after".
- **Who:** the party's copy holds the count; the title and the map icon are the character's ("If this
  is the first time you vanquished that area").
- **How long, what ends it:** "Should every member of your party reach 60% Death Penalty before
  completely vanquishing the area, your party will be defeated and be returned to its originating
  outpost. In contrast, if you complete a vanquish and then trigger new spawns (e.g. from a quest),
  those foes are not counted as part of your total; you still get credit at the original number."
  Death_Penalty: "Death Penalty is reset when the party enters an outpost." and "gaining 75 experience
  will remove 1% DP: killing enemies ..., completing a vanquish or quest all count."
- **Repeat:** "An area can be vanquished multiple times, allowing you to repeat an area to gain the
  rewards." "Specific weekly bonuses can increase these rewards."
- **Party size:** "You can increase your party size for vanquishing by starting from an outpost further
  along in the campaign; this is often called caravan vanquishing. Since you will not be able to enter
  outposts along the way". Prophecies, every row (Outpost / Party size / Vanquishable areas): Yak's
  Bend / 6 / all Ascalon areas; Temple of the Ages / 8 / "WEST: all western Kryta areas and Maguuma
  Jungle areas. EAST: all eastern Kryta areas (except Watchtower Coast), Northern Shiverpeaks areas and
  Ascalon areas."; Camp Rankor or Deldrimor War Camp / 8 / Dreadnought's Drift and Lornar's Pass; Mouth
  of Torment (requires Nightfall) / 8 / "all Crystal Desert areas, using the teleporter in Crystal
  Overlook to enter the Arid Sea." Nightfall: Beknur Harbor or Blacktide Den / 8 / Zehlon Reach;
  Dajkah Inlet / 8 / Plains of Jarin ("Dockmaster Dimedeh will teleport the party to Kamadan: all
  players, any henchmen available in Kamadan, and up to three heroes per player (maximum of six, for
  two players)."). Post-mission caravans (Mission / Arrival point / Party composition): Blacktide Den /
  Sunspear Great Hall / "Same as Dajkah Inlet above (players, henchmen available in the hall, and up to
  three heroes per player)."; Venta Cemetery / Kamadan / "Same as Dajkah Inlet above (players, local
  henchmen, up to three heroes per player)."; Abaddon's Gate / Kamadan / "Players only (speak to
  Volatiss in the Throne of Secrets to be transported back to Istan)."
- **Explorable area kill counts, every row of the page's tables** (Region | Explorable Area | Average
  | Min Kills | Max Kills | Notes):

  - Explorable area kill counts:
    - note: "Hidden foes are noted in the rightmost column, but it's worth to check out the specific areas' page for a list of difficult enemies, bugs and other pitfalls."
  - Prophecies:
    - Southern Shiverpeaks | Grenth's Footprint | 241 | 238 | 243
    - Ring of Fire Islands | Perdition Rock | 230 | 215 | 246
    - Crystal Desert | Diviner's Ascent | 135 | 108 | 159
    - Crystal Desert | Prophet's Path | 300 | 214 | 317
    - Crystal Desert | Salt Flats | 200 | 146 | 255
    - Crystal Desert | Skyward Reach | 162 | 162 | 178
    - Crystal Desert | The Arid Sea | 110 | 87 | 137
    - Crystal Desert | The Scar | 250 | 233 | 274
    - Crystal Desert | Vulture Drifts | 230 | 207 | 261
    - Southern Shiverpeaks | Dreadnought's Drift | 115 | 111 | 124
    - Southern Shiverpeaks | Frozen Forest | 310 | 304 | 323
    - Southern Shiverpeaks | Ice Floe | 207 | 187 | 233
    - Southern Shiverpeaks | Icedome | 130 | 120 | 141
    - Southern Shiverpeaks | Lornar's Pass | 286 | 270 | 301
    - Southern Shiverpeaks | Mineral Springs | 195 | 182 | 208 | There are hidden Azure Shadows in the cave leading towards the Ancient Seer, hidden Frost Wurms at Maw the Mountain Heart's spawn point, and an occasional hidden Juniper Bark near Pinesouls.
    - Southern Shiverpeaks | Snake Dance | 350 | 300 | 418
    - Southern Shiverpeaks | Spearhead Peak | 215 | 208 | 234
    - Southern Shiverpeaks | Talus Chute | 395 | 375 | 420
    - Southern Shiverpeaks | Tasca's Demise | 93 | 78 | 109
    - Southern Shiverpeaks | Witman's Folly | 100 | 88 | 112
    - Maguuma Jungle | Dry Top | 55 | 50 | 62
    - Maguuma Jungle | Ettin's Back | 195 | 166 | 220
    - Kryta | Majesty's Rest | 65 | 44 | 85 | All the visible enemies are concentrated in the eastern half, so it is recommended to start from Temple of the Ages and approach from Talmark Wilderness.
    - Maguuma Jungle | The Falls | 300 | 279 | 327
    - Maguuma Jungle | Tangle Root | 210 | 191 | 239
    - Maguuma Jungle | Sage Lands | 240 | 176 | 296
    - Maguuma Jungle | Silverwood | 210 | 185 | 221
    - Maguuma Jungle | Mamnoon Lagoon | 58 | 55 | 60
    - Maguuma Jungle | Reed Bog | 85 | 64 | 107
    - Kryta | Cursed Lands | 76 | 72 | 83 | There are a lot of hidden Grasping Ghouls.
    - Kryta | Kessex Peak | 190 | 156 | 205 | Has hidden foes.
    - Kryta | Nebo Terrace | 150 | 138 | 226 | There are hidden Spined Aloes in the northwestern area.
    - Kryta | North Kryta Province | 185 | 126 | 241 | Has hidden foes.
    - Kryta | Scoundrel's Rise | 68 | 63 | 105
    - Kryta | Watchtower Coast | 160 | 135 | 176 | There are usually a few hidden Spined Aloes near the Oakhearts.
    - Kryta | Stingray Strand | 150 | 150 | 170 | Has hidden Large Spined Aloes throughout the area.
    - Kryta | Tears of the Fallen | 64 | 64 | 72 | A group of Bog Skale Icetooths may be difficult to spot in the southwestern corner, across a gap from Arris Weston.
    - Kryta | The Black Curtain | 230 | 207 | 306 | Has many hidden foes.
    - Kryta | Twin Serpent Lakes | 185 | 171 | 194 | A Spined Aloe is hidden between Ancient Oakhearts.
    - Northern Shiverpeaks | Anvil Rock | 233 | 209 | 252
    - Northern Shiverpeaks | Griffon's Mouth | 45 | 42 | 53
    - Northern Shiverpeaks | Iron Horse Mine | 180 | 160 | 194
    - Northern Shiverpeaks | Traveler's Vale | 196 | 163 | 191 | There are hidden Juniper Barks throughout the area.
    - Northern Shiverpeaks | Deldrimor Bowl | 185 | 150 | 210
    - Ascalon | Ascalon Foothills | 55 | 51 | 59
    - Ascalon | Diessa Lowlands | 350 | 271 | 393 | There are many hidden groups of devourers on the eastern half of the map, with a large number of them closely-packed in the tar-filled northeastern end. As such, it is recommended to clear the rest of the map before venturing to the northeastern corner.
    - Ascalon | Dragon's Gullet | 130 | 117 | 176 | Has hidden Devourers.
    - Ascalon | Eastern Frontier | 190 | 180 | 216 | There are many hidden Devourer groups in this area, concentrated mostly in the southern half.
    - Ascalon | Flame Temple Corridor | 100 | 96 | 122 | Has hidden Devourers.
    - Ascalon | Old Ascalon | 245 | 200 | 304 | The Eastern portion has numerous Devourer and Crown of Thorns pop-ups.
    - Ascalon | Regent Valley | 150 | 129 | 178 | There are many hidden Devourers in this area.
    - Ascalon | Pockmark Flats | 170 | 135 | 234 | There are numerous Devourer pop-ups throughout the zone, with a large number in the northern valley surrounding the Searing Crystal.
    - Ascalon | The Breach | 130 | 100 | 134 | Has hidden Devourers and Crown of Thorns.
    - Kryta | Talmark Wilderness | 225 | 185 | 244 | There are hidden Fog Nightmares throughout the area, encountered either alone or in pairs.
  - Beyond:
    - Kryta | Nebo Terrace (War in Kryta) | 240 | 205 | 272
    - Kryta | Kessex Peak (War in Kryta) | 154 | 186
    - Kryta | North Kryta Province (War in Kryta) | 190 | 166 | 213
    - Kryta | Scoundrel's Rise (War in Kryta) | 66-67 | 65 | 70
    - Kryta | Talmark Wilderness (War in Kryta) | 195 | 183 | 212
    - Kryta | Twin Serpent Lakes (War in Kryta) | 135 | 121 | 150
    - Kryta | Watchtower Coast (War in Kryta) | 155 | 120 | 234 | Has hidden Peacekeepers and Spined Aloes.
    - Kryta | The Black Curtain (War in Kryta) | 290 | 263 | 309 | There are a lot of hidden creatures in this area.
    - Kryta | Cursed Lands (War in Kryta) | 86 | 78 | 89
    - note: "Total gold reward accumulated from vanquishing these areas averages to about 49."
    - note: "The War in Kryta versions of explorable areas contain significantly harder foes than their regular counterparts."
    - note: "All areas in Prophecies other than Watchtower Coast can be vanquished with a full party of 8 players. See this section section for details."
  - Factions:
    - Kaineng City | Bukdek Byway | 135 | 63 | 228
    - Shing Jea Island | Zen Daijun (explorable area) | 163 | 160 | 166
    - Shing Jea Island | Sunqua Vale | 135 | 98 | 152
    - Shing Jea Island | Kinya Province | 115 | 83 | 146
    - Shing Jea Island | Minister Cho's Estate (explorable area) | 210 | 183 | 220
    - Shing Jea Island | Saoshang Trail | 33 | 28 | 37
    - Shing Jea Island | Panjiang Peninsula | 183 | 131 | 235
    - Shing Jea Island | Jaya Bluffs | 195 | 163 | 202
    - Shing Jea Island | Haiju Lagoon | 160 | 158 | 205
    - The Jade Sea | Boreas Seabed (explorable area) | 200 | 147 | 237
    - The Jade Sea | Unwaking Waters (explorable area) | 146 | 134 | 158
    - The Jade Sea | Gyala Hatchery (explorable area) | 195 | 183 | 209
    - The Jade Sea | Maishang Hills | 185 | 150 | 274
    - The Jade Sea | Archipelagos | 197 | 156 | 238
    - The Jade Sea | Mount Qinkai | 140 | 110 | 190
    - The Jade Sea | Rhea's Crater | 240 | 224 | 271
    - The Jade Sea | Silent Surf | 259 | 235 | 283
    - Echovald Forest | Arborstone (explorable area) | 309 | 245 | 372
    - Echovald Forest | The Eternal Grove (explorable area) | 241 | 226 | 256
    - Echovald Forest | Drazach Thicket | 225 | 207 | 281
    - Echovald Forest | Mourning Veil Falls | 215 | 200 | 227
    - Echovald Forest | Ferndale | 245 | 225 | 346
    - Echovald Forest | Melandru's Hope | 177 | 157 | 228
    - Echovald Forest | Morostav Trail | 297 | 269 | 318
    - Kaineng City | Pongmei Valley | 146 | 127 | 175
    - Kaineng City | Xaquang Skyway | 161 | 153 | 168
    - Kaineng City | Nahpui Quarter (explorable area) | 110 | 96 | 112 | Has hidden groups of Jade Brotherhood.
    - Kaineng City | Raisu Palace (explorable area) | 255 | 242 | 264
    - Kaineng City | Shadow's Passage | 14 | 6 | 39
    - Kaineng City | Wajjun Bazaar | 220 | 70 | 271
    - Kaineng City | Shenzun Tunnels | 240 | 180 | 256
    - Kaineng City | Sunjiang District (explorable area) | 205 | 195 | 210
    - Kaineng City | Tahnnakai Temple (explorable area) | 125 | 121 | 134
  - Beyond:
    - Kaineng City | Shadow's Passage (Winds of Change) | 31 | 22 | 39
    - Kaineng City | Shenzun Tunnels (Winds of Change) | 218 | 216 | 220
    - Echovald Forest | Morostav Trail (Winds of Change) | 272 | 268 | 275
    - The Jade Sea | Rhea's Crater (Winds of Change) | 207 | 207 | 207
    - Kaineng City | Bukdek Byway (Winds of Change) | 132 | 132 | 132
    - The Jade Sea | Silent Surf (Winds of Change) | 225 | 225 | 225
    - Shing Jea Island | Zen Daijun (Winds of Change) | 297 | 254 | 339
    - Kaineng City | Pongmei Valley (Winds of Change) | 124 | 120 | 127
    - Shing Jea Island | Haiju Lagoon (Winds of Change) | 75 | 56 | 94
    - Shing Jea Island | Minister Cho's Estate (Winds of Change) | 200 | 182 | 243
    - Kaineng City | Sunjiang District (Winds of Change) | 168 | 140 | 195
    - note: "Total gold reward accumulated from vanquishing these areas averages to about 30."
    - note: "The Winds of Change versions of explorable areas contain significantly harder foes than their regular counterparts."
    - note: "The areas on the Western and Eastern halves of Shing Jea Island can only be vanquished with a maximum party size of 4 or 6 respectively."
  - Nightfall:
    - Istan | Plains of Jarin | 209 | 188 | 229
    - Istan | Cliffs of Dohjok | 121 | 113 | 201
    - Istan | Zehlon Reach | 243 | 222 | 264
    - Istan | Fahranur, The First City | 220 | 196 | 244
    - Istan | Lahtenda Bog | 401 | 356 | 611
    - Istan | Issnur Isles | 350 | 339 | 361
    - Istan | Mehtani Keys | 246 | 210 | 281
    - Kourna | Bahdok Caverns | 281 | 258 | 304
    - Kourna | Barbarous Shore | 177 | 153 | 201
    - Kourna | Arkjok Ward | 324 | 279 | 368
    - Kourna | Dejarin Estate | 249 | 230 | 268
    - Kourna | The Floodplain of Mahnkelon | 232 | 200 | 281
    - Kourna | Gandara, the Moon Fortress | 94 | 64 | 124
    - Kourna | Jahai Bluffs | 281 | 251 | 310
    - Kourna | Marga Coast | 292 | 254 | 330
    - Kourna | Sunward Marches | 297 | 267 | 327
    - Kourna | Turai's Procession | 195 | 163 | 219
    - Vabbi | Garden of Seborhin | 261 | 214 | 307
    - Vabbi | Holdings of Chokhin | 234 | 220 | 248
    - Vabbi | Resplendent Makuun | 182 | 150 | 206
    - Vabbi | The Hidden City of Ahdashim | 231 | 205 | 257
    - Vabbi | The Mirror of Lyss | 204 | 158 | 261
    - Vabbi | Forum Highlands | 289 | 243 | 334
    - Vabbi | Vehjin Mines | 173 | 139 | 212
    - Vabbi | Vehtendi Valley | 242 | 225 | 259
    - Vabbi | Yatendi Canyons | 212 | 191 | 232
    - Vabbi | Wilderness of Bahdza | 168 | 159 | 176
    - The Desolation | Crystal Overlook | 196 | 190 | 201
    - The Desolation | Joko's Domain | 382 | 326 | 438
    - The Desolation | The Shattered Ravines | 310 | 278 | 341
    - The Desolation | The Alkali Pan | 300 | 281 | 326
    - The Desolation | The Sulfurous Wastes | 329 | 237 | 421
    - The Desolation | Poisoned Outcrops | 227 | 176 | 277
    - The Desolation | The Ruptured Heart | 240 | 236 | 243
    - note: "Total gold reward accumulated from vanquishing these areas averages to about 42."
    - note: "Vanquishing all areas will grant approximately 21k Sunspear points and 20k Lightbringer points in addition to any bounties taken."
    - note: "All areas in Istan can be vanquished with a full party of 8 players. See this section section for details."
  - Eye of the North:
    - note: "Warning: This key section of the article is incomplete. You can help the Guild Wars Wiki by expanding it."
    - Far Shiverpeaks | Varajar Fells | 502 | 463 | 541
    - Far Shiverpeaks | Jaga Moraine | 271 | 251 | 290
    - Far Shiverpeaks | Ice Cliff Chasms | 152 | 141 | 163
    - Far Shiverpeaks | Norrhart Domains | 258 | 229 | 286
    - Far Shiverpeaks | Bjora Marches | 236 | 220 | 252
    - Far Shiverpeaks | Drakkar Lake | 429 | 330 | 527
    - Tarnished Coast | Verdant Cascades | 288 | 268 | 308
    - Tarnished Coast | Sparkfly Swamp | 332 | 310 | 353
    - Charr Homelands | Sacnoth Valley | 429 | 390 | 468
    - Tarnished Coast | Magus Stones | 389 | 367 | 409
    - Charr Homelands | Grothmar Wardowns | 217 | 189 | 240
    - Charr Homelands | Dalada Uplands | 292 | 278 | 306
    - Tarnished Coast | Arbor Bay | 469 | 375 | 563
    - Tarnished Coast | Riven Earth | 280 | 260 | 299
    - Tarnished Coast | Alcazia Tangle | 229 | 220 | 237
    - note: "Total gold reward accumulated from vanquishing these areas averages to about 24."
  - On the "about 49", "about 30", "about 42" and "about 24" totals the wiki follows the number with a
    currency icon the scrape drops; unit not in the text. A row with fewer than three numbers (Kessex
    Peak (War in Kryta): "154 | 186") is as the scrape gives it.

- **Exceptions:** Bug: "The hard mode version of the World Map will mark all explorable areas in Tyria
  as if each is available for vanquishing, even if your character has only started either Prophecies or
  Eye of the North. The bug also applies to missions and dungeons, but only shows up if your account is
  linked to both campaigns." Anomaly: "There is at least one area in which the kill counter might not
  properly reflect progress under some narrow conditions. For details, see the Wajjun Bazaar article."
  The Eye of the North section carries "This key section of the article is incomplete." Trivia:
  "Faction or reputation points are awarded for vanquishing since the November 13, 2008 update."
- **Ledger:** E174 agrees (one single-tier track per campaign, 54 / 33 / 34, Legendary at three). E169
  (`250 VanquishBitsInit` in the login burst) agrees that vanquished areas are kept per character. E9
  and E10 (gold and XP from vanquishing) agree. R31 (enemies spawn once, no respawn unless scripted)
  agrees with "Resurrected foes" not counting and with the count being of spawned foes. R43 (aggro
  bubble) is not touched. R33 (ticking configurable) - the kill counter includes "all enemy deaths,
  even those not caused by the player's party", which needs foes simulated while not engaged; noted, not
  judged.

### Q40. Vanquisher and Legendary Vanquisher titles

- **Pages:** `Vanquish.html`, `Legendary_Vanquisher.html` (met; same family).
- **Tables, every row:** Vanquisher (Title / Campaign / Areas vanquished): Tyrian Vanquisher /
  Prophecies / 54; Canthan Vanquisher / Factions / 33; Elonian Vanquisher / Nightfall / 34. "1 These
  titles are distinct single-level tracks; each one counts towards the Kind of a Big Deal title track."
  Legendary Vanquisher: "Total maxed vanquisher 3".
- **Who:** the character ("Title type: Character"). **How long:** permanent.
- **Interactions:** Zaishen Vanquish trivia (Q16): the 15 Eye of the North areas "will contribute 225
  points toward the Master of the North title".
- **Ledger:** E170 (VanquisherTyria id 25; Tyrian Vanquisher 54 areas) and E174 agree.

### Q41. Cartographer (map exploration)

- **Pages:** `Cartographer.html` (= `Cartography.html`), `Mission_map.html`, `The_Great_Northern_Wall.html`.
- **What it is:** "a title awarded to a character who explores 100% of each continent's map. There are
  separate title tracks for each campaign".
- **Table, every row** (Tier / Prophecies / Factions / Nightfall / Exploration of continent): 1 Tyrian
  Explorer / Canthan Explorer / Elonian Explorer / 60%; 2 Tyrian Pathfinder / Canthan Pathfinder /
  Elonian Pathfinder / 70%; 3 Tyrian Trailblazer / Canthan Trailblazer / Elonian Trailblazer / 80%; 4
  Tyrian Cartographer / Canthan Cartographer / Elonian Cartographer / 90%; 5 Tyrian Master Cartographer
  / Canthan Master Cartographer / Elonian Master Cartographer / 95%; 6 Tyrian Grandmaster Cartographer /
  Canthan Grandmaster Cartographer / Elonian Grandmaster Cartographer / 100%. Legendary Cartographer:
  "Total maxed cartographer 3"; "A character obtains the title Legendary Cartographer automatically once
  all three continent-specific cartography titles are obtained."
- **What starts it:** moving through the map: "You need to "push" your character against the edges of
  each area in order to "scrape" the edges of the map (commonly referred to as "Wall hugging"). Whilst
  most of the fog can be uncover this way, smaller remote pieces requires to stand in a specific spot,
  sometimes looking toward a specific direction or waiting a few moments".
- **What it reads:** the character's position (and, by the note, camera: "give a spin to your camera,
  it sometimes triggers the uncovering"); cinematics: "Watching the Fort Aspenwood ... and the Jade
  Quarry ... cinematics unfogs areas".
- **What it changes:** the character's uncovered map; "There is some leeway built into the three
  titles: uncovering the entire map would add up to more than 100% on each continent." The Great
  Northern Wall: "Complete exploration of this mission contributes approximately 0.9% to the
  Cartographer title."
- **Who:** the character. **How long:** permanent. Mission_map, by contrast, is per visit: "The path
  that you have traveled is represented by red dots." and "If you are disconnected ... and rejoin, your
  trail of red dots will disappear."
- **Exceptions:** "Some areas can only be explored during a mission with a time constraint". Trivia:
  teleporting with player skills once gave percentage, removed "February 21, 2013".
- **Ledger:** E170 (Cartographer 600/700/800/900/950/1000 per-mille, CartographerProphecies id 1) agrees
  with 60%-100%. E157 (a per-mille track with a 1000 maximum) agrees.

### Q42. Cinematic (what it does to the copy)

- **Pages:** `Cinematic.html`, `Reconnect_after_disconnect.html`, `Survivor.html`, `Scrying_Pool.html`,
  `Cartographer.html`, `The_Great_Northern_Wall.html`.
- **What it is:** "a cutscene that appears during a mission or quest and gives the player historical
  and/or tactical information about it. Most missions have a cinematic in the middle, and another one
  after completing the mission."
- **What starts it:** a mission or quest step (start, middle, end); "When a cinematic is displayed upon
  the first entry into a mission outpost, there is usually an NPC available in the outpost to redisplay
  the cinematic (excluding Prophecies outposts)."
- **What it reads:** the party; the party leader ("During cinematics, the party leader is the character
  doing the talking (if any) for the party." The Great Northern Wall dialogue is written "<Party
  leader>:").
- **What it changes, quoted:** "During a cinematic, all party members will appear in the cinematic,
  even the ones that were dead prior to the start of the cinematic. After a cinematic, all dead party
  members will be resurrected with 1 health. Minions do not lose health during cinematics." Skip vote:
  "All players need to select "Skip" to bypass the remainder of the cinematic." Redisplay in an
  outpost: "Redisplaying a cinematic via an NPC in the outpost will remove the player from the party."
- **Who:** the party in the copy.
- **How long:** the cinematic's length, or until every player skips.
- **Interactions:** reconnect: "If you are disconnected during a cinematic and manage to reconnect, you
  will not be able to see the scene." Reconnect page: "Attempting to reconnect during a cinematic will
  not allow you to reconnect." Masterless minions: "Minions that are masterless prior to the start of a
  cinematic will often attack and possibly kill defenseless allied non-player characters and
  characters." Survivor: "Cinematic deaths" do not reset progress, but "Dying during certain mission
  cinematics, most notably the one at the end of Vizunah Square, during which time any party minions
  become unbound and then attack team members" does. Cartographer: cinematics can unfog map areas.
  Bonfaaz Burntfur "can be seen in the first cinematic and when the cinematic is skipped, but will be
  removed from the game when the Charr advance towards the wall." Scrying Pool replays cinematics
  (Q43).
- **Exceptions, Bugs quoted:** "On a computer with a slow connection it is possible to connect during the
  cinematic and be able to walk around while the other party members are still viewing it." "If an
  opening cinematic is skipped before someone loads it, they can be separated from their group and will
  start the mission separately."
- **Ledger:** R67 (character creation plays a cinematic, then spawns the character) - a cinematic
  outside a mission, consistent. E51 (the client refuses to offer a drop during a cinematic) agrees
  that the client knows a cinematic state. No R or E number on the skip vote or on the resurrection at
  1 health.

### Q43. Scrying Pool (replaying visions, cinematics and Eye of the North missions)

- **Pages:** `Scrying_Pool.html`.
- **What it is:** an interactive object in the Hall of Monuments "which shows visions while playing
  through Eye of the North and Hearts of the North. The pool can also be used to replay cinematics that
  a character has already seen or redo major quest missions from the Eye of the North storyline and the
  Heart of the North missions."
- **What it reads:** what the character has seen and completed: "(options available after first
  watching the respective respective cinematics)"; "(options available after first completing the
  respective missions)"; whether a new vision is due ("When it is time for you to see the next vision,
  your effects monitor will display Call of the Eye when not in a guild hall, outpost or town.").
- **What it changes:** plays a chosen cinematic; "I seek guidance." sends the character into a listed
  mission (Against the Charr, Warband of Brothers, Assault on the Stronghold, Blood Washes Blood, Curse
  of the Nornbear, The Elusive Golemancer, A Gate Too Far, Genius Operated Living Enchanted
  Manifestation, Destruction's Depths, Finding the Bloodstone, A Time for Heroes); Hearts of the North
  stories send the character to Auspicious Beginnings, A Vengeance of Blades, Shadows in the Jungle,
  Rise.
- **Who:** the character's record of seen cinematics and completed missions.
- **Exceptions, Bugs quoted:** "If you fail to activate a vision before the next one is available, that
  vision will not show up for that character until they finish the Against the Destroyers." "Against
  the Destroyers sub-quests for which you have earned but not accepted the reward are counted among
  those you have completed and so the wrong vision will be shown."
- **Ledger:** none.

### Q44. Resign (leaving a mission or explorable as a party)

- **Pages:** `Resign.html`, `Map_travel.html`, `Party_window.html`, `Death_Penalty.html`, `Survivor.html`.
- **What it is:** "a player-controlled mechanism that allows the party to leave a mission or explorable
  area as a group and without additional penalty. All player members of the party must use the special
  command, /resign or /giveup before the party leader receives the prompt to return the group to the
  last visited outpost/town."
- **What it changes:** "In PvE, party members (including heroes) will appear to die. However, there is
  no associated Death Penalty and resignation never affects progress towards the Survivor title. While
  in an Eye of the North mission which starts from an explorable area, resigning will place the party
  back in the explorable area (near the NPC that sent the party into the mission) instead of an
  outpost/town and remove all Death Penalty." Party_window: "When a party wipes or resigns, party
  leaders can return the party to the outpost from whence they came." Death_Penalty: DP is reset "when
  the party resigns, even if the resign doesn't move the party to an outpost."
- **Who:** the party (every player must resign).
- **Exceptions:** "If your party entered an explorable area through a portal from an outpost/town, your
  party will spawn next to the portal for that same explorable area in the (last visited) outpost/town
  after resigning" after a rezone through that portal, "until the party map travels". Challenge
  mission countdown Bug (Q30).
- **Ledger:** R82 (map travel from an explorable in a multi-player party asks to leave) agrees with
  Map_travel: "If any other member of the party tries to map travel (or the leader tries to travel
  while in an explorable area), they will receive a message saying they must leave their party to do
  this." R18 (leadership never changes) - Party_window: "If you leave a party where you are a leader,
  the party is not disbanded, the next player in the list assumes control." A leader leaving is not R18's
  subject; noted only.

### Q45. Hard mode (as it applies to quests, missions, dungeons and vanquishing)

- **Pages:** `Hard_mode.html`.
- **What it is:** "a more challenging version of Guild Wars that is unlocked for an account when any
  character completes a campaign, for that campaign. Any level 20 character on that account can choose
  to take on greater numbers of tougher foes in exchange for increased rewards".
- **What starts it:** "You unlock a campaign's hard mode for your account by completing that campaign's
  final mission with any character. ... Prophecies: Hell's Precipice; Factions: Imperial Sanctum;
  Nightfall: Abaddon's Gate; Eye of the North: A Time for Heroes". The Party Formation panel then shows
  Normal and Hard buttons.
- **What it reads:** every party member's eligibility: "if a character who is not eligible for hard mode
  joins your party, your party will receive the following message: "Hard mode has been disabled.
  <Character name> does not meet the requirements for Hard Mode.""
- **What it changes for this group:** "Hard mode quests can only be completed while playing in hard
  mode."; "the time limit for mission rewards is extended in hard mode for most timed missions";
  "Resurrection Shrines will not work if every party member has 60% Death Penalty; a wipe will return
  your party to the last town or outpost."; "Chests opened by keys are replaced by Locked Chests
  (requiring Lockpicks)"; "rewards from chests at the end of dungeons and elite missions are doubled;
  this includes the number of gemstones from chests in the Domain of Anguish."; "Party members are
  automatically granted a buff that boosts earned experience by 50%."; titles Vanquisher and Guardian.
  NPC level tables, every row: Allies (Normal / Hard): 0...20 / 20; 20...30 / No change. Non-boss foes:
  0 / 20; 0...4 / 22; 3...9 / 23; 10...14 / 24; 15...19 / 25; 20...24 / 26; 26 / 29; 26...28 / 30;
  29...30 / 32; 31 / 33; 34 / 36...40. Bosses: 5...8 / 26; 9...15 / 27; 14...18 / 28; 19...22 / 29;
  24...28 / 30; 30 / 32; 34 / 36; 38 / 40. (The rows are as the scrape lays them out; the page says the
  levels "generally conform to the pattern below; however, there are a number of exceptions".)
- **Who:** the account (unlock), the party (mode), the character (level 20).
- **Ledger:** no R or E number on hard mode.

---------------------------------------------------------------------------------------------------

## Part 2: where it sits

Terms are the fields and terms of `config/flavors/Vanilla/World/skills/terms.json`, written
`field.term`. "no term" gives the wiki's phrase.

| entry | part of the simulation, and why | events waited for or caused | what it keeps |
|---|---|---|---|
| Q1 Quest | the running copy of a map for objectives and spawns, outside the running map for the log, acceptance and abandon (abandon is an outpost action), because the log is the character's and lives between maps | waits for: no term "an NPC is spoken to", no term "the quest is accepted", `when.creature_dies`, `when.party_kills`, `when.in_area`, `when.item_used`, `if.holding_item`; causes: `do.objective_progress`, `do.gain_experience`, `do.inventory_item`, `do.title_points`, `do.gain_faction`, `do.capture_skill`, `do.travel_to_map`, `do.say_message` | saved with the character (log, completion); state for the run of the copy (objective progress in an area, Q20) |
| Q2 Quest giver and markers | map content (who offers a quest, where a marker points), because markers are placed by the map's NPCs and objectives | waits for: no term "a quest is selected in the log"; causes: no term "a marker is shown" (`do.reveal_hidden` is the nearest term, "hidden objects are revealed or shown on the compass") | nothing beyond the selected quest kept with the character |
| Q3 Quest log | outside the running map (the character between maps) | waits for: no term "Abandon is pressed" | saved with the character |
| Q4 Primary quest | outside the running map for unlocks, map content for its steps | causes: no term "an outpost or mission is unlocked" | saved with the character |
| Q5 Secondary quest | as Q1 | as Q1 | saved with the character |
| Q6 Quest traits | scheduling many copies (solo quests and mini-missions create their own instance), the simulation contract for "summoning stones" disabled | causes: `do.travel_to_map`; `rule.usage_condition` ("Some abilities are disabled during solo quests") | state for the run of the copy |
| Q7 Quest-driven spawns | map content, because what spawns is decided at the copy's creation from the party's quests | waits for: no term "the copy is created with these quests active"; causes: `do.summon_creature` (the nearest term; the wiki's phrase is "create spawns") | state for the run of the copy |
| Q8 Quest reward | outside the running map (handed out by an NPC, usually in a town; a few automatically) | causes: `do.gain_experience`, `do.title_points`, `do.gain_faction`, `do.capture_skill`, `do.inventory_item`; no term "gold is given" | saved with the character |
| Q9 Skill quests | outside the running map | causes: `do.capture_skill`; reads `if.profession` | saved with the character |
| Q10 Repeatable quests | outside the running map (re-offer), the running copy for area-specific ones | ends: `ends.zoning` ("need to be completed before exiting the area") | saved with the character; area quests for the run of the copy |
| Q11 Quest item | the running copy (drops and chests), then the character's inventory | waits for: `when.creature_dies`; causes: `do.inventory_item` | saved with the character (inventory) |
| Q12 Bundle | the mechanics model (a held object that changes what a body can do) | `do.bundle`, `when.bundle_dropped`, `ends.bundle_dropped`, `ends.zoning`, `when.self_dies`, `if.holding_item`, `rule.bundle_rule` | state for the run of the copy |
| Q13 Zaishen Challenge Quests | outside the running map (signposts and turn-in in outposts; a world-wide daily rotation) | waits for: no term "the daily rotation changes" (`ends.period_ends` is the nearest term) | saved with the character (held quests, completion per rotation day) |
| Q14 Zaishen Mission | outside the running map; completion read from the mission (Q26) | waits for: no term "the mission is completed", no term "the mission is completed in hard mode" | saved with the character |
| Q15 Zaishen Bounty | outside the running map; completion from the running copy | waits for: `when.creature_dies` with `if.creature_type` (a named boss) | saved with the character |
| Q16 Zaishen Vanquish | outside the running map; completion from the running copy (Q39) | waits for: no term "the area is vanquished" | saved with the character |
| Q17 Zaishen Combat | outside the running map; completion from PvP matches | waits for: no term "a PvP match is won" | saved with the character |
| Q18 Zehnchu and coins | outside the running map | causes: `do.inventory_item`, `do.gain_experience`, `do.title_points` | saved with the character |
| Q19 Wanted by the Shining Blade | outside the running map; completion from the running copy | waits for: `when.creature_dies` with `if.creature_type` | saved with the character |
| Q20 Vanguard quests | the running copy for spawns (levels from the party) and progress, outside the running map for the daily offer | waits for: `when.creature_dies`, `if.level_or_rank`; causes: `do.summon_creature` (spawn), `do.put_lasting_effect` (the armor boost; the wiki's phrase "armor boost while in any explorable area"), `do.no_drops_or_experience` (Vanguard foes "do not drop any loot") | state for the run of the copy (progress "is not stored"); the quest saved with the character |
| Q21 Nicholas the Traveler | map content (a weekly placed NPC) and outside the running map (the account's weekly gift count) | waits for: no term "an NPC is spoken to"; causes: `do.inventory_item` | saved with the account (gifts per week per location) |
| Q22 Nicholas Sandford | map content and the account | as Q21 | saved with the account (gifts per day) |
| Q23 Weekly bonuses | outside the running map (world-wide setting read by rewards) | `ends.period_ends` | nothing per character |
| Q24 Mission | scheduling many copies (the mission's own instance, its start and end) and map content (its objectives) | waits for: `if.allies_dead` (the wiki's phrase "Should your entire party die"), no term "the mission is completed"; causes: `do.travel_to_map` | state for the run of the copy; completion saved with the character |
| Q25 Entering a mission | scheduling many copies (the countdown and the move of the party into a new copy) | waits for: no term "Enter Mission is pressed", no term "a mission starter is answered"; causes: `do.travel_to_map` | nothing |
| Q26 Mission rewards | outside the running map for what is kept, the running copy for the timer and the bonus count | waits for: no term "the mission is completed", no term "completion time", `if.is_alive` (surviving NPCs); causes: `do.gain_experience`, `do.title_points`, `do.gain_faction`; no term "a skill point is given", no term "gold is given" | saved with the character (reward levels earned, once per character) |
| Q27 Mission objectives | map content (the objectives and their steps) inside the running copy | waits for: `when.in_area`, `when.creature_dies`, `if.is_alive`, `if.holding_item`, `when.item_used`; causes: `do.objective_progress`, `do.change_meter` (Mission Progress panel), `do.say_message`, `do.kill` (the mission timer "will ... eventually kill the party"), `do.open_door`, `do.unlock` | state for the run of the copy |
| Q28 Leaving a mission or dungeon | scheduling many copies (the copy ends, the party is moved) and outside the running map (Unclaimed Items) | waits for: no term "the mission is completed", no term "a countdown ends"; causes: `do.travel_to_map` | Unclaimed Items saved with the character until claimed or the next explorable |
| Q29 Protector and Guardian | outside the running map (titles) | waits for: no term "Master's reward earned in normal / hard mode"; causes: `do.title_points` | saved with the character |
| Q30 Challenge mission | scheduling many copies and map content (scores) | causes: `do.objective_progress`, `do.change_meter`, `do.gain_faction`, `do.inventory_item` | state for the run of the copy; ladder scores outside the game |
| Q31 Elite mission | scheduling many copies and map content | waits for: `when.creature_dies` (the final boss); causes: `do.summon_creature` (chest and spawns after Mallyx) | state for the run of the copy |
| Q32 Bonus Mission Pack | scheduling many copies (solo copy), the mechanics model (the skill bar is replaced) | causes: `do.replace_skill`, `do.transform`, `do.travel_to_map`, `do.no_drops_or_experience` | saved with the character (book pages) and the account (discovery stories) |
| Q33 Storybook | outside the running map | waits for: no term "the mission is completed while the book is carried" | saved with the character (the book is an item) |
| Q34 Dungeon | scheduling many copies (chained levels, the 3-minute end timer and teleport) and map content | waits for: `when.creature_dies` (end boss), no term "every player has used the chest"; causes: `do.travel_to_map`, `do.summon_creature` (chest) | state for the run of the copies (progress reset on exit); completion and map icon saved with the character |
| Q35 Keys and locks | map content inside the running copy | waits for: `when.creature_dies`; causes: `do.unlock`, `do.open_door`, `do.say_message` | state for the run of the copy (the party's key count) |
| Q36 Chests | map content (placement, quest chests) inside the running copy; drops are another group's | waits for: `when.item_used` (nearest; the wiki's phrase "when used"), `when.creature_dies`; causes: `do.inventory_item` | state for the run of the copy (opened once per individual) |
| Q37 Hidden Treasure | map content inside the running copy | waits for: `do.reveal_hidden` (Light of Deldrimor); causes: `do.inventory_item`, no term "gold is given" | state for the run of the copy ("once per visit") |
| Q38 Master Dungeon Guide | outside the running map | causes: `do.title_points`, `do.gain_experience`, no term "gold is given" | saved with the character |
| Q39 Vanquish | the running copy of a map (a count over its spawned foes) | waits for: `when.creature_dies`, `if.creature_type` (summoned, resurrected, popup, passive animal), `if.allegiance`; causes: `do.gain_experience`, `do.title_points`, `do.gain_faction`, `do.say_message`; ends by `do.death_penalty` reaching 60% for every member (no term "the party is defeated") | state for the run of the copy (the count); saved with the character (areas vanquished) |
| Q40 Vanquisher titles | outside the running map | causes: `do.title_points` | saved with the character |
| Q41 Cartographer | the running copy of a map (position over the map), kept outside it | waits for: no term "the character uncovers map fog" (`when.while_moving` is the nearest term) | saved with the character (explored map); the mission-map trail for the run of the copy |
| Q42 Cinematic | the running copy of a map (it pauses the party's play inside one copy and resurrects at its end) | waits for: no term "a cinematic starts", no term "every player selects Skip"; causes: `do.resurrect` ("resurrected with 1 health"), no term "all party members appear in the cinematic" | state for the run of the copy; seen cinematics saved with the character (Scrying Pool) |
| Q43 Scrying Pool | outside the running map (an object in a town-like map that starts copies) | waits for: no term "an object is spoken to"; causes: no term "a cinematic is played", `do.travel_to_map` | saved with the character (seen and completed) |
| Q44 Resign | the running copy of a map (every player's command ends the copy's play) and scheduling many copies (return) | waits for: no term "/resign by every player"; causes: `do.die` (party members "appear to die"), `do.remove_death_penalty`, `do.travel_to_map` | nothing |
| Q45 Hard mode | outside the running map (account unlock, party choice) and the enemy AI and map content (stronger foes) | waits for: no term "the campaign's final mission is completed"; reads `if.level_or_rank` | saved with the account (unlock) |

Count of entries by part of the simulation (each entry once, under the first part named in its row;
Q5 takes Q1's part):

- outside the running map: 20 (Q3, Q4, Q8, Q9, Q10, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q23, Q26, Q29,
  Q33, Q38, Q40, Q43, Q45)
- the running copy of a map: 8 (Q1, Q5, Q11, Q20, Q39, Q41, Q42, Q44)
- map content: 8 (Q2, Q7, Q21, Q22, Q27, Q35, Q36, Q37)
- scheduling many copies: 8 (Q6, Q24, Q25, Q28, Q30, Q31, Q32, Q34)
- the mechanics model: 1 (Q12)
- the simulation contract: 0 as first part (named second in Q6)
- the enemy AI: 0 as first part (named second in Q45)

Total: 45.

---------------------------------------------------------------------------------------------------

## Cross-cutting rules

- **Completion is per character, the copy is per party.** Mission rewards "are given once per
  character"; a character "ferried into the mission by another character ... will receive full credit"
  (Chahbek Village); dungeon completion and vanquished areas are marked on each character's map; titles
  are "Title type: Character". The copy - its spawns, objective progress, kill count, keys, chests - is
  the party's: "Any party member can use the key", the vanquish count includes all foe deaths in the
  copy, and quest spawns follow "this quest is active for any party member".
- **Per account, per week, per day.** Account-wide limits: Nicholas the Traveler 5 gifts per week per
  location; Nicholas Sandford 5 gifts per day across all characters; Zenjal quests once per account;
  festival token quests once per account per festival; Bonus Mission Pack discovery stories once per
  account; hard mode unlocked per account per campaign by any character.
- **Daily and weekly clocks.** Zaishen quests and Wanted quests change at 16:00 UTC; Vanguard quests
  at 16:01 UTC; Nicholas Sandford at 07:00 UTC; Nicholas the Traveler and weekly bonuses on Monday at
  15:00 UTC. Rotation lengths: Mission 69 days, Bounty 66, Vanquish 136, Combat 28, Wanted 21 (always
  the same weekday), Vanguard 9.
- **Caps on held quests.** 3 per Zaishen type per character, 3 Wanted, 1 Vanguard; a held quest is not
  offered again until completed; a quest held over a full cycle and completed on its day is not
  re-offered that day; the "change districts, zone" Bug after accepting a reward.
- **Order of a quest.** Offer (dialogue with description and reward) -> accept or decline -> objectives
  -> a last objective "to speak with a specific NPC" -> reward accepted -> removed from the log. A few
  are automatic at the start (entering a zone) or at the end (final objective).
- **Order of a mission.** Party formed in the outpost -> Enter Mission (leader, Prophecies/Factions) or
  mission starter dialogue (Nightfall/Eye of the North) -> countdown (10 s with more than one human, 4 s
  otherwise) -> opening cinematic (all players must Skip to skip) -> objectives, ADDED objectives,
  middle cinematic -> end cinematic -> rewards per character -> the party is moved (to the next
  outpost, or back) -> Unclaimed Items.
- **Failure.** A party wipe in a mission or mini-mission fails it and returns the party to the outpost;
  the death of a mission-critical ally causes a wipe; a mission timer can kill the party; in hard mode,
  60% Death Penalty on every member ends a vanquish or an explorable. Resigning needs every player.
- **Hard mode** doubles mission rewards except skill points, extends reward time limits, doubles
  end-chest rewards, adds 50% to dungeon reputation, and is the only mode for vanquishing and Hard Mode
  Only quests.
- **Quests shape the copy.** Active quests decide spawns, can exclude each other and can remove NPCs
  such as Nicholas the Traveler or a Wanted target; abandoning in an outpost is how a player clears it.

---------------------------------------------------------------------------------------------------

## Pages met and not read

Linked from the pages read and not fetched: List of quests and every per-campaign quest list (Core,
Prophecies, Factions, Nightfall, Eye of the North, Beyond quests; Mini-mission, Repeatable, Solo,
Master difficulty, Hard Mode only, Attributes, Affiliation, High XP, Platinum, Skills, Useful for
farming, Removed quests); Category:Quests by log section; Skill rewards; Reward trophy; Hero
(Recruitment by region); Zinn's Task; Memories of Purity; The Siege at Tsumei Village was read but its
sequels (Togo's Ultimatum, Quimang's Last Stand) were not; Zaishen Challenge Quests cycles subpages and
the Zaishen Vanquish rewards table subpage; Zaishen coin, Silver and Gold Zaishen Coin, Zaishen
Strongbox, Zaishen Menagerie; Princess Salma; War in Kryta, Trial of Zinn; individual Vanguard quest
pages (Vanguard Annihilation, Vanguard Bounty, Vanguard Rescue: one fetch of "Vanguard_Bounty:_Utini_Wupwup"
returned nothing); Gift of the Traveler, Gift of the Huntsman, Nicholas the Traveler/cycles and
Nicholas Sandford request cycle; Weekly bonuses/Archive; List of cooperative missions, List of
Prophecies/Factions/Nightfall/Eye of the North missions and the "Missions (Prophecies)", "Missions
(Factions)", "Missions (Nightfall)" pages; Mission briefing NPC pages (read the list only); Party
Formation panel; Embark Beach (fetched, not read); Durmand, story scribes; Young Heroes of Tyria, The
Flameseeker Prophecies, Shiro's Return, Night Falls, Hero's Handbook; individual dungeon pages and
Dungeon Map, Area Map, Light of Deldrimor; Lockpick, Locked Chest, Treasure Hunter (read the table
only); Legendary Cartographer, Legendary Guardian, Legendary Vanquisher, Kind of a Big Deal, Master of
the North; Bounty and Bounty-like blessing (read the opening and the first tables only: they are
blessings, another group's); Wajjun Bazaar (the vanquish anomaly); Guide to hard mode, List of hard mode
quests; Lists of Eye of the North cinematics and the per-campaign cinematic lists; Hall of Monuments
(fetched, not read); Experience (read for quest and party mentions only), Death Penalty and Morale
Boost (another group's); Survivor (read for cinematic and mission deaths only).

## Pages asked for that could not be found

- **Quest_marker**: no file. Searched the path list for `Quest_marker`, `Quest_markers`, `marker`,
  `compass`; the markers are described on `Quest.html` and `Compass.html`, read instead.
- **Primary_mission**: no file. Searched `Primary_mission`, `primary_m`; the primary objective is
  described on `Cooperative_mission.html`.
- **Mission_reward / Mission_rewards**: no file. Searched `Mission_reward`, `mission_r`; the rewards are
  on `Cooperative_mission.html` (`Hard_mode.html` links "Mission rewards" there).
- **Expert's reward**: no file. Searched `Expert's_reward`, `Expert%27s`, `expert.s_r`; `Master's_Reward.html`
  exists and serves `Cooperative_mission`.
- **Bonus (mission bonus)**: `Bonus.html` serves the slash-command page (`/bonus`); `Bonus_Mission.html`
  serves the Bonus Mission Pack. The mission bonus is on `Cooperative_mission.html` (whose page header
  reads ""Bonus" redirects here").
- **Objective / Objectives**: no file. Searched `Objective`, `objective`, `goal`, `Mission_Goals`; the
  Mission Goals panel is on `Party_window.html`.
- **Daily quests**: no `Daily_quest(s)` file; `Daily.html` and `Daily_activities.html` (the calendar) were
  read.
- **Dialogue**: `Dialogue.html` exists but is a two-line stub; NPC dialogue that starts and ends quests
  is read from the quest pages (`Quest.html`, the Zaishen, Wanted and Vanguard pages, `Mission_starter.html`).
- **Cinematics** (plural) and **Minister_Cho's_Estate_(mission)**: no file; `Cinematic.html` and
  `Minister_Cho%27s_Estate.html` (which is the mission page) were read.
- **Solo_quest**: the fetch returned an empty file; solo quests are described on `Quest.html`.
