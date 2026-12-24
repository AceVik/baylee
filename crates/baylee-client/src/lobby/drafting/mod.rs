//! The booster draft: its door, the pod, the packs, the deck and the rounds.
//!
//! A draft stays private to one signed-in gateway session. A reply is owned
//! by its request, so late results can never reach a different pod.
//!
//! [`desk`] holds what the page knows, [`act`] answers what is pressed and
//! [`live`] what comes back; the other modules draw one screen each.
mod act;
mod bits;
mod build;
mod desk;
mod door;
mod fan;
#[cfg(any(test, feature = "dev-control"))]
pub(crate) mod fixture;
mod http;
mod kept;
mod keys;
mod live;
mod pack;
mod page;
mod pod;
mod pool;
mod prints;
mod rounds;
#[cfg(test)]
mod tests;

pub(crate) use act::Action;
pub(super) use act::put_away;
pub(super) use act::{answer, escape, join_invited, password_entered};
pub(super) use build::{press as build_press, standing as builds};
pub(crate) use desk::Ask;
pub(super) use desk::Desk;
pub(super) use live::{back, keep_time, know_the_match, update};
pub(crate) use page::{clock, over_the_builder};
pub(super) use page::{draw, strip, waits};
pub(crate) use prints::{Area, Beside, Pinned};

use bevy::prelude::*;

pub(super) fn install(app: &mut App) {
    keys::install(app);
    prints::install(app);
    app.add_systems(Update, pod::friends_need_the_chat);
}
