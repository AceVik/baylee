# Computer players

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** seat declarations and hosting protocol.
**For** operators, bridge authors and anyone offering a model in a room.

**In short.** A declaration records who answered. A hosted profile
controls which model may take the chair and who takes over on failure.

## An AI seat's reasoning

A seat bridge (`baylee-seat`, `docs/llm-seat.md`) may send `AiLog { note,
thinking }` beside an answer its mind made: the note it wrote (the answer it
chose, what it said, tokens and time) and the model's reasoning. It is a
debugging and sparring tool, and it exists **in debug builds only**
(`cfg!(debug_assertions)`).

- **Traitor and Hidden Teams keep reasoning private in every build.**
  The engine drops every incoming `AiLog`. A model could name a role
  or allegiance shown only to its seat.
- **Other tables in debug builds.** The engine-server forwards it to
  every other attached seat, the other side included. A model reasons over
  its whole view out loud, its hand and what it scried, so a debug engine
  hands every seat hidden information, on purpose: never host a game for
  people who did not come to watch the AI think on a debug engine-server.
  Never back to the sender, never to a seat without a socket, and never
  into the game log, a view or a record.
- **Release builds: none.** The engine-server drops every `AiLog`, the
  bridge sends none, and the client queues none, so its panel's door never
  stands. Release is what is deployed and what CI's `test-release` job
  runs, so a release build never hands one seat's reasoning to another.
- **The engine names the sender.** `AiLog.seat` is overwritten with the seat
  the frame came from, so a socket cannot speak in another seat's name.
- **The bridge sends it for its model's answers only.** Not for a standing
  answer, a plan's next tap (the mind's answer, made with no model time)
  or the house's; each one counts against the seat socket's rate like any
  frame, and its note and reasoning are cut at a character boundary to
  16 KiB each, well inside `MAX_SEAT_FRAME`.
- **Not a move.** No journal, hash, clock or pump; it is heard before the
  curtain as after.

The client shows it in the AI log panel (`hud/ledge/ai_log.rs`, lines from
`client-core::aisaid`, which cuts them at a character boundary to what a
panel holds), whose door stands in the tray once something has arrived;
a release client spawns no panel and queues nothing for one.

Tests: one for each build at each of the three ends, `cfg`-guarded so that
`cargo test` and CI's release run each check their own: the engine-server
(every other attached seat, named as the sender; nobody), the bridge
(`baylee-seat`'s `seat/tests.rs`: sent beside the model's answer; never)
and the client (`log_feed_tests.rs`: queued and its door standing;
dropped).

The message needs no change to `PROTOCOL_VERSION`. Like `FlushRecord`,
it can be ignored. An older engine drops an unknown seat message
(the `_` arm in `seat_frame`). An older client skips an empty envelope.

## Who answers a seat, as it says

A seat socket says what answers it: `SeatMind { kind, provider, model,
effort, level }`, player → engine inside the `SeatFrame` like `SeatReady`.
It is for the game's record (`records.md` §"The game record"), so a
replay or training reader knows which model made which action.

- **Kinds.** `human` (the client, `crates/baylee-client-table/src/net.rs`),
  `house` with its `level`, `scripted`, `llm_api` (`provider` `anthropic`
  or `openai`, the exact `model` id, `effort`) and `llm_cli` (`provider` the tool, `model`, `effort`), which stays on the wire
  only so that older records and replays are read: no seat
  declares it any more. Built by `baylee_seat::declare` from what the
  bridge plays. A paired MCP companion sends `mcp` with all four text fields
  empty. The record identifies the controller transport. Ranked model
  eligibility is established separately.
- **When.** Once on every socket, before its first answer, and again
  whenever it changes. The client puts it first in each socket's outbox
  (after a redial's `Resume`, since a mid-game redial sends no
  `SeatReady`); the bridge sends it beside its `SeatReady`, which it sends
  on every socket, and `SeatCore::declare` sends a swapped model at once. The engine writes a line only when the declaration
  differs from the seat's last; a socket that reconnects and says the same
  writes nothing.
