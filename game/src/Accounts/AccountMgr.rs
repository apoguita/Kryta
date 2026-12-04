//! An account's security: AzerothCore's `src/server/game/Accounts/AccountMgr.h` and `AccountMgr.cpp` at
//! 30a36ec4d, the half that is security - the level an account holds (`account_access`) and the
//! permission list every account's permissions are calculated from (`rbac_*`).
//!
//! AzerothCore's `sAccountMgr` is a singleton that holds the permission list; here the world holds one
//! [`AccountMgr`], loaded at start-up (`World::SetInitialWorldSettings` calls `LoadRBAC`,
//! `World.cpp:479`). The statements are `LoginDatabase.cpp`'s, rewritten for this database; a number
//! travels as text and is cast in the statement, as every login statement here does
//! (`game/src/Accounts/mod.rs`). The account half of `AccountMgr` - create, delete, rename, password -
//! is `DatabaseAccounts` in `mod.rs`.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use common::common::AccountTypes;
use common::logging::{Log, LogLevel};
use database::database::{DatabaseWorkerPool, Param};

use super::rbac::{
    AccountPermissionStore, PermissionSource, RBACData, RBACPermission, RBACPermissionContainer,
};

/// `LOGIN_GET_ACCOUNT_ACCESS_GMLEVEL` (`LoginDatabase.cpp:100`).
const GET_ACCOUNT_ACCESS_GMLEVEL: &str =
    "SELECT \"gmlevel\"::bigint FROM \"account_access\" WHERE \"id\" = $1::text::int";

/// `LOGIN_GET_GMLEVEL_BY_REALMID` (`LoginDatabase.cpp:101`).
const GET_GMLEVEL_BY_REALMID: &str = "SELECT \"gmlevel\"::bigint FROM \"account_access\" WHERE \"id\" = $1::text::int AND (\"RealmID\" = $2::text::int OR \"RealmID\" = -1)";

/// The account and level a world connection is made with: `LOGIN_SEL_ACCOUNT_INFO_BY_NAME`'s
/// `aa.gmlevel` (`LoginDatabase.cpp:46-49`), with the realm's row before the every-realm row. The client
/// names its account by the portal identifier, not by its name. MySQL sorts a missing level last in a
/// descending order and this database first, so the order says so.
const SEL_ACCOUNT_SECURITY_BY_USER: &str = "SELECT a.\"id\"::bigint AS \"id\", a.\"username\", aa.\"gmlevel\"::bigint AS \"gmlevel\" FROM \"account\" a LEFT JOIN \"account_access\" aa ON a.\"id\" = aa.\"id\" AND aa.\"RealmID\" IN (-1, $2::text::int) WHERE a.\"user_id\" = $1 ORDER BY aa.\"RealmID\" DESC NULLS LAST LIMIT 1";

/// `LOGIN_SEL_ACCOUNT_ACCESS` (`LoginDatabase.cpp:113`), by the account's id rather than its name:
/// every level row the account has.
const SEL_ACCOUNT_ACCESS: &str = "SELECT aa.\"gmlevel\"::bigint, aa.\"RealmID\"::bigint FROM \"account_access\" aa WHERE aa.\"id\" = $1::text::int ORDER BY aa.\"RealmID\"";

/// `UpdateAccountAccess` for every realm (`AccountMgr.cpp:362-395`): `LOGIN_DEL_ACCOUNT_ACCESS` then
/// `LOGIN_INS_ACCOUNT_ACCESS`, in one transaction there. One statement here: this database refuses a
/// statement that deletes and inserts the same key, so the other rows are deleted and the one row is
/// written, which leaves what AzerothCore's two statements leave - one row, its comment empty.
const SET_ACCOUNT_ACCESS_ALL_REALMS: &str = "WITH \"gone\" AS (DELETE FROM \"account_access\" WHERE \"id\" = $1::text::int AND \"RealmID\" <> -1) INSERT INTO \"account_access\" (\"id\", \"gmlevel\", \"RealmID\") VALUES ($1::text::int, $2::text::smallint, -1) ON CONFLICT (\"id\", \"RealmID\") DO UPDATE SET \"gmlevel\" = EXCLUDED.\"gmlevel\", \"comment\" = DEFAULT RETURNING \"id\"::bigint";

