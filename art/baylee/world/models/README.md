# Sonnenhain architecture

`Sonnenhain.blend` is the editable library. Each GLB is a portable copy of
one model for inspection and reuse. The desktop client reads only the
matching [baked meshes](../../../../crates/baylee-client/assets/world/models).

Dimensions are metres in the client. Width and depth include the eaves,
floating crystals and other overhangs. The last dimension is the top above
ground. Foundations extend up to 14 cm below the pivot to meet the terrain.

| File stem | Blender collection | Width × depth × top | Triangles |
| --- | --- | --- | ---: |
| `clock` | Clocktower | 6.11 × 4.72 × 8.68 | 23,024 |
| `fountain` | Fountain | 3.29 × 3.29 × 2.68 | 7,546 |
| `house` | House | 6.29 × 5.72 × 6.38 | 28,297 |
| `lamp` | Lantern | 0.74 × 0.75 × 2.62 | 1,856 |
| `portal` | Gate | 6.56 × 1.57 × 5.78 | 15,320 |
| `ruin` | Obelisk | 1.97 × 1.73 × 3.89 | 5,314 |
| `tavern` | Tavern | 6.23 × 5.66 × 5.83 | 26,792 |
| `townhouse` | Townhouse | 5.40 × 4.62 × 6.48 | 10,554 |

The eight meshes contain 118,703 triangles in total. The client shares
the mesh between instances of a landmark. The stonework, roof slates,
leadwork, ivy and fittings are part of each mesh. The lantern's glass
spans 1.73 to 2.13 m above its pivot. The fountain's lower pool sits
0.41 m above ground. The eight streams land 1.16 m from the axis, at
22.5° offsets from the cardinal and diagonal directions. The splash and
ripple centres in the renderer follow those same endpoints.

## Editing and re-export

1. In Blender, append the scene `Sonnenhain • Kit` from the library or
   append a single collection. The scene's Studio collection holds the
   lighting and a sample arrangement. Disable Studio and enable Architecture
   in the view layer for editing. Isolate one child collection at a time.
   The source models share the origin, with their fronts facing Blender −Y.
2. Select all meshes in the child collection. Gate includes both `portal`
   and `crown`. Keep the mirror on the gate and the bend on the obelisk
   editable. Preserve the active colour attribute `Col` and flat shading.
   The colour includes local ambient occlusion. Repaint the contact shadows
   if you move a detail away from its supporting surface.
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
`assets/scenes/baylees-world.png` informed the first palette. A second
pass the same day added individually cut slates, oak braces, stone courses,
brass fittings, leaded lights and climbing vines. The dark slate and
oxblood roofs distinguish the house and tavern from above. Rust traced
short rays at the mesh vertices to shade recesses. The Blender library
stores this shading in the vertex colours and remains the editable source
for both exports. No third-party model, texture, game artwork, font,
card image or card script is included in this set.

The [Wizards Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
asks creators to “Tell the Community it’s unofficial.” The existing
[notice](../../../../NOTICE) applies. Scryfall's API and image documentation
were unavailable during this check. These meshes use neither service and
leave the [existing image rules](../../../../docs/legal.md) unchanged.
