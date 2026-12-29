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

To compare the copy with the published crate:

```sh
curl -sSL https://static.crates.io/crates/wgpu-hal/wgpu-hal-30.0.2.crate | tar xz -C <an empty folder>
git diff --no-index --ignore-space-at-eol <the folder>/wgpu-hal-30.0.2 vendor/wgpu-hal
```

`baylee-dev` tests that the lock file uses the copy and that the copy differs
from the published crate by this change alone (`src/vendored.rs`).

When it goes: delete the folder and the diff beside it, its entry in the root
`Cargo.toml`, in `NOTICE`, in `docs/check.toml`, in `ci.yml` (four lines) and in
`src/ci_cache.rs`, and `src/vendored.rs` if nothing else is kept here. Then run
`cargo update -p wgpu-hal`.
