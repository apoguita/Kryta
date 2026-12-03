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
use shared::cryptography::AuthCrypt;
use shared::network::socket::SessionIo;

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
    pub(crate) async fn answer_chat_message(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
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
                // A Trade line outside an outpost is spoken and echoed as anywhere else: retail echoed
                // `$hello` in an explorable on channel 12 and added its notice
                // (`recordings/client/feature/chat/trade-explorable.jsonl` seq 46-50), which is why the
                // drop this tree carried for R109 is gone.
                let channel = match speaker {
                    '#' => chat_packets::CHANNEL_GROUP,
                    '$' => chat_packets::CHANNEL_TRADE,
                    _ => chat_packets::CHANNEL_ALL,
                };
                let Some(player) = self.player_tag(state, peer) else {
                    return;
                };
                // The throttle: past its count, retail refuses the line with an Advisory line about
                // the speaker - `#1902` and its key, then `0x005E [player, 13]` - and sends no echo
                // (`recordings/client/feature/chat/throttle.jsonl` seq 159-161, 195-197, 220-222,
                // 246-248). The count and the window are the pack's `chat.json`.
                if let Some(rules) = self.world.chat()
                    && !state
                        .speaker
                        .admit(&rules.throttle, channel, std::time::Instant::now())
                {
                    let frames =
                        chat_packets::advisory_frames(&chat_packets::THROTTLE_REFUSAL, player);
                    self.send(io, peer, crypt, &frames, "the throttle's refusal").await;
                    self.say(
                        LogLevel::Debug,
                        format!(
                            "Gameplay connection from {peer}: {} spoke faster than the throttle allows on channel {channel}; the line is refused and not echoed.",
                            sheet.name
                        ),
                    );
                    return;
                }
                let mut frames = chat_packets::all_chat_frames(&spoken);
                frames.push(chat_packets::chat_message_local(player, channel));
                // Everyone in the map and district, the speaker included: GWPS broadcasts the
                // body and the tag (`GmChat.c:176-177`, `GameSrv_BroadcastChatMessage*`), and the
                // speaker's own client shows nothing unless it is told.
                self.broadcast(state, &frames);
                // Then, to the speaker alone, the Advisory notice retail adds after a line in the
                // situations its recordings show it (`chat::rules::notice_after`): the echo pair
                // first, the notice pair after it (`throttle.jsonl` seq 39-42,
                // `trade-explorable.jsonl` seq 47-50, `channels-outpost.jsonl` seq 1137-1140).
                if let Some(notice) = crate::chat::rules::notice_after(
                    self.map(state).and_then(|map| map.kind),
                    channel,
                    self.alone_in_copy(state),
                ) {
                    frames.extend(chat_packets::advisory_frames(notice, player));
                }
                self.send(io, peer, crypt, &frames, "a spoken line").await;
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: {} spoke {spoken:?} on channel {channel}.",
                        sheet.name
                    ),
                );
            }
            '/' => {
                // The command surface is a file (`config/flavors/Vanilla/Server/commands.json`): the names, whether a name takes
                // an argument, and the operation it runs are data, and Rust keeps the operations
                // (`docs/decisions/0011-the-command-surface-is-content.md`). GWPS's two
                // dispatch points are that file's rows - `GmCommands.c` for `/tp`, `/teleport` and
                // `/maps`, `GmChat.c` for `/stuck` - and every one of them names a registration in the
                // world's own registry. There is no match on a command here.
                let spoken = spoken.trim();
                let Some((row, values)) = self.world.commands().resolve_chat(spoken) else {
                    // An emote the pack states (`chat.json`): its line and its animation.
                    if let Some(emote) = self
                        .world
                        .chat()
                        .and_then(|rules| rules.emote(spoken))
                        .cloned()
                    {
                        // The line's agent field: the target the emote is aimed at
                        // (`master-of-damage.jsonl` seq 338, `0x8064 [92, '/BOW']`).
                        let target = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
                        self.perform_emote(state, io, peer, crypt, &emote, target).await;
                        return;
                    }
                    // Anything else is answered as retail answers `/nonsense`: `0x0106 [4]` and no
                    // chat line (`recordings/client/feature/chat/commands-and-emote.jsonl` seq
                    // 326-327; R111's "no error line" holds). GWPS's "Unknown command" line
                    // (`GmChat.c:130-140`) is not sent. A command asked with the wrong shape resolves
                    // to nothing as well, and is answered the same way.
                    let answer =
                        chat_packets::unknown_command_answer(chat_packets::UNKNOWN_COMMAND_VALUE);
                    self.send(io, peer, crypt, &[answer], "the unknown-command answer")
                        .await;
                    self.say(
                        LogLevel::Debug,
                        format!(
                            "Gameplay connection from {peer}: {spoken:?} is not a command this world has; answered with 0x0106 [4]."
                        ),
                    );
                    return;
                };
                let Some(tag) = self.player_tag(state, peer) else {
                    return;
                };
                let registry = self.world.operations();
                let invocation = match registry.invocation(
                    &row.operation,
                    crate::chat::operations::Arguments::of(values),
                    crate::chat::operations::Caller::chat(tag),
                ) {
                    Ok(invocation) => invocation,
                    Err(refusal) => {
                        self.answer_line(state, io, peer, crypt, &refusal.message).await;
                        return;
                    }
                };
                // The agent this connection holds, taken through `with_agent` so the standing it
                // records stays recorded, and handed to the operation as the caller's own.
                let agent = self.with_agent(state, |agent| (*agent).clone());
                let outcome = match registry.invoke(&invocation, &self.world, agent.as_ref()) {
                    Ok(outcome) => outcome,
                    Err(refusal) => {
                        self.answer_line(state, io, peer, crypt, &refusal.message).await;
                        return;
                    }
                };
                match outcome {
                    // Text: the wire half is answered, the log half is logged - GWPS's two
                    // outputs for `/maps` (`chat.rs:288-324`).
                    crate::chat::operations::Outcome::Text { wire, log } => {
                        for line in &wire {
                            self.answer_line(state, io, peer, crypt, line).await;
                        }
                        for line in &log {
                            self.say(LogLevel::Debug, format!("Gameplay connection from {peer}: {line}"));
                        }
                    }
                    crate::chat::operations::Outcome::Frames(frames) => {
                        self.send(io, peer, crypt, &frames, "an operation's frames").await;
                    }
                    crate::chat::operations::Outcome::Transfer { argument } => {
                        self.answer_teleport_command(state, io, peer, crypt, sheet, &argument)
                            .await;
                    }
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
    pub(crate) async fn answer_line(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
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
        self.send(io, peer, crypt, &frames, "an answer").await;
        self.say(LogLevel::Debug, format!("Gameplay connection from {peer}: {text}"));
    }

    /// An emote: its chat line, then the animation and the hold on the player, to the emoting player.
    ///
    /// `recordings/client/feature/chat/commands-and-emote.jsonl`: `/dance` is answered by `0x005D`
    /// [`#1693`, `0x010D`, player] + `0x005E` [player, 6] (seq 804-805), `0x009F` [`0x1C`, agent, the
    /// animation] (seq 806) and `0x009F` [8, agent, 1] (seq 807); `/bow` the same with `#1687` and
    /// property `0x16` (seq 1482-1485). Retail sent the two `0x009F` 100-150 ms after the line (by the
    /// client's ticks); they are sent in the same batch here, in the recorded order. Who else is told an
    /// emote is not recorded, so nobody else is.
    async fn perform_emote(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
        emote: &crate::chat::rules::Emote,
        target: u32,
    ) {
        let Some(player) = self.player_tag(state, peer) else {
            return;
        };
        let Some(agent) = self.with_agent(state, |agent| agent.agent_id) else {
            self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: /{} asked with no body to play it; nothing is sent.",
                    emote.command
                ),
            );
            return;
        };
        let property = if emote.looped {
            chat_packets::PROPERTY_ANIMATION_LOOPED
        } else {
            chat_packets::PROPERTY_ANIMATION
        };
        let mut frames = chat_packets::emote_line_frames(emote.text_id, player);
        // An emote stops the player's attack, between its line and its animation
        // (`master-of-damage.jsonl` seq 339-340 the line, 341 `0x009F [8, 25, 0]`, 342-343).
        frames.extend(self.attack_stop_frames(state));
        frames.push(crate::server::packets::agent_packets::agent_property_update_int(
            property,
            agent,
            emote.animation,
        ));
        frames.push(crate::server::packets::agent_packets::agent_property_update_int(
            chat_packets::PROPERTY_FREEZE_PLAYER,
            agent,
            1,
        ));
        self.send(io, peer, crypt, &frames, "an emote").await;
        state.speaker.hold(crate::chat::rules::Holding {
            agent,
            ends_at: emote
                .ends_after
                .map(|after| std::time::Instant::now() + after),
        });
        self.say(
            LogLevel::Debug,
            format!("Gameplay connection from {peer}: /{} played on agent {agent}.", emote.command),
        );
        self.emote_at_judge(state, peer, target, &emote.command);
    }

    /// The player moved: an emote holding it ends with `0x009F` [8, agent, 0], before the move is
    /// answered (`commands-and-emote.jsonl` seq 1330 the client's `0x803D`, seq 1336 the release, seq
    /// 1338 the move's own answer). Nothing is sent when no emote holds the player. The recorded move
    /// is `0x803D`; a click to walk (`0x803E`) ends it the same way, which no recording shows yet
    /// (`docs/port/09-parity-audit.md`, row `0x009F`).
    pub(crate) async fn end_emote_on_move(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
    ) {
        if let Some(agent) = state.speaker.release() {
            self.send_emote_end(io, peer, crypt, agent).await;
        }
    }

    /// An emote whose own time is up ends with `0x009F` [8, agent, 0]: the `/bow` at
    /// `commands-and-emote.jsonl` seq 1545, 1000 ms by the client's ticks after its line (seq 1482),
    /// with no client message between. The time is the emote's row in `chat.json`.
    pub(crate) async fn end_emote_when_due(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
    ) {
        if let Some(agent) = state.speaker.release_due(std::time::Instant::now()) {
            self.send_emote_end(io, peer, crypt, agent).await;
        }
    }

    async fn send_emote_end(&self, io: &mut SessionIo, peer: &str, crypt: &mut AuthCrypt, agent: u32) {
        let frame = crate::server::packets::agent_packets::agent_property_update_int(
            chat_packets::PROPERTY_FREEZE_PLAYER,
            agent,
            0,
        );
        self.send(io, peer, crypt, &[frame], "an emote's end").await;
    }

    /// Whether no other player is in this connection's copy - the one fact the recordings tie the
    /// Advisory notice to (`chat::rules::notice_after`). A connection with no copy hears nobody.
    fn alone_in_copy(&self, state: &Connection) -> bool {
        let player_id = state.player_id();
        match state.copy().map(|copy| copy.lock()) {
            Some(Ok(copy)) => copy.others(player_id).is_empty(),
            _ => true,
        }
    }

    /// This connection's player id as the chat tag carries it: `0x0061` and `0x005E` hold a `u16`
    /// (`research/OpenTyria/code/OpenTyria/GameMsg.h:591-595`, `msgdefs.info` `GAME_SMSG_0097`), and the
    /// ids this world allocates start at one and climb per map (`World::allocate_player_id`), so the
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