- **Self-declared, and checked for its shape only.** Nothing proves a
  client is what it says, and the record says so: the line is
  `declared_mind`. `baylee_protocol::mind::fault` is the one check (the
  engine refuses by it, the bridge and the client test what they send by
  it): a kind is said; each field is a short word (32 characters, 100 for a
  model) of letters, digits and `-_.:/@`, so no space (no prompt), no
  control or bidi character, no `://` (no address, with or without a
  password in it), and nothing `shaped_like_a_key` (the predicate the
  settings file uses, now in `baylee-protocol` and re-exported by
  `client-core::llmseat`). There is no field for an address, a key or a
  profile name. A refused declaration is dropped and logged without its
  text; it is not answered with an `Error`, which a seat reads as its
  answer refused. A seat's record holds at most `MAX_DECLARATIONS` (256).
- **Shown to nobody.** Not in a view, the roster, the game log or a frame
  to any seat; no `VIEW_VERSION` change. What the table already sees is
  the chair's name, whose prefix the bridge must sit under (`LLM-`,
  `HOUSE-`, `TEST-`).
- **Not a move.** No journal, hash, clock or pump; heard before the curtain
  as after.
- **`PROTOCOL_VERSION` does not move**, as it did not for `AiLog`: seat to
  engine only, an engine from before it drops it (`seat_frame`'s `_` arm),
  and no client is ever sent one.

In the record it is `{"kind":"declared_mind","n":…,"at":…,"seat":0,
"mind":{"kind":"llm_api","provider":"anthropic","model":"claude-opus-5-5",
"effort":"high"}}`, empty fields left out. A seat's first one comes before
its first input, so it heads the seat's part of the record (the header is
written before any socket exists); later ones are changes where they
happened. A declaration holds for the seat's `seat`-sourced inputs until its
next one; `clock`, `house` and `stand_in` inputs are the house's whatever
was declared, and `chair` lines say when the house took or gave back the
chair. A new socket that answers before it declares anything ends the last
declaration with `{"kind":"undeclared"}`, so an older client is never
credited with what the bridge before it said; a seat with no declaration
before an input is not known. Within a bridge, an answer its standing
orders, its house fallback or its least answer gave is sent like the
model's and goes under the declared mind; the bridge's transcript
(`--transcripts`) says per answer who made it (`docs/llm-seat.md`).

`RECORD_VERSION` stays 1: a record without declarations replays as it did
(`a_record_without_declared_minds_replays_to_the_same_game`), and a reader
from before them, which stops at the first such line as unreadable, is not
the build that wrote it; a record is replayed by its own build.

The gateway never decodes a `SeatFrame`, so `game_record_seat` gets no
column for it: a query by model reads the record.

## Capabilities, not a dev flag

`GamePreset` carried `dev_mode: bool` — "enables `DevCommand`s (never in
normal lobbies)". Nothing ever read it, and it arrived **inbound** in
`GamePresetMsg`, so the one thing it could do was let whoever opened the
socket ask to be trusted. Field 3 is now `reserved`.

`SeatSpec::capabilities` replaces it: per seat, `Default` is nothing, and
the host is the only thing that grants any. `dev_commands` is what the
engine checks — `Engine::dev_state_mut(seat)` returns `None` for every seat
without it, where the old `state_mut_dev()` took no seat and asked nobody.
`see_hidden` is reserved for a judge or replay view and is granted by
nothing yet.

The gateway builds lobby presets with no capabilities at all, and
`gamehost::preset` has the test that says a wire preset cannot grant itself
one.

## AI views and private scouting

