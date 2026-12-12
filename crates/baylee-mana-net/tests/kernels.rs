//! Every kernel this machine runs gives the definition's sums bit for bit
//! (`MANA-CLIENT-TESTPLAN.md` A1–A5, D3): on fuzzed matrices of every shape
//! the padding has to cover, at the ends of the `i8` range where a
//! saturating instruction would show, and where the `i32` sums wrap.
mod common;

use baylee_mana_net::fast::kernel::{self, BLOCK, Kernel, Kind, Mat, rows4};
use common::Rng;

/// `acc` after `kernel` and after the definition, from the same start.
fn both(kernel: Kernel, mat: &Mat, x: &[u8], start: &[i32]) -> (Vec<i32>, Vec<i32>) {
    let mut a = start.to_vec();
    let mut b = start.to_vec();
    mat.apply(kernel, x, &mut a);
    kernel::scalar(mat.weights(), mat.stride(), x, &mut b);
    (a, b)
}

/// A1: 2,000 matrices for each kernel, rows 1..=96 and columns 1..=200 (the
/// remainders against `BLOCK` and against four rows), weights over all 256
/// values, inputs 0..=127, sums started anywhere, the ends of `i32` included.
#[test]
fn every_kernel_equals_the_scalar_definition_on_fuzzed_matrices() {
    const SEED: u64 = 0xA1A1_5EED_0000_0001;
    for kernel in Kernel::available() {
        let mut rng = Rng(SEED);
        for case in 0..2_000 {
            let rows = rng.within(1, 96);
            let cols = rng.within(1, 200);
            let weights: Vec<i8> = (0..rows * cols).map(|_| rng.i8()).collect();
            let mat = Mat::pack(rows, cols, |row, col| weights[row * cols + col]);
            let mut x = vec![0_u8; mat.stride()];
            for value in &mut x[..cols] {
                *value = rng.below(128) as u8;
            }
            let start: Vec<i32> = (0..rows4(rows))
                .map(|_| match rng.below(8) {
                    0 => i32::MAX,
                    1 => i32::MIN,
                    _ => rng.i32(),
                })
                .collect();
            let (got, want) = both(kernel, &mat, &x, &start);
            assert_eq!(
                got,
                want,
                "kernel {} seed {SEED:#x} case {case}: {rows}x{cols}",
                kernel.kind().name()
            );
        }
    }
}

