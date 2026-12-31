# Moving pictures on sleeves and mats

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The display and download rules for event artwork. **Normative.** **For** players and media developers.

**In short.** An animation belongs to the selected sleeve or mat. Keep its still available when motion or the budget for moving pictures changes.

## Animated event sleeves and playmats

The [collection](../client-lobby/events.md#the-advent-calendar) and table use
one authorized representation per download. A RIFF WebP contains a static VP8
or VP8L poster and at most one animation, either an AVIF sequence in `BAV1`
or a silent HEVC MP4 in `BHVC`. The digest covers that entire file.
Both Central and the home gateway must supply a rendition that is in the
[approved inventory](../dev/media.md). The client checks the independent
approval and the received bytes before parsing the poster or animation,
including on cache reads. Missing approval leaves the ordinary design in
place. The inventory includes only opaque SHA-256 values for private art.
It confers no ownership, access to a table, or right to open an asset.
Third-party card images and player avatars have separate validation paths.
On the first media job the client tests embedded synthetic frames on a worker.
Hardware AV1 selects the primary file. Only a working HEVC decoder without
hardware AV1 requests alternative metadata, then the selected file. Without
either accelerator the client uses the primary file and software AV1.
The inventory and match keep their canonical item metadata, while transfers,
cache entries and texture reuse use the chosen file's digest. Every page
requires authorization. A failed transfer or a later decoder failure never
triggers a second codec download. Mobile builds use the poster.

On desktop, [the player](../../crates/baylee-client/src/lobby/advent/assets/motion.rs)
keeps the poster in the original Bevy image. It selects visible designs within a
sixteen-stream budget and uploads at most 5.2 million pixels per render.
The [render system](../../crates/baylee-client/src/lobby/advent/assets/motion/upload.rs)
takes ownership of the batch and [writes](../../crates/baylee-client/src/lobby/advent/assets/motion/upload/way.rs)
directly into matching GPU textures
after asset preparation. Playback avoids per-frame asset clones and UI
invalidation. Stopping, reduced motion and suspension restore the poster
with one asset event. Each stream holds at most one ready frame and one
spare upload buffer. When the display lags, the decoder advances up to eight
samples per demand and copies only the last. When decoding itself takes
the whole frame interval, it resumes with a single sample to bound catch-up.
The [decoder child](../../crates/baylee-client/src/cosmetic_frames.rs) receives
only media bytes on its pipe. Each frame is requested explicitly, has a
deadline and carries tightly packed 8-bit 4:2:0 samples, optional full-size
alpha and a two-bit colour tag. The parent determines every length from
the verified track and poster and rejects unknown bits. A single compute
dispatch converts the due images into pitched RGBA and writes them into
the original sRGB textures. The worker converts on the CPU if compute
is unavailable. The container is
limited to 16 MiB, each side to 2048 pixels, the area to two million pixels
and each pass to 300 frames and ten seconds. A malformed or unavailable
animation leaves the still usable.

A page has the same artwork. It asks for the primary file alone, since one page serves
every browser. The account's worker reads what Central holds, and the worker for
[errands](../central-login.md#the-accounts-worker-in-a-page) what an ordinary table wears,
with the seat's own token. [A page's way](../../crates/baylee-client/src/lobby/advent_table/page.rs)
puts the pages together by the desktop's rules and checks
the catalogue and the whole file first. It keeps up to 24 MiB of files in memory, for
this sign-in, and asks for leave again before it shows one. The browser's `VideoDecoder`
plays the AVIF, and [each picture is drawn](../../crates/baylee-client/src/lobby/advent/assets/motion/upload/page.rs)
into the texture that holds the poster. Up to eight play at once and more take turns.
A film with transparency, a browser without an AV1 decoder and a graphics device that
refuses the pictures leave the poster.

For private acceptance runs, point `BAYLEE_E2E_COSMETICS` at an absolute
directory with `Sleeve.webp` and `Spielmatte.webp` outside the checkout.
`cargo test -p baylee-avif --test cosmetics -- --ignored` checks both
eight-second, 30 fps loops using the shipping decoder. The dev-control
`local_cosmetics` test uses offline gallery and table fixtures. Keep its
captures private alongside the original assets.
