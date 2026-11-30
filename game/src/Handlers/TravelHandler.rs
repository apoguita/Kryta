//! The travel family: a transfer from one map to another, and the three things that can start one.
//!
//! Reference: `src/server/game/Handlers/` has no travel file of its own - a transfer is a game object's
//! operation there (`Player::TeleportTo`, and the map-to-map hand-off) driven by the handler that saw
//! the request. The behaviours here are ASURA's, ported whole, and its own files say why they are one
//! cycle and not one per trigger: `ASURA/crates/asura-world/src/travel.rs` - `/tp`
//! (`answer_teleport_command`, `travel.rs:184-258`), the world map's request (`answer_party_travel`,
//! `:279-302`), the travel object's touch (`answer_travel_init`, `:132-169`), and the doorway a step
//! crossed (`cross_portal`, `:319-388`). Every one of them ends in `begin_transfer` (`:401-534`).
//!
//! Each trigger is an `impl WorldSession` method the session calls; `begin_transfer` is private to
//! this file.

use common::logging::LogLevel;
use shared::cryptography::AuthCrypt;
use shared::network::socket::SessionIo;

use crate::server::world_session::CharacterSheet;
use crate::server::packets::{
    agent_packets, character_packets, misc_packets, party_packets,
};
use crate::server::world_session::{Connection, WorldSession, TRAVEL_EFFECT};
use crate::world::players::{Crossing, NoTeleport, Traveller};

