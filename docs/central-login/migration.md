# Moving an account and restoring its data

[Documentation](../README.md) › [Central sign-in](../central-login.md)

**What this is.** How an imported account keeps its identity and how a
device restores data. **For** account and migration developers.

**In short.** Discover the account at Central. Keep the existing gateway
identity when linking it. Restore only data that passes the client's
checks. A move interrupted by terms or sign-out must be safe to resume.

## Legacy migration

Central signs in accounts imported from the official gateway. Its
legacy store holds the old account identity, password verifier, terms,
restrictions and source snapshot. It carries no address, session or
chat key. The announced migration window ends on 30 June 2027, Berlin
time. Central enforces the deadline set by the operator. Reads stop at
the deadline even if the sweep has not yet deleted the rows.

Only an explicit Central discovery response (`Legacy`) permits the legacy
sign-in, and the password goes to Central alone: `LegacyLogin` with the name
and the password, over the verified-TLS transport of every Central request
(in development, to the explicit loopback Central the client was given). It
is sent exactly once. Network failures, wrong passwords and refusals never
permit another destination, and no client sends a password to a gateway.
Central checks the password against the stored hash, a ban and a forced
change, and reserves the account's immutable Central identity under its name
and tag; the answer carries the enrollment ticket and the stored snapshot.
Enrollment and the OPAQUE sign-in that follows derive from the password on the
device, and it is dropped when the sign-in returns: it only ever unwraps the
master key.

The snapshot contains preferences, owned decks and deck version history. The
client encrypts and enrolls it, logs in through OPAQUE, downloads/decrypts it
and validates the schema before confirming restore. `LegacyLink`, with the
source digest the restored document holds, then closes the move at Central
and deletes the account's row from the legacy store; a digest that is not the
stored one fetches the stored snapshot again (`LegacyExport`) and restores it
first. Interrupted enrollment resumes at the next sign-in; already-committed
enrollment cannot be overwritten by another legacy sign-in, and a closed move
is never reopened. Once Central confirms the move closed, future sign-ins have
nothing to resume.

Export and link wait for Central's terms in force, as the gateway tickets
before them did. A sign-in that finds them unaccepted therefore succeeds with
the move held, and holds no password for it; the client shows those terms,
and their acceptance finishes the move before any gateway admission
(`docs/protocol/accounts.md` §"Terms of use"). A move that fails then ends
the Central sign-in, as at sign-in; the next one resumes it.

The gateway keeps the account: its id, game data, replays, statistics and
friends. Central names the legacy account to the official gateway's bridge,
with an admission, only once its move is closed; the first such admission
fixes the link (`central_account_link`), makes the account Central-only and
ends its old sessions in one transaction (`baylee_db::central::adopt`), and
lobby and chat sockets are asked to reconnect. A link is immutable, and a
Central identity is linked to one account; the same admission again changes
nothing. An oversized staged move includes Central's signed digest of the
verified original. The official gateway compares that digest to the complete
source it holds under its mutation barrier before fixing a new link. The
gateway holds no password hash: the column is gone (§"Cutover"),
and the migrations do not step back past its drop while an account that is
neither a guest nor Central's is left, since the older schema holds such an
account to a password it no longer has.
This cannot erase old backups, which still need the operator's documented
retention policy. Original gameplay data and identifiers remain at the
gateway; this integration does not relocate replay blobs or uploaded images.
Native chat keys and complete retained private history are backed up in the
client-encrypted Central account archive and restored without the source
device. The sole active account session resumes the account-derived personal chat
identity. The official gateway's two addresses share an archive. Other
gateways remain separate. Sign-in drops the password without scanning local
vaults. Chat restores only the authenticated account archive and its encrypted
local cache (see [password vault](../accounts/password-vault.md)).
Synchronization is asynchronous; delivery acknowledgements wait for a
confirmed backup, so a new installation can replay outstanding messages. See
[encrypted chat synchronization](../accounts/central-chat-sync.md) for the
manifest protocol, recovery checks and remaining limits.

