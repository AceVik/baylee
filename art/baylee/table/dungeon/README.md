# The dungeon map's pictures

The painted map of a dungeon (`hud/dungeonmap` in `baylee-client-table`; `docs/client.md` §"Dungeons"). `prepare.rs` cuts `source/` into `out/`, and `out/` is what the client embeds.

A scene shows the **kind** of a room: a cave, a forge, a study. No printed dungeon card, game or franchise was a reference, none is named in a prompt and none is imitated. Names and rules text are the game's own data and stand in no picture.

| File in `out/` | What it holds |
| --- | --- |
| `dungeon-rooms.webp` | 24 kinds of room, 6 × 4 cells of 192: cave, camp, mine, stores, pool, fungi / temple, gate, stairs, stall, maze, stones / graves, study, trap, veil, sand, pit / idol, forge, well, arena, hoard, throne (`dungeonmap::Kind` in `baylee-client-core` holds the same order) |
| `dungeon-sheet.webp` | the sheet of parchment with its shadow, 1480 × 734, transparent |
| `dungeon-parts.webp` | the title's cartouche (0, 0, 1024 × 386), the figure (640, 400, 192²), mist (832, 400, 192²) |
| `dungeon-hall.webp` | a strip of passage, 620 × 106, laid end to end |
| `dungeon-ink.webp` | a seal and a compass rose, white, tinted in the client |

## Record

Made on 23 December 2026 on Higgsfield from the text prompts below, condensed to their content. No picture was supplied. Under [Higgsfield's terms](https://higgsfield.ai/terms-of-use-agreement) these files and data derived from them stay out of AI training; no exclusive right in them is claimed. The generated PNGs weigh 35 MB together, so `source/` keeps them as WebP at quality 95; the job number finds the original.

| Source | Model, job | Prompt |
| --- | --- | --- |
| `scenes-a` | Nano Banana 3, 04f4c42a | Sheet of 24 miniature paintings, 6 × 4, white gutters; one hand: fine ink line with muted gouache and watercolour like illuminations on an old map; umber and sepia stone, one small warm light each, accents of teal, moss and ember; one kind of underground room each, no people, creatures, text or symbols |
| `sheet-b` | Nano Banana 3, 43d56bb9 | An old blank parchment map sheet from above, ragged worn edges with tears, two corners singed, upper left and lower right corners rolled into small scrolls, fold creases, cream middle, foxed edges, completely empty, on flat chroma green, no shadow |
| `cartouche-a` | Nano Banana 3, e4c77658 | An ornate blank title cartouche for an antique map: a wide parchment ribbon banner with swallow-tail ends, thin ink scrollwork touched with old gold above and below, empty middle; no text, symbols or heraldry; on flat chroma green |
| `figure-a-cut` | Seedream 5.5, 91f2571c; background remover, 18ad9f9a | A tiny painted tabletop miniature of a hooded traveller in a long plain pale grey-white cloak with a small glowing lantern and a staff, on a small round dark base, raised three-quarter view, ink line and gouache, on flat chroma green |
| `corridor-a` | Nano Banana 3, 8183314a | One long straight strip of old stone corridor floor from above, running edge to edge: worn flagstones, a low wall along each side casting a shadow inward; ink and muted gouache; white above and below |
| `mist-a` | Nano Banana 3, 9526dcc1 | Soft white mist, drifting wisps, densest in the middle, thinning to nothing at every edge, on flat pure black |
| `ornaments-a` | Nano Banana 3, 797d3eae | Icon sheet, 4 × 2, map ornaments in black ink on white: hooded traveller with staff and lantern; turned wooden pawn; wax seal with plain laurel imprint and ribbon tails; eight-pointed compass rose without letters; pennant; wall torch; scroll; padlock |
