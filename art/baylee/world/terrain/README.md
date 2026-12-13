# Painted ground in Sonnenhain and Whisperwood

The three [1024 × 1024 PNGs](../../../../crates/baylee-client/assets/world/terrain)
are original text-only Higgsfield generations from 13 December 2026. Each
used GPT Image 2.6 at high quality, square, 1K. The client embeds the
unmodified output under the short names below. No reference images,
third-party game assets, characters, marks or card material were supplied.

The common brief requested a tileable diffuse surface seen straight down
over four metres of ground in soft, even light. Fine painted strokes,
natural proportions and subdued colour keep the scene readable under the
moving light. Each job described a different surface.

| File | Subject | Higgsfield job | SHA-256 |
| --- | --- | --- | --- |
| `grass.png` | Short moss, clover and olive tips in deep green meadow grass | `a0f5ff96-1b00-4524-91a8-6e7761282266` | `ec5d1195ec476a6fa59c771d785a392ec2b24ce7ee30f50a3cdc5e9057369dfd` |
| `flagstone.png` | Staggered taupe limestone and blue-grey slate with chipped bevels and mossy joints | `21b1abfe-0a02-45c2-b413-56c215f9dafe` | `4918fa170e312dd3006cc93aee8514660e17105d2cd4197b96911793f8c078a0` |
| `earth.png` | Trampled umber soil with embedded shale, gravel, leaves and pine litter | `76e01726-a9c2-4fbc-abbe-8216085bbf06` | `b47d34f1991845096cf8bc9e62587af73a32bf49551a9022eb1074693f5e96f2` |

The [renderer](../../../../crates/baylee-client-world/src/scene/terrain)
builds the mip chains and blends all three surfaces on one opaque mesh.
Its shader derives small changes of normal and roughness from the paint
and uses the grain again for the river current and the fountain's ripples.
The brass inlays, stonework and foliage use original procedural geometry.

See the [world register](../README.md) for the applicable project notices
and restrictions. Keep these outputs and derivatives out of training data.
