//! The colours of the sky, by where the sun stands.
//!
//! A table of moments a painter would name, each a handful of colours, and
//! everything between two of them a mix. The shader gets the mix and draws
//! with it: it holds no colour of its own, so what an hour looks like is
//! decided, and tested, here.
//!
//! Display-referred like every colour this project writes down: the numbers
//! are what a colour picker reads off the window.

use super::{SkyPhase, mix, ramp};

/// What the shader draws one moment of the sky with.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Palette {
    /// The air overhead.
    pub zenith: [f32; 3],
    /// The air half way down.
    pub middle: [f32; 3],
    /// The air over the hills, and the haze that lies on them.
    pub horizon: [f32; 3],
    /// A cloud's side that is turned to the light.
    pub lit: [f32; 3],
    /// Its underside.
    pub shade: [f32; 3],
    /// The light round the sun, near the horizon at the ends of a day.
    pub glow: [f32; 3],
    /// How much of that light there is.
    pub glow_strength: f32,
    /// The nearest hills. Those behind fade into the horizon.
    pub hills: [f32; 3],
    /// How much of the stars is out.
    pub stars: f32,
    /// How much of the sky the low clouds cover.
    pub cover: f32,
    /// The sun's place: in window heights from the left edge and from the
    /// top. It stands in the corner the table leaves free by day and goes
    /// down along the left edge.
    pub sun: [f32; 2],
    /// How much of the sun's disc there is.
    pub sun_strength: f32,
    /// The moon's place, from the **right** edge and from the top.
    pub moon: [f32; 2],
    /// How much of the moon there is.
    pub moon_strength: f32,
    /// The mist that lies between the hills of a morning, 0 to 1.
    pub mist: f32,
    /// How much of the light comes from below the clouds, as it does when an
    /// evening's sun is low, 0 to 1.
    pub from_below: f32,
}

/// The colours of one moment.
#[derive(Clone, Copy)]
struct Moment {
    sun: f32,
    zenith: [f32; 3],
    middle: [f32; 3],
    horizon: [f32; 3],
    lit: [f32; 3],
    shade: [f32; 3],
    glow: [f32; 3],
    glow_strength: f32,
    hills: [f32; 3],
}

