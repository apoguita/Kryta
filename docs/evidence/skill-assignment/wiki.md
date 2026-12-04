# Skill assignment: acquiring skills and the skill bar, from the official wiki

Research evidence, read from https://wiki.guildwars.com on 2026-12-04 (page wikitext via
`index.php?title=<page>&action=raw`, list pages built by DPL via `action=render`). Every fact
names its page. Tables are copied whole; the two long per-NPC lists (what each skill trainer
teaches, and every skill quest) are copied whole in Appendix A and Appendix B.

Context not repeated here: what a skill is and how a cast works is `docs/port/28-skill-system.md`;
how experience, levels and skill points are earned is `docs/port/35-experience-levels-attributes.md`
and `docs/evidence/experience/wiki.md`.

The game has a newer optional mode, "Reforged mode" (2025-2026, Guild Wars Reforged), that changes
some prices below. It is noted where the wiki notes it.

## 1. Acquiring skills in PvE

### 1.1 The ways a skill is learned

Source: https://wiki.guildwars.com/wiki/Skill (section "Learning and unlocking skills")

- "Newly created roleplaying characters start the game with no skills. They will have the
  possibility to learn new skills as they progress in each campaign."
- "A skill can be learned by:
  - Doing certain quests which reward the player with a skill or automatically give the character
    skills (for example Domination Magic (quest) or The Elementalist Experiment). Most of these
    quests are secondary quests (they do not follow the storyline) and available as soon as the
    player reaches a new region (especially tutorial areas).
  - Purchasing a skill from a skill trainer (PvE-only skills and elite skills cannot be learned this
    way).
  - Purchasing a skill from a Hero skill trainer (except for non-Sunspear PvE-only skills).
  - Capturing a skill from a boss.
  - Switching secondary profession, which adds the set of default basic skills for each profession."
- Not in that list but on their own pages: skill tomes (1.8), faction NPCs for allegiance skills,
  the Seeker of Whispers for Lightbringer skills, title NPCs for title effects (1.10).

Source: https://wiki.guildwars.com/wiki/Skill_trainer ("Alternatives to skill trainers")

- "There are three other ways that PvE characters can acquire skills without spending money at a
  skill trainer:
  - Skill quests are free; often, they are also quick and easy. Beware of diminishing returns: some
    of the later skill quests can be long or tedious.
  - Skill tomes allow characters to learn unlocked skills and either free (through drops) or
    relatively cheap (via trades with other players or through zaishen coins).
  - Hero skill trainers in Nightfall and Eye of the North will teach you skills in exchange for zero
    gold and one hero skill point. Up to 73 hero skill points can be acquired for free; purchasing
    additional points provides no monetary advantage over regular skill trainers."
- "Signet of Capture can be used to learn skills earlier than you might from a trainer, but the
  signets costs the same as any other skill."

### 1.2 Skill trainers

Source: https://wiki.guildwars.com/wiki/Skill_trainer

- "A skill trainer is an NPC that can teach a roleplaying character a set of skills specific to each
  trainer. With the exception of Halbrik in pre-Searing, trainers can also teach characters any
  non-elite skills from the core set and from their campaign that are already unlocked on the
  account. These unlocked skills are not offered to characters who have taken Melandru's Accord.
  Trainers can be easily identified by the "[Skills]" suffix in their name."
- Purchasing: "Each skill costs a skill point and an amount of gold that depends on the number of
  skills already purchased by that character. The first skill costs only 50 gold and progresses up
  to a maximum of 1000 gold for the twenty-first and all subsequent skills. This cost is halved for
  characters in reforged mode."
- Notes:
  - "The first 20 skills purchased by a character will cost a total of 6450 gold. Any skills
    purchased after the first 20 cost 1000 gold each."
  - "The price is reduced for characters in Reforged mode, for a total of 3175 gold for the first 20
    skills and 500 gold per skill thereafter."
  - "Skill trainers don't teach elite skills. You must capture them from bosses with Signet of
    Capture or learn already unlocked ones with elite tomes."
  - "Skill trainers don't teach PvE-only skills. Check each skill's article for its specific
    acquisition method."

Skill cost progression (gold per skill purchased, by the count of skills that character has bought;
every purchase also costs 1 skill point):

| Skill | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | Over 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Regular Price | 50 | 60 | 70 | 80 | 90 | 100 | 125 | 150 | 175 | 200 | 250 | 300 | 350 | 400 | 475 | 550 | 625 | 700 | 800 | 900 | 1000 |
| Reforged mode Price | 25 | 30 | 35 | 40 | 45 | 50 | 60 | 75 | 90 | 100 | 125 | 150 | 175 | 200 | 225 | 250 | 300 | 350 | 400 | 450 | 500 |

(The price does not depend on character level; it depends only on how many skills that character
has already purchased - https://wiki.guildwars.com/wiki/Skill_trainer.)

What each trainer sells, by campaign and profession, is copied whole in Appendix A. The rules the
list pages state:

- Core: the guild hall "Skill Trainer" - "He only teaches core skills that have been unlocked and
  Signet of Capture." (https://wiki.guildwars.com/wiki/List_of_core_skill_trainers). The guild hall
  NPCs "appear in the guild hall after purchasing them from the Guild Lord". The guild hall also has
  the allegiance trainers: Kurzick Bureaucrat in Kurzick-aligned guild halls and Luxon Scavenger in
  Luxon-aligned guild halls, teaching "Save Yourselves!" (Warrior), Triple Shot (Ranger), Selfless
  Spirit (Monk), Signet of Corruption (Necromancer), Ether Nightmare (Mesmer), Elemental Lord
  (Elementalist), Shadow Sanctuary (Assassin), Summon Spirits (Ritualist), Spear of Fury (Paragon),
  Aura of Holy Might (Dervish); "Learning these skills requires Guild Wars Factions. Learning Spear
  of Fury or Aura of Holy Might requires both Guild Wars Factions and Guild Wars Nightfall." "The
  allegiance skill trainers are not technically skill trainers; they teach allegiance skills in
  exchange for Kurzick or Luxon faction."
- Prophecies: "These skill trainers also offer all core and Prophecies skills which you have
  unlocked." (https://wiki.guildwars.com/wiki/List_of_Prophecies_skill_trainers)
- Factions: "These skill trainers also offer all core and Factions skills which you have unlocked."
  (https://wiki.guildwars.com/wiki/List_of_Factions_skill_trainers)
- Nightfall: "These skill trainers also offer all core and Nightfall skills which you have
  unlocked." (https://wiki.guildwars.com/wiki/List_of_Nightfall_skill_trainers)
- Eye of the North: "All Eye of the North skill trainers offer the same skills. They also offer all
  core skills which you have unlocked." (https://wiki.guildwars.com/wiki/List_of_Eye_of_the_North_skill_trainers)

Halbrik (pre-Searing), https://wiki.guildwars.com/wiki/Halbrik:

- "Unlike other skill trainers, he only teaches skills that are also obtainable through pre-Searing
  quests (even if you have other Core or Prophecies skills unlocked on your account) to characters
  that are at least level 10."
- Before level 10: "My services are reserved for those who serve the Ascalon Vanguard. Once you have
  proven your ability to Lieutenant Langmar, I would be happy to assist you in learning new skills."
- "This NPC is the only method in pre-Searing to acquire the remaining skills of your secondary
  profession (for example, Flare if you have chosen Elementalist as secondary) that a primary
  profession character would have earned by doing the appropriate <profession> Test quest."
- "This NPC was added in the March 3, 2011 update".
- His list is in Appendix A (Prophecies, first entry).

The skill-trainer window: the image caption on https://wiki.guildwars.com/wiki/Unlock is "How
locked, unlocked, and known skills appear at a skill trainer." (the page shows the three states
side by side; the wiki gives no further text description of the window).

Melandru's Accord (optional mode), https://wiki.guildwars.com/wiki/Melandru%27s_Accord:
"Skill trainers only teach skills from their base pool; skills unlocked on your account will not
appear." and "Can't use skill tomes."

### 1.3 What skill points are spent on

Source: https://wiki.guildwars.com/wiki/Skill_point

- "A skill point is a resource earned by gaining experience and used to purchase skills, craft
  certain consumables, acquire Envoy weapons, and activate Legionnaire Summoning Crystal. The number
  of unredeemed skill points can be viewed using the Hero panel."
- "PvP-only characters can earn skill points, but their only means of spending them is when
  crafting Envoy weapons."
- Earning (copied for completeness; the earning side is in docs/evidence/experience/wiki.md): one
  per level; after level 20 one per 15,000 experience; one per Cooperative Mission completion (plus
  one for the bonus in Prophecies in Reforged mode; plus one each for Expert's and Master's in
  Factions and Nightfall); Star of Transference; and quests: "18 skill points for Prophecies
  characters, 19 skill points for Factions characters or 17 skill points for Nightfall characters
  can be acquired by completing quests":

| Prophecies | Factions |
|---|---|
| Ascalon (pre-Searing): Tithe for Ashford Abbey (Prophecies characters only). Ascalon: Surviving After the Searing (4 points, Reforged mode only) | Shing Jea Island: A Formal Introduction and To Zen Daijun (Factions characters only). Kaineng City: Welcome to Cantha (Prophecies or Nightfall characters only); Mayhem in the Market (Factions characters only); Battle in the Sewers, Closer to the Stars, Journey to Cavalon, Journey to House zu Heltzer, The Count's Daughter, To Tahnnakai Temple. Echovald Forest: The Convocation, The Defenders of the Forest, Into the Whirlpool. Jade Sea: Stolen Eggs, Journey to the Whirlpool, Taking Back the Palace |

Hero skill points, https://wiki.guildwars.com/wiki/Hero_skill_point:

- "Like skill points, hero skill points allow the player to purchase skills. Hero skill points can be
  redeemed by a hero skill trainer much in the same fashion as skill trainers; however, hero skill
  trainers allow you to purchase skills from potentially any profession and without any gold or
  skill point cost."
- "Once a skill is purchased that way, it becomes unlocked for the account and learned by that
  character."
- "Hero skill points are the only way to purchase and unlock profession-specific PvE Sunspear
  skills."
- "Each character can earn up to 33 hero skill points in Nightfall and 40 in Eye of the North;
  these can be used in either campaign."
  - Nightfall: "Two points for each Sunspear rank (the first two ranks earn one point each)." "Two
    points for each Lightbringer rank (the first rank earns only one point)."
  - Eye of the North: "One point for each rank earned in the Asura, Deldrimor, Ebon Vanguard, and
    Norn title tracks."
  - "You can also buy a hero skill point from any hero skill trainer for 1000 gold and 1 (character)
    skill point. Trainers only offer this option if a character has no remaining hero skill
    points." "There is no limit to the number of points that can be purchased."
  - "The only way to see how many hero skill points you have is to visit a hero skill trainer."
- Sunspear rank page: "One hero skill point is awarded for attaining each of the first two ranks and
  two points for each of the other ranks, for a total of 18 points per character."
  (https://wiki.guildwars.com/wiki/Sunspear_rank). Lightbringer rank page: "One hero skill point is
  awarded for attaining rank 1 and two points for each of the other ranks, for a total of 15 points
  per character." (https://wiki.guildwars.com/wiki/Lightbringer_rank)
- The Nightfall hero skill trainer's own offer (https://wiki.guildwars.com/wiki/Template:Nightfall_hero_skill_trainer_dialogue):
  "For 1 platinum, I can convert one of your skill points to a Hero skill point." with the buttons
  "I'd like a Hero skill point. (Pay 1 platinum. Lose 1 skill point.)" / "Never mind."

### 1.4 Quest rewards

Source: https://wiki.guildwars.com/wiki/Skill_rewards

- "Certain quests offer skills as a reward. While all such skills can also be acquired from skill
  trainers, this way is cheaper as the skills do not require gold nor skill points."
- "Skill Trainers offer no way to know if a skill can be acquired through a skill quest."
- "Core skills can sometimes be only available as a skill reward in one or two campaigns, but not
  necessarily all of them."
- "In Factions, only Canthan characters may undertake skill quests."
- "Some quest also rewards skills from your secondary profession. Should you change your secondary
  before accepting the reward, the reward will update accordingly. For instance, doing the quest The
  Deserters as a Mo/Me would reward the skills Balthazar's Spirit and Inspired Hex. If the player
  decides to change to Mo/R in the meanwhile, the rewards will change to Balthazar's Spirit and
  Serpent's Quickness for rangers (although the quest summary won't change)."

Source: https://wiki.guildwars.com/wiki/List_of_skill_acquisition_quests ("Quest availability" and
"Notes"; the full list of every quest and its skills is Appendix B)

