# Baylee · in sunlight

The project is dedicated to the owner's much-loved cat Baylee, who died on
26 October 2026. The memorial shows her small, slender and curled up asleep
on a sunlit cloud, with the garden birds and pigeons she loved watching.
The world below suggests a future **Baylees World**: an ivory garden city,
bridges, a turquoise river, coast and mountains beneath a broad cloud horizon.
This is atmosphere for the existing login/lobby, not a playable open world.

The cloud portrait is the owner's explicitly approved fourth iteration. Its
PNG is unchanged: subsequent light, breathing and hover decoration are shader
layers. Both new logos include sleeping Baylee. No external game art was used.

| Runtime asset under `crates/baylee-client/assets/` | Master / preparation |
| --- | --- |
| `scenes/baylee-cloud.png` | Approved V4, 1536 × 1024 RGBA, SHA-256 in manifest |
| `scenes/baylees-world.png` | Login portal, 3840 × 2160 RGB24, decoded from the first frame of the shipped world sequence |
| `scenes/tavern-lobby.png` | Lobby tavern, 3840 × 2160 RGB24, decoded from the first frame of the shipped tavern sequence |
| `../web/stills/baylees-world.browser.webp`, `tavern-lobby.browser.webp` | The same two pictures at the same size for the browser's page alone: `cwebp -q 90 -m 6 -sharp_yuv -metadata none` of the two PNGs (882,272 and 857,654 bytes for 8,223,192 and 7,640,139; SSIM 0.984 each). The browser decodes what ends in `.browser.webp` (`vista/loops/still.rs`), so the client never holds their pixels. Make them again whenever a PNG changes; `the_pages_stills_are_the_desktops_pictures` compares them |
| `zones/head-*.webp` | The six pictures behind the head of the zone dialog, [record](zones/README.md) |
| `../../baylee-client-table/src/vista/stills/*.phone.webp` | The same two pictures at 1920 × 1080 for phones, whose film is 1280 × 720: `cwebp -q 90 -m 6 -sharp_yuv -metadata none -resize 1920 1080` of the two PNGs. Compiled into the library in their place; `a_phones_stills_are_the_desktops_pictures` compares them |
| `scenes/lobby/*.webp` | The lobby's painted home: the tavern still carried on by a round table, [record](lobby/README.md) |
| `art/baylee/loops/world-source.mp4`, `tavern-source.mp4` | The untouched AI-generated clips (18.11.2026; `docs/history/2026-11-legal.md` §"New 4K vista loops · 18 November 2026"), both 3840 × 2160 at 24 fps, H.264, about 10 s, made with the owner's Artlist AI toolkit account from the owner's two paintings (`login_img.jpeg`, `lobby_img.jpeg`), which were first enlarged to 4K there with an image model (shown as "Nano Banana Pro"): the gate got glowing runes and wind-borne leaves; the tavern's playing cards got frames and backs of their own, so none shows a Wizards card frame or a real card. `world-source.mp4` (image-to-video, shown as "Omni 1.2", start frame only; SHA-256 `f6a79755…ab1ef0`) is tagged SMPTE 170M but its samples are BT.709. `tavern-source.mp4` (shown as "Kling 3.0", the painting as both start and end frame; SHA-256 `3a610f14…7228a7`) is untagged and BT.601, limited range. Not packaged |
| `art/baylee/loops/world-loop.mp4`, `tavern-loop.mp4` (the masters) | Seamless loops at `60/1` fps, BT.709 `tv`, no audio, made from the sources with `ffmpeg 9.0.2` and Topaz Video AI's `tvai_fi` (`apo-8`). **World** (`510` frames / `8.50 s`): source frames `36..=239` (`204` frames, read as BT.709) closed by a smoothstep cross-fade of the last `36` frames into frames `0..=35` (`blend=all_expr='A*(1-w)+B*w'`, `w = (N/36)^2*(3-2*N/36)`), so the wrap is one frame step like any other; padded with `4` frames of itself at either end, converted to RGB48 by the system `ffmpeg` (`scale=…:flags=accurate_rnd+full_chroma_int+bicubic`; Topaz's own conversion shifts colour), interpolated `tvai_fi=model=apo-8:slowmo=1:rdt=-0.01:fps=60`, trimmed to frames `10..520`, converted back to BT.709 `tv`; the committed master is `libx264 -preset slow -crf 17` of that. **Tavern** (`750` frames / `12.50 s`): source frames `1..=240` (frame `0` repeats frame `1`; the clip ends on its start pose), padded with `8` frames at either end, read as BT.601, slowed by a fifth and interpolated in one pass (`tvai_fi=model=apo-8:slowmo=1.25:rdt=-0.01:fps=60`), trimmed to frames `25..775`, sharpened `unsharp=5:5:0.6:5:5:0` towards the painting (`36.2 dB` → `41.9 dB` against the still), `libx264 -preset slow -crf 14`. Not packaged |
| `crates/baylee-client-table/src/vista/loops/world.avif`, `tavern.avif` | The current login and lobby loops. Both are 3840 × 2160, exact 60 fps (`480` frames / `8.00 s` each), opaque, 8-bit limited-range BT.709. |
| `world.mp4`, `tavern.mp4`, `world-mobile.mp4`, `tavern-mobile.mp4` beside their AVIFs | Optional HEVC renditions of the same scenes for native hardware playback. [Encoding recipe and measurements](loops/HEVC.md). |
| `brand/baylee-logo.png` | Generated transparent wordmark with Baylee, 1942 × 809 |
| `brand/baylee-logo-{48,96,192}.png` | Mechanical downsamples at the named heights |
| `brand/baylee-icon.png` | Seated Baylee crescent-moon icon master, 1254 × 1254 (`painterly-revision.md`) |
| Native/browser icons | `baylee-tools installers art`; browser downsamples 32/180 px |
| `memorial/baylee-{1..5}.jpg` | Owner-supplied photographs, max 1400 px; location/date metadata removed |

