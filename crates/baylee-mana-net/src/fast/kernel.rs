//! The one inner loop of the net: `acc[r] += Σ w[r][c] · x[c]`, weights in
//! `i8`, inputs in `0..=127`, sums wrapping in `i32`.
//!
//! [`scalar`] is the definition. Every other kernel is the same sum in another
//! order, and must give the same bits:
//!
//! | Kernel | Target | Instruction | Why it is exact |
//! |---|---|---|---|
//! | [`Kind::Avx2`] | `x86_64` | `vpmaddubsw` + `vpmaddwd` | the `i16` pair sum is at most `2 · 127 · 128 = 32 512`, so the saturating add never saturates |
//! | [`Kind::Avx512Vnni`] | `x86_64` | `vpdpbusd` (not `vpdpbusds`) | four products summed into `i32`, wrapping |
//! | [`Kind::Neon`] | `aarch64` | `smull` + `sadalp` | a product fits `i16`, pairs widen into `i32` |
//! | [`Kind::NeonDot`] | `aarch64` | `sdot` | four products summed into `i32`, wrapping |
//! | [`Kind::Simd128`] | `wasm32` | `i32x4.dot_i16x8_s` on widened bytes | a pair of products fits `i32` |
//! | [`Kind::RelaxedSimd`] | `wasm32` | `i32x4.relaxed_dot_i8x16_i7x16_add_s` | the inputs are `i7`, where the relaxed instruction is deterministic, and its `i16` pair sum cannot overflow |
//!
//! Wrapping `i32` addition is associative and commutative, so the order of
//! the sum is free; no product and no partial sum inside a kernel leaves its
//! lane type. The inputs must be at most 127: [`Mat::apply`] is only given the
//! net's activations, which a clamp made.
//!
//! No assembler: every instruction named above has a stable intrinsic.
//!
//! A row is padded with zero weights to a multiple of [`BLOCK`] columns and
//! the rows to a multiple of four, so no kernel has a tail loop: one layout
//! serves all of them. Four rows share each load of the input.

/// Columns a row is padded to a multiple of: the widest vector, and a cache line.
pub const BLOCK: usize = 64;

/// `n` rounded up to a multiple of [`BLOCK`].
#[must_use]
pub const fn padded(n: usize) -> usize {
    n.div_ceil(BLOCK) * BLOCK
}

/// `n` rounded up to a multiple of four: rows are taken four at a time.
#[must_use]
pub const fn rows4(n: usize) -> usize {
    n.div_ceil(4) * 4
}

/// One cache line of weights.
#[repr(C, align(64))]
#[derive(Clone, Copy)]
struct Block([i8; BLOCK]);

/// The kernels there are. Which of them this build and this machine can run
/// is [`Kernel::get`]'s to say.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The definition: one product at a time.
    Scalar,
    /// `x86_64` with AVX2.
    Avx2,
    /// `x86_64` with AVX-512 VNNI and VL, on 256-bit vectors: at the net's
    /// widths a row is one or two of them, and the wider vector's reduction
    /// and its frequency licence cost more than its width gains.
    Avx512Vnni,
    /// `aarch64` NEON, which every `aarch64` has.
    Neon,
    /// `aarch64` with the dot-product extension.
    NeonDot,
    /// `wasm32` built with `simd128`.
    Simd128,
    /// `wasm32` built with `relaxed-simd`.
    RelaxedSimd,
}

impl Kind {
    /// Every kind, the fastest of an architecture last.
    pub const ALL: [Self; 7] = [
        Self::Scalar,
        Self::Avx2,
        Self::Avx512Vnni,
        Self::Neon,
        Self::NeonDot,
        Self::Simd128,
        Self::RelaxedSimd,
    ];

