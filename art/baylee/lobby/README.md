# The lobby's home

The painted home of the lobby (`docs/client-lobby.md` §"The home"): our own
tavern still, carried on below by a round table whose six objects are the
ways into the game. Made on 23.12.2026.

| Shipped in `crates/baylee-client/assets/scenes/lobby/` | Lossless source here | Made from |
| --- | --- | --- |
| `master.webp` (2720 x 1536, q90) | `master.png` | Job 3fb37991, with our own still `scenes/tavern-lobby.png` laid in pixel-true at 1958 x 1106, x 381, y 0, feathered 90 px at the sides and 60 px at the bottom |
| `lit.webp` (2720 x 462 with alpha, q88) | `lit.png` | Rows 1074 to 1535 of job 73adf43d. The alpha is drawn from `places.json` and is 0 inside every polygon of the figure mask |
| `wing-left.webp`, `wing-right.webp` (572 x 1536 each, q88) | `wing-left.png`, `wing-right.png` | The outer strips of job 28495db0, scaled to 1536 high and blended over the master's outer 140 px |
| `beam.webp` (2720 x 68, q86) | `beam.png` | The carved moulding at the top of job f9ef31b0 |
| `close.webp` (2720 x 1536, q88) | `close.png` | Job 99c2e9e9: the same table from close, for Play's step |
| `close-lit.webp` (2720 x 500, q86) | `close-lit.png` | Rows 330 to 829 of job 309740a0 |
| `close-wing-left.webp`, `close-wing-right.webp` (572 x 1536 each, q86) | `close-wing-left.png`, `close-wing-right.png` | The outer strips of job ad338866, blended over the close view's outer 140 px |
| `book.webp` (2720 x 1536, q88) | `book.png` | Job 0765e479 without its oval and its ribbon, which 88b2bc4e painted over: the player's book from above, open, both pages bare. It has no lit copy and no wings; in a wider window its outer 6 % end in the dark |
| `book-ribbon.webp` (1037 x 926 with alpha, q88) | `book-ribbon.png` | The ribbon of job 0765e479 as grey satin, at x 1410, y 610 of the same picture. The client gives it the colour of the player's league and shows only its end under the right page (`profilebook::RIBBON_END_CUT`): the part that lay across the page covered what was written there |
| `table-plate.webp` (2720 x 500, q90) | `table/plate.png` | Rows 1036 to 1535 of the master with the six things gone: the master wherever the table shows, repaired wood only under them |
| `things.webp` (1776 x 952, lossless), `things-soft.webp` (444 x 238, lossless) | `table/*.png`, `table/layers.json` | The shapes of the six things, of the cards alone and of the book's ribbon, and how far a point lies from their edges, written by `cargo tools art lobby-table` |

`plane.webp` (640 x 360) is the picture of Planechase on the Create-table
page: job f71dc17d of 30.12.2026 (Nano Banana 3, from words alone), scaled down.
The words: a straight-down bird's-eye view from very high above of a forest,
its most beautiful part as one horizontal band across the middle, the thirds
above and below calm; painterly fantasy concept art, no people, no text, no
symbols, no border, no horizon.

`table/` holds the six things as they were cut out of the master (24.12.2026):
their colours are the master's own pixels, only their alpha was made. The
same tool writes `things.cells` of `baylee-client-core`, by which the pointer
finds a thing. `layers.json` says where each lies in the master and in the
atlas; a test compares it with `lobby/home/stir.rs`.

`figure-mask.svg` holds every figure of the painting as polygons in master
percent, and `places.json` the six places, their plates and their light. Both
were drawn and measured by hand. `lobby/home/tests.rs` in `baylee-client-core`
checks that no rectangle of ours meets a figure. If the painting changes, both
change with it. In the close view nobody sits lower than 28.5 % of the height;
`lobby/home/step/tests.rs` keeps everything of ours below that.

## Provenance

Tool: Higgsfield, the owner's paid account; the image model was the server's
choice for `auto` (`seedream_5_5`, use case "edit"; the beam `nano_banana_3`
from words alone). The only reference pictures were our own: the tavern still,
whose origin is recorded in [../README.md](../README.md), and what was made
from it. No third-party picture, no name and no text went into a request.
`cwebp` and `ffmpeg` did the rest.

The master came in four steps, each an edit of the one before:

