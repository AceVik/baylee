use super::*;

// Eight frames fading from black to white with reordered B pictures.
// ffmpeg -f lavfi -i color=white:s=74x66:r=30 -vf fade=in:0:8 -frames:v 8
//   -vcodec libx265 -preset veryfast -x265-params
//   no-info=1:open-gop=0:scenecut=0:b-adapt=0:bframes=3:colorprim=bt709:transfer=bt709:colormatrix=bt709:range=limited
//   -vtag hvc1 -movflags +faststart -map_metadata -1 -an reordered.mp4
const CLIP: &[u8] = include_bytes!("../../tests/fixtures/reordered.mp4");

fn read(bytes: &[u8]) -> Result<Hevc, Error> {
    Hevc::read(bytes, &Bounds::COSMETIC)
}

fn body(kind: &[u8]) -> usize {
    CLIP.windows(kind.len()).position(|v| v == kind).unwrap() + kind.len()
}

#[test]
fn presentation_is_a_permutation_after_removing_the_edit_delay() {
    let video = read(CLIP).unwrap();
    let track = &video.track;
    assert_eq!((track.width, track.height), (74, 66));
    assert_eq!(video.presentation, [0, 4, 2, 1, 3, 7, 6, 5]);
    assert_eq!(track.samples.len(), video.presentation.len());
    assert_eq!(track.duration_ns(), 266_666_666);
    assert_eq!(
        video.parameter_sets.each_ref().map(|set| set[0]),
        [64, 66, 68]
    );
    assert_eq!(video.configuration[21] & 3, 3);
    let mut offset = body(b"mdat");
    for (i, sample) in track.samples.iter().enumerate() {
        assert_eq!(sample.offset, offset);
        assert_eq!(
            sample.start_ns(track.timescale),
            i as u64 * 1_000_000_000 / 30
        );
        assert_eq!(CLIP[sample.offset + 4] >> 1 == 20, i == 0);
        offset += sample.len;
    }
    assert_eq!(offset, CLIP.len());
}

#[test]
fn signed_composition_offsets_need_no_edit_delay() {
    let mut bytes = CLIP.to_owned();
    let elst = body(b"elst");
    bytes[elst + 12..elst + 16].copy_from_slice(&0u32.to_be_bytes());
    let ctts = body(b"ctts");
    bytes[ctts] = 1;
    for entry in bytes[ctts + 8..ctts + 8 + 8 * 8].as_chunks_mut::<8>().0 {
        let delay = i32::from_be_bytes(entry[4..].try_into().unwrap()) - 1024;
        entry[4..].copy_from_slice(&delay.to_be_bytes());
    }
    assert_eq!(read(&bytes), read(CLIP));
}

#[test]
fn a_clip_must_fit_the_bounds_even_with_coding_padding() {
    let b = Bounds::COSMETIC;
    for bounds in [
        Bounds {
            max_bytes: CLIP.len() - 1,
            ..b
        },
        Bounds {
            max_samples: 7,
            ..b
        },
        Bounds { max_side: 73, ..b },
        // Track fits, but its 80 × 72 backing planes must also fit.
        Bounds {
            pixel_limit: 74 * 66,
            ..b
        },
        Bounds {
            max_duration_ms: 266,
            ..b
        },
        Bounds {
            exact_side: Some(74),
            ..b
        },
    ] {
        assert!(Hevc::read(CLIP, &bounds).is_err());
    }
    for end in 0..CLIP.len() {
        assert!(read(&CLIP[..end]).is_err());
    }
}

#[test]
fn invalid_offsets_runs_and_clocks_are_refused() {
    for (kind, position, value) in [
        (b"stsz", 8, u32::MAX),
        (b"stsz", 12, 0),
        (b"stsz", 12, u32::MAX),
        (b"stco", 8, 0),
        (b"stco", 8, body(b"mdat") as u32 + 1),
        (b"stsc", 8, 2),
        (b"stsc", 12, u32::MAX),
        (b"stsc", 16, 2),
        (b"stss", 8, 2),
        (b"stts", 12, 0),
        (b"mdhd", 12, 0),
        (b"elst", 12, 0),
        (b"ctts", 8, u32::MAX),
        (b"ctts", 20, 512),  // Reuses display index zero.
        (b"ctts", 20, 1025), // Fractional frame.
        (b"ctts", 20, u32::MAX),
        (b"url ", 0, 0),
    ] {
        let mut bytes = CLIP.to_owned();
        let at = body(kind) + position;
        bytes[at..at + 4].copy_from_slice(&value.to_be_bytes());
        assert!(read(&bytes).is_err(), "{kind:?} at {position}");
    }
}

#[test]
fn compressed_samples_cannot_change_the_checked_parameter_sets() {
    let movie = read(CLIP).unwrap();
    for (i, sample) in movie.track.samples.iter().enumerate() {
        let mut bytes = CLIP.to_owned();
        let nal = sample.offset + 4;
        for kind in [32, 33, 34, 39, if i == 0 { 1 } else { 20 }] {
            bytes[nal] = kind << 1;
            assert!(read(&bytes).is_err());
        }
        let mut bytes = CLIP.to_owned();
        bytes[nal + 3..nal + 8].copy_from_slice(&[0, 0, 1, 66, 1]);
        assert!(read(&bytes).is_err());
    }
    for index in [0, 1, 16, 17, 18, 21, 22, 23, 24, 26, 28] {
        let mut bytes = CLIP.to_owned();
        bytes[body(b"hvcC") + index] ^= 0xff;
        assert!(read(&bytes).is_err(), "config byte {index}");
    }
    let mut bytes = CLIP.to_owned();
    let sps = &movie.parameter_sets[1];
    let sps_start = body(sps) - sps.len();
    // The sample table is unchanged, only the SPS dimensions differ.
    bytes[sps_start + 18] ^= 4;
    assert!(read(&bytes).is_err());
}

#[test]
fn start_codes_are_rejected_at_every_alignment_including_overlaps() {
    for mut pattern in 0..3_u32.pow(8) {
        let bytes: [u8; 8] = std::array::from_fn(|_| {
            let value = (pattern % 3) as u8;
            pattern /= 3;
            value
        });
        assert_eq!(
            nal::contains_start_code(&bytes),
            bytes.array_windows().any(|w| w == &[0, 0, 1])
        );
    }
}