### Login and lobby loops from 30 November 2026

The owner supplied `Wind_blowing_through_stone_portal_2fab6172_4K.mp4`
(SHA-256 `ac9c4c94ee9ba48aea97b5996c9b4d1c26c71614f46f0eac1b48b202f892a0eb`)
and `final_lobby.mp4`
(SHA-256 `588d482e664e7407c382f95f33d72765fb8a9850cd117d95df0201521a40c46a`).
Both sources are 3840 × 2160 at 24 fps. The 18 November sources and masters
in the table are retained for provenance.

For each loop, rotate the clip ahead by the overlapping head, then blend its
last 48 (portal) or 36 (tavern) frames into that head with a smoothstep.
Interpolate to 60 fps with Topaz Video AI
(`tvai_fi=model=apo-8:slowmo=1:rdt=-0.01:fps=60`) after converting limited
BT.709 to RGB48. Use eight wrapped input frames before the cut and trim the
twenty interpolated lead-in frames. Two interpolated steps between the final
frame and the first complete the wrap without duplicating the first frame.

Encode without audio using SVT-AV1 4.2 (`-preset 10 -g 600 -loop 0`,
`rc=2:pred-struct=1:hierarchical-levels=0:tile-rows=1:tile-columns=2:aq-mode=2:sharpness=2:enable-tf=0:enable-restoration=0:enable-cdef=1:film-grain=0:film-grain-denoise=0:use-fixed-qindex-offsets=1:key-frame-qindex-offset=0:lp=6`).
The speed, duration and colour are checked by the shipped-loop test. The
stills are RGB24 conversions of frame zero from the final AVIF tracks.

### Login and lobby loops from 4 December 2026

Reworked from owner-approved 4K keyframes generated via Higgsfield and native
3840 × 2160 @ 24 fps Kling 4.0 animations (`login_kling4_4k.mp4`,
`lobby_kling4_4k.mp4`, plus Kling 4.0 return bridge for the portal wrap). The
keyframes are image-model edits on Higgsfield (shown as "GPT Image 2.6" and
"Seedream 5.5") that keep the composition of the earlier stills, which came
from the owner's two paintings; see `docs/history/2026-12-legal.md` §"Vista
loops from Higgsfield · 4 December 2026". The untouched Kling 4.0 downloads are
not committed (like the 30 November sources): `login_kling4_4k.mp4` (Higgsfield
job `2ea20f74-2a94-4af4-8576-f0818ef1359e`, SHA-256
`318d7866149c6f83c931dfbe6e0cf84f8130a63a8a9cb850e399ac18432929bd`) and
`lobby_kling4_4k.mp4` (job `57dc4fbb-ad53-41d8-9210-355601cddf29`, SHA-256
`d531092827abceca70f51a02598232c955f2f0e84c393692d3f1201843bd24da`). Both 24 fps
cyclic masters (`192` frames, portal wrap bridged via three Topaz `apo-8`
optical-flow frames) are interpolated to exact `480` frames @ `60/1` fps
(`8.00 s`) with 8-frame cyclic wrap padding via Topaz Video AI
(`tvai_fi=model=apo-8:slowmo=1:rdt=-0.01:fps=60`) and encoded without audio
using SVT-AV1 4.3.0 (`-preset 4 -g 600 -loop 0`, `crf 21` / `17.67 MiB` for
`world.avif` and `crf 16` / `16.19 MiB` for `tavern.avif`;
`pred-struct=1:hierarchical-levels=0:tile-rows=1:tile-columns=2:aq-mode=2:sharpness=2:enable-tf=0:enable-restoration=0:enable-cdef=1:film-grain=0:film-grain-denoise=0:use-fixed-qindex-offsets=1:key-frame-qindex-offset=0:lp=6`). `scenes/baylees-world.png` and `scenes/tavern-lobby.png` are Frame-0 RGB24
PNG extractions from the final AVIF sequences. Both scenes run at `1.0×`
wall-clock tempo without pointer camera lean.

