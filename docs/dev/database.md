# Database and catalog

[Documentation](../README.md) › Working here

**What this is.** How Baylee stores games, card data and world progress.
**For** developers and operators working with PostgreSQL.

**In short.** The gateway and catalog share a database. The gateway can
fill the card table itself. Keep [Adventure](#adventure) and
[Tower](#tower-echoes-authority) in their own databases. Use a separate
store for load tests so they cannot affect players.

## Gateway and catalog

The gateway's store (`baylee-db`) and the optional card catalog
(`baylee-catalog`) share one PostgreSQL. What the gateway keeps about people
is inventoried in `docs/privacy.md`.

```bash
docker compose up -d
# Set DATABASE_URL for this disposable database in the environment.
RUST_LOG=baylee_catalog=info cargo run -p baylee-catalog -- ingest   # all languages; --english-only opts out
RUST_LOG=baylee_catalog=info cargo run -p baylee-catalog -- refresh  # daily: every verdict, and the cards that are new
# also: search "<q>", project, mine-types (writes data/type-names.tsv), corpus (ledger input)
```

- `compose.yaml` pins `name: baylee` so worktrees share one container; keep it (`COMPOSE_PROJECT_NAME`/`-p` still override).
- `baylee-db` is the gateway's store (accounts: guests, the projections of Baylee Central's accounts, and the accounts from before Central, which keep their game data here; sessions, decks, confirmations, preferences, upload owners; entities + migrator); no `DATABASE_URL`, no gateway. No account has a password here: migration 32 (`m20261119_000032_drop_account_password`) dropped `account.password_hash`. It destroys the hashes, and it steps back only on a database without a local account (neither a guest nor Central's), since the older schema holds one to a password (`docs/central-login.md` §"Cutover"). A leftover `gateway-store.json` is imported into an empty DB (its `automation` map and its password hashes are dropped), then moved aside.
- Migration 44 is what the administration reads from the client (`baylee_db::manage`, `docs/protocol/orders.md` §"More of the administration from the client"): `game_record.kind` and `.format` (of a game from before it where a ledger names it: `ranked_run`, `challenge_run`, `world_encounter`; a Tower fight has a row of its own, `tower_game`, written when it ends), `account.last_here` (a day), `account_ban` (every ban, beside the one on the account's row) and `announcement`. Neither it nor 45 reads or writes a row of `game_record` or `account`, which a gateway would wait for as it starts: what was there before is filled in behind the running gateway by small steps (`baylee_db::manage::fill`, `administration_fill`; `crates/baylee-gateway/src/fill.rs`), the two indexes of `game_record` with `CONCURRENTLY`, and is `NULL` and read as unknown until then. A gateway stopped meanwhile goes on where it was.
- Migration 45 is what the administration's sums are added up from (`baylee_db::manage::tallies`, `crates/baylee-gateway/src/tallies.rs`): `game_record.tallied` marks a game whose record was read, with a partial index over those that were not; `game_tally` and `game_tally_seat` hold what one record adds up to and go with the game, `card_day` a day's sums of each card, `game_reported` the games somebody reported, `answer_hour` the answer times by the hour, `people_day` who came back, and `counted_since` since when each is counted. Stepping back drops the counts; the ones from the records are added up again after the next step forward.
- Migration 47 records the last removal of the Central link in `central_unlinked`. This [prevents an old file from restoring a link](../central-login/gateways.md#linking-a-gateway-with-a-token) after a restart.
- Migration 48 adds the administration tables: `audit` (every administrator's order from the client, written before it is carried out; a year), `setting` (what an administrator set, by key; a key without a row is as the environment or the program has it), `machine_quarter` (a figure for each quarter of an hour), `fault_day` (what went wrong, by day and build) and `log_line` (the gateway's own warnings and errors). All are new tables, so the release before still reads its database.
- `DELETE /account` takes `{}` on the session alone; a password from a client older than the cutover is ignored. One statement, the rest by cascade. Every account deletion, the guest purge included, goes through `account::depart`, which holds `cosmetics::Store::hold` until the files of pictures nobody claims any more are gone; an upload writes its owner row before its file. The lock is per process: one image directory per gateway. A deck names only pictures its player uploaded (`check_pictures`, 403). As the gateway starts, before it serves, `account::sweep_pictures` removes every stored picture with no owner row that no deck names (#301), under the same lock, logging a count, never ids.
- The card catalog is optional (same Postgres, hand-written SQL); without an ingest games still run without card text: the client draws faces from the engine's projection. Ingest every language: the client asks `/catalog/text` in its own, English fallback per printing. Plain `RUST_LOG=info` logs every INSERT.
- `/catalog/text`, `/catalog/search`, `/pool`, `/pool/facts` and `/printings` answer signed-in sessions only, as `/art` does, and the gateway never asks Scryfall on a caller's behalf (Scryfall: no plain proxy or republish, #270); the client asks the lobby's gateway with its session, and signed in nowhere asks Scryfall itself. `docs/privacy.md` inventories what the gateway keeps about people.
- Search reads `card_search` (per oracle face; names, bigram GIN) and `card_search_text` (per face and language; `tsvector` GIN), not `cards`. A search reads the client's language and English and no other: a client reads two `card_search_text` rows of a card, and `named` drops a card reached only through a third language's name. `Catalog::project()` rebuilds both after ingest, `migrate()` when they are empty or the stamped `SCHEMA_VERSION` (`crates/baylee-catalog/src/lib.rs`) differs; bump that on a shape change.
- Never put name and rules-text matches in one predicate: union the tiers, resolve the printing after `LIMIT`. Names use bigrams, not `pg_trgm`.
- Flavor names (`card_faces.flavor_name`, the in-world name on a Universes Beyond or Secret Lair print) reach the search projection and, through `Catalog::flavor_names`, `/pool`'s `flavor_names` / `shared_flavor_names`, read once per `data_version` beside the localized names. That query decides over the whole catalog: a flavor name that `catalog_norm`-folds to any face's Oracle name is left out (an alias never shadows a real name), and one two cards print is `shared`. Nothing is stored for it, so no projection rebuild and no re-ingest is needed for it.
- `card_legalities` is one row per card, the printings' verdicts merged: each format keeps the strongest word (`rows::VERDICT_ORDER`), because Old School answers per printing. An import collects them in `card_legalities_next` and puts them in place in one transaction at its end (`verdicts.rs`), so no reader ever sees an empty or half table and a lifted ban does not stand. A feed with fewer than 95 % of the known cards, with fewer than 40 % of a paper format's playable ones, or with more than 60 bans changed at once is refused: the old verdicts stay, `catalog_meta` keeps the reason for `GET /admin/stats` and the command exits with 1. A person who looked at it takes it with `--accept`. `Catalog::pool_records` reads it and each card's distinct `(set, rarity)` pairs for `GET /pool/facts`; the gateway keeps that table per `data_version`.
- `refresh` reads the English feed alone, once a day by a timer: it writes the printings the catalog lacks and every card's verdicts, and leaves the rest. Where the feed is the one read last it asks for nothing more. Pictures' and text's changes, and other languages, come with `ingest`. Both take Scryfall's bulk files only (`docs/legal/images.md` §3).
- **The gateway fills and keeps the table by itself**: `crates/baylee-gateway/src/cardtable.rs` starts `baylee_catalog::keep` behind the running gateway, and it needs no setting, timer or command. An empty table (no row in `card_legalities`) is filled from the English bulk file at once, about 80 MB, and refreshed once a day. A table something else keeps fresh (the server's timer) is left alone until its last reading is 36 hours old. A failed attempt waits 5 minutes, then three times as long each time, up to 12 hours; the wait is in `catalog_meta` (`keep_*`), so a restart does not shorten it. An import that is interrupted leaves the old table, and the next one starts again. `BAYLEE_CATALOG_UPDATES=off` stops it (`docs/dev/environment.md`). Other languages still come with `ingest` alone.
- One import runs at a time per database: `baylee_catalog::lock`, a PostgreSQL advisory lock named after the schema, held by the gateway, by `ingest` and by `refresh`. The commands wait for it; a gateway looks again a minute later.
- Neither way of filling the table needs a restart: readers go by `data_version`.
- `legality_changes` holds what a feed changed in the paper formats (`PAPER_FORMATS`): banned, restricted, or neither any more. A new card and a rotation are no change of a list. It starts with the first import of 0.5.0 (`catalog_meta` `history_from`); nothing older is guessed. The council's own changes are in the gateway's store, `format_change`, beside the list in force, `format_list` (`baylee_db::format_lists`, migration 43). `GET /bans` says both.
- `banlists` and `banlist_entries` are the gateway's store (`baylee_db::banlists`, hand-written statements, migration 28), not the catalog's: an own list has an owner and survives an ingest. The official lists are `builtin` rows in the same table, written from `Catalog::official_lists` by `banlists::keep_official` when the catalog's stamp moves; a feed read twice moves no version.
- The projection joins `type_names` (committed `data/type-names.tsv`, keyed on English name, never `SubtypeId`) inside its `INSERT`, each word into its language's row; no second `UPDATE`, no padded `LIKE`. `mine-types` needs a full catalog and writes only fully understood pairs; ties: most frequent form, then newest printing.
- Migrations: `unaccent` `WITH SCHEMA public`; no unqualified `CREATE EXTENSION`/`DROP INDEX`; `information_schema` lookups filter `table_schema = current_schema()`. Two tests keep a schema behind the sandbox to catch escapes.
- `released_at` is `date`; render it with `to_char(released_at, 'YYYY-MM-DD')`, not `::text` (sqlx pins `DateStyle` to ISO today; the SQL should not depend on the driver); `finishes`, `frame_effects`, `rarity`, `layout`, `border_color` stay `text` deliberately.

### The administration's questions on a full store

The sums of `/manage/statistics` (`baylee_db::manage`) pass over every game of two
periods, a year and the year before it at the longest. What they have to keep:

- **One pass for both periods**, over `game_record` and `game_record_seat` joined
  once by `game_id` (`manage/period.rs`: `games`, `chairs`). How many chairs a game
  has and how many people sat in them is counted over the game's own rows (`OVER
  (PARTITION BY game_id)`), not asked again for each game: the planner took such a
  question for one that leaves a few dozen games, and could then choose a join
  whose cost grows with the square of them.
- **No sums by the day.** Accounts that played, medians and the period's most
  played decks do not add up from days, and a past day still changes while old
  records are read (`manage/tallies.rs`). `card_day`, `answer_hour` and
  `people_day` are such sums where they do.
- **Measure before and after a change**, on a store of its own, never on one in
  use. `fill` makes up games, accounts and their sums; `measure` times every
  question for each period; `tell` prints what they answer as of a time, so that
  the old and the new statement can be compared line by line:

```sh
createdb crowd && export DATABASE_URL=postgres://…/crowd
cargo run -p baylee-db --example crowd -- fill 17200 92   # games, days
cargo run -p baylee-db --example crowd -- measure
cargo run -p baylee-db --example crowd -- tell 2026-12-28T12:00:00Z > told.txt
```


Compare the [recorded timings](../history/2026-12-28-database.md).
Repeat with hash and merge joins disabled, with
`plan_cache_mode = force_generic_plan` and on a copy without statistics.
A plan that is fast with fresh statistics may be slow on an older store.

### Comparing arbitrary ranges

Migration 53 leaves existing rows in place. The running gateway builds
the partial indexes on games still to count concurrently. Once earlier
fills have finished, each step takes up to 500 tallied records and 500
Tower games, skipping locked rows. It writes the additive totals in
`range_day`, updates `first_play` and marks those games `summed` in one
transaction. Restarting repeats only unfinished work. Counting games
anew clears these sums and their marks together.

The [range comparison](../protocol/inspection.md#comparing-days) reads
the totals and adds the games still waiting for that step from the same
snapshot. A mean uses the count of games with a known value. A return
uses the indexed first day and a bit for each day played in the first
31 days. An earlier game shifts the later days along. The account's
deletion removes this row. Ranked play contributes no dates.

On a disposable PostgreSQL 18 database, run the following to time the
store after the background sums have caught up.

```sh
cargo run -p baylee-db --example crowd -- fill 300000 730
cargo run -p baylee-db --example crowd -- ranges
```

For the gateway's uncached HTTP answers, including JSON, run
`cargo test -p baylee-gateway --test e2e e2e_desk::two_years_of_games -- --ignored --nocapture`.
It creates its own schema and checks one day, 30 days and 365 days,
each with the same period before it.

## Ranked host bindings

`ranked_run` maps a Central match UUID to one immutable game UUID. In a
single-host match, `generation` and `primary_host` are null. The gateway
persists the binding before asking Central to start and consumes its launch
permission before exposing the opening. The completed engine record provides
terminal evidence. The delivery worker reads a bounded batch ordered by
service time and deletes acknowledged bindings.

Replicated matches use the Central match UUID as their game UUID on every
host. Each host stores its assigned generation and whether it is primary.
Retries preserve that binding, and promotion requires a higher generation.
Cleanup only removes the matching generation. The single-host delivery index
and all of its operations exclude these rows. The gateway's PostgreSQL
`schema::ranked` tests exercise both paths through migration 34.
When a host restarts after a match has already closed, the reconciliation
worker removes leftover rows after a day, using a complete and authenticated
list of assigned and pending matches.

Player aliases, seat capabilities and lease deadlines exist only in gateway
memory. Central owns the leagues, deck histories, seasons and rankings.

## Running games

`running_game` (migration 36) keeps each running casual game across a
restart of the gateway: one row a game, the gateway's JSON at a version of
its own (`keep::row::VERSION`, held by `the_row_keeps_its_shape`), written
only while the game's record is started and not complete. The record's last
piece removes the row in the same statement (`records::append`); the start
removes rows of complete records (`running::forget_finished`) and reads the
rest back (`keep::restore`). `records::stored_pieces` refuses a record that
misses a piece, so a resume never goes on from a gap. The `schema::running`
tests exercise it.

## Mana streams

`mana_stream` and `mana_line` (migration 37, #574, `docs/protocol/records.md`
§"Mana payments for training") keep each seat's mana stream beside its
game's record: one `mana_stream` row a seat with the head the gateway
wrote and, in a column of its own, the player's pseudonymous key, and the
stream's lines in `mana_line` by index. A batch is kept in one transaction
under the stream row's lock: lines already kept at their index are not
written again, and a batch that starts past the stream's end keeps
nothing (`mana::Kept::Gap`), so a stream has neither holes nor doubles.
Both tables go with the game's record (`ON DELETE CASCADE`); an account's
deletion empties its key (`mana::forget_player`). The export reads them
through `mana::streams_of` only. The `schema::mana` test exercises it.

`browser_session` (migration 42) holds one row per account signed in from a
browser: Central's `sid`, the digests of the cookie's id, its current secret and
the one before, and how often and when the secret last changed
(`baylee_db::browser_sessions`, `docs/central-login.md` §"Signing in from a
browser"). It goes with the account.

`mana_compare` (migration 38) holds one row per accepted comparison
batch. The game record owns these rows through `ON DELETE CASCADE`.
Account deletion clears their pseudonymous player key through
`mana_compare::forget_player`. The comparison export omits the key and
the terms version.

## Adventure

The [development realm](../play/adventure.md) owns a separate PostgreSQL 18
database (`baylee_realm_dev` in the local stack). Its coordinator installs
the versioned `baylee_realm` schema. The gateway's migration 39 stores
only the encounter-to-game correlation and party size in `world_encounter`.
Migration 40 adds nullable `game_record.world_life` and `world_eliminated`
arrays. The record writer stores each seat's final life and elimination
flag for the first team in launch order together with the authenticated
winners, turn and reason. In a practice duel that team is the challenger.
The realm keeps both seats in its reservation and ignores the life and
elimination evidence for both players.
Migration 41 adds `world_encounter.foes`. It backfills previous tables
with their recorded party size. Each new table records the two independent
seat counts at reservation. Recovery uses both to check the winning seats.
Downgrading migration 41 fails if a row has unequal team sizes.
Ordinary games and earlier records leave both arrays null. A new Adventure
verdict requires a complete game record and evidence for the entire party.
No cross-database queries are needed. Give the workers neither database
credential. Read the [realm store runbook](../../crates/baylee-realm-store/README.md)
before recovery, maintenance or erasure.

## Tower Echoes authority

`baylee-tower-store` is a separate PostgreSQL 18+ adapter in Baylee. Its production
database/runtime role must be separate from gateway and Central storage. Tests use
unique owned schemas on loopback with synthetic data. The current adapter exposes
explicit operator migration/readiness, immutable cohort publication, enrollment,
owner reads and shop commands; there is no public unauthenticated listener.

Schema selection accepts only a bounded identifier and every table is qualified.
Runtime connections must disable SQL/value logging and bound pool/timeouts.
Migration is an explicit operator action, checks an exact recorded digest and
never drops/reset existing data. IDs are `DEFAULT uuidv7()` with `RETURNING`;
external account/request IDs must also be UUIDv7. Offline administration checks
effective membership in the schema owner's SQL role; ordinary table grants and
application tokens do not grant this capability. The runtime role holds only
`crates/baylee-tower-store/src/runtime_grants.sql`, renewed by the owner after each
migration; see [Tower operations](../play/tower-operations.md) §"Runtime
grants".

Owner mutations lock the account before its run. Request digest, original result,
wallet/inventory and revision commit together. Same key with different contents
refuses; the same request returns its original response after later mutations.
An early abandoned run retains its account/cohort starting offer seed. Starting
requires explicit acceptance of the current echo-use explanation. Immutable cohort
contracts cannot be republished with altered starter content; catalog/list ordering
is canonicalized. Per-run receipt count and payloads are bounded. Migration two
backfills exact retained receipt bytes/run counts and the version-one consent
timestamp, then bounds each account to 64 MiB of receipt data and 1,024 retained
runs. Quota charges share the mutation transaction; duplicate requests return
their prior receipt without charging again, including at the limit. Retention
must release these counters with deleted rows before this service is released.

Reservations/chunk ACK, approved operators, global pool indexing, verified
settlement/outbox and record-storage quotas now exist; retention is outstanding.
The adapter does not itself prove legal game records. The service
must use distinct Tower identity credentials, never arbitrary gateway admission.

Migration three adds dedicated Tower operator records with separate host,
verifier, publisher and supervisor roles. Provisioning remains an offline admin
operation; the transport will use the reviewed token library and rate limits.
Authenticated principal fields are private. Role/enabled state is rechecked when
publishing immutable, explicitly labelled house fallbacks or advertising an exact
local executable inventory. Registration at Central alone supplies no Tower role.
Concurrent inventory advertisements use one conditional update, avoiding a shared
row lock upgraded by multiple writers. Host and verifier operations recheck live
roles and fenced assignments; their public transport is still being integrated.

Migrations four through six persist immutable reservations, synchronously
committed chunk acknowledgements, independently fenced verification jobs,
transactional settlement/cosmetic outbox and dense same-stage echo partitions.
Migration seven records a closed technical verification-failure category.
Only the separate supervisor may quarantine a failed job, against its exact
claim/generation/commitment; an older verifier cannot quarantine newer work.
Recovery preserves the evidence and clears the old failure on a new generation.
No technical failure adds gold, a win, a defeat or an accomplishment. A completed
verification receipt can be recovered after response loss without re-awarding.

Migration eight records exact atomic record-batch boundaries. Native live hosting
uses `append_batch`: at most eight MiB/64 chunks and a complete final JSON line,
committed with quota/run/head/batch receipt together. A bulk row insert and one
quota/run write avoid a database round trip per chunk. Retrying a different batch
at the same start refuses. The single-chunk primitive remains for retained legacy
adapters/tests and must not be exposed as the new native operation boundary.

Migration nine adds the indexed execution lease watch, backfilled from existing
playing states. Each run write maintains it transactionally. A supervisor must
recheck the discovered fence and deadline under owner/run/reservation locks;
discovery alone grants no recovery authority. At most three automatic recoveries
retain the exact package, record prefix and original budget without rewards.

Migration ten stores explicitly approved host gateway origins separately from
advertised executable capabilities. Offline approval accepts canonical production
HTTPS or isolated numeric-loopback HTTP, refuses remote address changes and binds
each origin to one host. Owner-only location reads join enabled operators with
this approval and the current reservation/claim under transaction locks. No
unapproved address or historic receipt supplies a fallback destination.

Migration eleven indexes available host slots by the complete canonical executor
metadata and host UUID. At most sixteen entries per host are replaced in the
same transaction as its installed inventory. Their authority timestamp expires
after sixty seconds. Owner discovery joins this index with approved locations
and live operator enablement, using bounded descending cursor pages. Free capacity
and installed compatibility remain separate, so filling an agent cannot revoke
its ability to recover an existing frozen execution.
