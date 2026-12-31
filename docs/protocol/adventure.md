# The Adventure world socket

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** world relay contract and its version
notes. **For** world, gateway and client developers.

**In short.** The coordinator assigns regions. Workers and players
connect through the gateway. All four roles must agree on the world
version before exchanging commands.

## Adventure relay

This opt-in development service has its own protocol version. It shares the
native player's session and the existing table infrastructure. Each process
dials **out** to the gateway. A worker can sit behind NAT. The gateway holds
one authenticated coordinator connection and never chooses which worker owns
a region. Give access only to trusted operators. Account deletion currently
requires [a separate realm erasure](../privacy.md).

`GET /world/status` expects the regular session bearer, including a guest's
where enabled. It answers `{"version":17,"online":false}` with `no-store`
when the relay is disabled, absent or recovering. `Ready(true)` opens player
admission and `Ready(false)` pauses it. New sessions and connections remain
subject to bans, terms and the ordinary account authorization checks.

All three upgrades require `Authorization: Bearer …` in the HTTP header.
Keep credentials out of URLs and logs. Use WSS outside numeric loopback.
Only the required `version` query field is accepted. A version mismatch
returns 409. Each binary WebSocket message contains one CBOR value in
the [shared wire types](../../crates/baylee-world-protocol/src/lib.rs).
Text messages, invalid envelopes and excess input close the offending
socket.

| Upgrade (GET) and bearer | To gateway → from gateway, input per second and burst |
| --- | --- |
| `/world/realm?version=17` · `BAYLEE_REALM_TOKEN` | `RealmOut` → `GatewayIn` · 4096, 8192 |
| `/world/worker?version=17` · `BAYLEE_WORLD_TOKEN` | `WorkerUp` → `WorkerDown` · 128, 256 |
| `/world/ws?version=17` · player session | `Command` → `Event` · 30, 60 |

- Operator credentials are disjoint, with no default or fallback to an agent
  token. A missing or wrong credential returns 401. A second coordinator gets
  409. A worker needs an attached coordinator, a player needs a ready realm
  (503 while unavailable). Player links count against the 32 sockets per
  account and the 256 per address (429). One relay admits up to 160 player and 16 worker links.
- A fresh UUIDv7 labels each connection. `Join` carries a gateway-derived
  pseudonym and public display name. The gateway attaches the source link
  to every player command and worker update. Neither peer can send an
  outcome or choose its source. Signing out, a ban or expiry closes player
  sockets through the existing session book. A stale reply to a departed
  worker or player is discarded.
- Maximum message size is 4096 bytes for a client command and 262144 bytes
  for other messages, including routing on the coordinator link. Pings go
  out every 10 seconds. A link silent for 30 seconds or a write stalled for
  5 seconds is dropped. Queues hold up to 32 messages and 512 KiB per peer,
  1024 and 8 MiB towards the coordinator. Admission reserves a departure
  slot and its bytes so that a full queue still delivers `Leave` or `Lost`
  on a live coordinator link. Losing the coordinator closes all its links.
  Replacement links start with new identities and an empty routing table.
- Only the coordinator can request `Launch` for one to four live players.
  The gateway gives each admitted player their own `Seat` through their
  authenticated socket. A seat credential never travels over the relay
  or a worker link. A coordinator attempting to send one is disconnected.
  `Launch`, `Duel`, `Watch` and `Reconcile` share a serial queue across
  reconnects. A full queue reports `WatchUnavailable` to a would-be
  spectator and `Active` to the coordinator for other orders, triggering
  a later check. Only a confirmed result can settle a pending encounter.
