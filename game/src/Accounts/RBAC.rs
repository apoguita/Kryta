//! Role-based access control: AzerothCore's `src/server/game/Accounts/RBAC.h` and `RBAC.cpp` at
//! 30a36ec4d.
//!
//! A permission is an id and a name (`rbac_permissions`), and may grant others with it
//! (`rbac_linked_permissions`): a role is a permission whose links are what it holds. Each security
//! level is given a role (`rbac_default_permissions`) and an account may have its own grants and
//! denials (`rbac_account_permissions`). An account's permissions are its grants and its level's role,
//! expanded through their links, less its denials, expanded the same way.
//!
//! The constants are `RBAC.h`'s `RBACPermissions`, every one, at AzerothCore's ids, each documented
//! with its row's name; ids 192-195, the roles each level is given, are rows with no constant, as there
//! (`docs/decisions/0021-account-security-is-the-database.md`).

use std::collections::BTreeSet;

/// Instant logout (1).
pub const RBAC_PERM_INSTANT_LOGOUT: u32 = 1;
/// Skip Queue (2).
pub const RBAC_PERM_SKIP_QUEUE: u32 = 2;
/// Join Normal Battleground (3).
pub const RBAC_PERM_JOIN_NORMAL_BG: u32 = 3;
/// Join Random Battleground (4).
pub const RBAC_PERM_JOIN_RANDOM_BG: u32 = 4;
/// Join Arenas (5).
pub const RBAC_PERM_JOIN_ARENAS: u32 = 5;
/// Join Dungeon Finder (6).
pub const RBAC_PERM_JOIN_DUNGEON_FINDER: u32 = 6;
/// Skip idle connection check (7).
pub const RBAC_PERM_IGNORE_IDLE_CONNECTION: u32 = 7;
/// Cannot earn achievements (8).
pub const RBAC_PERM_CANNOT_EARN_ACHIEVEMENTS: u32 = 8;
/// Cannot earn realm first achievements (9).
pub const RBAC_PERM_CANNOT_EARN_REALM_FIRST_ACHIEVEMENTS: u32 = 9;
// 10 not on 3.3.5a (character templates)
/// Log GM trades (11).
pub const RBAC_PERM_LOG_GM_TRADE: u32 = 11;
// 12 not on 3.3.5a (demon hunter)
/// Skip Instance required bosses check (13).
pub const RBAC_PERM_SKIP_CHECK_INSTANCE_REQUIRED_BOSSES: u32 = 13;
/// Skip character creation team mask check (14).
pub const RBAC_PERM_SKIP_CHECK_CHARACTER_CREATION_TEAMMASK: u32 = 14;
/// Skip character creation class mask check (15).
pub const RBAC_PERM_SKIP_CHECK_CHARACTER_CREATION_CLASSMASK: u32 = 15;
/// Skip character creation race mask check (16).
pub const RBAC_PERM_SKIP_CHECK_CHARACTER_CREATION_RACEMASK: u32 = 16;
/// Skip character creation reserved name check (17).
pub const RBAC_PERM_SKIP_CHECK_CHARACTER_CREATION_RESERVEDNAME: u32 = 17;
/// Skip character creation death knight min level check (18).
pub const RBAC_PERM_SKIP_CHECK_CHARACTER_CREATION_DEATH_KNIGHT: u32 = 18;
/// Skip needed requirements to use channel check (19).
pub const RBAC_PERM_SKIP_CHECK_CHAT_CHANNEL_REQ: u32 = 19;
/// Skip disable map check (20).
pub const RBAC_PERM_SKIP_CHECK_DISABLE_MAP: u32 = 20;
/// Skip reset talents when used more than allowed check (21).
pub const RBAC_PERM_SKIP_CHECK_MORE_TALENTS_THAN_ALLOWED: u32 = 21;
/// Skip spam chat check (22).
pub const RBAC_PERM_SKIP_CHECK_CHAT_SPAM: u32 = 22;
/// Skip over-speed ping check (23).
pub const RBAC_PERM_SKIP_CHECK_OVERSPEED_PING: u32 = 23;
/// Two side faction characters on the same account (24).
pub const RBAC_PERM_TWO_SIDE_CHARACTER_CREATION: u32 = 24;
/// Allow say chat between factions (25).
pub const RBAC_PERM_TWO_SIDE_INTERACTION_CHAT: u32 = 25;
/// Allow channel chat between factions (26).
pub const RBAC_PERM_TWO_SIDE_INTERACTION_CHANNEL: u32 = 26;
/// Two side mail interaction (27).
pub const RBAC_PERM_TWO_SIDE_INTERACTION_MAIL: u32 = 27;
/// See two side who list (28).
pub const RBAC_PERM_TWO_SIDE_WHO_LIST: u32 = 28;
/// Add friends of other faction (29).
pub const RBAC_PERM_TWO_SIDE_ADD_FRIEND: u32 = 29;
/// Save character without delay with .save command (30).
pub const RBAC_PERM_COMMANDS_SAVE_WITHOUT_DELAY: u32 = 30;
/// Use params with .unstuck command (31).
pub const RBAC_PERM_COMMANDS_USE_UNSTUCK_WITH_ARGS: u32 = 31;
/// Can be assigned tickets with .assign ticket command (32).
pub const RBAC_PERM_COMMANDS_BE_ASSIGNED_TICKET: u32 = 32;
/// Notify if a command was not found (33).
pub const RBAC_PERM_COMMANDS_NOTIFY_COMMAND_NOT_FOUND_ERROR: u32 = 33;
/// Check if should appear in list using .gm ingame command (34).
pub const RBAC_PERM_COMMANDS_APPEAR_IN_GM_LIST: u32 = 34;
/// See all security levels with who command (35).
pub const RBAC_PERM_WHO_SEE_ALL_SEC_LEVELS: u32 = 35;
/// Filter whispers (36).
pub const RBAC_PERM_CAN_FILTER_WHISPERS: u32 = 36;
/// Use staff badge in chat (37).
pub const RBAC_PERM_CHAT_USE_STAFF_BADGE: u32 = 37;
/// Resurrect with full Health Points (38).
pub const RBAC_PERM_RESURRECT_WITH_FULL_HPS: u32 = 38;
/// Restore saved gm setting states (39).
pub const RBAC_PERM_RESTORE_SAVED_GM_STATE: u32 = 39;
/// Allows to add a gm to friend list (40).
pub const RBAC_PERM_ALLOW_GM_FRIEND: u32 = 40;
/// Use Config option START_GM_LEVEL to assign new character level (41).
pub const RBAC_PERM_USE_START_GM_LEVEL: u32 = 41;
/// Allows to use CMSG_WORLD_TELEPORT opcode (42).
pub const RBAC_PERM_OPCODE_WORLD_TELEPORT: u32 = 42;
/// Allows to use CMSG_WHOIS opcode (43).
pub const RBAC_PERM_OPCODE_WHOIS: u32 = 43;
/// Receive global GM messages/texts (44).
pub const RBAC_PERM_RECEIVE_GLOBAL_GM_TEXTMESSAGE: u32 = 44;
/// Join channels without announce (45).
pub const RBAC_PERM_SILENTLY_JOIN_CHANNEL: u32 = 45;
/// Change channel settings without being channel moderator (46).
pub const RBAC_PERM_CHANGE_CHANNEL_NOT_MODERATOR: u32 = 46;
/// Can ignore lower security checks (47).
pub const RBAC_PERM_CAN_IGNORE_LOWER_SECURITY_CHECK: u32 = 47;
/// Enable IP, Last Login and EMail output in pinfo (48).
pub const RBAC_PERM_COMMANDS_PINFO_CHECK_PERSONAL_DATA: u32 = 48;
/// Forces to enter the email for confirmation on password change (49).
pub const RBAC_PERM_EMAIL_CONFIRM_FOR_PASS_CHANGE: u32 = 49;
/// Allow user to check his own email with .account (50).
pub const RBAC_PERM_MAY_CHECK_OWN_EMAIL: u32 = 50;
/// Allow trading between factions (51).
pub const RBAC_PERM_ALLOW_TWO_SIDE_TRADE: u32 = 51;
/// No battleground deserter debuff (52).
pub const RBAC_PERM_NO_BATTLEGROUND_DESERTER_DEBUFF: u32 = 52;
/// Can be AFK on the battleground (53).
pub const RBAC_PERM_CAN_AFK_ON_BATTLEGROUND: u32 = 53;

// Roles (Permissions with delegated permissions) use 199 and descending
/// Role: Administrator Commands (196).
pub const RBAC_ROLE_ADMINISTRATOR: u32 = 196;
/// Role: Gamemaster Commands (197).
pub const RBAC_ROLE_GAMEMASTER: u32 = 197;
/// Role: Moderator Commands (198).
pub const RBAC_ROLE_MODERATOR: u32 = 198;
/// Role: Player Commands (199).
pub const RBAC_ROLE_PLAYER: u32 = 199;

