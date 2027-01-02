# Commands

[Documentation](../README.md) › Working here

**What this is.** Commands for local runs, tests and landing a change.
**For** developers working from the repository root.

**In short.** Start with [the local stack](#running). For a change,
run [the gates](#build-test-gate). `cargo dev --help` lists development
tasks and `cargo tools --help` lists [release and asset tools](tools.md).
See [the first hour](first-hour.md) for a first checkout.

## Running

Check the display mapping before a visible run on the owner's Mac.
Use the OLED's current index with `--monitor` as specified in
[the workspace rules](../../AGENTS.md). For automated tests start
with `--no-client` so only the test window opens.

```bash
cargo dev stack up                            # local PostgreSQL 18 + feedback + gateway + agent + interactive client (monitor 2)
cargo dev stack up --world                    # add an Adventure realm and two zone workers
cargo dev stack up --world --gate-profile --no-client  # backend-only Adventure with unstamped target/gate builds
cargo dev stack up --central ../baylee-central   # the same, with Central, its website, the Tower authority and Daily/Weekly tasks (see below)
cargo dev stack status                        # check liveness of the local stack
cargo dev stack fail-worker --slot 1          # exercise Adventure failover once in a running --world stack
cargo dev stack client [--monitor INDEX]          # open an interactive client against the running local stack
cargo dev stack down                          # stop the local stack and verify its ports closed
cargo build -p baylee-engine-local            # build the sibling engine before running a desktop client directly
cargo run -p baylee-client
BAYLEE_REPLAY=<record or tape file> cargo run -p baylee-client   # a replay, every perspective (report records: never commit them)
BAYLEE_DEV_CONTROL=28770 cargo run -p baylee-client --features dev-control
BAYLEE_DEV_CONTROL=28770 BEVY_ASSET_ROOT=$PWD cargo run -p baylee-client --features dev-control,dev-reload
trunk serve index.html --release          # in crates/baylee-client/
BAYLEE_AUTH_MODE=guests ./target/debug/baylee-gateway  # set the same BAYLEE_AGENT_TOKEN in both process environments first
./target/debug/baylee-agent
./target/debug/baylee-engine-server       # dev harness, loopback
DATABASE_URL=… ./target/debug/baylee-gateway records export --out <new dir>   # anonymised complete game records (no game id, time or account) for training/balancing; the only input they may use (docs/privacy.md)
BAYLEE_PUBLIC_URL=https://<host> DATABASE_URL=… ./target/debug/baylee-gateway pool-facts --out <file>   # the legality facts (the /pool/facts table and the blocked cards) an AI runner's --facts file holds, written on a host that takes no guests; reads the database as it stands, opens no port, mode 0644 (docs/llm-seat.md §"Deck building")
trunk build index.html --release --locked --public-url /play/   # in crates/baylee-client/: the web build baylee-deploy stages and finish installs to /opt/baylee/web/play (trunk 0.22.3; Caddy: scripts/server/play.caddy; docs/client/browser.md §"Serving it at /play/")
cargo tools web smoke <dist>              # that build in headless Chrome, behind play.caddy's headers: it draws, leaves for baylee.app, finishes a sign-in, one tab plays, a phone is asked first (--software as CI)
cargo tools web keep <dist>               # that build over three visits, everything it asks for answered here: a game is kept, listed, watched and archived, a report carries a picture, a newer signed film is taken and a forged one refused
cargo tools web type <dist>               # that build on a phone's 844 × 390 with a finger: fields raise the keyboard on the tap and stand above it, and take composed text, accents, emoji, corrections, a paste, Enter and Escape
cargo tools web play <dist> --gateway 127.0.0.1:PORT   # that build plays the first turns against the house on a test gateway of this machine (guests on)
cargo dev staging push                    # the committed HEAD, built on the builder, signed and deployed on the staging machine (--force ends open games there; `status`, `key`; docs/staging.md)
cargo dev staging push --client           # include desktop packages, add --harness for filming
cargo dev staging push --client-only      # desktop packages alone, --no-mac or --no-linux to skip one
cargo dev staging client                  # install or update Baylee Staging for this user and open it
cargo dev staging client --harness        # install or update the separate filming build and open it
cargo dev android --run --device <serial>  # build the client as an APK, install and start it (--id for a second one, --env NAME=VALUE; docs/mobile.md)
adb forward tcp:28773 tcp:28770           # Android dev-control
cp .env.example .env                      # the client's BAYLEE_GATEWAY and DATABASE_URL
```

### Adventure

- `--world` starts `baylee-realm` with its own disposable database in the
  local PostgreSQL cluster. Two `baylee-world-server` processes connect
  through the gateway. The stack opens the client and announces
  `STACK_READY` only after the gateway reports a ready realm and both
  workers. With `--no-client`, open the client later with `cargo dev stack
  client`. You can combine `--world` with `--central`. For faster local
  checks without an owned Central, `--gate-profile` reuses unstamped
  `target/gate` builds. Central challenge certificates require the ordinary
  stamped build. A later `stack client` uses the chosen profile.
  - Local gateway names include their port. The debug client offers the
    Adventure stack's address in the gateway picker after sign-in. Use
    the [same state directory](../play/adventure.md#diagnose-and-exercise)
    for an extra client. The launcher never chooses a gateway for you.
  - [NPC dialogue and story writing](../play/adventure-stories.md) use
    authored text by default. To enable DeepSeek, supply the absolute path
    to a [private Adventure.env on
    Unix](../play/adventure-stories.md#local-adventureenv-on-unix) or
    select Keychain on macOS, and explicitly choose the model. Launching
    the stack or another client with a raw Adventure API key in the
    supervisor's environment is refused.
  - The [desktop Adventure check](e2e.md#a-guests-first-adventure) uses
    a separate guest stack to capture an actual trip from the editor
    through town and into the forest.
  - Set `BAYLEE_WORLD_CONTENT` to test the same local content file on the
    realm and workers. With it unset they use the built-in content.
    Set `BAYLEE_REALM_LOG=debug` and `BAYLEE_WORLD_LOG=debug` for more
    detailed logs. Look in `<state>/logs/` for `baylee-realm`, `baylee-world-server-1` and
    `baylee-world-server-2` output. `stack down` discards the database
    including its Adventure characters.
  - To exercise the loss of a host, use `stack fail-worker --slot 1` or
    `--slot 2` while players are connected. The supervisor retires that
    worker for the rest of the run. The command waits for a ready realm
    with one remaining worker. Check player state in the client and
    worker assignments in the logs. The command refuses to remove the
    last worker. A fresh `stack up --world` after `down` restores both.
    When using a custom `--state-dir`, pass it to every stack command.

### Accounts, Tower and tasks

- `cargo dev stack up` alone signs in guests only: no Central, no Tower, no
  tasks, and "Register" in the client would open the live website.
  `--central <checkout>` takes a sibling Baylee Central checkout and adds the
  rest, all on numeric loopback:
  - It builds the checkout's `central-service` with its profile-picture worker
    (`central-picture-worker`, staged beside it; without it every picture
    upload is refused; a moving picture also needs an ffmpeg with an AV1
    encoder), its site server and its website (`cargo xtask site` for the
    loopback endpoint, so the site calls no production host) and copies them
    into the state directory: the website is the checkout's, never a stale
    `target/site`, and a later build there does not change a running stack.
    The website's front needs `node` on `PATH`.
  - Central's assistant answers with its development model
    (`assistant_fake`), which calls no provider and needs no key, until an
    administrator saves the assistant's settings on the local website.
  - It makes a fresh Central database in the stack's own PostgreSQL (roles,
    migrations, runtime grants, the Tower award issuer) and one synthetic
    administrator, `dev_admin`. Its generated password is written to
    `<state>/central-account.json` (`0600`); the path is printed, the password
    never. The stack proves that account with the client's own code before it
    says ready, twice: right after Central is up it signs in and out again
    (the keys in the database and the service's meet only there), and with
    the gateway and its agent up it signs in, accepts Central's and the
    gateway's terms in force, is admitted at the gateway and asks it for its
    Tower capacity (`GET /tower`), which the gateway answers only once the
    Tower authority accepted it as a host and an agent has a Tower engine of
    the published cohort free. With `--central <checkout> --world`, that
    same account also checks the gateway's Adventure version and online
    status. It opens the authenticated world socket and waits up to 20
    seconds for a valid character creator or roster before closing the
    socket and signing out. This leaves the player free to create the first
    hero. A failed check stops startup and identifies the step.
    `dev_admin` has already accepted the terms when the client opens.
    An account registered on the local website sees its own terms sheet.
  - It publishes a playable Tower cohort for the staged `baylee-engine-tower`
    (every starter, the house's stand-in build at every stage) and runs
    `baylee-tower-service` for it.
  - The gateway runs `mixed` with open registration, bridged to that Central
    and hosting for that Tower authority; the client gets
    `BAYLEE_CENTRAL_DEV_ENDPOINT` and `BAYLEE_CENTRAL_WEB_ORIGIN`, so sign-in
    and "Register" stay local.
  - After the ready line it publishes tasks with the `challenge` publisher
    built from the same commit: today's Daily and this week's Weekly first
    (minutes), then `--stock-days` ahead (7 by default; 0 for none) and the
    Weekly Tower expedition, whose certification takes long. `status` shows
    each pass's last line; a failed pass is reported and the stack keeps
    running.

  With `--page PORT` Central also listens for Baylee's own page
  (`docs/central-login.md` §"Baylee's own page") on 28796 and takes it from
  `http://127.0.0.1:PORT` alone. Build the page once for a developer's Central
  (`BAYLEE_ACCOUNT_LOCAL=1 trunk build index.html --release --public-url /play/`
  in `crates/baylee-client`) and serve it there with `cargo tools web drive
  <dist> --own PORT`. Two made-up players, `page_one` and `page_two`, can sign in
  at the website with the password in `<state>/central-account.json`; for a ranked
  game between them build from a clean commit and with `BAYLEE_CATALOG_UPDATES=on`:
  Central hands a match only to a gateway that names its build and has filled its
  card table. Central's
  website needs a Node that runs TypeScript (22.18 or later; some distributions
  leave that part out).

  Ports: Central 28790, its browser API 28791, the site server 28792, the
  website 28794, Tower 28795, besides the gateway's 28766. They are fixed (the
  website's crypto module is built for the endpoint), so a second Central on
  the machine is refused before the build. `status` reports each part and the
  checkout, commit and branch the website was built from (a sibling checkout
  on an old branch serves an old website); `down` proves every listener
  closed. Everything is new at every `up`: the database
  and every secret live as long as the supervisor (two `0600` files in the
  state directory, the gateway's bridge and the account, are removed at stop),
  so an account registered on the website is gone after `down`. Only the
  staged task proofs are kept, in `<state>/challenge-stock/<build>`: a task
  names the exact engine build it was certified on, so a start on the same
  build republishes them at once, and a start on another build (every commit
  is one) certifies anew and removes the other build's, which the publisher
  would otherwise refuse the whole pass over.

  The database is provisioned by this workspace's `baylee-dev-provision`
  (`crates/baylee-dev-provision`), which links Central's server crates at the
  revision the workspace pins. The checkout must have that revision's
  migrations and `ops/grants.sql`; another one is refused by name, before the
  build or right after the migration.

## Build, test, gate

```bash
cargo fmt --all
DATABASE_URL=… cargo dev gate                 # full gate: fmt --check, clippy, nextest over what the diff reaches, validate, api (needs cargo-nextest)
DATABASE_URL=… cargo dev gate --workspace     # the same with every crate's tests, as `land` and CI run them
cargo dev gate reach [<path>…]                # which crates the gate would test for this diff (or these paths), and why; runs nothing
cargo dev gate rules                          # while working: fmt, lint-rules, test-rules, validate (if data/scryfall-cache)
cargo dev gate touched [<rev>]                # fmt + clippy on changed files only; not a gate
DATABASE_URL=… cargo dev gate features        # non-default desktop and server features
cargo dev gate shipped-features               # release graphs: verification hooks, workspace feature unification, Central server licence and advisory scope, Central grants copy
DATABASE_URL=… cargo dev gate processes       # a gateway with a real agent and real engines, from the first start to a killed supervisor: builds the three, runs the ignored `e2e_processes`; before every release
cargo dev central gate                        # same full gate with an owned synthetic PostgreSQL 18 fixture (Docker, else native: BAYLEE_FIXTURE_POSTGRES)
cargo dev central gate --features             # same feature gate with an owned synthetic PostgreSQL 18 fixture
cargo dev stack gate [--features] [--workspace] # full/feature gate with an owned native PostgreSQL 18 (no Docker)
cargo dev central integration --sign-in-only    # account migration, password and device sign-in, restore and renewal without ranked hosts
cargo dev central integration --challenges-only # only the real Daily/Weekly pipeline and recovery regressions
cargo dev central integration --ranked-only     # single-host ranked, a host that comes back, the ranked runners, and real mirrored engine failover and settlement
cargo dev central integration --ranked-only --next <folder> # the same, with the hosts updated to another build in the middle of their matches (docs/central-login.md)
cargo dev central integration --ai-players-only # only the ranked runners: two AI accounts with house minds play each other
cargo dev central chat                        # the chat between real clients over a real gateway and a real Central (docs/dev/e2e.md §"Chat between real clients")
cargo dev gate wasm                           # the browser client's crates for wasm32, warnings denied; part of `land`
cargo dev review                              # does HEAD hold somebody else's commits that the owner has not approved? (docs/staging.md); ask before a push to main by hand
DATABASE_URL=… cargo dev land [--check]       # full + features + wasm under the cargo lock, then ff-push to main
cargo dev --help                              # every development task (crates/baylee-dev); `cargo tools --help` the release/asset tools
cargo dev e2e [filter…] [--jobs N]            # the client's end-to-end tests: a real dev-control client per test (docs/dev/e2e.md); local, not CI
cargo dev lan-network [--sudo]                # the LAN party reached over a network of its own (Linux; docs/play/lan-party.md); before every release, by hand: neither gate nor CI runs it
cargo dev account-page                        # the account's worker in a headless Chrome or Chromium (--browser, or BAYLEE_BROWSER), against a stand-in Central
cargo dev api [check]                         # write (check) the API documents in docs/api/ from the servers' sources
cargo dev api serve [--port 28768]            # those documents in Swagger UI, on 127.0.0.1 only
```

### Playing the table matrix

Use a local PostgreSQL 18 database with `DATABASE_URL` set as for the
gateway tests. The ordinary run checks the [combinations](../client-lobby.md#tables-and-teams)
and plays two short games with the harness's attached runner. For the
long run build the two engine variants separately in the same profile.
With Cargo's default target directory, run these from the workspace root.

```sh
cargo build --profile gate -p baylee-agent -p baylee-engine-server
cp target/gate/baylee-engine-server target/gate/baylee-engine-server-loops
cargo build --profile gate -p baylee-engine-server --no-default-features
cargo test --profile gate -p baylee-gateway --test e2e e2e_modes::every_kind -- --ignored --nocapture
cargo test --profile gate -p baylee-gateway --test e2e e2e_modes::every_table -- --ignored --nocapture
cargo test --profile gate -p baylee-gateway --test e2e e2e_modes::lifecycle -- --ignored --nocapture --test-threads=1
cargo test --profile gate -p baylee-gateway --test e2e e2e_modes::traitor -- --ignored --nocapture
cargo test --profile gate -p baylee-gateway --test e2e e2e_modes::balance -- --ignored --nocapture
```

`every_kind` samples the combinations. `every_table` plays each allowed
row five times, with at most eight games at once. Each line gives the kind,
chairs, switches (P for Planechase, L for lands, S for the same list),
format, recorded seed, turns, seconds, ending and winning chairs from zero.
For Limited it plays the host's first pairing. A house mind answers the
host's socket. The other chairs use Steady with search off so a decision
can be checked against the record without a wall clock. The Unix lifecycle
tests interrupt the test's own processes. The four-socket Traitor test
checks the private deal and forces a solo win by having the Baron leave
first. The balance run uses equal decks inside the engine and needs no
servers.

To repeat a failing combination, set `BAYLEE_MATRIX_ROWS` to the zero-based
row numbers on the failure lines, separated by commas. The gateway chooses
fresh seeds. For the entire grid including refusals, run the ignored
`e2e_modes::cases::print_table` test with `--nocapture`.

An eliminated host can leave a game to the house. The matrix counts
`nobody is left` as a failure even though the
[house's time and answer limits](../house-ai/search.md#foresight-at-a-host)
are deliberate. A fresh seed does not erase the first result.

### Which checks run

The gates check the compiler against `rust-toolchain.toml` before
building. `cargo dev gate reach` just explains the scope.

On a branch, the full gate selects tests from the diff against the
merge base with `origin/main`. It includes dependent crates and files
read from outside a crate. Changes to shared build inputs or an
uncertain scope can select everything. See [reach.rs](../../crates/baylee-dev/src/reach.rs).
Formatting, workspace clippy, bench smoke tests, validation and the API
check run regardless of the selected crates.

`--workspace` includes every crate. The slow tests in `LOCAL_TO_THEIR_PATH`
can still be left out when their inputs are unchanged. Use `--all` or
`BAYLEE_GATE_ALL=1` to include them. The gate lists skipped tests.
Reserve that list for inherently expensive work.

To reproduce a gate failure use
`BAYLEE_BUILD_STAMP=none cargo nextest run --cargo-profile gate …`.
The gate profile optimizes selected crates and omits debug information.
An unstamped build avoids relinking on every commit. See the
[local gate measurements](../history/2026-11-13-gate.md).

- `run::cargo` restores the caller's environment so a dependency's build script sees the same inputs as a direct invocation.
- The full and feature gates use [sccache](https://github.com/mozilla/sccache) if installed. They respect `RUSTC_WRAPPER`. Use `BAYLEE_SCCACHE=0` to opt out or `sccache --show-stats` to check reuse.
- Linux links gate tests at a fixed address so each test process can share the card tables. Keep this setting out of shipped builds.
- Nextest runs libraries, binaries, tests and examples. Run benches once in Criterion test mode under `bench-smoke`, since nextest's `--bench` starts a measurement. Register new smoke targets in [gate.rs](../../crates/baylee-dev/src/gate.rs).
- `lint-rules` and `test-rules` exclude the desktop client. Run the full and feature gates before landing.

### Feature combinations

Run the development matrix locally with `cargo dev gate features`.
Workspace defaults miss these combinations. CI's `shipped-features`
checks release graphs for unwanted hooks. It does not exercise development
features. Avoid `--all-features` because it unifies unrelated configurations.

- `dev-control`, `dev-reload` and `dev-dylink` belong to desktop development. The gateway has `dev-table` and client core has `test-support`.
- Engine `fuzz` exposes the fingerprint and projection checks. Card mutation belongs to tests. See [verification hooks](../cards/verification-hooks.md).
- Game hosting enables engine `fork` through `foresight` for the house search. Measure with `cargo bench -p baylee-engine --features fork --bench fork`.
- Keep gamehost `simulation` out of hosting crates and workspace defaults. It exposes training and evaluation hooks. Training enables it through `baylee-train/onnx`.

### API documents and landing

`cargo dev api` generates the gateway and feedback specifications from
handler comments and type annotations with oas-forge. Use `@route`,
`@return`, `@summary`, `@description` and `/// @openapi` on types.
Put developer notes below `@internal` and wrap type and fragment names
in backticks. The gate checks for stale output and compares documented
routes with registered routes. Swagger UI uses a pinned version from
jsDelivr with subresource integrity.

`cargo dev land` runs the full workspace, feature and browser gates,
then fast-forwards main. It never rebases or force-pushes. Check
[the CI requirements](../releasing/ci.md) before tagging that commit.
`cargo dev ci-groups` lists the groups. To run one locally use

```bash
BAYLEE_BUILD_STAMP=none cargo dev ci-groups run <group> -- nextest run --cargo-profile gate --lib --bins --tests --examples
```

- macOS uses `-Csplit-debuginfo=packed`. If builds slow down, check the size of `target/debug/deps`.
- Without `RUST_LOG=info` a gateway writes errors alone, and an agent warnings, errors and the beginning and end of each engine.

## Single tests

Engine tests: `crates/baylee-engine/src/engine/*_tests.rs` plus `combo_tests/`; filter by module path. The card tests lie in `card_tests/` (one module per card, at the card's own path: `card_tests/<type>/<dir>/<slug>.rs` for `cards/<type>/<dir>/<slug>.rs`; helpers in `card_tests/<type>.rs`) but compile in test crates of their own, `baylee-card-tests-<part>`, one per `card_tests/shard_<part>.rs`; `baylee-card-testkit` is what they share (`docs/cards/cards.md` §"Where a card test compiles").

```bash
cargo test -p baylee-engine keyword_tests
cargo test -p baylee-engine --lib -- --exact engine::keyword_tests::no_card_claims_a_keyword_the_engine_ignores
cargo test -p baylee-engine --lib -- --list
cargo test -p baylee-card-tests-instants-1 lightning_bolt          # one card's tests, in its crate
cargo test -p 'baylee-card-tests-*'                               # every card test
cargo dev gate processes                                          # the gateway, an agent and engines as programs of their own
cargo test -p baylee-catalog --test cardtext_provenance -- --ignored
cargo bench -p baylee-engine --bench basics -- --quick   # vs docs/dev/perf-baseline.md
BAYLEE_ABILITY_LOG=<dir> cargo test -p baylee-engine -p 'baylee-card-tests-*' --lib   # which abilities fired, per test; BAYLEE_MUTATE=<card>:<index> takes one away (docs/cards/verification-hooks.md)
```

## xtask

No `cargo xtask` alias exists; every line below follows `cargo run -p xtask --`.

```text
codegen [--check | --tables | --registry]  # narrow modes need no corpus
codegen --reclaim "<card>" --scripts <upstream-cardsfolder> [--check]
codegen --promote-generated "<card>" --scripts <upstream-cardsfolder> [--check]
codegen --complete-stub "<card>" --scripts <upstream-cardsfolder> [--check]
codegen --complete-partial "<card>" --scripts <upstream-cardsfolder> [--check]
codegen --hold-back "<card>" --hold-back-reason "<review finding>" [--check]
codegen --hold-back-file <names.txt> --hold-back-reason "<review finding>" [--check]
validate
ledger [--check]                  # assign CardIndex; --check writes nothing
unbuilt [--check] [--cache <dir>]  # the facts of every card with no file (docs/cards/card-identity.md); after the ledger grows
adopt --name "<card>"             # hand-own a generated card
refresh-oracle
scryfall-cache                    # fill the payload cache for the pool (bulk)
scryfall-cache --names <names.txt>   # exactly these cards, in the pool or not (bulk first)
wanted <export.tsv>…               # the cards to write next, by how many accounts wait for them
explain --name "<card>" [--blockers]
batch --count 25 [--dry-run]
batch --card "<card>" [--card "<card>"] [--dry-run | --check]
card-batch --cards "A,B"
transcode-report [--stubs] [--list-read] [--blockers] [--dump <path>]   # --dump: every read script's output, to diff two readers
cross-read
cr-check
pool-dump --out <path>            # refactor diffs
decks-import [--archive <path>] [--refresh]   # MTGJSON precons → data/decks/precon (docs/play/precons.md)
decks-status [--check]            # STATUS.tsv (training) + the gateway's offered list; rerun when a precon unlocks or is withdrawn (the xtask test says so)
dev-table --seats 4 --ai sharp [--play] [--teams 1,1,2] [--bridge house|scripted|anthropic[:<model>]|openai:<model>|profile:<name>]
```

- `dev-table` skips only sign-in and deck-pick (username `dev`, gateway HTTP, sends `ready`/`start`, real sockets). `--teams`: sides in seat order (`0` = alone), three chairs minimum. `--bridge profile:<name>` seats `baylee-seat join --profile <name>`: that profile of the seat's settings file, under its caps (`docs/llm-seat.md`).
- `codegen`/`explain`/`card-batch` read the external GPL card-script reference (`NOTICE`): `--scripts`, `BAYLEE_CARD_SCRIPTS`, or a `cardsfolder` within five levels of the repo's parent (hidden dirs, `target`, `node_modules` skipped), preferring one in a checkout whose git `origin` is github.com/Card-Forge/forge over a fork, else the first hit; stderr names the choice. A fork beside upstream: name the upstream one with `BAYLEE_CARD_SCRIPTS`. Never copy it in.
- `cr-check` finds the Comprehensive Rules the same three ways (`--rules`, `BAYLEE_COMP_RULES`, `MagicCompRules*.txt`); none = no check. Never vendor it (`docs/legal.md`). A line using a heading word must cite under it (keyword action `701.N`, keyword ability `702.N`). Sections renumber: look numbers up, never recall them. Record an old wrong citation without `CR`.
- Scryfall: `fetch_named` answers cached payloads from disk, else fetches one card. Every command that asks for a list of names (`codegen`, `batch`, `card-batch`, `land-report`, `scryfall-cache`) first fills the cache in bulk when 50 or more are missing (`scryfall::fill_from_bulk`, `oracle_cards`), matched on ledger `oracle_id`, never name. Bulk never fails; gaps fetch singly.
- The pause before a request follows Scryfall's limits (`scryfall/pace.rs`, `docs/legal.md` item 3): 500 ms before `/cards/named`, `/cards/search`, `/cards/random` and `/cards/collection`, 100 ms before the rest. A 429 waits as long as its `Retry-After` says, else 60 s; past ten minutes the run stops. The pause holds within one process: never run two fetchers at once.
- `scryfall-cache --names <names.txt>`: one name per line (`A // B` or the front face, filed under the whole name; `#` comments), for cards on their way into the pool. It leaves held payloads alone, asks singly only for what the feed lacks and by exact name only, and lists the names Scryfall does not know at the end (exit 0). A failed download or a refusing API ends the run non-zero; run it again later.
- `data/scryfall-cache` (`--cache` default) is gitignored; copy it into a fresh worktree or codegen fails at the lines stage.
- Never run full `codegen` without the corpus: it rewrites every machine-owned card as a stub. `--tables` regenerates the four compiled-pool tables after a hand-edited card or a `baylee_cards_codegen::lines` change. A newly added hand-owned card first needs `--registry`: it reconciles placement, the card module list and registry, and preserves every existing implementation. Rebuild and run `--tables` afterwards so the compiled-pool tables include the new card.
- `wanted` takes the lists an administrator copies from "Wanted cards" in the
  client (`docs/client-lobby/admin.md`), adds several gateways up and prints one
  list without what this checkout plays by now: Oracle id, name, set, accounts,
  decks, and why the card is held back or read in part, where that is known.
  Its names go into `batch --card`.
- `batch --count N` measures the current reader's reach and selects eligible
  paper admissions in ledger order. `batch --card "<card>"` takes an explicit
  selection. The admission pass renders those sources, adds their pool and
  registry entries, and files new tokens they reference. After rebuilding the
  pool, the command regenerates and checks the compiled tables, verifies the
  same selection against its pinned printings, and runs `validate`. An
  explicit selection is reusable with `--check`. Keep the working tree's
  `data/scryfall-cache` populated for the compiled tables and validation.
  Reviewed existing stubs use the separate `codegen --complete-stub` command.
- `codegen --reclaim` returns only explicitly named `Implemented` cards to
  generator ownership after their readers catch up. Repeat the flag to select
  several. It uses cached pinned printings and existing subtype assignments,
  requires a complete local script read and accepted canonical card tests,
  and rejects identity or path changes and coverage demotion before writing
  any card. It rechecks all planned sources before its first write. `--check`
  prints complete source diffs without writing cards and exits nonzero when
  changes remain. It never downloads, moves files, or writes other cards,
  registries, indices or tables; follow an applied transfer with
  `codegen --tables` and the card tests, validation and gates.
- `codegen --promote-generated` changes only explicitly named, finished
  machine-owned cards from `Generated` to `Implemented` after their canonical
  tests are accepted. It shares reclamation's pinned printing, Oracle,
  identity, path and whole-selection preflight checks; it does not turn a
  partial read into a complete one or bypass the honest-stub rule. `--check`
  prints the selected diffs without writing and exits nonzero while changes
  remain. Applying writes only those selected card files, never unrelated
  cards, tables, registries or indices; run `codegen --tables` separately and
  then the card tests, validation and gates. The full contract is in
  `docs/cards/cards.md`.
- `codegen --complete-partial` takes explicitly named, audited hand-owned
  `Partial` cards and plans their fully read generator output against their
  cached pinned printings. Repeat the flag to select several. The preview
  exits nonzero while there are changes. After applying, use the same
  selection with `--check` to verify the output byte for byte. Run
  `codegen --tables` separately. The full contract is in `docs/cards/cards.md`.
- `codegen --complete-stub` finishes only explicitly named existing
  machine-owned stubs whose local scripts are now fully read. Repeat the flag
  for multiple names. It shares reclamation's pinned printing/Oracle/index/path
  checks and whole-selection preflight, but does not accept hand-owned,
  Partial or completed generated inputs. The normal renderer emits `Generated`
  when canonical tests are absent or held, and `Implemented` when accepted.
  `--check` prints full diffs, writes no cards and exits nonzero for pending
  changes. Applying writes only those selected stub paths; it never downloads,
  adopts a card, or changes tables, registries or the index. Use `--tables`
  separately after the reviewed completion. Once completed, the card is no
  longer eligible for this stub-only mode.
- `codegen --hold-back` restores only selected reviewed cards to canonical
  `Coverage::Unimplemented` stubs, recording the required reason as a generated
  comment and removing every ability and keyword. Repeat the flag or use
  `--hold-back-file` (one name per line, blanks and `#` comments skipped).
  It reads the ledger, existing subtype assignments and cached **pinned**
  printings only; missing or mismatched printings fail before any card is
  written. Finished machine-owned cards are refused: fix their reader first.
  Existing file locations, unrelated cards and tables stay untouched. `--check`
  compares the selected output without writing; follow a restoration with
  `codegen --tables` to update the compiled-pool tables.
- Codegen (even `--check`) never runs in CI; `validate` checks committed cards.

## Client development

- `dev-control` is a loopback HTTP harness (input, `/state`, `/screenshot`; `/timescale /pause /step` drive `Time<Virtual>`, zero refused). Compile-time only; never ship it. `docs/client/harness.md` §"Driving the client without its window".
- `dev-reload` hot-reloads embedded WGSL; needs `BEVY_ASSET_ROOT` and `BAYLEE_DEV_CONTROL`. `docs/client/harness.md` §"Editing a shader without stopping the game".
- A release's Android test package is built with `cargo dev mobile-release android`, sent with its `--send` and signed and published as `android/v<version>` by the workflow `android.yml` (`--sign` signs it by hand instead); `--trial` builds one for an emulator. See [the steps](../mobile.md#the-android-package-of-a-release). The macOS-only feature `android-agent` adds `android-follow`, with which the release Mac can do these steps itself ([setup](../mobile.md#optional-let-the-release-mac-do-it)). iOS builds remain experimental.
- When working on the browser client, build `--release`. It renders via WebGPU (bevy feature `webgpu`); `webgl2` instead puts wgpu on GL. Shaders stay in the GL budget (uniforms only; no storage buffers, texture arrays, `bitCount`); a commit exceeding it says so.