- The authenticated engine's `GameEnded.final_life` and `GameEnded.eliminated`
  cover both teams in seat order. The life total reported for an eliminated
  seat is zero. Its elimination flag records the rules outcome even if it
  lost at positive life or belonged to the winning team. A scored Adventure
  result requires both vectors to cover exactly the sum of the two reserved
  team sizes, each between one and four. The roster must preserve each
  team's positions. The winners must cover exactly one team in seat order,
  or be empty for a draw. After the final record chunk the gateway stores
  the first team's entries from both vectors
  atomically with the verdict. Live completion and recovery read that same
  verdict. `GatewayIn::Outcome` carries `final_life` and `eliminated` in original
  `Launch.players` order and omits them for pending, aborted or pre-migration
  results. Players and workers have no access to this evidence.
  For `Duel` the two teams each consist of one human. The gateway reports
  the verdict from the challenger's perspective. The coordinator uses the
  practice marker on the reservation to release both participants without
  applying the life vectors to campaign state.
- Both `Launch` and the resulting `Seat` carry the challenged NPC's
  `rival` with its zone and German and English name (64 bytes per language).
  The realm supplies these from the active pack. Each `Launch.reinforcements`
  entry adds a separate enemy from the same zone with its own name, tier
  and opening effects. An empty list produces a single opposing seat.
  The primary NPC sits first on its team, followed by up to three allies
  in the supplied order. The gateway supplies their English names to the
  ordinary roster. `Seat.reinforcements` carries only their display data.
  The Adventure client localizes the names and selects the arena by zone.
  Each enemy matches one traveller's deck size, cycling through the party
  in launch order. Its tier and the traveller's starter determine its deck.
  For `Duel` both character names travel in seat order, each identical in
  both languages and limited to 20 Unicode characters. Each ticket carries
  only the opposing character's name. Both players see it in place of
  the other seat's account label in the Adventure HUD.

### World versions 17 to 14

**World version 17.** Upgrade the gateway, coordinator, workers and client
together. Each region publishes one landing point in
`Snapshot.routes.waypoints`. A missing region has no landing. A present
point must fit its region's bounds. The owner's `rpg.waypoints` is a
16-bit mask in zone order with four reserved high bits. A zero mask is
omitted to preserve old checkpoints and encounter receipts. The home
town and current region are implicit. On recovery a valid private return
also establishes a visit. Only the realm records a discovery.

`Command::Waypoint(Zone)` names a different, discovered region. Outside
towns the realm checks proximity and a clear segment to the local
waypoint. Both workers must be available. The destination point comes
from the loaded world. The same checkpoint records arrival, consumes
the private return and saves discoveries. Roads and party rallies still
have their own checks. A road to a new region needs no prior discovery.
When the crossing lies beyond the compact region and outside interaction
range of the entrance, `Travel` at the signpost fails. The worker must
observe the hero entering the 15 dm crossing radius on foot.

Rank purchases now require the path and available points. Each deck has
six focus and three rune slots at every level. The existing rank, rune,
deck, mastery and focus encodings are unchanged.

**World version 16.** Upgrade all four roles together. The zone order appends
`Frost, Gorge, Bloom, Summit`. Each of the twelve rows in `Snapshot.routes.links`
is a 16-bit mask with four reserved high bits that must be zero. There are
twelve level ranges. The graph and level range rules below still apply.

The presence of the four highlands distinguishes version 4 packages. In
those packages all eight wilderness squares extend from −480 to +480 dm
on each axis. Towns, the vault and all pre-v4 regions retain ±240 dm.
Movement, loot and return destinations must fit their own region. A motion
frame must also fit the currently loaded map before any client actor moves.
Existing saved coordinates are unchanged. Each worker can lease up to
twelve zones. The existing hit distances and walk speeds still apply.

**World version 15.** The stable zone order was
`Town, Forest, Dungeon, Meadow, Fen, Ridge, Capital, Harbor`. Version 3 world
content uses all eight slots. Versions 1 and 2 use the first two or three.
Existing saved zone identifiers keep their meanings.

`Snapshot.routes.links` holds eight bytes, one per region. Bit j in byte i
indicates an exit from i to j. Absent regions have all bits clear. Links
are reciprocal, connected and have no loops. The current row must match
`Snapshot.exits` exactly. `routes.levels` holds eight inclusive low/high
pairs, with (0, 0) for no enemies. Both arrays come from the loaded package.
The map gives no authority to travel or to determine an encounter's reward.