/// `UpdateAccountAccess` for one realm: `LOGIN_DEL_ACCOUNT_ACCESS_BY_REALM` (that realm or every realm)
/// then `LOGIN_INS_ACCOUNT_ACCESS`, as one statement for the reason above.
const SET_ACCOUNT_ACCESS_ONE_REALM: &str = "WITH \"gone\" AS (DELETE FROM \"account_access\" WHERE \"id\" = $1::text::int AND \"RealmID\" = -1) INSERT INTO \"account_access\" (\"id\", \"gmlevel\", \"RealmID\") VALUES ($1::text::int, $2::text::smallint, $3::text::int) ON CONFLICT (\"id\", \"RealmID\") DO UPDATE SET \"gmlevel\" = EXCLUDED.\"gmlevel\", \"comment\" = DEFAULT RETURNING \"id\"::bigint";

/// `LOGIN_DEL_ACCOUNT_ACCESS`: level 0 is no row.
const DEL_ACCOUNT_ACCESS: &str =
    "DELETE FROM \"account_access\" WHERE \"id\" = $1::text::int RETURNING \"id\"::bigint";

/// `LOGIN_DEL_ACCOUNT_ACCESS_BY_REALM`.
const DEL_ACCOUNT_ACCESS_BY_REALM: &str = "DELETE FROM \"account_access\" WHERE \"id\" = $1::text::int AND (\"RealmID\" = $2::text::int OR \"RealmID\" = -1) RETURNING \"id\"::bigint";

/// `LOGIN_SEL_RBAC_ACCOUNT_PERMISSIONS` (`LoginDatabase.cpp:166`).
const SEL_RBAC_ACCOUNT_PERMISSIONS: &str = "SELECT \"permissionId\"::bigint, \"granted\"::bigint FROM \"rbac_account_permissions\" WHERE \"accountId\" = $1::text::int AND (\"realmId\" = $2::text::int OR \"realmId\" = -1) ORDER BY \"permissionId\", \"realmId\"";

/// `LOGIN_INS_RBAC_ACCOUNT_PERMISSION` (`LoginDatabase.cpp:167`): MySQL's `ON DUPLICATE KEY UPDATE`.
const INS_RBAC_ACCOUNT_PERMISSION: &str = "INSERT INTO \"rbac_account_permissions\" (\"accountId\", \"permissionId\", \"granted\", \"realmId\") VALUES ($1::text::int, $2::text::int, $3::text::smallint, $4::text::int) ON CONFLICT (\"accountId\", \"permissionId\", \"realmId\") DO UPDATE SET \"granted\" = EXCLUDED.\"granted\" RETURNING \"accountId\"::bigint";

/// `LOGIN_DEL_RBAC_ACCOUNT_PERMISSION` (`LoginDatabase.cpp:168`).
const DEL_RBAC_ACCOUNT_PERMISSION: &str = "DELETE FROM \"rbac_account_permissions\" WHERE \"accountId\" = $1::text::int AND \"permissionId\" = $2::text::int AND (\"realmId\" = $3::text::int OR \"realmId\" = -1) RETURNING \"accountId\"::bigint";

/// `LoadRBAC`'s first query (`AccountMgr.cpp:408`).
const SEL_RBAC_PERMISSIONS: &str = "SELECT \"id\"::bigint, \"name\" FROM \"rbac_permissions\"";

/// `LoadRBAC`'s second query (`AccountMgr.cpp:425`).
const SEL_RBAC_LINKED_PERMISSIONS: &str = "SELECT \"id\"::bigint, \"linkedId\"::bigint FROM \"rbac_linked_permissions\" ORDER BY \"id\" ASC";

/// `LOGIN_SEL_RBAC_DEFAULT_PERMISSIONS` (`LoginDatabase.cpp:169`).
const SEL_RBAC_DEFAULT_PERMISSIONS: &str = "SELECT \"secId\"::bigint, \"permissionId\"::bigint FROM \"rbac_default_permissions\" WHERE (\"realmId\" = $1::text::int OR \"realmId\" = -1) ORDER BY \"secId\" ASC";