### Mobile login and lobby loops · 12 December 2026

The mobile derivatives use track `0:v:1` from the 4 December AVIFs.
The first video stream is a still. Selecting every second sample preserves
frame zero for the shader's motion mask, with 240 samples over eight seconds.
The world uses CRF 21 and the tavern CRF 18. From the loop directory, the
world encode is

```sh
ffmpeg -i world.avif -map 0:v:1 -an \
  -vf 'select=not(mod(n\,2)),setpts=N/(30*TB),scale=1280:720:flags=lanczos:in_range=tv:out_range=tv' \
  -r 30 -pix_fmt yuv420p -colorspace bt709 -color_range tv -c:v libsvtav1 \
  -preset 6 -g 300 -crf 21 -svtav1-params 'pred-struct=1:hierarchical-levels=0:tile-rows=0:tile-columns=1:aq-mode=2:sharpness=2:enable-tf=0:enable-restoration=0:enable-cdef=1:film-grain=0:film-grain-denoise=0:use-fixed-qindex-offsets=1:key-frame-qindex-offset=0:lp=4' \
  -loop 0 world-mobile.avif
```

[Exact image generation calls](memorial/prompts.md) preserve the iteration
history; [manifest](memorial/assets.json) identifies the selected outputs and
photo sources. The original photographs remain untouched in Pictures. Their
use in this local album was explicitly requested by the owner on 26 October.
The complete owner-approved remembrance is in the client’s German and English
Fluent files: eight chapters and 37 paragraphs, matching Baylee Central. The
“Bei uns / With us” date range is the time with the family, not an invented lifespan.

The interactive cloud has warm contour light, engraved botanical arcs, a small
sun ornament at the pointer, keyboard focus and an accessible button label.
The book supports independent photo/chapter navigation, a scrollable reading
column, Escape, a focus trap and return to its opener. Its header reuses the
approved cloud material; gold ornaments are geometry, independent of fonts. Reduced motion and low ambient quality freeze all idle movement.
The full-screen world uses one texture with restrained parallax, moving light
and cloud haze; it is a layered image with shader effects, not a 3D city.

[Verification](memorial/verification.md) records the live layout/input iterations,
the motion/still pixel comparison, audio measurements and automated checks.

The [previous sanctuary sources](sanctuary.md) remain as historical authoring
material. The memorial's own piano performance left the client on 22.12.2026.

## The recorded soundtrack (18.11.2026)

