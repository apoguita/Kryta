//! The gameplay conversation: the second connection, from its version message to a loaded map.
//!
//! Reference: `src/server/game/Server/WorldSocket.cpp` and `WorldSession.cpp` - the object a
//! gameplay connection becomes, and the session behind it. What happens here, in the reference's
//! order:
//!
//! 1. The client's 64-byte version message, which names the world it was sent to (`0x000C0500`).
//! 2. The seed exchange, the same one the login port makes: `0x4200` in, `0x1601` out, one key
//!    derived from the master, one RC4 per direction.
//! 3. The travel record the login wrote is claimed once, by the token pair the version message
//!    presents (`docs/port/06-world-plan.md`, "The three seams"); the record's map decides what
//!    loads, and a connection with no record keeps the map its message names.
//! 4. The block the world sends unasked. For the character-creation instance that is two messages -
//!    the load head and the creation start - because the creation instance has no geometry and no
//!    agent of its own. For a map it is the load head, the player-data start, the character's name
//!    and the instance's record, followed by the ping pair, and then the client's asks are answered
//!    in the order a working server measured (`recordings/gwps/world/load-stream.log`).
//!
//! Reference for the sizes: `shared/cryptography/handshake.rs` and `Packets/InstancePackets.rs`.

use common::logging::{Log, LogLevel};
use shared::cryptography::handshake::{self, CLIENT_SEED_HEADER, CLIENT_SEED_LEN, SERVER_SEED_LEN};
use shared::cryptography::AuthCrypt;
use shared::network::socket::{Session, SessionFuture, SessionIo};

use crate::server::packets::{
    agent_packets, creation_load_block, instance_packets, misc_packets,
};
use crate::server::protocol::tables::game::{GAME_CMSG_TITLE_DISPLAY, GAME_CMSG_TITLE_HIDE};
use crate::server::protocol::GameVersion;
use crate::handlers::character::Creation;
use crate::world::World;

/// What one step of the map's clock produced: the segment the agent walked across a doorway, if it
/// crossed one, and the waypoint frames the tick carries.
type StepOutcome = (Option<((f32, f32), (f32, f32))>, Option<Vec<u8>>);

/// The agent id a character-creation connection's player is drawn as.
///
/// A creation screen shows one body - the character being made - and a world here has no agent
/// registry yet, so the first id is the one it gets. The reference allocates from its own pool; the
/// number is the world's to give, and nothing else reads it until a map exists.
pub(crate) const CREATION_AGENT: u32 = 1;

/// What a load reads from the character's own row. The type is the noun's
/// (`game/src/Characters/Sheet.rs`, the reference's `Player::LoadFromDB`); it is re-exported here
/// because the handlers and the travel path name it from this module.
pub(crate) use crate::characters::CharacterSheet;


/// The effect word a travel puts on the travelling agent before the redirect
/// (`ASURA/crates/asura-world/src/travel.rs:19`, `TRAVEL_EFFECT`; the live capture's own `0x00F1` frame
/// carries it).
pub(crate) const TRAVEL_EFFECT: u32 = 0x100;

/// An IPv4 `host:port` as the four address bytes and the port, which is what a redirect carries.
pub(crate) fn parse_address(text: &str) -> Option<([u8; 4], u16)> {
    let (host, port) = text.rsplit_once(':')?;
    let octets: Vec<u8> = host
        .split('.')
        .map(|part| part.trim().parse::<u8>().ok())
        .collect::<Option<Vec<u8>>>()?;
    let octets: [u8; 4] = octets.as_slice().try_into().ok()?;
    Some((octets, port.trim().parse::<u16>().ok()?))
}

/// The client's asks on a gameplay connection, as the reference's dispatch reads them.
///
/// Sizes from `docs/evidence/client-protocol.md`'s table: the request-player and
/// request-armors asks are the header alone, a profession change is a campaign and a profession, the
/// confirm carries the character's name and appearance, and a ping is the header alone.
const CHAR_CREATION_REQUEST_PLAYER: u16 = 0x8089;
const CHAR_CREATION_REQUEST_ARMORS: u16 = 0x808A;
const CHAR_CREATION_CHANGE_PROF: u16 = 0x8060;
const CHAR_CREATION_CONFIRM: u16 = 0x808B;
/// `GAME_CMSG_ITEM_UPDATE_EQUIPPED_COLOR` (`0x8084`): `{u8 slot, u8 colour}`, the creation screen
/// colouring one equipped slot.
const CHAR_CREATION_ITEM_COLOR: u16 = 0x8084;

/// Where a claimed travel said to stand: the receiving map's arrival, and the facing it states.
///
/// `ASURA/crates/asura-world/src/travel.rs:359-362` writes the arrival's point as the character's
/// position before the redirect, and `portals::arrival_at` recovers its facing when the next connection
/// enters the map. Here both travel on the hand-off row, and the facing is looked up in the arrival rows
/// the world read with its maps.
#[derive(Debug, Clone, Copy)]
struct Claimed {
    /// The map the landing belongs to: a landing for another map is not this connection's.
    map_id: u32,
    /// The point, and the plane it is on.
    landing: crate::maps::travels::Landing,
    /// The direction the arriving agent is created facing, as `Arrival::direction` gives it.
    facing: (f32, f32),
}

/// The last client-reported position checked for a doorway, and the segment between two finite
/// reports.
///
/// `ASURA/crates/asura-world/src/player.rs:43-74`: `portal_position` and `last_step`. The doorway test
/// is the wall the step crosses, so the pair is what a crossing needs - not the agent's position, which
/// a simulation tick may already have advanced.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct PortalStep {
    pub(crate) position: (f32, f32),
    pub(crate) last_step: Option<((f32, f32), (f32, f32))>,
}

/// What a map's load decided before the client's first ask, which every answer on that map reads.
///
/// The entry position, the load block and the player record all have to name the same place and the
/// same body, so they are decided once (`WorldSession::load_map`) and handed to the handlers
/// (`game/Handlers/InstanceHandler.rs`) as one value.
pub(crate) struct MapLoad {
    /// The map being loaded.
    pub(crate) map: crate::world::MapEntry,
    /// The character's own row.
    pub(crate) sheet: CharacterSheet,
    /// What the character holds: the items ask draws it, and the players answer what is worn.
    pub(crate) inventory: crate::creation::Inventory,
    /// Where the character stands - the point, its plane and its facing - or `None` when the map
    /// cannot be entered.
    pub(crate) entry: Option<(f32, f32, u16, (f32, f32))>,
    /// When the load began, for the load time the players answer states.
    pub(crate) load_started: std::time::Instant,
    /// The character as the load is told it.
    pub(crate) state: crate::agents::Player,
}

/// Where a gameplay connection is in its conversation, which decides what a message means.
///
/// A connection for the creation instance stays on the creation screen. A connection for a map is
/// loading until the players ask is answered, and loaded from then on: only a loaded map is ticked
/// and answers a title display.
pub(crate) enum Phase {
    /// The handshake is done and the world has not taken the session yet.
    Arriving,
    /// The creation screen, and the version message its confirm writes a character for.
    Creation(GameVersion),
    /// A map: its load, and whether the client has finished loading it.
    Map { load: Box<MapLoad>, loaded: bool },
}

/// The map's clock, as one connection keeps it: the period, the absolute deadline of the next tick
/// and the instant the last one went out.
pub(crate) struct MapClock {
    period: std::time::Duration,
    next_tick: std::time::Instant,
    last_tick: std::time::Instant,
}

/// What the handshake decided, for the world to act on when it takes the session: the version message,
/// and the map, district and language the travel claim (or the version message) names.
pub(crate) struct Arrival {
    version: GameVersion,
    map_id: u32,
    district: u32,
    language: u8,
}

/// What one session is doing, which only the world's update touches once the handshake is over.
pub(crate) struct Live {
    /// The address the connection came from, for every line about it.
    pub(crate) peer: String,
    /// The conversation's own state.
    pub(crate) state: Connection,
    /// Where the conversation is.
    pub(crate) phase: Phase,
    /// The creation screen's own state; only that phase reads it.
    pub(crate) creation: Creation,
    /// The map's clock, once a map is loading.
    pub(crate) clock: Option<MapClock>,
    /// What the handshake decided, until the world takes the session.
    pub(crate) arrival: Option<Arrival>,
}

/// `GAME_CMSG_ITEM_MOVE` (`0x8072`): a drag in the inventory - the item, the bag and the slot.
const CLIENT_ITEM_MOVE: u16 = 0x8072;
/// `GAME_CMSG_DROP_ITEM` (`0x802C`): the item as a dword and the count to drop as a byte. There is
/// no handler for `GAME_CMSG_ITEM_DESTROY` (`0x8069`).
const CLIENT_DROP_ITEM: u16 = 0x802C;
const CLIENT_UNEQUIP_ITEM: u16 = 0x804F;
/// The client's per-character preferences (`0x0045`, on the wire `0x8045`): a `u16` count and that
/// many bytes, the packet table's `Array8(256)`. The client names the sender
/// `CharMsgSendOrderStorePrefs` (`research/Eden/docs/re/configuration.md` 7.1).
const CLIENT_STORE_PREFERENCES: u16 = 0x8045;
/// The inventory panel's display mode (`GAME_CMSG_EQUIP_VISIBILITY`, `0x8057`): a value and the mask
/// it applies under (`recordings/client/raw/creation-armor-in-game-setting-unfiltered.jsonl` seq 482).
const CLIENT_EQUIP_VISIBILITY: u16 = 0x8057;
const CLIENT_PING_REPLY: u16 = 0x8009;
const CLIENT_HEARTBEAT: u16 = 0x800C;

/// Whether a map is an explorable area, where the low bit of each display-mode pair applies, rather
/// than a town or outpost (`research/Rurik/toolkit/authsrv/visstatus.py`, "THE REGIME").
pub(crate) fn is_explorable(map: &crate::world::MapEntry) -> bool {
    map.kind == Some(crate::world::map_kind::EXPLORABLE)
}
const CLIENT_DISCONNECT: u16 = 0x8008;
/// `GAME_CMSG_EQUIP_ITEM` (`0x8030`): the item to wear.
const CLIENT_EQUIP_ITEM: u16 = 0x8030;

/// The client's movement reports: `0x803D` carries the direction as well, `0x803E` the point a walk is
/// asked for, `0x8047` the stopping point of a cancel, and `0x8028` the cancel itself.
const CLIENT_MOVE_TO_COORD_WITH_DIR: u16 = 0x803D;
const CLIENT_MOVE_TO_COORD: u16 = 0x803E;
const CLIENT_LAST_POS_BEFORE_MOVE_CANCELED: u16 = 0x8047;
const CLIENT_CANCEL_MOVEMENT: u16 = 0x8028;

/// The client's in-game travel request - `GAME_CMSG_PARTY_TRAVEL`, `0x80B1`, nine bytes
/// (`ASURA/crates/asura-protocol/src/packets.rs`; the client's own frame is `B1 80 | <instance> | ...`).
/// `0x00B1` without the client bit is a different message: the *server's* party update.
const CLIENT_PARTY_TRAVEL: u16 = 0x80B1;

/// `GAME_CMSG_TRAVEL_INIT` (`0x80C1`, ten bytes): the client touched a travel object. Two agent ids;
/// `ASURA/crates/asura-world/src/dispatch.rs:73` answers it with `travel::handle_travel_init`.
const CLIENT_TRAVEL_INIT: u16 = 0x80C1;

/// `GAME_CMSG_SEND_CHAT_MESSAGE` (`0x8064`): the client speaks - `{agent u32, text String16}`, whose
/// first unit is the channel (`ASURA/crates/asura-protocol/src/packets.rs`, and
/// `ASURA/docs/reference/client-protocol.md:920-926`).
const CLIENT_CHAT_MESSAGE: u16 = 0x8064;

/// Where each message this world answers is handled: the column the reference's opcode table gives
/// every handler (`Opcodes.cpp`, `ProcessingPlace`), read by the two filters (`Server/WorldSessionMgr.rs`).
/// Each row follows the reference's row for the same kind of message:
///
/// - the four movement messages are `PROCESS_THREADSAFE`, as `MSG_MOVE_START_FORWARD`, `MSG_MOVE_STOP`
///   and `MSG_MOVE_HEARTBEAT` are (`Opcodes.cpp:312,314,369`): a player in a map has them handled by
///   that map's update;
/// - chat is `PROCESS_THREADUNSAFE`, as `CMSG_MESSAGECHAT` is (`Opcodes.cpp:280`);
/// - a travel is `PROCESS_THREADUNSAFE`, as `CMSG_WORLD_TELEPORT` is (`Opcodes.cpp:139`), and the touch
///   of a travel object is `PROCESS_INPLACE`, as `CMSG_AREATRIGGER` is (`Opcodes.cpp:311`);
/// - leaving is `PROCESS_THREADUNSAFE`, as `CMSG_LOGOUT_REQUEST` is (`Opcodes.cpp:206`);
/// - the three asks of a load and the creation screen's messages are `PROCESS_THREADUNSAFE`, as
///   `CMSG_PLAYER_LOGIN` and `CMSG_CHAR_CREATE` are (`Opcodes.cpp:192,185`);
/// - the items, the display modes and the title are `PROCESS_INPLACE`, as `CMSG_SWAP_ITEM`,
///   `CMSG_AUTOEQUIP_ITEM`, `CMSG_DESTROYITEM`, `CMSG_SHOWING_HELM` and `CMSG_SET_TITLE` are
///   (`Opcodes.cpp:399,397,404,828,1015`);
/// - the stored preferences are `PROCESS_THREADUNSAFE`, as `CMSG_UPDATE_ACCOUNT_DATA` is
///   (`Opcodes.cpp:654`);
/// - the ping reply and the heartbeat are `PROCESS_INPLACE`: the reference answers its own ping and
///   keep-alive in the socket (`WorldSocket.cpp:418-460`), and this world discards both.
///
/// A message with no handler is `PROCESS_INPLACE`: all that happens to it is the line that names it.
pub(crate) fn processing_place(header: u16) -> crate::server::world_session_mgr::ProcessingPlace {
    use crate::server::world_session_mgr::ProcessingPlace::{InPlace, ThreadSafe, ThreadUnsafe};
    match header {
        CLIENT_MOVE_TO_COORD
        | CLIENT_MOVE_TO_COORD_WITH_DIR
        | CLIENT_CANCEL_MOVEMENT
        | CLIENT_LAST_POS_BEFORE_MOVE_CANCELED => ThreadSafe,
        CLIENT_CHAT_MESSAGE | CLIENT_PARTY_TRAVEL | CLIENT_DISCONNECT | CLIENT_STORE_PREFERENCES => {
            ThreadUnsafe
        }
        instance_packets::CLIENT_LOAD_REQUEST_ITEMS
        | instance_packets::CLIENT_LOAD_REQUEST_SPAWN
        | instance_packets::CLIENT_LOAD_REQUEST_PLAYERS => ThreadUnsafe,
        CHAR_CREATION_REQUEST_PLAYER
        | CHAR_CREATION_REQUEST_ARMORS
        | CHAR_CREATION_CHANGE_PROF
        | CHAR_CREATION_CONFIRM
        | CHAR_CREATION_ITEM_COLOR => ThreadUnsafe,
        _ => InPlace,
    }
}

/// The most messages one update handles for one session; the rest wait for the next
/// (`MAX_PROCESSED_PACKETS_IN_SAME_WORLDSESSION_UPDATE`, `WorldSession.cpp:412`).
const MAX_PROCESSED_PACKETS_IN_SAME_WORLDSESSION_UPDATE: u32 = 150;

// The simulation's tick period is a setting (R33): `World.SimulationTickMs` (default 105 - the
// reference sent one `0x001E` every 90-110 ms, average 105 ms over 1780 ticks,
// `recordings/asura/feature/travel/first-crossing-20261031.jsonl`; the client's world time is this
// world's tick, so the cadence is an operator's number, not a law). `WorldConfig::simulation_tick_ms`
// carries it and the program logs it.



/// What one gameplay connection is doing: the state its conversation builds up, from the version
/// message to the end of the connection.
///
/// One task owns a connection, so this is plain data: [`WorldSession::run`] creates it and hands it,
/// as `&mut`, to the dispatch and the handlers, all of which run in the world's update. Other sessions
/// never reach it - they reach a connection through the running copy its player is in, which writes into
/// the connection's outgoing queue (`game/Districts/Running.rs`, `Server/WorldSocket.rs`).
pub(crate) struct Connection {
    /// The account the version message named, kept for the travel hand-off a redirect writes: the
    /// login database's travel row is keyed by account and player token.
    pub(crate) account: [u8; 16],
    /// Whether a travel is already in flight: the client is about to reconnect, so a second crossing
    /// must not start another one (`ASURA/crates/asura-world/src/travel.rs:600`, `player.moved`).
    pub(crate) moved: bool,
    /// The character this connection is playing, as the version message named it: what the saved
    /// position and the last outpost are written for.
    character: Option<[u8; 16]>,
    /// Where a claimed travel says the receiving map puts this character, when it was a doorway
    /// crossing: the load stands it there and faces it along the arrival, rather than scattering it
    /// around a spawn point (R13/R21).
    landing: Option<Claimed>,
    /// The last client-reported position checked for a doorway, and the segment between finite
    /// reports: `ASURA/crates/asura-world/src/player.rs:43-74` (`portal_position`, `last_step`,
    /// `record_portal_step`). Simulation ticks never move it - a tick can cross a wall between
    /// reports, and that movement must remain in the next check.
    pub(crate) portal: PortalStep,
    /// The district this connection entered, so [`WorldSession::leave_district`] can give the place
    /// back. `None` until a place has been entered.
    entered: Option<(u32, u32)>,
    /// The player's own agent until it enters its running copy: the body the entry-point answer stands
    /// the character on. The players answer hands it to the copy, which holds it from then on
    /// (`Districts/Running.rs`), so this is empty while the player is in its map.
    agent: Option<crate::agents::Agent>,
    /// Whether the player is inside its running copy (`Player::IsInWorld`): from the players answer, which
    /// enters it, to the end of the connection. It decides which update handles a message
    /// (`Server/WorldSessionMgr.rs`, the two filters).
    pub(crate) in_world: bool,
    /// The player number and the agent id this connection is known by in the copy it loads, drawn from
    /// that copy the moment the load begins (`RunningCopy::allocate_player`, `allocate_agent`).
    ///
    /// Two numbers, each the copy's own: the client keeps a player array by player number and an agent
    /// array by agent id, per instance, and retail counts each per map (player 1, agent `0x1F` on one
    /// map; player 3, agent `0x5C` on the next - `recordings/client/feature/vitals/retail-map-change.jsonl`
    /// seq 953, 938; 2267, 2252). `None` until a real map is loaded - the creation instance has no
    /// population to be told apart in.
    id: Option<(u32, u32)>,
    /// How many times this connection has sent a message this world does not answer, per header.
    ///
    /// A client retries an ask it got no answer to, so a line per arrival is one line per retry, per
    /// connection - unbounded. The first sighting of a header is the report; the rest are a count
    /// (`WorldSession::report_unanswered`).
    unanswered: std::collections::BTreeMap<u16, u32>,
    /// Which login of its account this connection belongs to, as its travel row stated it; 0 when it
    /// claimed no row. A travel this connection writes carries it on.
    pub(crate) login: u64,
    /// Turns true when a later login took this connection's account: only one login per account is
    /// permitted, and the connection then ends (`game/Accounts/Logins.rs`).
    displaced: Option<crate::accounts::logins::Displaced>,
    /// The account's row id, name and security level on this world, read when the version message
    /// names the account (`WorldSession`'s `_accountId`, `_accountName` and `_security`). An
    /// account with no level, or a connection with no login database, is a player.
    pub(crate) account_id: u32,
    pub(crate) account_name: String,
    pub(crate) security: common::common::AccountTypes,
    /// The account's permissions, loaded on the first question (`WorldSession::_RBACData`, which
    /// `HasPermission` loads when it is missing, `WorldSession.cpp:1693-1702`).
    pub(crate) rbac: std::cell::OnceCell<crate::accounts::rbac::RBACData>,
}

