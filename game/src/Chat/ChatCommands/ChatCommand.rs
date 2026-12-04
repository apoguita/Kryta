//! The command tree: AzerothCore's `ChatCommand.{h,cpp}` (`src/server/game/Chat/ChatCommands/` at
//! 30a36ec4d).
//!
//! A command script answers a table (`ChatCommandTable`, `ChatCommand.h:46`) of builders - a name with
//! a handler, the security level it needs and whether the console may run it, or a name with a
//! sub-table (`ChatCommandBuilder`, `ChatCommand.h:237-246`). At start-up every script's table is
//! loaded into one tree of nodes (`ChatCommandNode::LoadCommandMap`, `ChatCommand.cpp:82-138`), and the
//! command table file then gives each node its help text and, where it says something different, the
//! security level (AzerothCore's `command` table, `WORLD_SEL_COMMANDS`). Here that file is
//! `config/flavors/<flavor>/Server/commands.json`.
//!
//! A line is run by walking the tree a token at a time; a token may be any unique prefix of a name the
//! speaker can see, and an ambiguous one lists the candidates (`TryExecuteCommand`,
//! `ChatCommand.cpp:275-348`). A handler that fails without saying why is answered with its help.
//!
//! **Ported thin, and said so:** the two `AllCommandScript` hooks (`OnTryExecuteCommand`,
//! `OnBeforeIsInvokerVisible`) - the script manager has no command hooks yet; RBAC permission ids
//! (`>= 200`) - a node states a security level only; and the reload (`.reload command`), because this
//! tree reads its files once at start-up (AGENTS.md rule 7).

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::Arc;

use common::configuration::json::Document;
use common::logging::{Log, LogLevel};

use super::chat_command_args::{Arguments, COMMAND_DELIMITER, tokenize};
use crate::chat::chat_handler::ChatHandler;
use crate::chat::language;

/// Whether the console may run a command (`Acore::ChatCommands::Console`, `ChatCommand.h:39-43`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Console {
    /// Never from the console.
    No,
    /// From the console, whatever its level.
    Yes,
}

/// What a node needs before its handler may run (`CommandPermissions`, `ChatCommand.h:153-159`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandPermissions {
    /// The security level (`AccountTypes`) a session needs.
    pub required_level: u32,
    /// Whether the console may run it.
    pub allow_console: Console,
}

/// A handler behind its argument parsing (`CommandInvoker`, `ChatCommand.h:113-151`).
pub type CommandInvoker = Arc<dyn Fn(&mut ChatHandler<'_>, &str) -> bool + Send + Sync>;

/// One row of a command table (`ChatCommandBuilder`, `ChatCommand.h:209-247`).
pub struct ChatCommandBuilder {
    name: &'static str,
    data: BuilderData,
}

enum BuilderData {
    Invoker {
        invoker: CommandInvoker,
        permission: CommandPermissions,
    },
    SubCommands(ChatCommandTable),
}

/// A command script's table (`ChatCommandTable`).
pub type ChatCommandTable = Vec<ChatCommandBuilder>;

impl ChatCommandBuilder {
    /// A name with a typed handler, its security level and whether the console may run it
    /// (`ChatCommandBuilder(name, handler, securityLevel, allowConsole)`).
    ///
    /// The handler's arguments are filled from the line before it is called; a line that does not
    /// fit them answers the parser's error, or the command's help when there is none
    /// (`CommandInvoker`'s wrapper, `ChatCommand.h:118-133`).
    pub fn command<A: Arguments + 'static>(
        name: &'static str,
        handler: fn(&mut ChatHandler<'_>, A) -> bool,
        security_level: u32,
        allow_console: Console,
    ) -> Self {
        let invoker: CommandInvoker =
            Arc::new(
                move |chat: &mut ChatHandler<'_>, args: &str| match A::consume(args) {
                    Ok(arguments) => handler(chat, arguments),
                    Err(Some(message)) => {
                        chat.send_error_message(&message);
                        false
                    }
                    Err(None) => false,
                },
            );
        Self {
            name,
            data: BuilderData::Invoker {
                invoker,
                permission: CommandPermissions {
                    required_level: security_level,
                    allow_console,
                },
            },
        }
    }

    /// A name with a sub-table (`ChatCommandBuilder(name, subCommands)`).
    pub fn table(name: &'static str, sub_commands: ChatCommandTable) -> Self {
        Self {
            name,
            data: BuilderData::SubCommands(sub_commands),
        }
    }
}