`HeuristicAgent::act(&PlayerView, &Pending)` uses the same filtered view as a
networked player. The host can additionally provide borrowed selected-effect
context and a private scouting report to an active house AI. A fair level
(every level but `seer`, `docs/house-ai.md` §"Fair by default, and the one
level that peeks") is told its own submitted deck and nothing hidden; only
`seer` is given the privilege of current hands, opponents' submitted decks
and library depth, and every list of levels labels it unfair. No scouting
report is added to `Pending`, `PlayerView`, `GameStatic`, or a protocol
envelope, so this does not change the view version. The decision context's
public part does ride beside a seat's question, for the seat it asks
(`decisions.md` §"What a question is about").

The authorization lives in `gamehost::scouting::request`, which checks the
current controller and its level for every call. Only `SeatKind::Ai`
qualifies, and only at a level that peeks for anything past its own deck. A `Driven`
AI chair is being played by a human and is refused; `StandIn` belongs to a
human and is also refused. No network request can invoke this private module.
Reports have no serialization and are consumed for one decision without
teaching the print-disclosure table or retaining hidden cards in an agent.

Two fields moved into the view to make that possible, and both are things
a human client wanted anyway: `SeatView::mana_pool` (floating mana is
public at a real table, and the seat deciding whether to tap another land
needs it) and `PublicObject::mana_value` (what a spell on the stack
actually cost). That is **`VIEW_VERSION` 5 → 6**.

`play_game` moved from `baylee-ai` to `baylee-gamehost::harness` for the
same reason: building a view takes the engine, which is the boundary the
agent may not cross.

The agent does depend on `baylee-cards`, and that is not a hole in the
same wall. `LegalActions` names an activated ability as a
`(source, index)` handle and carries nothing about what it costs or does,
so deciding whether to use one means reading the registry — which is
public card data, identical for every seat, and exactly the lookup the
client makes to label the same buttons. The line is *state* versus
*printed text*: a registry answers "what does Arid Mesa say", never "what
is in that library".

## The house's search at a hosted table

The engine server has the house levels try their options
in copies of the game before they answer, at every table it hosts
(`docs/house-ai.md` §"Foresight", §"Foresight at a host"). Nothing a
client sends or is sent changes, the protocol and view versions stay, and
nothing new is read from a client. The engine link gains one field the
gateway fills: `GameSetup.seat_accounts`, whether an account sits in each
chair (a seat bridge its host handed a chair to has none).

- **What decides what a search may spend.** A player names a level in the
  lobby, as before (`ai` on a room's chair or a one-tap game, checked with
  `AIProfile::named`: the six levels, nothing else). The gateway builds the
  chair's profile from the name and sends it to the engine in
  `GameSetup.preset_json`, with the level's foresight tier and its
  generation-9 bound. The engine grants the operator's share of that bound
  under a ceiling of `expert`'s, whatever the preset says. An AI profile
  built from the protocol's numbers (`GamePresetMsg`, the dev harness's
  `CreateGame`) has no tier and never searches. No client field raises
  compute.
- **What the operator sets** (the agent's environment, which its engines
  inherit; `docs/dev/environment.md` §"Engine server (baylee-engine-server)"): the switch, the
  share of each level's bound, the searches at once on the machine, the
  wall guard. Searches at once are held across the agent's engines by locks
  on files in a directory the agent makes (`BAYLEE_FORESIGHT_SLOTS`).
- **What a player sees.** Each searched answer ends a pump slice, so a
  player gets the house's frames between two searches, and the engine reads
  clock probes, flushes and seat changes between them. A searched answer
  takes up to about a second of a core at `expert` (most take a tenth of
  that) and never more than the wall guard (three seconds by default) plus
  one engine step; where no slot is free or the guard passes, the level
  answers as its heuristics do, at once.
- **Records and replays.** The house's answers are inputs of the record as
  before. A replay, a projection (`replays.md` §"Replays") and a
  resumed table apply the recorded answers and ask no house, so a search
  that was given up, or never made for want of a slot, replays exactly as
  it was played.
- **Only while a person plays.** The house searches only while a chair an
  account sits in (`GameSetup.seat_accounts`) still plays: answers over a
  socket and has not conceded, lost or left. When the last person concedes
  the gateway frees their account at once (`SeatParticipationEnded`), and
  the rest of that game holds no search.
- **A game nobody plays any more.** Once no seat answers over a socket (no
  person and no seat bridge), the house plays the game out alone, by its
  heuristics, so that its result and its record stand, within 5,000 of its
  answers and 20 seconds (`REMAINDER_ANSWERS`, `REMAINDER_MS`). Past either,
  the engine closes it as an admin closes one: `GameClosed` to whoever is
  watching, the record's last piece, and `GameEnded` with no winners and
  the reason `nobody is left`.

## Hosted language-model seats

A room's host may seat a language model that runs on the operator's
machines rather than on its own: a **hosted seat**. Every platform can
order one (browser and phone included), because the bridge
(`baylee-seat join --chair-ticket`) runs beside a **seat agent**
(`baylee-seathost`), not on the player's machine. The gateway stays
rules-free: the bridge is an ordinary seat socket whose frames are
forwarded byte for byte, and everything the gateway says about a profile
(state, games, spend) is what a seat agent *reported*; it derives none of
it and keeps none of it on disk. `docs/llm-seat.md` §"A hosted seat" is
the seat agent's side.

### The seat agent's socket: `GET /seathost/ws`

