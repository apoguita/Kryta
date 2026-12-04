//! `cs_misc`: the commands that belong to no other subject.
//!
//! AzerothCore: `src/server/scripts/Commands/cs_misc.cpp` at 30a36ec4d. Carried: `help` and
//! `commands` (both `Console::Yes`, level 0 in `command.sql`), and GWPS's `stuck`, which is
//! AzerothCore's `unstuck` subject but GWPS's behaviour (`GmChat.c`, as
//! `ASURA/crates/asura-world/src/chat.rs:260-287` ports it): it broadcasts where the agent stands,
//! **not** `AGENT_STOP_MOVING` - that is what `0x8028` answers.
//!
//! **Ported thin, and said so.** The rest of `cs_misc` (`die`, `revive`, `damage`, `kick`, `mute`,
//! `summon`, `appear`, `gps`, `save`, `combatstop` and the others) is not here; `die`, `revive` and
//! `damage` wait for death (`docs/port/34-world-simulation.md`).

use game::accounts::rbac;
use game::chat::chat_commands::{ChatCommandBuilder, ChatCommandTable, Console, Tail};
use game::chat::chat_handler::ChatHandler;
use game::scripting::{CommandScript, ScriptMgr, ScriptObject};

struct MiscCommandscript;

impl ScriptObject for MiscCommandscript {
    fn name(&self) -> &str {
        "misc_commandscript"
    }
}

impl CommandScript for MiscCommandscript {
    fn get_commands(&self) -> ChatCommandTable {
        vec![
            ChatCommandBuilder::command(
                "commands",
                handle_commands_command,
                rbac::RBAC_PERM_COMMAND_COMMANDS,
                Console::Yes,
            ),
            ChatCommandBuilder::command(
                "help",
                handle_help_command,
                rbac::RBAC_PERM_COMMAND_HELP,
                Console::Yes,
            ),
            ChatCommandBuilder::command("stuck", handle_stuck_command, 0, Console::No),
        ]
    }
}

/// `commands` (`HandleCommandsCommand`, `cs_misc.cpp:1158-1162`): every command the speaker can see.
fn handle_commands_command(handler: &mut ChatHandler<'_>, (): ()) -> bool {
    let world = handler.world();
    world.commands().send_command_help_for(handler, "");
    true
}

/// `help [$command]` (`HandleHelpCommand`, `cs_misc.cpp:1264-1274`): the command's help, and with no
/// command, the list and `help`'s own help.
fn handle_help_command(handler: &mut ChatHandler<'_>, (cmd,): (Tail,)) -> bool {
    let world = handler.world();
    world
        .commands()
        .send_command_help_for(handler, cmd.as_str());
    if cmd.as_str().is_empty() {
        world.commands().send_command_help_for(handler, "help");
    }
    true
}

/// `stuck`: the frame that says where the speaker's agent stands, sent to the speaker.
fn handle_stuck_command(handler: &mut ChatHandler<'_>, (): ()) -> bool {
    let mut frame = None;
    handler.with_selected_player(&mut |agent| {
        frame = Some(
            game::server::packets::agent_packets::agent_update_position(
                agent.agent_id,
                agent.position,
                agent.plane,
            )
            .1,
        );
    });
    let (Some(frame), Some(session)) = (frame, handler.session()) else {
        return false;
    };
    session.send_frames(vec![frame], "the stuck command's position");
    true
}

/// `AddSC_misc_commandscript`.
pub fn add_sc_misc_commandscript(mgr: &mut ScriptMgr) -> Result<(), String> {
    mgr.add_command_script(Box::new(MiscCommandscript))
        .map(|_| ())
}
