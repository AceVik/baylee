//! Videos with more light than a screen usually shows, as an ordinary screen
//! shows them best.
//!
//! Phones record in HLG, cameras and games in PQ, both in BT.2020. The curve
//! is laid over the light of a pixel and not over its three colours, so none
//! of them changes. Measured against what Apple's own players make of 4,913
//! colours: on average 3 to 4 hundredths apart. Where a system does this
//! itself it is not used.
//!
//! Powers are polynomials here and nothing branches, so that the compiler
//! works on many pixels at once. The tests hold that against the formulas as
//! the standards write them.
// Without it the compiler calls them, one pixel after the other.
#![allow(clippy::inline_always, unsafe_code)]
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use crate::Planes;

/// How such a video says how bright something is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Light {
    Hlg,
    Pq,
}

/// Black, and how far it is from there to white, in sixteen bits.
const BLACK: f32 = 4096.;
const SPAN: f32 = 56064.;
/// No colour, and how far it is from one end of one to the other.
const GREY: f32 = 32768.;
const COLOUR: f32 = 57344.;
/// Up to here PQ stays as it is, and beyond that it bends.
const KNEE: f32 = 0.42;
/// Pixels of a line that are worked on together.
const TOGETHER: usize = 32;
/// More threads gain nothing at 4K.
const THREADS: usize = 8;

impl Light {
    /// Changes a whole picture.
    pub(crate) fn map(self, planes: &mut Planes) {
        match self {
            Self::Hlg => all::<true>(planes),
            Self::Pq => all::<false>(planes),
        }
    }
}

fn all<const HLG: bool>(planes: &mut Planes) {
    let size = planes.size();
    let (wide, high) = (size.wide as usize, size.high as usize);
    let threads = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .min(THREADS);
    let pairs = (high / 2).div_ceil(threads);
    let (bright, colour) = planes.samples_mut().split_at_mut(wide * high);
    std::thread::scope(|scope| {
        let parts = bright
            .chunks_mut(wide * 2 * pairs)
            .zip(colour.chunks_mut(wide * pairs));
        for (bright, colour) in parts {
            scope.spawn(move || {
                let twos = bright.chunks_exact_mut(wide * 2);
                for (two, colour) in twos.zip(colour.chunks_exact_mut(wide)) {
                    let (upper, lower) = two.split_at_mut(wide);
                    lines::<HLG>(upper, lower, colour);
                }
            });
        }
    });
}

/// Two lines of brightness and the one of colour they share.
fn lines<const HLG: bool>(upper: &mut [u16], lower: &mut [u16], colour: &mut [u16]) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor was just asked for the only thing it needs.
        return unsafe { lines_by_eight::<HLG>(upper, lower, colour) };
    }
    lines_by_any::<HLG>(upper, lower, colour);
}

/// The same once more for processors that take eight pixels at a time, which
/// is twice as quick.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn lines_by_eight<const HLG: bool>(upper: &mut [u16], lower: &mut [u16], colour: &mut [u16]) {
    lines_by_any::<HLG>(upper, lower, colour);
}

#[inline(always)]
fn lines_by_any<const HLG: bool>(upper: &mut [u16], lower: &mut [u16], colour: &mut [u16]) {
    let pieces = upper
        .chunks_mut(TOGETHER)
        .zip(lower.chunks_mut(TOGETHER))
        .zip(colour.chunks_mut(TOGETHER));
    for ((upper, lower), colour) in pieces {
        // The last piece of a line can be shorter.
        let (mut two, mut pairs) = ([[0; TOGETHER]; 2], [0; TOGETHER]);
        two[0][..upper.len()].copy_from_slice(upper);
        two[1][..lower.len()].copy_from_slice(lower);
        pairs[..colour.len()].copy_from_slice(colour);
        piece::<HLG>(&mut two, &mut pairs);
        upper.copy_from_slice(&two[0][..upper.len()]);
        lower.copy_from_slice(&two[1][..lower.len()]);
        colour.copy_from_slice(&pairs[..colour.len()]);
    }
}