/// Deep, and blue: a black sky is a hole behind the table.
const NIGHT: Moment = Moment {
    sun: -0.75,
    zenith: [0.026, 0.044, 0.102],
    middle: [0.038, 0.066, 0.136],
    horizon: [0.092, 0.145, 0.215],
    lit: [0.245, 0.310, 0.420],
    shade: [0.046, 0.074, 0.132],
    glow: [0.10, 0.16, 0.24],
    glow_strength: 0.10,
    hills: [0.014, 0.024, 0.042],
};
/// The last of the blue hour, the first stars in it.
const LAST_BLUE: Moment = Moment {
    sun: -0.42,
    zenith: [0.036, 0.070, 0.172],
    middle: [0.070, 0.134, 0.278],
    horizon: [0.160, 0.250, 0.395],
    lit: [0.230, 0.310, 0.465],
    shade: [0.062, 0.106, 0.200],
    glow: [0.26, 0.28, 0.40],
    glow_strength: 0.22,
    hills: [0.020, 0.036, 0.066],
};
/// The blue hour of an evening, a trace of the sun still on the horizon.
const BLUE_HOUR: Moment = Moment {
    sun: -0.20,
    zenith: [0.060, 0.122, 0.282],
    middle: [0.138, 0.248, 0.450],
    horizon: [0.375, 0.420, 0.560],
    lit: [0.360, 0.405, 0.575],
    shade: [0.104, 0.168, 0.310],
    glow: [0.86, 0.48, 0.36],
    glow_strength: 0.42,
    hills: [0.034, 0.055, 0.094],
};
/// The sun touches the hills: gold on them, violet overhead.
const SUNSET: Moment = Moment {
    sun: 0.0,
    zenith: [0.128, 0.166, 0.352],
    middle: [0.390, 0.305, 0.485],
    horizon: [0.895, 0.500, 0.330],
    lit: [0.925, 0.525, 0.395],
    shade: [0.270, 0.212, 0.400],
    glow: [1.000, 0.500, 0.240],
    glow_strength: 0.86,
    hills: [0.085, 0.075, 0.130],
};
/// The low sun of an evening.
const GOLD: Moment = Moment {
    sun: 0.14,
    zenith: [0.150, 0.248, 0.435],
    middle: [0.440, 0.410, 0.535],
    horizon: [0.905, 0.665, 0.445],
    lit: [0.930, 0.735, 0.530],
    shade: [0.352, 0.318, 0.485],
    glow: [1.000, 0.660, 0.320],
    glow_strength: 0.64,
    hills: [0.115, 0.130, 0.172],
};
/// The light has gone white, the horizon still holds some of the gold.
const WHITE: Moment = Moment {
    sun: 0.36,
    zenith: [0.170, 0.335, 0.545],
    middle: [0.395, 0.560, 0.700],
    horizon: [0.800, 0.785, 0.720],
    lit: [0.870, 0.830, 0.755],
    shade: [0.525, 0.570, 0.650],
    glow: [1.00, 0.90, 0.70],
    glow_strength: 0.42,
    hills: [0.170, 0.245, 0.275],
};
/// The day most games are played in. Its clouds are not white: beside the
/// table's edge a white one would be the brightest thing in the window.
const DAY: Moment = Moment {
    sun: 0.70,
    zenith: [0.180, 0.365, 0.590],
    middle: [0.365, 0.570, 0.740],
    horizon: [0.665, 0.770, 0.810],
    lit: [0.805, 0.815, 0.810],
    shade: [0.545, 0.625, 0.715],
    glow: [1.000, 0.950, 0.820],
    glow_strength: 0.36,
    hills: [0.170, 0.275, 0.310],
};
/// The clearest hour.
const HIGH_NOON: Moment = Moment {
    sun: 1.0,
    zenith: [0.180, 0.368, 0.600],
    middle: [0.355, 0.568, 0.745],
    horizon: [0.645, 0.765, 0.815],
    lit: [0.795, 0.810, 0.812],
    shade: [0.548, 0.632, 0.722],
    glow: [1.00, 0.96, 0.86],
    glow_strength: 0.34,
    hills: [0.170, 0.280, 0.315],
};
/// The blue hour of a morning: clearer than an evening's.
const FIRST_LIGHT: Moment = Moment {
    sun: -0.20,
    zenith: [0.070, 0.145, 0.305],
    middle: [0.172, 0.290, 0.495],
    horizon: [0.465, 0.475, 0.625],
    lit: [0.455, 0.450, 0.625],
    shade: [0.122, 0.196, 0.345],
    glow: [0.950, 0.580, 0.600],
    glow_strength: 0.40,
    hills: [0.040, 0.064, 0.104],
};
/// Rose, and hardly gold at all.
const SUNRISE: Moment = Moment {
    sun: 0.0,
    zenith: [0.185, 0.295, 0.490],
    middle: [0.465, 0.475, 0.620],
    horizon: [0.880, 0.640, 0.625],
    lit: [0.920, 0.690, 0.690],
    shade: [0.345, 0.372, 0.530],
    glow: [1.000, 0.670, 0.580],
    glow_strength: 0.60,
    hills: [0.120, 0.145, 0.205],
};
/// The low sun of a morning: cool, clear, and rose where an evening's is gold.
const EARLY: Moment = Moment {
    sun: 0.14,
    zenith: [0.225, 0.385, 0.575],
    middle: [0.510, 0.605, 0.715],
    horizon: [0.885, 0.755, 0.715],
    lit: [0.915, 0.800, 0.780],
    shade: [0.465, 0.508, 0.635],
    glow: [1.000, 0.800, 0.700],
    glow_strength: 0.46,
    hills: [0.160, 0.215, 0.262],
};