/// `IsPlayerAccount`.
pub fn is_player_account(gmlevel: u32) -> bool {
    gmlevel == AccountTypes::Player.level()
}

/// `IsGMAccount`.
pub fn is_gm_account(gmlevel: u32) -> bool {
    gmlevel >= AccountTypes::GameMaster.level()
}

/// `IsAdminAccount`.
pub fn is_admin_account(gmlevel: u32) -> bool {
    gmlevel >= AccountTypes::Administrator.level() && gmlevel <= AccountTypes::Console.level()
}

/// `IsConsoleAccount`.
pub fn is_console_account(gmlevel: u32) -> bool {
    gmlevel == AccountTypes::Console.level()
}

/// The permission list and each level's default permissions (`AccountMgr`'s `_permissions` and
/// `_defaultPermissions`).
#[derive(Debug, Clone, Default)]
pub struct AccountMgr {
    permissions: BTreeMap<u32, RBACPermission>,
    default_permissions: BTreeMap<u8, RBACPermissionContainer>,
}

impl PermissionSource for AccountMgr {
    fn rbac_permission(&self, permission_id: u32) -> Option<&RBACPermission> {
        self.get_rbac_permission(permission_id)
    }

    fn rbac_default_permissions(&self, sec_level: u8) -> RBACPermissionContainer {
        self.get_rbac_default_permissions(sec_level)
    }
}

impl AccountMgr {
    /// An empty list: nothing loaded, so no permission exists.
    pub fn new() -> Self {
        Self::default()
    }

    /// `LoadRBAC` (`AccountMgr.cpp:397-492`): the permissions, their links, and the defaults of this
    /// realm, each logged as AzerothCore logs it. An empty permission table stops the loading there.
    pub fn load_rbac(&mut self, login: &LoginSecurity, realm_id: i32) -> Result<(), String> {
        self.clear_rbac();
        let log = &login.log;
        let started = Instant::now();
        let mut count1 = 0u32;
        let mut count2 = 0u32;
        let mut count3 = 0u32;

        log.out(
            LogLevel::Debug,
            "rbac",
            "AccountMgr::LoadRBAC: Loading permissions",
        );
        let rows = login.query(SEL_RBAC_PERMISSIONS, Vec::new())?;
        if rows.is_empty() {
            log.out(
                LogLevel::Info,
                "server.loading",
                ">> Loaded 0 RBAC permissions. DB table `rbac_permissions` is empty.",
            );
            return Ok(());
        }
        for row in &rows {
            let id = number(row, 0)?;
            let name: String = row.try_get(1).map_err(|error| error.to_string())?;
            self.permissions.insert(id, RBACPermission::new(id, name));
            count1 += 1;
        }

        log.out(
            LogLevel::Debug,
            "rbac",
            "AccountMgr::LoadRBAC: Loading linked permissions",
        );
        let rows = login.query(SEL_RBAC_LINKED_PERMISSIONS, Vec::new())?;
        if rows.is_empty() {
            log.out(
                LogLevel::Info,
                "server.loading",
                format!(">> Loaded {count1} RBAC permissions"),
            );
        } else {
            for row in &rows {
                let permission_id = number(row, 0)?;
                let linked_permission_id = number(row, 1)?;
                if linked_permission_id == permission_id {
                    log.out(
                        LogLevel::Error,
                        "sql.sql",
                        format!(
                            "RBAC Permission {permission_id} has itself as linked permission. Ignored"
                        ),
                    );
                    continue;
                }
                // AzerothCore's `_permissions[newId]` makes an empty entry for an id with no row; the
                // keys on `rbac_permissions` mean there is none here.
                self.permissions
                    .entry(permission_id)
                    .or_default()
                    .add_linked_permission(linked_permission_id);
                count2 += 1;
            }
            log.out(
                LogLevel::Info,
                "server.loading",
                format!(
                    ">> Loaded {count1} RBAC permissions and {count2} linked permissions in {} ms",
                    started.elapsed().as_millis()
                ),
            );
        }

        log.out(
            LogLevel::Debug,
            "rbac",
            "AccountMgr::LoadRBAC: Loading default permissions",
        );
        let rows = login.query(
            SEL_RBAC_DEFAULT_PERMISSIONS,
            vec![Param::Text(realm_id.to_string())],
        )?;
        if rows.is_empty() {
            log.out(
                LogLevel::Info,
                "server.loading",
                ">> Loaded 0 RBAC default permissions. DB table `rbac_default_permissions` is empty.",
            );
            return Ok(());
        }
        for row in &rows {
            let sec_id = u8::try_from(number(row, 0)?).map_err(|error| error.to_string())?;
            self.default_permissions
                .entry(sec_id)
                .or_default()
                .insert(number(row, 1)?);
            count3 += 1;
        }
        log.out(
            LogLevel::Info,
            "server.loading",
            format!(
                ">> Loaded {count3} RBAC default permissions in {} ms",
                started.elapsed().as_millis()
            ),
        );
        Ok(())
    }

