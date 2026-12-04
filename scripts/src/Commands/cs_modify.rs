//! `cs_modify`: change a player's numbers.
//!
//! AzerothCore: `src/server/scripts/Commands/cs_modify.cpp` at 30a36ec4d. Carried: `modify hp` and
//! `modify energy`, both `Console::No`, at AzerothCore's level 2 (`command.sql`: `modify` 2,
//! `modify hp` 2, `modify energy` 2).
//!
//! Guild Wars has one power, energy, and it is a whole number of points: AzerothCore's
//! `HandleModifyEnergyCommand` multiplies by 10 because WoW stores rogue energy in tenths
//! (`cs_modify.cpp:178`); that scaling is WoW's and is not carried. Otherwise the handlers are the
//! reference's line for line: the value is checked (`CheckModifyInt32`), the speaker told, the target
//! told when it is someone else, then maximum and current set.
//!
//! **Ported thin, and said so.** The other `modify` commands (`mana`, `rage`, `runicpower`, `money`,
//! `scale`, `bit`, `faction`, `spell`, `talentpoints`, `mount`, `honor`, `reputation`, `arenapoints`,
//! `drunk`, `standstate`, `phase`, `gender`, `speed ...`) and `morph ...` are not here. The client is
//! not told the new numbers until the body's numbers are sent (`docs/port/34-world-simulation.md`,
//! step 5).

use game::chat::chat_commands::{ChatCommandBuilder, ChatCommandTable, Console};
use game::chat::chat_handler::ChatHandler;
use game::chat::language;
use game::scripting::{CommandScript, ScriptMgr, ScriptObject};

struct ModifyCommandscript;

impl ScriptObject for ModifyCommandscript {
    fn name(&self) -> &str {
        "modify_commandscript"
    }
}

impl CommandScript for ModifyCommandscript {
    fn get_commands(&self) -> ChatCommandTable {
        let modify_command_table = vec![
            ChatCommandBuilder::command("hp", handle_modify_hp_command, 2, Console::No),
            ChatCommandBuilder::command("energy", handle_modify_energy_command, 2, Console::No),
        ];
        vec![ChatCommandBuilder::table("modify", modify_command_table)]
    }
}

/// `CheckModifyInt32` (`cs_modify.cpp:100-120`): a value of at least 1, a selected player, and a
/// speaker whose level is not below the target's.
fn check_modify_int32(handler: &mut ChatHandler<'_>, value: i32) -> bool {
    if value < 1 {
        handler.send_error_message(language::LANG_BAD_VALUE);
        return false;
    }
    if !handler.has_selected_player() {
        handler.send_error_message(language::LANG_NO_CHAR_SELECTED);
        return false;
    }
    if let Some(target) = handler.selected_player_security()
        && handler.has_lower_security(target, false)
    {
        return false;
    }
    true
}

/// `modify hp #newhp` (`HandleModifyHPCommand`, `cs_modify.cpp:124-142`).
fn handle_modify_hp_command(handler: &mut ChatHandler<'_>, (health_points,): (i32,)) -> bool {
    if !check_modify_int32(handler, health_points) {
        return false;
    }
    let name = handler.name_link();
    handler.psend_sys_message(
        language::LANG_YOU_CHANGE_HP,
        &[&name, &health_points, &health_points],
    );
    // `needReportToTarget` then `LANG_YOURS_HP_CHANGED` to the target: the selection is the speaker
    // (`Chat/Chat.rs`), so `need_report_to_target` is false and no one else is told yet.
    let value = health_points as u32;
    handler.with_selected_player(&mut |player| {
        player.unit.set_max_health(value);
        player.unit.set_health(value);
    });
    true
}

/// `modify energy #energy` (`HandleModifyEnergyCommand`, `cs_modify.cpp:170-195`, without WoW's
/// tenths).
fn handle_modify_energy_command(handler: &mut ChatHandler<'_>, (energy_points,): (i32,)) -> bool {
    if !check_modify_int32(handler, energy_points) {
        return false;
    }
    let name = handler.name_link();
    handler.psend_sys_message(
        language::LANG_YOU_CHANGE_ENERGY,
        &[&name, &energy_points, &energy_points],
    );
    // `LANG_YOURS_ENERGY_CHANGED` to the target: as for `modify hp`.
    handler.with_selected_player(&mut |player| {
        player.unit.set_max_energy(energy_points);
        player.unit.set_energy(energy_points);
    });
    true
}

/// `AddSC_modify_commandscript`.
pub fn add_sc_modify_commandscript(mgr: &mut ScriptMgr) -> Result<(), String> {
    mgr.add_command_script(Box::new(ModifyCommandscript))
        .map(|_| ())
}
