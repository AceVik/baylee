# Starhaven and the eastern road

The [map sheet](../../../crates/baylee-client/assets/world/regions.png) is an
AI-generated illustration created from text alone in Higgsfield on
17 December 2026. Job `af45ecac-76e9-426b-9fc8-5e2a1d59340b`
used `nano_banana_3`. The two columns and three rows hold
Amberfields, Reedfen, Embercrest, High Town, the docks and an unused
upland scene in reading order. The client and the separate authoring tool
crop the same 510 × 340 cells and draw labels at runtime. The landscape
sheet supplies no gameplay data. Keep it out of training datasets.

The original 2048 × 2048 PNG was scaled proportionally with sips to 1020 × 1020.
SHA-256 of the original was `01b92a61862eef1d3f8c5be669cab2e709d27024a883f3a95d9922b0ecde9415`.
The shipped image is `412e771993d16de8ad0e421363f6289b494e26dae49242d03e3a5f74671b0d4e`.

## Generation prompt

> Paint a square contact sheet, a texture atlas of SIX completely separate gorgeous high-fantasy panoramic landscape paintings in a strict rectangular grid. EXACTLY two equal columns by THREE equal rows, hard transitions at x=50%, y=33.33%, y=66.66%. Every cell is a wide cinematic 3:1 landscape. Fill the image edge to edge, no gaps, lines, borders, words, letters, graphics, people, frames or UI. Crisp luminous hand-painted fantasy game key art with atmospheric depth, painterly tactile brush textures and striking distinct complementary palettes. Beauty, sense of place, recognizable silhouettes when small. Frame the landmarks towards the right of each individual panorama with dark foreground framing at left.
>
> TOP LEFT the sunny golden grain fields of a lush valley, orchard, picturesque stone windmill turning on the right, blue sky and ochre light.
>
> TOP RIGHT a misty turquoise moor of glowing shallows with weeping willow trees, ancient wooden boardwalk, bioluminescent water lilies, jade and cyan fog.
>
> MIDDLE LEFT a volcanic ridge, an old mining headframe over intense orange fire fissures traversing broken dark basalt peaks, crimson atmosphere.
>
> MIDDLE RIGHT an opulent festival city, tiers of honey sandstone buildings with peacock teal domes, giant brass armillary sphere in a grand plaza, gold late-afternoon light.
>
> BOTTOM LEFT a bright maritime fantasy port at rosy sunset, sailships carrying turquoise sails and bright lighthouse with harbor beacon, proud stone quays.
>
> BOTTOM RIGHT wild mountain country beyond a winding river with a misty distant ruined aqueduct in indigo and lilac, stars emerging in blue twilight. Each picture must be self-contained. Six equal rectangles.

## Companion landscapes

The [three western regions](../../../crates/baylee-client/assets/world/heartlands.png)
use the first sheet as their only reference. Higgsfield generated them
on the same date with `nano_banana_3`, job
`5eebe808-3d35-469a-a7cd-b658cc644004`. The three rows depict Sonnenhain,
Whisperwood and the Echo Vault. The 2048 × 2048 PNG was scaled to 900 × 900
with sips. SHA-256 digests of the source and shipped PNG are
`c9d5b576dc816f31b78872962746bd02303dc0254ace053f935a24388adf2ba1` and
`447d427414ab785ae5c5fdf3bd79d62536217111f36bd30ba40f30f5b836b0fc`.

> Use this image as a visual brushwork and palette reference for three entirely new fantasy panorama illustrations. The NEW output layout is THREE equal horizontal strips, one picture PER ROW, ONE column only. Each is a full width 3:1 panoramic vista. Precise cuts at y=33.33%, y=66.66%. No vertical divisions at all. No borders, text, letters, labels, people or logos. Same crisp atmospheric hand-painted fantasy landscape style and glorious light. Each vista's meaningful landmark is in the middle near 54% of image width so a centred square crop still tells the story.
>
> TOP THIRD: sunny and welcoming canal village with a sparkling circular fountain in the center of the plaza, faceted luminous teal stone sculpture and golden afternoon light. Timber cottages with oxblood and slate roofs either side, yellow leaved trees and a low stone bridge in the background. Warm ambers.
>
> MIDDLE THIRD: shadowy deep evergreen pine forest with a mysterious woodland shrine of weathered mossy paired stone columns at the center, winding path and fern undergrowth. Translucent green-gold light shafts pierce the emerald canopy. Forest greens dominate.
>
> BOTTOM THIRD: vast subterranean cobalt blue ancient stone vault, massive verdigris brass bell suspended above ceremonial stairs at the center between monumental dark ribbed pillars, golden braziers casting warm pools of light, cold shafts of dusty moonlight from a crack in the ceiling, dramatic indigo depths. No empty borders, fully painted.

## Three-dimensional scenery

The [city](../../../crates/baylee-client-world/src/scene/city.rs),
[armillary](../../../crates/baylee-client-world/src/scene/armillary.rs)
and [countryside](../../../crates/baylee-client-world/src/scene/wilds.rs)
are original Rust mesh designs. The renderer reuses Baylee's own material
tiles, vegetation, lighting, lanterns and street furniture. Shared surfaces
are projected in world units. The inn signs, roof profiles, ship
rigging, mill sails and skyline are geometric details. The terrain and
water shaders run in Bevy. No new audio was produced.
