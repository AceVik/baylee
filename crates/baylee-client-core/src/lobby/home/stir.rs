//! How the things on the round table move: each has one state, which follows
//! the pointer from frame to frame and never starts anew.
//!
//! A thing rises, leans, shines and sinks by the same few numbers its light
//! is read from, so nothing of it can fall out of step with the rest. The
//! client asks once a frame for [`Stir::look`] and draws that.

use super::motion::{Pull, Spring, fade};
use super::{MASTER, Place, Stand};

/// How the springs pull: attention that comes and goes, a press that goes
/// down and up again, and the lean after the pointer.
const COMES: Pull = Pull::of(26.0, 0.82);
const GOES: Pull = Pull::of(18.0, 1.0);
const DOWN: Pull = Pull::of(60.0, 1.0);
const UP: Pull = Pull::of(30.0, 0.45);
const FOLLOWS: Pull = Pull::of(14.0, 0.9);
/// An hourglass let go swings about its foot.
const SWINGS: Pull = Pull::of(10.0, 0.22);

/// How much of the attention the keys get: they lift a thing less, and it
/// shines less.
const KEYS: f32 = 0.7;
/// How long a press stays down at least, so that a quick tap or a key is
/// seen, in seconds.
const TAP: f32 = 0.09;
/// Seconds: a light, an outline and the stand's own strength change in this,
/// what is new comes and goes in this, and a fan of cards leaves in this.
const SOFT: f32 = 0.12;
const NEWS: f32 = 0.6;
const LEAVES: f32 = 0.18;
const RETURNS: f32 = 0.3;
/// The refusal: two swings of this many of the master's pixels, in seconds.
const NUDGE: f32 = 3.0;
const NUDGED: f32 = 0.18;
/// The light that runs over a thing as the pointer arrives, in seconds.
const SWEEP: f32 = 0.5;
/// The wave that runs through the map.
const RIPPLE: f32 = 0.45;
/// How high the wave through the map is, in the master's pixels.
const RIPPLES: f32 = 4.0;
/// Up to here in its attention a thing gives over from the painting to its
/// own layer.
const TAKES_OVER: f32 = 0.08;
/// The slip of paper waits this long under the pointer.
const SLIP_WAIT: f32 = 0.35;

/// A cut-out of the painting.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Layer {
    /// The map with its compass and its seal.
    Map,
    /// The open guest book.
    Book,
    /// The deck box with its plate.
    Box,
    /// The fan of cards alone, which rises out of the box.
    Cards,
    /// The tower on its plinth.
    Tower,
    /// The hourglass, without its label.
    Hourglass,
    /// The shield with its band.
    Shield,
}

/// A rectangle in the master's pixels: left, top, width, height.
type Box4 = (f32, f32, f32, f32);

impl Layer {
    /// From the back of the table to the front.
    pub const ALL: [Self; 7] = [
        Self::Map,
        Self::Book,
        Self::Box,
        Self::Cards,
        Self::Tower,
        Self::Hourglass,
        Self::Shield,
    ];

    /// The place it belongs to.
    #[must_use]
    pub const fn place(self) -> Place {
        match self {
            Self::Map => Place::Adventure,
            Self::Book => Place::Profile,
            Self::Box | Self::Cards => Place::Play,
            Self::Tower => Place::Tower,
            Self::Hourglass => Place::Tasks,
            Self::Shield => Place::Ranked,
        }
    }

    /// Where it lies in the master.
    #[must_use]
    pub const fn area(self) -> Box4 {
        match self {
            Self::Map => (280.0, 1250.0, 780.0, 286.0),
            Self::Book => (1040.0, 1330.0, 900.0, 206.0),
            Self::Box => (1180.0, 1080.0, 440.0, 340.0),
            Self::Cards => (1257.0, 1114.0, 238.0, 119.0),
            Self::Tower => (1700.0, 1100.0, 340.0, 390.0),
            Self::Hourglass => (1990.0, 1190.0, 180.0, 330.0),
            Self::Shield => (720.0, 1130.0, 500.0, 400.0),
        }
    }

    /// Where its shape stands in the atlas of shapes, with [`ROOM`] on every
    /// side of it.
    #[must_use]
    pub const fn in_the_atlas(self) -> (f32, f32) {
        match self {
            Self::Map => (948.0, 0.0),
            Self::Book => (0.0, 0.0),
            Self::Box => (548.0, 336.0),
            Self::Cards => (1036.0, 776.0),
            Self::Tower => (1036.0, 336.0),
            Self::Hourglass => (1424.0, 336.0),
            Self::Shield => (0.0, 336.0),
        }
    }