impl Connection {
    /// A connection that has said nothing yet.
    pub(crate) fn new() -> Self {
        Self {
            account: [0u8; 16],
            account_id: 0,
            account_name: String::new(),
            security: common::common::AccountTypes::Player,
            rbac: std::cell::OnceCell::new(),
            moved: false,
            character: None,
            landing: None,
            portal: PortalStep::default(),
            entered: None,
            agent: None,
            in_world: false,
            id: None,
            unanswered: std::collections::BTreeMap::new(),
            login: 0,
            displaced: None,
        }
    }

    /// This connection's player number in its copy: drawn once, when a map load begins, and the first
    /// number until then (the creation instance's own body).
    pub(crate) fn player_id(&self) -> u32 {
        self.id.map(|(player, _)| player).unwrap_or(CREATION_AGENT)
    }

    /// The agent id of this connection's body in its copy: drawn with the player number, and the
    /// creation instance's own body until then.
    pub(crate) fn agent_id(&self) -> u32 {
        self.id.map(|(_, agent)| agent).unwrap_or(CREATION_AGENT)
    }

    /// The district this connection entered, when it has entered one: the number a copy is known by
    /// (`game/Districts/`), and the half a running copy is found by. Zero before a place is entered.
    pub(crate) fn district(&self) -> u32 {
        self.entered.map(|(_, district)| district).unwrap_or(0)
    }

    /// The map this connection is in, as the graph lookup wants it. Zero before a place is entered.
    pub(crate) fn map_id(&self) -> u32 {
        self.entered.map(|(map_id, _)| map_id).unwrap_or(0)
    }

    /// Preserve the full reported movement even when simulation ticks advanced the agent meanwhile.
    ///
    /// `ASURA/crates/asura-world/src/player.rs:60-74`, `record_portal_step`: the segment between two
    /// finite client reports, and nothing at all when the client reported the same point again.
    pub(crate) fn record_portal_step(&mut self, position: (f32, f32)) {
        self.portal.last_step =
            (self.portal.position != position).then_some((self.portal.position, position));
        self.portal.position = position;
    }

    /// Where the character entered: the first report is measured from here, not from nowhere.
    ///
    /// `ASURA/crates/asura-world/src/connection.rs:318-319`: `portal_position` starts at the standing
    /// position the load put the agent on, so a step across a doorway at the entry point is a step.
    pub(crate) fn start_portal_position(&mut self, position: (f32, f32)) {
        self.portal.position = position;
        self.portal.last_step = None;
    }

    /// Take the segment the doorway test consumes, if a report left one.
    pub(crate) fn take_portal_step(&mut self) -> Option<((f32, f32), (f32, f32))> {
        self.portal.last_step.take()
    }

    /// Put this connection's own agent in the map: the body the entry-point answer stands the
    /// character on.
    pub(crate) fn place_agent(&mut self, placed: crate::agents::Agent) {
        self.agent = Some(placed);
    }

    /// The agent while it is still this connection's, before the running copy takes it.
    pub(crate) fn agent_mut(&mut self) -> Option<&mut crate::agents::Agent> {
        self.agent.as_mut()
    }

    /// Hand the agent over to the running copy the player enters, which holds it from then on.
    pub(crate) fn take_agent(&mut self) -> Option<crate::agents::Agent> {
        self.agent.take()
    }
}

/// One gameplay connection: what it is for its whole life, and nothing it is doing.
///
/// Everything here is fixed when the listener builds the session. What the conversation builds up -
/// the account, the agent, the district it entered - is the connection's own [`Connection`].
pub struct WorldSession {
    pub(crate) log: Log,
    /// The world this connection answers for. Its maps, settings, content, path graphs, doorways,
    /// district copies, peer registry and operation registry are read through it, never copied.
    pub(crate) world: std::sync::Arc<World>,
    /// The character database, when the program opened one: a creation screen's confirm writes a row
    /// there. A session without it can draw the screen but cannot finish it.
    pub(crate) characters: Option<std::sync::Arc<std::sync::Mutex<database::database::DatabaseWorkerPool>>>,
    /// The login database, when the program opened one: the travel record a login wrote is claimed
    /// here, once, and decides the map and the district the connection loads
    /// (`docs/port/06-world-plan.md`, "The three seams").
    pub(crate) login: Option<std::sync::Arc<std::sync::Mutex<database::database::DatabaseWorkerPool>>>,
    /// The master secret to draw the exchange from, when the caller wants a known one. A program
    /// leaves it empty and every connection draws its own.
    master: Option<[u8; shared::cryptography::handshake::MASTER_SECRET_LEN]>,
    /// Set by the listener when the world is shutting down: the session ends itself on its next
    /// turn, so its own tail runs - the district place is given back and the position is
    /// written. Reference: `sWorldSessionMgr->KickAll()` (`WorldSessionMgr.cpp:220`), the first
    /// thing the reference's shutdown does (`Main.cpp:372`). `None` in a session a test builds.
    closing: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// The queues between this session and its socket (`Server/WorldSocket.rs`): what the client sent,
    /// and what the session sends.
    pub(crate) queues: std::sync::Arc<crate::server::world_socket::SessionQueues>,
}

impl WorldSession {
    /// A session for one connection, for this world: no database, and a master secret drawn per
    /// connection. The optional parts are added by the `with_` methods below.
    pub fn new(log: Log, world: &std::sync::Arc<World>) -> Self {
        Self {
            log,
            world: std::sync::Arc::clone(world),
            characters: None,
            login: None,
            master: None,
            closing: None,
            queues: std::sync::Arc::new(crate::server::world_socket::SessionQueues::new()),
        }
    }

    /// The same session, able to write a character.
    pub fn with_characters(
        mut self,
        characters: std::sync::Arc<std::sync::Mutex<database::database::DatabaseWorkerPool>>,
    ) -> Self {
        self.characters = Some(characters);
        self
    }

    /// The same session, able to claim a travel: the travel table is in the login database, and the
    /// version message's token pair is what claims a row.
    pub fn with_login(
        mut self,
        login: std::sync::Arc<std::sync::Mutex<database::database::DatabaseWorkerPool>>,
    ) -> Self {
        self.login = Some(login);
        self
    }

    /// The same session, with an exchange that uses this master secret instead of one drawn from
    /// entropy.
    ///
    /// For a test that wants to read what the client would read; a program never calls this.
    pub fn with_master(
        mut self,
        master: [u8; shared::cryptography::handshake::MASTER_SECRET_LEN],
    ) -> Self {
        self.master = Some(master);
        self
    }

    /// The inventory a load draws: the character's own rows when it has them - what a confirm wrote -
    /// and the creation record set otherwise, which is what every character starts from.
    fn load_inventory(&self, sheet: &CharacterSheet) -> crate::creation::Inventory {
        if let Some(pool) = self.characters.as_ref() {
            let characters = crate::characters::DatabaseCharacters::new(
                std::sync::Arc::clone(pool),
                self.log.clone(),
            );
            match characters.items_of(&crate::characters::uuid_text(&sheet.uuid)) {
                Ok(held) if !held.is_empty() => {
                    return crate::creation::inventory_from_held(
                        crate::creation::bags(self.world.creation()),
                        &held,
                        self.world.templates(),
                        &self.log,
                    );
                }
                Ok(_) => {}
                Err(error) => self.say(
                    LogLevel::Warn,
                    format!(
                        "The character's items cannot be read ({error}); the creation record's set is drawn instead."
                    ),
                ),
            }
        }
        self.world
            .creation()
            .inventory(sheet.campaign, sheet.profession)
    }

    /// The item templates this world read at start-up: what an item's kind and slot come from.
    pub(crate) fn item_templates(&self) -> &[crate::data_stores::ItemDefinition] {
        self.world.templates()
    }

    /// The bag a character wears things in, when the content names one (`BagType_Equipped`).
    pub(crate) fn equipped_bag(&self) -> Option<crate::creation::Bag> {
        crate::creation::equipped_bag(self.world.creation()).copied()
    }

    /// The bags this world's content gives a character, or none when the world read no creation data.
    pub(crate) fn bags(&self) -> Vec<crate::creation::Bag> {
        crate::creation::bags(self.world.creation()).to_vec()
    }

    /// Which slot each kind of item is worn in, from the content (`config/flavors/Vanilla/World/creation/worn_slots.json`). Empty
    /// when the world read no such file, and then nothing is worn: the caller refuses rather than
    /// choosing a slot.
    pub(crate) fn worn(&self) -> &[crate::creation::WornSlot] {
        self.world.creation().worn()
    }

    /// The character database, when the program opened one.
    pub(crate) fn characters(&self) -> Option<crate::characters::DatabaseCharacters> {
        self.characters.as_ref().map(|pool| {
            crate::characters::DatabaseCharacters::new(
                std::sync::Arc::clone(pool),
                self.log.clone(),
            )
        })
    }

    /// `WorldSession::LoadPermissions` (`WorldSession.cpp:1667-1677`): the account's permissions on this
    /// world, from its own rows and its level's role. With no login database they are only its
    /// level's role, which needs the database too, so they are empty.
    pub(crate) fn load_permissions(&self, state: &Connection) -> crate::accounts::rbac::RBACData {
        let realm = self.world.realm() as i32;
        let sec_level = state.security.level() as u8;
        self.say(
            LogLevel::Debug,
            format!(
                "WorldSession::LoadPermissions [AccountId: {}, Name: {}, realmId: {realm}, secLevel: {sec_level}]",
                state.account_id, state.account_name
            ),
        );
        let mut rbac = crate::accounts::rbac::RBACData::new(
            state.account_id,
            state.account_name.clone(),
            realm,
            sec_level,
        );
        if let Some(login) = self.login.as_ref() {
            let store = crate::accounts::account_mgr::LoginSecurity::new(
                std::sync::Arc::clone(login),
                self.log.clone(),
            );
            if let Err(error) = rbac.load_from_db(self.world.account_mgr(), &store) {
                self.say(
                    LogLevel::Error,
                    format!("WorldSession::LoadPermissions: the account's permissions could not be read: {error}"),
                );
            }
        }
        rbac
    }

    pub(crate) fn say(&self, level: LogLevel, text: impl Into<String>) {
        self.log.out(level, "server.worldserver", text);
    }

