//! `scripts/Commands/` - AzerothCore's `src/server/scripts/Commands/`: one command script per
//! subject, and the loader that registers them (`cs_script_loader.cpp`, `AddCommandsScripts`).
//!
//! **Ported thin, and said so.** AzerothCore has 54 `cs_*.cpp` files. These are the ones this server
//! has commands for: `cs_misc` (`help`, `commands`, and GWPS's `stuck`), `cs_modify` (`modify health`,
//! `modify energy`, each with `max`), `cs_server` (`server info`, `server exit`, `server restart`) and `cs_tele` (GWPS's
//! `tp`, `teleport` and `maps`). Each file says which of its reference's commands it carries.

#[path = "cs_misc.rs"]
mod cs_misc;
#[path = "cs_modify.rs"]
mod cs_modify;
#[path = "cs_server.rs"]
mod cs_server;
#[path = "cs_tele.rs"]
mod cs_tele;

use game::scripting::ScriptMgr;

/// Register every command script (`AddCommandsScripts`, `cs_script_loader.cpp`).
pub fn add_commands_scripts(mgr: &mut ScriptMgr) -> Result<(), String> {
    cs_misc::add_sc_misc_commandscript(mgr)?;
    cs_modify::add_sc_modify_commandscript(mgr)?;
    cs_server::add_sc_server_commandscript(mgr)?;
    cs_tele::add_sc_tele_commandscript(mgr)?;
    Ok(())
}