    /// Its name in `art/baylee/lobby/table/layers.json`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Map => "map",
            Self::Book => "book",
            Self::Box => "box",
            Self::Cards => "cards",
            Self::Tower => "tower",
            Self::Hourglass => "hourglass",
            Self::Shield => "shield",
        }
    }

    /// The point it moves about: where it touches the table.
    #[must_use]
    pub const fn foot(self) -> (f32, f32) {
        let (x, y, w, h) = self.area();
        match self {
            // Its lower middle, which stays in the box.
            Self::Cards => (x + w * 0.5, y + h),
            _ => (x + w * 0.5, y + h * 0.82),
        }
    }

    /// How far it rises under the pointer.
    const fn rise(self) -> f32 {
        match self {
            Self::Shield => 14.0,
            Self::Box => 0.0,
            Self::Cards => 16.0,
            Self::Map => 4.0,
            Self::Book => 3.0,
            Self::Tower => 5.0,
            Self::Hourglass => 8.0,
        }
    }

    /// How much of the lean it has: stone and a book lie flat, and the
    /// hourglass has a swing of its own.
    const fn leans(self) -> f32 {
        match self {
            Self::Shield | Self::Map => 1.0,
            _ => 0.0,
        }
    }

    /// The part of it that shines, in the master's pixels: its middle and
    /// its two radii.
    #[must_use]
    pub const fn metal(self) -> Box4 {
        match self {
            // The compass.
            Self::Map => (805.0, 1440.0, 90.0, 74.0),
            Self::Book => (1390.0, 1450.0, 330.0, 130.0),
            Self::Box => (1420.0, 1296.0, 170.0, 60.0),
            Self::Cards => (1376.0, 1165.0, 0.0, 0.0),
            // The plaque.
            Self::Tower => (1835.0, 1373.0, 110.0, 60.0),
            Self::Hourglass => (2080.0, 1355.0, 100.0, 180.0),
            Self::Shield => (962.0, 1287.0, 230.0, 120.0),
        }
    }
}

/// The room round every shape in the atlas.
pub const ROOM: f32 = 24.0;
/// The atlas's size.
pub const ATLAS: (f32, f32) = (1776.0, 952.0);

/// What touches a thing in this frame.
#[allow(clippy::struct_excessive_bools)] // each is a fact of its own
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Touch {
    /// Where on it the pointer is, from its middle, in halves of its size.
    pub pointed: Option<(f32, f32)>,
    /// Whether the keys are on it.
    pub keyed: bool,
    /// Whether the pointer is on something else: the keys then keep their
    /// outline, and the light is the pointer's.
    pub elsewhere: bool,
    /// Whether it is held down.
    pub down: bool,
    /// Whether a press does something.
    pub answers: bool,
    /// How it stands.
    pub stand: Stand,
    /// Whether it has something new to show.
    pub fresh: bool,
    /// Whether it may show that by its light alone, and not by moving.
    pub quiet: bool,
}

impl Touch {
    /// Nothing touches it.
    pub const NONE: Self = Self {
        pointed: None,
        keyed: false,
        elsewhere: false,
        down: false,
        answers: true,
        stand: Stand::Open,
        fresh: false,
        quiet: false,
    };
}

/// How a thing is moved: a matrix about its foot, and a shift.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose {
    /// The point it moves about, in the master's pixels.
    pub foot: (f32, f32),
    /// The matrix, by rows.
    pub rows: [[f32; 2]; 2],
    /// The shift, in the master's pixels.
    pub shift: (f32, f32),
}

impl Pose {
    /// Where a point of the painting has gone, both in the master's pixels.
    #[must_use]
    pub fn point(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let [[xx, xy], [yx, yy]] = self.rows;
        let (dx, dy) = (x - self.foot.0, y - self.foot.1);
        (
            self.foot.0 + self.shift.0 + xx * dx + xy * dy,
            self.foot.1 + self.shift.1 + yx * dx + yy * dy,
        )
    }

    /// The matrix that leads back, by rows.
    #[must_use]
    pub fn back(&self) -> [[f32; 2]; 2] {
        let [[xx, xy], [yx, yy]] = self.rows;
        let all = xx * yy - xy * yx;
        [[yy / all, -xy / all], [-yx / all, xx / all]]
    }
}

