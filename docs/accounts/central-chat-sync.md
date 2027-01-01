# Central personal chat, archive and device restoration

[Documentation](../README.md) › Accounts

**What this is.** How a native client restores conversations on another
device. **For** developers working on chat, accounts and local storage.

**In short.** The client encrypts chat history before it leaves the device.
The account worker restores it after sign-in. A failed connection must never
replace an existing archive with an empty one.

## What the account worker owns

The native client keeps chat keys and history in the client-encrypted Central account.
OPAQUE authenticates the account; only the serial account worker owns the SDK session
and master key. A gateway receives an origin-bound admission capability and its own
session token. `GatewayHttp` has no password operation. The only legacy password
transport is Central's discovered legacy sign-in over verified TLS (or an explicit
numeric-loopback development fixture); no gateway receives that password. Account deletion is refused in the native Central dispatcher
until a Central step-up and deletion flow exists.

Central permits one active account session. A successful login revokes previous
sessions and tells the gateways that held them; failed logins do not. The account worker checks session
status at least every ten seconds between jobs. A confirmed rejection causes the
native account UI to sign out and drop chat keys. Transport failure never enables a
legacy login or substitutes empty account data. A disconnected client learns of
revocation when it can communicate again; no protocol can erase an offline device's
already decrypted memory remotely.

Personal contacts, direct messages and groups now use the account-owned Central
social API. Central supplies their device directory; the gateway still supplies
keys and membership for game/table chat. These are separate trust namespaces,
including pending directory requests, safety numbers, confirmations and persisted
pins. A gateway update cannot approve or replace a Central peer's keys.

### The rule of trust

The directory of the service that keeps an account says which devices that account
has. The chat key cache checks each listed device's self-signature for the account's
tag and binds its ID to that key; a device whose statement does not hold is left out
and the others stand, which gives a lying directory no more than not listing it would.
A key is never taken from the message it signs, and an answer that says less than
before (an account left out, an empty list) takes nothing back.

- **A contact never verified by hand**: a new or changed device is taken over at once,
  for writing and for reading. The conversation says so in one quiet line. Nothing is
  held and nothing waits for a click.
- **A contact verified by hand** (`ContactKeys::by_hand`, the safety sheet): a device
  that was not verified makes the next send ask once, under the line itself, with
  "Send" and "Compare" right there (`Social::key_ask`). "Send" agrees to exactly the
  keys shown and takes the verification back; "Compare" opens the safety number.
  Reading goes on, each such line marked as not compared. A device that goes blocks
  nothing; the verified mark drops with it.
- What was verified by hand among Central's contacts holds at every table's gateway too
  (`KeyCache::hold_to`), so a gateway that adds a device to such a contact is asked
  about like any other change. A state from before 0.5.3 is brought to that once, when it
  is loaded; what the player answers at a table afterwards stands.
- A state written by a client up to 0.5.2, which held every change until a click, is
  put under this rule when it is loaded (`KeyCache::heal`), and what it held is shown.

This gives a malicious directory what it already had on first contact (TOFU): it can
insert a device of its own for a contact nobody compared. It is said in the
conversation, and comparing safety numbers through another trusted channel rules it out
from then on. Holding everybody's messages at every key change did not: players could
not tell a new computer from an attack, saw no reason, and lost their chat for weeks
(25.12.2026). An account-bound peer-key directory would still be required to eliminate
it. Central archive ciphertext remains protected by account keys independently of this.

Native Central also pins every own-account recipient key to the authenticated encrypted
archive, so a gateway cannot add an attacker device to the sender's own recipients.
Messages of a device this client does not know are asked about at the directory and wait
meanwhile, shown as messages that cannot be opened yet (`machine/unopened.rs`, at most
128 and 1 MiB); they open when the keys come. Those of a gateway, which hands each over
once, are also written down on this device (`unopened.bin`, sealed like the rest and no
part of the archive: the newest 64, at most 256 KiB, for 30 days, none with the history
off). The keys are asked for again after 10 seconds and then ever later, for each sender
apart.

