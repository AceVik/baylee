# Adventure character storage

The trusted realm coordinator owns the PostgreSQL 18 schema `baylee_realm`.
Keep database access off zone workers and clients. Use a dedicated database
role and provision `DATABASE_URL` through the operator environment. The
coordinator installs schema changes transactionally at startup. Append new
migrations in `src/schema.rs` and preserve every released SQL file, since the
store checks its digest on each boot. A remote connection requires
`sslmode=verify-full` and an absolute `sslrootcert` path.

## Recovery

Character snapshots, frozen loot and market prizes use the existing `bytea`
columns. New records start with version byte `0x01` and an ASCII type byte
(`C`, `L` or `P` respectively), followed by one CBOR value. The total limits
are 16 KiB, 512 bytes and 128 bytes respectively. Existing JSON records
remain readable. Characters upgrade at the next normal checkpoint. Old
reservations and listings expire through ordinary settlement, sale or
cancellation. No SQL rewrite is needed. Stop old coordinators before
upgrading because they cannot read new records. Back up the database first
if a downgrade may be necessary. Settlement hashes use the new bytes under
the v2 domain. Retries also check the original v1 JSON hash when needed.

* A character starts at revision 1. Each edit advances it once. After a lost
  response reload the character and compare the entire state before editing.
* Migration 4 records one guild membership per character. Admission order
  determines succession. Membership changes serialize with erasure under
  the guilds advisory lock and check the owner and active reservation.
  Reload the directory on each selection. Presence and invitations live
  only in coordinator memory.
* Migration 6 marks two-player practice reservations for settlement without
  rewards or penalties. Migration 7 stores private character bookmarks.
  Erasing either character deletes the link.
* For an exchange the coordinator checks regional availability and both players'
  consent, then checkpoints their positions. The store locks both characters
  in owner order and matches the exact snapshots before transferring up
  to one loose item per side and a gold payment in either direction. A gift
  has an empty recipient side. Both revisions advance together. An active
  reservation, missing item, duplicate gear, insufficient gold or balance
  overflow blocks the trade. After an uncertain
  commit reload both characters and discard the offer. Offers are transient.
* Migration 5 persists up to five Auction House listings per character.
  Listing removes one copy from the exact bag slot or from transferable
  card stock. Cancellation needs room to return that copy. A buyout
  consumes the listing, debits the buyer, transfers the copy and credits
  the seller's separate balance in one transaction. An offline seller or
  one in combat can receive payment without changing the saved character.
  Collecting moves the entire balance to the seller's character. Each
  mutation compares the acting character's exact checkpoint and advances
  it once. After an uncertain commit reload the character and browse again
  before deciding whether to submit another offer.
* Migration 8 adds up to four enemy seats per encounter. Older encounters
  retain the original enemy in seat zero and keep existing respawn deadlines.
  Flush position checkpoints before `reserve_enemy_at`. Each reservation
  freezes both rosters in seat order and one reward from the primary enemy.
  A conflict on any enemy rolls back the entire reservation. On reconnect, load
  `pending` and `enemy_claims` before accepting players. Resolve each
  encounter against the authenticated gateway using the original ID. Recovery
  checks every occupied seat and yields one fighting claim per encounter.
  A disconnect alone proves neither a loss nor an abort.
* Call `reserve_duel_at` after both players agree to a practice duel.
  The challenger sits first. On recovery use `is_duel` to distinguish
  these reservations from historical encounters without a reward.
  The store enforces a revision-only change for both participants
  regardless of who wins. No enemy is claimed.
* Settlement commits every player's next revision together, including on an
  abort. Retrying the same outcome and updates is safe. A conflicting retry
  fails. The store replaces the roster with a SHA-256 receipt and keeps the
  encounter ID to prevent reuse. A victory gives every claimed enemy the
  same database-clock respawn deadline in that transaction. The deadline
  has no player or encounter identity. Defeat, draw and abort release all
  enemies immediately. An expired row can be reused by the next encounter.

## Manual erasure for opt-in development

Progress survives disconnects, including guest progress. The gateway has no
durable deletion queue for the realm yet. Use this procedure before discarding
the identity mapping, including on guest expiry. Keep this manual dependency
in mind before enabling Adventure beyond the development cohort.

1. Revoke access and stop any sessions for the account. Confirm that the
   operator environment selects the intended existing realm database.
2. Select the input type. For a Central identity, run
   `cargo run --locked -p baylee-realm-store --bin baylee-realm-erase -- --central`.
   Use `--local` for a gateway-local account or guest. With no flag the tool
   accepts a 64-digit lowercase hexadecimal owner pseudonym.
3. Supply the original lowercase hyphenated account UUIDv7 or the selected
   pseudonym as a single line on protected standard input, followed by EOF.
   Keep identifiers and credentials out of arguments, logs and shell history.
4. An active reservation blocks erasure. Finish or abort it using the
   authenticated encounter flow and retry. A successful command confirms
   absence, including when a previous run already erased the character.

The command checks the schema without migrating it. It removes all the
owner's characters, their memberships and any guilds left empty by erasure.
Their active listings and uncollected proceeds disappear with the characters.
Apply the operator's backup retention and restore procedures
separately. Closed encounter receipts remain without a roster.
