-- Historical reservations without loot are ordinary encounters. Only
-- explicit practice duels suppress every adventure payout and penalty.
ALTER TABLE @realm.encounters
    ADD COLUMN duel boolean NOT NULL DEFAULT false,
    ADD CONSTRAINT duel_pair CHECK (
        NOT duel OR (members IS NOT NULL AND pg_catalog.cardinality(members) = 2)
    );
