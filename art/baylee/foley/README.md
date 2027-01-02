# Baylee sound effects

The client loads 44 short stereo WAV masters from `out/` on first use.
They serve gameplay, rewards, Tower interactions, chat and calls. Music has its
own renderer and assets.

The 24 files prefixed `hf_20261213` in `source/` are original Higgsfield generations made on
13 December 2026 with Mirelo Text to Audio. Their names retain the original
generation IDs. Each started with a text prompt for an isolated sound,
such as a playing card on felt, a brass clasp or a soft kalimba note.
No reference audio was used. See [the project asset review](../../../docs/legal.md)
and [Higgsfield's terms](https://higgsfield.ai/terms-of-use-agreement).
Keep these recordings and derived data out of model training.

Four `el_` files are original ElevenLabs Sound Effects v2 generations
from 18 December 2026. Each filename contains the generation ID. The
prompts described a resonating crystal fracture, an inward rush of air,
a deep pressure wave and a small closing brass mechanism. No reference
recordings or voice models were used. The low-pass cuts tame the glass
transient. The reversed swell leads into the impact at 780 ms. The two
new masters can be rebuilt separately by passing `mana-burst homeward`
to the compiled editor. Their in-game mix is quieter than the masters.

Three `hf_20261223` takes are Mirelo generations of 23 December 2026, each
named with the start of its job number and made from text alone under the
same terms: a low warm golden hum like a struck brass bowl (the Ring tempts a
player), two leather boot steps on stone and one scratch of a quill (a step
into a dungeon's next room), and a seal stamped on thick paper with one small
brass chime (a dungeon completed). Pass
`ring-tempt room-enter dungeon-done` to the editor to rebuild just these.

The four `firework_` files of 24 December 2026 are our own: three bursts and a
rocket synthesised from noise, with no recording and no model behind them. The
editor takes the crack off, as if a roof lay between, and the lobby plays them
far under the music while the new year's fireworks run. Pass
`firework-a firework-b firework-c rocket` to rebuild just these.

The dice use two additional ElevenLabs Sound Effects v2
takes from 19 December 2026. Both were prompted as isolated resin dice
contacts on a tabletop. A low-pass filter softens each click. A quieter,
slower copy of the same impact adds a low thud at the moment of contact.
Pass `dice-body dice-tip` to the editor to rebuild just these masters.
Each has a short attack so the throw clock can trigger
it on contact, with separate pitch, pan and gain per bounce.

A coin rings. `coin_ring.wav` and `coin_tap.wav` are our own: the modes of a
round metal plate, each doubled so it shimmers, worked out by `coin.rs` with
no recording and no model behind them. Under them lies the thud of one Mirelo
take of 30 December 2026 (job `466dfaac-083e-4e37-acc3-1bf9761628da`, the
third of four variants, 7.6 credits), made from text alone: "One single heavy
gold coin lands on a thick wool felt cloth over a wooden table: one soft warm
ring, then it wobbles round its rim faster and faster and settles flat. Close
microphone, dry, isolated." It has the felt and none of the metal, hence the
ring. Rebuild the two sources, then the masters:

```sh
rustc --edition 2024 -O coin.rs -o ../../../target/coin && ../../../target/coin
../../../target/prepare-foley coin-ring coin-tap
```

The four `call_` files of 2 January 2027 are our own: a wooden bar over its
tube, worked out by `call.rs` with no recording and no model behind them.
`call-ring` walks up a chord of D and back over two low notes, `call-back` is
the lower tone one hears while it rings there, `call-joined` steps up and
`call-over` steps down. The client plays a ring every 3.6 seconds and stops it
the moment the call is answered, so the file itself holds one round and no
pause. Rebuild the sources, then the masters:

```sh
rustc --edition 2024 -O call.rs -o ../../../target/call && ../../../target/call
../../../target/prepare-foley call-ring call-back call-joined call-over
```

## Reproduce the masters

Run in this directory with Rust and FFmpeg on the path. The original build
used FFmpeg 9.1. The game itself has no FFmpeg dependency for effects.

```sh
rustc --edition 2024 -O prepare.rs -o ../../../target/prepare-foley
../../../target/prepare-foley
```

`sources.tsv` links the takes to their original filenames. In `edits.txt`
each row places a source excerpt on a named track. The three times are
the source in and out points and the destination onset, all in ms.
Playback speed and relative peak weight follow. The edit removes low
rumble, fades cuts, mixes the layers and places quiet reflections around
a centred mono source. Masters peak at 0.96 before the game mix.

The three counted recordings deliberately leave silence between gestures.
The Bevy player stops in these gaps to play the requested number of draws
(up to seven) or counter changes (up to five). After changing the timings,
update the stop points and run the `sound::tests` suite in
`baylee-client-table`. It checks actual decoded samples and silence at each
cut, including the final release.
