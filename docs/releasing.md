# Releasing

The PM owns releases and the workspace version (`docs/dictionary.md`, Revier).

For a compatible sleeve, playmat or online login or lobby movie, follow the
[media runbook](dev/media.md). After the initial client rollout, a signed
media revision is sufficient. No application tag, PGO run or private release
key is required. Updating the embedded offline images still takes a client
release.

### What the server builds with

The server builds each release itself, as the deploy user, in its checkout
(`baylee-deploy stage`), unless it takes the release's server package
(§"The server package"). Even then it keeps all of this, for
`--from-source`, and the runtime libraries the programs link. It needs:

- `rustup`. The checkout's `rust-toolchain.toml` pins the Rust version
  (`docs/dev/conventions.md` §"The Rust version"), and the first `cargo` in it
  downloads that version, so a release that raises it needs the network once and
  nothing by hand. If the build stops at "is not supported by the following
  packages" (22.10.2026), another toolchain was chosen over the file: run
  `rustup toolchain install` in the checkout.
- A C toolchain, `pkg-config` and the headers of `libsecret-1` (Debian and
  Ubuntu: `libsecret-1-dev`, which brings GLib's). `baylee-keyring` links
  libsecret on Linux, and the engine server, the seat bridge and the seat
  agent reach it through `baylee-client-core`. CI installs the same package
  in `.github/actions/linux-deps`, beside the client's audio, udev and
  Wayland headers, which the server does not need.
- The toolchain component `llvm-tools`, for the profile-guided engine server
  (§"Profile-guided builds"). `baylee-deploy stage` adds it itself with `rustup
  component add llvm-tools`, so the machine needs to reach the network for it once.
- For the browser client at `/play`: `trunk` (0.22.3) and the
  `wasm32-unknown-unknown` target. Without them, or when it does not build, the
  installed client stays, and after a protocol step that one is too old for the
  new gateway: it tells its players to load the page again, which brings the
  same page. Build it before players are back, or deploy the release's package,
  which always carries the matching one.
- For the feedback service's UI: `npm`. Without it the installed UI stays.

A build that fails shows its first error, and for the first two causes
one sentence on what to do.

