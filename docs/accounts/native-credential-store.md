# Native credential storage

[Documentation](../README.md) › Accounts

**What this is.** The device sign-in design and the desktop keyring. **For**
developers working on local credentials.

**In short.** Keep device records local. Use the configured Central address
and ask the person before unlocking. A device unlock cannot replace a fresh
password check. See also [the local chat vault](password-vault.md).

## Device sign-in

`baylee-quick` owns the device seal and the local record for Central.
The [account worker](../central-login/device.md) draws 32 random
bytes S, seals them locally and enrols the public key. Central returns a
device id and its own random 32 bytes H. The worker tests one unlock
before publishing a record. If that fails it undoes the enrolment. A later sign-in
starts only with the person's request. Poll the request without waiting
and drop it to cancel. A device sign-in gives no fresh password proof.

The device signing seed is HKDF-SHA256 with S as input, no salt and
`baylee/quick/ed25519/v1` as info. The 32-byte wrapping key uses S as input,
H as salt and `baylee/quick/master/v1` as info. Only the device public key,
the device id and a signature are needed for the challenge exchange. Keep
the signing seed, S and the master key local. Wipe H and S after restoration.
Neither the password nor a session is stored here.

The Ed25519 login statement, in order, is the ASCII string
`baylee/quick/login/v1`, one zero byte, the UTF-8 byte length of Central's
canonical origin as a big-endian u16, those origin bytes, the 16 account
bytes, the 16 device bytes and the 32 challenge bytes. Both UUIDs use
network order. There is no trailing slash on the origin. Use the configured
Central origin, never an address from a record or gateway. The two
[vectors](../../crates/baylee-quick/src/record/tests.rs) pin the message,
public key and signature for Central's verifier. Central must issue a
single-use nonce good for 60 seconds and return H only after verification.

Each record starts with `BAYQUK01`, the origin, the account, the vault
epoch (big-endian u64), the sign-in name, the device id and the platform
blob. Text and blob fields each start with a big-endian u16 byte count.
The limits are 512 bytes per UTF-8 string and 8,192 bytes for the seal.
These header bytes are the associated data for XChaCha20-Poly1305. A
fresh 24-byte nonce and the 48-byte wrapped master key with tag follow.
Parsing alone authenticates nothing. Check the binding against the selected
account and Central's epoch when opening. The locked `quick` folder holds
four account slots. The lock spans selection, the system's prompt and
the decision to keep, publish or remove the record. A private marker
named for the account remembers that the lobby offered the switch.
It contains no sign-in material. Updates sync a fresh file before atomic replacement.
Modes are 0700 and 0600 on Unix. Windows uses the vault's user and system
ACL policy. Android keeps the folder under `getNoBackupFilesDir()`.

* macOS keeps the Secure Enclave representation in the record. Touch ID
  authorizes one P-256 exchange under `biometryCurrentSet`. No Keychain
  entry outlives removal of the file.
* Android 11 or later uses a biometric-only RSA-2048 Keystore key, with
  StrongBox where possible. The prompt must return the same decrypting
  cipher. The system handles retries. Enrolment changes invalidate the key.
* Windows Hello stays disabled pending a real TPM and prompt check. It
  must attest the key and sign the same challenge identically twice.
  Hello also accepts the PIN. Linux fingerprint verification releases no
  key. The browser has no native seal.

Keep the record on cancellation, lockout, temporary failure or sign-out.
On invalidation, removal or a definitive Central refusal remove it and
forget its platform key. An explicit turn-off must also revoke at Central.
Use `dev-software` only for tests. Its handles die with the test instance.

## Desktop keyring

`baylee-keyring` is the shared adapter used by the temporary desktop chat cleanup and
the language-model seat. Normal account chat storage uses Central's encrypted
archive; this adapter does not change that design or introduce another copy of
the account password.

Windows keeps `windows-native-keyring-store` 1.1.0 and macOS keeps
`apple-native-keyring-store` 1.0.3 through `keyring-core` 1.1.1, with the same
provider defaults and credential names as before. The adapter builds entries
from its own provider instance rather than replacing a process-global store.

Linux uses the safe Rust API of GNOME `libsecret` 0.9.0 with GLib 0.22.11. The
former keyring 4.2 default Linux provider pulled in the retired standalone
zvariant/zbus_names graph (RUSTSEC-2026-0370, -0371 and -0372). Those dependencies
are removed, not suppressed in `deny.toml`.

| Platform | Direct provider dependencies | Library boundary |
| --- | --- | --- |
| Windows | keyring-core 1.1.1, windows-native-keyring-store 1.1.0 | Native Credential Manager, unchanged defaults |
| macOS | keyring-core 1.1.1, apple-native-keyring-store 1.0.3 (`keychain`) | Native Keychain, unchanged defaults |
| Linux | libsecret 0.9.0, GLib 0.22.11; existing futures-util and zeroize | libsecret-sys 0.9.0 and gio/GLib 0.22 safe bindings over system libraries |

Each Linux operation opens its own Secret Service connection and requires the
protocol's encrypted `dh-ietf1024-sha256-aes128-cbc-pkcs7` session before any
secret transfer. The platform library supplies cryptography and randomness;
there is no application cryptography or plaintext-session fallback here. This
is the desktop Secret Service protocol, not the network account protocol or a
substitute for TLS. Local OS/session-bus protections remain part of its trust
boundary.

Compatibility and failure behavior:

- Lookups use the existing exact `service` and `username` attributes across
  collections. No additional schema-name, application-ID or target restriction
  hides older entries. New entries use the provider's default collection.
- One match is read, updated or removed. Multiple matches fail closed and are
  never arbitrarily selected or bulk deleted. A presence check reads metadata
  without requesting the secret.
- Every Linux operation has one 30-second deadline, including unlocking prompts.
  Timeout cancels the local request; a write's remote outcome can still be
  indeterminate, so callers must not interpret timeout as proof of no mutation.
- Errors are fixed redacted messages. Provider payloads and invalid secret bytes
  are never included in diagnostics. Temporary decoded Linux secret bytes use
  `Zeroizing`; the caller must protect the returned string.
- Missing/unavailable providers do not trigger an automatic file fallback.

The Linux build needs `libsecret-1-dev`; Debian/Ubuntu installations need
`libsecret-1-0` and a desktop Secret Service provider for credential operations.
The client packages declare the library dependency. GNOME libsecret is a
dynamically linked system library under LGPL-2.1-or-later; its Rust bindings are
MIT licensed. The system package supplies the native library's notices/source
offer; it is not statically copied into Baylee.

`cargo dev keyring-linux` creates a separate D-Bus session, temporary HOME
and data/runtime directories, and an owned GNOME Keyring process. It checks
legacy attribute discovery, Unicode/update/delete, no-secret presence lookup,
and refusal to read/overwrite/delete ambiguous matches. It never accesses the
user's session bus or keyring. The normal unit suite performs no OS-store I/O;
the real fixture test is ignored unless explicitly selected by this script.
CI runs the fixture on Linux in test partition 1 and always cleans up its daemon
and temporary files.

Reviewed primary sources:

- [libsecret Rust API](https://docs.rs/libsecret/0.9.0/libsecret/)
- [GNOME libsecret](https://gitlab.gnome.org/GNOME/libsecret)
- [Native DH randomness](https://github.com/GNOME/libsecret/blob/master/egg/egg-dh-libgcrypt.c)
- [Secret Service encryption protocol](https://specifications.freedesktop.org/secret-service/latest/ch07s03.html)
- [zvariant maintenance advisory](https://rustsec.org/advisories/RUSTSEC-2026-0370.html)