/// A name in a sub-command map, compared without case (`StringCompareLessI_T`).
#[derive(Debug, Clone)]
struct Key(String);

impl Key {
    fn folded(&self) -> String {
        self.0.to_lowercase()
    }
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Key {}

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        self.folded().cmp(&other.folded())
    }
}

fn starts_with_i(text: &str, prefix: &str) -> bool {
    text.to_lowercase().starts_with(&prefix.to_lowercase())
}

fn equal_i(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

type SubCommandMap = BTreeMap<Key, ChatCommandNode>;

/// What a node says about itself when asked for help (`ChatCommandNode::_help`).
#[derive(Clone, Default)]
enum Help {
    #[default]
    None,
    Text(String),
}

/// One node of the tree (`ChatCommandNode`, `ChatCommand.h:161-207`).
#[derive(Clone, Default)]
pub struct ChatCommandNode {
    name: String,
    invoker: Option<CommandInvoker>,
    permission: Option<CommandPermissions>,
    help: Help,
    sub_commands: SubCommandMap,
}

/// One row of the command table file: a command's full name, its level and its help
/// (AzerothCore's `command` table: `name`, `security`, `help`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRow {
    /// The full name, words separated by a space.
    pub name: String,
    /// The security level it needs.
    pub security: u32,
    /// What `help` prints for it.
    pub help: String,
}

/// Read the command table file (`WORLD_SEL_COMMANDS`, `SELECT name, security, help FROM command`).
pub fn read_command_rows(path: &std::path::Path) -> Result<Vec<CommandRow>, String> {
    let document = Document::read(path).map_err(|error| error.to_string())?;
    let mut rows = Vec::new();
    for record in document.records("commands")? {
        let name = record.required("name")?;
        let security = record.required("security")?;
        let security = security.parse::<u32>().map_err(|_| {
            format!(
                "{}: command {name:?} has security {security:?}, which is not a level",
                path.display()
            )
        })?;
        let help = record.text("help")?.unwrap_or_default();
        rows.push(CommandRow {
            name,
            security,
            help,
        });
    }
    Ok(rows)
}

impl ChatCommandNode {
    /// `LoadFromBuilder` (`ChatCommand.cpp:33-45`).
    fn load_from_builder(&mut self, builder: &ChatCommandBuilder) -> Result<(), String> {
        match &builder.data {
            BuilderData::Invoker {
                invoker,
                permission,
            } => {
                if self.invoker.is_some() {
                    return Err(format!(
                        "Duplicate blank sub-command under '{}'.",
                        builder.name
                    ));
                }
                self.invoker = Some(Arc::clone(invoker));
                self.permission = Some(*permission);
                Ok(())
            }
            BuilderData::SubCommands(table) => {
                let mut sub_commands = std::mem::take(&mut self.sub_commands);
                let loaded = load_commands_into_map(Some(self), &mut sub_commands, table);
                self.sub_commands = sub_commands;
                loaded
            }
        }
    }

    /// `ResolveNames` (`ChatCommand.cpp:140-155`): give every node its full name, and say which
    /// command has no help.
    fn resolve_names(&mut self, name: String, log: &Log) {
        if self.invoker.is_some() && matches!(self.help, Help::None) {
            log.out(
                LogLevel::Warn,
                "sql.sql",
                format!("The command table is missing help text for command '{name}'."),
            );
        }
        for (token, command) in self.sub_commands.iter_mut() {
            command.resolve_names(format!("{name}{COMMAND_DELIMITER}{}", token.0), log);
        }
        self.name = name;
    }

