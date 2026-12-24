//! The two families of colour a kit maker draws in.
//!
//! The shell stands in the tavern ([`TAVERN`]: walnut, brass, candle light).
//! The front door, the advent calendar and the game table kept the blue hour
//! ([`DUSK`]). A maker asks the [`Kit`](crate::controls::Kit) it is given
//! ([`Kit::look`](crate::controls::Kit::look)), so one button serves both and
//! no page mixes them by accident.

use crate::tokens::{self, dusk};
use bevy::prelude::*;

/// The colours of one family, by what they are for. Danger, gold and whatever
/// else says the same everywhere stays in [`tokens`].
#[derive(Debug)]
pub struct Look {
    /// A container's opaque ground.
    pub opaque: Color,
    /// The plate under words on the painting.
    pub mist: Color,
    /// A selected row.
    pub selected: Color,
    /// A panel's hairline.
    pub border: Color,
    /// Primary text.
    pub ink: Color,
    /// Secondary text.
    pub muted: Color,
    /// Disabled text.
    pub disabled: Color,
    /// Focus and selection.
    pub accent: Color,
    /// What stands well; beside [`Look::accent`] only where both are said.
    pub ready: Color,
    /// The primary face, its rim at rest, its rim under the pointer.
    pub primary: Color,
    /// See [`Look::primary`].
    pub primary_rim: Color,
    /// See [`Look::primary`].
    pub primary_hot: Color,
    /// The rim of a control that is pressed, and the light of the sheen.
    pub primary_edge: Color,
    /// A secondary control's ground, and that ground under the pointer.
    pub control: Color,
    /// See [`Look::control`].
    pub control_hot: Color,
    /// A secondary control's rim.
    pub control_rim: Color,
    /// A ghost control's rim, and its ground under the pointer.
    pub ghost_rim: Color,
    /// See [`Look::ghost_rim`].
    pub ghost_hot: Color,
    /// What a groundless control lights to.
    pub hover: Color,
    /// A close cross's ground under the pointer.
    pub close_hot: Color,
    /// A toggle's track while off.
    pub track_off: Color,
    /// A skeleton row's bars.
    pub skeleton: Color,
    /// The light on a primary, a secondary and a ghost face, head to foot.
    pub sheen: [[Color; 3]; 3],
    /// The light on a dead face's head.
    pub sheen_dead: Color,
    /// A press on a primary, a secondary, a ghost face and a close cross:
    /// ground, rim, halo.
    pub pulse: [[Color; 3]; 4],
    /// A text field's ground, that ground with the caret in it, its rim, and
    /// the caption over it.
    pub field: [Color; 4],
    /// The ground of a sheet head's icon badge, before its accent.
    pub badge: [Color; 3],
    /// A toast's ground at its head.
    pub toast: Color,
    /// The glass's tints, head to foot, opaque: [`crate::glass`] thins them.
    pub glass: [Color; 3],
    /// The glass's rim: top, sides, bottom.
    pub rim: [Color; 3],
    /// A scrollbar: its track, its thumb, the thumb's rim, and the thumb under
    /// the pointer.
    pub bar: [Color; 4],
}

