//! `cs_tele`: travel by name.
//!
//! AzerothCore's `src/server/scripts/Commands/cs_tele.cpp` is the subject - a named place, and a
//! command that takes a player there - and these are GWPS's commands for it
//! (`GmCommands.c`, `GameSrv_TryHandleGmCommand`, as `ASURA/crates/asura-world/src/chat.rs` ports it):
//! `tp <name>` and its other name `teleport`, and `maps`, the list of names. Level 0, as GWPS answers
//! them for every player; the flavor's command table may say otherwise.
//!
//! `tp` with no name is a failure with no message, so the tree answers its help
//! (`TryExecuteCommand`, `ChatCommand.cpp:338-342`). The transfer is the travel family's own machinery
//! (`answer_teleport_command`), with its refusals.
//!
//! `maps` has GWPS's two outputs: the chat half to the player and the table to the log. From the
//! console, which has no chat, the table is the answer.

use game::chat::chat_commands::{ChatCommandBuilder, ChatCommandTable, Console, Tail};
use game::chat::chat_handler::ChatHandler;
use game::scripting::{CommandScript, ScriptMgr, ScriptObject};

struct TeleCommandscript;

impl ScriptObject for TeleCommandscript {
    fn name(&self) -> &str {
        "tele_commandscript"
    }
}

impl CommandScript for TeleCommandscript {
    fn get_commands(&self) -> ChatCommandTable {
        vec![
            ChatCommandBuilder::command("tp", handle_tp_command, 0, Console::No),
            ChatCommandBuilder::command("teleport", handle_tp_command, 0, Console::No),
            ChatCommandBuilder::command("maps", handle_maps_command, 0, Console::Yes),
        ]
    }
}

/// `tp <name>`: a transfer to the map the name stands for.
fn handle_tp_command(handler: &mut ChatHandler<'_>, (destination,): (Tail,)) -> bool {
    let destination = destination.as_str().trim();
    if destination.is_empty() {
        return false;
    }
    let Some(session) = handler.session() else {
        return false;
    };
    session.teleport(destination);
    true
}

/// `maps`: the names `tp` takes.
fn handle_maps_command(handler: &mut ChatHandler<'_>, (): ()) -> bool {
    let answer = game::chat::maps_answer(handler.world().maps());
    if handler.is_console() {
        handler.send_sys_message(&answer.table.join("\n"));
        return true;
    }
    for line in &answer.chat {
        handler.send_sys_message(line);
    }
    if let Some(session) = handler.session() {
        for line in &answer.table {
            session.log(line);
        }
    }
    true
}

/// `AddSC_tele_commandscript`.
pub fn add_sc_tele_commandscript(mgr: &mut ScriptMgr) -> Result<(), String> {
    mgr.add_command_script(Box::new(TeleCommandscript))
        .map(|_| ())
}
