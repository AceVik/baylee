# Adventure content and movement

The [starter package](content/sonnenhain.json) defines Sonnenhain,
Whisperwood and the Echo Vault. The realm owns progress. The [worker](../baylee-world-server/)
simulates a leased region against the same immutable data. The client
receives the current NPCs, dialogue, appearance, offers and quest through
the gateway.

## Extend a region

1. Copy the version 2 package. In `town.npcs`, duplicate villager 5. Give
   the copy a new globally unique NPC ID, for example 50. Set its `at` to
   `{"x": -44, "z": 74}`, update both translations of `name` and `dialogue`
   and pick a new appearance and [costume](#dressing-an-npc). Remove
   `voice` so the copy won't play Arel's greeting. Keep `offers` empty.
2. To make this villager roam, add the following object to `town.patrols`.
   The route automatically closes at the NPC's home position.

   ```json
   { "id": 50, "route": [{ "x": -44, "z": 25 }, { "x": -24, "z": 25 }] }
   ```

3. Set `BAYLEE_WORLD_CONTENT` to the edited file. From the repository root,
   run `cargo run -p baylee-world-server -- --check-content`. This validates
   all regions and prints the digest and counts without connecting.
4. Deploy identical bytes to the realm and every worker, set the same
   variable for each process and restart them. The digest includes whitespace.
   The embedded package is the default when the variable is absent.

New NPCs, patrols, quests and stock using the installed models and items
need no client changes. New model types, recorded lines or item
mechanics require matching client support. A voice key selects an installed
recording, never a remote URL or filesystem path.

## Dressing an NPC

The starter pack has 30 residents. Visit Arel the owl by the fountain,
Fen the goblin and Sol the angel at the stalls, then Bork the orc across
the bridge. Each of the 19 NPC species appears in the pack alongside
residents of all four playable ancestries.

Add a `costume` alongside `appearance` on an NPC. For example, Niss
wears a blue scarf as she walks along the canal west of the market.

```json
{
  "species": "Troll",
  "coat": "Pilgrim",
  "head": "Bare",
  "shoulders": "Scarf",
  "arms": "Gilded",
  "legs": "Breeches",
  "feet": "Sandals",
  "back": "Cape",
  "dye": "Azure",
  "trim": "Brass"
}
```

Every key is optional. With no `costume`, the original appearance, role
and equipment determine the look. The default `species` is `Base`, which
uses `appearance.people`. A different species changes the NPC model only.
Keep the original `appearance` so switching back to `Base` restores it.

| Key | Choices |
| --- | --- |
| `species` | `Base`, `Orc`, `Goblin`, `Troll`, `Ogre`, `Angel`, `Demon`, `Raven`, `Owl`, `Hawk`, `Lizard`, `Drake`, `Wolf`, `Fox`, `Minotaur`, `Stag`, `Hare`, `Boar`, `Satyr`, `Dryad` |
| `coat` | `Linen`, `Pilgrim`, `Oracle`, `Astral`, `Ranger`, `Brigand`, `Falconer`, `Hide`, `Mail`, `Scale`, `Sentinel`, `Cathedral` |
| `head` | `Bare`, `Cowl`, `Turban`, `Circlet`, `RangerCap`, `Sallet`, `GreatHelm` |
| `shoulders` | `Bare`, `Scarf`, `Fur`, `Leather`, `Lamellar`, `Spaulders`, `Sunburst` |
| `arms` | `Wraps`, `Leather`, `Studded`, `Gauntlets`, `Gilded` |
| `legs` | `Breeches`, `Chaps`, `Quilted`, `Greaves`, `Tassets` |
| `feet` | `Sandals`, `Turnshoes`, `Highboots`, `Sabatons` |
| `back` | `Bare`, `Cape`, `Pelt`, `Pennant` |
| `dye` | `Pearl`, `Amber`, `Oxblood`, `Rose`, `Heather`, `Indigo`, `Azure`, `Lagoon`, `Moss`, `Umber`, `Graphite` |
| `trim` | `Brass`, `Silver`, `Copper`, `Obsidian`, `Jade` |

Every key except `species` also accepts `Auto`, equivalent to omitting
that key. An explicit choice takes precedence over that slot's equipment.
For example, the Bellkeeper leaves `head` unset to show the equipped
crown. Setting `head` to `Bare` hides the crown. Victory still awards
the crown because `loot` controls rewards independently.

## Connecting regions

Each region spans −240 to 240 integer decimetres along each axis. East
increases `x` and south increases `z`. Set `spawn` to an open location and
`exit` to the first gate's `at` position. The `exits` list names one or
two neighbouring regions with exactly one gate per neighbour. Give each
neighbour a matching gate back. Whisperwood has both of these routes.

```json
[
  { "at": { "x": 0, "z": 200 }, "to": "Town", "edge": { "x": 0, "z": 235 } },
  { "at": { "x": 0, "z": -210 }, "to": "Dungeon", "edge": { "x": 0, "z": -235 } }
]
```

Walkers cross on their first step into a 15 dm circle around `edge`.
The Travel action works within 30 dm of `at`. Both require a clear path.
Arrivals stand at the return gate's `at`. Keep the two gates more than
60 dm apart, the two edges more than 30 dm apart, and every arrival and
spawn outside every crossing circle. The path from each gate to its edge
must be straight and open.

Version 1 files still load with just `town`, `forest` and their original
`exit` fields. Players use Travel and arrive at the destination's spawn.
To upgrade, add both `exits` lists and a `dungeon` region with its gates,
then set `version` to 2. Migrate saved characters before removing a region.

## Authoring rules

* Use up to 32 solid footprints per zone. `Rect` uses opposite corners
  `min` and `max`. `Disc` uses `center` and a radius from 1 to 240.
  Leave 3 dm of pedestrian clearance on each side and extra room to turn.
  Overly tight passages can be rejected by the visibility graph. Keep
  footprints aligned with the scenery the client draws.
* Optional `scenery` placements choose a [model](../baylee-world-protocol/src/scenery.rs),
  anchor `at`, `yaw` of 0–359 degrees and a `scale` of 25–300 percent.
  Supply a separate obstacle for anything solid. Each region allows 192
  props including up to 8 braziers and 40 houses, stalls, trees or pines
  combined.
* Up to 64 NPCs per zone can use `Human`, `Catfolk`, `Elf` or `Dwarf` with
  skin, hair, eye and cloak indices 0–5, style and face 0–3, physique
  0–2 and `Neutral`, `Masculine` or `Feminine` presentation.
  Supply plain text in `de` and `en`.
  The UTF-8 limits per language are 64 bytes for a name, 96 for a quest
  title and 512 for dialogue or a quest description. The whole package
  fits in 512 KiB and each NPC list in half a relay frame.
* A `profiles` entry supplies one local NPC's `id`, `personality` and
  `history`. Give the latter two in both languages and keep each translation
  within 160 and 384 bytes respectively.
* Only `Merchant` can offer goods. Give each merchant one to seven distinct
  items chosen from `Band`, `Charm`, `Boots`, `Mantle`, `Pauldrons`, `Hood`
  and `Crown` with positive gold prices.
  Optional `tiers` entries select local `Enemy` difficulty from 0 (default)
  through 1 (elite) and 2 (boss).
* Each optional `loot` row names a local enemy `id`, positive `gold`,
  optional `gear`, a `card` unlock flag and `respawn_secs` from 1 to 3600.
  Without a row a victory pays six gold, with a 30 second respawn.
* A patrol has 1–16 waypoints. The worker pauses 32 ticks at home and at
  each stop. Omit the patrol to keep an inhabitant stationary.
* Quest order follows the array, with 1–128 entries and unique IDs from 1
  through 64999. The realm reserves 65000–65535 for personal stories.
  Give `from` and `to` the IDs of friendly NPCs. A `win` objective requires a
  victory during the active quest. Add `"enemy": 24` to require the
  Bellkeeper specifically. Omitting `enemy` allows any forest opponent.
  `gold` is a one-time reward and `card`
  unlocks the existing card reward. Preserve active and completed quest IDs
  when updating a live package. Removing one requires migrating saves.

## Movement contract

The worker coalesces destinations per actor. Each 100 ms tick can move a
player by at most 5 dm and a patrolling NPC by at most 2 dm. The graph
uses fixed obstacle detours, integer distances and stable tie-breaking.
Each step checks the swept segment, including near corners and tangents.
Realm and worker use the same collision predicates. Players can overlap
one another and can walk directly to an NPC's position.

The Echo Vault uses the same visibility graph for its three archways,
side chambers, columns and patrols. To check a round trip on the
[local Adventure stack](../../docs/adventure.md), run the realm's
`world_smoke` example with `--dungeon --exploration-only`. The party walks
through the northern forest gate, visits all three speakers, starts and
declines a Bellkeeper challenge and returns through the southern arch.
