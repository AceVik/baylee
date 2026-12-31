# A controller's buttons

[pads.svg](pads.svg) holds the 39 signs that stand in a prompt while a
controller is in hand, four 512 × 512 tiles to a row, drawn by us from lines,
circles and the letters of the ten small paths in its `defs` (28 December
2026). One ink: what is cut out of a button is a black drawing in its mask.

- Four dots with one filled, for a controller nobody knows.
- The letters A, B, X and Y, and a cross, a circle, a square and a triangle,
  each in a plain disc.
- The cross of directions, whole and with one arm filled; the two sticks, and
  the two pressed in.
- The four buttons behind, lettered LB RB LT RT, L1 R1 L2 R2 and L R ZL ZR.
- Three lines, two panes, plus, minus, and the two small buttons beside a pad.

No maker's name, mark or colour is among them, no home button, and no foreign
icon pack was used or looked at
(`docs/history/2026-12-legal.md` §"A controller's buttons · 28 December
2026").

The client draws them as letters, U+ED00 to U+ED26 of
[`BayleeSigns.ttf`](../../../crates/baylee-client/assets/fonts/BayleeSigns.ttf),
in the order of the drawing. Font Awesome has nothing at those codes. The
[font generator](../upkeep-dice/font/README.md) bakes them, and
`crates/baylee-client-kit/src/glyph/pad.rs` says which button wears which.
