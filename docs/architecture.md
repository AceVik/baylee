# Architecture

[Documentation](README.md) › For developers. New here? [The whole system](overview/system.md)
says the same in one picture.

Baylee is a Cargo workspace: a deterministic rules engine, the servers that
host it (gateway, agent, one engine process per game, the feedback service),
and the Bevy client for desktop, mobile and the browser. Accounts live in
Baylee Central, a separate repository (`docs/central-login.md`). The
normative detail of each part is in the document named beside it; this page
is the frame they hang in.

The opt-in desktop [Adventure mode](adventure.md) adds a single writer
for characters and parties, a separate PostgreSQL database and workers
serving entire zones. The coordinator and workers dial out to the gateway.
Adventure encounters run in the existing game host and use the same seat
and view boundaries as a regular table.

Invariants that hold everywhere: determinism (seeded RNG, ordered
structures, a journal), the engine never interprets a `PrintRef`, hidden
information is unrepresentable in a view, and the gateway runs no rules.

## Crates

- Graph: core → engine → gamehost → engine-server; gamehost builds view and links `baylee-ai`; engine's choice taxonomy feeds client-core and `baylee-ai` (plays from the view; uses client-core's payment matching); core, view, protocol → client-core → client (Bevy); client-core links protocol only for shared rules such as `names::username`, and `baylee-cards` for the one deck check (`formats::validate`) and a card's name in a refusal. protocol → gateway (axum), agent (`tokio::process`, no rules). Each arrow drops a capability; test at the lowest layer possible.
- `baylee-view` depends only on `baylee-core` ids, serde.
- `baylee-cards-dsl-derive` is the derive of `baylee_cards_dsl::parts`: what a card definition is made of, field by field, for a question about the whole of it.
- `baylee-advent` (core, cards → gamehost, client): the 24 Advent puzzle doors as data, their catalogue and deterministic presets; no rules. The desktop renderer links it to start a door on its sibling engine and does not link `baylee-gamehost`, which launches and verifies a door on a real `Session` (`advent_puzzles`) and re-exports the catalogue for the gateway.
- `baylee-banlists` (cards → gateway; without its `compiled` feature, tools): reads the pages the ban lists are kept on, as untrusted input: one request to one host, the page's lines, its names against the registry, and the guards a changed list passes before it is believed, whoever read it. It stores nothing (`docs/banlists-and-formats.md` §"The council's list updates itself").
- `baylee-client-core` is the client brain, knows no renderer, holds most client tests. Only `baylee-client` needs a GPU.
- `baylee-dice` (nothing of ours → table half of the client, shader lab): dice and a coin of any shape and material, thrown so that they end on a given result. Shapes, figures and throw need no engine; `render`, behind the feature `bevy`, is the material (`crates/baylee-dice/README.md`). It knows no rules and draws no random number.
- `baylee-shader-lab` measures the client's shaders one at a time and holds each to a budget of counted work (`docs/perf-client.md` §"One shader at a time"). It reads their sources and links none of the client; nothing links it.
- `baylee-client-kit` (client-core → kit → client): the bottom of the renderer's interface that both the table HUD and the lobby shell draw with (palette, glyphs, mana symbols, fonts, shell tokens, size class and text step, lengths, retained subtrees, QR, the pointer feel, the wheel and scrollbars, and the shell's controls, surfaces, glass, sheen, states and tooltips). It is its own crate so its code generates beside the renderer's instead of inside it: each crate keeps one codegen unit, which the client profile needs (`docs/perf-client.md` §"The client crate's codegen units"), and it has no `dev-control` feature, so the harness build and the shipped one give its functions the same names. `baylee-client` re-exports every module at its old path; no engine links it, and its sources stay out of the engine's reuse key (`RENDERER_CRATES`).
- `baylee-client-table` (client-core, kit → table → client): the table half of the client, the duel table, HUD, input, host, shell kit, materials and most shaders, which the lobby and the other screens around it draw on. `baylee-client` keeps `main.rs` (the `baylee-client` binary) and those screens, depends on this crate and re-exports it (`pub use baylee_client_table::*`), so a module keeps its path. The split is for build time: the two crates' code generation runs in parallel, each at one codegen unit (`docs/perf-client.md` §"The client crate's codegen units"). Both have a `dev-control` feature, which the shell forwards to the table, and the client's profile pins both crates' hashes, so the harness build and the shipped one give their functions the same names. The table also has `embedded-host` and `test-support`, test hooks that never reach a shipped build (`cargo dev gate shipped-features` checks it). The table never names a module of `baylee-client`: what it needs of the screens around it they tell it (`crates/baylee-client/CLAUDE.md`). Like the kit, it stays out of the engine's reuse key.
- `baylee-tower-relics` holds the closed runic event/reward identities and tier
  tuning shared by authority, native content generation and presentation. It has
  no engine, transport or executable callbacks. Codegen emits ordinary static DSL
  definitions; the engine never interprets arbitrary item scripts.
