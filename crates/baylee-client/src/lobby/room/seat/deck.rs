//! Per-seat deck choice, format checks and the shared deck picker.
#[allow(clippy::wildcard_imports)]
use super::*;

/// A room lists names, not deck IDs. Never borrow art from an unrelated
/// person's same-named deck, or guess between two local copies.
fn local_deck(chair: Chair<'_>) -> Option<&client_core::lobby::DeckSummary> {
    let seat = chair.seat;
    if seat.deck.is_empty() || !(seat.you || seat.kind == SeatKind::Ai || !seat.taken) {
        return None;
    }
    // A confirmed private selection also disambiguates two saved decks
    // with the same name. The identifier never becomes a display field.
    #[cfg(not(target_arch = "wasm32"))]
    if seat.you
        && let Some((id, revision)) =
            crate::lobby::http::submitted::worn::confirmed_deck(chair.state)
    {
        if chair
            .state
            .central_handle()?
            .listed_deck_revision(id)
            .ok()?
            != revision
        {
            return None;
        }
        let wanted = id.to_string();
        return chair.state.lobby.decks().iter().find(|deck| {
            deck.id == wanted && deck.name == seat.deck && deck.format == seat.format
        });
    }
    let mut found = chair
        .state
        .lobby
        .decks()
        .iter()
        .filter(|deck| deck.name == seat.deck);
    let deck = found.next()?;
    found.next().is_none().then_some(deck)
}

fn warning(chair: Chair, format: Option<&str>) -> Option<String> {
    let lang = chair.kit.lang();
    if chair.seat.off_list {
        return Some(Phrase::RoomOffList.text(lang).into());
    }
    if chair.seat.deck_warning.is_some() {
        return Some(Phrase::RoomDeckWarnings.text(lang).into());
    }
    let format = format?;
    (!client_core::lobby::play::fits(format, &chair.seat.format)).then(|| {
        Phrase::RoomOtherFormat.fill(
            lang,
            &[&client_core::lobby::shelf::format_label(lang, format)],
        )
    })
}

