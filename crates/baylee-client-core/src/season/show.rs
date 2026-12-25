//! The fireworks' programme: which shell rises when, where it bursts, and in
//! what shape and colour.
//!
//! It is written once from a seed and is the same for everybody who watches
//! with that seed, from whichever second on. The shader draws what
//! [`Programme::around`] hands it and knows nothing of what comes next.
//!
//! Shells burst on beats, alone or two or three together, and no two beats are
//! within [`APART`] of each other. What flashes over a large part of a screen
//! more than three times in a second can hurt (WCAG 2.3.1), and the light of
//! each beat falls on the whole room.

/// The least time between two beats, in seconds.
pub const APART: f32 = 0.36;

/// How many shells can be in the air at once, which is as many as the shader
/// has room for.
pub const SHELLS: usize = 24;

/// Seconds a shell rises before it bursts.
const RISE: f32 = 1.5;

/// The occasions there are fireworks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Show {
    /// The turn of the year itself: seconds count from the stroke of twelve.
    Midnight,
    /// For whoever comes in the days after.
    Short,
}

impl Show {
    /// When the first rocket leaves. At midnight that is before the stroke of
    /// twelve, so that it bursts on it.
    #[must_use]
    pub const fn begins(self) -> f32 {
        match self {
            Self::Midnight => -RISE,
            Self::Short => 0.0,
        }
    }

    /// When the last ember is out.
    #[must_use]
    pub const fn ends(self) -> f32 {
        match self {
            Self::Midnight => 240.0,
            Self::Short => 14.5,
        }
    }

    /// From when to when the wish for the new year stands in the room.
    const fn wish_stands(self) -> (f32, f32) {
        match self {
            Self::Midnight => (0.0, 26.0),
            Self::Short => (0.6, 13.6),
        }
    }

    /// Whether the wish is there or about to come.
    #[must_use]
    pub fn wishes(self, at: f32) -> bool {
        at < self.wish_stands().1
    }

    /// How much of the wish stands in the room, and how far a light has
    /// written it, both 0 to 1. Where nothing may move it only fades in.
    #[must_use]
    pub fn wish(self, at: f32, still: bool) -> (f32, f32) {
        let (from, to) = self.wish_stands();
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        let down = ease(((to - at) / 1.6).clamp(0.0, 1.0));
        if at <= from {
            (0.0, 0.0)
        } else if still {
            (down.min(ease(((at - from) / 1.4).clamp(0.0, 1.0))), 1.0)
        } else {
            (down, ((at - from) / 2.0).clamp(0.0, 1.0))
        }
    }

    /// Whether the frame of the countdown has the new year in it: from the
    /// stroke of twelve until the wish begins to go.
    #[must_use]
    pub fn year(self, at: f32) -> bool {
        match self {
            Self::Midnight => (0.0..24.4).contains(&at),
            Self::Short => (0.6..12.0).contains(&at),
        }
    }

    /// How dark the room is for it, 0 to 1: it dims before the first burst
    /// and comes back after the last.
    #[must_use]
    pub fn dusk(self, at: f32) -> f32 {
        let up = ((at - self.begins()) / 2.0).clamp(0.0, 1.0);
        let down = ((self.ends() - at) / 5.0).clamp(0.0, 1.0);
        let t = up.min(down);
        t * t * (3.0 - 2.0 * t)
    }
}

/// The shapes a shell bursts into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    /// A ball of stars, the outer ones first.
    Peony,
    /// A circle, seen a little from the side.
    Ring,
    /// Long gold that hangs and falls slowly.
    Willow,
    /// A few thick arms that bend down.
    Palm,
    /// Stars that end in glitter.
    Crackle,
}

impl Shape {
    /// All of them, in the order the shader counts them.
    pub const ALL: [Self; 5] = [
        Self::Peony,
        Self::Ring,
        Self::Willow,
        Self::Palm,
        Self::Crackle,
    ];

    /// Seconds from the burst until the last of it is out.
    #[must_use]
    pub const fn lasts(self) -> f32 {
        match self {
            Self::Peony => 2.6,
            Self::Ring => 2.4,
            Self::Willow => 5.0,
            Self::Palm => 3.2,
            Self::Crackle => 3.1,
        }
    }
}

/// The colours, in linear light: two golds and a white, which most of them
/// have, and the colours of the table's mana beside them.
pub const TINTS: [[f32; 3]; 7] = [
    [1.00, 0.42, 0.06],
    [1.00, 0.60, 0.18],
    [1.00, 0.88, 0.68],
    [1.00, 0.04, 0.02],
    [0.05, 0.88, 0.13],
    [0.05, 0.23, 1.00],
    [0.46, 0.09, 1.00],
];

