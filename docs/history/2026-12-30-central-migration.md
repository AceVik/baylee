### Cutover

The cutover is done. The owner decided it on 30.10.2026: in one maintenance
window the official gateway's password accounts were copied into Central's
legacy store, and the gateway's password routes, its mailer and every
password session ended with that release (`docs/protocol.md` §"Accounts are
Baylee Central's (the cutover)"). On 19.11.2026 the rest left the gateway:
the export tool (`baylee-gateway legacy export`) and the column
`account.password_hash`, which migration
`m20261119_000032_drop_account_password` drops. The procedure and the export
document are kept as history in `docs/history/legacy-cutover-2026-11-19.md`.

### Deploying this

Central, gateways and clients change together; old ones are not supported (owner,
06.11.2026, while nobody uses baylee.app yet). `PROTOCOL_VERSION` moved to 38.

1. **The client release.** Publish it first, so the updater finds it. Installed clients
   go on working until step 2. A client already updated cannot sign in until step 2: the
   old Central does not know its request. Keep this gap short.
2. **Central and the gateway, together.** The deploy hook builds the Central revision
   the gateway links, so one deploy does both (baylee-central `docs/operations.md`
   §"Deploying with the gateway"). **`token_keys` must be in `central.json` first:** the
   hook refuses the deploy without it, before it stops anything (baylee-central
   `docs/operations.md` §"The session tokens release"). Set `official_address` there as
   well: nothing enforces it, but without it Central reaches the official gateway by its
   public name, or not at all where that does not lead back to the machine, and
   revocations then arrive by catch-up, within seconds rather than at once. The
   migration ends every native session, so every client signs in again.
3. **Clients update themselves.** The updater goes to GitHub Releases and needs no
   sign-in, and it installs on exit.

**A client from before this release** cannot be made to show "Update required": no
answer from a server changes its fixed text. Central answers it `426` at its first
request, and it shows its own failed sign-in sentence ("Sign-in or restore failed…").
Its updater is unaffected, so the launch that finds the update still runs the old client
and the next is fixed. A client started between steps 1 and 2 never sees this. From this
release on, a client too old says so in its own words (`docs/protocol.md` §"Refusals").

### Deployment handoff to the owner's MacBook

The owner chose on 19 October 2026 to continue production provisioning from the
MacBook, where the SSH identity for `<user>@<server>` is configured. This Windows
review performs no production deployment or live-user migration. Central's
reviewed integration is on public `main` at
`21d7e120120c1e5f5e4bdd2b487519384fabaac6` (registration with beta keys and the
browser listener, 21.10.2026); Baylee pins that exact revision.

Before publishing a client release, implement and review the production account
launcher and database connector. Central currently exposes the isolated
`--dev-accounts-stdin` launcher; putting that development process behind a public
reverse proxy is not a production setup. Preserve live issuer/audience checks,
verified database TLS, least-privilege runtime grants, persisted OPAQUE/bridge
secrets, backup/restore evidence and bounded login/discovery abuse controls.
Provision `https://central.baylee.app`, then deploy the compatible gateway bridge
and perform staging migration/restore checks before any real-account cutover.
See Central's `docs/status.md`, `docs/native-login.md`, `docs/postgresql.md` and
`docs/gateway-registry.md` for the existing boundaries and exact grants.

The native client now reads and writes its private deck library through encrypted
Central objects. A fresh login restores deck heads, card rows and saved versions.
Compatible gateway rows can be imported with their original source identities.
Durable Central replay archives remain planned. The implementation, source
migration boundaries and replay design are recorded in
[the private library plan](proposals/central-private-library-plan.md).

## Follow-up review, 19 October 2026

The full Windows client suite exposed a local vault permission-check bug:
inherited private ACEs may be returned without the `AI` propagation flag. The
check now accepts both Windows representations and either order of the same two
allow entries, while rejecting other SIDs, extra/duplicate entries, changed
rights and missing entries. Owner and reparse-point checks remain mandatory.
The actual create/reopen/password-change flows and corruption refusal now pass.
References: [Security Descriptor String Format](https://learn.microsoft.com/en-us/windows/win32/secauthz/security-descriptor-string-format),
[ACE Strings](https://learn.microsoft.com/en-us/windows/win32/secauthz/ace-strings).

Rust 1.99's alignment lint also flags existing SSE2 `loadu`/`storeu` pointer
casts, whose documented contract explicitly permits unaligned addresses. The
exception is scoped to those branches; no new unsafe or assembly was added.
Other portability fixes keep Unix-only test helpers and intentional non-Unix
error stubs correctly scoped. No cryptographic parameter was weakened.

The shared gateway test helper now binds loopback, removes inherited live bridge
and mailer configuration, and owns the process before readiness polling so a
startup failure also tears it down. Central end-to-end cleanup requires an actual
connection-refused result for both listeners; a timeout does not count. Its
five-second probe allows Windows' observed roughly two-second refusal delay.

The Linux keyring chain initially blocked the dependency check because
`zbus_names`, `zvariant` and `zvariant_derive` were unmaintained
(RUSTSEC-2026-0371/0370/0372). The shared `baylee-keyring` adapter now removes that
chain and uses the system libsecret provider through safe Rust APIs. Its isolated
Linux fixture verifies compatibility with old entries, round trips and refusal
of ambiguous matches; see [native credential storage](native-credential-store.md).
The final graph passes the advisory check with the existing, separately recorded
`ruzstd` and `ttf-parser` exceptions in `deny.toml`; no new advisory suppression
was added. Central's separate graph is checked independently.

The broader workspace run completed in package groups after its first temporary
PostgreSQL filesystem filled. Fourteen failures in three test targets were
reproduced and fixed: Windows drive/verbatim prefixes in the private-output
fence, platform-neutral generated-card paths, Node worker loading, isolated CLI
temporary directories, and a seat socket dropping TCP before its closing
handshake. The socket now drains only during a one-second deadline, with byte
and message limits, without forwarding any further input to the engine. This
follows the closing sequence in [RFC 6455, section 7.1.2](https://www.rfc-editor.org/rfc/rfc6455#section-7.1.2).
The regression also withholds the peer's closing reply and verifies that the
server still terminates the connection.

Targeted reruns passed all 258 developer-tool tests, 34 CLI tests and both real
gateway frame/rate tests; their temporary PostgreSQL container/listener was
removed. The web admin's shadowed translation name was corrected, and all 276
web tests, type checks, strict lint and production build passed. A Unix-only
vault migration test now imports its filesystem trait explicitly; its Linux
verification belongs to CI. These results do not claim a production rollout or
an independent security audit.

