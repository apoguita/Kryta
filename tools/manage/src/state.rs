//! The service's state: the repositories it reads through, the files it is told about, and its two
//! outbound clients.
//!
//! Every accessor answers a noun's own repository (`game::accounts`, `game::characters`,
//! `game::maps::pack`, ...), so an area never owns a second copy of the data and the panel writes no
//! SQL: what it changes is exactly what the server reads.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use common::configuration::{Config, Flavor, Policy};
use common::logging::{Log, LogLevel};
use database::database::DatabaseWorkerPool;

use crate::api::{Failure, Guard, unavailable};
use crate::clients::{Control, Supervisor};

/// One database the schema area reads: its label, the pool, and where its files live.
pub struct DatabaseSchema {
    /// What the page calls it.
    pub label: &'static str,
    /// The database itself.
    pub pool: Arc<Mutex<DatabaseWorkerPool>>,
    /// The directory its schema files live in.
    pub dir: &'static str,
}

/// What the service answers from.
pub struct Manage {
    /// The login database's account table.
    pub(crate) accounts: Arc<game::accounts::DatabaseAccounts>,
    /// The login database's security tables (`account_access`, `rbac_*`).
    pub(crate) security: Arc<game::accounts::account_mgr::LoginSecurity>,
    /// The character database, when the tool opened one.
    pub(crate) characters: Option<Arc<game::characters::DatabaseCharacters>>,
    /// The instance table, when the world database is open.
    pub(crate) instances: Option<Arc<game::districts::DatabaseInstances>>,
    /// The world list, read from `realmlist` and merged with `data/realms.json` at start-up.
    pub(crate) worlds: Arc<shared::worlds::WorldList>,
    /// The databases whose updater records the schema area shows.
    pub(crate) schemas: Vec<DatabaseSchema>,
    /// The configuration folder: where `flavor.json`, `machine.json` and `flavors/` are
    /// (`docs/decisions/0016-a-server-is-a-flavor.md`). The panel follows the flavor that
    /// `flavor.json` names, read at each request, so a flavor chosen here is what every page shows.
    pub(crate) config_folder: String,
    /// The portable graph cache the navigation area inspects and updates.
    pub(crate) path_graphs_file: String,
    /// An explicit client archive used only by the offline dump action.
    pub(crate) map_archive_file: String,
    /// The running world's local control endpoint, when `manage.json` names one.
    pub(crate) control: Option<Control>,
    /// The running stack's loopback channel, discovered from its `stack.json`.
    pub(crate) supervisor: Option<Supervisor>,
    /// Who may be answered.
    pub(crate) guard: Guard,
    /// The tool's log.
    pub(crate) log: Log,
}

impl Manage {
    /// The login database's account table.
    pub fn accounts(&self) -> &game::accounts::DatabaseAccounts {
        &self.accounts
    }

    /// The login database's security tables.
    pub fn security(&self) -> &game::accounts::account_mgr::LoginSecurity {
        &self.security
    }

    /// The character database, or the 503 that says none is configured.
    pub fn characters(&self) -> Result<&game::characters::DatabaseCharacters, Failure> {
        self.characters.as_deref().ok_or_else(|| {
            unavailable("No character database is configured in manage.json (CharacterDatabaseInfo).")
        })
    }

    /// Say one line, as every change this tool makes does.
    pub fn say(&self, text: impl Into<String>) {
        self.log.out(LogLevel::Info, "manage", text);
    }

    /// The flavor this machine runs, as `<ConfigFolder>/flavor.json` names it now.
    pub fn flavor(&self) -> Result<Flavor, String> {
        Flavor::active(std::path::Path::new(&self.config_folder))
    }

    /// The world program's settings, read from its file in the active flavor with the machine's
    /// values over them, as the program itself reads them.
    pub fn world_settings(&self) -> Result<Config, String> {
        let path = self.flavor()?.settings_file("worldserver");
        Config::load_json(path, false, Policy::default()).map_err(|error| error.to_string())
    }

    /// The folder of the world's pack (`docs/decisions/0014-the-world-content-is-a-pack.md`).
    pub fn world_pack_path(&self) -> Result<String, String> {
        let settings = self.world_settings()?;
        let (pack_path, _) = settings
            .value_string("WorldPack", "World")
            .map_err(|error| error.to_string())?;
        if pack_path.trim().is_empty() {
            return Err("the world program names no WorldPack".to_string());
        }
        // The pack is the flavor's own content: relative to the folder the settings are in
        // (`docs/decisions/0016-a-server-is-a-flavor.md`).
        Ok(settings.flavor_path(&pack_path))
    }

    /// The world's own map pack, read through the pack reader the world uses, so an area shows the
    /// maps, entry points and arrivals the world will serve.
    pub fn world_pack(&self) -> Result<game::maps::pack::Pack, String> {
        game::maps::pack::Pack::load(self.world_pack_path()?, &self.log)
    }

    /// Every map name the world's pack states, keyed by id: what the pages call an outpost.
    pub fn map_names(&self) -> HashMap<u32, String> {
        self.world_pack()
            .ok()
            .and_then(|pack| pack.load_maps().ok())
            .map(|(maps, _)| maps.into_iter().map(|map| (map.id, map.name)).collect())
            .unwrap_or_default()
    }

    /// The creation record lists the world runs from, read through the noun's own loader.
    pub fn creation_tables(&self) -> Result<game::creation::Tables, String> {
        let config = self.world_settings()?;
        let read = |key: &str, default: &str| {
            config
                .value_string(key, default)
                .map(|(value, _)| config.flavor_path(&value))
                .map_err(|error| error.to_string())
        };
        let inventory = read("InventoryFile", "World/creation/inventory.json")?;
        let equipment = read("EquipmentFile", "World/creation/equipment.json")?;
        let worn = read("EquippedSlotsFile", "World/creation/worn_slots.json")?;
        game::creation::Tables::load(
            &inventory,
            &equipment,
            Some(std::path::Path::new(&worn)),
            &self.log,
        )
    }
}
