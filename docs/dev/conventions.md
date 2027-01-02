# Conventions

[Documentation](../README.md) › Working here

**What this is.** How to write, test and land a change. **For** everyone
working in the repository.

**In short.** Check the [repository map](../../AGENTS.md) before editing.
Keep tests repeatable and follow the [legal guardrails](../legal.md).
[CONTRIBUTING.md](../../CONTRIBUTING.md) says how somebody else's change gets in.
Card work also follows [the card rules](../cards/cards.md).

- **Agent test cleanup (owner, 19.10.2026):** whenever an agent starts a client
  for testing (including dev-control/passive clients), it must close that
  client after the test, including on failure or interruption. Track the exact
  process/session at launch, clean it up in a finally/trap block, and verify it
  exited before handing back to the owner. Passive windows cannot be closed
  by the owner normally. Stop only processes started for that test, including
  its helper services; never terminate unrelated clients. Leave a test client
  running only if the owner explicitly requests it.
- `unsafe_code = "allow"` workspace-wide: `unsafe` code, intrinsics and
  assembler (`core::arch`, `asm!` for `x86_64`, `aarch64`/ARM, and modern Wasm
  when needed) are allowed and explicitly encouraged everywhere when they
  deliver good performance or RAM gains, or replace markedly more complex code.
  Every `unsafe` site must carry a `// SAFETY:` comment naming the invariant
  that makes it sound, and must receive particularly thorough test coverage
  that fails if that invariant is broken. Never reach for `unsafe` merely to
  silence a borrow-check error. Clippy pedantic is enforced in CI.
- Leave code better than you found it (owner, 06.10.2026): while doing a task,
  make the existing code you touch more efficient and cleaner — that is part of
  the task, not scope creep. Performance and RAM optimisations with `unsafe`,
  intrinsics or assembler (`core::arch`, `asm!`; x86_64, aarch64, and wasm
  `simd128` where it pays) are explicitly wanted. Each one keeps a portable safe
  reference path, states its invariants in `// SAFETY:`, is measured (a bench
  or a number in the commit), and is compensated by thorough tests: the fast
  path checked against the reference on property/fuzz inputs on every target
  CI builds. In the engine and core a fast path must stay bit-identical across
  architectures (determinism). For wasm, target the newest standard (Wasm 3.0:
  `simd128`, `relaxed-simd`, bulk memory, tail calls, …): the web client
  supports only the latest Google Chrome, so whatever it ships may be used;
  relaxed SIMD is nondeterministic by design, so never on a rules path.
- Third-party crates may be added for performance where they are maintained
  (active upstream, recent releases) and `cargo-deny`/`cargo-audit` stay green.
- Cleaner includes splitting large files into a directory module of small,
  single-purpose files (`example.rs` → `example/mod.rs` + `example/*.rs`, or
  `example.rs` + `example/` where the crate already does that). Move code
  without changing it in one commit, change it in the next, so the diff of the
  move stays reviewable; card files are placed by codegen and never moved.
- Generated files are **committed** and regenerated only via `cargo run -p xtask -- codegen`;
  never edit them by hand (marked `// GENERATED`).
- No `String`/`HashMap` iteration in engine hot paths; determinism is sacred
  (seeded RNG only, `baylee_core::ids` handles only). **Banned in
  baylee-engine/baylee-core: the `algebraic_*` float methods (Rust 1.98+),
  `std::time`, and `std::random` — all non-deterministic.**
- The engine never interprets `PrintRef` — prints are presentation-only.
- Card implementations carry a mandatory human-readable header (name, oracle
  text, types, set, Scryfall id) — keep it in sync when editing a card.
- Local LLM usage: at most ONE local model active at a time (M1 Max 64 GB).
- **UUIDs: always v7** (`Uuid::now_v7()` — time-ordered, DB-friendly) for
  every id we generate. v4 only when interoperating with external systems
  that require it. Scryfall ids are external and stay as-is.
- **Async policy:** the engine crate is strictly synchronous (determinism +
  speed; no I/O, no async). Async lives only at the edges: `engine-server`,
  `gateway` and `agent` use `tokio` (+ `tokio-tungstenite` for websockets),
  and in all three it is transport, never rules. Do not
  introduce async into `baylee-engine`/`baylee-core`.
- Git: commits after every working milestone; `rebase` over merge on feature
  branches. Remote: `git@github.com:AceVik/baylee.git`. How often a branch is
  rebased, pushed and landed is in §"Keeping work on `main`" below.
- Record each card batch in the [batch notes](../cards/learnings.md#batch-notes).

## The Rust version

`rust-toolchain.toml` pins one whole version, and rustup installs and uses it
in this checkout by itself. The gates, CI, the release builds and the client
profiles all use it. Every gate prints its compiler on the first line and
refuses to run with another one, for example under `RUSTUP_TOOLCHAIN` or
`cargo +stable`. GitHub's workflows repeat the version, because the action that
installs Rust does not read the file; a test in
`crates/baylee-dev/src/toolchain.rs` fails when one of them differs or names
none.

Both repositories always use the newest stable Rust (owner, 29.12.2026). When
one appears, it is taken up within days, here and in Baylee Central, and
nothing promises to build with an older one. It is one change of its own,
never part of another and not on the day of a release:

1. Set the version in `rust-toolchain.toml` and at every `toolchain:` in
   `.github/workflows/`, and its first two numbers as `rust-version` in
   `Cargo.toml` (tests name a place you missed).
2. Read the release's compatibility notes, and repair what its new lints find.
   `cargo clippy --workspace --all-targets --keep-going` without `-D warnings`
   shows every finding in one run; with it, a crate that fails hides the ones
   that depend on it.
3. Run both gates, then CI with the label `ci:full`. A lint that only fires on
   macOS shows in a Mac's gate alone, since CI's `clippy` runs on Linux.
4. Client profiles belong to the compiler that made them, so a release after
   the change trains new ones, as every release does.

## Keeping work on `main`

Owner, 19.11.2026, for every agent and session. Much runs in parallel here,
and work that was left uncommitted, unpushed or unlanded has been lost, or
went so stale after a session's weekly quota ran out that landing it later
broke `main`. So:

- **Nothing stays only local.** After each finished piece, at least once a
  day, and before a session ends or its quota runs low: commit, rebase onto
  `origin/main` and push the branch. Half-done work and experiments are pushed
  too, as branches whose names say what they are; a failed experiment that is
  kept is pushed, not left on one machine.
- **Finished pieces land soon and small.** A green piece goes onto `main`
  through the gates (`docs/dev/commands.md`) instead of waiting for the rest
  of its stack. A session that does not land itself hands its branch and full
  commit hash to the one that does, as often as it has one.
- **In the background, and cheaply.** This runs beside the actual work. A
  conflict-free rebase, the gate run and the push may go to a cheaper model
  or a subagent, because the gate takes long; one gate runs at a time. A
  conflict in the engine, the protocol or the gateway is resolved by the
  session that wrote the change, not by the helper.
- **An old state is compared before it lands.** What lay for long is checked
  against `main` first (`git cherry origin/main <branch>` shows the patches
  `main` lacks), and what is still missing is named to the owner, who decides
  what is taken. Nobody force-pushes over another lane's branch.
