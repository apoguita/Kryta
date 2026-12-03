-- The id a new item is given, for an item the server creates rather than one the creation content
-- names: a stack split off another (`GAME_CMSG_ITEM_SPLIT_STACK`, `0x8075`).
--
-- ASURA allocates every owned item's id from `item_id_seq`
-- (`ASURA/crates/asura-db/migrations/0006_inventory.sql:41`), and so does aeratemark's fork of this
-- tree (`research/Kryta-aeratemark/data/sql/base/db_characters/0011-item-id-sequence.sql`), whose
-- start this copies: one counter, above every id the creation content assigns. The content numbers
-- each character's starting items from 1 and its largest set is smaller than a thousand, so a new
-- item's id cannot collide with a starting row.

CREATE SEQUENCE IF NOT EXISTS "item_id_seq" AS BIGINT START WITH 1000;
