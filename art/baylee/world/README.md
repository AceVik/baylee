# Sonnenhain art register

These are original assets for Baylee's Adventure mode. The game loads
versioned local assets. The realm sends identifiers, never media URLs.

* The [resident models and wardrobe](../../../crates/baylee-client-world/src/avatar.rs)
  are original procedural geometry. The rig articulates the same painted
  meshes in the world and the conversation portraits. The separate editor
  displays a resting pose with its own studio lights and original vector
  illustrations. The new anatomy, fabric, armour and crests use no
  third-party models, textures or character art.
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
