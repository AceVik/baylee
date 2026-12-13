# Sonnenhain audio

Created in collaboration with [ElevenLabs](https://elevenlabs.io).
These recordings were made for Baylee on 13 December 2026 from original
text prompts. No reference recording, artist imitation, third-party music
or Wizards media went into the prompts. The game embeds the edited audio.
There is no service call or voice model on the player's machine.

## Town music

`sonnenhain.opus` is the Adventure scene of the existing Saga score.
The same player crossfades from the lobby and hands off to the table.
The loop starts its head under the last 3.5 seconds of the tail.
Synthesised themes use their lobby movement, as they do for the Tower.

Higgsfield ran `elevenlabs_music_v2` once with instrumental mode enabled
and a duration of 64 seconds. Job `304f4e9c-fb3b-4322-b362-d1bfd3bfaf10`
returned an MP3 with SHA-256
`c7bad34f94d17ba68da6ada532cce86201aaeb82a2fb64d41fbeeaeeeed9dca7`.
The brief asked for the sound of coming home to a lantern-lit town with
limestone bridges and rooftop gardens. A fingerpicked lute figure and
low cello fifth open the piece. The strings broaden the tune and leave
space for conversation.

The edit trims the opening silence and shortens the final release.
FFmpeg 9.1 produced 2,880,000 playable stereo frames.

```sh
ffmpeg -i original.mp3 -af 'atrim=start=0.18:duration=60,asetpts=PTS-STARTPTS,aresample=48000,afade=t=in:d=0.01,afade=t=out:st=59.9:d=0.1' -ac 2 -ar 48000 -c:a libopus -b:a 128k -application audio -frame_duration 20 -map_metadata -1 sonnenhain.opus
```

## Dialogue

The [world content](../../../../crates/baylee-world-engine/content/sonnenhain.json)
contains the spoken text. An approved conversation selects a cue and the
client resolves the language locally. Missing cues leave the text available.
If a line changes, give it a new cue so older clients stay silent for it.
The [speech masters](../../../../crates/baylee-client/assets/world/audio)
follow the account's sound preference and the device's interface channel.
The music switch is independent.

Each line is one ElevenLabs `eleven_v4` take. Mira uses the library voice
Kerstin (`P2ygBICzuOljdRNfs7RT`), warm at first and then concerned.
Juna uses Trixi (`Igbv47LyIpSi4uRxWzlV`), urgent and then determined.
Source identifiers and checksums identify the original takes without
publishing links to private generation history.

| Cue | File | Generation | MP3 SHA-256 |
| --- | --- | --- | --- |
| `mira.welcome` | `mira-de.wav` | `8AMPR2wGOKNPLuQQxj7V` | `ee89a89e9573ba13f74756d538bc37340f600dbc6d76b94683d8f29c4504701e` |
| `mira.welcome` | `mira-en.wav` | `tR1D0cZ4xIraJdBDMlv6` | `1a2354ac018cfe6b4ef91bc491405dfc8902a9334fb55b6969ddad5ef42b17bb` |
| `juna.bridge` | `juna-de.wav` | `ikuMDtg0fNr5Pln1AGKr` | `44ae4285e26f1ffe9d9466432fb51f8ab1a926b12e88574f36ed51a44c401561` |
| `juna.bridge` | `juna-en.wav` | `arMNWrA49jXPustghK0o` | `4dde6fb357797b69651fdf80e1218b2f7056d282ac93ca8bc0a85951d8002e26` |

All four use the same loudness target and short head and tail padding.

```sh
ffmpeg -i mira-de.mp3 -af 'loudnorm=I=-17:LRA=9:TP=-3,aresample=32000,adelay=80:all=1,apad=pad_dur=0.1' -ar 32000 -ac 1 -c:a pcm_s16le -map_metadata -1 mira-de.wav
```

## Scope of use

These are game assets for the non-commercial project. No exclusive rights
are claimed. Keep the recordings and derived data out of model training.
Do not offer the score as a music library. Commercial rights vary by plan.
The music was generated through Higgsfield, whose provider agreement was
not available for review. See the [asset review](../../../../docs/legal.md),
[Higgsfield terms](https://higgsfield.ai/terms-of-use-agreement) §§4.4 and
5.2(iv), [ElevenLabs EEA terms](https://elevenlabs.io/terms-of-use-eu) §4,
[Voice Library Addendum](https://elevenlabs.io/vlaeu) §2 and
[Music Terms](https://elevenlabs.io/music-terms) §4.
