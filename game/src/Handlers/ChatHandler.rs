//! The chat family: `GAME_CMSG_SEND_CHAT_MESSAGE` (`0x8064`), a spoken line or one of GWPS's
//! own commands.
//!
//! Reference: `src/server/game/Handlers/ChatHandler.cpp`, which reads the message, applies the language
//! and command gates, and calls into the chat object. The behaviour is the GameServer's, ported whole:
//! `research/OpenTyria/code/OpenTyria/GmChat.c:183-210` (`GameSrv_HandleChatMessage`) for the channel
//! rule, `:163-181` (`GameSrv_HandleLocalMessage`) for a spoken line, `:145-161`
//! (`GameSrv_HandleChatCommand`) for a command and `:116-143` (`GameSrv_SendInvalidCommand`) for the
//! answer. The command table and the answers are `game/src/Chat/`; a command that teleports ends in
//! `answer_teleport_command`, which is the travel family's (`Handlers/TravelHandler.rs`).
//!
//! **A line is a pair and it is sent.** The text body (`0x005D`, fragmented at 121 units and wrapped as
//! the coded string the client parses) then exactly one commit tag: `0x0061` for a player's line,
//! `0x005E` for one the server composed. A lone body renders nothing, and the client renders no local
//! copy of a typed line either, so the echo is the only render path
//! (`research/Rurik/studies/chat/FINDINGS.md:263-268`). `docs/decisions/0012-chat-text-is-sent.md`
//! records why the guessed table this family carried before is wrong.

use common::logging::LogLevel;

use crate::server::packets::chat_packets;
use crate::server::world_session::{CharacterSheet, Connection, WorldSession};

impl WorldSession {
    /// `GAME_CMSG_SEND_CHAT_MESSAGE` (`0x8064`): the client speaks.
    ///
    /// The frame is `{agent u32, text String16}` - the table's own field list
    /// (`ASURA/docs/reference/client-protocol.md:920-926`), which is why the text's count sits four
    /// bytes in - and the **first unit of the text is the channel**: `!` all, `#` group, `$` trade,
    /// `/` a command, `@`/`%`/`"` dropped as GWPS drops them, and anything else refused
    /// (`GmChat.c:193-207`).
    pub(crate) fn answer_chat_message(
        &self,
        state: &mut Connection,
        peer: &str,
        message: &[u8],
        sheet: &CharacterSheet,
    ) {
        let body = &message[2..];
        if body.len() < 6 {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a chat line is {} bytes and carries no text; it cannot be read.",
                    message.len()
                ),
            );
            return;
        }
        let units = u16::from_le_bytes([body[4], body[5]]) as usize;
        let text: Vec<u16> = (0..units)
            .map(|index| {
                let at = 6 + index * 2;
                u16::from_le_bytes([
                    body.get(at).copied().unwrap_or(0),
                    body.get(at + 1).copied().unwrap_or(0),
                ])
            })
            .collect();
        let Some(channel) = text.first().copied() else {
            // An empty message, which GWPS drops.
            return;
        };
        let spoken: String = char::decode_utf16(text[1.min(text.len())..].iter().copied())
            .map(|unit| unit.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect();

        match u8::try_from(channel).unwrap_or(0) as char {
            // `Channel_All`, `Channel_Group`, `Channel_Trade`: the three channels GWPS speaks
            // on. The body is the coded string the client parses, so a line carrying a terminator or a
            // literal mark would end the run early and be read as a different message: GWPS
            // screens the user's text for exactly those (`GmText.c:32-41`, `GmText_ValidateUserMessage`).
            speaker @ ('!' | '#' | '$') => {
                if !chat_packets::valid_user_message(&text[1.min(text.len())..]) {
                    self.say(
                        LogLevel::Warn,
                        format!(
                            "Gameplay connection from {peer}: {} sent a chat line carrying a coded-string terminator; it is refused, as the reference refuses it.",
                            sheet.name
                        ),
                    );
                    return;
                }
                let channel = match speaker {
                    '#' => chat_packets::CHANNEL_GROUP,
                    '$' => chat_packets::CHANNEL_TRADE,
                    _ => chat_packets::CHANNEL_ALL,
                };
                let Some(player) = self.player_tag(state, peer) else {
                    return;
                };
                let mut frames = chat_packets::all_chat_frames(&spoken);
                frames.push(chat_packets::chat_message_local(player, channel));
                // Everyone in the map and district, the speaker included: GWPS broadcasts the
                // body and the tag (`GmChat.c:176-177`, `GameSrv_BroadcastChatMessage*`), and the
                // speaker's own client shows nothing unless it is told.
                if let Some(copy) = self.my_copy(state)
                    && let Ok(copy) = copy.lock()
                {
                    copy.broadcast(state.player_id(), &frames);
                }
                self.send(peer, &frames, "a spoken line");
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: {} spoke {spoken:?} on channel {channel}.",
                        sheet.name
                    ),
                );
            }
            '/' => {
                // A command: AzerothCore's `ChatHandler(session).ParseCommands(msg)`
                // (`Handlers/ChatHandler.cpp:302-308`), with `/` - this client's marker, read above as
                // the channel - in place of AzerothCore's `.` and `!`. The commands are the command
                // scripts' (`scripts/src/Commands/`), with the flavor's help and levels laid over them
                // (`docs/decisions/0011-the-command-surface-is-content.md`). There is no match on a
                // command here.
                let world = std::sync::Arc::clone(&self.world);
                let mut line = ChatLine { session: self, state, peer, sheet };
                let mut handler = crate::chat::chat_handler::ChatHandler::new(&world, &mut line);
                if !handler.parse_commands(&spoken) {
                    self.say(
                        LogLevel::Debug,
                        format!("Gameplay connection from {peer}: {spoken:?} is not a command line; nothing is answered."),
                    );
                }
            }
            other => {
                // `@`, `%` and `"` are ignored by GWPS; anything else it refuses
                // (`GmChat.c:195-206`).
                if matches!(other, '@' | '%' | '"') {
                    self.say(
                        LogLevel::Debug,
                        format!(
                            "Gameplay connection from {peer}: channel {other:?} ignored, as the reference ignores it."
                        ),
                    );
                } else {
                    self.say(
                        LogLevel::Debug,
                        format!(
                            "Gameplay connection from {peer}: chat on channel {other:?} refused, as the reference refuses it."
                        ),
                    );
                }
            }
        }
    }

    /// One line the server composed, on the wire and in the log.
    ///
    /// Reference: `GameSrv_SendInvalidCommand` (`GmChat.c:116-143`) - the body, then `0x005E` on
    /// `Channel_Global`. **One divergence, named:** GWPS broadcasts the body to every
    /// connection but sends the tag to the asker alone, which leaves an orphaned body in every other
    /// client's buffer; both frames go to the asker here, because an unanswered body is what the client
    /// silently holds (`Rurik/studies/chat/FINDINGS.md:49-50`).
    pub(crate) fn answer_line(
        &self,
        state: &mut Connection,
        peer: &str,
        text: &str,
    ) {
        let Some(player) = self.player_tag(state, peer) else {
            return;
        };
        let mut frames = chat_packets::all_chat_frames(text);
        frames.push(chat_packets::chat_message_server(
            player,
            chat_packets::CHANNEL_GLOBAL,
        ));
        self.send(peer, &frames, "an answer");
        self.say(LogLevel::Debug, format!("Gameplay connection from {peer}: {text}"));
    }

}