    /// `IsVisible` (`ChatCommand.h:200`).
    fn is_visible(&self, who: &ChatHandler<'_>) -> bool {
        self.is_invoker_visible(who) || self.has_visible_sub_commands(who)
    }

    /// `IsInvokerVisible` (`ChatCommand.cpp:505-524`): the console sees `Console::Yes` and nothing
    /// else; a session sees what its level reaches.
    fn is_invoker_visible(&self, who: &ChatHandler<'_>) -> bool {
        if self.invoker.is_none() {
            return false;
        }
        let Some(permission) = self.permission else {
            return false;
        };
        if who.is_console() {
            return permission.allow_console == Console::Yes;
        }
        // "RBAC permissions start at 200, SEC_* levels are 0-4" (`ChatCommand.cpp:519-521`).
        if permission.required_level >= crate::accounts::rbac::RBAC_PERM_COMMAND_RBAC {
            return who.has_permission(permission.required_level);
        }
        who.is_available(permission.required_level)
    }

    /// `HasVisibleSubCommands` (`ChatCommand.cpp:526-533`).
    fn has_visible_sub_commands(&self, who: &ChatHandler<'_>) -> bool {
        self.sub_commands
            .values()
            .any(|command| command.is_visible(who))
    }

    fn list_entry(&self, who: &ChatHandler<'_>) -> &'static str {
        if self.has_visible_sub_commands(who) {
            language::LANG_SUBCMDS_LIST_ENTRY_ELLIPSIS
        } else {
            language::LANG_SUBCMDS_LIST_ENTRY
        }
    }

    /// `SendCommandHelp` (`ChatCommand.cpp:191-231`): the node's own help, then the sub-commands the
    /// speaker can see.
    fn send_command_help(&self, handler: &mut ChatHandler<'_>) {
        let has_invoker = self.is_invoker_visible(handler);
        if has_invoker {
            match &self.help {
                Help::Text(text) => handler.send_sys_message(text),
                Help::None => {
                    handler.psend_sys_message(language::LANG_CMD_HELP_GENERIC, &[&self.name]);
                    handler.psend_sys_message(language::LANG_CMD_NO_HELP_AVAILABLE, &[&self.name]);
                }
            }
        }
        let mut header = false;
        for command in self.sub_commands.values() {
            let sub_command_has_sub_command = command.has_visible_sub_commands(handler);
            if !sub_command_has_sub_command && !command.is_invoker_visible(handler) {
                continue;
            }
            if !header {
                if !has_invoker {
                    handler.psend_sys_message(language::LANG_CMD_HELP_GENERIC, &[&self.name]);
                }
                handler.send_sys_message(language::LANG_SUBCMDS_LIST);
                header = true;
            }
            let entry = if sub_command_has_sub_command {
                language::LANG_SUBCMDS_LIST_ENTRY_ELLIPSIS
            } else {
                language::LANG_SUBCMDS_LIST_ENTRY
            };
            handler.psend_sys_message(entry, &[&command.name]);
        }
    }
}

/// `LoadCommandsIntoMap` (`ChatCommand.cpp:47-67`). A name of several words is a path; a blank name
/// is the default of the table it is in, and is refused at the top.
fn load_commands_into_map(
    mut blank: Option<&mut ChatCommandNode>,
    map: &mut SubCommandMap,
    commands: &ChatCommandTable,
) -> Result<(), String> {
    for builder in commands {
        if builder.name.is_empty() {
            let Some(node) = blank.as_deref_mut() else {
                return Err("Empty name command at top level is not permitted.".into());
            };
            node.load_from_builder(builder)?;
            continue;
        }
        let tokens: Vec<&str> = builder
            .name
            .split(COMMAND_DELIMITER)
            .filter(|token| !token.is_empty())
            .collect();
        let Some((last, path)) = tokens.split_last() else {
            return Err(format!("Invalid command name '{}'.", builder.name));
        };
        let mut sub_map = &mut *map;
        for token in path {
            sub_map = &mut sub_map
                .entry(Key(token.to_string()))
                .or_default()
                .sub_commands;
        }
        sub_map
            .entry(Key(last.to_string()))
            .or_default()
            .load_from_builder(builder)?;
    }
    Ok(())
}

/// The node a full name walks to, one exact (case-blind) token at a time (`ChatCommand.cpp:96-113`).
fn find_mut<'m>(map: &'m mut SubCommandMap, tokens: &[&str]) -> Option<&'m mut ChatCommandNode> {
    let (first, rest) = tokens.split_first()?;
    let node = map.get_mut(&Key(first.to_string()))?;
    if rest.is_empty() {
        Some(node)
    } else {
        find_mut(&mut node.sub_commands, rest)
    }
}

