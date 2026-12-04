//! Console input queues commands for the world update.
//!
//! Reference: `src/server/apps/worldserver/CommandLine/CliRunnable.cpp:110-231` (the thread reads a
//! line and queues it as a `CliCommandHolder`), `src/server/game/World/World.cpp:1721-1737`
//! (`World::ProcessCliCommands`: the world update runs each queued line with a `CliHandler` and calls
//! back with `!HasSentErrorMessage()`) at 30a36ec4d.
//!
//! **The console names no command.** A line is run through the world's command tree
//! (`game::chat::chat_commands`, the command scripts in `scripts/src/Commands/`) as AzerothCore's
//! console does; this module reads lines and prints answers. The control endpoint queues its lines on
//! the same queue, as AzerothCore's RA and SOAP queue theirs.
//!
//! **Ported thin, and said so:** AzerothCore offers tab completion with `readline` on non-Windows
//! systems (`CliRunnable.cpp:61-66, 204-211`); this console reads plain lines. The tree answers the
//! completions (`CommandMap::auto_completions_for`) for the day it has a line editor.

use std::io::{BufRead, IsTerminal, Write};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};

use game::chat::chat_handler::ChatHandler;

/// A line waiting for the world update, and where its answer goes (`CliCommandHolder`,
/// `IWorld.h:35-51`).
pub struct Request {
    /// The command line, as typed.
    pub line: String,
    /// What the command printed: `Ok` when it succeeded, `Err` when it answered an error
    /// (`CommandFinished(callbackArg, success)`).
    pub reply: Sender<Result<String, String>>,
}

/// Run pending lines from the world update thread (`World::ProcessCliCommands`).
pub fn process(receiver: &Receiver<Request>, world: &game::world::World) {
    while let Ok(request) = receiver.try_recv() {
        let (success, text) = execute(world, &request.line);
        let _ = request.reply.send(if success { Ok(text) } else { Err(text) });
    }
}

/// Run one line as the console, on the caller's thread, and answer whether it succeeded and what it
/// printed: `CliHandler(callbackArg, print).ParseCommands(command)` and `!HasSentErrorMessage()`.
pub fn execute(world: &game::world::World, line: &str) -> (bool, String) {
    let mut printed = String::new();
    let failed = {
        let mut print = |text: &str| printed.push_str(text);
        let mut handler = ChatHandler::console(world, &mut print);
        handler.parse_commands_cli(line.trim());
        handler.has_sent_error_message()
    };
    (!failed, printed.replace("\r\n", "\n").trim_end().to_string())
}

/// Start only for an interactive terminal, leaving supervised input to its owner (`CliThread`,
/// started when `Console.Enable` is set, `Main.cpp:401-408`).
pub fn start(sender: SyncSender<Request>) -> bool {
    if !std::io::stdin().is_terminal() {
        return false;
    }
    std::thread::Builder::new()
        .name("world-console".into())
        .spawn(move || {
            let stdin = std::io::stdin();
            let mut input = stdin.lock();
            loop {
                print!("Kryta> ");
                let _ = std::io::stdout().flush();
                let mut line = String::new();
                if !matches!(input.read_line(&mut line), Ok(n) if n > 0) {
                    break;
                }
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let (reply, answer) = mpsc::channel();
                if sender.send(Request { line: line.to_string(), reply }).is_err() {
                    break;
                }
                match answer.recv() {
                    Ok(Ok(text)) | Ok(Err(text)) => println!("{text}"),
                    Err(_) => break,
                }
            }
        })
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world with the command scripts loaded and Vanilla's command table laid over them, as the
    /// program builds it.
    fn world() -> game::world::World {
        let mut scripts = game::scripting::ScriptMgr::new();
        scripts.set_script_loader(scripts::add_scripts);
        scripts.initialize().unwrap();
        let mut world = game::world::World::new(7);
        world.set_scripts(scripts);
        world
            .load_commands("../config/flavors/Vanilla/Server/commands.json", &common::logging::Log::new())
            .unwrap();
        world
    }

    #[test]
    fn the_console_runs_a_line_through_the_tree() {
        let world = world();
        assert_eq!(execute(&world, "server info"), (true, "World 7: 0 map(s) loaded.".into()));
        // With or without AzerothCore's markers, and with this client's.
        assert_eq!(execute(&world, ".server info").1, "World 7: 0 map(s) loaded.");
        assert_eq!(execute(&world, "/server info").1, "World 7: 0 map(s) loaded.");
        // A unique prefix is the command (`TryExecuteCommand`).
        assert_eq!(execute(&world, "ser inf").1, "World 7: 0 map(s) loaded.");
    }

    #[test]
    fn a_name_the_tree_does_not_have_is_azerothcores_error() {
        let world = world();
        assert_eq!(execute(&world, "nope"), (false, "Command 'nope' does not exist".into()));
    }

    #[test]
    fn a_command_the_console_may_not_run_is_not_there() {
        let world = world();
        // `tp` and `modify health` are `Console::No`.
        assert_eq!(execute(&world, "tp ascalon"), (false, "Command 'tp ascalon' does not exist".into()));
        assert!(!execute(&world, "modify health 500").0);
    }

    #[test]
    fn a_line_that_does_not_fit_the_handler_answers_its_help() {
        let world = world();
        let (success, text) = execute(&world, "server info now");
        assert!(!success);
        assert!(text.starts_with("Syntax: /server info"), "{text}");
    }

    #[test]
    fn help_and_commands_list_what_the_console_can_run() {
        let world = world();
        let (success, text) = execute(&world, "commands");
        assert!(success);
        assert!(text.starts_with("Commands available to you:"), "{text}");
        assert!(text.contains("|- server ..."), "{text}");
        assert!(text.contains("|- maps"), "{text}");
        assert!(!text.contains("modify"), "a console cannot see modify: {text}");
        assert!(!text.contains("|- tp"), "{text}");
        let (_, text) = execute(&world, "help server");
        assert!(text.contains("Possible subcommands:"), "{text}");
        // A list entry is the full name (`SendCommandHelp` prints `_name`, `ChatCommand.cpp:226`).
        assert!(text.contains("|- server info"), "{text}");
    }

    #[test]
    fn a_queued_line_is_run_on_the_world_thread_and_answers_the_caller() {
        let world = world();
        let (sender, receiver) = mpsc::sync_channel(1);
        let (reply, answer) = mpsc::channel();
        sender.send(Request { line: "server info".into(), reply }).unwrap();
        assert!(answer.try_recv().is_err());
        process(&receiver, &world);
        assert_eq!(answer.recv().unwrap(), Ok("World 7: 0 map(s) loaded.".into()));
    }

    #[test]
    fn server_exit_asks_the_world_to_stop() {
        let world = world();
        assert!(execute(&world, "server exit").0);
        assert!(world.stop_requested());
    }
}
