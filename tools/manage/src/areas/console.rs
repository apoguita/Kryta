//! Console: command lines run on the running world, through its own control endpoint.
//!
//! It is an adapter, never a dispatcher: the world runs the line through its command tree as its
//! console would (`worldserver/src/CommandLine/mod.rs`, AzerothCore's `CliHandler`) and answers what
//! the command printed. The list of commands is the world's answer to `commands`.

use serde_json::{Value, json};

use crate::api::{Call, Reply, Route, bad, fail, get, post};
use crate::state::Manage;

/// The console area's routes.
pub fn routes() -> Vec<Route<Manage>> {
    vec![
        get("/api/v1/console/commands", commands),
        get("/api/v1/console/status", status),
        post("/api/v1/console/run", run),
    ]
}

/// One line of the world's `commands` answer, as a row: AzerothCore's list entries, `|- name` for a
/// command and `|- name ...` for one with sub-commands (`LANG_SUBCMDS_LIST_ENTRY` and
/// `LANG_SUBCMDS_LIST_ENTRY_ELLIPSIS`). Any other line - the header - is not a row.
pub fn parse_command(line: &str) -> Option<Value> {
    let entry = line.trim().strip_prefix("|- ")?;
    let (name, sub_commands) = match entry.strip_suffix(" ...") {
        Some(name) => (name, true),
        None => (entry, false),
    };
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    Some(json!({ "name": name, "sub_commands": sub_commands }))
}

/// `GET /api/v1/console/commands`: the world's own list. A world that does not answer is a state
/// the page shows.
fn commands(manage: &Manage, _: &Call) -> Reply {
    Ok(match manage.world_command("commands") {
        Ok(answer) => json!({
            "available": true,
            "commands": answer.lines().filter_map(parse_command).collect::<Vec<Value>>(),
            "raw": answer,
        }),
        Err(error) => json!({ "available": false, "commands": [], "error": error }),
    })
}

/// `GET /api/v1/console/status`: the running world's answer to `server info`. Three states an
/// operator must tell apart: not configured, did not answer, answered.
fn status(manage: &Manage, _: &Call) -> Reply {
    let configured = manage.control_configured();
    Ok(match manage.world_command("server info") {
        Ok(answer) => json!({ "configured": configured, "available": true, "result": answer }),
        Err(error) => json!({ "configured": configured, "available": false, "error": error }),
    })
}

/// `POST /api/v1/console/run`: hand one command line to the world.
fn run(manage: &Manage, call: &Call) -> Reply {
    let command = call.text("command");
    let command = command.trim();
    if command.is_empty() {
        return Err(bad("A command line is required."));
    }
    manage.say(format!("console: {command}"));
    match manage.world_command(command) {
        Ok(result) => Ok(json!({ "command": command, "result": result })),
        // The command answered an error, or the world is not there: its own words are the answer.
        Err(error) => Err(fail(502, error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_entry_becomes_a_row_and_the_header_does_not() {
        assert_eq!(
            parse_command("|- maps"),
            Some(json!({"name": "maps", "sub_commands": false}))
        );
        assert_eq!(
            parse_command("|- server ..."),
            Some(json!({"name": "server", "sub_commands": true}))
        );
        assert_eq!(parse_command("Commands available to you:"), None);
        assert_eq!(parse_command("|- "), None);
    }
}