/// The nodes of `map` whose name starts with `token` and that `handler` can see, in order
/// (`FilteredCommandListIterator`, `ChatCommand.cpp:233-273`).
fn filtered<'m>(
    map: &'m SubCommandMap,
    handler: &ChatHandler<'_>,
    token: &str,
) -> Vec<(&'m Key, &'m ChatCommandNode)> {
    map.range(Key(token.to_string())..)
        .take_while(|(key, _)| starts_with_i(&key.0, token))
        .filter(|(_, command)| command.is_visible(handler))
        .collect()
}

/// The whole tree (`COMMAND_MAP`, `ChatCommand.cpp:69`). The world holds one.
#[derive(Clone, Default)]
pub struct CommandMap {
    top: SubCommandMap,
}

impl CommandMap {
    /// An empty tree: no command answers.
    pub fn empty() -> Self {
        Self::default()
    }

    /// `LoadCommandMap` (`ChatCommand.cpp:82-138`): the scripts' tables, then the file's rows.
    ///
    /// A table the tree cannot hold - a blank name at the top, two handlers on one node - is an
    /// error, as the reference asserts on it. A row is logged and skipped when it names no command;
    /// a row whose level differs from the code's overrides it, with a warning; a second row for one
    /// command is logged.
    pub fn load(
        tables: &[ChatCommandTable],
        rows: &[CommandRow],
        log: &Log,
    ) -> Result<Self, String> {
        let mut top = SubCommandMap::new();
        for table in tables {
            load_commands_into_map(None, &mut top, table)?;
        }
        for row in rows {
            let tokens: Vec<&str> = row
                .name
                .split(COMMAND_DELIMITER)
                .filter(|token| !token.is_empty())
                .collect();
            let Some(command) = find_mut(&mut top, &tokens) else {
                log.out(
                    LogLevel::Error,
                    "sql.sql",
                    format!(
                        "The command table contains data for non-existant command '{}'. Skipped.",
                        row.name
                    ),
                );
                continue;
            };
            if command.invoker.is_some()
                && let Some(permission) = command.permission.as_mut()
                && permission.required_level != row.security
            {
                log.out(
                    LogLevel::Warn,
                    "sql.sql",
                    format!(
                        "The command table has permission {} for '{}' which does not match the core ({}). Overriding.",
                        row.security, row.name, permission.required_level
                    ),
                );
                permission.required_level = row.security;
            }
            if matches!(command.help, Help::Text(_)) {
                log.out(
                    LogLevel::Error,
                    "sql.sql",
                    format!(
                        "The command table contains duplicate data for command '{}'. Skipped.",
                        row.name
                    ),
                );
            } else {
                command.help = Help::Text(row.help.clone());
            }
        }
        for (name, command) in top.iter_mut() {
            command.resolve_names(name.0.clone(), log);
        }
        Ok(Self { top })
    }

