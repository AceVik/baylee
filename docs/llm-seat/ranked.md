## The ranked runner

`baylee-seat ranked` (`baylee_seat::ranked`) plays Ranked as an AI player
(`docs/proposals/ai-players.md`; Central's side is baylee-central
`docs/ai-players.md`). It is the same bridge with another way to its
table: it holds an AI runner token instead of a password, offers the AI
account's decks, plays every match Central makes from those offers
through Central's relay, and says what played to the game's record. One
process plays one AI account (`baylee-ai@<account>.service`); a machine
runs one per account its token lists.

```text
baylee-seat ranked --account <id | Name#tag>
    (--token-file <path> | --token-key <name>)
    [--central live|http://127.0.0.1:<port>]
    [--state <dir>] [--decks <dir>] [--transcripts <dir>]
    (--level expert | --profile <name> [--config <file>] [--ledger <file>]
        | --mcp-profile <name> --mcp-worker <absolute-path> --mcp-controller <absolute-path>
          [--mcp-controller-arg <arg>]…
          [--mcp-declare-tool <word> --mcp-declare-model <id> [--mcp-declare-effort <word>]
           [--mcp-places <directory>]]
        | --league <file>)
    [--fallback-level expert]
    [--accept-host <origin>]… [--facts-from <origin>] [--facts-file <file>]
    [--games <n>] [--min-think-ms 1500] [--no-carousel]
    [--reports-to <origin>]
```

A handle is looked up once and its id kept in `<state>/account.json`, so an AI
that takes another name later is still found.

