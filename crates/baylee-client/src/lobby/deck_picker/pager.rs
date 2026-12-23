//! Turning the pages of a list of decks too long for one: the house offers
//! some hundred preconstructed decks, and each tile has a picture.
use super::{DeckPickerPress, Kit, Phrase, Press, parts, tokens};
use crate::lobby::orders;
use crate::shellkit::controls;
use bevy::prelude::*;

/// Previous and next around "2 / 9"; `None` where everything is on one page.
/// Both keep their place at either end, off.
pub(crate) fn pager(
    commands: &mut Commands,
    kit: Kit,
    page: usize,
    pages: usize,
) -> Option<Entity> {
    if pages < 2 {
        return None;
    }
    let lang = kit.lang();
    let row = parts::row(commands, kit, false);
    let turn = |commands: &mut Commands, glyph, words: Phrase, to: Option<usize>, item| {
        let button = parts::icon_button(
            commands,
            kit,
            glyph,
            Press::DeckPicker(DeckPickerPress::Page(to.unwrap_or(page))),
        );
        if to.is_none() {
            commands.entity(button).insert(controls::Disabled);
        }
        controls::attach_tooltip(commands, button, kit, words.text(lang));
        orders::item(commands, button, &orders::PICKER, "pages", item);
        button
    };
    let back = turn(
        commands,
        '\u{f053}',
        Phrase::ChallengePrevious,
        page.checked_sub(1),
        0,
    );
    let at = parts::line(
        commands,
        kit,
        &format!("{} / {pages}", page + 1),
        kit.m.small,
        tokens::INK,
    );
    let next = turn(
        commands,
        '\u{f054}',
        Phrase::ChallengeNext,
        Some(page + 1).filter(|&next| next < pages),
        1,
    );
    commands.entity(row).add_children(&[back, at, next]);
    Some(row)
}