    /// Every command with a handler, by full name, for the start-up log.
    pub fn names(&self) -> Vec<String> {
        fn walk(map: &SubCommandMap, out: &mut Vec<String>) {
            for command in map.values() {
                if command.invoker.is_some() {
                    out.push(command.name.clone());
                }
                walk(&command.sub_commands, out);
            }
        }
        let mut out = Vec::new();
        walk(&self.top, &mut out);
        out
    }

    fn print_ambiguous(
        handler: &mut ChatHandler<'_>,
        command: Option<&ChatCommandNode>,
        token: &str,
        matches: &[(&Key, &ChatCommandNode)],
    ) {
        match command {
            Some(command) => handler.psend_sys_message(
                language::LANG_SUBCMD_AMBIGUOUS,
                &[&command.name, &COMMAND_DELIMITER, &token],
            ),
            None => handler.psend_sys_message(language::LANG_CMD_AMBIGUOUS, &[&token]),
        }
        for (key, node) in matches {
            let entry = node.list_entry(handler);
            handler.psend_sys_message(entry, &[&key.0]);
        }
    }

    /// `TryExecuteCommand` (`ChatCommand.cpp:275-348`): answer whether the line named a command.
    pub fn try_execute_command(&self, handler: &mut ChatHandler<'_>, cmd_str: &str) -> bool {
        let cmd_str = cmd_str.trim_matches(COMMAND_DELIMITER);
        let mut command: Option<&ChatCommandNode> = None;
        let mut map = &self.top;
        let mut old_tail = cmd_str;
        while !old_tail.is_empty() {
            let (token, new_tail) = tokenize(old_tail);
            let matches = filtered(map, handler, token);
            let Some(&(first_key, first)) = matches.first() else {
                break;
            };
            if !equal_i(&first_key.0, token) && matches.len() > 1 {
                Self::print_ambiguous(handler, command, token, &matches);
                return true;
            }
            command = Some(first);
            map = &first.sub_commands;
            old_tail = new_tail;
        }

        let Some(command) = command else {
            return false;
        };
        handler.set_sent_error_message(false);
        let invoked = command.is_invoker_visible(handler)
            && command
                .invoker
                .as_ref()
                .is_some_and(|invoker| invoker(handler, old_tail));
        if invoked {
            if !handler.is_console() {
                log_command_usage(handler, cmd_str);
            }
        } else if !handler.has_sent_error_message() {
            command.send_command_help(handler);
            handler.set_sent_error_message(true);
        }
        true
    }

    /// `SendCommandHelpFor` (`ChatCommand.cpp:350-411`): the help of the command a line names, or
    /// every top-level command the speaker can see when it names none.
    pub fn send_command_help_for(&self, handler: &mut ChatHandler<'_>, cmd_str: &str) {
        let mut command: Option<&ChatCommandNode> = None;
        let mut map = &self.top;
        for token in cmd_str
            .split(COMMAND_DELIMITER)
            .filter(|token| !token.is_empty())
        {
            let matches = filtered(map, handler, token);
            let Some(&(first_key, first)) = matches.first() else {
                match command {
                    Some(command) => {
                        command.send_command_help(handler);
                        handler.psend_sys_message(
                            language::LANG_SUBCMD_INVALID,
                            &[&command.name, &COMMAND_DELIMITER, &token],
                        );
                    }
                    None => handler.psend_sys_message(language::LANG_CMD_INVALID, &[&token]),
                }
                return;
            };
            if !equal_i(&first_key.0, token) && matches.len() > 1 {
                Self::print_ambiguous(handler, command, token, &matches);
                return;
            }
            command = Some(first);
            map = &first.sub_commands;
        }
        if let Some(command) = command {
            command.send_command_help(handler);
        } else if cmd_str.is_empty() {
            let visible = filtered(map, handler, "");
            if visible.is_empty() {
                return;
            }
            handler.send_sys_message(language::LANG_AVAILABLE_CMDS);
            for (_, node) in visible {
                let entry = node.list_entry(handler);
                handler.psend_sys_message(entry, &[&node.name]);
            }
        } else {
            handler.psend_sys_message(language::LANG_CMD_INVALID, &[&cmd_str]);
        }
    }