- `baylee-tower` holds versioned pure Echoes progression, packages and native setup;
  `baylee-tower-store` is its separate PostgreSQL authority adapter. Neither runs
  duel rules. The new global service/execution boundary is under implementation;
  current store milestones are documented in `docs/dev/database.md`. Central
  remains identity/permanent accomplishments, and gateways host the actual duels.
- `baylee-tower-service` supervises exact local Tower verifier artifacts and streams
  retained evidence from the authority store. It links no engine/card rules. Its
  child receives no inherited environment or credentials; bounded private pipes,
  work deadlines, RSS sampling and owned-child reaping enclose native replay.
  Successful replay alone is not a reward: the store must commit it under the live
  independent verifier lease. Failed/cancelled work supplies no rules outcome.
- `baylee-tower-api` carries bounded owner choices and explicit public projections.
  Its player route lives in `baylee-tower-service`, separately from all host and
  verifier capabilities. Each account operation introspects a short-lived scoped
  Central credential; no cache authorizes a logged-out account. This is shop/run
  traffic, never per-frame game traffic. `baylee-account::Account::tower` obtains
  the destination directly from Central and opens the strict native transport.
  The standalone launcher reads bounded private-pipe configuration, checks exact
  cohort workers, serves both APIs and owns graceful worker shutdown. The gateway
  execution link now selects exact agent capabilities, claims only for verified
  Central owners and renews live leases. Owner-only location reads return the
  fresh execution at an explicitly approved gateway, independent of retry
  receipts. The global approved-host directory indexes fresh availability by the
  owner's exact cohort engine; periodic gateway advertisements distinguish busy
  installations from free capacity. Native client acceptance remains a separate
  milestone (`docs/dev/environment.md`).
- The shared table driver selects its record transport statically. Ordinary
  hosting keeps the existing gzip stream; the native Tower adapter captures raw
  pieces and withholds associated views/endings behind exact ordered ACKs. Its
  private driver cannot be advanced while storage is pending. The kernel itself
  performs no persistence, networking or administrative callbacks.
  Recovery consumes the exact committed chunk stream under a fresh assignment,
  recomputes the frozen Expert's history and resumes the existing record sequence.
  The compiled Tower websocket attachment now exercises this path with bounded
  pull-based recovery and waits for a committed terminal seal before publishing
  final frames. The gateway owns authenticated launch/lease management and the
  bounded whole-batch assembler; only independent replay can settle an outcome.
  It preserves settings/declaration allowances and potion charges, does not reseed
  the opponent when restoring display names, and requires renewed client readiness.
  A terminal committed prefix can proceed straight to sealing and verification.