    /// `GetRBACPermission`.
    pub fn get_rbac_permission(&self, permission_id: u32) -> Option<&RBACPermission> {
        self.permissions.get(&permission_id)
    }

    /// `GetRBACPermissionList`.
    pub fn get_rbac_permission_list(&self) -> &BTreeMap<u32, RBACPermission> {
        &self.permissions
    }

    /// `GetRBACDefaultPermissions`.
    pub fn get_rbac_default_permissions(&self, sec_level: u8) -> RBACPermissionContainer {
        self.default_permissions
            .get(&sec_level)
            .cloned()
            .unwrap_or_default()
    }

    /// `HasPermission` (`AccountMgr.cpp:344-360`): an account's permissions calculated on the spot,
    /// for an account that has no session.
    pub fn has_permission(
        &self,
        login: &LoginSecurity,
        account_id: u32,
        permission: u32,
        realm_id: u32,
    ) -> bool {
        if account_id == 0 {
            login.log.out(
                LogLevel::Error,
                "rbac",
                "AccountMgr::HasPermission: Wrong accountId 0",
            );
            return false;
        }
        let level = login.get_security_by_realm(account_id, realm_id as i32);
        let mut rbac = RBACData::new(account_id, "", realm_id as i32, level as u8);
        let loaded = rbac.load_from_db(self, login).is_ok();
        let has_permission = loaded && rbac.has_permission(permission);
        login.log.out(
            LogLevel::Debug,
            "rbac",
            format!(
                "AccountMgr::HasPermission [AccountId: {account_id}, PermissionId: {permission}, realmId: {realm_id}]: {has_permission}"
            ),
        );
        has_permission
    }

    /// `UpdateAccountAccess` (`AccountMgr.cpp:362-395`): a session's data takes the new level, and the
    /// row is written. `realm_id` -1 is every realm.
    pub fn update_account_access(
        &self,
        login: &LoginSecurity,
        rbac: Option<&mut RBACData>,
        account_id: u32,
        security_level: u8,
        realm_id: i32,
    ) -> Result<(), String> {
        if let Some(rbac) = rbac
            && security_level != rbac.security_level()
        {
            rbac.set_security_level(self, login, security_level)?;
        }
        login.write_account_access(account_id, security_level, realm_id)
    }

    /// `ClearRBAC`.
    fn clear_rbac(&mut self) {
        self.permissions.clear();
        self.default_permissions.clear();
    }

    /// For tests: a list built without a database (`AddPermissionForTest`, `AddLinkedPermissionForTest`,
    /// `AddDefaultPermissionForTest`).
    pub fn add_permission_for_test(&mut self, permission_id: u32, name: &str) {
        self.permissions
            .insert(permission_id, RBACPermission::new(permission_id, name));
    }

    /// `AddLinkedPermissionForTest`.
    pub fn add_linked_permission_for_test(
        &mut self,
        permission_id: u32,
        linked_permission_id: u32,
    ) {
        if let Some(permission) = self.permissions.get_mut(&permission_id) {
            permission.add_linked_permission(linked_permission_id);
        }
    }

    /// `AddDefaultPermissionForTest`.
    pub fn add_default_permission_for_test(&mut self, sec_level: u8, permission_id: u32) {
        self.default_permissions
            .entry(sec_level)
            .or_default()
            .insert(permission_id);
    }
}

