# The chat stickers

[Publishing signed media](../../../docs/dev/media.md#chat-stickers) · [Reviewed files](../../../media/stickers.tsv)

Twenty animated stickers of one mascot, a round night-blue kitten in a short
cloak, made for Baylee on **1 January 2027** through Higgsfield. GPT Image 2.6
(`gpt_image_2_6`, medium, 1K) drew the mascot from words alone, its final sheet
from that first drawing, and the twenty stills with the sheet as their only reference
picture. Kling 3.0 Omni (Frames)
(`kling_o3_flf`, standard, 960 × 960, 3 s, silent) animated each still with the
same picture as its first and its last frame.

No picture of anyone else was supplied. The prompts name no character, brand or
artist. The set shows no Wizards of the Coast artwork, symbols, card frame or
card back. Its cards are blank parchment with a plain amber disc. There are no
letters or digits in any picture.

Under [Higgsfield's terms](https://higgsfield.ai/terms-of-use-agreement) §4.4 the
provider claims no ownership of inputs or outputs. No exclusive rights are
claimed here. Keep the outputs and data derived from them out of AI training
(§5.2(iv)). The provider gives no guarantee of originality (§13.2). These
sections are cited from the repository's own review (`art/baylee/planes/README.md`,
30 December 2026). They were not read again for this set.

Cost: 93.5 credits, of them 4.5 for the sheet and its three trials, 20 for the stills,
60 for the loops in use and 9 for three takes that were replaced.

## Jobs

The order is the order of the numbers in the table of reviewed files.

| Name | Loop, bytes | Still, bytes | Still's job | Loop's job |
| --- | ---: | ---: | --- | --- |
| wave | 213,479 | 225,287 | `c5561acc-6af9-4937-9838-c3de296f4bc4` | `f162ee61-3253-44c4-af1c-906d1ff2ec27` |
| thumbs-up | 225,295 | 241,159 | `789bb874-3539-4a34-8ece-5683f1c2f5f6` | `c0c40f7f-b6e3-4e25-82be-004a6b9dd8a4` |
| laugh | 214,711 | 261,645 | `be68df59-a7e6-45af-bfab-9614fdb5daea` | `a3bf1ce1-b6bc-4bb9-ab05-a67cf65d072d` |
| cry | 219,802 | 272,782 | `d6eacf8b-611b-40e9-9d04-dc7cbd43e357` | `3f29cf65-5d73-4fb3-b0b4-96c3e98ac88a` |
| think | 173,969 | 222,108 | `a682d494-fe62-4364-b194-ffc05509f25e` | `e4094776-f5c0-4769-a130-40a30bbf0ada` |
| sleep | 107,250 | 307,791 | `7a8c71ec-4dcf-47c5-867f-c82b6edae098` | `32a350b5-cae9-42f4-8a20-63b6dc1e906f` |
| shock | 198,616 | 282,323 | `744d8e7c-b1dc-4f75-8d69-a38fee25ef30` | `2ebb2744-c2de-4ee0-b49f-ddf4e44ba03b` |
| angry | 224,217 | 237,425 | `f325ea35-b273-4099-b7f1-ced0ef1d0d2e` | `71f63f12-f59b-47b8-8c5d-b3008b9052b2` |
| love | 148,982 | 258,552 | `cfc07f88-4c7c-4ecf-af00-e506126763a0` | `911e5115-972d-46e1-9c5a-ce862efe6c47` |
| victory | 228,981 | 215,470 | `02708b25-1467-4874-bfe9-df244fa9e46d` | `5f719aab-62c8-4d40-9a9b-312690630525` |
| defeat | 181,479 | 314,814 | `1f1e075a-8943-405f-a996-8f7c5ca8fb75` | `44d593b6-6094-4ba3-aba9-a3682db47af3` |
| applause | 151,177 | 213,347 | `d79b6bd3-b5e3-4918-b6aa-a553d00715c4` | `dffdb9e1-a426-4484-acf5-c748d2171c81` |
| lucky-draw | 226,849 | 268,770 | `ce1ec724-59b8-4e83-b67c-535cc2db6fb4` | `a6390258-16ff-4388-8191-399e74b78780` |
| empty-pockets | 201,231 | 271,993 | `9a75cad0-d0d1-41f8-a474-8ea084550eb3` | `c6b7c946-4145-422c-a020-611277ebf8f5` |
| please | 219,040 | 279,688 | `502ae202-2f7d-442e-8a98-92b82379c162` | `af55428a-7580-403b-ac5a-002154937849` |
| cheers | 206,816 | 297,893 | `da69fed7-8baf-4c61-a47e-d82bd8e1f5d9` | `354a4938-8e01-49b5-b55d-8e8a8a143620` |
| shrug | 180,315 | 238,887 | `8acd597a-47d5-4901-8039-d78657f351d9` | `ab961e24-ce1e-4dfc-b20e-8fe2632563f0` |
| peek | 154,701 | 240,988 | `cac9a40d-cc8d-4244-826e-7c70337796e1` | `a0228f2b-6062-43e9-9d7b-51e187eb0999` |
| roll | 208,287 | 260,547 | `953fa7c6-6ed0-4026-96eb-504b8cf7572e` | `41556c30-55de-443f-8248-332a82c3e460` |
| farewell | 196,461 | 270,310 | `2c9a661a-813c-4a47-9c66-c9a924a8c602` | `96d78ee8-cebb-465e-a9f1-7e34867847f6` |

## From the originals to the files

Keep the originals and stills outside Git. Per picture, with FFmpeg and libaom:

- **Key.** Cut the green ground by colour difference. Nothing in the set is greener
  than it is red or blue. Take the green spill out of the edge.
- **Rim.** Compute the cream die-cut rim (#F7ECD4, 7 px at 512) from the matte.
  It is the same on every frame and covers the edge of the key.
- **Crop.** One crop for the whole loop, 512 × 512, the same for the still.
- **Loop.** Drop the repeated last frame and lead the last six frames back into the
  first. 72 frames in 3,000 ms. `shock` has 43, because the frames in which it blinked
  were left out. The file's clock has 24 ticks a second, one for each frame.
- **Retouch.** Recolour the shaded paw pads of `applause` and `please` from dark red
  to the pads' pink.
- **Format.** `avis`, 8-bit 4:2:0, limited range, BT.601 matrix, at most 250,000 bytes,
  with a second monochrome full-range AV1 track for the opacity (`auxl`), repeating for
  ever at 24 frames a second.
- **Check.** Name each file by its SHA-256 and run `cargo tools stickers check DIR`.

## Words

### The mascot's sheet, second pass over the trial `530eac39-a2f1-48b1-a8a2-0d0cd76fcb56`, job `4ed101ed-68b3-4037-b13f-0012b6a0d80a`

First pass: "Character reference sheet of one original mascot, the same small kitten drawn
four times side by side on one flat pure green background (#00FF00): front view standing,
three-quarter view standing, back view, and a large head close-up with a friendly open smile.
The mascot: a small, very round, chubby kitten standing upright on two short legs, big head
about half of its height, velvety night-blue fur, cream muzzle and cream chin, cream paw tips
and cream tail tip, big round glowing amber eyes with a soft white highlight, tiny dusty-rose
nose, short rounded ears with warm cream insides, short thick tail. It wears a short deep
indigo traveller's cloak reaching the hips, with a narrow warm amber hem line, hood down at
the back, held at the chest by one plain round polished amber clasp. Simple mitten paws
without human fingers. Style: storybook sticker illustration, soft painted shading, warm
lantern light from the left, cool blue shade on the right, clean bold readable silhouette,
thick confident shapes, few details, crisp edges against the background. Completely flat
uniform green background, no ground, no cast shadow, no text, no letters, no digits, no
labels, no logo, no frame." The other two trials with the same words were Seedream 5.5
(`075ca23b-6646-43d4-aed1-ccbebb78410b`) and Nano Banana 2 (`a5906a27-78cd-499b-b8d1-e11cd842a907`).

Second pass: "Redraw this reference sheet of the same round kitten with the same face,
proportions and painted style, with these changes. Fur colour: clear midnight blue, like the
sky just after dusk (about #2B4480 in the light, #1B2A56 in the shade), plainly blue and not
purple, not black. The short cloak: darker deep navy blue (about #16204A) with the narrow warm
amber hem line, clearly darker than the fur, same round amber clasp. Cream muzzle, cream
belly, cream mitten paws, cream tail tip, big amber eyes stay. Arrange on one row with
generous green gaps and a full green margin around everything: front view standing,
three-quarter view standing, head close-up laughing with open mouth and no cut edges, and at
the far right two small objects one above the other: the front of a blank card of plain warm
parchment with a slightly darker parchment edge and nothing on it, and the back of the same
card, plain warm parchment with one simple solid amber full-moon disc in the middle and
nothing else. Completely flat uniform pure green background #00FF00, no ground, no cast
shadow, no text, no letters, no digits, no symbols, no logo."

### Every still

> The same original kitten mascot as in the reference sheet: same round face, midnight-blue fur, cream muzzle, cream belly and cream mitten paws, big amber eyes, short deep navy cloak with the amber hem and the round amber clasp. One single kitten, drawn once. *[the still's own words]* Compact pose, whole figure inside the picture with both ears, tail and feet, filling about 80 percent of the square with a clear green margin on all sides. Exaggerated expression that still reads in a tiny thumbnail. Soft painted storybook shading, warm light from the left, crisp opaque edges, everything solid and opaque, no glow, haze or sparkle dust on the background. Completely flat uniform pure green background #00FF00, no ground, no cast shadow. No text, no letters, no digits, no punctuation marks, no symbols, no logo, no frame.

- **wave**: It stands and waves hello: one arm raised high beside the head with the open paw and its pink pads facing us, the other arm relaxed, head tilted, big happy open smile.
- **thumbs-up**: It stands and gives a thumbs up: one mitten paw held out large in front of the chest, closed like a fist with one single thick cream thumb pointing straight up, the other paw on the hip, one eye winking, proud grin.
- **laugh**: It sits on its bottom and laughs till tears come: eyes squeezed shut in two happy arcs, mouth wide open, head thrown back a little, both paws holding the belly, one thick solid light-blue tear drop at the outer corner of each eye.
- **cry**: It sits and cries a little river: big wet eyes, brows raised in the middle, wobbly open mouth, two thick solid light-blue streams of tears running from the eyes down both cheeks into one small solid light-blue puddle around its feet.
- **think**: It stands and thinks: one paw at the chin, the other arm crossed under the elbow, eyes looking up to the side, one brow raised, mouth pulled to one side.
- **sleep**: It sleeps curled up on an untidy little heap of upright playing-card shaped cards of plain warm parchment, most showing the blank front, two showing the back with one plain amber disc. Eyes closed, cheek on the paws, tail around the body, cloak like a blanket, peaceful smile.
- **shock**: It is shocked: every hair stands on end so that the whole outline of head, body and puffed-up tail is spiky, eyes huge and round with tiny pupils, mouth wide open, both paws raised beside the cheeks, the cloak flaring up, standing on its toes.
- **angry**: It is angry: cheeks puffed up, brows pulled down hard, mouth a tight pout, both paws in fists at its sides, one foot stamping, tail puffed up, and above each ear one small round solid grey-cream cartoon puff of smoke touching the ear.
- **love**: It hugs one big plump heart almost as large as its head: the heart is solid warm rose-red with an amber light inside it, both arms around it, cheek pressed against it, eyes closed in bliss, rosy cheeks.
- **victory**: It cheers and holds up a big shining golden cup with two handles high above its head with both paws: eyes bright, mouth open in joy, standing with legs apart. The cup is plain polished gold without engraving.
- **defeat**: It lies buried under a heap of upright playing-card shaped cards of plain warm parchment and gives up: only the head, resting flat with tired half-closed eyes and a crooked mouth, and one arm stick out of the heap; the paw holds a short wooden stick with one small plain white flag. The cards show their blank front, two show the back with one plain amber disc.
- **applause**: It stands and claps politely: both open paws meeting in front of the chest, palm to palm, one a little higher than the other, head slightly bowed, eyes gently closed, warm approving smile.
- **lucky-draw**: It draws the lucky card: in the lower paw it holds a thick neat deck of upright playing-card shaped cards of plain warm parchment, with the other paw it has just pulled one card high up above the deck. That one card is solid bright shining gold with a pale yellow middle and nothing on it. Eyes huge and sparkling, looking up at the card, mouth open in delight.
- **empty-pockets**: It stands and shows that it has nothing: with each paw it pulls a big cream-coloured pocket lining inside out from the left and right side of its cloak, both linings hang out empty like limp little bags, ears lowered, brows raised in the middle, small sad mouth, looking at us.
- **please**: It begs: sitting, both paws pressed together under the chin, head a little lowered, ears turned down, enormous round wet amber eyes with large white highlights looking up at us, tiny trembling mouth.
- **cheers**: It raises a big wooden mug with two dark iron bands and thick cream foam in a toast, arm stretched up and forward, other paw on the hip, wide happy laugh, rosy cheeks. The mug is plain.
- **shrug**: It shrugs: shoulders pulled up high, both arms spread out to the sides with open upturned paws showing the pads, head tilted, brows raised, mouth a crooked flat line.
- **peek**: It hides behind a fan of five upright playing-card shaped cards of plain warm parchment which it holds with both paws in front of its face: the fan covers nose and mouth, above it only the big curious eyes, looking to the side, and both ears are seen. All five cards show us their back: plain parchment with one plain amber disc in the middle. Body, feet and tail below the fan.
- **roll**: It rolls one big die: a twenty-sided crystal, an icosahedron almost as large as its head, polished solid lilac-blue crystal with flat triangular faces, all faces completely blank and smooth. The kitten leans forward and pushes it with both paws, the die tips over on one corner, excited open smile.
- **farewell**: It bows goodbye: body bent forward in a polite bow, one paw on the chest, the other arm stretched to the side holding a small brass lantern with a solid warm yellow light inside, eyes closed, gentle smile, tail raised.

### Every loop

> Hand-painted sticker animation of one kitten, a seamless loop: the motion is small, cyclic and clear, begins in the pose of the first frame and ends in exactly the same pose. *[the loop's own words]* The kitten stays in its place and keeps its exact design, colours and painted style; all props keep their shape. Everything stays inside the picture. Locked-off static camera, no zoom, no pan, no cut. The flat plain green background stays perfectly uniform and unchanged, no shadow, no light, no particles, no text, no new objects.

- **wave**: The raised arm stays up and the open paw waves left and right three times in a steady friendly rhythm, the head sways a little with it, one blink.
- **thumbs-up**: The kitten pushes its thumb up towards us twice with a little bounce of the whole body, winks, and nods.
- **laugh**: The kitten shakes with laughter, belly and shoulders bounce in a quick steady rhythm, the head rocks back and forth, the tear drops jiggle at the eyes.
- **cry**: The kitten sobs, the shoulders heave twice, the mouth wobbles, the streams of tears flow steadily downwards, the puddle ripples a little.
- **think**: The kitten taps its chin with the paw three times, the eyes wander from one side to the other and back, the tail tip swings.
- **sleep**: The kitten breathes deeply in its sleep, the back rises and sinks slowly once, one ear twitches, the tail tip lifts and lies down again.
- **shock**: The kitten trembles all over with fright, the spiky fur quivers, the pupils shake, the paws tremble beside the cheeks.
- **angry**: The kitten fumes, the cheeks puff up and sink twice, one foot stamps twice, the two smoke puffs above the ears shrink to half their size and grow back in the same rhythm.
- **love**: The kitten cuddles the heart and rocks gently from side to side once, the heart beats softly two times, growing and shrinking a little.
- **victory**: The cup stays at the height where it is and never rises higher. The kitten bends its knees a little and straightens them again twice in triumph, the cup comes down a little with it and returns to the same height, a gleam slides over the gold, the tail swings, the eyes stay open.
- **defeat**: The kitten waves the small white flag slowly left and right twice, sighs, the heap of cards rises and sinks a little with its breath, one slow blink.
- **applause**: The kitten claps its paws together four times in a calm even rhythm, the paws part a little and meet again, it nods gently once.
- **lucky-draw**: Both feet stay firmly on the spot. The arm with the shining golden card stays stretched up high and slowly tilts the card a little to the left and to the right twice, proud and calm, the body sways gently with it, the eyes stay wide open and glitter, the tail swings slowly. The deck in the other paw stays still.
- **empty-pockets**: The kitten shakes the two empty pocket linings twice, they flap limply, then it sighs, shoulders and ears sink and rise again.
- **please**: The kitten looks up at us pleadingly, rubs the pressed paws together twice, the big wet eyes shimmer and blink once, the ears droop a little and come back.
- **cheers**: The arm with the mug stays raised, the mug only tilts a little towards the kitten's face and back again twice in a toast and never goes further out or higher than in the first frame, the foam wobbles, the body bounces a little, the tail swings.
- **shrug**: The kitten lifts its shoulders and both open paws in a shrug, lets them sink a little and shrugs once more, the head tilts from one side to the other and back.
- **peek**: The kitten ducks down behind the fan of cards until only the ear tips show, then slowly peeks over it again, the eyes look to one side and the other, one blink. The cards stay still in its paws.
- **roll**: Both paws stay on the big crystal die and rock it slowly: it tips a little towards the kitten and back again twice and never goes further out than in the first frame, light glints on the blank facets. The tail stays raised close behind the body and only its tip curls a little.
- **farewell**: The kitten bows a little deeper and comes back up once, the lantern stays at its side and swings gently from its handle, the warm light in it flickers, the tail sways.