    /// Report a message this world does not answer: once per header per connection, then a count.
    ///
    /// Reference: the reference names a message only where it has a handler for it, and the gap this
    /// line reports is a gap to fill, not an event - the first sighting says the client asked, and a
    /// client that got no answer asks again. A line per arrival would make one stuck ask the whole
    /// log (`docs/port/03-tracing.md`), so the first sighting is a `Debug` line, the count is kept
    /// beside it, and later sightings are a `Trace` line, below both the console and the default
    /// log file.
    fn report_unanswered(
        &self,
        state: &mut Connection,
        peer: &str,
        header: u16,
        what: &str,
        bytes: usize,
    ) {
        let seen = state.unanswered.entry(header).or_insert(0);
        *seen += 1;
        let sighting = *seen;
        match sighting {
            1 => self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: message {what} ({bytes} bytes), which this world does not answer yet."
                ),
            ),
            _ => self.say(
                LogLevel::Trace,
                format!(
                    "Gameplay connection from {peer}: message {what} ({bytes} bytes) again - sighting {sighting}; it is not answered yet."
                ),
            ),
        }
    }

    /// The whole conversation, as far as it goes.
    async fn converse(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
    ) -> Option<(String, AuthCrypt, Arrival, bool)> {
        let peer = io
            .peer()
            .map(|address| address.to_string())
            .unwrap_or_else(|| "an unknown address".to_string());

        // 1. The version message. Its first four bytes are what the connection was classified with.
        let mut message = vec![0u8; crate::server::protocol::GAME_CMSG_VERSION_LEN];
        if let Err(error) = read_exactly(io, &mut message).await {
            self.say(
                LogLevel::Warn,
                format!("Gameplay connection from {peer} ended inside its version message: {error}"),
            );
            let _ = io.close().await;
            return None;
        }

        let version = match GameVersion::decode(&message) {
            Ok((version, _)) => version,
            Err(error) => {
                self.say(
                    LogLevel::Warn,
                    format!("Gameplay connection from {peer}: {error}; closing it."),
                );
                let _ = io.close().await;
                return None;
            }
        };

        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: build {}, world {}, map {}, player token 0x{:08X}.",
                version.version, version.map_token, version.map_id, version.player_token
            ),
        );

        state.account = version.account;

        // The world's own id is the check the reference makes through its transfer record: a
        // connection that names another world is not this one's.
        if version.map_token != self.world.realm() {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer} names world {} and this world is {}; closing it.",
                    version.map_token, self.world.realm()
                ),
            );
            let _ = io.close().await;
            return None;
        }

        // 2. The seed exchange, the same as the login's.
        let mut seed = vec![0u8; CLIENT_SEED_LEN];
        if let Err(error) = read_exactly(io, &mut seed).await {
            self.say(
                LogLevel::Warn,
                format!("Gameplay connection from {peer} ended inside its seed: {error}"),
            );
            let _ = io.close().await;
            return None;
        }
        let header = u16::from_le_bytes([seed[0], seed[1]]);
        if header != CLIENT_SEED_HEADER {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer} sent a seed with header 0x{header:04X}; the exchange starts with 0x{CLIENT_SEED_HEADER:04X}."
                ),
            );
            let _ = io.close().await;
            return None;
        }

        let shared = match handshake::shared_secret(&seed[2..]) {
            Ok(shared) => shared,
            Err(error) => {
                self.say(
                    LogLevel::Warn,
                    format!("Gameplay connection from {peer}: the exchange cannot proceed: {error}"),
                );
                let _ = io.close().await;
                return None;
            }
        };

        let master = match self.master {
            Some(master) => master,
            None => match handshake::random_master() {
                Ok(master) => master,
                Err(error) => {
                    self.say(
                        LogLevel::Error,
                        format!(
                            "Gameplay connection from {peer}: {error}; the exchange will use zeros."
                        ),
                    );
                    [0u8; handshake::MASTER_SECRET_LEN]
                }
            },
        };
        let answer = handshake::server_seed(&master, &shared);
        debug_assert_eq!(answer.len(), SERVER_SEED_LEN);
        if let Err(error) = io.write_all(&answer).await {
            self.say(
                LogLevel::Warn,
                format!("Gameplay connection from {peer} could not be answered: {error}"),
            );
            let _ = io.close().await;
            return None;
        }

        let crypt = AuthCrypt::new(&handshake::derive_key(&master));
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: the exchange is answered. Everything after it is scrambled."
            ),
        );

        // The account's security level on this world: `WorldSocket::HandleAuthSession` reads it with the
        // account (`WorldSocket.cpp:363-390`, `LOGIN_SEL_ACCOUNT_INFO_BY_NAME`) and the session holds it.
        // Its permissions wait for the first question (`WorldSession::HasPermission`).
        if let Some(login) = self.login.as_ref() {
            let security = crate::accounts::account_mgr::LoginSecurity::new(
                std::sync::Arc::clone(login),
                self.log.clone(),
            );
            let user_id = crate::characters::uuid_text(&version.account);
            match security.account_security(&user_id, self.world.realm()) {
                Ok(Some(account)) => {
                    self.say(
                        LogLevel::Debug,
                        format!(
                            "Gameplay connection from {peer}: account {} ({}) holds security level {}.",
                            account.id,
                            account.name,
                            account.security.level()
                        ),
                    );
                    state.account_id = account.id;
                    state.account_name = account.name;
                    state.security = account.security;
                }
                Ok(None) => self.say(
                    LogLevel::Warn,
                    format!(
                        "Gameplay connection from {peer}: no account has the identifier {user_id}; it is a player."
                    ),
                ),
                Err(error) => self.say(
                    LogLevel::Warn,
                    format!(
                        "Gameplay connection from {peer}: the account's security level could not be read ({error}); it is a player."
                    ),
                ),
            }
        }

        // 3. The travel record. The login wrote one when it answered the client's request for a map
        // (`0x8029`), and this connection presents the same world, account and token; claiming it is
        // what makes the map and the district the login's decision rather than the client's. A
        // connection with no record - the creation screen, or a client that never asked - keeps the
        // map its version message names (`docs/port/06-world-plan.md`, "The three seams").
        let travel = match self.login.as_ref() {
            Some(login) => {
                let account = crate::characters::uuid_text(&version.account);
                let travels = crate::maps::DatabaseTravels::new(
                    std::sync::Arc::clone(login),
                    self.log.clone(),
                );
                match travels.claim(self.world.realm(), &account, version.player_token) {
                    Ok(Some(travel)) => {
                        // One login per account: this connection joins its login, and a later
                        // login than the account's current one closes the earlier one's connections.
                        state.login = travel.login;
                        state.displaced =
                            Some(self.world.logins().enter(version.account, travel.login));
                        self.say(
                            LogLevel::Debug,
                            format!(
                                "Gameplay connection from {peer}: the travel record is claimed - map {}, district {}, language {}{}.",
                                travel.map_id,
                                travel.district,
                                travel.language,
                                match travel.landing {
                                    Some(landing) => format!(
                                        ", landing at ({:.1}, {:.1}) plane {} from map {}",
                                        landing.x, landing.y, landing.plane, landing.from_map
                                    ),
                                    None => String::new(),
                                }
                            ),
                        );
                        // A crossing states where the receiving map puts the character; the load
                        // stands it there instead of scattering it around a spawn point (R13/R21,
                        // `ASURA/crates/asura-world/src/travel.rs:446-468`), and faces it along the
                        // arrival the receiving map states for the map it came from.
                        if let Some(landing) = travel.landing {
                            let facing = self
                                .world
                                .arrivals()
                                .iter()
                                .find(|arrival| {
                                    arrival.map_id == travel.map_id
                                        && arrival.from_map == landing.from_map
                                })
                                .map(|arrival| arrival.direction())
                                .unwrap_or((1.0, 0.0));
                            state.landing = Some(Claimed {
                                map_id: travel.map_id,
                                landing,
                                facing,
                            });
                        }
                        Some(travel)
                    }
                    Ok(None) => {
                        self.say(
                            LogLevel::Debug,
                            format!(
                                "Gameplay connection from {peer}: no travel record was claimed; the map {} is the one its own version message names.",
                                version.map_id
                            ),
                        );
                        None
                    }
                    Err(error) => {
                        self.say(
                            LogLevel::Error,
                            format!(
                                "Gameplay connection from {peer}: the travel table could not be read ({error}); the version message's map is used."
                            ),
                        );
                        None
                    }
                }
            }
            None => None,
        };
        let map_id = travel.map(|travel| travel.map_id).unwrap_or(version.map_id);
        // The language the client named, or the world's own when it named none: a travel may carry
        // `-1` (`0xFFFFFFFF`) for "any", which is not a language the client's district record can
        // hold. Measured 2026-11-12: the map request that follows a character click carries exactly
        // that, so an unclamped `-1` reaches the load block as 255.
        let language = travel
            .map(|travel| {
                if travel.language > u32::from(u8::MAX) {
                    0
                } else {
                    travel.language as u8
                }
            })
            .unwrap_or(0);

        // The world takes it from here: the block it sends unasked, and the asks after it, are the world's
        // update's (`Server/WorldSessionMgr.rs`, `enter_world`). The socket only needs to know whether this
        // is the creation screen, whose lines it words its own way.
        let creation = self
            .world
            .maps()
            .iter()
            .find(|map| map.id == map_id)
            .is_some_and(|map| map.is_creation());
        Some((
            peer,
            crypt,
            Arrival {
                version,
                map_id,
                district: travel.map(|travel| travel.district).unwrap_or(0),
                language,
            },
            creation,
        ))
    }

    /// The world takes a session whose handshake is done (`WorldSessionMgr::AddSession_`), and does what
    /// a login does with it: the block the world sends unasked. For the character-creation instance that
    /// is two messages - the load head and the creation start. For a map the district is entered first,
    /// then the load head, the player-data start, the character's name and the instance's record,
    /// followed by the ping pair; the client's asks are answered after it, in the order a working server
    /// measured (`recordings/gwps/world/load-stream.log`).
    pub(crate) fn enter_world(&self, live: &mut Live) {
        let Some(arrival) = live.arrival.take() else {
            return;
        };
        let peer = live.peer.clone();
        let map_id = arrival.map_id;
        let language = arrival.language;
        // 4. The block the world sends unasked, once the connection is scrambled.
        let Some(map) = self.world.maps().iter().find(|map| map.id == map_id) else {
            self.say(
                LogLevel::Error,
                format!(
                    "Gameplay connection from {peer} asks for map {map_id}, which this world does not host ({} map(s) in the catalogue); closing it.",
                    self.world.maps().len()
                ),
            );
            self.queues.kick();
            return;
        };

        // A map that is a place is loaded: the head, the player-data start, the character's name and the
        // instance's own record, unasked - the order `docs/evidence/` and ASURA's
        // `reference/instance-initialization.md` measured on a live load, and the rows
        // `game/src/Server/Protocol/Tables.rs` names.
        if !map.is_creation() {
            // The unlock is **not** a gate here. `ASURA/crates/asura-world/src/player.rs:442-462`:
            // "The instance the character is standing in is reached, so it is unlocked - that is the
            // whole rule: the walk sets the bit, the bit never gates the walk." The bit is written when
            // the players ask is answered (it needs the map the character actually loaded), and the
            // client uses the bitmap to decide what to *offer* on the world map.
            //
            // So a claimed map the character has not unlocked is loaded like any other: a doorway
            // crossing into a new map reconnects onto the map it has just walked into, and a
            // connection dropped there is the client's `007`.

            // The district the connection enters: the travel's own number when it named one (R57),
            // otherwise the first with room (R22) - and a named full district is refused rather than
            // moved (R58). The allotment is the world's setting (R5).
            let entered = match self.world.districts().lock() {
                Ok(mut districts) => districts.enter(
                    map,
                    arrival.district,
                    u32::from(language),
                    self.world.settings().district_allotment,
                ),
                Err(_) => Err("the world's district copies are poisoned".to_string()),
            };
            let district = match entered {
                Ok(district) => district,
                Err(refusal) => {
                    self.say(
                        LogLevel::Warn,
                        format!(
                            "Gameplay connection from {peer}: {refusal}; the connection is closed, because the refusal's own wire shape is not captured (R58)."
                        ),
                    );
                    self.queues.kick();
                    return;
                }
            };
            live.state.entered = Some((map.id, district));

            // R14: the outpost the character is now in is its last outpost, so a later load - or the
            // login's list - places it there. **Only an outpost**: an explorable must not overwrite it
            // (`ASURA/crates/asura-world/src/player.rs:447`), or a party that walks into one and logs out
            // would be sent back into it instead of the town it came from.
            if map.kind == Some(crate::world::map_kind::OUTPOST)
                && let Some(pool) = self.characters.as_ref()
            {
                let characters = crate::characters::DatabaseCharacters::new(
                    std::sync::Arc::clone(pool),
                    self.log.clone(),
                );
                if let Err(error) = characters.set_last_outpost(
                    &crate::characters::uuid_text(&arrival.version.character),
                    map.id as u16,
                ) {
                    self.say(
                        LogLevel::Warn,
                        format!(
                            "Gameplay connection from {peer}: the character's last outpost cannot be recorded: {error}"
                        ),
                    );
                }
            }

            // The load itself: the block the world sends unasked, and then what the client asks
            // next - the items, where it stands, and then its own body and the end of the load.
            self.load_map(live, map, &arrival.version, district, language);
            return;
        }

        let block = creation_load_block();
        self.queues.send(std::slice::from_ref(&block));
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: the character-creation instance is opened, {} bytes (load head and creation start).",
                block.len()
            ),
        );

        // From here the client asks what it needs for the creation screen, and what it asks for is
        // answered in the reference's order: the player-data block, the PvP half, a profession
        // change, and the confirm.
        live.phase = Phase::Creation(arrival.version);
    }

    /// Handle the messages `filter` takes, oldest first (`WorldSession::Update`, `WorldSession.cpp:385-640`).
    ///
    /// A message the filter leaves stops the pass, so the order the client sent them in is the order they
    /// are handled in; at most `MAX_PROCESSED_PACKETS_IN_SAME_WORLDSESSION_UPDATE` are handled, and the
    /// rest wait for the next update. Only the world's pass decides whether the session is still wanted:
    /// a world that is closing, or a later login on the same account, closes it.
    pub(crate) fn update(&self, live: &mut Live, filter: crate::server::world_session_mgr::PacketFilter) {
        if filter == crate::server::world_session_mgr::PacketFilter::World {
            if self.closing() {
                self.queues.kick();
                return;
            }
            // Only one login per account: a later login took this connection's account, so it ends.
            if live
                .state
                .displaced
                .as_ref()
                .is_some_and(crate::accounts::logins::displaced)
            {
                self.say(
                    LogLevel::Info,
                    format!(
                        "Gameplay connection from {} is closed: its account logged in again elsewhere.",
                        live.peer
                    ),
                );
                self.queues.kick();
                return;
            }
        }
        if matches!(live.phase, Phase::Arriving) || self.queues.is_kicked() {
            return;
        }
        let mut processed = 0;
        loop {
            let in_world = live.state.in_world;
            let Some((header, message)) = self
                .queues
                .next(|header| filter.accepts(processing_place(header), in_world))
            else {
                break;
            };
            if !self.dispatch(live, header, &message) {
                self.queues.kick();
                break;
            }
            processed += 1;
            if processed > MAX_PROCESSED_PACKETS_IN_SAME_WORLDSESSION_UPDATE {
                break;
            }
        }
    }

    /// One update of the player's body, from the update of the map it is in (`Player::Update`,
    /// `Map.cpp:489`): when the map's clock is due, the body is advanced by the time since its last
    /// tick and the client is told that time.
    ///
    /// Cadence, not drift: the next deadline moves by one period from the one that fired, the way
    /// `tokio::time::interval` does in `Instance::run` (`ASURA/crates/asura-world/src/instance.rs:394-403`).
    /// Measuring the period from "now" instead would add the tick's own work to every interval, and the
    /// map would run a few percent slow for as long as it runs.
    pub(crate) fn update_player(&self, live: &mut Live) {
        if self.queues.is_kicked() {
            return;
        }
        let Live {
            peer,
            state,
            phase,
            clock,
            ..
        } = live;
        let Some(clock) = clock.as_mut() else {
            return;
        };
        let now = std::time::Instant::now();
        if now < clock.next_tick {
            return;
        }
        clock.next_tick += clock.period;
        let Phase::Map { load, loaded: true } = phase else {
            return;
        };
        // **How long it has been since the last tick**, not a counter: the client advances its
        // simulation - and its sync copy of every agent - by this number
        // (`ASURA/crates/asura-world/src/instance.rs:369`, `world_simulation_tick`); a counter here makes
        // everything the client draws run at the wrong speed.
        let elapsed = now.duration_since(clock.last_tick);
        clock.last_tick = now;
        // The map's clock advances every agent by the elapsed time, and **the doorway is decided on the
        // segment the advance walked** - not on a report's - because that is the copy this server
        // believes and the one the client is drawn from (`ASURA/crates/asura-world/src/instance.rs:290-308`).
        let (crossed, walk) = self.step_map(state, elapsed);
        let mut frames = vec![misc_packets::world_simulation_tick(
            u32::try_from(elapsed.as_millis()).unwrap_or(u32::MAX),
        )];
        if let Some(walk) = walk {
            frames.push(walk);
        }
        // The body regenerates over the same time (`Player::Update` -> `Player::RegenerateAll`,
        // `Player.cpp:1801`), and whatever changed on it - by regeneration or by a command since the last
        // tick - is told (`Object::BuildValuesUpdate`, sent by the map's update). Only the player itself
        // is told for now.
        let rules = self.world.body_rules();
        if let Some(vitals) = self.with_agent(state, |agent| {
            agent.unit.regenerate_all(elapsed, rules);
            agent.take_vitals_update(rules)
        }) {
            frames.extend(vitals);
        }
        // The tick is periodic, so its report is routine: a `Trace` line, because one line per connection
        // per `World.SimulationTickMs` would be the whole of the log.
        self.send_quiet(peer, &frames, "a tick");
        if let Some((from, to)) = crossed {
            // The travelling body leaves the map it is in: the clock that crossed it has already been
            // announced, then the transfer is served, and the connection ends.
            self.cross_portal(state, peer, &load.sheet, from, to);
            self.queues.kick();
        }
    }

    /// Answer one gameplay message: the connection's one dispatch, whatever phase it is in.
    ///
    /// An arm is written for the phase it is valid in - the creation screen's four messages, the
    /// asks of a map, the title a loaded map displays - and a message that arrives in another phase
    /// falls to the last arm with every message this world has no behaviour for, which is reported
    /// once per header. Each arm is one call into `game/Handlers/`.
    ///
    /// Answers whether the connection goes on.
    fn dispatch(&self, live: &mut Live, header: u16, message: &[u8]) -> bool {
        let Live {
            peer,
            state,
            phase,
            creation,
            ..
        } = live;
        let peer: &str = peer;
        match (header, &mut *phase) {
            // The four creation messages, in the order ASURA dispatches them
            // (`ASURA/crates/asura-world/src/dispatch.rs:88-103`), each answered by its own
            // `creation.rs` handler in `game/Handlers/CharacterHandler.rs`.
            (CHAR_CREATION_REQUEST_PLAYER, Phase::Creation(_)) => {
                self.answer_creation_request_player(peer, message, creation);
            }
            (CHAR_CREATION_REQUEST_ARMORS, Phase::Creation(_)) => {
                self.answer_creation_request_armors(peer);
            }
            (CHAR_CREATION_CHANGE_PROF, Phase::Creation(_)) => {
                self.answer_creation_change_prof(state, peer, message, creation);
            }
            (CHAR_CREATION_ITEM_COLOR, Phase::Creation(_)) => {
                self.answer_creation_item_color(peer, message, creation);
            }
            (CHAR_CREATION_CONFIRM, Phase::Creation(version)) => {
                // The confirm carries the name as a counted string and then the packed
                // appearance word; the reference reads exactly those and writes the rows.
                self.confirm_creation(peer, message, creation, version);
            }
            // The client is going away (GAME_CMSG_DISCONNECT, 0x8008, two bytes): the working
            // implementation's dispatch ends the connection on it, in every phase
            // (ASURA/crates/asura-world/src/dispatch.rs:86).
            (CLIENT_DISCONNECT, _) => return false,
            // The three asks of a map load (`game/Handlers/InstanceHandler.rs`): the items, the
            // entry point - a map that cannot be entered ends the connection - and the players,
            // whose answer ends the load.
            (
                instance_packets::CLIENT_LOAD_REQUEST_ITEMS,
                Phase::Map { load, .. },
            ) => {
                self.answer_load_request_items(peer, load);
            }
            (
                instance_packets::CLIENT_LOAD_REQUEST_SPAWN,
                Phase::Map { load, .. },
            ) => {
                return self
                    .answer_load_request_spawn(state, peer, load);
            }
            (
                instance_packets::CLIENT_LOAD_REQUEST_PLAYERS,
                Phase::Map { load, loaded },
            ) => {
                self.answer_load_request_players(state, peer, load);
                *loaded = true;
            }
            // The title the player displays or hides, on a loaded map only
            // (`game/Handlers/TitleHandler.rs`).
            (GAME_CMSG_TITLE_DISPLAY | GAME_CMSG_TITLE_HIDE, Phase::Map { load, loaded: true }) => {
                self.answer_title_display(state, peer, header, message, load);
            }
            // A drag in the inventory: where the item goes is a row, the rules are ASURA's, and
            // the client is told the placement back. `0x8072` is the client's own `9` bytes - the
            // item, the bag and the slot - and `0x013E` is the placement.
            (CLIENT_ITEM_MOVE, Phase::Map { load, .. }) => {
                self.answer_item_move(state, peer, message, &load.sheet, &load.map);
            }
            // The display mode of the cape, the headgear or a costume slot: the choice is kept,
            // echoed in `0x00EF`, and the body's hidden or shown piece follows in `0x006F`
            // (`recordings/client/raw/creation-armor-in-game-setting-unfiltered.jsonl` seq 482-490).
            (CLIENT_EQUIP_VISIBILITY, Phase::Map { load, .. }) => {
                self.answer_equip_visibility(state, peer, message, &load.sheet, &load.map);
            }
            // `GAME_CMSG_PING_REPLY` (`0x8009`, 10 bytes) and `GAME_CMSG_HEARTBEAT` (`0x800C`,
            // 2 bytes): the working implementation names both and discards both
            // (`ASURA/crates/asura-world/src/dispatch.rs:116-122`), because the reference does.
            (CLIENT_PING_REPLY | CLIENT_HEARTBEAT, Phase::Map { .. }) => {}
            // The client's movement. Four messages, four handlers, ported from the working
            // implementation's own (`ASURA/crates/asura-world/src/agent.rs`): `0x803E` asks for
            // a walk, `0x803D` reports where the client is and the direction it is walking in,
            // `0x8028` cancels, and `0x8047` is the stopping point a cancel carries.
            (CLIENT_MOVE_TO_COORD, Phase::Map { .. }) => {
                self.answer_move_to_coord(state, peer, message);
            }
            (CLIENT_MOVE_TO_COORD_WITH_DIR, Phase::Map { load, .. }) => {
                self.answer_position_update(state, peer, message);
                // The step the report moved the agent along, checked against the map's own
                // walls (`ASURA/crates/asura-world/src/dispatch.rs:44-54`).
                if let Some((from, to)) = state.take_portal_step() {
                    self.cross_portal(state, peer, &load.sheet, from, to);
                }
            }
            (CLIENT_CANCEL_MOVEMENT, Phase::Map { .. }) => {
                self.answer_cancel_movement(state, peer);
            }
            (
                CLIENT_LAST_POS_BEFORE_MOVE_CANCELED,
                Phase::Map { load, .. },
            ) => {
                self.answer_last_position(state, peer, message);
                // A correction the server accepted is a movement the reports lagged behind, so
                // it is checked for a doorway the same way a walk is
                // (`ASURA/crates/asura-world/src/dispatch.rs:60-68`).
                if let Some((from, to)) = state.take_portal_step() {
                    self.cross_portal(state, peer, &load.sheet, from, to);
                }
            }
            // The client's own in-game travel request. `ASURA/crates/asura-world/src/travel.rs`
            // answers it with the same cycle `/tp` ends in: a map this world hosts goes to
            // `begin_transfer`, and one it cannot serve is refused in the log.
            (CLIENT_PARTY_TRAVEL, Phase::Map { load, .. }) => {
                self.answer_party_travel(state, peer, message, &load.sheet);
            }
            // The client touched a travel object (`0x80C1`): named in the log and nothing more,
            // because a crossing is decided from the player's own step, not from the touch
            // (`ASURA/crates/asura-world/src/travel.rs:132-169`).
            (CLIENT_TRAVEL_INIT, Phase::Map { load, .. }) => {
                self.answer_travel_init(state, peer, message, &load.sheet);
            }
            // The client speaks: a line on a channel, or one of the reference's commands
            // (`ASURA/crates/asura-world/src/chat.rs`).
            (CLIENT_CHAT_MESSAGE, Phase::Map { load, .. }) => {
                self.answer_chat_message(state, peer, message, &load.sheet);
            }
            // The client drops `count` of an item (`GAME_CMSG_DROP_ITEM`, `0x802C`: the item as a
            // dword and the count as a byte). The working implementation's `drop_item`
            // (`ASURA/crates/asura-world/src/item.rs:187`) takes them off the stack and puts
            // **nothing on the wire**: both messages a drop could send crashed a live client -
            // `ITEM_REMOVE` with the stack re-created cloned the item, and the ground agent
            // (`0x0020`, `AgentType_Item`) crashed with that message as the log's last line -
            // and neither appears in any capture (`item.rs:236-246`). So the stack is the state
            // and silence is the answer.
            (CLIENT_DROP_ITEM, Phase::Map { load, .. }) => {
                self.answer_drop_item(peer, message, &load.sheet);
            }
            // `GAME_CMSG_UNEQUIP_ITEM` (`0x804F`): the working implementation answers it by
            // saying what it cannot do - the message carries no item id and no capture shows
            // what it means, and dragging the item out of the equipped bag works instead
            // (`ASURA/crates/asura-world/src/item.rs:555`).
            (CLIENT_UNEQUIP_ITEM, Phase::Map { .. }) => {
                self.answer_unequip_item(peer);
            }
            // The client's per-character preferences changed (a weapon set was ticked, say): the
            // whole blob is kept on the character's row, and **nothing is sent back** - on the
            // retail server only world updates follow the upload
            // (`recordings/client/feature/preferences/weapon-sets-toggle-20261124.jsonl` seq 476-483). The next load
            // hands the blob back in `0x00B5` (`Player::load_block`).
            (CLIENT_STORE_PREFERENCES, Phase::Map { load, .. }) => {
                self.answer_store_preferences(peer, message, &load.sheet);
            }
            // The client wears one of its items: the slot its kind is worn in, in the equipped
            // bag, with whatever was worn there taken off to the first free carrying slot - and
            // the agent's worn items sent again, which is the one thing the client cannot work
            // out for itself (`ASURA/crates/asura-world/src/item.rs:314-436`).
            (CLIENT_EQUIP_ITEM, Phase::Map { load, .. }) => {
                self.answer_equip_item(state, peer, message, &load.sheet, &load.map);
            }
            // A message this world does not answer, or one that arrived in a phase it has no
            // meaning in: said once per header, repeats are a count, and the connection stays
            // (`WorldSession::report_unanswered`). A map names the header by the protocol's own
            // name for it; the creation screen by its number.
            (other, _) => {
                let what = match phase {
                    Phase::Creation(_) => format!("0x{other:04X}"),
                    Phase::Map { .. } | Phase::Arriving => crate::server::protocol::label(other),
                };
                self.report_unanswered(state, peer, other, &what, message.len());
            }
        }
        true
    }

    /// The character's own row, as the load reads it - or the sheet a load falls back to when the row
    /// cannot be read (`CharacterSheet::missing`, the noun's own fallback).
    ///
    /// Reference: `Player::LoadFromDB`. The statement and the fallback are
    /// `game/src/Characters/Sheet.rs`'s and `DatabaseCharacters::sheet`'s; what this keeps is the one
    /// thing only the connection knows: which character its version message named.
    fn character_sheet(&self, version: &crate::server::protocol::GameVersion) -> CharacterSheet {
        let Some(pool) = self.characters.as_ref() else {
            return CharacterSheet::missing(version.character);
        };
        let characters = crate::characters::DatabaseCharacters::new(
            std::sync::Arc::clone(pool),
            self.log.clone(),
        );
        characters.sheet(&crate::characters::uuid_text(&version.character), version.character)
    }

    /// Tell this session how to learn the world is shutting down.
    ///
    /// The listener sets the flag and waits; the session reads it at the top of each turn and ends
    /// itself, which is the reference's kick (`WorldSessionMgr::KickAll`) in a tree whose sessions are
    /// tasks rather than objects in a loop.
    pub(crate) fn set_closing(&mut self, closing: std::sync::Arc<std::sync::atomic::AtomicBool>) {
        self.closing = Some(closing);
    }

    /// Whether the world has told this session to stop.
    pub(crate) fn closing(&self) -> bool {
        self.closing
            .as_ref()
            .is_some_and(|closing| closing.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// Run something against this connection's own agent, when it has one: in its running copy once
    /// the player is inside (`RunningCopy::with_body`, which also keeps where the body stands for later
    /// introductions), and the connection's own until then.
    ///
    /// `work` runs with the copy locked, so it must not reach the copy itself.
    pub(crate) fn with_agent<T>(
        &self,
        state: &mut Connection,
        work: impl FnOnce(&mut crate::agents::Agent) -> T,
    ) -> Option<T> {
        if state.in_world {
            let copy = self.my_copy(state)?;
            let mut copy = copy.lock().ok()?;
            return copy.with_body(state.player_id(), work);
        }
        state.agent.as_mut().map(work)
    }

    /// The running copy this connection's player is in, once the load has entered one.
    pub(crate) fn my_copy(
        &self,
        state: &Connection,
    ) -> Option<std::sync::Arc<std::sync::Mutex<crate::districts::RunningCopy>>> {
        let (map_id, district) = state.entered?;
        self.world.copy(map_id, district)
    }

    /// Draw this connection's player number and agent id from the copy it loads, once. A connection
    /// that already has them keeps them. A copy that cannot be reached leaves them undrawn, and the
    /// load names the creation instance's numbers, which the log says.
    fn draw_ids(&self, state: &mut Connection, map_id: u32, district: u32) {
        if state.id.is_some() {
            return;
        }
        let drawn = self.world.copy(map_id, district).and_then(|copy| {
            let mut copy = copy.lock().ok()?;
            Some((copy.allocate_player(), copy.allocate_agent()))
        });
        match drawn {
            Some(ids) => state.id = Some(ids),
            None => self.say(
                LogLevel::Warn,
                format!(
                    "map {map_id} district {district} has no running copy to draw this connection's numbers from"
                ),
            ),
        }
    }

    /// The outpost this world starts a fresh character in: `World.StartingOutpost`, or the lowest-id
    /// outpost it hosts when that row is absent, which is said in the log rather than hidden.
    ///
    /// R12 gives a new character exactly one unlock; R14 places a load at the character's last outpost.
    pub(crate) fn starting_outpost(&self) -> Option<&crate::world::MapEntry> {
        // The rule is the world's (`crate::world::first_outpost`), over the maps it hosts and the
        // number from its settings.
        crate::world::first_outpost(self.world.maps(), self.world.settings().starting_outpost)
    }

    /// A map's load: the block the world sends unasked, the ping pair, and everything the load
    /// decides before the client's first ask - after which the connection is served on that map.
    ///
    /// The client asks and the world answers, in the order a working server measured
    /// (`recordings/gwps/world/load-stream.log`): `0x8091` wants the items and is answered with the
    /// inventory stream and the map's record, `0x8088` wants the entry point and is answered with
    /// one `0x0196` frame - a point of this map's own list (scattered per R13), a doorway's landing
    /// or the saved position - and `0x8090` wants the players and ends the load
    /// (`game/Handlers/InstanceHandler.rs`). The ticks come from the map's clock once the load is
    /// over, not from the entry-point answer. The player's own four party frames are part of the
    /// players answer; what is not sent is named here rather than implied: the map's other agents
    /// (the agent stream of step 6), and the PvP halves carry the empty values a fresh character has.
    fn load_map(
        &self,
        live: &mut Live,
        map: &crate::world::MapEntry,
        version: &GameVersion,
        district: u32,
        language: u8,
    ) {
        let peer = live.peer.clone();
        let peer = peer.as_str();
        let state = &mut live.state;
        let sheet = self.character_sheet(version);
        state.character = Some(sheet.uuid);
        // This connection's own numbers, drawn from its copy before anything names them. The first
        // message that names it is the instance's record below: its first field is the player number,
        // the same number the load's party frames carry - retail's is 1 on one map and 3 on the next,
        // in `0x019A` and in `0x01CC` alike (`recordings/client/feature/vitals/retail-map-change.jsonl`
        // seq 71 and 953, 1274 and 2267). Drawn after it, the record said 1 on every load while every
        // later message named the drawn id (`kryta-map-change.jsonl` seq 974 and 1696).
        self.draw_ids(state, map.id, district);
        // 1 for every load: the reference hardcodes it (`ASURA/crates/asura-world/src/map.rs:34-42`).
        let is_explorable = 1;
        let mut frames = vec![
            instance_packets::instance_load_head(),
            instance_packets::instance_player_data_start(),
            instance_packets::instance_load_player_name(&sheet.name),
            instance_packets::instance_load_info(
                state.player_id(),
                map.id as u16,
                is_explorable,
                district,
                language,
                0,
            ),
        ];
        // The exploration grid, right after the instance's record: that is where a live server
        // sends it, once per instance (`ASURA/crates/asura-world/src/map.rs:22-48`), and a client
        // without it asserts on its own world map the first time the map view opens
        // (`GmMapView.cpp(1731)`, client build 39112).
        let grid = crate::maps::cartography::init_frames(crate::maps::cartography::grid_for(
            map.id,
        ));
        frames.extend(grid);
        // And the destinations it can resolve, in the batches a load uses - the working
        // implementation sends these in the same phase (`ASURA/crates/asura-world/src/map.rs:49-58`).
        let (table, notes) = crate::maps::instance_table::table_for(self.world.maps());
        for note in &notes {
            self.say(
                LogLevel::Warn,
                format!("Gameplay connection from {peer}: instance table: {note}"),
            );
        }
        frames.extend(table.frames());
        let bytes: usize = frames.iter().map(Vec::len).sum();
        self.queues.send(&frames);
        self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: {} is loading - {} message(s), {} bytes: the load head, the player-data start, the name '{}', the instance's record (district {district}, language {language}), the exploration grid ({} x {}, nothing explored) and the instance table ({} pair(s)).",
                    map.label(),
                    frames.len(),
                    bytes,
                    sheet.name,
                    crate::maps::cartography::grid_for(map.id).0,
                    crate::maps::cartography::grid_for(map.id).1,
                    table.pairs.len()
                ),
            );

        // The unasked pair the measured load follows the head block with.
        self.send(
            peer,
            &[misc_packets::ping_request(), misc_packets::ping_reply(0x14)],
            "the ping pair",
        );

        let inventory = self.load_inventory(&sheet);
        // The instant the last tick went out, so the next one carries how long it really has been.
        let last_tick = std::time::Instant::now();
        // Where the character stands, chosen once: the entry-position answer and the agent the load
        // creates have to be the same place. The saved position is read here, once, because it is what
        // a reconnect to the map the character left resumes at (R14,
        // `ASURA/crates/asura-world/src/agent.rs:531-545`).
        let saved = self.saved_position(&sheet);
        let entry = self.entry_point(state, map, saved);
        let load_started = std::time::Instant::now();
        // The character as the load is told it: the two ids it is named by, where it stands, what it
        // wears. Everything here is decided once, before the first ask, because the entry position,
        // the block and the player record all have to name the same place.
        let agent = state.agent_id();
        let player = state.player_id();
        let position = entry
            .map(|point| (point.0, point.1))
            .unwrap_or((0.0, 0.0));
        let plane = entry.map(|point| point.2).unwrap_or(0);
        // The entry point's own facing (its spawn point's angle, or a doorway arrival's), and
        // `(1, 0)` when it states none - `map_spawns.rs:44-53`.
        let direction = entry.map(|point| point.3).unwrap_or((1.0, 0.0));
        // The look the client builds the model from: the character's own bits, or the world's default
        // when its row carries none (an all-zero word is `Profession_None`, which the client cannot
        // draw).
        let appearance = if sheet.appearance == 0 {
            self.world.settings().appearance
        } else {
            sheet.appearance
        };
        // The item ids the agent is drawn wearing, taken from the equipped bag. A slot the character
        // wears nothing in is zero.
        // The nine-dword list is the client's wire order, which is not the equipped bag's own order:
        // a piece's cell in the bag and its position here are two numbers, and the table names both
        // (`config/flavors/Vanilla/World/creation/worn_slots.json`).
        let mut equipped = [0u32; 9];
        if let Some(bag) = crate::creation::equipped_bag(self.world.creation()) {
            for item in inventory.items_in(bag.id) {
                if let Some(slot) = crate::creation::wire_slot(self.worn(), item.item_type)
                    && let Some(held) = equipped.get_mut(slot as usize)
                {
                    *held = item.id;
                }
            }
        }
        // The display mode the character last chose (`0x8057`), and the worn list without what it
        // hides on this kind of map: the client's own body draws what the list names, so the list
        // is the only way a hidden piece stays off it
        // (`research/Rurik/toolkit/authsrv/visstatus.py`, `strip_visual`). A read that fails is
        // the default, every slot shown.
        let visibility = crate::characters::visibility::load_flags(
            self.characters().and_then(|characters| {
                characters
                    .visibility_flags(&crate::characters::uuid_text(&sheet.uuid))
                    .unwrap_or(None)
            }),
        );
        let equipped = crate::characters::visibility::strip_visual(
            equipped,
            visibility,
            self::is_explorable(map),
        );
        let told = crate::agents::Player {
            agent,
            player,
            position,
            plane,
            direction,
            appearance,
            equipped,
            visibility,
            gold: sheet.gold,
            profession: sheet.profession,
            unlocked_professions: sheet.unlocked_professions,
            level: sheet.level,
            name: sheet.name.clone(),
        };
        // The map's clock: ASURA's `Instance::run` owns one per map and wakes on its own interval
        // (`ASURA/crates/asura-world/src/instance.rs:394-403`), independent of anything a client sends -
        // "a map still ticks every interval, it just no longer owns a task that sleeps". A tick driven
        // by the socket's own read timeout is starved by exactly the traffic it should be pacing (each
        // arriving message restarts the wait), and a starving clock is a doorway crossed late.
        //
        // So the deadline is **absolute**: `next_tick` moves by one period from the tick that fired,
        // whatever the client sends in between.
        let period = std::time::Duration::from_millis(u64::from(self.world.settings().simulation_tick_ms));
        let next_tick = std::time::Instant::now() + period;

        let load = MapLoad {
            map: map.clone(),
            sheet,
            inventory,
            entry,
            load_started,
            state: told,
        };
        let clock = MapClock {
            period,
            next_tick,
            last_tick,
        };
        live.phase = Phase::Map {
            load: Box::new(load),
            loaded: false,
        };
        live.clock = Some(clock);
    }



    /// Write where the destination puts the character before the redirect, or clear the saved position
    /// when the trigger states none.
    ///
    /// `ASURA/crates/asura-world/src/travel.rs:446-468`: best-effort - a failed write must not refuse a
    /// travel the player asked for, and a spawn point is the worst case if it does.
    pub(crate) fn place_for_travel(
        &self,
        destination: &crate::world::MapEntry,
        landing: Option<(f32, f32)>,
        sheet: &CharacterSheet,
    ) {
        let Some(pool) = self.characters.as_ref() else {
            return;
        };
        let repository =
            crate::characters::DatabaseCharacters::new(std::sync::Arc::clone(pool), self.log.clone());
        let uuid = crate::characters::uuid_text(&sheet.uuid);
        match landing {
            Some((x, y)) => {
                let position = crate::characters::Position {
                    map_id: destination.id,
                    x,
                    y,
                    plane: 0,
                };
                if let Err(error) = repository.record_position(&uuid, &position) {
                    self.say(
                        LogLevel::Warn,
                        format!(
                            "The landing point for map {} was not written ({error}); the destination's spawn list answers instead.",
                            destination.id
                        ),
                    );
                }
            }
            None => {
                if let Err(error) = repository.forget_position(&uuid) {
                    self.say(
                        LogLevel::Warn,
                        format!(
                            "The saved position was not cleared for the travel to map {} ({error}); the destination may resume where the character stood.",
                            destination.id
                        ),
                    );
                }
            }
        }
    }

    /// The position this character was saved at, or `None` when it has never been saved.
    ///
    /// `ASURA/crates/asura-world/src/connection.rs:257-261`: read once, at the load, and handed to the
    /// entry rule. `pos_plane IS NULL` is what "never saved" means
    /// (`ASURA/crates/asura-store/src/state/character.rs:226-246`).
    fn saved_position(&self, sheet: &CharacterSheet) -> Option<crate::characters::Position> {
        let pool = self.characters.as_ref()?;
        let repository =
            crate::characters::DatabaseCharacters::new(std::sync::Arc::clone(pool), self.log.clone());
        match repository.position(&crate::characters::uuid_text(&sheet.uuid)) {
            Ok(position) => position,
            Err(error) => {
                self.say(
                    LogLevel::Warn,
                    format!(
                        "The character's saved position cannot be read ({error}); the entry rule places it without one."
                    ),
                );
                None
            }
        }
    }

    /// One point of a map's own spawn list, scattered by the world's setting (R13) - or, when the
    /// travel this connection claimed was a doorway crossing, the landing that doorway states (R21).
    ///
    /// The rule is the agent's own and lives in `crate::agents::entry_point`
    /// (`game/src/Agents/Entry.rs`, ASURA's `Standing::at_spawn`/`arrival`/`resume`, `agent.rs:460-545`);
    /// what this connection adds is the three things the rule needs that only it knows: the landing the
    /// claimed travel stated, the position the character was saved at, and the world's scatter.
    fn entry_point(
        &self,
        state: &Connection,
        map: &crate::world::MapEntry,
        saved: Option<crate::characters::Position>,
    ) -> Option<(f32, f32, u16, (f32, f32))> {
        let landing = state.landing.map(|claimed| {
            crate::agents::Landing {
                map_id: claimed.map_id,
                x: claimed.landing.x,
                y: claimed.landing.y,
                plane: claimed.landing.plane,
                facing: claimed.facing,
            }
        });
        crate::agents::entry_point(&crate::agents::Entering {
            map,
            spawns: self.world.spawns(),
            landing,
            saved,
            scatter: self.world.settings().spawn_scatter,
        })
    }


    /// Queue whole frames for this connection's socket, and say so (`WorldSession::SendPacket`: the socket
    /// scrambles and writes them, `Server/WorldSocket.rs`).
    ///
    /// The report is `Debug`: a batch this world was asked for is an event. A periodic frame is not - the
    /// simulation tick goes through [`WorldSession::send_quiet`] instead, because here it would write one
    /// line every `World.SimulationTickMs` for every connection (`docs/port/03-tracing.md`, which reports
    /// the tick by its effect rather than by a line).
    ///
    /// Answers whether the socket is still there to write them.
    pub(crate) fn send(&self, peer: &str, frames: &[Vec<u8>], what: &str) -> bool {
        self.send_with(LogLevel::Debug, peer, frames, what)
    }

    /// Send a batch whose report is routine: a periodic frame, which is a `Trace` line - below both
    /// the console (`Info`) and the default log file (`Debug`), so it appears only when asked for.
    pub(crate) fn send_quiet(&self, peer: &str, frames: &[Vec<u8>], what: &str) -> bool {
        self.send_with(LogLevel::Trace, peer, frames, what)
    }

    fn send_with(&self, level: LogLevel, peer: &str, frames: &[Vec<u8>], what: &str) -> bool {
        if self.queues.is_closed() {
            self.say(
                LogLevel::Warn,
                format!("Gameplay connection from {peer} could not be answered: its socket has closed."),
            );
            return false;
        }
        // The capture records the wire layer: the plaintext frame, header first, before ARC4
        // (`game/Server/Capture.rs`, and `docs/port/02-wire.md` for why the layer is stated).
        for frame in frames {
            if frame.len() >= 2 {
                crate::server::capture::record("StoC", u16::from_le_bytes([frame[0], frame[1]]), frame);
            }
        }
        self.queues.send(frames);
        self.say(
            level,
            format!(
                "Gameplay connection from {peer}: {what} answered with {} message(s), {} bytes.",
                frames.len(),
                frames.iter().map(Vec::len).sum::<usize>()
            ),
        );
        true
    }
}