/// The account and level a world connection is made with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountSecurity {
    /// `account.id`.
    pub id: u32,
    /// `account.username`.
    pub name: String,
    /// The level for this realm; a player when the account has no row.
    pub security: AccountTypes,
}

/// The login database's security statements (`AccountMgr`'s static functions and `RBACData`'s own
/// rows), through the worker pool every session uses.
#[derive(Clone)]
pub struct LoginSecurity {
    pool: Arc<Mutex<DatabaseWorkerPool>>,
    log: Log,
}

impl LoginSecurity {
    /// Statements on this pool.
    pub fn new(pool: Arc<Mutex<DatabaseWorkerPool>>, log: Log) -> Self {
        Self { pool, log }
    }

    /// `GetSecurity(accountId)` (`AccountMgr.cpp:257-264`): a player when there is no row or the row
    /// cannot be read.
    pub fn get_security(&self, account_id: u32) -> u32 {
        self.query(
            GET_ACCOUNT_ACCESS_GMLEVEL,
            vec![Param::Text(account_id.to_string())],
        )
        .ok()
        .and_then(|rows| rows.first().and_then(|row| number(row, 0).ok()))
        .unwrap_or(AccountTypes::Player.level())
    }

    /// `GetSecurity(accountId, realmId)` (`AccountMgr.cpp:266-274`).
    pub fn get_security_by_realm(&self, account_id: u32, realm_id: i32) -> u32 {
        self.query(
            GET_GMLEVEL_BY_REALMID,
            vec![
                Param::Text(account_id.to_string()),
                Param::Text(realm_id.to_string()),
            ],
        )
        .ok()
        .and_then(|rows| rows.first().and_then(|row| number(row, 0).ok()))
        .unwrap_or(AccountTypes::Player.level())
    }

    /// The account a world connection names, by its portal identifier, and its level on `realm_id`
    /// (`WorldSocket::HandleAuthSession`'s account query, `WorldSocket.cpp:363-390`). `None` when no
    /// account has that identifier.
    pub fn account_security(
        &self,
        user_id: &str,
        realm_id: u32,
    ) -> Result<Option<AccountSecurity>, String> {
        let rows = self.query(
            SEL_ACCOUNT_SECURITY_BY_USER,
            vec![
                Param::Text(user_id.to_string()),
                Param::Text(realm_id.to_string()),
            ],
        )?;
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        let level: Option<i64> = row.try_get("gmlevel").map_err(|error| error.to_string())?;
        Ok(Some(AccountSecurity {
            id: number(row, 0)?,
            name: row.try_get("username").map_err(|error| error.to_string())?,
            security: level
                .and_then(|level| AccountTypes::from_level(level as u32))
                .unwrap_or(AccountTypes::Player),
        }))
    }

    /// Every level row an account has, as `(gmlevel, RealmID)` (`LOGIN_SEL_ACCOUNT_ACCESS`).
    pub fn account_access(&self, account_id: u32) -> Result<Vec<(u32, i32)>, String> {
        self.query(
            SEL_ACCOUNT_ACCESS,
            vec![Param::Text(account_id.to_string())],
        )?
        .iter()
        .map(|row| {
            let realm: i64 = row.try_get(1).map_err(|error| error.to_string())?;
            Ok((number(row, 0)?, realm as i32))
        })
        .collect()
    }

    /// The row `UpdateAccountAccess` writes: level 0 removes it, any other level sets it.
    pub fn write_account_access(
        &self,
        account_id: u32,
        security_level: u8,
        realm_id: i32,
    ) -> Result<(), String> {
        let account = Param::Text(account_id.to_string());
        let level = Param::Text(security_level.to_string());
        let realm = Param::Text(realm_id.to_string());
        match (security_level, realm_id) {
            (0, -1) => self.query(DEL_ACCOUNT_ACCESS, vec![account]),
            (0, _) => self.query(DEL_ACCOUNT_ACCESS_BY_REALM, vec![account, realm]),
            (_, -1) => self.query(SET_ACCOUNT_ACCESS_ALL_REALMS, vec![account, level]),
            _ => self.query(SET_ACCOUNT_ACCESS_ONE_REALM, vec![account, level, realm]),
        }
        .map(|_| ())
    }