// Command permissions start at 200
/// Command: rbac (200).
pub const RBAC_PERM_COMMAND_RBAC: u32 = 200;
/// Command: rbac account (201).
pub const RBAC_PERM_COMMAND_RBAC_ACC: u32 = 201;
/// Command: rbac account list (202).
pub const RBAC_PERM_COMMAND_RBAC_ACC_PERM_LIST: u32 = 202;
/// Command: rbac account grant (203).
pub const RBAC_PERM_COMMAND_RBAC_ACC_PERM_GRANT: u32 = 203;
/// Command: rbac account deny (204).
pub const RBAC_PERM_COMMAND_RBAC_ACC_PERM_DENY: u32 = 204;
/// Command: rbac account revoke (205).
pub const RBAC_PERM_COMMAND_RBAC_ACC_PERM_REVOKE: u32 = 205;
/// Command: rbac list (206).
pub const RBAC_PERM_COMMAND_RBAC_LIST: u32 = 206;
// 207-216 not on 3.3.5a (bnet)
/// Command: account (217).
pub const RBAC_PERM_COMMAND_ACCOUNT: u32 = 217;
/// Command: account addon (218).
pub const RBAC_PERM_COMMAND_ACCOUNT_ADDON: u32 = 218;
/// Command: account create (219).
pub const RBAC_PERM_COMMAND_ACCOUNT_CREATE: u32 = 219;
/// Command: account delete (220).
pub const RBAC_PERM_COMMAND_ACCOUNT_DELETE: u32 = 220;
/// Command: account lock (221).
pub const RBAC_PERM_COMMAND_ACCOUNT_LOCK: u32 = 221;
/// Command: account lock country (222).
pub const RBAC_PERM_COMMAND_ACCOUNT_LOCK_COUNTRY: u32 = 222;
/// Command: account lock ip (223).
pub const RBAC_PERM_COMMAND_ACCOUNT_LOCK_IP: u32 = 223;
/// Command: account onlinelist (224).
pub const RBAC_PERM_COMMAND_ACCOUNT_ONLINE_LIST: u32 = 224;
/// Command: account password (225).
pub const RBAC_PERM_COMMAND_ACCOUNT_PASSWORD: u32 = 225;
/// Command: account set (226).
pub const RBAC_PERM_COMMAND_ACCOUNT_SET: u32 = 226;
/// Command: account set addon (227).
pub const RBAC_PERM_COMMAND_ACCOUNT_SET_ADDON: u32 = 227;
/// Command: account set gmlevel (228).
pub const RBAC_PERM_COMMAND_ACCOUNT_SET_SECLEVEL: u32 = 228;
/// Command: account set password (229).
pub const RBAC_PERM_COMMAND_ACCOUNT_SET_PASSWORD: u32 = 229;
/// Command: achievement add (231).
pub const RBAC_PERM_COMMAND_ACHIEVEMENT_ADD: u32 = 231;
/// Command: achievement checkall (232).
pub const RBAC_PERM_COMMAND_ACHIEVEMENT_CHECKALL: u32 = 232;
/// Command: arena captain (233).
pub const RBAC_PERM_COMMAND_ARENA_CAPTAIN: u32 = 233;
/// Command: arena create (234).
pub const RBAC_PERM_COMMAND_ARENA_CREATE: u32 = 234;
/// Command: arena disband (235).
pub const RBAC_PERM_COMMAND_ARENA_DISBAND: u32 = 235;
/// Command: arena info (236).
pub const RBAC_PERM_COMMAND_ARENA_INFO: u32 = 236;
/// Command: arena lookup (237).
pub const RBAC_PERM_COMMAND_ARENA_LOOKUP: u32 = 237;
/// Command: arena rename (238).
pub const RBAC_PERM_COMMAND_ARENA_RENAME: u32 = 238;
/// Command: ban account (240).
pub const RBAC_PERM_COMMAND_BAN_ACCOUNT: u32 = 240;
/// Command: ban character (241).
pub const RBAC_PERM_COMMAND_BAN_CHARACTER: u32 = 241;
/// Command: ban ip (242).
pub const RBAC_PERM_COMMAND_BAN_IP: u32 = 242;
/// Command: ban playeraccount (243).
pub const RBAC_PERM_COMMAND_BAN_PLAYERACCOUNT: u32 = 243;
/// Command: baninfo account (245).
pub const RBAC_PERM_COMMAND_BANINFO_ACCOUNT: u32 = 245;
/// Command: baninfo character (246).
pub const RBAC_PERM_COMMAND_BANINFO_CHARACTER: u32 = 246;
/// Command: baninfo ip (247).
pub const RBAC_PERM_COMMAND_BANINFO_IP: u32 = 247;
/// Command: banlist account (249).
pub const RBAC_PERM_COMMAND_BANLIST_ACCOUNT: u32 = 249;
/// Command: banlist character (250).
pub const RBAC_PERM_COMMAND_BANLIST_CHARACTER: u32 = 250;
/// Command: banlist ip (251).
pub const RBAC_PERM_COMMAND_BANLIST_IP: u32 = 251;
/// Command: unban account (253).
pub const RBAC_PERM_COMMAND_UNBAN_ACCOUNT: u32 = 253;
/// Command: unban character (254).
pub const RBAC_PERM_COMMAND_UNBAN_CHARACTER: u32 = 254;
/// Command: unban ip (255).
pub const RBAC_PERM_COMMAND_UNBAN_IP: u32 = 255;
/// Command: unban playeraccount (256).
pub const RBAC_PERM_COMMAND_UNBAN_PLAYERACCOUNT: u32 = 256;
/// Command: bf start (258).
pub const RBAC_PERM_COMMAND_BF_START: u32 = 258;
/// Command: bf stop (259).
pub const RBAC_PERM_COMMAND_BF_STOP: u32 = 259;
/// Command: bf switch (260).
pub const RBAC_PERM_COMMAND_BF_SWITCH: u32 = 260;
/// Command: bf timer (261).
pub const RBAC_PERM_COMMAND_BF_TIMER: u32 = 261;
/// Command: bf enable (262).
pub const RBAC_PERM_COMMAND_BF_ENABLE: u32 = 262;
/// Command: account email (263).
pub const RBAC_PERM_COMMAND_ACCOUNT_EMAIL: u32 = 263;
/// Command: account set sec email (265).
pub const RBAC_PERM_COMMAND_ACCOUNT_SET_SEC_EMAIL: u32 = 265;
/// Command: account set sec regmail (266).
pub const RBAC_PERM_COMMAND_ACCOUNT_SET_SEC_REGMAIL: u32 = 266;
/// Command: cast (267).
pub const RBAC_PERM_COMMAND_CAST: u32 = 267;
/// Command: cast back (268).
pub const RBAC_PERM_COMMAND_CAST_BACK: u32 = 268;
/// Command: cast dist (269).
pub const RBAC_PERM_COMMAND_CAST_DIST: u32 = 269;
/// Command: cast self (270).
pub const RBAC_PERM_COMMAND_CAST_SELF: u32 = 270;
/// Command: cast target (271).
pub const RBAC_PERM_COMMAND_CAST_TARGET: u32 = 271;
/// Command: cast dest (272).
pub const RBAC_PERM_COMMAND_CAST_DEST: u32 = 272;
/// Command: character customize (274).
pub const RBAC_PERM_COMMAND_CHARACTER_CUSTOMIZE: u32 = 274;
/// Command: character changefaction (275).
pub const RBAC_PERM_COMMAND_CHARACTER_CHANGEFACTION: u32 = 275;
/// Command: character changerace (276).
pub const RBAC_PERM_COMMAND_CHARACTER_CHANGERACE: u32 = 276;
/// Command: character deleted delete (278).
pub const RBAC_PERM_COMMAND_CHARACTER_DELETED_DELETE: u32 = 278;
/// Command: character deleted list (279).
pub const RBAC_PERM_COMMAND_CHARACTER_DELETED_LIST: u32 = 279;
/// Command: character deleted restore (280).
pub const RBAC_PERM_COMMAND_CHARACTER_DELETED_RESTORE: u32 = 280;
/// Command: character deleted old (281).
pub const RBAC_PERM_COMMAND_CHARACTER_DELETED_OLD: u32 = 281;
/// Command: character erase (282).
pub const RBAC_PERM_COMMAND_CHARACTER_ERASE: u32 = 282;
/// Command: character level (283).
pub const RBAC_PERM_COMMAND_CHARACTER_LEVEL: u32 = 283;
/// Command: character rename (284).
pub const RBAC_PERM_COMMAND_CHARACTER_RENAME: u32 = 284;
/// Command: character reputation (285).
pub const RBAC_PERM_COMMAND_CHARACTER_REPUTATION: u32 = 285;
/// Command: character titles (286).
pub const RBAC_PERM_COMMAND_CHARACTER_TITLES: u32 = 286;
/// Command: levelup (287).
pub const RBAC_PERM_COMMAND_LEVELUP: u32 = 287;
/// Command: pdump load (289).
pub const RBAC_PERM_COMMAND_PDUMP_LOAD: u32 = 289;
/// Command: pdump write (290).
pub const RBAC_PERM_COMMAND_PDUMP_WRITE: u32 = 290;
/// Command: cheat casttime (292).
pub const RBAC_PERM_COMMAND_CHEAT_CASTTIME: u32 = 292;
/// Command: cheat cooldown (293).
pub const RBAC_PERM_COMMAND_CHEAT_COOLDOWN: u32 = 293;
/// Command: cheat explore (294).
pub const RBAC_PERM_COMMAND_CHEAT_EXPLORE: u32 = 294;
/// Command: cheat god (295).
pub const RBAC_PERM_COMMAND_CHEAT_GOD: u32 = 295;
/// Command: cheat power (296).
pub const RBAC_PERM_COMMAND_CHEAT_POWER: u32 = 296;
/// Command: cheat status (297).
pub const RBAC_PERM_COMMAND_CHEAT_STATUS: u32 = 297;
/// Command: cheat taxi (298).
pub const RBAC_PERM_COMMAND_CHEAT_TAXI: u32 = 298;
/// Command: cheat waterwalk (299).
pub const RBAC_PERM_COMMAND_CHEAT_WATERWALK: u32 = 299;
/// Command: debug (300).
pub const RBAC_PERM_COMMAND_DEBUG: u32 = 300;
// 301-342 previously used, do not reuse
/// Command: deserter bg add (343).
pub const RBAC_PERM_COMMAND_DESERTER_BG_ADD: u32 = 343;
/// Command: deserter bg remove (344).
pub const RBAC_PERM_COMMAND_DESERTER_BG_REMOVE: u32 = 344;
/// Command: deserter instance add (346).
pub const RBAC_PERM_COMMAND_DESERTER_INSTANCE_ADD: u32 = 346;
/// Command: deserter instance remove (347).
pub const RBAC_PERM_COMMAND_DESERTER_INSTANCE_REMOVE: u32 = 347;
/// Command: disable add achievement_criteria (350).
pub const RBAC_PERM_COMMAND_DISABLE_ADD_ACHIEVEMENT_CRITERIA: u32 = 350;
/// Command: disable add battleground (351).
pub const RBAC_PERM_COMMAND_DISABLE_ADD_BATTLEGROUND: u32 = 351;
/// Command: disable add map (352).
pub const RBAC_PERM_COMMAND_DISABLE_ADD_MAP: u32 = 352;
/// Command: disable add mmap (353).
pub const RBAC_PERM_COMMAND_DISABLE_ADD_MMAP: u32 = 353;
/// Command: disable add outdoorpvp (354).
pub const RBAC_PERM_COMMAND_DISABLE_ADD_OUTDOORPVP: u32 = 354;
/// Command: disable add quest (355).
pub const RBAC_PERM_COMMAND_DISABLE_ADD_QUEST: u32 = 355;
/// Command: disable add spell (356).
pub const RBAC_PERM_COMMAND_DISABLE_ADD_SPELL: u32 = 356;
/// Command: disable add vmap (357).
pub const RBAC_PERM_COMMAND_DISABLE_ADD_VMAP: u32 = 357;
/// Command: disable remove achievement_criteria (359).
pub const RBAC_PERM_COMMAND_DISABLE_REMOVE_ACHIEVEMENT_CRITERIA: u32 = 359;
/// Command: disable remove battleground (360).
pub const RBAC_PERM_COMMAND_DISABLE_REMOVE_BATTLEGROUND: u32 = 360;
/// Command: disable remove map (361).
pub const RBAC_PERM_COMMAND_DISABLE_REMOVE_MAP: u32 = 361;
/// Command: disable remove mmap (362).
pub const RBAC_PERM_COMMAND_DISABLE_REMOVE_MMAP: u32 = 362;
/// Command: disable remove outdoorpvp (363).
pub const RBAC_PERM_COMMAND_DISABLE_REMOVE_OUTDOORPVP: u32 = 363;
/// Command: disable remove quest (364).
pub const RBAC_PERM_COMMAND_DISABLE_REMOVE_QUEST: u32 = 364;
/// Command: disable remove spell (365).
pub const RBAC_PERM_COMMAND_DISABLE_REMOVE_SPELL: u32 = 365;
/// Command: disable remove vmap (366).
pub const RBAC_PERM_COMMAND_DISABLE_REMOVE_VMAP: u32 = 366;
/// Command: event info (367).
pub const RBAC_PERM_COMMAND_EVENT_INFO: u32 = 367;
/// Command: event activelist (368).
pub const RBAC_PERM_COMMAND_EVENT_ACTIVELIST: u32 = 368;
/// Command: event start (369).
pub const RBAC_PERM_COMMAND_EVENT_START: u32 = 369;
/// Command: event stop (370).
pub const RBAC_PERM_COMMAND_EVENT_STOP: u32 = 370;
/// Command: gm (371).
pub const RBAC_PERM_COMMAND_GM: u32 = 371;
/// Command: gm chat (372).
pub const RBAC_PERM_COMMAND_GM_CHAT: u32 = 372;
/// Command: gm fly (373).
pub const RBAC_PERM_COMMAND_GM_FLY: u32 = 373;
/// Command: gm ingame (374).
pub const RBAC_PERM_COMMAND_GM_INGAME: u32 = 374;
/// Command: gm list (375).
pub const RBAC_PERM_COMMAND_GM_LIST: u32 = 375;
/// Command: gm visible (376).
pub const RBAC_PERM_COMMAND_GM_VISIBLE: u32 = 376;
/// Command: go (377).
pub const RBAC_PERM_COMMAND_GO: u32 = 377;
/// Command: gobject activate (388).
pub const RBAC_PERM_COMMAND_GOBJECT_ACTIVATE: u32 = 388;
/// Command: gobject add (389).
pub const RBAC_PERM_COMMAND_GOBJECT_ADD: u32 = 389;
/// Command: gobject add temp (390).
pub const RBAC_PERM_COMMAND_GOBJECT_ADD_TEMP: u32 = 390;
/// Command: gobject delete (391).
pub const RBAC_PERM_COMMAND_GOBJECT_DELETE: u32 = 391;
/// Command: gobject info (392).
pub const RBAC_PERM_COMMAND_GOBJECT_INFO: u32 = 392;
/// Command: gobject move (393).
pub const RBAC_PERM_COMMAND_GOBJECT_MOVE: u32 = 393;
/// Command: gobject near (394).
pub const RBAC_PERM_COMMAND_GOBJECT_NEAR: u32 = 394;
/// Command: gobject set phase (396).
pub const RBAC_PERM_COMMAND_GOBJECT_SET_PHASE: u32 = 396;
/// Command: gobject set state (397).
pub const RBAC_PERM_COMMAND_GOBJECT_SET_STATE: u32 = 397;
/// Command: gobject target (398).
pub const RBAC_PERM_COMMAND_GOBJECT_TARGET: u32 = 398;
/// Command: gobject turn (399).
pub const RBAC_PERM_COMMAND_GOBJECT_TURN: u32 = 399;
/// Command: guild (401).
pub const RBAC_PERM_COMMAND_GUILD: u32 = 401;
/// Command: guild create (402).
pub const RBAC_PERM_COMMAND_GUILD_CREATE: u32 = 402;
/// Command: guild delete (403).
pub const RBAC_PERM_COMMAND_GUILD_DELETE: u32 = 403;
/// Command: guild invite (404).
pub const RBAC_PERM_COMMAND_GUILD_INVITE: u32 = 404;
/// Command: guild uninvite (405).
pub const RBAC_PERM_COMMAND_GUILD_UNINVITE: u32 = 405;
/// Command: guild rank (406).
pub const RBAC_PERM_COMMAND_GUILD_RANK: u32 = 406;
/// Command: guild rename (407).
pub const RBAC_PERM_COMMAND_GUILD_RENAME: u32 = 407;
/// Command: honor add (409).
pub const RBAC_PERM_COMMAND_HONOR_ADD: u32 = 409;
/// Command: honor add kill (410).
pub const RBAC_PERM_COMMAND_HONOR_ADD_KILL: u32 = 410;
/// Command: honor update (411).
pub const RBAC_PERM_COMMAND_HONOR_UPDATE: u32 = 411;
/// Command: instance listbinds (413).
pub const RBAC_PERM_COMMAND_INSTANCE_LISTBINDS: u32 = 413;
/// Command: instance unbind (414).
pub const RBAC_PERM_COMMAND_INSTANCE_UNBIND: u32 = 414;
/// Command: instance stats (415).
pub const RBAC_PERM_COMMAND_INSTANCE_STATS: u32 = 415;
/// Command: instance savedata (416).
pub const RBAC_PERM_COMMAND_INSTANCE_SAVEDATA: u32 = 416;
/// Command: learn (417).
pub const RBAC_PERM_COMMAND_LEARN: u32 = 417;
/// Command: learn all my (419).
pub const RBAC_PERM_COMMAND_LEARN_ALL_MY: u32 = 419;
/// Command: learn all my class (420).
pub const RBAC_PERM_COMMAND_LEARN_ALL_MY_CLASS: u32 = 420;
/// Command: learn my pettalents (421).
pub const RBAC_PERM_COMMAND_LEARN_MY_PETTALENTS: u32 = 421;
/// Command: learn all my spells (422).
pub const RBAC_PERM_COMMAND_LEARN_ALL_MY_SPELLS: u32 = 422;
/// Command: learn all talents (423).
pub const RBAC_PERM_COMMAND_LEARN_ALL_TALENTS: u32 = 423;
/// Command: learn all gm (424).
pub const RBAC_PERM_COMMAND_LEARN_ALL_GM: u32 = 424;
/// Command: learn all crafts (425).
pub const RBAC_PERM_COMMAND_LEARN_ALL_CRAFTS: u32 = 425;
/// Command: learn all default (426).
pub const RBAC_PERM_COMMAND_LEARN_ALL_DEFAULT: u32 = 426;
/// Command: learn all lang (427).
pub const RBAC_PERM_COMMAND_LEARN_ALL_LANG: u32 = 427;
/// Command: learn all recipes (428).
pub const RBAC_PERM_COMMAND_LEARN_ALL_RECIPES: u32 = 428;
/// Command: unlearn (429).
pub const RBAC_PERM_COMMAND_UNLEARN: u32 = 429;
/// Command: lfg player (431).
pub const RBAC_PERM_COMMAND_LFG_PLAYER: u32 = 431;
/// Command: lfg group (432).
pub const RBAC_PERM_COMMAND_LFG_GROUP: u32 = 432;
/// Command: lfg queue (433).
pub const RBAC_PERM_COMMAND_LFG_QUEUE: u32 = 433;
/// Command: lfg clean (434).
pub const RBAC_PERM_COMMAND_LFG_CLEAN: u32 = 434;
/// Command: lfg options (435).
pub const RBAC_PERM_COMMAND_LFG_OPTIONS: u32 = 435;
/// Command: lfg cooldown (436).
pub const RBAC_PERM_COMMAND_LFG_COOLDOWN: u32 = 436;
/// Command: list creature (437).
pub const RBAC_PERM_COMMAND_LIST_CREATURE: u32 = 437;
/// Command: list item (438).
pub const RBAC_PERM_COMMAND_LIST_ITEM: u32 = 438;
/// Command: list object (439).
pub const RBAC_PERM_COMMAND_LIST_OBJECT: u32 = 439;
/// Command: list auras (440).
pub const RBAC_PERM_COMMAND_LIST_AURAS: u32 = 440;
/// Command: list mail (441).
pub const RBAC_PERM_COMMAND_LIST_MAIL: u32 = 441;
/// Command: lookup (442).
pub const RBAC_PERM_COMMAND_LOOKUP: u32 = 442;
/// Command: lookup area (443).
pub const RBAC_PERM_COMMAND_LOOKUP_AREA: u32 = 443;
/// Command: lookup creature (444).
pub const RBAC_PERM_COMMAND_LOOKUP_CREATURE: u32 = 444;
/// Command: lookup event (445).
pub const RBAC_PERM_COMMAND_LOOKUP_EVENT: u32 = 445;
/// Command: lookup faction (446).
pub const RBAC_PERM_COMMAND_LOOKUP_FACTION: u32 = 446;
/// Command: lookup item (447).
pub const RBAC_PERM_COMMAND_LOOKUP_ITEM: u32 = 447;
/// Command: lookup itemset (448).
pub const RBAC_PERM_COMMAND_LOOKUP_ITEMSET: u32 = 448;
/// Command: lookup object (449).
pub const RBAC_PERM_COMMAND_LOOKUP_OBJECT: u32 = 449;
/// Command: lookup quest (450).
pub const RBAC_PERM_COMMAND_LOOKUP_QUEST: u32 = 450;
/// Command: lookup player (451).
pub const RBAC_PERM_COMMAND_LOOKUP_PLAYER: u32 = 451;
/// Command: lookup player ip (452).
pub const RBAC_PERM_COMMAND_LOOKUP_PLAYER_IP: u32 = 452;
/// Command: lookup player account (453).
pub const RBAC_PERM_COMMAND_LOOKUP_PLAYER_ACCOUNT: u32 = 453;
/// Command: lookup player email (454).
pub const RBAC_PERM_COMMAND_LOOKUP_PLAYER_EMAIL: u32 = 454;
/// Command: lookup skill (455).
pub const RBAC_PERM_COMMAND_LOOKUP_SKILL: u32 = 455;
/// Command: lookup spell (456).
pub const RBAC_PERM_COMMAND_LOOKUP_SPELL: u32 = 456;
/// Command: lookup spell id (457).
pub const RBAC_PERM_COMMAND_LOOKUP_SPELL_ID: u32 = 457;
/// Command: lookup taxinode (458).
pub const RBAC_PERM_COMMAND_LOOKUP_TAXINODE: u32 = 458;
/// Command: lookup tele (459).
pub const RBAC_PERM_COMMAND_LOOKUP_TELE: u32 = 459;
/// Command: lookup title (460).
pub const RBAC_PERM_COMMAND_LOOKUP_TITLE: u32 = 460;
/// Command: lookup map (461).
pub const RBAC_PERM_COMMAND_LOOKUP_MAP: u32 = 461;
/// Command: announce (462).
pub const RBAC_PERM_COMMAND_ANNOUNCE: u32 = 462;
/// Command: channel (463).
pub const RBAC_PERM_COMMAND_CHANNEL: u32 = 463;
/// Command: channel set (464).
pub const RBAC_PERM_COMMAND_CHANNEL_SET: u32 = 464;
/// Command: channel set ownership (465).
pub const RBAC_PERM_COMMAND_CHANNEL_SET_OWNERSHIP: u32 = 465;
/// Command: gmannounce (466).
pub const RBAC_PERM_COMMAND_GMANNOUNCE: u32 = 466;
/// Command: gmnameannounce (467).
pub const RBAC_PERM_COMMAND_GMNAMEANNOUNCE: u32 = 467;
/// Command: gmnotify (468).
pub const RBAC_PERM_COMMAND_GMNOTIFY: u32 = 468;
/// Command: nameannounce (469).
pub const RBAC_PERM_COMMAND_NAMEANNOUNCE: u32 = 469;
/// Command: notify (470).
pub const RBAC_PERM_COMMAND_NOTIFY: u32 = 470;
/// Command: group (472).
pub const RBAC_PERM_COMMAND_GROUP: u32 = 472;
/// Command: group leader (473).
pub const RBAC_PERM_COMMAND_GROUP_LEADER: u32 = 473;
/// Command: group disband (474).
pub const RBAC_PERM_COMMAND_GROUP_DISBAND: u32 = 474;
/// Command: group remove (475).
pub const RBAC_PERM_COMMAND_GROUP_REMOVE: u32 = 475;
/// Command: group join (476).
pub const RBAC_PERM_COMMAND_GROUP_JOIN: u32 = 476;
/// Command: group list (477).
pub const RBAC_PERM_COMMAND_GROUP_LIST: u32 = 477;
/// Command: group summon (478).
pub const RBAC_PERM_COMMAND_GROUP_SUMMON: u32 = 478;
/// Command: pet (479).
pub const RBAC_PERM_COMMAND_PET: u32 = 479;
/// Command: pet create (480).
pub const RBAC_PERM_COMMAND_PET_CREATE: u32 = 480;
/// Command: pet learn (481).
pub const RBAC_PERM_COMMAND_PET_LEARN: u32 = 481;
/// Command: pet unlearn (482).
pub const RBAC_PERM_COMMAND_PET_UNLEARN: u32 = 482;
/// Command: send (483).
pub const RBAC_PERM_COMMAND_SEND: u32 = 483;
/// Command: send items (484).
pub const RBAC_PERM_COMMAND_SEND_ITEMS: u32 = 484;
/// Command: send mail (485).
pub const RBAC_PERM_COMMAND_SEND_MAIL: u32 = 485;
/// Command: send message (486).
pub const RBAC_PERM_COMMAND_SEND_MESSAGE: u32 = 486;
/// Command: send money (487).
pub const RBAC_PERM_COMMAND_SEND_MONEY: u32 = 487;
/// Command: additem (488).
pub const RBAC_PERM_COMMAND_ADDITEM: u32 = 488;
/// Command: additemset (489).
pub const RBAC_PERM_COMMAND_ADDITEMSET: u32 = 489;
/// Command: appear (490).
pub const RBAC_PERM_COMMAND_APPEAR: u32 = 490;
/// Command: aura (491).
pub const RBAC_PERM_COMMAND_AURA: u32 = 491;
/// Command: bank (492).
pub const RBAC_PERM_COMMAND_BANK: u32 = 492;
/// Command: bindsight (493).
pub const RBAC_PERM_COMMAND_BINDSIGHT: u32 = 493;
/// Command: combatstop (494).
pub const RBAC_PERM_COMMAND_COMBATSTOP: u32 = 494;
/// Command: cometome (495).
pub const RBAC_PERM_COMMAND_COMETOME: u32 = 495;
/// Command: commands (496).
pub const RBAC_PERM_COMMAND_COMMANDS: u32 = 496;
/// Command: cooldown (497).
pub const RBAC_PERM_COMMAND_COOLDOWN: u32 = 497;
/// Command: damage (498).
pub const RBAC_PERM_COMMAND_DAMAGE: u32 = 498;
/// Command: dev (499).
pub const RBAC_PERM_COMMAND_DEV: u32 = 499;
/// Command: die (500).
pub const RBAC_PERM_COMMAND_DIE: u32 = 500;
/// Command: dismount (501).
pub const RBAC_PERM_COMMAND_DISMOUNT: u32 = 501;
/// Command: distance (502).
pub const RBAC_PERM_COMMAND_DISTANCE: u32 = 502;
/// Command: flusharenapoints (503).
pub const RBAC_PERM_COMMAND_FLUSHARENAPOINTS: u32 = 503;
/// Command: freeze (504).
pub const RBAC_PERM_COMMAND_FREEZE: u32 = 504;
/// Command: gps (505).
pub const RBAC_PERM_COMMAND_GPS: u32 = 505;
/// Command: guid (506).
pub const RBAC_PERM_COMMAND_GUID: u32 = 506;
/// Command: help (507).
pub const RBAC_PERM_COMMAND_HELP: u32 = 507;
/// Command: hidearea (508).
pub const RBAC_PERM_COMMAND_HIDEAREA: u32 = 508;
/// Command: itemmove (509).
pub const RBAC_PERM_COMMAND_ITEMMOVE: u32 = 509;
/// Command: kick (510).
pub const RBAC_PERM_COMMAND_KICK: u32 = 510;
/// Command: linkgrave (511).
pub const RBAC_PERM_COMMAND_LINKGRAVE: u32 = 511;
/// Command: listfreeze (512).
pub const RBAC_PERM_COMMAND_LISTFREEZE: u32 = 512;
/// Command: maxskill (513).
pub const RBAC_PERM_COMMAND_MAXSKILL: u32 = 513;
/// Command: movegens (514).
pub const RBAC_PERM_COMMAND_MOVEGENS: u32 = 514;
/// Command: mute (515).
pub const RBAC_PERM_COMMAND_MUTE: u32 = 515;
/// Command: neargrave (516).
pub const RBAC_PERM_COMMAND_NEARGRAVE: u32 = 516;
/// Command: pinfo (517).
pub const RBAC_PERM_COMMAND_PINFO: u32 = 517;
/// Command: playall (518).
pub const RBAC_PERM_COMMAND_PLAYALL: u32 = 518;
/// Command: possess (519).
pub const RBAC_PERM_COMMAND_POSSESS: u32 = 519;
/// Command: recall (520).
pub const RBAC_PERM_COMMAND_RECALL: u32 = 520;
/// Command: repairitems (521).
pub const RBAC_PERM_COMMAND_REPAIRITEMS: u32 = 521;
/// Command: respawn (522).
pub const RBAC_PERM_COMMAND_RESPAWN: u32 = 522;
/// Command: revive (523).
pub const RBAC_PERM_COMMAND_REVIVE: u32 = 523;
/// Command: saveall (524).
pub const RBAC_PERM_COMMAND_SAVEALL: u32 = 524;
/// Command: save (525).
pub const RBAC_PERM_COMMAND_SAVE: u32 = 525;
/// Command: setskill (526).
pub const RBAC_PERM_COMMAND_SETSKILL: u32 = 526;
/// Command: showarea (527).
pub const RBAC_PERM_COMMAND_SHOWAREA: u32 = 527;
/// Command: summon (528).
pub const RBAC_PERM_COMMAND_SUMMON: u32 = 528;
/// Command: unaura (529).
pub const RBAC_PERM_COMMAND_UNAURA: u32 = 529;
/// Command: unbindsight (530).
pub const RBAC_PERM_COMMAND_UNBINDSIGHT: u32 = 530;
/// Command: unfreeze (531).
pub const RBAC_PERM_COMMAND_UNFREEZE: u32 = 531;
/// Command: unmute (532).
pub const RBAC_PERM_COMMAND_UNMUTE: u32 = 532;
/// Command: unpossess (533).
pub const RBAC_PERM_COMMAND_UNPOSSESS: u32 = 533;
/// Command: unstuck (534).
pub const RBAC_PERM_COMMAND_UNSTUCK: u32 = 534;
/// Command: wchange (535).
pub const RBAC_PERM_COMMAND_WCHANGE: u32 = 535;
/// Command: mmap (536).
pub const RBAC_PERM_COMMAND_MMAP: u32 = 536;
/// Command: mmap loadedtiles (537).
pub const RBAC_PERM_COMMAND_MMAP_LOADEDTILES: u32 = 537;
/// Command: mmap loc (538).
pub const RBAC_PERM_COMMAND_MMAP_LOC: u32 = 538;
/// Command: mmap path (539).
pub const RBAC_PERM_COMMAND_MMAP_PATH: u32 = 539;
/// Command: mmap stats (540).
pub const RBAC_PERM_COMMAND_MMAP_STATS: u32 = 540;
/// Command: mmap testarea (541).
pub const RBAC_PERM_COMMAND_MMAP_TESTAREA: u32 = 541;
/// Command: morph (542).
pub const RBAC_PERM_COMMAND_MORPH: u32 = 542;
/// Command: demorph (543).
pub const RBAC_PERM_COMMAND_DEMORPH: u32 = 543;
/// Command: modify (544).
pub const RBAC_PERM_COMMAND_MODIFY: u32 = 544;
/// Command: modify arenapoints (545).
pub const RBAC_PERM_COMMAND_MODIFY_ARENAPOINTS: u32 = 545;
/// Command: modify bit (546).
pub const RBAC_PERM_COMMAND_MODIFY_BIT: u32 = 546;
/// Command: modify drunk (547).
pub const RBAC_PERM_COMMAND_MODIFY_DRUNK: u32 = 547;
/// Command: modify energy (548).
pub const RBAC_PERM_COMMAND_MODIFY_ENERGY: u32 = 548;
/// Command: modify faction (549).
pub const RBAC_PERM_COMMAND_MODIFY_FACTION: u32 = 549;
/// Command: modify gender (550).
pub const RBAC_PERM_COMMAND_MODIFY_GENDER: u32 = 550;
/// Command: modify honor (551).
pub const RBAC_PERM_COMMAND_MODIFY_HONOR: u32 = 551;
/// Command: modify hp (552).
pub const RBAC_PERM_COMMAND_MODIFY_HP: u32 = 552;
/// Command: modify mana (553).
pub const RBAC_PERM_COMMAND_MODIFY_MANA: u32 = 553;
/// Command: modify money (554).
pub const RBAC_PERM_COMMAND_MODIFY_MONEY: u32 = 554;
/// Command: modify mount (555).
pub const RBAC_PERM_COMMAND_MODIFY_MOUNT: u32 = 555;
/// Command: modify phase (556).
pub const RBAC_PERM_COMMAND_MODIFY_PHASE: u32 = 556;
/// Command: modify rage (557).
pub const RBAC_PERM_COMMAND_MODIFY_RAGE: u32 = 557;
/// Command: modify reputation (558).
pub const RBAC_PERM_COMMAND_MODIFY_REPUTATION: u32 = 558;
/// Command: modify runicpower (559).
pub const RBAC_PERM_COMMAND_MODIFY_RUNICPOWER: u32 = 559;
/// Command: modify scale (560).
pub const RBAC_PERM_COMMAND_MODIFY_SCALE: u32 = 560;
/// Command: modify speed (561).
pub const RBAC_PERM_COMMAND_MODIFY_SPEED: u32 = 561;
/// Command: modify speed all (562).
pub const RBAC_PERM_COMMAND_MODIFY_SPEED_ALL: u32 = 562;
/// Command: modify speed backwalk (563).
pub const RBAC_PERM_COMMAND_MODIFY_SPEED_BACKWALK: u32 = 563;
/// Command: modify speed fly (564).
pub const RBAC_PERM_COMMAND_MODIFY_SPEED_FLY: u32 = 564;
/// Command: modify speed walk (565).
pub const RBAC_PERM_COMMAND_MODIFY_SPEED_WALK: u32 = 565;
/// Command: modify speed swim (566).
pub const RBAC_PERM_COMMAND_MODIFY_SPEED_SWIM: u32 = 566;
/// Command: modify spell (567).
pub const RBAC_PERM_COMMAND_MODIFY_SPELL: u32 = 567;
/// Command: modify standstate (568).
pub const RBAC_PERM_COMMAND_MODIFY_STANDSTATE: u32 = 568;
/// Command: modify talentpoints (569).
pub const RBAC_PERM_COMMAND_MODIFY_TALENTPOINTS: u32 = 569;
/// Command: npc add (571).
pub const RBAC_PERM_COMMAND_NPC_ADD: u32 = 571;
/// Command: npc add formation (572).
pub const RBAC_PERM_COMMAND_NPC_ADD_FORMATION: u32 = 572;
/// Command: npc add item (573).
pub const RBAC_PERM_COMMAND_NPC_ADD_ITEM: u32 = 573;
/// Command: npc add move (574).
pub const RBAC_PERM_COMMAND_NPC_ADD_MOVE: u32 = 574;
/// Command: npc add temp (575).
pub const RBAC_PERM_COMMAND_NPC_ADD_TEMP: u32 = 575;
/// Command: npc delete (576).
pub const RBAC_PERM_COMMAND_NPC_DELETE: u32 = 576;
/// Command: npc delete item (577).
pub const RBAC_PERM_COMMAND_NPC_DELETE_ITEM: u32 = 577;
/// Command: npc follow (578).
pub const RBAC_PERM_COMMAND_NPC_FOLLOW: u32 = 578;
/// Command: npc follow stop (579).
pub const RBAC_PERM_COMMAND_NPC_FOLLOW_STOP: u32 = 579;
/// Command: npc set (580).
pub const RBAC_PERM_COMMAND_NPC_SET: u32 = 580;
/// Command: npc set allowmove (581).
pub const RBAC_PERM_COMMAND_NPC_SET_ALLOWMOVE: u32 = 581;
/// Command: npc set entry (582).
pub const RBAC_PERM_COMMAND_NPC_SET_ENTRY: u32 = 582;
/// Command: npc set factionid (583).
pub const RBAC_PERM_COMMAND_NPC_SET_FACTIONID: u32 = 583;
/// Command: npc set flag (584).
pub const RBAC_PERM_COMMAND_NPC_SET_FLAG: u32 = 584;
/// Command: npc set level (585).
pub const RBAC_PERM_COMMAND_NPC_SET_LEVEL: u32 = 585;
/// Command: npc set link (586).
pub const RBAC_PERM_COMMAND_NPC_SET_LINK: u32 = 586;
/// Command: npc set model (587).
pub const RBAC_PERM_COMMAND_NPC_SET_MODEL: u32 = 587;
/// Command: npc set movetype (588).
pub const RBAC_PERM_COMMAND_NPC_SET_MOVETYPE: u32 = 588;
/// Command: npc set phase (589).
pub const RBAC_PERM_COMMAND_NPC_SET_PHASE: u32 = 589;
/// Command: npc set spawndist (590).
pub const RBAC_PERM_COMMAND_NPC_SET_SPAWNDIST: u32 = 590;
/// Command: npc set spawntime (591).
pub const RBAC_PERM_COMMAND_NPC_SET_SPAWNTIME: u32 = 591;
/// Command: npc set data (592).
pub const RBAC_PERM_COMMAND_NPC_SET_DATA: u32 = 592;
/// Command: npc info (593).
pub const RBAC_PERM_COMMAND_NPC_INFO: u32 = 593;
/// Command: npc near (594).
pub const RBAC_PERM_COMMAND_NPC_NEAR: u32 = 594;
/// Command: npc move (595).
pub const RBAC_PERM_COMMAND_NPC_MOVE: u32 = 595;
/// Command: npc playemote (596).
pub const RBAC_PERM_COMMAND_NPC_PLAYEMOTE: u32 = 596;
/// Command: npc say (597).
pub const RBAC_PERM_COMMAND_NPC_SAY: u32 = 597;
/// Command: npc textemote (598).
pub const RBAC_PERM_COMMAND_NPC_TEXTEMOTE: u32 = 598;
/// Command: npc whisper (599).
pub const RBAC_PERM_COMMAND_NPC_WHISPER: u32 = 599;
/// Command: npc yell (600).
pub const RBAC_PERM_COMMAND_NPC_YELL: u32 = 600;
/// Command: npc tame (601).
pub const RBAC_PERM_COMMAND_NPC_TAME: u32 = 601;
/// Command: quest (602).
pub const RBAC_PERM_COMMAND_QUEST: u32 = 602;
/// Command: quest add (603).
pub const RBAC_PERM_COMMAND_QUEST_ADD: u32 = 603;
/// Command: quest complete (604).
pub const RBAC_PERM_COMMAND_QUEST_COMPLETE: u32 = 604;
/// Command: quest remove (605).
pub const RBAC_PERM_COMMAND_QUEST_REMOVE: u32 = 605;
/// Command: quest reward (606).
pub const RBAC_PERM_COMMAND_QUEST_REWARD: u32 = 606;
/// Command: reload (607).
pub const RBAC_PERM_COMMAND_RELOAD: u32 = 607;
/// Command: reload access_requirement (608).
pub const RBAC_PERM_COMMAND_RELOAD_ACCESS_REQUIREMENT: u32 = 608;
/// Command: reload achievement_criteria_data (609).
pub const RBAC_PERM_COMMAND_RELOAD_ACHIEVEMENT_CRITERIA_DATA: u32 = 609;
/// Command: reload achievement_reward (610).
pub const RBAC_PERM_COMMAND_RELOAD_ACHIEVEMENT_REWARD: u32 = 610;
/// Command: reload all (611).
pub const RBAC_PERM_COMMAND_RELOAD_ALL: u32 = 611;
/// Command: reload all achievement (612).
pub const RBAC_PERM_COMMAND_RELOAD_ALL_ACHIEVEMENT: u32 = 612;
/// Command: reload all area (613).
pub const RBAC_PERM_COMMAND_RELOAD_ALL_AREA: u32 = 613;
/// Command: reload broadcast_text (614).
pub const RBAC_PERM_COMMAND_RELOAD_BROADCAST_TEXT: u32 = 614;
/// Command: reload all gossips (615).
pub const RBAC_PERM_COMMAND_RELOAD_ALL_GOSSIP: u32 = 615;
/// Command: reload all item (616).
pub const RBAC_PERM_COMMAND_RELOAD_ALL_ITEM: u32 = 616;
/// Command: reload all locales (617).
pub const RBAC_PERM_COMMAND_RELOAD_ALL_LOCALES: u32 = 617;
/// Command: reload all loot (618).
pub const RBAC_PERM_COMMAND_RELOAD_ALL_LOOT: u32 = 618;
/// Command: reload all npc (619).
pub const RBAC_PERM_COMMAND_RELOAD_ALL_NPC: u32 = 619;
/// Command: reload all quest (620).
pub const RBAC_PERM_COMMAND_RELOAD_ALL_QUEST: u32 = 620;
/// Command: reload all scripts (621).
pub const RBAC_PERM_COMMAND_RELOAD_ALL_SCRIPTS: u32 = 621;
/// Command: reload all spell (622).
pub const RBAC_PERM_COMMAND_RELOAD_ALL_SPELL: u32 = 622;
/// Command: reload areatrigger_involvedrelation (623).
pub const RBAC_PERM_COMMAND_RELOAD_AREATRIGGER_INVOLVEDRELATION: u32 = 623;
/// Command: reload areatrigger_tavern (624).
pub const RBAC_PERM_COMMAND_RELOAD_AREATRIGGER_TAVERN: u32 = 624;
/// Command: reload areatrigger_teleport (625).
pub const RBAC_PERM_COMMAND_RELOAD_AREATRIGGER_TELEPORT: u32 = 625;
/// Command: reload auctions (626).
pub const RBAC_PERM_COMMAND_RELOAD_AUCTIONS: u32 = 626;
/// Command: reload autobroadcast (627).
pub const RBAC_PERM_COMMAND_RELOAD_AUTOBROADCAST: u32 = 627;
/// Command: reload conditions (629).
pub const RBAC_PERM_COMMAND_RELOAD_CONDITIONS: u32 = 629;
/// Command: reload config (630).
pub const RBAC_PERM_COMMAND_RELOAD_CONFIG: u32 = 630;
/// Command: reload battleground_template (631).
pub const RBAC_PERM_COMMAND_RELOAD_BATTLEGROUND_TEMPLATE: u32 = 631;
/// Command: mutehistory (632).
pub const RBAC_PERM_COMMAND_MUTEHISTORY: u32 = 632;
/// Command: reload creature_linked_respawn (633).
pub const RBAC_PERM_COMMAND_RELOAD_CREATURE_LINKED_RESPAWN: u32 = 633;
/// Command: reload creature_loot_template (634).
pub const RBAC_PERM_COMMAND_RELOAD_CREATURE_LOOT_TEMPLATE: u32 = 634;
/// Command: reload creature_onkill_reputation (635).
pub const RBAC_PERM_COMMAND_RELOAD_CREATURE_ONKILL_REPUTATION: u32 = 635;
/// Command: reload creature_questender (636).
pub const RBAC_PERM_COMMAND_RELOAD_CREATURE_QUESTENDER: u32 = 636;
/// Command: reload creature_queststarter (637).
pub const RBAC_PERM_COMMAND_RELOAD_CREATURE_QUESTSTARTER: u32 = 637;
/// Command: reload creature_summon_groups (638).
pub const RBAC_PERM_COMMAND_RELOAD_CREATURE_SUMMON_GROUPS: u32 = 638;
/// Command: reload creature_template (639).
pub const RBAC_PERM_COMMAND_RELOAD_CREATURE_TEMPLATE: u32 = 639;
/// Command: reload creature_text (640).
pub const RBAC_PERM_COMMAND_RELOAD_CREATURE_TEXT: u32 = 640;
/// Command: reload disables (641).
pub const RBAC_PERM_COMMAND_RELOAD_DISABLES: u32 = 641;
/// Command: reload disenchant_loot_template (642).
pub const RBAC_PERM_COMMAND_RELOAD_DISENCHANT_LOOT_TEMPLATE: u32 = 642;
/// Command: reload event_scripts (643).
pub const RBAC_PERM_COMMAND_RELOAD_EVENT_SCRIPTS: u32 = 643;
/// Command: reload fishing_loot_template (644).
pub const RBAC_PERM_COMMAND_RELOAD_FISHING_LOOT_TEMPLATE: u32 = 644;
/// Command: reload graveyard_zone (645).
pub const RBAC_PERM_COMMAND_RELOAD_GRAVEYARD_ZONE: u32 = 645;
/// Command: reload game_tele (646).
pub const RBAC_PERM_COMMAND_RELOAD_GAME_TELE: u32 = 646;
/// Command: reload gameobject_questender (647).
pub const RBAC_PERM_COMMAND_RELOAD_GAMEOBJECT_QUESTENDER: u32 = 647;
/// Command: reload gameobject_quest_loot_template (648).
pub const RBAC_PERM_COMMAND_RELOAD_GAMEOBJECT_QUEST_LOOT_TEMPLATE: u32 = 648;
/// Command: reload gameobject_queststarter (649).
pub const RBAC_PERM_COMMAND_RELOAD_GAMEOBJECT_QUESTSTARTER: u32 = 649;
/// Command: reload gm_tickets (650).
pub const RBAC_PERM_COMMAND_RELOAD_GM_TICKETS: u32 = 650;
/// Command: reload gossip_menu (651).
pub const RBAC_PERM_COMMAND_RELOAD_GOSSIP_MENU: u32 = 651;
/// Command: reload gossip_menu_option (652).
pub const RBAC_PERM_COMMAND_RELOAD_GOSSIP_MENU_OPTION: u32 = 652;
/// Command: reload item_enchantment_template (653).
pub const RBAC_PERM_COMMAND_RELOAD_ITEM_ENCHANTMENT_TEMPLATE: u32 = 653;
/// Command: reload item_loot_template (654).
pub const RBAC_PERM_COMMAND_RELOAD_ITEM_LOOT_TEMPLATE: u32 = 654;
/// Command: reload item_set_names (655).
pub const RBAC_PERM_COMMAND_RELOAD_ITEM_SET_NAMES: u32 = 655;
/// Command: reload lfg_dungeon_rewards (656).
pub const RBAC_PERM_COMMAND_RELOAD_LFG_DUNGEON_REWARDS: u32 = 656;
/// Command: reload achievement_reward_locale (657).
pub const RBAC_PERM_COMMAND_RELOAD_ACHIEVEMENT_REWARD_LOCALE: u32 = 657;
/// Command: reload creature_template_locale (658).
pub const RBAC_PERM_COMMAND_RELOAD_CREATURE_TEMPLATE_LOCALE: u32 = 658;
/// Command: reload creature_text_locale (659).
pub const RBAC_PERM_COMMAND_RELOAD_CREATURE_TEXT_LOCALE: u32 = 659;
/// Command: reload gameobject_template_locale (660).
pub const RBAC_PERM_COMMAND_RELOAD_GAMEOBJECT_TEMPLATE_LOCALE: u32 = 660;
/// Command: reload gossip_menu_option_locale (661).
pub const RBAC_PERM_COMMAND_RELOAD_GOSSIP_MENU_OPTION_LOCALE: u32 = 661;
/// Command: reload item_template_locale (662).
pub const RBAC_PERM_COMMAND_RELOAD_ITEM_TEMPLATE_LOCALE: u32 = 662;
/// Command: reload item_set_name_locale (663).
pub const RBAC_PERM_COMMAND_RELOAD_ITEM_SET_NAME_LOCALE: u32 = 663;
/// Command: reload npc_text_locale (664).
pub const RBAC_PERM_COMMAND_RELOAD_NPC_TEXT_LOCALE: u32 = 664;
/// Command: reload page_text_locale (665).
pub const RBAC_PERM_COMMAND_RELOAD_PAGE_TEXT_LOCALE: u32 = 665;
/// Command: reload points_of_interest_locale (666).
pub const RBAC_PERM_COMMAND_RELOAD_POINTS_OF_INTEREST_LOCALE: u32 = 666;
/// Command: reload quest_template_locale (667).
pub const RBAC_PERM_COMMAND_RELOAD_QUEST_TEMPLATE_LOCALE: u32 = 667;
/// Command: reload mail_level_reward (668).
pub const RBAC_PERM_COMMAND_RELOAD_MAIL_LEVEL_REWARD: u32 = 668;
/// Command: reload mail_loot_template (669).
pub const RBAC_PERM_COMMAND_RELOAD_MAIL_LOOT_TEMPLATE: u32 = 669;
/// Command: reload milling_loot_template (670).
pub const RBAC_PERM_COMMAND_RELOAD_MILLING_LOOT_TEMPLATE: u32 = 670;
/// Command: reload npc_spellclick_spells (671).
pub const RBAC_PERM_COMMAND_RELOAD_NPC_SPELLCLICK_SPELLS: u32 = 671;
/// Command: reload trainer (672).
pub const RBAC_PERM_COMMAND_RELOAD_TRAINER: u32 = 672;
/// Command: reload npc_vendor (673).
pub const RBAC_PERM_COMMAND_RELOAD_NPC_VENDOR: u32 = 673;
/// Command: reload page_text (674).
pub const RBAC_PERM_COMMAND_RELOAD_PAGE_TEXT: u32 = 674;
/// Command: reload pickpocketing_loot_template (675).
pub const RBAC_PERM_COMMAND_RELOAD_PICKPOCKETING_LOOT_TEMPLATE: u32 = 675;
/// Command: reload points_of_interest (676).
pub const RBAC_PERM_COMMAND_RELOAD_POINTS_OF_INTEREST: u32 = 676;
/// Command: reload prospecting_loot_template (677).
pub const RBAC_PERM_COMMAND_RELOAD_PROSPECTING_LOOT_TEMPLATE: u32 = 677;
/// Command: reload quest_poi (678).
pub const RBAC_PERM_COMMAND_RELOAD_QUEST_POI: u32 = 678;
/// Command: reload quest_template (679).
pub const RBAC_PERM_COMMAND_RELOAD_QUEST_TEMPLATE: u32 = 679;
/// Command: reload rbac (680).
pub const RBAC_PERM_COMMAND_RELOAD_RBAC: u32 = 680;
/// Command: reload reference_loot_template (681).
pub const RBAC_PERM_COMMAND_RELOAD_REFERENCE_LOOT_TEMPLATE: u32 = 681;
/// Command: reload reserved_name (682).
pub const RBAC_PERM_COMMAND_RELOAD_RESERVED_NAME: u32 = 682;
/// Command: reload reputation_reward_rate (683).
pub const RBAC_PERM_COMMAND_RELOAD_REPUTATION_REWARD_RATE: u32 = 683;
/// Command: reload reputation_spillover_template (684).
pub const RBAC_PERM_COMMAND_RELOAD_SPILLOVER_TEMPLATE: u32 = 684;
/// Command: reload skill_discovery_template (685).
pub const RBAC_PERM_COMMAND_RELOAD_SKILL_DISCOVERY_TEMPLATE: u32 = 685;
/// Command: reload skill_extra_item_template (686).
pub const RBAC_PERM_COMMAND_RELOAD_SKILL_EXTRA_ITEM_TEMPLATE: u32 = 686;
/// Command: reload skill_fishing_base_level (687).
pub const RBAC_PERM_COMMAND_RELOAD_SKILL_FISHING_BASE_LEVEL: u32 = 687;
/// Command: reload skinning_loot_template (688).
pub const RBAC_PERM_COMMAND_RELOAD_SKINNING_LOOT_TEMPLATE: u32 = 688;
/// Command: reload smart_scripts (689).
pub const RBAC_PERM_COMMAND_RELOAD_SMART_SCRIPTS: u32 = 689;
/// Command: reload spell_required (690).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_REQUIRED: u32 = 690;
/// Command: reload spell_area (691).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_AREA: u32 = 691;
/// Command: reload spell_bonus_data (692).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_BONUS_DATA: u32 = 692;
/// Command: reload spell_group (693).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_GROUP: u32 = 693;
/// Command: reload spell_learn_spell (694).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_LEARN_SPELL: u32 = 694;
/// Command: reload spell_loot_template (695).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_LOOT_TEMPLATE: u32 = 695;
/// Command: reload spell_linked_spell (696).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_LINKED_SPELL: u32 = 696;
/// Command: reload spell_pet_auras (697).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_PET_AURAS: u32 = 697;
/// Command: character changeaccount (698).
pub const RBAC_PERM_COMMAND_CHARACTER_CHANGEACCOUNT: u32 = 698;
/// Command: reload spell_proc (699).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_PROC: u32 = 699;
/// Command: reload spell_target_position (701).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_TARGET_POSITION: u32 = 701;
/// Command: reload spell_threats (702).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_THREATS: u32 = 702;
/// Command: reload spell_group_stack_rules (703).
pub const RBAC_PERM_COMMAND_RELOAD_SPELL_GROUP_STACK_RULES: u32 = 703;
/// Command: reload acore_string (704).
pub const RBAC_PERM_COMMAND_RELOAD_ACORE_STRING: u32 = 704;
/// Command: reload waypoint_scripts (706).
pub const RBAC_PERM_COMMAND_RELOAD_WAYPOINT_SCRIPTS: u32 = 706;
/// Command: reload waypoint_data (707).
pub const RBAC_PERM_COMMAND_RELOAD_WAYPOINT_DATA: u32 = 707;
/// Command: reload vehicle_accessory (708).
pub const RBAC_PERM_COMMAND_RELOAD_VEHICLE_ACCESSORY: u32 = 708;
/// Command: reload vehicle_template_accessory (709).
pub const RBAC_PERM_COMMAND_RELOAD_VEHICLE_TEMPLATE_ACCESSORY: u32 = 709;
/// Command: reset (710).
pub const RBAC_PERM_COMMAND_RESET: u32 = 710;
/// Command: reset achievements (711).
pub const RBAC_PERM_COMMAND_RESET_ACHIEVEMENTS: u32 = 711;
/// Command: reset honor (712).
pub const RBAC_PERM_COMMAND_RESET_HONOR: u32 = 712;
/// Command: reset level (713).
pub const RBAC_PERM_COMMAND_RESET_LEVEL: u32 = 713;
/// Command: reset spells (714).
pub const RBAC_PERM_COMMAND_RESET_SPELLS: u32 = 714;
/// Command: reset stats (715).
pub const RBAC_PERM_COMMAND_RESET_STATS: u32 = 715;
/// Command: reset talents (716).
pub const RBAC_PERM_COMMAND_RESET_TALENTS: u32 = 716;
/// Command: reset all (717).
pub const RBAC_PERM_COMMAND_RESET_ALL: u32 = 717;
/// Command: server (718).
pub const RBAC_PERM_COMMAND_SERVER: u32 = 718;
/// Command: server corpses (719).
pub const RBAC_PERM_COMMAND_SERVER_CORPSES: u32 = 719;
/// Command: server exit (720).
pub const RBAC_PERM_COMMAND_SERVER_EXIT: u32 = 720;
/// Command: server idlerestart (721).
pub const RBAC_PERM_COMMAND_SERVER_IDLERESTART: u32 = 721;
/// Command: server idlerestart cancel (722).
pub const RBAC_PERM_COMMAND_SERVER_IDLERESTART_CANCEL: u32 = 722;
/// Command: server idleshutdown (723).
pub const RBAC_PERM_COMMAND_SERVER_IDLESHUTDOWN: u32 = 723;
/// Command: server idleshutdown cancel (724).
pub const RBAC_PERM_COMMAND_SERVER_IDLESHUTDOWN_CANCEL: u32 = 724;
/// Command: server info (725).
pub const RBAC_PERM_COMMAND_SERVER_INFO: u32 = 725;
/// Command: server plimit (726).
pub const RBAC_PERM_COMMAND_SERVER_PLIMIT: u32 = 726;
/// Command: server restart (727).
pub const RBAC_PERM_COMMAND_SERVER_RESTART: u32 = 727;
/// Command: server restart cancel (728).
pub const RBAC_PERM_COMMAND_SERVER_RESTART_CANCEL: u32 = 728;
/// Command: server set (729).
pub const RBAC_PERM_COMMAND_SERVER_SET: u32 = 729;
/// Command: server set closed (730).
pub const RBAC_PERM_COMMAND_SERVER_SET_CLOSED: u32 = 730;
/// Command: server set difftime (731).
pub const RBAC_PERM_COMMAND_SERVER_SET_DIFFTIME: u32 = 731;
/// Command: server set loglevel (732).
pub const RBAC_PERM_COMMAND_SERVER_SET_LOGLEVEL: u32 = 732;
/// Command: server set motd (733).
pub const RBAC_PERM_COMMAND_SERVER_SET_MOTD: u32 = 733;
/// Command: server shutdown (734).
pub const RBAC_PERM_COMMAND_SERVER_SHUTDOWN: u32 = 734;
/// Command: server shutdown cancel (735).
pub const RBAC_PERM_COMMAND_SERVER_SHUTDOWN_CANCEL: u32 = 735;
/// Command: server motd (736).
pub const RBAC_PERM_COMMAND_SERVER_MOTD: u32 = 736;
/// Command: tele (737).
pub const RBAC_PERM_COMMAND_TELE: u32 = 737;
/// Command: tele add (738).
pub const RBAC_PERM_COMMAND_TELE_ADD: u32 = 738;
/// Command: tele del (739).
pub const RBAC_PERM_COMMAND_TELE_DEL: u32 = 739;
/// Command: tele name (740).
pub const RBAC_PERM_COMMAND_TELE_NAME: u32 = 740;
/// Command: tele group (741).
pub const RBAC_PERM_COMMAND_TELE_GROUP: u32 = 741;
/// Command: ticket (742).
pub const RBAC_PERM_COMMAND_TICKET: u32 = 742;
/// Command: ticket assign (743).
pub const RBAC_PERM_COMMAND_TICKET_ASSIGN: u32 = 743;
/// Command: ticket close (744).
pub const RBAC_PERM_COMMAND_TICKET_CLOSE: u32 = 744;
/// Command: ticket closedlist (745).
pub const RBAC_PERM_COMMAND_TICKET_CLOSEDLIST: u32 = 745;
/// Command: ticket comment (746).
pub const RBAC_PERM_COMMAND_TICKET_COMMENT: u32 = 746;
/// Command: ticket complete (747).
pub const RBAC_PERM_COMMAND_TICKET_COMPLETE: u32 = 747;
/// Command: ticket delete (748).
pub const RBAC_PERM_COMMAND_TICKET_DELETE: u32 = 748;
/// Command: ticket escalate (749).
pub const RBAC_PERM_COMMAND_TICKET_ESCALATE: u32 = 749;
/// Command: ticket escalatedlist (750).
pub const RBAC_PERM_COMMAND_TICKET_ESCALATEDLIST: u32 = 750;
/// Command: ticket list (751).
pub const RBAC_PERM_COMMAND_TICKET_LIST: u32 = 751;
/// Command: ticket onlinelist (752).
pub const RBAC_PERM_COMMAND_TICKET_ONLINELIST: u32 = 752;
/// Command: ticket reset (753).
pub const RBAC_PERM_COMMAND_TICKET_RESET: u32 = 753;
/// Command: ticket response (754).
pub const RBAC_PERM_COMMAND_TICKET_RESPONSE: u32 = 754;
/// Command: ticket response append (755).
pub const RBAC_PERM_COMMAND_TICKET_RESPONSE_APPEND: u32 = 755;
/// Command: ticket response appendln (756).
pub const RBAC_PERM_COMMAND_TICKET_RESPONSE_APPENDLN: u32 = 756;
/// Command: ticket togglesystem (757).
pub const RBAC_PERM_COMMAND_TICKET_TOGGLESYSTEM: u32 = 757;
/// Command: ticket unassign (758).
pub const RBAC_PERM_COMMAND_TICKET_UNASSIGN: u32 = 758;
/// Command: ticket viewid (759).
pub const RBAC_PERM_COMMAND_TICKET_VIEWID: u32 = 759;
/// Command: ticket viewname (760).
pub const RBAC_PERM_COMMAND_TICKET_VIEWNAME: u32 = 760;
/// Command: titles add (762).
pub const RBAC_PERM_COMMAND_TITLES_ADD: u32 = 762;
/// Command: titles current (763).
pub const RBAC_PERM_COMMAND_TITLES_CURRENT: u32 = 763;
/// Command: titles remove (764).
pub const RBAC_PERM_COMMAND_TITLES_REMOVE: u32 = 764;
/// Command: titles set mask (766).
pub const RBAC_PERM_COMMAND_TITLES_SET_MASK: u32 = 766;
/// Command: wp (767).
pub const RBAC_PERM_COMMAND_WP: u32 = 767;
/// Command: wp add (768).
pub const RBAC_PERM_COMMAND_WP_ADD: u32 = 768;
/// Command: wp event (769).
pub const RBAC_PERM_COMMAND_WP_EVENT: u32 = 769;
/// Command: wp load (770).
pub const RBAC_PERM_COMMAND_WP_LOAD: u32 = 770;
/// Command: wp modify (771).
pub const RBAC_PERM_COMMAND_WP_MODIFY: u32 = 771;
/// Command: wp unload (772).
pub const RBAC_PERM_COMMAND_WP_UNLOAD: u32 = 772;
/// Command: wp reload (773).
pub const RBAC_PERM_COMMAND_WP_RELOAD: u32 = 773;
/// Command: wp show (774).
pub const RBAC_PERM_COMMAND_WP_SHOW: u32 = 774;
/// Command: mailbox (777).
pub const RBAC_PERM_COMMAND_MAILBOX: u32 = 777;
/// Command: ahbot items (779).
pub const RBAC_PERM_COMMAND_AHBOT_ITEMS: u32 = 779;
/// Command: ahbot items gray (780).
pub const RBAC_PERM_COMMAND_AHBOT_ITEMS_GRAY: u32 = 780;
/// Command: ahbot items white (781).
pub const RBAC_PERM_COMMAND_AHBOT_ITEMS_WHITE: u32 = 781;
/// Command: ahbot items green (782).
pub const RBAC_PERM_COMMAND_AHBOT_ITEMS_GREEN: u32 = 782;
/// Command: ahbot items blue (783).
pub const RBAC_PERM_COMMAND_AHBOT_ITEMS_BLUE: u32 = 783;
/// Command: ahbot items purple (784).
pub const RBAC_PERM_COMMAND_AHBOT_ITEMS_PURPLE: u32 = 784;
/// Command: ahbot items orange (785).
pub const RBAC_PERM_COMMAND_AHBOT_ITEMS_ORANGE: u32 = 785;
/// Command: ahbot items yellow (786).
pub const RBAC_PERM_COMMAND_AHBOT_ITEMS_YELLOW: u32 = 786;
/// Command: ahbot ratio (787).
pub const RBAC_PERM_COMMAND_AHBOT_RATIO: u32 = 787;
/// Command: ahbot ratio alliance (788).
pub const RBAC_PERM_COMMAND_AHBOT_RATIO_ALLIANCE: u32 = 788;
/// Command: ahbot ratio horde (789).
pub const RBAC_PERM_COMMAND_AHBOT_RATIO_HORDE: u32 = 789;
/// Command: ahbot ratio neutral (790).
pub const RBAC_PERM_COMMAND_AHBOT_RATIO_NEUTRAL: u32 = 790;
/// Command: ahbot rebuild (791).
pub const RBAC_PERM_COMMAND_AHBOT_REBUILD: u32 = 791;
/// Command: ahbot reload (792).
pub const RBAC_PERM_COMMAND_AHBOT_RELOAD: u32 = 792;
/// Command: ahbot status (793).
pub const RBAC_PERM_COMMAND_AHBOT_STATUS: u32 = 793;
/// Command: guild info (794).
pub const RBAC_PERM_COMMAND_GUILD_INFO: u32 = 794;
/// Command: instance setbossstate (795).
pub const RBAC_PERM_COMMAND_INSTANCE_SET_BOSS_STATE: u32 = 795;
/// Command: instance getbossstate (796).
pub const RBAC_PERM_COMMAND_INSTANCE_GET_BOSS_STATE: u32 = 796;
/// Command: pvpstats (797).
pub const RBAC_PERM_COMMAND_PVPSTATS: u32 = 797;
/// Command: modify xp (798).
pub const RBAC_PERM_COMMAND_MODIFY_XP: u32 = 798;
/// Command: npc evade (837).
pub const RBAC_PERM_COMMAND_NPC_EVADE: u32 = 837;
/// Command: pet level (838).
pub const RBAC_PERM_COMMAND_PET_LEVEL: u32 = 838;
/// Command: server shutdown force (839).
pub const RBAC_PERM_COMMAND_SERVER_SHUTDOWN_FORCE: u32 = 839;
/// Command: server restart force (840).
pub const RBAC_PERM_COMMAND_SERVER_RESTART_FORCE: u32 = 840;
/// Command: neargraveyard (841).
pub const RBAC_PERM_COMMAND_NEARGRAVEYARD: u32 = 841;
/// Command: reload quest_greeting (843).
pub const RBAC_PERM_COMMAND_RELOAD_QUEST_GREETING: u32 = 843;
/// Command: npc spawngroup (856).
pub const RBAC_PERM_COMMAND_NPC_SPAWNGROUP: u32 = 856;
/// Command: npc despawngroup (857).
pub const RBAC_PERM_COMMAND_NPC_DESPAWNGROUP: u32 = 857;
/// Command: gobject spawngroup (858).
pub const RBAC_PERM_COMMAND_GOBJECT_SPAWNGROUP: u32 = 858;
/// Command: gobject despawngroup (859).
pub const RBAC_PERM_COMMAND_GOBJECT_DESPAWNGROUP: u32 = 859;
/// Command: list respawns (860).
pub const RBAC_PERM_COMMAND_LIST_RESPAWNS: u32 = 860;
/// Command: group set (861).
pub const RBAC_PERM_COMMAND_GROUP_SET: u32 = 861;
/// Command: group set assistant (862).
pub const RBAC_PERM_COMMAND_GROUP_ASSISTANT: u32 = 862;
/// Command: group set maintank (863).
pub const RBAC_PERM_COMMAND_GROUP_MAINTANK: u32 = 863;
/// Command: group set mainassist (864).
pub const RBAC_PERM_COMMAND_GROUP_MAINASSIST: u32 = 864;
/// Command: group revive (868).
pub const RBAC_PERM_COMMAND_GROUP_REVIVE: u32 = 868;
/// Command: npc showloot (865).
pub const RBAC_PERM_COMMAND_NPC_SHOWLOOT: u32 = 865;
/// Command: list spawnpoints (866).
pub const RBAC_PERM_COMMAND_LIST_SPAWNPOINTS: u32 = 866;
/// Command: reload quest_greeting_locale (867).
pub const RBAC_PERM_COMMAND_RELOAD_QUEST_GREETING_LOCALE: u32 = 867;
/// Command: server debug (872).
pub const RBAC_PERM_COMMAND_SERVER_DEBUG: u32 = 872;
/// Command: reload creature_movement_override (873).
pub const RBAC_PERM_COMMAND_RELOAD_CREATURE_MOVEMENT_OVERRIDE: u32 = 873;
/// Command: settings announcer (874).
pub const RBAC_PERM_COMMAND_SETTINGS_ANNOUNCER: u32 = 874;
/// Command: lookup map id (875).
pub const RBAC_PERM_COMMAND_LOOKUP_MAP_ID: u32 = 875;
/// Command: lookup item id (876).
pub const RBAC_PERM_COMMAND_LOOKUP_ITEM_ID: u32 = 876;
/// Command: lookup quest id (877).
pub const RBAC_PERM_COMMAND_LOOKUP_QUEST_ID: u32 = 877;
/// Command: pdump copy (880).
pub const RBAC_PERM_COMMAND_PDUMP_COPY: u32 = 880;
/// Command: reload vehicle_template (881).
pub const RBAC_PERM_COMMAND_RELOAD_VEHICLE_TEMPLATE: u32 = 881;
/// Command: bg start (884).
pub const RBAC_PERM_COMMAND_BG_START: u32 = 884;
/// Command: bg stop (885).
pub const RBAC_PERM_COMMAND_BG_STOP: u32 = 885;
/// Command: item restore (886).
pub const RBAC_PERM_COMMAND_ITEM_RESTORE: u32 = 886;
/// Command: item restore list (887).
pub const RBAC_PERM_COMMAND_ITEM_RESTORE_LIST: u32 = 887;
/// Command: item refund (888).
pub const RBAC_PERM_COMMAND_ITEM_REFUND: u32 = 888;
/// Command: commentator (889).
pub const RBAC_PERM_COMMAND_COMMENTATOR: u32 = 889;
/// Command: skirmish (890).
pub const RBAC_PERM_COMMAND_SKIRMISH: u32 = 890;
/// Command: string (891).
pub const RBAC_PERM_COMMAND_STRING: u32 = 891;
/// Command: opendoor (892).
pub const RBAC_PERM_COMMAND_OPENDOOR: u32 = 892;
/// Command: beastmaster (893).
pub const RBAC_PERM_COMMAND_BEASTMASTER: u32 = 893;
/// Command: packetlog (894).
pub const RBAC_PERM_COMMAND_PACKETLOG: u32 = 894;
/// Command: aura stack (895).
pub const RBAC_PERM_COMMAND_AURA_STACK: u32 = 895;
/// Command: respawn all (896).
pub const RBAC_PERM_COMMAND_RESPAWN_ALL: u32 = 896;
/// Command: gear repair (897).
pub const RBAC_PERM_COMMAND_GEAR_REPAIR: u32 = 897;
/// Command: gear stats (898).
pub const RBAC_PERM_COMMAND_GEAR_STATS: u32 = 898;
/// Command: spect (899).
pub const RBAC_PERM_COMMAND_SPECT: u32 = 899;
/// Command: spect version (900).
pub const RBAC_PERM_COMMAND_SPECT_VERSION: u32 = 900;
/// Command: spect reset (901).
pub const RBAC_PERM_COMMAND_SPECT_RESET: u32 = 901;
/// Command: spect spectate (902).
pub const RBAC_PERM_COMMAND_SPECT_SPECTATE: u32 = 902;
/// Command: spect watch (903).
pub const RBAC_PERM_COMMAND_SPECT_WATCH: u32 = 903;
/// Command: spect leave (904).
pub const RBAC_PERM_COMMAND_SPECT_LEAVE: u32 = 904;
/// Command: arena season state (905).
pub const RBAC_PERM_COMMAND_ARENA_SEASON: u32 = 905;
/// Command: arena season reward (906).
pub const RBAC_PERM_COMMAND_ARENA_SEASON_REWARD: u32 = 906;
/// Command: arena season deleteteams (907).
pub const RBAC_PERM_COMMAND_ARENA_SEASON_DELETETEAMS: u32 = 907;
/// Command: arena season start (908).
pub const RBAC_PERM_COMMAND_ARENA_SEASON_START: u32 = 908;
/// Command: character check bank (909).
pub const RBAC_PERM_COMMAND_CHARACTER_CHECK_BANK: u32 = 909;
/// Command: character check bag (910).
pub const RBAC_PERM_COMMAND_CHARACTER_CHECK_BAG: u32 = 910;
/// Command: character check profession (911).
pub const RBAC_PERM_COMMAND_CHARACTER_CHECK_PROFESSION: u32 = 911;
/// Command: gobject load (912).
pub const RBAC_PERM_COMMAND_GOBJECT_LOAD: u32 = 912;
/// Command: bf queue (913).
pub const RBAC_PERM_COMMAND_BF_QUEUE: u32 = 913;
/// Command: pet list (914).
pub const RBAC_PERM_COMMAND_PET_LIST: u32 = 914;
/// Command: pet delete (915).
pub const RBAC_PERM_COMMAND_PET_DELETE: u32 = 915;
/// Command: respawn creature guid (916).
pub const RBAC_PERM_COMMAND_RESPAWN_CREATURE_GUID: u32 = 916;
/// Command: respawn gameobject guid (917).
pub const RBAC_PERM_COMMAND_RESPAWN_GAMEOBJECT_GUID: u32 = 917;
/// Command: respawn creature entry (918).
pub const RBAC_PERM_COMMAND_RESPAWN_CREATURE_ENTRY: u32 = 918;
/// Command: respawn gameobject entry (919).
pub const RBAC_PERM_COMMAND_RESPAWN_GAMEOBJECT_ENTRY: u32 = 919;
/// Command: debug info (920).
pub const RBAC_PERM_COMMAND_DEBUG_INFO: u32 = 920;
/// Command: debug cosmetic (921).
pub const RBAC_PERM_COMMAND_DEBUG_COSMETIC: u32 = 921;
/// Command: pet rename (922).
pub const RBAC_PERM_COMMAND_PET_RENAME: u32 = 922;
/// Command: chatfilter list (923).
pub const RBAC_PERM_COMMAND_CHATFILTER_LIST: u32 = 923;
/// Command: chatfilter add (924).
pub const RBAC_PERM_COMMAND_CHATFILTER_ADD: u32 = 924;
/// Command: chatfilter remove (925).
pub const RBAC_PERM_COMMAND_CHATFILTER_REMOVE: u32 = 925;
/// Command: autobroadcast list (926).
pub const RBAC_PERM_COMMAND_AUTOBROADCAST_LIST: u32 = 926;
/// Command: autobroadcast add (927).
pub const RBAC_PERM_COMMAND_AUTOBROADCAST_ADD: u32 = 927;
/// Command: autobroadcast locale (928).
pub const RBAC_PERM_COMMAND_AUTOBROADCAST_LOCALE: u32 = 928;
/// Command: autobroadcast remove (929).
pub const RBAC_PERM_COMMAND_AUTOBROADCAST_REMOVE: u32 = 929;
/// Command: mail list (930).
pub const RBAC_PERM_COMMAND_MAIL_LIST: u32 = 930;
/// Command: mail return (931).
pub const RBAC_PERM_COMMAND_MAIL_RETURN: u32 = 931;
/// Command: npc load (932).
pub const RBAC_PERM_COMMAND_NPC_LOAD: u32 = 932;
/// Command: pool info (933).
pub const RBAC_PERM_COMMAND_POOL_INFO: u32 = 933;
/// Command: pool lookup (934).
pub const RBAC_PERM_COMMAND_POOL_LOOKUP: u32 = 934;
/// Command: spellinfo attributes (935).
pub const RBAC_PERM_COMMAND_SPELLINFO_ATTRIBUTES: u32 = 935;
/// Command: spellinfo effects (936).
pub const RBAC_PERM_COMMAND_SPELLINFO_EFFECTS: u32 = 936;
/// Command: spellinfo targets (937).
pub const RBAC_PERM_COMMAND_SPELLINFO_TARGETS: u32 = 937;
/// Command: spellinfo all (938).
pub const RBAC_PERM_COMMAND_SPELLINFO_ALL: u32 = 938;
/// Command: server set security (939).
pub const RBAC_PERM_COMMAND_SERVER_SET_SECURITY: u32 = 939;
/// Command: group invites (940).
pub const RBAC_PERM_COMMAND_GROUP_INVITES: u32 = 940;
/// Command: account flag (941).
pub const RBAC_PERM_COMMAND_ACCOUNT_FLAG: u32 = 941;
/// Command: account flag list (942).
pub const RBAC_PERM_COMMAND_ACCOUNT_FLAG_LIST: u32 = 942;
/// Command: account flag add (943).
pub const RBAC_PERM_COMMAND_ACCOUNT_FLAG_ADD: u32 = 943;
/// Command: account flag remove (944).
pub const RBAC_PERM_COMMAND_ACCOUNT_FLAG_REMOVE: u32 = 944;
/// Command: account info (945).
pub const RBAC_PERM_COMMAND_ACCOUNT_INFO: u32 = 945;
// custom permissions 1000+

