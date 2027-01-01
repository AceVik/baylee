# Publishing signed media

[Documentation](../README.md) › Working here

**What this is.** How to approve, sign and publish artwork and films.
**For** maintainers preparing a media update or a public recording.

**In short.** A compatible change needs a signed catalog revision.
Check the exact files the client will receive. Keep private artwork in
Central and commit only reviewed digests. Upload plane files before
merging. For screenshots and films,
start with [pictures for publication](#pictures-for-publication).

## Does this change need a new client?

First ship a client that understands the catalog and contains the dedicated
[public key](../../crates/baylee-media/media-public.hex). Older clients and
builds with a blank key cannot learn this trust root from the network. After
that first rollout, use the following decision table.

| Change | How to ship it |
| --- | --- |
| Sleeve or playmat in a supported format | Approve the final rendition digests in a new catalog. Serve those files through Central to eligible accounts. |
| Login or gateway selection | Replace the public `world` movies and publish a new catalog. |
| Lobby | Replace the public `tavern` movies and publish a new catalog. |
| Plane in the same six formats | [Stage the public files](#public-planechase-worlds) before publishing the new inventory. Clients from 0.6.0, which read catalog v2, show it. |
| Chat sticker | [Stage the AVIF](#chat-stickers) and publish its entry in catalog v3. |
| First frame on a fresh offline installation | Update the embedded PNG and ship a client. |
| Decoder, unsupported layout, catalog format or verification key | Plan the migration and ship client support before switching content. |
| Scryfall images and avatars | Check format, size and decoding limits separately. Keep them out of the catalog. |

Routine media changes require no app tag, version bump, PGO run or manual
signing. A push to `main` can still run ordinary CI. The media workflow builds
its own tools and signs a catalog containing the revision and hashes. The
client verifies the catalog and the complete selected file before decoding.
Copying a file onto a server or attaching an individual signature alone
cannot make it eligible.

### Public Planechase worlds

Each plane has two sizes. Each size has a single-image AVIF for the
poster and fallback, an AVIF sequence for AV1 and a video-only HEVC
`hvc1` MP4. All films have 144 frames at 24 fps. See the
[recipe and prompts](../../art/baylee/planes/README.md) and
[byte counts](../../art/baylee/planes/sizes.md).

Aim for 2–3 MB of AV1 on desktop and 0.6–1 MB on phones. The
[client contract](#client-contract-for-the-first-rollout) gives the hard
limits in bytes.

#### Set up each play site once

The [page](../../scripts/server/play-app.caddy) and the
[gateway page](../../scripts/server/play.caddy) serve
`/play/assets/planes/<sha256>.avif` and `.mp4` from
`/opt/baylee/media/assets/planes/`. This tree survives the replacement of
`web/play`. Use a directory writable only by the publisher and readable by
Caddy. Install the matching site blocks, validate and reload
[as for a page release](../releasing/deploy.md#when-a-release-changes-the-pages-site-block).
The browser uses its own origin. The native client and publication check
use `https://play.baylee.app`. Both transports refuse redirects. An
operator who omits the files leaves that page with its ordinary table.

#### Prepare and upload

1. For a new set of encodes, follow the recipe through `cargo tools planes pack`.
   Review the artwork, motion, first frames, cuts and sizes. The pack contains
   `planes.tsv`, `sizes.md` and a flat `public/` directory. Only the table
   and size report go into Git. For an already reviewed pack start at step 3.
2. Replace [the plane table](../../media/planes.tsv) and the size report.
   Raise [the revision](../../media/revision) once. Leave the private
   approval list alone. Each row, sorted by Oracle ID, holds the ID,
   six lowercase SHA-256 digests, six decimal byte lengths in the same
   order and the English card name. Order by desktop then small, and within
   each size by poster, AV1, HEVC. The catalog accepts at most 128 planes.
3. Check the directory against this checkout. Below, `PACK` means the
   pack directory and `PLAY_HOST` the operator's upload destination.
   Copy only the contents of `public/` to each site. Preserve old files
   so cached catalogs keep working. Never upload originals or job records.

   ```sh
   cargo tools planes check PACK/public
   rsync -rt --checksum PACK/public/ PLAY_HOST:/opt/baylee/media/assets/planes/
   cargo tools planes online
   ```

4. Both checks require all 240 files. Each checks byte length and SHA-256
   before the client's parsers see any bytes. The online check requests the
   files at their final public URLs. Check a gateway mirror locally with
   `cargo tools planes check /opt/baylee/media/assets/planes`.
5. Run the revision checks below. Merge only after the upload passes.
   Verify both published inventories and repeat `cargo tools planes online`.
   Test cold and warm caches, offline restart, Low and a phone at the table.

#### Client contract for the first rollout

Use `baylee_media::PLANE_CATALOG` (`catalog-v2.bin`) for the current
inventory and a separate prior cache name. Keep the existing signature
and revision checks. Use `catalog().plane(oracle)` after loading the saved
or refreshed catalog. The reviewed table is compiled into the release
floor. A verified newer catalog can replace a painting without a client
release. Do not use the private `approved` list or a second compiled TSV
lookup for planes.

Request only the face-up plane. Use the poster first and at most one
film at the same size. Low uses only `SmallPoster`, including on a desktop.
Phones use the small slots. Phones and the browser require hardware
decoding for motion. Prefer hardware AV1, then hardware HEVC. Native
desktop can fall back to software AV1.

| `Rendition` in wire order | Exact pixels | Maximum bytes |
| --- | --- | ---: |
| `Poster` | 1920 × 1080 | 400,000 |
| `Av1` | 1920 × 1080 | 4,000,000 |
| `Hevc` | 1920 × 1080 | 5,000,000 |
| `SmallPoster` | 1280 × 720 | 150,000 |
| `SmallAv1` | 1280 × 720 | 1,000,000 |
| `SmallHevc` | 1280 × 720 | 1,500,000 |

For `file = plane.file(slot)`, fetch `{PLANE_PATH}/{slot.file_name(file)}`
on the page's own origin. Prefix `PLANE_ORIGIN` on native. Refuse redirects.
Require `1..=slot.limit()` for `file.length` and bound every read by that
signed length. Verify exact length and SHA-256 on cache hits and downloads
before parsing (`file.matches(bytes)` or the page's asynchronous SHA-256).

Use `slot.dimensions()` for the exact decoded width and height. Set
`Bounds` to the slot byte limit, width for `max_side`, width times height
for `pixel_limit` and `None` for `exact_side` (square only). Set
`max_samples` to 144 and `max_duration_ms` to 6,000. Require one opaque
AVIF image for a poster. A movie has one colour track, no sound or
alpha, 144 samples of 1/24 second, six seconds total. All six slots use
limited-range BT.709, 8-bit 4:2:0 and the same uncropped 16∶9 framing.
Use identical texture coordinates for the poster and frame zero. A failed
movie leaves the verified poster in place. A failed poster leaves the
ordinary table.

In `baylee-client-table`, remove the `build.rs` copy of the TSV and the
column lookup in `media.rs`. Change `CURRENT` and `PRIOR` there and the
intercepted URL and storage name in `baylee-tools/src/web/keep.rs`
together. Change only the plane URLs in `media/native.rs` and
`media/page.rs`. Pass the selected size through `plane_still` and
`poster`, including the browser bitmap and canvas. In
`planeworld/pictures.rs` remove the `warm` pass and its caller. Pass the
size from the graphics setting and decoder choice into `Movie::read`
in `vista/loops/plane.rs` for the exact track check.

### Chat stickers

The [sticker inventory](../../media/stickers.tsv) contains public labels
and reviewed full-file digests. The artwork stays outside the repository.
For each new drawing, assign a permanent number from 1 through 16,777,215.
Keep the rows in increasing order. The first number in a pack is its cover.

1. Encode one transparent 512 × 512 AVIF, at most 4,000,000 bytes. Use
   a still with two local items, colour and auxiliary alpha, one extent
   each (`iloc` version 0, 32-bit offset and length, no base offset).
   For animation, use two aligned tracks, colour and alpha, looping at
   exactly 24 frames per second for 2 to 72 frames. Check the final
   file with `baylee_avif::sticker::check` and both decoders.
2. Put the final file at `/play/assets/planes/<sha256>.avif` on each
   play site using the same immutable store as the planes. Check the files
   before the upload with `cargo tools stickers check DIR` and the hosted
   ones with `cargo tools stickers online`. The media workflow runs the second
   check before it signs. Retain earlier files.
3. Add a tab-separated row with the number, pack, fallback word, search
   terms including translations, frame count (1 for a still), byte count
   and lowercase SHA-256. Pack, word and terms take at most 32, 48 and
   192 UTF-8 bytes respectively. Use no brackets or control characters.
   The signed inventory holds at most 256 stickers. Raise the media
   revision and follow [publication](#publish-and-verify).

Clients read `catalog-v3.bin`. With an empty sticker table this file has
the same signed contents as v2. Stage it in the first publication before
releasing a client that fetches it. Older clients keep using v1 or v2.
The client requests a picture only when it enters view, verifies the
whole file and keeps it in the plane cache. See [chat links](../client/chat-links.md#stickers).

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
   Changing the online movie leaves these built-in images unchanged. Phones
   have copies of 1920 × 1080 (`crates/baylee-client-table/src/vista/stills`). The
   browser's page shows small copies of the two (`crates/baylee-client/web/stills`,
   [recipe](../../art/baylee/README.md)), whose names end in `.browser.webp`: the
   browser decodes those itself, outside the client's memory.

See [client playback](../client/media.md#animated-event-sleeves-and-playmats)
for platform limits. Mobile and browser clients currently display the
poster for private animated artwork. A browser follows the same three steps. It
plays the movies its page was published with (`assets/loops`, laid out by
`cargo dev web-staging`) or a newer one it already keeps, asks for the signed
catalog once a visit, and fetches a changed movie in the background for the next
visit. Catalog and movies lie in the origin's private file system
(`src/media/page.rs`), which holds only what the current catalog and the one
before it name. The page's policy names the folder they are published in and
nothing else of that host. The soundtrack
(`assets/music`) comes from the page's own address without an entry in the
catalog: it is shipped with the page, like the WebAssembly itself.

## Initial inventory

Start with [the approved digests](../../media/approved.sha256). The
[first review](../history/2026-12-17-media.md) records their origin.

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
cargo tools planes online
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
`main` changing the revision, approval list, plane or sticker table or source movies. An application
tag or key-only change does not trigger it. A manual run **publishes**.

```sh
gh workflow run media.yml --repo AceVik/baylee --ref main
gh run list --repo AceVik/baylee --workflow media.yml --branch main --limit 3
```

The build checks the previous signed catalogs and every hosted plane file.
Only `media-publish sign`
receives the seed, in a job that first checks the program against the SHA-256
the build names ([releasing](../releasing.md#signing)). A separate job
publishes `catalog-v3.bin`, `catalog-v2.bin`, `catalog.bin` and the eight login and lobby
movies to `media-v1`, retaining older URLs. All three inventories have the
same revision, scenes and private approvals. Both v2 and v3 carry the plane
entries. Only v3 carries stickers. The first upgrade accepts a branch
with v1 alone or with v1 and v2. Retry conflicts
from current `main`.

Before releasing the client, use tools built from the published commit.
Expect `publish=false` and a successful signature and content check.

```sh
target/tools/media-deploy
target/tools/media-publish prepare target/media-live
curl --fail --silent --show-error --max-filesize 300K --output target/media-live/catalog.bin https://raw.githubusercontent.com/AceVik/baylee/media-v1/catalog.bin
curl --fail --silent --show-error --max-filesize 300K --output target/media-live/catalog-v2.bin https://raw.githubusercontent.com/AceVik/baylee/media-v1/catalog-v2.bin
curl --fail --silent --show-error --max-filesize 375K --output target/media-live/catalog-v3.bin https://raw.githubusercontent.com/AceVik/baylee/media-v1/catalog-v3.bin
target/tools/media-publish check target/media-live
cargo tools planes online
```

This checks the live catalog against local movies. Also test a fresh client
cache, an offline restart and an entitled account with older and new artwork.

## Recovery

Restore known-good content with a **higher revision**. Clients enforce a
compiled minimum and check once per launch. Offline approvals can persist.

Only one public key is trusted. A new seed alone breaks signing. A new public
key alone breaks verification of the existing branch. On loss or compromise,
pause publication and coordinate client and publisher changes before rotation.

## Pictures for publication

Keep Universes Beyond out of every picture we publish, including the
website and README recordings. See [the publication rules](../legal.md).
A deck without explicit printings can select a crossover printing even
for a basic land. Use the [showcase decks](../../data/decks/showcase),
which pin each printing by Scryfall ID.

| Key | Deck and format |
| --- | --- |
| `ring-lyra` | Dawn of Angels, Lyra Dawnbringer (white angels), Commander |
| `ring-ryusei` | Dragon's Hoard, Ryusei, the Falling Star (red dragons), Commander |
| `ring-tatyova` | Tatyova's Tides, Tatyova, Benthic Druid (green-blue lands), Commander |
| `ring-sheoldred` | Apocalypse, Sheoldred, the Apocalypse (black), Commander |
| `duel-stompy` | Green Stompy, 60 cards |
| `duel-skies` | Azorius Skies (white-blue fliers), 60 cards |

### Check them before committing a picture

```sh
cargo tools site showcase --fetch-bulk
```

It reads Scryfall's `default-cards` bulk data (downloaded once into
`target/site-cache/`; `--bulk PATH` reads a copy you have) and fails, naming
file and line, unless every card plays in full in this pool and every row
pins a printing that is the card's own, is not Universes Beyond (the rule the
site's card status uses: `promo_types` "universesbeyond", the triangle stamp
or a set in `UB_SETS`), comes from no Secret Lair set, carries the card's
own name (no crossover `flavor_name`), is an English printed card with its
scan and artist, and makes no token or copy (a token is drawn in the token
ledger's printing, a copy in the registry's printing of what it copies, and
no deck pins either). `cargo tools site check` runs the half that
needs no network. To change a deck, write `1 Card Name` into
it and run the check with `--pin`, which pins the newest plain printing it
allows; `--suggest` lists the others. Choose a basic land's printing by eye.

### Deal them

A client built with `dev-control` lists the showcase decks that
`BAYLEE_DEV_DECKS` names, in that order, instead of its built-in decks. The
player's chair takes the first and an offline room's other chairs the next
ones. Build and copy the client and its engine as the
[dev-control skill](../../.claude/skills/dev-control/SKILL.md) says, start it
isolated, passive and silent on the display [AGENTS.md](../../AGENTS.md)
names, and leave it running while `cargo tools shell press` walks the lobby.
A four-player ring:

```sh
R=/tmp/baylee-showcase; mkdir -p $R/config/baylee $R/cache $R/data
echo '{"lang":"en","feedback_url":"","report_url":"","usage_count":false,"gateways":[]}' \
  > $R/config/baylee/client-settings.json
XDG_CONFIG_HOME=$R/config XDG_CACHE_HOME=$R/cache XDG_DATA_HOME=$R/data \
BAYLEE_DEV_CONTROL=28771 BAYLEE_DEV_PASSIVE=1 BAYLEE_DEV_SOUND= BAYLEE_DEV_MONITOR=primary \
BAYLEE_GATEWAY=http://127.0.0.1:9 BAYLEE_UPDATE_API=http://127.0.0.1:9/updates-disabled \
BAYLEE_DEV_DECKS="ring-lyra;ring-ryusei;ring-tatyova;ring-sheoldred" BAYLEE_DEV_SEED=1218 \
$R/bin/baylee-client > $R/stdout.log 2> $R/stderr.log &
echo $! > $R/client.pid
```

Once `/health` answers on port 28771, walk the lobby to the table:

```sh
cargo tools shell --port 28771 press 'Front(PlayOffline)' 'Hub(Tab(Tables))' \
  'Play(CreateTable)' 'Play(Players(4))' 'Play(Open)' 'Room(StartRoom(0))'
```

(`Hub(Tab(Tables))` is Play on the painted home; a window smaller than
1180x680 has no home and no such step.)

A duel against the house is the same launch with
`BAYLEE_DEV_DECKS="duel-stompy;duel-skies"`, then

```sh
cargo tools shell --port 28771 press 'Front(PlayOffline)' 'Hub(Tab(Tables))' \
  'Play(PlayHouse)'
```

The seed makes the shuffle repeat, so a scene can be shot again. Close the
client when you are done (`kill "$(cat $R/client.pid)"`), also after a
failure, and check that the process exited and port 28771 no longer
answers.

A board dealt with `BAYLEE_DEV_SEAT_BOARD`, `_HAND` or `_COMMANDER` takes
the printing its seat's deck pins. While `BAYLEE_DEV_DECKS` is set, so does
a starting board the room's rules lay out, and the client stops at the start
rather than deal a card the seat's deck does not hold, because only the
deck's printings are checked. The guarantee covers the cards of the game.
The deck builder's pool, a card search and any other screen that draws a
card nobody dealt still show the registry's printings. Publish one only after
`cargo tools site pictures` has passed everything it loaded (below).

### Film a scene for the website

The website's moving pictures are scenes in
[site_scenes](../../crates/baylee-client-e2e/tests/site_scenes/main.rs),
one test each: it starts a client of its own, deals a position, frames it and
leaves one lossless take. Two tools make the files of it and check it.

```sh
cargo build --profile ci-release -p baylee-client -p baylee-engine-local --features dev-control
BAYLEE_SITE_FILM=$PWD/target/site-film BAYLEE_E2E_CLIENT=$PWD/target/ci-release/baylee-client \
  cargo test -p baylee-client-e2e --test site_scenes -- --ignored hero
cargo tools site pictures --fetch-bulk target/site-film/hero/pictures-*.json
cargo tools site film target/site-film/hero/take --name hero --crop 1792x1050+0+0 --cut 24 --rate 520
```

- **`site pictures`** holds every card picture the client had loaded, on
  screen or not, to the showcase rule and names each with its artist. It is
  what covers a screen that draws cards nobody dealt (the deck builder's
  pool).
- **`site film`** writes `shot-<name>.avif` and `.webp` at 1200×703 and
  640×375, a contact sheet, the VMAF against the lossless master, and how the
  loop's last picture compares with its first. `--cut N` ends the loop with a
  hard cut where the two pictures are most alike. `--fade N` dissolves, and
  only where no card is in the picture or none of them changes: no frame may
  show a card dimmed, tinted or half transparent ([legal](../legal/images.md)
  §3). `--skip` leaves single slots out, such as one in which a card stands
  half outside the picture: look at every frame of a take, not at a sheet of
  twelve. `site join` puts two takes one after the other.
- **The film set.** `/shell {"filming":"true"}` takes the tools out of the
  table's picture (the arrangement's pill, the report button, the hand's
  sorting chip, the slip over the hand, the step panels) and keeps ours off
  the prints: a hit is drawn between the cards, and a keyword strip that
  finds no room beside its card is left out. `/seed {"past":{"turns":7,"names":["","Joren"],
  "buried":["Anger"]}}` stages what happened before the deal, and
  `BAYLEE_DEV_SEAT_LIFE="0:14;1:27"` deals life totals. Say in
  `web/site/img/README.md` what a picture stages.
- **Sleeves and playmats.** The scenes wear the designs of the directory
  `BAYLEE_DEV_LOOKS` names, by default
  [data/looks/examples](../../data/looks/examples/looks.json): crops of
  Baylee's own world paintings, which the client ships. Nobody can own them,
  so a picture whose subject they are says "example designs" in its caption
  and alt text. Another directory with the same keys films other designs.
- **The card pictures** come from the scenes' own cache
  (`target/site-film/cache`), filled on the first run. A take is only made
  once every picture asked for has arrived.
- A screen that draws cards nobody dealt starts with
  `/images {"start_over":true}` (`studio::start_over`), which drops what
  earlier screens had loaded, and plays its scene once before the take, so
  every picture on the way is at hand.
- Film on a quiet machine. The take's line says how many frames the recorder
  dropped; film again when it is more than two.
