# Website pictures

Five scenes were filmed on 20.12.2026 with the client of release **0.4.4**
(branch `claude/integrate-044` at `72b149e421`, with the harness additions and
the one client change of `ed6ae1b137`):

| Scene | What it shows | Card images |
| --- | --- | --- |
| `shot-hero` | loop: a four-player Commander game in its ninth turn, the whole table; an angel flies at each opponent, strikes twice and the life totals move | yes |
| `shot-combat` | loop: angels against dragons, close up; four attack, three are blocked, two waves of damage, and the Shivan Dragon falls | yes |
| `shot-deck-builder` | loop: a search narrows as it is typed, Serra Angel goes into the deck, the curve and the colours answer, the deck's list, and back | yes |
| `shot-ranked` | loop: two ranked players line up before their game, with league, division and record of each player and each deck | no |
| `shot-sleeves-playmats` | loop: a sleeve and a playmat are chosen for a deck, and the table wears them. All are **example designs** | no |

Two are recordings of **0.4.2-beta.o1**, made on 18.12.2026:

| Scene | What it shows | Card images |
| --- | --- | --- |
| `shot-table-entrance` | loop: the five-second table entrance of a four-seat table, the players and their decks | no |
| `shot-adventure` | loop: Adventure, a fresh hero walking across the plaza of Sonnenhain and back among the townsfolk Mira, Arel, Ida and Tavi | no |

`<name>.avif` is an animated AVIF at 30 fps and `<name>.webp` a still
poster from the same loop, for reduced motion and for browsers without
animated AVIF; the same at 640×375 as `<name>-640.*`.
How they were made is in §"The 0.4.4 scenes" and §"The 0.4.2 scenes" below.

The older screenshots are recordings of Baylee **0.3.4-beta.o1** (tag
`v0.3.4-beta.o1`), made on 10.12.2026 with the client offline: no gateway,
Central or other service of ours was contacted, and the card pictures came
from Scryfall as the client fetches them by default. Each scene comes in two
sizes, 1200×703 and 640×375 (`-640`), as AVIF and as WebP.

| Scene | What it shows | Card images |
| --- | --- | --- |
| `shot-table-duel` | the 3D table, a Commander duel against the house AI, turn 2: four creatures attack, two are blocked | yes |
| `shot-table-ring` | the 3D table with four seats (three house AI chairs), an attack and its damage | yes |
| `shot-game-log` | the duel table with the game log on the right: draws, the land, the attacks and the blocks | yes |
| `shot-lobby` | the lobby: ranked play, the Daily and Weekly challenges and two open tables | no |
| `shot-room` | a hosted room with a guest and two open AI chairs | no |
| `shot-challenges` | the Daily challenge "Crossroads" with its global ranking | no |

For the two table scenes, `<name>.avif` is a loop (animated AVIF, 12 fps;
4.4 s for the duel, 3.5 s for the ring), `<name>.webp` the still and
`<name>-still.avif` the same still as AVIF. The other scenes are stills in
both formats. The lobby, the room and the challenge ranking show the
client's end-to-end test fixture: its account, tables and player names
are synthetic, no real players.

## Card images

The card images in `shot-hero`, `shot-combat`, `shot-table-duel`,
`shot-table-ring`, `shot-game-log` and `shot-deck-builder` (every size and
format, loops and stills) are
© Wizards of the Coast, provided by [Scryfall](https://scryfall.com). They
are not covered by this repository's licence (AGPL-3.0); they are shown as
unofficial Fan Content under Wizards of the Coast's
[Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy).
The cards appear as the game draws them, only scaled uniformly: none is
dimmed, tinted, covered or clipped, and no Universes Beyond card appears.
In the older scenes nothing of ours lies on a card. In those of 20.12.2026
nothing of ours lies on a name, a picture, a text or an artist's line: what
the client says about a card stands beside it, and the small plate with a
changed power and toughness, and for a moment a life number, reach over the
card's black border. Every place that shows these pictures credits "Card images: Scryfall · © Wizards of the Coast" next to them,
stays free, and says that it is unofficial Fan Content: "Portions of the
materials used are property of Wizards of the Coast." (`docs/legal.md`,
"Recordings of the game show its card images"). The lobby, room,
challenge, ranked, sleeves, table-entrance and Adventure pictures show no card.

The logo, the painting and `og.jpg` are Baylee's own (`docs/legal/media.md`
§"Identity and artwork").

`baylee-icon-20.png` is the icon
(`crates/baylee-client/assets/brand/baylee-icon.png`) at 20×20, for forum
signatures that allow no taller image (slightlymagic.net).

