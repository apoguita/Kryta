-- rbac_default_permissions - the role each security level is given.
--
-- AzerothCore: `data/sql/base/db_auth/rbac_default_permissions.sql` at 30a36ec4d, the table and its four
-- rows: level 3 is given 192, 2 is given 193, 1 is given 194 and 0 is given 195. `AccountMgr::LoadRBAC`
-- (`src/server/game/Accounts/AccountMgr.cpp:397-492`) reads them at start-up. Seeded rows, as
-- AzerothCore ships them (`docs/decisions/0021-account-security-is-the-database.md`).

CREATE TABLE IF NOT EXISTS "rbac_default_permissions" (
  "secId"        INTEGER NOT NULL,
  "permissionId" INTEGER NOT NULL,
  "realmId"      INTEGER NOT NULL DEFAULT -1,
  PRIMARY KEY ("secId", "permissionId", "realmId")
);

CREATE INDEX IF NOT EXISTS "fk__rbac_default_permissions__rbac_permissions" ON "rbac_default_permissions" ("permissionId");

COMMENT ON TABLE "rbac_default_permissions" IS 'Default permission to assign to different account security levels';
COMMENT ON COLUMN "rbac_default_permissions"."secId" IS 'Security Level id';
COMMENT ON COLUMN "rbac_default_permissions"."permissionId" IS 'permission id';
COMMENT ON COLUMN "rbac_default_permissions"."realmId" IS 'Realm Id, -1 means all';

INSERT INTO "rbac_default_permissions" ("secId", "permissionId", "realmId") VALUES
(3, 192, -1),
(2, 193, -1),
(1, 194, -1),
(0, 195, -1)
ON CONFLICT DO NOTHING;
