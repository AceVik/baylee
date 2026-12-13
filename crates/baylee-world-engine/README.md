# Adventure content and movement

The [starter package](content/sonnenhain.json) defines Sonnenhain and
Whisperwood. The realm owns progress. The [worker](../baylee-world-server/)
simulates a leased region against the same immutable data. The client
receives the current NPCs, dialogue, appearance, offers and quest through
the gateway.

## Extend a region

1. Copy the version 1 package. In `town.npcs`, duplicate villager 5. Give
   the copy a new globally unique NPC ID, for example 50. Set its `at` to
   `{"x": -44, "z": 74}`, update both translations of `name` and `dialogue`
   and pick a new appearance. Keep `offers` empty.
2. To make this villager roam, add the following object to `town.patrols`.
   The route automatically closes at the NPC's home position.

   ```json
   { "id": 50, "route": [{ "x": -44, "z": 25 }, { "x": -24, "z": 25 }] }
   ```

3. Set `BAYLEE_WORLD_CONTENT` to the edited file. From the repository root,
   run `cargo run -p baylee-world-server -- --check-content`. This validates
   both regions and prints the digest and counts without connecting.
4. Deploy identical bytes to the realm and every worker, set the same
   variable for each process and restart them. The digest includes whitespace.
   The embedded package is the default when the variable is absent.

New NPCs, patrols, quests and stock using the installed models and items
need no client changes. New scenery, model types, recorded lines or item
mechanics require matching client support. A voice key selects an installed
recording, never a remote URL or filesystem path.

## Authoring rules

* Each region spans −240 to 240 integer decimetres along each axis. East
  increases `x` and south increases `z`. Each zone defines a `spawn` and a
  reachable `exit`. Travel requires an explicit action near the exit.
* Use up to 32 solid footprints per zone. `Rect` uses opposite corners
  `min` and `max`. `Disc` uses `center` and a radius from 1 to 240.
  Leave 3 dm of pedestrian clearance on each side and extra room to turn.
  Overly tight passages can be rejected by the visibility graph. Keep
  footprints aligned with the scenery the client draws.
* Up to 64 NPCs per zone can use `Human` or `Catfolk` with skin, hair, eye
  and cloak indices 0–5 and style 0–3. Supply plain text in `de` and `en`.
  The UTF-8 limits per language are 64 bytes for a name, 96 for a quest
  title and 512 for dialogue or a quest description. The whole package
  fits in 512 KiB and each NPC list in half a relay frame.
* Only `Merchant` can offer goods. Give each merchant one to three distinct
  items chosen from `Band`, `Charm` and `Boots` with positive gold prices.
  Optional `tiers` entries select local `Enemy` difficulty from 0 (default)
  through 1 (elite) and 2 (boss).
* A patrol has 1–16 waypoints. The worker pauses 32 ticks at home and at
  each stop. Omit the patrol to keep an inhabitant stationary.
* Quest order follows the array, with 1–128 entries and unique nonzero IDs.
  Give `from` and `to` the IDs of friendly NPCs. A `win` objective requires a
  victory during the active quest. `gold` is a one-time reward and `card`
  unlocks the existing card reward. Preserve active and completed quest IDs
  when updating a live package. Removing one requires migrating saves.

## Movement contract

The worker coalesces destinations per actor. Each 100 ms tick can move a
player by at most 5 dm and a patrolling NPC by at most 2 dm. The graph
uses fixed obstacle detours, integer distances and stable tie-breaking.
Each step checks the swept segment, including near corners and tangents.
Realm and worker use the same collision predicates. Players can overlap
one another and can walk directly to an NPC's position.
