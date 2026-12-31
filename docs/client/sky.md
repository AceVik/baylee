# The sky and the time of day

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How the table changes light. **Normative.** **For** players and graphics developers.

**In short.** You can follow local time or choose a sky. Day and night in the game take priority so that a preference cannot disguise a change in play.

### The sky behind the table

`baylee_client_core::sky` decides what the sky looks like, and
`shaders/sky.wesl` draws it, on one quad behind everything else, in screen
space. The two upper corners of the window, the narrow wedges below them and,
dimly, the hand's glass are all of it that a duel leaves open: whatever is
worth seeing goes there.

**The hour.** `phase(mode, hour)` gives the sun's height and whether the day
rises or sinks. The hour is the player's own, by the zone their device keeps
(`wallclock`). `palette(phase)` mixes the colours from a table of named moments:
night, the last blue, the blue hour, sunset, gold, white light, day, high noon,
and for a morning first light, sunrise and early light. A morning is cool, clear
and rose, with mist between the hills; an evening goes from gold to violet and
lights its clouds from below. The shader holds no colour of the hour. Tests
hold every minute of a day to it: nothing as bright as a card, nothing black,
the air deeper upwards, blue at night, no step from one minute to the next.

**A change** is not a dissolve. The sun goes down through gold and the blue
hour, or comes up through rose, from where the sky stands (`Passage`): six
seconds for a change of setting, 1.2 for the game's own day and night, which
overrules the hour for as long as there is one. With reduced motion the new sky
is there at once, and nothing in it moves.

**What it is made of.** Two decks of cloud, a few large ones overhead and many
small ones towards the horizon, crisp on the side the light falls on and soft
on the other; four rows of hills in haze; by night many faint stars and a few
bright ones from blue-white to amber, an arch of Milky Way through both upper
corners, a crescent moon with a halo, clouds with a silver rim near it, and a
breath of aurora. A star has a size in points, so a small window shows fewer of
them and not finer ones.

**What it costs** is kept down by three rules, and
`docs/client/perf-client.md` §"The sky behind the table" has the
numbers:

- It is drawn after the opaque table in the same pass (`AlphaMode::Mask`,
  no `discard`, no depth written), so a covered pixel is not shaded.
- No field is summed per pixel. Clouds, hills and Milky Way read one tiling
  512 × 512 picture of noise (`client-core::tilenoise`), painted at start a few
  rows a frame. Any shader may read it (`TileNoise`).
- Effects `Low` builds a simpler pipeline (`SIMPLE`): one deck of cloud, no
  look towards the light, no aurora. A themed table builds another (`THEMED`); the
  standard one holds nothing of either.

Every drift is a whole number of tiles in an hour, because the renderer's clock
starts again after one, and a last half step of a byte of fixed grain keeps the
gradients free of stripes.

## Keeping the seat colour on the rim

`tabletop::seat_mat` gives each seat its own texture. Fade the accent more
slowly than the opacity so it reaches the rim. Use neutral brightness for
the material, since tinting the whole texture would colour the field as
well. Keep the glow beneath in the seat colour.

The [dial](hand.md#the-turn-dial) sizes itself to the clear space.
