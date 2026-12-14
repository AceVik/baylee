-- Version 1 had at most one row per owner. Keep its snapshot, public UUID,
-- revision and any reservation intact as slot one. Only the first slot can
-- contain a historical snapshot with no chosen name.
ALTER TABLE @realm.characters
    DROP CONSTRAINT characters_pkey,
    ADD COLUMN slot smallint NOT NULL DEFAULT 1 CHECK (slot BETWEEN 1 AND 5),
    ADD COLUMN name_key text COLLATE "C" NOT NULL DEFAULT ''
        CHECK (pg_catalog.octet_length(name_key) <= 240),
    ADD PRIMARY KEY (owner, slot),
    ADD UNIQUE (owner, name_key),
    ADD CHECK (slot = 1 OR name_key <> '');

-- A reconnect must never be able to reserve another character concurrently.
CREATE UNIQUE INDEX one_encounter_per_owner ON @realm.characters(owner)
    WHERE reserved_by IS NOT NULL;
