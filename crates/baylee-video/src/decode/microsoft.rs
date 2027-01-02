//! What Windows decodes with.
//!
//! Its own decoder of H.264 is in every edition with media features. Those of
//! H.265 and AV1 come from its store, and few players have them
//! ([`transform`]). All take the graphics card where it can, and those of
//! H.264 and H.265 the processor otherwise. Where they are missing, the card
//! decodes without them ([`direct`]).

#![allow(unsafe_code)]

mod direct;
mod transform;

pub(super) use direct::Session as Direct;
pub(super) use transform::Session;

use std::sync::OnceLock;

use windows::{
    Win32::Graphics::Direct3D11::{
        D3D11_DECODER_PROFILE_AV1_VLD_PROFILE0, D3D11_DECODER_PROFILE_H264_VLD_NOFGT,
        D3D11_DECODER_PROFILE_HEVC_VLD_MAIN, D3D11_DECODER_PROFILE_HEVC_VLD_MAIN10,
    },
    core::GUID,
};

use crate::{Codec, Setup, stream::Shape};

/// How a card calls what it decodes.
fn profile(codec: Codec, shape: Shape) -> GUID {
    match codec {
        Codec::Av1 => D3D11_DECODER_PROFILE_AV1_VLD_PROFILE0,
        Codec::H265 if shape.deep => D3D11_DECODER_PROFILE_HEVC_VLD_MAIN10,
        Codec::H265 => D3D11_DECODER_PROFILE_HEVC_VLD_MAIN,
        Codec::H264 => D3D11_DECODER_PROFILE_H264_VLD_NOFGT,
    }
}

/// Whether this edition of Windows has a decoder for it, or the card. To ask
/// takes a moment, so it is asked once.
pub(super) fn knows(codec: Codec) -> bool {
    static H265: OnceLock<bool> = OnceLock::new();
    static H264: OnceLock<bool> = OnceLock::new();
    let known = match codec {
        Codec::Av1 => return true,
        Codec::H265 => &H265,
        Codec::H264 => &H264,
    };
    *known.get_or_init(|| {
        let media = transform::all(codec).is_ok_and(|all| !all.is_empty());
        media || codec == Codec::H265 && direct::knows(codec)
    })
}

/// A picture as the decoders here want it: units behind start codes instead of
/// their lengths, and the headers before one to start with.
fn stream(setup: &Setup, coded: &[u8]) -> Vec<u8> {
    const CODE: [u8; 4] = [0, 0, 0, 1];
    let mut out = Vec::with_capacity(coded.len() + 256);
    let sets: &[Vec<u8>] = match setup {
        Setup::Av1(header) => {
            if setup.starts(coded) {
                out.extend(header);
            }
            out.extend(coded);
            return out;
        }
        Setup::H265(sets) => sets,
        Setup::H264(sets) => sets,
    };
    if setup.starts(coded) {
        for set in sets {
            out.extend(CODE);
            out.extend(set);
        }
    }
    let mut rest = coded;
    while let Some((len, after)) = rest.split_first_chunk::<4>() {
        let (unit, after) = after
            .split_at_checked(u32::from_be_bytes(*len) as usize)
            .unwrap_or((after, &[]));
        out.extend(CODE);
        out.extend(unit);
        rest = after;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decode::{Maker, tests::demanded};

    #[test]
    fn who_is_asked_twice_says_the_same() {
        for codec in [Codec::H265, Codec::H264] {
            let all = transform::all(codec).is_ok_and(|all| !all.is_empty());
            let known = knows(codec);
            assert!(known == knows(codec) && known >= all);
        }
        // Editions without media features have none.
        if demanded(Maker::Media) {
            assert!(knows(Codec::H264));
        }
        if demanded(Maker::Card) {
            assert!(knows(Codec::H265));
        }
    }

    #[test]
    fn units_stand_behind_start_codes() {
        let setup = Setup::H264([vec![0x67, 1], vec![0x68, 2]]);
        let coded = [0, 0, 0, 2, 0x65, 0x88, 0, 0, 0, 3, 0x65, 9, 9];
        let all = [
            0, 0, 0, 1, 0x67, 1, 0, 0, 0, 1, 0x68, 2, 0, 0, 0, 1, 0x65, 0x88, 0, 0, 0, 1, 0x65, 9,
            9,
        ];
        assert_eq!(stream(&setup, &coded), all);
        // One that is no start, and one that says it is longer than it is.
        let coded = [0, 0, 0, 2, 0x41, 0x88, 0, 0, 0, 9, 0x41, 9];
        let all = [0, 0, 0, 1, 0x41, 0x88, 0, 0, 0, 1, 0x41, 9];
        assert_eq!(stream(&setup, &coded), all);
    }
}
