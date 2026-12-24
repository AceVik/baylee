//! The six places on the table, by the numbers of
//! `art/baylee/lobby/places.json`: all of them per cent of the master.

use super::fit::Area;
use super::plane::Tilt;

/// A thing on the table that is a way into the lobby.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Place {
    /// The deck box: a game, at whatever table.
    Play,
    /// The shield: ranked duels.
    Ranked,
    /// The map: the Adventure.
    Adventure,
    /// The open guest book: the player's own page.
    Profile,
    /// The tower: the Tower run.
    Tower,
    /// The hourglass: the Daily and Weekly challenges.
    Tasks,
}

/// An ellipse of light: its middle, its full width (per cent of the master's
/// width) and its full height (per cent of its height).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ellipse {
    /// The middle's x.
    pub x: f32,
    /// The middle's y.
    pub y: f32,
    /// Full width.
    pub w: f32,
    /// Full height.
    pub h: f32,
}

impl Ellipse {
    pub(super) const fn of(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// The same light, this many times as large.
    #[must_use]
    pub fn grown(self, by: f32) -> Self {
        Self {
            w: self.w * by,
            h: self.h * by,
            ..self
        }
    }
}

/// What a carrier's words are made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Material {
    /// Raised polished letters on a brass plate.
    Brass,
    /// Ink on parchment.
    Ink,
}

/// What a carrier says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    /// The guest's letters in the drawn oval.
    Portrait,
    /// The place's name, and under Challenges how the tasks stand.
    Name,
    /// How many tables wait.
    Tables,
    /// The guest book's page: who, their rank, and one line of news.
    Who,
}

/// A plate, a label or a page that words are set on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Carrier {
    /// What it says.
    pub what: What,
    /// Its box, before it is tilted about its middle.
    pub area: Area,
    /// How it lies.
    pub tilt: Tilt,
    /// What the words are made of.
    pub material: Material,
    /// The type size at a master 1080 high.
    pub size: f32,
    /// The smallest type size; words that do not fit at it are a fault.
    pub least: f32,
}

/// The lantern's flame, which the words' brightness follows.
pub const FLAME: (f32, f32) = (61.6, 79.6);
/// The lantern's own light.
pub const LANTERN: Ellipse = Ellipse::of(61.6, 80.0, 9.0, 11.0);
/// The glow in the hourglass while a new task waits.
pub const SAND: Ellipse = Ellipse::of(77.0, 88.0, 6.0, 7.5);
/// The light over the deck box's cards that invites to a game.
pub const CARDS_BREATH: Ellipse = Ellipse::of(52.3, 76.5, 11.0, 13.5);
/// The tower's own light while it is open.
pub const TOWER_LIGHT: Ellipse = Ellipse::of(68.8, 80.5, 5.2, 15.0);
/// The oval drawn on the guest book's left page.
pub const PORTRAIT: Ellipse = Ellipse::of(44.55, 93.05, 2.25, 3.7);

/// An arrow key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// The left arrow.
    Left,
    /// The right arrow.
    Right,
    /// The up arrow.
    Up,
    /// The down arrow.
    Down,
}

/// Where an arrow leads from a place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Leads {
    /// To another place.
    To(Place),
    /// Up to the top line: its first tab, or its bell.
    Beam {
        /// Whether the bell takes the focus and not the first tab.
        bell: bool,
    },
    /// Nowhere.
    Nowhere,
}

const fn tilt(turn: f32, along_x: f32, along_y: f32) -> Tilt {
    Tilt {
        turn,
        along_x,
        along_y,
    }
}

const fn carrier(
    what: What,
    area: Area,
    tilt: Tilt,
    material: Material,
    size: f32,
    least: f32,
) -> Carrier {
    Carrier {
        what,
        area,
        tilt,
        material,
        size,
        least,
    }
}

