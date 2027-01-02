# From build inputs to release artifacts

[Documentation](../README.md) › [Releasing](../releasing.md)

**What this is.** What the workflows can reuse and what a tag must
verify. **For** maintainers of the packaging and cache jobs.

**In short.** Build a release from one main push. A local engine can
come from an earlier signed package if its input key matches.
Cache hits alone never qualify a package for publication.

## Build reuse and caches

[client-packages.yml](../../.github/workflows/client-packages.yml) builds
an engine and a renderer for each desktop target. When built separately
they exchange the engine input key. Each package job waits for its own
row. The client, launcher, seat and LAN program must agree with the
engine the player will run.

`cargo tools release engine-prepare` checks the compiler, target, build
configuration and engine inputs. Renderer assets, publication outputs and
a version label alone need not invalidate an engine. Require both the
archive signature and the embedded key before reuse. Preserve that key
in the component and the renderer so the local pipe can check the pair.

A normal packaging check uses `package-check`. The version commit builds
`dist`. Keep the source CI run number in the build stamp through promotion.
A tag checks each component against its package. On macOS re-signing can
change bytes, so verification there also uses the compiled-in key.

## Caches

Keep a separate third-party cache per test group and profile. Cargo
features differ between groups, so one shared writer would displace
another group's dependencies. Keep checks such as Clippy as readers.
The nightly run and the pushes that get the full set populate the test caches. Avoid granting pull requests write access
to a release build's cache.

The workspace cache keeps Cargo's own build units and fingerprints.
Keep the compiler, target, features and profile in its identity. Do not
restore finished executables as if a hit proved their inputs. The test
jobs use `BAYLEE_BUILD_STAMP=none` to avoid invalidating dependants on
a commit-only change. Release and package builds still need their stamps.

`ci-release` exercises optimized code without debug assertions. Check
the [Cargo profiles](../../Cargo.toml) before comparing a result with
`dist`. Benchmarks and test crates can be optimized differently.

## Measuring a run

Use `cargo tools release timings AceVik/baylee RUN [ATTEMPT]` to compare
workflow attempts. It reports runner queue time separately from execution and
names the longest step for each job. With no attempt specified it reads the
latest attempt. Record the main CI and tag release runs independently for
each version, then measure gateway staging and the switch on the deploy host.

Local checks for pipeline changes:

```sh
cargo test -p baylee-tools release
cargo test --locked -p baylee-update --test sign_script
cargo test --locked -p baylee-ops   # the server package, its deploy and release.yml's wiring of it
actionlint
```
