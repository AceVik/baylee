//! The few loops the network spends its time in, over blocks of 64 values.
//!
//! Everything here is plain safe Rust in a shape LLVM turns into vector code:
//! fixed arrays of 64 (the network's channel count, and a divisor of its 256
//! hidden values), accumulators that fit the registers of every target (16 on
//! NEON, 8 on AVX2, 4 on AVX-512) and no bounds check inside a loop. Each
//! function is `#[inline(always)]`, so it takes on the instruction set of the
//! caller: [`super::net::Net::step`] is compiled once per instruction set and
//! chosen at run time.
//!
//! `FMA` says whether the surrounding code may use fused multiply-adds: without
//! the instruction `mul_add` is a library call, a hundred times slower than a
//! product and a sum.

/// Channels of the network's convolutions, and the rows worked on at once.
pub const WIDE: usize = 64;

/// 64 values on a cache line of their own.
#[derive(Clone, Copy)]
#[repr(C, align(64))]
pub struct Wide(pub [f32; WIDE]);

impl Wide {
    pub const ZERO: Self = Self([0.0; WIDE]);
}

/// `a * b + c`.
#[inline(always)]
fn fused<const FMA: bool>(a: f32, b: f32, c: f32) -> f32 {
    if FMA { a.mul_add(b, c) } else { a * b + c }
}

/// `sum + Σ column * value` over the columns of 64 rows of a matrix.
#[inline(always)]
pub fn columns<const FMA: bool>(mut sum: [f32; WIDE], columns: &[Wide], x: &[f32]) -> [f32; WIDE] {
    for (column, &x) in columns.iter().zip(x) {
        for (sum, &w) in sum.iter_mut().zip(&column.0) {
            *sum = fused::<FMA>(w, x, *sum);
        }
    }
    sum
}

/// One output position of a pointwise convolution behind a depthwise one of
/// three taps, with its rectifier: `relu(matrix * (taps ⊙ around) + bias)`.
#[inline(always)]
pub fn separable<const FMA: bool>(
    out: &mut Wide,
    around: [&Wide; 3],
    taps: &[Wide; 3],
    matrix: &[Wide; WIDE],
    bias: &Wide,
) {
    let mut depth = [0.0; WIDE];
    for (at, tap) in around.into_iter().zip(taps) {
        scaled_add::<FMA>(&mut depth, at, tap);
    }
    pointwise::<FMA>(out, &depth, matrix, bias);
}

/// `relu(matrix * x + bias)`.
#[inline(always)]
pub fn pointwise<const FMA: bool>(
    out: &mut Wide,
    x: &[f32; WIDE],
    matrix: &[Wide; WIDE],
    bias: &Wide,
) {
    out.0 = columns::<FMA>(bias.0, matrix, x);
    for value in &mut out.0 {
        *value = value.max(0.0);
    }
}

/// `sum += a ⊙ b`.
#[inline(always)]
pub fn scaled_add<const FMA: bool>(sum: &mut [f32; WIDE], a: &Wide, b: &Wide) {
    for ((sum, &a), &b) in sum.iter_mut().zip(&a.0).zip(&b.0) {
        *sum = fused::<FMA>(a, b, *sum);
    }
}

/// `to += relu(from ⊙ weight + bias)`: a skip connection of the decoder.
#[inline(always)]
pub fn skip<const FMA: bool>(to: &mut Wide, from: &Wide, weight: &Wide, bias: &Wide) {
    for (((to, &from), &weight), &bias) in to.0.iter_mut().zip(&from.0).zip(&weight.0).zip(&bias.0)
    {
        *to += fused::<FMA>(from, weight, bias).max(0.0);
    }
}

/// A linear layer in independent groups: every group of `IN` values becomes
/// one of `OUT`, by its own matrix.
///
/// The columns are shared out among `SUMS` sums. An addition takes four times
/// as long as the next one may start after, so a single short sum would wait
/// for itself.
#[inline(always)]
pub fn grouped<const FMA: bool, const IN: usize, const OUT: usize, const SUMS: usize>(
    out: &mut [f32],
    x: &[f32],
    weights: &[[[f32; OUT]; IN]],
) {
    const { assert!(IN.is_multiple_of(SUMS)) };
    let (out, _) = out.as_chunks_mut::<OUT>();
    let (x, _) = x.as_chunks::<IN>();
    for ((out, x), matrix) in out.iter_mut().zip(x).zip(weights) {
        let mut sums = [[0.0; OUT]; SUMS];
        for (matrix, x) in matrix
            .as_chunks::<SUMS>()
            .0
            .iter()
            .zip(x.as_chunks::<SUMS>().0)
        {
            for ((sum, column), &x) in sums.iter_mut().zip(matrix).zip(x) {
                for (sum, &w) in sum.iter_mut().zip(column) {
                    *sum = fused::<FMA>(w, x, *sum);
                }
            }
        }
        *out = sums[0];
        for sum in &sums[1..] {
            for (out, sum) in out.iter_mut().zip(sum) {
                *out += sum;
            }
        }
    }
}

