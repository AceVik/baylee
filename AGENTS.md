# AGENTS.md — baylee

The map of this repository, for every agent and person working on it. It
names what always applies and where each subject is written down; the rules
themselves live in the documents it points to. Before you change code in an
area, read its document; pure operational requests (rebase, commit/push,
starting or stopping the local stack or client) execute directly without
upfront doc sweeps, consulting docs or logs only if a command conflicts or
fails. `CLAUDE.md` imports this file.

Baylee plays Magic: The Gathering: a deterministic rules engine, the servers
that host it (gateway, agent, one engine process per game, a feedback
service) and a Bevy client for the desktop and, from 0.4.4, the browser.
Android is a test version that joins a release after its tag
(`docs/mobile.md`). iOS is coming soon and no current release target. Accounts
live
in Baylee Central, a separate repository (`docs/central-login.md`). It is an
unofficial, non-commercial fan project.

## Always

- **Implementation language (owner, 29.10.2026; all agents).** Everything that
  can be implemented in Rust must be implemented in clean Rust. No shell or
  Python substitutes for automation, orchestration, data preparation, evaluation,
  monitoring or helper programs. Python is allowed only for PyTorch code and
  its directly associated tests; TypeScript only for web applications and their
  web-specific tooling. A Rust replacement also replaces its callers and tests.
  Existing CLI tools may be invoked directly; do not hide new program logic in
  shell pipelines or interpreter one-liners.
- **Gate before you land or ready a PR.** `cargo dev gate` and
  `cargo dev gate features` (with `DATABASE_URL`, or `cargo dev stack gate`
  and `cargo dev stack gate --features` using an owned local PostgreSQL 18
  instance); `cargo dev land` runs both and `cargo dev gate wasm`, and
  fast-forwards `main`. Client work also keeps `cargo dev gate wasm` green: the
  browser build ships, and the release compiles it with warnings denied.
  On a branch the gate tests the crates its diff reaches; `land` and
  `cargo dev gate --workspace` test every crate. When the owner explicitly asks
  to commit and push current WIP state on an agent branch (`agy/*`, `codex/*`,
  `claude/*`) for handoff, commit and push immediately without blocking on the
  full gates. A change lands after the local gates, not after CI
  (`docs/dev/commands.md`, `docs/releasing.md` §"CI").
- **Work does not lie around (owner, 19.11.2026; all agents).** After each
  finished piece, at least once a day, and before a session ends or its quota
  runs low: commit, rebase onto `origin/main` and push the branch, half-done
  work included. A finished piece lands on `main` soon and in small steps,
  through the gate above. This runs in the background beside the actual work;
  a cheaper model may do the rebase, the gate run and the push. Parallel work
  left unpushed or unlanded has been lost and has broken `main` before
  (`docs/dev/conventions.md` §"Keeping work on `main`").
- **Development features are local-only.** CI runs no dev-feature matrix;
  `shipped-features` only verifies that test hooks cannot reach shipped builds.
- **Determinism.** The engine and core use the seeded RNG only; no
  `std::time`, `std::random`, `algebraic_*` floats or `HashMap` iteration in
  hot paths; the engine is synchronous (`docs/dev/conventions.md`).
- **Old records replay exactly (owner, 07.12.2026).** The trained AI learns
  from recorded games, so a rule or card fix that changes how a game plays
  is written for a rules revision and a game below it plays as before, every
  engine hash included; a new variant of a hashed enum goes at the end.
  Every such old-behaviour branch is marked `COMPAT(rules_revision N)` or
  `COMPAT(<switch>)` (owner, 08.12.2026) so all of them can be found and
  removed together (`docs/protocol.md` §"Rules revision", `docs/cards.md`
  §"A fix that changes how a card plays", `docs/engine-internals.md`).
- **One client on every platform (owner, 22.12.2026).** Desktop, browser and
  Android run the same code: a new feature takes the same path on all of them,
  and no `cfg(target_arch = "wasm32")` or `cfg(target_os = "android"/"ios")` is
  written for convenience. Where a platform must differ, one line directly above
  the place says why, `// PLATFORM(browser): <why>` (browser, android, ios,
  mobile); where something is missing or doubled for now,
  `// PLATFORM-TODO(browser): <what is missing and what would unite it>`.
  `cargo tools platform` counts these places and a test lets the number only
  sink (`docs/client.md` §"One client on every platform").
