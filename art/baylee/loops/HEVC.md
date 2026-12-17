# HEVC vista companions · 17 December 2026

The approved 4 December portal and tavern animations (12 December mobile
derivatives) supply track 0:v:1. Track 0:v:0 is the poster. The archived
MP4s in art/baylee/loops are the *previous* paintings and cuts. Keep the
shipped AVIFs intact as the reference and software fallback. The HEVC
encodes add a lossy generation. Measurements use the AVIF tracks because
the current pre-encode 60 fps masters were unavailable.

FFmpeg 9.1 with libx265 4.3+1-e9b8812, CRF variable bitrate, closed GOP,
one IDR, fast-start hvc1, Main 8-bit 4:2:0 limited BT.709, video only.
All clips last eight seconds. Desktop has 480 frames at 3840 × 2160,
mobile has 240 at 1280 × 720. Timescale 60000. Streams have different
size/quality targets because the two paintings have different motion.

| Clip | AVIF bytes | HEVC bytes | CRF | VMAF | SSIM | seam AVIF → HEVC |
|---|---:|---:|---:|---:|---:|---:|
| world | 18,532,989 | 18,690,289 | 19 | 95.86 | .992427 | 1.5367 → 1.9711 |
| tavern | 16,981,216 | 14,471,320 | 18 | 94.66 | .992578 | 1.4165 → 1.5271 |
| world-mobile | 4,316,755 | 5,938,234 | 20 | 96.45 | .990405 | 2.0287 → 2.4112 |
| tavern-mobile | 2,586,289 | 3,745,912 | 18 | 95.51 | .992537 | 1.8717 → 1.9678 |

Same-size libvmaf v0.6.1 samples every eighth desktop frame and every
second mobile frame. FFmpeg SSIM All covers every frame. Seam is the
absolute channel difference averaged over RGB24 frames 239/479 and 0,
scaled to 640 × 360 by area averaging, in levels out of 255. Changes in
the animation itself contribute to this value. The tavern already has a
larger step across its seam than within the rest of the approved loop.
The mobile portal's smaller 5.65 MB trial had a 2.9952 step. Allocating
extra bits at the seam moved it below the normal maximum of 2.8928.

## Reproduce from the repo root, writing trials to a fresh directory

Substitute the clip stem for NAME, 480 or 240 for COUNT, the CRF above for
QUALITY, and append the extra x265 settings for that row in place of EXTRA.

```
ffmpeg -threads 2 -i crates/baylee-client-table/src/vista/loops/NAME.avif -map 0:v:1 -an -frames:v COUNT -c:v libx265 -preset medium -crf QUALITY -x265-params 'pools=3:frame-threads=2:lookahead-threads=1:keyint=600:scenecut=0:open-gop=0:repeat-headers=0:no-info=1:aq-mode=2:cutree=1:bframes=4:colorprim=bt709:transfer=bt709:colormatrix=bt709:range=limitedEXTRA' -tag:v hvc1 -pix_fmt yuv420p -colorspace bt709 -color_range tv -color_trc bt709 -color_primaries bt709 -movflags +faststart -video_track_timescale 60000 -map_metadata -1 /private/tmp/NAME.mp4
```

- world has an empty EXTRA.
- tavern uses `:zones=0,0,q=17/469,473,q=20/474,476,q=18/477,478,q=16/479,479,q=15`.
- world-mobile uses `:aq-strength=0.95:psy-rd=1.5:psy-rdoq=0.5:rdoq-level=1:qcomp=0.70:rc-lookahead=30:zones=0,0,q=17/230,233,q=20/234,236,q=17/237,238,q=15/239,239,q=13`.
- tavern-mobile uses `:zones=0,1,q=10/2,4,q=14/230,233,q=17/234,236,q=14/237,238,q=11/239,239,q=9`.

Compare the candidate using STRIDE 8 for desktop or 2 for mobile.

```
ffmpeg -threads 2 -i /private/tmp/NAME.mp4 -threads 2 -i crates/baylee-client-table/src/vista/loops/NAME.avif -filter_complex_threads 1 -filter_complex '[0:v:0]settb=AVTB,setpts=PTS-STARTPTS,split[d][d2];[1:v:1]settb=AVTB,setpts=PTS-STARTPTS,split[r][r2];[d][r]ssim[s];[d2][r2]libvmaf=n_threads=2:n_subsample=STRIDE[v]' -map '[s]' -map '[v]' -an -f null -
```
