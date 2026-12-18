# Website pictures

Three scenes are recordings of **0.4.2-beta.o1**, made on 18.12.2026:

| Scene | What it shows | Card images |
| --- | --- | --- |
| `shot-hero` | loop: the 3D table in the ring, a four-player Commander game against three house AI chairs, turn 1: three attackers declared at one opponent, the own hand below | yes |
| `shot-table-entrance` | loop: the five-second table entrance of the same four-seat table, the players and their decks | no |
| `shot-adventure` | loop: Adventure, a fresh hero walking across the plaza of Sonnenhain and back among the townsfolk Mira, Arel, Ida and Tavi | no |

`<name>.avif` is an animated AVIF at 30 fps and `<name>.webp` a still
poster from the same loop, for reduced motion and for browsers without
animated AVIF; the same at 640×375 as `<name>-640.*`. How they were made
is in §"The 0.4.2 scenes" below. The other scenes are older.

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
| `shot-deck-builder` | the deck builder: a 100-card Commander deck, a pool search in the grid view and the mana curve | yes |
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

The card images in `shot-hero`, `shot-table-duel`, `shot-table-ring`,
`shot-game-log` and `shot-deck-builder` (every size and format, loops and
stills) are
© Wizards of the Coast, provided by [Scryfall](https://scryfall.com). They
are not covered by this repository's licence (AGPL-3.0); they are shown as
unofficial Fan Content under Wizards of the Coast's
[Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy).
The cards appear as the game draws them, only scaled uniformly: none is
dimmed, tinted, covered or clipped, nothing of ours lies on a card, and no
Universes Beyond card appears. Every place that shows these pictures
credits "Card images: Scryfall · © Wizards of the Coast" next to them,
stays free, and says that it is unofficial Fan Content: "Portions of the
materials used are property of Wizards of the Coast." (`docs/legal.md`,
"Recordings of the game show its card images"). The lobby, room,
challenge, table-entrance and Adventure screenshots show no card.

The logo, the painting and `og.jpg` are Baylee's own (`docs/legal.md` §10).

`baylee-icon-20.png` is the icon
(`crates/baylee-client/assets/brand/baylee-icon.png`) at 20×20, for forum
signatures that allow no taller image (slightlymagic.net).

## The 0.4.2 scenes

The clients were built with
`cargo build --locked --profile ci-release -p baylee-client -p baylee-engine-local --features dev-control`
and driven passively through their harness, without sound, with fresh
profile directories and the harness pointer parked off every card and
control. The owner's 4K display was not connected; with his consent the
windows stood on the MacBook's built-in screen, at the older scenes'
logical size of 1440×844, so the layout is the same. Loop frames come from
the harness's own recorder (`POST /recording/start`, lossless PNGs).

- `shot-hero` (client from `main` at `a6692b613c`, the 0.4.2-beta.o1 code
  with the showcase decks): an offline room with four Commander seats and
  the house AI in three chairs, dealt from the showcase decks
  (`BAYLEE_DEV_DECKS="ring-sheoldred;ring-lyra;ring-ryusei;ring-tatyova"`,
  `BAYLEE_DEV_SEED=1218`, the room opened with `cargo tools shell press` as
  in `docs/dev/media.md` §"Pictures for publication"). The boards come from
  those decks through `BAYLEE_DEV_SEAT_BOARD` and `_HAND`: creatures with
  no keyword icon and no attack trigger, and one copy of each land per
  seat, so no icon, pile counter or stack panel lies over a card. Three
  attackers are declared at one opponent; the loop is the own priority
  right after that (the arrows, glows and table light move), with an
  empty stack and no dialog open. It was recorded at scale 1.5
  (2160×1266) with the game clock slowed to a fifth
  (`POST /timescale {"speed":0.2}`) and the recorder at 6 fps: 166 frames
  at 30 fps of game time, without a gap (frame spacing 21–45 ms, mostly
  31–35). `cargo tools site showcase --fetch-bulk` passed, and every
  printing in the game record, the drawn card included, was looked up on
  Scryfall (set, security stamp, promo types): none is Universes Beyond.
- `shot-table-entrance` (the same client and room): the entrance's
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
1200×703 and 640×375. A loop's last 15 frames (hero) or 12 frames
(entrance, Adventure) are cross-faded into its first ones, so it plays on
without a cut. The hero at 1200×703, with ffmpeg 9.1, SVT-AV1 4.3.0 and
cwebp 1.6.0:

```sh
ffmpeg -framerate 30 -pattern_type glob -i 'frame-*.png' -filter_complex \
  "[0]format=rgb24,crop=2160:1265:0:0,scale=w=1200:h=703:flags=lanczos,split[a][b];
   [a]trim=start_frame=15,setpts=PTS-STARTPTS[body];[b]trim=end_frame=15,setpts=PTS-STARTPTS[head];
   [body][head]xfade=transition=fade:duration=0.5:offset=4.533333" -c:v ffv1 -pix_fmt rgb24 master.mkv
ffmpeg -i master.mkv -vf "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p" \
  -c:v libsvtav1 -preset 4 -b:v 500k -g 151 -svtav1-params tune=0:rc=1 \
  -colorspace bt709 -color_primaries bt709 -color_trc iec61966-2-1 -color_range tv shot-hero.avif
ffmpeg -i master.mkv -vf "select=eq(n\,75)" -frames:v 1 poster.png
cwebp -q 80 -m 6 poster.png -o shot-hero.webp
```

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
| `shot-hero.avif` | 151 (5.0 s) | 500 | 254,708 B | 96.9 |
| `shot-hero-640.avif` | 151 | 250 | 137,240 B | 97.2 |
| `shot-table-entrance.avif` | 128 (4.3 s) | 250 | 99,195 B | 95.4 |
| `shot-table-entrance-640.avif` | 128 | 120 | 44,819 B | 95.7 |
| `shot-adventure.avif` | 149 (5.0 s) | 1,300 | 1,005,066 B | 77.6 |
| `shot-adventure-640.avif` | 149 | 500 | 347,928 B | 80.0 |

A gallery of sleeves and playmats was not recorded. The real designs are
private artwork that only the live Baylee Central serves, so a local stack
has none of them. The client's offline appearance fixture shows example
designs cut from the world art, under made-up names, and none of them is
an item anyone can own. A real gallery is to be recorded from the live
Central.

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
