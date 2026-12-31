# Adventure content and movement

The [starter world](content/) connects twelve regions by fifteen roads. The realm owns
progress. The [worker](../baylee-world-server/)
simulates a leased region against the same immutable data. The client
receives the current NPCs, dialogue, appearance, offers and quest through
the gateway.

| Area | Source | Routes |
|---|---|---|
| Sonnenhain | [town](content/sonnenhain.json) | North to Whisperwood, east to Amberfields |
| Whisperwood | [forest](content/sonnenhain.json), [outskirts](content/forest-outer.json) | South to Sonnenhain, north to Echo Vault, east to Reedfen |
| Echo Vault | [dungeon](content/sonnenhain.json) | South to Whisperwood |
| Amberfields, levels 1–3 | [meadow](content/meadow.json), [outskirts](content/meadow-outer.json) | West to Sonnenhain, north to Reedfen, east to Starhaven |
| Reedfen, levels 4–6 | [fen](content/fen.json), [outskirts](content/fen-outer.json) | South to Amberfields, west to Whisperwood, east to Embercrest |
| Embercrest, levels 7–10 | [ridge](content/ridge.json), [outskirts](content/ridge-outer.json) | West to Reedfen, south to Starhaven, north to Frostwood, east to Moonbloom |
| Starhaven, High Town | [capital](content/capital.json) | West to Amberfields, north to Embercrest, south to the docks, east to Stormcrown |
| Starhaven, docks | [harbor](content/harbor.json) | North to High Town |
| Frostwood, levels 11–15 | [frost](content/frost.json) | South to Embercrest, east to Sunrift |
| Sunrift, levels 16–20 | [gorge](content/gorge.json) | West to Frostwood, south to Moonbloom |
| Moonbloom, levels 21–25 | [bloom](content/bloom.json) | North to Sunrift, west to Embercrest, south to Stormcrown |
| Stormcrown, levels 26–30 | [summit](content/summit.json) | North to Moonbloom, west to Starhaven |

The mill road crosses Amberfields at `z = 10`, outside the sight range
of hostile patrols. A new hero can reach both districts on foot without
winning a duel. The northern circuit offers opponents for each of the
first thirty levels. The original quest sequence and its recordings stay
in the western regions.

## File formats

The [Rust build script](build.rs) assembles the embedded version 4
`sonnenhain.bayworld`. The original `sonnenhain.json` remains a standalone
three-region version 2 package. The build mirrors the western gates of
Amberfields and Reedfen into Sonnenhain and Whisperwood. It retains all
existing arrivals, extends the outdoor walking paths to the new boundaries
and adds roads from Embercrest and Starhaven to the four new regions.

Each `*-outer.json` contributes the outer part of an existing region.
It can append `obstacles`, `scenery`, `npcs`, `profiles`, `patrols`, `tiers`
and `loot` arrays. The combined content shares the same regional limits.
The compiled package and editor exports contain the complete regions
and both ends of each road. A server needs only the complete package.

A binary package begins with the eight ASCII bytes
`BAYWORLD`, a one-byte container version (`01` in hex), then a single
CBOR record. Its content version is independent of the container version.
The loader also accepts the existing JSON format. Both paths apply the
same checks before a worker can use a region.

The [editor](../../web/world-editor/README.md) saves and exports binary
packages by default. Import a JSON file and save it as a new project to
convert it. To continue editing a JSON file, pass its path to `--file`.
The 512 KiB limit includes the header. The editor also requires the
compact JSON representation to fit in 512 KiB.

## Extend a region

1. Copy an editor export or the version 2 package. In `town.npcs`, duplicate villager 5. Give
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
   variable for each process and restart them. The digest covers the exact
   file, including its binary header or any JSON whitespace. The JSON
   source and compiled starter have different digests.
   The embedded package is the default when the variable is absent.

New NPCs, patrols, quests and stock using the installed models and items
need no client changes. New model types, recorded lines or item
mechanics require matching client support. A voice key selects an installed
recording, never a remote URL or filesystem path.