    /// Run one statement and read every row back, or say why it could not.
    fn query(&self, sql: &str, params: Vec<Param>) -> Result<Vec<postgres::Row>, String> {
        let reply = match self.pool.lock() {
            Ok(pool) => pool.query_reply(sql, params),
            Err(_) => return Err("the login database pool is poisoned".to_string()),
        };
        match reply.recv() {
            Ok(Ok(rows)) => Ok(rows),
            Ok(Err(error)) => {
                self.log.out(
                    LogLevel::Error,
                    "rbac",
                    format!("the account security tables could not be read: {error}"),
                );
                Err(error.to_string())
            }
            Err(_) => Err("the login database answered no query: it is shutting down".to_string()),
        }
    }
}

impl AccountPermissionStore for LoginSecurity {
    fn load(&self, account_id: u32, realm_id: i32) -> Result<Vec<(u32, bool)>, String> {
        self.query(
            SEL_RBAC_ACCOUNT_PERMISSIONS,
            vec![
                Param::Text(account_id.to_string()),
                Param::Text(realm_id.to_string()),
            ],
        )?
        .iter()
        .map(|row| Ok((number(row, 0)?, number(row, 1)? != 0)))
        .collect()
    }

    fn save(
        &self,
        account_id: u32,
        permission_id: u32,
        granted: bool,
        realm_id: i32,
    ) -> Result<(), String> {
        self.query(
            INS_RBAC_ACCOUNT_PERMISSION,
            vec![
                Param::Text(account_id.to_string()),
                Param::Text(permission_id.to_string()),
                Param::Text(u8::from(granted).to_string()),
                Param::Text(realm_id.to_string()),
            ],
        )
        .map(|_| ())
    }

    fn delete(&self, account_id: u32, permission_id: u32, realm_id: i32) -> Result<(), String> {
        self.query(
            DEL_RBAC_ACCOUNT_PERMISSION,
            vec![
                Param::Text(account_id.to_string()),
                Param::Text(permission_id.to_string()),
                Param::Text(realm_id.to_string()),
            ],
        )
        .map(|_| ())
    }
}