    /// Its name, for a log or a bench line.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Scalar => "scalar",
            Self::Avx2 => "avx2",
            Self::Avx512Vnni => "avx512-vnni",
            Self::Neon => "neon",
            Self::NeonDot => "neon-dotprod",
            Self::Simd128 => "wasm-simd128",
            Self::RelaxedSimd => "wasm-relaxed-simd",
        }
    }

    /// Whether this build holds the kernel and this machine has its
    /// instructions. On `wasm32` there is nothing to ask at run time: the
    /// build either enabled the feature or did not.
    #[must_use]
    #[allow(
        clippy::missing_const_for_fn,
        reason = "Feature detection is not const on the native targets"
    )]
    fn runs_here(self) -> bool {
        match self {
            Self::Scalar => true,
            #[cfg(target_arch = "x86_64")]
            Self::Avx2 => std::arch::is_x86_feature_detected!("avx2"),
            #[cfg(target_arch = "x86_64")]
            Self::Avx512Vnni => {
                std::arch::is_x86_feature_detected!("avx2")
                    && std::arch::is_x86_feature_detected!("avx512vnni")
                    && std::arch::is_x86_feature_detected!("avx512vl")
            }
            #[cfg(target_arch = "aarch64")]
            Self::Neon => std::arch::is_aarch64_feature_detected!("neon"),
            #[cfg(target_arch = "aarch64")]
            Self::NeonDot => {
                std::arch::is_aarch64_feature_detected!("neon")
                    && std::arch::is_aarch64_feature_detected!("dotprod")
            }
            // PLATFORM(browser): its processor's own instructions, as each system above has.
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            Self::Simd128 => true,
            // PLATFORM(browser): its processor's own instructions, as each system above has.
            #[cfg(all(target_arch = "wasm32", target_feature = "relaxed-simd"))]
            Self::RelaxedSimd => true,
            #[allow(
                unreachable_patterns,
                reason = "Which arms exist depends on the target"
            )]
            _ => false,
        }
    }
}

/// A kernel this machine can run. There is no way to hold one that it cannot:
/// that is what lets [`Mat::apply`] call a `#[target_feature]` function.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Kernel(Kind);

impl Kernel {
    /// The definition.
    pub const SCALAR: Self = Self(Kind::Scalar);

    /// `kind`, when this build holds it and this machine has its instructions.
    #[must_use]
    pub fn get(kind: Kind) -> Option<Self> {
        kind.runs_here().then_some(Self(kind))
    }

    /// The fastest kernel that runs here.
    #[must_use]
    pub fn best() -> Self {
        Kind::ALL
            .into_iter()
            .rev()
            .find_map(Self::get)
            .unwrap_or(Self::SCALAR)
    }

    /// Every kernel that runs here, the definition first.
    pub fn available() -> impl Iterator<Item = Self> {
        Kind::ALL.into_iter().filter_map(Self::get)
    }

    /// Which kernel it is.
    #[must_use]
    pub const fn kind(self) -> Kind {
        self.0
    }
}

/// A weight matrix in the kernels' layout.
pub struct Mat {
    rows: usize,
    padded_rows: usize,
    cols: usize,
    stride: usize,
    blocks: Vec<Block>,
}

impl Mat {
    /// Packs `rows × cols` weights, `at(row, col)` each.
    #[must_use]
    pub fn pack(rows: usize, cols: usize, at: impl Fn(usize, usize) -> i8) -> Self {
        let stride = padded(cols.max(1));
        let padded_rows = rows4(rows.max(1));
        let mut blocks = vec![Block([0; BLOCK]); padded_rows * stride / BLOCK];
        for row in 0..rows {
            for col in 0..cols {
                let place = row * stride + col;
                blocks[place / BLOCK].0[place % BLOCK] = at(row, col);
            }
        }
        Self {
            rows,
            padded_rows,
            cols,
            stride,
            blocks,
        }
    }

    /// Rows that carry weights.
    #[must_use]
    pub const fn rows(&self) -> usize {
        self.rows
    }

    /// Rows, padded to a multiple of four: the length `acc` must have.
    #[must_use]
    pub const fn padded_rows(&self) -> usize {
        self.padded_rows
    }

