//! Where each thing of the season stands in a window, in its layout units.
//!
//! The painted home has a corner for the tree, and there it stands at its own
//! place in the picture. A small window shows the tavern's film alone, whose
//! lower edge is people from side to side: there some of the tree's branches
//! reach into the same corner from before the picture.

use crate::lobby::home::{Area, Fit, MASTER, View};

/// The whole tree with what lies under it, width to height.
pub const TREE: (f32, f32) = (663.0, 1381.0);

/// The branches in a small window, width to height.
pub const BRANCHES: (f32, f32) = (992.0, 897.0);

/// Where the painters stood it: the middle of the picture's lower edge in per
/// cent of the painting, and how large, against the master's own pixels. At
/// home its left branches reach past the painting's edge, and at the close
/// table the table's edge hides its foot.
const AT_HOME: ((f32, f32), f32) = ((6.17, 97.01), 1.0);
const FROM_CLOSE: ((f32, f32), f32) = ((1.0, 72.0), 0.9);

/// In a window that cuts the painting's sides off it stands further back in
/// the room, by the hearth: before it, it would stand in the way of a guest.
const FURTHER_BACK: ((f32, f32), f32) = ((19.5, 96.5), 0.57);
const NARROW: f32 = 1.56;

/// Where the countdown hangs in the painting, on the chimney breast: its
/// middle in per cent, and its height as a share of the painting's, small and
/// large. It covers no face and leaves the fire to be seen.
const HANGS: [((f32, f32), f32); 2] = [((23.2, 12.2), 0.13), ((21.2, 16.0), 0.28)];

/// Whose heads the wish keeps off in the painting, as shares of it: the two
/// who dance.
pub const DANCERS: Area = Area::of(0.384, 0.07, 0.489, 0.355);
/// And those at the bar.
pub const AT_THE_BAR: Area = Area::of(0.60, 0.152, 0.70, 0.24);

/// What is so warm in the painting that no snow comes there: the chimney with
/// its hearth and the table that is laid at home, and at the close table all
/// that stands on it. Whatever words stand on the painting lie there.
const HEARTH: Area = Area::of(4.0, 0.0, 19.5, 44.0);
const TABLE: Area = Area::of(10.0, 72.0, 90.0, 101.0);
const CLOSE_TABLE: Area = Area::of(8.0, 22.0, 92.0, 97.0);

/// Faces in the painted home, in per cent of it, and what the players hold: who
/// sits at the table with the cards, the two who dance, those at the bar, the
/// guest beside it, the one in the hood, and who plays the guitar.
const FACES: [Area; QUIET] = [
    Area::of(28.5, 29.0, 70.0, 64.0),
    Area::of(38.4, 5.0, 48.9, 22.0),
    Area::of(58.0, 12.0, 70.0, 25.0),
    Area::of(71.5, 19.0, 75.5, 27.5),
    Area::of(75.5, 28.0, 81.0, 50.0),
    Area::of(30.0, 12.0, 34.0, 21.0),
];

/// The faces of the two before the gate, in per cent of the painting behind
/// the sign-in.
const AT_THE_GATE: [Area; 2] = [
    Area::of(17.8, 24.5, 22.2, 33.5),
    Area::of(81.4, 24.0, 85.8, 33.5),
];

/// How many places a pane of snow can keep free of flakes.
pub const QUIET: usize = 6;

/// Where the faces at the sign-in are in a window this many times as wide as it
/// is high, in heights of it. The painting is 16 to 9 and covers the window
/// from its middle.
#[must_use]
pub fn faces(aspect: f32) -> [Area; 2] {
    let high = (aspect * 9.0 / 16.0).max(1.0);
    let x = |of: f32| aspect * 0.5 + (of / 100.0 - 0.5) * high * 16.0 / 9.0;
    let y = |of: f32| 0.5 + (of / 100.0 - 0.5) * high;
    AT_THE_GATE.map(|at| Area::of(x(at.x0), y(at.y0), x(at.x1), y(at.y1)))
}

/// A part of the window that is free of snow and of frost, and how far round
/// it there is less, in layout units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warm {
    /// What is quite free of it.
    pub area: Area,
    /// How far round it there is less.
    pub fades: f32,
}

/// How high the bank of snow at the sign-in's lower edge is in a window this
/// many times as wide as it is high, as a share of its height: as painted, but
/// in a very wide window no higher than this.
#[must_use]
pub fn bank(aspect: f32) -> f32 {
    (aspect * 349.0 / 2048.0).min(0.30)
}