**World version 14.** Upgrade the gateway, coordinator, workers and client
together. `Progress::Talent` adds `Socket(school, rune?)` and `Refund(talent)`.
The realm checks the current deck slot, prerequisites, point and focus
budgets, unique runes, mastery limit and active deck legality before saving.
Refunds also require town. The first 26 rank bytes and existing focus flags
keep their meaning. The six formerly reserved rank bytes carry 48 single-rank
nodes, low bit first. Each deck uses bits 14–31 of its private focus mask
for six three-bit rune choices in school order. Zero means empty. Existing
valid saves have zeroes in these fields and require no rewrite.

### World versions 13 to 7

**World version 13.** Upgrade all peers together. Each side of a private
trade now carries an optional item and an unsigned gold amount in both
`Barter` and `Snapshot.trade`. Character records do not change.

**World version 12.** Deploy all peers together. Public party members
include ancestry and combat status. A regional `Snapshot.arenas` lists
only busy public characters and the visible NPC IDs in their Duel Seal.
No reservation ID, table ID or private game state appears in an arena.
`Watch(character)` requires a visible fight in the same region or a
party member in another region. The coordinator looks up the reservation
and sends `RealmOut::Watch`. Only the gateway issues `Event::Watch`
for a live game. Spectators stay in the world and remain vulnerable.

`Rally(character)` requests a transfer from town to a free party member
in the forest. The coordinator checks capacity, danger and a walkable
landing, consumes the return portal and limits successful uses to one
per character per minute in the running process.

**World version 11.** Upgrade all peers together. An invitation targets
any local member and goes to the receiving leader. Only leaders commit
existing parties. A solo applicant joins the receiving party. For two
pairs the inviting leader keeps the lead. `PartyInvitation` carries a
single-use ID, leader and size. `Answer` echoes the ID and leader, and
the coordinator rechecks both rosters and the four-player limit.

`Friend` edits the current character's private bookmarks. `Friends`
identifies that character and lists up to 100 names, IDs and online flags.
This list grants no account-level permissions. `ChallengePlayer` offers
a private practice match. `AnswerDuel` names the invitation and challenger.
The invitation expires after 30 seconds. A practice reservation settles
without campaign rewards or losses. Chat adds a private whisper audience.
`Follow(character_id)` binds the two sessions in the current region within
20 metres. The realm computes route updates using confirmed positions.
Ordinary worker speed limits, collision checks and lease checks apply.
Direct movement, a region change or losing the target cancels tracking.

**World version 10.** Upgrade all peers together. Private characters gain
an optional `rpg` record. Its absence means level one, full life and no
investments. The realm derives level, budgets, attributes and bonuses from
earned XP, ancestry, gear and the saved build. `Progress` carries a deck
slot and a single change. The realm rejects stale slots, invalid builds and
changes during a ready check or encounter. Rest, refunds and tradition
changes require town. `Consume` identifies a bag slot and the expected
item. The realm determines the recovery and spends the charge atomically.

Enemy previews expose level, risk, XP and opening overrides by NPC id.
The realm supplies per-seat life and bounded opening effects on `Launch`,
including any selected cards from the saved list. These private choices
stay out of public player snapshots. The engine's terminal evidence above
is used once per encounter to settle each participant independently.

The three Expedition lists each carry 215 counts in catalogue order,
including the fixed commander. The first 35 indices retain their old
collection meaning. The remaining 180 represent personal campaign
unlocks. A private launch carries the reserved hero's level and extra-copy
permissions. The gateway checks the entire list, registry metadata and
colour identity before creating a Commander seat. A party can mix sizes.
Each AI opponent mirrors the corresponding seat's deck size. `ExpandDeck`
names an active slot and target size. The realm generates the additions.
An ordinary save cannot change the size or select a different commander.
Old 35-count constructed decks remain readable and are archived during
conversion. Any pending encounter completes first.