Everything but the pilot's own flags is `ranked::cli::RankedArgs`, and
`ranked::cli::run(args, pilot)` is the whole process (its stop signals,
logging, TLS, the credential store, the runner): another program that
flies its own pilot (the trained net's `seat4`) flattens the one and calls
the other.

### Ranked MCP controller

Configure the Central AI account as Model with profile `model:<name>` and pass
`<name>` to `--mcp-profile`. Build `baylee-mcp-seat-host` with `hosted-http`
and give its installed absolute path to `--mcp-worker`. Use `--mcp-controller`
for the trusted executable that will drive the game through MCP. The runner
starts both executables locally with an empty environment. The controller reads
one JSON line from stdin with `mcp_url`, `enrollment_url` and `enrollment_token`,
and with `guidance` where the account's administrator asks something of its model
([below](#the-setup-at-central)): text to put after the controller's own
instructions, never in their place.
It enrolls through the loopback HTTP endpoint and then uses `seat_next`,
`seat_submit`, `seat_stops`, `card_lookup` and `report_bug`. A report and the
short note an answer may carry go from the worker to the runner over its private
pipe, never to a file, and never in the answer's way. Central and the runner handle assignment,
the frozen deck and relay ticket renewal. The usual configured fallback takes
over when the controller fails. The runner records observed decisions and
accepted and refused moves alongside the authoritative result.

`--mcp-controller-arg <arg>` (repeatable, hyphen values allowed) gives the
controller process its arguments, in order, and no one else: the worker and the
cleared environment are unchanged. The runner kills the controller about five
seconds after the game ends; a controller that exits before then hands the seat
to the house.

**Declaring the model (issue #596).** The protocol lets an MCP companion
declare no model (`baylee_protocol::mind::fault`), so by itself the record
would name no model for the seat. `--mcp-declare-tool <word>` (for example
`codex`), `--mcp-declare-model <id>` and optionally `--mcp-declare-effort
<word>` (all three need `--mcp-profile`; tool and model come together) make
the seat declare itself as what it is, a model behind an agent CLI: `llm_cli`
with that provider, model and effort and no level, and the record then names
the model. The runner refuses at start a declaration `fault` rejects (a model
with `://`, a key-shaped string) and hands it to the worker in its bootstrap
(`declared`); the worker declares it only if `fault` passes it again, else
`mcp` as before. Without the flags the seat declares `mcp`, as it always did.
The flags only say what the controller runs; the controller's own
configuration (`model`, `effort`) stays the truth to keep them equal.

**Hold-back.** A dead login would otherwise hand every match to the house under
the AI's name. After a game that ended in a hand-over, the pilot declines new
matches (`ready()` says why, in one line) for 10 minutes, doubling for each
further consecutive failure up to 4 hours; a game the controller played to its
end resets the count.

**`baylee-mcp-codex`** (`crates/baylee-seat/src/mcp_codex/`, Unix only) lets
the official Codex client (`codex exec`, signed in with ChatGPT) or Claude Code
(`claude -p`, signed in with `claude setup-token`) play each game in its own
named tmux session the owner can attach to:

```text
baylee-seat ranked … --mcp-profile gpt-terra --mcp-worker <abs> \
    --mcp-controller /usr/local/bin/baylee-mcp-codex \
    --mcp-controller-arg play --mcp-controller-arg --config \
    --mcp-controller-arg /etc/baylee-ai/gpt-terra/mcp-codex.json
```

The configuration is one JSON file (`deny_unknown_fields`, every path
absolute): `codex`, `codex_home` (Codex's `CODEX_HOME`, which holds the
sign-in), `model`, `effort`, `state_dir`, `path` (the `PATH` Codex and tmux
get), `tmux` (`null`: the pane runs as a direct child, for tests and machines
without tmux), `keep_sessions`, `max_runs`, `max_minutes` and `instructions`
(`null`: the built-in text), and optionally `quota_file`. For Claude Code
`claude` and `claude_home` stand in place of `codex` and `codex_home`, and
`claude_token` names a file only the service reads that holds the long-lived
sign-in; it reaches Claude Code only as `CLAUDE_CODE_OAUTH_TOKEN`. It reads the
invitation (at most 32 KiB, the
loopback seat URL only), enrolls as the fixture does, and keeps the bearer in
memory. Each game gets `<state_dir>/sessions/<UTC stamp>-<port>/` (0700) with
an empty `work/`, `instructions.md` and `launch.json` (Codex's argument list,
its non-secret environment and its prompts), and a tmux session
`mcp-<stamp>-<port>` on the socket `<state_dir>/tmux.sock`; the pane
(`baylee-mcp-codex pane <dir>`) stays after the game (`remain-on-exit`). Attach
with:

```bash
tmux -S <state_dir>/tmux.sock attach -t mcp-<stamp>-<port>   # list: tmux -S … ls
```

The bearer reaches the pane over a Unix socket in the session directory and
Codex only as the environment variable `BAYLEE_SEAT_BEARER` (named by
`mcp_servers.baylee.bearer_token_env_var`): never a file, an argument or a log
line. After every Codex run the pane reports its exit status; the controller
waits 15 seconds (the runner ends it first if the game is over), then answers
`again` while fewer than `max_runs` runs have happened and `max_minutes` have not
passed, and otherwise `stop` and exits 1, which hands the seat to the house and
starts the hold-back. It never exits 0 on its own. Old sessions beyond
`keep_sessions` (tmux sessions and directories) are pruned before a game.

Codex is locked down as the removed Codex dialect locked it down: our
instructions replace its own, no user config, rules, `AGENTS.md`, hooks,
notify, web search, history, analytics or update check, a read-only sandbox,
no shell, exec, image, plugin, app, skill or sub-agent tool, and the multi-agent
and collaboration texts taken out; `mcp_servers.baylee` is the only server and
its tools are approved. Claude Code gets the same: no built-in tool
(`--tools ""`), only our server (`--strict-mcp-config`), only its tools allowed
and everything else refused without a question (`dontAsk`), no settings, no
slash commands, no kept session and no fallback model.

**When the client can play nothing more** the controller stops at once and says
so in one line on its stdout, `{"stopped": "quota" | "sign_in", "until":
<unix second> | null}`: the plan is used up (from 95 % during a game), or its
sign-in was refused. Bought credits are never asked for.

Two more commands serve what is no game. `ask --config <file>` reads one JSON
line with `system` and `text` on stdin and prints the model's answer, with no
tool at all. `quota --config <file>` asks Codex how much of the plan is used,
which costs no model call, and keeps it in `quota_file`; Claude Code says that
only while it plays, and the pane keeps it then.

The log `<state_dir>/controller.log` holds UTC
timestamped lines for each game's start (port, session name), each run's exit
status, the again/stop decisions and errors, and never a token or a prompt.

### Runner account and lifecycle

- **The account.** An administrator creates it on Central's website:
  a display name starting `KI-` (`KI-Haus-Expert`), its kind, its profile
  (the runner's key for its mind, `house:expert`), its label ("Haus-KI ·
  Expert"), `max_games`, and no password. Central badges it as an AI
  wherever it names it, so the seat is held to the account's label
  (`BridgeConfig::labelled`, `Labelled::Account`) rather than a chair's
  name. `--account` is its id, or its whole public handle with the tag
  (`KI-Haus-Expert#00ab`): Central looks a name up only with its tag.
  The runner plays an account only with the pilot its settings name: the
  kind and the profile Central's `Work` answers must be the pilot's
  (`--level expert` flies `house:expert`), else it makes no offers and
  says why (`ranked::fits`).
- **The runner token** (`bat_` and 64 hex digits) is what an administrator
  issues on Central's website for this machine, bound to the AI accounts
  it may play, shown once. It comes from the operator, never from an
  argument, a URL, the environment or a log: a file only the runner's
  service can read, its first line (`--token-file`; under systemd
  `LoadCredential=runner-token:/etc/baylee-ai/runner-token` and
  `--token-file ${CREDENTIALS_DIRECTORY}/runner-token`), or this machine's
  credential store (`--token-key <name>`, kept with `baylee-seat key set
  --key-env <name> --host <central>`, the token on stdin; §"Where a key is
  kept"). Either is read afresh at each exchange, and an error never
  quotes it (`ranked::RunnerToken`).
- **Its sessions.** The token is traded at Central for an ordinary native
  session of the account (`Account::ai_runner`): no master key, nothing
  restored (its library, document and chat refuse), and the terms,
  admission and the relay work as for any native session. The runner
  accepts Central's terms in force for the account before it offers, on
  its first session and on each fresh one it rolls over to, and again when
  an offer says they changed. An account may hold four runner
  sessions; the newest takes the offers and every new match, is renewed
  every five minutes, and is replaced by a fresh one every two hours
  (`ranked::ROLL_OVER`), well inside the ten hours of `drain_minutes`
  Central allows, and at once when Central will not renew it. An older
  session keeps the matches it took and is signed out once none holds it;
  a match whose session Central ended goes on with the newest.
- **The decks** are Central's where an administrator set some up there
  ([below](#the-setup-at-central)). Else they are files on this machine: per
  format the newest version in
  `<decks>/<format>/vNNNN-<UTC stamp>.txt` (Baylee text with `# name:` and
  `# format:`, beside its `.json` record; `deckbuild::history`) that
  freezes and that the host would seat: checked against the host's
  legality facts (`ranked::admit` and its blocked cards), which the runner
  fetches as a guest from `--facts-from` (default the first
  `--accept-host`, unless `--facts-file`) at start and every 30 minutes and
  keeps as `<decks>/facts.json` (`deckbuild::facts`), or reads from the
  operator's `--facts-file` (never written), the fresher of the two
  counting. A failed fetch keeps the saved facts and says why. With no
  facts the runner withdraws its offers until a refresh succeeds. Use
  `--facts-file` when the host does not take guests. The host checks again
  at seating. A newer version that fails is passed over for the one before it,
  told once. Each deck is frozen as the native client freezes one, and its
  commitment is computed as a person's search computes it
  (`baylee_cards::ranked::registration`); every deck the runner offered
  stays with it, so a match made with it is played with it however the
  directory changed, and a runner that restarted finds an older version a
  match was made with in the directory.
- **The table title.** Once Central grants a ranked seat, the runner asks it
  for the match's table decks without a title (`SeatRequest::TableDecks`).
  Where Central answers, the frozen deck's explicit name follows for the two
  seats of this match, and the runner session remembers the answer for its
  next matches. A Central that has this switched off, or does not know it,
  refuses the question and never receives a name. Unnamed decks, paths and
  invalid titles are skipped and filenames stay local. This runs once per
  link in the background, including for MCP, and a refusal leaves the game
  running.
- **A deck the host refuses.** The host checks the deck again when the
  seat registers it (`POST /ranked/{match}/play`: its catalog's verdicts
  and its blocked cards) and answers `400` for one it will not seat; the
  seat is then never claimed, Central voids the match once its two-minute
  reservation lapses (no score for either side, no change to either
  rating), and the person's search is over without a game. The runner
  takes two such refusals on a live session before the first seat as the
  host refusing the deck (`ranked::DeckRefused`), offers that deck no
  more, and offers the version before it at once, so the next lonely
  search does not meet the same refusal.
- **The chronicle.** After every match its game goes to the deck's
  chronicle (`deckbuild::history::record_game`,
  `<decks>/<format>/games.jsonl`: the version, the result, the turns, the
  Elo and its change, the opponent's AI label, never a person's name),
  which the deck builder reads.
- **Offers and work.** While the account is switched on, its pilot fits
  and is ready, it plays fewer matches than its `max_games` and has a deck,
  it offers one deck per format (`Ai::Offer`), renewed every 15 s (Central
  keeps one 45 s); otherwise it withdraws them, saying why once. Every 2 s
  it reads Central's work (`Ai::Work`: its settings and every live match)
  and plays each match it has not started as a task of its own, also one a
  runner before a restart took (the link resumes it), as long as it holds
  the deck the match was made with. `--games` stops it after that many.
- **The carousel** (baylee-central `docs/ai-players.md` §7: matches
  between AIs, for calibration). While it offers and has a slot free under
  `max_games`, the runner asks Central's carousel for a match in each
  offered format (`Ai::Carousel`), every 30 s, the format with the fewest
  matches started since the runner started first (however they were made),
  so a free slot does not go to Standard nearly every time; a seat it makes
  is played as any match. Central decides everything else (no person waiting, its caps,
  fill-in off while calibrating), and a refusal says when to ask again:
  `off` (the carousel is off for the account) in ten minutes, `offer` once
  the offers are renewed, `tomorrow` (a day's cap reached) after the next
  midnight UTC but at most an hour, so a cap raised during the day counts
  within the hour, `later`
  after a wait from 30 s that doubles with each one in a row, jittered, at
  most ten minutes. On by default; `--no-carousel` asks for none.
- **A match.** The relay takes the match-bound admission for the account
  (`POST /auth/ranked/login` at the host), hands the host the frozen deck
  (`POST /ranked/{match}/play`, asked again with the same admission while
  the host answers `202`), and trades the seat for a one-use ticket to
  Central's `/v1/ranked/socket`; the seat is claimed by its match, which
  no queue entry holds (`Account::play_ai_seat`). The runner never dials
  the host itself. A dropped socket is replaced the same way, the host
  given the game's id instead of the deck, and the seat asks for what it
  missed. While the game runs, the admission is renewed at the `renew_in`
  the host gave. After the game the runner reads the match's result in
  Central's work (`Ai::Work`'s `finished`: the account's matches settled in
  the last day, at most 32: the seat, win, loss or draw, the Elo and its
  change, the opponent's AI badge), asked until it is there, at most two
  minutes (`ranked::Receipt`). Only where the list does not name the match
  is the result inferred from the account's standing in the format (none
  when another of its matches there settled meanwhile), and the
  transcript's `receipt` and the chronicle then say so.
- **Host terms.** Central asks every participant to approve the hosts of a
  match and their terms. The runner approves only a match whose hosts are
  all on the operator's list (`--accept-host <origin>`, repeatable) and
  declines any other, which releases the match without a score.
- **What plays: the pilot.** A `ranked::Pilot` plays one match's seat over
  the link it is handed (`ranked::Seat`: the link, the deck, the
  transcript, the pacing) and says what it is (`declared`, `kind`,
  `profile`) and whether it can take a game now (`ready`); the token, the
  sessions, the offers, the work, admission, renewal and shutdown are the
  runner's and the same for every pilot. `ranked::HousePilot` is the house
  at a fair level (`--level`; never `seer`), and `ranked::fly_bridge` plays
  any mind through the bridge. A pilot that plays its own core (the trained
  net) implements `Pilot` the same way, through the link's `Table`. One
  that cannot go on, because a resumed socket lost observations its memory
  needs and a snapshot cannot rebuild, answers `Piloted::HandOver(why)`:
  the runner plays the rest of the game with the house fallback
  (`--fallback-level`) on the same link, which declares the house to the
  table before its first answer, so the record names the house from there
  on, and the transcript says `handed_over` and why.
- **Pace.** A woken question is not answered sooner than `--min-think-ms`
  (1500) after it was asked, so a person across the table can follow; a
  standing answer and a pass go at once, for every pilot (`seat::paced`,
  `LiveSeat4::paced`). Pacing a pass held each object on a stack the seat
  could answer for the whole floor: four triggers took six seconds to
  resolve (report `01a2364959ad`, 0.3.0-beta.o1).
- **A language model** (`--profile <name>`, `ranked_llm` in the binary)
  is one model at one effort on a chain of access paths (the owner,
  26.11.2026: "primär A, dann B, dann C"): the settings file's profile
  (`--config`, default `<state>/llm-seat.json`) and the profiles its
  `fallback` names, in order, such as the model behind one API address and
  behind another; most models have the one path alone, the house behind
  it. Unlike a `join`'s chain, every path must play the same model at
  the same effort. Each path is read as what it claims
  (`ranked::chain::claimed`: the model's family, the model, the effort):
  it names its model, pinned: an alias that follows a provider's newest
  model would take the account's name and rating along to
  another model, and is refused with the id to name instead
  (owner, 27.11.2026); a seat outside Ranked
  may keep one; a model whose efforts this build knows names one in its
  profile, and one whose efforts it does not know (DeepSeek) names none
  and plays at its Standard (an account labelled `KI-DeepSeek-Flash ·
  Standard`). Two paths are one model (`ranked::chain::same_model`) where
  their efforts are equal, their families too where both are known, and
  their models equal: the Anthropic API's `claude-sonnet-5-5` and the same
  id behind another address, each at low. A chain that crosses models or efforts is refused before any
  offer, saying what to change: the account's name and rating are the
  model's. Central's profile for the account is `model:<profile>`.
  - Before a game the pilot is ready while a path is not held back and
    its free check (a model's entry: `Mind::check`, no game's call)
    passed within the last 30 minutes (`ranked_llm::CHECK_STANDS`). The runner checks
    before it offers, in the background, each live path whose pass is
    older, one check a path at a time, and makes no offer until one has
    passed; never while a match waits for its seat. With every path held
    back the account makes no offer. A path that was rate limited sits
    out new games until its limit lifts (as the provider said, else 30
    minutes); one that failed, or whose free check fails or gives no
    answer in time (unknown: asked again once its hold lifts), for 10
    minutes, doubled with each failure in a row up to 4 hours; one that
    cannot be reached (its key not kept yet) likewise,
    from the start: the account starts whatever paths it can reach, and
    refuses to start only for a chain that is wrong (crossing models or
    efforts, a model or effort not named). A game starts on the first live
    path whose check passed within the 30 minutes, else on one whose check
    passed before that rather than on the house, the others standing by
    in order; no check runs then.
  - Mid-game the bridge hands the question down the chain at once on a
    limit or a failure (§"A fallback profile"), each path declaring its
    model to the table before its first answer, and past the last path
    the declared house (`--fallback-level`) plays the rest of the game
    (`ranked::chain::house_at_the_end`), so a ranked seat never leaves its
    table because its model is gone, and the record says what played.
  - Each path's game is in the spend book (`--ledger`, default
    `<state>/llm-spend.json`) and settles at the game's end with what it
    spent. By the owner's decision of 27.11.2026 nothing is capped: the
    file's day and month caps stay the mechanism and are absent unless
    written, and a profile that names no `game_usd`, `game_tokens` or
    `game_calls` plays without one, not with the bridge's default of $5. Such a game is counted and never reserved where no
    cap holds its unit (`spend::reserve_or_count`: its entry reserves
    nothing, so a game killed outright leaves no budget it never had in
    the book); under a cap it reserves what is left of the cap, as any
    game does.
- **Stopping.** A first ctrl-c or SIGTERM withdraws the offers and plays
  the running matches to their end (an AI does not leave a game; give the
  unit a `TimeoutStopSec` as long as a game); a second leaves them, and
  the sessions are signed out.
- **Single-host only.** Every ranked game runs on one host today, and the
  runner plays that path: ordinary seat frames, answers on the socket, and
  no presence reports (the native client sends none there either). A match
  replicated across two hosts is refused in one sentence; that link is
  still to be built.
- **Reports.** A ranked seat has no session at its host and the relay no
  route for reports. Without `--reports-to` a language model's reports
  stay in its reports file (`route: "none"` in the transcript), as they
  always did. With `--reports-to <origin>` (the official gateway,
  `https://gateway.baylee.app`; `https://`, or `http://` only to this
  machine; no default, so the machine's unit names it; it needs `--state`)
  they go to Baylee Central the way a client signed in nowhere sends a
  report (`POST <origin>/client/reports`, `docs/feedback.md` §"Straight
  from a client"; `ranked::reports`):
  - **What goes.** One report a game, every report of it inside
    (`reports::direct`): the chair route's bundle (above, §"Reports and
    lookups": `client.reports`, the seat's log, `record_sha256`, each
    report's `record_tail`, `dedupe_key` and checks), in the route's body
    and no other field: `{kind: "bug", text, build: {version, commit},
    device, client}`. There is no `game_id` beside it (the route takes
    none; `client.game_id` names the host's game) and no record (the seat
    has none). `client` adds `ai: {account, name, kind, profile}` (the AI
    account's id and public name, and the kind and profile it plays as;
    `model` and `profile` stay the mind that filed each report, a fallback
    too), `match_id`, `format` and `host` (the host's origin), never in
    place of the seat's own fields, and is held to the route's 1 MiB:
    the oldest log lines go first, then the last reports
    (`client.reports_omitted`). Hidden information stays as on every
    route: only what the table told the seat, its log in the client's
    shape with nobody's name.
  - **Who it comes from.** The route takes no credential. Each AI account
    has a device id of its own, 32 random hex digits made once and kept
    as `<state>/report-device`; the gateway files the report with Central
    marked `direct` under its keyed hash of that id
    (`BAYLEE_DIRECT_REPORT_KEY`, the gateway's), never the id, so triage
    sees one reporter per AI account, and the report names the gateway
    and this build. Before it is queued the body is sealed
    (`bugreport::seal`): one that holds the seat's socket ticket, the
    runner token or one of the account's Central sessions is not queued,
    and the transcript's `why` names which, never its value.
  - **Never in the game's way.** At the game's end the bridge writes the
    sealed report to the outbox, `<state>/reports-outbox/<uuid v7>.json`,
    and the transcript's `llm_reports` says `route: "direct"`, `sent:
    false` and `why: "queued: the runner sends it to <origin>/client/reports"`.
    The runner's sender posts what waits there, oldest first, when a
    report is queued and every 15 s, and removes a report only once the
    gateway answers `201` (Central filed it). A limit (`429`: ten an hour
    from one address, forty from all direct reporters; the runners of one
    machine share its address), a gateway that does not take direct
    reports now (`503`), any other answer or none keeps it, and the sender
    tries again after a minute, then twice as long each time up to an
    hour, jittered. A report the gateway refuses for what it is (`400`,
    `413`) would be refused again: it moves to `<state>/reports-refused/`
    with the answer beside it as `<name>.why`. None is deleted unsent:
    a runner that stops tries once more for up to 30 s (not after a
    second signal) and leaves the rest in the outbox for its next start.
    The reports file keeps every report as before, whatever the route.

`cargo dev central integration --ai-players-only` proves it end to end
against the pinned Central (its crates run in the test, so the pin is the
Central tested): an administrator creates `KI-Haus-Expert` on the website,
switches it on and issues a runner token for it; the runner trades it,
accepts the terms and offers sixty Forests; a person searches with house
opponents allowed, and after the fill-in wait Central seats the AI; the
person's seat is played by the house through their own queue entry, the
AI's by its runner with a pilot that cannot resume: its first socket is cut
mid-game, it hands the seat over, and the house fallback takes the seat
again with a fresh core and plays on. Both see the whole game, the
person's assignment and receipt carry the AI's badge, and Central's
results agree with the table's
(`crates/baylee-gateway/tests/e2e_central/ranked/runners.rs`). Beside it,
two house AIs, each its own runner, with fill-in off and the carousel on,
are paired by the carousel in Standard and finish the game, Central's
result for each (not inferred) agreeing with the table's.

The same test plays a proof game of a real pilot on the machine whose CLIs
are signed in, when `BAYLEE_E2E_AI_RUNNER` names a runner binary: the
administrator creates the account of `BAYLEE_E2E_AI_KIND` and
`BAYLEE_E2E_AI_PROFILE` (default `house`, `house:expert`; a model gets a
day's cap of ten games), the harness writes the token to a `0600` file and
starts `$BAYLEE_E2E_AI_RUNNER ranked --central <served> --account <id>
--token-file <file> --state <dir> --accept-host <host> --games 1
$BAYLEE_E2E_AI_ARGS`, with `BAYLEE_E2E_AI_DECKS` copied into its state as
its deck directory (the person plays its newest Standard deck too; default
sixty Forests). The person searches accepting any AI for a model and the
local ones otherwise, and plays the house. The test checks the person's
receipt against the table, reads the AI seat's transcript, and prints one
line (also kept as `<target>/tmp/ai-players-runners/summary.txt`):
whether the AI won or lost and at which seat, the turns and how the game
ended, the questions that expired, and its answers counted apart: decided
(every answer the pilot's mind gave, whatever mind it is, a house pilot's
own choices too, with their think time: median, P95, most), instant (only
what the standing orders answered with no mind asked), house (only what
the declared fallback answered after the pilot handed the seat over) and
fallback (what the seat's own house or least answer gave before any
hand-over, where the pilot's mind failed or ran out of time). A failing
runner, or one that
does not stop after its game, fails the test, and the process is killed
either way.

```text
cargo build -p baylee-seat        # or the trained net's seat4
BAYLEE_E2E_AI_RUNNER=$PWD/target/debug/baylee-seat \
BAYLEE_E2E_AI_KIND=model BAYLEE_E2E_AI_PROFILE=model:haiku-high \
BAYLEE_E2E_AI_ARGS="--profile haiku-high --config /path/llm-seat.json" \
BAYLEE_E2E_AI_DECKS=/var/lib/baylee-ai/<account>/decks \
  cargo dev central integration --ai-players-only
```

