//! Going from one map to another: the doorway a step crosses, the maps this world can serve, where a
//! typed teleport goes, and the hand-off a travel starts with.
//!
//! One of the rules of play the world offers (`docs/port/26-simulation-contract.md`): a handler reads
//! the message, asks, and writes the answer. The behaviours are their sources' and each cites its
//! own; nothing here changes what a client is sent. Every operation still runs on the caller's thread
//! and talks to the database as it goes.

use common::logging::LogLevel;

use crate::world::players::Note;
use crate::world::{MapEntry, World};

/// What a step across a map's doorway leads to (`World::crossing`).
#[derive(Debug, Clone, PartialEq)]
pub enum Crossing {
    /// The step crossed no wall.
    None,
    /// It crossed an arch that names no destination.
    NoDestination,
    /// It crossed to a map this world cannot serve.
    NotHosted {
        /// The map the arch names.
        to_map: u32,
        /// Where the receiving map would have put the traveller.
        arrival: Option<crate::maps::Arrival>,
    },
    /// It crossed to a map this world hosts.
    To {
        /// The map the traveller goes to.
        destination: MapEntry,
        /// Where the receiving map puts the traveller, when it states an arrival for this doorway.
        arrival: Option<crate::maps::Arrival>,
    },
}

/// Who is travelling, as a travel record names them.
#[derive(Debug, Clone, Copy)]
pub struct Traveller<'a> {
    /// The account.
    pub account: [u8; 16],
    /// Which login of that account the travel stays in.
    pub login: u64,
    /// The character.
    pub character: &'a [u8; 16],
    /// The map being left.
    pub from_map: u32,
}

/// A travel the world started: what the redirect has to carry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TravelStarted {
    /// The address the client dials.
    pub host: [u8; 4],
    /// The port it dials.
    pub port: u16,
    /// The number the arriving connection presents.
    pub player_token: u32,
    /// The redirect's own explorable flag for the destination.
    pub is_explorable: u32,
}

/// Why a typed teleport names nowhere to go (`World::teleport_target`).
#[derive(Debug, Clone, PartialEq)]
pub enum NoTeleport {
    /// The argument names nothing.
    Empty,
    /// No alias and no map of this world's pack answers to it.
    UnknownName,
    /// The alias is known and has no map config.
    NoConfig(String),
    /// The map is named and this world hosts no row for it.
    NotHosted {
        /// The map's id.
        map_id: u32,
        /// What it is called.
        label: String,
    },
    /// The character already stands in it.
    AlreadyHere,
}

impl World {
    /// What a step across a map leads to: the map's own arches decide whether it crosses a wall, an
    /// arch that names no destination leads nowhere, and the receiving map's arrival decides where the
    /// traveller stands (`ASURA/crates/asura-world/src/travel.rs:319-388`, `portal_crossed`).
    pub fn crossing(&self, from_map: u32, from: (f32, f32), to: (f32, f32)) -> Crossing {
        let Some(crossed) = self.portals().crossed(from_map, from, to) else {
            return Crossing::None;
        };
        let Some(to_map) = crossed.to_map else {
            return Crossing::NoDestination;
        };
        // The receiving map decides where the traveller stands: an arrival it states for this map is a
        // position and a facing; without one the destination falls back to its own spawn point.
        let arrival = self
            .arrivals()
            .iter()
            .find(|arrival| arrival.map_id == to_map && arrival.from_map == from_map)
            .copied();
        match self.hosted(to_map) {
            Some(destination) => Crossing::To {
                destination,
                arrival,
            },
            None => Crossing::NotHosted { to_map, arrival },
        }
    }

    /// A map this world can put a client in, by id. A record the client can resolve and this world
    /// cannot load is not servable (`ASURA/crates/asura-world/src/catalogue.rs:54-63`).
    pub fn hosted(&self, map_id: u32) -> Option<MapEntry> {
        self.maps()
            .iter()
            .find(|map| map.id == map_id && map.is_hostable())
            .cloned()
    }

