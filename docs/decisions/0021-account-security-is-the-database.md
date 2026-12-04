# 0021 - Account security is AzerothCore's, in the database

Status: taken by the owner on 2026-12-03.

## The question

Commands carry a security level (`docs/decisions/0011-the-command-surface-is-content.md`), and every
account has been a player because no account had a level. AzerothCore's answer is two parts: a level per
account and realm (`account_access`), and role-based access control (RBAC) - a list of permissions, the
links that make a role hold permissions, the role each level is given, and an account's own grants and
denials. AGENTS.md rule 7 says what a server is set up with is JSON and that `data/sql` seeds no row.
Where does this live, and how much of it is carried?

## The decision

- **It is a database subject, as it is in AzerothCore.** The owner: "the permission system is not
  something we need to configure in jsons, this is a database focused task just like the original."
  The five tables are AzerothCore's, column for column, in `data/sql/base/db_auth/`: `account_access`,
  `rbac_permissions`, `rbac_linked_permissions`, `rbac_default_permissions`, `rbac_account_permissions`.
- **Every permission is carried.** The owner: "carry all permissions"; and "we need the same system of
  azerothcore, that means, every feature, not just cherry picking it". The 654 permissions and 653
  links are AzerothCore's rows at 30a36ec4d, with the rows of its later auth updates
  (`2026_07_15_00` to `2026_08_16_00`), at AzerothCore's ids and names, including permissions for
  features this server does not have. An id never moves when its feature arrives.
- **This is the one exception to "`data/sql` seeds no row".** `rbac_permissions.sql`,
  `rbac_linked_permissions.sql` and `rbac_default_permissions.sql` insert AzerothCore's rows;
  `worldserver/tests/schema_has_no_content.rs` names these three files and no others. Levels and an
  account's own grants are state an operator sets, as every other row is.
- **The code is AzerothCore's.** `game/src/Accounts/RBAC.rs` is `RBAC.h`/`RBAC.cpp`;
  `game/src/Accounts/AccountMgr.rs` is the security half of `AccountMgr`. A world session carries its
  level and its permissions as `WorldSession` does, and the command tree checks a level below 200 and a
  permission at 200 or above (`ChatCommand.cpp:505-524`).

## What is not yet carried

The commands that manage this (`cs_rbac.cpp`, the security commands of `cs_account.cpp`) and the ~40
places in AzerothCore that read a level or a permission arrive with their own subjects; until then the
tables are read but the only readers are the command tree and the control manager's account page.
