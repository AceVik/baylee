//! A small dice set: any [`Shape`] in any [`Look`] with any [`Marks`], and
//! one throw that ends on a given result.
//!
//! Nothing here decides a result. Whoever throws brings it along (an engine's
//! event, a derived first roll, a developer's button), and the throw is
//! computed backwards from it: the die lies on the felt with that result up
//! at the end, and everything before leads there. So a throw has no random
//! source and no clock of its own; the same numbers give the same throw on
//! every machine.
//!
//! - [`solid`]: a shape as its face planes, and the corners and edges those
//!   planes make.
//! - [`skin`]: the one mesh builder: flat faces, rounded edges and corners.
//! - [`marks`]: what is written on a face, where, and which way up; how a
//!   result is shown to a reader.
//! - [`atlas`] and [`field`]: the marks as signed distances, baked one at a
//!   time out of two fonts.
//! - [`throw`]: flight, bounces, rolling over edges and the last rock; the
//!   coin's own flip.
//! - [`group`]: many dice thrown together: which are shown, and where they
//!   come to lie.
//! - [`look`]: the materials, resin and crystal, as numbers, and everything
//!   the shader is told ([`look::Finish`]).
//!
//! With the feature `bevy`, `render` has the mesh, the material and the
//! shader (`dice.wesl`) that draws all of it.
//!
//! Lengths are in radii: a finished die's farthest corner is 1 from its
//! middle. Up is +Y, the reader sits at +Z.

// Counts of pixels, steps and faces: far below where a float loses any.
#![allow(clippy::cast_precision_loss)]

pub mod atlas;
pub mod field;
pub mod group;
pub mod look;
pub mod marks;
#[cfg(feature = "bevy")]
pub mod render;
pub mod skin;
pub mod solid;
pub mod throw;

pub use look::Look;
pub use marks::Marks;
pub use solid::{Shape, Solid};