    /// Columns that carry weights.
    #[must_use]
    pub const fn cols(&self) -> usize {
        self.cols
    }

    /// Columns, padded to a multiple of [`BLOCK`]: the length `x` must have.
    #[must_use]
    pub const fn stride(&self) -> usize {
        self.stride
    }

    /// The weights as one slice, row after padded row.
    #[must_use]
    pub fn weights(&self) -> &[i8] {
        // SAFETY: `Block` is `repr(C)` around `[i8; BLOCK]` with an alignment
        // that divides its size, so it has no padding and a slice of blocks
        // is exactly `len * BLOCK` initialised `i8`s; the borrow is `self`'s.
        unsafe {
            core::slice::from_raw_parts(
                self.blocks.as_ptr().cast::<i8>(),
                self.blocks.len() * BLOCK,
            )
        }
    }

    /// `acc[r] += Σ w[r][c] · x[c]` for every padded row, wrapping.
    ///
    /// Every `x[c]` must be at most 127; a greater one is no memory error but
    /// the kernels then stop agreeing ([`Kind::Avx2`] saturates).
    ///
    /// # Panics
    /// When `x` is shorter than [`Self::stride`] or `acc` than [`Self::padded_rows`].
    #[inline(always)]
    #[allow(
        clippy::inline_always,
        reason = "So that a forward pass compiled for a kernel's features holds the kernel"
    )]
    pub fn apply(&self, kernel: Kernel, x: &[u8], acc: &mut [i32]) {
        let x = &x[..self.stride];
        let acc = &mut acc[..self.padded_rows];
        debug_assert!(x.iter().all(|&value| value <= 127));
        let weights = self.weights();
        match kernel.0 {
            #[cfg(target_arch = "x86_64")]
            Kind::Avx2 => {
                // SAFETY: a `Kernel` of this kind exists only where AVX2 was
                // detected (`Kernel::get`). `weights` is `rows × stride`
                // bytes, `x` is `stride` bytes and `acc` is `rows` sums, with
                // `stride` a multiple of 64 and `rows` of 4: the bounds the
                // kernel reads and writes within.
                unsafe {
                    x86::avx2(
                        weights.as_ptr(),
                        self.stride,
                        self.padded_rows,
                        x.as_ptr(),
                        acc.as_mut_ptr(),
                    );
                }
            }
            #[cfg(target_arch = "x86_64")]
            Kind::Avx512Vnni => {
                // SAFETY: as above, for AVX-512 VNNI and VL with AVX2.
                unsafe {
                    x86::vnni(
                        weights.as_ptr(),
                        self.stride,
                        self.padded_rows,
                        x.as_ptr(),
                        acc.as_mut_ptr(),
                    );
                }
            }
            #[cfg(target_arch = "aarch64")]
            Kind::Neon => {
                // SAFETY: as above, for NEON.
                unsafe {
                    arm::neon(
                        weights.as_ptr(),
                        self.stride,
                        self.padded_rows,
                        x.as_ptr(),
                        acc.as_mut_ptr(),
                    );
                }
            }
            #[cfg(target_arch = "aarch64")]
            Kind::NeonDot => {
                // SAFETY: as above, for NEON with the dot product.
                unsafe {
                    arm::dot(
                        weights.as_ptr(),
                        self.stride,
                        self.padded_rows,
                        x.as_ptr(),
                        acc.as_mut_ptr(),
                    );
                }
            }
            // PLATFORM(browser): its processor's own instructions, as each system above has.
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            Kind::Simd128 => {
                // SAFETY: the build enabled `simd128`; the bounds as above.
                unsafe {
                    wasm::simd128(
                        weights.as_ptr(),
                        self.stride,
                        self.padded_rows,
                        x.as_ptr(),
                        acc.as_mut_ptr(),
                    );
                }
            }
            // PLATFORM(browser): its processor's own instructions, as each system above has.
            #[cfg(all(target_arch = "wasm32", target_feature = "relaxed-simd"))]
            Kind::RelaxedSimd => {
                // SAFETY: the build enabled `relaxed-simd`; the bounds as above.
                unsafe {
                    wasm::relaxed(
                        weights.as_ptr(),
                        self.stride,
                        self.padded_rows,
                        x.as_ptr(),
                        acc.as_mut_ptr(),
                    );
                }
            }
            _ => scalar(weights, self.stride, x, acc),
        }
    }
}

