# Regional scores · 17 December 2026

Created in collaboration with [ElevenLabs](https://elevenlabs.io).
Higgsfield ran `elevenlabs_music_v2` in instrumental mode. Each recording
uses an original description of a place, its mood and an arrangement.
No reference audio, artist names, third-party game assets or speech were
used. These are embedded non-commercial game assets. The
[scope of use and provider terms](README.md#scope-of-use) apply to all
nine recordings. Keep them out of training sets and music libraries.

The briefs follow the journey from orchard to summit. The mill has a
lilting harvest theme, the reed beds a low wood flute and the copper
ridge a plucked cello pulse. The capital pairs a courtly dance with a
rolling tune at the docks. Glassy celesta at the observatory gives way
to oud in the canyon, harp and viola in the flowering grove, then low
horns and distant drums on the storm ridge.

## Sources and edits

The checksums refer to the unedited MP3 downloads. The gain column gives
the fixed adjustment applied to each track in dB. All nine edits measure
within 0.1 LU of Sonnenhain (−20.1 LUFS integrated), with true peaks below −2.5
dBTP. Each decodes to 2,880,000 stereo frames. The music player blends the
last 3.5 seconds of each track into its beginning.

| File | Gain | Higgsfield job | Source SHA-256 |
| --- | ---: | --- | --- |
| `meadow.opus` | 0.4 | `74ff05c7-06ac-44ba-9ae6-1f80d450eb69` | `6857e93142bf943b9d0c6a82974ef4b84f9919f93b2fa55393d8a9f3e32e7ed1` |
| `fen.opus` | 6.0 | `f225dbe6-f0b6-415e-af37-4e5ad069122c` | `b2f171659ad93b4d27e155d29e14babe30922c29189d00b1bbffb6ffb53de0c4` |
| `ridge.opus` | -2.3 | `a0141cc0-d968-4d87-ab5c-00662210de4f` | `cf6a19c315674e012df1669906ad4514f69fa9275d91f54efe16fad5872b13e8` |
| `capital.opus` | -6.1 | `c5c43eea-51b8-469f-8a9f-0bfe13de9616` | `b3791cd52b18dcaa47cce02572e3b074fe3ad082ec6dc27a939d05b6ea706a95` |
| `harbor.opus` | -5.0 | `ef259e49-1d60-462f-8917-35628513980a` | `65090f53990e76cb9c5112dec6d91cc64aa68c5c8b86997dcf354d1cd90eab0c` |
| `frost.opus` | 1.1 | `0370cef6-e87a-4213-b035-d1153b6fc8ef` | `dad9e31a0d8f3852afa4b9dd3df24dc78b25614170c704bb0b85191220a11587` |
| `gorge.opus` | -6.4 | `3ef63b65-8730-4a8e-858c-610c317479d1` | `1560d645dbbacc7c68c6d0c6c63c206e17ded8762c76cd7d78311bc81bd35d8b` |
| `bloom.opus` | -1.9 | `135ccd1a-99bb-44e0-8176-6dfe00c42bdd` | `2618905ffb1064da30b607aa7a9bd8670ea2886ea3d9f207e188c3999aee6260` |
| `summit.opus` | -3.2 | `155aa512-8862-4b72-8ec4-397569b29727` | `49575881d1fce1ab07a655fd0d592e222806ccd9f5b045fafdb76b330cc37a7a` |

Reproduce the Amberfields edit with the following command. Substitute
the matching gain and file names for the other regions. To soften the
last phrase of Fen and Ridge, insert
`volume='1-0.50*clip((t-43)/9,0,1)':eval=frame` before the fixed gain
and use double quotes around the filter chain. Fen also uses
`alimiter=limit=0.69:level=0:latency=1` after the gain.

```sh
ffmpeg -i meadow.mp3 -af 'atrim=start=0.25:duration=60,asetpts=PTS-STARTPTS,aresample=48000,afade=t=in:d=0.02,afade=t=out:st=59.9:d=0.1,volume=0.4dB' -ac 2 -ar 48000 -c:a libopus -b:a 128k -application audio -frame_duration 20 -map_metadata -1 meadow.opus
```