Central authorizes personal group membership; the gateway supplies table membership. Verifying individual
peer keys does not prove that each listed member is authorized: a malicious membership service
could introduce another tag and its first-contact keys. Strong protection against
that attack requires authenticated membership/transcripts or explicit member
approval. This milestone does not introduce a group PKI or claim that guarantee.
Legacy clients can review their own changed device keys through the safety-number
button beside their devices; Central's archive whitelist cannot be expanded that way.

## Key ownership and local migration

`AccountData.chat` is a bounded archive of up to 512 device records. Each record binds
the full canonical gateway origin, public account tag, a stable archive-slot UUIDv7,
the signing-key-derived device ID, and exactly 96 secret bytes. Secret buffers wipe
on drop and have no Debug/Display implementation. They are serialized only as part
of the account document, which the SDK encrypts before HTTP transmission. Plaintext
device keys are never written by the new native adapter.

The sole active account session derives one logical personal chat identity from its
master key, issuer, immutable account ID and vault epoch. It is shared by the browser
and native implementation. Gateway-scoped encrypted archives remain separate.
This depends on Central's single-session revocation reaching the gateway
(`central-login.md` §"Sessions"): it is not a protocol for two concurrent chat writers. The current message
encryption has no shared ratchet. Known installation UUIDv7 values are separately
retained in the encrypted archive (up to 1,024); restoring an installation does not
create a new signing identity. Older identities remain readable archives.

The reusable `ContextGuard` uses the same private directory validation and process
lock as the previous password vault. The local `central-installation.id` is public
metadata. A corrupt ID is refused, never silently replaced. The login worker
does not scan local vaults. Chat never reads a standalone password vault,
a keychain credential or a key file. Desktop cleanup runs only after a
successful encrypted upload (`password-vault.md`).
When a newly authenticated session replaces an older local client, startup waits up
to 15 seconds for that client's real OS guard to be released, with cancellation.
It never breaks the lock or applies state while another process owns the directory.
At startup every failure is tried again with a growing delay: up to a minute for a
service that is busy, unreachable or waits for its terms, up to five minutes for
anything else (an ended session, an archive that cannot be read). A retry refreshes the
account document. The reason stands where the chat's button would be, and a press tries
at once. Authentication failures never authorize a fallback.

Startup first restores and validates the Central document. Both official gateway
addresses resolve to one chat scope. The original slot takes precedence when
both exist. If only the alias exists, its slot is retained. The other archive
can contribute authenticated history only, never peer trust or protocol state.
Every other origin remains separate. During migration the original
archive record remains intact; authenticated state is re-encrypted for the new wire
identity while retaining its old at-rest key, peer pins, verification barriers and
history. Own-device cache/registration state is rebuilt. Conflicting or unauthenticated
state fails closed. An interrupted initial publication can reconstruct from the
unchanged former archive. Later installations select the same derived identity. The complete restored state and histories are
authenticated and merged in memory before local writes. The complete initial snapshot
must be acknowledged by Central before registration or dialing is permitted.
Only the first import, before any Central history root exists, may initialize the
complete protocol state from a strictly authenticated matching local identity. This
retains its verified peer keys. Once a Central root exists, local files contribute
history only; local state can never replace the authoritative remote trust state.

Of the tables' chats the archive carries the lines, as before, for the history length
the player set. Who sat there and in which format (`tables.bin`, sealed like the
rest) is not part of it and stays on the device that wrote it.
At most 1000 conversations go up (`ARCHIVE_KEEPS`, `Social::archive_part`): private
chats and groups first, then teams, then tables, each by its newest line. The document
takes 1024 logs and every released client refuses one with more. The tables' chats left
out stay on the device that has them, are listed there as before, and are not deleted
anywhere: an import only adds. The list of older tables says so while it applies.