/// The outermost corners of these rectangles, clockwise from the upper left.
pub(super) fn corners(boxes: &[Area]) -> [(f32, f32); 4] {
    let outermost = |corner: fn(&Area) -> (f32, f32), across: f32, down: f32| {
        let out = |a: &Area| {
            let (x, y) = corner(a);
            x * across + y * down
        };
        let far = boxes[1..]
            .iter()
            .fold(&boxes[0], |far, b| if out(b) > out(far) { b } else { far });
        corner(far)
    };
    [
        outermost(|a| (a.x0, a.y0), -1.0, -1.0),
        outermost(|a| (a.x1, a.y0), 1.0, -1.0),
        outermost(|a| (a.x1, a.y1), 1.0, 1.0),
        outermost(|a| (a.x0, a.y1), -1.0, 1.0),
    ]
}

impl Place {
    /// Every place, in the order the Tab key walks them.
    pub const ALL: [Self; 6] = [
        Self::Play,
        Self::Ranked,
        Self::Adventure,
        Self::Profile,
        Self::Tower,
        Self::Tasks,
    ];

    /// The places from the back of the table to the front, as they cover one
    /// another where their rectangles meet: the shield lies on the map, and
    /// the book in front of both.
    pub const BACK_TO_FRONT: [Self; 6] = [
        Self::Play,
        Self::Tower,
        Self::Tasks,
        Self::Adventure,
        Self::Ranked,
        Self::Profile,
    ];