## Dressing an NPC

Visit Arel the owl by the fountain,
Fen the goblin and Sol the angel at the stalls, then Bork the orc across
the bridge. Each of the 19 NPC species appears in the pack alongside
residents of the playable ancestries.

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

Coordinates are integer decimetres. East increases `x` and south increases
`z`. In version 4 each wilderness region spans −480 to 480 along both
axes, a 96 m square. Towns, city districts, the vault and all regions in
versions 1–3 span −240 to 240. The loader derives the limits from the
region and package version. Coordinates, patrol stops, obstacle corners
and prop anchors must lie within the local bounds.

Set `spawn` to an open location and
`exit` to the first gate's `at` position. The `exits` list names at least
one neighbouring region with exactly one gate per neighbour. Give each
neighbour a matching gate back. All regions must connect to Sonnenhain
by at least one route. Whisperwood has the following three routes.

```json
[
  { "at": { "x": 0, "z": 200 }, "to": "Town", "edge": { "x": 0, "z": 475 } },
  { "at": { "x": 0, "z": -210 }, "to": "Dungeon", "edge": { "x": 0, "z": -475 } },
  { "at": { "x": 210, "z": 65 }, "to": "Fen", "edge": { "x": 475, "z": 65 } }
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
then set `version` to 2. Version 3 additionally requires `meadow`, `fen`,
`ridge`, `capital` and `harbor` with reciprocal gates. Version 4 adds
`frost`, `gorge`, `bloom` and `summit`. Loading earlier versions preserves
their original walking paths. Migrate saved characters before removing
a region or shrinking its boundaries.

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
* Up to 64 NPCs per zone can use `Human`, `Catfolk`, `Elf`, `Dwarf`,
  `Foxfolk`, `Riverfolk`, `Vampire` or `Stoneborn` with skin, hair, eye
  and cloak indices 0–5, style 0–9, face 0–7, physique 0–2 and
  `Masculine` or `Feminine` presentation.
  Supply plain text in `de` and `en`.
  The UTF-8 limits per language are 64 bytes for a name, 96 for a quest
  title and 512 for dialogue or a quest description. The whole package
  fits in 512 KiB and each NPC list in half a relay frame.
* A `profiles` entry supplies one local NPC's `id`, `personality` and
  `history`. Give the latter two in both languages and keep each translation
  within 160 and 384 bytes respectively.
* Only `Merchant` can offer goods. Give each merchant at least one
  distinct [item](../baylee-world-protocol/src/actors/items.rs) with a
  positive gold price. Each template can appear once per merchant.
  Optional `tiers` entries select local `Enemy` difficulty from 0 (default)
  through 1 (elite) and 2 (boss).
* Each optional `loot` row names a local enemy `id`, positive `gold`,
  optional wearable `gear`, a `card` unlock flag and `respawn_secs` from
  1 to 3600. The realm fills `site` and `tier` when combat starts. Leave
  both out of authored rows. Without a row a victory pays six base gold,
  with a 30 second respawn.
  Optional `level` (1–50) is the opponent level used to scale victory XP
  for each hero. Normal, elite and boss enemies default to levels 1, 5
  and 10 respectively.
  Optional `xp` (0–65,535) sets base victory experience and `risk` (1–99)
  sets the base amount of world life lost on defeat. Omit either field to
  use the enemy tier's value. Hero bonuses apply at settlement.
  Optional `enemy_life` sets the enemy's starting life (1–30). Optional
  `enemy_opening` selects one advantage for the duel setup: `Vanguard`
  (1/1 token), `Supplies` (Food), `Treasure` (tapped Treasure), `Insight`
  (scry 2), `Wisdom` (one extra opening card) or `Fortune` (one extra
  free mulligan). Omitted fields use the tier defaults.
* A patrol has 1–16 waypoints. The worker staggers initial departures
  over 32–54 ticks and pauses 32 ticks at subsequent stops. Omit the
  patrol to keep an inhabitant stationary between encounters.
* Quest order follows the array, with 1–128 entries and unique IDs from 1
  through 64999. The realm reserves 65000–65535 for personal stories.
  Give `from` and `to` the IDs of friendly NPCs. A `win` objective requires a
  victory during the active quest. Add `"enemy": 24` to require the
  Bellkeeper specifically. Omitting `enemy` allows any forest opponent.
  `gold` is a one-time reward and `card`
  unlocks the existing card reward. Preserve active and completed quest IDs
  when updating a live package. Removing one requires migrating saves.

## Shops and victory rewards

The starter pack has four merchants. Fen carries budget equipment,
Jan specializes in boots, Kuno sells forest treasures and Sol offers
four selected cards alongside jewelry and headwear. A card purchase
goes straight into the hero's collection. The four stock identifiers
are `TreetopVillage`, `FaerieConclave`, `Hexdrinker` and
`HeroicIntervention`. The client and the world editor show their deck
names. Reputation discounts stop at the resale price.

The 28 pieces fit five equipment slots. Each worn piece adds starting
life, gold per victory or both. A full set gives at most seven extra
life. The Frost Signet, for example, trades the Ring of Dew's one life
for two extra gold per victory. Each loose piece needs its own bag cell.
The seven sellable treasures stack to 99 copies per cell.

Each win can yield a bonus item in addition to the enemy's guaranteed
gear and the separate card reward. Every player rolls independently.
The normal pool contains treasures only. Other pools contain both
treasures and equipment, excluding the enemy's guaranteed item.

| Enemy tier | Normal · white | Magic · blue | Rare · gold | Legendary · orange | Mythic · violet | No bonus |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 40% | 24% | 9% | 1.8% | 0.2% | 25% |
| 1 | 24% | 33% | 23% | 7.5% | 1.5% | 11% |
| 2 | 10% | 29% | 35% | 21.5% | 4.5% | 0% |

## Conversations and encounters

A conversation pauses that resident's patrol. The last listener closing
the dialogue or walking away releases the hold. A disconnected listener
also releases the hold. Entering a party ready check ends a conversation too.
The next step resumes the same route, including any interrupted rest.

An `Enemy` with omitted or `"Neutral"` disposition is yellow. One click
approaches and challenges it. Add `"disposition": "Aggressive"` to mark
an enemy red. It pursues a visible player within 4 m. It breaks pursuit
on losing sight, beyond 7.5 m from the player or when the player moves
more than 9.5 m from the patrol's departure point. The worker walks it
back to that point before resuming the route.

Within 1.4 m, the realm initiates an encounter. Nearby free allies have
12 seconds to join voluntarily. The targeted player always participates.
Returning players have 12 seconds to leave safely after an encounter.

To field an authored team, add `"reinforcements": [22, 0, 0]` to the
primary enemy's loot row. List up to three distinct local enemy IDs and
pad unused slots with trailing zeroes. The primary enemy cannot appear
in that list. Each free escort supplies its own tier, deck and opening
effects. The realm resolves the final roster once, before reservation.

## Movement contract

The worker coalesces destinations per actor. Each 100 ms tick can move a
player or pursuing enemy by at most 5 dm and a patrolling NPC by at most
2 dm. The graph uses fixed obstacle detours, integer distances and
stable tie-breaking.
Each step checks the swept segment, including near corners and tangents.
Realm and worker use the same collision predicates. Players can overlap
one another and can walk directly to an NPC's position.

The Echo Vault uses the same visibility graph for its three archways,
side chambers, columns and patrols. To check a round trip on the
[local Adventure stack](../../docs/play/adventure.md), run
`cargo run -p baylee-world-smoke -- --port <gateway port> --dungeon --exploration-only`.
The party walks through the northern forest gate, visits all three
speakers, checks the Bellkeeper encounter preview and returns through
the southern arch.
