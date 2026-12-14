-- Closed encounters retain only the UUID and a SHA-256 settlement receipt.
-- Replacing the roster frees all links to player pseudonyms on completion.
CREATE TABLE @realm.encounters (
    id uuid PRIMARY KEY CHECK (pg_catalog.uuid_extract_version(id) IS NOT DISTINCT FROM 7),
    members text[],
    receipt bytea,
    CHECK (pg_catalog.num_nonnulls(members, receipt) = 1),
    CHECK (pg_catalog.cardinality(members) BETWEEN 1 AND 4),
    CHECK (pg_catalog.octet_length(receipt) = 32)
);

CREATE INDEX pending ON @realm.encounters(id) WHERE receipt IS NULL;

-- A character row is the sole lock for character edits and reservations.
-- PostgreSQL rechecks the predicates on an UPDATE after a concurrent write.
CREATE TABLE @realm.characters (
    owner text COLLATE "C" PRIMARY KEY CHECK (owner ~ '^[0-9a-f]{64}$'),
    id uuid UNIQUE NOT NULL CHECK (pg_catalog.uuid_extract_version(id) IS NOT DISTINCT FROM 7),
    revision bigint NOT NULL CHECK (revision > 0),
    snapshot bytea NOT NULL CHECK (pg_catalog.octet_length(snapshot) BETWEEN 1 AND 16384),
    reserved_by uuid REFERENCES @realm.encounters(id)
);
