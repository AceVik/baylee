# Patched copies of other people's crates

A crate lies here only when a fault in it reaches our players and no release
that we can take has the repair. `[patch.crates-io]` in the root `Cargo.toml`
puts the copy in the published crate's place, for every platform alike. The
folder is outside the workspace: the gates neither lint nor reformat it, but for
winit's `joystick.rs`, which is ours and which a test of `baylee-dev` takes in.

`cargo deny` reports advisories for crates from a registry only. While a crate
is kept here, watch <https://rustsec.org> for it by hand.

## `bevy_image` 0.20.1

| | |
| --- | --- |
| Source | <https://crates.io/crates/bevy_image/0.20.1>, MIT or Apache-2.0 (both texts are in the folder) |
| Change | our own, `bevy_image-zeroed-fill.patch` |
| Files changed | `src/image.rs`; left out: `Cargo.lock` |
| Kept since | 1 January 2027 |
| Goes with | a release whose `Image::new_fill` asks for zeroed memory |

Bevy makes a picture of 512 pixels square for every font and size it shows, and
`Image::new_fill` wrote its megabyte of zeros byte by byte, over a millisecond
each on an M1 Max and on the main thread: 42 ms of the frame the deck editor
first came up in, for 38 pictures. With the change a picture of zeros is memory
the system hands out zeroed.

## `wgpu-hal` 30.0.2

| | |
| --- | --- |
| Source | <https://crates.io/crates/wgpu-hal/30.0.2>, MIT or Apache-2.0 (both texts are in the folder) |
| Change | <https://github.com/gfx-rs/wgpu/pull/10264>, commit `573944a9712a91601c8ed508e615b23cd84a7489` of 2 October 2026, unaltered |
| Files changed | `src/vulkan/descriptor.rs`; left out: `Cargo.lock` (Cargo reads none in a dependency) |
| Kept since | 29 December 2026 |
| Goes with | the first Bevy on wgpu 31 (31.0.0 has the change), or a 30.x that has it |

wgpu 30 makes its own descriptor pools and holds a refusal by the driver to be
impossible: `vkAllocateDescriptorSets` answering `VK_ERROR_FRAGMENTED_POOL` or
`VK_ERROR_OUT_OF_POOL_MEMORY` ended the process. ARM's Mali driver does answer
so after a pool has served a number of sets. Bevy makes the sets of a 3D view
anew in every frame, so on a Pixel 6 Pro (Mali-G78, Android 17) the client died
7 to 17 seconds after entering a table, at every one of seven tries. With the
change the pool is set aside and used again once it is empty and reset, and
another one takes its place.

## `opus-decoder` 0.1.1

| | |
| --- | --- |
| Source | <https://crates.io/crates/opus-decoder/0.1.1>, MIT or Apache-2.0. The published crate lacks both texts; they lie beside the folder, from the project at the commit below |
| Change | <https://github.com/TadeuszWolfGang/Rusopus/commit/ecb22cf694314eb09384de32a9b9a68059b6ff54> of 11 July 2026, what it changes in the crate, unaltered |
| Files changed | `src/lib.rs`, `src/entropy.rs`, `src/silk/{mod,decode_core}.rs`, `src/celt/{bands,kiss_fft,mdct,mod,quant_bands,rate,vq}.rs`; left out: `Cargo.lock` |
| Kept since | 29 December 2026 |
| Goes with | the first release after 0.1.1 |

The published crate computes the Fourier transform of every block by its
definition, with a sine and a cosine for each pair of sample and frequency. The
music took half a processor core for as long as it played, which a phone turns
into heat (51 % of all the client's processor time on a Pixel 6 Pro). The
project's own change puts a fast transform there.

All 40 recordings of ours (3732 s) through both, on an M1 Max: 683 s of
processor time before, 18.7 s after. No sample differs by more than one step of
16 bits, and the difference lies 84 dB below the music.

The crate's leftover debugging code, which would write files to a folder of its
author's, hangs on constants that are off, before the change and after it.

## `winit` 0.30.13

| | |
| --- | --- |
| Source | <https://crates.io/crates/winit/0.30.13>, Apache-2.0 (the text is in the folder) |
| Change | our own, `winit-android-controllers.patch`. winit has none: the proposals <https://github.com/rust-windowing/winit/pull/4616> (for 0.30) and <https://github.com/rust-windowing/winit/pull/4618> were closed unmerged in July 2026, controllers being outside its scope |
| Files changed | `src/platform_impl/android/mod.rs`, and `src/platform_impl/android/joystick.rs` is new; left out: `Cargo.lock`. No other platform compiles either file |
| Kept since | 29 December 2026 |
| Goes with | see below: no release of winit will have it |

winit takes every motion event of Android for a touch. A controller's sticks,
its triggers and mostly its cross are motion events too, whose x and y say how
far the left stick is pushed: they came as a finger in the corner of the screen,
the other axes were dropped, and Android was told that all of it was used. So no
controller could be steered with on a phone.

With the change an event whose source is a controller comes as winit's own
`WindowEvent::AxisMotion`, with Android's number of the axis, and one of a
controller's of which nothing is read is given back to Android as unused. A
finger's, a pen's and a mouse's events and all keys go the way they went.
`joystick.rs` holds the decision by itself, so that `src/vendored.rs` can test it
without a phone. `baylee-client-table` hears the axes
(`src/hud/scale/android/pads.rs`).

**When Bevy moves to winit 0.31**, which has no `AxisMotion` any more
(<https://github.com/rust-windowing/winit/pull/3819>): look first whether
`bevy_gilrs` or another reader has come to know Android. If none has, the axes
need another way out of winit, or a class of our own in front of its input
queue. A patch release of 0.30 needs only a new copy with the same change.

## Comparing and removing

To compare a copy with the published crate:

```sh
curl -sSL https://static.crates.io/crates/<name>/<name>-<version>.crate | tar xz -C <an empty folder>
git diff --no-index --ignore-space-at-eol <the folder>/<name>-<version> vendor/<name>
```

`baylee-dev` tests that the lock file uses each copy and that it differs from
the published crate by the named change alone (`src/vendored.rs`).

When one goes: delete the folder and what lies beside it under its name, and its
entry in the root `Cargo.toml`, in `NOTICE`, in `docs/check.toml`, in `ci.yml`
(four lines), in `src/ci_cache.rs` and in `src/vendored.rs`. Then run
`cargo update -p <name>`.
