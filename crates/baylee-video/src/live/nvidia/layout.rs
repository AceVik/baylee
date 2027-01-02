//! Where things lie in the structures of NVIDIA's encoder, version 13.0,
//! which every driver from 570 on knows.
//!
//! The numbers were read off the public header (`nvEncodeAPI.h`, MIT) by a
//! program of `offsetof`s, for machines with eight-byte pointers. What is not
//! named here stays zero, as the header asks for.
#![forbid(unsafe_code)]

/// The version every structure names, and every session.
pub const API: u32 = 13;

const fn version(number: u32) -> u32 {
    API | number << 16 | 7 << 28
}

const LATER: u32 = 1 << 31;

/// A structure's bytes.
#[repr(C, align(8))]
pub struct Block<const LEN: usize>(pub [u8; LEN]);

impl<const LEN: usize> Block<LEN> {
    pub const fn new(version: u32) -> Self {
        let mut all = Self([0; LEN]);
        let bytes = version.to_le_bytes();
        let mut at = 0;
        while at < 4 {
            all.0[at] = bytes[at];
            at += 1;
        }
        all
    }

    pub fn put(&mut self, at: usize, value: u32) {
        self.0[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }

    pub fn put_byte(&mut self, at: usize, value: u8) {
        self.0[at] = value;
    }

    pub fn put_long(&mut self, at: usize, value: u64) {
        self.0[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }

    pub fn put_guid(&mut self, at: usize, guid: Guid) {
        self.0[at..at + 16].copy_from_slice(&guid.0);
    }

    /// Writes `value` into the word at `at`, from `bit` on.
    pub fn put_bits(&mut self, at: usize, bit: u32, wide: u32, value: u32) {
        let mask = ((1 << wide) - 1) << bit;
        let word = self.get(at) & !mask | value << bit & mask;
        self.put(at, word);
    }

    pub fn flag(&mut self, (at, bit): (usize, u32), on: bool) {
        self.put_bits(at, bit, 1, on.into());
    }

    pub fn get(&self, at: usize) -> u32 {
        let mut word = [0; 4];
        word.copy_from_slice(&self.0[at..at + 4]);
        u32::from_le_bytes(word)
    }

    pub fn get_long(&self, at: usize) -> u64 {
        let mut word = [0; 8];
        word.copy_from_slice(&self.0[at..at + 8]);
        u64::from_le_bytes(word)
    }
}

/// Sixteen bytes that name something. The library takes some of them by value,
/// as it would four numbers.
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Guid(pub [u8; 16]);

const fn guid(number: u128) -> Guid {
    Guid(number.to_be_bytes())
}

pub const H264: Guid = guid(0x6227_c86b_634e_a44c_aa85_1e50_f321_f6bf);
pub const H265: Guid = guid(0x88dc_0c79_2245_7b4d_9425_bda9_975f_7603);
pub const AV1: Guid = guid(0x8922_350a_a70a_5947_862d_5d15_cd16_d254);
pub const H264_HIGH: Guid = guid(0x09c3_cbe7_7a4f_894b_af2a_d537_c92b_e310);
pub const H265_MAIN10: Guid = guid(0x6c2b_4dfa_5b3a_1a41_8018_0a3f_5e3c_9be5);
pub const AV1_MAIN: Guid = guid(0xf539_2a5f_4ef1_954f_9a9e_b76d_568f_cf97);
/// How carefully it looks, from 1 to 7.
pub const PRESETS: [Guid; 7] = [
    guid(0x3e8d_0afc_f845_f84c_80c7_2988_7159_0ebf),
    guid(0xb8cf_81f5_d688_8143_93f0_df13_f9c2_7dab),
    guid(0x1001_8536_073a_1f44_94d5_3670_631f_91f6),
    guid(0x26b8_a790_06df_6248_b9d2_cd6d_73a0_8681),
    guid(0xb4e6_c621_7a29_ba4c_998f_b6cb_de72_ade3),
    guid(0x79c2_758e_9962_b64a_8302_0b21_5a33_5cf5),
    guid(0x128c_8484_716f_134c_931b_53e2_83f5_7974),
];

/// The list of the library's functions.
pub mod calls {
    pub type List = super::Block<2552>;
    pub const VERSION: u32 = super::version(2);
    pub const CAPS: usize = 64;
    pub const INITIALIZE: usize = 96;
    pub const NEW_INPUT: usize = 104;
    pub const DROP_INPUT: usize = 112;
    pub const NEW_OUTPUT: usize = 120;
    pub const DROP_OUTPUT: usize = 128;
    pub const ENCODE: usize = 136;
    pub const LOCK_OUTPUT: usize = 144;
    pub const UNLOCK_OUTPUT: usize = 152;
    pub const LOCK_INPUT: usize = 160;
    pub const UNLOCK_INPUT: usize = 168;
    pub const CLOSE: usize = 224;
    pub const FORGET: usize = 232;
    pub const OPEN: usize = 240;
    pub const CHANGE: usize = 264;
    pub const PRESET: usize = 320;
}

/// What a session is opened with.
pub mod opening {
    pub type Opening = super::Block<1552>;
    pub const VERSION: u32 = super::version(1);
    pub const KIND: usize = 4;
    pub const DEVICE: usize = 8;
    pub const API: usize = 24;
    /// A device of CUDA's.
    pub const CUDA: u32 = 1;
}

/// A question about what the chip can do.
pub mod caps {
    pub type Question = super::Block<256>;
    pub const VERSION: u32 = super::version(1);
    pub const WHICH: usize = 4;
    pub const WIDE: u32 = 16;
    pub const HIGH: u32 = 17;
    pub const KEPT: u32 = 40;
    pub const LEAST_WIDE: u32 = 45;
    pub const LEAST_HIGH: u32 = 46;
}

/// What the encoder is.
pub mod start {
    pub type Start = super::Block<1800>;
    pub const VERSION: u32 = super::version(7) | super::LATER;
    pub const CODEC: usize = 4;
    pub const PRESET: usize = 20;
    pub const WIDE: usize = 36;
    pub const HIGH: usize = 40;
    pub const SHOWN_WIDE: usize = 44;
    pub const SHOWN_HIGH: usize = 48;
    pub const RATE: usize = 52;
    pub const RATE_UNDER: usize = 56;
    pub const CONFIG: usize = 88;
    pub const MOST_WIDE: usize = 96;
    pub const MOST_HIGH: usize = 100;
    pub const TUNING: usize = 136;
    /// Nothing waits for a later picture.
    pub const PROMPT: u32 = 3;
}

/// How it codes.
pub mod config {
    pub type Config = super::Block<3584>;
    pub const VERSION: u32 = super::version(9) | super::LATER;
    pub const PROFILE: usize = 4;
    pub const KEY_EVERY: usize = 20;
    pub const NEVER: u32 = u32::MAX;
    pub const STEP: usize = 24;
    const RATE: usize = 40;
    pub const MODE: usize = RATE + 4;
    /// The same amount all the time.
    pub const EVEN: u32 = 2;
    pub const BITS: usize = RATE + 20;
    pub const MOST_BITS: usize = RATE + 24;
    pub const ROOM: usize = RATE + 28;
    pub const ROOM_FIRST: usize = RATE + 32;
    const FLAGS: usize = RATE + 36;
    pub const BY_PLACE: (usize, u32) = (FLAGS, 3);
    pub const AHEAD: (usize, u32) = (FLAGS, 5);
    pub const BY_TIME: (usize, u32) = (FLAGS, 8);
    pub const IN_ORDER: (usize, u32) = (FLAGS, 9);
    pub const KEY_SCALE: usize = RATE + 92;
    pub const PASSES: usize = RATE + 100;
    /// Where the codec's own part begins.
    pub const OWN: usize = 168;
}

/// The part of H.264.
pub mod h264 {
    use super::config::OWN;
    pub const HEADERS: (usize, u32) = (OWN, 12);
    pub const KEEPS: (usize, u32) = (OWN, 14);
    pub const KEY_EVERY: usize = OWN + 8;
    pub const MOST_REFS: usize = OWN + 60;
    const SAYS: usize = OWN + 72;
    pub const SAYS_KIND: usize = SAYS + 8;
    pub const SAYS_FORMAT: usize = SAYS + 12;
    pub const SAYS_COLOURS: usize = SAYS + 20;
    pub const COLOURS: [usize; 3] = [SAYS + 24, SAYS + 28, SAYS + 32];
    pub const KEPT: usize = OWN + 184;
    pub const REFS: usize = OWN + 204;
}

/// The part of H.265, whose words about colours are those of H.264.
pub mod h265 {
    use super::config::OWN;
    const FLAGS: usize = OWN + 16;
    pub const KEEPS: (usize, u32) = (FLAGS, 5);
    pub const HEADERS: (usize, u32) = (FLAGS, 7);
    pub const KEY_EVERY: usize = OWN + 20;
    pub const MOST_REFS: usize = OWN + 32;
    pub const KEPT: usize = OWN + 36;
    const SAYS: usize = OWN + 64;
    pub const SAYS_KIND: usize = SAYS + 8;
    pub const SAYS_FORMAT: usize = SAYS + 12;
    pub const SAYS_COLOURS: usize = SAYS + 20;
    pub const COLOURS: [usize; 3] = [SAYS + 24, SAYS + 28, SAYS + 32];
    pub const REFS: usize = OWN + 184;
    pub const DEPTH: usize = OWN + 200;
    pub const DEPTH_IN: usize = OWN + 204;
}

/// The part of AV1.
pub mod av1 {
    use super::config::OWN;
    const FLAGS: usize = OWN + 16;
    pub const HEADERS: (usize, u32) = (FLAGS, 5);
    pub const KEEPS: (usize, u32) = (FLAGS, 12);
    pub const KEY_EVERY: usize = OWN + 20;
    pub const MOST_REFS: usize = OWN + 32;
    pub const COLOURS: [usize; 3] = [OWN + 68, OWN + 72, OWN + 76];
    pub const REFS: usize = OWN + 104;
    pub const DEPTH: usize = OWN + 112;
    pub const DEPTH_IN: usize = OWN + 116;
    pub const KEPT: usize = OWN + 120;
}

/// What a preset stands for.
pub mod preset {
    pub type Preset = super::Block<5128>;
    pub const VERSION: u32 = super::version(5) | super::LATER;
    pub const CONFIG: usize = 8;
}

/// A change while it runs.
pub mod change {
    pub type Change = super::Block<1816>;
    pub const VERSION: u32 = super::version(2) | super::LATER;
    pub const START: usize = 8;
    pub const ANEW: (usize, u32) = (1808, 0);
    pub const KEY: (usize, u32) = (1808, 1);
}

/// A picture's place.
pub mod input {
    pub type New = super::Block<776>;
    pub const NEW_VERSION: u32 = super::version(2);
    pub const WIDE: usize = 4;
    pub const HIGH: usize = 8;
    pub const FORMAT: usize = 16;
    pub const NV12: u32 = 1;
    pub const PLACE: usize = 24;
    pub type Lock = super::Block<1544>;
    pub const LOCK_VERSION: u32 = super::version(1);
    pub const WHICH: usize = 8;
    pub const DATA: usize = 16;
    pub const PITCH: usize = 24;
}

/// The place of what comes out.
pub mod output {
    pub type New = super::Block<776>;
    pub const NEW_VERSION: u32 = super::version(1);
    pub const PLACE: usize = 16;
    pub type Lock = super::Block<1544>;
    pub const LOCK_VERSION: u32 = super::version(2) | super::LATER;
    pub const WHICH: usize = 8;
    pub const LEN: usize = 36;
    pub const DATA: usize = 56;
}

/// One picture.
pub mod picture {
    pub type Picture = super::Block<3360>;
    pub const VERSION: u32 = super::version(7) | super::LATER;
    pub const WIDE: usize = 4;
    pub const HIGH: usize = 8;
    pub const PITCH: usize = 12;
    pub const FLAGS: usize = 16;
    pub const KEY: u32 = 2;
    pub const HEADERS: u32 = 4;
    pub const END: u32 = 8;
    pub const NUMBER: usize = 20;
    pub const TIME: usize = 24;
    pub const FROM: usize = 40;
    pub const TO: usize = 48;
    pub const FORMAT: usize = 64;
    pub const SHAPE: usize = 68;
    pub const WHOLE: u32 = 1;
    /// What kind it is: made from others, or standing for itself.
    pub const KIND: usize = 72;
    pub const KIND_KEY: u32 = 3;
    const OWN: usize = 80;
    /// Its place in the order they are shown, which is that of each codec's
    /// own part.
    pub const ORDER: usize = OWN;
    /// Of each codec: whether others are made from it, whether it is kept,
    /// whether it is made from kept ones, where it is kept and which ones it
    /// is made from.
    pub struct Kept {
        pub needed: usize,
        pub keep: (usize, u32),
        pub from: (usize, u32),
        pub place: usize,
        pub which: usize,
    }
    pub const H264: Kept = Kept {
        needed: OWN + 8,
        keep: (OWN + 20, 2),
        from: (OWN + 20, 3),
        place: OWN + 56,
        which: OWN + 60,
    };
    pub const H265: Kept = Kept {
        needed: OWN + 4,
        keep: (OWN + 16, 2),
        from: (OWN + 16, 3),
        place: OWN + 44,
        which: OWN + 48,
    };
    pub const AV1: Kept = Kept {
        needed: OWN + 4,
        keep: (OWN + 16, 10),
        from: (OWN + 16, 11),
        place: OWN + 72,
        which: OWN + 76,
    };
}