A seat agent dials the gateway as an engine agent does, on a route of its
own, with its own secret, **`BAYLEE_SEATHOST_TOKEN`** (32 characters at
least, one word, none of the gateway's other secrets; unset, the route
refuses everyone and the gateway offers no hosted seat). Over
`BAYLEE_UNIX_SOCKET` it is *local*, which is the only way a key may travel
to it (below). Several seat agents may be connected at once, on several
machines; each is known by the **name** in its hello (1–64 of
`A-Za-z0-9._-`, `BAYLEE_SEATHOST_NAME`), stable across restarts, and a
second one under a name that is connected is refused.

Frames are **JSON text frames**, one object each, tagged by `"type"`
(`baylee_protocol::seathost`). Not `Envelope` entries: the link is a
control plane between two builds of one workspace that the gateway never
forwards to anyone, as `preset_json` is JSON, and it touches neither the
player protocol nor `PROTOCOL_VERSION`. The hello still states the version
and is refused on a mismatch (`version_refusal`), as every peer's is.

| direction | `type` | fields |
|---|---|---|
| agent → gateway | `hello` | `token`, `name`, `protocol_version`, `capacity` (live bridges at once, `0` = no bound) |
| gateway → agent | `welcome` | `heartbeat_secs` |
| gateway → agent | `refused` | `message` (then the socket closes) |
| agent → gateway | `profiles` | `profiles`: every profile it holds, whole, on connect and after every change (below) |
| gateway → agent | `start_seat` | `order`, `game_id`, `seat`, `profile`, `chair_ticket`, `gateway_url`, `deck_text` (optional, a deck in any format the bridge reads) |
| gateway → agent | `stop_seat` | `order` |
| agent → gateway | `seat_status` | `order`, `kind` (`started`, `failed`, `exited`), `detail` (one sentence, never a key) |
| gateway → agent | `profile_write` | `request`, `id`, `definition`, `admin` |
| gateway → agent | `profile_delete` | `request`, `id`, `admin` |
| gateway → agent | `control` | `request`, `id`, `action` (`probe`, `enable`, `disable`), `admin` |
| gateway → agent | `key_write` | `request`, `id`, `key` (absent = forget the key), `admin` |
| agent → gateway | `answer` | `request`, `ok`, `error` (a sentence, when not ok) |
| both | `heartbeat` | — |

A seat agent that sends nothing for two heartbeats is dropped, and its
profiles leave the offer with it. The chair ticket in `start_seat` is the
same class of secret a host's client is handed; the seat agent gives it to
the bridge as its first stdin line, never an argument, and logs it nowhere.

**A profile, as reported** (`profiles[]`):

```json
{"id": "sonnet", "label": "Sonnet", "vendor": "Anthropic", "kind": "api",
 "model": "claude-sonnet-5-5", "state": "available", "until_unix": null,
 "games": 1, "max_games": 4, "enabled": true, "canary": false,
 "caps": {"day_usd": 10, "month_usd": 100},
 "spent": {"day_usd": 0.42, "month_usd": 3.1, "day_tokens": 0, "month_tokens": 0},
 "key": "kept", "last_error": null, "last_ok_unix": 1791800000,
 "diverts": null,
 "definition": { "…": "the profile_write definition" }}
```

- `kind` is `api` (a model behind an HTTP API and a key). Older agents
  may still report `cli`. Such a profile is refused and never plays
  (`docs/llm-seat.md` §"An agent over MCP").
- `state`: `available`; `busy` (`games` = `max_games`, or the seat agent at
  its capacity); `exhausted` (a cap of the profile's spend book is reached,
  or the provider said it is limited; `until_unix` when it is known when
  that ends); `probing` (its check is running); `needs_login` (the
  check says signed out); `failing` (its check failed: no key, the
  endpoint refused, the program is missing; `last_error` says which);
  `disabled` (switched off).
- `key`: `kept`, `absent`, `none_needed` (an endpoint that takes none), or `unavailable` (the seat agent has no key store). Never the key.
- `caps`, `max_games`: absent = none. `spent` is the profile's own spend
  book for the current (UTC) day and month.
- `diverts`: the fallback a new game of this profile starts on now, the
  first available of its chain (§"A fallback profile"), absent otherwise.
  While it is set the profile is reported `available` with no
  `until_unix`, its `games` and `max_games` still its own.

**A profile's definition** (`profile_write.definition`, and as reported):