    /// Where `/tp <alias>` goes: GWPS's `GameSrv_HandleTeleportCommand` (`GmCommands.c:155-216`),
    /// ported from `ASURA/crates/asura-world/src/travel.rs:184-258` (`teleport`), with its refusals in
    /// its order. The alias table is asked first - GWPS accepts `lakeside` as well as `lakeside
    /// county` - and then this world's own pack (`chat::pack_target`).
    pub fn teleport_target(&self, argument: &str, here: u32) -> Result<MapEntry, NoTeleport> {
        if crate::chat::alias_key(argument).is_empty() {
            return Err(NoTeleport::Empty);
        }
        let (map_id, label) = match crate::chat::travel_target(argument) {
            Some(target) => {
                if !target.hosted {
                    return Err(NoTeleport::NoConfig(target.label.to_string()));
                }
                (target.map_id, target.label.to_string())
            }
            None => match crate::chat::pack_target(argument, self.maps()) {
                Some(map) => (map.id, map.name.clone()),
                None => return Err(NoTeleport::UnknownName),
            },
        };
        let Some(destination) = self.hosted(map_id) else {
            return Err(NoTeleport::NotHosted { map_id, label });
        };
        if map_id == here {
            return Err(NoTeleport::AlreadyHere);
        }
        Ok(destination)
    }

    /// Start a travel: draw its token, write the hand-off the arriving connection claims, and place the
    /// character for the destination (`ASURA/crates/asura-world/src/travel.rs:396-468`).
    ///
    /// The hand-off is written before the redirect is sent: the connection the client is about to open
    /// reads it to learn the map and the district. It is the login database's row, because that is
    /// where this stack's login writes the one a client asks for (`docs/port/06-world-plan.md`, "The
    /// three seams"). A travel that cannot be handed off is refused - the client would reconnect with
    /// nothing to claim.
    ///
    /// `notes` takes what there is to say besides the refusal.
    pub fn start_travel(
        &self,
        traveller: Traveller<'_>,
        destination: &MapEntry,
        landing: Option<(f32, f32)>,
        notes: &mut Vec<Note>,
    ) -> Result<TravelStarted, String> {
        // The address the client will dial. The working implementation publishes one (`--public`,
        // `ASURA/crates/asura-world/src/main.rs:73`); this world states it in its own file.
        let Some((host, port)) =
            crate::server::world_session::parse_address(&self.settings().public_address)
        else {
            return Err(format!(
                "World.PublicAddress is '{}', which is not an IPv4 address and port; the travel is refused.",
                self.settings().public_address
            ));
        };

        // A number drawn per travel, so the world can tell one client's connection from another's.
        let mut token_bytes = [0u8; 4];
        if getrandom::getrandom(&mut token_bytes).is_err() {
            notes.push((
                LogLevel::Warn,
                "no entropy for the player token; using zero.".to_string(),
            ));
        }
        let player_token = u32::from_le_bytes(token_bytes);

        let Some(travels) = self.travels() else {
            return Err(format!(
                "a travel to map {} cannot be handed off without the login database; the connection stays where it is.",
                destination.id
            ));
        };
        let travel = crate::maps::Travel {
            account: traveller.account,
            world: self.realm(),
            map_id: destination.id,
            district: 0,
            language: 0,
            player_token,
            // The landing a crossing hands over; every other trigger states none, which clears the
            // saved position rather than keeping it (travel.rs:396-400, 446-468).
            landing: landing.map(|(x, y)| crate::maps::travels::Landing {
                x,
                y,
                plane: 0,
                from_map: traveller.from_map,
            }),
            // The same client, travelling on: the hand-off stays in the login it arrived on.
            login: traveller.login,
        };
        travels.record(&travel).map_err(|error| {
            format!(
                "the travel to map {} was not recorded ({error}); the client would reconnect with no hand-off, so the redirect is not sent.",
                destination.id
            )
        })?;
        notes.push((
            LogLevel::Debug,
            format!(
                "the travel to map {} is recorded for world {}; the world claims it when the connection presents token 0x{player_token:08X}.",
                destination.id, self.realm()
            ),
        ));

        // The arriving position is the destination's to decide, and it is written before the redirect.
        // Best-effort: a failed write must not refuse a travel the player asked for, and a spawn point
        // is the worst case if it does.
        if let Err(error) = self.place_for_travel(traveller.character, destination, landing) {
            notes.push((
                LogLevel::Warn,
                match landing {
                    Some(_) => format!(
                        "the landing point for map {} was not written ({error}); the destination's spawn list answers instead.",
                        destination.id
                    ),
                    None => format!(
                        "the saved position was not cleared for the travel to map {} ({error}); the destination may resume where the character stood.",
                        destination.id
                    ),
                },
            ));
        }

        Ok(TravelStarted {
            host,
            port,
            player_token,
            is_explorable: self
                .settings()
                .travel_explorable
                .flag(destination.kind.unwrap_or(0)),
        })
    }
}