/// One step for all pixels of a piece. Short loops over whole arrays are what
/// the compiler turns into work on many at once.
#[inline(always)]
fn each(of: impl Fn(usize) -> f32) -> [f32; TOGETHER] {
    let mut all = [0.; TOGETHER];
    for (at, one) in all.iter_mut().enumerate() {
        *one = of(at);
    }
    all
}

#[inline(always)]
fn piece<const HLG: bool>(two: &mut [[u16; TOGETHER]; 2], pairs: &mut [u16; TOGETHER]) {
    let colour = |of: u16| (f32::from(of) - GREY) / COLOUR;
    let u = each(|at| colour(pairs[at & !1]));
    let v = each(|at| colour(pairs[at | 1]));
    let mut sums = [[0.; TOGETHER]; 3];
    for line in two {
        let y = each(|at| (f32::from(line[at]) - BLACK) / SPAN);
        let rgb = shown::<HLG>(&y, &u, &v);
        let y = each(|at| BLACK + SPAN * bright(&rgb, at));
        for (to, y) in line.iter_mut().zip(y) {
            *to = ten(y);
        }
        for (sum, one) in sums.iter_mut().zip(&rgb) {
            for (sum, one) in sum.iter_mut().zip(one) {
                *sum += one;
            }
        }
    }
    // The colour of four pixels is that of their mean.
    let mean = sums.map(|sum| each(|at| (sum[at & !1] + sum[at | 1]) / 4.));
    let blue = each(|at| GREY + COLOUR / 1.8556 * (mean[2][at] - bright(&mean, at)));
    let red = each(|at| GREY + COLOUR / 1.5748 * (mean[0][at] - bright(&mean, at)));
    let pair = each(|at| choose(at & 1 == 0, blue[at], red[at]));
    for (to, one) in pairs.iter_mut().zip(pair) {
        *to = ten(one);
    }
}

/// How bright BT.709 takes a pixel for.
#[inline(always)]
fn bright([r, g, b]: &[[f32; TOGETHER]; 3], at: usize) -> f32 {
    0.2126 * r[at] + 0.7152 * g[at] + 0.0722 * b[at]
}

/// Pixels with their brightness from 0 to 1 and their colours from −½ to ½.
/// What comes out is red, green and blue from 0 to 1.
#[allow(clippy::many_single_char_names)] // The colours' own names.
#[inline(always)]
fn shown<const HLG: bool>(
    y: &[f32; TOGETHER],
    u: &[f32; TOGETHER],
    v: &[f32; TOGETHER],
) -> [[f32; TOGETHER]; 3] {
    let light = |s: f32| {
        let s = between(s, 0., 1.);
        if HLG { hlg(s) } else { pq(s) }
    };
    let r = each(|at| light(y[at] + 1.4746 * v[at]));
    let g = each(|at| light(y[at] - 0.164_553 * u[at] - 0.571_353 * v[at]));
    let b = each(|at| light(y[at] + 1.8814 * u[at]));
    let times = each(|at| {
        let whole = 0.2627 * r[at] + 0.678 * g[at] + 0.0593 * b[at];
        if HLG {
            // It was made to be right on any screen: only the brightest loses
            // some.
            1.2 - 0.2 * whole
        } else {
            let over = whole - KNEE;
            let bent = KNEE + (1. - KNEE) * (1. - fall(over / (1. - KNEE)));
            choose(over > 0., bent / whole, 1.)
        }
    });
    // To BT.709. What it has no colour for is its nearest.
    let sent = |x: f32, y: f32, z: f32| {
        each(|at| {
            signal(between(
                times[at] * (x * r[at] + y * g[at] + z * b[at]),
                0.,
                1.,
            ))
        })
    };
    [
        sent(1.660_491, -0.587_641, -0.072_85),
        sent(-0.124_55, 1.1329, -0.008_349),
        sent(-0.018_151, -0.100_579, 1.118_73),
    ]
}