    /// `GetAutoCompletionsFor` (`ChatCommand.cpp:413-503`): what a partly typed line could become.
    /// The console has no line editor to offer them yet; the tree answers them.
    pub fn auto_completions_for(&self, handler: &ChatHandler<'_>, cmd_str: &str) -> Vec<String> {
        let cmd_str = cmd_str.trim_matches(COMMAND_DELIMITER);
        let mut path = String::new();
        let mut command: Option<&ChatCommandNode> = None;
        let mut map = &self.top;
        let mut old_tail = cmd_str;
        while !old_tail.is_empty() {
            let (token, new_tail) = tokenize(old_tail);
            let matches = filtered(map, handler, token);
            let Some(&(first_key, first)) = matches.first() else {
                break;
            };
            if !equal_i(&first_key.0, token) && matches.len() > 1 {
                return matches
                    .iter()
                    .map(|(key, _)| {
                        if path.is_empty() {
                            format!("{}{COMMAND_DELIMITER}{new_tail}", key.0)
                        } else {
                            format!(
                                "{path}{COMMAND_DELIMITER}{}{COMMAND_DELIMITER}{new_tail}",
                                key.0
                            )
                        }
                    })
                    .collect();
            }
            if path.is_empty() {
                path = first_key.0.clone();
            } else {
                path = format!("{path}{COMMAND_DELIMITER}{}", first_key.0);
            }
            command = Some(first);
            map = &first.sub_commands;
            old_tail = new_tail;
        }
        if !old_tail.is_empty() {
            return if command.is_some() {
                vec![format!("{path}{COMMAND_DELIMITER}{old_tail}")]
            } else {
                Vec::new()
            };
        }
        filtered(map, handler, "")
            .iter()
            .map(|(key, _)| {
                if path.is_empty() {
                    key.0.clone()
                } else {
                    format!("{path}{COMMAND_DELIMITER}{}", key.0)
                }
            })
            .collect()
    }
}

