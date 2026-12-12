//! An individual chair in the waiting room.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::parts;

mod deck;
mod identity;
pub(super) use identity::display_name;
#[derive(Clone, Copy)]
struct Chair<'a> {
    state: &'a LobbyState,
    kit: Kit<'a>,
    index: usize,
    seat: &'a client_core::lobby::GameSeat,
    at: u8,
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
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let online_card = mcp::online::card(state, game, at);
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let online_status = online_card.as_ref().map(|(phrase, _)| *phrase);
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let online_status: Option<Phrase> = None;
    let chair = Chair {
        state,
        kit,
        index,
        seat,
        at,
    };
    let empty = identity::draw(commands, line, chair, accent, online_status);
    if places::row(commands, line, state, kit, game, at) {
        return None;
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

    deck::summary(commands, line, chair, &mut walk);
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
    let tools = parts::row(commands, kit, false);
    commands.entity(line).add_child(tools);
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
        commands.entity(tools).add_child(pos);
    } else {
        let hp = parts::badge_with(commands, kit, '\u{f004}', &life.to_string(), tokens::GOLD);
        commands.entity(tools).add_child(hp);
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let offer_online = mcp::online::can_offer(state, game, seat) && online_status.is_none();
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let offer_online = false;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if offer_online
        || (game.yours
            && state.offline.is_some()
            && at != 0
            && !seat.you
            && seat.kind == SeatKind::Ai)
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
        || (game.yours
            && state.offline.is_some()
            && at != 0
            && !seat.you
            && seat.kind == SeatKind::Ai)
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
        commands.entity(tools).add_child(more);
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
    deck::picker(commands, card, chair, &mut walk);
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
            let adjust =
                |delta| Press::Room(RoomPress::RoomAdjust(Adjustment::SeatLife(at, delta)));
            let values = parts::row(commands, kit, true);
            let label = parts::glyph_line(
                commands,
                kit,
                '\u{f004}',
                Phrase::RoomLife.text(lang),
                tokens::INK,
            );
            let step = controls::stepper_room(
                commands,
                kit,
                &life.to_string(),
                "999",
                adjust(-1),
                adjust(1),
            );
            commands.entity(values).add_children(&[label, step]);
            for value in [20, 30, 40] {
                let quick = controls::chip(
                    commands,
                    kit,
                    &value.to_string(),
                    life == value,
                    None,
                    false,
                    adjust(value - life),
                );
                if value == life {
                    commands.entity(quick).insert(controls::Disabled);
                } else {
                    walk(commands, quick);
                }
                commands.entity(values).add_child(quick);
            }
            if personal.is_some_and(|s| s.life.is_some()) {
                let reset = controls::button(
                    commands,
                    kit,
                    Phrase::RoomDefault.text(lang),
                    Weight::Ghost,
                    Live::Yes,
                    None,
                    adjust(0),
                );
                walk(commands, reset);
                commands.entity(values).add_child(reset);
            }
            commands.entity(drawer).add_child(values);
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
    } else if personal.is_some_and(|p| !p.permanents.is_empty()) {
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
