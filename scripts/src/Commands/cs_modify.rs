//! `cs_modify`: change a player's numbers.
//!
//! AzerothCore: `src/server/scripts/Commands/cs_modify.cpp` at 30a36ec4d. Carried: `modify hp` as
//! `modify health` and `modify energy`, each at AzerothCore's own permission (`cs_modify.cpp:49`, `:53`:
//! `RBAC_PERM_COMMAND_MODIFY_HP`, `RBAC_PERM_COMMAND_MODIFY_ENERGY`), `Console::No`.
//!
//! **Both numbers are set the same way, the owner's.** AzerothCore's `modify hp #newhp` and
//! `modify energy #energy` each set maximum and current to one value. The owner (2026-12-03): "it should
//! be /modify health max 480 (sets max value) and /modify health 480 (sets actual hp to 480)"; and
//! (2026-12-04) the commands are one cohesive set - energy has the same two as health. So `modify health`
//! and `modify energy` are each a table whose blank entry sets the current value and whose `max` entry
//! sets the maximum - AzerothCore's way of a command that runs itself and has sub-commands
//! (`serverRestartCommandTable`'s `""`, `cs_server.cpp`). Both entries of a table carry the permission
//! AzerothCore gives the command it replaces. Each sets its number through the body's own functions
//! (`game/src/Agents/Unit.rs`): current never above maximum, and a new maximum moves current by the same
//! amount.
//!
//! Guild Wars has one power, energy, and it is a whole number of points: AzerothCore's
//! `HandleModifyEnergyCommand` multiplies by 10 because WoW stores rogue energy in tenths
//! (`cs_modify.cpp:178`); that scaling is WoW's and is not carried. Otherwise each handler is checked
//! and told as the reference's: the value is checked (`CheckModifyInt32`), then set, then the speaker
//! told the numbers the body holds afterwards.
//!
//! **Ported thin, and said so.** The other `modify` commands (`mana`, `rage`, `runicpower`, `money`,
//! `scale`, `bit`, `faction`, `spell`, `talentpoints`, `mount`, `honor`, `reputation`, `arenapoints`,
//! `drunk`, `standstate`, `phase`, `gender`, `speed ...`) and `morph ...` are not here. What a command
//! changes is told on the player's next tick (`Agent::take_vitals_update`).

use game::accounts::rbac;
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
            ChatCommandBuilder::table(
                "health",
                vec![
                    ChatCommandBuilder::command(
                        "max",
                        handle_modify_health_max_command,
                        rbac::RBAC_PERM_COMMAND_MODIFY_HP,
                        Console::No,
                    ),
                    ChatCommandBuilder::command(
                        "",
                        handle_modify_health_command,
                        rbac::RBAC_PERM_COMMAND_MODIFY_HP,
                        Console::No,
                    ),
                ],
            ),
            ChatCommandBuilder::table(
                "energy",
                vec![
                    ChatCommandBuilder::command(
                        "max",
                        handle_modify_energy_max_command,
                        rbac::RBAC_PERM_COMMAND_MODIFY_ENERGY,
                        Console::No,
                    ),
                    ChatCommandBuilder::command(
                        "",
                        handle_modify_energy_command,
                        rbac::RBAC_PERM_COMMAND_MODIFY_ENERGY,
                        Console::No,
                    ),
                ],
            ),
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

/// `modify health #health`: the body's current health, never above its maximum. Checked and told as
/// `HandleModifyHPCommand` is (`cs_modify.cpp:124-142`); the text gives the numbers the body holds
/// afterwards.
fn handle_modify_health_command(handler: &mut ChatHandler<'_>, (health,): (i32,)) -> bool {
    if !check_modify_int32(handler, health) {
        return false;
    }
    let mut after = (0, 0);
    handler.with_selected_player(&mut |player| {
        player.unit.set_health(health as u32);
        after = (player.unit.health(), player.unit.max_health());
    });
    let name = handler.name_link();
    handler.psend_sys_message(language::LANG_YOU_CHANGE_HP, &[&name, &after.0, &after.1]);
    // `needReportToTarget` then `LANG_YOURS_HP_CHANGED` to the target: the selection is the speaker
    // (`Chat/Chat.rs`), so `need_report_to_target` is false and no one else is told yet.
    true
}

/// `modify health max #health`: the body's maximum health; current moves with it.
fn handle_modify_health_max_command(handler: &mut ChatHandler<'_>, (health,): (i32,)) -> bool {
    if !check_modify_int32(handler, health) {
        return false;
    }
    let mut after = (0, 0);
    handler.with_selected_player(&mut |player| {
        player.unit.set_max_health(health as u32);
        after = (player.unit.health(), player.unit.max_health());
    });
    let name = handler.name_link();
    handler.psend_sys_message(language::LANG_YOU_CHANGE_HP, &[&name, &after.0, &after.1]);
    true
}

/// `modify energy #energy`: the body's current energy, never above its maximum. Checked and told as
/// `HandleModifyEnergyCommand` is (`cs_modify.cpp:170-195`, without WoW's tenths); the text gives the
/// numbers the body holds afterwards.
fn handle_modify_energy_command(handler: &mut ChatHandler<'_>, (energy,): (i32,)) -> bool {
    if !check_modify_int32(handler, energy) {
        return false;
    }
    let mut after = (0, 0);
    handler.with_selected_player(&mut |player| {
        player.unit.set_energy(energy);
        after = (player.unit.energy(), player.unit.max_energy());
    });
    let name = handler.name_link();
    handler.psend_sys_message(language::LANG_YOU_CHANGE_ENERGY, &[&name, &after.0, &after.1]);
    // `LANG_YOURS_ENERGY_CHANGED` to the target: as for `modify health`.
    true
}

/// `modify energy max #energy`: the body's maximum energy; current moves with it.
fn handle_modify_energy_max_command(handler: &mut ChatHandler<'_>, (energy,): (i32,)) -> bool {
    if !check_modify_int32(handler, energy) {
        return false;
    }
    let mut after = (0, 0);
    handler.with_selected_player(&mut |player| {
        player.unit.set_max_energy(energy);
        after = (player.unit.energy(), player.unit.max_energy());
    });
    let name = handler.name_link();
    handler.psend_sys_message(language::LANG_YOU_CHANGE_ENERGY, &[&name, &after.0, &after.1]);
    true
}

/// `AddSC_modify_commandscript`.
pub fn add_sc_modify_commandscript(mgr: &mut ScriptMgr) -> Result<(), String> {
    mgr.add_command_script(Box::new(ModifyCommandscript))
        .map(|_| ())
}
