-- account_access - an account's security level, per realm.
--
-- AzerothCore: `data/sql/base/db_auth/account_access.sql` at 30a36ec4d, the table, column for column.
-- `AccountMgr::GetSecurity` (`src/server/game/Accounts/AccountMgr.cpp:257-274`) reads it and
-- `AccountMgr::UpdateAccountAccess` (`AccountMgr.cpp:362-395`) writes it: a level is
-- `AccountTypes` (0 player, 1 moderator, 2 game master, 3 administrator, 4 console;
-- `common/src/Common.rs`), and an account with no row is a player. `RealmID` -1 is every realm.
--
-- A row is state an operator sets, never a setting (`docs/decisions/0021-account-security-is-the-database.md`).

CREATE TABLE IF NOT EXISTS "account_access" (
  "id"      INTEGER      NOT NULL,
  "gmlevel" SMALLINT     NOT NULL CHECK ("gmlevel" BETWEEN 0 AND 255),
  "RealmID" INTEGER      NOT NULL DEFAULT -1,
  "comment" VARCHAR(255) DEFAULT '',
  PRIMARY KEY ("id", "RealmID")
);

COMMENT ON TABLE "account_access" IS 'An account''s security level, per realm; no row is a player';
COMMENT ON COLUMN "account_access"."id" IS 'The account (account.id)';
COMMENT ON COLUMN "account_access"."gmlevel" IS 'AccountTypes: 0 player, 1 moderator, 2 game master, 3 administrator, 4 console';
COMMENT ON COLUMN "account_access"."RealmID" IS 'The realm the level holds on; -1 means all';
