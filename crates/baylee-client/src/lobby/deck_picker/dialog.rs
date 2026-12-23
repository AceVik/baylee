//! Dialog shared by the ranked desk, Play and a room's chairs. The owner
//! chooses eligible actions, the fixed header and list geometry are
//! independent of the result.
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
    pub(crate) title: &'a str,
    /// What the owner puts above the filters: how the choice is meant.
    pub(crate) lead: &'a [Entity],
    /// A filter only this owner has, among the common ones.
    pub(crate) filter: Option<Entity>,
    /// A hard format constraint, never cleared by the user's filter reset.
    pub(crate) format: Option<&'a str>,
    pub(crate) close: Press,
    pub(crate) tiles: &'a [Entity],
    pub(crate) extra: &'a [Entity],
    /// Count of matching rows, including pages outside the current view.
    pub(crate) matches: usize,
    pub(crate) footer: &'a [Entity],
}

/// Size the panel from the available collection, before applying search,
/// colour or legality filters. Typing must not move the search field.
fn panel_height(
    state: &LobbyState,
    format: Option<&str>,
    lead: bool,
    frame: crate::shellkit::Frame,
) -> f32 {
    use crate::shellkit::Frame;

    let candidates = state
        .lobby
        .decks()
        .iter()
        .filter(|deck| format.is_none_or(|lock| deck.format.eq_ignore_ascii_case(lock)))
        .take(5)
        .count();
    let house = format.is_none() && !state.lobby.library().house.is_empty();
    let columns = if matches!(frame, Frame::Wide | Frame::Vast) {
        2
    } else {
        1
    };
    // The room's: with its own rows above the decks it has the window's
    // height, whatever the shelf still brings.
    if lead {
        return 880.0;
    }
    match (house, candidates.div_ceil(columns)) {
        (false, 0 | 1) => 392.0,
        (false, 2) => 548.0,
        _ => 656.0,
    }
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
    let header = SheetHeader::new(view.title)
        .beside(count)
        .close((view.close, Stop::new(orders::PICKER.name, "cancel")));
    let filters = toolbar(commands, kit, state, lang, view.format, view.filter);
    let mut body = view.lead.to_vec();
    body.push(filters);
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
        panel_height(state, view.format, !view.lead.is_empty(), kit.m.frame),
    );
    let scrim = surfaces::sheet(commands, surface);
    commands.entity(scrim).insert(view.close);
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    commands.entity(root).add_child(scrim);
}