/// The two halves of a day, from the darkest hour to noon.
const EVENING: [Moment; 8] = [
    NIGHT, LAST_BLUE, BLUE_HOUR, SUNSET, GOLD, WHITE, DAY, HIGH_NOON,
];
const MORNING: [Moment; 8] = [
    NIGHT,
    LAST_BLUE,
    FIRST_LIGHT,
    SUNRISE,
    EARLY,
    WHITE,
    DAY,
    HIGH_NOON,
];

/// The two bodies' places at their highest, `(from the side, from the top)`
/// in window heights: the corners the racetrack of the table leaves free.
const SUN_HIGH: [f32; 2] = [0.066, 0.086];
const MOON_HIGH: [f32; 2] = [0.062, 0.084];
/// How far down the hills begin.
const HILLS_AT: f32 = 0.80;

/// The colours of a moment, and where its lights stand.
#[must_use]
pub fn palette(phase: SkyPhase) -> Palette {
    let evening = between(&EVENING, phase.sun);
    let morning = between(&MORNING, phase.sun);
    let side = phase.side.mul_add(0.5, 0.5);
    let of = |a: [f32; 3], b: [f32; 3]| mix(a, b, side);

    // The sun goes down the left edge from its corner to behind the hills,
    // and leaves its corner late: a low sun belongs to the end of a day.
    let sunk = 1.0 - ramp(phase.sun, -0.06, 0.40);
    // The moon comes up the right one while the blue hour lasts.
    let risen = ramp(-phase.sun, 0.02, 0.44);
    Palette {
        zenith: of(morning.zenith, evening.zenith),
        middle: of(morning.middle, evening.middle),
        horizon: of(morning.horizon, evening.horizon),
        lit: of(morning.lit, evening.lit),
        shade: of(morning.shade, evening.shade),
        glow: of(morning.glow, evening.glow),
        glow_strength: morning.glow_strength
            + (evening.glow_strength - morning.glow_strength) * side,
        hills: of(morning.hills, evening.hills),
        stars: ramp(-phase.sun, 0.06, 0.60),
        // Fair weather, thinning out at night so the stars have the sky.
        cover: 0.44 + 0.06 * phase.glow - 0.18 * (1.0 - phase.day),
        sun: [
            SUN_HIGH[0] - 0.036 * sunk,
            SUN_HIGH[1] + (HILLS_AT + 0.04 - SUN_HIGH[1]) * sunk,
        ],
        sun_strength: ramp(phase.sun, -0.10, 0.02),
        moon: [
            MOON_HIGH[0] - 0.030 * (1.0 - risen),
            MOON_HIGH[1] + (0.56 - MOON_HIGH[1]) * (1.0 - risen),
        ],
        moon_strength: ramp(-phase.sun, 0.06, 0.40),
        mist: (1.0 - side) * ramp(phase.sun, -0.34, -0.04) * (1.0 - ramp(phase.sun, 0.16, 0.60)),
        from_below: side * ramp(phase.sun, -0.30, -0.02) * (1.0 - ramp(phase.sun, 0.06, 0.34)),
    }
}

/// The mix of the two moments of `table` the sun stands between.
fn between(table: &[Moment], sun: f32) -> Moment {
    let next = table
        .iter()
        .position(|moment| sun < moment.sun)
        .unwrap_or(table.len() - 1);
    blend(&table[next.saturating_sub(1)], &table[next], sun)
}

fn blend(a: &Moment, b: &Moment, sun: f32) -> Moment {
    let t = if b.sun > a.sun {
        ((sun - a.sun) / (b.sun - a.sun)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let of = |x: [f32; 3], y: [f32; 3]| mix(x, y, t);
    Moment {
        sun,
        zenith: of(a.zenith, b.zenith),
        middle: of(a.middle, b.middle),
        horizon: of(a.horizon, b.horizon),
        lit: of(a.lit, b.lit),
        shade: of(a.shade, b.shade),
        glow: of(a.glow, b.glow),
        glow_strength: a.glow_strength + (b.glow_strength - a.glow_strength) * t,
        hills: of(a.hills, b.hills),
    }
}