- Tyrian characters only: Ascalon (pre-Searing); Ascalon (post-Searing); Northern Shiverpeaks;
  Northern Kryta (Malaquire's Test, The Ascalon Settlement, and The Last Hog only); Crystal Desert
  (The Misplaced Sword only).
- Canthan characters only: All Factions skill quests.
- Elonian characters only: All Nightfall skill quests, except Horde of Darkness.
- Available to all: Core - Secondary profession change; Prophecies Campaign - Northern Kryta (except
  Tyrian characters only for Malaquire's Test, The Ascalon Settlement, and The Last Hog), Maguuma
  Jungle, Southern Kryta, Crystal Desert (except Tyrian characters only for The Misplaced Sword);
  Factions Campaign - Secondary profession change; Nightfall Campaign - Horde of Darkness, Secondary
  profession change; Eye of the North - All skill quests.
- Notes:
  - "You must have the relevant primary profession to take on quests marked with the red
    exclamation point".
  - "All other quests on this page are available to characters who have not yet chosen a secondary
    profession. Skills learned from such quests will be replaced by equivalent skills if you accept
    another such quest for a different profession. However, the skills remain unlocked for your
    character: you will have full use of them any time you change your secondary profession
    (including when you first choose one)."
  - "Common quests that list skill rewards for all of a campaign's professions will only provide
    skills for your primary and secondary professions at the time of completion, assuming they have
    a reward listed for your profession(s). These quests are not repeatable, so other skills must be
    trained at a skill trainer to be unlocked for that character."
  - "Prophecies characters can also learn (and therefore unlock) any skill normally available in
    pre-Searing from Halbrik in Ascalon City."

Pre-Searing quest givers, https://wiki.guildwars.com/wiki/List_of_Ascalon_(pre-Searing)_skill_quest_givers
("These NPCs are not skill trainers, they are profession trainers and quest givers who provide
skill quests."):

| Name | Location |
|---|---|
| First skill quest givers (primary profession only): Van the Warrior, Artemis the Ranger, Ciglo the Monk, Verata the Necromancer, Sebedoh the Mesmer, Howland the Elementalist | Lakeside County, just outside Ascalon City. |
| All professions: Lina the Healer | Lakeside County, at the resurrection shrine just outside Ascalon City. |
| Warrior: Warmaster Grast (1) | Just inside the entrance to Green Hills County, from Lakeside County. |
| Warrior: Duke Barradin | Inside Barradin's Estate. |
| Warrior: Little Thom | Inside Barradin's Estate. |
| Ranger: Master Ranger Nente (1) | In Regent Valley, down the worn path with the sign "To King's Watch." This path ultimately leads towards Fort Ranik. |
| Ranger: Ivor Trueshot | Also in Regent Valley, further down the path towards Fort Ranik, up on the hill on the right, just before the second bridge. |
| Ranger: Aidan (2) | In Wizard's Folly, near the fishing village located near the Y in the rivers. |
| Monk: Brother Mhenlo (1) | In Ashford Abbey |
| Monk: Grazden the Protector | Just inside the entrance to Green Hills County, from Lakeside County, just past Warmaster Grast. |
| Necromancer: Necromancer Munne (1) | Just inside the Catacombs from the entrance inside Ashford Abbey |
| Necromancer: Kasha Blackblood | Just inside the entrance to Green Hills County, from Lakeside County, near the resurrection shrine with Grazden. |
| Necromancer: Oberan the Reviled (3) | Deep inside the Catacombs, near one of the hallways to the ring. |
| Mesmer: Lady Althea (1) | In Lakeside County, up the hill to the left of the entrance to Ascalon, as you are facing the entrance. |
| Mesmer: Vassar | Inside Foible's Fair. |
| Elementalist: Elementalist Aziure (1) | In Wizard's Folly by the tower on the mountain southwest of Foible's Fair. |
| Elementalist: Ralena Stormbringer | Inside Foible's Fair. |

(1) Primary skill quest giver. (2) "An easy way to find Aidan is to take the The Hunter's Horn quest
from Chantalle the Troubadour who is located in the town of Ashford just outside Ashford Abbey."
(3) "Easiest to find while on the quest Charr in the Catacombs." Notes: "You cannot get any
secondary profession skill quests from any other profession trainer past the one labeled "Primary
Trainer" without deciding to have that profession for your secondary one." "Even though these NPCs
are not skill trainers, they are called trainers in the in-game dialogue."

Pre-Searing skill pool, https://wiki.guildwars.com/wiki/List_of_Ascalon_(pre-Searing)_skills:
"Certain skills (as noted) can only be obtained via quest by characters of the corresponding primary
profession; other characters may purchase them from Halbrik after reaching level 10." - Ranger
primaries: Power Shot; Monk primaries: Banish and Healing Breeze; Necromancer primaries: Vampiric
Gaze; Mesmer primaries: Empathy; Elementalist primaries: Flare. Ascalon (pre-Searing) page: "The
skill pool is extremely reduced (13-17 skills). Skill tomes and Elite skill tomes are also not
available. Though several NPCs can use them, elite skills are not available to players."
(https://wiki.guildwars.com/wiki/Ascalon_(pre-Searing))

### 1.5 Skills at character creation and from the starting quests

- At creation: "Newly created roleplaying characters start the game with no skills."
  (https://wiki.guildwars.com/wiki/Skill). The Character page says the primary profession "will
  determine the character's primary attribute and starting skills. For PvE, this also determines
  the beginning tutorials." (https://wiki.guildwars.com/wiki/Character). The roleplaying character
  page: "Each roleplaying character is linked to a particular campaign, which determines the start
  location, the available character models, and the initial skills."
  (https://wiki.guildwars.com/wiki/Roleplaying_character)
- PvP-only characters: "Once created, the character starts in the Great Temple of Balthazar at level
  20 with a pre-made build." "They can also use any of the skills included in their starter build,
  even if they haven't been unlocked for the account." (https://wiki.guildwars.com/wiki/PvP-only_character)

Prophecies (pre-Searing): the first skills are the primary-profession "Test" quest. Warrior Test:
"This is the first skill quest for Warrior characters." reward Frenzy, Healing Signet; Van the
Warrior on completion: "I'll start by giving you a couple of skills."
(https://wiki.guildwars.com/wiki/Warrior_Test). The other professions' first quests and rewards are
in Appendix B (Prophecies, "Ascalon (pre-Searing)", marked primary profession only).

Factions: the tutorial quest Mantid Hatchlings (Instructor Ng, Monastery Overlook), reward 2,000
Experience and Resurrection Signet; "After you are resurrected at the resurrection shrine, you
receive two skills." (https://wiki.guildwars.com/wiki/Mantid_Hatchlings). Instructor Ng: "I have
just given each of you two basic skills from your chosen profession. They should now be equipped in
your Skill Bar at the bottom of your screen." (https://wiki.guildwars.com/wiki/Monastery_Overlook)

| Profession | Two skills given in Mantid Hatchlings |
|---|---|
| Warrior | Healing Signet, Power Attack |
| Ranger | Power Shot, Troll Unguent |
| Monk | Bane Signet, Orison of Healing |
| Necromancer | Deathly Swarm, Vampiric Gaze |
| Mesmer | Empathy, Ether Feast |
| Elementalist | Aura of Restoration, Flare |
| Assassin | Shadow Refuge, Unsuspecting Strike |
| Ritualist | Pain, Weapon of Warding |

Nightfall: "Rally the Recruits (Tutorial)" or "Take the Shortcut (Skip Tutorial)", primary
profession (https://wiki.guildwars.com/wiki/List_of_skill_acquisition_quests, Nightfall, Istan):

| Profession | Skills |
|---|---|
| Warrior | Healing Signet, Power Attack |
| Monk | Bane Signet, Orison of Healing |
| Mesmer | Empathy, Ether Feast |
| Paragon | Leader's Comfort, Spear of Lightning |
| Ranger | Power Shot, Troll Unguent |
| Necromancer | Deathly Swarm, Vampiric Gaze |
| Elementalist | Aura of Restoration, Flare |
| Dervish | Pious Assault, Vital Boon |
| Any | Resurrection Signet |

The Nightfall tutorial (Island of Shehkah) Kormir: "You will learn later how to add skills to your
Skill Bar from this panel. For now we'll concentrate on assigning attribute points." and "You will
also gain a skill point whenever you gain a level. You can use skill points to learn additional
skills from a skill trainer. You may also obtain skill points by completing important missions and
quests." (https://wiki.guildwars.com/wiki/Island_of_Shehkah)

### 1.6 Skills given with a secondary profession

Prophecies, pre-Searing: "Prophecies characters gain a secondary profession in A Second Profession
from Armin Saberlin" (https://wiki.guildwars.com/wiki/Profession). The quest: "seek out one of the
six trainers listed below and complete their respective quests": Warrior - Warmaster Grast, Grawl
Invasion; Ranger - Master Ranger Nente, The Ranger's Companion; Monk - Brother Mhenlo, A Monk's
Mission; Necromancer - Necromancer Munne, The Necromancer's Novice; Mesmer - Lady Althea, A
Mesmer's Burden; Elementalist - Elementalist Aziure, The Elementalist Experiment. Reward 250
Experience (50 Gold in Reforged mode only). "You cannot progress past pre-Searing without taking on
a second profession. However, you do not need to accept A Second Profession to obtain one; simply
completing the respective trainer's quest will allow you to do this." "Your choice of secondary
profession cannot be changed until much later in the game."
(https://wiki.guildwars.com/wiki/A_Second_Profession). The skills of those quests are in Appendix B.

Factions: "Choose Your Secondary Profession" from Master Togo. "A profession is immediately gained
upon selecting it as the quest acceptance alternative." Requirement: "An Audience with Master Togo
for at least one profession other than the primary." Reward 3,500 Experience, 250 Gold, Monastery
Credit. Dialogue: "Once you decide, you will not be able to change your mind." Choices "I will take
<Profession> as my secondary profession." (only if not that primary and the matching Audience quest
is completed) and "I am not ready to choose." Note: "It is possible to unlock all of the skills
related to each training quest without having to do the quests. This is done by accepting the quest
from Instructor Ng, receiving the skills, then abandoning the quest."
(https://wiki.guildwars.com/wiki/Choose_Your_Secondary_Profession_(Factions_quest))

Nightfall: "Choose Your Secondary Profession" from First Spear Dehvad, reward 500 Experience, 50
Gold; "The following skills of your chosen secondary profession are learned and unlocked by
accepting the reward." Dialogue: "Once you decide, you won't be able to change your mind for some
time." Bug: "You can abandon this quest after choosing your secondary and before accepting the quest
reward and will get a new choice to choose your secondary. However, this will have no effect - your
secondary profession has already been locked."
(https://wiki.guildwars.com/wiki/Choose_Your_Secondary_Profession_(Nightfall_quest))

| Secondary | Skills learned with the Nightfall secondary profession |
|---|---|
| Warrior | Executioner's Strike, "For Great Justice!", Mighty Blow, Sever Artery, Sprint, "Watch Yourself!" |
| Ranger | Charm Animal, Comfort Animal, Flame Trap, Kindle Arrows, Pin Down, Storm Chaser |
| Monk | Banish, Healing Touch, Mend Ailment, Remove Hex, Resurrect, Reversal of Fortune |
| Necromancer | Animate Bone Minions, Faintheartedness, Life Siphon, Plague Touch, Strip Enchantment, Well of Blood |
| Mesmer | Backfire, Conjure Phantasm, Drain Enchantment, Energy Tap, Imagined Burden, Shatter Hex |
| Elementalist | Fire Storm, Glyph of Elemental Power, Ice Spear, Lightning Strike, Stone Daggers, Ward Against Melee |
| Paragon | Anthem of Flame, Barbed Spear, Mending Refrain, Signet of Aggression, Signet of Synergy, Wild Throw |
| Dervish | Chilling Victory, Crippling Sweep, Grenth's Fingers, Heart of Holy Flame, Imbue Health, Whirling Charge |

Anomaly on that page: "Accepting the reward as a secondary ranger teaches Pin Down, which is not
taught by any of the expert rangers during the previous quest, instead of Power Shot, which is
offered by Rakanja."

Profession changers (later changes of secondary): see section 5 for the skill sets they give.

### 1.7 Signet of Capture

Source: https://wiki.guildwars.com/wiki/Signet_of_Capture

- Skill: id 3, Core, Signet, PvE-only, activation 2, recharge 2, target self. Description: "Signet.
  Choose one skill from a nearby dead Boss of your profession. Signet of Capture is permanently
  replaced by that skill. If that skill was elite, gain 250 XP for every level you have earned."
- Tablet of Wisdom text: "Some skill trainers will offer a skill to you called Signet of Capture.
  This specialized skill can be used to capture skills from bosses. ... Once you have killed a boss,
  you can activate the Signet of Capture in your skill bar. A list of the skills that boss had will
  appear, and you will be allowed to pick one of these skills, unlocking it for your own use. If you
  choose not unlock any of the skills from that particular boss, you can simply retain your Signet of
  Capture for a later time. Keep in mind that you can only capture skills from a boss of the same
  primary or secondary profession as yourself."
- Acquisition - skill quests: Prophecies - Malaquire's Test (Lion's Arch); Factions - Minister's
  Test (Kaineng Center); Nightfall - Capturing the Signet of Capture (Marga Coast). Skill trainers:
  Core - Skill Trainer (the guild hall skill trainer "will sell this skill to any character, even if
  they have not completed any of the quests above"); Prophecies - any from Lion's Arch onward;
  Factions - any on the Canthan mainland; Nightfall - any from Yohlon Haven onward; Eye of the North
  - any skill trainer. Anomaly: "The skill trainers in Lion's Arch, Camp Rankor, Vasburg Armory, and
  Ascalon Settlement in North Kryta Province do not sell this skill. Tyrian (Prophecies) characters
  can purchase a Signet of Capture in Lion's Arch from Magi Malaquire."
- Minister's Test gives "Signet of Capture x2" (Appendix B); Skill Hunter page: "You can obtain up to
  2 Signets of Capture via the appropriate skill quest." (https://wiki.guildwars.com/wiki/Skill_Hunter)
- Capturing, in order: "1. Obtain the signet and add it to the character's skill bar. 2. Kill an
  appropriate boss. 3. Activate the signet (while in the boss' vicinity). 4. From the skill-pick
  window, select one of the available skills and press the capture button. 5. The Signet will be
  replaced with the new skill. 6. When you return to an outpost, you will have one less capture
  signet available in the skills panel."
- Capture notes: "The skill-pick window will show skills from all bosses within range that belong to
  the character's primary profession and current secondary. It will not show two types of skills:
  Those from the other eight professions. Monster skills." "The capture button will be greyed out
  and prevent capturing two types of skills: Already known skills, i.e. you cannot re-capture a
  skill. Skills from campaigns not yet linked to the account." "Signets are typically used to
  capture elite skills, but they can be used for other skills, too: Some ordinary skills can be
  obtained sooner via capturing than through a skill trainer".
- Notes: "Each time a character learns a new elite, they gain another point of progress in the
  relevant Skill Hunter title track." "Unlike other skills, it is possible to obtain multiple copies
  of Signet of Capture." "This skill counts as a PvE skill: It cannot be equipped for PvP or by
  heroes. You can equip up to three copies of this signet on your skill bar. Although this allows you
  to have multiple elites after capturing, when you zone, you will be left with only one elite. The
  game will drop any extra elites on the left side of the skill bar. You may rearrange your skills so
  that the skill you wish to keep is on the right before you zone." "This skill cannot be Echoed,
  unlocked, or learned by using a skill tome." Anomaly: "Signet of Capture's actual range is larger
  than earshot."
- Message when nothing can be captured: "No valid skills were found. You can only capture skills that
  correspond to your profession."
- Skill count note: "Careful - multiple Signets of Capture are counted multiple times."
  (https://wiki.guildwars.com/wiki/Skill)
- Inside a Junundu: "The Junundu skills will replace all skills of the character inside, except
  Signets of Capture. The Signets of Capture will still be usable inside the wurm (and the
  corresponding wurm skill will not be). When capturing a skill while riding a Junundu, the newly
  captured skill will be replaced by the corresponding Junundu skill."
  (https://wiki.guildwars.com/wiki/Desert_Wurm_(disguise))

### 1.8 Skill tomes

Source: https://wiki.guildwars.com/wiki/Skill_tome

- "A Skill tome is a consumable that allows the character who reads it to learn one skill that is
  already unlocked on the account. PvE-only skills are never unlocked and thus cannot be learned."
- "Skill tomes exist in twenty different kinds, as each of the ten professions has both an elite and
  non-elite variant. ... a tome to unlock an elite monk skill will be named "Elite Monk Tome"."
- "Skill tomes stack with other tomes of the same type (elite/non-elite) and profession and can only
  be used while in a town or outpost."
- "Unlike skill trainers or Hero skill trainers it does not cost money, skill points nor hero skill
  points to learn a skill using a skill tome."
- "If trying to use a tome without the corresponding profession as primary or secondary profession,
  a message "You cannot use the <Tome's name> because you are not a <Profession>" will appear,
  otherwise it will open a selection window with all available skills."
- "Clicking on "Learn" while selecting an unknown skill will make that skill known to the character
  (adding it to the skillbar if there is an empty slot, potentially leading to several elites on the
  skillbar), close the window and one tome will be consumed. Skills that are already known by the
  character are greyed out and the "Learn" button will be disabled when selecting them."
- "If the tome (or the stack it belongs to) is moved or traded (but not if the stack is split) while
  the window is still opened, the window will automatically close."
- Item text, normal tome: "<Profession> Tome / Uses remaining: 1 / Double-click to learn any
  non-elite <Profession> skill that is already unlocked on your account while in a town or outpost."
- Item text, elite tome: "Elite <Profession> Tome / Uses remaining: 1 / Double-click to learn any
  elite <Profession> skill that is already unlocked on your account while in a town or outpost."
- Elite tome: "Learning a skill that way will count towards the Skill Hunter title. Unlike Signet of
  Capture, this does not grant experience."

| Source | Tomes | Elite tomes |
|---|---|---|
| Chests | Zaishen Chest, and Locked Chests in Hard mode | (same) |
| Creatures (one tome per creature, Hard mode only) | Non-boss foes of corresponding profession | Bosses of the corresponding profession |
| Zaishen Coin collectors | Pokhe: one non-elite tome for 1 silver Zaishen Coin 50 gold | Jessie Llam: one elite tome for 1 gold Zaishen Coin 100 gold |

- Notes: "The selection window will even pop up when you have no more skills to learn with the
  tome." "If you use an elite tome in an outpost and have an empty space in your skill bar, the
  elite skill will end up there even if you already have an elite. However, all elites but one are
  removed when changing zone." "Characters opted in to Melandru's Accord cannot use skill tomes."
- List page: "PvE-only skills cannot be learned with tomes."
  (https://wiki.guildwars.com/wiki/List_of_PvE-only_skills)

### 1.9 Hero skill trainers

Source: https://wiki.guildwars.com/wiki/Hero_skill_trainer

- "Hero skill trainers are skill trainers located in Nightfall and Eye of the North. These NPCs are
  recognized by the "[Hero Skills]" suffix-tags in their names."
- "To learn and/or unlock a skill at a hero skill trainer, the character must spend a hero skill
  point. Hero skill trainers will not display or offer to teach a character any skills unless that
  character has at least one hero skill point."
  - "Skills for all the professions can be viewed at a hero skill trainer, regardless of primary or
    current secondary profession."
  - "Hero skill trainers will only display skills a character does not already know."
  - "If the character does not already know the acquired skill, the character will also learn it
    regardless of their primary or current secondary profession. If the new skill is outside of
    their current professions, it becomes available when the character switches to the appropriate
    secondary profession."
- "Some hero skill trainers in Nightfall offer Sunspear skills to characters who have a rank of
  Sunspear Sergeant or higher."
- Locations: Nightfall - Istan: Pikin in Kamadan, Shiloh in Sunspear Great Hall; Kourna: Libeh in
  Command Post; Vabbi: Warden of Whispers in Chantry of Secrets, Warden of Whispers in The Kodash
  Bazaar; The Desolation: Godaj in Lair of the Forgotten; Realm of Torment: Hoju in Gate of Torment.
  Eye of the North - Far Shiverpeaks: Gedrel of Ascalon in Eye of the North, Kodan in Gunnar's Hold,
  Tyr the Skaald in Gunnar's Hold; Tarnished Coast: Lexx in Rata Sum. "Hero skill trainers in Eye
  of the North all offer the exact same skill set."
- "Skills can only be learned once a secondary profession has been chosen, otherwise the following
  dialogue is displayed: "I can't help but notice that you haven't chosen a secondary profession
  yet. You really ought to head back to town and get that sorted out. Come back to me when that's
  done and I'll be able to teach you and your Heroes some new skills.""
- What each sells: Appendix A.

### 1.10 PvE-only skills

Source: https://wiki.guildwars.com/wiki/List_of_PvE-only_skills

- "PvE-only skills are only accessible to roleplaying characters and only usable in PvE areas.
  PvE-only skills can be learned by a roleplaying character, but cannot be unlocked for the account.
  A character can only equip three PvE-only skills at a time."
- "Some titles provide passive PvE-only effects when selected in the hero panel."
- "Some special skills are available while playing in PvE areas. Although only available in PvE,
  those are not considered PvE skills by game mechanics."
- "PvE-only skills cannot be learned with tomes."
- Factions allegiance skills: "A character can only equip skills from one allegiance at a time."
- "Kurzick, Luxon and Sunspear PvE-only skills were introduced with the 15th June 2007 update."
  "Anniversary Celebration PvE-only skills were introduced with the 22nd April 2020 update."
- Skill page: "most PvE-only skills are linked to a title track instead of an attribute" and "Most
  PvE-only skills ... are not linked with a profession." "Some skills cannot be used in PvP; you can
  only equip three of these PvE skills at a time." (https://wiki.guildwars.com/wiki/Skill)
- Skill icon: "While in maps with PvP (effect), PvE-only skills will have a partially opaque overlay
  covering the entire icon, designating that they cannot be used while in the area."
  (https://wiki.guildwars.com/wiki/Skill_icon)

Allegiance (Kurzick/Luxon) skills, https://wiki.guildwars.com/wiki/Allegiance_skill:

- "They are linked to the allegiance rank title in the same way many skills are linked to character
  attributes. The higher your rank in a title, the better the effects of all the skills of that
  faction for all your characters."
- "They can be obtained in exchange for 3,000 Luxon faction points or Kurzick faction points per
  skill; they are available from Luxon Scavengers and Kurzick Bureaucrats in Guild Halls and some
  Factions outposts."
- "You must have at least rank 1 in the the corresponding title track, and you have to be level 20 to
  learn any skills of that faction."
- "Being PvE-only skills, allegiance skills cannot be equipped by heroes."
- "You can not equip both Luxon and Kurzick skills on the same skill bar at the same time."
- Anomaly: "When you try to equip both a Kurzick and a Luxon allegiance skill, the message informs
  you of having more than 3 PvE-only skills."
- Anomaly: "When your character does not have a secondary profession, all allegiance skills appear in
  your [K] window, allowing you to equip up to 3 allegiance skills from any profession. However, skill
  templates of such bars cannot be loaded after saving and do not result in viable links if sent to
  the chat window."
- The ten skills: Warrior "Save Yourselves!", Ranger Triple Shot, Monk Selfless Spirit, Necromancer
  Signet of Corruption, Mesmer Ether Nightmare, Elementalist Elemental Lord, Assassin Shadow
  Sanctuary, Ritualist Summon Spirits, Paragon Spear of Fury, Dervish Aura of Holy Might. "The Kurzick
  and Luxon versions are considered separate skills, however you cannot simultaneously equip both a
  Kurzick skill and a Luxon skill." (https://wiki.guildwars.com/wiki/Allegiance_rank)
- Skill page: "The 20 Factions PvE-only skills are made up of 10 pairs of duplicate skills: one linked
  to the Friend of the Kurzicks title track and one linked to the Friend of the Luxons title track.
  Only one allegiance's skills can be equipped at a time, but all 20 can still be learned by a
  single character." (https://wiki.guildwars.com/wiki/Skill)
- Exchanging faction for a skill also counts 6,000 title points for 3,000 faction spent ("You must
  have at least rank 1 with the appropriate faction and be level 20 in order to exchange points for
  skills.") (https://wiki.guildwars.com/wiki/Allegiance_rank)
- The Bureaucrat's menu: "Kurzick skills (3,000 faction each)" "(only available if your character is
  a level 20 roleplaying character)"; then "Learn <Skill> (<Profession> skill). (Use 3,000
  faction.)" per skill (https://wiki.guildwars.com/wiki/Kurzick_Bureaucrat; messages in section 6).

Allegiance rank -> effective attribute rank (https://wiki.guildwars.com/wiki/Allegiance_rank):

| Allegiance rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Effective attribute rank | 0 | 2 | 5 | 7 | 10 | 12 | 15 | 15 | 15 | 15 | 15 | 15 | 15 |

Faction allegiance title track (same page):

| Tier | Rank names | Faction transferred | Faction cap increase |
|---|---|---|---|
| 1 | Kurzick/Luxon Supporter (1) | 100,000 | 5,000 |
| 2 | Friend of the Kurzicks/Luxons (2) | 250,000 | 6,000 |
| 3 | Companion of the Kurzicks/Luxons (3) | 400,000 | 7,000 |
| 4 | Ally of the Kurzicks/Luxons (4) | 550,000 | 8,000 |
| 5 | Sentinel of the Kurzicks/Luxons (5) | 875,000 | 9,000 |
| 6 | Steward of the Kurzicks/Luxons (6) | 1,200,000 | 10,000 |
| 7 | Defender of the Kurzicks/Luxons (7) | 1,850,000 | 11,000 |
| 8 | Warden of the Kurzicks/Luxons (8) | 2,500,000 | 12,000 |
| 9 | Bastion of the Kurzicks/Luxons (9) | 3,750,000 | 13,000 |
| 10 | Champion of the Kurzicks/Luxons (10) | 5,000,000 | 14,000 |
| 11 | Hero of the Kurzicks/Luxons (11) | 7,500,000 | 15,000 |
| 12 | Savior of the Kurzicks/Luxons (12) | 10,000,000 | 16,000 |

| Method | Faction points spent | Title points gained |
|---|---|---|
| Donate faction points to your guild (1) ("Raise Alliance reputation") | 5,000 | 10,000 |
| Exchange faction points for Amber Chunks or Jadeite Shards | 5,000 | 5,000 |
| Exchange faction points for Passage Scrolls to either Urgoz's Warren or The Deep | 1,000 | 1,000 |
| Exchange faction points for Kurzick or Luxon skills (2) | 3,000 | 6,000 |
| Turning in Shiro's Return | None | 10,000-120,000 depending on mode and pages filled |
| Turning in Young Heroes of Tyria | None | 16,000-90,000 depending on pages filled |

(1) "You must be in a guild with allegiance to the appropriate faction in order to transfer faction
in this manner." (2) "You must have at least rank 1 with the appropriate faction and be level 20 in
order to exchange points for skills."

Sunspear skills, https://wiki.guildwars.com/wiki/Sunspear_skill and
https://wiki.guildwars.com/wiki/Sunspear_rank:

- "Sunspear skills are PvE-only skills available to characters on accounts with the Nightfall
  campaign. They each cost one hero skill point and are available from the hero skill trainers at
  Kamadan, the Sunspear Great Hall, and the Command Post after reaching the first rank of the
  Sunspear title track."
- "The skills are dependent upon one's Sunspear rank, rather than an attribute. Because PvE-only
  skills cannot be unlocked, heroes may not use Sunspear skills. Since the May 17th, 2012 update,
  only Sunspear Rebirth Signet and Vampirism (due to a bug) continue to scale above Sunspear rank 5
  (Sunspear Captain). All other skills reach maximum effectiveness at rank 5."
- "You can learn PvE-only Sunspear skills after obtaining your secondary profession with an Elonian
  character or after reaching rank 1 (Sunspear Sergeant) with a non-Elonian character. Runduk can
  teach you Sunspear Rebirth Signet. Elonian characters can obtain this signet after reaching rank 1
  as this trainer does not require you to have a secondary profession. The Nightfall hero skill
  trainers can teach you one skill for each profession: Whirlwind Attack, Never Rampage Alone, Seed
  of Life, Necrosis, Cry of Pain, Intensity, Critical Agility, Vampirism, "There's Nothing to Fear!",
  Eternal Aura."
- Pikin, when the rank is 0: "You must achieve at least rank 1 of the Sunspear title track before you
  can learn any Sunspear skills!" (https://wiki.guildwars.com/wiki/Pikin)

| Tier | Title | Promotion points |
|---|---|---|
| 1 | Sunspear Sergeant (1) | 50 |
| 2 | Sunspear Master Sergeant (2) | 100 |
| 3 | Second Spear (3) | 175 |
| 4 | First Spear (4) | 300 |
| 5 | Sunspear Captain (5) | 500 |
| 6 | Sunspear Commander (6) | 1,000 |
| 7 | Sunspear General (7) | 2,500 |
| 8 | Sunspear Castellan (8) | 7,500 |
| 9 | Spearmarshal (9) | 15,000 |
| 10 | Legendary Spearmarshal (10) | 50,000 |

"For all Sunspear title skills (except Sunspear Rebirth Signet and Vampirism's attack skill, which
scale linearly with Sunspear rank) Sunspear rank translates to effective attribute rank as follows":

| Sunspear rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Effective attribute rank | 0 | 3 | 6 | 9 | 12 | 15 | 15 | 15 | 15 | 15 | 15 |

Lightbringer skills, https://wiki.guildwars.com/wiki/Lightbringer_rank:

- In-game: "Each rank you gain as a Lightbringer will make you more powerful. Once you gain a high
  enough rank, you will be taught skills known only to the Order of Whispers."
- "As you increase your Lightbringer rank, talk to the Seeker of Whispers in the Chantry of Secrets
  to gain the following PvE-only skills: Lightbringer (title effect, rank 1 - Lightbringer);
  Lightbringer's Gaze (rank 2 - Adept Lightbringer); Lightbringer Signet (rank 3 - Brave
  Lightbringer)." Lightbringer's Gaze page: "Seeker of Whispers in the Chantry of Secrets will award
  this skill for achieving the title of Adept Lightbringer."
  (https://wiki.guildwars.com/wiki/Lightbringer%27s_Gaze)

| Tier | Title | Promotion points |
|---|---|---|
| 1 | Lightbringer (1) | 100 |
| 2 | Adept Lightbringer (2) | 300 |
| 3 | Brave Lightbringer (3) | 1,000 |
| 4 | Mighty Lightbringer (4) | 2,500 |
| 5 | Conquering Lightbringer (5) | 7,500 |
| 6 | Vanquishing Lightbringer (6) | 15,000 |
| 7 | Revered Lightbringer (7) | 25,000 |
| 8 | Holy Lightbringer (8) | 50,000 |

Eye of the North (Asura, Deldrimor, Ebon Vanguard, Norn):

- Each title "Used as the attribute for" its skills; "One hero skill point is awarded for attaining
  each rank." Title effects at rank 1: Asura - talk to Lexx in Rata Sum for Edification; Deldrimor -
  Kodan for Stout-Hearted; Ebon Vanguard - Gedrel of Ascalon for Rebel Yell; Norn - Tyr the Skaald
  for Heart of the Norn. (https://wiki.guildwars.com/wiki/Asura_rank,
  https://wiki.guildwars.com/wiki/Deldrimor_rank, https://wiki.guildwars.com/wiki/Ebon_Vanguard_rank,
  https://wiki.guildwars.com/wiki/Norn_rank)
- The skills themselves come from skill quests; e.g. Asuran Scan - "Skill quests: The Cipher of
  Grenth (Tarnished Haven)" (https://wiki.guildwars.com/wiki/Asuran_Scan); Ebon Battle Standard of
  Courage - "Be Very, Very Quiet... (from Vael in Grothmar Wardowns)"
  (https://wiki.guildwars.com/wiki/Ebon_Battle_Standard_of_Courage); Dwarven Stability - "The Big
  Unfriendly Jotun (from Undrath Blastrock in Sifhalla)" (https://wiki.guildwars.com/wiki/Dwarven_Stability).
  Every Eye of the North skill quest with its skills is in Appendix B ("Eye of the North").
  Skill_rewards lists them as "Eye of the North PvE-only skills" (https://wiki.guildwars.com/wiki/Skill_rewards).
- Asura rank (title skill attribute) -> effective attribute rank:

| Asura rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Effective attribute rank | 0 | 3 | 6 | 9 | 12 | 15 | 15 | 15 | 15 | 15 | 15 |

  The Deldrimor, Ebon Vanguard and Norn pages carry the identical table ("For title skills, <title>
  rank translates to effective attribute rank as follows": 0, 3, 6, 9, 12, 15, 15, 15, 15, 15, 15 for
  ranks 0 to 10) (https://wiki.guildwars.com/wiki/Deldrimor_rank,
  https://wiki.guildwars.com/wiki/Ebon_Vanguard_rank, https://wiki.guildwars.com/wiki/Norn_rank).

Eye of the North title tracks (reputation points per rank; last column is the title's passive bonus):

| Tier | Asura title | Deldrimor title | Ebon Vanguard title | Norn title | Reputation points |
|---|---|---|---|---|---|
| 1 | Not Too Smelly (1) | Delver (1) | Agent (1) | Slayer of Imps (1) | 1,000 |
| 2 | Not Too Dopey (2) | Stout Delver (2) | Covert Agent (2) | Slayer of Beasts (2) | 4,000 |
| 3 | Not Too Clumsy (3) | Gutsy Delver (3) | Stealth Agent (3) | Slayer of Nightmares (3) | 8,000 |
| 4 | Not Too Boring (4) | Risky Delver (4) | Mysterious Agent (4) | Slayer of Giants (4) | 16,000 |
| 5 | Not Too Annoying (5) | Bold Delver (5) | Shadow Agent (5) | Slayer of Wurms (5) | 26,000 |
| 6 | Not Too Grumpy (6) | Daring Delver (6) | Underground Agent (6) | Slayer of Demons (6) | 40,000 |
| 7 | Not Too Silly (7) | Adventurous Delver (7) | Special Agent (7) | Slayer of Heroes (7) | 56,000 |
| 8 | Not Too Lazy (8) | Courageous Delver (8) | Valued Agent (8) | Slayer of Champions (8) | 80,000 |
| 9 | Not Too Foolish (9) | Epic Delver (9) | Superior Agent (9) | Slayer of Hordes (9) | 110,000 |
| 10 | Not Too Shabby (10) | Legendary Delver (10) | Secret Agent (10) | Slayer of All (10) | 160,000 |

Passive bonus columns, per tier 1..10: Asura "Max energy" +7, +9, +11, +13, +15, +15, +15, +15, +15,
+15; Deldrimor "Bonus damage and health gain against a Destroyer" 7, 9, 11, 13, 15, 15, 15, 15, 15,
15; Ebon Vanguard "Armor rating" +6, +7, +8, +9, +10, +10, +10, +10, +10, +10 and "Adrenaline gain"
+40%, +55%, +70%, +85%, +100%, +100%, +100%, +100%, +100%, +100%; Norn "Max health" +60, +70, +80,
+90, +100, +100, +100, +100, +100, +100. (Same four pages.)

Core PvE-only and others:

- Anniversary elites: "The 10 Core PvE-only elite skills require a Proof of Triumph from the
  Anniversary Celebration and access to different campaigns to obtain."
  (https://wiki.guildwars.com/wiki/Skill). Proof of Triumph: "While this item is carried by a party
  member, the following bosses will spawn ... These bosses possess unique PvE-only elite skills that
  can only be captured from them this way": Abaddon's Cursed in Perdition Rock - Soul Taker
  (Necromancer), Over the Limit (Elementalist); Blade Ancient Syu-Shai in Raisu Palace (explorable
  area) - Seven Weapons Stance (Warrior), Shadow Theft (Assassin), Weapons of Three Forges
  (Ritualist); Fureyst Sharpsight in Sacnoth Valley - "Together as One!" (Ranger), Time Ward
  (Mesmer); Yoannh the Rebuilder in The Ruptured Heart - Judgment Strike (Monk), Heroic Refrain
  (Paragon), Vow of Revolution (Dervish). "One in exchange for 5 Proofs of Legend with the Ancient
  Anniversary Weaponsmith." "The Proof of Triumph is not "consumed" by capturing any of these skills
  and will remain in the inventory." "These are the only PvE-only Elite skills that are linked to a
  profession's attribute." (https://wiki.guildwars.com/wiki/Proof_of_Triumph)
- "The only Core PvE-only non-elite profession skill is Soul Ignition." "The only common PvE skill is
  the Signet of Capture." (https://wiki.guildwars.com/wiki/Skill)
- Elite PvE-only skills learned only by quests: "Junundu Siege (initially Unknown Junundu Ability)
  is obtained through the primary quest, Horde of Darkness, acquired at the Bone Palace." "Three Norn
  Animal Blessing skills (Ursan Blessing, Raven Blessing, and Volfen Blessing) are rewards from
  quests given by Hogni Truthseeker." (https://wiki.guildwars.com/wiki/Elite_skill). Junundu Siege:
  "After completing the skill acquisition quest, this skill will be available whenever your
  character is riding a Junundu in the Desolation." (https://wiki.guildwars.com/wiki/Junundu_Siege)

### 1.11 Elite skills

Source: https://wiki.guildwars.com/wiki/Elite_skill

- "Players may only include one elite skill in their build. However, under special circumstances, a
  skill bar might have several Elites".
- "Elite skill icons are indicated by a golden border, and within the Skills and Attributes Panel
  with yellow text."
- Acquisition: "Unlock through a Priest of Balthazar." "Learn and unlock by using a Signet of Capture
  while standing near a dead boss who has the skill. There are three permanent elite PvE-only skills
  that can only be learned via quests." "Learn previously unlocked elite skills (via other
  characters, a Priest of Balthazar, or purchasing account upgrades via the Guild Wars Online
  Store) by using an appropriate elite skill tome."
- "Elite skills cannot be learned or unlocked at skill trainers or through skill quests, except for
  certain elite PvE-only skills, which can only be learned via quests".
- "There are elite monster skills; however, from the point of game mechanics, there is no difference
  with non-elite monster skills (unlike players, NPCs do not have the elite-specific limits)."
- Temporary elites: "Some elite skills are temporarily available, such as event-related elite skills
  and elite skills found in the Bonus Mission Pack quests." (April Fools' Annihilator - "Tango
  Down!"; Halloween Scarred Psyche - Cry of Madness; The Battle of Jahai - Dragon Slash (Turai Ossa);
  The Flight North - Shared Burden (Gwen); The Rise of the White Mantle - Signet of the Unseen; The
  Tengu Accords - Offering of Spirit (Togo).)

Total number of elite skills (number in brackets = the anniversary elites, per footnote 6):

| | W | R | Mo | N | Me | E | A | Rt | P | D | Common [fn 5] | Total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Core [fn 6] | 5 (1) | 5 (1) | 5 (1) | 5 (1) | 5 (1) | 5 (1) | (1) | (1) | (1) | (1) | 1 | 31 (10) |
| Prophecies | 11 [fn 1] | 10 | 10 | 10 | 9 [fn 2] | 10 | - | - | - | - | 1 | 61 |
| Factions | 10 | 10 | 10 | 10 | 10 | 10 | 15 | 15 | - | - | - | 90 |
| Nightfall | 10 | 10 | 10 | 10 | 10 | 10 | 10 | 10 | 15 | 15 | 2 | 112 |
| Eye of the North [fn 3] | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 3 |
| Bonus Mission Pack [fn 4] | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 4 |
| Total | 36 (1) | 35 (1) | 35 (1) | 35 (1) | 34 (1) | 35 (1) | 25 (1) | 25 (1) | 15 (1) | 15 (1) | 11 | 301 (10) |

Footnotes as on the page: [fn 1] "Warriors have one extra elite because Hundred Blades was originally a
non-elite skill."  [fn 2] "Mesmers have one less elite because Mantra of
Celerity was removed before Guild Wars was originally released." [fn 3] "There
are no profession-specific elite skills unique to Eye of the North. In order to capture elites in Eye
of the North regions, access to the campaign the skill originates from is required." [fn 4] "All
available elite skills in the Bonus Mission Pack quests are temporary and limited to the quest they
are found in." [fn 5] "This includes event-related skills and such found in the Bonus Mission Pack
quests". [fn 6] "This includes the elite skills added for the 15 year anniversary celebration in
brackets."

Skill Hunter title (https://wiki.guildwars.com/wiki/Skill_Hunter): character-based, per campaign.

| Title | Campaign | Elite skills |
|---|---|---|
| Tyrian Elite Skill Hunter | Prophecies | 90 |
| Canthan Elite Skill Hunter | Factions | 120 |
| Elonian Elite Skill Hunter | Nightfall | 140 |

"There are 40 core elite skills which will count towards all three title tracks when captured." "The
10 Anniversary skills count towards each title without raising the maximum count". Legendary Skill
Hunter: 3 maxed Skill Hunter titles. "Simply acquiring an elite skill will contribute to the
appropriate title track." "You need to capture 290 elite skills to gain the title." "The cost of
learning eight new professions (in addition to the primary and first secondary, which is acquired for
free) is 4000 gold."

### 1.12 Skill quantity

Source: https://wiki.guildwars.com/wiki/Skill ("Skill quantity"; numbers in brackets are PvE-only)

| Profession | Core non-elite | Core elite | Prophecies non-elite | Prophecies elite | Factions non-elite | Factions elite | Nightfall non-elite | Nightfall elite | EotN non-elite | EotN elite | Total non-elite | Total elite | Total all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Warrior | 35 | 5 (1) | 24 | 11 | 20 (2) | 10 | 15 (1) | 10 | 10 | - | 104 (3) | 36 (1) | 140 (4) |
| Ranger | 35 | 5 (1) | 25 | 10 | 20 (2) | 10 | 15 (1) | 10 | 10 | - | 105 (3) | 35 (1) | 140 (4) |
| Monk | 35 | 5 (1) | 26 | 10 | 20 (2) | 10 | 15 (1) | 10 | 10 | - | 106 (3) | 35 (1) | 141 (4) |
| Necromancer | 35 | 5 (1) | 27 | 10 | 20 (2) | 10 | 15 (1) | 10 | 10 | - | 107 (3) | 35 (1) | 142 (4) |
| Mesmer | 35 | 5 (1) | 23 | 9 | 20 (2) | 10 | 15 (1) | 10 | 10 | - | 103 (3) | 34 (1) | 137 (4) |
| Elementalist | 35 (1) | 5 (1) | 29 | 10 | 20 (2) | 10 | 15 (1) | 10 | 10 | - | 109 (4) | 35 (1) | 144 (5) |
| Assassin | - | - (1) | - | - | 60 (2) | 15 | 15 (1) | 10 | 10 | - | 85 (3) | 25 (1) | 110 (4) |
| Ritualist | - | - (1) | - | - | 60 (2) | 15 | 15 (1) | 10 | 10 | - | 85 (3) | 25 (1) | 110 (4) |
| Paragon | - | - (1) | - | - | - (2) | - | 60 (1) | 15 | 10 | - | 70 (3) | 15 (1) | 85 (4) |
| Dervish | - | - (1) | - | - | - (2) | - | 60 (1) | 15 | 10 | - | 70 (3) | 15 (1) | 85 (4) |
| Common | 1 (1) | - | - | - | - | - | - (3) | - | - (47) | - (3) | 1 (51) | - (3) | 1 (54) |
| Subtotal (PvE-only) | (2) | (10) | (0) | (0) | (20) | (0) | (13) | (0) | (47) | (3) | (82) | (13) | (95) |
| Subtotal (PvP/PvE) | 211 | 30 | 154 | 60 | 240 | 90 | 240 | 110 | 100 | 0 | 945 | 290 | 1235 |
| Total | 213 | 40 | 154 | 60 | 260 | 90 | 253 | 110 | 147 | 3 | 1027 | 303 | 1330 |

Page notes: "Numbers in brackets indicate PvE-only skills." "Resurrection Signet is the only common
(non-profession) skill available for PvP characters." "The only common PvE skill is the Signet of
Capture." "This list does not include special skills or title effects." "If the sum is 1329, the
character has learned all available skills." "To check the number of unlocked skills, add a hero to
your party and scroll through its primary and secondary professions. Keep in mind this omits PvE-only
skills."

## 2. Unlocked for the account vs learned by a character

Source: https://wiki.guildwars.com/wiki/Unlock

- "In the game, the term unlock means to make available for all PvP-only characters and heroes on a
  game account to use. Skills, upgrade components, runes, heroes, and charmable animals can be
  unlocked."
- Tablet of Wisdom: "When you learn new skills, gain new weapon components, or find new runes you will
  receive a message that tells you that you have unlocked that skill/component/rune. Not only does
  this mean that your character can make use of that which you have unlocked, it also opens the
  unlock across your entire account making it usable on any PvP character that you create from that
  point forward. Should you decide to compete in PvP, you can also earn faction that allows you to
  unlock further skills, components, and runes for you account."
- "Anything, except for charmable animals and the heroes M.O.X., Miku and Zei Ri, can be unlocked by
  exchanging Balthazar faction with a Priest of Balthazar, provided the account has the required
  campaign. ... Skill Unlock Packs, Pet Unlock Pack, and PvP Item Unlock Pack can be bought. It is
  also possible to unlock anything through PvE play by: Learning skills through skill quests, skill
  trainers, hero skill trainers or using a Signet of Capture. Identifying items with upgrade
  components or runes. Obtaining a hero. Using Charm Animal on a charmable animal and bringing it to
  Emryd the Tamer."
- Roleplaying characters: "Unlocking benefits roleplaying (PvE) characters less than PvP characters
  since they must still learn skills (even if skill tomes can be used) and obtain all items and heroes
  individually, regardless of what has been unlocked on the account. Notably, none of the PvE-only
  skills can be unlocked. However: Unlocked skills can be used by heroes, which is very important for
  teambuilding. Unlocked non-elite skills will become available from all skill trainers of the
  appropriate campaign (except Halbrik in pre-Searing), allowing you to buy any non-elite, non PvE-only
  skill of a campaign earlier. Unlocked skills can be learned by using a skill tome. Unlocked pets can
  be charmed at the Zaishen Menagerie. These benefits are not available to characters opted in to
  Melandru's Accord."
- Balthazar faction prices:

| Name | Balthazar faction |
|---|---|
| Non-elite skill | 1,000 |
| Elite skill | 3,000 |

| Name | Balthazar faction |
|---|---|
| Insignia | 1,000 |
| Common rune | 1,000 |
| Minor rune of <attribute> | 1,000 |
| Major rune of <attribute> (1) | 1,500 |
| Superior rune of <attribute> (1) | 2,000 |
| Weapon upgrade (2) | 1,000 |
| Inscription (2) | 1,000 |

(1) "Superior and major runes can only be unlocked with faction after unlocking the lesser versions.
Identifying runes in PvE will unlock only that specific level of rune, and it cannot be created for
PvP equipment without first unlocking all lesser runes of that attribute." (2) "Many weapon upgrades
and inscriptions have degrees of quality that use the same entry in the list ... The perfect/maximum
will only appear in the list once the lesser degree has been unlocked. For weapon upgrades and
inscriptions, only the highest quality unlocked will be available in the PvP Equipment panel."

| Name (heroes) | Balthazar faction |
|---|---|
| Acolyte Jin, Acolyte Sousuke, Anton, Dunkoro, General Morgahn, Gwen, Hayda, Jora, Kahmu, Koss, Livia, Melonni, Norgu, Olias, Ogden Stonehealer, Pyre Fierceshot, Vekk, Xandra, Zenmai | 3,000 |
| Goren, Margrid the Sly, Master of Whispers, Tahlkora, Razah, Zhed Shadowhoof | 6,000 |
| Keiran Thackeray | 7,777 |
| Devona, Ghost of Althea | 100,000 |

"Unlocking a hero also unlocks their default skills." Notes: "UAS refers to an account or character
that has Unlocked All Skills." "UAX means that everything has been unlocked on an account." "PvP
Access Kit was removed with the 12/03/2025 Update."

Source: https://wiki.guildwars.com/wiki/Skill

- "Each time a PvE character learns a new skill (except for PvE-only skills), a small dialog box
  appears informing that the skill has become unlocked for the account."
- "When a skill is unlocked on an account, it can be used by all PvP-only characters and heroes of
  the account. Additionally, PvE characters can use a skill tome or elite skill tome (if the skill was
  elite) to learn the unlocked skill. If the unlocked skill was non-elite, all skill trainers of that
  skill's campaign (with the exceptions of Halbrik in Ascalon (pre-Searing)) will start offering the
  skill for all PvE characters of the account, even if it was not already part of their original
  unique set of skills for sale."
- "Skills can also be unlocked without being learned by: Purchasing a skill or an elite skill from a
  Priest of Balthazar. Gaining a hero, since each hero has a unique set of default skills. Purchasing
  PvP unlock packs through the online store".
- "Thus, skills can be one of four ways, from least available to most:
  1. Locked and unknown to both the account, and to any character (initial state).
  2. Locked for the account, but known to the current character (PvE-only skills).
  3. Unlocked for the account, but unknown to the current character (PvE characters only).
  4. Unlocked and known to both the account, and the current character."
- "Only accounts with the respective campaign may use a skill from it, and only characters of the
  respective profession can use it."

Priest of Balthazar, https://wiki.guildwars.com/wiki/Priest_of_Balthazar: "allows the player to cash
in Balthazar faction points, which are awarded for success in all types of PvP games in exchange for
unlocking skills, upgrade components, and heroes. This core NPC is accessible to any kind of
character as all can enter the Battle Isles and their guild's guild hall." Locations: Core - The
Battle Isles: Codex Arena (Tyren), Great Temple of Balthazar, Guild hall (if purchased, costs 10
platinum), Random Arenas (Jhoneil), Zaishen Challenge (Willem), Zaishen Elite (Garemm); Prophecies -
Ascalon Arena (Garemm), Shiverpeak Arena (Willem); Factions - Fort Aspenwood (Kurzick), Fort Aspenwood
(Luxon), The Jade Quarry (Kurzick), The Jade Quarry (Luxon); Nightfall - Sunspear Arena (Garemm).
"The available unlocks will be limited for accounts without each of the three campaigns and Eye of
the North." "Unlocking heroes through this service is useless, since they can no longer be used in
any form of PvP and heroes unlocked through this method are not unlocked in PvE." Anomaly: "Does not
offer to unlock the heroes Miku and Zei Ri, but can unlock Keiran Thackeray and Devona."

Skill Unlock Packs, https://wiki.guildwars.com/wiki/Skill_Unlock_Pack: "Each pack can be activated
only if you own the corresponding campaign and will unlock all the skills in that campaign or
expansion, with the exception of PvE-only skills."

| Pack Name | In-game description | List of skills |
|---|---|---|
| Prophecies Skill Unlock Pack | Take your game to a new level by unlocking 214 skills introduced in Guild Wars Prophecies. You must own either Prophecies or Reforged before you can purchase this kit. The unlock pack costs $5.99USD. | List of Prophecies skills |
| Factions Skill Unlock Pack | Take your game to a new level by unlocking 330 skills introduced in Guild Wars Factions. You must own either Factions or Reforged before you can purchase this kit. The unlock pack costs $5.99USD. | List of Factions skills |
| Nightfall Skill Unlock Pack | Take your game to a new level by unlocking 350 skills introduced in Guild Wars Nightfall. You must own either Nightfall or Reforged before you can purchase this kit. The unlock pack costs $5.99USD. | List of Nightfall skills |
| Eye of the North Skill Unlock Pack | Take your game to a new level by unlocking 100 skills introduced in the Guild Wars: Eye of the North expansion. You must own Eye of the North before you can purchase this kit. The unlock pack costs $5.99USD. | List of Eye of the North skills |

Notes: "These packs don't unlock PvE-only skills." "Your PvP-only characters can immediately use all
unlocked skills." "Your heroes can immediately use all unlocked skills, provided you don't uphold
Melandru's Accord." "Your roleplaying characters must learn unlocked skills before they can use
them. Unlocked elite skills become available from elite skill tomes. Unlocked non-elite skills become
available from skill tomes and from all skill trainers in the respective campaign, even if that skill
trainer would not ordinarily teach that skill. Unlocking skills has no effect for characters who
uphold Melandru's Accord."

What a PvP-only character can use, https://wiki.guildwars.com/wiki/PvP-only_character: "they do not
need to buy equipment, level up, do attribute quests, or earn skills. Instead they can use any of
those things which is already unlocked on their account, whether those skills were unlocked through
PvE play (on another character), through PvP faction-based rewards, or by purchasing the PvP Item
Unlock Pack. They can also use any of the skills included in their starter build, even if they
haven't been unlocked for the account."

Heroes, https://wiki.guildwars.com/wiki/Hero: "Players can customize a hero's skills (using the pool
of skills unlocked on the account)". "Opening the Skills and Attributes panel and selecting the
hero's portrait allows updating skills and attributes similar to a player character. Skill templates
can also be saved and used for heroes; however, similar to PvP-only characters, heroes only have
access to skills that are unlocked on the account, including elite skills. Similarly, they cannot use
PvE-only skills." "Recruiting heroes unlocks a number of skills for the account (specifically, those
the hero begins with)." Melandru's Accord: "Heroes can use their starting skills as well as skills
learned on the current character, but not skills from other heroes' starting skills."
(https://wiki.guildwars.com/wiki/Melandru%27s_Accord)

Campaign PvP editions, https://wiki.guildwars.com/wiki/Guild_Wars_Factions: "The PvP editions give
instant access and full skill lists for the PvP mode and the professions covered by the respective
campaigns. They do not provide access to the PvE campaigns."

## 3. The skills window (K): Skills and Attributes Panel

Source: https://wiki.guildwars.com/wiki/Skills_and_Attributes_Panel

- "The Skills and Attributes Panel (default keyboard shortcut 'K') allows for the customization of
  skills and attributes for your character and for any heroes in your party."
- Customization: "To customize your character or a hero, select their bust from the four windows at
  the top of the Skills and Attributes Panel. The glowing aura and yellow background will indicate
  the character currently selected. Customization can only occur in outposts and towns. In certain
  circumstances you are able to switch skills with those given to you by NPCs."
- Profession: "You can change the secondary profession of your character or heroes by selecting the
  drop down box to the right. Roleplaying characters can only choose secondary professions they have
  unlocked for that specific character while heroes and PvP-only characters can select any profession
  unlocked on that account. Players who cannot change their secondary profession will be unable to
  select the drop down box."
- Attributes: "customize the attribute points allocated to you and your heroes' primary and secondary
  attributes. Unmodified attribute ranks cannot be raised above twelve or lowered below zero." "The
  Attributes section details how many unused attribute points you have remaining and the current rank
  invested into your attributes. The number indicated in the up arrow states how many attribute
  points are needed to advance to the next rank while the number indicated in the down arrows indicate
  how many attribute points will be returned to the unused attribute points "pool" should you decrease
  the rank. Blue numbers represent an increase of the rank through various factors such as skills,
  consumables, blessings and runes while red numbers represent a decrease of the rank through factors
  such as hexes, conditions and environmental effects."
- Skills: "PvE characters can only choose skills they have learned through trainers or acquired
  through quests while Heroes and PvP characters can select any skills unlocked on that account. By
  selecting the two buttons to the right or the arrows icon (at the top or bottom of the section),
  skills can be sorted and displayed in different manners. Skills that are watermarked with a padlock
  icon (usually PvE only skills) indicates skills that are not permitted in certain areas; you will
  not be able to use that skill in that area if you proceed."
- Display style: Display as a list; Display as a small grid; Display as a large grid.
- Sort by: Attribute; Profession; Type; Cost; Activation Time; Recharge Time; Elite Status; Campaign.
- In the Codex Arena: "Display All Codex Skills"; "Display Equippable Codex Skills".
- Template (floppy disk icon, top left): "If a template has been saved with a primary and/or secondary
  profession you do not have access to on that specific character you will not be allowed to load
  it." Menu: "Load from Template - Used to load templates you have previously saved." "Save to
  Template - Used to save templates." "Manage Templates - Used to rename and delete templates."
  "Template Code - Used to view your current skills and attributes in a separate panel that can also
  be sent through chat."
- The panel does not show the skill point count: "The number of unredeemed skill points can be viewed
  using the Hero panel." (https://wiki.guildwars.com/wiki/Skill_point)
- Elites appear "within the Skills and Attributes Panel with yellow text."
  (https://wiki.guildwars.com/wiki/Elite_skill)
- Tutorial lines: Instructor Ng - "The Skills and Attributes panel lets you spend your attribute
  points. You can access your Skills and Attributes panel using the Menu or by pressing the "K"
  key." (https://wiki.guildwars.com/wiki/Monastery_Overlook)

Templates, https://wiki.guildwars.com/wiki/Template:

- "A template is a Skills/Attributes combination or an Armor/Weapon Equipment set. One can save your
  character's current set, restore previously saved sets, and manage the sets stored on your computer.
  All Guild Wars accounts and characters using that computer share the templates; which can also be
  displayed, copied, and pasted into the chat window for sharing with other players." Examples:
  "OQCiUyo8AkVwR4KMMGAAAEAA" (Skills), "Pk5hbug2fkaiklWVqQhyI90YjyIBLziyIBTpgyIBr7hyIbB" (Equipment).
- Skill templates "can be used for both PvE and PvP characters".
  - "A Template is grayed out for loading when it is illegal for the current character. A character
    cannot load a template designed for a different primary profession. A character cannot load a
    template that is designed with a secondary profession that the character cannot switch to (all
    PvE pre-Ascended characters). A template is "designed" for a secondary profession when it contains
    any skill points or skills for that profession."
  - "A character's secondary profession can change when loading a template."
  - "When the Template contains a skill the current character doesn't have, that skill slot is
    emptied."
  - "A high level character loading a template saved by a lower level character will result in
    unspent attribute points." "A low level character loading a template saved by a higher level
    character will have attribute points reduced proportionately."
- Equipment templates: "Only PvP characters can use Equipment Templates ... PvE characters cannot use
  Equipment Templates."
- Storage: "Each template is saved as a separate *.txt files on the local computer, containing the
  coding string for the template." Default: "C:\Users\<YourUserName>\Documents\Guild
  Wars\Templates\<Equipment> or <Skills>"; "a maximum of 550 saved templates" in the root of Skills,
  "circumvented by using sub-folders"; in game, "include the folder name when saving a template (for
  instance Warrior\template)".
- Load limitations: "While it is possible to save templates with temporary skill bars, such as while
  using Ursan Blessing, such templates cannot be loaded back." "This also applies to skill bars that
  include skills from a secondary profession, when the character has not yet committed to an initial
  secondary profession." "Templates that include the skills not yet learned by a character (or
  unlocked for a hero), may be loaded only partially: the slots with unavailable skills will be
  empty." "The same happens if you attempt to load for a hero a template which includes PvE-only
  skills like Sunspear Rebirth Signet." "Preview of a selected template does not take into account any
  attribute-specific runes in character's armor". Names: forbidden characters (. , < > : " / \ | ?)
  are removed on save; rename to include them fails; such files do not appear in the list.

Skill template code format, https://wiki.guildwars.com/wiki/Skill_template_format:

- "The skill template file consists of a single string such as ABJRkncAAAoVAAAAAAAA. This string is
  Base64 encoded. The following format assumes that the Base64 string has been decoded into a binary
  array which should be interpreted in the lowest-bit-first order."
- Header: before April 5, 2007: "4 Bits - Version Number - 0". After: "4 Bits - Template Type - 14
  (0xE) for Skill Template", "4 Bits - Version Number - 0".
- Professions: "2 Bits - A code controlling the number of encoded bits per profession id, decoded as
  follows: bits_per_profession_id = code * 2 + 4"; "n Bits - Primary Profession"; "n Bits -
  Secondary profession".
- Attributes: "4 Bits - Count of attributes"; "4 Bits - A code controlling the number of encoded bits
  per attribute id, decoded as follows: bits_per_attribute_id = code + 4"; then for each attribute "n
  Bits - Attribute id", "4 Bits - Attribute points".
- Skills: "4 Bits - A code controlling the number of encoded bits per skill id, decoded as follows:
  bits_per_skill_id = code + 8"; then for each of the eight skills "n Bits - Skill id".
- Tail: "1 Bit - Always zero, non-optional."
- Profession index: 0 None, 1 Warrior, 2 Ranger, 3 Monk, 4 Necromancer, 5 Mesmer, 6 Elementalist, 7
  Assassin, 8 Ritualist, 9 Paragon, 10 Dervish.
- Attribute index: 0 Fast Casting, 1 Illusion Magic, 2 Domination Magic, 3 Inspiration Magic, 4 Blood
  Magic, 5 Death Magic, 6 Soul Reaping, 7 Curses, 8 Air Magic, 9 Earth Magic, 10 Fire Magic, 11
  Water Magic, 12 Energy Storage, 13 Healing Prayers, 14 Smiting Prayers, 15 Protection Prayers, 16
  Divine Favor, 17 Strength, 18 Axe Mastery, 19 Hammer Mastery, 20 Swordsmanship, 21 Tactics, 22
  Beast Mastery, 23 Expertise, 24 Wilderness Survival, 25 Marksmanship, 29 Dagger Mastery, 30 Deadly
  Arts, 31 Shadow Arts, 32 Communing, 33 Restoration Magic, 34 Channeling Magic, 35 Critical Strikes,
  36 Spawning Power, 37 Spear Mastery, 38 Command, 39 Motivation, 40 Leadership, 41 Scythe Mastery, 42
  Wind Prayers, 43 Earth Prayers, 44 Mysticism. (26, 27, 28 are not listed on the page.)
- Skill index: "Please visit this page for the list of skills by their skill id."
  (https://wiki.guildwars.com/wiki/Skill_template_format/Skill_list - not copied here.)

## 4. The skill bar rules

- Size and slots: "The skill bar is a part of the user interface that displays skill icons of the
  skills currently equipped. The skill slots are numbered from 1 to 8, and can be activated by either
  clicking directly on the desired skill, or (at default settings) pressing the corresponding number
  on the keyboard. If no skill is equipped in a slot, it will be shown as a blank. Skills that are
  being used or queued will pulse." (https://wiki.guildwars.com/wiki/User_interface, "Skill bar";
  https://wiki.guildwars.com/wiki/Skill_bar redirects there)
- Where it may change: "The skills on the skill bar can only be modified in a town or outpost, though
  their order can be changed at any time by opening the Skills and Attributes Panel."
  (https://wiki.guildwars.com/wiki/User_interface). "In staging areas, a player can choose to equip
  skills in their skill bar, to a maximum of 8 skills (including at most one elite skill) at a time."
  (https://wiki.guildwars.com/wiki/Skill). Tablet of Wisdom: "Every time you are in a town or
  outpost, you are allowed to change your attribute settings (press "H" to view your attributes) and
  your skills (press "K" to view your skill list) as much as you see fit before continuing in your
  travels." Panel: "Customization can only occur in outposts and towns."
  (https://wiki.guildwars.com/wiki/Skills_and_Attributes_Panel). Staging vs combat area is a zone
  property: "A number that determines whether the instance is a staging or a combat area"; staging
  areas are towns, ports, outposts (including mission outposts), PvP staging locations and guild halls
  (https://wiki.guildwars.com/wiki/Zone).
- One elite: "A player can only equip one elite skill at a time (except when having used a Signet of
  Capture, and before changing zone; when a player zones, all elite skills except the rightmost one
  are removed)." (https://wiki.guildwars.com/wiki/Skill). "After zoning, only the right-most elite
  skill will remain on the skill bar." (https://wiki.guildwars.com/wiki/Elite_skill). History: "When
  zoning with more than one elite skill on the player's skillbar the rightmost skill is retained
  instead of the leftmost." (August 23, 2007 update notes, https://wiki.guildwars.com/wiki/Game_updates/20070823)
- Ways a bar holds more than one elite (https://wiki.guildwars.com/wiki/Elite_skill, "Copying elite
  skills"): Arcane Echo; Arcane Mimicry; Arcane Larceny, Arcane Thievery, Simple Thievery, Smooth
  Criminal; Inspired Enchantment and Revealed Enchantment; Inspired Hex and Revealed Hex; "Signet of
  Capture, using multiple copies of Signet of Capture, players can learn up to three additional
  elites." Also an elite tome used with an empty slot (1.8). Trivia: "Prior to the August 23, 2007
  update that limited a skill bar to having only 3 PvE-only skills, a player could capture up to 6
  elites in their skill bar in certain explorable areas in Prophecies, making it possible to have 7
  elite skills at once."
- Professions: "only characters of the respective profession can use it" and only "accounts with the
  respective campaign may use a skill from it" (https://wiki.guildwars.com/wiki/Skill). The secondary
  profession gives "a second set of attributes and skills"; "a character does not have access to
  their secondary profession's primary attribute ... (although characters may still obtain skills
  from the primary attribute of their secondary.)" (https://wiki.guildwars.com/wiki/Profession).
  Common skills (no profession): Resurrection Signet ("the only common (non-profession) skill
  available for PvP characters") and Signet of Capture ("The only common PvE skill")
  (https://wiki.guildwars.com/wiki/Skill). Kurzick Bureaucrat: "To use a Kurzick skill, you must, of
  course, be the correct profession." (https://wiki.guildwars.com/wiki/Kurzick_Bureaucrat)
- PvE-only limit: "Characters may now only equip up to 3 PvE-only skills at a time." (August 23,
  2007 Update 2, https://wiki.guildwars.com/wiki/Game_updates/20070823); "A character can only equip
  three PvE-only skills at a time." (https://wiki.guildwars.com/wiki/List_of_PvE-only_skills).
  Allegiance: one allegiance at a time; the refusal message for mixing them is the "more than 3
  PvE-only skills" message (anomaly, https://wiki.guildwars.com/wiki/Allegiance_skill). Signet of
  Capture counts as a PvE skill: up to three copies on the bar
  (https://wiki.guildwars.com/wiki/Signet_of_Capture).
- In PvP areas: PvE-only skills get the locked overlay and "cannot be used while in the area"
  (https://wiki.guildwars.com/wiki/Skill_icon); the panel padlock: "you will not be able to use that
  skill in that area if you proceed" (https://wiki.guildwars.com/wiki/Skills_and_Attributes_Panel).
  "Other skills have split versions for PvE and PvP, and update automatically when in each respective
  zone." (https://wiki.guildwars.com/wiki/Skill)
- Duplicates: Signet of Capture is the only skill the wiki states a character can hold more than one
  copy of ("Unlike other skills, it is possible to obtain multiple copies of Signet of Capture.") and
  equip more than once ("You can equip up to three copies of this signet on your skill bar.")
  (https://wiki.guildwars.com/wiki/Signet_of_Capture). An explicit "no duplicate skill" rule for the
  bar was not found (section 7).
- Learning onto the bar: a tome adds the learned skill "to the skillbar if there is an empty slot"
  (https://wiki.guildwars.com/wiki/Skill_tome); the Factions tutorial skills are "equipped in your
  Skill Bar" when given (https://wiki.guildwars.com/wiki/Monastery_Overlook); a capture replaces the
  Signet of Capture in its slot (https://wiki.guildwars.com/wiki/Signet_of_Capture).
- Bars replaced by the world ("locked" or temporary bars):
  - Junundu: "The Junundu skills will replace all skills of the character inside, except Signets of
    Capture." Junundu bar: Junundu Strike, Junundu Smash, Junundu Bite, (Optional: Unknown Junundu
    Ability / Junundu Siege, elite), Junundu Tunnel, Junundu Feast, Junundu Wail, Leave Junundu.
    "Regular skill slot swapping doesn't change which Junundu skill is replaced."
    (https://wiki.guildwars.com/wiki/Desert_Wurm_(disguise))
  - Norn blessings: "When using the elite skill Raven Blessing / Ursan Blessing / Volfen Blessing, a
    temporary skill bar replaces the current skill bar." (https://wiki.guildwars.com/wiki/List_of_temporary_skills)
  - Environment effects "change skill bars, max health, max energy, attributes and energy
    regeneration" (https://wiki.guildwars.com/wiki/Environment_effect).
  - Panel: "In certain circumstances you are able to switch skills with those given to you by NPCs."
    (https://wiki.guildwars.com/wiki/Skills_and_Attributes_Panel)
- Zoning effects (bar itself not reset; listed for context): "All effects ... are removed" etc.
  (https://wiki.guildwars.com/wiki/Zone)
- Heroes' bars: chosen in the same panel by selecting the hero's bust; only account-unlocked skills,
  no PvE-only skills; templates usable (https://wiki.guildwars.com/wiki/Hero). In explorables the
  Hero Control panel shows "A small skill bar for the character"; clicking a hero skill forces it,
  shift-click suppresses it (https://wiki.guildwars.com/wiki/Hero). Heroes switch to any secondary
  profession "from any campaign, even if not linked to the account"
  (https://wiki.guildwars.com/wiki/Profession).
- Secondary change and the bar: Game update June 15, 2007 second update "Fixed a bug that caused all
  skills to be removed from the Skill Bar when switching secondary professions." Notes: "A bug was
  introduced where changing your secondary profession removes all skills on your skill bar. This was
  rectified in the second update." (https://wiki.guildwars.com/wiki/Game_updates/20070615). What
  happens to the old secondary's skills that were on the bar is not stated (section 7).

## 5. Changing professions

Source: https://wiki.guildwars.com/wiki/Profession

- "A character starts with a primary profession and is also able to obtain a secondary profession."
- Factions professions (Assassin, Ritualist): "Role-playing characters may only choose these
  professions as their primary one if they are created in Cantha, though a character from any
  continent will also have access to these professions as secondary once they have met the
  qualifications to change their secondary profession." Nightfall (Paragon, Dervish): same, "created
  in Elona".
- Obtaining: "Role-playing characters obtain their secondary profession through quests early in their
  initial campaigns. Prophecies characters gain a secondary profession in A Second Profession from
  Armin Saberlin, excluding the Factions-only and Nightfall-only professions. Factions characters gain
  a secondary profession in Choose Your Secondary Profession from Master Togo, excluding the
  Nightfall-only professions. Nightfall characters gain a secondary profession in Choose Your
  Secondary Profession from First Spear Dehvad, excluding the Factions-only professions."
- Changing: "Role-playing characters cannot change freely between secondary professions until they
  have Ascended (Prophecies), become Weh no Su (Factions) or completed the quest Hunted! (Nightfall).
  Doing the Hunted! quest only qualifies native Elonians. Ascended Prophecies characters can take
  quests to unlock each secondary profession or visit the Profession Changer. Characters from other
  campaigns without access to Prophecies can only unlock secondary professions at a Profession
  Changer for a fee of 500 gold. Once a secondary profession has been unlocked, that character can
  freely switch between all the unlocked secondary professions via the Skills and Attributes Panel in
  any town or outpost, or by talking to a profession changer again. PvP characters can switch to any
  secondary profession from any campaign linked to the player's account. Heroes can switch to any
  secondary profession from any campaign, even if not linked to the account."
- Hunted!: "Upon completion, Nightfall characters will be able to change their secondary professions
  (at any profession changer) and gain the same non-exclusive benefits as Ascension in the Prophecies
  campaign or becoming Weh no Su in the Factions campaign." (https://wiki.guildwars.com/wiki/Hunted!)
- No primary change: none of the pages read (Profession, Profession changer, Skills and Attributes
  Panel, Character) describes a way to change a character's primary profession; the template page
  says "A character cannot load a template designed for a different primary profession."
  (https://wiki.guildwars.com/wiki/Template). The wiki does not say outright "the primary cannot be
  changed" on these pages (section 7).

Profession changers, https://wiki.guildwars.com/wiki/Profession_changer:

- "Profession changers are NPCs who can change your character's secondary profession. They will only
  offer to change your secondary profession once you have fulfilled a one-time requirement for each
  secondary you want to be able to switch to. In order to change secondary professions, you must be
  Ascended or Weh no Su, or must have completed the quest Hunted!, although the last option only works
  for Nightfall characters. Changing to each new secondary profession has a one-time fee of 500 gold;
  characters who want to change their secondary profession to any core profession also have the
  option of completing a quest in Prophecies. To be able to choose a non-core profession, you need to
  have the corresponding campaign on your account."
- "When changing your secondary profession, note that your character will temporarily lose access to
  all the skills for the old secondary profession. In return, the skills for the new secondary
  profession will be made accessible. Skills that your character can no longer access are not lost,
  they are simply hidden. Whenever you switch secondary professions, any previously obtained skill for
  that secondary profession will again be visible; this includes elite skills. Also, for rangers, any
  pet that you may have charmed will not be lost when you switch to something other than a ranger."
- "You are also able to change your secondary profession by using the drop-down menu on the Skills
  and Attributes Panel, which allows you to choose from all the secondary professions that your
  character has already unlocked. Hence these NPCs are only necessary for unlocking new secondary
  professions."
- Locations: Core - The Battle Isles, Great Temple of Balthazar: Profession Changer. Prophecies -
  Crystal Desert: Destiny's Gorge - Agastos the Brave (Warrior), Eulenias (Mesmer); Heroes' Audience -
  Zratha Kor (Necromancer), Cembrien (Elementalist); Seeker's Passage - Telius (Ranger), Nausuan
  (Monk). Factions - Kaineng City, Senji's Corner: Senji. Nightfall - Kourna, Command Post: Zuwarah
  (only after Building the Base: Prisoners of War).
- "When a secondary profession is switched via profession changer, that character automatically gains
  a small set of skills specific to that new secondary profession. The exact set of skills depends on
  whether the profession changer is one of those from the Prophecies campaign. Those of the Prophecies
  campaign gives a smaller set, but you can go to the profession changer in the Great Temple of
  Balthazar and gain the other skills."

| Core profession | Skills from the Prophecies profession changers |
|---|---|
| Warrior | Frenzy, Gash, Healing Signet, Sever Artery |
| Ranger | Charm Animal, Comfort Animal, Power Shot, Troll Unguent |
| Monk | Bane Signet, Banish, Healing Breeze, Orison of Healing |
| Necromancer | Animate Bone Horror, Deathly Swarm, Life Siphon, Vampiric Gaze |
| Mesmer | Conjure Phantasm, Empathy, Ether Feast, Imagined Burden |
| Elementalist | Aura of Restoration, Fire Storm, Flare, Glyph of Lesser Energy |

| Core profession | Skills from the non-Prophecies profession changers |
|---|---|
| Warrior | Cyclone Axe, Frenzy, Healing Signet, Mighty Blow, Sever Artery, Sprint |
| Ranger | Charm Animal, Comfort Animal, Power Shot, Read the Wind, Savage Shot, Troll Unguent |
| Monk | Bane Signet, Healing Breeze, Orison of Healing, Remove Hex, Resurrect, Reversal of Fortune |
| Necromancer | Animate Bone Fiend, Deathly Swarm, Faintheartedness, Life Siphon, Strip Enchantment, Vampiric Gaze |
| Mesmer | Backfire, Conjure Phantasm, Drain Enchantment, Empathy, Energy Tap, Ether Feast |
| Elementalist | Armor of Earth, Fire Storm, Gale, Ice Spikes, Lightning Orb, Ward Against Melee |

| Non-core profession | Skills from the non-Prophecies profession changers |
|---|---|
| Assassin | Dash, Death's Charge, Fox Fangs, Shadow Refuge, Twisting Fangs, Unsuspecting Strike |
| Ritualist | Brutal Weapon, Channeled Strike, Generous Was Tsungrai, Pain, Union, Weapon of Warding |
| Paragon | Anthem of Flame, Barbed Spear, Leader's Comfort, Mending Refrain, Signet of Synergy, Spear of Lightning |
| Dervish | Chilling Victory, Crippling Sweep, Grenth's Fingers, Heart of Holy Flame, Pious Assault, Vital Boon |

- Quests (any character, Prophecies): The Warrior's Path, The Ranger's Path, The Monk's Path, The
  Necromancer's Path, The Mesmer's Path, The Elementalist's Path.
- "Once a Tyrian character has gained the ability to change their secondary profession, they can go
  back to post-searing Ascalon and the Northern Shiverpeaks and do the skill quests of their new
  secondary there."
- Effect on skills seen at a hero skill trainer: a skill bought for another profession "becomes
  available when the character switches to the appropriate secondary profession."
  (https://wiki.guildwars.com/wiki/Hero_skill_trainer)
- Templates can switch the secondary on load ("A character's secondary profession can change when
  loading a template.") (https://wiki.guildwars.com/wiki/Template)
- Skill Hunter: "The cost of learning eight new professions (in addition to the primary and first
  secondary, which is acquired for free) is 4000 gold." (https://wiki.guildwars.com/wiki/Skill_Hunter)

## 6. How a purchase or unlock is shown to the player

- Unlock notice: "Each time a PvE character learns a new skill (except for PvE-only skills), a small
  dialog box appears informing that the skill has become unlocked for the account."
  (https://wiki.guildwars.com/wiki/Skill); "you will receive a message that tells you that you have
  unlocked that skill/component/rune" (Tablet of Wisdom, https://wiki.guildwars.com/wiki/Unlock). The
  exact wording of the dialog is not on these pages (section 7).
- Trainer window: shows locked, unlocked and known skills differently (image caption on
  https://wiki.guildwars.com/wiki/Unlock).
- Tome: wrong profession - "You cannot use the <Tome's name> because you are not a <Profession>";
  otherwise a selection window; known skills greyed out and "Learn" disabled; the window opens even
  when nothing is left to learn; it closes if the tome stack is moved or traded.
  (https://wiki.guildwars.com/wiki/Skill_tome)
- Signet of Capture: a skill-pick window with a "capture" button, greyed out for known skills and for
  campaigns not on the account; "No valid skills were found. You can only capture skills that
  correspond to your profession." (https://wiki.guildwars.com/wiki/Signet_of_Capture)
- Halbrik under level 10: "My services are reserved for those who serve the Ascalon Vanguard. Once you
  have proven your ability to Lieutenant Langmar, I would be happy to assist you in learning new
  skills." (https://wiki.guildwars.com/wiki/Halbrik)
- Nightfall hero skill trainer (https://wiki.guildwars.com/wiki/Template:Nightfall_hero_skill_trainer_dialogue):
  - No secondary: "I can't help but notice that you haven't chosen a secondary profession yet. You
    really ought to head back to town and get that sorted out. Come back to me when that's done and
    I'll be able to teach you and your Heroes some new skills."
  - No hero skill points, Sunspear rank 10: "As a Legendary Spearmarshal, you have reached the pinnacle
    as a Sunspear and will earn no further Hero skill points in this way. Nonetheless, in your travels
    you may find other ways to earn Hero skill points. If you do, I will be glad to teach you and your
    heroes more skills." with option "Can I use my own skill points to learn these skills?"
  - No hero skill points, below rank 10: "Not all of the Heroes you recruit are the same profession as
    you, but it is still your responsibility to teach them new skills. When you reach the rank of <name
    of your character's next Sunspear rank title>, you will gain Hero skill points that you can
    exchange for new skills for you and your Heroes. To find out more about gaining ranks, talk to
    Runduk in the Sunspear Great Hall." Option "Can I use my own skill points to learn these
    skills?" -> "For 1 platinum, I can convert one of your skill points to a Hero skill point." with
    "I'd like a Hero skill point. (Pay 1 platinum. Lose 1 skill point.)" / "Never mind."
  - Has hero skill points: "I see you have accrued <number> Hero skill points. No doubt this is the
    result of your fine work as a Sunspear. If you like, I will gladly teach you and your Heroes new
    skills." (wiki: plural "points" is used even with 1 point)
  - Nothing left: "You have surpassed my abilities as a <name of your character's current Sunspear rank
    title>. I have nothing new to teach you or your heroes that you don't already know."
  - Sunspear skills at rank 0 (Pikin): "You must achieve at least rank 1 of the Sunspear title track
    before you can learn any Sunspear skills!" (https://wiki.guildwars.com/wiki/Pikin)
- Kurzick Bureaucrat, "Kurzick skills (3,000 faction each)" (https://wiki.guildwars.com/wiki/Kurzick_Bureaucrat):
  - rank 0: "You must achieve at least rank 1 of the Friend of the Kurzicks title track before you can
    learn any Kurzick skills!"
  - under 3,000 faction: "You don't have enough faction points for that!"
  - all known: "You already know every Kurzick skill."
  - offer: "There is one Kurzick skill for each profession. For 3,000 Kurzick faction points, you may
    learn any of these skills. As a bonus, each skill you learn will add 6,000 points to your Friend of
    the Kurzicks title. You may not use these skills in PvP, and Heroes you command may not use them at
    all. To use a Kurzick skill, you must, of course, be the correct profession."
  - buttons, in page order: "Learn Shadow Sanctuary (Assassin skill). (Use 3,000 faction.)", "Learn
    Ether Nightmare (Mesmer skill). (Use 3,000 faction.)", "Learn Signet of Corruption (Necromancer
    skill). (Use 3,000 faction.)", "Learn Elemental Lord (Elementalist skill). (Use 3,000 faction.)",
    "Learn Selfless Spirit (Monk skill). (Use 3,000 faction.)", "Learn "Save Yourselves!" (Warrior
    skill). (Use 3,000 faction.)", "Learn Triple Shot (Ranger skill). (Use 3,000 faction.)", "Learn
    Aura of Holy Might (Dervish skill). (Use 3,000 faction.)", "Learn Summon Spirits (Ritualist skill).
    (Use 3,000 faction.)", "Learn Spear of Fury (Paragon skill). (Use 3,000 faction.)"
- Secondary profession quests: Factions Master Togo "Which secondary profession would you like to
  choose?" / "I will take <Profession> as my secondary profession." / "I am not ready to choose.";
  Nightfall First Spear Dehvad "I wish to take <Profession> as my secondary profession." / "I am not
  ready to choose." (pages in 1.6)
- Pre-Searing quest giver on giving skills: "I'll start by giving you a couple of skills." (Warrior
  Test, https://wiki.guildwars.com/wiki/Warrior_Test)
- Unspent attribute points (hero): "I have <number> unspent attribute points. Open the Skills and
  Attributes panel (<key>) and select me to spend my attribute points and increase the effectiveness
  of my skills." (https://wiki.guildwars.com/wiki/Hero)

## 7. Open points

What these pages did not give, with the routes tried:

1. Exact text of the "skill unlocked" dialog box. The Skill page only says "a small dialog box appears
   informing that the skill has become unlocked for the account". Tried:
   https://wiki.guildwars.com/wiki/Skill, https://wiki.guildwars.com/wiki/Unlock,
   https://wiki.guildwars.com/wiki/Tablet_of_Wisdom, searches
   `index.php?search=has been unlocked for your account`, `You have learned the skill`,
   `learned a new skill message` (api.php list=search).
2. An explicit rule that the same skill cannot be placed twice on a bar (other than Signet of
   Capture's "up to three copies"). Tried: https://wiki.guildwars.com/wiki/User_interface (Skill bar),
   https://wiki.guildwars.com/wiki/Skill, https://wiki.guildwars.com/wiki/Build, searches `same skill
   twice skill bar`, `duplicate skills skill bar equip`.
3. What happens to old-secondary skills that sit on the bar when the secondary changes (removed,
   blanked, kept). Only the 2007 bug ("all skills removed") is described. Tried:
   https://wiki.guildwars.com/wiki/Profession_changer, https://wiki.guildwars.com/wiki/Profession,
   https://wiki.guildwars.com/wiki/Skills_and_Attributes_Panel,
   https://wiki.guildwars.com/wiki/Game_updates/20070615, search `secondary profession changed skills
   removed from skill bar`.
4. A sentence that the primary profession can never be changed. Tried Profession, Profession changer,
   Character, Guide to character creation pages; not stated there in words.
5. The skill-trainer purchase window itself (buttons, confirmation, refusal text for "not enough skill
   points/gold"). The only description found is the Unlock image caption. Tried:
   https://wiki.guildwars.com/wiki/Skill_trainer, https://wiki.guildwars.com/wiki/Unlock,
   https://wiki.guildwars.com/wiki/Zhao_Di, `Template:Skill_trainer_dialogue` (does not exist), search
   `already know this skill trainer`.
6. Not copied in this pass (out of this subject's scope, present on the wiki): the per-skill tables
   of PvE-only skills (DPL tables on https://wiki.guildwars.com/wiki/List_of_PvE-only_skills) and the
   skill id list (https://wiki.guildwars.com/wiki/Skill_template_format/Skill_list).
7. Pages that came back empty under the titles tried (not redirects): `Skills_window`,
   `Skill_hunting`, `Capturing_elite_skills`, `Starting_skills`, `PvE_skill_restrictions`,
   `Skill_template_code`, `Skill_bar_lock`, `Skill_lock`, `Hero_skill_bar`, `Seeker_of_Whispers` and
   `Runduk` (raw fetch empty - likely a title-case or encoding miss on my side; their facts were taken
   from the Lightbringer rank and Sunspear rank pages instead).

## Appendix A. What each skill trainer and hero skill trainer teaches

Copied from the wiki's list pages (built from each trainer's NPC page). The general rules for each
list are in section 1.2. The core guild hall trainers are in 1.2 (not repeated).

### Prophecies skill trainers

Source: https://wiki.guildwars.com/wiki/List_of_Prophecies_skill_trainers

```text
  NOTE These skill trainers also offer all core and Prophecies skills which you have unlocked.

Halbrik in Ascalon City (pre-Searing):
  Warrior: Cyclone Axe, Executioner's Strike, Frenzy, Gash, Hammer Bash, Healing Signet, Sever Artery
  Ranger: Charm Animal, Comfort Animal, Dual Shot, Ignite Arrows, Point Blank Shot, Power Shot, Read the Wind, Troll Unguent
  Monk: Bane Signet, Banish, Healing Breeze, Orison of Healing, Retribution, Reversal of Fortune, Shielding Hands, Symbol of Wrath
  Necromancer: Animate Bone Horror, Blood Renewal, Deathly Swarm, Faintheartedness, Life Siphon, Soul Barbs, Vampiric Gaze, Vampiric Touch
  Mesmer: Backfire, Conjure Phantasm, Empathy, Ether Feast, Imagined Burden, Shatter Delusions
  Elementalist: Aura of Restoration, Blinding Flash, Fire Storm, Flare, Glyph of Lesser Energy, Lightning Javelin

Sir Bertran in Ascalon City:
  Warrior: Cyclone Axe, Executioner's Strike, Frenzy, Gash, Hammer Bash, Healing Signet, Sever Artery
  Ranger: Charm Animal, Comfort Animal, Dual Shot, Ignite Arrows, Point Blank Shot, Power Shot, Read the Wind, Troll Unguent
  Monk: Bane Signet, Banish, Guardian, Healing Breeze, Orison of Healing, Retribution, Reversal of Fortune, Shielding Hands, Symbol of Wrath
  Necromancer: Animate Bone Horror, Blood Renewal, Deathly Swarm, Faintheartedness, Life Siphon, Soul Barbs, Vampiric Gaze, Vampiric Touch
  Mesmer: Backfire, Conjure Phantasm, Empathy, Ether Feast, Imagined Burden, Shatter Delusions
  Elementalist: Aura of Restoration, Blinding Flash, Fire Storm, Flare, Glyph of Lesser Energy, Lightning Javelin

Taltosh in Grendich Courthouse:
  Warrior: Disrupting Chop, Wary Stance
  Ranger: Kindle Arrows, Predator's Pounce
  Monk: Judge's Insight, Restore Life
  Necromancer: Enfeebling Blood
  Mesmer: Epidemic, Physical Resistance
  Elementalist: Enervating Charge, Immolate, Phoenix

Captain Osric in Yak's Bend:
  NOTE This trainer also offers skills from the previous trainer Taltosh.
  Warrior: "For Great Justice!", "Watch Yourself!", Dismember, Endure Pain, Hamstring, Mighty Blow, Penetrating Blow, Power Attack, Sprint, Wild Blow
  Ranger: Call of Haste, Called Shot, Distracting Shot, Dodge, Favorable Winds, Feral Lunge, Hunter's Shot, Lightning Reflexes, Penetrating Attack, Quickening Zephyr
  Monk: Heal Area, Heal Party, Infuse Health, Live Vicariously, Mending, Purge Conditions, Resurrect, Smite, Strength of Honor, Vital Blessing
  Necromancer: Dark Pact, Insidious Parasite, Mark of Pain, Parasitic Bond, Putrid Explosion, Shadow Strike, Shadow of Fear, Soul Feast, Vile Touch, Weaken Armor
  Mesmer: Chaos Storm, Distortion, Diversion, Energy Burn, Energy Tap, Illusion of Haste, Mantra of Flame, Phantom Pain, Power Leak, Shatter Hex
  Elementalist: Armor of Earth, Earth Attunement, Eruption, Fireball, Frozen Burst, Ice Spikes, Lava Font, Magnetic Aura, Shard Storm, Ward Against Elements

Marna in Ice Tooth Cave:
  Warrior: Distracting Blow, Dolyak Signet
  Ranger: Melandru's Assault, Revive Animal
  Monk: Holy Strike, Succor
  Necromancer: Mark of Subversion
  Mesmer: Drain Enchantment
  Elementalist: Blurred Vision, Stoning

Firstwatch Sergio in Lion's Arch:
  NOTE This trainer also offers skills from the previous trainer Marna.
  Warrior: Bonetti's Defense, Flurry, Irresistible Blow, Protector's Strike, Seeking Blade, Swift Chop
  Ranger: Call of Protection, Debilitating Shot, Pin Down, Serpent's Quickness, Whirling Defense, Winter
  Monk: Balthazar's Spirit, Divine Boon, Divine Spirit, Pacifism, Remove Hex, Vigorous Spirit
  Necromancer: Defile Flesh, Necrotic Traversal, Rotting Flesh, Strip Enchantment, Suffering, Well of Blood
  Mesmer: Channeling, Fragility, Inspired Hex, Mantra of Frost, Power Spike, Shatter Enchantment
  Elementalist: Conjure Flame, Ice Prison, Ice Spear, Lightning Strike, Ward Against Foes, Whirlwind

Captain Greywind in North Kryta Province:
  Warrior: "I Will Avenge You!", Desperation Blow
  Ranger: Apply Poison, Healing Spring
  Monk: Holy Wrath, Signet of Devotion
  Necromancer: Plague Sending, Taste of Death
  Mesmer: Mantra of Concentration, Shame
  Elementalist: Armor of Mist, Meteor Shower, Ward Against Melee
  NOTE North Kryta Province is an explorable area.

Ephaz in Beetletun:
  Warrior: Belly Smash, Galrath Slash
  Ranger: none
  Monk: Essence Bond, Life Bond
  Necromancer: Malign Intervention, Rigor Mortis, Touch of Agony
  Mesmer: Arcane Echo, Cry of Frustration
  Elementalist: Armor of Frost, Lightning Touch

Sorim in Quarrel Falls:
  Warrior: Axe Twist, Counter Blow, Final Thrust, Griffon's Sweep, Staggering Blow
  Ranger: Bestial Pounce, Determined Shot, Otyugh's Cry, Throw Dirt
  Monk: Dwayna's Kiss, Heal Other, Holy Veil, Life Attunement, Mend Ailment
  Necromancer: Blood Ritual, Blood of the Master, Dark Aura, Enfeeble, Plague Touch
  Mesmer: Illusion of Weakness, Inspired Enchantment, Leech Signet, Wastrel's Worry
  Elementalist: Gale, Grasping Earth, Inferno, Lightning Orb, Water Attunement

Master Scout Kiera in Henge of Denravi:
  NOTE This trainer only offers skills from the previous trainers Captain Greywind, Ephaz and Sorim.

Avena in Maguuma Stade:
  Warrior: Disciplined Stance, Heavy Blow
  Ranger: Maiming Strike, Scavenger Strike
  Monk: Protective Bond, Watchful Spirit
  Necromancer: Deathly Chill, Unholy Feast
  Mesmer: Arcane Mimicry, Power Drain
  Elementalist: Chain Lightning, Crystal Wave, Maelstrom

Mazzim in Fisherman's Haven:
  Warrior: Deadly Riposte, Thrill of Victory
  Ranger: Brutal Strike, Fertile Season
  Monk: Aegis, Purge Signet
  Necromancer: Awaken the Blood, Spinal Shivers
  Mesmer: Signet of Humility, Sympathetic Visage
  Elementalist: Kinetic Armor, Shock

Tengsao in The Amnoon Oasis:
  NOTE This trainer also offers skills from the previous trainers Mazzim and Avena.
  Warrior: "I Will Survive!", Axe Rake, Crushing Blow, Pure Strike, Shield Stance
  Ranger: Antidote Signet, Barbed Trap, Predatory Season, Savage Shot, Storm Chaser
  Monk: Contemplation of Purity, Healing Seed, Protective Spirit, Rebirth, Smite Hex
  Necromancer: Barbed Signet, Dark Bond, Death Nova, Rend Enchantments, Well of Suffering
  Mesmer: Arcane Thievery, Ethereal Burden, Hex Breaker, Spirit of Failure, Spirit Shackles
  Elementalist: Air Attunement, Conjure Frost, Iron Mist, Meteor, Stone Daggers

Bartoch in Droknar's Forge:
  Warrior: "Fear Me!", "Shields Up!", "To the Limit!", Balanced Stance, Bull's Strike, Defensive Stance, Savage Slash, Shield Bash
  Ranger: Choking Gas, Concussion Shot, Dust Trap, Edge of Extinction, Flame Trap, Precision Shot, Tiger's Fury, Winnowing
  Monk: Balthazar's Aura, Blessed Aura, Blessed Signet, Healing Touch, Mend Condition, Scourge Healing, Vengeance, Zealot's Fire
  Necromancer: Animate Bone Fiend, Animate Bone Minions, Chilblains, Demonic Flesh, Malaise, Price of Failure, Signet of Agony, Well of the Profane
  Mesmer: Arcane Conundrum, Blackout, Elemental Resistance, Ether Lord, Guilt, Mantra of Earth, Mantra of Persistence, Mind Wrack
  Elementalist: Deep Freeze, Earthquake, Fire Attunement, Flame Burst, Incendiary Bonds, Obsidian Flame, Swirling Aura, Windborne Speed

Thengen in Port Sledge:
  Warrior: Berserker Stance, Deflect Arrows
  Ranger: Disrupting Lunge, Energizing Wind
  Monk: Divine Healing
  Necromancer: Infuse Condition, Order of Pain
  Mesmer: Ignorance, Mantra of Lightning
  Elementalist: Glyph of Elemental Power, Rust

Steig in Camp Rankor:
  Warrior: none
  Ranger: Nature's Renewal, Symbiotic Bond
  Monk: Convert Hexes
  Necromancer: Barbs, Consume Corpse
  Mesmer: Mantra of Inscriptions, Signet of Weariness
  Elementalist: Conjure Lightning, Glyph of Concentration, Glyph of Sacrifice

Gammel in Copperhammer Mines:
  Warrior: Riposte, Rush
  Ranger: Muddy Terrain, Primal Echoes
  Monk: Divine Intervention, Draw Conditions, Scourge Sacrifice
  Necromancer: Verata's Aura, Verata's Gaze, Verata's Sacrifice
  Mesmer: Clumsiness, Mantra of Signets
  Elementalist: Mark of Rodgort, Searing Heat

Harnil in Marhan's Grotto:
  Warrior: Crude Swing, Warrior's Cunning
  Ranger: Dryder's Defenses, Frozen Soil, Symbiosis
  Monk: Light of Dwayna
  Necromancer: Dark Fury, Desecrate Enchantments
  Mesmer: Mantra of Resolve, Soothing Images
  Elementalist: Aftershock, Rodgort's Invocation

Dakk in Ember Light Camp:
  NOTE Dakk offers all non-elite core and Prophecies skills for all of the core professions. He does not offer campaign specific skills from Factions, Nightfall or Eye of the North, nor skills for Factions or Nightfall specific professions.
```

### Factions skill trainers

Source: https://wiki.guildwars.com/wiki/List_of_Factions_skill_trainers

```text
  NOTE These skill trainers also offer all core and Factions skills which you have unlocked.

Zhao Di in Shing Jea Monastery:
  Warrior: Gash, Lacerating Chop, Leviathan's Sweep, Yeti Smash
  Ranger: Apply Poison, Brambles, Hunter's Shot, Predatory Bond
  Monk: Banish, Heaven's Delight, Kirin's Wrath, Protective Spirit
  Necromancer: Blood Bond, Blood of the Master, Lifebane Strike, Putrid Explosion
  Mesmer: Energy Burn, Images of Remorse, Leech Signet, Signet of Disruption
  Elementalist: Aftershock, Conjure Frost, Glyph of Elemental Power, Lava Arrows, Teinai's Wind
  Assassin: Dash, Iron Palm, Jagged Strike, Sharpen Daggers
  Ritualist: Bloodsong, Boon of Creation, Mighty Was Vorizun, Spirit Boon Strike, Spirit Light

Xu Fengxia in Ran Musu Gardens:
  Warrior: Furious Axe, Hammer Bash, Silverwing Slash, Thrill of Victory
  Ranger: Antidote Signet, Bestial Fury, Winnowing, Zojun's Shot
  Monk: Aegis, Healing Whisper, Purge Conditions, Strength of Honor
  Necromancer: Rising Bile, Rotting Flesh, Suffering, Well of Blood
  Mesmer: Arcane Conundrum, Cry of Frustration, Fragility, Power Drain
  Elementalist: Lightning Touch, Maelstrom, Sliver Armor, Teinai's Heat
  Assassin: Entangling Asp, Golden Lotus Strike, Nine Tail Strike, Signet of Shadows
  Ritualist: Armor of Unfeeling, Draw Spirit, Flesh of My Flesh, Recuperation, Soothing Memories
  NOTE This trainer also offers skills from the previous trainer, Zhao Di (Shing Jea Monastery).

Masaharu in Seitung Harbor:
  Warrior: Endure Pain, Hamstring, Irresistible Blow, Penetrating Chop
  Ranger: Barbed Trap, Call of Haste, Savage Shot, Sundering Attack
  Monk: Divine Boon, Dwayna's Sorrow, Guardian, Life Bond
  Necromancer: Bitter Chill, Chilblains, Dark Bond, Parasitic Bond
  Mesmer: Hex Breaker, Mind Wrack, Revealed Enchantment, Spirit Shackles
  Elementalist: Ash Blast, Conjure Flame, Glyph of Lesser Energy, Lightning Hammer
  Assassin: Crippling Dagger, Death Blossom, Leaping Mantis Sting, Recall, Shadow of Haste
  Ritualist: Blind Was Mingson, Doom, Mend Body and Soul, Rupture Soul, Splinter Weapon
  NOTE This trainer also offers skills from the previous trainers, Zhao Di (Shing Jea Monastery) and Xu Fengxia (Ran Musu Gardens).

Michiko in Kaineng Center:
  Warrior: "For Great Justice!", "None Shall Pass!", "On Your Knees!", "Retreat!", "Shields Up!", "Watch Yourself!", "You Will Die!", Auspicious Blow, Axe Rake, Balanced Stance, Berserker Stance, Bull's Strike, Counter Blow, Cyclone Axe, Defensive Stance, Dismember, Disrupting Chop, Distracting Blow, Drunken Blow, Executioner's Strike, Fierce Blow, Final Thrust, Frenzy, Heavy Blow, Jaizhenju Strike, Mighty Blow, Power Attack, Protector's Defense, Renewing Smash, Savage Slash, Seeking Blade, Sever Artery, Shield Bash, Signet of Strength, Sprint, Staggering Blow, Standing Slash, Sun and Moon Slash, Swift Chop, Tiger Stance, Warrior's Cunning, Wild Blow
  Ranger: Bestial Mauling, Called Shot, Charm Animal, Choking Gas, Comfort Animal, Concussion Shot, Conflagration, Debilitating Shot, Determined Shot, Disrupting Lunge, Distracting Shot, Dual Shot, Energizing Wind, Favorable Winds, Flame Trap, Focused Shot, Kindle Arrows, Lightning Reflexes, Maiming Strike, Marauder's Shot, Nature's Renewal, Needling Shot, Pin Down, Poisonous Bite, Pounce, Power Shot, Precision Shot, Primal Echoes, Quickening Zephyr, Read the Wind, Run as One, Savage Pounce, Scavenger Strike, Seeking Arrows, Snare, Splinter Shot, Storm Chaser, Throw Dirt, Tranquility, Troll Unguent, Viper's Nest, Whirling Defense, Zojun's Haste
  Monk: Balthazar's Aura, Bane Signet, Blessed Signet, Convert Hexes, Deny Hexes, Divine Intervention, Draw Conditions, Ethereal Light, Extinguish, Gift of Health, Heal Party, Healing Breeze, Healing Seed, Healing Touch, Holy Veil, Infuse Health, Jamei's Gaze, Judge's Insight, Karei's Healing Circle, Mend Ailment, Mending, Orison of Healing, Purge Signet, Rebirth, Release Enchantments, Remove Hex, Resurrect, Resurrection Chant, Retribution, Reversal of Fortune, Reverse Hex, Scourge Healing, Shield Guardian, Shielding Hands, Signet of Devotion, Signet of Rage, Signet of Rejuvenation, Smite Hex, Spear of Light, Spell Shield, Spirit Bond, Stonesoul Strike, Zealot's Fire
  Necromancer: Animate Bone Fiend, Animate Bone Minions, Animate Vampiric Horror, Barbed Signet, Barbs, Blood Drinker, Dark Aura, Dark Pact, Death Nova, Deathly Swarm, Defile Enchantments, Defile Flesh, Demonic Flesh, Enfeebling Blood, Enfeebling Touch, Faintheartedness, Fetid Ground, Gaze of Contempt, Jaundiced Gaze, Life Siphon, Mark of Pain, Oppressive Gaze, Order of Pain, Plague Touch, Reckless Haste, Rend Enchantments, Rigor Mortis, Shivers of Dread, Signet of Agony, Soul Feast, Strip Enchantment, Taste of Death, Taste of Pain, Unholy Feast, Vampiric Bite, Vampiric Gaze, Vampiric Swarm, Vile Miasma, Vile Touch, Wallow's Bite, Weaken Armor, Well of Weariness, Well of the Profane
  Mesmer: Accumulated Pain, Ancestor's Visage, Arcane Echo, Arcane Larceny, Arcane Mimicry, Auspicious Incantation, Backfire, Clumsiness, Complicate, Conjure Nightmare, Conjure Phantasm, Diversion, Drain Enchantment, Empathy, Energy Tap, Epidemic, Ether Feast, Ether Signet, Feedback, Hex Eater Signet, Ignorance, Illusion of Haste, Illusion of Pain, Imagined Burden, Kitah's Burden, Lyssa's Balance, Mantra of Earth, Mantra of Flame, Mantra of Frost, Mantra of Inscriptions, Mantra of Lightning, Mantra of Persistence, Mantra of Resolve, Overload, Power Return, Power Spike, Revealed Hex, Shatter Enchantment, Shatter Hex, Signet of Disenchantment, Signet of Humility, Soothing Images, Unnatural Signet
  Elementalist: Air Attunement, Arc Lightning, Armor of Earth, Aura of Restoration, Bed of Coals, Blinding Flash, Blurred Vision, Breath of Fire, Burning Speed, Churning Earth, Conjure Lightning, Deep Freeze, Dragon's Stomp, Earth Attunement, Enervating Charge, Fire Attunement, Fire Storm, Fireball, Flare, Gale, Glyph of Essence, Ice Spear, Ice Spikes, Icy Prism, Immolate, Inferno, Lightning Orb, Lightning Strike, Meteor, Obsidian Flame, Rust, Shock Arrow, Smoldering Embers, Stone Daggers, Stoning, Teinai's Crystals, Teinai's Prison, Vapor Blade, Ward Against Foes, Ward Against Melee, Ward of Stability, Water Attunement
  Assassin: Black Lotus Strike, Black Mantis Thrust, Blades of Steel, Blinding Powder, Caltrops, Critical Defenses, Critical Eye, Critical Strike, Dancing Daggers, Dark Escape, Dark Prison, Death's Charge, Desperate Strike, Disrupting Stab, Enduring Toxin, Exhausting Assault, Expose Defenses, Expunge Enchantments, Falling Spider, Fox Fangs, Golden Phoenix Strike, Heart of Shadow, Horns of the Ox, Impale, Jungle Strike, Mantis Touch, Mark of Death, Mark of Instability, Mirrored Stance, Repeating Strike, Return, Scorpion Wire, Shadow Refuge, Shadowy Burden, Shameful Fear, Shroud of Distress, Signet of Malice, Siphon Speed, Spirit Walk, Twisting Fangs, Unseen Fury, Unsuspecting Strike, Viper's Defense, Way of Perfection, Way of the Fox, Way of the Lotus, Wild Strike
  Ritualist: Ancestors' Rage, Anguished Was Lingwah, Binding Chains, Brutal Weapon, Channeled Strike, Cruel Was Daoshen, Destruction, Disenchantment, Displacement, Dissonance, Dulled Weapon, Earthbind, Essence Strike, Explosive Growth, Feast of Souls, Gaze from Beyond, Ghostly Haste, Generous Was Tsungrai, Lamentation, Life, Lively Was Naomei, Pain, Painful Bond, Protective Was Kaolai, Resilient Was Xiko, Resilient Weapon, Restoration, Shadowsong, Shelter, Signet of Creation, Soothing, Spirit Burn, Spirit Rift, Spirit Siphon, Spirit to Flesh, Spirit Transfer, Union, Vital Weapon, Wailing Weapon, Weapon of Shadow, Weapon of Warding, Wielder's Boon
  NOTE Also offers skills from the previous trainers, Zhao Di (Shing Jea Monastery), Xu Fengxia (Ran Musu Gardens) and Masaharu (Seitung Harbor). She offers all non-elite core and factions skills except Guided Weapon, Healing Signet, Nightmare Weapon, Vengeful Weapon, and Soul Ignition.

Ziinyingmao Kaga in Dragon's Throat:
  NOTE Offers the same skills as Michiko (Kaineng Center).

Akane in Senji's Corner:
  NOTE Offers the same skills as Michiko (Kaineng Center).

Tombo in Zin Ku Corridor:
  Ritualist: Guided Weapon
  NOTE Also offers skills from the previous trainers, Zhao Di (Shing Jea Monastery), Xu Fengxia (Ran Musu Gardens), Masaharu (Seitung Harbor) and Michiko (Kaineng Center).

Yokuni in Maatu Keep:
  Warrior: "For Great Justice!", "None Shall Pass!", "On Your Knees!", "Shields Up!", "Watch Yourself!", "You Will Die!", Auspicious Blow, Balanced Stance, Berserker Stance, Bull's Strike, Counter Blow, Cyclone Axe, Defensive Stance, Dismember, Disrupting Chop, Distracting Blow, Drunken Blow, Executioner's Strike, Fierce Blow, Final Thrust, Frenzy, Heavy Blow, Jaizhenju Strike, Mighty Blow, Power Attack, Renewing Smash, Savage Slash, Sever Artery, Shield Bash, Signet of Strength, Sprint, Staggering Blow, Standing Slash, Sun and Moon Slash, Swift Chop, Tiger Stance
  Ranger: Bestial Mauling, Called Shot, Charm Animal, Choking Gas, Comfort Animal, Concussion Shot, Debilitating Shot, Disrupting Lunge, Distracting Shot, Dual Shot, Flame Trap, Focused Shot, Kindle Arrows, Lightning Reflexes, Maiming Strike, Marauder's Shot, Nature's Renewal, Needling Shot, Pin Down, Poisonous Bite, Pounce, Power Shot, Primal Echoes, Quickening Zephyr, Read the Wind, Run as One, Seeking Arrows, Snare, Splinter Shot, Storm Chaser, Throw Dirt, Tranquility, Troll Unguent, Viper's Nest, Whirling Defense, Zojun's Haste
  Monk: Balthazar's Aura, Bane Signet, Blessed Signet, Convert Hexes, Deny Hexes, Draw Conditions, Ethereal Light, Extinguish, Healing Breeze, Healing Seed, Healing Touch, Infuse Health, Jamei's Gaze, Judge's Insight, Mend Ailment, Mending, Orison of Healing, Rebirth, Remove Hex, Resurrect, Resurrection Chant, Retribution, Reversal of Fortune, Reverse Hex, Scourge Healing, Shield Guardian, Shielding Hands, Signet of Devotion, Signet of Rage, Signet of Rejuvenation, Spear of Light, Spell Shield, Spirit Bond, Stonesoul Strike, Zealot's Fire
  Necromancer: Animate Bone Fiend, Animate Bone Minions, Animate Vampiric Horror, Barbed Signet, Barbs, Blood Drinker, Dark Aura, Dark Pact, Death Nova, Deathly Swarm, Defile Enchantments, Defile Flesh, Demonic Flesh, Enfeebling Blood, Enfeebling Touch, Faintheartedness, Fetid Ground, Jaundiced Gaze, Life Siphon, Order of Pain, Plague Touch, Reckless Haste, Rigor Mortis, Soul Feast, Strip Enchantment, Taste of Death, Taste of Pain, Unholy Feast, Vampiric Bite, Vampiric Gaze, Vampiric Swarm, Vile Miasma, Vile Touch, Wallow's Bite, Weaken Armor, Well of Weariness
  Mesmer: Accumulated Pain, Ancestor's Visage, Arcane Echo, Arcane Larceny, Arcane Mimicry, Backfire, Clumsiness, Complicate, Conjure Nightmare, Conjure Phantasm, Diversion, Drain Enchantment, Empathy, Energy Tap, Epidemic, Ether Feast, Ether Signet, Feedback, Hex Eater Signet, Illusion of Haste, Imagined Burden, Kitah's Burden, Lyssa's Balance, Mantra of Earth, Mantra of Flame, Mantra of Frost, Mantra of Lightning, Mantra of Persistence, Overload, Power Spike, Revealed Hex, Shatter Enchantment, Shatter Hex, Signet of Disenchantment, Signet of Humility, Unnatural Signet
  Elementalist: Air Attunement, Arc Lightning, Armor of Earth, Aura of Restoration, Bed of Coals, Blinding Flash, Blurred Vision, Burning Speed, Churning Earth, Conjure Lightning, Deep Freeze, Dragon's Stomp, Earth Attunement, Fire Attunement, Fire Storm, Fireball, Flare, Gale, Ice Spikes, Icy Prism, Immolate, Inferno, Lightning Orb, Meteor, Obsidian Flame, Shock Arrow, Smoldering Embers, Stone Daggers, Stoning, Teinai's Prison, Vapor Blade, Ward Against Foes, Ward Against Melee, Ward of Stability, Water Attunement
  Assassin: Black Lotus Strike, Black Mantis Thrust, Blades of Steel, Blinding Powder, Caltrops, Critical Defenses, Critical Eye, Critical Strike, Dancing Daggers, Dark Prison, Death's Charge, Disrupting Stab, Enduring Toxin, Exhausting Assault, Expose Defenses, Expunge Enchantments, Fox Fangs, Heart of Shadow, Impale, Jungle Strike, Mantis Touch, Mark of Death, Mark of Instability, Mirrored Stance, Repeating Strike, Return, Scorpion Wire, Shadow Refuge, Shadowy Burden, Shameful Fear, Shroud of Distress, Signet of Malice, Spirit Walk, Twisting Fangs, Unsuspecting Strike, Viper's Defense, Way of Perfection, Way of the Lotus, Wild Strike
  Ritualist: Ancestors' Rage, Anguished Was Lingwah, Binding Chains, Brutal Weapon, Channeled Strike, Cruel Was Daoshen, Destruction, Displacement, Dissonance, Earthbind, Essence Strike, Explosive Growth, Feast of Souls, Gaze from Beyond, Generous Was Tsungrai, Ghostly Haste, Guided Weapon, Lively Was Naomei, Nightmare Weapon, Pain, Painful Bond, Protective Was Kaolai, Resilient Was Xiko, Resilient Weapon, Shadowsong, Shelter, Soothing, Spirit Burn, Spirit Rift, Spirit Siphon, Spirit to Flesh, Spirit Transfer, Union, Vital Weapon, Wailing Weapon, Weapon of Warding, Wielder's Boon
  NOTE This skill trainer also offers skills from the previous skill trainer Masaharu (Seitung Harbor).

Eileen in Altrumm Ruins:
  NOTE Offers the same skills as Tombo (Zin Ku Corridor).

Kamilla in Zos Shivros Channel (outpost):
  Ritualist: Nightmare Weapon
  NOTE Also offers skills from the previous trainer Tombo (Zin Ku Corridor).

Zytka in House zu Heltzer:
  NOTE Offers the same skills as Yokuni (Maatu Keep).

Ossian in Cavalon:
  NOTE Offers the same skills as Yokuni (Maatu Keep).

Ruben in Saint Anjeka's Shrine:
  Warrior: "Retreat!", Axe Rake, Seeking Blade
  Ranger: Conflagration, Determined Shot, Favorable Winds, Scavenger Strike
  Monk: Gift of Health, Karei's Healing Circle, Release Enchantments, Smite Hex
  Necromancer: Oppressive Gaze, Rend Enchantments, Shivers of Dread, Well of the Profane
  Mesmer: Auspicious Incantation, Ignorance, Mantra of Resolve, Power Return
  Elementalist: Breath of Fire, Ice Spear, Lightning Strike, Teinai's Crystals
  Assassin: Desperate Strike, Falling Spider, Golden Phoenix Strike, Unseen Fury
  Ritualist: Life, Restoration, Signet of Creation, Vengeful Weapon
  NOTE This trainer also offers skills from the previous trainer, Yokuni (Maatu Keep).

Friedrich in Lutgardis Conservatory:
  NOTE Offers the same skills as Yokuni (Maatu Keep).

Meinrad in Brauer Academy:
  NOTE Offers the same skills as Yokuni (Maatu Keep).

Alexei in Breaker Hollow:
  NOTE Offers the same skills as Yokuni (Maatu Keep).

Erasmus in Bai Paasu Reach:
  NOTE Offers the same skills as Yokuni (Maatu Keep).

Leitha in Eredon Terrace:
  NOTE Offers the same skills as Yokuni (Maatu Keep).

Vernados in Vasburg Armory:
  Warrior: none
  Ranger: none
  Monk: none
  Necromancer: none
  Mesmer: none
  Elementalist: none

Englebert in Amatz Basin:
  NOTE Offers the same skills as Ruben.

Ulrich in Durheim Archives:
  NOTE Offers the same skills as Ruben.

Nicodemus in Leviathan Pits:
  Warrior: "Retreat!", Axe Rake, Seeking Blade
  Ranger: Conflagration, Determined Shot, Favorable Winds, Scavenger Strike
  Monk: Gift of Health, Karei's Healing Circle, Release Enchantments, Smite Hex
  Necromancer: Oppressive Gaze, Rend Enchantments, Shivers of Dread, Well of the Profane
  Mesmer: Auspicious Incantation, Ignorance, Mantra of Resolve, Power Return
  Elementalist: Breath of Fire, Ice Spear, Lightning Strike, Teinai's Crystals
  Assassin: Desperate Strike, Falling Spider, Golden Phoenix Strike, Unseen Fury
  Ritualist: Life, Restoration, Signet of Creation, Vengeful Weapon
  NOTE This trainer also offers skills from the previous trainer, Yokuni (Maatu Keep).

Pheobus in The Aurios Mines:
  NOTE Offers the same skills as Nicodemus.

Rayea in Seafarer's Rest:
  NOTE Offers the same skills as Nicodemus.

Zenaida in Harvest Temple:
  NOTE Zenaida offers all non-elite core and Factions skills for the core and Factions professions except Healing Signet and Leech Signet.
```

### Nightfall skill trainers

Source: https://wiki.guildwars.com/wiki/List_of_Nightfall_skill_trainers

```text
  NOTE These skill trainers also offer all core and Nightfall skills which you have unlocked.

Tohn in Kamadan, Jewel of Istan:
  Warrior: "For Great Justice!", "Watch Yourself!", Critical Chop, Cyclone Axe, Executioner's Strike, Gash, Hammer Bash, Healing Signet, Lion's Comfort, Mighty Blow, Power Attack, Sever Artery, Soldier's Strike, Sprint, Steelfang Slash, Warrior's Cunning
  Ranger: Charm Animal, Comfort Animal, Crossfire, Disrupting Accuracy, Dual Shot, Flame Trap, Hunter's Shot, Kindle Arrows, Maiming Strike, Pin Down, Power Shot, Screaming Shot, Storm Chaser, Storm's Embrace, Toxicity, Troll Unguent, Whirling Defense
  Monk: Bane Signet, Banish, Divine Boon, Healing Breeze, Healing Touch, Mend Ailment, Orison of Healing, Pensive Guardian, Protective Spirit, Remove Hex, Resurrect, Retribution, Reversal of Damage, Reversal of Fortune, Supportive Spirit, Watchful Healing, Words of Comfort
  Necromancer: Animate Bone Minions, Animate Shambling Horror, Blood of the Master, Death Nova, Deathly Swarm, Enfeebling Blood, Faintheartedness, Feast for the Dead, Life Siphon, Parasitic Bond, Plague Touch, Signet of Lost Souls, Strip Enchantment, Ulcerous Lungs, Vampiric Gaze, Vocal Minority, Well of Blood
  Mesmer: Backfire, Clumsiness, Conjure Phantasm, Drain Enchantment, Empathy, Energy Burn, Energy Tap, Ether Feast, Hypochondria, Imagined Burden, Leech Signet, Mistrust, Power Spike, Shatter Hex, Signet of Clumsiness, Wastrel's Demise, Web of Disruption
  Elementalist: Aftershock, Aura of Restoration, Ebon Hawk, Fire Storm, Flare, Glowing Gaze, Glyph of Elemental Power, Glyph of Restoration, Ice Spear, Ice Spikes, Lightning Bolt, Lightning Orb, Lightning Strike, Meteor, Steam, Stone Daggers, Ward Against Melee
  Assassin: Assassin's Remedy, Augury of Death, Black Spider Strike, Deadly Haste, Deadly Paradox, Death's Retreat, Disrupting Dagger, Feigned Neutrality, Golden Fox Strike, Lift Enchantment, Malicious Strike, Shadow Walk, Signet of Toxic Shock, Signet of Twilight, Swap
  Ritualist: Anguish, Death Pact Signet, Empowerment, Gaze of Fury, Ghostmirror Light, Recovery, Renewing Memories, Renewing Surge, Sight Beyond Sight, Signet of Binding, Spirit's Gift, Vocal Was Sogolon, Warmonger's Weapon, Wielder's Remedy, Wielder's Strike
  Paragon: "They're on Fire!", Anthem of Flame, Aria of Restoration, Aria of Zeal, Awe, Barbed Spear, Enduring Harmony, Hexbreaker Aria, Leader's Comfort, Mending Refrain, Merciless Spear, Mighty Throw, Remedy Signet, Signet of Aggression, Signet of Return, Signet of Synergy, Song of Concentration, Spear of Lightning, Unblockable Throw, Wild Throw, Zealous Anthem
  Dervish: Attacker's Insight, Aura of Thorns, Chilling Victory, Crippling Sweep, Enchanted Haste, Eremite's Attack, Grenth's Fingers, Guiding Hands, Harrier's Haste, Heart of Holy Flame, Imbue Health, Intimidating Aura, Mystic Vigor, Pious Assault, Rending Sweep, Rending Touch, Signet of Pious Light, Twin Moon Sweep, Vital Boon, Whirling Charge, Zealous Renewal

Kanessa in Beknur Harbor:
  NOTE Offers the same skills as Tohn.

Rohmen in Jokanur Diggings:
  NOTE Offers the same skills as Tohn.

Medando in Yohlon Haven:
  Warrior: Agonizing Chop, Balanced Stance, Barbarous Slice, Berserker Stance, Counter Blow, Disrupting Chop, Distracting Blow, Final Thrust, Overbearing Smash, Savage Slash, Soldier's Defense, Thrill of Victory
  Ranger: Apply Poison, Barbed Trap, Disrupting Lunge, Distracting Shot, Forked Arrow, Heket's Rampage, Lightning Reflexes, Precision Shot, Read the Wind, Roaring Winds, Throw Dirt, Trapper's Speed
  Monk: Balthazar's Aura, Blessed Signet, Dismiss Condition, Guardian, Holy Haste, Mending, Purge Conditions, Restful Breeze, Scourge Enchantment, Shielding Hands, Signet of Devotion, Strength of Honor
  Necromancer: Animate Bone Fiend, Barbed Signet, Dark Pact, Mark of Fury, Putrid Explosion, Putrid Flesh, Signet of Sorrow, Soul Feast, Suffering, Unholy Feast, Vile Touch, Well of Silence
  Mesmer: Arcane Echo, Arcane Mimicry, Epidemic, Fragility, Frustration, Mantra of Persistence, Power Drain, Price of Pride, Shatter Enchantment, Spirit Shackles, Spiritual Pain, Symbolic Celerity
  Elementalist: Air Attunement, Blinding Flash, Earth Attunement, Fire Attunement, Flame Djinn's Haste, Glowstone, Glyph of Lesser Energy, Inferno, Liquid Flame, Storm Djinn's Haste, Ward Against Foes, Water Attunement
  Paragon: "Fall Back!", "Find Their Weakness!", "Go for the Eyes!", "Make Haste!", Aggressive Refrain, Anthem of Envy, Blazing Spear, Disrupting Throw, Energizing Chorus, Finale of Restoration, Godspeed, Lyric of Purification, Slayer's Spear, Swift Javelin, Vicious Attack
  Dervish: Dust Cloak, Dwayna's Touch, Eremite's Zeal, Faithful Intervention, Heart of Fury, Meditation, Mystic Sandstorm, Mystic Sweep, Mystic Twister, Staggering Force, Test of Faith, Veil of Thorns, Watchful Intervention, Wearying Strike, Winds of Disenchantment
  NOTE Medando also has all skills offered by trainers in Istan (see Tohn).

Wedende in Dajkah Inlet:
  NOTE Offers the same skills as Medando.

Kenohir in Command Post:
  NOTE Offers the same skills as Medando.

Iasha in Wehhan Terraces:
  NOTE Offers the same skills as Medando.

Baram in The Kodash Bazaar:
  Warrior: Axe Rake, Bull's Strike, Burst of Aggression, Dismember, Frenzied Defense, Frenzy, Hamstring, Heavy Blow, Staggering Blow
  Ranger: Barbed Arrows, Call of Haste, Called Shot, Choking Gas, Energizing Wind, Favorable Winds, Natural Stride, Savage Shot, Scavenger Strike
  Monk: Divine Intervention, Heal Party, Healing Seed, Infuse Health, Judge's Insight, Judge's Intervention, Purge Signet, Rebirth, Signet of Mystic Wrath
  Necromancer: Barbs, Blood of the Aggressor, Dark Bond, Defile Flesh, Demonic Flesh, Envenom Enchantments, Mark of Pain, Taste of Death, Well of the Profane
  Mesmer: Arcane Conundrum, Discharge Enchantment, Diversion, Illusion of Haste, Mantra of Earth, Mantra of Flame, Mantra of Frost, Mantra of Lightning, Mirror of Disenchantment
  Elementalist: Armor of Earth, Deep Freeze, Enervating Charge, Fireball, Frigid Armor, Lightning Touch, Maelstrom, Stoneflesh Aura, Stoning
  Assassin: none
  Ritualist: none
  Paragon: "Brace Yourself!", "Lead the Way!", Angelic Protection, Bladeturn Refrain, Blazing Finale, Chorus of Restoration, Energizing Finale, Glowing Signet, Lyric of Zeal, Natural Temper, Song of Power, Wearying Spear
  Dervish: Balthazar's Rage, Banishing Strike, Harrier's Grasp, Irresistible Sweep, Lyssa's Haste, Mirage Cloak, Mystic Corruption, Mystic Healing, Natural Healing, Pious Concentration, Pious Restoration, Reap Impurities
  NOTE Baram also has all skills offered by trainers in Istan and Kourna (see Tohn and Medando).

Resh in Yahnur Market:
  NOTE Offers the same skills as Baram.

Yuli in Grand Court of Sebelkeh:
  NOTE Offers the same skills as Baram.

Dau in The Mouth of Torment:
  Warrior: Counterattack, Defensive Stance, Endure Pain, Flail, Irresistible Blow, Seeking Blade, Swift Chop
  Ranger: Concussion Shot, Debilitating Shot, Determined Shot, Nature's Renewal, Pestilence, Tripwire, Winnowing
  Monk: Aegis, Draw Conditions, Healing Ring, Holy Veil, Renew Life, Smite Hex, Zealot's Fire
  Necromancer: Dark Aura, Order of Pain, Poisoned Heart, Rigor Mortis, Rip Enchantment, Rotting Flesh, Weaken Armor
  Mesmer: Cry of Frustration, Drain Delusions, Mantra of Inscriptions, Mind Wrack, Signet of Humility, Soothing Images, Symbolic Posture
  Elementalist: Conjure Flame, Gale, Freezing Gust, Elemental Flame, Immolate, Obsidian Flame, Rust
  Assassin: none
  Ritualist: none
  Paragon: "Can't Touch This!", "Help!", "Make Your Time!", "Never Surrender!", Ballad of Restoration, Burning Refrain, Harrier's Toss, Leader's Zeal, Purifying Finale
  Dervish: Conviction, Extend Enchantments, Featherfoot Grace, Fleeting Stability, Lyssa's Assault, Mystic Regeneration, Rending Aura, Victorious Sweep, Vow of Piety
  NOTE Dau also has all skills offered by trainers in Istan, Kourna and Vabbi (see Tohn, Medando and Baram).

Zendeht in Gate of Torment:
  Warrior: "Shields Up!", Enraging Charge, Mokele Smash, Shield Bash, Signet of Stamina, Wild Blow
  Ranger: Antidote Signet, Arcing Shot, Keen Arrow, Primal Echoes, Quickening Zephyr
  Monk: Convert Hexes, Life Bond, Mending Touch, Scourge Healing, Shield of Absorption
  Necromancer: Chilblains, Meekness, Rend Enchantments, Signet of Agony, Well of Darkness
  Mesmer: Ether Phantom, Hex Breaker, Ignorance, Mantra of Resolve, Persistence of Memory
  Elementalist: Blurred Vision, Chilling Winds, Conjure Frost, Conjure Lightning, Soul Ignition (exclusive), Stone Striker
  Assassin: none
  Ritualist: none
  Paragon: "Never Give Up!", "Stand Your Ground!", "We Shall Return!"
  Dervish: Armor of Sanctity, Pious Haste, Sand Shards
  NOTE Zendeht also has all skills offered by trainers in Istan, Kourna, Vabbi and The Desolation (see Tohn, Medando, Baram and Dau). He offers all non-elite core and Nightfall skills.
```

### Eye of the North skill trainers

Source: https://wiki.guildwars.com/wiki/List_of_Eye_of_the_North_skill_trainers

```text
  NOTE All Eye of the North skill trainers offer the same skills. They also offer all core skills which you have unlocked.

Sida in Gunnar's Hold:
  Warrior: "I Meant to Do That!", Body Blow, Disarm, Distracting Strike, Grapple, Keen Chop, Knee Cutter, Pulverizing Smash, Soldier's Speed, Symbolic Strike
  Ranger: Body Shot, Companionship, Disrupting Shot, Expert Focus, Feral Aggression, Piercing Trap, Poison Tip Signet, Rapid Fire, Sloth Hunter's Shot, Volley
  Monk: Aura of Stability, Castigation Signet, Cure Hex, Healing Ribbon, Patient Spirit, Purifying Veil, Smite Condition, Smiter's Boon, Spotless Mind, Spotless Soul
  Necromancer: Angorodon's Gaze, Atrophy, Cacophony, Defile Defenses, Foul Feast, Hexer's Vigor, Masochism, Putrid Bile, Well of Ruin, Withering Aura
  Mesmer: Aneurysm, Calculated Risk, Confusing Images, Power Lock, Shrinking Armor, Signet of Distraction, Signet of Recall, Sum of All Fears, Wandering Eye, Waste Not, Want Not
  Elementalist: Earthen Shackles, Energy Blast, Glowing Ice, Glyph of Immolation, Glyph of Swiftness, Magnetic Surge, Shell Shock, Slippery Ground, Ward of Weakness, Winter's Embrace
  Assassin: Falling Lotus Strike, Golden Fang Strike, Lotus Strike, Sadist's Signet, Shadow Fang, Signet of Deadly Corruption, Smoke Powder Defense, Trampling Ox, Vampiric Assault, Way of the Master
  Ritualist: Agony, Energetic Was Lee Sa, Ghostly Weapon, Mending Grip, Pure Was Li Ming, Rejuvenation, Spiritleech Aura, Sundering Weapon, Weapon of Aggression, Weapon of Renewal
  Paragon: Anthem of Disruption, Anthem of Weariness, Burning Shield, Chest Thumper, Hasty Refrain, Holy Spear, Inspirational Speech, Maiming Spear, Spear of Redemption, Spear Swipe
  Dervish: Aura Slicer, Crippling Victory, Farmer's Scythe, Grenth's Aura, Pious Fury, Radiant Scythe, Shield of Force, Signet of Mystic Speed, Signet of Pious Restraint, Zealous Sweep

Ybbob in Rata Sum:
  Warrior: "I Meant to Do That!", Body Blow, Disarm, Distracting Strike, Grapple, Keen Chop, Knee Cutter, Pulverizing Smash, Soldier's Speed, Symbolic Strike
  Ranger: Body Shot, Companionship, Disrupting Shot, Expert Focus, Feral Aggression, Piercing Trap, Poison Tip Signet, Rapid Fire, Sloth Hunter's Shot, Volley
  Monk: Aura of Stability, Castigation Signet, Cure Hex, Healing Ribbon, Patient Spirit, Purifying Veil, Smite Condition, Smiter's Boon, Spotless Mind, Spotless Soul
  Necromancer: Angorodon's Gaze, Atrophy, Cacophony, Defile Defenses, Foul Feast, Hexer's Vigor, Masochism, Putrid Bile, Well of Ruin, Withering Aura
  Mesmer: Aneurysm, Calculated Risk, Confusing Images, Power Lock, Shrinking Armor, Signet of Distraction, Signet of Recall, Sum of All Fears, Wandering Eye, Waste Not, Want Not
  Elementalist: Earthen Shackles, Energy Blast, Glowing Ice, Glyph of Immolation, Glyph of Swiftness, Magnetic Surge, Shell Shock, Slippery Ground, Ward of Weakness, Winter's Embrace
  Assassin: Falling Lotus Strike, Golden Fang Strike, Lotus Strike, Sadist's Signet, Shadow Fang, Signet of Deadly Corruption, Smoke Powder Defense, Trampling Ox, Vampiric Assault, Way of the Master
  Ritualist: Agony, Energetic Was Lee Sa, Ghostly Weapon, Mending Grip, Pure Was Li Ming, Rejuvenation, Spiritleech Aura, Sundering Weapon, Weapon of Aggression, Weapon of Renewal
  Paragon: Anthem of Disruption, Anthem of Weariness, Burning Shield, Chest Thumper, Hasty Refrain, Holy Spear, Inspirational Speech, Maiming Spear, Spear of Redemption, Spear Swipe
  Dervish: Aura Slicer, Crippling Victory, Farmer's Scythe, Grenth's Aura, Pious Fury, Radiant Scythe, Shield of Force, Signet of Mystic Speed, Signet of Pious Restraint, Zealous Sweep

Micah Fergson in Eye of the North (outpost):
  Warrior: "I Meant to Do That!", Body Blow, Disarm, Distracting Strike, Grapple, Keen Chop, Knee Cutter, Pulverizing Smash, Soldier's Speed, Symbolic Strike
  Ranger: Body Shot, Companionship, Disrupting Shot, Expert Focus, Feral Aggression, Piercing Trap, Poison Tip Signet, Rapid Fire, Sloth Hunter's Shot, Volley
  Monk: Aura of Stability, Castigation Signet, Cure Hex, Healing Ribbon, Patient Spirit, Purifying Veil, Smite Condition, Smiter's Boon, Spotless Mind, Spotless Soul
  Necromancer: Angorodon's Gaze, Atrophy, Cacophony, Defile Defenses, Foul Feast, Hexer's Vigor, Masochism, Putrid Bile, Well of Ruin, Withering Aura
  Mesmer: Aneurysm, Calculated Risk, Confusing Images, Power Lock, Shrinking Armor, Signet of Distraction, Signet of Recall, Sum of All Fears, Wandering Eye, Waste Not, Want Not
  Elementalist: Earthen Shackles, Energy Blast, Glowing Ice, Glyph of Immolation, Glyph of Swiftness, Magnetic Surge, Shell Shock, Slippery Ground, Ward of Weakness, Winter's Embrace
  Assassin: Falling Lotus Strike, Golden Fang Strike, Lotus Strike, Sadist's Signet, Shadow Fang, Signet of Deadly Corruption, Smoke Powder Defense, Trampling Ox, Vampiric Assault, Way of the Master
  Ritualist: Agony, Energetic Was Lee Sa, Ghostly Weapon, Mending Grip, Pure Was Li Ming, Rejuvenation, Spiritleech Aura, Sundering Weapon, Weapon of Aggression, Weapon of Renewal
  Paragon: Anthem of Disruption, Anthem of Weariness, Burning Shield, Chest Thumper, Hasty Refrain, Holy Spear, Inspirational Speech, Maiming Spear, Spear of Redemption, Spear Swipe
  Dervish: Aura Slicer, Crippling Victory, Farmer's Scythe, Grenth's Aura, Pious Fury, Radiant Scythe, Shield of Force, Signet of Mystic Speed, Signet of Pious Restraint, Zealous Sweep
```

### Nightfall hero skill trainers

Source: https://wiki.guildwars.com/wiki/List_of_Nightfall_hero_skill_trainers

```text
Godaj in Lair of the Forgotten:
  Warrior: Counterattack, Defensive Stance, Frenzy, Hamstring, Staggering Blow
  Ranger: Called Shot, Determined Shot, Pestilence, Tripwire, Winnowing
  Monk: Aegis, Infuse Health, Judge's Insight, Renew Life, Signet of Mystic Wrath
  Necromancer: Dark Bond, Mark of Pain, Poisoned Heart, Rigor Mortis, Weaken Armor
  Mesmer: Drain Delusions, Illusion of Haste, Mantra of Flame, Mind Wrack, Signet of Humility
  Elementalist: Conjure Flame, Deep Freeze, Elemental Flame, Gale, Obsidian Flame
  Assassin: Signet of Toxic Shock, Swap
  Ritualist: Renewing Surge, Wielder's Remedy
  Paragon: "Can't Touch This!", "We Shall Return!", Ballad of Restoration, Harrier's Toss, Purifying Finale
  Dervish: Balthazar's Rage, Mirage Cloak, Mystic Corruption, Pious Concentration, Winds of Disenchantment

Hoju in Gate of Torment:
  Warrior: Endure Pain, Enraging Charge, Flail, Seeking Blade, Swift Chop
  Ranger: Antidote Signet, Arcing Shot, Debilitating Shot, Keen Arrow, Nature's Renewal
  Monk: Healing Ring, Mending Touch, Purge Signet, Smite Hex, Zealot's Fire
  Necromancer: Demonic Flesh, Meekness, Rotting Flesh, Well of Darkness, Well of the Profane
  Mesmer: Cry of Frustration, Ether Phantom, Mantra of Resolve, Persistence of Memory, Soothing Images
  Elementalist: Blurred Vision, Chilling Winds, Immolate, Rust, Stone Striker
  Assassin: Deadly Paradox
  Ritualist: Recovery
  Paragon: "Can't Touch This!", "Help Me!", "Never Give Up!", "Never Surrender!", "Stand Your Ground!"
  Dervish: Banishing Strike, Lyssa's Haste, Mystic Healing, Pious Restoration, Reap Impurities

Libeh in Command Post:
  Warrior: Agonizing Chop, Counter Blow, Overbearing Smash, Savage Slash, Thrill of Victory, Whirlwind Attack
  Ranger: Barbed Trap, Heket's Rampage, Never Rampage Alone, Precision Shot, Read the Wind, Trapper's Speed
  Monk: Balthazar's Aura, Heal Party, Healing Seed, Seed of Life, Shielding Hands, Strength of Honor
  Necromancer: Animate Bone Fiend, Dark Pact, Mark of Fury, Necrosis, Putrid Flesh, Suffering
  Mesmer: Cry of Pain, Ignorance, Power Drain, Shatter Enchantment, Spiritual Pain, Symbolic Celerity
  Elementalist: Air Attunement, Earth Attunement, Fire Attunement, Intensity, Storm Djinn's Haste, Water Attunement
  Assassin: Augury of Death, Black Spider Strike, Critical Agility, Death's Retreat
  Ritualist: Anguish, Sight Beyond Sight, Vampirism, Vocal Was Sogolon
  Paragon: "There's Nothing to Fear!", Aggressive Refrain, Aria of Restoration, Energizing Chorus, Merciless Spear, Remedy Signet
  Dervish: Attacker's Insight, Dust Cloak, Eternal Aura, Intimidating Aura, Meditation, Rending Touch

Pikin in Kamadan, Jewel of Istan:
  Warrior: Counterattack, Critical Chop, Disrupting Chop, Gash, Hammer Bash, Whirlwind Attack
  Ranger: Dual Shot, Maiming Strike, Never Rampage Alone, Screaming Shot, Throw Dirt, Toxicity
  Monk: Blessed Signet, Mending, Retribution, Reversal of Damage, Seed of Life, Watchful Healing
  Necromancer: Animate Bone Fiend, Barbed Signet, Feast for the Dead, Necrosis, Signet of Lost Souls, Ulcerous Lungs
  Mesmer: Cry of Pain, Empathy, Energy Burn, Shatter Enchantment, Signet of Clumsiness, Wastrel's Demise
  Elementalist: Aftershock, Blinding Flash, Glowing Gaze, Intensity, Lightning Bolt, Meteor
  Assassin: Critical Agility, Deadly Haste, Feigned Neutrality, Signet of Twilight
  Ritualist: Empowerment, Vampirism, Warmonger's Weapon, Wielder's Strike
  Paragon: "There's Nothing to Fear!", "They're on Fire!", Awe, Mighty Throw, Song of Concentration, Zealous Anthem
  Dervish: Aura of Thorns, Enchanted Haste, Eremite's Attack, Eternal Aura, Guiding Hands, Rending Sweep

Shiloh in Sunspear Great Hall:
  Warrior: Berserker Stance, Executioner's Strike, Soldier's Strike, Steelfang Slash, Warrior's Cunning, Whirlwind Attack
  Ranger: Disrupting Accuracy, Disrupting Lunge, Hunter's Shot, Never Rampage Alone, Storm's Embrace, Whirling Defense
  Monk: Divine Boon, Guardian, Pensive Guardian, Seed of Life, Signet of Devotion, Supportive Spirit
  Necromancer: Animate Shambling Horror, Death Nova, Necrosis, Parasitic Bond, Unholy Feast, Vocal Minority
  Mesmer: Cry of Pain, Fragility, Hypochondria, Leech Signet, Power Spike, Web of Disruption
  Elementalist: Ebon Hawk, Glyph of Restoration, Ice Spikes, Intensity, Lightning Orb, Steam
  Assassin: Critical Agility, Lift Enchantment, Malicious Strike
  Ritualist: Empowerment, Spirit's Gift, Vampirism
  Paragon: "There's Nothing to Fear!", Aria of Zeal, Enduring Harmony, Hexbreaker Aria, Signet of Return, Unblockable Throw
  Dervish: Eternal Aura, Harrier's Haste, Mystic Vigor, Signet of Pious Light, Twin Moon Sweep, Zealous Renewal

Warden of Whispers (Chantry of Secrets) in Chantry of Secrets:
  Warrior: Axe Rake, Burst of Aggression, Dismember, Frenzied Defense, Heavy Blow
  Ranger: Barbed Arrows, Call of Haste, Favorable Winds, Forked Arrow, Savage Shot
  Monk: Dismiss Condition, Draw Conditions, Judge's Intervention, Rebirth
  Necromancer: Barbs, Order of Pain, Rip Enchantment, Taste of Death, Vile Touch
  Mesmer: Arcane Conundrum, Arcane Mimicry, Epidemic, Frustration, Hex Breaker
  Elementalist: Armor of Earth, Frigid Armor, Lightning Touch, Maelstrom, Stoneflesh Aura
  Assassin: Disrupting Dagger, Golden Fox Strike
  Ritualist: Ghostmirror Light, Renewing Memories
  Paragon: "Fall Back!", Anthem of Envy, Finale of Restoration, Godspeed, Vicious Attack
  Dervish: Dwayna's Touch, Heart of Fury, Mystic Twister, Test of Faith, Wearying Strike

Warden of Whispers (The Kodash Bazaar) in The Kodash Bazaar:
  Warrior: Balanced Stance, Barbarous Slice, Bull's Strike, Distracting Blow, Shield Bash
  Ranger: Choking Gas, Concussion Shot, Energizing Wind, Roaring Winds, Scavenger Strike
  Monk: Divine Intervention, Holy Haste, Purge Conditions, Restful Breeze, Scourge Enchantment
  Necromancer: Blood of the Aggressor, Putrid Explosion, Signet of Sorrow, Soul Feast, Well of Silence
  Mesmer: Arcane Echo, Diversion, Mirror of Disenchantment, Price of Pride, Spirit Shackles
  Elementalist: Enervating Charge, Fireball, Flame Djinn's Haste, Glowstone, Stoning
  Assassin: Assassin's Remedy, Shadow Walk
  Ritualist: Death Pact Signet, Gaze of Fury
  Paragon: "Brace Yourself!", Angelic Protection, Blazing Finale, Glowing Signet, Wearying Spear
  Dervish: Eremite's Zeal, Mystic Sandstorm, Mystic Sweep, Staggering Force, Veil of Thorns

  NOTE (page Notes) The bolded skills are Sunspear skills, and are obtainable by Nightfall characters after choosing a secondary profession, or by non-Nightfall characters after attaining the first Sunspear rank. [Bold is not kept in this copy; the Sunspear skills are the ten listed in section 1.10.]
```

### Eye of the North hero skill trainers

Source: https://wiki.guildwars.com/wiki/List_of_Eye_of_the_North_hero_skill_trainers

```text
Tyr the Skaald in Gunnar's Hold:
  Warrior: "For Great Justice!", Bull's Strike, Disrupting Chop, Distracting Blow, Final Thrust, Irresistible Blow
  Ranger: Apply Poison, Disrupting Lunge, Distracting Shot, Flame Trap, Hunter's Shot, Whirling Defense
  Monk: Aegis, Convert Hexes, Heal Party, Infuse Health, Judge's Insight, Scourge Healing
  Necromancer: Animate Bone Fiend, Demonic Flesh, Faintheartedness, Order of Pain, Parasitic Bond, Rotting Flesh
  Mesmer: Clumsiness, Empathy, Energy Tap, Mantra of Resolve, Shatter Hex
  Elementalist: Deep Freeze, Enervating Charge, Fireball, Glyph of Lesser Energy, Obsidian Flame, Ward Against Melee
  Assassin: Golden Fang Strike, Sadist's Signet, Smoke Powder Defense, Trampling Ox, Way of the Master
  Ritualist: Agony, Energetic Was Lee Sa, Ghostly Weapon, Rejuvenation, Weapon of Renewal
  Paragon: Anthem of Disruption, Hasty Refrain, Holy Spear, Inspirational Speech, Spear of Redemption
  Dervish: Farmer's Scythe, Pious Fury, Radiant Scythe, Shield of Force, Signet of Mystic Speed

Gedrel of Ascalon in Eye of the North (outpost):
  Warrior: "For Great Justice!", Bull's Strike, Disrupting Chop, Distracting Blow, Final Thrust, Irresistible Blow
  Ranger: Apply Poison, Disrupting Lunge, Distracting Shot, Flame Trap, Hunter's Shot, Whirling Defense
  Monk: Aegis, Convert Hexes, Heal Party, Infuse Health, Judge's Insight, Scourge Healing
  Necromancer: Animate Bone Fiend, Demonic Flesh, Faintheartedness, Order of Pain, Parasitic Bond, Rotting Flesh
  Mesmer: Clumsiness, Empathy, Energy Tap, Mantra of Resolve, Shatter Hex
  Elementalist: Deep Freeze, Enervating Charge, Fireball, Glyph of Lesser Energy, Obsidian Flame, Ward Against Melee
  Assassin: Golden Fang Strike, Sadist's Signet, Smoke Powder Defense, Trampling Ox, Way of the Master
  Ritualist: Agony, Energetic Was Lee Sa, Ghostly Weapon, Rejuvenation, Weapon of Renewal
  Paragon: Anthem of Disruption, Hasty Refrain, Holy Spear, Inspirational Speech, Spear of Redemption
  Dervish: Farmer's Scythe, Pious Fury, Radiant Scythe, Shield of Force, Signet of Mystic Speed

Kodan in Gunnars Hold:
  Warrior: "For Great Justice!", Bull's Strike, Disrupting Chop, Distracting Blow, Final Thrust, Irresistible Blow
  Ranger: Apply Poison, Disrupting Lunge, Distracting Shot, Flame Trap, Hunter's Shot, Whirling Defense
  Monk: Aegis, Convert Hexes, Heal Party, Infuse Health, Judge's Insight, Scourge Healing
  Necromancer: Animate Bone Fiend, Demonic Flesh, Faintheartedness, Order of Pain, Parasitic Bond, Rotting Flesh
  Mesmer: Clumsiness, Empathy, Energy Tap, Mantra of Resolve, Shatter Hex
  Elementalist: Deep Freeze, Enervating Charge, Fireball, Glyph of Lesser Energy, Obsidian Flame, Ward Against Melee
  Assassin: Golden Fang Strike, Sadist's Signet, Smoke Powder Defense, Trampling Ox, Way of the Master
  Ritualist: Agony, Energetic Was Lee Sa, Ghostly Weapon, Rejuvenation, Weapon of Renewal
  Paragon: Anthem of Disruption, Hasty Refrain, Holy Spear, Inspirational Speech, Spear of Redemption
  Dervish: Farmer's Scythe, Pious Fury, Radiant Scythe, Shield of Force, Signet of Mystic Speed

Lexx in Rata Sum:
  Warrior: "For Great Justice!", Bull's Strike, Disrupting Chop, Distracting Blow, Final Thrust, Irresistible Blow
  Ranger: Apply Poison, Disrupting Lunge, Distracting Shot, Flame Trap, Hunter's Shot, Whirling Defense
  Monk: Aegis, Convert Hexes, Heal Party, Infuse Health, Judge's Insight, Scourge Healing
  Necromancer: Animate Bone Fiend, Demonic Flesh, Faintheartedness, Order of Pain, Parasitic Bond, Rotting Flesh
  Mesmer: Clumsiness, Empathy, Energy Tap, Mantra of Resolve, Shatter Hex
  Elementalist: Deep Freeze, Enervating Charge, Fireball, Glyph of Lesser Energy, Obsidian Flame, Ward Against Melee
  Assassin: Golden Fang Strike, Sadist's Signet, Smoke Powder Defense, Trampling Ox, Way of the Master
  Ritualist: Agony, Energetic Was Lee Sa, Ghostly Weapon, Rejuvenation, Weapon of Renewal
  Paragon: Anthem of Disruption, Hasty Refrain, Holy Spear, Inspirational Speech, Spear of Redemption
  Dervish: Farmer's Scythe, Pious Fury, Radiant Scythe, Shield of Force, Signet of Mystic Speed

  NOTE (page Notes) All of these hero skill trainers offer the same skills.
```

## Appendix B. Every skill quest and the skills it gives

Source: https://wiki.guildwars.com/wiki/List_of_skill_acquisition_quests (bracketed [Profession] = the coloured table column the entries sit in; "1" after a quest name = the page footnote "This quest is only available to Tyrian characters").

```text
#### Core

[Any]
  - Profession changer
    - Secondary profession change from the Profession Changer (NPC)

#### Prophecies

[Warrior]
  ; Ascalon (pre-Searing)
  - Warrior Test (primary profession only)
    - Frenzy
    - Healing Signet
  - Grawl Invasion
    - Gash
    - Healing Signet
    - Sever Artery
  - Warrior's Challenge
    - Frenzy
    - Hammer Bash
  - The Vineyard Problem
    - Cyclone Axe
    - Executioner's Strike
  ; Ascalon (post-Searing)
  - Gargoyle Trouble
    - Wild Blow
    - Sever Artery
    - Gash
    - Healing Signet
  - Military Matters
    - Power Attack
    - Sprint
  - Into the Breach
    - Penetrating Blow
    - Endure Pain
  - Army Life
    - Mighty Blow
    - Dismember
  ; Northern Shiverpeaks
  - Securing the Vale
    - Swift Chop
    - Irresistible Blow
    - Seeking Blade

[Ranger]
  ; Ascalon (pre-Searing)
  - Ranger Test (primary profession only)
    - Power Shot
    - Troll Unguent
  - The Ranger's Companion
    - Charm Animal
    - Comfort Animal
    - Troll Unguent
  - A Test of Marksmanship
    - Point Blank Shot
    - Read the Wind
  - Unnatural Growths
    - Dual Shot
    - Ignite Arrows
  ; Ascalon (post-Searing)
  - Endangered Species
    - Hunter's Shot
    - Comfort Animal
    - Troll Unguent
    - Charm Animal
  - The Charr Patrol
    - Feral Lunge
    - Favorable Winds
  - The Charr Staging Area
    - Dodge
    - Quickening Zephyr
  - Charr Reinforcements
    - Distracting Shot
    - Call of Haste
  ; Northern Shiverpeaks
  - Stone Summit Beastmasters
    - Whirling Defense
    - Winter
    - Call of Protection

[Monk]
  ; Ascalon (pre-Searing)
  - Monk Test (primary profession only)
    - Banish
    - Healing Breeze
  - Protection Prayers
    - Reversal of Fortune
    - Shielding Hands
  - A Monk's Mission
    - Bane Signet
    - Orison of Healing
  - The Blessings of Balthazar
    - Retribution
    - Symbol of Wrath
  ; Ascalon (post-Searing)
  - Protecting Ascalon
    - Heal Area
    - Vital Blessing
  - Sowing Seeds
    - Heal Party
    - Bane Signet
    - Orison of Healing
  - In Memory of Paulus
    - Resurrect
    - Live Vicariously
  - Replacement Healers
    - Infuse Health
    - Strength of Honor
  ; Northern Shiverpeaks
  - The Wayward Monk
    - Vigorous Spirit
    - Pacifism
    - Divine Boon

[Necromancer]
  ; Ascalon (pre-Searing)
  - Necromancer Test (primary profession only)
    - Deathly Swarm
    - Vampiric Gaze
  - The Power of Blood
    - Blood Renewal
    - Vampiric Touch
  - The Necromancer's Novice
    - Animate Bone Horror
    - Deathly Swarm
    - Life Siphon
  - The Accursed Path
    - Faintheartedness
    - Soul Barbs
  ; Ascalon (post-Searing)
  - The Stolen Artifact
    - Insidious Parasite
    - Life Siphon
    - Deathly Swarm
    - Animate Bone Horror
  - Death in the Ruins
    - Dark Pact
    - Mark of Pain
  - Oberan's Rage
    - Parasitic Bond
    - Putrid Explosion
  - Fallen Soldiers
    - Soul Feast
  - Casualty Report
    - Shadow Strike
  ; Northern Shiverpeaks
  - Renegade Necromancer
    - Necrotic Traversal
    - Defile Flesh
    - Well of Blood

[Mesmer]
  ; Ascalon (pre-Searing)
  - Mesmer Test (primary profession only)
    - Empathy
    - Ether Feast
  - A Mesmer's Burden
    - Conjure Phantasm
    - Ether Feast
    - Imagined Burden
  - Domination Magic
    - Backfire
    - Shatter Delusions
  ; Ascalon (post-Searing)
  - Mesmerizing the Enemy
    - Power Leak
    - Conjure Phantasm
    - Ether Feast
    - Imagined Burden
  - Trying Times
    - Chaos Storm
    - Mantra of Flame
  - A Cure for Ralena
    - Illusion of Haste
    - Energy Burn
  - Unnatural Creatures
    - Diversion
  - Experimental Elixir
    - Shatter Hex
  ; Northern Shiverpeaks
  - The Stone Summit Champion
    - Fragility
    - Power Spike
    - Channeling

[Elementalist]
  ; Ascalon (pre-Searing)
  - Elementalist Test (primary profession only)
    - Aura of Restoration
    - Flare
  - The Elementalist Experiment
    - Fire Storm
    - Glyph of Lesser Energy
    - Aura of Restoration
  - The Supremacy of Air
    - Blinding Flash
    - Lightning Javelin
  ; Ascalon (post-Searing)
  - Elemental Knowledge
    - Armor of Earth
    - Frozen Burst
  - Scorched Earth
    - Ward Against Elements
  - Shalev's Task
    - Eruption
    - Shard Storm
  - The Geomancer's Test
    - Magnetic Aura
    - Earth Attunement
  ; Northern Shiverpeaks
  - A Heart of Ice
    - Whirlwind
    - Ward Against Foes
    - Ice Prison

[Any]
  ; Pre-Searing
  - Adventure with an Ally1
    - Resurrection Signet
  ; Post-Searing
  - Helping the People of Ascalon1
  : "For Great Justice!"
  : Penetrating Attack
  : Mending
  : Vile Touch
  : Energy Tap
  : Lava Font
  - Supplies for the Duke1
  : "Watch Yourself!"
  : Called Shot
  : Purge Conditions
  : Weaken Armor
  : Distortion
  : Ice Spikes
  - Caravan in Trouble1
  : Hamstring
  : Lightning Reflexes
  : Smite
  : Shadow of Fear
  : Phantom Pain
  : Fireball

[Any]
  - Helping the Dwarves1
  : Protector's Strike
  : Debilitating Shot
  : Remove Hex
  : Suffering
  : Mantra of Frost
  : Gale
  - Hungry Devourer1
  : Flurry
  : Pin Down
  : Divine Spirit
  : Rotting Flesh
  : Shatter Enchantment
  : Lightning Strike
  - The Deserters1
  : Bonetti's Defense
  : Serpent's Quickness
  : Balthazar's Spirit
  : Strip Enchantment
  : Inspired Hex
  : Ice Spear

[Any]
  - Malaquire's Test 1
    - Signet of Capture x2
  - Graven Images
  : Axe Twist
  : Determined Shot
  : Dwayna's Kiss
  : Dark Aura
  : Mantra of Lightning
  : Inferno
  - The Ascalon Settlement1
  : Final Thrust
  : Throw Dirt
  : Heal Other
  : Enfeeble
  : Wastrel's Worry
  : Lightning Orb
  - The Last Hog1
  : Staggering Blow
  : Otyugh's Cry
  : Life Attunement
  : Blood Ritual
  : Leech Signet
  : Gale
  - The Hot Springs Murders
  : Counter Blow
  : Bestial Pounce
  : Mend Ailment
  : Blood of the Master
  : Illusion of Weakness
  : Grasping Earth
  - The Undead Hordes
  : Griffon's Sweep
  : Symbiosis
  : Holy Veil
  : Plague Touch
  : Inspired Enchantment
  : Water Attunement

[Any]
  - Mysterious Message
  : Pure Strike
  : Storm Chaser
  : Healing Seed
  : Well of Suffering
  : Ethereal Burden
  : Stone Daggers
  - Eye For Profit
  : Axe Rake
  : Antidote Signet
  : Smite Hex
  : Dark Bond
  : Hex Breaker
  : Air Attunement
  - The Price of Steel
  : Crushing Blow
  : Barbed Trap
  : Contemplation of Purity
  : Rend Enchantments
  : Arcane Thievery
  : Conjure Frost
  - Dropping Eaves
  : Shield Stance
  : Predatory Season
  : Rebirth
  : Death Nova
  : Spirit of Failure
  : Iron Mist
  - Blood And Smoke
  : "I Will Survive!"
  : Savage Shot
  : Protective Spirit
  : Barbed Signet
  : Spirit Shackles
  : Meteor

[Any]
  - The False Gods
  : "To the Limit!"
  : Choking Gas
  : Blessed Signet
  : Demonic Flesh
  : Mind Wrack
  : Deep Freeze
  - The Royal Papers
  : Savage Slash
  : Concussion Shot
  : Scourge Healing
  : Animate Bone Minions
  : Mantra of Earth
  : Fire Attunement
  - The Lost Princess
  : Balanced Stance
  : Edge of Extinction
  : Balthazar's Aura
  : Price of Failure
  : Blackout
  : Earthquake

[Any]
  - Into the Unknown
  : "Fear Me!"
  : Winnowing
  : Zealot's Fire
  : Chilblains
  : Arcane Conundrum
  : Swirling Aura
  - Ghostly Vengeance
  : Shield Bash
  : Dust Trap
  : Blessed Aura
  : Malaise
  : Mantra of Persistence
  : Obsidian Flame
  - The Forgotten Ones
  : Defensive Stance
  : Precision Shot
  : Vengeance
  : Animate Bone Fiend
  : Elemental Resistance
  : Incendiary Bonds
  - A Belated Betrothal
  : Bull's Strike
  : Tiger's Fury
  : Mend Condition
  : Signet of Agony
  : Ether Lord
  : Windborne Speed
  - The Misplaced Sword1
  : "Shields Up!"
  : Flame Trap
  : Healing Touch
  : Well of the Profane
  : Guilt
  : Flame Burst
  - The Warrior's Path
    - See profession changer for skills
  - The Ranger's Path
    - See profession changer for skills
  - The Monk's Path
    - See profession changer for skills
  - The Necromancer's Path
    - See profession changer for skills
  - The Mesmer's Path
    - See profession changer for skills
  - The Elementalist's Path
    - See profession changer for skills
  - 1 This quest is only available to Tyrian characters. The other skill quests in Prophecies that are not profession-specific are available to all characters.

#### Factions

[Warrior]
  Shing Jea Island
  - Locate Talon Silverwing
    - Healing Signet
    - Sever Artery
    - Power Attack
  - Talon's Duel
    - Cyclone Axe
    - "Watch Yourself!"
  - The Crop Thieves
    - Frenzy
    - Mighty Blow

[Ranger]
  Shing Jea Island
  - Locate Sujun
    - Power Shot
    - Troll Unguent
    - Charm Animal
  - Free the Fur
    - Comfort Animal
    - Whirling Defense
  - The Yeti Hunt
    - Read the Wind
    - Flame Trap

[Monk]
  Shing Jea Island
  - Locate Sister Tai
    - Healing Breeze
    - Bane Signet
    - Orison of Healing
  - Stale Mate
    - Healing Touch
    - Reversal of Fortune
  - Seeking a Cure
    - Retribution
    - Resurrect

[Necromancer]
  Shing Jea Island
  - Locate Reng Ku
    - Life Siphon
    - Vampiric Gaze
    - Deathly Swarm
  - Little Creatures
    - Animate Bone Fiend
    - Faintheartedness
  - Reaping the Naga
    - Barbed Signet
    - Soul Feast

[Mesmer]
  Shing Jea Island
  - Locate Mei Ling
    - Conjure Phantasm
    - Empathy
    - Ether Feast
  - Cleansing the Shrine
    - Backfire
    - Shatter Hex
  - Lo Sha's Gift
    - Shatter Enchantment
    - Energy Tap

[Elementalist]
  Shing Jea Island
  - Locate Ronsu
    - Aura of Restoration
    - Lightning Orb
    - Flare
  - Spark of Interest
    - Armor of Earth
    - Ice Spikes
  - Sparring Elements
    - Fire Storm
    - Stone Daggers

[Assassin]
  Shing Jea Island
  - Locate Jinzo
    - Unsuspecting Strike
    - Dancing Daggers
    - Shadow Refuge
  - Opening Strike
    - Fox Fangs
    - Death's Charge
  - Dual Strike
    - Shroud of Distress
    - Twisting Fangs

[Ritualist]
  Shing Jea Island
  - Locate Professor Gai
    - Painful Bond
    - Vengeful Weapon
    - Pain
  - Minions Gone Wild
    - Brutal Weapon
    - Union
  - Shackled Spirits
    - Generous Was Tsungrai
    - Spirit Rift

[Any]
  - Mantid Hatchlings (Skipping this quest still gives the skills and quest reward.)
  ; Any
  - Resurrection Signet
  ; Warrior
  - Healing Signet
  - Power Attack
  ; Ranger
  - Power Shot
  - Troll Unguent
  ; Monk
  - Bane Signet
  - Orison of Healing
  ; Necromancer
  - Deathly Swarm
  - Vampiric Gaze
  ; Mesmer
  - Empathy
  - Ether Feast
  ; Elementalist
  - Aura of Restoration
  - Flare
  ; Assassin
  - Shadow Refuge
  - Unsuspecting Strike
  ; Ritualist
  - Pain
  - Weapon of Warding
  - Advanced Defense Techniques
  : Defensive Stance
  : Throw Dirt
  : Shielding Hands
  : Enfeebling Blood
  : Clumsiness
  : Ward Against Melee
  : Blinding Powder
  : Shadowsong
  - Condition Removal
  : Mend Ailment
  : Plague Touch
  : Resilient Weapon
  - Defense Against Hexes
  : Remove Hex
  : Shatter Hex

[Any]
  - Disenchantment Course
  : Strip Enchantment
  : Shatter Enchantment
  : Expunge Enchantments
  - Disruption
  : Distracting Blow
  : Distracting Shot
  : Power Spike
  : Gale
  : Dissonance
  - Skill Chaining
  ; Warrior
  - Balanced Stance
  - Drunken Blow
  ; Ranger
  - Dual Shot
  - Kindle Arrows
  ; Monk
  - Draw Conditions
  - Zealot's Fire
  ; Necromancer
  - Animate Bone Minions
  - Death Nova
  ; Mesmer
  - Imagined Burden
  - Mantra of Persistence
  ; Elementalist
  - Glyph of Lesser Energy
  - Stoning
  ; Assassin
  - Critical Eye
  - Way of Perfection
  ; Ritualist
  - Channeled Strike
  - Cruel Was Daoshen
  - Snaring Course
  : Sprint
  : Pin Down
  : Deep Freeze
  : Caltrops

[Any]
  - Minister's Test
    - Signet of Capture x2
  - Secondary profession change via Senji in Senji's Corner
    - See profession changer for skills

#### Nightfall

[Any]
  - Rally the Recruits (Tutorial) (primary profession only) or Take the Shortcut (Skip Tutorial) (primary profession only)
  ; Warrior
  - Healing Signet
  - Power Attack
  ; Monk
  - Bane Signet
  - Orison of Healing
  ; Mesmer
  - Empathy
  - Ether Feast
  ; Paragon
  - Leader's Comfort
  - Spear of Lightning
  ; Ranger
  - Power Shot
  - Troll Unguent
  ; Necromancer
  - Deathly Swarm
  - Vampiric Gaze
  ; Elementalist
  - Aura of Restoration
  - Flare
  ; Dervish
  - Pious Assault
  - Vital Boon
  ; Any
  - Resurrection Signet
  - Primary Training (primary profession only) or Choose Your Secondary Profession (Nightfall) (primary profession only)
  ; Warrior
  - "For Great Justice!"
  - "Watch Yourself!"
  - Executioner's Strike
  - Mighty Blow
  - Sever Artery
  - Sprint
  ; Monk
  - Banish
  - Healing Touch
  - Mend Ailment
  - Remove Hex
  - Resurrect
  - Reversal of Fortune
  ; Mesmer
  - Backfire
  - Conjure Phantasm
  - Drain Enchantment
  - Energy Tap
  - Imagined Burden
  - Shatter Hex
  ; Paragon
  - Anthem of Flame
  - Barbed Spear
  - Mending Refrain
  - Signet of Aggression
  - Signet of Synergy
  - Wild Throw
  ; Ranger
  - Charm Animal
  - Comfort Animal
  - Flame Trap
  - Kindle Arrows
  - Power Shot
  - Storm Chaser
  ; Necromancer
  - Animate Bone Minions
  - Faintheartedness
  - Life Siphon
  - Plague Touch
  - Strip Enchantment
  - Well of Blood
  ; Elementalist
  - Fire Storm
  - Glyph of Elemental Power
  - Ice Spear
  - Lightning Strike
  - Stone Daggers
  - Ward Against Melee
  ; Dervish
  - Chilling Victory
  - Crippling Sweep
  - Grenth's Fingers
  - Heart of Holy Flame
  - Imbue Health
  - Whirling Charge

[Any]
  - Capturing the Signet of Capture
  : Signet of Capture x2
  - Secondary profession change Zuwarah in Command Post (after completing Building the Base: Prisoners of War)
    - See profession changer for skills

[Any]
  - Horde of Darkness
  : Junundu Siege

#### Eye of the North

[Any]
  ; Tarnished Coast
  Hoff in Rata Sum:
  - Polymock: Defeat Dune Teardrinker
    - Summon Naga Shaman
  - Polymock: Defeat Grulhammer Silverfist
    - Summon Ruby Djinn
  - Polymock: Defeat Necromancer Volumandus
    - Summon Ice Imp
  - Polymock: Defeat Master Hoff
    - Summon Mursaat
  Blorf in Vlox's Falls:
  - O Brave New World
    - Mindbender
  Kerrsh in Tarnished Haven:
  - The Cipher of Melandru
    - Smooth Criminal
  - The Cipher of Balthazar
    - Mental Block
  - The Cipher of Dwayna
    - Radiation Field
  - The Cipher of Grenth
    - Asuran Scan
  - The Cipher of Lyssa
    - Technobabble
  - The Cipher of Kormir
    - Pain Inverter
  - The Path to Revelations
    - Air of Superiority

[Any]
  ; Depths of Tyria
  High Priest Alkar in Battledepths:
  - Destructive Research
    - Breath of the Great Dwarf
    - Light of Deldrimor
  - The Destroyer Challenge
    - Alkar's Alchemical Acid
  Orozar Highstone in Battledepths:
  - Attack on Jalis's Camp
    - "By Ural's Hammer!"
    - Great Dwarf Weapon
  - In the Service of Revenge
    - Black Powder Mine
    - Great Dwarf Armor
  ; Far Shiverpeaks
  Kilroy Stonekin in Gunnar's Hold:
  - Punch the Clown
    - Brawling Headbutt
  - The Throwdown in a Norn Town
    - Ear Bite
    - Low Blow
  Undrath Blastrock in Sifhalla:
  - Krak's Cavalry
    - "Don't Trip!"
  - The Big Unfriendly Jotun
    - Dwarven Stability
    - Snow Storm
  ; Tarnished Coast
  Koris Deeprunner in Umbral Grotto:
  - Deeprunner's Map
    - Drunken Master

[Any]
  ; Charr Homelands
  Captain Langmar in Grothmar Wardowns:
  - The Smell of Titan in the Morning
    - Ebon Battle Standard of Honor
  - Plan A
    - Sneak Attack
  - Forbidden Fruit
    - Tryptophan Signet
  Corpse of Brave Brent Poltroon in Dalada Uplands:
  - Falling Out
    - Ebon Vanguard Sniper Support
  Sergeant Weststar in Dalada Uplands:
  - Forgotten Relics
    - Ebon Battle Standard of Wisdom
  Sergeant Weststar in Sacnoth Valley:
  - The Hunting of the Charr
    - Signet of Infection
  Vael in Grothmar Wardowns:
  - Be Very, Very Quiet...
    - Ebon Battle Standard of Courage
  Vael in Sacnoth Valley:
  - Single Ugly Grawl Seeks Same for Mindless Destruction in Ascalon
    - Weakness Trap
  ; Far Shiverpeaks
  Artificer Mullenix in Eye of the North:
  - Mano a Norn-o
    - Deft Strike
  - Charr Invaders
    - Winds
  - Service: Practice, Dummy
    - Ebon Vanguard Assassin Support
  - Service: In Defense of the Eye
    - Ebon Escape

[Any]
  ; Far Shiverpeaks
  Gunnar Poundfist in Gunnar's Hold:
  - Truthseeker
    - "I Am the Strongest!"
  Magni the Bison in Gunnar's Hold:
  - Round 1: Fight!
    - "Dodge This!"
    - "Finish Him!"
    - A Touch of Guile
  Sif Shadowhunter in Sifhalla:
  - Worthy Deeds (Done Dirt Cheap)
    - "You Move Like a Dwarf!"
  - Cold as Ice
    - "I Am Unstoppable!"
  Hogni Truthseeker in Drakkar Lake:
  - Leader of the Pack
    - Volfen Blessing
  - A Hunter's Pride
    - Ursan Blessing
  - Shadows in the Night
    - Raven Blessing
  Olaf Olafson in Olafstead: (female characters only)
  - The Great Norn Alemoot
    - Feel No Pain
  - Bear Club for Women
    - Club of a Thousand Bears
  - Prenuptial Disagreement (female):
    - "You Are All Weaklings!"
  Olrun Olafdottir in Varajar Fells: (male characters only)
  - The Great Norn Alemoot
    - Feel No Pain
  - Bear Club for Men
    - Club of a Thousand Bears
  - Prenuptial Disagreement (male):
    - "You Are All Weaklings!"
  Skill quests
  *
```
