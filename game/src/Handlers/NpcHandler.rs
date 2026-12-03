//! The NPC family: a talk to an NPC (`0x8039`) and a choice in its dialogue (`0x803B`).
//!
//! Reference: `src/server/game/Handlers/NPCHandler.cpp`, whose `HandleGossipHelloOpcode` and
//! `HandleGossipSelectOptionOpcode` read the message and hand the menu to the player's
//! `PlayerTalkClass`. Here the message's fields are read, the copy is asked where the NPC stands, and
//! the conversation is `game/src/Agents/GossipDef.rs`'s; what the NPC says is its map's
//! `dialogues.json`, read by the world. What each message is answered with is retail's
//! (`recordings/client/feature/isle/master-of-combat-dialogue.jsonl`,
//! `docs/evidence/recordings-2026-12-02/isle-arrival-dialogue-gadgets.md` B).
//!
//! A page's buttons and its closing property are owed to the connection by the copy's clock, one
//! `spacing_ms` apart (`RunningCopy::owe`), as retail sent them about 150 ms apart.

use common::logging::LogLevel;
use shared::cryptography::AuthCrypt;
use shared::network::socket::SessionIo;

use crate::agents::gossip_def::{self, Chosen, OpenDialogue, Paced};
use crate::maps::population::Kind;
use crate::server::world_session::{Connection, WorldSession};

