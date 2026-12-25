//! Fitting the picture to the window.

/// The master picture's size in its own pixels.
pub const MASTER: (f32, f32) = (2720.0, 1536.0);

/// How far a wing's outer edge lies from the master's, and how wide a wing
/// is, in the master's pixels: the left one covers −432 to 140, the right one
/// 2580 to 3152.
pub const WING: (f32, f32) = (432.0, 572.0);

/// Where the film runs in the master, per cent: the original painting, which
/// the extension left untouched.
pub const FILM: Area = Area::of(14.0, 0.0, 86.0, 72.0);

/// The smallest window the home is drawn in.
const LEAST: (f32, f32) = (1180.0, 680.0);

/// A rectangle by its two corners, in per cent of the master or in pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Area {
    /// Left.
    pub x0: f32,
    /// Top.
    pub y0: f32,
    /// Right.
    pub x1: f32,
    /// Bottom.
    pub y1: f32,
}

impl Area {
    /// The rectangle between two corners.
    #[must_use]
    pub const fn of(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { x0, y0, x1, y1 }
    }

    /// Whether a point lies in it.
    #[must_use]
    pub fn holds(&self, (x, y): (f32, f32)) -> bool {
        (self.x0..=self.x1).contains(&x) && (self.y0..=self.y1).contains(&y)
    }

    /// Its width.
    #[must_use]
    pub fn width(&self) -> f32 {
        self.x1 - self.x0
    }

    /// Its height.
    #[must_use]
    pub fn height(&self) -> f32 {
        self.y1 - self.y0
    }

    /// Its middle.
    #[must_use]
    pub fn centre(&self) -> (f32, f32) {
        (
            f32::midpoint(self.x0, self.x1),
            f32::midpoint(self.y0, self.y1),
        )
    }
}

/// How the picture lies in one window. Lengths are in the units the interface
/// is laid out in, which a small desktop window shrinks as a whole.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fit {
    /// Where the whole master lies; its sides stand outside a narrow window.
    pub master: Area,
    /// The window's own size.
    pub window: (f32, f32),
    /// Every length on the picture is this many times its length at a master
    /// 1080 high.
    pub u: f32,
    /// The top line's height.
    pub beam: f32,
}

impl Fit {
    /// The picture in this window, or `None` where the window keeps the
    /// lobby of panels: narrower than 4:3, or under 1180 × 680.
    ///
    /// `window` is the window in logical pixels, which decides; `space` is
    /// the same window in layout units, which everything is measured in.
    #[must_use]
    pub fn of(window: (f32, f32), space: (f32, f32)) -> Option<Self> {
        let ((w, h), (sw, sh)) = (window, space);
        let real = [w, h, sw, sh].iter().all(|v| v.is_finite() && *v > 0.0);
        // Half a pixel of grace: 4:3 is not a round number in every unit.
        if !real || w < LEAST.0 || h < LEAST.1 || w * 3.0 + 0.5 < h * 4.0 {
            return None;
        }
        let across = sh * 16.0 / 9.0;
        let left = (sw - across) * 0.5;
        Some(Self {
            master: Area::of(left, 0.0, left + across, sh),
            window: space,
            u: sh / 1080.0,
            beam: beam(sw, sh),
        })
    }

    /// Whether the window shows more than the master, so that the wings do
    /// too.
    #[must_use]
    pub fn wide(&self) -> bool {
        self.master.x0 > 0.5
    }

    /// A point of the master, in layout units.
    #[must_use]
    pub fn point(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (
            self.master.x0 + self.master.width() * x / 100.0,
            self.master.y0 + self.master.height() * y / 100.0,
        )
    }

    /// A rectangle of the master, in layout units.
    #[must_use]
    pub fn area(&self, a: Area) -> Area {
        let (x0, y0) = self.point((a.x0, a.y0));
        let (x1, y1) = self.point((a.x1, a.y1));
        Area::of(x0, y0, x1, y1)
    }

    /// A rectangle of the window, back in per cent of the master.
    #[must_use]
    pub fn on_the_master(&self, a: Area) -> Area {
        let x = |v: f32| (v - self.master.x0) / self.master.width() * 100.0;
        let y = |v: f32| (v - self.master.y0) / self.master.height() * 100.0;
        Area::of(x(a.x0), y(a.y0), x(a.x1), y(a.y1))
    }

    /// A type size at a master 1080 high, as this window starts it: small
    /// windows keep the size of one 778 high.
    #[must_use]
    pub fn size(&self, at_full: f32, least: f32) -> f32 {
        least.max(at_full * self.u.max(0.72))
    }
}

/// The top line's height: it grows with the root of the width, and never
/// reaches the highest head in the picture.
fn beam(w: f32, h: f32) -> f32 {
    (52.0 * (w / 1920.0).sqrt())
        .max(44.0)
        .round()
        .min((0.062 * h).floor())
}