/// `LogCommandUsage` (`ChatCommand.cpp:156-189`): a command a non-player account ran, written to the
/// GM log (`LOG_GM`, the `commands.gm` logger).
fn log_command_usage(handler: &mut ChatHandler<'_>, cmd_str: &str) {
    let Some(session) = handler.session() else {
        return;
    };
    if session.security() == common::common::AccountTypes::Player {
        return;
    }
    let context = session.usage_context();
    session.log(&format!("Command: {cmd_str} [{context}]"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat::chat_handler::tests::TestSession;
    use common::common::AccountTypes;

    fn set_hp(handler: &mut ChatHandler<'_>, (value,): (i32,)) -> bool {
        if value < 1 {
            handler.send_error_message(language::LANG_BAD_VALUE);
            return false;
        }
        handler.with_selected_player(&mut |agent| {
            agent.unit.set_max_health(value as u32);
            agent.unit.set_health(value as u32);
        })
    }

    fn ok(handler: &mut ChatHandler<'_>, (): ()) -> bool {
        handler.send_sys_message("ok");
        true
    }

    /// A tree shaped like the scripts': `modify hp` and `modify mana` at level 2, `modify energy` at
    /// its permission, `maps` and `mail` at 0, and `server info` for the console.
    fn tree(rows: &[CommandRow]) -> CommandMap {
        let tables = vec![
            vec![ChatCommandBuilder::table(
                "modify",
                vec![
                    ChatCommandBuilder::command("hp", set_hp, 2, Console::No),
                    ChatCommandBuilder::command("mana", ok, 2, Console::No),
                    ChatCommandBuilder::command(
                        "energy",
                        ok,
                        crate::accounts::rbac::RBAC_PERM_COMMAND_MODIFY_ENERGY,
                        Console::No,
                    ),
                ],
            )],
            vec![
                ChatCommandBuilder::command("maps", ok, 0, Console::Yes),
                ChatCommandBuilder::command("mail", ok, 0, Console::No),
                ChatCommandBuilder::command("server info", ok, 0, Console::Yes),
            ],
        ];
        CommandMap::load(&tables, rows, &Log::new()).unwrap()
    }

    fn world(rows: &[CommandRow]) -> crate::world::World {
        let mut world = crate::world::World::new(1);
        world.set_commands(tree(rows));
        world
    }

    fn row(name: &str, security: u32, help: &str) -> CommandRow {
        CommandRow {
            name: name.into(),
            security,
            help: help.into(),
        }
    }

    fn agent() -> crate::agents::Agent {
        crate::agents::Agent::new(1, (0.0, 0.0), 0, (1.0, 0.0), 288.0)
    }

    /// Run a player's line and answer what the player was sent.
    fn say(world: &crate::world::World, session: &mut TestSession, line: &str) -> Vec<String> {
        session.lines.clear();
        let mut handler = ChatHandler::new(world, session);
        handler.parse_commands(line);
        session.lines.clone()
    }

    #[test]
    fn a_game_master_changes_a_bodys_health() {
        let world = world(&[]);
        let mut session = TestSession::new(AccountTypes::GameMaster, Some(agent()));
        assert!(say(&world, &mut session, "modify hp 480").is_empty());
        let unit = &session.agent.as_ref().unwrap().unit;
        assert_eq!((unit.health(), unit.max_health()), (480, 480));
    }

    #[test]
    fn a_unique_prefix_is_the_command_and_an_ambiguous_one_lists_the_candidates() {
        let world = world(&[]);
        let mut session = TestSession::new(AccountTypes::GameMaster, Some(agent()));
        say(&world, &mut session, "mod h 300");
        assert_eq!(session.agent.as_ref().unwrap().unit.max_health(), 300);
        assert_eq!(
            say(&world, &mut session, "ma"),
            ["Command 'ma' is ambiguous:", "|- mail", "|- maps"]
        );
        // Under `modify`, `m` is `mana` alone.
        assert_eq!(say(&world, &mut session, "modify m"), ["ok"]);
    }

    #[test]
    fn a_player_does_not_see_a_command_above_its_level() {
        let world = world(&[]);
        let mut session = TestSession::new(AccountTypes::Player, Some(agent()));
        assert_eq!(
            say(&world, &mut session, "modify hp 480"),
            ["Command 'modify hp 480' does not exist"]
        );
        assert_eq!(session.agent.as_ref().unwrap().unit.max_health(), 1);
        assert_eq!(say(&world, &mut session, "maps"), ["ok"]);
    }

    #[test]
    fn the_flavors_row_overrides_the_level_and_gives_the_help() {
        let world = world(&[row("modify hp", 0, "Syntax: /modify hp #newhp")]);
        let mut session = TestSession::new(AccountTypes::Player, Some(agent()));
        say(&world, &mut session, "modify hp 200");
        assert_eq!(session.agent.as_ref().unwrap().unit.max_health(), 200);
        // A line that does not fit the handler answers the parser's error; with no value at all, the help.
        assert_eq!(
            say(&world, &mut session, "modify hp x"),
            ["Value 'x' is not valid for type int32."]
        );
        assert_eq!(
            say(&world, &mut session, "modify hp"),
            ["Syntax: /modify hp #newhp"]
        );
        // A handler that answers its own error is not followed by the help.
        assert_eq!(
            say(&world, &mut session, "modify hp 0"),
            ["Incorrect values."]
        );
    }

    #[test]
    fn a_command_at_a_permission_is_for_who_holds_it_until_a_row_gives_it_a_level() {
        use crate::accounts::rbac::RBAC_PERM_COMMAND_MODIFY_ENERGY;
        let world = world(&[]);
        // An administrator's level does not reach a permission: only holding it does.
        let mut session = TestSession::new(AccountTypes::Administrator, Some(agent()));
        assert_ne!(say(&world, &mut session, "modify energy"), ["ok"]);
        session.permissions.insert(RBAC_PERM_COMMAND_MODIFY_ENERGY);
        assert_eq!(say(&world, &mut session, "modify energy"), ["ok"]);
        // The command table's level replaces the permission, as AzerothCore's rows do.
        let world =
            super::tests::world(&[row("modify energy", 0, "Syntax: /modify energy #energy")]);
        let mut player = TestSession::new(AccountTypes::Player, Some(agent()));
        assert_eq!(say(&world, &mut player, "modify energy"), ["ok"]);
    }

    #[test]
    fn a_command_with_no_help_row_says_so() {
        let world = world(&[]);
        let mut session = TestSession::new(AccountTypes::GameMaster, Some(agent()));
        assert_eq!(
            say(&world, &mut session, "modify hp"),
            [
                "### USAGE: /modify hp ...",
                "There is no detailed usage information associated with 'modify hp'.",
                "This should never occur for stock Kryta commands - if it does, report this as a bug."
            ]
        );
    }

    #[test]
    fn help_lists_what_the_speaker_can_see() {
        let world = world(&[]);
        let mut session = TestSession::new(AccountTypes::Player, None);
        let mut handler = ChatHandler::new(&world, &mut session);
        world.commands().send_command_help_for(&mut handler, "");
        assert_eq!(
            session.lines,
            [
                "Commands available to you:",
                "|- mail",
                "|- maps",
                "|- server ..."
            ]
        );
    }

    #[test]
    fn the_reference_refuses_lines_that_are_not_commands() {
        let world = world(&[]);
        let mut session = TestSession::new(AccountTypes::GameMaster, None);
        let mut handler = ChatHandler::new(&world, &mut session);
        assert!(!handler.parse_commands(""));
        assert!(!handler.parse_commands("/maps"));
        assert!(!handler.parse_commands(" maps"));
        assert!(handler.parse_commands("maps"));
    }

    #[test]
    fn a_row_naming_no_command_is_skipped_and_a_blank_top_level_name_is_refused() {
        let map = tree(&[row("nothing here", 0, "x")]);
        assert_eq!(
            map.names(),
            [
                "mail",
                "maps",
                "modify energy",
                "modify hp",
                "modify mana",
                "server info"
            ]
        );
        let blank = vec![vec![ChatCommandBuilder::command("", ok, 0, Console::No)]];
        assert!(CommandMap::load(&blank, &[], &Log::new()).is_err());
        let twice = vec![vec![
            ChatCommandBuilder::table(
                "a",
                vec![ChatCommandBuilder::command("", ok, 0, Console::No)],
            ),
            ChatCommandBuilder::table(
                "a",
                vec![ChatCommandBuilder::command("", ok, 0, Console::No)],
            ),
        ]];
        assert!(CommandMap::load(&twice, &[], &Log::new()).is_err());
    }

    #[test]
    fn completions_follow_the_tree() {
        let world = world(&[]);
        let mut session = TestSession::new(AccountTypes::GameMaster, None);
        let handler = ChatHandler::new(&world, &mut session);
        assert_eq!(
            world.commands().auto_completions_for(&handler, "mo"),
            ["modify hp", "modify mana"]
        );
        assert_eq!(
            world.commands().auto_completions_for(&handler, "ma"),
            ["mail ", "maps "]
        );
        assert_eq!(
            world
                .commands()
                .auto_completions_for(&handler, "modify hp 5"),
            ["modify hp 5"]
        );
    }
}
