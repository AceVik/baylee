# Planechase

Planechase is a **mode** of a table, a switch beside the game type, and so are
"five basic lands in play" and "same deck" ([protocol](protocol.md) §"Table
modes"). It is played
with one planar deck for the whole table (CR 901.15).

The modes work together or separately, including in Two-Headed Giant,
Star and Traitor. [The engine rules](engine-internals.md#traitor) explain
who counts as an opponent and what the truce protects.

| Piece | Where |
| --- | --- |
| What the host switched | `RoomSetup::modes` (`TableModes`) |
| What the game plays, and its record says | `HouseRules::modes`, `HouseRules::planar_deck` |
| The deck, the plane that is up, its controller, the rolls of this turn | `GameState::planar` (`baylee-engine/src/planar.rs`), `None` without the mode |
| Rolling the die | the offer `GrantedActionKind::RollPlanarDie` under `GrantedActionId::PLANAR_ROLL`, taken with `PlayerAction::TakeGrantedAction` |
| What planes print | `Trigger::ChaosEnsues`, `Trigger::PlaneswalkedTo`, `Trigger::PlaneswalkedAway`, `Effect::Planeswalk`, `Effect::ChaosOfRevealedPlanes`, `Duration::UntilPlaneswalk`, `Modifier::GrantsUnearthManaCost` |
| What the table is told | `LogEvent::PlanarDieRolled`, `LogEvent::Planeswalked` (view 119) |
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

## Where a table departs from the rules

Accepted for the first release:

- **The planar deck may be smaller than forty cards** (CR 901.15a). Only planes
  that play every printed line are in it, at every table size. It cycles, so it
  cannot run out.
- **In Two-Headed Giant "you" on a plane is one head.** CR 901.12c applies such
  an ability to both members of the planar controller's team. Who may roll and
  what a static ability says follow that; a triggered ability is controlled by
  one head and speaks of that head ([fault 99](observed-faults.md)).
