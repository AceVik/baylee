//! Independent IMA ADPCM blocks. Each starts at an exact PCM sample.
use super::{Description, Kind};

/// Always mono, at 24 kHz.
pub const RATE: u32 = 24_000;
/// Two minutes, including the first predictor of each block.
pub const MAX_SAMPLES: usize = 2_880_000;
/// The number of peak bars in a message.
pub const BARS: usize = 48;
const BLOCK: usize = 481;
const HEADER: usize = 9;
const STEPS: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];
const ADJUST: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];

struct State {
    sample: i16,
    index: u8,
}

impl State {
    fn code(&mut self, next: i16) -> u8 {
        let diff = i32::from(next) - i32::from(self.sample);
        let mut code = if diff < 0 { 8 } else { 0 };
        let mut left = diff.abs();
        let step = STEPS[usize::from(self.index)];
        for (bit, part) in [(4, step), (2, step >> 1), (1, step >> 2)] {
            if left >= part {
                code |= bit;
                left -= part;
            }
        }
        self.apply(code);
        code
    }

    fn apply(&mut self, code: u8) -> i16 {
        let step = STEPS[usize::from(self.index)];
        let mut delta = step >> 3;
        for (bit, part) in [(4, step), (2, step >> 1), (1, step >> 2)] {
            if code & bit != 0 {
                delta += part;
            }
        }
        let value = i32::from(self.sample) + if code & 8 == 0 { delta } else { -delta };
        self.sample = i16::try_from(value).unwrap_or(if value < 0 { i16::MIN } else { i16::MAX });
        let index = i32::from(self.index) + ADJUST[usize::from(code & 7)];
        self.index = u8::try_from(index.clamp(0, 88)).unwrap_or_default();
        self.sample
    }
}

fn size(n: usize) -> usize {
    let blocks = n.div_ceil(BLOCK);
    HEADER + blocks * 4 + (n - blocks).div_ceil(2)
}

/// A peak for each equal part of the recording. No audio data in the preview.
pub fn peaks(samples: &[i16]) -> Vec<u8> {
    let n = samples.len().min(MAX_SAMPLES);
    let mut peaks = vec![0; BARS];
    for (i, &sample) in samples.iter().take(n).enumerate() {
        let level = u8::try_from(sample.unsigned_abs() >> 7).unwrap_or(255);
        let bar = &mut peaks[i * BARS / n];
        *bar = (*bar).max(level);
    }
    peaks
}

/// Encode freshly captured PCM, returning its exact description and file.
pub fn encode(samples: &[i16]) -> Option<(Description, Vec<u8>)> {
    if !(1..=MAX_SAMPLES).contains(&samples.len()) {
        return None;
    }
    let count = u32::try_from(samples.len()).ok()?;
    let mut out = Vec::with_capacity(size(samples.len()));
    out.extend_from_slice(b"BVCM\x01");
    out.extend_from_slice(&count.to_le_bytes());
    let mut index = 0;
    for block in samples.chunks(BLOCK) {
        let mut state = State {
            sample: block[0],
            index,
        };
        out.extend_from_slice(&state.sample.to_le_bytes());
        out.extend_from_slice(&[state.index, 0]);
        for pair in block[1..].chunks(2) {
            let lo = state.code(pair[0]);
            let hi = pair.get(1).map_or(0, |&sample| state.code(sample));
            out.push(lo | (hi << 4));
        }
        index = state.index;
    }
    Some((
        Description {
            what: Kind::Voice,
            width: 0,
            height: 0,
            ms: count.div_ceil(24),
            preview: peaks(samples),
        },
        out,
    ))
}

/// Decode only a verified file. Check the duration and full layout before allocating.
pub fn decode(bytes: &[u8], ms: u32) -> Option<Vec<i16>> {
    let header = bytes.strip_prefix(b"BVCM\x01")?;
    let count = u32::from_le_bytes(header.get(..4)?.try_into().ok()?);
    let n = usize::try_from(count).ok()?;
    if !(1..=MAX_SAMPLES).contains(&n) || count.div_ceil(24) != ms || size(n) != bytes.len() {
        return None;
    }
    let mut out = Vec::with_capacity(n);
    for block in bytes[HEADER..].chunks(4 + BLOCK / 2) {
        let mut state = State {
            sample: i16::from_le_bytes([block[0], block[1]]),
            index: block[2],
        };
        if state.index > 88 || block[3] != 0 {
            return None;
        }
        out.push(state.sample);
        for &pair in &block[4..] {
            out.push(state.apply(pair & 15));
            if out.len() < n {
                out.push(state.apply(pair >> 4));
            } else if pair >> 4 != 0 {
                return None;
            }
        }
    }
    (out.len() == n).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_vector_and_odd_nibble_padding() {
        let (d, bytes) = encode(&[0, 1, 1, 0, 0]).unwrap();
        assert_eq!(&bytes, b"BVCM\x01\x05\0\0\0\0\0\0\0\x01\x09");
        assert_eq!(decode(&bytes, d.ms).unwrap(), [0, 1, 1, 0, 0]);
        let (_, mut bytes) = encode(&[1, 2]).unwrap();
        *bytes.last_mut().unwrap() |= 0x10;
        assert!(decode(&bytes, 1).is_none());
    }
    #[test]
    fn absurd_counts_wrong_time_and_invalid_states_are_refused() {
        let (d, bytes) = encode(&[1; 500]).unwrap();
        assert!(decode(&bytes, d.ms + 1).is_none());
        for pos in [0, 4, 8, 11, 12, HEADER + 244 + 2] {
            let mut bad = bytes.clone();
            bad[pos] = 255;
            assert!(decode(&bad, d.ms).is_none());
        }
        for end in 0..bytes.len() {
            assert!(decode(&bytes[..end], d.ms).is_none());
        }
        assert!(encode(&[]).is_none());
    }
    #[test]
    fn a_changed_nibble_cannot_affect_the_next_block() {
        let input: Vec<_> = (0..1000).map(|i| (i % 80 - 40) * 600).collect();
        let (d, mut bytes) = encode(&input).unwrap();
        assert_eq!(d.preview.len(), BARS);
        let original = decode(&bytes, d.ms).unwrap();
        bytes[HEADER + 10] ^= 0xff;
        let changed = decode(&bytes, d.ms).unwrap();
        assert_ne!(original, changed);
        assert_eq!(original[BLOCK], input[BLOCK]);
        assert_eq!(original[BLOCK..], changed[BLOCK..]);
    }
    #[test]
    fn two_minutes_fit_the_sealed_budget() {
        let input = vec![i16::MIN; MAX_SAMPLES + 1];
        assert!(encode(&input).is_none());
        let (d, bytes) = encode(&input[..MAX_SAMPLES]).unwrap();
        assert_eq!(d.ms, 120_000);
        assert!(d.valid());
        assert!(super::super::sealed_len(u32::try_from(bytes.len()).unwrap()).is_some());
        assert_eq!(decode(&bytes, d.ms).unwrap().len(), MAX_SAMPLES);
    }
}
