//! Small shared-deck Planechase exercise. Planes never enter a constructed
//! library or the battlefield. No card index, printing or server registration.
//! CR 901.5, 901.8–9, 901.11, 901.15. See docs/planechase.md.

use crate::deckgen::Rng;

mod practice;
pub use practice::{Action, Creature, Pending, Table};
#[cfg(test)]
mod tests;

/// Planes available in the three-card demonstration.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plane {
    /// Dominaria.
    Krosa,
    /// Segovia.
    Hippodrome,
    /// Mirrodin.
    Panopticon,
}

impl Plane {
    /// No duplicate planes, no phenomena in this exercise.
    pub const SAMPLE: [Self; 3] = [Self::Krosa, Self::Hippodrome, Self::Panopticon];

    /// Name used to identify a plane independently of its illustration.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Krosa => "Krosa",
            Self::Hippodrome => "The Hippodrome",
            Self::Panopticon => "Panopticon",
        }
    }

    /// The continuous adjustment to every creature, including the other seat's.
    #[must_use]
    pub const fn modifier(self) -> (i16, i16) {
        match self {
            Self::Krosa => (2, 2),
            Self::Hippodrome => (-5, 0),
            Self::Panopticon => (0, 0),
        }
    }
}

/// Four blank faces, one chaos face and one planeswalk face (CR 901.3a).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    /// Nothing triggers on the sample planes.
    Blank,
    /// The current plane's chaos ability triggers.
    Chaos,
    /// A planeswalking ability triggers.
    Walk,
}

impl Face {
    const SIDES: [Self; 6] = [
        Self::Blank,
        Self::Blank,
        Self::Blank,
        Self::Blank,
        Self::Chaos,
        Self::Walk,
    ];
}

/// Only the face-up plane is public. Rotating preserves the order of the
/// remaining cards. A change happens at resolution, never at roll time.
struct Deck {
    order: [Plane; Plane::SAMPLE.len()],
    top: usize,
}

impl Deck {
    fn deal(rng: &mut Rng) -> Self {
        let mut order = Plane::SAMPLE;
        for i in (1..order.len()).rev() {
            order.swap(i, rng.below(i + 1));
        }
        Self { order, top: 0 }
    }

    fn current(&self) -> Plane {
        self.order[self.top]
    }

    fn walk(&mut self) {
        self.top = (self.top + 1) % self.order.len();
    }
}