The first snapshot format permits 192 KiB and 2,048 source rows. A complete
operator-staged legacy deck export above 192 KiB and up to 8 MiB uses a small
enrollment manifest. After native sign-in, restore and terms acceptance the
client reads consecutive 64 KiB pages, verifies their original digest against
the manifest, and transfers the full authored history to the encrypted
operational library. Central verifies the published object inventory and root
revision before closing the move. A changed gateway source causes the
admission to fail before the link is written. Previously linked accounts
import their retained gateway decks through their existing authenticated
account. The historical export procedure and credential availability limits
are described below.

## Cutover

The official gateway links an imported account at its first admission
and keeps its game data. It refuses a banned account or one still
marked for a forced password change.

If a gateway's accounts never went to Central's store, run the export from a build up to
commit `5658da1f0` before it takes a build with migration 32, which destroys
the hashes. See the [export procedure](../history/legacy-cutover-2026-11-19.md).

## Settings and synchronization

The restored preference document replaces device defaults only after validation.
It is then written encrypted to Central, with compare-and-swap revisions and a
three-way merge for independent preference edits. Conflicting edits to the same
value are refused. Failed preference writes retain a separate
`preferences-unsynced.json` recovery copy in the settings directory. Gateway
session attachment does not reload the old gateway's preferences over Central's
copy. Guest tokens, monitor placement and other device-only configuration are
excluded from the central document.
The merge base tracks values submitted by the open settings form separately
from the latest remote document, so a later unrelated edit cannot revert an
earlier remote merge.

Central credentials and master keys live on a bounded serial worker. Account
sign-out drops the handles and asks the worker to revoke its central session.
The user may also leave a gateway while retaining central sign-in: Switch
gateway, in the header or in Settings, ends the gateway's session as signing
out does (`clicks::end_the_session`, the one way out of a session), a guest
being asked first because that is its end, and returns to the account's list.
There is one active Central session per account. A successful replacement login
atomically revokes the previous Central session, and Central tells the gateway
that held it; a failed login does not sign out the current device. How a gateway
checks a session, and how an end reaches it, is [gateway sessions](gateways.md#sessions). A seat capability is
bound to the session that minted it and cannot inherit the new device's
authorization when that device reclaims the seat.

Registered gateways use distinct redemption and heartbeat credentials. Operator
approval of the claimed origin is a separate database privilege; an ordinary
service or gateway owner cannot approve itself. The gateway publishes its
compiled version and configured website every 30 seconds. Directory metadata
is display data and never a destination for passwords. Foreign Central users
receive a gateway-local projection identified only by their immutable Central
UUID. A matching local username/e-mail never links accounts. At each sign-in
the projection takes the display name and tag the account has at Central
(`GatewayProfile`), so a player is the same `name#tag` here as on the website;
a name this gateway's rule refuses, or a tag another local account holds, keeps
the local value. New gameplay
projections follow `BAYLEE_REGISTRATION`; existing users and explicitly named
gateway admins remain subject to local bans and forced-reset policy.

Gateway admin SSO exchanges a purpose-bound Admin ticket at
`/auth/central/admin` for a separate local bearer. That bearer works on the
loopback admin listener, whose browser/header restrictions still apply, and on
the smaller set of `/manage/…` routes the game client asks
(`docs/protocol/orders.md` §"Administration from the client"). On the official
gateway Central's own administrators get such a token, and it opens `/manage/…`
only: the official gateway's console takes none. Every admin request checks both
the active Central session and current gateway admin membership. Removing a
member invalidates existing admin bearers. The audit actor is the Central UUID,
not an asserted header. The operator bootstrap token remains a separate
administrative route; neither mode receives a Central account session token. The
gateway-owning account must also be explicitly listed as an admin if it needs
SSO administration.
