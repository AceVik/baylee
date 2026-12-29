//! *All* of a fanned pile, for a finger: what a mouse does with Shift.
//!
//! A pile of twelve tokens is opened to pick some of them. The question it
//! answers often wants every one, and a finger has no Shift to say so.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;
use crate::ui_button::{Clicks, UiButton};

/// The button, with the pile it takes.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct WholePile(ObjectId);

/// The open pile the standing question may take whole, and how many it is.
pub(super) fn pile(duel: &Duel) -> Option<(ObjectId, usize)> {
    let asked = duel
        .interaction
        .as_ref()
        .is_some_and(|i| i.is_mine() && i.legal_actions().is_none());
    let fan = duel.permanent_fan.as_ref().filter(|_| asked)?;
    let whole = fan.whole(duel.board.as_ref()?, fan.anchor())?;
    (whole.len() > 1).then(|| (fan.anchor(), whole.len()))
}

pub(super) fn button(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    controls: Controls,
    (anchor, count): (ObjectId, usize),
) -> Entity {
    let words = Phrase::WholePile.fill(lang, &[&count.to_string()]);
    let button = controls.answer(commands, fonts, &words, Weight::Secondary, None);
    commands
        .entity(button)
        .insert((WholePile(anchor), UiButton));
    button
}

/// Takes the whole pile into the answer, or out of it again.
pub fn take_the_whole_pile(mut presses: Clicks<WholePile>, mut duel: ResMut<Duel>) {
    for WholePile(anchor) in presses.read() {
        if pile(&duel).is_some_and(|(standing, _)| standing == anchor) {
            crate::input::activate(&mut duel, anchor, true);
        }
    }
}
