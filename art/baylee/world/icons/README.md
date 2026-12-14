# Sonnenhain equipment, portraits and vista

The [client artwork](../../../../crates/baylee-client/assets/world/icons)
comes from six text-only Higgsfield generations on 13 and 14 December 2026.
The first four produced 1024 × 1024 PNGs and the last two produced
2048 × 2048 PNGs. No reference images, card data, real
people or other games' artwork were supplied. The portraits illustrate
ancestries. The 3D character preview shows the player's own choices.

## Equipment

Higgsfield GPT Image 2.6, high quality, job
`668b541b-8aa9-455a-ad25-96fe3fb7da55`. Source SHA-256
`ab89cc5cd113c089e7ca0642cf2d63a367594a3f19437c9706c35e9a140a33fb`.

The prompt asked for four equal oil-painted still lifes, lit from above
left against smoky charcoal, with ivory highlights and a clear silhouette
at small sizes. Gold leaves and a blue stone distinguish the Ring of Dew,
an oak-leaf cage surrounds the Lantern Charm's amber light, and the Trail
Boots have chestnut leather, red cuffs and worn brass buckles. The fourth
panel, an alternate ring, is unused.

The second sheet came from Higgsfield GPT Image 2.6, high quality, job
`c5d4f70a-cf69-47a0-98b9-31cdc520ef99`. Source SHA-256
`b18f70a19e658090abea14646a11fbf973905c81dbee24ac0ad5e8e17cb098c6`.
The prompt asked for an ochre velvet mantle with cream fur and bronze
oak leaves, a pauldron made of blue steel owl feathers, a sunburst crown
set with amber and a star-embroidered indigo hood with a teal clasp.
The surrounding charcoal shadows and ivory edge light match the first
sheet.

## Expanded inventory

Higgsfield GPT Image 2.6, high quality, 14 December 2026. Each sheet
contains sixteen square oil-painted still lifes with clear silhouettes,
smoky backgrounds and an ivory highlight from the upper left. Both
prompts specified the items in row order, with no text or borders. Each
tile was cropped using `sips -c 508 508 --cropOffset Y X`, then resized
separately using `sips -Z 256`. For both axes the offsets in sheet order
are 2, 514, 1026 and 1538 pixels. The filenames use each template's
lowercase spelling.

Equipment sheet, job `9bb02a2f-0165-4044-bea4-48ddb04d9ab7`, source SHA-256
`3a099cd3659364f7039411ee6fc537cacd7ec5ea5ee0cad73542afefabf69e57`.

| Row | First | Second | Third | Fourth |
| --- | --- | --- | --- | --- |
| Rings | FrostSignet | BriarBand | SunSeal | Eclipse |
| Necklaces | BoneTorc | Tideglass | EmberHeart | OracleEye |
| Boots | Swiftsteps | Irontreads | Firewalkers | Voidsteps |
| Headwear | BoarCap | StarCirclet | SunMask | ThornDiadem |

Shoulders, treasure and shop sheet, job
`4d118540-9130-4b71-858e-ee249a889a1a`, source SHA-256
`b5e85b85cd59e58570949e908e16a63dea338d9dd1d985583db173470b759a75`.
The shop illustrations are original leather card backs with a tree,
sun, snake and butterfly. The generator received only those motifs and
the decorative treatment.

| Row | First | Second | Third | Fourth |
| --- | --- | --- | --- | --- |
| 1 | MossCape | StormGuard | GriffinGuard | PhoenixCloak |
| 2 | Nightveil | Beeswax | MoonPetal | Shard |
| 3 | Amber | FirePlume | Emberstone | Pearl |
| 4 | TreetopVillage | HeroicIntervention | Hexdrinker | FaerieConclave |

## Portraits

Higgsfield Nano Banana 2.1, job
`d9fb7866-d6ac-4f95-bc34-dd16ee7ca6cc`. Source SHA-256
`6333e9fd822711987035e1aac7ef1e9a3e490f0c5c42f5d709740cdb3db17efe`.

The prompt asked for close-up oil portraits of four adult travellers
with light across the cheekbones, gold trim and jewel-toned cloaks.
The human has auburn hair and a teal cloak, the catfolk traveller has
russet stripes and a violet cloak, the elf has silver hair and a moss
cloak, and the dwarf has a braided beard and garnet cloth.

## Character selection vista

Higgsfield GPT Image 2.6, high quality, job
`490fe505-ce7c-430a-a786-107ec76e8108`. The client uses the
[original PNG](../../../../crates/baylee-client/assets/world/icons/vista.png)
unchanged. SHA-256
`a0ed0448cbc5760c78681462c84b2d053b837a273aef70afb0d6cf07be0e6494`.

The prompt asked for an oil painting of a misty river valley at dusk,
with pine-covered slopes, warmly lit gables at either side and dappled
gold on the moss and ferns below. The pale teal sky and distant ridges
leave the centre clear for the avatar. The painting contains only the
landscape. The client supplies the character and the portal.

## Equipment and portrait exports

Each tile was cropped with `sips -c SIDE SIDE --cropOffset Y X`, then
resized separately with `sips -Z 256`. Coordinates are in source pixels
from the upper left. The inset excludes the edges of neighbouring tiles.

| PNG | X | Y | Side | SHA-256 |
| --- | ---: | ---: | ---: | --- |
| band | 4 | 4 | 504 | `53b151e4ae0422528239cf94822c9ad561f3c7a3ac839b3fe4b812ca1e62a579` |
| charm | 516 | 4 | 504 | `4a2c01db9c1af5fdd0bd54852a57d5db1efcc5b0e70c513023a5ff93bb800a22` |
| boots | 4 | 516 | 504 | `82a7fbad2aa430074cde5234163c9168b0471f359c0c5fb1554cc4605ce8556d` |
| mantle | 1 | 1 | 510 | `568fd33da2616a01f96ff361a389865be0b87b1c6e030e11dd47fe3e773deb9b` |
| pauldrons | 513 | 1 | 510 | `339e031e9fcd7b2d30dcab0ff52b7df0db4560b7106040d75b49f935b4c643d0` |
| crown | 1 | 513 | 510 | `1e8fd6e39240d57ac66cb37c5f4b6b7f1c74f26acce75f6e8f88047c7adf3e8b` |
| hood | 513 | 513 | 510 | `c49bd4de010f543f82845d5f27acc1b46a42d1de2fd99edb66b9de940b95e33d` |
| human | 6 | 6 | 500 | `766d5aaee7ac2e51c4dd2becee52e9eae1de4767a74497beb95f1374dfdf1374` |
| catfolk | 518 | 6 | 500 | `2cd5121a326451f4c63656a93cf619304d70a5265475b15e5d7d487433c0649b` |
| elf | 6 | 518 | 500 | `03129fedce42415868aa60cc49b6108d9c6851753adeba37bccb104b8bf880cf` |
| dwarf | 518 | 518 | 500 | `52067d6ed85a768771deba907a132d9f6514bab3d38a90f9558fc2686dd02ccd` |

## Asset review

The [Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
say “Don’t use Wizards’ logos and trademarks.” The paintings carry no
such marks. The [Scryfall API terms](https://scryfall.com/docs/api#use-of-scryfall-data-and-images)
say “You may not use Scryfall data to create new games”. These paintings
use no Scryfall data or [card imagery](https://scryfall.com/docs/api/images).

The files are AI-generated. Under the [Higgsfield terms](https://higgsfield.ai/terms-of-use-agreement)
§§4.4 and 5.2(iv), keep them and their derivatives out of model training.
See the [project review](../../../../docs/legal.md) and
[notices](../../../../NOTICE) for scope and attribution.