impl WorldSession {
    /// A crossing decided from the player's **own step**: where the character stood before this report
    /// and where it stands after it.
    ///
    /// `ASURA/crates/asura-world/src/travel.rs:319-388` (`portal_crossed`), ported whole: a crossing
    /// already in flight owns the connection, the map's own arches decide whether the step crosses a
    /// wall, an arch that names no destination does nothing and says so, and the receiving map's
    /// arrival decides where the traveller stands. It ends in the same `begin_transfer` every other
    /// trigger ends in, because GWPS has one cycle and not one per trigger.
    pub(crate) async fn cross_portal(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
        from: (f32, f32),
        to: (f32, f32),
    ) {
        if state.moved {
            return;
        }
        let from_map = state.map_id();
        let (destination, arrival) = match self.world.crossing(from_map, from, to) {
            Crossing::None => return,
            Crossing::NoDestination => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: the character crossed a doorway of map {from_map} from ({:.0}, {:.0}) to ({:.0}, {:.0}); no destination is recorded for that doorway.",
                        from.0, from.1, to.0, to.1
                    ),
                );
                return;
            }
            Crossing::NotHosted { to_map, arrival } => {
                self.say_crossing(peer, from_map, from, to, to_map, arrival);
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: instance {to_map} cannot be served by this world; the crossing is refused."
                    ),
                );
                return;
            }
            Crossing::To {
                destination,
                arrival,
            } => {
                self.say_crossing(peer, from_map, from, to, destination.id, arrival);
                (destination, arrival)
            }
        };
        let landing = arrival.map(|arrival| (arrival.x, arrival.y));
        self.begin_transfer(state, io, peer, crypt, sheet, &destination, landing)
            .await;
    }

    /// Say which doorway was crossed, and where the receiving map puts the traveller.
    fn say_crossing(
        &self,
        peer: &str,
        from_map: u32,
        from: (f32, f32),
        to: (f32, f32),
        to_map: u32,
        arrival: Option<crate::maps::Arrival>,
    ) {
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: the character crossed the doorway of map {from_map} at ({:.0}, {:.0}) -> ({:.0}, {:.0}): crossing to {to_map}{}",
                from.0,
                from.1,
                to.0,
                to.1,
                match arrival {
                    Some(arrival) => format!(
                        " (arrival at ({:.1}, {:.1}) facing {:.2})",
                        arrival.x,
                        arrival.y,
                        arrival.angle.unwrap_or(0.0)
                    ),
                    None => " (no arrival stated; the destination's spawn point answers)".to_string(),
                }
            ),
        );
    }

    /// `GAME_CMSG_PARTY_TRAVEL` (`0x80B1`, nine bytes): the client asks for an instance from the
    /// world map.
    ///
    /// `ASURA/crates/asura-world/src/travel.rs`, `handle_party_travel`: the first two bytes are the
    /// instance it wants; a map this world does not host is refused by saying so, and a map it hosts goes
    /// to `begin_transfer`. The nine bytes are the client's own frame - `B1 80 | 94 00 | 02 | 00 00 | 0...`
    /// in the working implementation's log - of which only the instance is read here, exactly as there.
    pub(crate) async fn answer_party_travel(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
    ) {
        let body = &message[2..];
        if body.len() < 2 {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a travel request is {} bytes and names no instance; it cannot be read.",
                    message.len()
                ),
            );
            return;
        }
        let map_id = u32::from(u16::from_le_bytes([body[0], body[1]]));
        // A record the client can resolve and this world cannot load is not servable
        // (`World::hosted`).
        let Some(destination) = self.world.hosted(map_id) else {
            self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: instance {map_id} cannot be served by this world; the travel is refused."
                ),
            );
            return;
        };
        self.begin_transfer(state, io, peer, crypt, sheet, &destination, None).await;
    }

    /// The frames a travel puts on the wire, in the working implementation's own order
    /// (`ASURA/crates/asura-world/src/travel.rs:480-518`): the player's agent takes the travel effect,
    /// its walk stops, the redirect names where to reconnect and with what token, the map update follows
    /// in its twelve-byte form, and the travelling body is withdrawn from the map it is leaving - the party
    /// size, the party, the player and the agent.
    async fn begin_transfer(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
        destination: &crate::world::MapEntry,
        landing: Option<(f32, f32)>,
    ) {
        // A travel already in flight owns this connection: the client is about to reconnect, and a
        // second redirect would send it two.
        if state.moved {
            return;
        }
        state.moved = true;

        // The world starts the travel: the token, the hand-off the arriving connection claims and the
        // character's place at the destination, all before the redirect (`World::start_travel`).
        let mut notes = Vec::new();
        let started = self.world.start_travel(
            Traveller {
                account: state.account,
                login: state.login,
                character: &sheet.uuid,
                from_map: state.map_id(),
            },
            destination,
            landing,
            &mut notes,
        );
        for (level, note) in notes {
            self.say(level, format!("Gameplay connection from {peer}: {note}"));
        }
        let started = match started {
            Ok(started) => started,
            Err(refusal) => {
                self.say(
                    LogLevel::Error,
                    format!("Gameplay connection from {peer}: {refusal}"),
                );
                return;
            }
        };
        let (host, port, player_token) = (started.host, started.port, started.player_token);

        let agent = state.player_id();
        let player = state.player_id();
        let is_explorable = started.is_explorable;
        let frames = vec![
            agent_packets::agent_update_effects(agent, TRAVEL_EFFECT).1,
            agent_packets::agent_stop_moving(agent).1,
            misc_packets::transfer_game_server_info(
                host,
                port,
                self.world.realm(),
                0, // region: the reference sends its district's region, and this world has no regions
                player_token,
                is_explorable,
                destination.id,
            )
            .1,
            misc_packets::map_update_current_redirect(destination.id).1,
            party_packets::player_update_party_size(player, 1),
            party_packets::player_update_party(player, 0),
            character_packets::player_destroy(player).1,
            agent_packets::world_remove_agent(agent).1,
        ];
        self.send(io, peer, crypt, &frames, "the redirect").await;
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: the character '{}' travels to map {} ('{}'); the client is told to dial {}.{}.{}.{}:{} with token 0x{player_token:08X}.",
                sheet.name,
                destination.id,
                destination.name,
                host[0],
                host[1],
                host[2],
                host[3],
                port
            ),
        );
    }

    /// `GAME_CMSG_TRAVEL_INIT` (`0x80C1`, ten bytes): the client touched a travel object - a portal, a
    /// door, a signpost.
    ///
    /// `ASURA/crates/asura-world/src/travel.rs:132-169` (`handle_travel_init`), ported whole: the two
    /// agent ids are read - the object the player used, and a second one that has been zero in every
    /// measurement - and the touch is named in the log. **It names an agent, not a map**, so the
    /// destination is this server's knowledge and not the client's: the object it names leads somewhere
    /// only because a row says so. The doorway crossing itself is decided from the player's own step
    /// (`travel.rs:319-388`, `portal_crossed`), not from this message, so this arm starts no transfer -
    /// which is exactly what it does in the working implementation.
    pub(crate) async fn answer_travel_init(
        &self,
        state: &mut Connection,
        peer: &str,
        message: &[u8],
        sheet: &CharacterSheet,
    ) {
        let body = &message[2..];
        if body.len() < 8 {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a travel touch is {} bytes and needs 10; it cannot be read.",
                    message.len()
                ),
            );
            return;
        }
        let agent = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
        let other = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: the character '{}' touched a travel object in map {}: TRAVEL_INIT agent 0x{agent:08X}, second 0x{other:08X}; no portal row names that agent, so no travel starts.",
                sheet.name,
                state.map_id()
            ),
        );
    }

    /// `/tp <alias>` and `/teleport <alias>`: GWPS's `GameSrv_HandleTeleportCommand`
    /// (`GmCommands.c:155-216`), ported whole from
    /// `ASURA/crates/asura-world/src/travel.rs:184-258` (`teleport`).
    ///
    /// A teleport is not a position change - it is a **server transfer**, the same cycle a portal
    /// starts, so it ends in `begin_transfer` exactly as the client's own request does. GWPS's
    /// three refusals are here verbatim, in its order: an argument that names nothing, an alias its
    /// table does not list (`Unknown map name. Type /maps.`), a target with no map config, a target
    /// this world has no row for, and finally the command's own "You are already here."
    ///
    /// What is not here, and is named rather than hidden: the working implementation also loads a
    /// destination on demand (`--on-demand`, `travel.rs:216-247`); this world has no such switch, so a
    /// map it has no row for is refused instead of loaded.
    pub(crate) async fn answer_teleport_command(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
        argument: &str,
    ) {
        let destination = match self.world.teleport_target(argument, state.map_id()) {
            Ok(destination) => destination,
            // `GmCommand_ToAscii` refuses an empty argument, and the answer is the invalid-command line
            // (`GmChat.c:130-140`), which is the one server-composed sentence GWPS sends.
            Err(NoTeleport::Empty) => {
                self.answer_line(state, io, peer, crypt, "Unknown command").await;
                return;
            }
            // `GmCommands.c:172-177`: "Unknown map name. Type /maps." - GWPS's own sentence, sent on
            // the answer channel (`GmChat.c:116-143`).
            Err(NoTeleport::UnknownName) => {
                self.answer_line(state, io, peer, crypt, "Unknown map name. Type /maps.")
                    .await;
                return;
            }
            // `GmCommands.c:180-190`: GWPS refuses a target with no `GmMapConfig` rather than letting
            // its map load fall back to Kamadan.
            Err(NoTeleport::NoConfig(label)) => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: That map has no config; the server would fall back, so the teleport is refused ({label})."
                    ),
                );
                return;
            }
            // The map is named; this world hosts no row for it. GWPS pre-spawns one server per map,
            // so its answer would be a transfer; this one can only say so.
            Err(NoTeleport::NotHosted { map_id, label }) => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: {label} ({map_id}) is not hosted by this world; the teleport is refused."
                    ),
                );
                return;
            }
            // `GmCommands.c:198-202`. **The command's own refusal, not a travel policy**: the
            // client-driven requests (`0x80B1`) are carried out without this check, because there the
            // client has already decided and a second opinion is a gate.
            Err(NoTeleport::AlreadyHere) => {
                self.answer_line(state, io, peer, crypt, "You are already here.").await;
                return;
            }
        };
        self.begin_transfer(state, io, peer, crypt, sheet, &destination, None).await;
    }
}
