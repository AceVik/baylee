# Testing Adventure with a local gateway

[Documentation](../../README.md) › [End-to-end tests](../e2e.md)

**What this is.** A guest's journey through a private realm.
**For** developers testing travel, quests and multiplayer encounters.

**In short.** Start the stack without a client. Run the Adventure example
against its gateway, then stop the stack. Check the pictures and logs
under `target/world-preview`.

## A guest's first Adventure

Finish building this stack and its test client before running the full
desktop gate in the same checkout. Both use `target/gate`. The stack
builds the Tower engine last, replacing the executable that the gate's
engine tests launch. A separate `--state-dir` only isolates the running
services. Once the stack is ready it uses staged copies of its engines.

Start a private stack with the default Sonnenhain content. In the first
terminal run

```bash
BAYLEE_TERMS_PATH=off cargo dev stack up --world --gate-profile --no-client --gateway-port 28776 --state-dir target/world-stack
```

After `STACK_READY`, run these in a second terminal at the same checkout.

```bash
BAYLEE_BUILD_STAMP=none cargo build --profile gate -p baylee-client --features dev-control
BAYLEE_BUILD_STAMP=none cargo run --profile gate -p baylee-client-e2e --example adventure -- 28776
cargo dev stack down --state-dir target/world-stack
```

Stop the stack with the last command even if the driver failed. The driver
accepts a numeric port on `127.0.0.1` and verifies that the local guest
gateway has no terms to accept and its realm is online. It uses a fresh,
silent German client at 1920 × 1080. `BAYLEE_E2E_MONITOR` chooses the
display. For a smaller window, place `--laptop` (1440 × 900) or
`--small` (1280 × 720) directly after the port and before any scenario.
`BAYLEE_E2E_CLIENT` can supply another matching dev-control build.

For a quick solo check of the atlas and talent tree, run both sizes
against the same guest stack before shutting it down.

```bash
BAYLEE_BUILD_STAMP=none cargo run --profile gate -p baylee-client-e2e --example adventure -- 28776 --small --talents
BAYLEE_BUILD_STAMP=none cargo run --profile gate -p baylee-client-e2e --example adventure -- 28776 --talents
```

The hero stays in Sonnenhain. In the local build preview, the driver
plans the Archmage and Immortal paths and activates Second Chance for
the starter deck.
It captures the town map, all six talent branches, the Foresight tooltip
and the learned talents filter with the active talent. It discards the
preview and verifies the starting hero is unchanged. The two runs write
separate directories under `target/world-preview`.

Append `--portraits` after the port to inspect both haircut catalogues,
the seven playable ancestries with their homelands, apparent age, face
sculpting and beard changes. The test enters the realm and compares the
returned character with the final preview. It captures the Catfolk muzzle
and ears up close and the town at normal and extended zoom.

Append `--frontier` for the trade roads, for example
`cargo run --profile gate -p baylee-client-e2e --example adventure -- 28776 --small --frontier`.
A fresh level-one hero takes the east road through Amberfields, turns
north for Reedfen and visits Embercrest and both districts of Starhaven.
The driver selects the routes by their
visible map captions and checks each arrival at the reciprocal gate.
It photographs the landscape, city streets and wharves. It inspects
the level-ten shaft guard without challenging her, checks the armourer's
stock and opens the auction house at the docks. The hero
returns through the orchards to Sonnenhain with the same level, XP,
life, gold, inventory, decks and quest progress.

Use `--highlands` for the longer circuit from Embercrest to Starhaven's
eastern gate. It follows the roads through Frostwood, Sunrift, Moonbloom
and Stormcrown. It photographs the landmarks and maps,
checks the level 30 opponent's name and defeat risk by hovering, then
crosses High Town and returns through Amberfields. The same fresh hero
can complete the circuit without a fight or quest.

To check the eight outdoor environments without opening a desktop window,
run `cargo test --profile gate -p baylee-client-world --lib capture_highland_landscapes -- --ignored --nocapture`.
This GPU test writes 1280 × 720 PNGs to a fresh directory under
`target/world-preview`. It uses local snapshots with the shipped meshes,
weather and camera. It checks readback and rejects blank frames.
Inspect the printed directory for framing and lighting. The interactive
driver above covers the HUD, gateway and actual travel.

