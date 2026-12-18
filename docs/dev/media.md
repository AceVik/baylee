# Publishing signed media

## Does this change need a new client?

First ship a client that understands the catalog and contains the dedicated
[public key](../../crates/baylee-media/media-public.hex). Older clients and
builds with a blank key cannot learn this trust root from the network. After
that first rollout, use the following decision table.

| Change | Client release | Publication path |
| --- | --- | --- |
| New or replacement sleeve or playmat in an existing format | No | Approve the final rendition digests in a new catalog, then make the exact files available to eligible accounts through Central. |
| New login or gateway selection animation | No | Replace the public `world` movies and publish a new catalog. |
| New lobby animation | No | Replace the public `tavern` movies and publish a new catalog. |
| Different first frame for a fresh offline installation | Yes | Update the matching embedded PNG and ship the client. |
| New decoder, unsupported layout, catalog format or verification key | Yes | Coordinate the client change and the migration before switching content. |
| Scryfall images or player avatars | Outside this catalog | Validate the external format, size and decoding limits separately. Never add their digests as Baylee artwork. |

Routine media changes require no app tag, version bump, PGO run or manual
signing. A push to `main` can still run ordinary CI. The media workflow builds
its own tools and signs a catalog containing the revision and hashes. The
client verifies the catalog and the complete selected file before decoding.
Copying a file onto a server or attaching an individual signature alone
cannot make it eligible.

### Private sleeves and playmats

1. Review the final encoded output from a trusted source. Keep images,
   videos, previews and private import packages out of Git and public CI
   artifacts. For animated artwork hash each complete served WebP, including
   its poster and either the AVIF (`BAV1`) or HEVC (`BHVC`) chunk. Hashing
   the original video, a combined import package or the poster alone is
   insufficient. For a static item hash the complete served still.
2. Add every rendition digest to [the approval list](../../media/approved.sha256),
   preserving other valid entries. Increment [the revision](../../media/revision)
   once for the whole change. Follow the preparation and publication steps
   below. Verify the signed catalog **before** exposing the item in Central.
3. Use Central's import and entitlement workflow to serve exactly those bytes
   under the intended ownership and time restrictions. A digest authorizes
   content only. The client must still check access on cache hits. Verify a
   permitted and a denied account, collection previews and the game table.
   Keep earlier digests while Central can still serve the corresponding art.
   An unapproved rendition stays hidden even for its owner.

### Public login and lobby movies

1. In [loops](../../crates/baylee-client-table/src/vista/loops) replace the
   four matching files for the changed scene. Keep desktop `world.avif`
   and `world.mp4` (HEVC) at 3840 × 2160, 60 fps, and `world-mobile.avif`
   and `world-mobile.mp4` at 1280 × 720, 30 fps. Use `tavern` in place of
   `world` for the lobby. Review matching framing, first frame and loop seam.
   Each movie is limited to 32 MiB. The build hashes all eight fixed slots.
2. Increment the same media revision. Publish and verify the catalog and
   movies through the workflow below. Check both scenes on a cold and a warm
   cache. Public movies use GitHub. Central serves the private artwork.
3. The native client checks for a newer catalog once per launch. It selects
   hardware AV1 first, then hardware HEVC, otherwise software AV1. It fetches
   one rendition per scene, login before lobby on a cold cache. An already
   playing verified movie stays on screen. Its replacement downloads in the
   background and becomes visible on the next launch. An offline client can
   play a verified cached movie. An empty offline cache falls back to
   [baylees-world.png](../../crates/baylee-client/assets/scenes/baylees-world.png)
   or [tavern-lobby.png](../../crates/baylee-client/assets/scenes/tavern-lobby.png).
   Changing the online movie leaves these built-in images unchanged.