/// The room a window gives the season.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// The window, in layout units.
    pub window: (f32, f32),
    /// The painted home, where the window is one it covers.
    pub fit: Option<Fit>,
    /// Which painting is seen.
    pub view: View,
    /// How far the line at the top reaches down.
    pub top: f32,
}

impl Room {
    /// Whether the window is higher than it is wide.
    fn upright(&self) -> bool {
        self.window.1 > self.window.0
    }

    /// How far the things in a picture move to the right in a window that
    /// cuts it at the sides: what stands in the painting's corner stands in
    /// the window's too.
    fn aside(&self) -> f32 {
        self.fit.map_or(0.0, |fit| (-fit.master.x0).max(0.0))
    }

    /// Whether only branches of it are there.
    #[must_use]
    pub const fn branches(&self) -> bool {
        self.fit.is_none()
    }

    /// Where the tree stands, or its branches. The open guest book lies over the whole table,
    /// and nothing of the room is seen there.
    #[must_use]
    pub fn tree(&self) -> Option<Area> {
        let (w, h) = self.window;
        let Some(fit) = self.fit else {
            let wide = w * if self.upright() { 0.62 } else { 0.34 };
            let high = wide * BRANCHES.1 / BRANCHES.0;
            return Some(Area::of(0.0, h - high, wide, h));
        };
        let narrow = w / h < NARROW;
        let (foot, scale) = match self.view {
            View::Home if narrow => FURTHER_BACK,
            View::Home => AT_HOME,
            View::Close => FROM_CLOSE,
            View::Book => return None,
        };
        let scale = scale * fit.master.height() / MASTER.1;
        let (wide, high) = (TREE.0 * scale, TREE.1 * scale);
        let (x, y) = fit.point(foot);
        let aside = if narrow { 0.0 } else { self.aside() };
        let left = x + aside - wide * 0.5;
        Some(Area::of(left, y - high, left + wide, y))
    }

    /// The countdown on the chimney breast, or lower where the top line would
    /// lie over it.
    fn hung(&self, fit: Fit, large: bool) -> Area {
        let (at, share) = HANGS[usize::from(large)];
        let half = fit.master.height() * share * 0.5;
        let (x, y) = fit.point(at);
        let y = y.max(self.top + half + 2.0);
        Area::of(x - half, y - half, x + half, y + half)
    }

    /// The countdown while it is small. Without the painted home it is a
    /// square under the top line on the right, or over the foot on the right
    /// where the panel fills the top.
    #[must_use]
    pub fn small(&self) -> Area {
        if let Some(fit) = self.fit {
            return self.hung(fit, false);
        }
        let (w, h) = self.window;
        let side = (h * 0.17).clamp(112.0, 200.0).min(w * 0.30);
        let gap = side * 0.16;
        let y = if self.upright() {
            h - side - gap - 44.0
        } else {
            self.top + gap * 0.5
        };
        let x = w - side - gap;
        Area::of(x, y, x + side, y + side)
    }

    /// The middle of what the panel of a small window leaves free, which is
    /// where the large countdown and the wish stand.
    fn middle(&self) -> (f32, f32) {
        let (w, h) = self.window;
        if self.upright() {
            (w * 0.5, h * 0.62)
        } else {
            (w * 0.70, self.top + (h - self.top) * 0.42)
        }
    }

    /// The countdown in the last minutes, and the year after them: a square
    /// again.
    #[must_use]
    pub fn large(&self) -> Area {
        if let Some(fit) = self.fit {
            return self.hung(fit, true);
        }
        let (w, h) = self.window;
        let (x, y) = self.middle();
        let side = if self.upright() {
            (w * 0.62).min(h * 0.44)
        } else {
            (w * 0.34).min(h * 0.60)
        };
        let y = y.max(self.top + side * 0.5 + 4.0);
        let half = side * 0.5;
        Area::of(x - half, y - half, x + half, y + half)
    }

    /// The countdown on its way from small to large, `t` from 0 to 1.
    #[must_use]
    pub fn between(&self, t: f32) -> Area {
        let (a, b) = (self.small(), self.large());
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Area::of(
            mix(a.x0, b.x0),
            mix(a.y0, b.y0),
            mix(a.x1, b.x1),
            mix(a.y1, b.y1),
        )
    }

