# Dice and coins

[marks.svg](marks.svg) holds the four drawings the dice need besides figures,
each in its own 512-unit tile. They were drawn for Baylee; nothing was traced.

| Group | Private use | Where | What it is |
| --- | --- | --- | --- |
| `won` | U+E980 | coin | A sun, mostly filled: the flip was won |
| `lost` | U+E981 | coin | A broken star in an open ring, mostly bare: it was lost |
| `planeswalk` | U+E982 | planar die | A door with a road through it |
| `chaos` | U+E983 | planar die | A stone that has split |

The two sides of the coin differ in how bright they are, so they are told
apart before they are read. The planar die's marks do not follow the printed
symbols, which are not ours to use
([docs/legal.md](../../../docs/history/2026-12-legal.md) §"Dice, coins and
the planar die · 30 December 2026"). Its other four faces are bare.

The generator in [`../upkeep-dice/font`](../upkeep-dice/font/README.md) bakes
them into `crates/baylee-dice/src/BayleeDice.ttf`; the client turns that and
the interface's bold figures into signed distances the first time a table is
laid. Everything else about the dice (bodies, crystal, metal, light on the
felt) is worked out in [`crates/baylee-dice`](../../../crates/baylee-dice/README.md);
no picture and no model file is behind it.

## Sound

The dice's taps and the coin's ring are registered with
[the foley](../foley/README.md). One take is generated, and only its thud on
the felt is used:

| Date | Model on Higgsfield | Job | Cost |
| --- | --- | --- | --- |
| 30 December 2026 | Mirelo SFX Text to Sound (`mirelo_text_to_sfx_2`), four variants of 3 s, the third used | `466dfaac-083e-4e37-acc3-1bf9761628da` | 7.6 credits |

Prompt: "One single heavy gold coin lands on a thick wool felt cloth over a
wooden table: one soft warm ring, then it wobbles round its rim faster and
faster and settles flat. Close microphone, dry, isolated." Negative prompt:
"music, voice, room noise, many coins, cash register". Nothing was supplied
but these words.
