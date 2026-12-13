# Adventure

Adventure is an opt-in mode of the Baylee desktop client. A gateway serves
one shared development realm. The realm owns one character per identity.
Classic decks, ranked play, Tower accounts and Adventure progress stay
separate. A player enters from [Play](client-lobby.md#adventure) after
selecting a gateway and signing in.

## Walk through Sonnenhain

1. From the repository root run `cargo dev stack up --world`. This starts
   the local PostgreSQL 18 instance, gateway, game services, coordinator,
   two workers and the interactive desktop client. Wait for `STACK_READY`.
   Use `cargo dev stack client` for another player. Pick distinct guests.
2. Open **Adventure**. Choose a Human, Catfolk, Elf or Dwarf, adjust the hair,
   colours and eyes, and choose one of the three starter decks. A new
   traveller has 12 gold and starts beside the town fountain.
3. Click the ground to walk, hold to steer and scroll to zoom. Talk to
   Mira, visit Fen and Sol before the bridge, and equip a purchase in the
   inventory. Cross the bridge to Juna, turn in the first quest, accept
   the hunt and take the gate to Whisperwood. NPCs and exits need to be
   within three metres for the server to accept an interaction.
4. Invite a player in the same area through the party panel. Invitations
   expire after a minute. A party member can offer another member one
   unequipped item for one missing item. Review the terms before accepting.
   Neither inventory changes until both sides agree. A party can split
   across zones but must gather around the same enemy to fight.
5. The leader challenges an enemy. Everyone else has 30 seconds to agree.
   A solo player can challenge directly. The existing table takes over.
   Return to town after a victory on Juna's quest and speak to Mira for
   gold and an extra copy of a card specific to the starter.
6. Close the clients and run `cargo dev stack down`. The development stack
   discards its temporary databases. Use a dedicated persistent realm
   database for a lasting development world.

Read [local commands](dev/commands.md#running) for backend-only runs,
non-default ports, a custom state directory and Central integration.

### Finding your way

The minimap follows the player. Open the region map with **M** to check
the current quest destination. If the destination is in the other region,
head for the gate. Use **J** for the journal, **I** for your character and
equipment, and **P** for your party. The server confirms a purchase before
an item appears in your bag. A ring, a charm and a pair of boots each grant
one extra starting life when equipped. Ancestry is cosmetic.

Select **Zone** or **Party** in the chat panel. Press **Enter** to write
and again to send. **Escape** dismisses the input and keeps the draft.
Scroll with the wheel or **Page Up** and **Page Down**. Use **Latest** to
follow new messages. Zone chat reaches
travellers in your region. Party chat can cross the gate. The **Log** tab
tracks personal events such as purchases, equipment changes and quest
rewards. Chat and log history last only for this visit.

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
* **Content.** [The JSON pack](../crates/baylee-world-engine/content/sonnenhain.json)
  holds both maps' collision data, 19 inhabitants, patrols, merchants,
  enemies, bilingual dialogue, voice cues and 11 ordered quests. Read
  the [authoring guide](../crates/baylee-world-engine/README.md) to add
  encounters or quest steps. Keep the same pack digest on all hosts.

## Transactions and failure modes

The [realm store](../crates/baylee-realm-store/README.md) saves character
revisions in its own PostgreSQL database. The coordinator schedules movement
checkpoints every five seconds, with a bounded batch per tick. Position is
also saved with edits, on normal departure and before a reservation. Hard
failure can roll movement back to the last durable checkpoint. Offers,
uncompleted walks, parties and invitations are transient.

A trade binds a fresh offer ID to two sessions, direction and items for 60
seconds. Only the recipient can accept. An old answer cannot apply to a new
offer. The coordinator checks consent and party state, then the store locks
both rows in owner order, compares exact checkpoints, rejects duplicates,
equipped items and reservations, and writes both revisions in one transaction.

A challenge freezes one to four exact character snapshots under a new
encounter ID. The gateway correlates that ID with one private game. Each
traveller faces one house seat. Adventurers start with 12 life and gain
one per equipped slot. Opponents start with 8, 10 or 13 depending on tier.
Victory pays each participant six gold and advances an active victory
objective. Turn-in rewards are separate. Defeat, draw and technical abort
pay nothing. A client cannot submit a result.

After a lost acknowledgement the coordinator reads pending reservations
and asks the gateway about the same encounter. Settlement writes the whole
team and a receipt together, including for disconnected players. A missing
seat can be reclaimed through the normal lobby. An interrupted table with
no recoverable result after a gateway restart is void. An uncertain database
write tears down the coordinator link so recovery reads committed state
before accepting further commands.

## Diagnose and exercise

* No Adventure entry? Check `cargo dev stack status`, then the gateway's
  `/health` world readiness and connected worker count. Discovery needs
  an authenticated account and both zones assigned. Check for a second
  coordinator, a missing role credential or a content digest mismatch.
* Enable `BAYLEE_REALM_LOG=debug` and `BAYLEE_WORLD_LOG=debug` before
  starting the stack. Compare lease generations and encounter IDs in the
  service logs under the chosen state directory. Keep session, seat and
  role credentials out of logs. For a separate host use the
  [worker runbook](../crates/baylee-world-server/README.md).
* Against a disposable local guest stack, run
  `cargo run -p baylee-realm --example world_smoke -- --port 28766 --wait-for-failover`.
  Use the actual gateway port. At the prompt run
  `cargo dev stack fail-worker --slot 1` in another terminal. The test
  uses two guest accounts and checks presence, movement, party state,
  shopping, private seats, a game result and reloaded progress. Use
  `--players 4 --trade --chat` to check a gear swap, chat across the gate
  and all eight seats with social features enabled,
  `--concede` to exercise a defeat or `--exploration-only` to skip the table.
  The [desktop check](dev/e2e.md#a-guests-first-adventure) separately drives
  the actual client and takes screenshots.

## Current limits

This is a trusted development installation. Workers share a role secret
and can influence movement. Admit only known operators. A host with room
for both zones can take over a failed worker's zone at the last accepted
positions. If capacity runs out, that zone pauses. The coordinator,
gateway and database are still single points of availability. The
protocol caps each zone at 64 players. Capacity under load is unmeasured.
There is no federation between independent gateways or subdivision of
one crowded zone.

The initial campaign has a fixed starter and one card upgrade per
character. General card trading and deck construction from a collection
require further work. New asset types need client support.
World text and recorded dialogue currently use German and English.
Account and guest erasure still need a separate
[operator procedure](privacy.md#adventure-development-realm). Keep this
mode off on public deployments pending reliable deletion propagation,
operator provisioning and load testing.
