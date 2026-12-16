# Adventure

Adventure is an opt-in mode of the Baylee desktop client. A gateway serves
one shared development realm. Up to five named characters share an owner.
Only one of them can be in the world at a time.
Classic decks, ranked play, Tower accounts and Adventure progress stay
separate. A player enters from [Play](client-lobby.md#adventure) after
selecting a gateway and signing in.

## Walk through Sonnenhain

1. From the repository root run `cargo dev stack up --world`. This starts
   the local PostgreSQL 18 instance, gateway, game services, coordinator,
   two workers and the interactive desktop client. Wait for `STACK_READY`.
   Use `cargo dev stack client` for another player. Pick distinct guests.
2. Open **Adventure**. Choose a Human, Catfolk, Elf or Dwarf, name the
   character, adjust the face, build, gender, hair, beard, colours and eyes,
   and choose one of three decks. Enter a name of 2–20 characters below
   the preview for each new hero. Names must be unique within your roster.
   Drag horizontally on the preview to turn the model in both creation
   and selection. Zoom cycles through the whole outfit, upper body and
   face. The rotation and zoom buttons also work by keyboard. Each gender
   has ten haircuts. Masculine humans, elves and dwarves can also change
   their facial hair. The default retains each ancestry's original look.
   Return to the lobby and reopen Adventure to switch or add a hero. A new
   traveller has 12 gold and starts beside the town fountain.
3. Use **WASD** or click the ground to walk, hold to steer and scroll to zoom. Talk to
   Mira, visit Fen and Sol before the bridge, and equip a purchase in the
   inventory. Cross the bridge to Juna, turn in the first quest, accept
   the hunt and take the gate to Whisperwood. Walk through to the far edge
   of a marked path to transfer on foot. An NPC must be within three
   metres and reachable without crossing a barrier. A speaker pauses
   their patrol while you talk. Close the dialogue or walk away to let
   them continue.
4. Invite a player in the same area through the party panel. Invitations
   expire after a minute. A party member can offer another member one
   unequipped item for one missing item. Review the terms before accepting.
   Neither inventory changes until both sides agree. A party can split
   across zones but must gather around the same enemy to fight together.
5. Hover over an enemy to see its details in the lower right. A yellow
   enemy waits for a challenge. Click once to approach and start the duel.
   A red enemy pursues you on sight and forces a duel at close range. Try
   the western side of Whisperwood to meet the Moss runner. Party leaders
   can challenge directly for a gathered group. Everyone else has 30
   seconds to agree. A red enemy also triggers that check for a gathered
   party. An isolated member caught by an enemy fights alone. Returning
   from the table gives you 12 seconds to get clear of pursuing enemies.
   After a victory, [collect your drops](#collecting-loot) at the site
   of the fight. Return to town after Juna's hunt and speak to Mira for
   gold and a signature card. The trail north through Whisperwood leads
   to the Echo Vault. Follow the braziers through four halls to find the
   Bellkeeper. The dungeon is shared with the other players in this realm.
6. Close the clients and run `cargo dev stack down`. The development stack
   discards its temporary databases. Use a dedicated persistent realm
   database for a lasting development world.

Read [local commands](dev/commands.md#running) for backend-only runs,
non-default ports, a custom state directory and Central integration.

### Finding your way

The minimap follows the player. Open the region map with **M** to check
the current quest destination. If the destination is in the other region,
head for the gate. Use **J** for the journal, **I** for your character and
equipment, and **P** for your party. Each hero has 32 bag slots. Drag to
move, merge or swap items. Hold **Shift** while dragging to split a stack.
Materials stack up to 99. Gear takes one slot
per piece. Right-click a piece to put it on or take it off, or drag it to
the matching slot. Switching gear puts the previous piece in the vacated
bag slot even with a full bag. Other players see the change.

Outside town, press **T** to return to the fountain in Sonnenhain. A golden
portal remembers your exact departure point. Click it to walk back to the
portal and return, or press **T** again beside it. Only your hero can use
this portal. Using it or leaving town by a regular exit closes it.

Head, shoulders, neck, ring and feet each accept one item. The 28 pieces
give up to two starting life and four extra gold on victory per piece,
with a combined life bonus capped at seven. Hover for details. White,
blue, gold, orange and violet indicate normal, magic, rare, legendary
and mythic quality. Ancestry, gender and build are cosmetic.

Visit a merchant to buy gear and materials, or visit Sol for selected
cards. Merchants also pay for unworn items and extra cards. A card goes
straight into the collection. Starter and progression copies stay with
the hero. A sale must leave enough copies for each of the three saved
lists. The same copies may be used in several lists.

Use **1**, **2** or **3** to switch decks. **B** opens Baylee's usual deck
builder for the active slot. Search and inspect cards there, then save
the 60–80 card main list and return to the same hero. A hero
can build with the three supplied lists and their own rewards. Counts are
checked by the realm and checked again at table creation. Classic collections
and decks are separate. The first three wins add copies to the pool.
Saving the original card counts restores the starter and its future signature upgrade.

In Sonnenhain, press **H** or open the **Auction House** from your inventory.
**Listings** shows other characters’ fixed-price offers. Choose an offer
and confirm the price to buy. **Sell** lists a single item from a bag slot
or a spare card that your saved decks can do without. Set a price of
1–9,999 gold using the step buttons. Confirming places the copy in the
Auction House until it sells or you withdraw it from **My listings**.
Each character can offer up to five copies at once. Sales work while you
are offline. Use **Refresh** to see new offers and **Collect gold** to
transfer your proceeds to your purse. Keep space to receive your purchase
or reclaim an unsold item.

Open **Guild** with **G**. Choose a unique name of 3–20 characters
starting with a letter. As keeper, invite heroes in your region from this
sheet. An invitation lasts one minute. Each hero can belong to one guild
of up to 24 heroes. The sheet shows members even when they are offline.
Leaving takes two presses. The longest-serving remaining member becomes
keeper. When the last member leaves, the name becomes available again.

The same sheet shows your standing with Sonnenhain and the Rangers.
Sonnenhain counts completed quests and the Rangers count victories. Each
faction awards a rank at 2, 5 and 10. Every rank saves 3% at NPC merchants,
up to 18% in total. Prices round to whole gold and never fall below the
resale value. You keep your reputation when you change guilds.

Select **Zone**, **Party** or **Guild** in the chat panel. Press **Enter** to write
and again to send. **Escape** dismisses the input and keeps the draft.
Scroll with the wheel or **Page Up** and **Page Down**. Use **Latest** to
follow new messages. Zone chat reaches
travellers in your region. Party and guild chat cross the gate. The **Log** tab
tracks personal events such as purchases, equipment changes and quest
rewards. Chat and log history last only for this visit.

### Collecting loot

Gold goes straight to each winner, including the bonus from any gear
they wore into battle. Look for glowing rings near the defeated enemy.
Only your hero sees these rewards. Hover over a floating item or card to
inspect it. Click once to approach and pick it up. Gear and materials go
into the bag. Cards join your Adventure collection and can be used in any
of your three deck slots. The **Log** shows what you collected.

Each enemy can leave its listed equipment if you have no copy on you or
waiting on the ground. A separate roll can add more gear or a material
to sell. Stronger opponents have better odds of rare finds. The card comes
from the deck of the opponent seated against you. The realm skips basic
lands and favours cards you have fewer than four copies of. Once you
have a full playset of each eligible card, you can still find spare copies
to sell. These pickups are independent of signature upgrades and the
rewards for your first three victories.

A full bag leaves the item where you found it. Return after making space,
even if you have left the area or signed out. A hero can have **24 unclaimed
drops across all regions**. At that limit, new equipment and materials pay
their resale value immediately and new cards stop dropping until you
collect something. Existing drops stay yours when the enemy returns.

## Who owns what

```text
desktop client ─────┐                     ┌── existing game host and seats
                    ├── Baylee gateway ───┤
zone workers ───────┘                     └── realm coordinator ── PostgreSQL
```

All three world connections originate at their endpoints and terminate at
the gateway. The coordinator and workers need no inbound public port or
fixed public IP. Only the gateway needs a reachable address and TLS.
See the [versioned routes](protocol.md#adventure-relay) and
[environment](dev/environment.md#adventure-coordinator-and-workers).

* **Gateway.** Authenticates each role, binds commands to a live session
  and forwards bounded messages. Maps the identity to a realm pseudonym.
  It launches ordinary games with private seats and returns the recorded
  result. It never simulates movement, awards gold or decides a winner.
* **Coordinator.** One writer serializes membership, transfer, inventory,
  party and quest decisions. A public actor carries a character ID and
  appearance. Only the owner sees their inventory and progress. Workers
  see just simulation inputs. A reconnect replaces the previous session.
* **Workers.** Run the deterministic 10 Hz movement and patrol logic in
  `baylee-world-engine`. The coordinator assigns whole zones by available
  capacity. A second host can take the forest, additional hosts can wait
  on standby. Each zone accepts frames from one connection and assignment
  generation. Heartbeats renew an eight-second lease every two seconds.
* **Client.** The [desktop integration](client.md) owns input, movement
  interpolation, the world view, sound and the existing duel UI.
  The server supplies a curated snapshot and movement deltas. Only local
  asset identifiers are resolved. See the [art register](../art/baylee/world/README.md).
* **Content.** Cargo compiles the [starter source](../crates/baylee-world-engine/content/sonnenhain.json)
  into a versioned binary `.bayworld` package. The package
  holds three regions, 30 inhabitants, patrols, merchants, modular props,
  enemy drops, bilingual dialogue, voice cues and 15 ordered quests.
  Each character remembers the people they have met. The closing chapter
  adds a [personal three-step story](adventure-stories.md). Read
  the [authoring guide](../crates/baylee-world-engine/README.md) to add
  encounters or quest steps. Keep the same pack digest on all hosts.

## Authoring worlds

The [world editor](../web/world-editor/README.md) runs separately from
the game. Run `cargo run -p baylee-world-editor` and open
[the local editor](http://127.0.0.1:28796/). The default workspace saves
to `target/world-editor/sonnenhain.bayworld`. Keep an exported copy outside
the build directory. Use `--file` for a named project. Its validator uses
the same content loader as the workers and coordinator.

Open **Garderobe** to outfit a resident or select **Charakter bearbeiten**
on an NPC to start with body proportions. Height and fullness use the
same appearance fields as the hero creator. Both adjust the equipped
model and are neutral for existing characters. Choose a figure on the left,
try a full style and adjust individual pieces. Rotate the model or use a
head or chest close-up to check horns, armour and wings. The editor asks
the local Rust process for the same posed mesh used in the desktop
client. Compare with the original, then apply the changes and save the
project. Players can choose humans, catfolk, elves, dwarves, kitsune,
merfolk or vampires. NPCs also have earth elementals, plus
19 body plans and a separate wardrobe. Angels, demons, satyrs and dryads
share the extended face and hair catalogues. Other special heads keep
their own four variants. Cosmetic pieces do not add items
to the merchant, the loot table or a player's inventory.

**Gesicht** in the wardrobe and **Gesicht anpassen** during player creation
adjust twelve landmarks relative to the selected preset. The three groups
cover contour, eyes and brows, and nose and mouth. Adjustments stay with
the character when the hairstyle changes. Use the head view and rotate the
model to check its profile. The native editor restores its preceding zoom
when leaving the controls. The NPC editor also offers per-slider reset
and undo. Apparent age (18–80, default 30) controls facial contours,
wrinkles and greying. Whiskers, fangs and beards follow facial offsets.

Use `cargo run -p baylee-world-editor -- --check --file <project.bayworld>`
before deploying a pack. Set `BAYLEE_WORLD_CONTENT` to its absolute path
for all world services at startup. Saving a project leaves the current
realm alone. A running player can never edit its terrain or payouts.

The client, workers, gateway and coordinator must run world protocol 9
together. All three Adventure sockets use CBOR. Persistent characters,
claims and listings use versioned binary records. Legacy JSON records
remain readable and new writes use binary. Back up the realm before
upgrading. Older services cannot read the new records. Use the same exact
package on all hosts as JSON and binary encodings have different hashes.

## Transactions and failure modes

The [realm store](../crates/baylee-realm-store/README.md) saves character
revisions in its own PostgreSQL database. The coordinator schedules movement
checkpoints every five seconds, with a bounded batch per tick. Position is
also saved with edits, on normal departure and before a reservation. Hard
failure can roll movement back to the last durable checkpoint. Party offers,
uncompleted walks, parties and invitations are transient. Auction House
listings and unclaimed proceeds survive a restart.

A trade binds a fresh offer ID to two sessions, direction and items for 60
seconds. Only the recipient can accept. An old answer cannot apply to a new
offer. The coordinator checks consent and party state, then the store locks
both rows in owner order and compares exact checkpoints. Only loose copies
can be given. A recipient can accept additional materials or new gear. The
store rejects reserved characters and writes both revisions in one transaction.

A challenge freezes one to four exact character snapshots under a new
encounter ID. The gateway correlates that ID with one private game. Each
traveller faces one house seat. Adventurers start with 12 life and gain
at most seven more from gear. Opponents use Novice with 8 life, Sharp
with 10 or Expert with 13 according to tier. Expert is the strongest
[house profile](house-ai.md) that respects hidden information. The arena
reflects the region and opponents carry the challenged NPC's name, with
II through IV for additional seats in a party.

Victory grants each participant the authored gold and any signature upgrade
and saves their [ground drops](#collecting-loot) with the same revision.
The enemy disappears until its database-clock deadline. The Bellkeeper
awards 25 gold, unlocks the signature upgrade, leaves a crown for a hero
who needs one and returns after two minutes. Turn-in rewards are separate.
Defeat, draw and technical abort pay nothing. A client cannot submit a result.

After a lost acknowledgement the coordinator reads pending reservations
and asks the gateway about the same encounter. Settlement writes the whole
team and a receipt together, including for disconnected players. A missing
seat can be reclaimed through the normal lobby. An interrupted table with
no recoverable result after a gateway restart is void. An uncertain database
write tears down the coordinator link so recovery reads committed state
before accepting further commands.

## Diagnose and exercise

* For local Central play, use a single `cargo dev stack up --central
  ../baylee-central --world` and the client it opens. The message
  `Adventure character selection confirmed through the Central session`
  verifies that the local administrator reached the creator or roster through
  the selected gateway. Use the account file printed by this running stack.
  Stopping the development stack removes its disposable account and database.
  A later full start creates a fresh account with a new password.
* No Adventure entry? Compare the address in the lobby's connection menu
  with the port of the stack you started. For a Central session, use
  **Switch gateway** and choose the matching **Adventure** address.
  Add it first if it is missing. Check `cargo dev stack status` with the
  same `--state-dir` as at startup, then the gateway's
  `/health` world readiness and connected worker count. Discovery needs
  an authenticated account and both zones assigned. Check for a second
  coordinator, a missing role credential or a content digest mismatch.
* Enable `BAYLEE_REALM_LOG=debug` and `BAYLEE_WORLD_LOG=debug` before
  starting the stack. Compare lease generations and encounter IDs in the
  service logs under the chosen state directory. Keep session, seat and
  role credentials out of logs. For a separate host use the
  [worker runbook](../crates/baylee-world-server/README.md).
* Against a disposable local guest stack, run
  `cargo run -p baylee-world-smoke -- --port 28766 --wait-for-failover`.
  Use the actual gateway port. At the prompt run
  `cargo dev stack fail-worker --slot 1` in another terminal. The test
  uses two guest accounts and checks presence, movement, party state,
  shopping, private seats, a game result and reloaded progress.
  Add `--market` for cancellation, an offline seller, buyouts and proceeds.
  Add `--ambush` to enter the Moss runner's sight as a group, verify a
  shared challenge without a player request, decline and withdraw.
  Add `--guild` for invitations, reconnects and succession. Both work with
  two guests. Combine them with `--players 4 --trade --chat --dungeon` to
  check a gear swap, chat across the gate, the dungeon route and all eight
  seats with social features enabled. Use `--concede` to exercise a defeat
  or `--exploration-only` to skip the table.
  The [desktop check](dev/e2e.md#a-guests-first-adventure) separately drives
  the actual client and takes screenshots.

## On the production server

The owner had Adventure set up on the official gateway with 0.4.0-beta.o1
(15.12.2026), so it can be seen before it is finished. One host runs it
all, beside the gateway:

* PostgreSQL holds the realm in its own database `baylee_realm`, owned by
  the role `baylee_realm`, reachable only over TLS (`hostssl`, the same
  rules as Tower's). The gateway's database stays separate.
* `/etc/baylee/gateway.env` sets `BAYLEE_REALM_TOKEN` and
  `BAYLEE_WORLD_TOKEN`, two independent random values; the same values
  stand in `/etc/baylee-world/realm.env` and `/etc/baylee-world/worker.env`
  (root `0600`), beside the loopback gateway origin and the realm's
  `DATABASE_URL`.
* `scripts/server/baylee-realm.service` runs the coordinator and
  `scripts/server/baylee-world@.service` the workers `@1` and `@2`, each
  under a dynamic user and with no inbound port. Their binaries
  (`baylee-realm`, `baylee-world-server`, `baylee-realm-erase`) live in
  `/opt/baylee-world/bin`. A `baylee-deploy` of 0.4.2 or later (so from the
  deploy of 0.4.3, the deployer being one deploy late, or earlier where it is
  installed by hand) brings them with every release where the `baylee-realm`
  unit is installed (built with the rest or from the release's server
  package), installs them right after the gateway switched and restarts the coordinator and the
  workers (`docs/deploy-hooks.md` §"Release packages"); the rebuild by hand
  is gone. A world that did not switch says why in the deploy's log and
  never stops the deploy.

Erasure is still the manual procedure in the
[realm store runbook](../crates/baylee-realm-store/README.md#manual-erasure-for-opt-in-development):
a deleted account's characters stay in the realm until an operator runs it.

## Current limits

This is a trusted development installation. Workers share a role secret
and can influence movement. Admit only known operators. A host with room
for both zones can take over a failed worker's zone at the last accepted
positions. If capacity runs out, that zone pauses. The coordinator,
gateway and database are still single points of availability. The
protocol caps each zone at 64 players. Capacity under load is unmeasured.
There is no federation between independent gateways or subdivision of
one crowded zone.

The map uses three fixed region identities with explicit handoffs. Terrain
themes and the original settlement are built into the renderer. The editor
can add modular props and geometry. New mesh types, arbitrary new regions,
instanced dungeons and direct card swaps require further development.
Use the Auction House for player-to-player card sales.
World text and recorded dialogue currently use German and English.
Account and guest erasure still need a separate
[operator procedure](privacy.md#adventure-development-realm). Keep this
mode off on public deployments pending reliable deletion propagation,
operator provisioning and load testing.
