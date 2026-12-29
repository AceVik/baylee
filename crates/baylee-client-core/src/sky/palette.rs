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
    middle: [0.044, 0.076, 0.150],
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
/// The sun touches the hills.
const SUNSET: Moment = Moment {
    sun: 0.0,
    zenith: [0.132, 0.200, 0.370],
    middle: [0.400, 0.352, 0.465],
    horizon: [0.900, 0.560, 0.380],
    lit: [0.960, 0.600, 0.440],
    shade: [0.290, 0.260, 0.385],
    glow: [1.00, 0.56, 0.26],
    glow_strength: 0.80,
    hills: [0.090, 0.090, 0.135],
};
/// The low sun of an evening.
const GOLD: Moment = Moment {
    sun: 0.14,
    zenith: [0.170, 0.290, 0.470],
    middle: [0.475, 0.500, 0.560],
    horizon: [0.935, 0.730, 0.500],
    lit: [0.985, 0.820, 0.610],
    shade: [0.430, 0.420, 0.500],
    glow: [1.00, 0.76, 0.42],
    glow_strength: 0.62,
    hills: [0.130, 0.165, 0.190],
};
/// The light has gone white, the horizon still holds some of the gold.
const WHITE: Moment = Moment {
    sun: 0.36,
    zenith: [0.160, 0.330, 0.545],
    middle: [0.390, 0.565, 0.710],
    horizon: [0.830, 0.810, 0.735],
    lit: [0.965, 0.915, 0.825],
    shade: [0.520, 0.570, 0.655],
    glow: [1.00, 0.90, 0.70],
    glow_strength: 0.42,
    hills: [0.170, 0.245, 0.275],
};
/// The day most games are played in.
const DAY: Moment = Moment {
    sun: 0.70,
    zenith: [0.145, 0.335, 0.575],
    middle: [0.345, 0.560, 0.745],
    horizon: [0.700, 0.805, 0.840],
    lit: [0.945, 0.940, 0.915],
    shade: [0.540, 0.625, 0.720],
    glow: [1.00, 0.95, 0.82],
    glow_strength: 0.36,
    hills: [0.170, 0.275, 0.310],
};
/// The clearest hour.
const HIGH_NOON: Moment = Moment {
    sun: 1.0,
    zenith: [0.140, 0.335, 0.585],
    middle: [0.330, 0.555, 0.750],
    horizon: [0.675, 0.800, 0.850],
    lit: [0.945, 0.945, 0.930],
    shade: [0.545, 0.635, 0.730],
    glow: [1.00, 0.96, 0.86],
    glow_strength: 0.34,
    hills: [0.170, 0.280, 0.315],
};
/// The blue hour of a morning: clearer than an evening's.
const FIRST_LIGHT: Moment = Moment {
    sun: -0.20,
    zenith: [0.066, 0.138, 0.292],
    middle: [0.160, 0.282, 0.476],
    horizon: [0.435, 0.480, 0.600],
    lit: [0.430, 0.440, 0.600],
    shade: [0.118, 0.190, 0.330],
    glow: [0.92, 0.58, 0.52],
    glow_strength: 0.40,
    hills: [0.040, 0.064, 0.104],
};
/// Rose before it is gold.
const SUNRISE: Moment = Moment {
    sun: 0.0,
    zenith: [0.170, 0.270, 0.450],
    middle: [0.480, 0.450, 0.560],
    horizon: [0.915, 0.665, 0.545],
    lit: [0.970, 0.705, 0.610],
    shade: [0.345, 0.345, 0.480],
    glow: [1.00, 0.68, 0.46],
    glow_strength: 0.70,
    hills: [0.115, 0.130, 0.180],
};
/// The low sun of a morning, paler than an evening's.
const EARLY: Moment = Moment {
    sun: 0.14,
    zenith: [0.190, 0.340, 0.530],
    middle: [0.480, 0.565, 0.660],
    horizon: [0.935, 0.790, 0.640],
    lit: [0.985, 0.860, 0.735],
    shade: [0.460, 0.480, 0.590],
    glow: [1.00, 0.84, 0.60],
    glow_strength: 0.54,
    hills: [0.150, 0.200, 0.235],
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
        stars: ramp(-phase.sun, 0.12, 0.60),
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