## The 0.4.4 scenes

Each is a test of `crates/baylee-client-e2e/tests/site_scenes`, which deals
the position, frames it and records one lossless take
(`docs/dev/media.md` §"Film a scene for the website" has the commands). The
clients ran offline, silent and passive, with fresh profiles and the game
clock slowed to a fifth or a third. No take used here dropped a frame.

**What is staged.** The fights are played by the engine, from a dealt
position. Laid over that game, and said here because a visitor cannot see it:

- The past: the turn number (`shot-hero`, `shot-combat`), the life totals
  the game began with, and the cards in the graveyards of `shot-hero`. The
  libraries still count the whole deck.
- The opponents' names. Joren, Liska and Maelis are chairs of the house AI.
- The camera and the boards' size and place, which any player can set the
  same way at a free table.
- Left out, by the harness's filming switch: the arrangement's pill, the
  report button, the hand's sorting chip, the slip over the hand, the step
  panels, the flash and the sparks of a hit on a creature, and the keyword
  strip of a card whose lane has no room for it beside the card. The last
  two would lie on the card's print. Nothing was retouched afterwards.
- One thing changed in the client for these pictures and stays: the number of
  a lost life total stands beside an upright name plate, where it lay on the
  name and on the edge of a card.
- The players, ranks, ratings and records of `shot-ranked` are the harness's
  fixture. Nobody holds them.
- The sleeves and playmats in all five scenes are **example designs**: crops
  of Baylee's own world paintings, made for these pictures
  (`data/looks/examples`). No account can own them. Where they are the
  subject, the caption and the alt text say "example designs". In
  `shot-hero` two of the four seats play without one.

**Cards.** Every card comes from the showcase decks or from the search shown.
`cargo tools site showcase` passed, and `cargo tools site pictures` passed on
every card picture the clients had loaded during the takes, against Scryfall's
`default-cards` of 19.12.2026: no Universes Beyond card, no Secret Lair card,
none under another name.

**The loops.** `cargo tools site film` cut, scaled (Lanczos) and encoded them
with ffmpeg 9.1, SVT-AV1 4.3.0 and cwebp 1.6.0: variable bit rate, preset 4,
visual-quality tuning, one key frame per loop. Scenes with cards end in a hard
cut, because a dissolve would show a card half transparent. The other two
dissolve into their beginning.

| File | Frames | Rate (kbit/s) | Size | VMAF |
| --- | --- | --- | --- | --- |
| `shot-hero.avif` | 130 (4.3 s) | 520 | 296,422 B | 95.6 |
| `shot-hero-640.avif` | 130 | 280 | 160,496 B | 96.7 |
| `shot-combat.avif` | 130 (4.3 s) | 560 | 335,948 B | 94.7 |
| `shot-combat-640.avif` | 130 | 300 | 177,176 B | 95.6 |
| `shot-deck-builder.avif` | 203 (6.8 s) | 310 | 232,426 B | 96.7 |
| `shot-deck-builder-640.avif` | 203 | 175 | 148,091 B | 97.1 |
| `shot-ranked.avif` | 192 (6.4 s) | 260 | 161,004 B | 96.6 |
| `shot-ranked-640.avif` | 192 | 130 | 75,902 B | 96.5 |
| `shot-sleeves-playmats.avif` | 239 (8.0 s) | 312 | 343,651 B | 93.9 |
| `shot-sleeves-playmats-640.avif` | 239 | 185 | 197,301 B | 95.8 |

