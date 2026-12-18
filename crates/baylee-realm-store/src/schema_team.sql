-- Existing fights own the first seat. Keep the primary key on enemy so
-- another party cannot reserve a reinforcement as its own target.
ALTER TABLE @realm.enemy_claims
    DROP CONSTRAINT enemy_claims_encounter_key,
    ADD COLUMN seat smallint NOT NULL DEFAULT 0 CHECK (seat BETWEEN 0 AND 3),
    ADD CHECK (encounter IS NOT NULL OR seat = 0),
    ADD UNIQUE (encounter, seat);
