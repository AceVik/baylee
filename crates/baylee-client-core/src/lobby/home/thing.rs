//! A thing on one of the two painted tables: a place of the home, or a kind
//! of game on Play's step. Light, words, slips and marks are the same for
//! both.

use super::places::{Carrier, Ellipse};
use super::step::Kind;
use super::{Area, Place, place_at};
use crate::i18n::Lang;

/// One of the three paintings.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum View {
    /// The tavern with the round table before it.
    #[default]
    Home,
    /// The table from close: Play's step.
    Close,
    /// The guest book from above, open.
    Book,
}

/// A thing on a table.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Thing {
    /// A way into the lobby.
    Place(Place),
    /// A kind of game.
    Kind(Kind),
}

impl Thing {
    /// Everything on both tables. What lies on one is a run of its own, each
    /// in its Tab order.
    pub const ALL: [Self; 9] = [
        Self::Place(Place::Play),
        Self::Place(Place::Ranked),
        Self::Place(Place::Adventure),
        Self::Place(Place::Profile),
        Self::Place(Place::Tower),
        Self::Place(Place::Tasks),
        Self::Kind(Kind::Table),
        Self::Kind(Kind::Draft),
        Self::Kind(Kind::House),
    ];

    /// Its place in [`Self::ALL`].
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Place(place) => place as usize,
            Self::Kind(kind) => Place::ALL.len() + kind as usize,
        }
    }

    /// The painting it lies in.
    #[must_use]
    pub const fn view(self) -> View {
        match self {
            Self::Place(_) => View::Home,
            Self::Kind(_) => View::Close,
        }
    }

    /// Its stop's name for the keys.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Place(place) => place.id(),
            Self::Kind(kind) => kind.id(),
        }
    }

    /// Its rectangles for the pointer.
    #[must_use]
    pub const fn boxes(self) -> &'static [Area] {
        match self {
            Self::Place(place) => place.boxes(),
            Self::Kind(kind) => kind.boxes(),
        }
    }

    /// Where the four marks of the focus stand, clockwise from the upper
    /// left.
    #[must_use]
    pub fn corners(self) -> [(f32, f32); 4] {
        let a = self.boxes()[0];
        [(a.x0, a.y0), (a.x1, a.y0), (a.x1, a.y1), (a.x0, a.y1)]
    }

    /// The light that falls on it while it is hot.
    #[must_use]
    pub const fn light(self) -> Ellipse {
        match self {
            Self::Place(place) => place.light(),
            Self::Kind(kind) => kind.light(),
        }
    }

    /// What its words stand on.
    #[must_use]
    pub const fn carriers(self) -> &'static [Carrier] {
        match self {
            Self::Place(place) => place.carriers(),
            Self::Kind(kind) => kind.carriers(),
        }
    }

    /// The middle of its slip of paper, if it has one.
    #[must_use]
    pub const fn slip(self) -> Option<(f32, f32)> {
        match self {
            Self::Place(place) => place.slip(),
            Self::Kind(kind) => Some(kind.slip()),
        }
    }

    /// What of this table lies at a point of the master, in per cent.
    #[must_use]
    pub fn at(view: View, point: (f32, f32)) -> Option<Self> {
        match view {
            View::Home => place_at(point).map(Self::Place),
            View::Close => Kind::ALL
                .into_iter()
                .find(|kind| kind.boxes().iter().any(|a| a.holds(point)))
                .map(Self::Kind),
            View::Book => None,
        }
    }

    /// Where a point of the master (per cent) is on it, from its middle, in
    /// halves of its size.
    #[must_use]
    pub fn on_it(self, point: (f32, f32)) -> (f32, f32) {
        match self {
            Self::Place(place) => place.on_it(point),
            Self::Kind(kind) => {
                let light = kind.light();
                (
                    (point.0 - light.x) / light.w * 2.0,
                    (point.1 - light.y) / light.h * 2.0,
                )
            }
        }
    }

    /// Its name on the plate, if it has one.
    #[must_use]
    pub fn name(self, lang: Lang) -> Option<&'static str> {
        match self {
            Self::Place(place) => place.name(lang),
            Self::Kind(kind) => Some(kind.name().text(lang)),
        }
    }
}