The commands, with `--small-rate`, `--quality` (76 to 80) and `--poster`
(the poster's frame) left out; `T` is `target/site-film`:

```sh
cargo tools site film $T/hero/take --name hero --crop 1792x1050+0+0 --cut 24 --rate 520
cargo tools site film $T/combat/take --name combat --crop 1646x965+73+93 --skip 90 --cut 24 --rate 560
cargo tools site film $T/deck-builder/take --name deck-builder --crop 1920x1125+0+0 \
  --skip 70,121,154,155,156,181 --cut 20 --rate 310
cargo tools site film $T/ranked/take --name ranked --crop 1920x1125+0+0 --fade 18 --rate 260
cargo tools site join $T/looks-gallery/take@1920x1124+0+0 $T/looks-table/take@1792x1050+0+14 \
  --dissolve 10 --out $T/looks/take
cargo tools site film $T/looks/take --name sleeves-playmats --fade 12 --rate 312
```

The slots left out belong to these takes: one in which the dying dragon stood
half outside the picture, and six in which the deck builder showed its hover
preview or a list's old place for a frame or three.


## The 0.4.2 scenes

The clients were built with
`cargo build --locked --profile ci-release -p baylee-client -p baylee-engine-local --features dev-control`
and driven passively through their harness, without sound, with fresh
profile directories and the harness pointer parked off every card and
control. The owner's 4K display was not connected; with his consent the
windows stood on the MacBook's built-in screen, at the older scenes'
logical size of 1440×844, so the layout is the same. Loop frames come from
the harness's own recorder (`POST /recording/start`, lossless PNGs).

- `shot-table-entrance` (client from `main` at `a6692b613c`, the 0.4.2-beta.o1
  code with the showcase decks, in an offline room of four Commander seats
  with the house AI in three chairs): the entrance's
  departure runs on the wall clock, not the game clock, so it was recorded
  in real time at 30 fps at 1200×704 (`BAYLEE_DEV_SCALE=0.8333333`). The
  card-image host was unreachable for this run (an HTTPS proxy on a closed
  loopback port), so every deck tile shows its crest; with the host
  reachable the own deck's tile shows an uncredited crop of its
  commander's art. The loop runs from the cover to the full lineup during
  the countdown. The recorder missed 13 of its 140 slots, nine of them
  because the client rendered no frame while it built the lineup; each
  missing slot repeats the frame before it.
- `shot-adventure` (client and stack from `main` at `5924acb384`): a
  local guest stack
  (`BAYLEE_TERMS_PATH=off cargo dev stack up --world --gate-profile --no-client --gateway-port 28776`,
  an Adventure realm and two zone workers on loopback), a guest named
  "Elara" and a new level-1 hero, the zone chat folded. The world server
  moves the hero on the wall clock, so the loop was recorded in real
  time at 30 fps at 1200×704 (`BAYLEE_DEV_SCALE=0.8333333`), in a quiet
  moment of the machine. Facing away from the camera, she walks
  1.4 s towards it (`S` held) and 1.4 s back (`W`) to the very spot she
  started from. Of three takes the second was used: all 162 slots
  captured, frame spacing 29–36 ms. Its first frame, black like every
  take's, was dropped. The world's pictures may be shown on the website
  (owner, 18.12.2026, `docs/legal.md`).

Each frame loses its bottom pixel row and is scaled uniformly (Lanczos) to
1200×703 and 640×375. A loop's last 12 frames
are cross-faded into its first ones, so it plays on
without a cut. They were encoded with ffmpeg 9.1, SVT-AV1 4.3.0 and
cwebp 1.6.0 (`-c:v libsvtav1 -preset 4 -b:v RATE -g FRAMES -svtav1-params
tune=0:rc=1`), as `cargo tools site film` does now.

The encoder settings are the Bughunter sleeve rate tests': variable bit
rate, preset 4, visual-quality tuning, one key frame per loop. Each rate is
the lowest at which a 4× crop of the card text and the backgrounds shows
no loss beside the master; VMAF against the master is given for
comparison. The Adventure scene is harder to compress: its camera follows
the hero across fine cobblestones, foliage and particles, so its rate is
the lowest at which a 1:1 crop of the hero and the stones shows only a
slight softening and no block, and its VMAF stays near 78 even at
2,200 kbit/s.

| File | Frames | Rate (kbit/s) | Size | VMAF |
| --- | --- | --- | --- | --- |
| `shot-table-entrance.avif` | 128 (4.3 s) | 250 | 99,195 B | 95.4 |
| `shot-table-entrance-640.avif` | 128 | 120 | 44,819 B | 95.7 |
| `shot-adventure.avif` | 149 (5.0 s) | 1,300 | 1,005,066 B | 77.6 |
| `shot-adventure-640.avif` | 149 | 500 | 347,928 B | 80.0 |

## How the older scenes were made

The client was built from the tag with the `dev-control` harness
(`--profile ci-release`) and driven passively, without sound, in a
1440×844 window at scale 2. Each 2880×1688 frame loses its bottom pixel
row and is scaled uniformly (Lanczos). AVIF: ffmpeg with `libsvtav1`
(preset 4; stills CRF 18, loops CRF 26; yuv420p). WebP: `cwebp -q 80 -m 6`.

## Making new ones

Since 18.12.2026 a new picture with cards is dealt from the showcase decks
(`data/decks/showcase/`), whose every printing is pinned and is no Universes
Beyond card, and `cargo tools site showcase --fetch-bulk` passes before the
picture is committed. The commands for a four-player ring and a duel are in
`docs/dev/media.md` §"Pictures for publication".