/// The definition: `acc[r] += Σ w[r][c] · x[c]`, one product at a time.
pub fn scalar(weights: &[i8], stride: usize, x: &[u8], acc: &mut [i32]) {
    for (row, sum) in weights.chunks_exact(stride).zip(acc.iter_mut()) {
        *sum = row.iter().zip(x).fold(*sum, |sum, (&weight, &value)| {
            sum.wrapping_add(i32::from(weight) * i32::from(value))
        });
    }
}

#[cfg(target_arch = "x86_64")]
#[allow(
    clippy::cast_ptr_alignment,
    reason = "Every load and store through these casts is an unaligned one"
)]
mod x86 {
    use core::arch::x86_64::{
        __m128i, __m256i, _mm_add_epi32, _mm_loadu_si128, _mm_storeu_si128, _mm256_add_epi32,
        _mm256_castsi256_si128, _mm256_dpbusd_epi32, _mm256_extracti128_si256, _mm256_hadd_epi32,
        _mm256_loadu_si256, _mm256_madd_epi16, _mm256_maddubs_epi16, _mm256_set1_epi16,
        _mm256_setzero_si256,
    };

    /// # Safety
    /// AVX2 must be available. `weights` must be readable for
    /// `rows × stride` bytes, `x` for `stride` bytes, and `acc` readable and
    /// writable for `rows` `i32`s; `stride` a multiple of 32 and `rows` of 4.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn avx2(
        weights: *const i8,
        stride: usize,
        rows: usize,
        x: *const u8,
        acc: *mut i32,
    ) {
        let ones = _mm256_set1_epi16(1);
        let mut row = 0;
        while row < rows {
            let mut sums = [_mm256_setzero_si256(); 4];
            let mut col = 0;
            while col < stride {
                // SAFETY: `col + 32 <= stride`, so the 32 bytes at `x + col`
                // are inside `x`; the load is unaligned.
                let input = unsafe { _mm256_loadu_si256(x.add(col).cast::<__m256i>()) };
                for (lane, sum) in sums.iter_mut().enumerate() {
                    // SAFETY: `row + lane < rows` and `col + 32 <= stride`, so
                    // the 32 bytes are inside the `rows × stride` weights.
                    let weight = unsafe {
                        _mm256_loadu_si256(
                            weights.add((row + lane) * stride + col).cast::<__m256i>(),
                        )
                    };
                    // u8 · i8 pairs into i16 (never saturating for inputs of
                    // at most 127), then pairs of those into i32.
                    let pairs = _mm256_maddubs_epi16(input, weight);
                    *sum = _mm256_add_epi32(*sum, _mm256_madd_epi16(pairs, ones));
                }
                col += 32;
            }
            // Four sums of eight lanes each into four `i32`s.
            let halves = _mm256_hadd_epi32(
                _mm256_hadd_epi32(sums[0], sums[1]),
                _mm256_hadd_epi32(sums[2], sums[3]),
            );
            let four = _mm_add_epi32(
                _mm256_castsi256_si128(halves),
                _mm256_extracti128_si256::<1>(halves),
            );
            // SAFETY: `row + 4 <= rows`, so the four `i32`s at `acc + row`
            // are inside `acc`; the load and the store are unaligned.
            unsafe {
                let place = acc.add(row).cast::<__m128i>();
                _mm_storeu_si128(place, _mm_add_epi32(_mm_loadu_si128(place), four));
            }
            row += 4;
        }
    }

    /// # Safety
    /// AVX-512 VNNI and VL (and so AVX2) must be available. `weights` must
    /// be readable for `rows × stride` bytes, `x` for `stride` bytes, and
    /// `acc` readable and writable for `rows` `i32`s; `stride` a multiple of
    /// 32 and `rows` of 4.
    #[target_feature(enable = "avx2,avx512vnni,avx512vl")]
    pub(super) unsafe fn vnni(
        weights: *const i8,
        stride: usize,
        rows: usize,
        x: *const u8,
        acc: *mut i32,
    ) {
        let mut row = 0;
        while row < rows {
            let mut sums = [_mm256_setzero_si256(); 4];
            let mut col = 0;
            while col < stride {
                // SAFETY: `col + 32 <= stride`, so the 32 bytes at `x + col`
                // are inside `x`; the load is unaligned.
                let input = unsafe { _mm256_loadu_si256(x.add(col).cast::<__m256i>()) };
                for (lane, sum) in sums.iter_mut().enumerate() {
                    // SAFETY: `row + lane < rows` and `col + 32 <= stride`, so
                    // the 32 bytes are inside the `rows × stride` weights.
                    let weight = unsafe {
                        _mm256_loadu_si256(
                            weights.add((row + lane) * stride + col).cast::<__m256i>(),
                        )
                    };
                    // `vpdpbusd`: u8 · i8, four products into each i32, wrapping.
                    *sum = _mm256_dpbusd_epi32(*sum, input, weight);
                }
                col += 32;
            }
            // Four sums of eight lanes each into four `i32`s.
            let halves = _mm256_hadd_epi32(
                _mm256_hadd_epi32(sums[0], sums[1]),
                _mm256_hadd_epi32(sums[2], sums[3]),
            );
            let four = _mm_add_epi32(
                _mm256_castsi256_si128(halves),
                _mm256_extracti128_si256::<1>(halves),
            );
            // SAFETY: `row + 4 <= rows`, so the four `i32`s at `acc + row`
            // are inside `acc`; the load and the store are unaligned.
            unsafe {
                let place = acc.add(row).cast::<__m128i>();
                _mm_storeu_si128(place, _mm_add_epi32(_mm_loadu_si128(place), four));
            }
            row += 4;
        }
    }
}

