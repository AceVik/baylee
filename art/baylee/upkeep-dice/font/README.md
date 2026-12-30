# Upkeep Dice

Edit the eight named groups in [marks.svg](../marks.svg), keeping each in its
512 × 512 tile. Use opaque fills, strokes and transparent cutouts, or a mask
that is a white sheet with the cutouts on it in black. The generator
expands the strokes, merges overlaps and converts curves to TrueType outlines.
The client supplies the colour when it draws the mask.

Run this command from the repository root to regenerate
[`UpkeepDice.ttf`](../../../../crates/baylee-client-table/src/upkeep_dice/UpkeepDice.ttf).

```sh
cargo run --locked --manifest-path art/baylee/upkeep-dice/font/Cargo.toml --target-dir target/upkeep-dice-font
```

The same run bakes [`BayleeSigns.ttf`](../../../../crates/baylee-client/assets/fonts/BayleeSigns.ttf)
from [the AI players' sign](../../ai-mark/README.md) and [a controller's
buttons](../../pad-glyphs/README.md), and
[`BayleeDice.ttf`](../../../../crates/baylee-dice/src/BayleeDice.ttf) from
[the marks of coin and planar die](../../dice/README.md), by the same rules. A font may have
several drawings, each with its own first code.

The generator is a separate Rust workspace. Its dependencies stay out of the
game build. It uses fixed font timestamps and only writes the font when the
verified bytes change.

| Private use | SVG group | Private use | SVG group |
| --- | --- | --- | --- |
| U+E900 | scry | U+E904 | heart |
| U+E901 | beast | U+E905 | cage |
| U+E902 | swordsman | U+E906 | bolt |
| U+E903 | hand | U+E907 | grave |

Each tile is one em square. The em and advance are both 4096 units, with
ascent 3328, descent −768 and zero line gap. At 512 px the baseline is 416 px
from the top of the tile. Place the unhinted Swash mask at
`(placement.left, 416 - placement.top)` relative to the tile origin.

Before writing, the generator renders the SVG with resvg and the compiled
glyphs with Swash. Each mask must leave a 16 px margin on all four sides and
match its SVG tile with at least 99% alpha intersection over union, measured
by dividing the sum of pixelwise minima by the sum of pixelwise maxima.