    /// The wish for the new year: a band, and how high its letters are for a
    /// wish this many of them long. `wide` is the width of one letter as a
    /// share of its height. In the home it stands over the bar, above the heads
    /// there and beside those who dance, across from the year in the frame.
    #[must_use]
    pub fn wish(&self, letters: usize, wide: f32) -> (Area, f32) {
        let (w, h) = self.window;
        #[allow(clippy::cast_precision_loss)] // a few words
        let line = letters.max(1) as f32 * wide;
        if let Some(fit) = self.fit {
            let most = h * 0.10;
            let (x0, foot) = if self.view == View::Home {
                let (x0, _) = fit.point((DANCERS.x1 * 100.0, 0.0));
                (x0.max(w * 0.45), fit.point((0.0, AT_THE_BAR.y0 * 100.0)).1)
            } else {
                (w * 0.45, self.top + most * 1.6)
            };
            let x1 = w * 0.985;
            let size = ((x1 - x0) * 0.96 / line)
                .min(most)
                .min((foot - self.top) * 0.95)
                .clamp(20.0, 120.0);
            let y = f32::midpoint(self.top, foot) + size * 0.02;
            let half = (y - self.top).min(size * 0.7);
            return (Area::of(x0, y - half, x1, y + half), size);
        }
        // Beside the panel in a wide window, whose edge is at 45 % at most.
        let (x, y) = self.middle();
        let (x, half) = if self.upright() {
            (x, w * 0.48)
        } else {
            (w * 0.725, w * 0.255)
        };
        let size = (half * 1.9 / line).min(h * 0.12).clamp(16.0, 120.0);
        // Wide windows have the players' heads at their middle: over those.
        let y = if self.upright() { y } else { y - h * 0.09 };
        (Area::of(x - half, y - size, x + half, y + size), size)
    }

    /// What keeps the snow off in the tavern: the fire, the table with the words
    /// on it, and the candles of the tree. `None` while the guest book lies
    /// over it all.
    #[must_use]
    pub fn warm(&self) -> Option<[Option<Warm>; 3]> {
        let h = self.window.1;
        let on = |fit: Fit, area: Area, fades: f32| Warm {
            area: fit.area(area),
            fades: h * fades,
        };
        let tree = self.tree()?;
        let (w, high) = (tree.width(), tree.height());
        let tree = Warm {
            area: Area::of(
                tree.x0 + 0.25 * w,
                tree.y0,
                tree.x1 - 0.25 * w,
                tree.y1 - 0.10 * high,
            ),
            fades: h * 0.17,
        };
        let (hearth, table) = match self.view {
            View::Home => (Some(HEARTH), TABLE),
            View::Close | View::Book => (None, CLOSE_TABLE),
        };
        let hearth = self.fit.zip(hearth);
        Some([
            hearth.map(|(fit, area)| on(fit, area, 0.30)),
            self.fit.map(|fit| on(fit, table, 0.20)),
            Some(tree),
        ])
    }

    /// What no flake is before in the tavern, in layout units: faces, and what
    /// the players hold. Only the painted home is known so well; elsewhere no
    /// flake leaves the frost ([`Self::passing`]).
    pub fn quiet(&self) -> impl Iterator<Item = Area> + use<> {
        let fit = self.fit.filter(|_| self.view == View::Home);
        fit.into_iter()
            .flat_map(|fit| FACES.map(|area| fit.area(area)))
    }

    /// How many of the fine flakes pass before the middle of the room, against
    /// those before the frost.
    #[must_use]
    pub fn passing(&self) -> f32 {
        if self.fit.is_some() && self.view == View::Home {
            0.4
        } else {
            0.0
        }
    }

    /// How large the picture of the frost is, as a share of the window's
    /// height, and how far down the frost keeps off its upper edge: the home's
    /// beam lies over the frost there, and without the beam the words of the
    /// top line do.
    #[must_use]
    pub fn frost(&self) -> (f32, f32) {
        let (w, h) = self.window;
        let keeps_off = if self.fit.is_some() {
            0.0
        } else {
            self.top / h
        };
        ((0.5 * w / h).min(0.52), keeps_off)
    }

    /// The part of the window the fireworks have ([`Shell::at`]).
    ///
    /// [`Shell::at`]: super::show::Shell::at
    #[must_use]
    pub fn fireworks(&self) -> Area {
        let (w, h) = self.window;
        let foot = if self.fit.is_some() { 0.78 } else { 0.86 };
        Area::of(0.0, self.top, w, h * foot)
    }
}
