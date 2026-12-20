# Upkeep dice studies

[marks.svg](marks.svg) contains eight editable drawings based on the paired
photographs supplied on 17 December 2026. The lettering is part of the paths.
On 20 December 2026 the owner confirmed the rights to all eight motifs and
approved inclusion of the offline preview in the source tree.
The far side of the animal and parts of the figure are soft in the originals,
so their outlines are approximations. The same marks fit both dice.

| Face | Opposite | Direction of the first triangle |
| --- | --- | --- |
| Scry 3 | Hand with eye | Point down |
| Animal | Lightning bolt | Point down |
| Swordsman | Cage | Point up |
| Heart +1 | Grave | Point up |

The opposite triangles in this table all read point up. The client preserves
the small offsets on each face and the order around the edges. See
[model.rs](../../../crates/baylee-client-table/src/upkeep_dice/model.rs)
for the local axes and the neighbour test.

## Shape and finish

Higgsfield Meshy v7 generated a 5,000-triangle study of the blank from a clean
silhouette reconstructed from the photos (job
`977fb642-804e-4167-9b5a-42bc28032f3d`). The study spans 1.5142 × 1.9021 × 1.4584
model units. The runtime rebuilds it with equal axes and planar equilateral
faces so that each outcome lies flat.

The radius of the rounded edge is 0.052 times the finished tip radius from
the centre. This is the spherical fit at the lower pole of the study. For each
of the eight points within 0.04 units of the pole along Y, let h be its rise
above the pole and d its distance to the pole at (−0.007531, −0.951084,
0.004820). Fitting d² = 2rh by least squares gives r / 0.951084 ≈ 0.05173.
The contact solver and rendering share this rounded profile.

Follow the [font instructions](font/README.md) to regenerate the TrueType
file from the SVG. Both the HUD and the mesh read that font. The renderer
builds a distance field from its contours, offsets the ink below the surface
and lights the cut edges in the fragment shader. No colour, lighting or
pattern is baked into the font. The body and ink colours can be set separately
in [upkeep_dice.rs](../../../crates/baylee-client-table/src/upkeep_dice.rs).
The preview only runs in an opted-in native development client at a local
table. Its eight sample throws have no effect on a game.
