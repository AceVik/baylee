# Sonnenhain architecture

`Sonnenhain.blend` is the editable library. Each GLB is a portable copy of
one model for inspection and reuse. The desktop client reads only the
matching [baked meshes](../../../../crates/baylee-client/assets/world/models).

Dimensions are metres in the client. Width and depth include the eaves,
floating crystals and other overhangs. The last dimension is the top above
ground. Foundations extend up to 14 cm below the pivot to meet the terrain.

| File stem | Blender collection | Width × depth × top | Triangles |
| --- | --- | --- | ---: |
| `clock` | Clocktower | 6.11 × 4.71 × 8.68 | 7,340 |
| `fountain` | Fountain | 3.26 × 3.26 × 2.68 | 3,352 |
| `house` | House | 6.29 × 5.64 × 6.38 | 11,509 |
| `lamp` | Lantern | 0.69 × 0.69 × 2.62 | 648 |
| `portal` | Gate | 6.38 × 1.57 × 5.68 | 4,464 |
| `ruin` | Obelisk | 1.93 × 1.61 × 3.89 | 3,406 |
| `tavern` | Tavern | 6.23 × 5.58 × 5.74 | 11,160 |
| `townhouse` | Townhouse | 5.40 × 4.62 × 6.48 | 2,642 |

## Editing and re-export

1. In Blender, append the scene `Sonnenhain • Kit` from the library or
   append a single collection. The scene's Studio collection holds the
   lighting and a sample arrangement. Disable Studio and enable Architecture
   in the view layer for editing. Isolate one child collection at a time.
   The source models share the origin, with their fronts facing Blender −Y.
2. Select all meshes in the child collection. Gate includes both `portal`
   and `crown`. Keep the mirror on the gate and the bend on the obelisk
   editable. Preserve the active colour attribute and flat shading.
3. Export binary glTF here using the same file stem. Enable Selected Objects,
   Active Scene, Apply Modifiers, +Y Up, Normals and Active Vertex Colors.
   Disable animations and UVs. Keep the material and vertex colours.
4. Export the same selection to an ASCII PLY in `target/`. Use +Y Forward,
   +Z Up, scale 1, Apply Modifiers, Triangulated Mesh and sRGB vertex colours.
   Disable normals, UVs and custom attributes. The baker expects float XYZ,
   opaque byte RGBA and triangle faces with unsigned 32-bit vertex indices.
5. From the repository root, build and run the offline baker. For the gate,
   use the following commands after exporting `target/portal.ply`.

```sh
rustc --edition 2024 art/baylee/world/models/bake.rs -o target/bake-model
target/bake-model target/portal.ply crates/baylee-client/assets/world/models/portal.bin
rustc --edition 2024 --test art/baylee/world/models/bake.rs -o target/test-bake
target/test-bake
```

The [world renderer](../../../../crates/baylee-client-world/src/scene/mod.rs)
embeds a headerless triangle list per model. Three consecutive vertices form
one triangle. A vertex consists of nine little-endian `f32` values storing
position XYZ, a flat unit normal XYZ and linear RGB. The baker rotates
Blender coordinates to `(x, z, -y)` so +Y points up and +Z faces the player
at the default camera angle. The meshes are static, including the clock
hands. Lighting and animated effects belong to the client.

## Provenance

Created for Baylee on 13 December 2026 using original geometry sketched in
Rust, then modelled, coloured, assembled and exported in Blender 5.3.1 via
the official Blender MCP connection. The in-house garden illustration
`assets/scenes/baylees-world.png` informed the palette. All details use
geometry and vertex colours. No third-party model, texture, game artwork,
font, card image or card script is included in this set.

The [Wizards Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
asks creators to “Tell the Community it’s unofficial.” The existing
[notice](../../../../NOTICE) applies. Scryfall's API and image documentation
were unavailable during this check. These meshes use neither service and
leave the [existing image rules](../../../../docs/legal.md) unchanged.