/// `Σ a * b` of `SUMS` rows of weights with the same values, in parts of 32.
#[inline(always)]
pub fn dots<'a, const FMA: bool, const SUMS: usize>(
    parts: impl Iterator<Item = (&'a [f32; 32], [&'a [f32; 32]; SUMS])>,
) -> [f32; SUMS] {
    let mut sums = [[[0.0; 8]; 4]; SUMS];
    for (x, weights) in parts {
        for (sum, weights) in sums.iter_mut().zip(weights) {
            for ((sum, &x), &w) in sum.as_flattened_mut().iter_mut().zip(x).zip(weights) {
                *sum = fused::<FMA>(x, w, *sum);
            }
        }
    }
    sums.map(|[a, b, c, d]| {
        // Halved five times: one after the other, each would wait for the last.
        let four: [f32; 4] = std::array::from_fn(|lane| {
            (a[lane] + a[lane + 4] + (b[lane] + b[lane + 4]))
                + (c[lane] + c[lane + 4] + (d[lane] + d[lane + 4]))
        });
        (four[0] + four[1]) + (four[2] + four[3])
    })
}

/// `bias + Σ tap * value`, where the first half of the channels hears other
/// values than the second.
#[inline(always)]
pub fn halves<const FMA: bool>(taps: &[Wide], heard: [&[f32]; 2]) -> [f32; WIDE] {
    let mut sum = [0.0; WIDE];
    let halves = sum.as_chunks_mut::<{ WIDE / 2 }>().0.iter_mut();
    for (half, (sum, heard)) in halves.zip(heard).enumerate() {
        for (tap, &x) in taps.iter().zip(heard) {
            let tap = &tap.0.as_chunks::<{ WIDE / 2 }>().0[half];
            for (sum, &w) in sum.iter_mut().zip(tap) {
                *sum = fused::<FMA>(w, x, *sum);
            }
        }
    }
    sum
}

/// `tanh`, good to about 3e-7 everywhere: the quotient of two polynomials that
/// Eigen uses, which is free of branches and table lookups. Beyond ±7.9 a
/// `f32` holds nothing but ±1.
#[inline(always)]
pub fn tanh<const FMA: bool>(x: f32) -> f32 {
    let x = x.clamp(-7.904_005, 7.904_005);
    let x2 = x * x;
    let mut p = -2.760_768_4e-16;
    for c in [
        2.000_188e-13,
        -8.604_672e-11,
        5.122_297e-8,
        1.485_722_4e-5,
        6.372_619_3e-4,
        4.893_525e-3,
    ] {
        p = fused::<FMA>(p, x2, c);
    }
    let mut q = 1.198_258_4e-6;
    for c in [1.185_347_1e-4, 2.268_434_6e-3, 4.893_525e-3] {
        q = fused::<FMA>(q, x2, c);
    }
    x * p / q
}

/// The logistic function, by way of [`tanh`].
#[inline(always)]
pub fn sigmoid<const FMA: bool>(x: f32) -> f32 {
    fused::<FMA>(tanh::<FMA>(0.5 * x), 0.5, 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_short_functions_stay_with_the_exact_ones() {
        for step in -4000..=4000 {
            let x = step as f32 * 0.005;
            for (found, exact) in [
                (tanh::<false>(x), f64::from(x).tanh()),
                (tanh::<true>(x), f64::from(x).tanh()),
                (sigmoid::<true>(x), 1.0 / (1.0 + (-f64::from(x)).exp())),
            ] {
                assert!(
                    (f64::from(found) - exact).abs() < 1e-6,
                    "{x}: {found} instead of {exact}"
                );
            }
        }
    }

    #[test]
    fn a_linear_layer_is_the_plain_sum_however_it_is_shared_out() {
        let matrix: [[[f32; 16]; 32]; 2] = std::array::from_fn(|group| {
            std::array::from_fn(|i| {
                std::array::from_fn(|h| ((group * 5 + i * 7 + h * 3) % 11) as f32 * 0.2 - 1.0)
            })
        });
        let x: [f32; 64] = std::array::from_fn(|i| ((i * 13) % 17) as f32 * 0.1);
        let mut out = [0.0; 32];
        grouped::<true, 32, 16, 4>(&mut out, &x, &matrix);
        for (at, out) in out.iter().enumerate() {
            let (group, h) = (at / 16, at % 16);
            let plain: f32 = (0..32)
                .map(|i| x[group * 32 + i] * matrix[group][i][h])
                .sum();
            assert!((out - plain).abs() < 1e-4, "{at}: {out} instead of {plain}");
        }
        let (rows, _) = x.as_chunks::<32>();
        let [both, one] = dots::<true, 2>([(&rows[0], [&rows[0], &rows[1]])].into_iter());
        let plain = |other: usize| (0..32).map(|i| rows[0][i] * rows[other][i]).sum::<f32>();
        assert!((both - plain(0)).abs() < 1e-4 && (one - plain(1)).abs() < 1e-4);
    }
}