/// What a grant, a denial or a revocation came to (`RBACCommandResult`, `RBAC.h`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RBACCommandResult {
    /// `RBAC_OK`.
    Ok,
    /// `RBAC_CANT_ADD_ALREADY_ADDED`.
    CantAddAlreadyAdded,
    /// `RBAC_CANT_REVOKE_NOT_IN_LIST`.
    CantRevokeNotInList,
    /// `RBAC_IN_GRANTED_LIST`.
    InGrantedList,
    /// `RBAC_IN_DENIED_LIST`.
    InDeniedList,
    /// `RBAC_ID_DOES_NOT_EXISTS`.
    IdDoesNotExists,
}

/// A set of permission ids, ordered as AzerothCore's `std::set<uint32>` is (`RBACPermissionContainer`).
pub type RBACPermissionContainer = BTreeSet<u32>;

/// One permission: its id, its name, and the permissions it grants with it (`RBACPermission`,
/// `RBAC.h`). A role is a permission whose links are what the role holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RBACPermission {
    id: u32,
    name: String,
    perms: RBACPermissionContainer,
}

impl RBACPermission {
    /// A permission with no links yet.
    pub fn new(id: u32, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            perms: RBACPermissionContainer::new(),
        }
    }

    /// `GetName`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// `GetId`.
    pub fn id(&self) -> u32 {
        self.id
    }

    /// `GetLinkedPermissions`.
    pub fn linked_permissions(&self) -> &RBACPermissionContainer {
        &self.perms
    }

    /// `AddLinkedPermission`.
    pub fn add_linked_permission(&mut self, id: u32) {
        self.perms.insert(id);
    }

    /// `RemoveLinkedPermission`.
    pub fn remove_linked_permission(&mut self, id: u32) {
        self.perms.remove(&id);
    }
}

