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

[Programs and libraries](#programs-and-libraries) ·
[Card sets](#card-sets) · [Card tests](#card-tests)

### Which layer to change

| To change… | Start here |
| --- | --- |
| A decision in the game | Core supplies IDs, costs and presets. The [engine](#engine) applies rules synchronously with a seeded random stream. The host builds each [seat's view](#hidden-information-and-seats). |
| How a game runs | The game host owns the session. The engine runner turns inputs into frames. An engine server adds the network connection. A [LAN party](lan-party.md) uses a private pipe instead. |
| A player interaction | Test the decision in client core without a renderer. The kit supplies shared controls, the table draws a duel and the client supplies the surrounding screens. See [a frame](overview/a-frame.md) and [input](input.md). |
| How a game is reached | Use the [protocol](protocol.md) for message shapes and the [gateway](#the-gateway-and-the-engine) for admission and forwarding. An agent starts engine processes. |
| What a run earns | The [Tower](tower.md) authority owns the run and its store. Duel workers play the game. A result needs independent verification before it can settle. |
| Where a character goes | The [Adventure coordinator](adventure.md#who-owns-what) writes character and party state to a separate database. Workers simulate zones. Encounters use the ordinary seat and view boundaries. |

Keep a card's rules separate from the printing the player sees. The engine
works with [card identities](card-identity.md). The renderer can select
different pictures and [translated text](translations.md) for the same rules.

The kit and table compile separately so the compiler can work on them in
parallel. A module in the table cannot depend on the client that calls it.
See [build settings](perf-client.md#the-client-crates-codegen-units) and the
[browser build](dev/commands.md) before adding a dependency.

### Programs and libraries

The rows below come from [Cargo metadata](dev-tools.md#the-crate-table).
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
| [`baylee-avif`](../crates/baylee-avif/) | Bounded AVIF sequences, optional HEVC loops and hardware-accelerated playback with a rav1d fallback. |
| [`baylee-banlists`](../crates/baylee-banlists/) | Reads a format's official ban list from its own web page, as untrusted input: the page's lines, the list in them, and the guards a new list has to pass |
| [`baylee-build`](../crates/baylee-build/) | What this binary is: version, build number, commit, and where its source lives |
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

These groups follow the card's first printing. See [where a card compiles](cards.md#where-a-card-compiles).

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

[The test layout](cards.md#where-a-card-test-compiles) determines which crate runs a card's test.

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

`docs/engine-internals.md` is normative.

- Exposes essentially `pending()`, `apply(player, action)`, `state()`, `journal()`, `snapshot_hash()`; during the opening-hand window every seat decides at once: `pending()` shows the lowest open seat, `pending_for(seat)`/`awaited()` are queries (`engine/mulligan.rs`). Advances only via `apply`, which validates against what `Pending` enumerated. Never add action methods. Combat options come from `Pending::ChooseAttackers`/`ChooseBlockers`, not the client.
- For lookahead by whoever owns the engine (the host's house search, training and evaluation), `fork_for(seat, decks, policy_seed)` returns a disposable copy of the whole engine with every card `seat` cannot see dealt again from the policy seed, new ids for them, an independent random stream and a journal that withholds what `seat` was not shown; anything it cannot fork faithfully is a `ForkRefusal`. `Engine` itself is not `Clone`. Invariant: for fixed seat-visible facts and policy seed the fork's hidden zones and future randomness are the same whatever the real hidden cards and RNG, and forking or advancing a fork leaves the real engine's state, hash and RNG unchanged. It covers the hidden arrangement, not history: a public card's `version` still counts its hidden moves (London mulligan, Brainstorm). gamehost wraps it in a `SimulationSession`: the same chairs, the table's own agent views and house (`session/table.rs`), house agents reseeded from the policy seed, and no record, log or envelopes. It exists only under the engine's `fork` feature. gamehost's `foresight` (on in the engine server and the client) has a house chair search in such copies within its level's bound and the host's (`docs/house-ai.md` §"Foresight at a host"); a fair level's fork deals the hidden cards from a prior built from its own view (`DeckKnowledge::Prior`). The harness that drives a copy by hand (`Session::fork_for`) and measures searches is gamehost's `simulation`, which `cargo dev gate shipped-features` keeps out of every hosting build. Not a seat's path over the gateway, which has no engine to fork. `docs/engine-internals.md` §"Forking a simulation (training and evaluation)".
- Layers: cached projection, one `u64` generation compare. Events: propose → replacement → apply → journal → triggers. SBAs: fixpoint before each priority grant. Loops: Brent over `loop_signature`, never `snapshot_hash`. `docs/engine-internals.md` is normative.
- The cleanup step discards first (CR 514.1, "until end of turn" effects still apply), then ends the turn's effects (514.2), then checks once (514.3a). `Engine::cleanup` (`Due`/`Checking`/`Open`) remembers which, because the check and a window look alike. A state-based action or trigger there gives the active player priority, and a round of passes on an empty stack begins another cleanup step. What the check performed is noted where it happens (`cleanup_check_acted`), never read off the journal (704.5n and 704.5q journal nothing). No standing order in client-core passes a cleanup window. `docs/engine-internals.md` §"The cleanup step checks once, and may give priority (CR 514.3a)".
- Every change of control is a layer-2 `GainControl` effect (`resolve::gain_control`, CR 613.1b), even one that lasts the game; `base_controller` is only the default controller, written where an object arrives. Never write a controller by hand. Every `ContinuousEffect` names its `origin` (`Static`, CR 611.3, or `Resolution`, 611.2); a static's controller, like every `ReplacementEntry`'s, is projection output restamped to its source's current controller each refresh (last known once the source has left), so "you" follows a stolen source (CR 109.5). A player leaving follows CR 800.4a–c (`sba::eliminate_player`, `docs/engine-internals.md` §"A player leaving the game (CR 800.4)").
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
- Hidden information is unrepresentable: libraries and other hands are counts; a face-down `card` is `None` unless entitled. `crates/baylee-gamehost/src/view/tests/hidden.rs` (and its siblings) tests each guarantee; add one per new one. One deliberate exception: in debug builds only (`cfg(debug_assertions)`), an LLM seat's reasoning (`AiLog`) is forwarded to every seat at the table as a sparring tool (`docs/protocol.md` §"An AI seat's reasoning"); release builds drop it. The other exception is no view at all: §"The one exception".
- A seat's view goes out through a `ViewSender` (`crates/baylee-view/src/patch/`): the view whole once and then a patch on the last one (`docs/protocol.md` §"Views as patches (view 90, protocol 42)"). One sender per seat, never shared, because what a view shows depends on who looks, and a patch is computed only from that seat's finished views, never from game state. Nothing that crosses seats may hold a sender. The spectators share one, for a view that holds nothing private.
- Bump `VIEW_VERSION` (`crates/baylee-view/src/lib.rs`) on any breaking view change; never restate its value.
- The game log (`crates/baylee-gamehost/src/log.rs`) tells each seat its own lines, naming an object only as that seat's view would; an object the log never saw is `Hidden` to all. A `StateDelta` carries a view frame and a `LogTail { from, entries }` in `log`; several frames may share a `seq`, the later ones with no view, so clients read the log from every frame and append by `from`. Each entry carries the host's time, which the caller sets (`Session::tell_time`, `EngineRunner::tell_time`). The Session reads no clock, because gamehost also runs in the client's `LocalHost`, on wasm too. AI agents are never handed it. `docs/protocol.md` §"The game log (view version 33, #262)".
- A teammate's hand is in a seat's view only while its owner shares it with that seat, both are on one team and both are still in a game that is going. Sharing is a seat setting (`SeatSettingMsg` → `Session::seat_setting`), not a `PlayerAction`: no journal, hash or clock. An AI chair accepts a teammate's request at once and is shown nothing; `Session::agent_view` is the one view an agent answers from. `docs/protocol.md` §"A teammate's hand (view version 34, #265)".
- A per-ability policy never acts silently: where it made the difference the engine journals `GameEvent::AutoAnswered`, and `Session` keeps each seat's latest 16 as `PlayerView::policy_acts`, numbered over the game, cleared by the seat's own answer (not by a clock), and sent to that seat alone. The log writes no line for it. `docs/protocol.md` §"What a policy answered (view version 35)".
- Granted abilities are offered under `choice::granted_ability(n)` (`GRANTED_ABILITY` is slot 0, up to `GRANTED_SLOTS` = 8); `PublicObject::granted_mana` names the output. Offer and projection share `effects::granted_activated` and `baylee_cards_dsl::simple_mana`; no second path. `docs/protocol.md` §"Granted mana (view version 11)".
- `GameStatic.prints` is `Option<PrintEntry>` per index; the index is the `PrintRef` objects point at, so hide with `None`, never shorten the list. A seat gets its deck's printings plus cards seen; `Session` re-sends before the view needing it.
- AI plays only through `HeuristicAgent::act(&PlayerView, &Pending)`, never an `Engine`/`GameState`. (The host's own house search and an in-process training or evaluation harness search on `Engine::fork_for` copies, in which every chair, the searching one too, answers through that same call from its view of the copy, and a fair level's copy holds none of the real hidden cards; that is not a seat's path over the gateway.) Scouting only for a current `SeatKind::Ai` (`scouting::request`); reports are never serialized, sent over the protocol, merged into views or prints, or retained. The harness uses the same guarded adapter as a hosted AI. `docs/house-ai.md`.
- `SeatKind::Driven`: AI seat taken by a socket (`Session::take_over`; `release` returns it to the retained agent). View senders ask `answers_over_socket()`, never "is human".
- `SeatKind::StandIn`: house answers for an absent player (`Session::stand_in`; `SeatAttached` → `hand_back`). Each awaited seat has one clock (in the mulligan window every deciding seat is awaited): `Deadline::Decide` (answers once) or, socketless, `Deadline::StandIn` (`reconnect_window_secs`, hands the chair over) only while another player's socket is at the table; with nobody else there the game pauses (no clock, no house move) under the table's `Deadline::Hold` (24 h, then the house concedes). `SeatDetached.left` (`POST /lobby/depart`, a client quitting on purpose) stands in at once, or ends the game with no player left. A waiting room keeps a gone player's chair `BAYLEE_ROOM_GRACE_SECS` (60) after their last socket closed (`gateway/src/departure.rs`). `docs/protocol.md` §"Leaving, and losing the connection".
- An away chair keeps `is_ai` false (`SeatIdentity.away`). The roster rides in `GameStatic`; any chair change marks every seat's roster stale.
- Engine-server harness: `JoinGame.seat_token` is a seat number; joining an AI chair takes it over, disconnecting returns it. Each socket sends only its own seat's envelopes.

Archenemy uses public teams. The active seats, the solo player and the
allies' current lead are public even when a seat has left. The lead makes
the combat declaration from public cards. The host asks each controller
to pay their own costs and sends the payment choices only to that seat.

### The one exception

The [Hidden Teams deal](engine-internals.md#hidden-teams) stays inside
the engine. Even an administrator sees only the public teams. A binding,
the number of remaining places and a change of binding have no fields
on any card or in any frame. The final public frame names all teams.

An administrator of a gateway who follows a running game there sees every
hand, every library in its order, the sideboards and what lies face down
(`docs/protocol.md` §"What the administrator sees"), once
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
votes, recovery and ratings, [the host protocol](protocol.md#gateway-hosted-ranked-duels)
for messages and [the lobby](client-lobby.md#ranked-play) for what players see.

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
- An engine must attach within 30 seconds. Failed setup, pre-hello exit and lost agent ownership close the exact assignment. An agent control connection has a 90-second silence deadline; on disconnect or SIGTERM/Ctrl-C the agent stops and reaps its own engines before redialling/exiting. Player socket disconnects retain their separate reconnect/hold semantics.
- A replay is an engine job, not a game (`replays.rs`, `docs/protocol.md` §"Replays"): `StartEngine` with a `replay-…` id, then `ProjectRecord` (the stored record, which goes only to that engine) and `TapeChunk`s back. `records::for_projection` has one caller (`replays.rs`), `for_seated` one (`report.rs`); the seat comes from `game_record_seat`, never the request.
- Secrets: `BAYLEE_AGENT_TOKEN` on `/agent/ws`, per-game token on `/engine/ws`, seat token on `/games/{id}/ws`; not interchangeable. A secret never rides in a socket's address (#294): the session or seat token buys a single-use ticket over `POST /ws-ticket` (`Authorization`), and `/lobby/ws` and `/games/{id}/ws` open with `?ticket=` (`wsticket::Tickets`, memory only, never logged). After its secret each peer states `PROTOCOL_VERSION` (a hello field for agent and engine; `?protocol=` on the seat socket, built only by `baylee_protocol::seat_socket_path`, which takes the ticket), and the gateway refuses a mismatch in one sentence (`version_refusal`), so gateway, agent, engine and clients ship as one build. A seat socket is bounded in size (`MAX_SEAT_FRAME`) and rate (`seatrate::Allowance`, GCRA, measured against a real client in #284); a flood is closed with 1008, never dropped frame by frame. `docs/protocol.md` §"Which side checks the protocol (#271)".
- What one caller can hold is bounded, because the gateway is one process for everybody: a body arrives whole within 120 seconds before any route or the Central barrier sees it (`whole_body`), an address has 16 large bodies on their way and 16 sockets before their hello (`address_place`), each read slowly until then (`connection::Stranger`), and 256 of players' (`connection::players`), an account or seat token 32 open sockets (`presence::socket_place`), an account 8 waiting rooms, 120 new rooms an hour and 1000 decks of at most 128 KiB of lines, 4 KiB a line, a deck 50 past states and an account 600 new ones an hour. `GET /decks` parses a shelf off the runtime, two at a time per account and four on the gateway. A catalog search is at most 150 characters, 240 a minute per account, three at once on the gateway, so it cannot take the database pool. A seat changes at most 512 settings and four more for each event of the game, 5,000 in all, since each is a line in a record that is kept. An address makes 30 guests a day, which at 30 days a guest cannot reach the guest cap alone. A guest's `lang` is a tag of at most 16 bytes or nothing. A report carries a record of at most 8 MiB, and only so many reports are in memory at once. The lobby's chat takes 20 messages a second from everybody together, a client has 10 seconds to read a social frame, and a request says presence at most five times a second. Limits count an IPv6 address by its /64 and need `BAYLEE_TRUSTED_PROXIES` behind a proxy: without it every client counts as this machine, which the per-address bounds leave out.
- The decision clocks run in the engine (`EngineRunner::clocks`, `crates/baylee-engine-runner/src/lib.rs`), at most one per awaited seat, each anchored to `Session::asked_at(seat)`, a `decision_seq` (questions, not frames), never for a socketless seat, whose frames the engine (not the gateway) drops. For recovery after losing an engine see [gateway updates](overview/gateway-update.md).
- Nothing runs before the curtain: the table opens (`Curtain`, sent last in its batch) when every human seat has sent `SeatReady` or `CURTAIN_SECS` after `GameSetup`; until then attaches get `GameStatic` and their view, no question, no clock, no AI move, and early actions are dropped. Every clock is anchored at curtain-up. Deploy the engine-server before clients. `docs/protocol.md` §"The curtain: prepare together, enter together (#256)".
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