/// A dword of a client message, at a byte offset.
fn dword_at(message: &[u8], at: usize) -> Option<u32> {
    message
        .get(at..at + 4)
        .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

impl WorldSession {
    /// `GAME_CMSG_INTERACT_LIVING` (`0x8039`): `{agent: AgentId, Byte}` - talk to a living agent
    /// (seq 31: `[28, 0]`).
    ///
    /// An agent of the map's population is walked to (`0x002B`, `0x002A`, seq 33-34), and everyone else
    /// in the copy is told the walk, as ASURA's walk to an agent tells them
    /// (`ASURA/crates/asura-world/src/instance.rs:885-961`, through aeratemark's
    /// `Handlers/NpcHandler.rs:205-262`). When its definition has a dialogue on this map, its first
    /// page follows (seq 37-43) and the dialogue is open. An agent that is not a living one of the
    /// population is not answered.
    pub(crate) async fn answer_interact_living(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
    ) {
        let Some(npc) = dword_at(message, 2) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: an interact of {} bytes cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        if let Some(frames) = self.talk(state, peer, npc) {
            self.send(io, peer, crypt, &frames, "the talk").await;
        }
    }

    /// The talk to `npc`: what is sent at once, `None` for nothing. The copy is held only here, so no
    /// lock lives across a write.
    fn talk(&self, state: &mut Connection, peer: &str, npc: u32) -> Option<Vec<Vec<u8>>> {
        let player_id = state.player_id();
        let now = std::time::Instant::now();
        let copy = state.copy().cloned()?;
        let mut copy = copy.lock().ok()?;
        let map_id = copy.map_id();
        let population = self.world.population(map_id);
        let definition = copy
            .spawned()
            .iter()
            .find(|spawned| spawned.agent_id == npc)
            .and_then(|spawned| population.as_ref()?.agents.get(spawned.entry))
            .and_then(|entry| match entry.kind {
                Kind::Living { definition, .. } => Some(definition),
                _ => None,
            });
        let standing = copy.with_unowned(npc, |agent| (agent.position, agent.plane));
        let (Some(definition), Some((at, plane))) = (definition, standing) else {
            drop(copy);
            self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: an interact names agent {npc}, which is no living agent of this map's population; nothing is sent."
                ),
            );
            return None;
        };
        let walk = copy.with_agent(player_id, |walker| {
            gossip_def::walk_frames(walker, npc, at, plane)
        })?;
        copy.broadcast(player_id, &walk);
        let dialogues = self.world.dialogues(map_id);
        let page = dialogues.as_ref().and_then(|dialogues| {
            let page = dialogues.of(definition)?.page(0)?;
            Some(gossip_def::page_frames(npc, page, dialogues.spacing_ms))
        });
        let mut frames = walk;
        let opened = page.is_some();
        if let Some(paced) = page {
            frames.extend(self.owe_page(&mut copy, player_id, now, paced));
        }
        drop(copy);
        state.dialogue = opened.then_some(OpenDialogue {
            map_id,
            npc,
            definition,
            page: 0,
        });
        self.say(
            LogLevel::Debug,
            if opened {
                format!(
                    "Gameplay connection from {peer}: walked to agent {npc} (definition {definition}) and opened its dialogue."
                )
            } else {
                format!(
                    "Gameplay connection from {peer}: walked to agent {npc} (definition {definition}), which has no dialogue on map {map_id}."
                )
            },
        );
        Some(frames)
    }

    /// `GAME_CMSG_SEND_DIALOG` (`0x803B`): `{Dword}` - a choice in the open dialogue (seq 50: `31`).
    ///
    /// The page the choice leads to (seq 51-53); a closing choice closes the dialogue and answers
    /// nothing; a choice the open page does not offer, or one with no dialogue open on this map with
    /// its NPC still in the copy, is refused and answers nothing.
    pub(crate) async fn answer_send_dialog(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
    ) {
        let Some(choice) = dword_at(message, 2) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a dialogue choice of {} bytes cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        if let Some(frames) = self.pick(state, peer, choice) {
            self.send(io, peer, crypt, &frames, "the dialogue page")
                .await;
        }
    }

    /// The choice `choice` in the open dialogue: the page sent at once, `None` for nothing.
    fn pick(&self, state: &mut Connection, peer: &str, choice: u32) -> Option<Vec<Vec<u8>>> {
        let player_id = state.player_id();
        let now = std::time::Instant::now();
        let Some(open) = state.dialogue else {
            self.say(
                LogLevel::Debug,
                format!("Gameplay connection from {peer}: choice {choice} with no dialogue open; refused."),
            );
            return None;
        };
        let copy = state.copy().cloned()?;
        let mut copy = copy.lock().ok()?;
        let here = copy.map_id() == open.map_id
            && copy
                .spawned()
                .iter()
                .any(|spawned| spawned.agent_id == open.npc);
        let dialogues = self.world.dialogues(open.map_id);
        let chosen = match (
            here,
            dialogues
                .as_ref()
                .and_then(|dialogues| dialogues.of(open.definition)),
        ) {
            (true, Some(dialogue)) => gossip_def::choose(
                dialogue,
                &open,
                choice,
                dialogues
                    .as_ref()
                    .map_or(0, |dialogues| dialogues.spacing_ms),
            ),
            _ => Chosen::Refused,
        };
        match chosen {
            Chosen::Page(page, paced) => {
                let frames = self.owe_page(&mut copy, player_id, now, paced);
                drop(copy);
                state.dialogue = Some(OpenDialogue { page, ..open });
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: choice {choice} in agent {}'s dialogue opens its page {page}.",
                        open.npc
                    ),
                );
                Some(frames)
            }
            Chosen::Closed => {
                drop(copy);
                state.dialogue = None;
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: choice {choice} closes agent {}'s dialogue; nothing is sent.",
                        open.npc
                    ),
                );
                None
            }
            Chosen::Refused => {
                drop(copy);
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: choice {choice} is not offered by page {} of agent {}'s dialogue; refused.",
                        open.page, open.npc
                    ),
                );
                None
            }
        }
    }

    /// Owe a page's later steps to this connection by the copy's clock, and answer the frames sent at
    /// once.
    fn owe_page(
        &self,
        copy: &mut crate::districts::RunningCopy,
        player_id: u32,
        now: std::time::Instant,
        paced: Paced,
    ) -> Vec<Vec<u8>> {
        for (after, frame) in paced.later {
            copy.owe(
                now + std::time::Duration::from_millis(u64::from(after)),
                player_id,
                vec![frame],
            );
        }
        paced.now
    }
}
