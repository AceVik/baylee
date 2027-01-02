# Architecture

[Documentation](README.md) › [Baylee in pictures](overview/README.md)

**What this is.** Where to find a change in the workspace and which parts
can depend on each other. **For** developers and reviewers. Start with
[the whole system](overview/system.md) for a picture of the running programs.

**In short.** The rules engine decides what can happen. The game host shows
each seat only what it may see. A gateway arranges games and forwards seat
frames without decoding them. Baylee Central handles [accounts](overview/sign-in-and-keys.md)
and [ranked results](overview/ranked.md).

## Crates

[Engine](#engine) · [Seats](#hidden-information-and-seats) ·
[Hosting](#the-gateway-and-the-engine)

[Programs and libraries](#programs-and-libraries) ·
[Card sets](#card-sets) · [Card tests](#card-tests)

### Which layer to change

| To change… | Start here |
| --- | --- |
| A decision in the game | Core supplies IDs, costs and presets. The [engine](#engine) applies rules synchronously with a seeded random stream. The host builds each [seat's view](#hidden-information-and-seats). |
| How a game runs | The game host owns the session. The engine runner turns inputs into frames. An engine server adds the network connection. A [LAN party](play/lan-party.md) uses a private pipe instead. |
| A player interaction | Test the decision in client core without a renderer. The kit supplies shared controls, the table draws a duel and the client supplies the surrounding screens. See [a frame](overview/a-frame.md) and [input](client/input.md). |
| How a game is reached | Use the [protocol](protocol.md) for message shapes and the [gateway](#the-gateway-and-the-engine) for admission and forwarding. An agent starts engine processes. |
| What a run earns | The [Tower](play/tower.md) authority owns the run and its store. Duel workers play the game. A result needs independent verification before it can settle. |
| Where a character goes | The [Adventure coordinator](play/adventure.md#who-owns-what) writes character and party state to a separate database. Workers simulate zones. Encounters use the ordinary seat and view boundaries. |

Keep a card's rules separate from the printing the player sees. The engine
works with [card identities](cards/card-identity.md). The renderer can select
different pictures and [translated text](client/translations.md) for the same rules.

The kit and table compile separately so the compiler can work on them in
parallel. A module in the table cannot depend on the client that calls it.
See [build settings](client/perf-client.md#the-client-crates-codegen-units) and the
[browser build](dev/commands.md) before adding a dependency.

### Programs and libraries

The rows below come from [Cargo metadata](dev/tools.md#the-crate-table).
Follow a name to its source. The [previous notes](history/2026-12-30-crate-notes.md)
record the reasoning behind individual crate splits.

<!-- workspace crates: begin -->
| Crate | Purpose |
| --- | --- |
| [`baylee-account-page`](../crates/baylee-account-page/) | The game's end of the account's worker in a page. |
| [`baylee-account-worker`](../crates/baylee-account-worker/) | The account's program in a page: a worker of its own that holds the keys and speaks to Central. |
| [`baylee-account`](../crates/baylee-account/) | Strict native Baylee Central transport and account data format |
| [`baylee-advent`](../crates/baylee-advent/) | The 24 Advent Calendar puzzles as data: catalogue and deterministic presets, no rules |
| [`baylee-agent`](../crates/baylee-agent/) | Runs game engines: takes StartEngine from a gateway and spawns one process per game |
| [`baylee-ai`](../crates/baylee-ai/) | Heuristic AI controllers with difficulty profiles |
| [`baylee-audio`](../crates/baylee-audio/) | Recorded speech: noise and echo taken out, loudness, Ogg Opus, another pace at the same pitch |
| [`baylee-avif`](../crates/baylee-avif/) | Bounded AVIF sequences, optional HEVC loops and hardware-accelerated playback with a rav1d fallback. |
| [`baylee-banlists`](../crates/baylee-banlists/) | Reads a format's official ban list from its own web page, as untrusted input: the page's lines, the list in them, and the guards a new list has to pass |
| [`baylee-build`](../crates/baylee-build/) | What this binary is: version, build number, commit, and where its source lives |
| [`baylee-call`](../crates/baylee-call/) | Calls between two contacts: who rings and who takes it, the encrypted line, the voices on it, and how large its pictures are |
| [`baylee-camera`](../crates/baylee-camera/) | The cameras of this machine: which there are, and the newest picture of one of them as NV12, for a call |
| [`baylee-card-testkit`](../crates/cards/testkit/) | What every card test crate shares |
| [`baylee-cards-base`](../crates/cards/base/) | What a card file is written with (tokens, shared filters, the token ledger) and the door to the registry that baylee-cards-pool links in |
| [`baylee-cards-codegen`](../crates/baylee-cards-codegen/) | Code generation: Scryfall catalogs/cards, card stubs, scripts index |
| [`baylee-cards-dsl-derive`](../crates/baylee-cards-dsl-derive/) | The derive that lists what a card definition is made of |
| [`baylee-cards-dsl`](../crates/baylee-cards-dsl/) | Card authoring framework: CardDef data model and builders |
| [`baylee-cards-index`](../crates/baylee-cards-index/) | The CardIndex ledger, compiled: which index every card there is owns |
| [`baylee-cards-pool`](../crates/cards/pool/) | The registry's tables over every group of crates/cards/sets, exported to baylee-cards-base by name; linked only into programs |
| [`baylee-cards`](../crates/cards/) | Compiled card registry (one file per card) |
| [`baylee-cardtext`](../crates/baylee-cardtext/) | Printed card text: the catalog's wire shape and the rule that pairs a translated sentence with its Oracle one |
| [`baylee-catalog`](../crates/baylee-catalog/) | Card catalog: Scryfall printings in PostgreSQL, searchable, language-aware |
| [`baylee-challenges`](../crates/baylee-challenges/) | Bounded private challenge packages shared by publisher and official executor |
| [`baylee-client-android`](../crates/baylee-client-android/) | Android packaging shim: the entry point an APK needs, and nothing else. |
| [`baylee-client-core`](../crates/baylee-client-core/) | Renderer-agnostic client brain: table layout, board model, interaction state machine, image cache policy. |
| [`baylee-client-e2e`](../crates/baylee-client-e2e/) | End-to-end tests of the desktop client: a real dev-control client per test, driven and read through its loopback harness (`cargo dev e2e`) |
| [`baylee-client-kit`](../crates/baylee-client-kit/) | The client's interface kit: palette, glyphs, shell sizes and tokens, the button, retained subtrees |
| [`baylee-client-mcp`](../crates/baylee-client-mcp/) | Native MCP tools for an authorized Baylee seat and the development harness. |
| [`baylee-client-table`](../crates/baylee-client-table/) | The duel half of the Bevy client: table renderer, HUD, input, host, shell kit and materials. |
| [`baylee-client-world-ui`](../crates/baylee-client-world-ui/) | Character creation and in-world controls for Baylee Adventure |
| [`baylee-client-world`](../crates/baylee-client-world/) | Baylee Adventure desktop world renderer and movement controls |
| [`baylee-client`](../crates/baylee-client/) | Bevy 2.5D duel client: table renderer, HUD, input, and card image cache. |
| [`baylee-companions`](../crates/baylee-companions/) | What a gateway brings along: the list of its parts, the supervisor that starts them, and the signed release they come from |
| [`baylee-core`](../crates/baylee-core/) | Shared, wasm-safe foundations: ids, colors, types, mana, presets |
| [`baylee-db`](../crates/baylee-db/) | Account-side persistence: SeaORM entities and the migrator that shapes them |
| [`baylee-deckio`](../crates/baylee-deckio/) | Deck documents in and out: one model, a registry of formats (Baylee text, JSON, YAML, Moxfield) and one of URL sources |
| [`baylee-deploy-hooks`](../crates/baylee-deploy-hooks/) | Binary: runs an operator's local deploy hooks for one phase of a server deploy, root-owned files only (docs/deploy-hooks.md) |
| [`baylee-dev-provision`](../crates/baylee-dev-provision/) | Binary: provisions the local development stack's Central and Tower databases for `cargo dev stack up --central`; loopback development only, never shipped |
| [`baylee-dev`](../crates/baylee-dev/) | Binary: the workspace's development tasks (gates, landing, CI path classes, deploys, mobile builds, local fixtures), run as `cargo dev <task>` |
| [`baylee-dice`](../crates/baylee-dice/) | Dice and coins: any shape in any material with any marks, and one throw that ends on a given result |
| [`baylee-draft`](../crates/baylee-draft/) | Dealing a booster draft: the print sheets of every set, the pod, and the house drafter. For whoever hosts a draft, never for a client |
| [`baylee-driver`](../crates/baylee-driver/) | Baylee AI runtime driver: multi-hardware NPU/GPU/CPU execution provider abstraction, FP16 state compression, and tiered RAM/SSD session multiplexer |
| [`baylee-engine-local`](../crates/baylee-engine-local/) | Headless local game engine for the desktop client |
| [`baylee-engine-runner`](../crates/baylee-engine-runner/) | One hosted game as frames in and frames out: no socket, no clock and no process of its own |
| [`baylee-engine-server`](../crates/baylee-engine-server/) | Binary: one process per game, websocket transport |
| [`baylee-engine-table`](../crates/baylee-engine-table/) | One table of a LAN party: decks, game and clocks over a private pipe |
| [`baylee-engine`](../crates/baylee-engine/) | Deterministic MTG rules kernel (no I/O, no async) |
| [`baylee-feedback`](../crates/baylee-feedback/) | Keeps the bug reports and feedback gateways pass on (docs/feedback.md) |
| [`baylee-gamehost`](../crates/baylee-gamehost/) | Shared game hosting: sessions (engine + AI seats), hidden-info views, preset conversion |
| [`baylee-gateway`](../crates/baylee-gateway/) | Gateway: accounts, decks, lobby, and game hosting for baylee |
| [`baylee-keyring`](../crates/baylee-keyring/) | Shared native credential-store adapter with fail-closed Linux Secret Service sessions. |
| [`baylee-lab`](../crates/baylee-lab/) | Binary: plays batches of lab tables (docs/protocol.md section \"Lab tables\") from a job file on a gateway and writes a manifest and a summary |
| [`baylee-local-host`](../crates/baylee-local-host/) | Desktop supervisor for private local game and replay workers |
| [`baylee-local-link`](../crates/baylee-local-link/) | Desktop engine pipe messages and seat-view decoding |
| [`baylee-mana-net`](../crates/baylee-mana-net/) | The Mana-AI's net: which payment of a cost to make, in integer arithmetic |
| [`baylee-mcp`](../crates/baylee-mcp/) | Shared MCP tool schemas and dispatch for Baylee transports. |
| [`baylee-media`](../crates/baylee-media/) | Bounded signed catalogs of Baylee animation and artwork digests. |
| [`baylee-metered`](../crates/baylee-metered/) | A connection that is read at a set pace, measured in bytes |
| [`baylee-monitor`](../crates/baylee-monitor/) | Read-only live workstation telemetry, independent of the game and trainer |
| [`baylee-ops`](../crates/baylee-ops/) | Binaries: the server's deploy and reboot commands (baylee-deploy, baylee-reboot) and the retired closed-beta key command (baylee-invite), and what an administrator orders from the game client (baylee-orders), installed by a deploy into /usr/local/sbin; and the release pipeline's server package (baylee-server-package) |
| [`baylee-package`](../crates/baylee-package/) | The signed server package of a release: its manifest, its Ed25519 signature and its archive, packed by the pipeline and checked by a deploy and by a player's own gateway |
| [`baylee-party-client`](../crates/baylee-party-client/) | A LAN party as the client has it: one page to draw, one call for every button |
| [`baylee-party-firewall`](../crates/baylee-party-firewall/) | Lets a LAN party's guests through the Windows firewall, and takes that back |
| [`baylee-party-guest`](../crates/baylee-party-guest/) | A guest's connections to a LAN party: looking, proving the code, coming in |
| [`baylee-party-trust`](../crates/baylee-party-trust/) | How a guest knows a LAN party's host and the host knows the guest: a fresh host key under TLS 1.3 and a six-digit code proven with OPAQUE. No I/O of its own. |
| [`baylee-party-wire`](../crates/baylee-party-wire/) | What a LAN party's programs say to each other, and how much of it they read |
| [`baylee-party`](../crates/baylee-party/) | A LAN party's program beside its host: who is in, who sits where, and nothing about the game |
| [`baylee-perf`](../crates/baylee-perf/) | The engine's fixed workload: what it is measured by, what a profile-guided build trains on, and what holds that build to the generic one |
| [`baylee-pgo`](../crates/baylee-pgo/) | A profile-guided build as a release makes one: train, build, and prove it plays the games the generic build plays |
| [`baylee-phone`](../crates/baylee-phone/) | One end of a call on this machine: its sockets, the relay, microphone and loudspeaker, on a thread ahead of the game's |
| [`baylee-protocol`](../crates/baylee-protocol/) | Binary websocket protocol (protobuf), wasm-safe |
| [`baylee-quick`](../crates/baylee-quick/) | Device seal and local wrapper for Baylee Central sign-in |
| [`baylee-realm-store`](../crates/baylee-realm-store/) | Transactional character and encounter state for the trusted Adventure realm |
| [`baylee-realm`](../crates/baylee-realm/) | Adventure world coordination, zone ownership and persistent progression |
| [`baylee-record`](../crates/baylee-record/) | Saved game format and offline replay list metadata |
| [`baylee-runner`](../crates/baylee-runner/) | Binary: disposable macOS Tart VMs for GitHub Actions jobs (baylee-macos-runner) |
| [`baylee-seal`](../crates/baylee-seal/) | Chat's end-to-end encryption: device keys, sealing and opening a message, checking a report, records at rest and safety numbers. Pure, no I/O, no randomness of its own. |
| [`baylee-seat`](../crates/baylee-seat/) | Binary: a seat bridge that sits at a table as an ordinary socket player and hands its questions to a mind |
| [`baylee-seathost`](../crates/baylee-seathost/) | A seat agent: keeps hosted language-model profiles and runs one baylee-seat bridge per hosted chair |
| [`baylee-shader-lab`](../crates/baylee-shader-lab/) | Measures the client's shaders one at a time: how much work each asks for, how long a card takes over it, and whether a faster one still draws the same picture. |
| [`baylee-tools`](../crates/baylee-tools/) | Native Rust development, release, import and asset tools |
| [`baylee-tower-api`](../crates/baylee-tower-api/) | Bounded native Tower player protocol without persistence or execution |
| [`baylee-tower-content`](../crates/baylee-tower-content/) | Registry-backed Commander starter content and native Tower admission |
| [`baylee-tower-provision`](../crates/baylee-tower-provision/) | Binary: brings up a production Tower Echoes cohort through the service's own migrate/admin commands; credentials only on stdin |
| [`baylee-tower-relics`](../crates/baylee-tower-relics/) | Closed, versioned Tower relic identities shared by authority and native content |
| [`baylee-tower-service`](../crates/baylee-tower-service/) | Global Tower authority orchestration without duel rules |
| [`baylee-tower-store`](../crates/baylee-tower-store/) | Isolated transactional PostgreSQL authority for global Tower Echoes |
| [`baylee-tower`](../crates/baylee-tower/) | Versioned global Tower economy and contracts, independent of Central and game execution |
| [`baylee-train-ops`](../crates/baylee-train-ops/) | Native, bounded experiment orchestration and dataset administration |
| [`baylee-train`](../crates/baylee-train/) | Training data for the trained AI: which cards work, recorded self-play, record converters |
| [`baylee-update`](../crates/baylee-update/) | The desktop client's updater: which release is newer, whether its signature is ours, and replacing the installed files on exit (#326) |
| [`baylee-video`](../crates/baylee-video/) | Videos in chat: reads, codes and plays them with the hardware first, in a locked process of its own |
| [`baylee-view`](../crates/baylee-view/) | Per-seat, hidden-information-filtered game view: the wire contract between host and client. |
| [`baylee-worker`](../crates/baylee-worker/) | Private worker progress and resource budgets outside the deterministic rules kernel |
| [`baylee-world-client-core`](../crates/baylee-world-client-core/) | Adventure client state shared by the connection, controls and 3D world |
| [`baylee-world-editor`](../tools/world-editor/) | Local authoring client and validator for Baylee Adventure |
| [`baylee-world-engine`](../crates/baylee-world-engine/) | Adventure zone content and deterministic pedestrian simulation |
| [`baylee-world-model`](../crates/baylee-world-model/) | Bounded structured writing for the Adventure realm and editor |
| [`baylee-world-protocol`](../crates/baylee-world-protocol/) | Adventure messages, public views, private character data and travel rules |
| [`baylee-world-server`](../crates/baylee-world-server/) | Outbound zone worker and shared world-service gateway link |
| [`baylee-world-smoke`](../crates/baylee-world-smoke/) | Adventure smoke test: guests walk, trade and play through a running local stack's sockets |
| [`xtask`](../xtask/) | Development tasks: codegen, validation, benches |

### Card sets

These groups follow the card's first printing. See [where a card compiles](cards/cards.md#where-a-card-compiles).

| Crate | Purpose |
| --- | --- |
| [`baylee-cards-1993`](../crates/cards/sets/1993/) | The cards first printed in 1993 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-1994`](../crates/cards/sets/1994/) | The cards first printed in 1994 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-1995`](../crates/cards/sets/1995/) | The cards first printed in 1995 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-1996`](../crates/cards/sets/1996/) | The cards first printed in 1996 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-1997`](../crates/cards/sets/1997/) | The cards first printed in 1997 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-1998`](../crates/cards/sets/1998/) | The cards first printed in 1998 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-1999`](../crates/cards/sets/1999/) | The cards first printed in 1999 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2000`](../crates/cards/sets/2000/) | The cards first printed in 2000 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2001`](../crates/cards/sets/2001/) | The cards first printed in 2001 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2002`](../crates/cards/sets/2002/) | The cards first printed in 2002 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2003`](../crates/cards/sets/2003/) | The cards first printed in 2003 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2004`](../crates/cards/sets/2004/) | The cards first printed in 2004 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2005`](../crates/cards/sets/2005/) | The cards first printed in 2005 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2006`](../crates/cards/sets/2006/) | The cards first printed in 2006 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2007`](../crates/cards/sets/2007/) | The cards first printed in 2007 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2008`](../crates/cards/sets/2008/) | The cards first printed in 2008 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2009`](../crates/cards/sets/2009/) | The cards first printed in 2009 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2010`](../crates/cards/sets/2010/) | The cards first printed in 2010 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2011`](../crates/cards/sets/2011/) | The cards first printed in 2011 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2012`](../crates/cards/sets/2012/) | The cards first printed in 2012 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2013`](../crates/cards/sets/2013/) | The cards first printed in 2013 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2014`](../crates/cards/sets/2014/) | The cards first printed in 2014 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2015`](../crates/cards/sets/2015/) | The cards first printed in 2015 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2016`](../crates/cards/sets/2016/) | The cards first printed in 2016 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2017`](../crates/cards/sets/2017/) | The cards first printed in 2017 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2018`](../crates/cards/sets/2018/) | The cards first printed in 2018 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2019`](../crates/cards/sets/2019/) | The cards first printed in 2019 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2020`](../crates/cards/sets/2020/) | The cards first printed in 2020 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2021-q1`](../crates/cards/sets/2021-q1/) | The cards first printed in 2021-q1 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2021-q2`](../crates/cards/sets/2021-q2/) | The cards first printed in 2021-q2 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2021-q3`](../crates/cards/sets/2021-q3/) | The cards first printed in 2021-q3 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2021-q4`](../crates/cards/sets/2021-q4/) | The cards first printed in 2021-q4 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2022-q1`](../crates/cards/sets/2022-q1/) | The cards first printed in 2022-q1 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2022-q2`](../crates/cards/sets/2022-q2/) | The cards first printed in 2022-q2 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2022-q3`](../crates/cards/sets/2022-q3/) | The cards first printed in 2022-q3 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2022-q4`](../crates/cards/sets/2022-q4/) | The cards first printed in 2022-q4 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2023-q1`](../crates/cards/sets/2023-q1/) | The cards first printed in 2023-q1 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2023-q2`](../crates/cards/sets/2023-q2/) | The cards first printed in 2023-q2 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2023-q3`](../crates/cards/sets/2023-q3/) | The cards first printed in 2023-q3 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2023-q4`](../crates/cards/sets/2023-q4/) | The cards first printed in 2023-q4 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2024-q1`](../crates/cards/sets/2024-q1/) | The cards first printed in 2024-q1 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2024-q2`](../crates/cards/sets/2024-q2/) | The cards first printed in 2024-q2 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2024-q3`](../crates/cards/sets/2024-q3/) | The cards first printed in 2024-q3 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2024-q4`](../crates/cards/sets/2024-q4/) | The cards first printed in 2024-q4 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2025-q1`](../crates/cards/sets/2025-q1/) | The cards first printed in 2025-q1 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2025-q2`](../crates/cards/sets/2025-q2/) | The cards first printed in 2025-q2 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2025-q3`](../crates/cards/sets/2025-q3/) | The cards first printed in 2025-q3 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2025-q4`](../crates/cards/sets/2025-q4/) | The cards first printed in 2025-q4 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2026-q1`](../crates/cards/sets/2026-q1/) | The cards first printed in 2026-q1 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2026-q2`](../crates/cards/sets/2026-q2/) | The cards first printed in 2026-q2 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2026-q3`](../crates/cards/sets/2026-q3/) | The cards first printed in 2026-q3 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2026-q4`](../crates/cards/sets/2026-q4/) | The cards first printed in 2026-q4 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2027-q1`](../crates/cards/sets/2027-q1/) | The cards first printed in 2027-q1 (crates/cards/sets, docs/cards.md) |
| [`baylee-cards-2027-q2`](../crates/cards/sets/2027-q2/) | The cards first printed in 2027-q2 (crates/cards/sets, docs/cards.md) |

