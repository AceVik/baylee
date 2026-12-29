# Patched copies of other people's crates

A crate lies here only when a fault in it reaches our players and no release
that we can take has the repair. `[patch.crates-io]` in the root `Cargo.toml`
puts the copy in the published crate's place, for every platform alike. The
folder is outside the workspace: the gates neither lint nor reformat it.

`cargo deny` reports advisories for crates from a registry only. While a crate
is kept here, watch <https://rustsec.org> for it by hand.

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