/// One of two, both of which are worked out.
#[inline(always)]
fn choose(first: bool, one: f32, other: f32) -> f32 {
    let mask = 0u32.wrapping_sub(u32::from(first));
    f32::from_bits((one.to_bits() & mask) | (other.to_bits() & !mask))
}

/// Written so that it is one instruction for each bound.
#[inline(always)]
fn between(x: f32, low: f32, high: f32) -> f32 {
    let x = if x > low { x } else { low };
    if x < high { x } else { high }
}

/// The scene's light, from 0 to 1 (BT.2100).
#[inline(always)]
fn hlg(s: f32) -> f32 {
    let t = s - 0.75;
    let upper = 0.264_966_6
        + t * (1.349_165_2
            + t * (3.770_522
                + t * (7.003_046_5 + t * (9.861_51 + t * (11.887_82 + t * 10.299_622)))));
    choose(s > 0.5, upper, s * s / 3.)
}

/// The screen's light, where 1 is white paper: 203 candela for each square
/// metre (BT.2100).
#[inline(always)]
fn pq(s: f32) -> f32 {
    let q = s.sqrt();
    let root = q
        * (0.831_477_94
            + q * (-4.169_777
                + q * (23.920_588
                    + q * (-64.1758 + q * (97.054_02 + q * (-75.407 + q * 24.594_948))))));
    let two = root * root;
    two * two
}

/// e to the power of −x, for x from 0 on.
#[inline(always)]
fn fall(x: f32) -> f32 {
    let x = x / 4.;
    let up = 1. + x * (1. + x * (1. / 2. + x * (1. / 6. + x / 24.)));
    let two = up * up;
    1. / (two * two)
}

/// What a screen is sent for so much light: to the power of 1/2.4.
#[inline(always)]
fn signal(x: f32) -> f32 {
    let s = x.sqrt().sqrt();
    -0.000_330_664_25
        + s * (0.071_810_64
            + s * (1.593_488_6 + s * (-1.419_779_2 + s * (1.124_037_9 - s * 0.369_556_78))))
}