AI-generated instrumental music, made on 17–18 November 2026 with the owner's
own paid account on Artlist's AI toolkit (the model shown there as "Lyria 3
Pro") from text prompts written for this project; not Artlist catalog music.
Provenance and terms: `docs/legal/media.md` §"Music, effects and voice" ("The
recorded soundtrack"). The client embeds the `.opus` files
(`client-core::music::recorded`) and plays them; nothing else is played. The
nine of that date:

| File | Master / preparation |
| --- | --- |
| `score/source/titel_C_fanfare.mp3` | Untouched download, title audition C "fanfare": the title theme, and the source of `victory`, `draw` and both stingers |
| `score/source/titel_A_morgenlicht.mp3`, `titel_B_barde.mp3` | Untouched downloads, title auditions A and B: alternatives, kept and not shipped |
| `score/source/lobby.mp3`, `combat.mp3`, `tower.mp3`, `defeat.mp3` | Untouched downloads of the four other pieces |
| `score/out/title.opus` (112.12 s, loops, head over the last 6 s) | `ffmpeg -i titel_C_fanfare.mp3 -af "acompressor=threshold=-20dB:ratio=2:attack=50:release=800:knee=6:detection=rms" -ar 48000 -ac 2 -c:a pcm_s24le title.wav`, then to −18 LUFS |
| `score/out/lobby.opus` (174.90 s, loops, 4 s), `combat.opus` (174.61 s, loops, 4 s), `tower.opus` (154.47 s, loops, 5 s), `defeat.opus` (61.24 s, once) | Straight to 48 kHz stereo WAV (`ffmpeg -i <name>.mp3 -ar 48000 -ac 2 -c:a pcm_s24le <name>.wav`), then to lobby −19, combat −18, tower −19, defeat −18 LUFS |
| `score/out/victory.opus` (43.97 s, once) | `ffmpeg -ss 68.15 -i titel_C_fanfare.mp3 -af "afade=t=in:d=0.03" -ar 48000 -ac 2 -c:a pcm_s24le victory.wav`, then to −16 LUFS |
| `score/out/draw.opus` (19.92 s, once) | `ffmpeg -ss 92.2 -i titel_C_fanfare.mp3 -af "afade=t=in:d=0.4" -ar 48000 -ac 2 -c:a pcm_s24le draw.wav`, then to −19 LUFS |
| `score/out/stinger_call.opus` (6.11 s) | `ffmpeg -ss 34.55 -t 6.1 -i titel_C_fanfare.mp3 -af "afade=t=in:d=0.02,afade=t=out:st=5.0:d=1.1" -ar 48000 -ac 2 -c:a pcm_s24le stinger_call.wav`, then to −15 LUFS |
| `score/out/stinger_epic.opus` (8.61 s) | `ffmpeg -ss 68.15 -t 8.6 -i titel_C_fanfare.mp3 -af "afade=t=in:d=0.03,afade=t=out:st=7.0:d=1.6" -ar 48000 -ac 2 -c:a pcm_s24le stinger_epic.wav`, then to −14 LUFS |

"Then to … LUFS" is, for each WAV: its integrated loudness measured with
`ffmpeg -i <name>.wav -af ebur128 -f null -`, a pure gain to the target
(`-af "volume=<target − measured>dB"`) and the encode
`-c:a libopus -b:a 112k -vbr on -application audio <name>.opus`. Targets: title
−18, lobby −19, combat −18, tower −19, defeat −18, victory −16, draw −19,
stinger_call −15, stinger_epic −14 LUFS; true peaks ≤ −2.4 dBFS. The lengths
above are the playable lengths the client decodes (last granule less the
Opus pre-skip; `music::recorded::tests` holds them to the sample).

### The lobby's playlists (24.12.2026)

Nineteen pieces of 24 December 2026, with `lobby.opus` the lobby's three lists. Which list each is in,
and after which, is a table in `crates/baylee-client-core/src/music/track.rs`:
a piece joins or leaves a list with its line there and its file here. Terms:
`docs/history/2026-12-legal.md` §"The holidays in the lobby · 24 December
2026".

**The carols** are arrangements of our own for guitar, strings, winds, harp and
bells, a different one for each verse. `score/source/carols/<name>.tune` is the
melody with plain chords, `<name>.arr` the arrangement note by note, written by
Claude. Our own program, `score/source/carols/ensemble/`, plays it with
recordings of real instruments, one recorded note for each written one, in one
computed room. Before it plays it checks the score: every note against its
chord, each instrument within its range, the melody whole in every verse, and no
parallel fifths or octaves between the melody, the inner voices and the bass
(parts that double another, and the chords of guitar and harp, are left out). Only the finished files are in
the game. `analysis-carols.txt` has the measurements.

| Recordings | From | Version | Licence |
| --- | --- | --- | --- |
| VSCO 2: Community Edition, by Versilian Studios (Sam Gossner) and Ivy Audio (Simon Dalzell): strings, winds, harp, percussion | [sgossner/VSCO-2-CE](https://github.com/sgossner/VSCO-2-CE) | `44030090`, 4 August 2020 | CC0 1.0 |
| FreePats Spanish classical guitar | [freepats/spanish-classical-guitar](https://github.com/freepats/spanish-classical-guitar) | `6f4eb1b0`, 22 July 2022 | CC0 1.0 |

They were fetched on 24 December 2026 and are not in this repository. To make a
piece again, put them side by side as `vsco2/` and `guitar/` and run, in
`score/source/carols/`:

```
rustc --edition 2024 -O ensemble/main.rs -o /tmp/ensemble
rustc --edition 2024 -O finish.rs -o /tmp/finish
/tmp/ensemble render <samples> <out> ../../out/christmas-round-dance.opus <name>.arr
/tmp/finish <out>/<name>.wav ../../out/<name>.opus 128
```

| File (`score/out/`) | Name | Length | The melody |
| --- | --- | --- | --- |
| `stille-nacht.opus` | Stille Nacht | 124.3 s | Franz Xaver Gruber (died 1863), 1818 |
| `o-tannenbaum.opus` | O Tannenbaum | 110.2 s | folk tune, in print 1799 |
| `es-ist-ein-ros.opus` | Es ist ein Ros entsprungen | 113.2 s | anonymous, in print 1599 |
| `god-rest-ye.opus` | God Rest Ye Merry, Gentlemen | 126.1 s | traditional, in print 1855 |
| `greensleeves.opus` | Greensleeves | 120.0 s | anonymous, registered 1580 |
| `deck-the-halls.opus` | Deck the Halls | 126.5 s | Welsh tune, in print 1794 |
| `auld-lang-syne.opus` | Auld Lang Syne | 119.5 s | Scots tune, in print 1799 |

**The others** are small ensembles with a guitar, made with ElevenLabs Music v2.5
through the owner's Higgsfield account (`elevenlabs_music_v2_5`, 120 s,
instrumental) from the prompts in `score/source/holiday-prompts.json`. No prompt
names a tune, an artist, a composer or a game. The takes as they came (MP3) are
not in this repository.

| File (`score/out/`) | Asked for | Take | Length |
| --- | --- | --- | --- |
| `christmas-round-dance.opus` | a round dance: guitar, fiddle, flute, hand drum, tambourine | `christmas-round-dance-08ba3c3c` | 117.8 s |
| `christmas-lullaby.opus` | a lullaby: guitar, cello, recorder, sleigh bells | `christmas-lullaby-f8447292` | 117.5 s |
| `christmas-old-hymn.opus` | an old hymn: guitar like a lute, cello, viola, low flute | `christmas-old-hymn-1fba6e6f` | 114.5 s |
| `christmas-eve-in-the-tavern.opus` | a waltz: two guitars, fiddle, cello, flute, upright bass, frame drum, bells | `christmas-eve-in-the-tavern-ddc0aec2` | 119.4 s |
| `christmas-snow-and-hearth.opus` | a tender piece: guitar, harp, strings, oboe, violin, horn, celesta | `christmas-snow-and-hearth-8f18adcd` | 116.9 s |
| `christmas-market-dance.opus` | a market dance: guitar, bouzouki, two fiddles, accordion, recorder, dulcimer, drums | `christmas-market-dance-737488dc` | 119.0 s |
| `christmas-winter-hymn.opus` | a winter hymn: guitar, lute, gamba, violins, flute, small organ, handbells | `christmas-winter-hymn-64724d20` | 116.8 s |
| `new-year-dance.opus` | a tavern dance: guitar, fiddle, whistle, frame drum, claps | `new-year-dance-e2c0689e` | 118.0 s |
| `new-year-morning-b.opus` | a hopeful morning: guitar, harp, fiddle, upright bass | `new-year-morning-b-b1a68bfe` | 119.7 s |
| `lobby-fireside.opus` | an evening by the fire: guitar, flute, upright bass | `lobby-fireside-1acd063c` | 118.0 s |
| `lobby-travelling.opus` | a travelling tune: guitar, fiddle, harp, light drum | `lobby-travelling-6e10717d` | 120.0 s |
| `lobby-card-table.opus` | a card-table tune: guitar, flute, upright bass, plucked fiddle | `lobby-card-table-f80d25ce` | 117.8 s |

Each was cut to its first note and half a second after its last ring, faded over
0.45 s, brought to -19.0 LUFS like `lobby.opus` and encoded as Ogg-Opus with
`score/source/carols/finish.rs`: the carols at 128 kbit/s free VBR (146 to
153 kbit/s real), the others at 96 kbit/s constrained. The true peaks are at
most -2.3 dBFS.
