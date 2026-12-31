# The forty worlds under the table

[Publishing signed media](../../../docs/dev/media.md) · [Sizes in bytes](sizes.md) · [Reviewed files](../../../media/planes.tsv)

All forty paintings and loops were made for Baylee on **30 December 2026**
through Higgsfield. Nano Banana 3 (`nano_banana_3`, Places, 16:9, 2K)
made the paintings from words alone. Kling 4.0 used each painting as
both the start and the end image of a six-second, 1080p shot. The names
identify the cards. No Wizards artwork, card scans, symbols or logos
were supplied or used.

Under [Higgsfield's terms](https://higgsfield.ai/terms-of-use-agreement)
§4.4 the provider claims no ownership of inputs or outputs. No exclusive
rights are claimed here. Keep the outputs and data derived from them out
of AI training (§5.2(iv)). The provider gives no guarantee of originality
(§13.2). See [the review of the vista loops](../../../docs/history/2026-12-legal.md#vista-loops-from-higgsfield--4-december-2026).

## From the originals to the public files

Keep the numbered PNGs, MP4s and job records outside Git. In the source
directory `stills/NN.png` is the painting and `loops/NN.mp4` is the matching
shot. Row NN of `worlds.tsv` names it. Numbers start at 01. The name in
column two resolves to a permanent Oracle ID in the card ledger.

Run at the repository root with FFmpeg 8.0.1, FFprobe, SVT-AV1 2.3.0,
libaom and libx265 on the path. Use fresh output directories. `SOURCE`
below is the source directory.

```sh
mkdir -p target
rustc --edition 2024 -O art/baylee/planes/encode.rs -o target/encode-planes
rustc --edition 2024 -O art/baylee/planes/review.rs -o target/review-planes
rustc --edition 2024 -O art/baylee/planes/compare.rs -o target/compare-planes
nice -n 10 target/encode-planes SOURCE target/encoded
nice -n 10 target/review-planes target/encoded 1 40 > target/seams.tsv
nice -n 10 target/compare-planes SOURCE target/encoded target/crops > target/scores.tsv
cargo tools planes pack SOURCE/worlds.tsv target/encoded target/planes
```

[The encoder](encode.rs) keeps 144 frames at the original 24 fps and
drops audio and the repeated endpoint. The first and last quarter seconds
ease into the painting with a cosine blend. The poster comes straight
from `stills/NN.png` through the same full-frame Lanczos scale as the
painting at each end. All files use limited-range BT.709, 8-bit 4:2:0.
The shader mutes Fields of Summer (10). The file retains its colours.

| Output | Desktop, 1920 × 1080 | Phone, 1280 × 720 |
| --- | ---: | ---: |
| AVIF poster, libaom | ≤ 400,000 bytes | ≤ 150,000 bytes |
| AVIF sequence, SVT-AV1 preset 6 | ≤ 4,000,000 bytes | ≤ 1,000,000 bytes |
| HEVC MP4, x265 medium | ≤ 5,000,000 bytes | ≤ 1,500,000 bytes |

[The review pass](review.rs) checks the HEVC sample table and movie
duration before correcting any extra composition delay in the media
header. It checks colour tags and size and decodes every frame. Each
row gives the file, the mean absolute difference between the poster and
frame zero in Y, U and V, then the luma difference across the seam and
the largest luma step between successive frames. All are measured at
delivery size in 8-bit levels.

The forty worlds total 325,386,407 bytes. The largest poster-to-film
difference was 3.10 luma levels (The Hippodrome, phone AV1). The largest
loop seam was 2.89 levels (Fields of Summer, phone AV1). See the
[client contract](../../../docs/dev/media.md#client-contract-for-the-first-rollout)
for the slot order used by the encoder's per-world CRF table.

| Rendition | Mean bytes | Maximum bytes |
| --- | ---: | ---: |
| Desktop poster | 215,602 | 394,373 |
| Desktop AV1 | 2,451,580 | 3,292,265 |
| Desktop HEVC | 3,588,381 | 4,990,688 |
| Phone poster | 93,027 | 142,727 |
| Phone AV1 | 698,282 | 994,456 |
| Phone HEVC | 1,087,789 | 1,488,735 |

## Detail at full size

[The comparison](compare.rs) covers the five largest source films at
equal resolution and duration. Murasa adds a close look at
foam and leaves. Each PNG shows a 480 × 360 crop at three seconds,
source on the left, AV1 in the middle and HEVC on the right, one image
pixel per display pixel at 100%. The scores are FFmpeg SSIM (`All`) at
1920 × 1080 against the first 144 source frames, including the two
intentional blends. The last column of `scores.tsv` also gives the mean
over the untouched motion alone, frames 6 through 137.

| World | AV1 | HEVC |
| --- | ---: | ---: |
| 23 · The Maelstrom | 0.988453 | 0.988547 |
| 10 · Fields of Summer | 0.987386 | 0.986548 |
| 11 · The Fourth Sphere | 0.990490 | 0.988773 |
| 31 · Raven's Run | 0.990010 | 0.988553 |
| 26 · Naar Isle | 0.991033 | 0.988975 |
| 25 · Murasa | 0.992417 | 0.990993 |

Check the fine strands crossing the vortex, the wheat and mill stream,
the gear teeth, the leaves around the ravens, the sparks above the lava
and the white edges of the falls. The Maelstrom and Raven's Run use
finer quantisation in both codecs. For Fields of Summer and The
Hippodrome, disabling temporal filtering in AV1 keeps the fine grain
visible at the cut.

## Prompt and job records

The quoted prompts expand the five phrases of each row in the common
composition template. The five `SAMPLE` rows (08, 14, 19, 26, 32) have
only a subject, a job ID and that template in the source records. Their
descriptions below are visual notes. The original PNGs match the five
named samples byte for byte.

The still and film job lists pair each number with an ID. The design
notes refer to the sample record for Kling's start and end images,
duration and resolution. The motion analysis measures changes between
frames. None of these records gives the wording of a film prompt.

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of [place]. Composition is essential: [band] runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with [centre] in the very centre. The upper third and the lower third are calm [ground] with low contrast, only [small details] at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 01 · Academy at Tolaria West (`academy`)

Nano Banana 3 `ef5f9a73-b679-439a-8818-a81206c0b8e4` · Kling 4.0 `d947c41d-d924-4a18-b53d-81e561a1af3a`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of an academy of mages on a rocky island coast. Composition is essential: a row of blue-roofed towers, crystal domes, libraries and canals runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a great round observatory with a glowing blue star dial in the very centre. The upper third and the lower third are calm dark blue sea and wet rock with low contrast, only small boats and surf at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 02 · The Aether Flues (`flues`)

Nano Banana 3 `744195a8-17e3-4ab6-96e3-5f1588535a8c` · Kling 4.0 `8011996e-f234-49b4-b70a-ec3122b584b2`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a realm of streaming luminous gas. Composition is essential: rivers of glowing blue and violet vapour pouring between broken rock rings runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a vast swirling well of light from which all streams rise in the very centre. The upper third and the lower third are calm dark slate haze with low contrast, only small drifting rock shards at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 03 · Agyrem (`agyrem`)

Nano Banana 3 `19640f91-16cc-4fee-bce7-924556bf048b` · Kling 4.0 `840a52a1-80c3-4499-bcea-eebd9f8d34e1`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of the ghost quarter of an old gothic city. Composition is essential: pale translucent spires, bridges and arcades that glow from within like spirits runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a ghostly white cathedral with a round rose window seen from above in the very centre. The upper third and the lower third are calm grey slate roofs sunk in fog with low contrast, only a few leaning chimneys at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 04 · Bant (`bant`)

Nano Banana 3 `16458a8d-5a54-49b3-9c66-f9917757fb63` · Kling 4.0 `4fb34b83-b090-4dfa-afcc-c66f95a5459f`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a sunlit realm of knights and wheat. Composition is essential: white castles, stone bridges and orchards along a clear blue river runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a round white fortress with ring-shaped gardens and golden domes in the very centre. The upper third and the lower third are calm soft golden-green meadows with low contrast, only small groves at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 05 · Cliffside Market (`market`)

Nano Banana 3 `7189b462-604e-4ebf-94df-ffa6922fe5a7` · Kling 4.0 `3d31a469-8a88-4ab8-98a7-5d360656760d`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a market town hanging over a deep gorge. Composition is essential: colourful tent roofs, rope bridges, awnings and lanterns spanning the gorge runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a round bazaar square with striped canopies and a fountain in the very centre. The upper third and the lower third are calm red-brown rock plateau with low contrast, only a few ladders and huts at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 06 · The Dark Barony (`barony`)

Nano Banana 3 `be6c485d-f5fe-4049-90ad-aa68a5703754` · Kling 4.0 `e778d746-cb8b-46b9-9d15-509e37322837`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a cursed land at dusk. Composition is essential: a blood-red river with dead trees, gallows hills and burnt villages along it runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a black castle with sharp towers and red lit windows in the very centre. The upper third and the lower third are calm grey-brown dead fields with low contrast, only circling crows at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 07 · Eloren Wilds (`eloren`)

Nano Banana 3 `c95f648d-f4cb-4aae-bff0-0cc424cf1d17` · Kling 4.0 `b24cb6c0-0636-4277-a58e-530776fd20b8`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a wild enchanted flower country. Composition is essential: springs, giant glowing blossoms and drifting rainbow pollen along a winding brook runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a crystal spring in the middle of enormous petals in the very centre. The upper third and the lower third are calm deep green tall grass with low contrast, only single glowing flowers at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 08 · The Eon Fog (`fog`)

Nano Banana 3 `5a7ac9c8-b19d-4991-8b2a-241ddf58f826` · Kling 4.0 `d68f4cf7-dee3-485f-af89-2c3b2ffbfa8a`

Sample fog. A spiral of light joins broken stone rings in a sea of violet mist. The description records the picture. Only the common prompt template survives.

### 09 · Feeding Grounds (`feeding`)

Nano Banana 3 `325187e3-f034-449f-ac38-ef19dcbb326f` · Kling 4.0 `55f95901-5524-4749-84b8-7d78ca860394`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a primeval savanna of giant beasts. Composition is essential: a muddy river with watering holes, huge footprints and herds of enormous horned beasts runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a great round watering hole beside the gigantic ribcage of a dead beast in the very centre. The upper third and the lower third are calm tawny grass and scrub with low contrast, only a few acacia trees at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 10 · Fields of Summer (`summer`)

Nano Banana 3 `833edc45-5d63-4cb9-b2a0-ddb39d70fdca` · Kling 4.0 `15d445ed-5012-43cd-b8a9-05076dcf1b51`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of an endless midsummer countryside. Composition is essential: a shining brook with watermills, hedges and blooming flower strips runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a huge round flower garden laid out like a sun in the very centre. The upper third and the lower third are calm ripe golden wheat fields with low contrast, only small haystacks at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 11 · The Fourth Sphere (`sphere`)

Nano Banana 3 `23c33221-066f-47ce-a223-c37a46df66c5` · Kling 4.0 `dc452500-bbf3-41a3-85f0-4fc44f5f6167`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a buried layer of an evil machine world. Composition is essential: black furnaces, smokestacks, rusted gears and channels of black oil with sickly green light runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a giant pit of turning gears over a green glowing oil lake in the very centre. The upper third and the lower third are calm rusted black metal plates with low contrast, only thin green vapour at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 12 · Glimmervoid Basin (`glimmer`)

Nano Banana 3 `32ff06c3-668b-483b-82c7-552bd2e50560` · Kling 4.0 `e55b190f-01e8-4a86-8483-fff740452153`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a plain made wholly of metal. Composition is essential: mirror-bright six-sided plates and silver ridges with rainbow reflections runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a great polished bowl that gathers all light in iridescent rings in the very centre. The upper third and the lower third are calm dull grey brushed metal with low contrast, only single upright metal blades at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 13 · Goldmeadow (`goldmeadow`)

Nano Banana 3 `a7a6b04f-d734-4519-bd94-1e09252ea0ba` · Kling 4.0 `5734d177-fad7-4c1d-a3c5-28916e968488`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a storybook country of small folk. Composition is essential: tiny round thatched houses, crooked bridges, lantern strings and vegetable gardens along a stream runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a village green with an enormous old blossoming tree in the very centre. The upper third and the lower third are calm golden-green pasture with low contrast, only white sheep at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 14 · The Great Forest (`greatforest`)

Nano Banana 3 `f71dc17d-4a60-469b-9633-a409d227c537` · Kling 4.0 `d280bb15-1658-404b-9cb3-8885682d4a43`

Sample forest. A luminous turquoise river flows around an ancient tree among bridges and deep green treetops. The description records the picture. Only the common prompt template survives.

### 15 · Grixis (`grixis`)

Nano Banana 3 `2b8c46fc-be88-4d57-8379-9b80df064c3a` · Kling 4.0 `1d1a8896-e2e1-4ab9-948c-e2b05ce86422`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a dying land of ash and bones. Composition is essential: a pale river of drifting souls between bone ridges and broken black towers under violet lightning runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a citadel built of giant bones and skull-shaped rock in the very centre. The upper third and the lower third are calm grey ash plain with fine cracks with low contrast, only dead twisted trees at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 16 · The Hippodrome (`hippodrome`)

Nano Banana 3 `eea10993-3c8c-40fd-9c5a-5398d3522092` · Kling 4.0 `29599685-a3fa-4cd5-a8cf-b0080d12477b`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a sunny classical coast of marble. Composition is essential: a grand marble race arena with long tracks, columns and terraces, stretching from edge to edge runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with the oval heart of the arena with a golden obelisk and a mosaic in the very centre. The upper third and the lower third are calm pale dry terraces with olive trees with low contrast, only small white villas at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 17 · Immersturm (`immersturm`)

Nano Banana 3 `b74769a4-9902-46d4-a870-b59d7e9aea01` · Kling 4.0 `92b7724d-73cd-4fca-97a8-f15c198c074e`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a world of never-ending storm. Composition is essential: jagged black peaks among churning storm clouds and crimson lightning runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with the enormous spiral eye of a thunderstorm glowing red in the very centre. The upper third and the lower third are calm dark heavy cloud with low contrast, only single lightning flickers at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 18 · Isle of Vesuva (`vesuva`)

Nano Banana 3 `b394cb22-96c4-49d4-b802-e7faa249786c` · Kling 4.0 `c9f06964-c884-4734-b0e4-7de569944a80`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a shape-changing island. Composition is essential: a chain of islands whose left half is the exact mirror image of the right half, silver beaches, strange smooth towers runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a perfectly round mirror lake with a twin island in the very centre. The upper third and the lower third are calm dark teal sea with low contrast, only faint ring ripples at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 19 · Izzet Steam Maze (`izzet`)

Nano Banana 3 `d02d8db6-0694-4bc5-aa91-4c5fd258e588` · Kling 4.0 `d48c83f3-33d1-498c-a798-1d3d7cb70475`

Sample machine. Red and blue pipes converge on a round electric blue engine between dark metal buildings. The description records the picture. Only the common prompt template survives.

### 20 · Krosa (`krosa`)

Nano Banana 3 `08d84070-d207-40a9-b68f-182a879a4669` · Kling 4.0 `bf828775-812d-440b-b5ea-30bf7bc702cd`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of an overgrown autumn forest of monstrous roots. Composition is essential: colossal twisted roots, copper and rust-red crowns, toadstool rings and beast paths runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a gigantic mossy ring of roots around a dark glowing hollow in the very centre. The upper third and the lower third are calm dim brown-green undergrowth with low contrast, only fallen leaves at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 21 · Lethe Lake (`lethe`)

Nano Banana 3 `86bd930f-c46b-4fdf-acaf-c339fc5c8dab` · Kling 4.0 `342ba7c4-21ef-42a3-8213-e8a411c3b45c`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a still lake that makes one forget. Composition is essential: pale silver water with drowned statues, broken columns and white mist runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a slow silver whirlpool with a half-sunken stone face in the very centre. The upper third and the lower third are calm grey reeds and soft fog with low contrast, only bare white trees at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 22 · Llanowar (`llanowar`)

Nano Banana 3 `01ebecc4-a981-4e82-bd3e-7f297fe470fa` · Kling 4.0 `4100eeed-142f-4745-8c79-8085c59e65df`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a kingdom of tree dwellers. Composition is essential: wooden platforms, rope walkways, round huts and warm lanterns high in the crowns of giant trees runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a great round hall built around the trunk of the oldest tree in the very centre. The upper third and the lower third are calm calm mid-green canopy with low contrast, only a few lantern lights at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 23 · The Maelstrom (`maelstrom`)

Nano Banana 3 `02217b33-b02f-4486-8ee3-66635ed56ce6` · Kling 4.0 `e9011401-25cb-4cce-bb04-0a896db78362`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of the place where all magic crashes together. Composition is essential: five streams of white, blue, black, red and green light tearing through shattered rock runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a huge vortex in which the five colours spin together in the very centre. The upper third and the lower third are calm deep indigo void with faint rock dust with low contrast, only small floating boulders at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 24 · Minamo (`minamo`)

Nano Banana 3 `2d31ccd6-ba55-4b46-806e-1a796b47aae3` · Kling 4.0 `7c8a98b1-41ee-4473-a6df-f9917c6af6c9`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a school of water magic at the foot of a great waterfall. Composition is essential: pagoda halls with curved roofs, arched bridges and lantern boats standing in clear water runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a round many-tiered pagoda on a shining pool with ring ripples in the very centre. The upper third and the lower third are calm deep blue water with slow foam with low contrast, only single water lilies at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 25 · Murasa (`murasa`)

Nano Banana 3 `9bd892a9-b617-48bf-bb25-30fc87df2ae1` · Kling 4.0 `586dae5e-3468-4d07-89b1-20880f3c28a4`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a land of sheer cliffs and jungle. Composition is essential: table mountains with waterfalls, hanging vines, gorges and giant ferns runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a cliff-top lake from which waterfalls fall on all sides in the very centre. The upper third and the lower third are calm dense dark jungle with low contrast, only low mist at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 26 · Naar Isle (`naar`)

Nano Banana 3 `d5a3deb9-5544-4713-ae70-e0c56dc503a1` · Kling 4.0 `33a210d1-475e-43bb-8812-9e909fbf03d2`

Sample lava. A river of lava crosses black rock through a volcanic crater, with surf at the edges. The description records the picture. Only the common prompt template survives.

### 27 · Naya (`naya`)

Nano Banana 3 `6f19de06-f738-473e-b980-b58c7e647f41` · Kling 4.0 `b34153c1-b860-4820-918d-e3cbf578aa13`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a warm mountain jungle of sun worshippers. Composition is essential: stone terraces, gold-roofed temples, orchid gardens and huge peaceful beasts on a processional road runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a stepped sun temple with a golden disc on its top in the very centre. The upper third and the lower third are calm lush misty jungle green with low contrast, only bright birds at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 28 · Otaria (`otaria`)

Nano Banana 3 `d7beb710-38e5-4b96-8b69-98bb8a330c7e` · Kling 4.0 `8c7ca419-f018-4da1-9346-a28bc503c91b`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a war-torn dry continent. Composition is essential: cracked earth, ruined walls, craters with violet glowing scars and abandoned siege works runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with an enormous ruined fighting pit with broken stands in the very centre. The upper third and the lower third are calm ochre steppe with low contrast, only dust trails at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 29 · Panopticon (`panopticon`)

Nano Banana 3 `9fa1168c-af19-49e9-bd02-88565b9e5e4d` · Kling 4.0 `3f3cb850-82fd-45e0-86fb-6ba5e3925e3d`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a watchful metal fortress. Composition is essential: rings of steel walkways, glass tubes and beams of cold white-blue light runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a gigantic round glass lens in a tower that shines like an eye in the very centre. The upper third and the lower third are calm steel-grey plates with low contrast, only small blue signal lamps at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 30 · Pools of Becoming (`pools`)

Nano Banana 3 `85917df2-dff0-4555-902b-80bb99ef9fec` · Kling 4.0 `126b162c-4627-4917-bfcc-eb51e7f8facb`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a silent place of meditation beyond the world. Composition is essential: a chain of luminous round pools, each in another colour, joined by thin streams of light runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a great pool with slow golden and azure rings in the very centre. The upper third and the lower third are calm black mirror-smooth water with faint stars with low contrast, only single floating stones at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 31 · Raven's Run (`raven`)

Nano Banana 3 `feb5281a-975d-46e5-a5a7-17543cb4d30d` · Kling 4.0 `f73a0c88-8c7a-48df-bfae-15e967d26d9a`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a gloomy fairy-tale moor at night. Composition is essential: thorn hedges, crooked fences, pale mushrooms and a black brook under moonlight, flocks of ravens runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a huge hollow crooked tree with pale light inside, circled by ravens in the very centre. The upper third and the lower third are calm blue-grey heath with low contrast, only small will-o'-the-wisps at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 32 · Sanctum of Serra (`serra`)

Nano Banana 3 `2aca13bc-7195-429d-912e-cc44c3f8321a` · Kling 4.0 `bb59d091-3f94-4828-9fcb-30f03bf63595`

Sample sky. Bridges between floating islands join a round white sanctuary over golden clouds and waterfalls. The description records the picture. Only the common prompt template survives.

### 33 · Sea of Sand (`sand`)

Nano Banana 3 `6e7f5e01-5f23-48ac-b0bc-dce33164e445` · Kling 4.0 `f62e5a61-1b90-4177-bfb2-5243c8f699c4`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of an endless desert. Composition is essential: a caravan road with half-buried palaces, turquoise domes and palm oases runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a round oasis with a blue lake and a domed palace in the very centre. The upper third and the lower third are calm soft long dunes with low contrast, only single rock needles at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 34 · Shiv (`shiv`)

Nano Banana 3 `5281b471-7dbe-4272-ae8c-c9dcb66a8f2e` · Kling 4.0 `fcb9d838-07aa-4a6c-b351-2acde5641942`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a land of fire and dragons. Composition is essential: red canyons with glowing cracks, dragon nests with gold and eggs, basalt towers runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a crater nest with a great red dragon asleep around it in the very centre. The upper third and the lower third are calm dark red-brown rock with low contrast, only thin smoke at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 35 · Skybreen (`skybreen`)

Nano Banana 3 `ca1170fe-b7da-4390-9fe3-5b5e9034562c` · Kling 4.0 `2abede8c-3c40-4244-ab2d-963dda3e0200`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a frozen high country. Composition is essential: ice bridges, snow-covered shrines and frozen rivers under green and violet northern light runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a round frozen lake with an ice temple and glowing cracks in the very centre. The upper third and the lower third are calm bluish snow plain with low contrast, only bent snow pines at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 36 · Sokenzan (`sokenzan`)

Nano Banana 3 `3004ee73-02d3-4fcf-98c3-b1ab29d55e81` · Kling 4.0 `3a3a331c-4e31-411f-b000-89357e8a2061`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a wild red mountain range. Composition is essential: mountain forts with curved red roofs, torches, pine trees and steep stairways along a ridge runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a round hill fortress with a great bonfire in its yard in the very centre. The upper third and the lower third are calm grey-red rock slopes with low contrast, only low cloud at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 37 · Stronghold Furnace (`furnace`)

Nano Banana 3 `f433edbf-393f-45b2-bb0f-a081579ede77` · Kling 4.0 `8fa99556-2d4b-4b86-aedc-bf599c9c65dc`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of the inside of a hollow fire mountain. Composition is essential: channels of molten metal, black chains, cranes and iron bridges runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a colossal round furnace full of white-hot metal in the very centre. The upper third and the lower third are calm black iron floor with low contrast, only falling sparks at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 38 · Turri Island (`turri`)

Nano Banana 3 `ae58eb16-4094-4b00-905e-2d7ca57b9e6f` · Kling 4.0 `d79da003-fca1-4d97-857c-1b31f2ccd7f1`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of a chain of steep tropical islands. Composition is essential: palm slopes, white beaches, turquoise lagoons and coral reefs with whales passing runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a horseshoe island around a bright lagoon with a sleeping giant turtle in the very centre. The upper third and the lower third are calm deep blue-green ocean with low contrast, only small foam lines at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 39 · Undercity Reaches (`undercity`)

Nano Banana 3 `c6bbadfc-2840-40bd-a1f1-19d696f44e6e` · Kling 4.0 `fa982e9e-f8b0-4d99-9d36-4c1b97cfcbf9`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of the drowned foundations of a huge city. Composition is essential: a green lit canal with mouldy arches, stairways, barges and glowing fungus runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a great round sunken well with spiral stairs down into green light in the very centre. The upper third and the lower third are calm dark wet brick vaults with low contrast, only dripping water rings at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.

### 40 · Velis Vel (`velis`)

Nano Banana 3 `3f094d3e-6991-49b6-a255-df4e28ab1526` · Kling 4.0 `38849f56-d1c5-4833-8c6e-75f41ab6cc07`

> Straight-down bird's-eye view, camera looking vertically at the ground from very high above, of caves where every shape flows into another. Composition is essential: glowing blue-green pools, soft pearl-like stones and crystal growths that seem half melted runs as one horizontal band across the exact middle of the picture from the left edge to the right edge, with a round grotto lake whose light forms slow changing patterns in the very centre. The upper third and the lower third are calm dark smooth cave rock with low contrast, only tiny glow-worms at the far left and far right edge. Rich painterly fantasy concept art, highly detailed in the middle band, deep colours. No people, no text, no symbols, no border, no horizon.