A table's chat the player deletes is deleted on every copy. The device notes the game and
the time in its sealed state (`forgotten`), which goes up with the archive; a merge takes
in the deletions of both sides and drops what was written up to then from the archive's
copy and from its own. So neither the other device's folder, nor the account's copy after
a failed upload, brings the chat back; what is said at that table later stays. The note
goes after 366 days, past the longest history. A device that runs at the same time drops
the chat at its next start, and a client from before this (up to 0.4.4) neither reads nor
keeps the note: the chat can show there, and is dropped again by the next newer client.
Conflicting keys, retired-only archives, corrupt Central data and unavailable Central storage
fail closed. Gateway-only device removal and "forget this device" are disabled for
Central identities; account sign-out disconnects the installation. Global identity
rotation requires a distinct account-level operation. Archive keys are retained.

At a game gateway every installation registers the same derived identity, so any
other own device listed there was registered by an installation from before Baylee
Central (or was put there by the gateway). Its keys may sit in the archive; no
installation writes from it any more. While the gateway lists such a device whose
keys the archive lacks, Central's whitelist holds every table send, and five such
devices leave the derived identity no room (`409`). A device registered under an
earlier tag of the account no longer counts: the gateway names it to nobody, asks nobody
to write to it, and removes it when the account registers a device
(`baylee-gateway/src/social/devices.rs`). The client therefore asks the game gateway to remove each own
device that is not the derived identity, once per run and at most 32
(`HttpTag::PruneDevice`): when the derived identity's registration is refused as
full, and whenever it reads its own devices there. Its peers see a device that
went, which holds none of their sends. A table send the whitelist still stops
afterwards (a refused removal, or the derived identity missing from the archive)
fails with a visible reason instead of staying pending. Nothing is removed from the
archive, and a personal conversation's directory, which Central serves, is not
touched.

## History objects and publication

The archive manifest is inside the encrypted account document. A manifest names only
`state.bin` and `history/<16 lowercase hex>.log`. Files contain the existing
authenticated chat ciphertext. They are split into immutable objects of at most
256 KiB, encrypted again by the Central SDK with account/object/revision binding.
Object IDs come from PostgreSQL UUIDv7. A manifest records exact revisions, sizes,
chunk order and SHA-256 digests; the digest is also private inside the encrypted
manifest. Unchanged chunks are reused after exact length/digest comparison.

The client bounds one snapshot to 1,025 files, 16 MiB per file and 256 MiB total.
Central enforces its independent account quota. Every new chunk is acknowledged
before a compare-and-swap publishes a new manifest generation. Only after that
acknowledgement are superseded, unreferenced chunks deleted. Lost replies and failed
manifest writes never cause deletion of potentially referenced objects. An interrupted
upload can leave unreferenced encrypted objects; server quota/garbage collection
remains necessary. Explicit HTTP 429 responses receive at most three delayed retries;
ambiguous transport failures are not blindly retried.

Local disk changes schedule a snapshot on the account worker, with a five-second
debounce and no network calls while holding the local disk lock. Account preferences,
gateway edits, key records and history manifests all refresh and preserve unrelated
fields before a revision-checked write. A failed upload keeps the previous complete
manifest and encrypted local files. On ordinary shutdown/logout the disk adapter
attempts a bounded 30-second drain, including macOS World-drop shutdown. Forced
termination, loss of connectivity or a failed drain cannot promise upload completion;
the retained local encrypted files are retried on the next successful login.

The chat panel and encryption sheet show pending, failed or confirmed backup state.
The core emits history/state persistence before delivery ACK effects. Native Central
chat retains each ACK until the corresponding local-write generation is covered by
an acknowledged manifest CAS. Failed local writes block publication and ACKs until
strict restart/recovery. A failed upload retains the gateway's encrypted inbox.
Official sends include an encrypted self-wrap, so a lost `Sent` reply can also be
replayed to the same logical identity on a new installation. Old clients without a
self-wrap remain gateway-compatible but cannot gain this additional sender guarantee.
Gateway retention/availability still bounds pending-message recovery; the protocol
cannot recover data deleted by an unavailable or malicious gateway before backup.

## Restore semantics