/// What AzerothCore's `RBACData` asks `sAccountMgr` for: the permission list and each level's defaults.
/// `AccountMgr` (`AccountMgr.rs`) is the one implementation; a test builds its own.
pub trait PermissionSource {
    /// `AccountMgr::GetRBACPermission`.
    fn rbac_permission(&self, permission_id: u32) -> Option<&RBACPermission>;
    /// `AccountMgr::GetRBACDefaultPermissions`.
    fn rbac_default_permissions(&self, sec_level: u8) -> RBACPermissionContainer;
}

/// Where an account's own grants and denials are kept (`LOGIN_SEL_RBAC_ACCOUNT_PERMISSIONS`,
/// `LOGIN_INS_RBAC_ACCOUNT_PERMISSION`, `LOGIN_DEL_RBAC_ACCOUNT_PERMISSION`). The login database is the
/// one implementation (`AccountMgr.rs`); a test keeps them in memory.
pub trait AccountPermissionStore {
    /// The account's rows that affect `realm_id`, as `(permissionId, granted)`, in
    /// `ORDER BY permissionId, realmId` order.
    fn load(&self, account_id: u32, realm_id: i32) -> Result<Vec<(u32, bool)>, String>;
    /// Write a grant or a denial (`SavePermission`).
    fn save(
        &self,
        account_id: u32,
        permission_id: u32,
        granted: bool,
        realm_id: i32,
    ) -> Result<(), String>;
    /// Remove a grant or a denial (`RevokePermission`).
    fn delete(&self, account_id: u32, permission_id: u32, realm_id: i32) -> Result<(), String>;
}

