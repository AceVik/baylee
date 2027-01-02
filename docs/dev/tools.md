# Native development tools

[Documentation](../README.md) › Working here

**What this is.** A guide to the Rust maintenance tools in `baylee-tools`.
**For** developers working on assets, data, documentation and releases.

**In short.** Start with `cargo tools --help`. For building or testing the
game, use [development commands](../dev/commands.md). For workstation metrics,
use [Baylee Pulse](workstation-monitor.md).

The `tools` profile optimises image/audio kernels and keeps panic unwinding
for native mount cleanup. It does not change the game's build profiles.
Python remains only for PyTorch models, tensor execution and their direct tests
in `tools/trainer`. Training orchestration, packing, admission, monitoring and
other operational work use `baylee-train-ops` in Rust (see
[`trained-ai.md`](../trained-ai.md#native-experiment-control-and-ppo-admission));
the developer tasks that were shell scripts are `cargo dev` (below).

```bash
cargo build --locked --profile tools -p baylee-tools
```

Run `cargo tools <group> …` (the alias in `.cargo/config.toml` for
`cargo run --locked --profile tools -p baylee-tools --`). It infers the
nearest Baylee workspace from the working directory; `--root PATH` before the
group selects one explicitly.
The helper's stdout belongs to its result (JSON, paths, checksums or TSV);
diagnostics go to stderr. CLI arguments, especially account passwords, must
not be copied into transcripts. No command is automatically authorised to
contact production or run a release.

## Documentation

`cargo tools docs check` finds every reference to a page, section or anchor
that does not exist: in the Markdown pages and in the comments and strings of
the code. It says which file and line names what, and the nearest thing there
is. It takes two seconds.

The same `check` also reads every tracked text file, pages of history
included, and fails on a path into a person's home directory (`/home/…`,
`/Users/…`, but for CI's runners and the invented people of tests) and on an
address at a private mail provider (`tools/docs-check/src/personal.rs`). It
names nobody, and says where a finding is without repeating it. Write `~/…`,
`<user>@<server>` and addresses at `example.org` instead.

- **A new fault** stops the gate. Put it right; a name made up for an example
  has `docs-check: example` in a comment above it.
- **A page or section moves:** move it, write one rule into
  `docs/moved.toml`, run `cargo tools docs fix`, read the diff, and commit all
  of it together.
- **A page of Central's** is written `central:docs/gateways/ranked.md` and looked up in
  the Central revision Baylee is pinned to.
- **The faults from before** stand in `docs/check-known.txt`, which only gets
  shorter. After putting one right, run `cargo tools docs known`.

Everything else, the rules' format and what the kinds mean, is in
[Central's page about the check](https://github.com/AceVik/baylee-central/blob/main/docs/docs-check.md),
because the check is a crate there. `tools/docs-check` calls it, in a workspace
of its own. When Central's pin moves, its revision moves too.

What the check knows about this repository is in `docs/check.toml`: the pages a
program reads, and which page a section means in the client's code.

## European Highlander check

`cargo tools highlander` compares the checked-in
[European Highlander bans](../play/banlists-and-formats.md#european-highlander)
with the [council rules](https://europeanhighlander.eu/rules/). It reads
only that HTTPS page, with the reader a gateway uses (crate
`baylee-banlists`), and the local snapshot. A missing entry, a page the reader
does not understand, a changed group or trial and a trial that ended fail the
check. A gateway takes a changed list by itself; the snapshot is what a new one
starts with, so update its lists and `EUROPEAN_BANS_SINCE` together.

`.github/workflows/highlander.yml` runs the check on the 1st and 15th of
each month at 17:29 UTC and supports manual dispatch. The workflow has
read-only permissions and uses no deployment credentials. No network
access to the council site occurs in a game or a unit test.

## Paper ban lists check

`cargo tools ban-lists --gateway URL [FORMAT…]` compares
[Wizards' page](https://magic.wizards.com/en/banned-restricted-list) with what
a gateway says (`GET /bans`): Standard, Pioneer, Modern, Legacy, Vintage,
Pauper and Commander. It changes nothing and fails on a difference, which
means that the gateway's card feed is behind or that the feed and the page
disagree. A misspelt name on the page is said and is no difference. An entry
with a remark ("only in …") is named and not compared. Cards the page bans in
one sentence for a whole group (ante, Conspiracy, stickers and Attractions,
depictions) are counted, not named: they are the ones Vintage bans.

## Script replacements

| Former script | Rust command |
| --- | --- |
| `scripts/devctl/recording.py` | `cargo tools recording record`, `encode`, `status`, `stop` |
| `scripts/shell/*.py` | `cargo tools shell` (client driving, screenshots, layouts and input checks) |
| `scripts/release/ci_artifacts.py`, `pe_icon.py` | `cargo tools release resolve`, `verify-run`, `write`, `verify`, `installer-sums`, `pe-icon` |
| `scripts/release/check-installers.sh` | `cargo tools release check-installers [--install] TARGET VERSION` |
| `scripts/release/sign-archives.sh` | `baylee-update-sign release DIR --version VERSION --commit SHA` (crates/baylee-update) |
| `scripts/package-client.sh`, `package-installers.sh` | `cargo tools package client`, `package installers` |
| `scripts/installers/make-art.py`, `tools.sh`, DMG settings | `cargo tools installers art`, `tools`, `dmg`, `check-dmg-layout` |
| `scripts/site/card_status.py`, `stamp.py`, `impressum_blob.py` | `cargo tools site card-status`, `stamp`, `impressum-blob`, `check` |
| `scripts/forge/*.py` | `cargo tools forge read-adventure-save`, `parse-friend-list`, `resolve-printings`, `to-deck-rows` |
| `.claude/hooks/*.py` | `cargo tools hooks card-test-debt`, `require-card-tests` |
| `art/baylee/lantern.py` | `cargo tools art lantern` (native glTF generation) |
| none | `cargo tools art lobby-table [--check]` (the shapes of the things on the lobby's table; `art/baylee/lobby/README.md`) |
| none | `cargo tools art diagrams [--check]` (the drawn diagrams of the documentation, in their colours for dark and light; `docs/dev/style.md`) |
| `scripts/perf/gpu-intervals.rs` (built by hand with `rustc`) | `cargo tools perf gpu-intervals TABLE [PROCESS]` (sums an exported Metal GPU trace; `docs/client/perf-client.md`) |
| `scripts/server/baylee-deploy`, `baylee-invite`, `baylee-reboot` and their JSON reader | `baylee-deploy`, `baylee-reboot`, and `baylee-invite`, which since the open beta (10.11.2026) only says the closed beta's keys are gone (crate baylee-ops) |
| `scripts/macos-runner/runner.sh` | `baylee-macos-runner` (crate baylee-runner) |
| `scripts/gate*.sh`, `land.sh`, `ci-changes.sh`, `deploy.sh` | `cargo dev gate [rules\|touched\|features\|shipped-features\|processes\|wasm]`, `land`, `ci-changes`, `deploy` |
| `scripts/mobile/*.sh` | `cargo dev android [env]`, `ios-sim`, `serve-lan` |
| `scripts/test-keyring-linux.sh`, `test-central-*.ps1` | `cargo dev keyring-linux`, `central db\|integration\|client` |

`cargo dev` (crates/baylee-dev) is the developer tasks' binary: small, with no
workspace dependency, so a gate compiles it in seconds. What a local Central
and Tower need of heavy crates (Central's server side at the pinned revision,
the Tower store) is therefore a binary of its own, `baylee-dev-provision`
(crates/baylee-dev-provision): `cargo dev stack up --central` builds it once
and talks to it over stdin and stdout (`docs/dev/commands.md` §"Running"): it
fills Central's and the Tower's databases, and then signs the stack's one
account in with the client's own code, up to the gateway's answer about its
Tower hosting. It is loopback development only and no shipped binary links
it.

`cargo dev stack up --world` stages the Adventure realm and world worker
binaries beside the gateway. Startup waits for `GET /health` to report
the realm online and both workers connected. Each worker can host all twelve
starter zones. The supervisor generates separate realm and worker credentials
for this run and gives the gateway both in its environment. Each outbound
service gets its own credential. The realm also receives the connection
string for its database. The worker logs have distinct names. `stack fail-worker` sends
a request to the running supervisor, which kills and reaps exactly one
owned worker by child handle. It never signals a PID from a file. Unexpected
exits still fail the run. See [running the local stack](../dev/commands.md#running).

The cheap-model card
lanes (`scripts/llm/`, `tools/cardbatch/`, `baylee-tools llm` and `cardbatch`)
were removed on 20.10.2026; cards are written by the batch's author model and
reviewed by another (`docs/cards/cards.md`). Python remains only in
`tools/trainer`. Historical reports retain original command names as evidence
of how their measurements were made; they are not current instructions.

Trunk calls the internal `cargo dev web-staging` hook on the staged index.
It moves the WebAssembly integrity digest to the bootstrap script before
publication. The hook fails if Trunk's generated markup no longer matches. It also
lays the page's films and music beside it, and the account's worker, which it builds
(`docs/central-login.md` §"The account's worker in a page").

`cargo tools web smoke <dist>` starts a built browser client in headless
Chrome, under the headers of `scripts/server/play.caddy`, and walks through its
first minute (`docs/client/browser.md` §"Serving it at /play/").
`cargo tools web keep
<dist>` looks at what the page keeps from one visit to the next, `cargo tools web
type <dist>` types into it by finger on a phone lying on its side, and `cargo
tools web play <dist> --gateway 127.0.0.1:PORT` plays the first turns against the
house there.

`web type` makes the touches, the composed text (Japanese, accents, emoji), the
corrected words and the paste over the browser's own protocol, and reads what
the game understood from a report that is sent and from fields opened again. It
raises no real keyboard: that the focus is given while the finger's event is
handled, which is when a browser raises one, and that the field stands above the
part a keyboard would cover, is what it can say. A phone and Safari have to be
tried by hand (`docs/client/browser.md` §"In the browser").

`cargo tools web drive <dist> --gateway 127.0.0.1:PORT` opens the same build in
the same browser and obeys one order per line on standard input, for looking at
it and for measuring it: `go`, `drawn`, `click x y`, `drag`, `wheel`, `key`,
`type`, `typefile PATH` (what a file holds, and no log repeats), `phone W H` (a finger
for a pointer), `tap x y [SECONDS]`, `compose TEXT` (what an input method shows; `type`
ends it), `shot NAME`, `size W H`, `eval JS`, `cdp METHOD JSON` (the browser's own
protocol: reduced motion, a slow network), `log`, `complaints`, `files`, `quit`.
`--own PORT` in place of `--gateway` serves it as Baylee's own page instead, at `/`
and under the headers of `scripts/server/play-app.caddy`, against a Central on this
machine (`--central`, `--listener`, `--site`; by default the addresses of `cargo dev
stack up --central … --page PORT`) and the gateways named with `--gateways`.
A second `web drive` with `--own PORT --served` opens another browser on the page the
first one serves, for a second player.
`web serve <dist> --own PORT` only serves the page like that and opens no browser, for
Firefox and Safari, until its standard input ends.
`web site [ORIGIN] [--gateways FILE]` asks the page as it is served, over HTTP/2, and
holds every header to that snippet; `web gateways FILE` keeps the line of gateways
that Central's printer writes, if it is one line and nothing else.
The snippet itself is tried in a real Caddy with `BAYLEE_CADDY=/path/to/caddy cargo
nextest run -p baylee-ops --run-ignored all -E 'test(real_caddy)'`.
`watch SECONDS` says what the pictures drawn meanwhile cost: how many a second
beside the display's own refreshes, the time between them, the main thread's and
the GPU's time for each (median, 95th, 99th percentile, most) and the long tasks.
`profile SECONDS [ORDER]` samples the main thread, from just before `ORDER` is
obeyed, and says what each function cost and what the longest stretches of work
were made of; a build has names when `wasm-opt` is given `-g`.
Requests outside `/play/` go to the gateway, which has to be on this machine.
`--scale 2` is a display of two pixels to each logical one.

Current landing runs the full gate, the desktop/server feature gate and
`cargo dev gate wasm`. Android is a test version with a release of its own after
the tag (`docs/mobile.md`); iOS support is coming soon. The mobile commands stay
outside CI and release requirements
(`docs/releasing.md`). Development features run only locally;
CI's `cargo dev gate shipped-features` only checks that test hooks cannot
reach shipped feature graphs.

## One client on every platform

```bash
cargo tools platform                  # places per crate against their ceilings; fails like the test
cargo tools platform list --unmarked --krate baylee-client
cargo tools platform lower            # after removing places: writes the lower numbers
```

What counts and why: `docs/client.md` §"One client on every platform".

`cargo tools platform check` also runs the device seal build script with
an empty tool path for Linux, Windows, Android, iOS and the browser. Each
run must leave the output directory empty and emit no link instructions.
The check reads the non-macOS products already built in Cargo's target
directory, including the archives in `package`. Pass `--artifact <path>`
to check an additional non-macOS archive or staging directory.

## Tower preparation

`cargo tools prints --catalog PATH --cache PATH --output PATH [--fetch]` builds
the client's exact-edition Tower language palette. Export the source JSON with
`cargo run -p baylee-tower-content --features cli -- --catalog`. The default reads
only cached public metadata; `--fetch` explicitly permits missing records from
Scryfall, serially with a 150 ms minimum interval, bounded bodies/timeouts and
no redirects. Only identical Oracle identity, edition and collector number with
a usable German scan form a pair. Missing translations remain English. Review
the JSON and update `assets/tower/print-languages.md` after regenerating it; the
tool never downloads or packages card images.

`cargo dev tower check` validates the versioned recipe/resale/execution reference
corpus without compiling or running the engine. `fixtures` exports its inputs;
`compare PATH` checks complete results from a future production adapter;
`pacing --wins 8 --defeats 5 --win-per-mille 500` evaluates an explicitly
hypothetical independent-win model. These commands are offline and read-only.
They do not prove live Tower correctness or binary feature exclusion. Contracts,
limits, exact commands and deferred integration checks are documented in
[`history/2026-12-30-proposals/tower-echoes-preparation.md`](../history/2026-12-30-proposals/tower-echoes-preparation.md).

## Dev-control

The protocol, isolation rules and input timing are in
[the client
documentation](../client/harness.md#driving-the-client-without-its-window). The
short agent guide is
[.claude/skills/dev-control/SKILL.md](../../.claude/skills/dev-control/SKILL.md). Build the feature once, then launch an isolated, silent client. Keep the shared Cargo lock and never run competing heavy builds or stop shared
Postgres. The helper sends input only to the loopback dev-control socket;
it does not automate OS input.

```bash
cargo run --profile tools -p baylee-tools -- recording record --duration-ms 3000 --fps 15 --format all --diff
```

```bash
cargo run --profile tools -p baylee-tools -- recording encode /tmp/baylee-recording-UUID --format all --diff
```

Raw PNGs and their timestamp ledger remain authoritative. MP4 (`preview-CADENCE.mp4` and 1 FPS `preview-step.mp4`), GIF/WebP, contact
sheets and pixel differences make a transition easier to inspect, but dropped
samples and ordinary animated pixels limit any flicker conclusion. Include a
paused control, inspect real frames, and retain incomplete/drop metadata.
Encoding and image utilities require only their documented native tools,
never a Python runtime or a hidden Python subprocess.

## Website and private data

```bash
cargo run --profile tools -p baylee-tools -- site card-status --rev origin/main --fetch-bulk
```

```bash
cargo run --profile tools -p baylee-tools -- site stamp --check
```

```bash
cargo run --profile tools -p baylee-tools -- site check
```

```bash
cargo run --profile tools -p baylee-tools -- site showcase --fetch-bulk
```

`site showcase` proves the showcase decks every published picture is dealt
from hold no Universes Beyond printing (`docs/dev/media.md` §"Pictures for
publication").

```bash
cargo run --profile tools -p baylee-tools -- site pictures --fetch-bulk target/site-film/hero/pictures-*.json
cargo run --profile tools -p baylee-tools -- site film target/site-film/hero/take --name hero --cut 24
cargo run --profile tools -p baylee-tools -- site join TAKE_A TAKE_B --dissolve 10 --out target/site-film/joined/take
```

The website's loops are made with these three. `site pictures` holds every
card picture a filmed client had loaded to the same rule as `site showcase`.
`site film` turns a take of the client's recorder into the AVIF loops and the
WebP posters, and measures them. `site join` puts several takes one after the
other (`docs/dev/media.md` §"Film a scene for the website").
The [README picture index](../images/readme/README.md) lists the separate
screenshots and their credits.

```bash
cargo run --profile tools -p baylee-tools -- site qr https://ko-fi.com/acevik /tmp/ko-fi.svg
```

`site qr` writes a plain `https://` address as a QR code in an SVG file (one
path of dark runs inside the four-module quiet zone, the client's own encoder
and error-correction level). Baylee Central's website carries its fixed codes
as such files, because its pages compute no picture in the browser and its
build takes no package for three codes.

Impressum generation accepts private JSON and an output path outside every
repository path; it never logs the fields or their values. Use fictional
fixtures for tests. Do not commit personal data or generated private blobs.
The public script/feedback decoder must retain the same blob version and
constants. The public card catalog is read from a committed revision, keeps
its ledger/coverage consistency checks and excludes disallowed images.

## The server's commands

`baylee-deploy`, `baylee-invite`, `baylee-reboot` and `baylee-orders` are the binaries of crate
`baylee-ops`, installed into `/usr/local/sbin` by every stage. `baylee-invite`
made the closed beta's keys; since the open beta it says they are gone and
runs nothing, and it is installed only so that the deploy already on a
server, which stages it by name, replaces the old wrapper with it. A later
release removes it once every server has run that deploy. They read the
gateway's health and info JSON themselves: counts must be nonnegative
integers, and missing, malformed or oversized state counts as unknown, so the
deploy and the reboot keep waiting. `local_running` falls back to `running`
only when that field is absent. Their tests (`crates/baylee-ops/tests`) stand
in the machine's commands on PATH and check what would run.

## baylee-lab: lab tables from a job file

`baylee-lab` (crate `baylee-lab`) plays batches of lab tables
(`docs/protocol/chairs.md` §"Lab tables") on a gateway, to measure what
plays a seat (the house at a level, a trained net, a language model)
against what plays another. The account behind the session must be one of
the gateway's `BAYLEE_LAB_ACCOUNTS`.

```bash
cargo run --release -p baylee-lab -- check --job lab/job.json
cargo run --release -p baylee-lab -- run --job lab/job.json --out lab/out/manifest.jsonl \
  --session-file ~/.config/baylee-lab/session
```

`check` parses the job, reads its decks and prints the schedule; it opens no
connection. `run` appends one JSON line per table to the manifest, writes
the program pilots' output under `<manifest dir>/logs/<game>-<seat>.log`, and
at the end prints and writes `<manifest>.summary.json`.

**The session.** With `--auto-login-env <file>` the tool signs in at the live Central as the
account the `.env` file names (as the client's `--auto-login-env`: the tool
reads the file, nobody types or copies it), is admitted at the job's gateway
and admitted again whenever the gateway answers `401`, so a job longer than
one gateway session goes on. `baylee-lab whoami --auto-login-env <file>`
prints that account's gateway id, the value `BAYLEE_LAB_ACCOUNTS` lists.
Otherwise: The gateway session bearer comes from `--session-file` (on
Unix a file readable by group or other is refused) or the first line of stdin
with `--session-stdin`; never from an argument or the environment, and it is
never printed. Run the tool as a Unix user the pilots cannot read: a pilot
is a program the job names, and anything the tool's user can read it may
read too. A pilot gets a cleared environment with `PATH` and its own `env`
only, and its chair ticket on stdin.

**The job** is JSON with unknown fields refused:

```json
{
  "gateway": "https://gateway.example.org",
  "tag": "hl-terra-expert-1",
  "format": "highlander",
  "deals": 25,
  "mirror": true,
  "parallel": 4,
  "free_mulligans": 1,
  "seats": [
    {"pilot": "house-expert", "decks": ["decks/a.txt", "decks/b.txt"]},
    {"pilot": "terra-low", "decks": ["decks/c.txt"]}
  ],
  "pilots": {
    "house-expert": {"house": "expert"},
    "terra-low": {"model": "m", "effort": "low", "program": "/usr/local/bin/baylee-seat",
      "args": ["join", "{game}", "--gateway", "{gateway}", "--chair", "{seat}",
               "--tethered", "--chair-ticket"],
      "env": {"BAYLEE_SEAT_STATE": "/var/lib/x"}}
  }
}
```

`gateway` is `https`, or `http` to a loopback address. `starting_life` and
`decision_timeout_secs` are optional like `free_mulligans` and pass through.
`parallel` (default 1, at most 8) deals run at once, the tables of a deal one
after another. Two to eight seats; deck paths are relative to the job file
and read as `baylee-seat` reads a deck file. A pilot is `{"house": level}` or
a `program` (absolute path) with `args` (`{game}`, `{seat}`, `{gateway}`;
`{{` and `}}` are literal braces), optional `env`, and `model`, `effort` and
`label` for the manifest.

A third pilot kind, `mcp`, plays a language model over MCP; `model` and
`tool` are required:

```json
"terra-low": {"model": "gpt-6.1-terra", "effort": "low", "mcp": {
  "worker": "/abs/baylee-mcp-seat-host", "controller": "/abs/baylee-mcp-codex",
  "controller_args": ["play", "--config", "/abs/mcp-codex.json"], "tool": "codex",
  "forward_reports": true, "env": {}}}
```

For each such chair the tool reserves it (`POST /lobby/games/{id}/chairs/{seat}/mcp`),
makes a random 64-digit enrollment code, starts the worker with no arguments
and its bootstrap JSON (gateway, game, chair token, the code's SHA-256, the
declared tool, model and effort) on stdin, closed after it, waits up to 30 s
for the worker's `BAYLEE_HOSTED_MCP_READY=<port>` line on stderr, starts the
controller (`controller_args` take the same placeholders) with one invitation
line on stdin (the seat's MCP and enrollment URLs and the code) and closes
it, as the ranked runner does; the worker (`operator_ready`) says the chair
is ready once the controller enrolled, so the model need not call
`seat_ready`. The chair token
and the code appear on stdin only, never in arguments, environment, logs, the
manifest or stderr. The worker logs to `<game>-<seat>.log`, the controller to
`<game>-<seat>.controller.log`, and a manifest seat entry carries `tool`.

**The schedule.** Deal *d* seats `decks[d % len]` of each seat in every table
of the deal, so decks stay on their seats. Without `mirror` a deal is one
table. With it a deal is one table per seat: table *r* seats the pilot of seat
`(s + r) % n` in seat *s* (for two seats, the pilots swapped); table 0 is
opened plain and the others with `mirror_of` its game id, so the gateway
deals them from its seed, which the tool never sees before the deal ended.
Table 0 of a mirrored deal also declares `"mirrors": n - 1` (n seats), so the
gateway withholds the seed until all of them ended and takes no more.

**The manifest** line: `job` (a v7 id of the run), `tag`, `deal`, `table`,
`game_id`, `mirror_of`, `format`, `seed` (a decimal string, read once the
deal ended), `seats` (`seat`, `pilot`, `label`, `model`, `effort`, `level`,
`deck`, and `exited_early` when its child left early), `state` (`over`, `gone`, or `aborted`), `winners`, `turn`, `reason`,
`abort` for an aborted table and `void` for a void one.
A table is **void** when any pilot child (worker, controller or program) exits
before the gateway says `over` or `gone`: the house or a concession would then
answer for that chair, so the result says nothing about the pilot. The table is
played out (the other pilots are not killed), `void` reads `seat N pilot `name`
exited early (code X)`, and the summary counts it in its own `void` column, not
as a win, loss or draw, and skips its deal in the pair score. A child that
leaves after the end is no early exit; house pilots have no child. A table is aborted when chairs are not
ready after 180 s, when it runs longer than 6 hours, or when a request is
refused; its pilots are killed, and a refusal's body is in `abort`.

**The summary** counts games, wins, losses and draws per pilot (a draw is an
`over` table with no winner; `gone` and `aborted` tables are counted apart).
For a two-seat mirror job it adds the pair rule per deal: 2:0 wins, 1:1
draws, 0:2 loses (a win and a draw wins, a draw and a loss loses), deals with
a table that did not end skipped, with totals per pilot.

## Tests

```bash
cargo test --locked -p baylee-tools --all-targets
```

These tests replace the old Python unittest suites and participate in the
workspace's debug and optimized test gates. Release tests cover provenance
and checksums; website tests cover catalog/image/privacy guards; tool tests
cover untrusted parsing, bounds and output semantics. Test fixtures never
publish releases or call live model APIs. Native macOS/Windows installer
checks still require the matching OS and SDK.

Native Finder metadata uses `ds_parser` and `alias_record` under
[Blue Oak 1.0.0](https://blueoakcouncil.org/license/1.0.0); their license notice
must accompany any redistribution of those tools. The dependency allowlist
records this tooling-only addition. The font rasteriser reuses `ab_glyph`
already in the workspace graph and reads only the bundled OFL fonts.

The server scripts became `baylee-ops` on 20.10.2026. A server still running
the shell `baylee-deploy` must take its next deploy by hand
(`BAYLEE_DEPLOY_HOST=… cargo dev deploy`): the shell script's `watch` would
stage a newer release with its old package list and look for scripts that are
gone. From then on the timer runs the installed binary.

## Migration checks (14 October 2026)

The migration removes 41 Python files; the 15 files under `tools/trainer`
remain unchanged. The final local workspace gate passed 14,668 tests with 24
skipped; the feature and wasm gates also passed. The native tools passed 250
optimized tests plus two server-reader tests, Clippy, Rust 1.97.1 and
`cargo deny`. The opt-in macOS DMG test was run separately: it built, mounted,
verified and detached its own temporary image, including background, volume
icon, Finder layout and app bundle. Windows installer execution still belongs
to the Windows CI runner.

Offline catalog output matched all 382 sets and 33,694 cards from the former
Python generator, comparing JSON values and array order while ignoring only
the generated timestamp. A 99-frame real-client recording preserved all
frames in GIF/WebP and reproduced the former full-resolution RGB difference
values within 1e-12. A fresh isolated, silent client capture completed five
frames without drops through the native helper.

Asset migration left shipped artwork and audio untouched. The native
[lantern generator](../../crates/baylee-tools/src/art/lantern.rs) emits a
candidate GLB. The authoring files and matching Cycles render require a
separate Blender step. The migration did not exercise live model APIs or
production deployments.

## The crate table

[Architecture](../architecture.md#crates) lists the members of the root Cargo
workspace. Change the package's `description` in its manifest to update a
row. The separate tool workspaces have their own manifests.

From the root, use Cargo metadata and ripgrep to regenerate the linked
rows. This reads manifests without compiling the workspace. The metadata
file contains local paths and belongs outside version control.

```text
cargo metadata --format-version 1 --offline --locked --no-deps > target/workspace.json
rg --no-filename -N -o -r '| [`$1`](../$2/) | $3 |' '"name":"([^"]+)","version":"[^"]+","id":"path\+file://[^"]*/(crates/[^#"]+|xtask|tools/world-editor)#[^"]+","license":[^,]+,"license_file":[^,]+,"description":"((?:[^"\\]|\\.)*)"' target/workspace.json > target/rows.md
LC_ALL=C sort -o target/rows.md target/rows.md
rg -v '/cards/(sets|tests)/' target/rows.md
rg '/cards/sets/' target/rows.md
rg '/cards/tests/' target/rows.md
```

Replace the three table bodies between the `workspace crates` comments
with those outputs, in order. Check that the number of rows equals the
number of packages. A missing description, a changed Cargo format or a
vertical bar in a description needs attention before publishing the table.