- `baylee-protocol`: protobuf `Envelope`; `Pending`/`PlayerAction` ride as `serde_json`; shared by `LocalHost` and both servers.
- `baylee-engine-runner` (gamehost → engine-server, engine-table): the hosted game as frames in and frames out, `EngineRunner`; no socket, no clock and no process of its own.
- `baylee-engine-table` (engine-runner, client-core → engine-local): one table of a LAN party over a private pipe: reads decks, deals, plays, and keeps the clocks. Desktop only; the page and the phone do not link it.
- `baylee-party` (party-trust, party-wire → the host's client starts it): the LAN party's program, the only part of one that listens: who is in, who sits where, and one engine process a table ([lan-party.md](lan-party.md)).
- `baylee-party-firewall` (→ client): asks Windows once to let guests through to a LAN party, and takes that back; elsewhere there is nothing to ask. Its `unsafe` is the call that shows Windows' own question; every word it hands over is fixed here.
- `baylee-party-client` (party-wire → client-table, client): a LAN party as the client has it: one page to draw, one call for every button, no words and no waiting. What a phone and a page in a browser cannot do it says at run time (`Lan::hosting`, `Lan::joining`).
- `baylee-party-guest` (party-trust, party-wire → party-client): a guest's connections to a LAN party: look, prove the code, come in.
- `baylee-party-wire` (core, protocol → client, party program, engine-table): every message of a LAN party with its limits, and its hostile-input tests; no I/O (`docs/lan-party.md`).
- `baylee-party-trust` (central-crypto, rustls → client, party program): how a LAN party's guest and host come to trust each other without an account. A fresh Ed25519 host key as a bare public key under TLS 1.3, and OPAQUE over the six digits on the host's screen with that key's digest as the server's identity, so a machine in the middle fails even when the guest types the right code. No I/O; the host's half is the feature `host`.
- `baylee-avif` (→ client): reads AVIF pictures and image sequences. The container reader is safe Rust with strict bounds (`Bounds`: bytes, dimensions, frames, duration) and is fuzzed; the AV1 frames are decoded by `rav1d` 1.1.0 behind one small `unsafe` wrapper (`dav1d.rs`). `Player` is opened only on files the client ships: rav1d aborts the process on some damaged streams, so no file from outside reaches it until that is decided (`docs/legal.md` §"The vista loops as AVIF, and their decoder").
- `baylee-dice` (→ client-table, shader lab): dice and coins, any shape in any material with any marks, and one throw that ends on a given result; decides nothing and has no clock. Plain numbers; the mesh, the material and `dice.wesl` are its feature `bevy` ([README](../crates/baylee-dice/README.md)).
- `baylee-draft` (cards, cards-index → gateway): deals a booster draft from the print sheets of every set, runs the pod and picks for the house. Its catalogue belongs to whoever hosts a draft: a client links only the records in `baylee_cards::draft` and asks the gateway for the list of sets, so no client build carries it.
- `baylee-metered` (tokio, and axum with its feature → gateway, party program, Tower service): a connection read at a set pace in bytes, from the start or while its switch is on.
- `baylee-deckio` (core → deckio → client-core): deck documents in four formats (Baylee text, JSON, YAML, Moxfield text), auto-detect, and a registry of deck-link sources that answer an instruction or a fetch plan; pure, never fetches (Moxfield is its text export only). `docs/deck-format.md`.
- `baylee-cardtext` sits under core, links only serde: `/catalog/text` wire shape and sentence pairing (`pick`, `align`, `verify`, `split_cost`) for catalog and client.
- Must build for `wasm32-unknown-unknown`: `baylee-cardtext`, `-core`, `-deckio`, `-dice`, `-party-client`, `-party-wire`, `-protocol`, `-seal`, `-view`, `-client-core`, `-client-kit`, `-client-table`, `-client`.

## Engine

`docs/engine-internals.md` is normative.

- Exposes essentially `pending()`, `apply(player, action)`, `state()`, `journal()`, `snapshot_hash()`; during the opening-hand window every seat decides at once: `pending()` shows the lowest open seat, `pending_for(seat)`/`awaited()` are queries (`engine/mulligan.rs`). Advances only via `apply`, which validates against what `Pending` enumerated. Never add action methods. Combat options come from `Pending::ChooseAttackers`/`ChooseBlockers`, not the client.
- For lookahead by whoever owns the engine (the host's house search, training and evaluation), `fork_for(seat, decks, policy_seed)` returns a disposable copy of the whole engine with every card `seat` cannot see dealt again from the policy seed, new ids for them, an independent random stream and a journal that withholds what `seat` was not shown; anything it cannot fork faithfully is a `ForkRefusal`. `Engine` itself is not `Clone`. Invariant: for fixed seat-visible facts and policy seed the fork's hidden zones and future randomness are the same whatever the real hidden cards and RNG, and forking or advancing a fork leaves the real engine's state, hash and RNG unchanged. It covers the hidden arrangement, not history: a public card's `version` still counts its hidden moves (London mulligan, Brainstorm). gamehost wraps it in a `SimulationSession`: the same chairs, the table's own agent views and house (`session/table.rs`), house agents reseeded from the policy seed, and no record, log or envelopes. It exists only under the engine's `fork` feature. gamehost's `foresight` (on in the engine server and the client) has a house chair search in such copies within its level's bound and the host's (`docs/house-ai.md` §"Foresight at a host"); a fair level's fork deals the hidden cards from a prior built from its own view (`DeckKnowledge::Prior`). The harness that drives a copy by hand (`Session::fork_for`) and measures searches is gamehost's `simulation`, which `cargo dev gate shipped-features` keeps out of every hosting build. Not a seat's path over the gateway, which has no engine to fork. `docs/engine-internals.md` §"Forking a simulation".
- Layers: cached projection, one `u64` generation compare. Events: propose → replacement → apply → journal → triggers. SBAs: fixpoint before each priority grant. Loops: Brent over `loop_signature`, never `snapshot_hash`. `docs/engine-internals.md` is normative.
- The cleanup step discards first (CR 514.1, "until end of turn" effects still apply), then ends the turn's effects (514.2), then checks once (514.3a). `Engine::cleanup` (`Due`/`Checking`/`Open`) remembers which, because the check and a window look alike. A state-based action or trigger there gives the active player priority, and a round of passes on an empty stack begins another cleanup step. What the check performed is noted where it happens (`cleanup_check_acted`), never read off the journal (704.5n and 704.5q journal nothing). No standing order in client-core passes a cleanup window. `docs/engine-internals.md` §"The cleanup step checks once".
- Every change of control is a layer-2 `GainControl` effect (`resolve::gain_control`, CR 613.1b), even one that lasts the game; `base_controller` is only the default controller, written where an object arrives. Never write a controller by hand. Every `ContinuousEffect` names its `origin` (`Static`, CR 611.3, or `Resolution`, 611.2); a static's controller, like every `ReplacementEntry`'s, is projection output restamped to its source's current controller each refresh (last known once the source has left), so "you" follows a stolen source (CR 109.5). A player leaving follows CR 800.4a–c (`sba::eliminate_player`, `docs/engine-internals.md` §"A player leaving the game").
- Deterministic: seeded ChaCha8, no `HashMap` iteration in hot paths; `std::time`, `std::random`, `algebraic_*` floats banned in engine and core. Synchronous; async only as transport (engine-server, gateway, agent).
- No card text in the engine: abilities are `AbilityRef { card, index }`, reserved indices (`SPELL`, `ENTERS`, …) down from `u32::MAX`; it also keys a seat's standing answers, which the client keeps in its preferences (`ability_orders`).
- An `AbilityList` carries its `PrintedFace`, as do the view's `rules` fields: a copy shows the copied card's text. Never recover a face from a list's address; identical lists are merged constants.

## Hidden information and seats

- New offline neural consumers can opt into `Session::view_for_with_context`
  and `observe_view_with_context`: the ordinary authorized agent view plus
  the same owner-only casting/target context that sockets receive. These add
  no clock, teammate sharing or hidden-state access. Existing view methods
  remain unchanged for archived model/data contracts.
- Payment-context consumers separately opt into
  `Session::view_for_with_payment_context` and
  `observe_view_with_payment_context`. Their optional owner-only
  `PlayerView.announced_cast` names the in-progress spell through X/payment
  and nested mana-color choices, including suspended miracle payment. It is
  observation, not cancellation permission: `casting` retains its existing
  meaning and `CancelCast` can remain illegal during a nested question.
  Default, socket and existing `with_context` projections leave the new field
  absent (`None`, omitted from serialization), preserving archived Encoder-7
  bytes. Encoder 8 consumes this opt-in context offline; live seats must wait
  for an explicit wire capability rather than infer it from `casting`.
- The view carries projected characteristics; clients never run layers.
- Experimental native announcement consumers separately opt into
  `Session::view_for_with_announcement_context` and
  `observe_view_with_announcement_context`. These extend payment context with
  `announced_x`: absent before the X choice, `Some(0)` for settled zero. The
  resource owner and its authorized CR 724 controller may observe it; unrelated
  seats may not. The read-only projection follows active and suspended casts,
  including miracle and nested mana choices, without granting cancellation.
  Default, socket, Encoder-7 and Encoder-8 projections remain unchanged. No
  encoder or model consumes this experimental field yet.
- Hidden information is unrepresentable: libraries and other hands are counts; a face-down `card` is `None` unless entitled. `crates/baylee-gamehost/src/view/tests/hidden.rs` (and its siblings) tests each guarantee; add one per new one. One deliberate exception: in debug builds only (`cfg(debug_assertions)`), an LLM seat's reasoning (`AiLog`) is forwarded to every seat at the table as a sparring tool (owner, 06.10.2026; `docs/protocol.md` §"An AI seat's reasoning"); release builds drop it. The other exception is no view at all: §"The one exception".
- A seat's view goes out through a `ViewSender` (`crates/baylee-view/src/patch/`): the view whole once and then a patch on the last one (`docs/protocol.md` §"Views as patches"). One sender per seat, never shared, because what a view shows depends on who looks, and a patch is computed only from that seat's finished views, never from game state. Nothing that crosses seats may hold a sender. The spectators share one, for a view that holds nothing private.
- Bump `VIEW_VERSION` (`crates/baylee-view/src/lib.rs`) on any breaking view change; never restate its value.
- The game log (`crates/baylee-gamehost/src/log.rs`) tells each seat its own lines, naming an object only as that seat's view would; an object the log never saw is `Hidden` to all. A `StateDelta` carries a view frame and a `LogTail { from, entries }` in `log`; several frames may share a `seq`, the later ones with no view, so clients read the log from every frame and append by `from`. Each entry carries the host's time, which the caller sets (`Session::tell_time`, `EngineRunner::tell_time`). The Session reads no clock, because gamehost also runs in the client's `LocalHost`, on wasm too. AI agents are never handed it. `docs/protocol.md` §"The game log".
- A teammate's hand is in a seat's view only while its owner shares it with that seat, both are on one team and both are still in a game that is going. Sharing is a seat setting (`SeatSettingMsg` → `Session::seat_setting`), not a `PlayerAction`: no journal, hash or clock. An AI chair accepts a teammate's request at once and is shown nothing; `Session::agent_view` is the one view an agent answers from. `docs/protocol.md` §"A teammate's hand".
- A per-ability policy never acts silently: where it made the difference the engine journals `GameEvent::AutoAnswered`, and `Session` keeps each seat's latest 16 as `PlayerView::policy_acts`, numbered over the game, cleared by the seat's own answer (not by a clock), and sent to that seat alone. The log writes no line for it. `docs/protocol.md` §"What a policy answered".
- Granted abilities are offered under `choice::granted_ability(n)` (`GRANTED_ABILITY` is slot 0, up to `GRANTED_SLOTS` = 8); `PublicObject::granted_mana` names the output. Offer and projection share `effects::granted_activated` and `baylee_cards_dsl::simple_mana`; no second path. `docs/protocol.md` §"Granted mana".
- `GameStatic.prints` is `Option<PrintEntry>` per index; the index is the `PrintRef` objects point at, so hide with `None`, never shorten the list. A seat gets its deck's printings plus cards seen; `Session` re-sends before the view needing it.
- AI plays only through `HeuristicAgent::act(&PlayerView, &Pending)`, never an `Engine`/`GameState`. (The host's own house search and an in-process training or evaluation harness search on `Engine::fork_for` copies, in which every chair, the searching one too, answers through that same call from its view of the copy, and a fair level's copy holds none of the real hidden cards; that is not a seat's path over the gateway.) Scouting only for a current `SeatKind::Ai` (`scouting::request`); reports are never serialized, sent over the protocol, merged into views or prints, or retained. The harness uses the same guarded adapter as a hosted AI. `docs/house-ai.md`.
- `SeatKind::Driven`: AI seat taken by a socket (`Session::take_over`; `release` returns it to the retained agent). View senders ask `answers_over_socket()`, never "is human".
- `SeatKind::StandIn`: house answers for an absent player (`Session::stand_in`; `SeatAttached` → `hand_back`). Each awaited seat has one clock (in the mulligan window every deciding seat is awaited): `Deadline::Decide` (answers once) or, socketless, `Deadline::StandIn` (`reconnect_window_secs`, hands the chair over) only while another player's socket is at the table; with nobody else there the game pauses (no clock, no house move) under the table's `Deadline::Hold` (24 h, then the house concedes). `SeatDetached.left` (`POST /lobby/depart`, a client quitting on purpose) stands in at once, or ends the game with no player left. A waiting room keeps a gone player's chair `BAYLEE_ROOM_GRACE_SECS` (60) after their last socket closed (`gateway/src/departure.rs`). `docs/protocol.md` §"Leaving, and losing the connection".
- An away chair keeps `is_ai` false (`SeatIdentity.away`). The roster rides in `GameStatic`; any chair change marks every seat's roster stale.
- Engine-server harness: `JoinGame.seat_token` is a seat number; joining an AI chair takes it over, disconnecting returns it. Each socket sends only its own seat's envelopes.

### The one exception

The [Hidden Teams deal](engine-internals.md#hidden-teams) stays inside
the engine. Even an administrator sees only the public teams. A binding,
the number of remaining places and a change of binding have no fields
on any card or in any frame. The final public frame names all teams.

An administrator of a gateway who follows a running game there sees every
hand, every library in its order, the sideboards and what lies face down
(owner, 25.12.2026; `docs/protocol.md` §"What the administrator sees"), once
the gateway's operator has switched it on. Nobody else ever does. What keeps it
to them is the shape of the code, not care:

- **A type of its own.** `AdministratorView` (`crates/baylee-view/src/administrator.rs`)
  is built by `gamehost`'s `view/administrator.rs` and nowhere else.
  `PlayerView` and `SpectatorView` have no field for any of it, so nothing that
  sends, stores or hashes a view can carry it.
- **Read, never written.** It is built from `&Session`: no cursor, no log line,
  no printing earned, and only while somebody asks for it.
- **A way out of its own.** `EngineRunner::administrators_frames` returns it;
  `handle`, `pump_slice` and `timeout`, whose frames go to seats, spectators and
  the record, never do. An engine's loop sends both through `deliver`, one batch
  behind the other. A host that does not (a table on the local network, a Tower,
  a match of two hosts) sends none.
- **A channel of its own.** The gateway holds each frame in a `Hidden`
  (`routes/watch/hidden.rs`), which only the socket of somebody who follows
  unseen can turn into a message. That socket is opened by Central's word on an
  administrator for this one act and this one game, and before every frame the
  gateway asks again whether the right stands and the administrator has no chair
  there and none in the draft it belongs to. Whoever was shown a hidden card
  takes no chair at that table or its rematch afterwards
  (`LobbyGame::refuse_who_saw`).
- **Apart in the client too.** `Duel::administrator` is beside `Duel::view` and
  is never merged into it. Every other table's reader drops the message.

The tests that hold it are named in `docs/protocol.md`. A new way for a frame to
leave a game (a tape, an export, a second kind of watcher) is added to
`a_hidden_card_is_named_to_the_administrator_and_to_no_other_socket`.

## Cross-gateway ranked duels

The home gateway keeps the player's lobby connection throughout a ranked
duel. Central owns the queue, the season, the account's encrypted deck
library and the public standings. A host advertises capacity under an
administrator's ranked verification. Central reserves two players and selects
one such host. Each client opens a separate, match-scoped connection to that
host, even when its home gateway also hosts the duel.

The selected host checks the two frozen deck commitments and assigns one
engine session. The engine sends the terminal outcome to the seated clients
through the host. The host also queues the outcome for delivery to Central,
which applies the two player and two deck ratings in one transaction. Leaving
the table returns each player to the existing lobby session. The client
shows the confirmed rating changes when Central's receipt becomes available.

See [the host protocol](protocol.md#gateway-hosted-ranked-duels) and
[ranked play in the desktop client](client-lobby.md#ranked-play).

## The gateway runs no rules

`docs/protocol.md` is normative.

- An agent spawns one `baylee-engine-server` per game, which dials the gateway. gateway→agent `StartEngine`; engine→gateway `EngineHello`/`SeatFrame`/`GameEnded`/`GameRecordChunk`/`RecordFlushed`; gateway→engine `GameSetup`/`SeatAttached`/`SeatFrame`/`FlushRecord`; seat sockets forwarded byte for byte.
- An engine must attach within 30 seconds. Failed setup, pre-hello exit and lost agent ownership close the exact assignment. An agent control connection has a 90-second silence deadline; on disconnect or SIGTERM/Ctrl-C the agent stops and reaps its own engines before redialling/exiting. Player socket disconnects retain their separate reconnect/hold semantics.
- No game runs in the gateway, and it decodes no seat's frames. It links `baylee-engine` and `baylee-gamehost` for two things: to check a finished solution of an Advent puzzle (`routes/advent.rs`, `verify_solution`), and for the types of a record's lines. Its e2e tests also pull `baylee-engine-server`, `baylee-client-core` (to build a report as the client does), `baylee-view` and `baylee-feedback` as dev-dependencies only. No agent → `POST /lobby/games` is 503.
- `SeatFrame { seat, envelope }` nests an encoded player `Envelope` the gateway never decodes; keep that shape.
- A replay is an engine job, not a game (`replays.rs`, `docs/protocol.md` §"Replays"): `StartEngine` with a `replay-…` id, then `ProjectRecord` (the stored record, which goes only to that engine) and `TapeChunk`s back. `records::for_projection` has one caller (`replays.rs`), `for_seated` one (`report.rs`); the seat comes from `game_record_seat`, never the request.
- Secrets: `BAYLEE_AGENT_TOKEN` on `/agent/ws`, per-game token on `/engine/ws`, seat token on `/games/{id}/ws`; not interchangeable. A secret never rides in a socket's address (#294): the session or seat token buys a single-use ticket over `POST /ws-ticket` (`Authorization`), and `/lobby/ws` and `/games/{id}/ws` open with `?ticket=` (`wsticket::Tickets`, memory only, never logged). After its secret each peer states `PROTOCOL_VERSION` (a hello field for agent and engine; `?protocol=` on the seat socket, built only by `baylee_protocol::seat_socket_path`, which takes the ticket), and the gateway refuses a mismatch in one sentence (`version_refusal`), so gateway, agent, engine and clients ship as one build. A seat socket is bounded in size (`MAX_SEAT_FRAME`) and rate (`seatrate::Allowance`, GCRA, measured against a real client in #284); a flood is closed with 1008, never dropped frame by frame. `docs/protocol.md` §"Which side checks the protocol".
- What one caller can hold is bounded, because the gateway is one process for everybody: a body arrives whole within 120 seconds before any route or the Central barrier sees it (`whole_body`), an address has 16 large bodies on their way and 16 sockets before their hello (`address_place`), each read slowly until then (`connection::Stranger`), and 256 of players' (`connection::players`), an account or seat token 32 open sockets (`presence::socket_place`), an account 8 waiting rooms, 120 new rooms an hour and 1000 decks of at most 128 KiB of lines, 4 KiB a line, a deck 50 past states and an account 600 new ones an hour. `GET /decks` parses a shelf off the runtime, two at a time per account and four on the gateway. A catalog search is at most 150 characters, 240 a minute per account, three at once on the gateway, so it cannot take the database pool. A seat changes at most 512 settings and four more for each event of the game, 5,000 in all, since each is a line in a record that is kept. An address makes 30 guests a day, which at 30 days a guest cannot reach the guest cap alone. A guest's `lang` is a tag of at most 16 bytes or nothing. A report carries a record of at most 8 MiB, and only so many reports are in memory at once. The lobby's chat takes 20 messages a second from everybody together, a client has 10 seconds to read a social frame, and a request says presence at most five times a second. Limits count an IPv6 address by its /64 and need `BAYLEE_TRUSTED_PROXIES` behind a proxy: without it every client counts as this machine, which the per-address bounds leave out.
- The decision clocks run in the engine (`EngineRunner::clocks`, `crates/baylee-engine-runner/src/lib.rs`), at most one per awaited seat, each anchored to `Session::asked_at(seat)`, a `decision_seq` (questions, not frames), never for a socketless seat, whose frames the engine (not the gateway) drops. Losing the engine link ends the game.
- Nothing runs before the curtain: the table opens (`Curtain`, sent last in its batch) when every human seat has sent `SeatReady` or `CURTAIN_SECS` after `GameSetup`; until then attaches get `GameStatic` and their view, no question, no clock, no AI move, and early actions are dropped. Every clock is anchored at curtain-up. Deploy the engine-server before clients. `docs/protocol.md` §"The curtain".
- One process per game is the panic boundary; the hosting path wraps no rules call in `catch_unwind`.
- `baylee-worker` defines private process progress and resource budgets, with no
  rules or card dependency. The agent retains an empty stdin ownership pipe and
  reads Busy/Idle bytes from engine stdout; logs go to stderr. Attached engines
  have an independent owner-liveness thread, so owner death can stop a rules call
  that never returns. The supervisor samples only its owned PID's resident
  memory and kills through the owned child handle, retaining capacity until wait
  confirms exit. A technical interruption never supplies a game result. The
  deterministic kernel has no wall clock, resource meter or progress I/O.
- Desktop local games use the same budget outside the bundled `baylee-engine-local`
  process. One executable hosts both loop policies. Its private command reader also watches owner
  liveness, independent of the synchronous rules thread. Bounded private IPC
  preserves the `DuelHost` seam, records, restart hashes and static loop policy;
  a technical closure cannot enter deck or recent-game statistics.
  Local replay jobs share the same owner and stream bounded tape frames;
  cancellation reaps their worker before returning. See `docs/client.md`
  §"Hosts" for these boundaries and experimental mobile limitations.
- Gateway e2e tests spawn real gateways (own schema each, pool of two; CI has `postgres:18-alpine`) with the engine in-process (`EngineRunner`); `e2e_processes` is `#[ignore]`d and run by `cargo dev gate processes`, before every release.
