//! The texts the command system prints: AzerothCore's `acore_string` rows, by their ids.
//!
//! AzerothCore keeps the ids in `src/server/game/Miscellaneous/Language.h` and the texts in the
//! world database's `acore_string` table (`data/sql/base/db_world/acore_string.sql`), and formats
//! them with `{}` placeholders (`ChatHandler::PSendSysMessage`, `Acore::StringFormat`). The texts below
//! are that table's English column, row for row, with two Guild Wars changes, each named where it is:
//! a command is typed after `/` here, not `.`, because the Guild Wars client's command marker is `/`
//! (`Handlers/ChatHandler.rs`); and the product named in row 196 is this server.
//!
//! **Not yet where it belongs.** A text an operator could change is a JSON file's (AGENTS.md rule 7),
//! as AzerothCore keeps these in a table. Where a flavor's strings file goes is not decided
//! (`docs/port/20-open-issues.md`); until it is, the texts are here, each citing its row.

use std::fmt::Display;

/// `LANG_NO_HELP_CMD` (5).
pub const LANG_NO_HELP_CMD: &str = "There is no help for that command";
/// `LANG_CMD_INVALID` (6).
pub const LANG_CMD_INVALID: &str = "Command '{}' does not exist";
/// `LANG_SUBCMD_AMBIGUOUS` (7).
pub const LANG_SUBCMD_AMBIGUOUS: &str = "Subcommand '{}{}{}' is ambiguous:";
/// `LANG_SUBCMDS_LIST` (8).
pub const LANG_SUBCMDS_LIST: &str = "Possible subcommands:";
/// `LANG_AVAILABLE_CMDS` (9).
pub const LANG_AVAILABLE_CMDS: &str = "Commands available to you:";
/// `LANG_BAD_VALUE` (115).
pub const LANG_BAD_VALUE: &str = "Incorrect values.";
/// `LANG_NO_CHAR_SELECTED` (116).
pub const LANG_NO_CHAR_SELECTED: &str = "No character selected.";
/// `LANG_YOU_CHANGE_HP` (118).
pub const LANG_YOU_CHANGE_HP: &str = "You changed HP of {} to {}/{}.";
/// `LANG_YOURS_HP_CHANGED` (119).
pub const LANG_YOURS_HP_CHANGED: &str = "{} changed your HP to {}/{}.";
/// `LANG_YOU_CHANGE_ENERGY` (122).
pub const LANG_YOU_CHANGE_ENERGY: &str = "You changed ENERGY of {} to {}/{}.";
/// `LANG_YOURS_ENERGY_CHANGED` (123).
pub const LANG_YOURS_ENERGY_CHANGED: &str = "{} changed your ENERGY to {}/{}.";
/// `LANG_SUBCMDS_LIST_ENTRY` (191).
pub const LANG_SUBCMDS_LIST_ENTRY: &str = "|- {}";
/// `LANG_SUBCMDS_LIST_ENTRY_ELLIPSIS` (192).
pub const LANG_SUBCMDS_LIST_ENTRY_ELLIPSIS: &str = "|- {} ...";
/// `LANG_SUBCMD_INVALID` (193).
pub const LANG_SUBCMD_INVALID: &str = "Subcommand '{}{}{}' does not exist.";
/// `LANG_CMD_AMBIGUOUS` (194).
pub const LANG_CMD_AMBIGUOUS: &str = "Command '{}' is ambiguous:";
/// `LANG_CMD_HELP_GENERIC` (195): "### USAGE: .{} ...", with this client's `/`.
pub const LANG_CMD_HELP_GENERIC: &str = "### USAGE: /{} ...";
/// `LANG_CMD_NO_HELP_AVAILABLE` (196), naming this server where the row names AzerothCore.
pub const LANG_CMD_NO_HELP_AVAILABLE: &str = "There is no detailed usage information associated with '{}'.\nThis should never occur for stock Kryta commands - if it does, report this as a bug.";
/// `LANG_YOU_CHANGE_SECURITY` (401).
pub const LANG_YOU_CHANGE_SECURITY: &str = "You change security level of account {} to {}.";
/// `LANG_YOURS_SECURITY_CHANGED` (402).
pub const LANG_YOURS_SECURITY_CHANGED: &str = "{} changed your security level to {}.";
/// `LANG_YOURS_SECURITY_IS_LOW` (403).
pub const LANG_YOURS_SECURITY_IS_LOW: &str = "You have low security level for this.";
/// `LANG_CMDPARSER_EITHER` (1500).
pub const LANG_CMDPARSER_EITHER: &str = "Either:";
/// `LANG_CMDPARSER_OR` (1501).
pub const LANG_CMDPARSER_OR: &str = "Or:    ";
/// `LANG_CMDPARSER_STRING_VALUE_INVALID` (1502).
pub const LANG_CMDPARSER_STRING_VALUE_INVALID: &str = "Value '{}' is not valid for type {}.";

/// `LANG_INVALID_REALMID` (11001).
pub const LANG_INVALID_REALMID: &str = "You have not chosen -1 or the current realmID that you are on.";

/// Fill a text's `{}` placeholders in order, as `Acore::StringFormat` does for these rows.
///
/// A placeholder with no value left is kept as it is, and a value with no placeholder is dropped:
/// the rows above use only plain `{}`, so nothing else is read.
pub fn format(template: &str, values: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut values = values.iter();
    let mut rest = template;
    while let Some(at) = rest.find("{}") {
        out.push_str(&rest[..at]);
        match values.next() {
            Some(value) => out.push_str(&value.to_string()),
            None => out.push_str("{}"),
        }
        rest = &rest[at + 2..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_filled_in_order() {
        assert_eq!(
            format(LANG_YOU_CHANGE_HP, &[&"Mhenlo", &500, &500]),
            "You changed HP of Mhenlo to 500/500."
        );
        assert_eq!(
            format(LANG_SUBCMD_INVALID, &[&"modify", &' ', &"xp"]),
            "Subcommand 'modify xp' does not exist."
        );
    }
}