/// How a layer looks in this frame.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    /// Where it has moved.
    pub pose: Pose,
    /// How much of the painting it takes the place of: nothing at rest.
    pub over: f32,
    /// How much of it is there at all.
    pub there: f32,
    /// How far its shadow lies from it, in the master's pixels, how soft it
    /// is (0 to 1), and how dark.
    pub shadow: (f32, f32),
    /// How soft that shadow is, 0 to 1.
    pub soft: f32,
    /// How dark it is.
    pub dark: f32,
    /// Where the light that runs over it is, in shares of its width, and how
    /// strong.
    pub runs: (f32, f32),
    /// The same for the light that stands where the pointer is.
    pub stands: (f32, f32),
    /// How grey it is, 0 to 1.
    pub grey: f32,
    /// How much of the keys' line round it is there.
    pub outline: f32,
    /// How far the wave through it has run, 0 to 1, and how high it is; see
    /// [`wave`].
    pub ripple: (f32, f32),
    /// How much of its news it shows by itself.
    pub fresh: f32,
}

/// One thing on the table, as it moves.
#[allow(clippy::struct_excessive_bools)] // each is a fact of its own
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stir {
    attention: Spring,
    press: Spring,
    lean: (Spring, Spring),
    /// The hourglass's turn, in degrees.
    swing: Spring,
    /// Whether the pointer has it, and how much of that is there.
    pointed: bool,
    by_pointer: f32,
    /// How long the pointer has had it.
    shone: f32,
    /// How much of the stand's strength its light has, and whether it can be
    /// entered, both on their way.
    strength: f32,
    able: f32,
    outline: f32,
    fresh: f32,
    /// How long a tap stays down yet.
    hold: f32,
    down: bool,
    /// How long ago it refused.
    refused: Option<f32>,
    /// How far its cards have left it.
    leaving: bool,
    left: f32,
    /// How long it has been hot without a break.
    hot: f32,
    still: bool,
    quiet: bool,
}

impl Default for Stir {
    fn default() -> Self {
        Self {
            attention: Spring::at(0.0),
            press: Spring::at(0.0),
            lean: (Spring::at(0.0), Spring::at(0.0)),
            swing: Spring::at(0.0),
            pointed: false,
            by_pointer: 0.0,
            shone: 0.0,
            strength: 1.0,
            able: 1.0,
            outline: 0.0,
            fresh: 0.0,
            hold: 0.0,
            down: false,
            refused: None,
            leaving: false,
            left: 0.0,
            hot: 0.0,
            still: false,
            quiet: false,
        }
    }
}

/// 0 up to `from`, 1 from `to`, and soft at both ends.
fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far the wave lifts what lies at `along` a layer's width: one hump that
/// runs in from before its left edge and out past its right one. The shader
/// has the same (`table.wesl`).
#[must_use]
pub fn wave((run, high): (f32, f32), along: f32) -> f32 {
    let off = (along - between(-0.5, 1.5, run)) / 0.16;
    high * (-off * off).exp()
}

fn between(from: f32, to: f32, along: f32) -> f32 {
    from + (to - from) * along
}

impl Stir {
    /// A key pressed it: it goes down and comes up again by itself.
    pub const fn tap(&mut self) {
        self.hold = TAP;
    }

    /// It was pressed and cannot be entered.
    pub const fn refuse(&mut self) {
        self.refused = Some(0.0);
    }

    /// Its page opens: what it holds comes along, until it is seen again.
    pub const fn leave(&mut self, gone: bool) {
        self.leaving = gone;
    }

