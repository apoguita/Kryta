//! The miscellaneous family: what the reference's `MiscHandler.cpp` answers. Here, so far, the
//! player's selection.
//!
//! Reference: `src/server/game/Handlers/MiscHandler.cpp:534-538`, `HandleSetSelectionOpcode`: the
//! selected guid is read and kept on the player (`SetSelection`), and nothing is sent back. Each
//! handler is an `impl WorldSession` method the session's dispatch calls by header.

use common::logging::LogLevel;

use crate::server::world_session::{Connection, WorldSession};

impl WorldSession {
    /// `GAME_CMSG_TARGET_SELECT` (`0x80C1`, ten bytes): `[effective selection, auto selection]`, two
    /// agent ids, 0 meaning none.
    ///
    /// Named and read from Rurik (`research/Rurik/toolkit/authsrv/authsrv.py:13638-13647`, the name;
    /// `:45660-45690`, the arm: both fields are stored and nothing is sent, "the client tells us the
    /// selection; it does not ask"). The retail recordings agree: the client sends `[agent, 0]` when the
    /// selection changes and `[0, 0]` when it clears, and the server answers nothing
    /// (`recordings/client/feature/movement/click-unwalkable.jsonl` seq 435;
    /// `recordings/client/feature/items/ground-explorable.jsonl` seq 65, 93, 1071, 1095;
    /// `docs/evidence/recordings-2026-12-02/isle-attacks-and-skill.md`, seq 124 and 314 of its
    /// recording: `[29, 0]` before an attack, `[0, 0]` when the target died).
    ///
    /// ASURA read the same message as a travel object's touch (`travel.rs:132-169`) and started nothing
    /// from it; a doorway is crossed from the player's own step (`cross_portal`), so no travel depended
    /// on it. The selection is kept on the connection for what will act on it.
    pub(crate) fn answer_target_select(&self, state: &mut Connection, peer: &str, message: &[u8]) {
        let body = &message[2..];
        if body.len() < 8 {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a selection is {} bytes and needs 10; it cannot be read.",
                    message.len()
                ),
            );
            return;
        }
        let selected = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
        let auto = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
        let before = std::mem::replace(&mut state.selection, (selected, auto));
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: the selection is agent {selected} (auto {auto}), was {} (auto {}); nothing is sent.",
                before.0, before.1
            ),
        );
    }
}