/// Walnut, brass and candle light: the shell.
pub static TAVERN: Look = Look {
    opaque: tokens::OPAQUE,
    mist: tokens::MIST,
    selected: tokens::SELECTED,
    border: tokens::BORDER,
    ink: tokens::INK,
    muted: tokens::MUTED,
    disabled: tokens::DISABLED,
    accent: tokens::ACCENT,
    ready: tokens::READY,
    primary: tokens::PRIMARY,
    primary_rim: Color::srgba(0.90, 0.70, 0.36, 0.90),
    primary_hot: Color::srgb(1.0, 0.89, 0.60),
    primary_edge: tokens::PRIMARY_EDGE,
    control: tokens::CONTROL,
    control_hot: Color::srgba(0.260, 0.185, 0.105, 0.95),
    control_rim: Color::srgba(0.72, 0.56, 0.32, 0.48),
    ghost_rim: Color::srgba(0.72, 0.56, 0.32, 0.20),
    ghost_hot: Color::srgba(0.340, 0.240, 0.120, 0.56),
    hover: tokens::HOVER,
    close_hot: Color::srgba(0.320, 0.220, 0.110, 0.78),
    track_off: tokens::TRACK_OFF,
    skeleton: tokens::SKELETON,
    sheen: [
        [
            Color::srgba(1.0, 0.90, 0.66, 0.18),
            Color::srgba(0.86, 0.62, 0.28, 0.05),
            Color::srgba(0.07, 0.04, 0.01, 0.26),
        ],
        [
            Color::srgba(1.0, 0.88, 0.66, 0.10),
            Color::srgba(0.70, 0.50, 0.26, 0.03),
            Color::srgba(0.05, 0.03, 0.01, 0.20),
        ],
        [
            Color::srgba(1.0, 0.88, 0.66, 0.035),
            Color::NONE,
            Color::srgba(0.04, 0.02, 0.0, 0.05),
        ],
    ],
    sheen_dead: Color::srgba(0.74, 0.62, 0.44, 0.04),
    pulse: [
        [
            Color::srgb(0.66, 0.46, 0.18),
            Color::srgb(1.0, 0.92, 0.68),
            Color::srgba(0.96, 0.74, 0.34, 0.50),
        ],
        [
            Color::srgba(0.380, 0.270, 0.140, 0.94),
            Color::srgb(0.98, 0.84, 0.54),
            Color::srgba(0.90, 0.66, 0.30, 0.42),
        ],
        [
            Color::srgba(0.400, 0.280, 0.140, 0.72),
            Color::srgba(0.98, 0.82, 0.50, 0.85),
            Color::srgba(0.90, 0.66, 0.30, 0.36),
        ],
        [
            Color::srgba(0.560, 0.380, 0.160, 0.92),
            Color::srgb(1.0, 0.90, 0.64),
            Color::srgba(0.94, 0.70, 0.32, 0.48),
        ],
    ],
    field: [
        Color::srgba(0.058, 0.040, 0.024, 0.66),
        Color::srgba(0.078, 0.054, 0.032, 0.80),
        Color::srgba(0.74, 0.60, 0.38, 0.36),
        Color::srgb(0.86, 0.80, 0.68),
    ],
    badge: [
        Color::srgba(0.300, 0.215, 0.125, 0.94),
        Color::srgba(0.170, 0.120, 0.070, 0.90),
        Color::srgba(0.105, 0.072, 0.042, 0.94),
    ],
    toast: Color::srgba(0.230, 0.165, 0.100, 0.94),
    glass: [
        Color::srgb(0.176, 0.124, 0.078),
        Color::srgb(0.106, 0.075, 0.048),
        Color::srgb(0.078, 0.054, 0.034),
    ],
    rim: [
        Color::srgba(0.92, 0.76, 0.46, 0.50),
        Color::srgba(0.68, 0.52, 0.30, 0.36),
        Color::srgba(0.46, 0.35, 0.21, 0.40),
    ],
    bar: [
        Color::srgba(0.16, 0.11, 0.07, 0.72),
        Color::srgb(0.56, 0.44, 0.27),
        Color::srgb(0.72, 0.58, 0.36),
        Color::srgb(0.80, 0.64, 0.38),
    ],
};

/// The blue hour: navy glass, steel blue and teal.
pub static DUSK: Look = Look {
    opaque: dusk::OPAQUE,
    mist: dusk::MIST,
    selected: dusk::SELECTED,
    border: dusk::BORDER,
    ink: dusk::INK,
    muted: dusk::MUTED,
    disabled: dusk::DISABLED,
    accent: dusk::ACCENT,
    ready: dusk::ACCENT,
    primary: dusk::PRIMARY,
    primary_rim: Color::srgba(0.48, 0.72, 0.86, 0.90),
    primary_hot: Color::srgba(0.70, 0.92, 1.0, 1.0),
    primary_edge: dusk::PRIMARY_EDGE,
    control: dusk::CONTROL,
    control_hot: Color::srgba(0.13, 0.23, 0.32, 0.95),
    control_rim: Color::srgba(0.46, 0.62, 0.74, 0.48),
    ghost_rim: Color::srgba(0.46, 0.64, 0.76, 0.18),
    ghost_hot: Color::srgba(0.14, 0.28, 0.38, 0.56),
    hover: dusk::HOVER,
    close_hot: Color::srgba(0.12, 0.24, 0.32, 0.78),
    track_off: dusk::TRACK_OFF,
    skeleton: dusk::SKELETON,
    sheen: [
        [
            Color::srgba(0.76, 0.92, 1.0, 0.16),
            Color::srgba(0.28, 0.56, 0.74, 0.05),
            Color::srgba(0.01, 0.04, 0.08, 0.24),
        ],
        [
            Color::srgba(0.72, 0.88, 0.98, 0.11),
            Color::srgba(0.32, 0.50, 0.64, 0.03),
            Color::srgba(0.01, 0.03, 0.06, 0.20),
        ],
        [
            Color::srgba(0.68, 0.86, 0.98, 0.035),
            Color::NONE,
            Color::srgba(0.0, 0.02, 0.04, 0.05),
        ],
    ],
    sheen_dead: Color::srgba(0.55, 0.65, 0.72, 0.04),
    pulse: [
        [
            Color::srgb(0.24, 0.56, 0.78),
            Color::srgb(0.76, 0.95, 1.0),
            Color::srgba(0.38, 0.84, 0.98, 0.52),
        ],
        [
            Color::srgba(0.16, 0.30, 0.42, 0.94),
            Color::srgb(0.62, 0.90, 0.96),
            Color::srgba(0.34, 0.78, 0.86, 0.42),
        ],
        [
            Color::srgba(0.18, 0.34, 0.44, 0.72),
            Color::srgba(0.58, 0.88, 0.96, 0.85),
            Color::srgba(0.34, 0.78, 0.88, 0.36),
        ],
        [
            Color::srgba(0.22, 0.52, 0.64, 0.92),
            Color::srgb(0.74, 0.96, 1.0),
            Color::srgba(0.30, 0.82, 0.90, 0.48),
        ],
    ],
    field: [
        Color::srgba(0.018, 0.038, 0.068, 0.60),
        Color::srgba(0.026, 0.054, 0.092, 0.74),
        Color::srgba(0.64, 0.70, 0.78, 0.34),
        Color::srgb(0.82, 0.85, 0.89),
    ],
    badge: [
        Color::srgba(0.14, 0.24, 0.34, 0.94),
        Color::srgba(0.06, 0.12, 0.19, 0.90),
        Color::srgba(0.03, 0.07, 0.12, 0.94),
    ],
    toast: Color::srgba(0.16, 0.20, 0.26, 0.94),
    glass: [
        Color::srgb(0.080, 0.130, 0.200),
        Color::srgb(0.035, 0.068, 0.115),
        Color::srgb(0.025, 0.050, 0.088),
    ],
    rim: [
        Color::srgba(0.86, 0.78, 0.62, 0.44),
        Color::srgba(0.58, 0.66, 0.76, 0.30),
        Color::srgba(0.46, 0.42, 0.34, 0.34),
    ],
    bar: [
        Color::srgba(0.08, 0.12, 0.18, 0.72),
        Color::srgb(0.42, 0.49, 0.60),
        Color::srgb(0.56, 0.64, 0.75),
        Color::srgb(0.58, 0.68, 0.82),
    ],
};