fn emblem(commands: &mut Commands, kit: Kit, width: f32, identity: &str) -> Entity {
    commands
        .spawn((
            Node {
                width: kit.m.px(width),
                height: kit.m.px(width * 457. / 626.),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(kit.m.px(6.)),
                ..default()
            },
            parts::identity_gradient(identity),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(crate::hud::glyph::LIBRARY.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(tokens::ACCENT.with_alpha(0.86)),
            Pickable::IGNORE,
        ))
        .id()
}

fn label(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    text: &str,
    size: f32,
    tint: Color,
) -> Entity {
    let line = commands
        .spawn((
            Text::new(text),
            crate::hud::tf_bold(kit.fonts, size),
            TextColor(tint),
            crate::buildui::ElideText::new(text),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(line);
    line
}

fn deck_face(commands: &mut Commands, chair: Chair, mine: bool) -> Entity {
    let kit = chair.kit;
    let ground = if mine {
        tokens::CONTROL.with_alpha(0.78)
    } else {
        tokens::OPAQUE.with_alpha(0.54)
    };
    let face = commands
        .spawn((
            if mine { Role::Button } else { Role::Row },
            Node {
                width: percent(100),
                min_width: px_fixed(0.),
                height: px_fixed(kit.m.hit.max(kit.m.scaled(if chair.compact {
                    58.
                } else {
                    68.
                }))),
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(kit.m.px(if chair.compact { 6. } else { 9. })),
                column_gap: kit.m.px(if chair.compact { 5. } else { 10. }),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(kit.m.px(10.)),
                ..default()
            },
            BackgroundColor(ground),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(tokens::INK.with_alpha(0.06), percent(0)),
                ColorStop::new(Color::NONE, percent(85)),
            ])),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    if mine {
        controls::attach_live_feel(commands, face, ground, Weight::Secondary);
    }
    face
}

fn preview(
    commands: &mut Commands,
    face: Entity,
    chair: Chair,
    mine: bool,
    name: &str,
    warning: Option<&str>,
) {
    let kit = chair.kit;
    let lang = kit.lang();
    let deck = if mine { local_deck(chair) } else { None };
    // A warning always keeps its own line. Never draw the picture without
    // its artist on a dedicated, adjacent dark ground.
    let art = deck
        .filter(|_| warning.is_none())
        .and_then(client_core::lobby::DeckSummary::art);
    // At four seats across, a placeholder costs about a third of the
    // space for the name. Keep that space for text on every narrow seat.
    if let Some(art) = &art {
        let width = if matches!(kit.m.frame, ShellFrame::Phone | ShellFrame::Compact) {
            34.
        } else if chair.compact {
            38.
        } else {
            66.
        };
        let picture = parts::art_picture(commands, kit, art, width);
        commands.entity(face).add_child(picture);
    } else if !chair.compact {
        let placeholder = emblem(commands, kit, 66., deck.map_or("", |d| d.identity.as_str()));
        commands.entity(face).add_child(placeholder);
    }
    let words = commands
        .spawn((
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_child(words);
    // Keep the distinguishing suffix of long deck names, as for the
    // player above. Pixel elision still handles wide glyphs and resizing.
    let short = (chair.compact && !chair.seat.deck.is_empty())
        .then(|| display_name(name, if art.is_some() { 13 } else { 18 }));
    let shown = short.as_deref().unwrap_or(name);
    let size = kit.m.text * if chair.compact { 0.89 } else { 0.94 };
    label(commands, words, kit, shown, size, tokens::INK);
    if let Some(art) = &art {
        let credit = parts::art_credit(commands, kit, lang, art);
        commands.entity(words).add_child(credit);
    } else if let Some(reason) = warning {
        label(commands, words, kit, reason, kit.m.small, tokens::GOLD);
    } else if !chair.seat.format.is_empty() {
        let format = client_core::lobby::shelf::format_label(lang, &chair.seat.format);
        let line = label(commands, words, kit, &format, kit.m.small, tokens::MUTED);
        #[cfg(not(target_arch = "wasm32"))]
        if chair.seat.you && !chair.seat.guest && !chair.seat.deck.is_empty() {
            super::deck_frame::caption(commands, line, chair);
        }
        #[cfg(target_arch = "wasm32")]
        let _ = line;
    }
}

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
    let mine = can_pick_deck(game, seat, state.offline.is_some());
    let name = if !seat.deck.is_empty() {
        seat.deck.as_str()
    } else if mine {
        Phrase::RoomPickDeck.text(lang)
    } else {
        Phrase::RoomNoDeck.text(lang)
    };
    let format = client_core::lobby::play::table_format(game).filter(|&f| {
        !seat.deck.is_empty() && !seat.format.is_empty() && f != client_core::lobby::play::DUEL
    });
    let warning = warning(chair, format);
    let face = deck_face(commands, chair, mine);
    preview(commands, face, chair, mine, name, warning.as_deref());
    #[cfg(not(target_arch = "wasm32"))]
    if !seat.deck.is_empty() {
        super::deck_frame::attach(commands, face, chair);
        if seat.you && !seat.guest {
            super::deck_frame::medal(commands, face, chair);
        }
    }
    let mut tip = name.to_string();
    if !seat.deck.is_empty() && !seat.format.is_empty() {
        tip.push('\n');
        tip.push_str(&client_core::lobby::shelf::format_label(lang, &seat.format));
    }
    let marks = if chair.compact && (mine || format.is_some() || warning.is_some()) {
        mark_column(commands, face, kit)
    } else {
        face
    };
    if let Some(reason) = &warning {
        tip.push('\n');
        tip.push_str(reason);
        mark(commands, marks, kit, parts::WARNING, tokens::GOLD);
    } else if format.is_some() {
        tip.push('\n');
        tip.push_str(Phrase::RoomMatchFormat.text(lang));
        mark(
            commands,
            marks,
            kit,
            crate::hud::glyph::CHECK,
            tokens::ACCENT,
        );
    }
    let deck_line = if mine {
        let arrow = if state.room_deck_seat == Some(seat.seat) {
            crate::hud::glyph::CHEVRON_UP
        } else {
            crate::hud::glyph::CHEVRON_DOWN
        };
        mark(commands, marks, kit, arrow, tokens::MUTED);
        let hit = controls::hit(
            commands,
            kit,
            face,
            Press::Room(RoomPress::RoomDeckPicker(seat.seat)),
        );
        commands
            .entity(hit)
            .entry::<Node>()
            .and_modify(|mut node| node.width = percent(100));
        controls::attach_tooltip(commands, hit, kit, &tip);
        walk(commands, hit);
        hit
    } else {
        commands
            .entity(face)
            .insert((Pickable::default(), crate::lobby::hint::HoverHint(tip)));
        face
    };
    commands.entity(line).add_child(deck_line);
}

/// Share one slim column between the arrow by the name and the verdict by
/// the format, leaving the same room for text on editable and remote seats.
fn mark_column(commands: &mut Commands, face: Entity, kit: Kit) -> Entity {
    let rail = commands
        .spawn((
            Node {
                width: kit.m.px(16.),
                flex_direction: FlexDirection::ColumnReverse,
                align_items: AlignItems::Center,
                row_gap: kit.m.px(6.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_child(rail);
    rail
}

fn mark(commands: &mut Commands, face: Entity, kit: Kit, symbol: char, tint: Color) {
    commands.entity(face).with_child((
        Text::new(symbol.to_string()),
        crate::hud::icon_tf(kit.fonts, kit.m.small * 0.85),
        TextColor(tint),
        Node {
            flex_shrink: 0.,
            ..default()
        },
        Pickable::IGNORE,
    ));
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
    #[cfg(not(target_arch = "wasm32"))]
    if seat.you && !seat.guest {
        super::deck_frame::ask(commands, picker_box, chair, walk);
    }
    let bar = crate::lobby::deck_picker::toolbar(commands, kit, state, lang, None, true);
    commands.entity(picker_box).add_child(bar);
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
    let mut tiles = Vec::with_capacity(shown.len());
    let active = local_deck(chair);
    for at in shown {
        let deck = &lobby.decks()[at];
        // A deck holding a card blocked on this gateway is shown and
        // not offered: the gateway would refuse it, and says why here.
        let blocked = deck.blocked.first().map(|card| card.sentence(lang));
        let fit_badge = table_format
            .filter(|&theirs| theirs != client_core::lobby::play::DUEL)
            // Matching format names do not override the deck's verdict.
            // A mismatch, on the other hand, is useful even for a draft.
            .filter(|theirs| {
                !client_core::lobby::play::fits(theirs, &deck.format)
                    || (!deck.legality.illegal() && deck.blocked.is_empty())
            })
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
        let league = crate::lobby::deck_picker::LeagueMark::recorded(chair.state, deck, lang);
        #[cfg(not(target_arch = "wasm32"))]
        let needs_seat_frame =
            league.is_none() && active.is_some_and(|chosen| chosen.id == deck.id);
        let tile = crate::lobby::deck_picker::deck_tile(
            commands,
            kit,
            lang,
            deck,
            crate::lobby::deck_picker::TileConfig {
                selected: active.is_some_and(|chosen| chosen.id == deck.id),
                enabled: blocked.is_none(),
                press: Press::Room(RoomPress::RoomDeck(index, seat.seat, at)),
                disabled_hint: blocked,
                league,
                extra_badge: fit_badge,
                compact: true,
            },
        );
        #[cfg(not(target_arch = "wasm32"))]
        if needs_seat_frame {
            super::deck_frame::attach(commands, tile, chair);
        }
        if deck.blocked.is_empty() {
            walk(commands, tile);
        }
        tiles.push(tile);
    }
    if !tiles.is_empty() {
        let grid = crate::lobby::deck_picker::choice_grid(commands, kit, &tiles);
        commands.entity(picker_box).add_child(grid);
    }
    commands.entity(card).add_child(picker_box);
}
