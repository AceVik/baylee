//! The big matrices of the recurrent layers, in whole numbers of eight bits.
//!
//! Ten matrices of 768 by 256 hold nine tenths of the network's numbers. In
//! `f32` a frame would stream eight megabytes through the cache; in bytes it
//! is two, and every machine has an instruction that multiplies and sums four
//! bytes per lane. Each row has a scale of its own, and so has each vector, so
//! what comes out stays within 45 dB of the exact voice and scores the same
//! against a clean recording (PESQ 3.235 and 3.234 over 32 noisy ones).
//!
//! [`Small::times`] has one result on every machine, because whole numbers
//! round nowhere: the tests hold each instruction set to the plain loop.

use super::kernel::{WIDE, Wide};
use super::weights::Reader;

pub const COLUMNS: usize = 256;
/// Columns that lie together, as the instructions sum them up.
const TOGETHER: usize = 4;
const GROUPS: usize = COLUMNS / TOGETHER;

/// 64 rows of four neighbouring columns.
#[derive(Clone, Copy)]
#[repr(C, align(64))]
struct Block([[i8; TOGETHER]; WIDE]);

/// 64 rows of a matrix.
pub struct Panel {
    blocks: Box<[Block; GROUPS]>,
    scale: Wide,
}

type Bytes = [[i8; TOGETHER]; GROUPS];

/// A vector for [`Panel::times`], rounded once for all panels.
pub struct Vector {
    values: Bytes,
    scale: f32,
}

impl Vector {
    /// Rounds `x` to 255 steps, from its largest value down to the opposite.
    #[inline(always)]
    pub fn new(x: &[f32; COLUMNS]) -> Self {
        let most = x.iter().fold(0f32, |most, x| most.max(x.abs()));
        // Silence has nothing to scale, and a scale of zero gives zeros.
        let steps = if most > 0.0 { 127.0 / most } else { 0.0 };
        let mut values = [[0; TOGETHER]; GROUPS];
        for (value, x) in values.as_flattened_mut().iter_mut().zip(x) {
            // Half a step towards the sign, then cut off: to the nearest.
            *value = (x * steps + 0.5f32.copysign(*x)) as i8;
        }
        Self {
            values,
            scale: most / 127.0,
        }
    }
}

/// How this machine multiplies bytes, asked once per frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Way(Kind);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code, reason = "each machine builds its own ways")]
enum Kind {
    Plain,
    #[cfg(target_arch = "aarch64")]
    Dot,
    #[cfg(target_arch = "x86_64")]
    Avx2,
    #[cfg(target_arch = "x86_64")]
    Vnni,
    #[cfg(target_arch = "x86_64")]
    Vnni512,
}

impl Way {
    /// The fastest one this machine has.
    pub fn best() -> Self {
        Self::all().next().unwrap_or(Self(Kind::Plain))
    }

    /// Every way this machine has, the fastest first.
    fn all() -> impl Iterator<Item = Self> {
        #[cfg(target_arch = "aarch64")]
        let found = [(
            std::arch::is_aarch64_feature_detected!("dotprod"),
            Kind::Dot,
        )];
        #[cfg(target_arch = "x86_64")]
        let found = {
            let avx2 = is_x86_feature_detected!("avx2");
            [
                (
                    avx2 && is_x86_feature_detected!("avx512vnni")
                        && is_x86_feature_detected!("avx512vl"),
                    Kind::Vnni512,
                ),
                (avx2 && is_x86_feature_detected!("avxvnni"), Kind::Vnni),
                (avx2, Kind::Avx2),
            ]
        };
        #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
        let found: [(bool, Kind); 0] = [];
        found
            .into_iter()
            .filter_map(|(there, kind)| there.then_some(Self(kind)))
            .chain([Self(Kind::Plain)])
    }
}

impl Panel {
    pub fn read(from: &mut Reader) -> Self {
        let scale = from.wide();
        let mut blocks = Box::new([Block([[0; TOGETHER]; WIDE]); GROUPS]);
        for block in &mut *blocks {
            from.small(block.0.as_flattened_mut());
        }
        Self { blocks, scale }
    }