#[cfg(target_arch = "aarch64")]
mod arm {
    use core::arch::aarch64::{
        vaddvq_s32, vdotq_s32, vdupq_n_s32, vget_low_s8, vld1q_s8, vld1q_u8, vmull_high_s8,
        vmull_s8, vpadalq_s16, vreinterpretq_s8_u8,
    };

    /// # Safety
    /// NEON must be available. `weights` must be readable for
    /// `rows × stride` bytes, `x` for `stride` bytes, and `acc` readable and
    /// writable for `rows` `i32`s; `stride` a multiple of 16 and `rows` of 4.
    /// Every input byte must be at most 127: it is read as an `i8`.
    #[target_feature(enable = "neon")]
    pub(super) unsafe fn neon(
        weights: *const i8,
        stride: usize,
        rows: usize,
        x: *const u8,
        acc: *mut i32,
    ) {
        let mut row = 0;
        while row < rows {
            let mut sums = [vdupq_n_s32(0); 4];
            let mut col = 0;
            while col < stride {
                // SAFETY: `col + 16 <= stride`, so the 16 bytes are inside `x`.
                let input = vreinterpretq_s8_u8(unsafe { vld1q_u8(x.add(col)) });
                for (lane, sum) in sums.iter_mut().enumerate() {
                    // SAFETY: `row + lane < rows` and `col + 16 <= stride`, so
                    // the 16 bytes are inside the `rows × stride` weights.
                    let weight = unsafe { vld1q_s8(weights.add((row + lane) * stride + col)) };
                    // i8 · i8 into i16 (at most 127 · 128), pairs into i32.
                    let low = vmull_s8(vget_low_s8(weight), vget_low_s8(input));
                    let high = vmull_high_s8(weight, input);
                    *sum = vpadalq_s16(vpadalq_s16(*sum, low), high);
                }
                col += 16;
            }
            for (lane, sum) in sums.into_iter().enumerate() {
                // SAFETY: `row + lane < rows`, so the `i32` is inside `acc`.
                unsafe {
                    let place = acc.add(row + lane);
                    *place = (*place).wrapping_add(vaddvq_s32(sum));
                }
            }
            row += 4;
        }
    }