**World version 9.** Upgrade all peers together. Appearance adds Foxfolk,
Riverfolk, Stoneborn and Vampire, plus optional apparent age (18–80).
Absent or zero means 30. Omit zero for legacy receipt stability.
Stoneborn is only legal for NPCs. Player creation, character records,
public player snapshots and the roster share the same allowlist.
At this revision ancestry and age had no gameplay effects.

**World version 8.** Upgrade all peers together. Appearance adds an optional
`sculpt` array of 12 signed offsets in −50…50. The order is face width,
jaw width, chin length, cheekbones, eye size, eye spacing, eye tilt, brow
height, nose width, nose length, mouth width and lip fullness. Omit the
all-zero array to preserve historical records. CBOR preserves named fields,
omitted defaults and byte strings. The decoder rejects trailing data and
limits nesting to 48 levels. The desktop requests `application/cbor` from
`/world/status`. Existing HTTP probes receive JSON by default.

**World version 7.** Upgrade all relay peers together. Appearance allows
hair styles 0–9 and faces 0–7. The optional beard index 0–7 is omitted
at zero to preserve the encoding and appearance of existing heroes.
Older clients cannot decode the extra field or validate the expanded ranges.

### World versions 6 and earlier

**World version 6.** Update the gateway, coordinator, workers and clients
together. A private character includes ordered bag slots, additional card
counts, unclaimed drops and an optional return portal. Old receipts omit
these fields. Load a legacy inventory as one copy of each unworn item in
acquisition order. An omitted bag retains the legacy capacity of 32 slots.
New heroes have an explicit eight-slot bag. Capacity is the server-owned
vector length in units of eight, up to six pouches. `MoveItem`
checks source, item, count and destination. `UnequipTo` requires a vacant
slot. `Sell` and `SellCard` require a reachable merchant. The coordinator
derives every price, using the resale value as the minimum purchase price.
Only additional copies can be transferred, and each saved deck must still
fit afterwards. The gateway checks the frozen counts and four-copy limit
for nonbasic cards on launch.
`TownPortal` carries no coordinates. The coordinator chooses both endpoints.

`Market` commands are scoped to the current character in town. `Browse`
returns a private `MarketView` with the latest 100 offers, the character's
own additional offers and unclaimed gold. A listing carries its UUIDv7,
one `Prize`, fixed price and a viewer-relative `mine` flag. `ListGear`
names an exact bag slot and expected item. `ListCard` names a transferable
catalogue copy. The store escrows one copy per listing at 1–9,999 gold
and limits each character to five listings. `Buy` and `Cancel` target
one immutable listing ID. A sale credits the seller's separate balance
even while offline. `Collect` moves the proceeds into the seller's purse.
The client reviews the exact offer and waits for a new projection after
submission. A stale selection cannot automatically buy another listing.

