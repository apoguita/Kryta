//! `cs_server`: the server's own commands.
//!
//! AzerothCore: `src/server/scripts/Commands/cs_server.cpp` at 30a36ec4d. Carried: `server info`,
//! `server exit` and `server restart`, all `Console::Yes`. The levels are AzerothCore's `command`
//! rows (`command.sql`: `server info` 0, `server exit` 4, `server restart` 3).
//!
//! **Ported thin, and said so.** AzerothCore's `server info` prints the version, the connections and
//! the uptime (`HandleServerInfoCommand`); this world prints its realm and maps until those numbers
//! are kept. Its `server restart` takes a delay and an exit code and counts down
//! (`HandleServerRestartCommand`, `ShutdownServ`); here it stops at once with the restart code. The
//! other server commands (`shutdown`, `idlerestart`, `idleshutdown`, `cancel`, `set`, `motd`,
//! `corpses`, `debug`) are not here.

use game::accounts::rbac;
use game::chat::chat_commands::{ChatCommandBuilder, ChatCommandTable, Console};
use game::chat::chat_handler::ChatHandler;
use game::scripting::{CommandScript, ScriptMgr, ScriptObject};

struct ServerCommandscript;

impl ScriptObject for ServerCommandscript {
    fn name(&self) -> &str {
        "server_commandscript"
    }
}

impl CommandScript for ServerCommandscript {
    fn get_commands(&self) -> ChatCommandTable {
        let server_command_table = vec![
            ChatCommandBuilder::command(
                "info",
                handle_server_info_command,
                rbac::RBAC_PERM_COMMAND_SERVER_INFO,
                Console::Yes,
            ),
            ChatCommandBuilder::command(
                "exit",
                handle_server_exit_command,
                rbac::RBAC_PERM_COMMAND_SERVER_EXIT,
                Console::Yes,
            ),
            ChatCommandBuilder::command(
                "restart",
                handle_server_restart_command,
                rbac::RBAC_PERM_COMMAND_SERVER_RESTART,
                Console::Yes,
            ),
        ];
        vec![ChatCommandBuilder::table("server", server_command_table)]
    }
}

/// `server info`: what this world is running.
fn handle_server_info_command(handler: &mut ChatHandler<'_>, (): ()) -> bool {
    let world = handler.world();
    handler.send_sys_message(&format!(
        "World {}: {} map(s) loaded.",
        world.realm(),
        world.maps().len()
    ));
    true
}

/// `server exit`: stop the world, exit code 0 (`HandleServerExitCommand`, `cs_server.cpp`;
/// `World::StopNow(SHUTDOWN_EXIT_CODE)`, `Main.cpp:434-439`).
fn handle_server_exit_command(handler: &mut ChatHandler<'_>, (): ()) -> bool {
    handler.world().request_stop(game::world::ExitCode::Normal);
    handler.send_sys_message("Stopping the world.");
    true
}

/// `server restart`: stop the world with exit code 2, which a supervisor reads as "start it again"
/// (`RESTART_EXIT_CODE`, `Main.cpp:434-439`).
fn handle_server_restart_command(handler: &mut ChatHandler<'_>, (): ()) -> bool {
    handler.world().request_stop(game::world::ExitCode::Restart);
    handler.send_sys_message("Restarting: this process stops and the supervisor starts it again.");
    true
}

/// `AddSC_server_commandscript`.
pub fn add_sc_server_commandscript(mgr: &mut ScriptMgr) -> Result<(), String> {
    mgr.add_command_script(Box::new(ServerCommandscript))
        .map(|_| ())
}