    /// `sum + self * x`.
    #[inline(always)]
    pub fn times(&self, way: Way, mut sum: [f32; WIDE], x: &Vector) -> [f32; WIDE] {
        let whole = match way.0 {
            Kind::Plain => plain(&self.blocks, &x.values),
            // SAFETY: a `Way` comes from `Way::all`, which asked this machine
            // for the features the function is compiled with. It is the only
            // thing each of these calls asks for: what they do with pointers
            // is inside them, over arrays of the lengths their types say.
            #[cfg(target_arch = "aarch64")]
            Kind::Dot => unsafe { arm::dot(&self.blocks, &x.values) },
            // SAFETY: as above.
            #[cfg(target_arch = "x86_64")]
            Kind::Avx2 => unsafe { intel::avx2(&self.blocks, &x.values) },
            // SAFETY: as above.
            #[cfg(target_arch = "x86_64")]
            Kind::Vnni => unsafe { intel::vnni(&self.blocks, &x.values) },
            // SAFETY: as above.
            #[cfg(target_arch = "x86_64")]
            Kind::Vnni512 => unsafe { intel::vnni512(&self.blocks, &x.values) },
        };
        for ((sum, whole), scale) in sum.iter_mut().zip(whole).zip(&self.scale.0) {
            *sum += whole as f32 * (scale * x.scale);
        }
        sum
    }
}

/// What every instruction set must give. At most 256 * 127 * 127, far from
/// the end of an `i32`.
fn plain(blocks: &[Block; GROUPS], x: &Bytes) -> [i32; WIDE] {
    let mut sum = [0; WIDE];
    for (block, x) in blocks.iter().zip(x) {
        for (sum, row) in sum.iter_mut().zip(&block.0) {
            let products = row
                .iter()
                .zip(x)
                .map(|(a, b)| i32::from(*a) * i32::from(*b));
            *sum += products.sum::<i32>();
        }
    }
    sum
}

/// Four bytes as the one number a whole register is filled with.
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
#[inline(always)]
fn together(x: [i8; TOGETHER]) -> i32 {
    i32::from_ne_bytes(x.map(i8::cast_unsigned))
}

#[cfg(target_arch = "aarch64")]
mod arm {
    use std::arch::aarch64::{
        int8x16_t, int32x4_t, vdotq_s32, vdupq_n_s32, vld1q_s8, vreinterpretq_s8_s32, vst1q_s32,
    };

    use super::{Block, Bytes, GROUPS, WIDE, together};

    #[target_feature(enable = "neon,dotprod")]
    pub fn dot(blocks: &[Block; GROUPS], x: &Bytes) -> [i32; WIDE] {
        let mut sum: [int32x4_t; WIDE / 4] = [vdupq_n_s32(0); WIDE / 4];
        for (block, x) in blocks.iter().zip(x) {
            let x = vreinterpretq_s8_s32(vdupq_n_s32(together(*x)));
            let (rows, _) = block.0.as_chunks::<4>();
            for (sum, rows) in sum.iter_mut().zip(rows) {
                // SAFETY: `rows` is 4 * 4 bytes, the sixteen that are read.
                let rows: int8x16_t = unsafe { vld1q_s8(rows.as_ptr().cast()) };
                *sum = vdotq_s32(*sum, rows, x);
            }
        }
        let mut out = [0; WIDE];
        for (out, sum) in out.as_chunks_mut::<4>().0.iter_mut().zip(sum) {
            // SAFETY: `out` is the four numbers that are written.
            unsafe { vst1q_s32(out.as_mut_ptr(), sum) };
        }
        out
    }
}

#[cfg(target_arch = "x86_64")]
mod intel {
    use std::arch::x86_64::{
        __m256i, _mm256_abs_epi8, _mm256_add_epi32, _mm256_dpbusd_avx_epi32, _mm256_dpbusd_epi32,
        _mm256_load_si256, _mm256_madd_epi16, _mm256_maddubs_epi16, _mm256_set1_epi16,
        _mm256_set1_epi32, _mm256_setzero_si256, _mm256_sign_epi8, _mm256_storeu_si256,
    };

    use super::{Block, Bytes, GROUPS, WIDE, together};