    /// # Safety
    /// NEON and the dot-product extension must be available; the rest as
    /// [`neon`].
    #[target_feature(enable = "neon,dotprod")]
    pub(super) unsafe fn dot(
        weights: *const i8,
        stride: usize,
        rows: usize,
        x: *const u8,
        acc: *mut i32,
    ) {
        let mut row = 0;
        while row < rows {
            let mut sums = [vdupq_n_s32(0); 4];
            let mut col = 0;
            while col < stride {
                // SAFETY: `col + 16 <= stride`, so the 16 bytes are inside `x`.
                let input = vreinterpretq_s8_u8(unsafe { vld1q_u8(x.add(col)) });
                for (lane, sum) in sums.iter_mut().enumerate() {
                    // SAFETY: `row + lane < rows` and `col + 16 <= stride`, so
                    // the 16 bytes are inside the `rows × stride` weights.
                    let weight = unsafe { vld1q_s8(weights.add((row + lane) * stride + col)) };
                    // `sdot`: i8 · i8, four products into each i32, wrapping.
                    *sum = vdotq_s32(*sum, weight, input);
                }
                col += 16;
            }
            for (lane, sum) in sums.into_iter().enumerate() {
                // SAFETY: `row + lane < rows`, so the `i32` is inside `acc`.
                unsafe {
                    let place = acc.add(row + lane);
                    *place = (*place).wrapping_add(vaddvq_s32(sum));
                }
            }
            row += 4;
        }
    }
}

// PLATFORM(browser): the page's instructions, as `arm` holds a phone's.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[allow(clippy::cast_ptr_alignment, reason = "`v128_load` reads unaligned")]
mod wasm {
    use core::arch::wasm32::{
        i16x8_extend_high_i8x16, i16x8_extend_low_i8x16, i32x4, i32x4_add, i32x4_dot_i16x8,
        i32x4_extract_lane, u16x8_extend_high_u8x16, u16x8_extend_low_u8x16, v128, v128_load,
    };

    fn total(sum: v128) -> i32 {
        i32x4_extract_lane::<0>(sum)
            .wrapping_add(i32x4_extract_lane::<1>(sum))
            .wrapping_add(i32x4_extract_lane::<2>(sum))
            .wrapping_add(i32x4_extract_lane::<3>(sum))
    }

    /// # Safety
    /// `weights` must be readable for `rows × stride` bytes, `x` for `stride`
    /// bytes, and `acc` readable and writable for `rows` `i32`s; `stride` a
    /// multiple of 16 and `rows` of 4.
    #[target_feature(enable = "simd128")]
    pub(super) unsafe fn simd128(
        weights: *const i8,
        stride: usize,
        rows: usize,
        x: *const u8,
        acc: *mut i32,
    ) {
        let mut row = 0;
        while row < rows {
            let mut sums = [i32x4(0, 0, 0, 0); 4];
            let mut col = 0;
            while col < stride {
                // SAFETY: `col + 16 <= stride`, so the 16 bytes are inside
                // `x`; `v128_load` reads unaligned.
                let input = unsafe { v128_load(x.add(col).cast::<v128>()) };
                let (input_low, input_high) = (
                    u16x8_extend_low_u8x16(input),
                    u16x8_extend_high_u8x16(input),
                );
                for (lane, sum) in sums.iter_mut().enumerate() {
                    // SAFETY: `row + lane < rows` and `col + 16 <= stride`, so
                    // the 16 bytes are inside the `rows × stride` weights.
                    let weight = unsafe {
                        v128_load(weights.add((row + lane) * stride + col).cast::<v128>())
                    };
                    // Bytes widened to i16; a pair of products fits an i32.
                    let low = i32x4_dot_i16x8(i16x8_extend_low_i8x16(weight), input_low);
                    let high = i32x4_dot_i16x8(i16x8_extend_high_i8x16(weight), input_high);
                    *sum = i32x4_add(i32x4_add(*sum, low), high);
                }
                col += 16;
            }
            for (lane, sum) in sums.into_iter().enumerate() {
                // SAFETY: `row + lane < rows`, so the `i32` is inside `acc`.
                unsafe {
                    let place = acc.add(row + lane);
                    *place = (*place).wrapping_add(total(sum));
                }
            }
            row += 4;
        }
    }

