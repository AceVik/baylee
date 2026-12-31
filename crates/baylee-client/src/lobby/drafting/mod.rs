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
pub(super) use desk::Slot;
pub(super) use live::{back, keep_time, know_the_match, update};
pub(crate) use page::{clock, over_the_builder};
pub(super) use page::{draw, strip, waits};
pub(crate) use prints::{Area, Beside, Pinned};

use bevy::prelude::*;

pub(super) use pack::cell;

pub(super) fn held_card(
    state: &super::LobbyState,
    slot: Slot,
) -> Option<baylee_client_core::PoolCard> {
    pack::data(state, *state.draft.picking()?.pack.get(slot.index)?)
}

pub(super) fn print(c: &mut Commands, node: Entity, url: String) {
    c.entity(node).insert(prints::Print(url));
    prints::at_once(c, node);
}

/// The pod, card and title a press still refers to, even after a refresh.
pub(super) fn offered(state: &super::LobbyState, slot: Slot) -> Option<(String, u32, String)> {
    let desk = &state.draft;
    if !desk.visible(state) || desk.pool_up() {
        return None;
    }
    let table = desk.data.current.as_ref()?;
    let view = desk.picking()?;
    let card = *view.pack.get(slot.index)?;
    ((view.round, view.pick) == (slot.round, slot.pick))
        .then(|| (table.room.id.clone(), card.get(), pack::title(state, card)))
}

pub(super) fn pick(
    state: &super::LobbyState,
    slot: Slot,
) -> Result<Vec<super::Press>, super::Phrase> {
    let desk = &state.draft;
    if desk.line_down() {
        return Err(super::Phrase::DraftNoConnection);
    }
    if desk.sending() {
        return Err(super::Phrase::DraftSending);
    }
    // Take selects an unselected card. Only Confirm then sends a pick.
    let mut presses = Vec::new();
    if desk.card != Some(slot.index) {
        presses.push(super::Press::Draft(Action::Take(slot)));
    }
    presses.push(super::Press::Draft(Action::Confirm));
    Ok(presses)
}

pub(super) fn install(app: &mut App) {
    keys::install(app);
    prints::install(app);
    app.add_systems(Update, pod::friends_need_the_chat);
}