See [client playback](../client.md#animated-event-sleeves-and-playmats)
for platform limits. Mobile and browser clients currently display the
poster for private animated artwork. Browser scenery uses stills.

## Initial inventory

Revision 1 lists [85 approved private renditions](../../media/approved.sha256).
On 17 December 2026 the owner confirmed the originals in Central. A read-only
check matched the size and SHA-256 of all 81 files in the Advent and Ranked
catalogs against their stored metadata. The other four digests came from
approved local files.

Central controls access and serves the files. Only their digests belong in
the repository and public catalog. Clients reject unlisted artwork even for
its owner. For future releases, approve the final encodings before import.
Treat any unexpected difference in Central as a reason to investigate
before signing.

## Enroll the key once

1. In `AceVik/baylee`, create the [GitHub environment](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments)
   `media`. Under **Selected branches and tags**, allow only the branch `main`.
   Protect `main`. Allow Actions to create and fast-forward `media-v1`. Block
   deletion and force pushes.
2. Keep the Ed25519 media key separate from client and server signing keys.
   Never reuse `server-signing.key` or copy the media seed to Central.
   On the owner's Mac use iTerm2, a reviewed checkout and an authenticated
   GitHub CLI with environment secret permissions. Pause screen sharing and
   clipboard managers. Other local apps can read the clipboard.

   ```sh
   gh auth status --hostname github.com
   cargo build --locked --profile tools -p baylee-media --features operator --bin media-key
   target/tools/media-key
   gh secret list --repo AceVik/baylee --env media
   ```

3. Press Enter to generate the pair. The terminal shows only the public key.
   Within 90 seconds, save the clipboard value as the password of
   a Bitwarden login named `Baylee media signing`. Press Enter, paste the
   saved value into the hidden prompt, confirm upload with `JA` and clear the clipboard.
   The tool verifies the backup and sets `BAYLEE_MEDIA_SIGNING_KEY` in `media`.
   If upload fails and the secret is absent, rerun with the same backup.
4. Review and commit [the public key](../../crates/baylee-media/media-public.hex).
   Rebuild tools and clients. Builds with a blank key skip signed updates.

## Prepare and check a revision

Hash the complete file Central serves, including embedded animation, with
`shasum -a 256 /path/to/asset.webp`. Keep `media/approved.sha256` sorted and
unique, one lowercase 64-digit SHA-256 per line. Review public desktop and
mobile AVIF/MP4 pairs in [loops](../../crates/baylee-client-table/src/vista/loops).
Increase [`media/revision`](../../media/revision) alongside any content change.

Run from the repository root with `origin` pointing to `AceVik/baylee`.
Each `prepare` needs a new directory. Rebuild after changing any input.

```sh
cargo test --locked -p baylee-media --features operator
cargo build --locked --profile tools -p baylee-media --features operator --bin media-publish --bin media-deploy
target/tools/media-publish prepare target/media-preview
target/tools/media-deploy
```

`media-deploy` checks `origin/media-v1` without publishing. First or newer
revisions return `publish=true`, identical ones `publish=false`. Older or
conflicting revisions fail.

For optional local signing, pipe the 64 hex digits from an unlocked
[Bitwarden CLI](https://bitwarden.com/help/cli/) session. Never put the seed
in arguments, files, Cargo's environment or logs. Unix requires a pipe.

```sh
bw get password "Baylee media signing" | target/tools/media-publish sign-local target/media-preview
target/tools/media-publish check target/media-preview
```

## Publish and verify

The [media workflow](../../.github/workflows/media.yml) runs on pushes to
`main` changing the revision, approval list or source movies. An application
tag or key-only change does not trigger it. A manual run **publishes**.

```sh
gh workflow run media.yml --repo AceVik/baylee --ref main
gh run list --repo AceVik/baylee --workflow media.yml --branch main --limit 3
```

The build checks the previous signed catalog. Only `media-publish sign`
receives the seed. A separate job publishes `catalog.bin` and eight public
movies to `media-v1`, retaining older URLs. Retry conflicts from current `main`.

Before releasing the client, use tools built from the published commit.
Expect `publish=false` and a successful signature and content check.

```sh
target/tools/media-deploy
target/tools/media-publish prepare target/media-live
curl --fail --silent --show-error --max-filesize 300K --output target/media-live/catalog.bin https://raw.githubusercontent.com/AceVik/baylee/media-v1/catalog.bin
target/tools/media-publish check target/media-live
```

This checks the live catalog against local movies. Also test a fresh client
cache, an offline restart and an entitled account with older and new artwork.

## Recovery

Restore known-good content with a **higher revision**. Clients enforce a
compiled minimum and check once per launch. Offline approvals can persist.

Only one public key is trusted. A new seed alone breaks signing. A new public
key alone breaks verification of the existing branch. On loss or compromise,
pause publication and coordinate client and publisher changes before rotation.