    /// # Safety
    /// As [`simd128`]. Every input byte must be at most 127: the relaxed dot
    /// product is the same on every engine only for an `i7` second operand.
    #[cfg(target_feature = "relaxed-simd")]
    #[target_feature(enable = "simd128,relaxed-simd")]
    pub(super) unsafe fn relaxed(
        weights: *const i8,
        stride: usize,
        rows: usize,
        x: *const u8,
        acc: *mut i32,
    ) {
        use core::arch::wasm32::i32x4_relaxed_dot_i8x16_i7x16_add;
        let mut row = 0;
        while row < rows {
            let mut sums = [i32x4(0, 0, 0, 0); 4];
            let mut col = 0;
            while col < stride {
                // SAFETY: `col + 16 <= stride`, so the 16 bytes are inside `x`.
                let input = unsafe { v128_load(x.add(col).cast::<v128>()) };
                for (lane, sum) in sums.iter_mut().enumerate() {
                    // SAFETY: `row + lane < rows` and `col + 16 <= stride`, so
                    // the 16 bytes are inside the `rows × stride` weights.
                    let weight = unsafe {
                        v128_load(weights.add((row + lane) * stride + col).cast::<v128>())
                    };
                    *sum = i32x4_relaxed_dot_i8x16_i7x16_add(weight, input, *sum);
                }
                col += 16;
            }
            for (lane, sum) in sums.into_iter().enumerate() {
                // SAFETY: `row + lane < rows`, so the `i32` is inside `acc`.
                unsafe {
                    let place = acc.add(row + lane);
                    *place = (*place).wrapping_add(total(sum));
                }
            }
            row += 4;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_matrix_is_padded_to_blocks_and_fours() {
        let mat = Mat::pack(6, 131, |row, col| ((row * 7 + col) % 5) as i8 - 2);
        assert_eq!(
            (mat.rows(), mat.padded_rows(), mat.cols(), mat.stride()),
            (6, 8, 131, 192)
        );
        assert_eq!(mat.weights().len(), 8 * 192);
        assert_eq!(mat.weights()[192 + 3], ((7 + 3) % 5) as i8 - 2);
        assert_eq!(mat.weights()[130 + 1], 0);
    }

    /// The smoke check of the build: the kernels of this machine against the
    /// definition on one matrix of extreme weights and inputs.
    #[test]
    fn every_kernel_here_gives_the_definitions_sums() {
        let mat = Mat::pack(7, 150, |row, col| match (row + col) % 4 {
            0 => -128,
            1 => 127,
            2 => -1,
            _ => ((row * 31 + col * 17) % 256) as u8 as i8,
        });
        let x: Vec<u8> = (0..mat.stride())
            .map(|col| {
                if col % 3 == 0 {
                    127
                } else {
                    (col * 13 % 128) as u8
                }
            })
            .collect();
        let start: Vec<i32> = (0..mat.padded_rows())
            .map(|row| i32::MAX - 1000 * row as i32)
            .collect();
        let mut want = start.clone();
        scalar(mat.weights(), mat.stride(), &x, &mut want);
        for kernel in Kernel::available() {
            let mut got = start.clone();
            mat.apply(kernel, &x, &mut got);
            assert_eq!(got, want, "{}", kernel.kind().name());
        }
    }
}
