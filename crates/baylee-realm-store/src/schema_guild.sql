-- Membership belongs to a hero. The lowest surviving admission number
-- holds the seal, including after an owner erasure.
CREATE TABLE @realm.guilds (
    id uuid PRIMARY KEY CHECK (pg_catalog.uuid_extract_version(id) IS NOT DISTINCT FROM 7),
    name text NOT NULL CHECK (pg_catalog.char_length(name) BETWEEN 3 AND 20),
    name_key text COLLATE "C" UNIQUE NOT NULL CHECK (pg_catalog.octet_length(name_key) BETWEEN 3 AND 240)
);

CREATE TABLE @realm.guild_members (
    hero uuid PRIMARY KEY REFERENCES @realm.characters(id) ON DELETE CASCADE,
    guild uuid NOT NULL REFERENCES @realm.guilds(id) ON DELETE CASCADE,
    joined bigint GENERATED ALWAYS AS IDENTITY,
    name text NOT NULL CHECK (pg_catalog.char_length(name) BETWEEN 2 AND 20),
    UNIQUE (guild, joined)
);
