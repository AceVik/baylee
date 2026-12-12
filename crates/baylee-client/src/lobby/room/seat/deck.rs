//! Per-seat deck choice, format checks and the shared deck picker.
#[allow(clippy::wildcard_imports)]
use super::*;

#[allow(clippy::too_many_lines)] // One deck and its format and list status.
pub(super) fn summary(
    commands: &mut Commands,
    line: Entity,
    chair: Chair,
    walk: &mut impl FnMut(&mut Commands, Entity),
) {
    let Chair {
        state,
        kit,
        seat,
        index,
        ..
    } = chair;
    let game = &state.lobby.games()[index];
    let lang = kit.lang();
    let limit = if chair.compact { 12 } else { 19 };
    // The host also chooses the deck for local and hosted model chairs.
    let deck_line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                min_height: if chair.compact {
                    Val::Auto
                } else {
                    px_fixed(kit.m.hit)
                },
                column_gap: kit.m.px(8.0),
                flex_grow: 1.0,
                flex_basis: px(0),
                flex_shrink: 1.0,
                flex_wrap: FlexWrap::Wrap,
                row_gap: kit.m.px(6.),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mine = can_pick_deck(game, seat, state.offline.is_some());
    if mine {
        let label = if seat.deck.is_empty() {
            Phrase::RoomPickDeck.text(lang).to_string()
        } else {
            display_name(&seat.deck, limit)
        };
        let pick = crate::lobby::parts::menu_button_open(
            commands,
            kit,
            &label,
            Weight::Secondary,
            state.room_deck_seat == Some(seat.seat),
            Press::Room(RoomPress::RoomDeckPicker(seat.seat)),
        );
        walk(commands, pick);
        if label != seat.deck && !seat.deck.is_empty() {
            controls::attach_tooltip(commands, pick, kit, &seat.deck);
        }
        commands.entity(deck_line).add_child(pick);
    } else {
        let text = display_name(&seat.deck, limit);
        let deck = parts::glyph_line(
            commands,
            kit,
            '\u{f5fd}',
            if seat.deck.is_empty() {
                Phrase::RoomNoDeck.text(lang)
            } else {
                &text
            },
            if seat.deck.is_empty() {
                tokens::MUTED
            } else {
                tokens::INK
            },
        );
        if text != seat.deck {
            commands.entity(deck).insert((
                Pickable::default(),
                crate::lobby::hint::HoverHint(seat.deck.clone()),
            ));
        }
        commands.entity(deck_line).add_child(deck);
    }
    // Fits or not: the seat's deck against the table's (S-4, heuristic 5):
    // the host's format, or every deck at a mixed table.
    let table_format = client_core::lobby::play::table_format(game);
    if seat.off_list {
        let chip = crate::lobby::parts::badge_with(
            commands,
            kit,
            crate::lobby::parts::WARNING,
            Phrase::RoomOffList.text(lang),
            tokens::GOLD,
        );
        commands.entity(deck_line).add_child(chip);
    } else if !seat.deck.is_empty()
        && !seat.format.is_empty()
        && let Some(theirs) = table_format
        && theirs != client_core::lobby::play::DUEL
    {
        let chip = if client_core::lobby::play::fits(theirs, &seat.format) && chair.compact {
            let check =
                parts::glyph_line(commands, kit, crate::hud::glyph::CHECK, "", tokens::ACCENT);
            commands.entity(check).insert((
                Pickable::default(),
                crate::lobby::hint::HoverHint(Phrase::RoomFits.text(lang).to_string()),
            ));
            check
        } else if client_core::lobby::play::fits(theirs, &seat.format) {
            crate::lobby::parts::badge(commands, kit, Phrase::RoomFits.text(lang), tokens::ACCENT)
        } else {
            crate::lobby::parts::badge_with(
                commands,
                kit,
                crate::lobby::parts::WARNING,
                &Phrase::RoomOtherFormat.fill(
                    lang,
                    &[&client_core::lobby::shelf::format_label(lang, theirs)],
                ),
                tokens::GOLD,
            )
        };
        commands.entity(deck_line).add_child(chip);
    }
    commands.entity(line).add_child(deck_line);
}