/// Seconds since the unix epoch, the clock the district hold counts on (R37).
fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

impl Session for WorldSession {
    /// The socket's side of the connection (`WorldSocket`): the handshake, then the session is handed to
    /// the world (`WorldSessionMgr::AddSession`), and the socket reads, queues and writes until the
    /// connection ends. The world unloads the session once the socket has gone
    /// (`WorldSessionMgr::UpdateSessions`): its place in the district is given back and its position is
    /// written there, in `WorldSession::logout`.
    fn run(self: Box<Self>, mut io: SessionIo) -> SessionFuture {
        Box::pin(async move {
            let mut state = Connection::new();
            let Some((peer, mut crypt, arrival, creation)) =
                self.converse(&mut state, &mut io).await
            else {
                crate::server::capture::flush();
                return;
            };
            let queues = std::sync::Arc::clone(&self.queues);
            let world = std::sync::Arc::clone(&self.world);
            let live = std::sync::Arc::new(crate::server::world_session_mgr::LiveSession {
                session: *self,
                live: std::sync::Mutex::new(Live {
                    peer: peer.clone(),
                    state,
                    phase: Phase::Arriving,
                    creation: Creation::start(),
                    clock: None,
                    arrival: Some(arrival),
                }),
            });
            world.sessions().add_session(std::sync::Arc::clone(&live));
            crate::server::world_socket::run(&live.session, &queues, &mut io, &peer, &mut crypt, creation)
                .await;
            // The last frames of a connection are the ones a diagnostic capture exists for, and a
            // session that ends quietly would leave them in the capture's buffer until the process is
            // killed (`server/Capture.rs`, FLUSH_EVERY). Flush them here, where the connection ends.
            crate::server::capture::flush();
        })
    }
}