### Card tests

[The test layout](cards/cards.md#where-a-card-test-compiles) determines which crate runs a card's test.

| Crate | Purpose |
| --- | --- |
| [`baylee-card-tests-artifacts-1`](../crates/cards/tests/artifacts-1/) | Card tests: artifacts-1 |
| [`baylee-card-tests-artifacts-2`](../crates/cards/tests/artifacts-2/) | Card tests: artifacts-2 |
| [`baylee-card-tests-creatures-1`](../crates/cards/tests/creatures-1/) | Card tests: creatures-1 |
| [`baylee-card-tests-creatures-2`](../crates/cards/tests/creatures-2/) | Card tests: creatures-2 |
| [`baylee-card-tests-creatures-3`](../crates/cards/tests/creatures-3/) | Card tests: creatures-3 |
| [`baylee-card-tests-creatures-4`](../crates/cards/tests/creatures-4/) | Card tests: creatures-4 |
| [`baylee-card-tests-creatures-5`](../crates/cards/tests/creatures-5/) | Card tests: creatures-5 |
| [`baylee-card-tests-creatures-6`](../crates/cards/tests/creatures-6/) | Card tests: creatures-6 |
| [`baylee-card-tests-creatures-7`](../crates/cards/tests/creatures-7/) | Card tests: creatures-7 |
| [`baylee-card-tests-enchantments-1`](../crates/cards/tests/enchantments-1/) | Card tests: enchantments-1 |
| [`baylee-card-tests-enchantments-2`](../crates/cards/tests/enchantments-2/) | Card tests: enchantments-2 |
| [`baylee-card-tests-instants-1`](../crates/cards/tests/instants-1/) | Card tests: instants-1 |
| [`baylee-card-tests-instants-2`](../crates/cards/tests/instants-2/) | Card tests: instants-2 |
| [`baylee-card-tests-lands-1`](../crates/cards/tests/lands-1/) | Card tests: lands-1 |
| [`baylee-card-tests-lands-2`](../crates/cards/tests/lands-2/) | Card tests: lands-2 |
| [`baylee-card-tests-misc`](../crates/cards/tests/misc/) | Card tests: misc |
| [`baylee-card-tests-sorceries`](../crates/cards/tests/sorceries/) | Card tests: sorceries |
| [`baylee-card-tests-verification`](../crates/cards/tests/verification/) | Card tests: verification |
<!-- workspace crates: end -->

## Engine

Start with [the engine reference](engine-internals.md). The engine
accepts a seat's answer and runs the rules synchronously. The game host
owns the session. It builds views, asks computer players, and records
the inputs needed to resume the game. A runner delivers frames and
exposes deadlines. Its caller owns the clock.

Keep card text out of the rules machine. An `AbilityRef` names a card
and an index, including reserved indices such as `SPELL` and `ENTERS`.
The client also uses these identities for standing answers. An
`AbilityList` carries its `PrintedFace` so the view can show copied
text. Never infer a face from a list's address. The compiler can merge
identical constants.

Follow a change to [control](engine-internals/layers.md),
[cleanup](engine-internals/triggers.md) or
[departure](engine-internals/players.md) through those rules first.
For a change to search, check [the fork's guarantees](engine-internals/simulation.md)
and [what a host may search](house-ai/search.md).

## Hidden information and seats

- Offline neural consumers can opt into `Session::view_for_with_context`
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
  Default, socket, Encoder 7 and Encoder 8 projections leave this field
  out. [Encoder 9](../crates/baylee-train/src/features9/mod.rs) reads it.

### What can leave a game

- Libraries and other hands normally appear as counts. A face-down card
  has no identity in the view unless the seat may look. Add a test for
  each guarantee beside [the hidden-card tests](../crates/baylee-gamehost/src/view/tests/hidden.rs).
- Compute patches from one seat's finished views. Give each seat its own
  `ViewSender`. Spectators can share one because their view is public.
  A breaking change requires a new `VIEW_VERSION`.
- Keep the indices in `GameStatic.prints` stable. Hide a printing with
  `None`. A seat learns the printings in its own deck and the cards it
  sees. Send the updated list before a view that uses it.
- Filter the game log from that seat's perspective too. The host supplies
  time through `tell_time` so the session needs no clock. Read the log
  from every frame, including frames at the same sequence number.
- A teammate can share a hand with a seat while both remain on the same
  team in a running game. Sharing is a seat setting. The house can share
  its hand but its ordinary agent view receives no teammate's hand.
- A policy decision that changes the answer leaves a private
  `GameEvent::AutoAnswered` trace. The session projects recent actions
  to that seat alone. See [what a policy answered](protocol/preferences.md#what-a-policy-answered-view-version-35).
- `choice::granted_ability` encodes a registry identity. Use the same
  identity in the offer and the view. A position in the recipient's
  list can change when a grant ends.
- Debug engines can forward `AiLog` to other attached seats for
  diagnosis. [The runner](../crates/baylee-engine-runner/src/driver/actions.rs)
  suppresses it in release builds and at Traitor and Hidden Teams tables
  because reasoning can disclose the hand or role.

### Who answers

- A [house player](house-ai.md) answers from `PlayerView` and `Pending`.
  Host search uses [private copies](engine-internals/simulation.md).
  Only a current AI seat may scout. Never serialize, retain or mix the
  report into a view or a printing list.
- Ask `answers_over_socket()` when routing a question. A `Driven` chair
  returns to its retained agent on `release`. A `StandIn` answers for an
  absent player until `hand_back`. An away player keeps `is_ai` false.
  A chair change invalidates every seat's roster.
- In the engine-server harness a seat number identifies the seat to
  take over. Each socket receives only that seat's envelopes.
- [The runner's clocks](../crates/baylee-engine-runner/src/clocks.rs)
  distinguish a decision, a reconnect window and a hold when the table
  is empty. See [leaving a game](protocol/seat-socket.md#leaving-and-losing-the-connection).

Archenemy uses public teams. The active seats, the solo player and the
allies' current lead are public even when a seat has left. The lead makes
the combat declaration from public cards. The host asks each controller
to pay their own costs and sends the payment choices only to that seat.

### The one exception

The [Hidden Teams deal](engine-internals/players.md#hidden-teams) stays inside
the engine. Even an administrator sees only the public teams. A binding,
the number of remaining places and a change of binding have no fields
on any card or in any frame. The final public frame names all teams.

An administrator of a gateway who follows a running game there sees every
hand, every library in its order, the sideboards and what lies face down
([administrator access](protocol/watching.md#what-the-administrator-sees)), once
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

Players keep their home lobby open. Their game connection goes through
Central to the assigned host. Central can select two compatible hosts to
check the same game. See [a ranked duel](overview/ranked.md) for consent,
votes, recovery and ratings, [the host protocol](protocol/ranked.md#gateway-hosted-ranked-duels)
for messages and [the lobby](client-lobby.md#ranked-play) for what players see.

## Calls

Two friends' clients talk to each other directly where their networks let them.
Where they do not, the call goes over a gateway, so that its traffic is spread
over all of them. Each part knows only what it needs:

| Part | What it knows of a call |
| --- | --- |
| Central | Who may call whom. It names up to two gateways, the same for both friends, and signs a ticket for each friend at each of them |
| The gateway | The ticket: which of two sides of which call this is, by names that mean something nowhere else. It checks it with the keys it has for sign-ins (`central/trust.rs`) and asks nobody |
| The client | Its own place at each gateway. It takes the first, and the second as soon as the first gives no place, does not answer or falls silent during the call |

The relay is Central's crate `central-call-relay`, which the gateway runs
(`crates/baylee-gateway/src/central/calls.rs`). Central's page on calls
(`central:docs/accounts/calls.md`) is the contract for the ticket, the frames and
every limit. What passes is sealed from client to client. The gateway stores and
logs nothing of it and shows its administrator sums only: calls now, and bytes
since the start.

**Nothing has to be set up.** A gateway linked to Central passes calls on unless
it is told not to. Datagrams come over UDP on the gateway's own port number.
Where a firewall or a container keeps that shut, the client uses the web socket
`GET /call/relay`, which is a route like any other. The gateway says every half
minute how many calls it passes on and has room for. Central names it only if it
is admitted for ranked play, or if both friends are signed in there right now.

**A call ends with its reason.** A friendship, a session or a device that ends at
Central reaches the gateway with the revocations that end its sign-ins
([revocation](central-login/gateways.md#when-central-cannot-answer)), and a
ticket is good for ten minutes, so a place nobody prolongs ends by itself.

## The gateway and the engine

No game runs in the gateway, and it decodes no seat's frames. A
`SeatFrame` carries a seat number and an encoded message. The gateway
passes a player's message to the engine as it came. On the way **back**,
there is one compatibility step. For older Tower and challenge engines,
[`as_current_view`](../crates/baylee-gateway/src/engine/wire.rs) reads the
opening `GameStatic` message and updates its view version. It leaves the
view itself alone.

The gateway uses `baylee-view` for that version and for `GET /info`.
It links the engine and game host to [check a finished Advent solution](../crates/baylee-gateway/src/routes/advent.rs)
and read [record entries](../crates/baylee-gateway/src/tallies.rs).
Its end-to-end tests also use the engine server, client core and feedback
service. The [protocol](protocol.md) defines the messages.

- An agent starts one `baylee-engine-server` per game on `StartEngine`.
  Without an agent, `POST /lobby/games` returns 503. The engine calls the
  gateway with `EngineHello`. The gateway sends `GameSetup` and
  `SeatAttached`. Both sides exchange `SeatFrame`. The engine reports
  `GameEnded` and sends `GameRecordChunk` messages. It acknowledges a
  `FlushRecord` request with `RecordFlushed`.
- A failed setup, lost agent or engine that exits before its hello closes
  that assignment. The agent stops and reaps its children before it
  reconnects or exits. Player disconnects follow the seat's own clocks.
- A [replay](protocol/replays.md#replays) is a projection job. The gateway gives
  the worker the stored record and returns a tape. `records::for_projection`
  belongs to replay jobs and `for_seated` to reports. Take the reporting
  seat from `game_record_seat` so a caller cannot choose someone else's.
- Keep agent credentials, game credentials and seat credentials separate.
  A browser exchanges a session or seat token for a single-use ticket.
  See [socket tickets](protocol/connecting.md#opening-a-socket-tickets) and
  [version checks](protocol/connecting.md#which-side-checks-the-protocol).
- [The engine server](../crates/baylee-engine-server/src/attached/standard.rs)
  handles time. Players get a table to prepare before play starts. If
  preparation expires, the table fails. Only a completed entrance starts
  play. Early actions cannot get ahead of the other seats.
- A decision clock follows `Session::asked_at(seat)`. More frames for
  the same question cannot extend it. See [gateway updates](overview/gateway-update.md)
  for recovery after losing an engine.

### Keeping one caller from holding up the gateway

[The router](../crates/baylee-gateway/src/bootstrap/router.rs) puts
`whole_body` ahead of the Central barrier on buffered routes. It allows
120 seconds for the body, so a stalled upload cannot hold a route's lock.
[Bootstrap](../crates/baylee-gateway/src/bootstrap/mod.rs) sets the
concurrency and rate limits. Configure `BAYLEE_TRUSTED_PROXIES` behind a
proxy so per-address limits apply to callers. IPv6 uses the /64.

| Resource | Default bound |
| --- | --- |
| One address | 16 large bodies, 16 connections awaiting hello, 256 player sockets and 30 new guests a day |
| Account or seat token | 32 sockets |
| Account | 8 waiting rooms and 120 new games or rooms an hour |
| Decks | 1,000 per account, 128 KiB of lines per deck, 4 KiB per line, 50 past states per deck and 600 new states an hour per account |
| Shelf reads | 2 per account, 4 on the gateway, parsed off the async runtime |
| Catalog searches | 150 characters, 240 a minute per account, 3 at once on the gateway |
| [Seat settings](../crates/baylee-gamehost/src/session/answers.rs) | 512 changes plus 4 per game event, up to 5,000 per seat, because each change adds to the record |

The [protocol](protocol.md) gives frame and chat limits and the
[feedback service](feedback.md) bounds reports.

### Who stops a worker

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
  cancellation reaps their worker before returning. See `docs/client/hosts.md`
  §"Hosts" for these boundaries and experimental mobile limitations.
- Gateway e2e tests spawn real gateways (own schema each, pool of two; CI has `postgres:18-alpine`) with the engine in-process (`EngineRunner`); `e2e_processes` is `#[ignore]`d and run by `cargo dev gate processes`, before every release.