Device B downloads the archive from Central; device A need not be online. It verifies
every object's revision, size and digest, then authenticates the chat state/history
with the corresponding archived device key. For the shared active identity it restores
the complete validated Central protocol state, including registration, key cache and
replay-suppression state. Transport ACK counters restart for safe inbox replay.
`Social::restore_archive` merges older identities and newer local files only as history:
their registration, key cache and seen state cannot roll back the authoritative
Central state. It emits no network receipts.

All records in one archive and affected local logs are checked before that import
mutates the social state. Equal message IDs with different content are conflicts.
Complete local logs, including messages outside the UI's 500-line window, are merged
and re-encrypted under the active logical identity's vault key. Only local state/history
effects are emitted; importing an archive sends no receipts or network messages.
Each import's disk effects are applied before the next archive, and startup state
effects are applied before imports so an old startup snapshot cannot overwrite the
restored conversation map. Current history-retention settings remain authoritative.

On native clients a damaged local replica no longer blocks a verified Central
restore. Startup authenticates every remote archive first. If a local import
fails, it checks that replica separately. Only an unreadable index, orphaned
logs or broken encrypted records with a matching authenticated Central snapshot
qualify for repair. Intact archives with conflicting messages, inaccessible
files and local-only first imports still stop startup.

The client stages the replacement in the same private account directory.
Only after Central acknowledges the merged snapshot does it move the original
to `central-<device>.damaged-<uuid>` and install the new active cache.
These backups stay encrypted and local, outside the active history and its
pruning. They may contain unsynced messages and must be removed manually.
Healthy starts create no backups. No script, keychain read or account reset
is involved.

## Personal transport and migration boundary

Personal operations use the native Central bearer session inside the serial account
worker. The render thread neither performs HTTP nor owns the account master key.
One bounded flight and at most 16 queued operations serve contacts, groups, device
registration, key lookup and encrypted delivery. Inbox polling coalesces at two
seconds, membership refreshes every five seconds, and failures back off to thirty
seconds. Queued work can leave between inbox polls. The last frame before
suspension submits ready work and a dirty archive to the account worker.
On return the retry clock includes the time spent in the background.
While Central's `/v1/ws` push socket is live, a push wakes a read at
once and the inbox and membership are still read once a minute, so a socket that
stopped pushing without closing cannot stop chat; the socket is redialled after
two seconds, doubling to a minute while dials keep failing, and starts over only
after a socket stood live for thirty seconds. Definitive session rejection drops
unlocked keys and prevents automatic legacy fallback. Late inbox pages cannot advance a restarted or locked session's
cursor. Uncertain sends retain the exact ciphertext and message ID across retries;
retries leave room for inbox and directory reads.
A message header carries its time, and Central refuses one more than ten minutes off its
own clock. The client takes Central's clock from the `Date` of its answers and writes a
header anew, under the same message ID, when it is more than five minutes old: so neither
a wrong clock nor a line that waited is refused. Central takes one ID once and no second
header for it: a line that may have been taken is dated anew only after the inbox, which
holds its copy, was read to its end (`Social::on_inbox_read`).
Every line not sent is kept in the sealed state (`StoredState.unsent`, at most 200 for 30
days, none with the history off) and goes on after a restart; one said at a table asks
first whether it still goes.
A session starts from the account's copy, which may be older than this computer's folder
or written by another client since. So merging a copy also takes up the lines that waited
there (`Social::merge_unsent`), unless they stand here, were sent, or were removed: both
leave their ID in `seen`.
Local queue saturation keeps a send pending for retry. Locally abandoned sends,
such as a pending message to a group the account has left, release their cached
ciphertext before the next personal send. Active uncertain requests keep theirs.
A terminal refusal releases only that request's ciphertext-cache slot; uncertain
or rate-limited requests keep their exact ciphertext. This prevents rejected sends
from exhausting the bounded retry cache and blocking unrelated future messages.

Central inbox reads are non-destructive, with a separate cursor and at most 50
messages per page. Their cursor never becomes a gateway ACK. Core checks still
verify signatures, pinned devices, original conversation and receiver wrap before
archiving. Already delivered group history may be read after leaving; it creates
no membership or send permission. Native history and age bounds still apply.
The browser/native crypto interoperability test uses both actual implementations.