### What to look for on the route

The driver checks the stack's loopback shortcut, captures the gateway
picker and enters through that shortcut. It clicks the Adventure tile, names
the hero, previews four ancestries, turns the model with the mouse and
checks the appearance and starter the server returns.
It accepts Mira's quest, opens the objective map, verifies the eight-slot
starter pouch, buys a ring and checks
the guild and reputation panel. The buyer lists the ring at a chosen
buyout, withdraws it and verifies the returned item and unchanged purse.
The driver checks the bag tooltip, equips the ring with a right-click,
checks that the higher life cap alone does not heal and opens **C**.
The level 50 preview follows two mastery paths, takes a bridge between
schools, sockets a resonant Heart rune and zooms in. On leaving the
preview, the driver checks that the original hero is unchanged. It rests,
checks the resulting life, reads the personal log, crosses the bridge, collects
Juna's reward, accepts her follow-up in the same conversation and travels
to the forest. Clicking the recall slot brings the hero home and opens a private portal.
The driver photographs it, presses T and checks the exact forest
position, quests, equipment and gold on return. Pointer targets come from the
HUD's focus stops and the camera projections in `/state.adventure`. Server
responses confirm movement, gold, inventory, equipment and quest changes.
On the default route the hero returns to Sol, purchases a spare card
and sells both the spare and the unequipped ring. The driver checks
gold after every step and verifies starter copies remain protected.
Append `--duel` after the port to inspect the neutral forest scout instead. The
driver checks that hovering shows the enemy card without opening a
conversation and starts the duel with one click. It also checks the
ring's bonus life at a real two-seat table, keeps the opening hand and
waits until a loss counts. It concedes through the game menu and checks
the hero's life penalty, unchanged XP and return to the forest.

Use `--roster` to follow two named heroes on the same guest account
and check mouse rotation in the saved roster. Use `--expedition` for
the same checks with a dungeon visit before the hero switch.
The driver drags the height and fullness sliders in opposite directions
for the two heroes. It checks each resulting appearance on arrival and
the first hero's measurements again after rejoining. The first hero
chooses a face, gender and build, walks with held movement keys
and talks to Mira twice. The return greeting must be visible and the
realm must remember one meeting partner. The driver opens the existing
deck builder, checks that unowned, off-colour and banned cards are absent,
and replaces Llanowar Elves with Fyndhorn Elves. It checks that the
incomplete list cannot be saved and the final list has 39 cards plus
its original commander.
It checks the ordinary library is intact, switches decks with the bar
and keyboard, buys Fen's mantle and equips it in the inventory.
With `--expedition` it walks beyond the forest gate to the northern
boundary, crosses on foot with **W** into the vault and
photographs the forge, gallery, cantor and Bellkeeper. It inspects
the Bellkeeper's enemy card without starting a duel.

Back in the hub, the driver creates a second hero with fresh gear and
decks, checks both names on the roster and resumes the first hero in
town or in the vault with the saved deck, equipment and memories.

Use `--party` instead for the two-player run. Leave the local stack free of
other guests in town. Two passive windows with independent profiles warm
up at 1280 × 720 before the characters meet at the fountain. The driver
returns both windows to Full HD for the shared plaza, checks delivery of
a zone message, moves and resizes chat via its grips, opens the nearby player's profile, confirms a friend
addition, sends and accepts a party invitation, checks both party panels
and sends a party message in the other direction. Both sides must see
the group dissolve when the second player leaves.
Each window's captures are in its own `leader` or `friend` directory.
Use `--seal` to extend the party run to a portal click and atlas selection,
a forest rally, a declined invitation,
the visible Duel Seal and the public spectator view while the other client
has a private opening hand.
Each screenshot is checked for size and contrast. The example runs separately
from `cargo dev e2e` because it needs a live Adventure stack.

Each `target/world-preview/run-*` holds the PNGs and client logs. On failure
it can also hold a state reading and a final screenshot. The driver checks
that its client and harness closed, then removes the disposable profile.
