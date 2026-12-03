//! The attack family: `GAME_CMSG_ATTACK_AGENT` (`0x8026 [target, 0]`), and the attack's stop when the
//! player moves or plays an emote.
//!
//! Reference: `WorldSession::HandleAttackSwingOpcode` and `HandleAttackStopOpcode`
//! (`src/server/game/Handlers/CombatHandler.cpp`), which read the target and hand it to
//! `Player::Attack`. The decision - whether the target is a foe, when each swing lands, what it does -
//! is `game/Combat/Fight.rs`'s, through the copy (`game/Districts/Fighting.rs`); what is here is the
//! translation and the answer.

use common::logging::LogLevel;
use shared::cryptography::AuthCrypt;
use shared::network::socket::SessionIo;

use crate::server::world_session::{Connection, MapLoad, WorldSession};

/// The bag a character wears things in: `BagType_Equipped` (`game/src/Creation/mod.rs`).
const BAG_EQUIPPED: u8 = 2;

impl WorldSession {
    /// The player orders an attack (`0x8026 [target, 0]`, `practice-target.jsonl` seq 128): the attack
    /// starts and its first frames go back (seq 129-131), or the log says why it did not.
    pub(crate) async fn answer_attack_agent(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
        load: &MapLoad<'_>,
    ) {
        let Some(target) = message
            .get(2..6)
            .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: an attack order is {} bytes and needs 7; it cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        let Some(rules) = self.world.combat_rules() else {
            self.say(
                LogLevel::Warn,
                format!("Gameplay connection from {peer}: an attack on agent {target} with no attack numbers read; nothing is sent."),
            );
            return;
        };
        // The weapon is the worn item whose kind the world knows as one, from what the load read.
        let equipped: Vec<u16> = load
            .inventory
            .bags
            .iter()
            .filter(|bag| bag.kind == BAG_EQUIPPED)
            .map(|bag| bag.id)
            .collect();
        let Some((weapon, item)) = load.inventory.items.iter().find_map(|item| {
            let worn = item.bag_id.is_some_and(|bag| equipped.contains(&bag));
            rules
                .weapon(item.item_type)
                .filter(|_| worn)
                .map(|weapon| (weapon.clone(), item))
        }) else {
            self.say(
                LogLevel::Info,
                format!(
                    "Gameplay connection from {peer}: an attack on agent {target} with no weapon worn; no recording shows an unarmed attack, so nothing is sent."
                ),
            );
            return;
        };
        let player_id = state.player_id();
        let Some(copy) = state.copy().cloned() else {
            return;
        };
        let started = {
            let Ok(mut copy) = copy.lock() else {
                return;
            };
            let Some(agent) = copy.agent_of(player_id) else {
                return;
            };
            copy.attack(
                std::time::Instant::now(),
                crate::combat::Attacker {
                    player_id,
                    agent,
                    level: u32::from(load.sheet.level),
                    weapon,
                    modifiers: item.modifiers.clone(),
                    rank: None,
                    speed_modifier: 1.0,
                },
                target,
                rules,
            )
        };
        match started {
            Ok(frames) => {
                self.send(io, peer, crypt, &frames, "an attack's start").await;
            }
            Err(refused) => self.say(
                LogLevel::Info,
                format!("Gameplay connection from {peer}: the attack on agent {target} is not started: {refused:?}; nothing is sent."),
            ),
        }
    }

    /// The frames that stop the player's attack, and the attack stopped: none when it was not
    /// attacking (`game/Combat/Fight.rs`, `Fight::stop`).
    pub(crate) fn attack_stop_frames(&self, state: &Connection) -> Vec<Vec<u8>> {
        let player_id = state.player_id();
        state
            .copy()
            .and_then(|copy| copy.lock().ok().map(|mut copy| copy.stop_attack(player_id)))
            .unwrap_or_default()
    }

    /// The player moved: its attack stops before the move is answered (`armour-suits.jsonl` seq 151-152
    /// and 255-257, then the move's own answer).
    pub(crate) async fn stop_attack_on_move(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
    ) {
        let frames = self.attack_stop_frames(state);
        if !frames.is_empty() {
            self.send(io, peer, crypt, &frames, "an attack's stop")
                .await;
        }
    }

    /// An emote aimed at an NPC: a judge whose test it ends is told (`master-of-damage.jsonl` seq 338).
    pub(crate) fn emote_at_judge(
        &self,
        state: &Connection,
        peer: &str,
        target: u32,
        command: &str,
    ) {
        let player_id = state.player_id();
        let Some(copy) = state.copy() else {
            return;
        };
        let map = self.world.npc_combat(state.map_id());
        let closed = copy.lock().is_ok_and(|mut copy| {
            copy.emote_at_npc(std::time::Instant::now(), player_id, target, command, map)
        });
        if closed {
            self.say(
                LogLevel::Debug,
                format!("Gameplay connection from {peer}: /{command} at agent {target} ends its damage test."),
            );
        }
    }
}