    /// Its rectangles for the pointer, one or two.
    #[must_use]
    pub const fn boxes(self) -> &'static [Area] {
        match self {
            Self::Play => {
                const {
                    &[
                        Area::of(45.6, 74.2, 56.0, 87.0),
                        Area::of(56.0, 77.0, 66.4, 87.0),
                    ]
                }
            }
            Self::Ranked => const { &[Area::of(28.6, 77.9, 43.2, 90.4)] },
            Self::Adventure => const { &[Area::of(10.6, 82.4, 38.4, 100.0)] },
            Self::Profile => const { &[Area::of(39.4, 87.6, 62.9, 100.0)] },
            Self::Tower => {
                const {
                    &[
                        Area::of(66.4, 72.8, 71.2, 87.0),
                        Area::of(62.9, 87.0, 74.4, 93.6),
                    ]
                }
            }
            Self::Tasks => const { &[Area::of(74.4, 79.0, 87.6, 97.2)] },
        }
    }

    /// Where the four marks of the focus stand: at the outermost corners of
    /// its rectangles, clockwise from the upper left.
    #[must_use]
    pub fn corners(self) -> [(f32, f32); 4] {
        corners(self.boxes())
    }

    /// The light that falls on it while it is hot.
    #[must_use]
    pub const fn light(self) -> Ellipse {
        match self {
            Self::Play => Ellipse::of(53.0, 79.5, 25.0, 31.0),
            Self::Ranked => Ellipse::of(35.4, 83.8, 20.0, 25.0),
            Self::Adventure => Ellipse::of(23.5, 91.5, 29.0, 36.0),
            Self::Profile => Ellipse::of(51.0, 94.0, 26.0, 32.0),
            Self::Tower => Ellipse::of(68.9, 82.0, 9.0, 19.0),
            Self::Tasks => Ellipse::of(77.0, 88.0, 14.0, 17.5),
        }
    }

    /// The middle of its slip of paper. The guest book has none: its page
    /// says everything itself.
    #[must_use]
    pub const fn slip(self) -> Option<(f32, f32)> {
        match self {
            Self::Play => Some((61.0, 88.6)),
            Self::Ranked => Some((35.9, 88.2)),
            Self::Adventure => Some((30.0, 98.0)),
            Self::Profile => None,
            Self::Tower => Some((68.5, 95.4)),
            Self::Tasks => Some((83.0, 98.2)),
        }
    }

    /// What its words stand on.
    #[must_use]
    pub const fn carriers(self) -> &'static [Carrier] {
        use Material::{Brass, Ink};
        match self {
            Self::Play => {
                const {
                    &[
                        carrier(
                            What::Name,
                            Area::of(47.4, 82.5, 56.5, 86.2),
                            tilt(-3.2, 0.0, 0.0),
                            Brass,
                            38.0,
                            19.0,
                        ),
                        carrier(
                            What::Tables,
                            Area::of(63.9, 79.8, 66.1, 84.4),
                            tilt(-14.0, -12.0, 0.0),
                            Ink,
                            26.0,
                            15.0,
                        ),
                    ]
                }
            }
            Self::Ranked => {
                const {
                    &[carrier(
                        What::Name,
                        Area::of(31.6, 83.4, 41.0, 86.9),
                        tilt(-6.6, 0.0, 0.0),
                        Brass,
                        24.0,
                        13.5,
                    )]
                }
            }
            Self::Adventure => {
                const {
                    &[carrier(
                        What::Name,
                        Area::of(19.2, 91.3, 27.6, 95.0),
                        tilt(-23.6, 0.0, 0.0),
                        Ink,
                        23.0,
                        13.0,
                    )]
                }
            }
            Self::Profile => {
                const {
                    &[
                        carrier(
                            What::Portrait,
                            Area::of(43.75, 91.8, 45.35, 94.3),
                            tilt(-4.0, 0.0, 0.0),
                            Ink,
                            24.0,
                            11.0,
                        ),
                        carrier(
                            What::Who,
                            Area::of(50.9, 88.7, 59.3, 98.6),
                            tilt(-4.0, 17.0, 0.0),
                            Ink,
                            20.0,
                            12.5,
                        ),
                    ]
                }
            }
            Self::Tower => {
                const {
                    &[carrier(
                        What::Name,
                        Area::of(64.4, 87.8, 70.5, 90.9),
                        tilt(0.0, 0.0, 15.0),
                        Brass,
                        20.0,
                        13.0,
                    )]
                }
            }
            Self::Tasks => {
                const {
                    &[carrier(
                        What::Name,
                        Area::of(80.3, 90.9, 85.7, 96.0),
                        tilt(-14.0, 0.0, 0.0),
                        Ink,
                        21.0,
                        12.5,
                    )]
                }
            }
        }
    }

    /// Where an arrow leads on a table with everything on it.
    const fn beside(self, step: Step) -> Leads {
        use Leads::{Beam, Nowhere, To};
        use Step::{Down, Left, Right, Up};
        match (self, step) {
            (Self::Play, Left) | (Self::Adventure, Up) => To(Self::Ranked),
            (Self::Play, Right) | (Self::Tasks, Left | Up) => To(Self::Tower),
            (Self::Play | Self::Tower, Down) | (Self::Adventure, Right) => To(Self::Profile),
            (Self::Ranked, Left | Down) | (Self::Profile, Left) => To(Self::Adventure),
            (Self::Ranked, Right) | (Self::Profile, Up) | (Self::Tower, Left) => To(Self::Play),
            (Self::Profile | Self::Tower, Right) => To(Self::Tasks),
            (Self::Play | Self::Ranked, Up) => Beam { bell: false },
            (Self::Tower, Up) => Beam { bell: true },
            (Self::Adventure, Left | Down)
            | (Self::Profile, Down)
            | (Self::Tasks, Right | Down) => Nowhere,
        }
    }

    /// Where an arrow leads, stepping on over a place this table does not
    /// have.
    #[must_use]
    pub fn leads(self, step: Step, offered: impl Fn(Self) -> bool) -> Leads {
        let mut from = self;
        // Each step crosses one place, so the walk ends within as many.
        for _ in Self::ALL {
            match from.beside(step) {
                Leads::To(next) if !offered(next) => from = next,
                Leads::To(next) if next == self => return Leads::Nowhere,
                other => return other,
            }
        }
        Leads::Nowhere
    }
}