| Job | Reference | Asked for |
| --- | --- | --- |
| 8b59c35f | The still at the top centre of a grey 2400 x 1350 canvas, at 72 % | "This is an unfinished digital painting of a fantasy tavern. … Finish the painting. Keep the existing painted scene exactly as it is … Paint only the grey areas, in the same brushwork, palette and warm firelight … no additional people. … No text, no letters, no symbols anywhere." The foreground: a round oak table with a deck box, a shield, a map, an open book, a model tower, an hourglass and a lantern, all below the scene |
| 85b8e24e | 8b59c35f, over e9cf2a02 | "Change only these details …": a brass plate before the deck box, a brass band on the shield, parchment labels on the map and the hourglass, a plaque on the tower's base, a portrait frame and a ribbon in the book |
| 5b9e8485 | 85b8e24e | A larger book, a wider plaque, a brighter band, larger labels, a folded card at the lantern |
| 3fb37991 | 5b9e8485 | A plaque twice as wide on a low plinth, labels twice as large, the book one fifth larger |

73adf43d is 3fb37991 with "Change only the light on the round table …: lantern
brighter, cards lifted and glowing, wreath gleams, sand glows, tower windows
glow, compass glints, pages lit … all brass plates and parchment labels stay
blank". 28495db0 painted "more of the room, no people" at the sides of
3fb37991 on a 21:9 canvas. f9ef31b0 is "a flat frontal texture-like view of a
long old tavern bar counter top … far edge ends in a thin carved leaf
moulding … Completely empty … No text, no letters, no symbols, no logos".

The close view is an edit of 3fb37991: "the viewer has stepped up to the table
and looks down on it more steeply. … Along the far edge of the table … stand
only three things: … the carved wooden deck box with its fan of playing cards,
… three sealed card packs wrapped in plain parchment paper …, a small polished
brass table bell. Each of the three has a blank bright brass nameplate … The
upper third of the picture shows the tavern room behind the table in soft focus
… no face in sharp detail. No text, no letters, no numbers, no symbols
anywhere." 309740a0 changes "only the light on the three things", and ad338866
continues the table and the room at both sides on a 21:9 canvas, "no people and
no faces in the new parts".

The open guest book took two steps. b2ac5da8 is an edit of 3fb37991: "the
viewer has stepped up to the table and bends over the open guest book. … its
two wide cream pages flat, level and completely blank … a small empty oval
portrait frame drawn in ink … No text, no letters, no numbers, no symbols, no
writing on the pages." 0765e479 is an edit of that: "The same book, the same
oak table … but now seen from directly above … its two cream pages are two
upright rectangles side by side … Around the book only the warm worn oak planks
of the table; at the left edge a quill in a small brass inkwell seen from
above, at the right edge the small brass lantern … No room, no people." The
client writes on its pages in upright lines, at the places in
`lobby/profilebook.rs` of `baylee-client-core`.

On 24.12.2026 the book became the player's profile. 88b2bc4e is an edit of
0765e479 (model `auto`, `seedream_5_5`, use case "edit"): "Change only two
details of this painting of an open book seen from directly above: remove the
oval ink frame drawn on the left page, and remove the red ribbon completely
(the long ribbon lying across the right page and over the table, and the short
ribbon end below the spine). Where they were, continue the blank cream paper of
the pages, the page edges, the leather cover and the oak table exactly in the
same brushwork, colour and warm light, with no shadow and no trace of them.
Keep everything else exactly as it is … No new objects. No text, no letters, no
numbers, no symbols, no writing on the pages." Only the parts inside the oval's
box and where the ribbon lay were taken from it, toned to their surroundings
(gain 1.004, 1.000, 0.997); everything else is the picture of 23.12. pixel for
pixel. The ribbon's alpha is a red key over 0765e479 and its grey the luminance
of the same pixels.

The bare table (24.12.2026, the same tool and model) is an edit of the master
with this prompt, job c220a362 of the two that were made:

> Change only the round oak table in the foreground: remove exactly these six
> things from it: the round shield, the wooden deck box with its cards and
> brass plate, the stone tower on its wooden plinth, the hourglass, the map
> with the compass and the wax seal, and the open book with the red ribbon.
> Keep the small brass lantern exactly where it is, burning, with its warm pool
> of light and its reflection on the table; keep the small folded white card
> beside it and the paper label with its string at the right. Where the six
> things were, paint the bare worn oak planks of the same table, continuing in
> the same brushwork, plank direction, grain and the same warm light from the
> lantern and the fireplace, with no shadows and no traces of the removed
> things. Where a removed thing stood in front of the people or the room behind
> the table, continue what was behind it. Keep everything else exactly as it
> is: the room, all people, the chair, the barrels, the table's rim, the
> framing and the colours. No new objects. No text, no letters, no numbers, no
> symbols anywhere.

Only the wood under the things was taken from it, toned to the shadow at each
rim. An earlier pair (0b39932a, da27d0b3) took the lantern away too and is not
used. The six outlines come from `image_background_remover`, without a prompt,
on crops of the master: c935fe25 (shield), 4d8658da (box), 2e923fa6 (tower),
44d8aa0d (hourglass), eb38810f (map), 2c13479e (book). Their alpha was then
hardened (below 35 % to 0, above 82 % to 1) and limited to the thing itself.
The ribbon's shape is a key on the red of its satin, which leaves the brown
leather beside it out, and the cards' a colour key over the box. That was done
by hand with `ffmpeg`; the finished files are kept here, and nothing in the
repository makes them again.

