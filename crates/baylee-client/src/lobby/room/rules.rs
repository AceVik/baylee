//! What a room holds a deck to, on the screen: its line in the rules, the
//! host's choice, and the list for those at the table.
//!
//! The gateway decides who may see what (`docs/protocol.md` §"Ban lists"): an
//! own list has no name to someone not at the table, and a running game
//! shows the version it froze.

#[allow(clippy::wildcard_imports)] // the room's own vocabulary
use super::*;
use crate::shellkit::surfaces::{self, SheetWidth};
use baylee_cardtext::HiddenViolation;
use baylee_client_core::deckcheck::format_name;

/// The room's line about its list, as this reader may see it.
pub(super) fn line_of(state: &LobbyState, game: &GameSummary) -> String {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    match &game.rules.list {
        None => Phrase::RoomRulesNoList.text(lang).to_string(),
        Some(list) => lobby.table_list_name(list).map_or_else(
            || Phrase::RoomRulesOwnList.text(lang).to_string(),
            |name| Phrase::RoomRulesList.fill(lang, &[&name]),
        ),
    }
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
        &line_of(state, game),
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
    let waiting = game.state == "waiting";
    // Lists live on a gateway, so an offline room offers none.
    if game.yours && waiting && state.can_use_banlists() {
        let choose = controls::button(
            commands,
            kit,
            Phrase::RoomRulesChoose.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Room(RoomPress::OpenLists),
        );
        commands.entity(rail).add_child(choose);
    }
    let here = game.seats.iter().any(|seat| seat.you);
    if here && game.rules.list.is_some() {
        let read = controls::button(
            commands,
            kit,
            Phrase::RoomRulesRead.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Room(RoomPress::ReadList(index)),
        );
        commands.entity(rail).add_child(read);
    }
}

fn hidden_reason(reason: HiddenViolation) -> Phrase {
    match reason {
        HiddenViolation::Banned => Phrase::BadgeBanned,
        HiddenViolation::Restricted => Phrase::BadgeRestricted,
        HiddenViolation::NotLegal => Phrase::BadgeNotLegal,
        HiddenViolation::TooManyCopies => Phrase::BadgeTooMany,
        HiddenViolation::OutsideIdentity => Phrase::BadgeOffColour,
        HiddenViolation::Leader => Phrase::BadgeNoLeader,
        HiddenViolation::RoomList => Phrase::RoomOffList,
    }
}

/// The seats keep their compact warning marks. The full reasons follow
/// the grid in the room's scroll area, readable without hovering or picking
/// somebody else's deck. Never infer card names from a local namesake.
pub(super) fn warnings(
    commands: &mut Commands,
    seats: Entity,
    state: &LobbyState,
    kit: Kit,
    game: &GameSummary,
) {
    if !(game.yours || game.seated()) {
        return;
    }
    let lobby = &state.lobby;
    let lang = kit.lang();
    let list = game
        .rules
        .list
        .as_ref()
        .and_then(|l| lobby.table_list_name(l));
    for seat in &game.seats {
        let Some(report) = &seat.deck_warning else {
            continue;
        };
        let panel = super::panel(commands, seats, kit, tokens::GOLD);
        let format = format_name(&report.format, lang);
        let number = Phrase::SeatNumbered.fill(lang, &[&seat.seat.saturating_add(1).to_string()]);
        let mut caption = if seat.deck.is_empty() {
            format!("{number} · {format}")
        } else {
            format!("{number} · {} · {format}", seat.deck)
        };
        if !report.problems.is_empty() || !report.hidden.is_empty() {
            caption.push_str(" · ");
            caption.push_str(Phrase::DeckTileIllegal.text(lang));
        }
        let heading = parts::marked_line(
            commands,
            kit,
            parts::WARNING,
            &caption,
            kit.m.text,
            tokens::GOLD,
        );
        commands.entity(panel).add_child(heading);
        let mut lines = lobby.problem_lines(
            &report.problems,
            &report.format,
            list.as_deref()
                .unwrap_or_else(|| Phrase::CheckList.text(lang)),
        );
        if !report.hidden.is_empty() {
            let reasons = report
                .hidden
                .iter()
                .map(|&reason| hidden_reason(reason).text(lang))
                .collect::<Vec<_>>()
                .join(" · ");
            lines.push(Phrase::RoomDeckPrivate.fill(lang, &[&reasons]));
        }
        if report.catalog_missing {
            lines.push(Phrase::RoomDeckNoCatalog.text(lang).into());
        } else if report.unchecked {
            lines.push(Phrase::RoomDeckUnchecked.text(lang).into());
        }
        let text = parts::line(commands, kit, &lines.join("\n"), kit.m.small, tokens::INK);
        commands.entity(panel).add_child(text);
    }
}

/// The host's choice: no list, an official one, or one of their own.
pub(super) fn chooser(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    index: usize,
) {
    let lang = state.lobby.lang();
    let deck = state.lobby.builder();
    let mut body = Vec::new();
    let none = controls::chip(
        commands,
        kit,
        Phrase::ListNone.text(lang),
        state.lobby.games()[index].rules.list.is_none(),
        None,
        false,
        Press::Room(RoomPress::ChooseList(index, None)),
    );
    body.push(none);
    for (at, row) in deck.lists().iter().enumerate() {
        let chip = controls::chip(
            commands,
            kit,
            &deck.list_name(row, lang),
            false,
            None,
            false,
            Press::Room(RoomPress::ChooseList(index, Some(at))),
        );
        body.push(chip);
    }
    let close = controls::button(
        commands,
        kit,
        Phrase::ShellClose.text(lang),
        Weight::Primary,
        Live::Yes,
        None,
        Press::Room(RoomPress::CloseLists),
    );
    // What stands on them, and what changed.
    let bans = super::super::bans::link(commands, kit, ());
    // Twenty-odd lists stand taller than a window, a player's own last.
    let surface = surfaces::sheet_box_listed(
        commands,
        kit,
        SheetWidth::Small,
        Phrase::RoomListTitle.text(lang),
        &body,
        &[bans, close],
        super::super::Scrollable(List::Check),
    );
    let scrim = surfaces::sheet(commands, surface);
    commands
        .entity(scrim)
        .insert(Press::Room(RoomPress::CloseLists));
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    commands.entity(root).add_child(scrim);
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
