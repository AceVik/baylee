Hidden Teams gives the model the sizes, face-up teams and current
opponents. Even its own assignment stays hidden until revealed. The seat
uses the host's public hand-sharing permissions. No stop, pass, prompt
or plan depends on a hidden team or its library position. Live reasoning
stays private.

In Star and Traitor each prompt lists the seat's current opponents.
Star marks neighbours as neutral. Traitor gives the model its own card,
the Baron, the truce and any public reveal. At instant speed the menu
offers the hidden Traitor one answer per eligible play. A reveal alone
never wakes the model. The same stops, plans and `until` apply to every
face-down seat. A planar roll, even one that costs mana, counts as a
play. When the model is asked, the reveal stays on its menu. The chosen
answer reveals the card and takes its action together. Neither the bridge nor
the engine shares reasoning at a Traitor table, even in a debug build.
A forced reveal is public. Its one action wakes the model even through
a plan or an `until`. The menu warns that passing priority forfeits it.

At an [Emperor](emperor.md) table the prompt names the emperor to protect
and the seats in range this turn. Deployment appears on the creature's
activation menu. The next question offers its legal teammates.

## Tables with modes

An API or MCP seat reads the same board. The narrator names the face-up
plane and its controller, gives its full text on first sight, and names
the die faces and the current price in the roll option. Each head pays
for its own rolls. When the mana is still in lands, one menu answer can
tap them and roll. The regular log tells the seat the result and any
change of plane. Five basic lands are visible before the mulligan.

## An agent over MCP

