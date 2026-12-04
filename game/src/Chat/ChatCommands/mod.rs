//! `game/Chat/ChatCommands/` - the reference's `src/server/game/Chat/ChatCommands/`: the command tree
//! and a command's typed arguments.
//!
//! `ChatCommand.{h,cpp}` is [`chat_command`]; `ChatCommandArgs.h`, `ChatCommandHelpers.h` and the `Tail`
//! tag of `ChatCommandTags.h` are [`chat_command_args`].

#[path = "ChatCommand.rs"]
pub mod chat_command;
#[path = "ChatCommandArgs.rs"]
pub mod chat_command_args;

pub use chat_command::{ChatCommandBuilder, ChatCommandTable, CommandMap, CommandRow, Console};
pub use chat_command_args::Tail;