/// How many of [`TINTS`] are gold, and how many gold or white.
const GOLDS: usize = 2;
const PLAIN: usize = 3;

/// One shell. Places are shares of the part of the room the fireworks have,
/// from its upper left corner; sizes are shares of its height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shell {
    /// When it leaves, in the show's seconds.
    pub rises: f32,
    /// When it bursts.
    pub bursts: f32,
    /// Where it leaves from.
    pub from: (f32, f32),
    /// Where it bursts.
    pub at: (f32, f32),
    /// How far its stars fly.
    pub size: f32,
    /// What it bursts into.
    pub shape: Shape,
    /// Its colour and the second one it has, in [`TINTS`].
    pub tints: (usize, usize),
    /// Whether the second is that of its core from the start. Otherwise all
    /// its stars turn to it.
    pub core: bool,
    /// How much of the light of its beat it has.
    pub share: f32,
    /// What its stars are scattered by, 0 to 1.
    pub seed: f32,
}

impl Shell {
    /// When nothing of it is left.
    #[must_use]
    pub fn gone(&self) -> f32 {
        self.bursts + self.shape.lasts()
    }

    /// How bright its light falls on the room, 0 to 1: up in a tenth of a
    /// second and down over more than one. The shader has the same curve.
    #[must_use]
    pub fn light(&self, at: f32) -> f32 {
        let age = at - self.bursts;
        if age <= 0.0 || at >= self.gone() {
            return 0.0;
        }
        self.share * (age / FLASH_UP).min(1.0) * (-age * FLASH_DOWN).exp()
    }
}

/// How the light of a burst comes and goes ([`Shell::light`]).
pub const FLASH_UP: f32 = 0.14;
/// Its fall, as the exponent of a second.
pub const FLASH_DOWN: f32 = 1.9;

