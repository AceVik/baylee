//! An individual chair in the waiting room.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::parts;

fn mcp_identity(
    marker: String,
    status: &str,
    profile: Option<&str>,
) -> (String, Option<(String, Color)>) {
    let (name, subtitle) = if let Some(profile) = profile.filter(|value| !value.is_empty()) {
        (profile.into(), format!("{marker} · {status}"))
    } else {
        (marker, status.into())
    };
    (name, Some((subtitle, tokens::MUTED)))
}

/// One seat's card: number, who, deck, the fit or the warning, Ready on the
/// player's own, `⋯` for the host. Answers the anchor its open menu hangs
/// from: `(seat, entity, is the AI ▾)`.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)] // one seat's card, in visual order
pub(super) fn seat_card(
    commands: &mut Commands,
    parent: Entity,
    state: &LobbyState,
    fonts: &UiFonts,
    m: Metrics,
    kit: Kit,
    index: usize,
    seat: &client_core::lobby::GameSeat,
    walked: &mut usize,
) -> Option<(u8, Entity, bool)> {
    // Every control of every seat is one item of the seats' grid, in
    // reading order (`KEYBOARD.md` §1.4 "Grid of rows").
    let mut walk = |commands: &mut Commands, control: Entity| {
        crate::lobby::orders::item(
            commands,
            control,
            &crate::lobby::orders::ROOM,
            "seats",
            *walked,
        );
        *walked += 1;
    };
    let lobby = &state.lobby;
    let game = &lobby.games()[index];
    let lang = lobby.lang();
    let phone = kit.m.frame == ShellFrame::Phone;
    let at = u8::try_from(seat.seat).unwrap_or(0);
    let mut anchor = None;
    let accent = seat.team.map_or(
        if seat.you {
            tokens::ACCENT
        } else {
            tokens::BORDER
        },
        teams::tint,
    );
    let card = commands
        .spawn((
            Role::Row,
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(10.0),
                padding: UiRect::axes(px_fixed(kit.m.pad), kit.m.px(10.0)),
                flex_shrink: 0.,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(0.90)),
            BackgroundGradient::from(LinearGradient::to_right(vec![
                ColorStop::new(accent.with_alpha(0.14), percent(0)),
                ColorStop::new(Color::NONE, percent(68)),
            ])),
            BorderColor::all(accent.with_alpha(0.72)),
            surfaces::elevation_card(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(card);
    let line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px_fixed(kit.m.gap),
                row_gap: kit.m.px(6.0),
                flex_wrap: FlexWrap::Wrap,
                min_height: px_fixed(kit.m.hit),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(card).add_child(line);
    // The chair's number in a ring.
    let number = commands
        .spawn((
            Node {
                width: kit.m.px(38.0),
                height: kit.m.px(38.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BorderColor::all(accent),
            BackgroundColor(accent.with_alpha(0.14)),
            Pickable::IGNORE,
        ))
        .id();
    let digit = crate::lobby::parts::line(
        commands,
        kit,
        &format!("P{}", seat.seat + 1),
        kit.m.small,
        tokens::INK,
    );
    commands.entity(number).add_child(digit);
    commands.entity(line).add_child(number);
    // Who sits here.
    let online_delegate = seat.delegated_by.is_some()
        && seat
            .player
            .as_deref()
            .is_some_and(|name| name.starts_with(baylee_protocol::MCP_CHAIR_PREFIX));
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let online_card = mcp::online::card(state, game, at);
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let online_status = online_card.as_ref().map(|(phrase, _)| *phrase);
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let online_status: Option<Phrase> = None;
    let planned = state.llm.planned(seat.seat);
    let empty = seat.kind == SeatKind::Human
        && !seat.taken
        && online_status.is_none()
        && planned.is_none()
        && !seat
            .hosted
            .as_ref()
            .is_some_and(client_core::lobby::hosted::HostedChair::standing);
    let identity = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                width: kit.m.px(if phone { 208.0 } else { 284.0 }),
                max_width: percent(100),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let who = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px(0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // A person in the chair: their name opens their card (`social::card`).
    // The house and a language model have none.
    let mut person = None;
    let (name, under): (String, Option<(String, Color)>) =
        if online_delegate || online_status.is_some() {
            let status = online_status.unwrap_or(if seat.ready {
                Phrase::Ready
            } else {
                Phrase::RoomMcpNotReady
            });
            let marker = Phrase::RoomMcpSeat.fill(lang, &[&(seat.seat + 1).to_string()]);
            let profile = seat
                .player
                .as_deref()
                .filter(|_| online_delegate)
                .and_then(|label| label.split_once(' '))
                .map(|(_, profile)| profile);
            mcp_identity(marker, status.text(lang), profile)
        } else if seat.kind == SeatKind::Ai {
            (
                crate::lobby::ai_name(lang, seat.ai.as_deref().unwrap_or("steady")).to_string(),
                Some((Phrase::RoomHouseAi.text(lang).to_string(), tokens::MUTED)),
            )
        } else if state.offline.is_some() && !seat.you && seat.kind == SeatKind::Human {
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            let status = state
                .offline
                .as_ref()
                .and_then(|offline| {
                    if offline.mcp_opening() == Some(at) {
                        return Some(Phrase::RoomMcpOpening);
                    }
                    offline.mcp()?.pairing(at).as_ref().map(mcp::status)
                })
                .unwrap_or(Phrase::RoomMcpNotReady);
            #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
            let status = Phrase::RoomMcpNotReady;
            let marker = Phrase::RoomMcpSeat.fill(lang, &[&(seat.seat + 1).to_string()]);
            let profile = seat
                .player
                .as_deref()
                .and_then(|label| label.strip_prefix(marker.as_str()))
                .and_then(|suffix| suffix.strip_prefix(' '));
            mcp_identity(marker, status.text(lang), profile)
        } else if let Some(hosted) = seat.hosted.as_ref().filter(|h| h.standing()) {
            (
                hosted.label.clone(),
                Some((
                    format!("{} · {}", Phrase::HostedEntry.text(lang), hosted.vendor),
                    tokens::MUTED,
                )),
            )
        } else if let Some(model) = planned.filter(|_| !seat.taken || seat.delegated_by.is_some()) {
            (
                model.model.clone(),
                Some((
                    Phrase::RoomLanguageModel.text(lang).to_string(),
                    tokens::MUTED,
                )),
            )
        } else if empty {
            (Phrase::RoomEmptySeat.text(lang).to_string(), None)
        } else {
            let player = seat.player.as_deref().unwrap_or_default();
            let player = player
                .rsplit_once('#')
                .map_or(player, |(name, _)| name)
                .to_owned();
            person.clone_from(&seat.player);
            let guest = (seat.guest && !seat.you).then(|| ChatPhrase::GuestTag.text(lang));
            let under = if seat.host {
                let host = Phrase::RoomHost.text(lang);
                let said = guest.map_or_else(|| host.to_string(), |tag| format!("{host} · {tag}"));
                Some((said, tokens::GOLD))
            } else if let Some(tag) = guest {
                Some((tag.to_string(), tokens::MUTED))
            } else {
                seat.delegated_by
                    .as_ref()
                    .map(|by| (Phrase::RoomFor.fill(lang, &[by]), tokens::MUTED))
            };
            (player, under)
        };
    let mcp =
        online_delegate || (state.offline.is_some() && !seat.you && seat.kind == SeatKind::Human);
    let mut name = name;
    if mcp && let Some((glyph, profile_name)) = crate::hud::glyph::mcp_profile(&name) {
        name = if profile_name.is_empty() {
            Phrase::RoomMcpSeat.fill(lang, &[&(seat.seat + 1).to_string()])
        } else {
            profile_name
        };
        let icon = commands
            .spawn((
                Text::new(glyph.to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.text),
                TextColor(tokens::GOLD),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(identity).add_child(icon);
    }
    let title = commands
        .spawn((
            Text::new(crate::lobby::decks::shortened(
                &name,
                if phone { 11 } else { 17 },
            )),
            crate::hud::tf_bold(kit.fonts, kit.m.text),
            TextColor(if empty { tokens::MUTED } else { tokens::INK }),
            Node {
                max_width: percent(100),
                overflow: Overflow::clip_x(),
                ..default()
            },
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(who).add_child(title);
    if let Some(handle) = person {
        #[cfg(not(target_arch = "wasm32"))]
        if !seat.guest {
            let portrait =
                crate::shellkit::avatar::disc(commands, kit.fonts, &handle, kit.m.scaled(54.0));
            for e in [title, portrait] {
                commands.entity(e).insert((
                    Pickable::default(),
                    crate::ui_button::UiButton,
                    crate::lobby::ranked_profile::OpenProfile(handle.clone()),
                ));
            }
            commands.entity(identity).add_child(portrait);
            let honours = crate::lobby::ranked_profile::ribbon(commands, kit, &handle);
            commands.entity(who).add_child(honours);
        }
        commands.entity(title).insert((
            Pickable::default(),
            crate::shellkit::avatar::PersonLink::named(handle, seat.guest),
        ));
    }
    if let Some((said, ink)) = under.filter(|_| !seat.host || seat.guest) {
        let l = crate::lobby::parts::line(commands, kit, &said, kit.m.small, ink);
        if seat.guest && !seat.you {
            commands.entity(l).insert((
                Pickable::default(),
                crate::lobby::hint::HoverHint(ChatPhrase::GuestNoContact.text(lang).to_string()),
            ));
        }
        commands.entity(who).add_child(l);
    }
    commands.entity(identity).add_child(who);
    commands.entity(line).add_child(identity);
    if seat.host && !seat.guest {
        let host = parts::badge_with(
            commands,
            kit,
            '\u{f521}',
            Phrase::RoomHost.text(lang),
            tokens::GOLD,
        );
        commands.entity(line).add_child(host);
    } else if seat.taken && !seat.you && seat.kind == SeatKind::Human && !online_delegate {
        let (icon, label, colour) = if seat.ready {
            (crate::hud::glyph::CHECK, Phrase::Ready, tokens::ACCENT)
        } else {
            ('\u{f017}', Phrase::RoomWaiting, tokens::MUTED)
        };
        let status = parts::badge_with(commands, kit, icon, label.text(lang), colour);
        commands.entity(line).add_child(status);
    }

    if game.yours && state.teams_edit {
        teams::selector(
            commands,
            line,
            kit,
            index,
            seat,
            game.seats.len(),
            &mut walk,
        );
        return None;
    }

    let agents = parts::row(commands, kit, true);
    if empty {
        // An open chair: the host may give it to the house or a model.
        if game.yours && !lobby.offline() {
            let ai = crate::lobby::parts::menu_button_open(
                commands,
                kit,
                Phrase::RoomAi.text(lang),
                Weight::Secondary,
                state.menu == Some(ShellMenu::SeatAi(at)),
                Press::Shared(SharedPress::OpenMenu(ShellMenu::SeatAi(at))),
            );
            walk(commands, ai);
            anchor = Some((at, ai, true));
            commands.entity(agents).add_child(ai);
            // Desktop builds only (M-3): nothing to spawn elsewhere. A
            // desktop without its bridge shows the control off, with why.
            let press = Press::Room(RoomPress::OpenChair(index, seat.seat));
            let llm = match state.llm.offer() {
                crate::tableseats::Offer::Absent => None,
                crate::tableseats::Offer::Ready => Some(crate::lobby::parts::menu_button(
                    commands,
                    kit,
                    Phrase::RoomLanguageModel.text(lang),
                    Weight::Secondary,
                    press,
                )),
                crate::tableseats::Offer::Missing => Some(controls::button(
                    commands,
                    kit,
                    Phrase::RoomLanguageModel.text(lang),
                    Weight::Secondary,
                    Live::No(Phrase::RoomNoBridge.text(lang)),
                    None,
                    press,
                )),
            };
            if let Some(llm) = llm {
                walk(commands, llm);
                commands.entity(agents).add_child(llm);
            }
            // A model the gateway runs: any platform, registered hosts only,
            // and only when one is open to this account.
            if lobby.offers_hosted() {
                let hosted = crate::lobby::parts::menu_button(
                    commands,
                    kit,
                    Phrase::HostedEntry.text(lang),
                    Weight::Secondary,
                    Press::Room(RoomPress::HostedOpen(index, seat.seat)),
                );
                walk(commands, hosted);
                commands.entity(agents).add_child(hosted);
            }
        }
        // An order that failed left the chair open: say why.
        if let Some(failed) = seat.hosted.as_ref().filter(|h| !h.standing()) {
            let said = crate::lobby::parts::line(
                commands,
                kit,
                &failed.said(lang),
                kit.m.small,
                tokens::GOLD,
            );
            commands.entity(card).add_child(said);
        }
    }

    // The host also chooses the deck for local and hosted model chairs.
    let deck_line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                flex_grow: 1.0,
                flex_shrink: 1.0,
                flex_wrap: FlexWrap::Wrap,
                row_gap: kit.m.px(6.),
                min_width: kit.m.px(170.),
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
            crate::lobby::decks::shortened(&seat.deck, 24)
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
        let text = crate::lobby::decks::shortened(&seat.deck, 24);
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
        let chip = if client_core::lobby::play::fits(theirs, &seat.format) {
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
    if let Some(t) = seat.team {
        let side = Phrase::SeatSide.fill(lang, &[&t.to_string()]);
        let chip = parts::badge_with(commands, kit, '\u{f0c0}', &side, teams::tint(t));
        commands.entity(deck_line).add_child(chip);
    }
    commands.entity(line).add_child(deck_line);
    // Ready: a large toggle on my own card (the host starts instead).
    if seat.you && !game.yours {
        let ready = game.i_am_ready();
        let own_deck = !seat.deck.is_empty();
        let words = crate::lobby::parts::line(
            commands,
            kit,
            Phrase::Ready.text(lang),
            kit.m.text,
            tokens::INK,
        );
        let toggle = controls::toggle(
            commands,
            kit,
            ready,
            Press::Room(RoomPress::Ready(index, !ready)),
        );
        if !own_deck || lobby.busy() {
            commands
                .entity(toggle)
                .insert(crate::shellkit::controls::Disabled);
            controls::attach_tooltip(
                commands,
                toggle,
                kit,
                if own_deck {
                    Phrase::VeilTalking.text(lang)
                } else {
                    Phrase::PlayPickToStart.text(lang)
                },
            );
        }
        walk(commands, toggle);
        commands.entity(line).add_children(&[words, toggle]);
    }
    let setup = if game.yours {
        lobby.room_draft().map_or(&game.setup, |d| &d.setup)
    } else {
        &game.setup
    };
    let personal = setup.seats.get(seat.seat as usize);
    let life = personal.and_then(|s| s.life).unwrap_or(setup.starting_life);
    if game.yours || personal.is_some_and(|s| !s.permanents.is_empty()) {
        let pos = controls::button_with_icon(
            commands,
            kit,
            '\u{f004}',
            &Phrase::RoomSeatLife.fill(lang, &[&life.to_string()]),
            if state.room_setup_seat == Some(at) {
                Weight::Primary
            } else {
                Weight::Ghost
            },
            Live::Yes,
            None,
            Press::Room(RoomPress::Position(at)),
        );
        controls::attach_tooltip(commands, pos, kit, Phrase::RoomStartingPosition.text(lang));
        walk(commands, pos);
        commands.entity(line).add_child(pos);
    } else {
        let hp = parts::badge_with(commands, kit, '\u{f004}', &life.to_string(), tokens::GOLD);
        commands.entity(line).add_child(hp);
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let offer_online = mcp::online::can_offer(state, game, seat) && online_status.is_none();
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let offer_online = false;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if offer_online
        || (game.yours && state.offline.is_some() && !seat.you && seat.kind == SeatKind::Ai)
    {
        let link = controls::button_with_icon(
            commands,
            kit,
            '\u{f0c1}',
            "MCP",
            Weight::Secondary,
            Live::Yes,
            None,
            Press::Room(RoomPress::Mcp(mcp::Press::Pair(at))),
        );
        controls::attach_tooltip(commands, link, kit, Phrase::RoomMcpGuide.text(lang));
        walk(commands, link);
        commands.entity(agents).add_child(link);
    }
    if (game.yours && empty && !lobby.offline())
        || offer_online
        || (game.yours && state.offline.is_some() && !seat.you && seat.kind == SeatKind::Ai)
    {
        let label = parts::caption(commands, kit, Phrase::RoomControls.text(lang));
        commands.entity(agents).insert_children(0, &[label]);
        commands.entity(card).add_child(agents);
    } else {
        commands.entity(agents).despawn();
    }
    if game.yours && (!empty || offer_online) {
        let more = crate::lobby::parts::icon_button(
            commands,
            kit,
            crate::lobby::parts::ELLIPSIS,
            Press::Shared(SharedPress::OpenMenu(ShellMenu::Seat(at))),
        );
        crate::lobby::widgets::elevate_hit_button(commands, more);
        walk(commands, more);
        if !empty || state.menu == Some(ShellMenu::Seat(at)) {
            anchor = Some((at, more, false));
        }
        commands.entity(line).add_child(more);
    }
    // Rich reusable DeckPicker unfolded under the seat card.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if let Some(pair) = state
        .offline
        .as_ref()
        .and_then(|o| o.mcp())
        .and_then(|t| t.pairing(at))
    {
        mcp::controls(commands, card, kit, lang, at, &pair, &mut walk);
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if let Some((status, Some(pair))) = online_card
        && status != Phrase::RoomMcpOnlineRetiring
    {
        mcp::controls(commands, card, kit, lang, at, &pair, &mut walk);
    }
    if mine && state.room_deck_seat == Some(seat.seat) {
        let picker_box = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: kit.m.px(8.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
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
                "P{}   ·   {}   ·   {} / {}",
                at + 1,
                Phrase::RoomPickDeck.text(lang),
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
    // A language model of this client's in this chair: what it plays.
    if let Some(planned) = state.llm.planned(seat.seat).filter(|_| game.yours) {
        let current = state.llm.current(seat.seat);
        let caption = current.as_ref().map_or_else(
            || planned.model.clone(),
            baylee_client_core::llmseat::models::Resolved::caption,
        );
        let effort = planned
            .effort
            .clone()
            .unwrap_or_else(|| Phrase::RoomLlmEffortOwn.text(lang).to_string());
        let plays = crate::lobby::parts::line(
            commands,
            kit,
            &Phrase::RoomLlmPlays.fill(lang, &[&caption, &effort]),
            kit.m.small,
            tokens::INK,
        );
        let said = state
            .llm
            .said(seat.seat)
            .unwrap_or_else(|| Phrase::RoomLlmStarting.text(lang).to_string());
        let status = crate::lobby::parts::line(commands, kit, &said, kit.m.small, tokens::MUTED);
        let edit = controls::button(
            commands,
            kit,
            Phrase::ShellEdit.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Room(RoomPress::OpenChair(index, seat.seat)),
        );
        let row_ = crate::lobby::parts::row(commands, kit, true);
        commands.entity(row_).add_children(&[plays, status, edit]);
        commands.entity(card).add_child(row_);
    }
    // A hosted model: its state and where the game's data goes, for
    // everyone at the table; Take back for the host.
    if let Some(hosted) = seat.hosted.as_ref().filter(|h| h.standing()) {
        let row_ = crate::lobby::parts::row(commands, kit, true);
        let said =
            crate::lobby::parts::line(commands, kit, &hosted.said(lang), kit.m.small, tokens::INK);
        commands.entity(row_).add_child(said);
        if let Some(caption) = hosted.model_caption() {
            let model =
                crate::lobby::parts::line(commands, kit, &caption, kit.m.small, tokens::MUTED);
            commands.entity(row_).add_child(model);
        }
        let goes = crate::lobby::parts::line(
            commands,
            kit,
            &hosted.data_goes(lang),
            kit.m.small,
            tokens::MUTED,
        );
        commands.entity(row_).add_child(goes);
        if game.yours {
            let back = controls::button(
                commands,
                kit,
                Phrase::HostedTakeBack.text(lang),
                Weight::Ghost,
                Live::Yes,
                None,
                Press::Room(RoomPress::HostedCancel(index, seat.seat)),
            );
            walk(commands, back);
            commands.entity(row_).add_child(back);
        }
        commands.entity(card).add_child(row_);
    }
    if state.room_setup_seat == Some(at) {
        let drawer = super::panel(commands, card, kit, tokens::GOLD);
        let header = parts::row(commands, kit, true);
        let caption = parts::caption(
            commands,
            kit,
            &format!(
                "P{}   ·   {}",
                at + 1,
                Phrase::RoomStartingPosition.text(lang)
            ),
        );
        commands.entity(header).add_child(caption);
        if game.yours {
            let gap = parts::grow(commands);
            let wizard = controls::button_with_icon(
                commands,
                kit,
                crate::hud::glyph::ASSIST,
                Phrase::StartAssistant.text(lang),
                Weight::Secondary,
                Live::Yes,
                None,
                Press::Room(RoomPress::Preset(presets::Action::Open(Some(at)))),
            );
            walk(commands, wizard);
            commands.entity(header).add_children(&[gap, wizard]);
        }
        commands.entity(drawer).add_child(header);
        if game.yours {
            stepper(
                commands,
                drawer,
                fonts,
                m,
                &format!("{} · {life}", Phrase::RoomLife.text(lang)),
                Adjustment::SeatLife(at, -1),
                Adjustment::SeatLife(at, 1),
                life > 1,
                life < 999,
            );
        }
        cards::draw(commands, drawer, state, fonts, m, at, personal, game.yours);
        if game.yours && lobby.room_dirty() {
            let apply = controls::button(
                commands,
                kit,
                Phrase::SheetApply.text(lang),
                Weight::Primary,
                Live::Yes,
                None,
                Press::Room(RoomPress::SaveRoom(false)),
            );
            commands.entity(drawer).add_child(apply);
        }
    } else if personal.is_some_and(|p| !p.permanents.is_empty() || p.life.is_some()) {
        let count = personal.map_or(0, |s| s.permanents.len());
        let note = crate::lobby::parts::line(
            commands,
            kit,
            &Phrase::RoomStartingCards.fill(lang, &[&count.to_string()]),
            kit.m.small,
            tokens::MUTED,
        );
        commands.entity(card).add_child(note);
    }
    anchor
}