/// An account's permissions: what it was granted and denied, and the set they come to (`RBACData`,
/// `RBAC.h`, `RBAC.cpp`). The set is the granted permissions, expanded through their links, less the
/// denied permissions, expanded the same way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RBACData {
    id: u32,
    name: String,
    realm_id: i32,
    sec_level: u8,
    granted_perms: RBACPermissionContainer,
    denied_perms: RBACPermissionContainer,
    global_perms: RBACPermissionContainer,
}

impl RBACData {
    /// An account's data, empty until loaded (`RBACData(id, name, realmId, secLevel = 255)`).
    pub fn new(id: u32, name: impl Into<String>, realm_id: i32, sec_level: u8) -> Self {
        Self {
            id,
            name: name.into(),
            realm_id,
            sec_level,
            granted_perms: RBACPermissionContainer::new(),
            denied_perms: RBACPermissionContainer::new(),
            global_perms: RBACPermissionContainer::new(),
        }
    }

    /// `GetName`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// `GetId`.
    pub fn id(&self) -> u32 {
        self.id
    }

    /// `HasPermission`: whether the calculated set holds it.
    pub fn has_permission(&self, permission: u32) -> bool {
        self.global_perms.contains(&permission)
    }

    /// `GetPermissions`: the calculated set.
    pub fn permissions(&self) -> &RBACPermissionContainer {
        &self.global_perms
    }

