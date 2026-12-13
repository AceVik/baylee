# Baylee sound effects

The client loads 27 short stereo WAV masters from `out/` on first use.
They serve gameplay, rewards, Tower interactions and chat. Music has its
own renderer and assets.

The 24 files in `source/` are original Higgsfield generations made on
13 December 2026 with Mirelo Text to Audio. Their names retain the original
generation IDs. Each started with a text prompt for an isolated sound,
such as a playing card on felt, a brass clasp or a soft kalimba note.
No reference audio was used. See [the project asset review](../../../docs/legal.md)
and [Higgsfield's terms](https://higgsfield.ai/terms-of-use-agreement).
Keep these recordings and derived data out of model training.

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