The still inside the finished master was compared with the original: identical
inside the feather.

## The holidays (24.12.2026)

`holiday/` holds what the lobby shows from 1 December to 6 January
(`docs/client-lobby.md` §"The home"). `holiday/source/` has the cut-outs as
they were made, `holiday/prepare.rs` (Rust, with `ffmpeg` and `cwebp`) cuts them
for the client into `crates/baylee-client/assets/scenes/lobby/holiday/`.

| Shipped | Source | What |
| --- | --- | --- |
| `christmas.webp`, `new-year.webp` (663 x 1381, q90 with alpha) | `christmas.png`, `new-year.png` | The whole tree, once with candles, red and gold balls and straw stars, once dressed anew with lanterns, gold, silver and midnight blue. Both have the same outline, so that one can dissolve into the other |
| `christmas-branches.webp`, `new-year-branches.webp` (992 x 897) | `christmas-branches.png`, `new-year-branches.png` | Branches of either tree from close by, out of focus, for the windows that show the tavern's film alone. Their outlines differ a little |
| `around.png` (330 x 420) | `glow.png`, `shadow.png` (1325 x 1697, the tree at 331, 230) | What either tree does to the room about it: the light in the colours, the shadow in the alpha |
| `front-home.png` (612 x 384), `front-close.png` (768 x 768) | the same | What stands before the tree: the table, the chair and the dwarf. They cover the master's pixels 0..1224 x 768..1536 and the close view's -432..1104 x 0..1536 |
| `people.png` (680 x 384) | `../figure-mask.svg` | The people of the whole painting, softened: the fireworks burst behind them |
| `countdown.webp` (720 x 720) | `countdown.png` | The frame of the countdown, a brass ring with a bell and fir; its opening is empty |
| `christmas-glimmer.webp` (663 x 1381), `christmas-branches-glimmer.webp` (992 x 897), lossless | computed from `christmas.png`, `christmas-branches.png` | What glimmers on the tree of December, as numbers and not as colours: red the halo of a painted fairy light, blue the small star of a painted highlight, green a number that belongs to either, alpha how glossy it is there |
| `frost.webp` (1360 x 768, grey) | `frost.png` | The frost in the corners of the pane the tavern is seen through |
| `snow.webp` (2048 x 480, q86 with alpha) | `snow-bank.png`, `snow-cap.png` | What lies at the sign-in: in the rows 0..349 the bank along the lower edge, in 366..480 the cap a panel has |

`christmas.json` and `new-year.json` are the 48 lights on each tree: what it is
(`candle`, `ball`, `lamp`, `star`, `spark`), its place in per cent of the tree's
picture, its size in per cent of the picture's width, its tint and its phase. No
halo is painted; the client's shader draws them all. December's are measured in
its painting: 18 flames, 15 balls, the star, and as `spark` the 14 strongest
highlights, one of which flashes every few seconds. Its fairy lights are not in
the table but in `christmas-glimmer.webp`: `prepare.rs` finds each bright spot of
the painting, tells by colour and surroundings what it lies on, and leaves out
what is no light. A flame that stood before the room was cut out with a piece of
its painted glow, which `prepare.rs` fades (`bare_flames`).

Where the tree stands, by the middle of its picture's lower edge in per cent of
the master and its scale against the master's pixels
(`baylee_client_core::season::place`): in the home 6.17, 97.01 at 1.0; in a
window narrower than 1.56 to 1 at 19.5, 96.5 and 0.57, between the barrel and
the chair; in the close view 1.0, 72.0 at 0.9. There it hides no face, no fire
and no place. In a small window the branches lie in its lower left corner, 62 % of an
upright window's width and 34 % of a wide one's; `*-branches.json` are their lights.

Made on Higgsfield like the pictures above, on 24.12.2026, with our own lobby
painting as the only reference: the tree painted into the room's corner, then
alone on a flat ground with its hidden parts completed (jobs efcc2315 and
2c268071), then redecorated (bb403e07), the foregrounds alone (11efc88e,
3939593a), all with Seedream 5.5; the frame from words alone (33305987, Nano
Banana 3). The frost (0899178c) and the snow (afad5bf8 the bank, 4b04d334 the cap),
each painted before black, were made there the same day from words alone, with Nano
Banana 3 too; `prepare.rs` cuts the snow off its ground.
`holiday/source/prompts.json` has every request. Cut-outs, masks,
glow, shadow and the light tables were computed from these.
