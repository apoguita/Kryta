-- character_name_hold - the name of a deleted character, kept for the account that owned it.
--
-- The owner's rule (`docs/game-rules.md`, R124): a deleted character's name is held for one week so
-- that its owner can reuse it, and after that anyone can take it. A row is written when a character
-- is removed and is deleted when a character takes the name. How long a row holds the name is not
-- in the row: it is the world's setting (`World.DeletedNameHoldDays`), measured from `deleted_at`,
-- so changing the setting changes every hold at once.
--
-- This is this tree's design, not a port: no source project holds a name.

CREATE TABLE IF NOT EXISTS "character_name_hold" (
  "name"          VARCHAR(64)  NOT NULL,
  -- The account the deleted character belonged to, as `characters.account_uuid` holds it.
  "account_uuid"  VARCHAR(36)  NOT NULL,
  "deleted_at"    TIMESTAMP    NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CONSTRAINT "idx_character_name_hold_name" UNIQUE ("name")
);

COMMENT ON TABLE "character_name_hold" IS 'The name of a deleted character, held for its account (R124)';