    /// Lets time pass, with what touches it now. `still` moves nothing and
    /// lets only light fade.
    pub fn pass(&mut self, touch: &Touch, still: bool, seconds: f32) {
        self.still = still;
        self.quiet = still || touch.quiet;
        let had = std::mem::replace(&mut self.pointed, touch.pointed.is_some());
        if touch.down && !self.down {
            self.hold = TAP;
        }
        self.down = touch.down;
        let hot = self.pointed || touch.keyed && !touch.elsewhere;
        let cold = self.attention.now() < 0.02;
        self.hot = if hot { self.hot + seconds } else { 0.0 };

        // What nobody sees yet may stand where it is wanted at once.
        let (strength, able) = (touch.stand.strength(), f32::from(u8::from(touch.answers)));
        if cold && self.press.now().abs() < 0.02 {
            (self.strength, self.able) = (strength, able);
        }
        fade(&mut self.strength, strength, seconds, SOFT);
        fade(&mut self.able, able, seconds, SOFT);

        let to = match (touch.pointed.is_some(), hot) {
            (true, _) => 1.0,
            (false, true) => KEYS,
            (false, false) => 0.0,
        };
        self.attention.send(to);
        let pressed = (touch.down || self.hold > 0.0) && touch.answers;
        self.press.send(f32::from(u8::from(pressed)));
        self.hold = (self.hold - seconds).max(0.0);
        if still {
            let mut light = self.attention.now();
            fade(&mut light, to, seconds, SOFT);
            self.attention = Spring::at(light);
            self.press.arrive();
            self.swing = Spring::at(0.0);
        } else {
            self.attention.pass(seconds, if hot { COMES } else { GOES });
            self.press.pass(seconds, if pressed { DOWN } else { UP });
        }

        if let Some((x, y)) = touch.pointed {
            self.lean.0.send(x.clamp(-1.0, 1.0));
            self.lean.1.send(y.clamp(-1.0, 1.0));
            if cold {
                self.lean.0.arrive();
                self.lean.1.arrive();
            }
            if !had && self.by_pointer <= 0.0 {
                self.shone = 0.0;
            }
        }
        self.shone += seconds;
        fade(
            &mut self.by_pointer,
            f32::from(u8::from(self.pointed)),
            seconds,
            SOFT,
        );
        self.lean.0.pass(seconds, FOLLOWS);
        self.lean.1.pass(seconds, FOLLOWS);
        if !still {
            let (to, pull) = if self.pointed {
                let far = if pressed { 5.0 } else { 2.5 };
                (far * self.lean.0.goal() * able, FOLLOWS)
            } else {
                (0.0, SWINGS)
            };
            self.swing.send(to);
            self.swing.pass(seconds, pull);
        }

        fade(
            &mut self.outline,
            f32::from(u8::from(touch.keyed)),
            seconds,
            SOFT,
        );
        fade(
            &mut self.fresh,
            f32::from(u8::from(touch.fresh)),
            seconds,
            NEWS,
        );
        self.refused = self
            .refused
            .map(|age| age + seconds)
            .filter(|age| *age < NUDGED);
        fade(
            &mut self.left,
            f32::from(u8::from(self.leaving && !still)),
            seconds,
            if self.leaving { LEAVES } else { RETURNS },
        );
    }

    /// How much the pointer or the keys have it, 0 to 1 and at times a trace
    /// more.
    #[must_use]
    pub const fn attention(&self) -> f32 {
        self.attention.now()
    }

    /// How far it is held down, 0 to 1 and at times a trace less or more.
    #[must_use]
    pub const fn press(&self) -> f32 {
        self.press.now()
    }

    /// How much of the keys' line round it is there.
    #[must_use]
    pub const fn outline(&self) -> f32 {
        self.outline
    }

    /// How bright its light is, 0 to 1.
    #[must_use]
    pub fn light(&self) -> f32 {
        (self.attention.now() * self.strength).clamp(0.0, 1.0)
    }

    /// How wide its light is, in shares of its full width: a little closer
    /// while it is held down, and close about what is merely new.
    #[must_use]
    pub fn spread(&self) -> f32 {
        let near = between(1.0, 0.65, self.news());
        near * (1.0 - 0.14 * self.press.now())
    }

    /// How much of its news it shows, while nobody looks at it.
    #[must_use]
    pub fn news(&self) -> f32 {
        self.fresh * (1.0 - self.attention.now()).clamp(0.0, 1.0)
    }

    /// Whether its news moves it: a breath in its light, a gleam, cards that
    /// peek. Else its light stands still.
    #[must_use]
    pub const fn breathes(&self) -> bool {
        !self.quiet
    }

    /// The part of its news that is a movement.
    fn astir(&self) -> f32 {
        if self.quiet { 0.0 } else { self.news() }
    }

    /// Whether its slip of paper is wanted: after a while under the pointer,
    /// and at once with the keys.
    #[must_use]
    pub fn wants_its_slip(&self) -> bool {
        self.hot > 0.0 && (self.still || !self.pointed || self.hot >= SLIP_WAIT)
    }

    /// Whether nothing of it moves, and nothing will without a touch.
    #[must_use]
    pub fn at_rest(&self) -> bool {
        self.attention.done() && self.press.done() && self.swing.done() && self.refused.is_none()
    }

