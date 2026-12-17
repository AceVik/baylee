use super::*;
use crate::{Hevc, Matrix};

// Eight 74 × 66 pictures, coded 80 × 72, in presentation order 0,4,2,1,3,7,6,5.
const CLIP: &[u8] = include_bytes!("../../tests/fixtures/reordered.mp4");

// Independent FFmpeg software decoder reference, showinfo's per-plane checksum.
const LUMA: [u32; 8] = [
    0x0FCF_314F,
    0x4A3B_379D,
    0xB620_4AD7,
    0xF08C_5125,
    0x5C80_645F,
    0x2732_6799,
    0xF1D5_6AD3,
    0xCD83_8121,
];

fn checksum(input: &[u8], pitch: usize, width: usize) -> u32 {
    let (mut a, mut b) = (0_u32, 0_u32);
    for row in input.chunks_exact(pitch) {
        for &sample in &row[..width] {
            a = (a + u32::from(sample)) % 65521;
            b = (b + a) % 65521;
        }
    }
    (b << 16) | a
}

#[test]
fn rejects_bad_sizes_and_configuration_even_without_a_hardware_session() {
    for (width, height) in [(0, 2), (1, 2), (2, 1), (4096, 2160), (u32::MAX, u32::MAX)] {
        assert!(geometry(width, height).is_err());
    }
    assert!(Decoder::hevc(&[vec![], vec![], vec![]], 74, 66).is_err());
    for bytes in [
        &[][..],
        &[0x81, 0, 12],
        &[0x81, 0, 0x4c, 0],
        &[0x81, 32, 12, 0],
    ] {
        assert!(Decoder::av1(bytes, 74, 66).is_err());
    }
    let track = Hevc::read(CLIP, &Bounds::COSMETIC).unwrap();
    // Even-size disagreement with the actual SPS, before session creation.
    assert!(Decoder::hevc(&track.parameter_sets, 76, 66).is_err());
}

#[test]
#[ignore = "requires a free Apple HEVC hardware decoder, outside a process sandbox"]
fn hardware_surfaces_match_reference_through_reorder_discard_and_wrap() {
    let track = Hevc::read(CLIP, &Bounds::COSMETIC).unwrap();
    let mut decoder = Decoder::hevc(&track.parameter_sets, 74, 66).unwrap();
    let mut tight = Frame::default();
    let mut aligned = AlignedPlanes::default();
    let mut packet_count = 0;
    for pass in 0..3 {
        for (&index, sample) in track.presentation.iter().zip(&track.track.samples) {
            let packet = &CLIP[sample.offset..sample.offset + sample.len];
            decoder.decode(packet, index).unwrap();
            assert!(decoder.decode(packet, index).is_err());
            packet_count += 1;
        }
        for (index, &sum) in LUMA.iter().enumerate() {
            if pass == 2 && index % 2 == 0 {
                assert!(decoder.discard(index).unwrap());
            } else if pass == 1 {
                assert!(decoder.take_aligned(index, &mut aligned).unwrap());
                assert_eq!(aligned.matrix, Matrix::Bt709);
                assert_eq!(
                    checksum(aligned.y_plane(), aligned.y_stride as usize, 74),
                    sum
                );
                for plane in [aligned.u_plane(), aligned.v_plane()] {
                    assert_eq!(checksum(plane, aligned.c_stride as usize, 37), 0x6CDF_629E);
                }
            } else {
                assert!(decoder.take(index, &mut tight).unwrap());
                assert_eq!(tight.matrix, Matrix::Bt709);
                assert_eq!(checksum(&tight.y, 74, 74), sum);
                assert_eq!(checksum(&tight.u, 37, 37), 0x6CDF_629E);
                assert_eq!(checksum(&tight.v, 37, 37), 0x6CDF_629E);
            }
            assert!(!decoder.discard(index).unwrap());
        }
    }
    assert_eq!(packet_count, 24);
}
