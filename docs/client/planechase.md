# Travelling between planes

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The current plane, the planar die and the change of scenery. **Normative.** **For** players and developers.

**In short.** Open the strip above the table to read the plane. When a roll is offered the strip shows its price. A throw can start a journey only when the game reports the result.

In [Planechase](../play/planechase.md) the slab shows the world under the
glass. `felt.wesl` centres a 16∶9 landscape under the dial and crops it to
the table. A smooth shoulder scales all three linear channels together. It
leaves black at zero and brings the lanes down further than the middle.
Step and turn letters have a dark ground of their own. The sky takes its
two lights from the horizon. A planeswalk opens from the dial in 1.2 seconds.
The mats fade out and back over two seconds. Reduced motion and a replay
seek cut straight to the new plane. A still stands in for a missing or
parked film, and the ordinary table for a missing still. Low effects
freeze the film and sky but keep the passage. Ending the game during
a passage brings the mats back and stops the film.

The [signed media catalog](../dev/media.md#client-contract-for-the-first-rollout)
maps each Oracle ID to desktop and phone renditions. As soon as the public
command zone changes, even while the die is in flight, the client asks for
that plane's AVIF still. It cannot know the next plane ahead of time. A
slow still leaves the old world in place until the new one can open. The
client checks the signed length and SHA-256 even on a cache hit, then the
exact size. It asks for at most one matching six-second film from the same
catalog entry. Hardware AV1 comes first, then hardware HEVC. Only a native
desktop can fall back to software AV1. Phones use 1280 × 720, desktops
1920 × 1080. A browser with little memory takes the smaller pair too.
Low uses the small still alone. The cache holds up to 200 MiB of plane files.
The two sky colours in `planeworld/palette.rs` are sampled from each horizon.

The plane shares a line with the arrangement menu. On a phone it sits
between the two side columns with 44-point targets. The camera and stack
keep the line clear. The controller's name gives way before the plane's.
The sheet shows both in full, the number of planes left, the rules and
the last three rolls. It turns the plane print to landscape and uses
the world's still while the print is missing. In a phone replay the
perspective stays on the transport, leaving the top line to the plane.
A seat can roll on the line, at the foot of the sheet or with
Shift+J. The price and light come from that seat's current offer, even
in a team. Watching or reading a record never lets a seat roll.
The public log drives both the history and the [die](dice.md).
Seeking or reconnecting restores the history without throwing again.