- **Hidden information is unrepresentable** in a view, and the gateway runs
  no rules (`docs/architecture.md`, `docs/protocol.md`).
- **Security beats speed.** The protocol, the gateway and, through forwarding,
  the engine server face the internet: no vulnerability of medium severity or
  worse may exist there, and remote code execution least of all. In the client
  and for what only a local user can exploit it is less strict, but other
  players must not be able to attack a client over the network. `unsafe` and
  assembly are allowed everywhere: the author then answers for the safety the
  compiler no longer proves, so each site needs a `// SAFETY:` argument, good
  tests and a logic review. An inner safety net may give way to speed only
  where a named outer check already stops the input from the internet; a
  server compromised locally is lost anyway and is not what this guards.
- **Legal guardrails** bind every change to what a player sees: never copy
  the card-script corpus, no WotC assets (recordings of the game showing its
  card images are the one exception), check the rules we depend on, and
  stop and say so when something is clearly forbidden
  (`docs/legal.md` §"Guardrails for every change").
- **Every player handles what the engine asks (owner, 12.11.2026).** When
  the engine or the protocol gains something the game client or a seat
  (language-model seat, house AI, trained AI) cannot handle yet, they are
  extended with it: the client's UI/UX shows and answers it (not merely
  compiles against it), and every seat reads and answers it. A change that
  leaves one of them guessing is not done.
- **Never run full `codegen` without the corpus**: it rewrites every
  machine-owned card as a stub (`docs/cards.md`).
- **Card work** goes in release order, fixes the reader before a card, plays
  every card in its own test, and marks a batch `Card-Author:` /
  `Review: pending` for a review by another model (`docs/card-agent-brief.md`,
  `docs/cards.md`).
- **Secrets** never go into a file, an argument, a URL or a log; API keys
  come from the owner (`docs/dev/environment.md`, `docs/llm-seat.md`).
- **Media updates** follow [the media runbook](docs/dev/media.md). Once the
  client trusts the media key, compatible sleeves, playmats and online
  login/lobby loops ship through a signed catalog revision without an app
  release. Private artwork stays in Central. Commit only its reviewed
  full-file digests. A server upload alone cannot authorize artwork. Keep
  the private media key off Central and separate from release keys.
- **A client you start for a test, you close**, also on failure, and you
  check that it exited (`docs/dev/conventions.md`).
- **Owner's Mac display (16.12.2026).** Open every visible client, including
  automated test runs, on the 4K OLED (PG32UCDMR). Check the display mapping
  before launch. While it is primary use `BAYLEE_E2E_MONITOR=primary` for
  the harness and `--monitor 0` for the stack. If the mapping changes, use
  the OLED's current index. For a visible automated run start the stack
  with `--no-client` and open only the test window.
