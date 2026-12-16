CREATE TABLE @realm.friends (
    hero uuid NOT NULL REFERENCES @realm.characters(id) ON DELETE CASCADE,
    friend uuid NOT NULL REFERENCES @realm.characters(id) ON DELETE CASCADE,
    name text NOT NULL CHECK (pg_catalog.octet_length(name) BETWEEN 1 AND 128),
    PRIMARY KEY (hero, friend),
    CHECK (hero <> friend)
);
CREATE INDEX friends_target ON @realm.friends(friend);
