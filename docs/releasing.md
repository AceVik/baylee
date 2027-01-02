# Releasing Baylee

[Documentation](README.md) › Operations

**What this is.** The release procedure and its checks. **For** the
maintainer who owns the workspace version, release builders and operators.

**In short.** Push one version commit to main. Check its CI run and
Central's revision before tagging that same commit. The tag promotes
the packages from the run. The client and server have separate signatures
and publication jobs. See [a release in pictures](overview/a-release.md).

For compatible artwork and online movies use the [media runbook](dev/media.md).
Changing the embedded offline images requires a client release.

## What a release is

[Packages and targets](releasing/cut.md#what-a-release-is) · [Android test release](mobile.md#the-android-package-of-a-release)

### Version numbers

[Choose a version the updater will offer](releasing/cut.md#version-numbers).

### A published release stays as it is

[What may not change, and what follows a fault](releasing/cut.md#a-published-release-stays-as-it-is).

### The fallback build

[Keep older x86 clients able to update](releasing/cut.md#the-fallback-build).

## Cutting one

[Follow the checklist](releasing/cut.md#cutting-one), including the
[Central dependency](releasing/cut.md#central-first) and [dry runs](releasing/cut.md#after-the-tag).

### Central first

[Check the deployed protocol before tagging](releasing/cut.md#central-first).

## Who may change what

The owner reviews and merges everything that reaches `main`
(`.github/CODEOWNERS`). On GitHub, in this repository and in Baylee Central:

- `main` and `staging/**` are updated by the owner alone, and a pull request
  of somebody else needs the owner's approval of its last push
  (`cargo dev review` says whether `HEAD` holds a commit without it, and
  `cargo dev land` and `cargo dev staging` stop there);
- a collaborator pushes branches under their own name, `<login>/<topic>`
  ([how to contribute](../CONTRIBUTING.md));
- every tag is the owner's: nobody else makes, moves or deletes one, and no
  workflow makes one
  ([the tags of a version](releasing/cut.md#cutting-one));
- here only the owner starts a workflow, in Central anything but the checks;
- our own build machines take only `main`, `v*` tags and the owner's
  dispatches ([runners](releasing/runners.md#release-trust)).

## CI

[Which jobs run](releasing/ci.md#ci) · [Past timings](history/2026-12-30-release-runs.md)

### Landing on main

[Local gates and landing](dev/commands.md) precede the release checks.

### Build reuse and caches

[Follow the artifacts from a push to a tag](releasing/builds.md).

### The PostgreSQL test image

[Keep the database image consistent across jobs](releasing/ci.md#the-postgresql-test-image).

### The macOS runner

[Run a job in a disposable guest](releasing/runners.md#the-macos-runner).

### The Linux and Windows runners

[Choose a builder and a training machine](releasing/runners.md#the-linux-and-windows-runners).

## Installers

[Check the installers for each platform](releasing/desktop.md#installers).

### No Intel Mac package

[What an installed Intel client sees](releasing/desktop.md#no-intel-mac-package).

### Signing

[Verify update archives](releasing/desktop.md#signing).

### The key, once

[Prepare the desktop signer](releasing/desktop.md#the-key-once).

### Rotating the key

[Change the desktop update key](releasing/desktop.md#rotating-the-key).

### Desktop launcher and recovery

[Activation, rollback and old launchers](releasing/desktop.md#desktop-launcher-and-recovery).

## The server package

[Contents, checks and publication](releasing/server.md).

### The joint test

[Exercise two releases together](releasing/server.md#the-joint-test).

### Who else takes it

[Support independently operated gateways](releasing/server.md#who-else-takes-it).

### The gateway image

[Publish the container](releasing/server.md#the-gateway-image).

### The server key, once

[Set up the server signer](releasing/server.md#the-server-key-once).

### Rotating the server key

[Keep installed supervisors able to verify updates](releasing/server.md#rotating-the-server-key).

## Server deploys

[Stage and switch](releasing/deploy.md) · [Deploy
hooks](release/deploy-hooks.md)

### Orders from the game client

[How an administrator requests a deploy](releasing/deploy.md#orders-from-the-game-client).

### Where the gateway listens

[Check the bind address and proxy](releasing/deploy.md#where-the-gateway-listens).

### What the server builds with

Keep the source build available even when deploying signed packages.
The [package test](../crates/baylee-ops/src/deploy/mod.rs) compares this
list with [Linux CI](../.github/actions/linux-deps/action.yml).

- Install the toolchain pinned in `rust-toolchain.toml` with `rustup toolchain install`.
  Staging adds `llvm-tools` for engine profiling. Allow network access for the first install.
- Provide a C toolchain, `pkg-config` and `libsecret-1-dev` on Debian or Ubuntu.
  This supplies the GLib headers for the credential store. Keep the runtime libraries installed.
- Provide Trunk and the `wasm32-unknown-unknown` target for the browser and
  npm for the feedback UI. Check that the deployed browser matches the gateway
  protocol. An old build can keep asking the player to reload.

## Profile-guided builds

[Train the engines and compare their answers](releasing/profiles.md).

### The client's profile

[Train and verify the renderer](releasing/profiles.md#the-clients-profile).