For casual games the desktop also has an in-process
[API chair](client-mcp.md#bring-your-own-api-key). Its explicit key, model
and endpoint selection are independent of bridge profiles and environment
variables. Both types of chair can be offered for host approval.

The bridge and the seats start no agent CLI (`claude`, `codex`, `agy`,
`opencode`, `junie`, an ACP tool) as the model any more (owner, 08.12.2026:
every agent now connects over MCP). The one exception is the operator's
trusted Ranked MCP controller `baylee-mcp-codex`, which starts the official
Codex client as an MCP client of one seat (owner, 10.12.2026), with no tool
but that seat's MCP server ([below](#ranked-mcp-controller)).
Until then a profile with `provider: cli` played through a CLI its owner had
signed in to a subscription. An agent now connects to Baylee itself, over MCP,
and plays the seat it is given; there is nothing for the seat bridge to launch,
sign in, lock down or book. Three ways replace it:

- **At a desktop table.** The chair's menu offers **Pair an MCP agent**, and
  the agent host runs `baylee-client --mcp-seat PAIRING_ID` over stdio
  ([the client's Game Seat MCP](client-mcp.md)).
- **At a hosted casual table.** A hosted MCP seat, an enrollment for exactly
  one game and seat (design: [hosted MCP](proposals/hosted-mcp.md)).
- **In ranked play.** The runner starts the trusted controller the operator
  names and gives it a loopback enrollment ([Ranked MCP
  controller](#ranked-mcp-controller)).

A settings file whose profile says `"provider": "cli"`, and a command line
with `--mind cli:…`, are refused with one sentence (`llmseat::CLI_REFUSED`):
"Agent CLIs are no longer started (since 08.12.2026). Pair the agent with this
seat over MCP instead: docs/client-mcp.md." The rest of the file is still read:
such a profile is dropped from it (and from every `fallback`), and it is
refused, naming it, where it is asked for: by `--profile`, or as the
`default` it was when nothing is named (the house does not take the agent's
seat unasked). The client's seat panel and chair sheet say which profiles
went, and the file loses them when it is saved. The providers that stay
are `anthropic` and `openai` (every OpenAI-compatible endpoint: DeepSeek,
Ollama, LM Studio, …). The seats of the AI runners on the laptop and the
gateway-hosted seats (`baylee-seathost`) play through these API profiles only,
and so does the training collector.

A record or replay that names an agent-CLI mind (`LlmCli`, `KIND_LLM_CLI`) is
still read and shown as it was; since issue #596 one seat declares it again,
the Ranked MCP seat whose operator names its agent CLI and model
([Ranked MCP controller](#ranked-mcp-controller), [protocol](protocol.md)). The sections of this page that once described the
CLI way (its dialects, its lockdown, its sign-in checks, its spend by tokens
and calls) are gone; git history has them.

## A language model at your table

What a model is offered for a card is every price its lands can pay, each with
its taps: buyback and multikicker among them (`docs/llm-protocol.md`, "Prices
above the printed one"). The narrator says what buyback does as it asks, and
where more than one effect wants a resolved spell, what each answer does.

A model orders its own triggers (CR 603.3b). In Two-Headed Giant the captain
orders the team's triggers and declares attackers and blockers for both
heads (CR 805). The narrator names both active players and tells the model
when the menu covers the whole team. Each row gives the trigger id (`#T3`),
the source name and its visible id (`Ajani's Pridemate #6`), the ability's
sentence, what it is about and whether a target or a mode follows. The answer
is one list in `piles` holding each `#T` id exactly once, even when two
triggers have the same effect. The first listed resolves first.
The question is asked at every table,
the collector's included (`docs/trained-ai.md` §"The order of triggers").

A host's desktop client can seat a language model in a chair of its own
gateway table, beside the house. The engine plays the house; a language
model is a seat bridge the client starts (`llmseat::seating`, decided and
tested in client-core; `crates/baylee-client/src/tableseats.rs` spawns and
holds the processes).

- **Where.** In the room, on every chair that is not taken, the host sees
  *→ language model* (a desktop at a gateway only: offline the house
  plays alone, and a browser or phone runs no bridge). Pressed, the
  chair's sheet opens (`lobby/room/chair.rs`), a form in the shape of the
  Create-table sheet (`lobby::form`), every choice one dropdown
  (`controls::select`, its rows a menu over the sheet; owner, 04.12.2026:
  a model list was two dozen chips):
  - **Adapter**: the settings file's profiles, each named with what it
    plays through (*Anthropic Messages*, *OpenAI-compatible*, …), and **Add**
    beside it. Add offers the ready-made adapters the file lacks
    (`llmseat::chair::addable`): each API adapter. The one chosen is
    written to the file as a profile of its own (`llmseat::chair::add`,
    through `store::save`) and played in the sheet at once; nobody is sent
    to Settings first.
  - **Access**: what the adapter needs to answer, two lines whatever it
    is. A server on this machine (LM Studio): whether it answers and
    how many models it lists. An API: the key box of its address, the
    same sealed box as the settings panel's ([above](#the-settings-panel):
    dots, no eye, *Keep* hands it to `baylee-seat key set` on stdin), or
    the line that its variable is set in the environment.
  - **Model** and **Effort**: the chosen adapter's models (labelled, [as
    above](#models-and-efforts); a local server's as it lists them itself) and the efforts that model takes, off with the reason
    where it takes none. *Keep as the profile's* writes the two into the
    profile; until then they are the chair's.
  - **Deck**: the chair's deck, or its set, where the room lets the host
    choose. It opens the room's deck picker, which every chair shares
    (`docs/client-lobby.md` §"Several decks for an AI"). A deck chosen there
    is the chair's at once and stays when the model sits down.

  The sheet works on a draft (`llmseat::chair::ChairDraft`,
  `TableSeats::open_draft`): opening it and choosing in it plans nothing
  and starts no bridge. *Seat* makes the draft the chair's plan (the house
  leaves the chair, the bridge starts as below); on a seated chair it is
  *Apply*, live only once something differs, and *Remove the model* is
  beside it. *Cancel*, the cross, the scrim and Esc forget the draft.
- **When.** Once the gateway lists the chair open, the client starts
  `baylee-seat join <room> --chair <n> --config <file> --profile <name>
  --acceptance <deck> --tethered` (with `--mind`, `--effort` or
  `--default-effort` where the chair differs from its profile). A locked
  room's password is handed over in its environment
  (`BAYLEE_ROOM_PASSWORD`), never on its command line, and its key it
  finds itself ([above](#where-a-key-is-kept)). A changed plan restarts
  the bridge while the room waits; nothing starts or stops once the game
  is on.
- **How it gets in: the host's chair ticket.** A host signed in to an
  account first asks its gateway for a chair ticket for that chair
  (`llmseat::door`; `docs/protocol.md` §"A host's chair for a seat
  bridge"), and starts the bridge with `--chair-ticket` and the ticket as
  the first line of its stdin: never an argument, never its environment,
  never a log. The bridge redeems it with its name (`LLM-…`) and its deck
  and sits in the chair as the host's delegate, with no account of its
  own, so it gets in where the gateway takes no guests
  (`BAYLEE_AUTH_MODE=central`, the default) or its guest cap is reached.
  The room lists the chair under the
  bridge's name with the host's handle (`delegated_by`), and the game's
  record names the host as the one who answers for it
  (`game_record_seat.delegated_by`), never as the one who played it. A
  host who is a guest is handed no ticket: its bridge signs in as a guest
  named for its mind (`GuestSignIn`), as before, where the gateway takes
  guests, and the chair's card says why not where it takes none. So does
  an older gateway that sells no tickets (`404`): the guest door, where
  there is one.
- **An already occupied account chair (local supervision).** A controller
  whose regular account already holds a chair of a waiting room (the
  host's chair 0 of the room it opened, or a chair it joined) may hand that
  same chair to `baylee-seat join <room> --chair <n> --tethered
  --host-chair`. Its first stdin line is JSON with `game_id`, `seat` (the
  `--chair`), `seat_token` and `session_token`; the remaining stdin still
  holds the tether. Never put that line in arguments, environment, logs or
  files. The bridge checks that the session owns that occupied human chair
  of that waiting room, then uses the same session and chair for ready,
  waiting and its socket. A chair ticket seats only a language model
  (`LLM-…`), so this is how the house (`--mind house`) takes a chair at a
  table it does not host: in an account named `HOUSE-…` (the LLM
  collector's `house:<level>` seats). It creates no guest, uploads no second deck and
  never starts the room; the controller does that once all chairs are
  ready. The account's displayed name and uploaded deck must already
  match the chosen mind's disclosed name and configured deck. This is the
  account's own chair, not a delegated chair ticket: the normal account
  identity remains in the gateway's record until its ordinary anonymized
  export. Only a trusted local supervisor should hand over this session,
  which retains the account's authority. `--chair-ticket` is incompatible.
- **Ready once the model answers.** Sitting is not ready. The bridge first
  asks its mind the cheapest question its provider takes (`Mind::check`:
  the model's entry for Anthropic, the model list for an OpenAI-compatible
  endpoint; never a game's call),
  and only then says the chair is ready (a delegate with `POST
  …/chair/ready` and its seat token, a guest with `POST …/ready`). A
  refused key, an unknown model or an endpoint that does not answer stops
  the bridge with that reason, which is the
  chair's card's last line, and the chair is given back. A guest bridge
  says ready again whenever the host's rearranging took its yes back; a
  delegate's yes is about its model and stays.
- **Held by the client.** `--tethered`: the bridge holds its stdin from
  the client, and when that closes (the plan removed, the client quit or
  crashed) it stops as for ctrl-c and, before the game, gives its chair
  back (`POST …/leave`, or `POST …/chair/leave` with its seat token on a
  ticket), so a room never keeps a chair for a bridge that is gone. A
  bridge that cannot start says why on the chair's card and is not retried
  until the plan changes. Its output can outlive the client reading it, so
  every line it writes goes through `client_core::say!`, which drops a
  line nobody reads rather than panicking ("failed printing to stderr:
  Broken pipe", beta.5).
- **Taken back.** The host empties the chair by arranging it (`POST
  …/seats/{seat}` with a `kind`), which ends its seat token; a host who
  leaves the room, hands it on or deletes its account takes its bridges'
  chairs and its unspent tickets with it.
- **Refused for a while.** The gateway answers `401` to a delegate's seat
  token when the chair was taken back, when the host's sign-in it was
  minted under ended (a Central session lives 30 minutes, never renewed:
  `docs/central-login.md`), and when it could not make the check at all (a
  failed Central check is a `401` too, every five seconds on every
  socket). A delegate counts its room closed to it only once the refusals
  of its chair (`GET …/chair`) have lasted `link::REFUSAL_PATIENCE` (45 s);
  until then a refused ticket is dialled again on the client's schedule
  and a refused chair read is asked again. A room that is gone (`404`)
  closes it at once. Until 22.10.2026 the first `401` ended the seat for
  good (owner: the local LLM agent "keeps losing its connection").
- **Limits.** A positive decision clock of 30 seconds or less is refused by
  the bridge, as from a terminal, unless `--allow-blitz` is explicit.
  `decide_secs: 0` and an absent decision clock mean untimed and need no
  override: guest rooms, delegated tickets, host handoffs and the socket
  seat all use this rule. The chair keeps the house level `steady`
  for its fallbacks (a plan's end, a cap reached).

## Changing a chair during the game

In a debug build only (`seating::LIVE_CHANGES`), a panel of the duel
lists the chairs this client's bridges play and offers, for
each, the house, every profile, the profile's models and their efforts.
A press writes one JSON line to that bridge's stdin (`seating::Order`:
`{"mind":"house","level":"steady"}` or
`{"mind":"model","profile":…,"model":…,"effort":…}`, at most 1 KiB, no
key-shaped value), and the bridge plays the new mind from its next
decision; a question already being thought about is answered by the mind
that was asked it. The order is chosen as at sit-down: the key or program
checked and the game reserved in the spend book first, and on any refusal
the old mind plays on, the bridge saying why. The new mind thinks for as
long as its profile says (`think_secs`, else the bridge's), from the
question it is first asked where that is shorter and from the next one
otherwise (`bridge::Swap::think`). The chair keeps the name it sat down
under, so a language-model chair takes a model or the house, never the
reverse; the panel then lights the house alone. The table's name is what
sat down, not what plays now (`SeatIdentity` says why a seat never renames
itself); a seat that renamed itself mid-game would need its own message
from the gateway to the engine. A release bridge reads no orders and a release client
draws no panel.

## A hosted seat

A model the *gateway's operator* runs for any registered player, on any
platform: the bridge runs beside a **seat agent** (`baylee-seathost`) on the
operator's machine instead of on the host's, and the host only picks it in
the room (`docs/protocol.md` §"Hosted language-model seats" has the routes
and frames). Everything below the choice is the bridge as this document
describes it.

- **The seat agent** dials the gateway's `/seathost/ws` with
  `BAYLEE_SEATHOST_TOKEN` (on its unix socket when on the same machine, the
  only way a key may be sent to it), under a stable name
  (`BAYLEE_SEATHOST_NAME`). Several may be connected, on several machines;
  a profile of the same id on several is one offer, and each order goes to
  the least busy one that has room.
- **Its profiles** are `hosted.json` in its state directory
  (`BAYLEE_SEATHOST_STATE`): per id a label, a vendor, `enabled`, and the
  settings file's own profile (`provider`, `model`, …: an API with a key
  in the seat agent's own key store only, never an agent CLI). Optional per
  profile, each off
  when absent: `max_games` (games at once), `caps` (the settings file's
  four caps, kept in the profile's **own** spend book,
  `spend/<id>.json`, so one profile's spend never stops another),
  `canary` (a paid check, below) and `fallback` (other API profiles of the
  same seat agent and vendor, one id or a list in the order they take
  over, [above](#a-fallback-profile) and below; they are named here, never in `profile`). Which
  profiles a seat agent runs is
  written through the admin console (`PUT /admin/llm/seathosts/{name}/
  profiles/{id}`), which the gateway passes to that seat agent and keeps
  nowhere; the file may also be edited by hand, read at start. Every
  refusal of the settings file holds: a key or key-shaped value in any
  field refuses the profile.
- **Keys** are in the seat agent's key store, `BAYLEE_KEY_STORE=file:<dir>`
  (`llmseat::keys::FileKeys`: one file per entry, named as the OS store's
  account, the directory `0700`, each file `0600`, written through a temp
  file, and a file another user may read or owns refused rather than
  read). The bridges it starts read the same store, as on a desktop. The
  console may set or forget a key, write-only: it goes over the unix socket
  into the store, and nothing ever answers it back (the listing says `kept`
  or `absent`). `baylee-seat key set --profile <id> --config <file>` as the
  seat agent's user does the same on the machine.
- **A chair.** For each order the seat agent writes a settings file that
  holds the profile alone (its caps as the file's) and starts
  `baylee-seat join <room> --chair <n> --chair-ticket --tethered
  --config … --profile <id> --ledger spend/<id>.json --name <label>` with
  the gateway's chair ticket as stdin's first line. A profile whose
  definition names fallbacks ([above](#a-fallback-profile)) gets a
  settings file for each that is usable (a profile of the seat agent,
  behind an API, of the same vendor, switched on), holding it alone with
  its own caps (`llm-seat-fallback-1.json`, `-2`, …, named by place, never
  by id), and for each, in order, `--fallback-profile <fallback>
  --fallback-config … --fallback-ledger spend/<fallback>.json`. No key
  travels with any: the bridge reads each from the seat agent's key store,
  each under its own profile's entry, and its environment is the seat
  agent's allowlist as before.
- **New games on a fallback.** While a profile is not available for any
  reason (at its `max_games`; limited, its book at a cap or the provider's
  limit, which the seat agent also hears from a bridge's `the primary is
  rate limited` line; failing its check; signed out; being checked;
  switched off) and one of its fallbacks is available, a new game starts
  outright on the first of the chain that is: that fallback's settings
  file and book, so the provider's cache is the same endpoint's from the
  first question, with the fallbacks after it in the chain standing by as
  they would behind the profile. A fallback a bridge heard limited in its
  turn (`the fallback <id> is rate limited`) is held back from new games
  in the same way. The chair keeps the ordered profile's name, the
  gateway's order and status are the ordered profile's, and the game
  counts in that fallback's games (its `max_games` holds it). The profile
  is reported `available`, with `diverts` naming that fallback, and the
  operator's log
  says which profile the game got and why (`primary at max_games 5/5`,
  `primary failing: …`,
  `primary limited for another 300 s`). Like every bridge it
  names no player to the model ([above](#the-language-model-seat-settings-and-spend)):
  the prompt's prefix says `P2 is an opponent.`, never a display name. (A
  `--hosted` switch did this for hosted seats alone until 13.10.2026; it is
  gone, because no bridge names anyone now.) A
  stop from the gateway closes the bridge's stdin, and a tethered bridge
  gives its chair back.
- **States** (reported whole on every change, never derived by the
  gateway): `available`; `busy` (at `max_games` or the seat agent at its
  capacity); `exhausted` until the next UTC day or month when the
  profile's book reached a cap, or until the provider's stated time, or a
  backoff of 5, 10, 20, 40, then 60 minutes when it named none (a good game
  starts it over); `probing`; `needs_login` (the check says signed out or the key
  refused; checked again hourly); `failing` (its check failed; checked
  again hourly, and at once after any change); `disabled`.
- **Checks.** `baylee-seat check --profile <id> --config <file>` runs the
  bridge's free check (`Mind::check`: the model's entry, the model list) and prints one JSON line, `{"ok":true}` or
  `{"ok":false,"cause":"signed_out|limited|failing","error":…}`. With
  `--canary` it also asks the model one real question (a colour of two on
  an empty board, `baylee_seat::canary`), which costs a call and is the
  only way to see a spent credit or a used-up subscription window; the
  seat agent asks it only when an admin presses *probe* on a profile with
  `canary: true`.
- **Debug bridges.** A debug `baylee-seat` shows the model's reasoning to
  the whole table (§"The AI log"); `baylee-seat --version` says `debug` or
  `release`, and a release seat agent refuses to start with a debug bridge.
- **Who may order one**: a host signed in to a registered account to which
  the profile is open; a guest is refused (`403`). Each profile id has a
  policy on the gateway, set in the admin console's Models page: every
  registered account, only the accounts on its list, or nobody
  (`docs/protocol.md` §"Who may seat which model"). A profile no admin has
  opened is open to nobody, except the one marked the default for
  registered players. A player is listed only the profiles open to them,
  and the room shows no hosted entry when there is none. The policy is the
  ordered profile's alone: its fallback is the operator's choice and plays
  for whoever may seat the profile, whatever the fallback's own policy
  (which applies to ordering the fallback itself). Which profiles a
  seat agent runs and who may seat them are set apart: a profile's id is
  only a label the operator chose, and nothing on the gateway names what
  stands behind it.

Running one (`scripts/server/baylee-seathost@.service`): its own OS user
per instance (`baylee-llm-<name>`) whose home holds the CLIs' sign-ins and
the key directory, `BAYLEE_GATEWAY=unix:/run/baylee/gateway.sock`,
`BAYLEE_SEATHOST_BRIDGE_GATEWAY=http://127.0.0.1:28766` (bridges speak
HTTP), `BAYLEE_SEAT_BIN` beside it by default. On `SIGTERM` it reports
every profile `disabled`, refuses new chairs, and exits when its bridges'
games are over.

## A dev table

`cargo run -p xtask -- dev-table --bridge profile:<name>` seats the bridge
with `--profile <name>` instead of `--mind`, from the same file and under
the same caps (`BAYLEE_SEAT_CONFIG` passes through).

## What the game's record says played

A game with a bridge at it is recorded like any other (`docs/protocol.md`
§"The game record (#315)"), and the bridge tells the table what answers
its seat, so the record says which model made which action
(`docs/protocol.md` §"Who answers a seat, as it says"). It is the mind as
chosen above, flags over profile over build (`baylee_seat::declare`):

- `--mind house` (or nothing named): `house` and its `--level`, a fair
  level or a frozen reference (`sharp-2026-11`); `seer` reads hidden cards,
  which a seat is never sent, and is refused in a sentence naming `expert`
  (`baylee_seat::house::level`, `docs/house-ai.md`);
  it answers as the table's own house chair does, from the view, the note
  beside the question and the deck it brought (`docs/house-ai.md`
  §"The seated house"), and so does every house fallback;
- `--mind scripted`: `scripted`;
- a model behind an API: `llm_api`, the provider (`anthropic`, `openai`),
  the exact model id and the effort, as sent to the provider;
- a model behind an agent CLI: `llm_cli` (`KIND_LLM_CLI`), kept for records
  and replays made before 08.12.2026; since issue #596 the Ranked MCP seat
  declares it when its runner is given `--mcp-declare-tool` and
  `--mcp-declare-model` ([Ranked MCP controller](#ranked-mcp-controller)),
  because an `mcp` mind carries no model; any other MCP seat still declares
  `mcp` ([An agent over MCP](#an-agent-over-mcp)).

Each fallback that takes over ([above](#a-fallback-profile)) declares its
own model before its first answer, so the record names it from there on,
and the next one's from where that one took over.
Never the profile's name, its `base_url`, its key variable, a key or any
prompt: the declaration has no field for them, and the engine refuses one
whose text is shaped like a key or an address. It is sent on every socket
before the seat says it is ready, so a bridge that comes back after its
mind was down declares again; a mid-game swap is `SeatCore::declare`,
which nothing in the bridge calls yet (a debug swap would). It is
self-declared: the record labels it `declared_mind`, and nobody at the
table is shown it.

What the record does not split: within one declaration the bridge's own
standing answers (a pass with nothing to do), its house fallback (a model
too slow, refused or out of budget) and its least answer go to the table
as the seat's answers, like the model's. Which of them made each answer is
in the bridge's transcript (`--transcripts`: an `answered` event's `by`), and the
counts in its closing line. A decision the seat makes for another player
whose turn it controls (Mindslaver, CR 724.5) is the seat's answer in the
record too, made the same way: the standing orders (read from that
player's chair), the model, the house, the least answer. The model plays
that player's turn with that player's cards and mana, against that
player's interest where it likes, and never concedes for that player
(CR 724.6): a concession there is refused and asked again, and the house
answers after the retries. `controlled` in the closing counts says how
many such decisions there were, the transcript's `asked` line names the
player (`controlled`), and how the model is told one is
`docs/llm-protocol.md` §"A decision for a controlled player". Until
4 Nov 2026 the least answer made every one of them: the controlled
player passed, attacked with nothing and made the first choice it had
to. A mind taken off the table (`down_after`
failures) leaves the socket, and the table's own stand-in, recorded as a
`chair` line, plays until it is back. A limited mind is never taken off
the table: the bridge declares the house (`kind: house` and its level) and
its house plays the rest of the game on the same socket, so the record
names the house from that answer on.

## The AI log (debug builds only)

Beside each answer its model made (not a standing answer, a plan's tap or
the house's), a debug bridge sends the table what the mind said: its note
(the answer chosen, its `say`, tokens and time) and the model's reasoning,
each cut at a character boundary to 16 KiB. A debug engine forwards it to
every other seat at the table, the other side included, and a debug
client shows it in its AI log panel: a tool for watching a model play and
for sparring against one. The reasoning reads the model's hand out loud,
so this is hidden information shown on purpose. A release build has none
of it: the bridge sends nothing, the engine drops what a debug bridge
sends, and the client stands no panel (`docs/protocol.md` §"An AI seat's
reasoning"). The full transcript stays with the bridge either way
(`--transcripts`).
