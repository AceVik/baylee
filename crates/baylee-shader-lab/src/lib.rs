//! One shader at a time: what work it asks for, how long a card takes over
//! it, and whether a faster one still draws the same picture.
//!
//! The client's own `/perf` says what a frame costs and `/hide` what one kind
//! of drawing adds to it. Neither resolves a shader that takes a tenth of a
//! millisecond, and neither says anything about a screen nobody opened. Here
//! every shader stands alone on the card, drawn over and over until its cost
//! is far above the clock's grain, beside a second copy of the sources
//! (`docs/client/perf-client.md` §"One shader at a time").
//!
//! - [`compose`]: a shader as the renderer gets it, composed by Bevy.
//! - [`cost`]: the work it asks for, counted, which needs no graphics card
//!   and is what [`budget`] and its test hold.
//! - `scenes`: what each shader is shown: a size, its uniforms, pictures.
//! - `bench`: drawing and timing them.
//! - `compare`: how far two pictures are apart.
//! - `dice`: the dice of `baylee-dice` as scenes, and their gallery.
//! - `poster`: old and new beside each other, for people to judge.
//!
//! The last four need a graphics card and the feature `card`, which nothing
//! else turns on.

// Sizes, times and counts of pictures: far below where a float loses any.
#![allow(clippy::cast_precision_loss)]

#[cfg(feature = "card")]
pub mod bench;
pub mod budget;
#[cfg(feature = "card")]
pub mod compare;
pub mod compose;
pub mod cost;
#[cfg(feature = "card")]
pub mod dice;
#[cfg(feature = "card")]
pub mod poster;
#[cfg(feature = "card")]
pub mod scenes;
