## The file

`llm-seat.json` in the client's config directory (`client-core::userdirs`,
the directory of `client-settings.json`: `$XDG_CONFIG_HOME/baylee`, else
`~/.config/baylee`; `%APPDATA%\Baylee` on Windows). `--config <file>` names
another, else `BAYLEE_SEAT_CONFIG`; a file named either way must be there,
so a mistyped path never drops the caps. The bridge reads it; the client's
settings panel writes it (`llmseat::store::save`, whole, through a
temporary file, mode `0600` on unix). The client finds it the same way
(`BAYLEE_SEAT_CONFIG`, else the config directory's), and names it to every
bridge it starts (`--config`), so a bridge plays the file the player saw.

Unknown fields are refused, and so is every fault, in one sentence naming
the profile: a file is played as written or not at all.

| Field | Meaning |
|---|---|
| `default` | The profile played when `--profile` names none. |
| `caps.day_usd`, `caps.month_usd` | The most the games of models with a price may spend together per calendar day and per month, in US dollars. |
| `caps.day_tokens`, `caps.month_tokens` | The same in tokens, for the games of models without a price. |
| `profiles.<name>` | Up to 32 letters, digits, `-` and `_`, starting with a letter or digit. |
| `provider` | `anthropic`, `openai` (any OpenAI-compatible endpoint). Required. `cli` (an agent CLI) is refused, [below](#an-agent-over-mcp). It names a wire protocol, not a vendor: the client calls the first two *Anthropic Messages* and *OpenAI-compatible*, and `base_url` says whose server speaks it (DeepSeek answers both). |
| `model` | The provider's model id; Required. |
| `effort` | A word such as `low`, `medium`, `high` (default medium on Anthropic, the endpoint's own elsewhere). |
| `answer` | `tools`, `json` or `json_schema` (the last two for OpenAI-compatible endpoints). `json` asks the endpoint for a JSON object (`response_format` `json_object`, which `DeepSeek` takes); `json_schema` for one held to the answer's schema (`json_schema`, for an endpoint that refuses a bare object, such as LM Studio). Either way the model is told the answer's fields in its instructions, and when an endpoint turns the one mode down, the error says to try the other. |
| `session_api` | Optional boolean, disabled by default. OpenAI-compatible servers implementing the managed-session extension only; see below. The same profile works in a local bridge and a hosted seat agent. |
| `max_tokens` | The most one reply may take (default 16000 Anthropic, 8000 OpenAI-compatible). Sent as `max_tokens`, except to `OpenAI`'s own API (`base_url` on `api.openai.com`), whose current models refuse it and take `max_completion_tokens` (`llm::openai::reply_limit`); DeepSeek, Google's OpenAI-compatible endpoint and local servers take `max_tokens`. |
| `price` | `{"input": …, "output": …}`, US dollars per million tokens: the price of a model this build has none for, or a better one. It applies to the profile's own model only. A cache write is billed at 1.25× the input price for five minutes' entry and 2× for an hour's (the API path caches the game's constant head for an hour, `docs/llm-protocol.md` §"The cache"), a cache read at the input price unless the build knows better. |
| `game_usd` | The most one game may spend in dollars (default $5); only for a model with a price. |
| `game_tokens` | The most one game may spend in tokens, in and out (default 5,000,000); the limit of a model without a price. |
| `game_calls` | The most calls one game may make; past it the house finishes the game (no limit by default). |
| `think_secs` | The longest one answer may take (default 60). |
| `key_env` | The environment variable the key is read from (default `ANTHROPIC_API_KEY`, or `BAYLEE_LLM_API_KEY` for `openai`), and, with the address's host, the name a key is kept under in this machine's credential store ([below](#where-a-key-is-kept)). |
| `base_url` | Where the API is: `https://`, or `http://` on loopback only. |
| `lookup` | Optional, `scryfall` or absent (the default). Every seat may look a card up in this build's card text and its gateway's catalog; `scryfall` lets its lookups also bring a card's Scryfall rulings and the text of a card neither knows ([below](#reports-and-lookups)). The settings panel shows no box for it and keeps it as the file has it. |
| `fallback` | Optional: the profiles of this file that take a game over when this model is rate limited, out of its quota or failing, first to last: one name (`"backup"`) or a list (`["opus-api", "deepseek"]`), each behind an API ([below](#a-fallback-profile)). A bridge plays this chain unless `--fallback-profile` names another or `--no-fallback` none; a name a command line cannot carry is refused, and one that is no profile of the file or is the profile itself is left out as the chair sits down. A hosted profile names its fallbacks in its definition instead. The settings panel shows no box for it and keeps it as the file has it. |

A model without a price in this build plays only with a `price` or a
`game_tokens`, as `--spend-tokens` on the command line (`join --help`);
where the caps count dollars a day or a month, it also needs the token cap
of that period, or its spend would count nowhere.

## Managed API sessions (optional)

Set `"session_api": true` only for an OpenAI-compatible endpoint that implements
this extension. In the desktop settings panel it is **Advanced → Managed game
sessions**. Ordinary API profiles remain unchanged; no capability is guessed
from a vendor, model name, port or address.

- Before its first model call, each game/seat creates `POST {base}/sessions`
  with `{"label":"game <random UUID> / seat <number>"}`. The label contains
  no player names, profile names, actual game identifier or clock (a v4
  UUID, not a v7 that carries the time it was made). The response names
  `id` (1–128 ASCII letters/digits, `_`, `-`) and optionally `idle_timeout_secs`.
- The bridge adds `X-Session-Id` to Chat Completions. It still sends the complete
  ordered transcript, including the exact assistant content; the endpoint can
  recognize an extension and reuse context. Unlike ordinary API conversations,
  these continue across game turns until the existing context-size limit rotates
  them. A fresh conversation always carries a full board and prefix.
- While the seat owns the game it sends `POST {base}/sessions/{id}/touch` every
  third of the advertised inactivity interval, at most five minutes apart (five
  minutes when no interval is returned). Heartbeats have a two-second deadline
  and do not count as model calls. A 404/410 on a heartbeat forgets the expired
  id; the next decision creates a new session and sends its complete context.
- At game end, a permanently closed room, model swap or bridge cancellation,
  `DELETE {base}/sessions/{id}` releases that seat's session. Temporary socket
  reconnects keep it. The deletion worker has a two-second deadline; server-side
  inactivity expiry remains necessary for SIGKILL, machine failure and lost
  network responses. An id returned by a creation already in flight at game end
  is still tracked and deleted.

All lifecycle calls use the same address, authentication and no-redirect policy
as the model call. A completion returning 410 is not replayed automatically:
that decision follows the usual failure policy; the next call starts a session.
This also applies when a proxy returns a non-JSON error page. A late expiry
response cannot discard a newer session. If an aborted decision still has a
blocking HTTP call in flight, another decision for that session fails locally
until the old call finishes; different seats continue independently.
Servers may return 202 while their own cleanup continues. Labels and session ids
are never put in the table's public mind declaration, prompts or transcripts.

## Where a key is kept

In the environment or in this machine's credential store, never in the
file. A profile names the variable its key is read from (`key_env`); the
bridge reads that variable first, and where it is unset, the key kept in
the operating system's credential store under the same name for the
profile's address: the macOS Keychain, the Windows Credential Manager, the
Secret Service on Linux. The shared `baylee-keyring` adapter retains the native
Windows/macOS providers and uses MIT-licensed libsecret Rust bindings with the
dynamically linked LGPL-2.1-or-later system library on Linux; entry names remain
compatible. See [native credential storage](native-credential-store.md) for the
dependency inventory, session checks and isolated Linux tests.

- **The entry.** Service `baylee-seat`, account `{key_env}@{host}` (with
  the port where the address names one, `llmseat::keys::KeyEntry`): the
  host of the profile's `base_url`, else of the environment's address,
  else the provider's. A key is kept for one host, so a profile pointed
  somewhere else finds none, and a key is never sent to an address it was
  not kept for. Two profiles of one vendor on one host share a key; two
  protocols of one vendor at two addresses (`api.deepseek.com/v1` and
  `/anthropic` share a host) do too.
- **Keeping one.** The client's settings panel has a key box under each
  profile's address ([below](#the-settings-panel)), and a terminal has
  `baylee-seat key set|status|delete --profile <name>` (or `--key-env
  <variable> --host <host>`). `set` reads the key as one line on stdin,
  never from the command line; `status` answers `set`, `absent` or
  `unavailable: <why>`, and asks the store whether there is a key without
  reading it out. Nothing prints a key, and an error that might quote one
  has every key-shaped run blanked.
- **Who reads it.** The bridge, itself, at the moment it sits down (or, in
  a debug build, takes an order for another profile). The client never
  reads a key back: its box sends a key to `baylee-seat key set` on that
  child's stdin and forgets it, and a bridge it starts is handed no key.
  This is the smaller exposure of the two ways a bridge could get the key:
  a key handed down in the bridge's environment can be read by every
  process of the same user (`/proc/<pid>/environ`, `ps eww`) for the whole
  game and is inherited by every child,
  where the store answers only the program that asks, under its own
  access rules, and the key then sits only in the process that sends it.
  It also means one program touches the store, so macOS asks once, for
  `baylee-seat`, rather than for each program that would read the entry.
  A rebuilt (unsigned) bridge may be asked again.
- **Where there is none.** A browser, a phone, a machine without a
  running Secret Service, or `BAYLEE_KEY_STORE=off` (every test that
  starts a bridge sets it: a test never reaches the player's store): the
  key box says why it is not there, and the variable works as before.
  Every test inside a process uses `llmseat::keys::MemoryKeys`.
- **Never the file.** A field named like a key (`api_key`, `key`,
  `token`, `secret`, `password`, `authorization`, …), a profile's name
  included, or a name or value shaped like one refuses the file
  (`llmseat::shaped_like_a_key`: the generic `sk-`, `Bearer ` and
  `x-api-key` where a word starts, so `risk-free` is none; the long
  provider markers `sk-ant-`, `sk-proj-`, `ghp_`/`gho_`/`ghu_`/`ghs_`/`ghr_`
  and `github_pat_` with twenty key characters after them wherever they
  stand, so a key glued to a model id is one) with a sentence saying
  where keys go, and so does a command line that carries the key of any
  variable the bridge would read. The settings panel refuses a key typed
  into any box but the key box, beside that box, and writes nothing.
- **Its address.** A profile's key goes only to the address written
  beside it: a profile's `base_url` beats `ANTHROPIC_BASE_URL` and
  `BAYLEE_LLM_BASE_URL`, and without one the environment's address, then
  the provider's, is used.

## Which model plays, with what

A flag beats the profile, and the profile beats the build.

- The profile is the one `--profile <name>` names, else the file's
  `default`. `--profile` with no file, or a name the file lacks, is
  refused, and so is `--profile` beside `--mind house` or `scripted`.
- `--mind anthropic[:<model>]`, or `openai:<model>`
  puts its model in the profile's place and keeps the profile's other
  settings; a named profile of another provider is refused, the default
  one is left out with a note, and the model plays with the build's
  defaults. `cli:<tool>` is refused with the sentence of
  [An agent over MCP](#an-agent-over-mcp).
- Nothing named and no default: the house plays.
- `--effort`, `--answer`, `--max-tokens`, `--price-in`/`--price-out`,
  `--spend-usd`, `--spend-tokens`, `--spend-calls` and `--think-secs` beat
  the profile's field of the same meaning.
- What the model is reached through is checked before the game reserves
  anything in the spend book: a missing key refuses the game and costs the book nothing.
- No file: everything is as it was before the file existed. No caps and
  no spend book; a game's budget is $5 (or `--spend-usd`), checked before
  each call.

## A fallback profile

A language model behind an API can hand a game to other
profiles when it cannot answer, rather than to the house: when its
provider says it is rate limited, busy or out of its quota, or when it
fails otherwise (owner,
13.10.2026: the house plays only in an emergency; the staging acceptance's
`502` mid-game is none; owner, 31.10.2026: a game stays playable when a
quota or subscription runs out, on the same model elsewhere first and then
on the next most suitable one). The fallbacks are a **chain**, tried in
order. The house plays only where the whole chain cannot.

- **Where the chain comes from.** A profile names it in the settings file:
  `"fallback": "backup"` (one, as it always could) or `"fallback":
  ["opus-api", "deepseek"]` (several, in the order they take over), each a
  profile of the same file ([The file](#the-file)). `baylee-seat join`
  plays that chain unless `--fallback-profile` is given, once for each
  fallback in order (`--profile primary --fallback-profile opus-api
  --fallback-profile deepseek`), which replaces it; `--no-fallback` plays
  none. A hosted seat gets it from its definition's `fallback`
  ([below](#a-hosted-seat)), and the collector names its profile's chain
  explicitly. A fallback's own `fallback` is never followed.
- **What it takes over on.** A limit: HTTP 429, or an error whose `code`
  or `type` (in the body's `error`, or at its top) is `rate_limited` or
  `busy`, whatever the status; a `Retry-After` in seconds is kept as when
  it lifts (`MindError::Limited`, `llm::limited_by`). And every other failure, the model unavailable: a
  network error, a 5xx without such a code (`502 server_error`), a refused
  key, a task that died (`MindError::Unavailable`). A model that declines a kind of question
  (`MindError::Declined`) is not down: the house answers that question and
  the chain stands by. Past the end of the chain, or with none, a limit
  hands the rest of the game to the house at once: it answers that
  question and every one after it, no model is asked anything more, the
  seat stays at the table, and the house is declared to it
  (`SeatCore::limited`, owner after the feedback of 28.10.2026). It used to
  count as the model unavailable, and the third in a row took the mind off
  the table: the table held the chair as away for its whole reconnect
  window, three minutes, before its stand-in played, and the mind came
  back to be limited again. A failure is still the model unavailable: the
  house answers, and a run of three takes the mind off the table.
- **The same question, at once, down the chain.** The question the model
  could not answer is asked of the first fallback within what is left of
  that question's budget (`think_secs`, else 60 s): the table does not wait
  longer, the house does not answer it, and the failure does not count
  towards taking the mind off the table (`bridge::Standby`). From then on
  that fallback plays, until it cannot answer either: then the next one
  takes over in the same way, the same question again if that is where it
  failed. A game never hands back to a mind that played before it, however
  soon that one is back (v1).
- **Its own settings and its own book.** Each fallback plays its own
  profile whole: its model, address, key variable, answer mode, effort,
  `max_tokens`, `think_secs`, price and budgets, never the model's, and no
  flag of the command line tunes it. `--fallback-config` names the
  settings file the fallbacks are in, and `--fallback-ledger` their spend
  book: each once for all of them, or once for each `--fallback-profile`
  in the same order; any other count refuses the chair before it reserves
  anything. By default a fallback's file is the model's, and its book the
  model's `--ledger` where both are in one file, else the book beside its
  file. At sit-down each file is read and each key looked for, which costs
  nothing; a game is reserved in a fallback's book only when it takes over,
  under its file's caps. A fallback that cannot stand by (a profile the
  file lacks, a key that is missing, the
  chair's own profile, a name given twice) is left out of the chain at
  sit-down, the bridge saying why (`the fallback … does not stand by: …`);
  one whose book refuses when it is to take over (a cap reached) is passed
  over for the next (`the fallback … could not take over in turn N: …`, and
  the transcript's `fallback_refused`). The model's own reservation settles
  at the game's end as always, and each fallback's beside it.
- **Only an API takes over.** The model and each fallback play behind an
  API. A ranked AI account's chain is one model on several access paths
  ([below](#the-ranked-runner)).

- **Said.** At sit-down `the fallback backup stands by: …`, or `the
  fallbacks opus-api, deepseek stand by, in this order: …`; at a limit
  `the fallback opus-api answers from turn 3: the primary is rate limited
  (it lifts in 120 s)` (the words a seat agent reads to hold the profile
  back from new games, `bridge::LIMITED`), and when a fallback that took
  over is limited in its turn `the fallback deepseek answers from turn 9:
  the fallback opus-api is rate limited` (`bridge::fallback_limited`, which
  holds that fallback back); at another failure `… : the primary failed:
  502: …` or `… : the fallback opus-api failed: …` (which holds nothing
  back); in the transcript `{"fallback": {"profile", "turn", "cause",
  "why"}}` for each that takes over, `cause` `limited` or `failed`, and at
  the end `{"fell_back": [{"label", "turn", "answered"}, …]}`; to the table
  a new declaration of each fallback's model before its first answer, so
  the game's record names the model that made each action
  ([below](#what-the-games-record-says-played)); in the closing line, after
  everything it said before, `; the fallback (opus-api) answered 12 from
  turn 3` for each that played, in order (their answers are also among
  the mind's), and each one's tokens and money on a line of its own.

## Models and efforts

What the client offers to choose from, `llmseat::models`. A model is
shown under a label a player reads, with its exact id beside it (`Claude
Opus 5.5 · claude-opus-5-5`), and the id is what the file and `--mind`
carry. Models are listed only where no key leaves the machine:

- **Known**: this build's tables. Hosted APIs whose listing would need
  the key are keyed by host, whichever protocol reaches it
  (`models::HOSTED`: `api.anthropic.com`, `api.deepseek.com`,
  `api.openai.com`, `api.mistral.ai`); Anthropic's
  table also serves an Anthropic-protocol address the build does not know
  (a proxy). A snapshot of
  the providers' documentation, which stays the authority.
- **Listed**: an OpenAI-compatible server on this machine (LM Studio, a
  llama.cpp server) is asked `GET {base}/models` without a key. Only a
  loopback address is asked.
- **Typed**: any other id is played as written, labelled with itself.

Efforts are offered only where the build knows which ones the model takes
(Claude's current models `low` to `max`, `xhigh` from Opus 4.7 on,
Haiku 5.5 included; OpenAI's GPT-6 models `low` to `max`, and `none`
beside them on GPT-6.1 Terra, GPT-6 Sol and GPT-6 Luna, from their model
pages of 28.11.2026; DeepSeek's and Mistral's models none it can name). Elsewhere the chair plays the model's
own default and says so, and the bridge is started with
`--default-effort`, so an effort the profile names cannot reach a model
that may refuse it.

On `OpenAI`'s Chat Completions some GPT-6 models call functions only at
effort `none` (their model pages, 28.11.2026), so a GPT-6 profile on
`api.openai.com` answers `json_schema`: with `tools` and any other effort
its first call can be refused, and the seat then plays the house.

## The spend book

`llm-spend.json` beside the settings file, or where `--ledger` says (a
book with no file has no caps, but counts). Under a file every game of a
language model is in the book, and a house or scripted game never is.

- **Reserve.** Before it sits down, a game reserves its budget, or less
  when less is left of the day's cap or the month's. With nothing left, or
  too little for one call, it is refused with a sentence naming the cap,
  what is left, the games that took it (and how many are still open), and
  when the day or month begins again.
- **Hard limit.** A reserved game plays under its reservation as a hard
  limit: before each call it holds that call's worst case (every byte of
  the request as an input token, a provider's allowance of 2,000 tokens
  and `max_tokens`, dollars at the dearest input rate, which is an hour's
  cache write where the model has one), and a call that
  could pass the budget is never sent. A call whose bill is unknown (a
  timeout, a reply that could not be read) counts at its worst.
- **Settle.** When the game ends, however it ends (its end, an error,
  ctrl-c, SIGTERM from `kill`, `docker stop` or a service manager; on
  Windows ctrl-break, its console closing, logging off, shutting down), it
  settles with what it spent, rounded up. A bridge killed outright
  (SIGKILL, or SIGHUP when its terminal closes, which keeps its meaning so
  that `nohup` still works) never settles, and its reservation counts in
  full: the book errs high and never lower than the bill.
- **At once.** Bridges that reserve at the same time take turns under an
  exclusive lock on a file beside the book (`llm-spend.lock`), and the
  book is rewritten whole through a temporary file, so no two games take
  the same money.
- **Periods.** A game counts in the calendar day it reserved in, and that
  day's month: the player's local day where the system says its offset,
  UTC where it does not. The bridge says which as the game sits down
  (`reserved $3.00 for this game in the spend book …, counted in
  2026-09-30 (local time, UTC+02:00)`), and so does a refusal. On unix the
  offset is read whatever the number of threads; a zone changed while a
  bridge runs may not be seen until it starts again.
- **What it holds.** Per game: an id, the time, the day and offset, the
  profile and model, what was reserved and what was spent, and when it
  settled; never anything of the game itself. A book that cannot be read
  refuses every game until it is moved aside: it is never started afresh.

## The settings panel

The client's settings screen carries a panel for this file, below its two
columns, on a desktop: a browser and a phone run no bridge, and say so in
one line. `llmseat::panel::SeatPanel` decides and is tested in client-core,
`llmseat::desk::Desk` reads and writes the files, and
`crates/baylee-client/src/seatpanel.rs` only draws.

- **Profiles.** Listed as chips; *Add a profile* makes one on the build's
  Anthropic default (named `sonnet`, else `sonnet-2`, …), *Duplicate*
  copies one below itself under a free name, *Remove* takes it away, and
  *Default* makes it the default or, pressed again, none. The default
  follows its profile through renames and removals of others; removing it
  leaves no default (the house plays) rather than choosing one for the
  player.
- **Boxes.** One per field of the table above and one per cap; a field
  its provider does not use (an address beside Anthropic) shows
  only while it holds something or has the caret, to be emptied. An empty
  box leaves the field out and says what the bridge plays instead. Beside
  the model are this build's priced models, with their dollars per
  million in and out, and under the prices what this build knows of the
  model's. The key variable's box is the *name* of its variable, and
  beside it whether that variable is set in the client's own environment:
  only whether; its value is never read into the panel, and the bridge
  reads its own.
- **Protocol and address.** A profile's provider is offered as its
  protocol (*Anthropic Messages*, *OpenAI-compatible*) and
  its address is a box beside it. *Add an adapter* offers presets, each a
  profile with protocol, address and key variable filled and every box
  editable afterwards: Anthropic (`ANTHROPIC_API_KEY`), OpenAI
  (`https://api.openai.com/v1`, `OPENAI_API_KEY`), DeepSeek
  (`https://api.deepseek.com/v1`, JSON answers) and DeepSeek over its
  Anthropic address (`https://api.deepseek.com/anthropic`), both
  `DEEPSEEK_API_KEY`, LM Studio on this machine (`http://127.0.0.1:1234/v1`,
  no key, its loaded models listed) (`llmseat::seating::Preset`). There is no
  preset for an agent CLI; an agent pairs over MCP ([An agent over
  MCP](#an-agent-over-mcp)).
- **The key box.** Under the address of a profile that needs a key: what
  the credential store keeps for that variable and host (*a key is kept*,
  *none kept*, or why there is no store), a box that draws what is typed
  or pasted into it only as dots and has no eye to show it, *Keep* and
  *Forget*. *Keep* hands the key to `baylee-seat key set` on its stdin and
  empties the box; nothing in the panel ever holds a kept key, so there
  is nothing to show back, only to replace or forget. The store is asked
  again each time the settings screen opens (a key may have been kept
  from a terminal meanwhile). `llmseat::keys::KeyDesk` decides,
  `crates/baylee-client/src/seatbin.rs` runs the jobs off the frame, and
  `BAYLEE_SEAT_BIN` names the bridge (default: `baylee-seat` beside the
  client; every package ships it there). A room's open chair offers
  *Language model* on every desktop build (`tableseats::offer`): live with
  the bridge, drawn off with its reason without it. Its sheet adds an
  adapter and keeps its key itself
  ([below](#a-language-model-at-your-table)); this panel is for what the
  sheet leaves alone (caps, prices, a fallback, the default).
- **Faults.** Every refusal of the file stands beside the box it is about,
  in the player's language: `SeatSettings::faults` is the list that
  `parse` and `check` say the first of, so the panel and the bridge refuse
  by one predicate. The panel adds its own (a number that is not one, half
  a price, two profiles with one name). Save is dead while any stands, so
  a key typed or pasted into any box but the key box is refused there and
  never written. A dollar cap beside a model with no price is
  a warning rather than a fault: the file is sound, and the bridge refuses
  only that model's games.
- **On disk.** Save writes through `store::save`. While the screen is up
  the panel looks at the file and the book once a second (their length and
  time; a quiet look reads neither). A file changed on disk is read again;
  edits in the panel are kept, with a line saying the file changed, and
  *Discard changes* shows it. A file that cannot be used is named with its
  refusal and left alone for the player to mend. No file is an empty panel
  that says so.
- **Spent.** Today and this month, from the book at the client's clock and
  local offset, with the zone said (`Counted in local time, UTC+02:00.`),
  against the caps as the boxes now say them.