    /// How a layer of it looks now.
    #[must_use]
    pub fn look(&self, layer: Layer) -> Look {
        let (a, p) = (self.attention.now(), self.press.now());
        let up = a * self.able;
        let nudge = self.refused.filter(|_| !self.still).map_or(0.0, |age| {
            let along = age / NUDGED;
            NUDGE * (std::f32::consts::TAU * 2.0 * along).sin() * (1.0 - along)
        });
        let turn = if layer == Layer::Hourglass {
            self.swing.now()
        } else {
            0.0
        };
        let moved = [
            smooth(0.0, TAKES_OVER, a),
            smooth(0.0, TAKES_OVER, p.abs()),
            smooth(0.0, 0.2, turn.abs()),
            smooth(0.0, 0.5, nudge.abs()),
            if self.quiet {
                0.0
            } else {
                smooth(0.0, 1.0, self.fresh)
            },
            smooth(0.0, 1.0, self.outline),
            smooth(0.0, TAKES_OVER, self.left),
        ];
        let rise = if self.still {
            // Pressed is the one movement left.
            -1.5 * p
        } else {
            self.risen(layer, up, p)
        };
        let pose = self.pose(layer, up, turn, (nudge, -rise));
        let lifted = rise.max(0.0);
        let (run, along) = (self.shone / SWEEP, 0.5 + 0.35 * self.lean.0.now());
        let shine = if self.still {
            0.0
        } else {
            up * self.by_pointer
        };
        Look {
            pose,
            over: moved.into_iter().fold(0.0, f32::max),
            there: if layer == Layer::Cards {
                1.0 - self.left
            } else {
                1.0
            },
            shadow: (4.0 + 0.45 * lifted, 3.0 + 0.25 * lifted),
            soft: (0.55 * lifted / 8.0).clamp(0.0, 1.0),
            dark: if self.still {
                0.0
            } else {
                between(0.42 * up, 0.5, p.clamp(0.0, 1.0))
            },
            // The band's light is out once it has crossed: it stays at the far
            // edge then, or a thing at rest would be told a new place for
            // nothing every frame, and drawn anew for it.
            runs: (
                between(-0.25, 1.25, run.min(1.0)),
                shine * (1.0 - smooth(0.85, 1.0, run)),
            ),
            stands: (along, shine * smooth(0.6, 1.2, run)),
            grey: 0.55 * a.clamp(0.0, 1.0) * (1.0 - self.able),
            outline: self.outline,
            ripple: if layer == Layer::Map {
                ((self.shone / RIPPLE).min(1.0), RIPPLES * shine)
            } else {
                (0.0, 0.0)
            },
            fresh: self.astir(),
        }
    }

    /// How high a layer stands over its place, in the master's pixels.
    fn risen(&self, layer: Layer, up: f32, p: f32) -> f32 {
        let peek = if layer == Layer::Cards {
            5.0 * self.astir()
        } else {
            0.0
        };
        let high = layer.rise() * up + peek;
        let pressed = between(high, -3.0, p);
        if layer == Layer::Cards {
            between(pressed, 34.0, self.left)
        } else {
            pressed
        }
    }

    fn pose(&self, layer: Layer, up: f32, swing: f32, shift: (f32, f32)) -> Pose {
        let p = if self.still { 0.0 } else { self.press.now() };
        let lean = if self.still {
            0.0
        } else {
            layer.leans() * self.lean.0.now() * up * self.by_pointer
        };
        let (wide, high) = match layer {
            Layer::Cards => {
                let open = if self.still { 0.0 } else { up.max(self.left) };
                (1.0 + 0.07 * open, 1.0 + 0.07 * open)
            }
            _ if self.still => (1.0, 1.0),
            _ => (1.0, 1.0 - 0.015 * up * layer.leans() - 0.025 * p),
        };
        // It gives way to the side the pointer is on: what stands above the
        // foot goes over to it, and that side sinks.
        let along = -0.015 * lean;
        let (sin, cos) = (0.6 * lean + swing).to_radians().sin_cos();
        // turn · shear along x · stretch
        let rows = [
            [cos * wide, (cos * along - sin) * high],
            [sin * wide, (sin * along + cos) * high],
        ];
        Pose {
            foot: layer.foot(),
            rows,
            shift,
        }
    }
}

impl Place {
    /// The layer its words lie on.
    #[must_use]
    pub const fn layer(self) -> Layer {
        match self {
            Self::Play => Layer::Box,
            Self::Ranked => Layer::Shield,
            Self::Adventure => Layer::Map,
            Self::Profile => Layer::Book,
            Self::Tower => Layer::Tower,
            Self::Tasks => Layer::Hourglass,
        }
    }

    /// Where a point of the master (per cent) is on it, from its middle, in
    /// halves of its size.
    #[must_use]
    pub fn on_it(self, (x, y): (f32, f32)) -> (f32, f32) {
        let (left, top, wide, high) = self.layer().area();
        (
            (x / 100.0 * MASTER.0 - left) / wide * 2.0 - 1.0,
            (y / 100.0 * MASTER.1 - top) / high * 2.0 - 1.0,
        )
    }
}

#[cfg(test)]
mod tests;