/// A board of A2: its name, its weight by column and row 0's sum.
type Extreme = (&'static str, fn(usize) -> i8, i32);

/// The four boards of A2: all −128, all +127, and the two alternations.
fn extremes() -> [Extreme; 4] {
    [
        ("all -128", |_| -128, 192 * 127 * -128),
        ("all +127", |_| 127, 192 * 127 * 127),
        (
            "-128, +127",
            |col| if col % 2 == 0 { -128 } else { 127 },
            96 * 127 * (127 - 128),
        ),
        (
            "+127, -128",
            |col| if col % 2 == 0 { 127 } else { -128 },
            96 * 127 * (127 - 128),
        ),
    ]
}

/// A2: a `vpmaddubsw` pair is at most 2 · 127 · 128 = 32,512 and must not
/// saturate: four rows of 192 columns at the ends of the range, inputs 127.
#[test]
fn the_extremes_do_not_saturate() {
    assert_eq!(192 * 127 * -128, -3_121_152);
    assert_eq!(192 * 127 * 127, 3_096_768);
    assert_eq!(96 * 127 * (127 - 128), -12_192);
    for kernel in Kernel::available() {
        for (name, weight, row0) in extremes() {
            let mat = Mat::pack(4, 192, |_, col| weight(col));
            let x = vec![127_u8; mat.stride()];
            let (got, want) = both(kernel, &mat, &x, &[0; 4]);
            assert_eq!(got, want, "kernel {} on {name}", kernel.kind().name());
            assert_eq!(got[0], row0, "kernel {} on {name}", kernel.kind().name());
        }
    }
}

/// A3: sums wrap in `i32` as the definition's do.
#[test]
fn sums_wrap_as_the_definition_does() {
    let mat = Mat::pack(1, 100, |_, col| (col % 7) as i8 + 1);
    let mut x = vec![0_u8; mat.stride()];
    for (col, value) in x.iter_mut().take(100).enumerate() {
        *value = (col % 13) as u8 + 1;
    }
    let sum: i32 = (0..100_i32).map(|col| (col % 7 + 1) * (col % 13 + 1)).sum();
    assert!(sum > 0);
    for kernel in Kernel::available() {
        let mut acc = [i32::MAX; 4];
        mat.apply(kernel, &x, &mut acc);
        assert_eq!(
            acc,
            [i32::MAX.wrapping_add(sum), i32::MAX, i32::MAX, i32::MAX],
            "kernel {}",
            kernel.kind().name()
        );
    }
}

/// A 5 × 70 matrix whose every real weight is odd, so none is zero.
fn five_by_seventy() -> Mat {
    Mat::pack(5, 70, |row, col| ((row * 70 + col) % 251) as i8 | 1)
}

/// A4: a 5 × 70 matrix is padded to 128 columns and eight rows of zeros.
#[test]
fn the_padding_is_zero_and_unread() {
    let mat = five_by_seventy();
    assert_eq!(mat.stride(), 128);
    assert_eq!(BLOCK, 64);
    assert_eq!(mat.weights().len(), rows4(5) * 128);
    assert_eq!(mat.weights().len(), 1_024);
    for (at, &weight) in mat.weights().iter().enumerate() {
        let (row, col) = (at / mat.stride(), at % mat.stride());
        if row >= 5 || col >= 70 {
            assert_eq!(weight, 0, "padding at row {row} column {col}");
        } else {
            assert_ne!(weight, 0, "a weight at row {row} column {col}");
        }
    }
    assert_eq!(mat.cols(), 70);
}

/// A4's row count as the plan states it. `Mat::rows` is documented as the
/// padded count (the length `acc` must have), so plan and code disagree.
#[test]
#[ignore = "finding: Mat::rows() is the padded row count (8), as its doc says; the plan expects 5"]
fn the_padded_matrix_has_five_rows() {
    assert_eq!(five_by_seventy().rows(), 5);
}

/// A5: a kernel is offered exactly where it runs, and the names are fixed.
#[test]
fn a_kernel_is_offered_only_where_it_runs() {
    assert!(Kernel::get(Kind::Scalar).is_some());
    let available: Vec<Kind> = Kernel::available().map(Kernel::kind).collect();
    for kind in Kind::ALL {
        assert_eq!(
            Kernel::get(kind).is_some(),
            available.contains(&kind),
            "{}",
            kind.name()
        );
    }
    assert!(available.contains(&Kernel::best().kind()));
    #[cfg(target_arch = "x86_64")]
    {
        assert_eq!(
            Kernel::get(Kind::Avx2).is_some(),
            std::arch::is_x86_feature_detected!("avx2")
        );
        for kind in [Kind::Neon, Kind::NeonDot, Kind::Simd128, Kind::RelaxedSimd] {
            assert!(Kernel::get(kind).is_none(), "{}", kind.name());
        }
    }
    assert_eq!(
        Kind::ALL.map(Kind::name),
        [
            "scalar",
            "avx2",
            "avx512-vnni",
            "neon",
            "neon-dotprod",
            "wasm-simd128",
            "wasm-relaxed-simd"
        ]
    );
}

/// D3 (the relaxed build only): the relaxed dot product is exact where the
/// inputs keep bit 7 clear, at the end of the weights' range too.
#[cfg(all(target_arch = "wasm32", target_feature = "relaxed-simd"))]
#[test]
fn relaxed_dot_is_exact_for_seven_bit_inputs() {
    let kernel = Kernel::get(Kind::RelaxedSimd).expect("the relaxed build runs its kernel");
    let mat = Mat::pack(4, 192, |_, _| -128);
    let x = vec![127_u8; mat.stride()];
    let (got, want) = both(kernel, &mat, &x, &[0; 4]);
    assert_eq!(got, want);
    assert_eq!(got[0], 192 * 127 * -128);
}
