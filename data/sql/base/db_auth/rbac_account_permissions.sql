-- rbac_account_permissions - one account's own grants and denials.
--
-- AzerothCore: `data/sql/base/db_auth/rbac_account_permissions.sql` at 30a36ec4d. `RBACData`
-- (`src/server/game/Accounts/RBAC.cpp`) reads an account's rows at login and writes them when a
-- permission is granted, denied or revoked. The key on `rbac_permissions` is added by
-- `rbac_permissions.sql`, which this file runs before: files run in name order, and MySQL's dump
-- switches its key checks off where this database cannot.

CREATE TABLE IF NOT EXISTS "rbac_account_permissions" (
  "accountId"    INTEGER  NOT NULL,
  "permissionId" INTEGER  NOT NULL,
  "granted"      SMALLINT NOT NULL DEFAULT 1 CHECK ("granted" IN (0, 1)),
  "realmId"      INTEGER  NOT NULL DEFAULT -1,
  PRIMARY KEY ("accountId", "permissionId", "realmId"),
  CONSTRAINT "fk__rbac_account_permissions__account" FOREIGN KEY ("accountId") REFERENCES "account" ("id") ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS "fk__rbac_account_roles__rbac_permissions" ON "rbac_account_permissions" ("permissionId");

COMMENT ON TABLE "rbac_account_permissions" IS 'Account-Permission relation';
COMMENT ON COLUMN "rbac_account_permissions"."accountId" IS 'Account id';
COMMENT ON COLUMN "rbac_account_permissions"."permissionId" IS 'Permission id';
COMMENT ON COLUMN "rbac_account_permissions"."granted" IS 'Granted = 1, Denied = 0';
COMMENT ON COLUMN "rbac_account_permissions"."realmId" IS 'Realm Id, -1 means all';