The gateway still owns game chat, public chat and
moderation, and its own presence of the friends it still knows. Whether a
friend is shown at all, and as away, playing or at a table, is Central's
since 19.11.2026 (`docs/client/contacts.md` §"The contact status"), and so is
which table a friend sits at: game gateways no longer know friendships, so a
client that shares its table (the gateway's `share_table`, no password)
names it with its report, and Central passes it to the friends that are
shown the account in a `table` frame of the push socket (Central's
`central:docs/website/push-socket.md` §"Tables"). A friend's client offers to join it only
at the gateway it is signed in to itself, through the lobby's own join.
A running game also needs `friend_watch` and the gateway's confirmation
that spectators are welcome. A friend may switch to a known gateway after
confirmation. The [friend visit](../protocol/watching.md#watching-a-friend)
asks the seated client to check that viewer against a fresh Central read.
The gateway cannot overwrite Central contacts/groups or acknowledge a personal
send. Gateway registration retries independently, and outstanding game sends are
bounded. Old gateway group deliveries addressed to the current identity can be
archived read-only using gateway pins, with encrypted publication before ACK.

On a missing tag or a refused or conflicting registration, the account
worker can read its authenticated Central profile once. A different valid
tag on that same sign-in reopens chat in the new tag's archive scope. The
client keeps the old archive separate. A game gateway cannot supply this
correction. The profile read can be unavailable without recent authentication.

If Central refuses to register a chat device, the native client asks again every minute,
says why in the window's head (an account without a display name cannot chat at all),
and still reads contacts and groups through the authenticated account session. This uses the
same refresh interval and social push notifications. Friend requests can be
answered while the encrypted inbox stays closed. A contacts read never registers
a device, moves an inbox cursor or grants access to message keys.

Only a refused inbox read ends the session. One message of a page that cannot be read
stands as such in its conversation and ends nothing; a refused read of its sender's keys
is asked again. Contacts and groups are read beside
the inbox, and Central's types refuse a field they do not know, so a newer Central
answers an older build in a shape it cannot read (group administrators did this
in November 2026). When that read is refused and the inbox beside it is served,
the session stands: chat goes on with the contacts read last, the inbox is still
read, contacts are asked for again a minute on, and the client logs a warning
(`social/central/worker.rs`, `Metadata::Unreadable`). Until 27.11.2026 an
account's first group ended its chat on such a build for good, a new sign-in
included.

Existing archived histories and identity records are preserved. This change does
not silently turn old gateway friendships or memberships into Central relationships:
participants request/accept contacts and group invitations in Central. Unread old
queues addressed only to an older gateway device are not migrated by this adapter.
On 2026-11-02 the owner authorized discarding the existing live messages and contact
links at cutover instead of importing them. Their preservation is no longer a
cutover prerequisite. Existing account keys and encrypted archive documents remain
outside that live-data reset. No production deletion was executed by the local PWA
work; startup does not automatically purge legacy records. Migration 35
(`m20261125_000035_drop_old_friends`, owner 25.11.2026) deletes the old
gateway friendships, friend requests and groups with their undelivered group
messages; blocks, devices and table and team messages stay.

Central currently retains at most 5000 sent messages per account and 5000 deliveries
per device, without automatic deletion; full quotas reject new sends. An owner-approved
retention policy and operational capacity planning remain release prerequisites.
Account deletion, recovery UI, decks and replays are outside this transport change.

### Inviting a friend to a table

An invitation is a private message since 0.6.0 (`social/invitation.rs`). A game
gateway keeps no friendships, so its own `POST /social/invites` refuses
everybody whose friends are Central's; only a client without a Central session
still asks it. The message's sealed body carries an attachment of the kind
`table`: the gateway's origin, the table's or draft's id and name, whether the
friend may join, watch or draft, and whether a password is asked for. Central
sees a private message like any other.

- It counts only from a friend, in a chat of the two alone, and for ten minutes
  from when it was written, by the service's clock. After that the line stays
  and nothing can be pressed. A friend's next invitation replaces the one
  before. The gateway is never told of it, and saying no tells nobody.
- Accepting runs the lobby's own join, so the gateway decides who sits down.
- **The password** travels in the body if the inviter's client knows it, because
  they set or typed it in this run (`Lobby::key_of`). The friend's client keeps
  it in memory until the invitation is answered or ten minutes are over. It is
  taken out before the line is shown, written to the history or archived, on both
  sides, and such a line keeps no evidence for a report, which would hold the
  whole body. Where the inviter's client does not know it, the friend is asked.
- **A table at another gateway** is only named. The address is compared and never
  dialled. If that gateway is already in the reader's list, the line's menu leads
  to the list with it marked, and the invitation waits until they are there.
- A client from before 0.6.0 shows the text `Table invitation · <name>`.

## Verification

- Account unit tests: nested unknown preferences, key bounds, duplicate/conflicting
  device records, manifest path/object bounds, hash changes and bounded Busy retries.
- Context tests: exclusive process ownership, stable installation ID, corrupt-ID
  rejection, wrong-password failure, unchanged original vault ciphertext and bounded,
  cancellable handoff of an existing OS guard.
- Core archive tests: complete cross-device history beyond the UI window, deduplication,
  idempotence, authentication failures and no imported protocol state.
- `e2e_central/chat.rs`: real Central HTTP/PostgreSQL objects between two OPAQUE logins,
  revoked first session, 600 encrypted message records, chunk reuse, malformed digest,
  stale manifest refusal, retained known installations and offline-source restoration
  of the same logical identity and protocol state.
- Social regressions: separate persisted personal/game trust and confirmations,
  simultaneous directory fetches, retained cursor isolation, former-group history,
  wrong send receipts, account identity migration and real browser/native ciphertext.
- Bridge regressions: queue bounds, late/locked inbox responses, disconnected worker
  recovery, contacts this build cannot read, session revocation and exclusion of
  gateway personal metadata.
- Native regression: Central deletion cannot dispatch the password to a gateway;
  the bounded snapshot collector refuses incomplete or unexpected local namespaces;
  ACKs wait for the complete corresponding snapshot and survive failed socket sends.

Run the ordinary account/client/core tests plus `cargo dev central integration`.
For coordinated sibling development, use its `--cargo-config target/central-patch.toml`
option; use `cargo clippy --config ...` with the config after the subcommand.

On 2026-11-02, the backend Central revision `24bf90dae9ae0175c6bcd4701bdebd87dd3e19d1` passed the real PostgreSQL 18 Central/Gateway integration, including the personal transport scenario. The focused core social tests (334), native social tests (153), account tests (9), workspace formatting and Clippy for those crates and the integration target passed. This verification used the committed Git dependency, without a local path override. Publish that Central revision before publishing the dependent native revision; these changes do not deploy either service.

The preceding coordinated deployment pinned merged Central main
`2b54a3944150a1aecbc20b94854966d787d31cd5` (Central PR #60).
The hook selects Central and its website from the SDK pin, so it must include the
completed PWA and its generated WASM, not just the earlier backend milestone.
Central published this revision before the dependent native revision. It also
includes the reviewed migration-purpose checks and browser push/logout fixes;
the crypto source and dependency graph remain unchanged from the preceding
PWA pin `f66568b985656eb1677c33c6f6515e107b126c93`.

The beta.9c preparation advances all eight SDK dependencies to merged Central
main `df00faf8d9f434cfa2bf030b99e11edd04b08e25` (PR #61), including its
reproducibly rebuilt browser module. Its dependency migration and renewed
bounded crypto review are documented in `central-login.md`. Existing chat wire
formats, account records and key derivation parameters remain unchanged.

The preceding PWA-inclusive pin passed `cargo dev central integration` against real
PostgreSQL 18.6 (including personal chat and legacy cutover), all five advisory-guard
regressions, and `cargo dev gate shipped-features`. Its lockfile change contains only
the eight Central Git source revisions; no registry package or feature changed.
