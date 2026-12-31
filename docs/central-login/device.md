# Signing in with this device

The installed client offers device sign-in only where the system can
protect a key and the configured Central understands device sign-in. See
[the lobby](../client-lobby.md#device-sign-in) for the controls and
[native credential
storage](../accounts/native-credential-store.md#device-sign-in) for the
record. The browser has its own sign-in.

## Enrolment and restore

The account worker asks Central for the account's devices. Only a
password sign-in can lead to the first offer. A device sign-in, a
pairing and a later proof of the password do not count as one.

On Turn on, the worker creates a fresh secret, seals it and asks for one
local unlock. Only a seal that opened is enrolled: a cancelled prompt
leaves no device at Central, which would write to the account's e-mail
address about it. The worker then enrols the public key with the
system's name. If the answer is lost, it asks once more with the same
public key, which Central recognises. It borrows the master key inside
`Session::lend_master_key` to wrap it. If the record cannot be written,
the worker asks Central to remove the device and forgets the local seal.

On Sign in, the record must still match the selected name and device
at the configured origin. A challenge alone grants nothing. The SDK
verifies the device exchange, the record checks the account and key
epoch, and `Account::restore` reads and confirms the same encrypted
document as after a password sign-in. The serial worker starts only
after restore. An answer to a closed form cannot open the next one.

The device takes the one native session. Signing out leaves the record.
Removing the device at Central or changing the password ends its use.
A failed connection, lockout or cancellation leaves the record alone.
Before the twelve-hour limit, a player can sign in again on the same
worker. The gateway gets a fresh admission through the existing
[bearer and seat recovery](gateways.md#account-bound-game-recovery)
path. Another login taking the session is not a request to take it back.

## When Central needs the password

The account worker keeps the operation on its stack. A request for
proof opens one password field over the current screen. It takes a paste,
as from a password manager. Cancellation
drops the answer channel. `Session::prove_password` uses the session
and endpoint already in hand. A wrong password leaves them as they
were. After a lost answer the worker checks whether the bearer still
works before another attempt. The client never saves this password.

An administration read can ask for proof in its JSON answer. Either
step of a change can ask for it too. After proof the worker starts the
change at Permit again, even if Carry was the step refused. Gateway
administrator tokens, acts and orders, gateway registration and its
administrators, administrator views of another table and device
enrolment can all ask for proof. The worker asks again once for the
original operation. It discards the old push connection and refreshes
the gateway bearer after Central replaces the session bearer.

Reading e-mail status needs no password. Changing or confirming an
address, sending a new code and cancelling a change do. Export,
account deletion and changing the password also require the password.
The website's own account forms run in the browser.

## Release and tests

`DEVICE_SIGN_IN` in
[`security.rs`](../../crates/baylee-client/src/lobby/central/program/security.rs)
controls the native offer, sign-in and management together. The
release waits for approval of the privacy wording. Windows Hello has
a separate hardware check. An automated launch never asks the system
to unlock anything. The software sealer is for development fixtures
alone. `cargo dev central integration --sign-in-only` exercises migration,
device restore, a fresh password proof, renewal and revocation against
an isolated Central and PostgreSQL. It runs without a ranked engine.