/// The nearest of ten bits, in the upper ten of sixteen.
#[inline(always)]
fn ten(at: f32) -> u16 {
    // Added to this, a number's last bits are what it rounds to.
    const WHOLE: f32 = 12_582_912.;
    ((at / 64. + WHOLE).to_bits() as u16) << 6
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Size;

    /// What Apple's players show for greys, each an eighth brighter.
    const APPLE: [(Light, [f64; 9]); 2] = [
        (
            Light::Hlg,
            [0., 0.111, 0.215, 0.304, 0.385, 0.478, 0.607, 0.777, 1.],
        ),
        (
            Light::Pq,
            [0., 0.089, 0.217, 0.417, 0.721, 0.961, 0.998, 1., 1.],
        ),
    ];

    /// The same by the book.
    #[allow(clippy::many_single_char_names)] // The colours' own names.
    fn exact(light: Light, [y, u, v]: [f64; 3]) -> [f64; 3] {
        let lit = [
            y + 1.4746 * v,
            y - 0.164_553 * u - 0.571_353 * v,
            y + 1.8814 * u,
        ]
        .map(|s| {
            let s = s.clamp(0., 1.);
            match light {
                Light::Hlg if s <= 0.5 => s * s / 3.,
                Light::Hlg => (((s - 0.559_910_73) / 0.178_832_77).exp() + 0.284_668_92) / 12.,
                Light::Pq => {
                    let p = s.powf(1. / 78.843_75);
                    let light = (p - 0.835_937_5).max(0.) / (18.851_562_5 - 18.6875 * p);
                    10_000. / 203. * light.powf(1. / 0.159_301_757_812_5)
                }
            }
        });
        let whole = 0.2627 * lit[0] + 0.678 * lit[1] + 0.0593 * lit[2];
        let knee = f64::from(KNEE);
        let bent = match light {
            Light::Hlg => 1.2 * whole - 0.2 * whole * whole,
            Light::Pq if whole < knee => whole,
            Light::Pq => knee + (1. - knee) * (1. - (-(whole - knee) / (1. - knee)).exp()),
        };
        let [r, g, b] = lit.map(|l| if whole > 0. { l * bent / whole } else { 0. });
        [
            1.660_491 * r - 0.587_641 * g - 0.072_850 * b,
            -0.124_550 * r + 1.132_900 * g - 0.008_349 * b,
            -0.018_151 * r - 0.100_579 * g + 1.118_730 * b,
        ]
        .map(|l| l.clamp(0., 1.).powf(1. / 2.4))
    }

    #[test]
    fn greys_are_as_bright_as_in_other_players_and_stay_grey() {
        for (light, greys) in APPLE {
            for (at, grey) in greys.into_iter().enumerate() {
                let all = exact(light, [at as f64 / 8., 0., 0.]);
                for one in all {
                    assert!(
                        (one - grey).abs() < 0.03,
                        "{light:?} {at}: {one}, not {grey}"
                    );
                }
                assert!((all[0] - all[2]).abs() < 1e-3);
            }
        }
    }

    /// Every colour there is, in steps: brightness and colours are at most two
    /// of 1,023 off. Only where one of the three parts is next to nothing, and
    /// a hair more light shows, can it be more.
    #[test]
    fn what_is_quick_is_right() {
        for light in [Light::Hlg, Light::Pq] {
            let (mut far, mut all) = (0, 0);
            for at in 0..65 * 65 * 129 {
                let [y, u, v] = [at % 129, at / 129 % 65, at / 129 / 65].map(|s| s as f32);
                let [y, u, v] = [y / 128., u / 64. - 0.5, v / 64. - 0.5];
                let [one, two, three] = [y, u, v].map(|s| [s; TOGETHER]);
                let quick = match light {
                    Light::Hlg => shown::<true>(&one, &two, &three),
                    Light::Pq => shown::<false>(&one, &two, &three),
                }
                .map(|s| f64::from(s[0]));
                let seen = |[r, g, b]: [f64; 3]| {
                    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                    [876. * y, 896. / 1.8556 * (b - y), 896. / 1.5748 * (r - y)]
                };
                let exact = seen(exact(light, [y, u, v].map(f64::from)));
                let off = seen(quick).into_iter().zip(exact);
                let off = off.fold(0f64, |most, (a, b)| most.max((a - b).abs()));
                assert!(
                    off < 40. && (u != 0. || v != 0. || off < 1.),
                    "{light:?} {off}"
                );
                far += u32::from(off > 2.);
                all += 1;
            }
            assert!(far * 250 < all, "{light:?}: {far} of {all}");
        }
    }

    /// In a picture whose lines do not end where a piece does.
    #[test]
    fn a_picture_is_changed_everywhere_alike() {
        let size = Size::new(70, 38).unwrap();
        for light in [Light::Hlg, Light::Pq] {
            for (y, u, v) in [
                (64, 512, 512),
                (300, 512, 512),
                (500, 470, 540),
                (940, 512, 512),
            ] {
                let mut planes = Planes::new(size);
                let (bright, colour) = planes.samples_mut().split_at_mut(70 * 38);
                bright.fill(y << 6);
                colour.as_chunks_mut().0.fill([u << 6, v << 6]);
                light.map(&mut planes);
                let part = |c: u16| (f64::from(c) - 512.) / 896.;
                let [r, g, b] = exact(light, [(f64::from(y) - 64.) / 876., part(u), part(v)]);
                let to = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                let near = |s: u16, to: f64| {
                    (f64::from(s >> 6) - to).abs() < 1.5 && s.trailing_zeros() >= 6
                };
                let mut lines = planes.bright().flatten();
                assert!(lines.all(|s| near(*s, 64. + 876. * to)), "{light:?} {y}");
                let wanted = [
                    512. + 896. * (b - to) / 1.8556,
                    512. + 896. * (r - to) / 1.5748,
                ];
                for line in planes.colour() {
                    for (at, s) in line.iter().enumerate() {
                        assert!(near(*s, wanted[at % 2]), "{light:?} {y}: {}", s >> 6);
                    }
                }
            }
        }
    }
}
