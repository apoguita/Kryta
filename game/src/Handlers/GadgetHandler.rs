//! The gadget family: a gadget used (`0x8051`), a bundle picked up (`0x803F`, when the agent is a
//! bundle) and a bundle dropped (`0x802E`).
//!
//! Reference: `WorldSession::HandleGameObjectUseOpcode` (`src/server/game/Handlers/SpellHandler.cpp:329`),
//! which reads the object and calls `GameObject::Use`. The reference keeps it in its spell handler; it
//! is a file of its own here because this tree's skill handler is another subject's. What each message
//! is answered with is the retail server's (`recordings/client/feature/isle/gadgets.jsonl`, read in
//! `docs/evidence/recordings-2026-12-02/isle-arrival-dialogue-gadgets.md` section C), and what a use
//! does is the copy's (`game/src/Districts/Gadgets.rs`) by the map's `gadgets.json`.

use common::logging::LogLevel;
use shared::cryptography::AuthCrypt;
use shared::network::socket::SessionIo;

use crate::districts::running::gadgets::UseAnswer;
use crate::server::packets::{agent_packets, item_packets};
use crate::server::world_session::{CharacterSheet, Connection, WorldSession};

impl WorldSession {
    /// `GAME_CMSG_INTERACT_GADGET` (`0x8051`): `{gadget: AgentId, Byte}` (Headquarter
    /// `code/client/agent.c:1095-1110`; seq 31 `[21, 0]`). Answered by the copy: a walk to the gadget
    /// (seq 182-183), the use's own messages (seq 248-249), or nothing (seq 76).
    pub(crate) async fn answer_interact_gadget(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
    ) {
        let Some(gadget) = dword_at(message, 2) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a gadget use of {} bytes cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        let player = state.player_id();
        // An agent id for a bundle the use may put on the ground (a captured flag's new one, seq 811).
        let spare = self.world.allocate_player_id();
        let answer = state.copy().and_then(|copy| {
            copy.lock()
                .ok()
                .map(|mut copy| copy.use_gadget(player, gadget, spare, std::time::Instant::now()))
        });
        match answer {
            Some(UseAnswer::Walking(frames)) => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: gadget {gadget} is out of reach; the player walks there and uses it on arrival."
                    ),
                );
                self.send(io, peer, crypt, &frames, "the walk to a gadget")
                    .await;
            }
            Some(UseAnswer::Used(frames)) if frames.is_empty() => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: gadget {gadget} answers nothing in its state to what the player holds."
                    ),
                );
            }
            Some(UseAnswer::Used(frames)) => {
                self.say(
                    LogLevel::Debug,
                    format!("Gameplay connection from {peer}: gadget {gadget} used."),
                );
                self.send(io, peer, crypt, &frames, "a gadget's use").await;
            }
            Some(UseAnswer::NotAGadget) | None => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: a use names agent {gadget}, which is no gadget this map's gadgets.json states; ignored."
                    ),
                );
            }
        }
    }

    /// `0x802E` (no fields): the player lets go of what it carries, which is put on the ground where it
    /// stands (seq 689-699). A player that carries nothing, or a bundle the map does not let it drop, is
    /// answered with nothing.
    pub(crate) async fn answer_drop_bundle(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
    ) {
        let player = state.player_id();
        let new_agent = self.world.allocate_player_id();
        let frames = state.copy().and_then(|copy| {
            copy.lock()
                .ok()
                .and_then(|mut copy| copy.drop_bundle(player, new_agent))
        });
        match frames {
            Some(frames) => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: the carried bundle is dropped as ground agent {new_agent}."
                    ),
                );
                self.send(io, peer, crypt, &frames, "a bundle's drop").await;
            }
            None => self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: a drop with no droppable bundle carried; nothing is sent."
                ),
            ),
        }
    }

    /// `GAME_CMSG_INTERACT_ITEM` (`0x803F`) for an agent that is a bundle on the copy's ground: the
    /// carry block (seq 137-149, 505-519), and the hold released by the copy's clock as a pickup's is
    /// (seq 152, 523: about a second on, `items.json`'s `pickup_hold_ms`). Answers whether the agent was
    /// a bundle; when it was not, the message is a pickup of an item (`answer_pick_up`).
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn answer_pick_up_bundle(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
        map: &crate::world::MapEntry,
    ) -> bool {
        let Some(ground_agent) = dword_at(message, 2) else {
            return false;
        };
        let is_bundle = state
            .copy()
            .and_then(|copy| copy.lock().ok().map(|copy| copy.is_bundle(ground_agent)))
            .unwrap_or(false);
        if !is_bundle {
            return false;
        }
        // The two hands, drawn again when the bundle is let go of (seq 206-207).
        let (inventory, _) = self.world.inventory(sheet);
        let (equipped, _) = self.world.drawn_wearing(sheet, &inventory, map);
        let player = state.player_id();
        let picked = state.copy().and_then(|copy| {
            copy.lock().ok().and_then(|mut copy| {
                copy.pick_up_bundle(player, ground_agent, (equipped[0], equipped[1]))
            })
        });
        let Some(frames) = picked else {
            return true;
        };
        if frames.is_empty() {
            self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: bundle {ground_agent} is not picked up: the player already carries one."
                ),
            );
            return true;
        }
        if let (Some(settings), Some(agent_id)) = (
            self.world.item_settings(),
            self.with_agent(state, |agent| agent.agent_id),
        ) && let Some(copy) = state.copy()
            && let Ok(mut copy) = copy.lock()
        {
            copy.owe(
                std::time::Instant::now()
                    + std::time::Duration::from_millis(u64::from(settings.pickup_hold_ms)),
                player,
                vec![agent_packets::agent_property_update_int(
                    item_packets::PICKUP_HOLD_PROPERTY,
                    agent_id,
                    0,
                )],
            );
        }
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: bundle {ground_agent} picked up and carried."
            ),
        );
        self.send(io, peer, crypt, &frames, "a bundle's pickup")
            .await;
        true
    }
}

/// A little-endian dword at `at`.
fn dword_at(message: &[u8], at: usize) -> Option<u32> {
    message
        .get(at..at + 4)
        .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}
