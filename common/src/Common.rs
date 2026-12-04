//! `Common.h`: the definitions the reference keeps at the top of `src/common/`.
//!
//! Ported so far: `AccountTypes` (`src/common/Common.h:55-62` at 30a36ec4d), the security level a
//! session holds and a command requires. The rest of the header (time constants, locales, the
//! account flags) arrives with the subjects that read it.

/// The security level an account holds and a command requires.
///
/// AzerothCore: `enum AccountTypes` (`Common.h:55-62`). The numbers are the reference's, because the
/// command table (`config/flavors/<flavor>/Server/commands.json`) states a command's level as a
/// number, as AzerothCore's `command.security` column does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u32)]
pub enum AccountTypes {
    /// `SEC_PLAYER`.
    Player = 0,
    /// `SEC_MODERATOR`.
    Moderator = 1,
    /// `SEC_GAMEMASTER`.
    GameMaster = 2,
    /// `SEC_ADMINISTRATOR`.
    Administrator = 3,
    /// `SEC_CONSOLE`: "must be always last in list, accounts must have less security level always also".
    Console = 4,
}

impl AccountTypes {
    /// The level as the number the reference stores.
    pub fn level(self) -> u32 {
        self as u32
    }
}