    /// `GetGrantedPermissions`.
    pub fn granted_permissions(&self) -> &RBACPermissionContainer {
        &self.granted_perms
    }

    /// `GetDeniedPermissions`.
    pub fn denied_permissions(&self) -> &RBACPermissionContainer {
        &self.denied_perms
    }

    /// `GetSecurityLevel`.
    pub fn security_level(&self) -> u8 {
        self.sec_level
    }

    /// `GetRealmId`.
    pub fn realm_id(&self) -> i32 {
        self.realm_id
    }

    /// `GrantPermission` (`RBAC.cpp:44-85`). A `realm_id` of 0 is a grant read while loading, which is
    /// not written back; any other realm writes it and recalculates.
    pub fn grant_permission(
        &mut self,
        source: &dyn PermissionSource,
        store: &dyn AccountPermissionStore,
        permission_id: u32,
        realm_id: i32,
    ) -> RBACCommandResult {
        if source.rbac_permission(permission_id).is_none() {
            return RBACCommandResult::IdDoesNotExists;
        }
        if self.has_denied_permission(permission_id) {
            return RBACCommandResult::InDeniedList;
        }
        if self.has_granted_permission(permission_id) {
            return RBACCommandResult::CantAddAlreadyAdded;
        }
        self.granted_perms.insert(permission_id);
        if realm_id != 0 {
            let _ = store.save(self.id, permission_id, true, realm_id);
            self.calculate_new_permissions(source);
        }
        RBACCommandResult::Ok
    }