/// One command line's session: what AzerothCore's `ChatHandler` reaches through `m_session`, for the
/// connection the line arrived on.
struct ChatLine<'s> {
    session: &'s WorldSession,
    state: &'s mut Connection,
    peer: &'s str,
    sheet: &'s CharacterSheet,
}

impl crate::chat::chat_handler::ChatSession for ChatLine<'_> {
    /// The level the connection was made with (`WorldSession::GetSecurity`).
    fn security(&self) -> common::common::AccountTypes {
        self.state.security
    }

    /// `WorldSession::HasPermission` (`WorldSession.cpp:1693-1702`): the permissions are loaded on the
    /// first question and kept for the connection.
    fn has_permission(&self, permission_id: u32) -> bool {
        let rbac = self
            .state
            .rbac
            .get_or_init(|| self.session.load_permissions(self.state));
        let has_permission = rbac.has_permission(permission_id);
        self.session.say(
            LogLevel::Debug,
            format!(
                "WorldSession::HasPermission [AccountId: {}, Name: {}, realmId: {}]",
                rbac.id(),
                rbac.name(),
                rbac.realm_id()
            ),
        );
        has_permission
    }

    fn player_name(&self) -> String {
        self.sheet.name.clone()
    }

    /// One `CHAT_MSG_SYSTEM` line is this client's server-composed line (`answer_line`).
    fn send_sys_line(&mut self, line: &str) {
        self.session.answer_line(self.state, self.peer, line);
    }

    fn with_player(&mut self, work: &mut dyn FnMut(&mut crate::agents::Agent)) -> bool {
        self.session.with_agent(self.state, |agent| work(agent)).is_some()
    }

    fn send_frames(&mut self, frames: Vec<Vec<u8>>, what: &str) {
        self.session.send(self.peer, &frames, what);
    }

    fn teleport(&mut self, destination: &str) {
        self.session.answer_teleport_command(self.state, self.peer, self.sheet, destination);
    }

    fn log(&mut self, line: &str) {
        self.session.say(LogLevel::Debug, format!("Gameplay connection from {}: {line}", self.peer));
    }

    fn usage_context(&mut self) -> String {
        format!(
            "Player: {} (Connection: {}) Map: {} Player id: {}",
            self.sheet.name,
            self.peer,
            self.state.map_id(),
            self.state.player_id()
        )
    }
}

impl WorldSession {
    /// This connection's player id as the chat tag carries it: `0x0061` and `0x005E` hold a `u16`
    /// (`research/OpenTyria/code/OpenTyria/GameMsg.h:591-595`, `msgdefs.info` `GAME_SMSG_0097`), and the
    /// ids each copy allocates start at one (`Districts/Running.rs`, `allocate_player`), so the
    /// bound holds. A connection that ever outgrew it is refused rather than truncated.
    fn player_tag(&self, state: &Connection, peer: &str) -> Option<u16> {
        let id = state.player_id();
        match u16::try_from(id) {
            Ok(tag) => Some(tag),
            Err(_) => {
                self.say(
                    LogLevel::Warn,
                    format!(
                        "Gameplay connection from {peer}: player id {id} does not fit the chat tag's 16 bits; nothing is sent."
                    ),
                );
                None
            }
        }
    }
}
