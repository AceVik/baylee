# Earlier notes on crate boundaries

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
- `baylee-party` (party-trust, party-wire → the host's client starts it): the LAN party's program, the only part of one that listens: who is in, who sits where, and one engine process a table ([lan-party.md](../lan-party.md)).
- `baylee-party-firewall` (→ client): asks Windows once to let guests through to a LAN party, and takes that back; elsewhere there is nothing to ask. Its `unsafe` is the call that shows Windows' own question; every word it hands over is fixed here.
- `baylee-party-client` (party-wire → client-table, client): a LAN party as the client has it: one page to draw, one call for every button, no words and no waiting. What a phone and a page in a browser cannot do it says at run time (`Lan::hosting`, `Lan::joining`).
- `baylee-party-guest` (party-trust, party-wire → party-client): a guest's connections to a LAN party: look, prove the code, come in.
- `baylee-party-wire` (core, protocol → client, party program, engine-table): every message of a LAN party with its limits, and its hostile-input tests; no I/O (`docs/lan-party.md`).
- `baylee-party-trust` (central-crypto, rustls → client, party program): how a LAN party's guest and host come to trust each other without an account. A fresh Ed25519 host key as a bare public key under TLS 1.3, and OPAQUE over the six digits on the host's screen with that key's digest as the server's identity, so a machine in the middle fails even when the guest types the right code. No I/O; the host's half is the feature `host`.
- `baylee-avif` (→ client): reads AVIF pictures and image sequences. The container reader is safe Rust with strict bounds (`Bounds`: bytes, dimensions, frames, duration) and is fuzzed; the AV1 frames are decoded by `rav1d` 1.1.0 behind one small `unsafe` wrapper (`dav1d.rs`). `Player` is opened only on files the client ships: rav1d aborts the process on some damaged streams, so no file from outside reaches it until that is decided (`docs/legal.md` §"The vista loops as AVIF, and their decoder").
- `baylee-dice` (→ client-table, shader lab): dice and coins, any shape in any material with any marks, and one throw that ends on a given result; decides nothing and has no clock. Plain numbers; the mesh, the material and `dice.wesl` are its feature `bevy` ([README](../../crates/baylee-dice/README.md)).
- `baylee-draft` (cards, cards-index → gateway): deals a booster draft from the print sheets of every set, runs the pod and picks for the house. Its catalogue belongs to whoever hosts a draft: a client links only the records in `baylee_cards::draft` and asks the gateway for the list of sets, so no client build carries it.
- `baylee-metered` (tokio, and axum with its feature → gateway, party program, Tower service): a connection read at a set pace in bytes, from the start or while its switch is on.
- `baylee-deckio` (core → deckio → client-core): deck documents in four formats (Baylee text, JSON, YAML, Moxfield text), auto-detect, and a registry of deck-link sources that answer an instruction or a fetch plan; pure, never fetches (Moxfield is its text export only). `docs/deck-format.md`.
- `baylee-cardtext` sits under core, links only serde: `/catalog/text` wire shape and sentence pairing (`pick`, `align`, `verify`, `split_cost`) for catalog and client.
- Must build for `wasm32-unknown-unknown`: `baylee-cardtext`, `-core`, `-deckio`, `-dice`, `-party-client`, `-party-wire`, `-protocol`, `-seal`, `-view`, `-client-core`, `-client-kit`, `-client-table`, `-client`.


## Decisions on who may see a game

The owner allowed the reasoning log at a debug table for practice on
6 October 2026. On 25 December 2026 the owner specified a separate
administrator view for a gateway whose operator enables it. See
[the seat boundary](../architecture.md#hidden-information-and-seats)
for the current rules.
