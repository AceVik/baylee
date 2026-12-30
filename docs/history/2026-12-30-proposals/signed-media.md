# Updating Baylee artwork independently of the app

Design and threat model, 17 December 2026. The current implementation
uses the [operator workflow](../../dev/media.md) and a single dedicated
Ed25519 key. Thresholds, expiring online metadata and rotation below
describe possible future work. The current catalog signs eight fixed
scene slots, encoded lengths, a revision and a sorted list of opaque
private file digests. The public catalog contains no private names.

## Trust boundaries

The [scenery worker](../../../crates/baylee-client-table/src/vista/loops/download.rs)
uses a fixed host, byte count and SHA-256 per rendition. Signed updates
may advance the compiled inventory. It checks both downloads and cached
bytes before parsing a movie. Network failure leaves the cached version
or the bundled still.

[Table art](../../../crates/baylee-client/src/lobby/advent_table/way/cache.rs) uses
account-scoped encrypted storage and refreshes permission before reuse. The
server supplies an expected digest, which must also be on the client's
independently approved list. This prevents a compromised authority from
authorizing new bytes, but another already approved design could be
misassigned. The server still owns entitlements.
The desktop [decoder process](../../../crates/baylee-client/src/cosmetic_frames.rs)
contains crashes and hangs. It has no additional OS sandbox. The client
reads the poster in its own process. Neither a decoder nor a signature can
prove a file is harmless.

## Further hardening

Keep the application updater and content keys separate. Place only public
verification keys and an initial minimum revision in the audited build.
An offline publisher reviews the finished encodings, obtains their digests
locally, then signs exact, bounded, versioned metadata with
[Ed25519](https://www.rfc-editor.org/rfc/rfc8032.html). No signing service
should blindly approve a digest supplied by the distribution server.

Use the role separation, key rotation, thresholds, expiry and rollback
checks in [The Update Framework](https://theupdateframework.io/docs/metadata/).
Delegate public backgrounds separately from private rewards. Where the
publisher alone is in the threat model, require two of three independently
controlled signing keys for targets, root changes and application releases.
Three keys under the same administrator do not provide that safeguard.
Reproducible builds let observers compare the executable with a reviewed
source revision. They cannot establish that the reviewed code is benign.

Each grant covers the media purpose, opaque design ID, monotonic revision,
device class, codec, container, dimensions, duration, exact byte count and
SHA-256 of the entire served rendition, including its poster. Sign each
final rendition after splitting the operator package. A signature for one
rendition cannot authorize a different file, another slot or an app update.
Constrain all resource limits and allowed origins in the client. Never
accept an arbitrary URL, file path, script or decoder from the document.

## Startup and offline use

1. Play the last verified, compatible cache entry immediately. Without a
   cache, keep the short arrival screen over the initial load and fall back
   to the bundled still on failure.
2. Check a small, signed public revision document once per launch, in the
   background. An ETag saves transfer bytes. It grants no trust. Retain the
   highest verified revision across restarts. Reject expired, rolled back
   or contradictory metadata for new downloads.
3. Pick one rendition per scene after the hardware probe. Fetch the login
   scene first, start the tavern transfer when the login movie is handed
   off, and skip each unchanged digest. Check declared size before reading
   and enforce the bound during the read.
4. Verify the complete file before **any** WebP, AVIF or HEVC parsing.
   Publish validated bytes and metadata atomically. Retain the previous
   valid cache entry on failure. An offline client may play previously
   approved public art while unable to check freshness. A server can
   always withhold new bytes.

## Hidden rewards

Send private signed target metadata only within the existing authenticated
collection or table scope, after the release date and entitlement check.
Do not enumerate private titles, hashes, IDs or future rewards in public
metadata. Always reauthorize a cache hit. Do not equate holding a valid
signature with owning a design. The same check applies to guest views,
fallback renditions, old gateways and previews.

Prepare signatures for existing artwork before enforcing a signed-only
client. Use a staged cutover. Unknown, unsigned or revoked artwork should
get a local placeholder once enforcement is active. Reject downgrades to
an unsigned path. A compromised server that holds the clear originals can
leak them. Keeping unreleased originals offline until publication limits
that exposure.

A receipt identifies an approved file. It cannot grant copyright or
prevent a screenshot. An optional per-design watermark could help recognize
a redistributed design. Keep player identifiers out of media. Retain
sources, licences and human editing history separately.

## Required acceptance tests

- Substitute an altered digest and matching maliciously modified bytes.
  Verify rejection before invoking even the poster parser.
- Reject wrong role, design, codec, audience, duplicate signer, retired key,
  rollback, expiry, partial transfer, oversize and conflicting metadata.
- Exercise trusted key rotation, an interrupted cache promotion and offline
  recovery. Confirm a fresh version changes only the relevant cache entry.
- Test a revoked account with a valid encrypted cache, an unreleased design
  and an unauthorized spectator. Check that public requests disclose no
  private design metadata.
