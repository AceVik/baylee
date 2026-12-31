# Planechase

[Documentation](../README.md) › [Ways to play](README.md)

**What this is.** How Planechase works with other table settings.
**For** players setting up a game and developers working on planes.

**In short.** The whole table shares one planar deck (CR 901.15).
Planechase is a [table mode](../protocol/rooms.md#table-modes) you can
switch on alongside the game type, like five basic lands in play and Same Deck.

Planechase, five lands and Same Deck work together or separately in a
duel, free-for-all, teams, Two-Headed Giant, Star, Traitor,
[Hidden Teams](../engine-internals.md#hidden-teams) and
[Emperor](emperor.md) with wide range.
Each plane uses the current opponents. A face-down team remains opposed
to every other seat. [Traitor](../engine-internals.md#traitor) has its own truce.

| Piece | Where |
| --- | --- |
| What the host switched | `RoomSetup::modes` (`TableModes`) |
| What the game plays, and its record says | `HouseRules::modes`, `HouseRules::planar_deck` |
| The deck, the plane that is up, its controller, the rolls of this turn | `GameState::planar` (`baylee-engine/src/planar.rs`), `None` without the mode |
| Rolling the die | the offer `GrantedActionKind::RollPlanarDie` under `GrantedActionId::PLANAR_ROLL`, taken with `PlayerAction::TakeGrantedAction` |
| What planes print | `Trigger::ChaosEnsues`, `Trigger::PlaneswalkedTo`, `Trigger::PlaneswalkedAway`, `Effect::Planeswalk`, `Effect::ChaosOfRevealedPlanes`, `Duration::UntilPlaneswalk`, `Modifier::GrantsUnearthManaCost` |
| What the table is told | `LogEvent::PlanarDieRolled`, `LogEvent::Planeswalked` (view 119), the public count `remaining` (view 121) |
| The first engine that plays it | `TABLE_MODES_LINK` (engine link 5) |
| Whether a host may switch it on | `TableModes::supported()`: the gateway names it in `GET /info` and the Create-table page offers no other. The mode that plays goes in there, and nowhere else |

The plane itself needs no field of its own: it is an object in the command zone
of the planar controller, who counts as its owner (CR 311.2, CR 901.15b). The
order of the planar deck is hidden from everybody: it is in no view, log line
or fork, and the list in the preset is sorted.

A game without the mode has no planar state, writes no byte about it and hashes
as it did, so no rules revision is spent.

A development harness deals a planar deck with `decks::deal_named` and
`DevZone::Plane`: one name alone is the plane the game starts on.

## What the players see

The shared deck contains planes only. The dealer takes every fully
implemented plane, so the deck can be smaller than the media catalog.
Ranked duels do not offer table modes. The plane beside the arrangement
menu names its controller. Open it for the landscape card, rules, number
of face-down cards left and last three rolls. The die beside it, the
button in the sheet and Shift+J all use the current seat's offer. Each
head on a shared turn has its own cost. The colour and name on the throw
belong to the roller, who can differ from the controller.

A watcher sees the same results. Only a live roll throws the
[die](../client/dice.md#dice-and-coins-on-the-table). A replay seek
restores the history and cuts to the world at that position. The client
requests the [signed
still](../dev/media.md#client-contract-for-the-first-rollout) when the
plane comes face up. While it loads the table remains playable. A
planeswalk waits for both the still and the result on the die. A failed
film leaves the still, a failed still the ordinary glass. The sheet can use
the still while the card print is missing.

## Where a table departs from the rules

Accepted for the first release:

- **The planar deck may be smaller than forty cards** (CR 901.15a). Only planes
  that play every printed line are in it, at every table size. It cycles, so it
  cannot run out.
- **In Two-Headed Giant "you" on a plane is one head.** CR 901.12c applies such
  an ability to both members of the planar controller's team. Who may roll and
  what a static ability says follow that; a triggered ability is controlled by
  one head and speaks of that head ([fault 99](../dev/observed-faults.md)).
