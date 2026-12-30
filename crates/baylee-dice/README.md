# baylee-dice

Dice and coins for the table: any shape, in any material, with any marks,
and one throw that ends on a result somebody else decided.

```rust
let paint = Look::Sapphire.paint();
let body = Body::new(Solid::new(Shape::D20), paint.rounding());
let target = Marks::Numbers.shown(body.solid(), 17);
let path = Path::new(&body, &Ask { target, side: 1.0, variant: 4, late: 0.0 });
let pose = path.at(&body, 0.8);          // 0.8 s after it left the hand
let heard = path.contacts();             // when it touches the felt, how hard
```

Nothing here has a random source, a clock or an opinion about the rules. The
same numbers give the same throw on every machine.

| Module | What it is |
| --- | --- |
| `solid` | A shape as a list of face directions; corners and edges are computed, so every face is flat |
| `skin` | The one mesh builder: flat faces, rounded edges and corners, the distance to the nearest edge |
| `marks` | What is written where, the numbering, and how a die is turned to show a result to a reader |
| `atlas`, `field` | The marks as signed distances, baked one at a time |
| `throw` | Flight, two bounces, rolling over edges, the last rock; a coin's flip |
| `group` | Many dice at once: how many are shown, where they lie, when each hits |
| `look` | The materials as numbers, and everything the shader is told |
| `render` | For Bevy (feature `bevy`): mesh, material, `dice.wesl` |

## Shapes

Coin (d2), d3, d4, d6, d8, d10, d12, d20. A d100 is two d10, `Marks::Tens`
and `Marks::Units`. The d3 is a three-sided rod with pointed ends: it lies on
a side and the ridge on top is the result. A new shape is a list of
directions in `Shape::planes` and a row in `marks::numbering`; the tests then
check that it closes, that its faces are flat and alike, and that every
result can be read.

Opposite faces add up to one more than the sides, and no corner has clearly
higher numbers round it than another. `cargo run --release -p baylee-dice
--example number` finds such a numbering.

## Materials

Resin (ivory, onyx) is opaque with a clear coat. Crystal is traced: the faces
are planes, so a ray's way through the body, up to three walls, is a few
divisions a wall, and what it meets outside is a small room the shader brings
along. The far edges show through faintly, each where the light bends it. No
picture of the scene is read, no pass and no camera is added, and a die is
drawn opaque, so nothing has to be sorted. A colour is a line in `Look::paint`;
`Paint::seat` makes one from any colour, which is how the table tells its
players' dice apart. The rainbow takes its colour from the way
the light goes. Metal (gold, silver, copper) is for the coin: it is minted,
with a reeded edge, and a figure on it would drown in its reflections.

Under a die lies its shadow and, under a clear one, the light it gathers: a
pattern of its shape and turn. `Flight` on the table turns it down where many
dice lie together.

## Looking at it

```sh
cargo run --release -p baylee-shader-lab --features card -- dice --out target/dice
```

draws every shape in every material on the duel's felt, once as large as on a
desktop and once as on a phone, without a window.
