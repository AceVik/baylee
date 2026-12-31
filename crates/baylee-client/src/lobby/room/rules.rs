//! What a room holds a deck to, on the screen: its line in the rules, and the
//! list for those at the table. The host's choice is `table_rules`.
//!
//! The gateway decides who may see what (`docs/protocol/bans.md` §"Ban
//! lists"): an own list has no name to someone not at the table, and a
//! running game shows the version it froze.

#[allow(clippy::wildcard_imports)] // the room's own vocabulary
use super::*;
use crate::shellkit::surfaces::{self, SheetWidth};
use baylee_client_core::deckcheck::format_name;
use baylee_client_core::lobby::tablerules;

/// The lists those at the table can read: the one for all, or one a format,
/// each with what its button says.
fn readable(state: &LobbyState, game: &GameSummary) -> Vec<(Option<usize>, String)> {
    let lang = state.lobby.lang();
    let read = Phrase::RoomRulesRead.text(lang);
    let rules = game.rules.all();
    let one = game.rules.list.is_some()
        || (rules.formats.is_empty() && rules.bans == baylee_cardtext::BansFrom::List);
    if one {
        return vec![(None, read.to_string())];
    }
    let mut found: Vec<(Option<usize>, String)> = Vec::new();
    for (at, format) in rules.formats.iter().enumerate() {
        let (baylee_cardtext::BansFrom::List, list) = rules.bans_of(&format.format) else {
            continue;
        };
        let said = match list.and_then(|list| list.name.as_deref()) {
            Some(name) => format!("{read} \u{b7} {name}"),
            None => read.to_string(),
        };
        if !found.iter().any(|(_, other)| *other == said) {
            found.push((Some(at), said));
        }
    }
    found
}

/// The rail's part: the line, and what the reader may do about it.
pub(super) fn draw(
    commands: &mut Commands,
    rail: Entity,
    state: &LobbyState,
    kit: Kit,
    index: usize,
    game: &GameSummary,
) {
    let lang = state.lobby.lang();
    let said = super::super::parts::glyph_line(
        commands,
        kit,
        '\u{f05e}',
        &tablerules::bans_line(lang, &game.rules.all()),
        tokens::MUTED,
    );
    commands.entity(rail).add_child(said);
    if let Some(list) = game.rules.list.as_ref().filter(|list| list.frozen)
        && let Some(version) = list.version
    {
        let frozen = Phrase::RoomRulesFrozen.fill(lang, &[&version.to_string()]);
        let frozen = super::super::parts::line(commands, kit, &frozen, kit.m.small, tokens::MUTED);
        commands.entity(rail).add_child(frozen);
    }
    // Said once for the table: it holds for every deck of the format, and at
    // each of them it would hide the decks that have something against them.
    let partly = game
        .seats
        .iter()
        .filter_map(|seat| seat.deck_warning.as_ref())
        .any(|warning| warning.catalog_missing);
    if partly {
        let said = super::super::parts::glyph_line(
            commands,
            kit,
            '\u{f059}',
            Phrase::RoomRulesPartly.text(lang),
            tokens::MUTED,
        );
        commands.entity(said).insert((
            bevy::picking::hover::PickingInteraction::default(),
            Pickable::default(),
        ));
        controls::attach_tooltip(commands, said, kit, Phrase::RoomDeckNoCatalog.text(lang));
        commands.entity(rail).add_child(said);
    }
    let waiting = game.state == "waiting";
    // A party's wire carries no table rules: its decks are read by the setup.
    if game.yours && waiting && !super::super::lan::at_a_party(state) {
        let choose = controls::button(
            commands,
            kit,
            Phrase::RulesOpen.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Room(RoomPress::OpenLists),
        );
        commands.entity(rail).add_child(choose);
    }
    if !game.seats.iter().any(|seat| seat.you) {
        return;
    }
    for (at, said) in readable(state, game) {
        let read = controls::button(
            commands,
            kit,
            &said,
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Room(RoomPress::ReadList(index, at)),
        );
        commands.entity(rail).add_child(read);
    }
}

/// The table's list and its cards, for those at the table.
pub(super) fn sheet(commands: &mut Commands, root: Entity, state: &LobbyState, kit: Kit) {
    let Some(list) = state.lobby.room_list() else {
        return;
    };
    let lang = state.lobby.lang();
    let name = if list.row.builtin {
        format_name(&list.row.format, lang).to_string()
    } else {
        list.row.name.clone()
    };
    let mut body = vec![super::super::parts::line(
        commands,
        kit,
        &name,
        kit.m.text,
        tokens::INK,
    )];
    if list.entries.is_empty() {
        body.push(super::super::parts::line(
            commands,
            kit,
            Phrase::ListEmpty.text(lang),
            kit.m.small,
            tokens::MUTED,
        ));
    }
    for entry in &list.entries {
        let word = match entry.status {
            baylee_cardtext::ListStatus::Banned => Phrase::ListStatusBanned,
            baylee_cardtext::ListStatus::Restricted => Phrase::ListStatusRestricted,
            baylee_cardtext::ListStatus::BannedAsCommander => Phrase::ListStatusBannedAsCommander,
        };
        let said = format!("{} · {}", entry.name, word.text(lang));
        body.push(super::super::parts::line(
            commands,
            kit,
            &said,
            kit.m.small,
            tokens::INK,
        ));
    }
    let close = controls::button(
        commands,
        kit,
        Phrase::ShellClose.text(lang),
        Weight::Primary,
        Live::Yes,
        None,
        Press::Room(RoomPress::CloseList),
    );
    let surface = surfaces::sheet_box_listed(
        commands,
        kit,
        SheetWidth::Small,
        Phrase::RoomListTitle.text(lang),
        &body,
        &[close],
        super::super::Scrollable(List::Check),
    );
    let scrim = surfaces::sheet(commands, surface);
    commands
        .entity(scrim)
        .insert(Press::Room(RoomPress::CloseList));
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    commands.entity(root).add_child(scrim);
}
