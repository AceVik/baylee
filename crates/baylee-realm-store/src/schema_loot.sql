-- One row per stable enemy ID. During a duel the row freezes the authored
-- reward. A win leaves just a respawn deadline, with no encounter link.
CREATE TABLE @realm.enemy_claims (
    enemy integer PRIMARY KEY CHECK (enemy BETWEEN 1 AND 65535),
    encounter uuid UNIQUE REFERENCES @realm.encounters(id),
    loot bytea CHECK (pg_catalog.octet_length(loot) BETWEEN 1 AND 512),
    available_at timestamptz,
    CHECK ((encounter IS NOT NULL) = (loot IS NOT NULL)),
    CHECK (pg_catalog.num_nonnulls(encounter, available_at) = 1)
);