    /// `DenyPermission` (`RBAC.cpp:87-128`).
    pub fn deny_permission(
        &mut self,
        source: &dyn PermissionSource,
        store: &dyn AccountPermissionStore,
        permission_id: u32,
        realm_id: i32,
    ) -> RBACCommandResult {
        if source.rbac_permission(permission_id).is_none() {
            return RBACCommandResult::IdDoesNotExists;
        }
        if self.has_granted_permission(permission_id) {
            return RBACCommandResult::InGrantedList;
        }
        if self.has_denied_permission(permission_id) {
            return RBACCommandResult::CantAddAlreadyAdded;
        }
        self.denied_perms.insert(permission_id);
        if realm_id != 0 {
            let _ = store.save(self.id, permission_id, false, realm_id);
            self.calculate_new_permissions(source);
        }
        RBACCommandResult::Ok
    }

    /// `RevokePermission` (`RBAC.cpp:140-169`).
    pub fn revoke_permission(
        &mut self,
        source: &dyn PermissionSource,
        store: &dyn AccountPermissionStore,
        permission_id: u32,
        realm_id: i32,
    ) -> RBACCommandResult {
        if !self.has_granted_permission(permission_id) && !self.has_denied_permission(permission_id)
        {
            return RBACCommandResult::CantRevokeNotInList;
        }
        self.granted_perms.remove(&permission_id);
        self.denied_perms.remove(&permission_id);
        if realm_id != 0 {
            let _ = store.delete(self.id, permission_id, realm_id);
            self.calculate_new_permissions(source);
        }
        RBACCommandResult::Ok
    }

