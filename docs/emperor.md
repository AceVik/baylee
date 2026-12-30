# Emperor

The ring uses permanent seat numbers. Clockwise it is 0, 1, 2, 3, 4, 5.
The two rows face one another.

| Left | Centre | Right |
| --- | --- | --- |
| General 5 | Emperor 4 | General 3 |
| General 0 | Emperor 1 | General 2 |

The separate life totals, turns and priority order are ordinary multiplayer
ones. The game stream picks one of the emperors to start. The influence
of a general extends one place in either direction and that of an emperor
two. Count living seats once when a turn starts, including an extra turn.
A player leaving during the turn cannot bring another player into reach.
For combat, find today's adjacent enemies, then intersect with that frozen
reach. When both flanks are open the attacking player chooses one defender
before priority in the beginning of combat step.

Deployment is a granted activated ability. A ready creature taps to give a
target teammate control of it. The timing, cost, target and source version
go through the normal activation and resolution paths. The original owner
still owns the card. The grant's identity is `DEPLOY_CREATURE`.

## Card inventory

[The table](../crates/baylee-engine/src/emperor/inventory.rs) is also the
code used at admission. Its five columns are `Effect`, `Trigger`,
`ReplacementRule`, `Condition` and `Modifier`. A row is a variant in one
column. Each group gives the route taken by all its rows. The compiler
requires an entry for a new variant and rejects overlaps. The inventory
tests check each column for duplicates and ordering. They compare every
row to the independent list of exercised families in `tested_route`.
A family with no behaviour test must remain closed. The registry test
walks the nested definitions on each printed card, including the back
face. One refused part rejects the card before any shuffle or request
for priority. Only the player supplying a private deck may be told its
offending card. A host checking someone else's deck receives a general
refusal.

| Route | What limits the operation | Behaviour test under `engine/team_tests/emperor` |
| --- | --- | --- |
| Local | The controller or the source alone. No table enumeration. | `families` checks the local conditions, draws and life gain. The full games activate lands. |
| Targets | Object and player options, activation, selection and revalidation | `choices` casts Giant Growth, Lightning Bolt, Murder, Swords to Plowshares and Unsummon. `combat` deploys a creature. |
| Players | `eval::players` and `players_of` intersect the eligible seats. Compare extremes inside that set. | `scope::cr801_10_and_11_count_and_affect_only_within_reach` |
| Battlefield | The controller of the ability must reach the object. Private zones use the owner. A battle also has its protector. | `scope` covers counts, predicates and destruction |
| Event | Match the event from the trigger controller's seat, using the departure snapshot for a trigger that looks back | `families::all_admitted_trigger_events_have_a_range_check` and Soul Warden in `scope` |
| Layer | Recheck the affected object when projecting characteristics | `scope::cr801_11_continuous_effects_and_replacements` |
| Replacement | Check affected entries, graveyard destinations and counter recipients at the replacement | `families` checks the entry and graveyard cases. `scope` checks counters. |
| Shield | Check the specified source or recipient. Without either specification check both. | `scope::cr801_13_unspecified_shield_requires_both_ends_in_reach` |
| Result | Apply the result to the affected opponents or to the union of the participants' ranges | `results` |
| Refuse | No verified route for the whole family. Reject at setup. | `scope::setup_names_an_unverified_card` and `emperor::tests` |

An entry is necessary but does not by itself admit a card. The surrounding
ability, cost, filter, amount, targets and all the other parts must also
pass [the admission check](../crates/baylee-engine/src/emperor.rs).
When opening a family, exercise the near and far cases in the behaviour
test for its route. If it asks another player to act, check reach from both
chairs. Never use a hidden hand to decide whether to pause.

The deck check includes sideboards, commanders, prescribed hands and
starting permanents. Check every deck in a pool before allowing the draw
to affect whether a table starts. A player choosing a deck sees the first
refused card. The ordinary house deck goes through the same admission
check as any submitted list.

## Results and views

An emperor's loss removes that side in the same departure batch. A win
instruction instead attempts to eliminate opponents in reach. A draw
instruction affects its controller and everyone in reach. For a mandatory
loop use the union of the involved controllers' ranges on the confirming
traversal. An emperor drawing takes the team out as a draw. With this
formation a live general always reaches their own emperor, so after such
a draw at most one team remains. Drawn seats have their own public mask
and no loss reason.

The public snapshot carries directed reach, adjacent opponents, the
chosen defender and drawn seats. Ordinary tables have no range data.
The room requires six seats and the Comprehensive Rules draw policy.
Five basic lands are compatible. Planechase is unavailable pending checks
of the command-zone exception in CR 801.18.

Rules reference — Comprehensive Rules of 6 November 2026, 104.2c,
108.4a, 302.6, 506.2a, 508, 800.4, 801, 804 and 809.