/// A non-negative number column, as an id.
fn number(row: &postgres::Row, column: usize) -> Result<u32, String> {
    let value: i64 = row.try_get(column).map_err(|error| error.to_string())?;
    u32::try_from(value).map_err(|error| format!("column {column}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::rbac::{RBAC_PERM_COMMAND_MODIFY_HP, RBAC_ROLE_GAMEMASTER};

    /// The live login database and a fresh account on it, when this machine has one.
    fn live() -> Option<(crate::accounts::DatabaseAccounts, LoginSecurity, u32)> {
        use common::configuration::{Config, Policy};
        use database::database::{DatabaseKind, read_settings};
        let log = Log::new();
        let config = Config::load_json(
            "../config/flavors/Vanilla/authserver.json",
            false,
            Policy::default(),
        )
        .ok()?;
        let settings = read_settings(&config, DatabaseKind::Login).ok()?;
        let mut pool = DatabaseWorkerPool::open(DatabaseKind::Login, &settings, &log).ok()?;
        pool.ping().ok()?;
        let pool = Arc::new(Mutex::new(pool));
        let accounts = crate::accounts::DatabaseAccounts::new(Arc::clone(&pool), log.clone());
        let name = "security-test@example.com";
        let _ = accounts.delete(name);
        accounts
            .create(
                name,
                "00000000-0000-0000-0000-00000000AAD1",
                "00000000-0000-0000-0000-00000000AAD2",
            )
            .ok()?;
        let id = accounts.find(name).ok()??.id as u32;
        Some((accounts, LoginSecurity::new(pool, log), id))
    }

    #[test]
    #[ignore = "needs the login database"]
    fn a_level_set_on_an_account_gives_it_azerothcores_role_and_a_denial_takes_part_away() {
        use crate::accounts::rbac::{
            RBAC_PERM_COMMAND_MODIFY_HP, RBAC_PERM_COMMAND_SERVER_EXIT,
            RBAC_PERM_COMMAND_SERVER_INFO,
        };
        let Some((accounts, login, id)) = live() else {
            panic!("the login database is not reachable");
        };
        let user = "00000000-0000-0000-0000-00000000AAD1";
        let mut mgr = AccountMgr::new();
        mgr.load_rbac(&login, 2).expect("the permission list loads");
        assert_eq!(mgr.get_rbac_permission_list().len(), 654);

        // No row: a player, holding the player role's commands and not a game master's.
        let account = login.account_security(user, 2).unwrap().unwrap();
        assert_eq!((account.id, account.security), (id, AccountTypes::Player));
        let mut rbac = RBACData::new(id, account.name.clone(), 2, 0);
        rbac.load_from_db(&mgr, &login).unwrap();
        assert!(rbac.has_permission(RBAC_PERM_COMMAND_SERVER_INFO));
        assert!(!rbac.has_permission(RBAC_PERM_COMMAND_MODIFY_HP));

        // Game master on every world, as `account set gmlevel` writes it, then on world 2 alone.
        mgr.update_account_access(&login, Some(&mut rbac), id, 2, -1)
            .unwrap();
        assert_eq!(login.account_access(id).unwrap(), [(2, -1)]);
        assert_eq!(
            login.account_security(user, 2).unwrap().unwrap().security,
            AccountTypes::GameMaster
        );
        assert!(rbac.has_permission(RBAC_PERM_COMMAND_MODIFY_HP));
        assert!(!rbac.has_permission(RBAC_PERM_COMMAND_SERVER_EXIT));
        mgr.update_account_access(&login, None, id, 3, 2).unwrap();
        assert_eq!(login.account_access(id).unwrap(), [(3, 2)]);
        assert_eq!(login.get_security_by_realm(id, 2), 3);
        assert_eq!(login.get_security_by_realm(id, 5), 0);

        // An account's own denial is written, read back, and takes away what it reaches.
        let mut rbac = RBACData::new(id, account.name.clone(), 2, 2);
        rbac.load_from_db(&mgr, &login).unwrap();
        assert_eq!(
            rbac.deny_permission(&mgr, &login, RBAC_PERM_COMMAND_MODIFY_HP, 2),
            crate::accounts::rbac::RBACCommandResult::Ok
        );
        assert!(mgr.has_permission(&login, id, RBAC_PERM_COMMAND_SERVER_INFO, 2));
        assert!(!mgr.has_permission(&login, id, RBAC_PERM_COMMAND_MODIFY_HP, 2));

        // Level 0 is no row; removing the account removes its own permissions with it.
        mgr.update_account_access(&login, None, id, 0, -1).unwrap();
        assert!(login.account_access(id).unwrap().is_empty());
        assert!(accounts.delete("security-test@example.com").unwrap());
        assert!(login.load(id, 2).unwrap().is_empty());
    }

    #[test]
    fn the_level_tests_are_azerothcores() {
        assert!(is_player_account(0) && !is_player_account(1));
        assert!(is_gm_account(2) && is_gm_account(4) && !is_gm_account(1));
        assert!(is_admin_account(3) && is_admin_account(4) && !is_admin_account(5));
        assert!(is_console_account(4) && !is_console_account(3));
    }

    #[test]
    fn a_test_list_answers_as_a_loaded_one() {
        let mut mgr = AccountMgr::new();
        mgr.add_permission_for_test(193, "Role: Sec Level Gamemaster");
        mgr.add_permission_for_test(RBAC_ROLE_GAMEMASTER, "Role: Gamemaster Commands");
        mgr.add_permission_for_test(RBAC_PERM_COMMAND_MODIFY_HP, "Command: modify hp");
        mgr.add_linked_permission_for_test(193, RBAC_ROLE_GAMEMASTER);
        mgr.add_linked_permission_for_test(RBAC_ROLE_GAMEMASTER, RBAC_PERM_COMMAND_MODIFY_HP);
        mgr.add_default_permission_for_test(2, 193);
        let store = crate::accounts::rbac::tests::Store::default();
        let mut data = RBACData::new(1, "gm", 2, 2);
        data.load_from_db(&mgr, &store).unwrap();
        assert!(data.has_permission(RBAC_PERM_COMMAND_MODIFY_HP));
        assert!(mgr.get_rbac_default_permissions(0).is_empty());
    }
}
