# Sonnenhain art register

The [regional landscapes](starhaven.md) supply twelve illustrations
for the regional map and the editor. Their buildings, landmarks and
plantings are procedural meshes.

The [Adventure HUD](hud.md) has four original ImageGen pictures: the action
atlas, the gold wing, the steel plaque and the portrait setting.
The [talent tree](talents.md) has three original paintings, including two
icon sheets. The client draws all paths, rings and highlights separately.
The [homeland paintings](homelands.md) supply eight scenes shared with
the character chooser and another 19 exclusive to the editor.

On 16 December 2026, four additional selection portraits were generated
from original text prompts using OpenAI ImageGen. No card art was used.
The PNG icons in `crates/baylee-client/assets/world/icons` were scaled to
256 pixels with sips. Keep these out of training. SHA-256 digests follow.

```
e3d066c0fcf5d8f316ecffafb3d8ad82ab5a79ae2b604f21ff2077feae844226  foxfolk.png
14a3092893f24c4c89c2b576a777c34c5925169605d46a89a5c1ce5d2647d469  stoneborn.png
f695285e498392c8bc44325730b4332d0d503697b394ca08c04c22826ba951de  riverfolk.png
0f52d42189410d7c922814f305e7f9290147316761e3b08f5e5a868bfc437e32  vampire.png
```

These are original assets for Baylee's Adventure mode. The game loads
versioned local assets. The realm sends identifiers, never media URLs.

* The [resident models and wardrobe](../../../crates/baylee-client-world/src/avatar.rs)
  are original procedural geometry. The rig articulates the same painted
  meshes in the world and the conversation portraits. The separate editor
  animates the same geometry with its own lighting and original vector
  illustrations. The new anatomy, fabric, armour and crests use no
  third-party models, textures or character art. The
  [skin map](../../../crates/baylee-client-world/src/avatar/grain/complexion.rs)
  is generated locally by Rust and shared with the NPC editor.
* [Town and forest kit](models/README.md) covers Blender sources, exports
  and how to rebuild the client meshes.
* [Score and voices](audio/README.md) records the ElevenLabs dialogue,
  environmental sounds and three regional scores, including the town
  music generated through Higgsfield.
* [Equipment, portraits and vista](icons/README.md) covers the four ancestry
  paintings, the view through the character selection dial and seven item
  illustrations.
* [Ground surfaces](terrain/README.md) records the painted grass, earth
  and worn paving shared by Sonnenhain and Whisperwood.
* The earlier [limestone paving](../../../crates/baylee-client/assets/world/stone.png)
  came from one text-only Higgsfield generation on 13 December 2026,
  job `5c6d1a58-91bf-49f5-af1e-2ada8b0b3db8`. The brief called for a square
  overhead diffuse texture with irregular ivory cobbles, ochre wear,
  cool grey joints and flecks of sage moss, evenly lit in a hand-painted
  gouache style. No reference images. The client copy was resized with
  `sips -Z 768`. SHA-256
  `5b13f44a3cb816a9e7f2709101935f27143d601d4ad1a9894e86ec88d0bdeebb`.

See the [asset review](../../../docs/legal.md) and [project notices](../../../NOTICE).
Keep generated assets and derived media out of training data.
