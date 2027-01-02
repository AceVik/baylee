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
  (`docs/dev/commands.md`, `docs/releasing/ci.md` §"CI").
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
  removed together (`docs/protocol/rules-revision.md` §"Rules revision", `docs/cards/cards.md`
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
- **Hidden information is unrepresentable** in a view.
  No game runs in the gateway, and it decodes no seat's frames (`docs/architecture.md`, `docs/protocol.md`).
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
- **A full `codegen` takes no card away and rewrites no finished one**: it
  refuses when a playable card would become a stub (the corpus is missing or
  its wording moved), and names the finished cards it reads differently
  (`docs/cards/cards.md` §"What a full run may change").
- **Card work** goes in release order, fixes the reader before a card, plays
  every card in its own test, and marks a batch `Card-Author:` /
  `Review: pending` for a review by another model (`docs/cards/card-agent-brief.md`,
  `docs/cards/cards.md`).
- **Secrets** never go into a file, an argument, a URL or a log; API keys
  come from the owner (`docs/dev/environment.md`, `docs/llm-seat/settings.md`).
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

[Documentation](docs/README.md) · [Baylee in pictures](docs/overview/README.md) · [Dictionary](docs/dictionary.md) · [Player and operator guides](docs/README.md#for-players) · [Deutsch](docs/README.de.md)

### Working here

| Task | Read |
| --- | --- |
| Build, run the stack, test, gate or land | [First hour](docs/dev/first-hour.md), [commands](docs/dev/commands.md), [conventions](docs/dev/conventions.md) |
| Configure a process or PostgreSQL | [Environment by process](docs/dev/environment.md), [database and catalog](docs/dev/database.md) |
| Use `cargo tools` or monitor a workstation | [Development tools](docs/dev/tools.md), [Baylee Pulse](docs/dev/workstation-monitor.md) |
| Reproduce a fault or measure a change | [Open faults](docs/dev/observed-faults.md), [engine and servers](docs/dev/perf-baseline.md), [client](docs/client/perf-client.md) |
| Write or move a page | [Style](docs/dev/style.md), [check and fix references](docs/dev/tools.md#documentation), [moves](docs/moved.toml) |
| Find a plan, measurement or handover | [Proposals](docs/proposals/README.md), [history](docs/history/) |

### Rules, cards and computer players

| Subject | Read |
| --- | --- |
| Crates, hosts, seats and hidden information | [Architecture](docs/architecture.md), [what a seat receives](docs/overview/hidden-information.md) |
| How the engine runs a game | [Normative engine reference](docs/engine-internals.md), [rules by subject](docs/engine-internals/README.md), [missing mechanics](docs/engine/mechanics-roadmap.md) |
| Mana, costs and legal answers | [Notation](docs/engine/mana-notation.md), [cost model](docs/engine/cost-model.md), [pending choices](docs/engine/pending-constraints.md) |
| Replaying an older game | [Rules revision](docs/protocol/rules-revision.md), [determinism](docs/engine-internals/determinism.md), [records](docs/protocol/records.md) |
| Writing and reviewing a card | [Batch brief](docs/cards/card-agent-brief.md), [codegen and layout](docs/cards/cards.md), [card language](docs/card-dsl.md), [identity and ownership](docs/cards/card-identity.md) |
| Card tests, coverage and exclusions | [Verification hooks](docs/cards/verification-hooks.md), [set progress](docs/cards/set-progress.md), [held back](docs/cards/generated-held-back.md), [review notes](docs/cards/learnings.md) |
| House decisions and tests for new mechanics | [House AI](docs/house-ai.md), [coverage checklist](docs/ai/ai-coverage-todo.md) |
| Training, evaluation and handover | [Trained AI](docs/trained-ai.md), [training runbook](docs/training-runbook.md) |
| Language-model seats and agents | [Profiles and keys](docs/llm-seat.md), [messages](docs/protocol/llm-protocol.md), [client MCP](docs/client/client-mcp.md) |

### Client and controls

| Subject | Read |
| --- | --- |
| Client behaviour and standing rules | [Normative client reference](docs/client.md), [by subject](docs/client/README.md), [client rules](crates/baylee-client/CLAUDE.md), [table rules](crates/baylee-client-table/CLAUDE.md) |
| Sign-in screen, lobby, rooms and deck builder | [Lobby](docs/client-lobby.md), [rooms](docs/client/room.md), [decks](docs/client/decks.md), [editing](docs/client/editor.md) |
| Touch, mouse, keys, controllers and phones | [Input](docs/client/input.md), [keyboard map](docs/keyboard-map.md), [mobile](docs/mobile.md) |
| Interface words and translations | [Message rules](docs/client/words.md), [translation guide](docs/client/translations.md), [Fluent files](crates/baylee-client-core/locales/) |
| Testing what a player sees and presses | [End-to-end tests](docs/dev/e2e.md), [fixtures](docs/client/fixtures.md) |
| Sleeves, mats, login and lobby movies, offline stills and publication images | [Signed media and showcase rules](docs/dev/media.md) |

### Ways to play

| Subject | Read |
| --- | --- |
| Decks, precons, formats and bans | [Deck files](docs/play/deck-format.md), [precons](docs/play/precons.md), [formats and ban lists](docs/play/banlists-and-formats.md) |
| Ranked duels, standings, Elo and artwork | [Hosting and results](docs/protocol/ranked.md), [ranked lobby](docs/client-lobby/ranked.md), [simulations](tools/league-lab/README.md), [ranks](art/baylee/ranks/README.md) |
| Daily and weekly tasks, certification and Tower | [Challenges](docs/play/challenges.md), [Tower](docs/play/tower.md), [Tower operations](docs/play/tower-operations.md) |
| Multiplayer rules and local games | [Emperor](docs/play/emperor.md), [Planechase](docs/play/planechase.md), [LAN party](docs/play/lan-party.md) |
| Adventure, realm, zone workers and content | [World and troubleshooting](docs/play/adventure.md), [stories and dialogue](docs/play/adventure-stories.md) |

### Services, accounts and releases

| Subject | Read |
| --- | --- |
| Wire protocol and server routes | [Normative protocol](docs/protocol.md), [by task](docs/protocol/README.md), [OpenAPI and AsyncAPI](docs/api/), [`cargo dev api`](docs/dev/commands.md) |
| Account sign-in, device access and chat | [Central login](docs/central-login.md), [device sign-in](docs/accounts/device-sign-in.md), [chat sync](docs/accounts/central-chat-sync.md) |
| Credentials, connections and local storage | [Credential store](docs/accounts/native-credential-store.md), [transport security](docs/accounts/native-transport-security.md), [password vault](docs/accounts/password-vault.md) |
| Bug reports and moderation | [Feedback service](docs/feedback.md), [web interface](web/feedback/README.md) |
| Privacy, retention and security reports | [Privacy](docs/privacy.md), [report a vulnerability](SECURITY.md) |
| Licences, assets, Fan Content Policy, Scryfall and terms | [Legal guardrails](docs/legal.md), [notices](NOTICE), [gateway texts](docs/gateway-legal/), [client terms](docs/terms-placeholder.md) |
| Release, CI and deploy | [Release procedure](docs/releasing.md), [CI](docs/releasing/ci.md), [deploying](docs/releasing/deploy.md), [deploy hooks](docs/release/deploy-hooks.md), [staging](docs/staging.md) |