/// A number from 0 to 1 that a seed and a count give, the same everywhere
/// (`SplitMix64`).
#[allow(clippy::cast_precision_loss)] // 24 bits
fn roll(seed: u64, n: u64) -> f32 {
    let mut z = seed.wrapping_add(n.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

/// One stretch of a show: the silence before it, until when it goes, how long
/// between two beats and how much of that is chance, how many shells burst
/// together, how large they get, and which shapes there are.
struct Act {
    rest: f32,
    until: f32,
    gap: (f32, f32),
    chord: usize,
    size: (f32, f32),
    shapes: &'static [Shape],
}

const fn act(
    (rest, until): (f32, f32),
    gap: (f32, f32),
    chord: usize,
    size: (f32, f32),
    shapes: &'static [Shape],
) -> Act {
    Act {
        rest,
        until,
        gap,
        chord,
        size,
        shapes,
    }
}

use Shape::{Crackle, Palm, Peony, Ring, Willow};

/// The four minutes: three great ones on the stroke and a salvo after them, a
/// calmer middle with single fine ones and golden rain in it, a held breath,
/// and twenty seconds that fill the room and end in gold.
const MIDNIGHT: [Act; 8] = [
    act((0.0, 0.5), (0.9, 0.0), 3, (0.42, 0.46), &[Peony]),
    act(
        (0.0, 16.0),
        (0.68, 0.24),
        2,
        (0.28, 0.42),
        &[Peony, Palm, Crackle, Peony, Ring],
    ),
    act((0.6, 46.0), (0.95, 0.5), 1, (0.26, 0.40), &Shape::ALL),
    act((0.0, 98.0), (1.45, 0.8), 1, (0.20, 0.34), &Shape::ALL),
    act((0.0, 120.0), (1.55, 0.4), 1, (0.32, 0.44), &[Willow]),
    act((0.0, 213.0), (1.10, 0.7), 1, (0.22, 0.38), &Shape::ALL),
    act(
        (1.4, 232.6),
        (0.56, 0.16),
        2,
        (0.30, 0.44),
        &[Peony, Crackle, Palm, Peony, Ring],
    ),
    act((0.2, 235.0), (0.75, 0.0), 3, (0.44, 0.48), &[Willow]),
];

/// The same in small: a few, a finale, gold.
const SHORT: [Act; 3] = [
    act(
        (0.0, 4.6),
        (0.80, 0.2),
        1,
        (0.28, 0.40),
        &[Peony, Ring, Palm, Crackle],
    ),
    act(
        (0.2, 8.4),
        (0.56, 0.12),
        2,
        (0.28, 0.40),
        &[Peony, Crackle, Peony, Palm],
    ),
    act((0.0, 9.45), (0.60, 0.0), 2, (0.42, 0.46), &[Willow]),
];

/// The shells of one show, in the order they burst.
#[derive(Clone, Debug, PartialEq)]
pub struct Programme {
    shells: Vec<Shell>,
}

/// Which of this many a number from 0 to 1 means.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)] // a handful
fn pick(roll: f32, of: usize) -> usize {
    ((roll * of as f32) as usize).min(of - 1)
}

/// The colours of a beat: gold or white for two in five, one colour for
/// others, and for nearly half of all a second one, of the core or to turn to.
fn colours(shape: Shape, mut next: impl FnMut() -> f32) -> ((usize, usize), bool) {
    if shape == Willow {
        let gold = pick(next(), GOLDS);
        return ((gold, gold), false);
    }
    let bright = |roll: f32| PLAIN + pick(roll, TINTS.len() - PLAIN);
    let first = if next() < 0.4 {
        pick(next(), PLAIN)
    } else {
        bright(next())
    };
    if next() >= 0.45 {
        return ((first, first), false);
    }
    // A colour goes with gold or white, and those with a colour.
    let second = if first < PLAIN {
        bright(next())
    } else {
        pick(next(), PLAIN)
    };
    ((first, second), next() < 0.6 && shape != Palm)
}

impl Programme {
    /// Writes the programme this seed gives.
    #[must_use]
    pub fn of(show: Show, seed: u64) -> Self {
        let acts: &[Act] = match show {
            Show::Midnight => &MIDNIGHT,
            Show::Short => &SHORT,
        };
        let mut shells = Vec::new();
        let mut at = show.begins() + RISE;
        let mut dice = 0;
        let mut next = || {
            dice += 1;
            roll(seed, dice)
        };
        let mut place = next();
        for act in acts {
            at += act.rest;
            while at < act.until {
                // The golden section spreads them: no two in a row burst in
                // the same part of the room.
                place = (place + 0.618_034 + 0.12 * (next() - 0.5)).rem_euclid(1.0);
                let shape = act.shapes[pick(next(), act.shapes.len())];
                let (mut tints, mut core) = colours(shape, &mut next);
                if show == Show::Midnight && shells.is_empty() {
                    // The year begins in gold, with a white heart.
                    (tints, core) = ((0, 2), true);
                }
                let (high, size) = (next(), next());
                for voice in 0..act.chord {
                    // Two stand across the room from each other. Of three the
                    // first is in the middle, larger and higher.
                    let (x, high, large) = match (act.chord, voice) {
                        (1, _) => (0.12 + 0.76 * place, high, 1.0),
                        (3, 0) => (0.5 + 0.10 * (place - 0.5), 0.35, 1.0),
                        (_, n) => {
                            let side = 0.10 + 0.27 * place;
                            let x = if n % 2 == 1 { side } else { 1.0 - side };
                            (x, (high + 0.25 * (next() - 0.5)).clamp(0.0, 1.0), 0.88)
                        }
                    };
                    let rise = RISE * (0.8 + 0.2 * next());
                    shells.push(Shell {
                        rises: (at - rise).max(show.begins()),
                        bursts: at,
                        from: (0.5 + (x - 0.5) * 0.55 + 0.06 * (next() - 0.5), 1.0),
                        at: (x, 0.08 + 0.24 * high),
                        size: (act.size.0 + (act.size.1 - act.size.0) * size) * large,
                        shape,
                        tints,
                        core,
                        share: [1.0, 0.72, 0.58][act.chord - 1],
                        seed: next(),
                    });
                }
                at += (act.gap.0 + act.gap.1 * (next() - 0.5)).max(APART);
            }
        }
        Self { shells }
    }

    /// How much smoke hangs under the rafters, 0 to 1: a little from each
    /// burst, which gathers and thins out again.
    #[must_use]
    pub fn haze(&self, at: f32) -> f32 {
        let all: f32 = self
            .shells
            .iter()
            .map(|shell| (shell.size, at - shell.bursts))
            .filter(|(_, age)| *age > 0.0)
            .map(|(size, age)| size * (1.0 - (-age / 1.4).exp()) * (-age / 8.0).exp())
            .sum();
        1.0 - (-0.45 * all).exp()
    }

    /// Every shell of it.
    #[must_use]
    pub fn shells(&self) -> &[Shell] {
        &self.shells
    }

    /// The shells that are in the air at this moment or leave within the next
    /// `ahead` seconds, the oldest first.
    pub fn around(&self, at: f32, ahead: f32) -> impl Iterator<Item = &Shell> {
        self.shells
            .iter()
            .filter(move |shell| shell.rises <= at + ahead && shell.gone() > at)
    }
}
