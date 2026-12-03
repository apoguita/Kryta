//! The skill family: a player using one of its own skills.
//!
//! Reference: `src/server/game/Handlers/SpellHandler.cpp`, `HandleCastSpellOpcode`: the message's
//! fields are read, the spell is prepared against the caster (`Spell::prepare`), and a failed check is
//! answered by the spell, not the handler. Here the check, the cast and its steps are the running
//! copy's (`RunningCopy::use_skill`, `game/src/Skills/Spell.rs`); this file reads the message, hands it
//! over, writes the order's frames and logs what was refused or left out.
//!
//! Each handler is an `impl WorldSession` method the session's dispatch calls by header.

use common::logging::LogLevel;
use shared::cryptography::AuthCrypt;
use shared::network::socket::SessionIo;

use crate::server::world_session::{Connection, WorldSession};
use crate::skills::spell::UseSkill;

impl WorldSession {
    /// `GAME_CMSG_USE_SKILL` (`0x8046`, 15 bytes): `[skill, copy, target, call]`
    /// (`recordings/client/feature/isle/own-skill.jsonl` seq 50: `[2058, 0, 29, 0]`;
    /// `practice-target.jsonl` seq 98: `[3426, 0, 0, 0]`). Answered with the order's frames
    /// (`own-skill.jsonl` seq 51-54); the later steps reach the client through the copy's clock. A
    /// refused use sends nothing and is logged (`game/src/Skills/Spell.rs`).
    pub(crate) async fn answer_use_skill(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
    ) {
        let Some(used) = UseSkill::read(&message[2.min(message.len())..]) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a skill use is {} bytes and needs 15; it cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        let Some(body) = self.world.body() else {
            self.say(
                LogLevel::Info,
                format!(
                    "Gameplay connection from {peer}: skill {} (copy {}, target {}) is not used: the world read no body numbers; nothing is sent.",
                    used.skill, used.copy, used.target
                ),
            );
            return;
        };
        let player_id = state.player_id();
        let rules = crate::agents::LifeRules {
            body,
            effects: self.world.effect_rules(),
            setup: None,
        };
        let outcome = match state.copy().map(|copy| copy.lock()) {
            Some(Ok(mut copy)) => copy.use_skill(player_id, used, self.world.skills(), rules),
            _ => Err(crate::skills::spell::Refusal::NoBody),
        };
        match outcome {
            Ok(done) => {
                for left in &done.left_out {
                    self.say(
                        LogLevel::Info,
                        format!(
                            "Gameplay connection from {peer}: skill {} is used; {left}.",
                            used.skill
                        ),
                    );
                }
                self.send(io, peer, crypt, &done.frames, "the skill's order").await;
            }
            Err(refusal) => self.say(
                LogLevel::Info,
                format!(
                    "Gameplay connection from {peer}: skill {} (copy {}, target {}) is refused: {refusal}; nothing is sent, as no recording on this build shows retail's answer to a refusal.",
                    used.skill, used.copy, used.target
                ),
            ),
        }
    }

    /// `0x8027`, an attack skill: `[skill, copy, target, call]`, the same four fields as `0x8046`
    /// (`recordings/client/feature/isle/master-of-damage.jsonl` seq 45, 85, 108: `[330, 0, 92, 0]`,
    /// `[2107, 0, 92, 0]`, `[336, 0, 92, 0]`; `docs/port/28-skill-system.md`, disagreement #7). Read and
    /// logged; not used: an attack skill lands with a weapon's hit and spends adrenaline, and this tree
    /// keeps neither an attack nor adrenaline.
    pub(crate) fn answer_use_attack_skill(&self, peer: &str, message: &[u8]) {
        match UseSkill::read(&message[2.min(message.len())..]) {
            Some(used) => self.say(
                LogLevel::Info,
                format!(
                    "Gameplay connection from {peer}: attack skill {} (copy {}, target {}) is not used: this tree keeps no attack and no adrenaline; nothing is sent.",
                    used.skill, used.copy, used.target
                ),
            ),
            None => self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: an attack skill use is {} bytes and needs 15; it cannot be read.",
                    message.len()
                ),
            ),
        }
    }
}