```json
{"label": "Sonnet", "vendor": "Anthropic", "enabled": true,
 "max_games": 4, "caps": {"day_usd": 10, "month_usd": 100}, "canary": false,
 "fallback": "sonnet-backup",
 "profile": {"provider": "anthropic", "model": "claude-sonnet-5-5", "effort": "medium"}}
```

`profile` is one profile of the settings file in its own format
(`docs/llm-seat.md` §"The file"), held to the same refusals (no key and no
key-shaped value in any field); `max_games`, `caps`, `canary` and
`fallback` are each optional and off when absent; `label` and `vendor` are
1–40 characters with no control character (`vendor` is what the room shows
as "game data goes to …"); `fallback` is another profile id of the same
seat agent, or a list of them in the order they take over (§"A fallback
profile").

### Which profiles a player sees: `GET /lobby/llm-profiles`

Any signed-in session (`401` without); listed are only the profiles open
to its account (§"Who may seat which model"), so a guest's list is empty:

```json
{"profiles": [
  {"id": "sonnet", "label": "Sonnet", "vendor": "Anthropic", "kind": "api",
   "model": "claude-sonnet-5-5", "state": "available", "until_unix": null,
   "games": 1, "max_games": 8, "available": true}]}
```

One row per profile **id**, over every connected seat agent: a profile of
the same id on several seat agents is one row, its `games`/`max_games`
summed (`max_games` `null` when one of them has none), its `state` the best
any of them reports (in the order `available`, `busy`, `probing`,
`exhausted`, `needs_login`, `failing`, `disabled`; `until_unix` the
earliest), its label, vendor, kind and model the first seat agent's by
name. Rows that are not `available` are **still listed**, after every
available one (each group by label), so a player knows the profile exists
and when to come back. `/info` says `hosted_llm: true` while any seat agent
is connected.

### Ordering one: `POST /lobby/games/{id}/chairs/{seat}/hosted`

The room's host, signed in to a **registered account**, with its session:
`{"profile": "<id>", "deck_text"?: "<deck>"}`.

- `403` for a guest (`a guest cannot seat a hosted model; sign in with an
  account`), for a profile not open to the account (`that hosted model is
  not open to your account`, whether a seat agent holds it or not; checked
  before the profile's state) and for anyone but the room's host; `404` no such room or seat;
  `409` a chair that is not an open person's chair of a waiting room, or a
  profile that is not available now — then `{"error", "state",
  "until_unix"}`, also for a profile no seat agent holds (`state`
  `"unknown"`); `503` no seat agent connected.
- Answered `202 {"seat", "profile", "state": "starting"}`. The gateway
  picks one seat agent holding the profile: those whose report says
  `available`, below `max_games` (counting orders still starting) and
  within capacity, the **least busy** first (fewest live games of that
  profile, then fewest bridges in all, then by name). It marks the chair
  `hosted`, mints a chair ticket for it in the host's name
  (`chairs.md` §"A host's chair for a seat bridge"; a hosted ticket is
  redeemed even where `BAYLEE_CHAIR_TICKETS=off`), and sends `start_seat`.
- The bridge redeems the ticket as `LLM-<label>`, the host's delegate, and
  says ready once its mind answered its check. A chair not ready **60 s**
  after the order, or one whose seat agent reports `failed` or goes away
  before the game, is reopened with a `note` and the seat agent told
  `stop_seat`.
- `DELETE …/chairs/{seat}/hosted`: the host takes the chair back before
  the game (`204`); the bridge is stopped. So is it, with `stop_seat`,
  whenever its chair stops standing for the order otherwise: the host
  rearranges the chair (house or open), the host leaves and the room
  closes, the account is deleted, or the bridge leaves on its own
  (`seathost::stop_unseated`).
- Mid-game, a bridge that dies is an absent socket like any player's: the
  house stands in.

In the room's listing a chair carries
`"hosted": {"profile", "label", "vendor", "model", "state", "note"}` or
`null`: `state` is `starting` (ordered, not ready yet), `ready`, or
`failed` (the chair is open again; `note` says why, until the chair is
taken or ordered again). A hosted bridge, like every bridge, plays
**pseudonymised**: its prompts name seats `P1…Pn`, never a display name,
handle, tag, account or game id (`docs/llm-seat.md`). Its
record line says `llm_api` as any bridge's does
(§"Who answers a seat, as it says").

### Who may seat which model

The operator decides per profile which players may seat
it. A profile **id** (the id players order by, over every seat agent that
holds it) has a **policy** on the gateway, in its database
(`llm_profile_access`, `llm_profile_allow`; `baylee_db::llm_access`):

- `registered`: every registered account;
- `listed`: only the accounts on the profile's list;
- `nobody`.

A guest is admitted to none, whatever the policy. A profile without a
stored policy is `listed` with nobody on its list: a **new profile is
open to nobody** until an admin opens it. One profile may be marked
`default_for_registered`, the operator's default seat: it is always
`registered`; marking it takes the mark from any other profile, and setting
another policy on it takes the mark away. A policy and a list may name a
profile no seat agent reports, so an operator can set one up before its
seat agent connects, and stay when it goes. A list row goes with its
account.

The policy is read at each listing (`GET /lobby/llm-profiles` lists only
the profiles the account may seat) and at each order (`403` otherwise);
nothing else reads it. So a change **stops nothing already ordered**: a
chair ordered before, starting or ready, keeps its model, and a game
playing goes on. The client shows the hosted entry of a chair's menu only
when its latest list holds a profile.

On the console (`administration.md` §"The admin console"), with its
checks; every change names its admin and writes an audit line
(`baylee_gateway::audit`, `action=llm.access.policy` with `profile`,
`policy` and `default_for_registered`, `llm.access.allow` /
`llm.access.disallow` with `profile` and the account `accounts` ids; never
a username or handle):

| route | what |
|---|---|
| `GET /admin/llm/access` | `{"profiles": [{"id", "policy", "stored", "default_for_registered", "listed", "updated_at", "updated_by", "connected", "label", "vendor"}]}`: every profile a seat agent reports or a policy names, by id. `stored` false: no policy is kept, and `policy` says `listed` (with nobody on it); `listed` counts the accounts on its list; `connected`, `label` and `vendor` say whether a seat agent reports it now and as what |
| `GET /admin/llm/access/{id}` | the same row and `"accounts": [{"id", "username", "display_name", "handle", "added_at", "added_by"}]`, by username |
| `PUT /admin/llm/access/{id}` | `{"policy", "default_for_registered"?}`; answers as `GET`. `400` for another policy word, or the mark with a policy other than `registered` |
| `POST /admin/llm/access/{id}/allow` | `{"accounts": [<uuid>…]}` (1–200): puts registered accounts on the list (a profile without a policy gets `listed`); all or nothing: `404` for an id no account has, `409` for a guest's. Answers as `GET` with `"added"` (those not on it already) |
| `POST /admin/llm/access/{id}/disallow` | the same body; takes them off; answers with `"removed"` |
| `GET /admin/accounts/lookup?q=` | `{"accounts": [{"id", "username", "display_name", "handle"}]}`: registered accounts whose username or display name **starts** with `q` (any case; `%` and `_` are themselves), the username equal to `q` first, then by username; fewer than 2 characters find nothing, at most 10 are answered, over 100 characters `400`. The list editor's type-ahead; a read, not audited |

`{id}` is 1–64 of `A-Za-z0-9._-` (`400` otherwise). None of these routes
answers `403`: the feedback service reads a `403` from the console as its
token refused (`docs/feedback/moderation.md` §"The admin console").

### The console: `/admin/llm/…`

On the admin listener with the admin checks (`administration.md` §"The
admin console"); every change names its admin (`X-Baylee-Admin`) and
writes an audit line (`baylee_gateway::audit`, `action=llm.…`, the seat
agent and profile id; never a key, a `base_url` or a definition's text).

| route | what |
|---|---|
| `GET /admin/llm/seathosts` | `{"seathosts": [{"name", "local", "capacity", "games", "connected_secs", "profiles": [<profile as reported>]}]}` |
| `GET /admin/llm/profiles` | `{"profiles": [{"id", "label", "vendor", "kind", "model", "state", "until_unix", "games", "max_games", "available", "hosts": [{"host", "state", "until_unix", "games", "max_games", "enabled", "canary", "caps", "spent", "key", "last_error", "last_ok_unix"}]}]}`, ordered as the player list |
| `PUT /admin/llm/seathosts/{host}/profiles/{id}` | body: a definition; `200 {"ok": true}` once the seat agent wrote it, `400` with its refusal; audit `llm.profile.write` |
| `DELETE /admin/llm/seathosts/{host}/profiles/{id}` | `204`; audit `llm.profile.delete` (a key stays in the store) |
| `POST /admin/llm/seathosts/{host}/profiles/{id}/enabled` | `{"enabled": bool}`; `204`; audit `llm.profile.enable` / `llm.profile.disable` |
| `POST /admin/llm/seathosts/{host}/profiles/{id}/probe` | runs the check now (and the paid canary where the profile has one); `202`; audit `llm.profile.probe` |
| `POST /admin/llm/seathosts/{host}/profiles/{id}/key` | `{"key": "…"}` sets, `{"key": null}` forgets; `204`; **write-only**: no route answers a key, only `key: kept/absent`; audit `llm.key.set` / `llm.key.delete` |

`{host}` is a seat agent's name, `{id}` a profile id (1–64 of
`A-Za-z0-9._-`); a host row of `GET /admin/llm/profiles` also carries the
definition's `fallback` and the report's `diverts`. A seat agent not connected is `404`, one that does not
answer within 10 s `504`, its refusal `400` with its sentence. The key
route is `503` (`keys travel only over the unix socket`) unless that seat
agent came in on `BAYLEE_UNIX_SOCKET`: the one hop without TLS is then a
socket on the same machine. The key is held in memory for the request
only, at every hop: no database row, no log line, no argument, no
environment; the seat agent writes it into its key store
(`docs/llm-seat.md` §"Where a key is kept", `file:<dir>`).

### A fallback profile

The house plays a hosted chair only in an emergency. Play continues
when a quota or subscription
runs out, on the same model elsewhere first and then on the next most
suitable one. A profile's definition may name **fallbacks**, other
profiles of the same seat agent: one id (`"fallback": "sonnet-backup"`,
as it always could) or a list in the order they take over (`"fallback":
["opus-api", "sonnet-api"]`). The profile and each fallback play a model behind an API (no hosted seat
starts an agent CLI), and each names the
same `vendor` (case aside), because the room shows the ordered profile's
vendor as where the game data goes, and a fallback plays on in that chair.

- **Checked by the seat agent** at every write and at start
  (`definition_fault`, `definitions_fault`), answered `400` with its
  sentence: valid ids, not the profile itself, none named twice, none
  of another vendor, and none written into
  the profile's own settings (`profile.fallback`; the definition names
  them). A fallback no profile of the seat agent has yet is accepted (it
  may be written next) and is no fallback until it is; at a game a
  missing, switched-off or unfit fallback is left out of the chain, and
  the seat agent's log says so. A fallback's own `fallback` is never
  followed.
- **During a game.** The chair's bridge holds the chain in reserve (a
  `--fallback-profile` each, in order, each with its own settings file and
  spend book): when the model playing cannot answer, because its provider
  says it is rate limited, busy or out of its quota (HTTP 429, the error
  code `rate_limited` or `busy`) or
  because it failed otherwise (a 5xx such as `502 server_error`, the
  network), the question is asked of the next
  fallback at once and that fallback plays on, reserved under its own caps
  and declared to the table (§"Who answers a seat, as it says"), until it
  cannot answer either and the next one takes over. It never hands back. A
  question a model declines stays the house's, and the chain stands by. A
  fallback that cannot take over (its book refuses, no key) is passed over
  for the next; past the end of the chain the house answers, as without
  one. Only a limit is reported to the seat agent as one (the bridge's
  `the primary is rate limited` line for the profile, `the fallback <id>
  is rate limited` for a fallback that took over), so only a limit holds
  that profile back from new games. `docs/llm-seat.md` §"A fallback
  profile".
- **At the start of a game.** While the profile is not `available`, for
  any reason. At its
  `max_games`, limited (a cap of its book, or a provider's limit its check
  or a bridge reported), failing its check, signed out, being checked or
  switched off, and one of its fallbacks is `available`, the seat agent
  starts a new game outright on the first of the chain that is, for the
  whole game, with the fallbacks after it standing by, and reports the
  profile `available` with `diverts: "<fallback>"`; the gateway's pick
  takes such a profile at its bound (the seat agent holds the fallback's),
  and a start the fallback cannot take after all is `failed` as any busy
  one. The game counts in that fallback's `games`, its chair keeps the
  ordered profile's name (`LLM-<label>`), and the order, its status and
  the room's `hosted` entry are the ordered profile's: the player ordered
  it and sees it.
- **Who may.** §"Who may seat which model" is asked of the ordered profile
  only. Its fallbacks are the operator's choice and play for anyone who
  may seat the profile; a fallback's own policy governs ordering that
  fallback itself.
