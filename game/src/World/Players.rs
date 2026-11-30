//! What play does to a character, decided by the world.
//!
//! The owner's rule (2026-11-28): everything gameplay-related is the world's. The rules a connection
//! used to decide for its own player while it answered a packet are operations of the world, so
//! anything can ask for them: a connection's handler today, a script, a command or another body
//! later. A handler reads the message, asks, and writes the answer (`game/src/Handlers/`).
//!
//! Each operation lives with the noun it is about: `game/src/Characters/Rules.rs`,
//! `Creation/Rules.rs`, `Districts/Rules.rs`, `Items/Rules.rs`, `Maps/Rules.rs`. This file keeps what
//! is the world's own: the databases those operations reach.
//!
//! Reference: the reference keeps these on its `Player` (`src/server/game/Entities/Player/`) and its
//! `Map`, and a handler calls into them (`src/server/game/Handlers/`). The behaviours are ASURA's and
//! each cites its own source; nothing here changes what a client is sent.
//!
//! Every operation here still runs on the caller's thread and talks to the database as it goes.
//! Taking the database off a connection's task is `docs/port/25-world-simulation.md`'s subject.

use std::sync::{Arc, Mutex};

use common::logging::{Log, LogLevel};
use database::database::DatabaseWorkerPool;

use super::World;
use crate::characters::DatabaseCharacters;

/// A line an operation has to say, and how loudly: the caller adds who it was said about.
pub type Note = (LogLevel, String);

// The operations live with the noun each is about (`docs/port/26-simulation-contract.md`); their
// types are named here as well, where the callers first found them.
pub use crate::characters::rules::Arrived;
pub use crate::creation::rules::{Created, NewCharacter};
pub use crate::districts::rules::Admitted;
pub use crate::items::rules::{DisplayModeChanged, ItemsChanged};
pub use crate::maps::rules::{Crossing, NoTeleport, TravelStarted, Traveller};

impl World {
    /// Give the world its character database: what a character's rows are read from and written to.
    /// The first one given is the one kept.
    pub fn attach_characters(&self, pool: Arc<Mutex<DatabaseWorkerPool>>, log: Log) {
        let _ = self.log.set(log);
        let _ = self.character_pool.set(pool);
    }

    /// Give the world its login database: where a travel's hand-off is written and claimed.
    pub fn attach_login(&self, pool: Arc<Mutex<DatabaseWorkerPool>>, log: Log) {
        let _ = self.log.set(log);
        let _ = self.login_pool.set(pool);
    }

    pub(crate) fn store_log(&self) -> Log {
        self.log.get().cloned().unwrap_or_default()
    }

    /// The character database's pool, when the program opened one.
    pub fn character_pool(&self) -> Option<&Arc<Mutex<DatabaseWorkerPool>>> {
        self.character_pool.get()
    }

    /// The character database, when the program opened one.
    pub fn characters(&self) -> Option<DatabaseCharacters> {
        self.character_pool
            .get()
            .map(|pool| DatabaseCharacters::new(Arc::clone(pool), self.store_log()))
    }

    /// The travel table, when the program opened the login database.
    pub fn travels(&self) -> Option<crate::maps::DatabaseTravels> {
        self.login_pool
            .get()
            .map(|pool| crate::maps::DatabaseTravels::new(Arc::clone(pool), self.store_log()))
    }
}
