-- No buyer or account identifiers. The purse survives logouts, so paying a
-- seller never writes a character that may currently be playing a duel.
CREATE TABLE @realm.market_purses (
    hero uuid PRIMARY KEY REFERENCES @realm.characters(id) ON DELETE CASCADE,
    proceeds bigint NOT NULL DEFAULT 0 CHECK (proceeds BETWEEN 0 AND 4294967295)
);

-- A listing owns exactly one item or card until it is bought or cancelled.
-- Private slots enforce the per-character cap even under concurrent writes.
CREATE TABLE @realm.market_listings (
    id uuid PRIMARY KEY CHECK (pg_catalog.uuid_extract_version(id) IS NOT DISTINCT FROM 7),
    seller uuid NOT NULL REFERENCES @realm.market_purses(hero) ON DELETE CASCADE,
    slot integer NOT NULL CHECK (slot BETWEEN 1 AND 5),
    prize bytea NOT NULL CHECK (pg_catalog.octet_length(prize) BETWEEN 1 AND 128),
    price integer NOT NULL CHECK (price BETWEEN 1 AND 9999),
    listed bigint GENERATED ALWAYS AS IDENTITY UNIQUE,
    UNIQUE (seller, slot)
);