    /// The instructions multiply a byte without a sign by one with: so the
    /// vector's sign moves to the matrix. Neither holds -128, whose opposite
    /// a byte has no place for.
    macro_rules! times {
        ($name:ident, $features:literal, $add:expr) => {
            #[target_feature(enable = $features)]
            pub fn $name(blocks: &[Block; GROUPS], x: &Bytes) -> [i32; WIDE] {
                let mut sum = [_mm256_setzero_si256(); WIDE / 8];
                for (block, x) in blocks.iter().zip(x) {
                    let x = _mm256_set1_epi32(together(*x));
                    let size = _mm256_abs_epi8(x);
                    let (rows, _) = block.0.as_chunks::<8>();
                    for (sum, rows) in sum.iter_mut().zip(rows) {
                        // SAFETY: `rows` is 8 * 4 bytes, the 32 that are read,
                        // and a `Block` lies on a multiple of 64.
                        let rows = unsafe { _mm256_load_si256(rows.as_ptr().cast()) };
                        *sum = $add(*sum, size, _mm256_sign_epi8(rows, x));
                    }
                }
                let mut out = [0; WIDE];
                for (out, sum) in out.as_chunks_mut::<8>().0.iter_mut().zip(sum) {
                    // SAFETY: `out` is the eight numbers that are written.
                    unsafe { _mm256_storeu_si256(out.as_mut_ptr().cast(), sum) };
                }
                out
            }
        };
    }

    /// Without the instruction made for it: two products at a time, which fit
    /// 16 bits (2 * 127 * 127), then two of those sums.
    #[target_feature(enable = "avx2")]
    #[inline]
    fn in_two_steps(sum: __m256i, size: __m256i, rows: __m256i) -> __m256i {
        let pairs = _mm256_maddubs_epi16(size, rows);
        _mm256_add_epi32(sum, _mm256_madd_epi16(pairs, _mm256_set1_epi16(1)))
    }

    times!(avx2, "avx2", in_two_steps);
    times!(vnni, "avx2,avxvnni", |sum, size, rows| {
        _mm256_dpbusd_avx_epi32(sum, size, rows)
    });
    times!(vnni512, "avx2,avx512vnni,avx512vl", |sum, size, rows| {
        _mm256_dpbusd_epi32(sum, size, rows)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row of bytes without pattern, from a small generator, never -128.
    fn bytes(seed: u32) -> impl Iterator<Item = i8> {
        let mut state = seed;
        std::iter::repeat_with(move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state % 255) as u8 as i8
        })
        .map(|byte| byte.max(-127))
    }

    #[test]
    fn every_way_of_this_machine_gives_the_plain_result() {
        for seed in 1..200 {
            let mut from = bytes(seed * 7919);
            let mut blocks = [Block([[0; TOGETHER]; WIDE]); GROUPS];
            let mut x = [[0; TOGETHER]; GROUPS];
            for byte in blocks
                .iter_mut()
                .flat_map(|block| block.0.as_flattened_mut())
            {
                // The ends of the range come often: they are where sums of
                // 16 bits would break.
                *byte = from.next().map_or(0, |byte| {
                    if seed % 3 == 0 {
                        byte.signum() * 127
                    } else {
                        byte
                    }
                });
            }
            for byte in x.as_flattened_mut() {
                *byte = from.next().map_or(0, |byte| {
                    if seed % 5 == 0 {
                        byte.signum() * 127
                    } else {
                        byte
                    }
                });
            }
            let scale = Wide(std::array::from_fn(|row| 0.001 * row as f32));
            let panel = Panel {
                blocks: Box::new(blocks),
                scale,
            };
            let vector = Vector {
                values: x,
                scale: 0.5,
            };
            let plain = panel.times(Way(Kind::Plain), [1.0; WIDE], &vector);
            for way in Way::all() {
                assert_eq!(panel.times(way, [1.0; WIDE], &vector), plain, "{way:?}");
            }
        }
    }

    #[test]
    fn a_vector_rounds_to_the_nearest_step() {
        let x = std::array::from_fn(|at| (at as f32 - 100.0) * 0.03);
        let vector = Vector::new(&x);
        for (value, x) in vector.values.as_flattened().iter().zip(x) {
            assert!((f32::from(*value) * vector.scale - x).abs() <= 0.501 * vector.scale);
        }
        let silence = Vector::new(&[0.0; COLUMNS]);
        assert!(
            silence
                .values
                .as_flattened()
                .iter()
                .all(|value| *value == 0)
        );
        assert_eq!(silence.scale, 0.0);
    }
}