    /// `LoadFromDB` and `LoadFromDBCallback` (`RBAC.cpp:171-212`): the account's own rows for this
    /// realm, then its level's default permissions, then the calculation.
    pub fn load_from_db(
        &mut self,
        source: &dyn PermissionSource,
        store: &dyn AccountPermissionStore,
    ) -> Result<(), String> {
        self.clear_data();
        let rows = store.load(self.id, self.realm_id)?;
        for (permission, granted) in rows {
            if granted {
                self.grant_permission(source, store, permission, 0);
            } else {
                self.deny_permission(source, store, permission, 0);
            }
        }
        for permission in source.rbac_default_permissions(self.sec_level) {
            self.grant_permission(source, store, permission, 0);
        }
        self.calculate_new_permissions(source);
        Ok(())
    }

    /// `SetSecurityLevel`: a new level, and the data loaded again for it.
    pub fn set_security_level(
        &mut self,
        source: &dyn PermissionSource,
        store: &dyn AccountPermissionStore,
        id: u8,
    ) -> Result<(), String> {
        self.sec_level = id;
        self.load_from_db(source, store)
    }

    /// `CalculateNewPermissions` (`RBAC.cpp:214-224`).
    fn calculate_new_permissions(&mut self, source: &dyn PermissionSource) {
        self.global_perms = expand_permissions(source, &self.granted_perms);
        let revoked = expand_permissions(source, &self.denied_perms);
        for permission in &revoked {
            self.global_perms.remove(permission);
        }
    }

    /// `ClearData`.
    fn clear_data(&mut self) {
        self.granted_perms.clear();
        self.denied_perms.clear();
        self.global_perms.clear();
    }

    /// `HasGrantedPermission`.
    fn has_granted_permission(&self, permission_id: u32) -> bool {
        self.granted_perms.contains(&permission_id)
    }

    /// `HasDeniedPermission`.
    fn has_denied_permission(&self, permission_id: u32) -> bool {
        self.denied_perms.contains(&permission_id)
    }
}

/// `ExpandPermissions` (`RBAC.cpp:238-266`): a set and everything its links reach. An id with no
/// permission is dropped, as it is there.
pub fn expand_permissions(
    source: &dyn PermissionSource,
    permissions: &RBACPermissionContainer,
) -> RBACPermissionContainer {
    let mut to_check = permissions.clone();
    let mut expanded = RBACPermissionContainer::new();
    while let Some(permission_id) = to_check.pop_first() {
        let Some(permission) = source.rbac_permission(permission_id) else {
            continue;
        };
        expanded.insert(permission_id);
        for linked in permission.linked_permissions() {
            if !expanded.contains(linked) {
                to_check.insert(*linked);
            }
        }
    }
    expanded
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    /// AzerothCore's shape in miniature: level 2 is given 193, 193 links the game master role 197,
    /// which links a command and the moderator role 198, which links another.
    pub(crate) struct Source {
        pub(crate) permissions: BTreeMap<u32, RBACPermission>,
        pub(crate) defaults: BTreeMap<u8, RBACPermissionContainer>,
    }

    impl PermissionSource for Source {
        fn rbac_permission(&self, permission_id: u32) -> Option<&RBACPermission> {
            self.permissions.get(&permission_id)
        }
        fn rbac_default_permissions(&self, sec_level: u8) -> RBACPermissionContainer {
            self.defaults.get(&sec_level).cloned().unwrap_or_default()
        }
    }

    pub(crate) fn source() -> Source {
        let mut permissions = BTreeMap::new();
        let mut add = |id: u32, links: &[u32]| {
            let mut permission = RBACPermission::new(id, format!("permission {id}"));
            for link in links {
                permission.add_linked_permission(*link);
            }
            permissions.insert(id, permission);
        };
        add(193, &[197]);
        add(195, &[199]);
        add(197, &[198, RBAC_PERM_COMMAND_MODIFY_HP]);
        add(198, &[RBAC_PERM_COMMAND_SERVER_INFO]);
        add(199, &[]);
        add(RBAC_PERM_COMMAND_MODIFY_HP, &[]);
        add(RBAC_PERM_COMMAND_SERVER_INFO, &[]);
        let mut defaults = BTreeMap::new();
        defaults.insert(2, [193].into_iter().collect());
        defaults.insert(0, [195].into_iter().collect());
        Source {
            permissions,
            defaults,
        }
    }

    /// Rows kept in memory, as `(account, permission, realm) -> granted`.
    #[derive(Default)]
    pub(crate) struct Store(pub(crate) RefCell<BTreeMap<(u32, u32, i32), bool>>);

    impl AccountPermissionStore for Store {
        fn load(&self, account_id: u32, realm_id: i32) -> Result<Vec<(u32, bool)>, String> {
            Ok(self
                .0
                .borrow()
                .iter()
                .filter(|((account, _, realm), _)| {
                    *account == account_id && (*realm == realm_id || *realm == -1)
                })
                .map(|((_, permission, _), granted)| (*permission, *granted))
                .collect())
        }
        fn save(
            &self,
            account_id: u32,
            permission_id: u32,
            granted: bool,
            realm_id: i32,
        ) -> Result<(), String> {
            self.0
                .borrow_mut()
                .insert((account_id, permission_id, realm_id), granted);
            Ok(())
        }
        fn delete(&self, account_id: u32, permission_id: u32, realm_id: i32) -> Result<(), String> {
            self.0
                .borrow_mut()
                .retain(|(account, permission, realm), _| {
                    !(*account == account_id
                        && *permission == permission_id
                        && (*realm == realm_id || *realm == -1))
                });
            Ok(())
        }
    }

    #[test]
    fn a_level_is_given_its_role_and_everything_the_role_links() {
        let (source, store) = (source(), Store::default());
        let mut data = RBACData::new(1, "gm", 2, 2);
        data.load_from_db(&source, &store).unwrap();
        assert!(data.has_permission(RBAC_PERM_COMMAND_MODIFY_HP));
        assert!(data.has_permission(RBAC_PERM_COMMAND_SERVER_INFO));
        assert!(data.has_permission(197));
        let mut player = RBACData::new(2, "player", 2, 0);
        player.load_from_db(&source, &store).unwrap();
        assert!(!player.has_permission(RBAC_PERM_COMMAND_MODIFY_HP));
        assert!(player.has_permission(199));
    }

    #[test]
    fn a_denial_takes_away_what_it_reaches_and_is_written() {
        let (source, store) = (source(), Store::default());
        let mut data = RBACData::new(1, "gm", 2, 2);
        data.load_from_db(&source, &store).unwrap();
        assert_eq!(
            data.deny_permission(&source, &store, 198, 2),
            RBACCommandResult::Ok
        );
        assert!(!data.has_permission(RBAC_PERM_COMMAND_SERVER_INFO));
        assert!(data.has_permission(RBAC_PERM_COMMAND_MODIFY_HP));
        assert_eq!(store.0.borrow().get(&(1, 198, 2)), Some(&false));
        // Loaded again, the denial is read back before the level's role is granted.
        let mut again = RBACData::new(1, "gm", 2, 2);
        again.load_from_db(&source, &store).unwrap();
        assert!(!again.has_permission(RBAC_PERM_COMMAND_SERVER_INFO));
        assert_eq!(
            data.revoke_permission(&source, &store, 198, 2),
            RBACCommandResult::Ok
        );
        assert!(data.has_permission(RBAC_PERM_COMMAND_SERVER_INFO));
        assert!(store.0.borrow().is_empty());
    }

    #[test]
    fn grants_and_denials_refuse_as_azerothcore_refuses() {
        let (source, store) = (source(), Store::default());
        let mut data = RBACData::new(1, "gm", 2, 0);
        assert_eq!(
            data.grant_permission(&source, &store, 9999, 2),
            RBACCommandResult::IdDoesNotExists
        );
        assert_eq!(
            data.grant_permission(&source, &store, 198, 2),
            RBACCommandResult::Ok
        );
        assert_eq!(
            data.grant_permission(&source, &store, 198, 2),
            RBACCommandResult::CantAddAlreadyAdded
        );
        assert_eq!(
            data.deny_permission(&source, &store, 198, 2),
            RBACCommandResult::InGrantedList
        );
        assert_eq!(
            data.revoke_permission(&source, &store, 199, 2),
            RBACCommandResult::CantRevokeNotInList
        );
        assert!(data.has_permission(RBAC_PERM_COMMAND_SERVER_INFO));
    }
}
