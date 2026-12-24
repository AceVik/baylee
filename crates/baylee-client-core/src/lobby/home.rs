//! The lobby's home: a painted table whose objects are the lobby.
//!
//! Everything about it that is not a pixel: which windows it covers, where
//! the picture lies in them, where the six places and their words are, which
//! light falls on them, and where a key goes from one to the next. The
//! numbers are per cent of the master picture (`art/baylee/lobby/places.json`
//! holds the same ones, and a test keeps the two equal).

pub mod book;
mod fit;
mod flame;
mod motion;
mod outline;
mod places;
mod plane;
mod says;
pub mod step;
mod stir;
mod thing;

pub use fit::{Area, FILM, Fit, MASTER, WING};
pub use flame::Flame;
pub use motion::{Curve, Pull, Spring, Tween, flicker};
pub use outline::{STRIP, place_at};
pub use places::{
    CARDS_BREATH, Carrier, Ellipse, FLAME, LANTERN, Leads, Material, PORTRAIT, Place, SAND, Step,
    TOWER_LIGHT, What,
};
pub use plane::{Plane, Tilt, size_that_fits};
pub use says::{League, Left, News, Page, Says, Stand, Tasks, Why};
pub use stir::{ATLAS, Layer, Look, Pose, ROOM, Stir, Touch, wave};
pub use thing::{Thing, View};

#[cfg(test)]
mod tests;