/// Ink on the tavern's parchment: a field to write in that lies on a sheet of
/// it. Whatever is not named here is the tavern's.
pub static PAPER: Look = Look {
    ink: Color::srgb(0.102, 0.055, 0.012),
    muted: Color::srgb(0.290, 0.195, 0.090),
    accent: Color::srgb(0.420, 0.245, 0.045),
    primary_edge: Color::srgb(0.420, 0.294, 0.094),
    selected: Color::srgba(0.36, 0.22, 0.06, 0.22),
    hover: Color::srgba(0.36, 0.22, 0.06, 0.14),
    field: [
        Color::srgba(1.0, 0.96, 0.82, 0.24),
        Color::srgba(1.0, 0.97, 0.86, 0.46),
        Color::srgba(0.36, 0.22, 0.06, 0.55),
        Color::srgb(0.102, 0.055, 0.012),
    ],
    ..TAVERN
};

/// Which family a kit draws in. The shell's unless a page says otherwise
/// ([`ShellMetrics::at_dusk`](crate::metrics::ShellMetrics::at_dusk)).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Hour {
    /// [`TAVERN`].
    #[default]
    Tavern,
    /// [`DUSK`].
    Dusk,
    /// [`PAPER`].
    Paper,
}

impl Hour {
    /// Its colours.
    #[must_use]
    pub fn look(self) -> &'static Look {
        match self {
            Self::Tavern => &TAVERN,
            Self::Dusk => &DUSK,
            Self::Paper => &PAPER,
        }
    }
}

/// The family a drawn thing keeps, for what colours it after its maker is
/// done: the light on a face, the ring round the control the keys are on.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Kept(pub Hour);

impl Kept {
    /// The colours of what wears it; the shell's where nothing does.
    #[must_use]
    pub fn look(kept: Option<&Self>) -> &'static Look {
        kept.copied().unwrap_or_default().0.look()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shell's every ground, rim and light is warm: more red than blue.
    /// Only what stands well keeps its teal.
    #[test]
    fn the_tavern_has_nothing_cool() {
        let look = &TAVERN;
        let plain = [
            look.opaque,
            look.mist,
            look.selected,
            look.border,
            look.ink,
            look.muted,
            look.accent,
            look.primary,
            look.primary_rim,
            look.primary_hot,
            look.primary_edge,
            look.control,
            look.control_hot,
            look.control_rim,
            look.ghost_rim,
            look.ghost_hot,
            look.close_hot,
            look.toast,
            look.sheen_dead,
        ];
        let rows = look
            .sheen
            .iter()
            .chain(&look.pulse)
            .flatten()
            .chain(&look.field);
        let rest = look
            .badge
            .iter()
            .chain(&look.glass)
            .chain(&look.rim)
            .chain(&look.bar);
        for c in plain.iter().chain(rows).chain(rest) {
            let s = c.to_srgba();
            assert!(s.red > s.blue || *c == Color::NONE, "{c:?}");
        }
    }

    /// Ink on the sheet of tables: 7 : 1 for what is written, 4.5 : 1 for the
    /// quiet word of an empty field and the ring round it, on the paper's
    /// darkest corner with nothing of the field's own wash.
    #[test]
    fn ink_reads_on_the_parchment() {
        let paper = Color::srgb(0.780, 0.700, 0.490).luminance();
        for (ink, floor) in [(PAPER.ink, 7.0), (PAPER.muted, 4.5), (PAPER.accent, 3.0)] {
            let ratio = (paper + 0.05) / (ink.luminance() + 0.05);
            assert!(ratio >= floor, "{ink:?}: {ratio}");
        }
    }
}