/// Read exactly as many bytes as the slice holds.
async fn read_exactly(io: &mut SessionIo, out: &mut [u8]) -> Result<(), String> {    let mut filled = 0;
    while filled < out.len() {
        match io.read(&mut out[filled..]).await {
            Ok(0) => return Err("the peer closed".to_string()),
            Ok(count) => filled += count,
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(())
}

impl WorldSession {
    /// The socket has gone, and the world unloads the session (`WorldSession::LogoutPlayer`, from
    /// `WorldSessionMgr::UpdateSessions`): its place in the district is given back.
    ///
    /// The copy itself stays open - R37 holds an outpost for 15 minutes of inactivity and R40
    /// disposes exactly as the lifecycle says - so this only keeps the count honest.
    pub(crate) fn logout(&self, live: &mut Live) {
        let state = &mut live.state;
        // The position the character leaves at is written before the place is given back: after the
        // take below this connection no longer knows which map it was in, and the copy no longer holds
        // the body.
        self.save_position(state);
        state.in_world = false;
        let copy = self.my_copy(state);
        if let Some((map_id, district)) = state.entered.take()
            && let Ok(mut districts) = self.world.districts().lock()
        {
            districts.leave(map_id, district, unix_now());
        }
        // And the body is taken back out of everyone else's world: the player destroyed, then its agent
        // removed, in that order (`ASURA/crates/asura-world/src/instance.rs:466-473`, `farewell`).
        if let Some(copy) = copy
            && let Ok(mut copy) = copy.lock()
            && let Some(peer) = copy.leave(state.player_id())
        {
            let frames = crate::districts::farewell(peer.player_id, peer.agent_id);
            copy.broadcast(peer.player_id, &frames);
        }
    }

    /// One step of the map's clock: advance this agent by `elapsed`, and answer the waypoint it crossed
    /// and the doorway its own movement crossed.
    ///
    /// `ASURA/crates/asura-world/src/instance.rs:290-308`, `Instance::step`: the agents are advanced
    /// first, and **the doorway is tested on the segment the advance walked** - `before` to `after`,
    /// where both are this server's own copy - because that is the position the client is drawn from. A
    /// crossing found here is served immediately (`connection.rs:498-502`, biased ahead of everything).
    fn step_map(&self, state: &mut Connection, elapsed: std::time::Duration) -> StepOutcome {
        let map_id = state.map_id();
        self.with_agent(state, |agent| {
            let before = agent.position;
            let waypoint = agent.advance(elapsed.as_secs_f32());
            let after = agent.position;
            let crossed = if before != after {
                self.world.portals().crossed(map_id, before, after)
            } else {
                None
            };
            let walk = waypoint.map(|waypoint| {
                agent_packets::agent_move_to_point(
                    agent.agent_id,
                    (waypoint.pos.x, waypoint.pos.y),
                    waypoint.pos.plane,
                    agent.plane,
                )
                .1
            });
            (crossed.map(|_| (before, after)), walk)
        })
        .unwrap_or((None, None))
    }

    /// Save where the character stood, so a later load resumes there (R14).
    ///
    /// `ASURA/crates/asura-world/src/connection.rs:405-423`: written when the player leaves, and **not**
    /// when the connection was moved by a travel (the seat and the position belong to the connection
    /// the client is about to open), and never from the creation instance - that map is a conversation
    /// rather than a place, and saving it would strand the character there on the next login.
    fn save_position(&self, state: &mut Connection) {
        if state.moved {
            return;
        }
        let Some(map) = self.map(state) else {
            return;
        };
        if map.is_creation() {
            return;
        }
        let Some(uuid) = state.character else {
            return;
        };
        let Some(((x, y), plane)) = self.with_agent(state, |agent| (agent.position, agent.plane))
        else {
            return;
        };
        let Some(pool) = self.characters.as_ref() else {
            return;
        };
        let repository =
            crate::characters::DatabaseCharacters::new(std::sync::Arc::clone(pool), self.log.clone());
        let position = crate::characters::Position {
            map_id: map.id,
            x,
            y,
            plane: plane as i16,
        };
        if let Err(error) = repository.record_position(&crate::characters::uuid_text(&uuid), &position)
        {
            self.say(
                LogLevel::Warn,
                format!(
                    "The character's position at ({x:.1}, {y:.1}) plane {plane} on map {} was not saved: {error}",
                    map.id
                ),
            );
        }
    }

    /// The map this connection loaded, when it loaded one.
    fn map(&self, state: &Connection) -> Option<crate::world::MapEntry> {
        let map_id = state.map_id();
        self.world.maps().iter().find(|map| map.id == map_id).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::character::creation_player_block;
    use crate::server::packets::creation_load_block;
    use crate::server::packets::{character_packets, item_packets, title_packets};
    use crate::server::protocol::GameVersion;
    use crate::world::{map_kind, MapEntry};
    use shared::cryptography::handshake::{self, CLIENT_SEED_HEADER, KEY_LEN, MASTER_SECRET_LEN};
    use std::io::{Read, Write};
    use std::sync::Arc;

    /// The world a test serves: world 2, the character-creation instance and one outpost.
    fn world() -> World {
        let mut world = World::new(2);
        world.set_maps(
            vec![
                MapEntry {
                    id: 0,
                    kind: Some(map_kind::CREATION),
                    file_id: 0,
                    name: "Character creation".to_string(),
                    instance_value: None,
                },
                MapEntry {
                    id: 148,
                    kind: Some(map_kind::OUTPOST),
                    file_id: 113_021,
                    name: "Ascalon City (pre-Searing)".to_string(),
                    instance_value: Some(0xBB14_F539),
                },
            ],
            vec![crate::maps::MapSpawn {
                map_id: 148,
                index: 0,
                x: 9541.87,
                y: 4796.46,
                plane: 0,
                angle: None,
            }],
        );
        assert_eq!(world.maps().len(), 2);

        // And the creation content, which the same start-up pass reads: a screen with no items has no
        // inventory model to draw.
        let (bags, items, sets) = world
            .load_creation(
                    "../config/flavors/Vanilla/World/creation/inventory.json",
                    "../config/flavors/Vanilla/World/creation/equipment.json",
                    Some(std::path::Path::new("../config/flavors/Vanilla/World/creation/worn_slots.json")),
                    &Log::new(),
                )
            .expect("the creation data");
        assert_eq!((bags, items, sets), (6, 7, 32), "the reference's counts, less its two backpack stacks");
        world.set_templates(templates_from(world.creation().definitions()));
        world
    }

    fn factory(log: Log, world: std::sync::Arc<World>, master: [u8; MASTER_SECRET_LEN]) -> shared::network::socket::SessionFactory {
        Arc::new(move || {
            Box::new(WorldSession::new(log.clone(), &world).with_master(master)) as Box<dyn Session>
        })
    }
    /// The world's loop while a test runs: `World::update` on a thread of its own, every millisecond, as
    /// the program's `WorldUpdateLoop` calls it (`worldserver/src/main.rs`). Every message a session
    /// handles is handled there, so a test with sessions needs it running.
    struct Updating {
        stop: Arc<std::sync::atomic::AtomicBool>,
        thread: Option<std::thread::JoinHandle<()>>,
    }

    fn updating(world: &Arc<World>) -> Updating {
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let thread = {
            let world = Arc::clone(world);
            let stop = Arc::clone(&stop);
            std::thread::spawn(move || {
                let mut previous = std::time::Instant::now();
                while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                    let now = std::time::Instant::now();
                    world.update(now.duration_since(previous));
                    previous = now;
                }
            })
        };
        Updating {
            stop,
            thread: Some(thread),
        }
    }

    impl Drop for Updating {
        fn drop(&mut self) {
            self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
    }

    /// A session the listener has told the world is closing answers nothing and ends (`KickAll`,
    /// `WorldSessionMgr.cpp:220`): its next turn is its last, which is what lets its tail give the
    /// district place back and write the position instead of being dropped mid-future.
    #[test]
    fn a_session_told_the_world_is_closing_ends_without_answering() {
        let log = Log::new();
        let world = Arc::new(world());
        let _updating = updating(&world);
        let closing = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let factory: shared::network::socket::SessionFactory = {
            let log = log.clone();
            let world = Arc::clone(&world);
            let closing = Arc::clone(&closing);
            Arc::new(move || {
                let mut session = WorldSession::new(log.clone(), &world)
                    .with_master([0x5Bu8; MASTER_SECRET_LEN]);
                session.set_closing(Arc::clone(&closing));
                Box::new(session) as Box<dyn Session>
            })
        };
        let mut manager = shared::network::socket_mgr::SocketMgr::new(factory);
        let port = manager.start_network("127.0.0.1", 0, 1).unwrap();
        let mut client = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();

        let version = GameVersion {
            version: 39167,
            h0008: 1,
            map_token: 99,
            map_id: 0,
            player_token: 1,
            account: [0; 16],
            character: [0; 16],
            h0038: 0,
            h003c: 0,
        };
        client.write_all(&version.encode()).unwrap();

        let mut byte = [0u8; 1];
        let mut total = 0;
        while let Ok(read) = client.read(&mut byte) {
            if read == 0 {
                break;
            }
            total += read;
        }
        assert_eq!(total, 0, "a kicked connection is closed without a word");

        manager.stop_network();
        log.shutdown();
    }

    /// The map's clock decides a doorway: `ASURA/crates/asura-world/src/instance.rs:290-308` advances the
    /// agent and tests the segment **the advance walked**, so a walk that carries the character into an
    /// arch is crossed by the server's own copy - no client report has to straddle the wall, which is
    /// what made a click-walk into a door late.
    #[test]
    fn the_map_clock_crosses_a_doorway_its_own_walk_reached() {
        let arch = crate::maps::Arch {
            from_map: 148,
            idx: 0,
            to_map: Some(146),
            // The wall map 148 states, as `data/sql/base/db_world/0012-map-content.sql` holds it.
            from: (7523.469, 5129.551),
            to: (7055.75, 5592.349),
        };
        let mut prepared = world();
        prepared.set_portals(crate::maps::Portals::new(vec![arch], 250.0));
        let prepared = std::sync::Arc::new(prepared);
        let session = WorldSession::new(Log::new(), &prepared);
        let mut state = Connection::new();
        state.entered = Some((148, 1));
        // The agent is on the near side of the arch, walking a straight line through it, at the world's
        // own speed.
        let speed = prepared.settings().agent_speed;
        let mut agent = crate::agents::Agent::new(1, (7277.4, 5417.9), 0, (1.0, 0.0), speed);
        let walked = agent.begin_walk(vec![crate::terrain::Waypoint {
            pos: crate::terrain::Pos {
                x: 7184.3,
                y: 5307.3,
                plane: 0,
            },
            trap_id: 0,
        }]);
        assert!(walked.is_some(), "the walk starts");
        state.place_agent(agent);

        // One step of the clock, long enough to carry the agent over the wall - and no client report
        // anywhere near it.
        let (crossed, _) = session.step_map(&mut state, std::time::Duration::from_millis(500));
        let (from, to) = crossed.expect("the clock crossed the arch the walk reached");
        assert!(from != to, "the segment is the advance's own");
        assert!(
            prepared
                .portals()
                .crossed(148, from, to)
                .is_some_and(|crossed| crossed.to_map == Some(146)),
            "and it is the arch that leads to 146"
        );
    }

    /// `ASURA/crates/asura-world/src/player.rs:60-74`: the doorway test consumes the segment between two
    /// finite reports, once, and a point reported twice is not a step at all. A simulation tick between
    /// the reports must not shorten it, which is why the segment is kept beside the agent.
    #[test]
    fn a_reported_step_is_the_segment_between_two_reports_and_is_consumed_once() {
        let mut session = Connection::new();
        session.start_portal_position((7277.4, 5417.9));
        session.record_portal_step((7277.4, 5417.9));
        assert!(
            session.take_portal_step().is_none(),
            "a report of the point the character entered at is not a step"
        );
        session.record_portal_step((7184.3, 5307.3));
        assert_eq!(
            session.take_portal_step(),
            Some(((7277.4, 5417.9), (7184.3, 5307.3))),
            "the step is the pair of reports"
        );
        assert!(
            session.take_portal_step().is_none(),
            "a step is consumed once, so a second message cannot cross the same wall"
        );
        session.record_portal_step((7184.3, 5307.3));
        assert!(
            session.take_portal_step().is_none(),
            "a report of the same point is not a step"
        );
    }

    #[test]
    fn a_travel_request_names_the_instance_in_its_first_two_bytes() {        // The client's own frame, as the working implementation's log records it: `B1 80 | 94 00 | 02 |
        // 00 00 | 0...` - the header `0x80B1`, then the instance. `0x00B1` is another message (the
        // server's own party update).
        let mut message = vec![0xB1, 0x80];
        message.extend_from_slice(&148u16.to_le_bytes());
        message.extend_from_slice(&[0x02, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(message.len(), 9, "the frame is nine bytes");
        assert_eq!(
            u16::from_le_bytes([message[0], message[1]]),
            CLIENT_PARTY_TRAVEL,
            "the header is the party travel's"
        );
        assert_eq!(
            u16::from_le_bytes([message[2], message[3]]),
            148,
            "and the instance is at its head"
        );
    }

    /// The templates a test's world runs with, built from the creation content's own definitions: what
    /// the world program reads back from its table, without a database.
    fn templates_from(items: Vec<crate::creation::Item>) -> Vec<crate::data_stores::ItemDefinition> {        items
            .iter()
            .enumerate()
            .map(|(index, item)| crate::data_stores::ItemDefinition {
                id: index as i64 + 1,
                file_id: item.file_id,
                item_type: item.item_type,
                dye_tint: item.dye_tint,
                dye_colors: item.dye_colors,
                materials: item.materials,
                unk1: item.unk1,
                flags: item.flags,
                value: item.value,
                model_id: item.model_id,
                quantity: item.quantity,
                profession: item.profession,
                name: item.name.clone(),
                modifiers: item.modifiers.clone(),
            })
            .collect()
    }

    /// Read whole frames off a scrambled connection until the message that ends a load, and answer
    /// every frame that arrived: its header and its bytes.
    fn read_load_frames(
        client: &mut std::net::TcpStream,
        reading: &mut common::cryptography::Arc4,
    ) -> Vec<(u16, Vec<u8>)> {
        let load = read_frames_until(client, reading, instance_packets::INSTANCE_LOAD_FINISH);
        read_title_frames(client, reading);
        load
    }

    fn read_title_frames(
        client: &mut std::net::TcpStream,
        reading: &mut common::cryptography::Arc4,
    ) -> Vec<(u16, Vec<u8>)> {
        read_frames_until(
            client,
            reading,
            crate::server::packets::title_packets::TITLE_RANK_DISPLAY,
        )
    }

    /// Read whole frames off a scrambled connection until `terminal` arrives, answering every frame.
    fn read_frames_until(
        client: &mut std::net::TcpStream,
        reading: &mut common::cryptography::Arc4,
        terminal: u16,
    ) -> Vec<(u16, Vec<u8>)> {
        read_frames_until_n(client, reading, terminal, 1)
    }

    /// The same, but waiting for the `times`-th `terminal`: a load's manifest carries two ends.
    fn read_frames_until_n(
        client: &mut std::net::TcpStream,
        reading: &mut common::cryptography::Arc4,
        terminal: u16,
        times: usize,
    ) -> Vec<(u16, Vec<u8>)> {
        let mut frames = Vec::new();
        let mut pending: Vec<u8> = Vec::new();
        let mut seen = 0usize;
        loop {
            match crate::server::protocol::decode_game_message(&pending, false) {
                Ok((frame, used)) => {
                    let header = frame.header();
                    assert_eq!(pending.len(), used);
                    frames.push((header, std::mem::take(&mut pending)));
                    if header == terminal {
                        seen += 1;
                        if seen == times {
                            return frames;
                        }
                    }
                }
                Err(crate::server::protocol::FrameError::Incomplete { needed }) => {
                    // Leave the next frame, and its ciphertext, for the next read.
                    let present = pending.len();
                    pending.resize(needed, 0);
                    let incoming = &mut pending[present..];
                    client.read_exact(incoming).expect("the load keeps arriving");
                    reading.apply(incoming);
                }
                Err(error) => panic!("a frame of the load did not frame: {error}"),
            }
        }
    }

    #[test]
    fn a_gameplay_connection_is_answered_with_the_creation_block() {
        // The whole conversation a client makes, played by a test: the version message, the seed
        // exchange, and the block the world sends unasked. The master is fixed so the test can read
        // what a client would read.
        let log = Log::new();
        let world = Arc::new(world());
        let _updating = updating(&world);
        let master = [0x5Au8; MASTER_SECRET_LEN];

        let mut manager = shared::network::socket_mgr::SocketMgr::new(factory(
            log.clone(),
            Arc::clone(&world),
            master,
        ));
        let port = manager.start_network("127.0.0.1", 0, 1).unwrap();
        let mut client = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();

        // 1. The 64-byte version message, as the client sends it.
        let version = GameVersion {
            version: 39167,
            h0008: 1,
            map_token: 2,
            map_id: 0,
            player_token: 0xA2E3_DB8C,
            account: [0xAA; 16],
            character: [0; 16],
            h0038: 0,
            h003c: 0,
        };
        client.write_all(&version.encode()).unwrap();

        // 2. The seed: a public value with one byte set, so the arithmetic is cheap.
        let mut public = [0u8; handshake::PUBLIC_LEN];
        public[0] = 2;
        let mut seed = CLIENT_SEED_HEADER.to_le_bytes().to_vec();
        seed.extend_from_slice(&public);
        client.write_all(&seed).unwrap();

        // 3. The server's seed: the master XORed with the shared secret.
        let mut answer = [0u8; handshake::SERVER_SEED_LEN];
        client.read_exact(&mut answer).unwrap();
        assert_eq!(&answer[..2], &0x1601u16.to_le_bytes());

        let shared = handshake::shared_secret(&public).unwrap();
        for index in 0..MASTER_SECRET_LEN {
            assert_eq!(answer[2 + index] ^ shared[index], 0x5A, "the master is the one drawn");
        }

        // 4. The block: scrambled with the key both sides derive, and it is exactly the creation
        // block - the load head and the creation start, which is what a working server sends.
        let mut block = vec![0u8; creation_load_block().len()];
        client.read_exact(&mut block).unwrap();
        let key: [u8; KEY_LEN] = handshake::derive_key(&master);
        let mut opening = common::cryptography::Arc4::new(&key);
        opening.apply(&mut block);
        assert_eq!(block, creation_load_block());
        assert_eq!(block, vec![0x7C, 0x01, 0x3F, 0x3F, 0x00, 0x00, 0x89, 0x01]);

        // 5. The creation screen's first ask: the player-data block, whole and in order.
        let expected = creation_player_block(world.creation().into(), &Creation::start());
        let expected_bytes: usize = expected.iter().map(Vec::len).sum();
        let mut ask = vec![0x89, 0x80];
        let mut sending = common::cryptography::Arc4::new(&key);
        // The client's own outbound stream: the version message and the seed were plaintext, so its
        // cipher starts here.
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();

        let mut answered = vec![0u8; expected_bytes];
        client.read_exact(&mut answered).unwrap();
        opening.apply(&mut answered);

        let mut whole = Vec::new();
        for frame in &expected {
            whole.extend_from_slice(frame);
        }
        assert_eq!(answered, whole, "the player-data block is the reference's order");

        // The headers in order, which is what the client dispatches on.
        let mut at = 0;
        let mut headers = Vec::new();
        for frame in &expected {
            headers.push(u16::from_le_bytes([frame[0], frame[1]]));
            at += frame.len();
        }
        assert_eq!(at, answered.len(), "every byte is accounted for");
        // The order the reference sends: the player-data start, the item stream (a bag's own item,
        // the bag, then each item and its slot), the weapon sets and the gold, then the player's own
        // state, and finally the player-data end.
        assert_eq!(headers[0], 0x0186, "instance_player_data_start");
        assert_eq!(headers[1], 0x0144, "the item stream opens");
        assert_eq!(
            *headers.last().unwrap(),
            0x018A,
            "instance_player_data_done"
        );
        for header in [
            0x013F, 0x0161, 0x013E, // a bag, its items, and where each sits
            0x0148, 0x0147, 0x0141, // the active weapon set, four weapon sets, the gold
            0x00EA, 0x00EB, 0x00EC, 0x00ED, // the four faction caps
            0x0037, 0x00B7, 0x00B6, 0x00DA, 0x00DB, 0x00E9, 0x003A,
            0x009F, // energy, health, and the third property
        ] {
            assert!(headers.contains(&header), "header 0x{header:04X} is in the block");
        }
        let item_count = headers.iter().filter(|header| **header == 0x0161).count();
        assert!(item_count > 7, "the screen is sent the profession's equipment too");

        // 6. The screen chooses another campaign and profession (`0x8060`: campaign, profession).
        // GWPS answers `GameSrv_HandleCharCreationChangeProf`'s own way, and this is the
        // step whose omission crashed the client: it keeps holding a set the server no longer names,
        // so the old pieces come off (`0x014D`) before the new ones are created (`0x0161`) and placed
        // (`0x013E`). The profession is told in between (`0x00B7`), and nothing else is.
        let tables = world.creation();
        let previous_set = tables.inventory(0, 1);
        let previous = previous_set.equipped_items();
        let next_set = tables.inventory(1, 2);
        let next = next_set.equipped_items();
        let equipped_bag = crate::creation::equipped_bag(tables)
            .expect("the creation data names an equipped bag")
            .id;
        let mut expected: Vec<Vec<u8>> = Vec::new();
        for item in &previous {
            expected.push(item_packets::item_remove(item_packets::ITEM_STREAM, item.id));
        }
        expected.push(character_packets::player_update_profession(
            CREATION_AGENT,
            2,
            0,
            0,
        ));
        expected.push(character_packets::update_unlocked_skills(&[]));
        let backpack = crate::creation::backpack(tables)
            .expect("the creation data names a backpack")
            .id;
        for item in &next {
            expected.push(item_packets::create_named_item(&crate::creation::named_item(
                item,
            )));
            expected.push(item_packets::item_set_profession(item.id, 2));
            if let Some(slot) = item.slot {
                expected.push(item_packets::item_move_to_location(
                    item_packets::ITEM_STREAM,
                    item.id,
                    backpack,
                    0,
                ));
                expected.push(item_packets::item_change_location(
                    item_packets::ITEM_STREAM,
                    item.id,
                    equipped_bag,
                    slot,
                ));
            }
        }
        let expected_bytes: usize = expected.iter().map(Vec::len).sum();

        let mut choose = vec![0x60, 0x80, 1, 2];
        sending.apply(&mut choose);
        client.write_all(&choose).unwrap();

        let mut answered = vec![0u8; expected_bytes];
        client.read_exact(&mut answered).unwrap();
        opening.apply(&mut answered);
        let mut whole = Vec::new();
        for frame in &expected {
            whole.extend_from_slice(frame);
        }
        assert_eq!(
            answered, whole,
            "the change of profession is the reference's answer, byte for byte"
        );

        // The headers, in the reference's order: every old piece removed, the profession, then each
        // new piece created and placed.
        let mut at = 0usize;
        let mut answer_headers = Vec::new();
        for frame in &expected {
            answer_headers.push(u16::from_le_bytes([answered[at], answered[at + 1]]));
            at += frame.len();
        }
        assert_eq!(at, answered.len(), "every byte is accounted for");
        let mut wanted: Vec<u16> = vec![0x014D; previous.len()];
        wanted.push(0x00B7);
        wanted.push(0x00DB);
        for item in &next {
            wanted.push(0x0161);
            wanted.push(0x015A);
            if item.slot.is_some() {
                wanted.push(0x013E);
                wanted.push(0x014B);
            }
        }
        assert_eq!(
            answer_headers, wanted,
            "the old set goes first, then the profession, then the new set"
        );
        assert!(
            !answer_headers.contains(&0x00B6),
            "a profession change does not re-state the unlocked-profession bitmap"
        );

        // 7. The screen colours one piece (`0x8084`: slot, colour). The retail server sends that
        // slot's item again with the colour as its dye, then the item's profession, then `0x015B`
        // with the item's id twice
        // (`recordings/client/feature/character_creation/creation-armor-color-20261124.jsonl`
        // seq 1272-1275).
        let dyed = next
            .iter()
            .find(|item| item.slot == Some(2))
            .expect("the set has a piece in slot 2");
        let mut named = crate::creation::named_item(dyed);
        named.dye_colors = 5;
        let recolour = [
            item_packets::create_named_item(&named),
            item_packets::item_set_profession(dyed.id, 2),
            item_packets::item_creation_redyed(dyed.id),
        ];
        let mut colour = vec![0x84, 0x80, 2, 5];
        sending.apply(&mut colour);
        client.write_all(&colour).unwrap();
        let mut answered = vec![0u8; recolour.iter().map(Vec::len).sum()];
        client.read_exact(&mut answered).unwrap();
        opening.apply(&mut answered);
        assert_eq!(
            answered,
            recolour.concat(),
            "a coloured slot is answered with its item, re-dyed, its profession and 0x015B"
        );

        // 8. The head is answered the same way when its item takes dye: the retail server re-sends
        // the Warrior's head first of all (same recording, seq 1130 and 1138).
        let head = next
            .iter()
            .find(|item| item.slot == Some(4))
            .expect("the set has a head piece");
        assert_eq!(head.flags & 0x200, 0, "this set's head takes dye");
        let mut named = crate::creation::named_item(head);
        named.dye_colors = 7;
        let recolour = [
            item_packets::create_named_item(&named),
            item_packets::item_set_profession(head.id, 2),
            item_packets::item_creation_redyed(head.id),
        ];
        let mut colour = vec![0x84, 0x80, 4, 7];
        sending.apply(&mut colour);
        client.write_all(&colour).unwrap();
        let mut answered = vec![0u8; recolour.iter().map(Vec::len).sum()];
        client.read_exact(&mut answered).unwrap();
        opening.apply(&mut answered);
        assert_eq!(
            answered,
            recolour.concat(),
            "a head that takes dye is answered like any other piece"
        );

        manager.stop_network();
        log.shutdown();
    }

    #[test]
    fn a_world_that_is_not_this_one_is_closed() {
        let log = Log::new();
        let world = Arc::new(world());
        let _updating = updating(&world);
        let mut manager = shared::network::socket_mgr::SocketMgr::new(factory(
            log.clone(),
            Arc::clone(&world),
            [0x5Bu8; MASTER_SECRET_LEN],
        ));
        let port = manager.start_network("127.0.0.1", 0, 1).unwrap();
        let mut client = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();

        let version = GameVersion {
            version: 39167,
            h0008: 1,
            map_token: 99,
            map_id: 0,
            player_token: 1,
            account: [0; 16],
            character: [0; 16],
            h0038: 0,
            h003c: 0,
        };
        client.write_all(&version.encode()).unwrap();

        let mut byte = [0u8; 1];
        let mut total = 0;
        while let Ok(read) = client.read(&mut byte) {
            if read == 0 {
                break;
            }
            total += read;
        }
        assert_eq!(total, 0, "a connection for another world is closed without a word");

        manager.stop_network();
        log.shutdown();
    }

    /// A connection for a real map is loaded: the head block, the entry position and the end of the
    /// load. Played against a listener with no database, because a load needs no row - the name falls
    /// back to "Player" and says so.
    #[test]
    fn an_outpost_connection_is_loaded_with_its_entry_point() {
        // A console logger, so the session's own words are visible while this is being proven.
        let log = Log::new();
        log.initialize(&common::configuration::Config::parse(
            "Appender.Console = 1,6,0
Logger.root = 6,Console
",
            std::path::PathBuf::from("test.conf"),
            common::configuration::Policy::default(),
        ))
        .expect("the test can speak");
        let mut configured = world();
        let titles_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../config/flavors/Vanilla/World/titles.json");
        let catalog: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&titles_path).unwrap()).unwrap();
        let mut expected_ids: Vec<_> = catalog["vanilla_ids"].as_array().unwrap().iter()
            .map(|id| id.as_u64().unwrap() as u32)
            .collect();
        expected_ids.extend(
            (48..).take(catalog["custom_tracks"].as_array().unwrap().len()),
        );
        expected_ids.sort_unstable();
        configured.load_titles(titles_path, &log).unwrap();
        let world = Arc::new(configured);
        let _updating = updating(&world);
        let master = [0x5Au8; MASTER_SECRET_LEN];
        let factory = factory(log.clone(), Arc::clone(&world), master);
        let mut manager = shared::network::socket_mgr::SocketMgr::new(factory);
        let port = manager.start_network("127.0.0.1", 0, 1).unwrap();
        let mut client = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();

        // 1. The version message, naming map 148 - the outpost - and a character id no row holds.
        let version = GameVersion {
            version: 39167,
            h0008: 1,
            map_token: 2,
            map_id: 148,
            player_token: 0x1234,
            account: [0xAA; 16],
            character: [0xBB; 16],
            h0038: 0,
            h003c: 0,
        };
        client.write_all(&version.encode()).unwrap();

        // 2. The seed exchange.
        let mut public = [0u8; handshake::PUBLIC_LEN];
        public[0] = 2;
        let mut seed = CLIENT_SEED_HEADER.to_le_bytes().to_vec();
        seed.extend_from_slice(&public);
        client.write_all(&seed).unwrap();

        let mut answer = [0u8; handshake::SERVER_SEED_LEN];
        client.read_exact(&mut answer).unwrap();
        let key: [u8; KEY_LEN] = handshake::derive_key(&master);
        let mut reading = common::cryptography::Arc4::new(&key);
        let mut sending = common::cryptography::Arc4::new(&key);

        // 3. The head block: load head, player-data start, the name, the instance's record, and the
        // exploration grid a live server sends right after it.
        let grid = crate::maps::cartography::init_frames(crate::maps::cartography::grid_for(148));
        let mut expected = vec![
            instance_packets::instance_load_head(),
            instance_packets::instance_player_data_start(),
            instance_packets::instance_load_player_name("Player"),
            // The explorable byte is 1 for every load: the reference hardcodes it
            // (`ASURA/crates/asura-world/src/map.rs:34-42`).
            instance_packets::instance_load_info(1, 148, 1, 1, 0, 0),
        ];
        expected.extend(grid);
        // And the instance table: one batch, because this world's one map with a value states it.
        let (table, notes) = crate::maps::instance_table::table_for(world.maps());
        assert!(notes.is_empty(), "every map's value is stated or absent: {notes:?}");
        expected.extend(table.frames());
        let expected_bytes: usize = expected.iter().map(Vec::len).sum();
        let mut block = vec![0u8; expected_bytes];
        client.read_exact(&mut block).unwrap();
        reading.apply(&mut block);
        let mut whole = Vec::new();
        for frame in &expected {
            whole.extend_from_slice(frame);
        }
        assert_eq!(block, whole, "the load's head, in the measured order");
        let headers: Vec<u16> = expected
            .iter()
            .map(|frame| u16::from_le_bytes([frame[0], frame[1]]))
            .collect();
        assert_eq!(
            headers,
            vec![0x017C, 0x0186, 0x017D, 0x019A, 0x008B, 0x008A, 0x01A0]
        );

        // 4. The ping pair the measured load follows the head block with.
        let mut ping = vec![0u8; 8];
        client.read_exact(&mut ping).unwrap();
        reading.apply(&mut ping);
        assert_eq!(
            ping,
            vec![0x0C, 0x00, 0x0D, 0x00, 0x14, 0x00, 0x00, 0x00],
            "the ping request and its reply, as a working server sent them"
        );

        // 5. The items ask: the inventory stream and the map's record, in the measured order.
        let mut ask = vec![0x91, 0x80, 0x00, 0x00];
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();

        let inventory = world
            .creation()
            .inventory(0, character_packets::DEFAULT_PROFESSION);
        let mut expected_items = crate::creation::load_item_stream(&inventory, 0);
        expected_items.push(misc_packets::hard_mode_unlocked(1));
        expected_items.push(character_packets::character_update_info(""));
        expected_items.push(misc_packets::map_update_current(148, 0));
        expected_items.push(instance_packets::ready_for_map_spawn(0));
        expected_items.push(instance_packets::instance_manifest_phase(0));
        expected_items.push(instance_packets::instance_manifest_phase(1));
        expected_items.push(instance_packets::instance_manifest_done(2, 877, 0));
        expected_items.push(instance_packets::instance_manifest_phase(0));
        expected_items.push(instance_packets::instance_manifest_phase(1));
        expected_items.push(instance_packets::instance_manifest_done(0, 148, 0));
        let expected_bytes: usize = expected_items.iter().map(Vec::len).sum();
        let mut items = vec![0u8; expected_bytes];
        client.read_exact(&mut items).unwrap();
        reading.apply(&mut items);
        let mut whole = Vec::new();
        for frame in &expected_items {
            whole.extend_from_slice(frame);
        }
        assert_eq!(items, whole, "the items and the record, in the measured order");
        // The measured header sequence, so a reordering fails here rather than at the client.
        let headers: Vec<u16> = expected_items
            .iter()
            .map(|frame| u16::from_le_bytes([frame[0], frame[1]]))
            .collect();
        for header in [0x0144, 0x0148, 0x0147, 0x0141, 0x00EA, 0x00ED, 0x0070, 0x0030, 0x0099, 0x01AC, 0x0199, 0x0198] {
            assert!(headers.contains(&header), "header 0x{header:04X} is in the answer");
        }
        assert_eq!(*headers.last().unwrap(), 0x0198, "the manifest ends the block");

        // 6. The spawn request: the world answers with the map file and a point of its own list, and
        // nothing else - one `0x0196` frame, which is `spawn_block` exactly
        // (`ASURA/crates/asura-world/src/map.rs:13-20`). The simulation's ticks come from the ticker.
        let mut ask = vec![0x88, 0x80];
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();

        let mut spawn = vec![0u8; 26];
        client.read_exact(&mut spawn).unwrap();
        reading.apply(&mut spawn);
        assert_eq!(&spawn[..2], &[0x96, 0x01], "the entry position");
        assert_eq!(
            &spawn[2..6],
            &113_021u32.to_le_bytes(),
            "map 148's file id, as the recording carried it"
        );
        // The point is scattered around the map's own spawn, so it is near it and not equal to it.
        let x = f32::from_le_bytes([spawn[6], spawn[7], spawn[8], spawn[9]]);
        let y = f32::from_le_bytes([spawn[10], spawn[11], spawn[12], spawn[13]]);
        assert!(
            (x - 9541.87).abs() <= 250.0 + 1.0 && (y - 4796.46).abs() <= 250.0 + 1.0,
            "the point {x}, {y} is within the scatter of the map's own"
        );


        // 7. The players request: the whole load block, in the reference's order, ending at the
        // message that takes the client off the loading screen. Read until that message arrives.
        let mut ask = vec![0x90, 0x80, 0xBB, 0xBB, 0xBB, 0xBB, 0xBB, 0xBB, 0xBB, 0xBB, 0xBB, 0xBB,
                           0xBB, 0xBB, 0xBB, 0xBB, 0xBB, 0xBB, 0x00];
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();

        let blocks =
            read_frames_until(&mut client, &mut reading, instance_packets::INSTANCE_LOAD_FINISH);
        read_title_frames(&mut client, &mut reading);
        let title_points: Vec<_> = blocks
            .iter()
            .filter(|(header, _)| *header == 0x00F6)
            .map(|(_, bytes)| {
                let id = u32::from_le_bytes(bytes[2..6].try_into().unwrap());
                let points = u32::from_le_bytes(bytes[10..14].try_into().unwrap());
                (id, points)
            })
            .collect();
        assert_eq!(
            title_points.iter().map(|&(id, _)| id).collect::<Vec<_>>(),
            expected_ids,
            "the test load sends the configured IDs"
        );
        assert!(title_points.iter().all(|&(_, points)| points > 0));
        assert!(title_points.contains(&(26, 1)), "Canthan Skill Hunter stays at one point");
        assert!(title_points.contains(&(32, 3)), "Legendary Skill Hunter uses the captured completed state");
        for (header, title, expected_rank) in [
            (GAME_CMSG_TITLE_DISPLAY, Some(32u32), 246),
            (GAME_CMSG_TITLE_DISPLAY, Some(0), 6),
            (GAME_CMSG_TITLE_HIDE, None, 0),
        ] {
            let mut ask = header.to_le_bytes().to_vec();
            if let Some(title) = title {
                ask.extend_from_slice(&title.to_le_bytes());
            }
            sending.apply(&mut ask);
            client.write_all(&ask).unwrap();
            let reply = read_title_frames(&mut client, &mut reading);
            assert_eq!(
                reply.last().unwrap().1,
                title_packets::rank_display(1, expected_rank)
            );
        }
        let defender = blocks
            .iter()
            .find(|(header, bytes)| *header == 0x00F6 && bytes[2..6] == 21u32.to_le_bytes())
            .expect("Defender of Ascalon is sent on the normal player load");
        assert_eq!(defender.1[30..34], 20u32.to_le_bytes());
        let headers: Vec<u16> = blocks.iter().map(|(header, _)| *header).collect();
        let flags = headers.iter().position(|&header| header == 0x003C).unwrap();
        assert_eq!(headers[flags + 1], 0x00F3, "rank records follow player flags");
        // Preforged packets-6468-5728843.jsonl:110585-110587 and
        // Northlands seq 567-569 give the Canthan Skill Hunter and Sweet Tooth order.
        for (track, ranks) in [(26u32, [213u32, 214u32]), (34, [273, 274])] {
            let track_at = blocks
                .iter()
                .position(|(header, frame)| *header == 0x00F6 && frame[2..6] == track.to_le_bytes())
                .unwrap();
            for ((header, frame), rank) in blocks[track_at - 2..track_at].iter().zip(ranks) {
                assert_eq!(*header, 0x00F3);
                assert_eq!(frame[2..6], rank.to_le_bytes());
            }
        }
        // The reference's own order (`ASURA/crates/asura-world/src/player.rs`, `player_block`): the
        // PvP halves and the unlockable items, the account features, the unlocked lists and the team
        // token, the skills and the progress record, the flags, the player and the agent, the agent's
        // properties and look, the party, and the end.
        for header in [
            0x001D, 0x0018, 0x001A, 0x001B, // the PvP unlocks and the item table
            0x000F, // an account feature
            0x0094, 0x00F2, // the unlocked lists and the team token
            0x0037, 0x00B7, 0x00B6, 0x00DA, 0x00DB, // attribute points, profession, skills
            0x00E9, // the progress record
            0x00EF, 0x003C, 0x003A, 0x001F, // the flags, the attributes, the load time
            0x0059, 0x0020, 0x009C, // the player, the agent, its morale
            0x009F, 0x00A2, 0x00F0, // the agent's properties and effects
            0x006E, 0x0048, 0x0022, // what it wears, its cape, the agent the client drives
            0x01D3, 0x01CC, 0x01D4, 0x01B3, // the party
            0x018E, // and the load is over
        ] {
            assert!(
                headers.contains(&header),
                "the players answer carries 0x{header:04X}: {headers:04X?}"
            );
        }
        assert_eq!(headers.first(), Some(&0x001D), "it opens with the PvP half");
        assert_eq!(headers.last(), Some(&0x018E), "and ends with the load's own end");
        // The party comes after the agent and before the end, in the reference's own order: a client
        // told about a party it was never given asserts `m_partyClient`.
        let party_at = headers
            .iter()
            .position(|header| *header == 0x01D3)
            .expect("the party is created");
        assert_eq!(
            &headers[party_at..party_at + 4],
            &[0x01D3, 0x01CC, 0x01D4, 0x01B3],
            "the party before the character's own party word: {headers:04X?}"
        );
        // The agent's own body is the frame that puts a body in the map, and it carries the point the
        // entry-position answer named.
        assert!(
            headers.contains(&0x0020),
            "the load creates the agent it is played as: {headers:04X?}"
        );

        // 8. And the connection stays: the world ticks it, one per interval, with no prompt. The
        // payload is how long it has been since the last tick, not a counter - the client advances its
        // simulation by it (`ASURA/crates/asura-world/src/instance.rs:369`).
        let mut tick = vec![0u8; 6];
        client.read_exact(&mut tick).unwrap();
        reading.apply(&mut tick);
        assert_eq!(&tick[..2], &[0x1E, 0x00], "a world simulation tick");
        let elapsed = u32::from_le_bytes([tick[2], tick[3], tick[4], tick[5]]);
        assert!(
            elapsed > 0 && elapsed <= 1000,
            "the tick carries the elapsed milliseconds of one interval, not a counter: {elapsed}"
        );

        // 9. The client's own traffic does not end the session: a movement, then a travel request,
        // and the world ticks again after both.
        let mut movement = vec![0x3D, 0x80];
        movement.extend_from_slice(&9550.0f32.to_le_bytes());
        movement.extend_from_slice(&4800.0f32.to_le_bytes());
        movement.extend_from_slice(&[0u8; 16]);
        sending.apply(&mut movement);
        client.write_all(&movement).unwrap();

        // The client's own travel request: `0x80B1`, nine bytes - `B1 80 | 94 00 | 02 | 00 00 | 00 | 01`
        // when the client asks for map 148 (the measured frame). `0x00B1` without the client bit is the
        // *server's* party message, a different row of the table.
        let mut travel = vec![0xB1, 0x80];
        travel.extend_from_slice(&148u16.to_le_bytes());
        travel.push(0xFE); // territory -2
        travel.extend_from_slice(&0u16.to_le_bytes());
        travel.push(0); // language
        travel.push(1); // flag
        sending.apply(&mut travel);
        client.write_all(&travel).unwrap();

        let mut tick = vec![0u8; 6];
        client.read_exact(&mut tick).unwrap();
        reading.apply(&mut tick);
        assert_eq!(&tick[..2], &[0x1E, 0x00], "the world is still ticking");

        manager.stop_network();
        log.shutdown();
    }

    /// Play one connection up to a loaded map, and answer the frames its players request carried.
    ///
    /// The exchange, the head block, the ping pair, the items, the entry point and the players - the
    /// same steps `an_outpost_connection_is_loaded_with_its_entry_point` walks in detail, kept here so a
    /// second player can be put in the same map without repeating them.
    fn load_a_player(
        port: u16,
        master: [u8; MASTER_SECRET_LEN],
        character: [u8; 16],
    ) -> (
        std::net::TcpStream,
        common::cryptography::Arc4,
        Vec<u16>,
    ) {
        let mut client = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let version = GameVersion {
            version: 39167,
            h0008: 1,
            map_token: 2,
            map_id: 148,
            player_token: 0x1234,
            account: [0xAA; 16],
            character,
            h0038: 0,
            h003c: 0,
        };
        client.write_all(&version.encode()).unwrap();
        let mut public = [0u8; handshake::PUBLIC_LEN];
        public[0] = 2;
        let mut seed = CLIENT_SEED_HEADER.to_le_bytes().to_vec();
        seed.extend_from_slice(&public);
        client.write_all(&seed).unwrap();
        let mut answer = [0u8; handshake::SERVER_SEED_LEN];
        client.read_exact(&mut answer).unwrap();
        let key: [u8; KEY_LEN] = handshake::derive_key(&master);
        let mut reading = common::cryptography::Arc4::new(&key);
        let mut sending = common::cryptography::Arc4::new(&key);

        // The head block ends with the instance table; the ping pair follows it unasked.
        read_frames_until(&mut client, &mut reading, instance_packets::INSTANCE_TABLE);
        let mut ping = vec![0u8; 8];
        client.read_exact(&mut ping).unwrap();
        reading.apply(&mut ping);

        // The items ask, the entry point, and the players.
        let mut ask = vec![0x91, 0x80, 0x00, 0x00];
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();
        let items = read_frames_until_n(
            &mut client,
            &mut reading,
            instance_packets::INSTANCE_MANIFEST_DONE,
            2,
        );
        assert_eq!(
            items.last().map(|(header, _)| *header),
            Some(instance_packets::INSTANCE_MANIFEST_DONE),
            "the items answer ends with the second manifest end"
        );
        let mut ask = vec![0x88, 0x80];
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();
        // The entry point, one frame: `spawn_block` in the working implementation is exactly that
        // (`ASURA/crates/asura-world/src/map.rs:13-20`).
        let mut spawn = vec![0u8; 26];
        client.read_exact(&mut spawn).unwrap();
        reading.apply(&mut spawn);
        let mut ask = vec![0x90, 0x80];
        ask.extend_from_slice(&[0u8; 17]);
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();
        let players = read_load_frames(&mut client, &mut reading);
        let headers = players.iter().map(|(header, _)| *header).collect();
        (client, reading, headers)
    }

    /// Two players in one copy of a map: the second is told about the first before the load's own block,
    /// the first is told the second arrived, and told again when it leaves.
    ///
    /// `ASURA/crates/asura-world/src/player.rs:499-532` and `instance.rs:432-473`: the introduction is
    /// the player, its party size, its party and its agent; the farewell is the player destroyed and the
    /// agent removed.
    #[test]
    fn two_connections_in_one_map_introduce_each_other() {
        let log = Log::new();
        let mut configured = world();
        let catalog = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../config/flavors/Vanilla/World/titles.json");
        configured.load_titles(catalog, &log).unwrap();
        let world = Arc::new(configured);
        let _updating = updating(&world);
        let master = [0x5Au8; MASTER_SECRET_LEN];
        let factory = factory(log.clone(), Arc::clone(&world), master);
        let mut manager = shared::network::socket_mgr::SocketMgr::new(factory);
        let port = manager.start_network("127.0.0.1", 0, 1).unwrap();

        let (client, mut reading, first) = load_a_player(port, master, [0xBB; 16]);
        assert_eq!(
            first.first(),
            Some(&0x001D),
            "the first player has no introductions before its own block: {first:04X?}"
        );
        assert_eq!(
            first.iter().filter(|header| **header == 0x0020).count(),
            1,
            "one body in the map, its own: {first:04X?}"
        );

        let (mut second_client, mut second_reading, second) =
            load_a_player(port, master, [0xCC; 16]);
        // The second player's answer opens with the first player's introduction, then its own block.
        assert_eq!(
            &second[..4],
            &[0x0059, 0x00B0, 0x00B1, 0x0020],
            "the introduction comes before the block: {second:04X?}"
        );
        assert_eq!(
            second[4], 0x001D,
            "and the block itself follows it: {second:04X?}"
        );

        // And the first player is told the second arrived: the introduction, the items it wears in the
        // unnamed form, what the agent is drawn wearing, and its cape (`player.rs:509-532`).
        let mut first_client = client;
        let arrived = read_frames_until(
            &mut first_client,
            &mut reading,
            misc_packets::AGENT_DISPLAY_CAPE,
        );
        // The world keeps ticking the connection while it waits, so the ticks are set aside first: what
        // is being read is the announcement, in the order the working implementation sends it.
        let headers: Vec<u16> = arrived
            .iter()
            .map(|(header, _)| *header)
            .filter(|header| *header != misc_packets::WORLD_SIMULATION_TICK)
            .collect();
        assert_eq!(
            &headers[..4],
            &[0x0059, 0x00B0, 0x00B1, 0x0020],
            "the other player's introduction: {headers:04X?}"
        );
        assert!(
            headers.contains(&item_packets::CREATE_UNNAMED_ITEM),
            "and what it wears, in the form a bag slot uses: {headers:04X?}"
        );
        assert!(
            headers.contains(&misc_packets::UPDATE_AGENT_VISUAL_EQUIPMENT),
            "and the nine items its agent is drawn wearing: {headers:04X?}"
        );
        assert_eq!(headers.last(), Some(&misc_packets::AGENT_DISPLAY_CAPE));
        let first_selection = read_title_frames(&mut second_client, &mut second_reading);
        assert_eq!(
            first_selection.last().unwrap().1,
            title_packets::rank_display(1, world.titles().initial_display_rank())
        );
        let second_selection = read_title_frames(&mut first_client, &mut reading);
        assert_eq!(
            second_selection.last().unwrap().1,
            title_packets::rank_display(2, world.titles().initial_display_rank())
        );

        // The second player leaves; the first is told the player is gone and the agent with it.
        let _ = second_client.shutdown(std::net::Shutdown::Both);
        let gone = read_frames_until(&mut first_client, &mut reading, 0x0021);
        let headers: Vec<u16> = gone
            .iter()
            .map(|(header, _)| *header)
            .filter(|header| *header != misc_packets::WORLD_SIMULATION_TICK)
            .collect();
        assert_eq!(
            headers,
            vec![0x005A, 0x0021],
            "the farewell, in the reference's order"
        );

        manager.stop_network();
        log.shutdown();
    }

    #[test]
    #[ignore = "needs the login and character databases"]
    fn a_travel_record_decides_the_map_and_the_district() {
        // The login writes a travel row when it answers a client's request for a map (`0x8029`), and
        // this connection claims it once (`docs/port/06-world-plan.md`, "The three seams"). The
        // version message names the creation instance on purpose: what loads must be the map the
        // record names, with the district and language the request carried (R57).
        use common::configuration::{Config, Policy};
        use database::database::{read_settings, DatabaseKind, DatabaseWorkerPool};
        use database::updater::{collect_files, UpdateState};

        let _serial_auth = database::updater::apply::test_lock("auth");
        let _serial_characters = database::updater::apply::test_lock("characters");
        let log = Log::new();
        let config = Config::load_json("../config/flavors/Vanilla/worldserver.json", false, Policy::default())
            .expect("the world program's own configuration");

        let settings = read_settings(&config, DatabaseKind::Login).expect("the login settings");
        let mut pool = DatabaseWorkerPool::open(DatabaseKind::Login, &settings, &log)
            .expect("the login pool opens");
        let schema = collect_files(
            std::path::Path::new("../data/sql/base/db_auth"),
            UpdateState::Released,
        )
        .expect("the login schema");
        pool.apply_updates(&schema, &log).expect("the schema applies");
        let login = Arc::new(std::sync::Mutex::new(pool));

        let settings = read_settings(&config, DatabaseKind::Character)
            .expect("the character settings");
        let mut pool = DatabaseWorkerPool::open(DatabaseKind::Character, &settings, &log)
            .expect("the character pool opens");
        let schema = collect_files(
            std::path::Path::new("../data/sql/base/db_characters"),
            UpdateState::Released,
        )
        .expect("the character schema");
        pool.apply_updates(&schema, &log).expect("the schema applies");
        let characters = Arc::new(std::sync::Mutex::new(pool));

        // The record the login would have written for this connection.
        let account = [0xAAu8; 16];
        crate::maps::DatabaseTravels::new(Arc::clone(&login), log.clone())
            .record(&crate::maps::Travel {
                account,
                world: 2,
                map_id: 148,
                district: 3,
                language: 2,
                player_token: 0x1234,
                landing: None,
                login: 0,
            })
            .expect("the travel is recorded");

        // The character the connection names: its row, and the items a confirm would have written.
        let character = [0xBBu8; 16];
        let character_text = crate::characters::uuid_text(&character);
        let prepared_world = world();
        let starting = prepared_world.creation().inventory(0, 1);
        {
            let mut pool = characters.lock().unwrap();
            pool.query_with(
                "DELETE FROM \"item_instance\" WHERE \"character_uuid\" = $1",
                &[&character_text],
            )
            .unwrap();
            pool.query_with(
                "DELETE FROM \"characters\" WHERE \"uuid\" = $1",
                &[&character_text],
            )
            .unwrap();
            pool.query_with(
                "INSERT INTO \"characters\" (\"uuid\", \"account_uuid\", \"name\", \"appearance\", \"primary_profession\", \"unlocked_professions\", \"campaign\", \"level\", \"gold\") \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
                &[
                    &character_text,
                    &crate::characters::uuid_text(&account),
                    &"Travelled One",
                    &0i64,
                    &1i64,
                    &2i64,
                    &0i64,
                    &1i64,
                    &1234i64,
                ],
            )
            .unwrap();
        }
        crate::characters::DatabaseCharacters::new(Arc::clone(&characters), log.clone())
            .write_starting_items(&character_text, &starting, prepared_world.templates())
            .expect("the character's items are written");
        let world = Arc::new(prepared_world);
        let _updating = updating(&world);
        let master = [0x33u8; MASTER_SECRET_LEN];
        let factory: shared::network::socket::SessionFactory = {
            let log = log.clone();
            let world = Arc::clone(&world);
            let characters = Arc::clone(&characters);
            let login = Arc::clone(&login);
            Arc::new(move || {
                Box::new(
                    WorldSession::new(log.clone(), &world)
                        .with_master(master)
                        .with_characters(Arc::clone(&characters))
                        .with_login(Arc::clone(&login)),
                ) as Box<dyn Session>
            })
        };
        let mut manager = shared::network::socket_mgr::SocketMgr::new(factory);
        let port = manager.start_network("127.0.0.1", 0, 1).unwrap();
        let mut client = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();

        // 1. The version message: the creation instance, and the token pair the login drew.
        let version = GameVersion {
            version: 39167,
            h0008: 1,
            map_token: 2,
            map_id: 0,
            player_token: 0x1234,
            account,
            character: [0xBB; 16],
            h0038: 0,
            h003c: 0,
        };
        client.write_all(&version.encode()).unwrap();

        // 2. The seed exchange.
        let mut public = [0u8; handshake::PUBLIC_LEN];
        public[0] = 2;
        let mut seed = CLIENT_SEED_HEADER.to_le_bytes().to_vec();
        seed.extend_from_slice(&public);
        client.write_all(&seed).unwrap();
        let mut answer = [0u8; handshake::SERVER_SEED_LEN];
        client.read_exact(&mut answer).unwrap();
        let key: [u8; KEY_LEN] = handshake::derive_key(&master);
        let mut reading = common::cryptography::Arc4::new(&key);
        let mut sending = common::cryptography::Arc4::new(&key);

        // 3. The block: the outpost's load, not the creation instance's, with the record's district
        // and language, and the character's own name. The block carries the exploration grid and the
        // instance table after the instance's record, so it is read frame by frame up to the table.
        let grid = crate::maps::cartography::init_frames(crate::maps::cartography::grid_for(148));
        let (table, notes) = crate::maps::instance_table::table_for(world.maps());
        assert!(notes.is_empty(), "every map's value is stated or absent: {notes:?}");
        let mut expected = vec![
            instance_packets::instance_load_head(),
            instance_packets::instance_player_data_start(),
            instance_packets::instance_load_player_name("Travelled One"),
            instance_packets::instance_load_info(1, 148, 1, 3, 2, 0),
        ];
        expected.extend(grid);
        expected.extend(table.frames());
        let expected_bytes: usize = expected.iter().map(Vec::len).sum();
        let mut block = vec![0u8; expected_bytes];
        client.read_exact(&mut block).unwrap();
        reading.apply(&mut block);
        let mut whole = Vec::new();
        for frame in &expected {
            whole.extend_from_slice(frame);
        }
        assert_eq!(
            block, whole,
            "the travel's map, district and language, not the version message's"
        );

        // R12: the character had no unlock rows, so the load wrote the world's first outpost for
        // it before entering - the same starting unlock a confirm writes.
        let unlocked = crate::characters::DatabaseCharacters::new(
            Arc::clone(&characters),
            log.clone(),
        )
        .unlocked_maps(&character_text)
        .expect("the character's unlocks");
        assert_eq!(unlocked, vec![148], "the starting unlock the load wrote");

        // 4. The ping pair, then the character's own items - the rows the confirm wrote, drawn the
        // same way the creation set would be - and then where it stands on map 148's own file.
        let mut ping = vec![0u8; 8];
        client.read_exact(&mut ping).unwrap();
        reading.apply(&mut ping);
        assert_eq!(ping.len(), 8, "the measured ping pair");

        let mut ask = vec![0x91, 0x80, 0x00, 0x00];
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();
        let mut expected_items = crate::creation::load_item_stream(&starting, 1234);
        expected_items.push(misc_packets::hard_mode_unlocked(1));
        expected_items.push(character_packets::character_update_info(""));
        expected_items.push(misc_packets::map_update_current(148, 0));
        expected_items.push(instance_packets::ready_for_map_spawn(0));
        expected_items.push(instance_packets::instance_manifest_phase(0));
        expected_items.push(instance_packets::instance_manifest_phase(1));
        expected_items.push(instance_packets::instance_manifest_done(2, 877, 0));
        expected_items.push(instance_packets::instance_manifest_phase(0));
        expected_items.push(instance_packets::instance_manifest_phase(1));
        expected_items.push(instance_packets::instance_manifest_done(0, 148, 0));
        let expected_bytes: usize = expected_items.iter().map(Vec::len).sum();
        let mut items = vec![0u8; expected_bytes];
        client.read_exact(&mut items).unwrap();
        reading.apply(&mut items);
        let mut whole = Vec::new();
        for frame in &expected_items {
            whole.extend_from_slice(frame);
        }
        assert_eq!(
            items, whole,
            "the character's held items, drawn from its rows, in the measured order"
        );

        let mut ask = vec![0x88, 0x80];
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();
        // The entry point, one frame: `spawn_block` in the working implementation is exactly that
        // (`ASURA/crates/asura-world/src/map.rs:13-20`).
        let mut spawn = vec![0u8; 26];
        client.read_exact(&mut spawn).unwrap();
        reading.apply(&mut spawn);
        assert_eq!(
            &spawn[2..6],
            &113_021u32.to_le_bytes(),
            "the outpost's file, so the record decided the map"
        );

        // 4c. A drag in the inventory: the item's row moves, and the client is told the placement.
        let mut ask = vec![0x72, 0x80];
        ask.extend_from_slice(&1u32.to_le_bytes());
        ask.extend_from_slice(&3u16.to_le_bytes());
        ask.push(7);
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();
        let mut moved = vec![0u8; 11];
        client.read_exact(&mut moved).unwrap();
        reading.apply(&mut moved);
        assert_eq!(&moved[..2], &[0x3E, 0x01], "the placement");
        assert_eq!(&moved[2..4], &item_packets::ITEM_STREAM.to_le_bytes(), "the stream");
        assert_eq!(&moved[4..8], &1u32.to_le_bytes(), "the item");
        assert_eq!(&moved[8..10], &3u16.to_le_bytes(), "the bag");
        assert_eq!(moved[10], 7, "the slot");
        let held = crate::characters::DatabaseCharacters::new(Arc::clone(&characters), log.clone())
            .items_of(&character_text)
            .expect("the item rows are readable");
        let moved_row = held
            .iter()
            .find(|row| row.item_id == 1)
            .expect("the item is one of the character's");
        assert_eq!((moved_row.bag_id, moved_row.slot), (3, 7), "the row moved with it");

        // 4d. An equip: the item goes to the slot its kind is worn in, in the equipped bag, and whatever
        // was worn there comes off to the first free carrying slot
        // (`ASURA/crates/asura-world/src/item.rs:314-436`). An item already in its own worn slot is
        // `MoveOutcome::Unchanged` and answers nothing, so the one picked is somewhere else.
        let equipped_bag = crate::creation::equipped_bag(world.creation())
            .expect("the setting names the equipped bag");
        // The starting set's wearable items are already worn, so the sequence is the player's own: take
        // one off to the backpack first, then wear it again.
        let worn_table = world.creation().worn();
        let worn = starting
            .items
            .iter()
            .find(|item| crate::creation::worn_slot(worn_table, item.item_type).is_some())
            .expect("the set carries something wearable");
        let worn_slot = crate::creation::worn_slot(worn_table, worn.item_type).unwrap();
        let backpack = crate::creation::bags(world.creation())
            .iter()
            .find(|bag| bag.model == crate::characters::BACKPACK_MODEL)
            .copied()
            .expect("the content has a backpack");
        let free = (0..backpack.slots)
            .find(|slot| {
                !starting
                    .items
                    .iter()
                    .any(|item| item.bag_id == Some(backpack.id) && item.slot == Some(*slot))
            })
            .expect("the backpack has a free slot");
        let mut take_off = vec![0u8; 9];
        take_off[0..2].copy_from_slice(&0x8072u16.to_le_bytes());
        take_off[2..6].copy_from_slice(&worn.id.to_le_bytes());
        take_off[6..8].copy_from_slice(&backpack.id.to_le_bytes());
        take_off[8] = free;
        sending.apply(&mut take_off);
        client.write_all(&take_off).unwrap();
        let mut off = vec![0u8; 11];
        client.read_exact(&mut off).unwrap();
        reading.apply(&mut off);
        assert_eq!(&off[..2], &[0x3E, 0x01], "the drag's placement");
        assert_eq!(&off[8..10], &backpack.id.to_le_bytes(), "into the backpack");
        // Taking it off changes what the agent is drawn wearing, so that is sent again too.
        let mut off_drawn = vec![0u8; 2 + 4 + 9 * 4];
        client.read_exact(&mut off_drawn).unwrap();
        reading.apply(&mut off_drawn);
        assert_eq!(&off_drawn[..2], &[0x6E, 0x00], "the agent's worn items");
        let occupant = starting
            .items
            .iter()
            .find(|item| {
                item.bag_id == Some(equipped_bag.id)
                    && item.slot == Some(worn_slot)
                    && item.id != worn.id
            })
            .map(|item| item.id);
        let mut ask = vec![0x30, 0x80];
        ask.extend_from_slice(&worn.id.to_le_bytes());
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();
        if let Some(occupant) = occupant {
            let mut off = vec![0u8; 11];
            client.read_exact(&mut off).unwrap();
            reading.apply(&mut off);
            assert_eq!(&off[..2], &[0x3E, 0x01], "the eviction's placement");
            assert_eq!(&off[4..8], &occupant.to_le_bytes(), "the item taken off");
        }
        let mut placed = vec![0u8; 11];
        client.read_exact(&mut placed).unwrap();
        reading.apply(&mut placed);
        assert_eq!(&placed[..2], &[0x3E, 0x01], "the placement");
        assert_eq!(&placed[4..8], &worn.id.to_le_bytes(), "the item");
        assert_eq!(&placed[8..10], &equipped_bag.id.to_le_bytes(), "the equipped bag");
        assert_eq!(placed[10], worn_slot, "the slot its kind is worn in");
        // And what the agent is drawn wearing is sent again.
        let mut drawn = vec![0u8; 2 + 4 + 9 * 4];
        client.read_exact(&mut drawn).unwrap();
        reading.apply(&mut drawn);
        assert_eq!(&drawn[..2], &[0x6E, 0x00], "the agent's worn items");

        // 4e. A drop (`0x802C`, the item and a count byte): the stack is the state and **nothing goes
        // back**, which is what the working implementation does and what its notes on the two
        // candidates say each cost a live client (`ASURA/crates/asura-world/src/item.rs:187-246`).
        let dropped = starting
            .items
            .iter()
            .find(|item| item.id != worn.id && item.id != 1 && item.quantity > 1)
            .expect("the set carries a stack of more than one")
            .id;
        let before = crate::characters::DatabaseCharacters::new(Arc::clone(&characters), log.clone())
            .items_of(&character_text)
            .expect("the item rows are readable")
            .iter()
            .find(|row| row.item_id == dropped)
            .map(|row| row.quantity)
            .expect("the stack is one of the character's");
        let mut ask = vec![0x2C, 0x80];
        ask.extend_from_slice(&dropped.to_le_bytes());
        ask.push(1);
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();
        // **No answer**: the next thing the connection says is the answer to what is asked next -
        // here the entry position, which is the one `0x0196` frame. A drop puts nothing on the wire
        // at all (`ASURA/crates/asura-world/src/item.rs:236-246`).
        let mut ask = vec![0x88, 0x80];
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();
        let mut next = vec![0u8; 26];
        client.read_exact(&mut next).unwrap();
        reading.apply(&mut next);
        assert_eq!(
            &next[..2],
            &[0x96, 0x01],
            "the drop is answered with nothing, so the entry position is next; got {}",
            shared::network::socket::hex(&next)
        );
        let after = crate::characters::DatabaseCharacters::new(Arc::clone(&characters), log.clone())
            .items_of(&character_text)
            .expect("the item rows are readable")
            .iter()
            .find(|row| row.item_id == dropped)
            .map(|row| row.quantity)
            .expect("the stack is still there");
        assert_eq!(after, before - 1, "one was taken off the stack");

        // 5. The record is claimed once: a second claim finds nothing.
        let claimed = crate::maps::DatabaseTravels::new(Arc::clone(&login), log.clone())
            .claim(2, &crate::characters::uuid_text(&account), 0x1234)
            .expect("the travel table reads");
        assert!(claimed.is_none(), "the row was consumed by the connection");

        // The test's own character and its items go, leaving the databases as they were found.
        {
            let mut pool = characters.lock().unwrap();
            pool.query_with(
                "DELETE FROM \"item_instance\" WHERE \"character_uuid\" = $1",
                &[&character_text],
            )
            .unwrap();
            pool.query_with("DELETE FROM \"characters\" WHERE \"uuid\" = $1", &[&character_text])
                .unwrap();
        }

        manager.stop_network();
        log.shutdown();
    }

    #[test]
    #[ignore = "needs the login and character databases"]
    fn an_arrival_unlocks_the_map_it_reaches() {
        // R12 is not a gate the server applies: a connection closed for a claimed map the character
        // had not unlocked is what a doorway crossing into a new map would meet (the client's `007`).
        // `ASURA/crates/asura-world/src/player.rs:442-471`
        // is the rule: "the instance the character is standing in is reached, so it is unlocked - the
        // walk sets the bit, the bit never gates the walk". The character here has unlocked 148; the
        // login records a travel to 147; the load proceeds, and answering the players ask writes 147
        // into the reached instances.
        use common::configuration::{Config, Policy};
        use database::database::{read_settings, DatabaseKind, DatabaseWorkerPool};
        use database::updater::{collect_files, UpdateState};

        let _serial_auth = database::updater::apply::test_lock("auth");
        let _serial_characters = database::updater::apply::test_lock("characters");
        let log = Log::new();
        let config = Config::load_json("../config/flavors/Vanilla/worldserver.json", false, Policy::default())
            .expect("the world program's own configuration");

        let settings = read_settings(&config, DatabaseKind::Login).expect("the login settings");
        let mut pool = DatabaseWorkerPool::open(DatabaseKind::Login, &settings, &log)
            .expect("the login pool opens");
        let schema = collect_files(
            std::path::Path::new("../data/sql/base/db_auth"),
            UpdateState::Released,
        )
        .expect("the login schema");
        pool.apply_updates(&schema, &log).expect("the schema applies");
        let login = Arc::new(std::sync::Mutex::new(pool));

        let settings =
            read_settings(&config, DatabaseKind::Character).expect("the character settings");
        let mut pool = DatabaseWorkerPool::open(DatabaseKind::Character, &settings, &log)
            .expect("the character pool opens");
        let schema = collect_files(
            std::path::Path::new("../data/sql/base/db_characters"),
            UpdateState::Released,
        )
        .expect("the character schema");
        pool.apply_updates(&schema, &log).expect("the schema applies");
        let characters = Arc::new(std::sync::Mutex::new(pool));

        // The travel the login would have written for this connection: map 147, which the character
        // below has not unlocked.
        let account = [0xCCu8; 16];
        crate::maps::DatabaseTravels::new(Arc::clone(&login), log.clone())
            .record(&crate::maps::Travel {
                account,
                world: 2,
                map_id: 147,
                district: 1,
                language: 0,
                player_token: 0x2345,
                landing: None,
                login: 0,
            })
            .expect("the travel is recorded");

        // The character: one row, one unlock (148), no items needed - the load falls back to the
        // creation record's set.
        let character = [0xDDu8; 16];
        let character_text = crate::characters::uuid_text(&character);
        {
            let mut pool = characters.lock().unwrap();
            pool.query_with(
                "DELETE FROM \"character_unlock\" WHERE \"character_uuid\" = $1",
                &[&character_text],
            )
            .unwrap();
            pool.query_with(
                "DELETE FROM \"characters\" WHERE \"uuid\" = $1",
                &[&character_text],
            )
            .unwrap();
            pool.query_with(
                "INSERT INTO \"characters\" (\"uuid\", \"account_uuid\", \"name\", \"appearance\", \"primary_profession\", \"unlocked_professions\", \"campaign\", \"level\", \"gold\") \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
                &[
                    &character_text,
                    &crate::characters::uuid_text(&account),
                    &"Ununlocked One",
                    &0i64,
                    &1i64,
                    &2i64,
                    &0i64,
                    &1i64,
                    &0i64,
                ],
            )
            .unwrap();
        }
        let repository =
            crate::characters::DatabaseCharacters::new(Arc::clone(&characters), log.clone());
        repository
            .unlock_map(&character_text, 148)
            .expect("the character has one unlock");

        // The world hosts both outposts, so the claim is accepted and map 147 is loaded.
        let mut prepared = world();
        let mut maps = prepared.maps().to_vec();
        maps.push(crate::world::MapEntry {
            id: 147,
            kind: Some(crate::world::map_kind::OUTPOST),
            file_id: 112_508,
            name: "Ascalon Academy".to_string(),
            instance_value: None,
        });
        let mut spawns = prepared.spawns().to_vec();
        spawns.push(crate::maps::MapSpawn {
            map_id: 147,
            index: 0,
            x: 1000.0,
            y: 2000.0,
            plane: 0,
            angle: None,
        });
        prepared.set_maps(maps, spawns);
        let world = Arc::new(prepared);
        let _updating = updating(&world);

        let master = [0x44u8; MASTER_SECRET_LEN];
        let factory: shared::network::socket::SessionFactory = {
            let log = log.clone();
            let world = Arc::clone(&world);
            let characters = Arc::clone(&characters);
            let login = Arc::clone(&login);
            Arc::new(move || {
                Box::new(
                    WorldSession::new(log.clone(), &world)
                        .with_master(master)
                        .with_characters(Arc::clone(&characters))
                        .with_login(Arc::clone(&login)),
                ) as Box<dyn Session>
            })
        };
        let mut manager = shared::network::socket_mgr::SocketMgr::new(factory);
        let port = manager.start_network("127.0.0.1", 0, 1).unwrap();
        let mut client = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();

        // 1. The version message, naming the creation instance, and the token pair the travel holds.
        let version = GameVersion {
            version: 39167,
            h0008: 1,
            map_token: 2,
            map_id: 0,
            player_token: 0x2345,
            account,
            character,
            h0038: 0,
            h003c: 0,
        };
        client.write_all(&version.encode()).unwrap();

        // 2. The seed exchange, the load block, the ping pair, the entry point and the players ask:
        // the map is loaded, not refused.
        let mut public = [0u8; handshake::PUBLIC_LEN];
        public[0] = 2;
        let mut seed = CLIENT_SEED_HEADER.to_le_bytes().to_vec();
        seed.extend_from_slice(&public);
        client.write_all(&seed).unwrap();
        let mut answer = [0u8; handshake::SERVER_SEED_LEN];
        client.read_exact(&mut answer).unwrap();
        let master = {
            let shared = handshake::shared_secret(&public).expect("the exchange");
            let mut master = [0u8; MASTER_SECRET_LEN];
            for index in 0..MASTER_SECRET_LEN {
                master[index] = answer[2 + index] ^ shared[index];
            }
            master
        };
        let key = handshake::derive_key(&master);
        let mut reading = common::cryptography::Arc4::new(&key);
        let mut sending = common::cryptography::Arc4::new(&key);

        let grid = crate::maps::cartography::init_frames(crate::maps::cartography::grid_for(147));
        // The instance table closes the block, and this test's world states one value (map 148's).
        let (table, _) = crate::maps::instance_table::table_for(world.maps());
        let block_size = instance_packets::instance_load_head().len()
            + instance_packets::instance_player_data_start().len()
            + instance_packets::instance_load_player_name("Ununlocked One").len()
            + instance_packets::instance_load_info(1, 147, 1, 1, 0, 0).len()
            + grid.iter().map(Vec::len).sum::<usize>()
            + table.frames().iter().map(Vec::len).sum::<usize>();
        let mut block = vec![0u8; block_size];
        client.read_exact(&mut block).unwrap();
        reading.apply(&mut block);
        assert_eq!(&block[..2], &[0x7C, 0x01], "the load head arrives");

        let mut ping = vec![0u8; 8];
        client.read_exact(&mut ping).unwrap();
        reading.apply(&mut ping);
        let mut ask = vec![0x88, 0x80];
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();
        let mut spawn = vec![0u8; 26];
        client.read_exact(&mut spawn).unwrap();
        reading.apply(&mut spawn);
        assert_eq!(&spawn[..2], &[0x96, 0x01], "the entry point arrives");
        let mut ask = vec![0x90, 0x80];
        ask.extend_from_slice(&[0u8; 17]);
        sending.apply(&mut ask);
        client.write_all(&ask).unwrap();
        let players = read_load_frames(&mut client, &mut reading);
        assert_eq!(
            players.last().map(|(header, _)| *header),
            Some(instance_packets::INSTANCE_LOAD_FINISH),
            "the load finishes on map 147"
        );

        // 3. The arrival is what wrote the bit: the character had 148, and now has 147 as well.
        let unlocked = repository
            .unlocked_maps(&character_text)
            .expect("the character's unlocks");
        assert_eq!(
            unlocked,
            vec![147, 148],
            "the map the character arrived in is unlocked (R12)"
        );

        // The character's own rows go, leaving the databases as they were found.
        {
            let mut pool = characters.lock().unwrap();
            pool.query_with(
                "DELETE FROM \"character_unlock\" WHERE \"character_uuid\" = $1",
                &[&character_text],
            )
            .unwrap();
            pool.query_with("DELETE FROM \"characters\" WHERE \"uuid\" = $1", &[&character_text])
                .unwrap();
        }

        manager.stop_network();
        log.shutdown();
    }

    #[test]
    #[ignore = "needs the character database"]
    fn a_creation_confirm_writes_a_character_row() {
        // The confirm, played against the real character database: the client's bytes go in, a row
        // comes out, and the answer says the same name. This is the stage's proof with a database in
        // it rather than a stub.
        use common::configuration::{Config, Policy};
        use database::database::{read_settings, DatabaseKind, DatabaseWorkerPool};
        use database::updater::{collect_files, UpdateState};

        // A console appender, so the session's own words are visible in this test's output.
        let _serial = database::updater::apply::test_lock("characters");
        let log = Log::new();
        let speaking = Config::parse(
            "Appender.Console = 1,6,0
Logger.root = 6,Console
",
            std::path::PathBuf::from("test.conf"),
            Policy::default(),
        );
        log.initialize(&speaking).expect("the test can speak");
        let config = Config::load_json("../config/flavors/Vanilla/worldserver.json", false, Policy::default())
            .expect("the world program's own configuration");
        let settings =
            read_settings(&config, DatabaseKind::Character).expect("the character settings");
        let mut pool = DatabaseWorkerPool::open(DatabaseKind::Character, &settings, &log)
            .expect("the pool opens");
        let schema = collect_files(
            std::path::Path::new("../data/sql/base/db_characters"),
            UpdateState::Released,
        )
        .expect("the characters schema");
        pool.apply_updates(&schema, &log).expect("the schema applies");
        // The name this test uses may be left behind by an earlier run, and a taken name is a
        // refusal, so the row goes first: the test's own character and nobody else's.
        pool.query_with(
            "DELETE FROM characters WHERE name = $1",
            &[&"Kryta Test"],
        )
        .expect("no leftover character");
        let pool = Arc::new(std::sync::Mutex::new(pool));

        let world = Arc::new(world());
        let _updating = updating(&world);
        let master = [0x77u8; MASTER_SECRET_LEN];
        let factory: shared::network::socket::SessionFactory = {
            let log = log.clone();
            let world = Arc::clone(&world);
            let pool = Arc::clone(&pool);
            Arc::new(move || {
                Box::new(
                    WorldSession::new(log.clone(), &world)
                        .with_master(master)
                        .with_characters(Arc::clone(&pool)),
                ) as Box<dyn Session>
            })
        };

        let mut manager = shared::network::socket_mgr::SocketMgr::new(factory);
        let port = manager.start_network("127.0.0.1", 0, 1).unwrap();
        let mut client = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();

        // The version message, with an account this test owns.
        let mut account = [0u8; 16];
        account[0] = 0xC1;
        account[15] = 0x0D;
        let version = GameVersion {
            version: 39167,
            h0008: 1,
            map_token: 2,
            map_id: 0,
            player_token: 0x1234,
            account,
            character: [0; 16],
            h0038: 0,
            h003c: 0,
        };
        client.write_all(&version.encode()).unwrap();

        // The seed exchange.
        let mut public = [0u8; handshake::PUBLIC_LEN];
        public[0] = 2;
        let mut seed = CLIENT_SEED_HEADER.to_le_bytes().to_vec();
        seed.extend_from_slice(&public);
        client.write_all(&seed).unwrap();

        let mut answer = [0u8; handshake::SERVER_SEED_LEN];
        client.read_exact(&mut answer).unwrap();
        let mut reading = common::cryptography::Arc4::new(&handshake::derive_key(&master));
        let mut sending = common::cryptography::Arc4::new(&handshake::derive_key(&master));

        let mut block = vec![0u8; creation_load_block().len()];
        client.read_exact(&mut block).unwrap();
        reading.apply(&mut block);

        // The confirm, in the client's own size: sixteen bytes plus twice the name
        // (`docs/game-rules.md`, E73 - "32 bytes for an 8-character name, 30 for 7"), which is the
        // header, the count, the name, the packed appearance word and eight more bytes.
        let name = "Kryta Test";
        let units: Vec<u16> = name.encode_utf16().collect();
        let appearance_at = 4 + units.len() * 2;
        let mut confirm = vec![0u8; 16 + units.len() * 2];
        confirm[0..2].copy_from_slice(&0x808Bu16.to_le_bytes());
        confirm[2..4].copy_from_slice(&(units.len() as u16).to_le_bytes());
        for (index, unit) in units.iter().enumerate() {
            let at = 4 + index * 2;
            confirm[at..at + 2].copy_from_slice(&unit.to_le_bytes());
        }
        confirm[appearance_at..appearance_at + 4].copy_from_slice(&0x00AB_CDEFu32.to_le_bytes());
        let mut scrambled = confirm.clone();
        sending.apply(&mut scrambled);
        client.write_all(&scrambled).unwrap();

        // The answer: `0x0188` with the character's id, its name, and the twenty-six bytes measured
        // after them.
        let mut answered = vec![0u8; 2 + 16 + 2 + units.len() * 2 + 2 + 2 + crate::characters::CHARACTER_SETTINGS_LEN];
        client.read_exact(&mut answered).unwrap();
        reading.apply(&mut answered);
        assert_eq!(&answered[..2], &0x0188u16.to_le_bytes(), "the creation succeeded");

        manager.stop_network();

        // And the row is there, under the account the version message named.
        let uuid_text = crate::characters::uuid_text(&{
            let mut id = [0u8; 16];
            id.copy_from_slice(&answered[2..18]);
            id
        });
        let mut guard = pool.lock().unwrap();
        let rows = guard
            .query_with(
                "SELECT \"name\", \"appearance\" FROM \"characters\" WHERE \"uuid\" = $1",
                &[&uuid_text],
            )
            .expect("the row is readable");
        assert_eq!(rows.len(), 1, "one row was written");
        assert_eq!(rows[0].get::<usize, String>(0), name);
        drop(guard);

        // The character's items are rows now, and the rows draw the same stream the creation
        // record's set draws: one row per item, and the load's block is byte-identical.
        let characters = crate::characters::DatabaseCharacters::new(Arc::clone(&pool), log.clone());
        let held = characters.items_of(&uuid_text).expect("the item rows are readable");
        assert!(!held.is_empty(), "the confirm writes the character's starting items");
        let expected = world.creation().inventory(0, character_packets::DEFAULT_PROFESSION);
        assert_eq!(
            held.len(),
            expected.items.len(),
            "one row per item the set carries"
        );
        let templates = templates_from(world.creation().definitions());
        let from_rows = crate::creation::inventory_from_held(
            crate::creation::bags(world.creation()),
            &held,
            &templates,
            &log,
        );
        assert_eq!(
            crate::creation::load_item_stream(&from_rows, 0),
            crate::creation::load_item_stream(&expected, 0),
            "the rows draw the same item stream the set does"
        );

        // R12: the character starts with the world's first outpost unlocked - map 148, the only
        // outpost this world hosts.
        assert_eq!(
            characters
                .unlocked_maps(&uuid_text)
                .expect("the unlocks are readable"),
            vec![148],
            "the starting map is unlocked"
        );
        log.shutdown();
    }

}