- **Interactive local runs (`cargo dev stack`).** Start the local stack and
  interactive client with `cargo dev stack up` (`docs/dev/commands.md`
  §"Running"; defaults to `--monitor 2` on the left 2K display and builds
  `baylee-client` without `dev-control` so input is never passive or
  harnessed), and stop it with `cargo dev stack down`. When the owner asks for
  the systems, all of them are meant: `cargo dev stack up --central
  <Central checkout>` also builds and runs Central with its website
  (`http://127.0.0.1:28794`, where the client's "Register" then goes), the
  Tower authority with a playable cohort, one synthetic administrator, and
  Daily and Weekly tasks.
- **Leave code better than you found it.** Split a large file into a
  directory module (a move-only commit, then a change commit); card files
  are placed by codegen and never moved.
- **UUIDs are v7.** Generated files (`// GENERATED`) change only through
  `cargo run -p xtask -- codegen`.

## Where things are

| Subject | Read |
| --- | --- |
| The front door for people, Baylee in pictures, how a page is written | `docs/README.md`, `docs/overview/`, `docs/dev/style.md` |
| Commands: build, test, gate, land, xtask, run | `docs/dev/commands.md` |
| Every environment variable, by process | `docs/dev/environment.md` |
| PostgreSQL, the gateway's store, the card catalog | `docs/dev/database.md` |
| How code is written and committed here | `docs/dev/conventions.md` |
| Guides for players and for gateway operators, English and German: installing, playing, language models, a gateway of your own (the README links them) | `docs/guide/` |
| Development and release tools (`cargo dev`, `cargo tools`) | `docs/dev-tools.md` |
| Local PC/GPU monitoring dashboard (Baylee Pulse) | `docs/workstation-monitor.md` |
| Crates, engine, hidden information and seats, the gateway | `docs/architecture.md` |
| Adventure, realm, zone workers, world content and troubleshooting | `docs/adventure.md` |
| Words that mean one thing here | `docs/dictionary.md` |
| The engine's internals (normative) | `docs/engine-internals.md`, `docs/mana-notation.md`, `docs/pending-constraints.md`, `docs/cost-model.md` |
| Verification hooks, performance baselines | `docs/verification-hooks.md`, `docs/perf-baseline.md`, `docs/perf-client.md` |
| Live faults and the mechanics still to build | `docs/observed-faults.md`, `docs/mechanics-roadmap.md` |
| Cards: codegen, layout, ownership, writing one | `docs/cards.md`, `docs/card-agent-brief.md`, `docs/card-dsl.md`, `docs/card-identity.md` |
| Card batches: progress, held back, learnings | `docs/set-progress.md`, `docs/generated-held-back.md`, `docs/llm-learnings.md` |
| Decks, precons, formats | `docs/deck-format.md`, `docs/precons.md`, `docs/banlists-and-formats.md` |
| Global ranked duels, standings, Elo simulations and artwork | `docs/protocol.md` §"Gateway-hosted ranked duels", `docs/client-lobby.md` §"Ranked play", `tools/league-lab/README.md`, `art/baylee/ranks/README.md` |
| Daily/Weekly packages, certification and calendar stock | `docs/challenges.md` |
| The house AI, the trained AI, language-model seats | `docs/house-ai.md`, `docs/trained-ai.md`, `docs/ai-coverage-todo.md`, `docs/llm-seat.md`, `docs/llm-protocol.md` |
| Training operations, current run pointers, research findings and agent takeover | `docs/training-runbook.md` |
| The wire protocol and every server route (normative) | `docs/protocol.md` |
| The same routes and sockets as OpenAPI and AsyncAPI, generated (`cargo dev api`, `cargo dev api serve`) | `docs/api/`, `docs/dev/commands.md` |
| Bug reports, the feedback service and its UI | `docs/feedback.md`, `web/feedback/README.md` |
| Baylee Central: sign-in, chat sync, credentials | `docs/central-login.md`, `docs/central-chat-sync.md`, `docs/native-credential-store.md`, `docs/native-transport-security.md`, `docs/password-vault.md` |
| What is kept about people, and for how long | `docs/privacy.md` |
| Licences, assets, the Fan Content Policy, Scryfall | `docs/legal.md`, `NOTICE`, `docs/gateway-legal/` |
| The client (normative) and its standing rules | `docs/client.md`, `crates/baylee-client/CLAUDE.md`, `crates/baylee-client-table/CLAUDE.md` |
| The client's end-to-end tests (`cargo dev e2e`) | `docs/dev/e2e.md` |
| The interface's words, translations (Fluent files) | `crates/baylee-client-core/locales/`, `docs/client.md` §"The interface's own words" |
| The client's lobby, keys, mobile | `docs/client-lobby.md`, `docs/keyboard-map.md`, `docs/mobile.md` |
| Touch, mouse and controller: what is in hand, prompts, a button's meaning | `docs/input.md` |
| Releases, CI, deploys | `docs/releasing.md`, `docs/deploy-hooks.md` |
| Signed media, Central cosmetics, login and lobby movies, offline stills; pictures for publication (showcase decks, no Universes Beyond) | [docs/dev/media.md](docs/dev/media.md) |
| Designs not built yet | `docs/proposals/` |
| Dated reports, handovers, measurements | `docs/history/` |