#[allow(clippy::too_many_lines)]
pub(super) fn picker(
    commands: &mut Commands,
    card: Entity,
    chair: Chair,
    walk: &mut impl FnMut(&mut Commands, Entity),
) {
    let Chair {
        state,
        kit,
        seat,
        index,
        ..
    } = chair;
    let lobby = &state.lobby;
    let game = &lobby.games()[index];
    let lang = kit.lang();
    if state.room_deck_seat != Some(seat.seat)
        || !can_pick_deck(game, seat, state.offline.is_some())
    {
        return;
    }
    let table_format = client_core::lobby::play::table_format(game);
    let picker_box = super::super::section(commands, kit, tokens::GOLD);
    let bar = crate::lobby::deck_picker::toolbar(commands, kit, state, lang, None, true);
    commands.entity(picker_box).add_child(bar);
    let grid = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                display: Display::Grid,
                grid_template_columns: vec![RepeatedGridTrack::minmax(
                    GridTrackRepetition::AutoFill,
                    MinTrackSizingFunction::Px(kit.m.scaled(240.0)),
                    MaxTrackSizingFunction::Fraction(1.0),
                )],
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mut shown = crate::lobby::deck_picker::filter_and_sort(
        lobby.decks(),
        lobby.staged_delete(),
        None,
        lobby.field(Field::DeckSearch),
        &state.deck_picker,
    );
    let filter = table_format.filter(|&t| t != client_core::lobby::play::DUEL && t != "mixed");
    // Keep incompatible choices available, with the most relevant decks first.
    if let Some(fmt) = filter {
        shown.sort_by_key(|&i| {
            let deck = &lobby.decks()[i];
            (
                !deck.blocked.is_empty(),
                !client_core::lobby::play::fits(fmt, &deck.format),
            )
        });
    }
    if let Some(fmt) = filter
        && state.matching_decks
    {
        shown.retain(|&i| client_core::lobby::play::fits(fmt, &lobby.decks()[i].format));
    }
    let summary = parts::row(commands, kit, true);
    let count = parts::line(
        commands,
        kit,
        &format!(
            "{}   ·   {} / {}",
            Phrase::RoomDecks.text(lang),
            shown.len(),
            lobby.decks().len()
        ),
        kit.m.small,
        tokens::INK,
    );
    commands.entity(summary).add_child(count);
    if filter.is_some() {
        let matching = controls::chip(
            commands,
            kit,
            Phrase::RoomMatchFormat.text(lang),
            state.matching_decks,
            None,
            false,
            Press::Room(RoomPress::MatchingDecks),
        );
        walk(commands, matching);
        commands.entity(summary).add_child(matching);
    }
    if state
        .deck_picker
        .has_filters(lobby.field(Field::DeckSearch))
        || state.matching_decks
    {
        let reset = controls::chip(
            commands,
            kit,
            Phrase::RoomClearFilters.text(lang),
            false,
            None,
            false,
            Press::Room(RoomPress::ResetDeckFilters),
        );
        walk(commands, reset);
        commands.entity(summary).add_child(reset);
    }
    if shown.is_empty() {
        let help = parts::line(
            commands,
            kit,
            Phrase::RoomEmptyResults.text(lang),
            kit.m.small,
            tokens::GOLD,
        );
        commands.entity(summary).add_child(help);
    }
    commands.entity(picker_box).insert_children(0, &[summary]);
    for at in shown {
        let deck = &lobby.decks()[at];
        // A deck holding a card blocked on this gateway is shown and
        // not offered: the gateway would refuse it, and says why here.
        let blocked = deck.blocked.first().map(|card| card.sentence(lang));
        let fit_badge = table_format
            .filter(|&theirs| theirs != client_core::lobby::play::DUEL)
            .map(|theirs| {
                if client_core::lobby::play::fits(theirs, &deck.format) {
                    crate::lobby::deck_picker::StatusBadge {
                        icon: None,
                        text: Phrase::RoomFits.text(lang).to_owned(),
                        color: tokens::ACCENT,
                    }
                } else {
                    crate::lobby::deck_picker::StatusBadge {
                        icon: Some(crate::lobby::parts::WARNING),
                        text: Phrase::RoomOtherFormat.fill(
                            lang,
                            &[&client_core::lobby::shelf::format_label(lang, theirs)],
                        ),
                        color: tokens::GOLD,
                    }
                }
            });
        let tile = crate::lobby::deck_picker::deck_tile(
            commands,
            kit,
            lang,
            deck,
            crate::lobby::deck_picker::TileConfig {
                selected: !seat.deck.is_empty() && seat.deck == deck.name,
                enabled: blocked.is_none(),
                press: Press::Room(RoomPress::RoomDeck(index, seat.seat, at)),
                disabled_hint: blocked,
                rank_badge: None,
                extra_badge: fit_badge,
                compact: true,
            },
        );
        walk(commands, tile);
        commands.entity(grid).add_child(tile);
    }
    commands.entity(picker_box).add_child(grid);
    commands.entity(card).add_child(picker_box);
}