The coordinator freezes the enemy's position and tier in the reservation
alongside the authored reward. A confirmed victory credits gold and worn
bonuses automatically. It saves [personal drops](../play/adventure.md#collecting-loot)
in each winning character's revision, together with the settlement receipt.
The encounter UUID, character UUID and reward slot determine each roll and
drop ID so a retry cannot reroll the prizes. The card pool uses the same
enemy tier and player starter slot as the gateway's house seat. Each
eligible nonbasic copy in that list has equal weight within its pool.

`Character.drops` holds up to 24 private `GroundDrop` records. Each has a
distinct UUIDv7, zone, position in decimetres and either a bag item or a
card catalogue index. `Pickup` carries just the UUID. The coordinator
looks it up on the active hero, checks the same zone, three-metre reach
and an unobstructed path, then grants the reward and removes its ID in one
revision. Success returns `PickedUp`. A stale or foreign ID is
`Unavailable`. An inaccessible position returns `TooFar`. A full bag
(`BagFull`) or a card at the extra-copy limit (`Owned`) leaves the drop
intact. If a pack change removes the region or blocks the saved point,
the coordinator moves the reward to the hero on restoration.

Since version 5 all appearances share two optional signed integers. `height`
is a percentage change from −25 to +25 relative to the chosen ancestry
and build. `fullness` runs from −50 to +50. Zero is omitted and is the
default for older characters and packs. Both are cosmetic. Interaction
reach, movement speed and collision footprints are independent of them.

Since version 4 each `Npc` may have a [costume](../../crates/baylee-world-protocol/src/costume.rs)
with an NPC-only species, seven visible slots, dye and trim. Omitted
fields use the existing appearance, occupation and equipment. An empty
costume is omitted. This field cannot occur on a player or in a creation
command.

### Heroes and the development realm

[Realm content](../play/adventure.md) and the world wire have separate
versions. Neither determines the table's rules revision.

* An empty account receives `Create`. A returning account receives a
  private `Roster` of up to five heroes or resumes its reserved seat.
  `CreateNamed` submits a 2–20 character name, an appearance and a deck
  slot. Every new character requires a name unique within its owner's
  roster, including the first character. The realm rejects the old
  unnamed `Create` command. Previously saved unnamed heroes retain a
  display name derived from the account and remain selectable.
  `Select` is scoped to the authenticated roster. Changing heroes
  requires returning to the lobby. Chat keeps the signed account identity.
* `Actor.equipped` and `Npc.equipped` hold just the visible pieces. Each
  slot contributes once. Equipping another item in that slot replaces it.
  `UseDeck` and `SaveDeck` select one of three decks outside a challenge.
  Nonempty counts are indexed by the Adventure catalogue and validated
  against the character's own collection. Empty counts restore that starter.
* `Steer(Point)` is a heading scaled to 100. Its squared length is
  9801–10201, or zero to stop. Steering and click destinations supersede
  one another. A heading expires after three ticks without a refresh.
  Both use the same swept collision geometry. Movement to an exit's edge
  may change zones. `Travel` is available at compact entrances only.
* The snapshot carries exits, public collision footprints, a bounded list
  of local model instances, and the region of the current objective.
  Out-of-region actors, unavailable enemies and unrevealed personal story
  steps are omitted. Only the interlocutor receives `Dialogue`, `Reunion`
  or `Greeting`. The first two open the conversation. A `Greeting` updates
  the plain-text line for the current speaker only. A successful handover
  leaves the conversation open and advances the quest in the next snapshot.
  The client releases the speaker with `EndDialogue(id)` on close.

### Movement and encounters

**Walking speed.** The base movement budget is five decimetres per tick.
The realm derives a bonus of up to 20% from character progression and
sends it in `WorkerDown::Enter`. The worker carries fractional bonuses
between walking ticks, with a maximum step of six decimetres. A change
to an active traveller sends `WalkSpeed` in the same assignment without
resetting their route. The realm uses the previous speed bound until
the worker acknowledges the revision with `WalkSpeedApplied` on its
ordered link. Only one speed change is pending per traveller.

**NPC movement and encounters.** An omitted `Npc.disposition` means
`Neutral`. Only an `Enemy` accepts `Aggressive`. A client sends `Talk(id)`
to a friendly resident and `Challenge(id)` directly to an enemy. Hover
needs no command. A speaker pauses until the last listener closes, leaves
range, disconnects or enters a ready check or duel. A close for a
different resident cannot cancel the current conversation.

For each assignment the coordinator sends `WorkerDown::Orders {zone,
epoch, orders}` when the set changes. This replaces all previous orders
for that generation. Each resident receives at most one `Hold(id)` or
`Pursue {enemy, target}` with a public character ID. A new assignment
starts with no orders. The worker suspends a patrol during a hold, pursues
at up to five decimetres per tick and returns to the interrupted patrol
at up to two. The worker only reports positions through `Frame`.

The coordinator chooses a visible target from accepted positions. The
base acquisition radius is four metres, and the base separation limit
during pursuit is 7.5 metres. The target's aggro reduction cuts both
radii by up to 25%. Losing sight or passing 9.5 metres from the patrol
departure also breaks pursuit. Within 1.4 metres the coordinator initiates
a challenge for a gathered party or reserves a solo encounter for the
exposed player. Settled players receive 12 seconds of protection from
automatic encounters.

**Guilds.** `Guild(Found(name))` signs the selected hero into a new guild.
The name follows the character rules with a minimum of three characters
and a realm-wide lowercase uniqueness key. Only the longest-serving member
can send `Guild(Invite(character))`. The hero must be active in the same
region. A session can receive one pending invitation and issue up to five.
The recipient answers `Guild(Answer {invitation, accept})` with that exact
UUIDv7. A reply is single-use, expires after 60 seconds and cannot survive
either session or a change of keeper. At most 24 heroes can join.
`Guild(Leave(guild))` relinquishes only that membership. The next oldest
member succeeds automatically. `Event::Guild` addresses a single character
and carries either a private directory with online status, an invitation
or an empty membership, plus an optional response.

**Adventure chat.** A player sends `Chat {channel, text}` for `Zone`,
`Party`, `Guild` or `Whisper(character_id)`. A message is a single trimmed
line of 1–240 Unicode scalars.
The gateway keeps the text while asking the coordinator for the current
recipients of a single-use request. The coordinator receives the channel
and connection identifier. It resolves the speaker's public character and
the active sessions in the same zone, party or guild. For a whisper it
resolves only the sender and the named online, non-battling character in
the realm, including across regions. The gateway applies blocks and
supplies the authenticated display name and tag. For private messages it
checks blocks in both directions. The recipient's friends-only preference
requires a gateway friendship. The default admits other active characters
in the realm. The successful sender echo keeps the original destination.
Only players receive `Event::Chat`. The client checks public senders against
the relevant roster and accepts whispers addressed to the local character.
See [privacy](../privacy.md#adventure-development-realm) for retention.

**Party challenges.** Any party member can initiate a challenge or draw
an ambush. Nearby available allies receive a passive `Snapshot.proposal`
with `{id, enemy, initiator, seconds}`. Each replies to that exact UUIDv7
using `Ready {check, accept}`. The initiator is committed from the start.
A refusal or silence opts only that player out. When all answers arrive
or 12 seconds elapse, the coordinator checks eligibility again and places
the joining allies near the initiator. Each enemy in the encounter is
reserved exactly once. Available authored escorts take priority, followed
by eligible defenders sorted by distance and ID.

**Direct trades.** `Barter {with, give, receive}` names another
hero's public character ID. Each side is a `TradeSide` with an optional
loose item and a `u32` gold amount. The proposer must offer something.
An empty requested side makes a gift. Gold can move in either direction
but only one side may pay. Neither side may include a card or repeat
the other side's item. Both players must be in the same zone and free
of a pending or active challenge. Each may
take part in one offer at a time. Only these two sessions see
`Snapshot.trade` with `{id, other, give, receive, outgoing}`. The viewer
always gives `give` and gets `receive`. The two views reverse these terms
and only the sender sees `outgoing: true`. Making an offer reveals nothing
about the recipient's inventory or balance.

`Respond {offer, accept}` must name that exact single-use offer UUID. Either
party may cancel. Only the recipient may accept. An offer expires after 60
seconds or when either player leaves, changes zones or enters combat,
a challenge is proposed, or the sender can no longer make
the proposed exchange. On acceptance the coordinator rechecks both inventories
and balances. Each side must have the promised gold and loose item, if any,
and room for what they receive. Insufficient funds, a balance overflow
or a duplicate non-stackable item invalidate the entire trade. The store
checks the exact checkpoints under lock and commits both changes in one
transaction. Both players receive `Notice::Exchanged` after success.

Set `RUST_LOG=baylee_gateway::world=debug` on the gateway for link admission,
readiness, frame refusal, timeouts and encounter diagnostics. Keep raw traffic,
authorization headers and private seat messages out of logs.
