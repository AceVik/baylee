//! Dialog shared by the ranked desk and Play. The owner chooses eligible
//! actions, the fixed header and list geometry are independent of the result.
use super::{
    Kit, LobbyState, Phrase, Press, SharedPress, choice_grid, glyph, parts, surfaces, tokens,
    toolbar,
};
use crate::lobby::{List, Scrollable, Scrolled, orders};
use crate::shellkit::{
    focus::Stop,
    surfaces::{SheetHeader, SheetWidth},
};
use bevy::prelude::*;

#[derive(Clone, Copy)]
pub(crate) struct Dialog<'a> {
    /// A hard format constraint, never cleared by the user's filter reset.
    pub(crate) format: Option<&'a str>,
    pub(crate) close: Press,
    pub(crate) tiles: &'a [Entity],
    pub(crate) extra: &'a [Entity],
    /// Count of matching rows, including pages outside the current view.
    pub(crate) matches: usize,
    pub(crate) footer: &'a [Entity],
}

pub(crate) fn dialog(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    scrolled: &Scrolled,
    view: Dialog<'_>,
) {
    let lang = kit.lang();
    let count = parts::badge_with(
        commands,
        kit,
        glyph::LIBRARY,
        &view.matches.to_string(),
        tokens::ACCENT,
    );
    let header = SheetHeader::new(Phrase::PlayChangeDeck.text(lang))
        .beside(count)
        .close((view.close, Stop::new(orders::PICKER.name, "cancel")));
    let filters = toolbar(commands, kit, state, lang, view.format, true);
    let mut body = vec![filters];
    if !view.tiles.is_empty() {
        body.push(choice_grid(commands, kit, view.tiles));
    }
    body.extend_from_slice(view.extra);
    if view.matches == 0 {
        body.push(parts::marked_line(
            commands,
            kit,
            glyph::MAGNIFIER,
            Phrase::RoomEmptyResults.text(lang),
            kit.m.text,
            tokens::MUTED,
        ));
    }
    let surface = surfaces::sheet_box_filled(
        commands,
        kit,
        SheetWidth::Large,
        header,
        &body,
        view.footer,
        (
            Scrollable(List::DeckPicker),
            ScrollPosition(Vec2::new(0.0, scrolled.get(List::DeckPicker))),
        ),
        656.0,
    );
    let scrim = surfaces::sheet(commands, surface);
    commands.entity(scrim).insert(view.close);
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    commands.entity(root).add_child(scrim);
}
