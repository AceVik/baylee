//! Only the chair editor scrolls while a sheet is open. The table keeps its offset.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::parts;

pub(in crate::lobby) fn close(state: &mut LobbyState) {
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    {
        state.room_mcp_sheet = None;
        state.api = None;
    }
    state.room_detail = None;
    state.room_target = None;
    state.room_setup_seat = None;
    if state.room_deck_seat.is_some() {
        crate::lobby::deck_picker::finish(state);
    }
    state.room_deck_seat = None;
    state.room_card_edit = None;
    state.place_picker = None;
    state.lobby.park_caret();
}

pub(super) fn column(c: &mut Commands, kit: Kit) -> Entity {
    c.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: kit.m.px(12.),
            width: percent(100),
            min_width: px(0),
            flex_shrink: 0.,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .id()
}

#[allow(clippy::too_many_arguments)]
fn show(
    c: &mut Commands,
    root: Entity,
    body: Entity,
    kit: Kit,
    scroll: &Scrolled,
    title: &str,
    icon: char,
    close: RoomPress,
    width: surfaces::SheetWidth,
) {
    let surface = surfaces::sheet_box_headed(
        c,
        crate::lobby::form::table_sheet(kit),
        width,
        surfaces::SheetHeader::new(title)
            .icon(icon)
            .close(Press::Room(close)),
        &[body],
        &[],
        (
            Scrollable(List::ChairSheet),
            ScrollPosition(Vec2::new(0., scroll.get(List::ChairSheet))),
        ),
    );
    let scrim = surfaces::sheet(c, surface);
    c.entity(scrim).insert(Press::Room(close));
    c.entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    c.entity(root).add_child(scrim);
}

fn preset_title(state: &LobbyState) -> Phrase {
    if state.starts.host_mode() {
        Phrase::HostAssistant
    } else {
        Phrase::StartOpen
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    c: &mut Commands,
    root: Entity,
    body: Entity,
    state: &LobbyState,
    kit: Kit,
    m: Metrics,
    scroll: &Scrolled,
    index: usize,
) {
    let lang = kit.lang();
    let game = &state.lobby.games()[index];
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if let Some(sheet) = &state.api
        && game.id == sheet.game
    {
        c.entity(body).despawn();
        api::draw(c, root, kit, m, scroll, sheet, state);
        return;
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if let Some(sheet) = &state.room_mcp_sheet
        && game.id == sheet.game
    {
        c.entity(body).despawn();
        mcp::draw(c, root, state, kit, scroll, game, sheet);
        return;
    }
    let mut width = surfaces::SheetWidth::Large;
    let mut close = RoomPress::CloseDetail;
    let (title, icon) = if state.place_picker.is_some() && game.places.is_some() {
        close = RoomPress::Places(places::Action::Close);
        (Phrase::RoomSeatMap.text(lang).to_owned(), '\u{f362}')
    } else if game.yours && presets::here(state) {
        close = RoomPress::Preset(presets::Action::Close);
        (
            preset_title(state).text(lang).to_owned(),
            crate::hud::glyph::ASSIST,
        )
    } else if let Some(at) = state.room_deck_seat {
        (
            format!("P{}    ·    {}", at + 1, Phrase::RoomPickDeck.text(lang)),
            '\u{f5fd}',
        )
    } else if let Some(at) = state.room_setup_seat {
        (
            format!("P{}    ·    {}", at + 1, Phrase::StartOpen.text(lang)),
            '\u{f004}',
        )
    } else if let Some((id, s)) = &state.room_detail
        && id == &game.id
        && let Some(s) = game.seats.get(s.seat as usize)
    {
        width = surfaces::SheetWidth::Small;
        detail(c, body, state, kit, index, s);
        (
            format!(
                "P{}    ·    {}",
                s.seat + 1,
                Phrase::RoomPlayerDetails.text(lang)
            ),
            '\u{f007}',
        )
    } else if let Some(editor) = &state.room_target
        && editor.current(state)
    {
        let team = editor.team;
        width = surfaces::SheetWidth::Small;
        if editor.existing {
            editor.draw(c, body, state, kit, m, game);
        }
        let hint = parts::caption(c, kit, Phrase::RoomTeamAssign.text(lang));
        c.entity(body).add_child(hint);
        for (i, s) in game.seats.iter().take(8).enumerate() {
            let active = s.team.unwrap_or(0) == team;
            let name = places::name(game, kit, u8::try_from(i).unwrap_or_default());
            let button = controls::button_with_icon(
                c,
                kit,
                if active {
                    crate::hud::glyph::CHECK
                } else {
                    '\u{f067}'
                },
                &name,
                if active {
                    Weight::Secondary
                } else {
                    Weight::Ghost
                },
                Live::Yes,
                None,
                Press::Room(RoomPress::SeatTeam(index, s.seat, team)),
            );
            if active {
                c.entity(button).insert(controls::Disabled);
            }
            orders::item(c, button, &orders::ROOM, "team-actions", 2 + i);
            c.entity(body).add_child(button);
        }
        (team_title(game, kit, team), '\u{f0c0}')
    } else {
        c.entity(body).despawn();
        return;
    };
    show(c, root, body, kit, scroll, &title, icon, close, width);
}

fn team_title(game: &GameSummary, kit: Kit, team: u8) -> String {
    let lang = kit.lang();
    if team == 0 {
        Phrase::RoomTeamFree.text(lang).to_owned()
    } else if kit.m.touch() && !game.seats.iter().any(|s| s.team == Some(team)) {
        Phrase::RoomTeamNew.text(lang).to_owned()
    } else {
        teams::label(game, lang, team)
    }
}

fn profile(
    c: &mut Commands,
    kit: Kit,
    game: &GameSummary,
    s: &client_core::lobby::GameSeat,
) -> Entity {
    let at = u8::try_from(s.seat).unwrap_or_default();
    let row = parts::row(c, kit, true);
    let name = s
        .player
        .clone()
        .unwrap_or_else(|| places::name(game, kit, at));
    let bio = column(c, kit);
    c.entity(bio).entry::<Node>().and_modify(|mut n| {
        n.width = Val::Auto;
        n.flex_grow = 1.;
        n.flex_basis = px(0);
        n.row_gap = px(4);
    });
    let (main, tag) = name
        .rsplit_once('#')
        .map_or((name.as_str(), None), |(base, id)| (base, Some(id)));
    let title = parts::line(c, kit, main, kit.m.text, tokens::INK);
    if let Some(tag) = tag {
        c.entity(title).with_child((
            TextSpan::new(format!("#{tag}")),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
        ));
    }
    c.entity(bio).add_child(title);
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(handle) = &s.player
        && !s.guest
        && s.kind == SeatKind::Human
        && s.delegated_by.is_none()
    {
        let avatar = crate::shellkit::avatar::disc(c, kit.fonts, handle, kit.m.scaled(66.));
        let ribbon = crate::lobby::ranked_profile::ribbon(c, kit, handle, None);
        for e in [avatar, title] {
            c.entity(e).insert((
                Pickable::default(),
                crate::ui_button::UiButton,
                crate::lobby::ranked_profile::OpenProfile(handle.clone()),
            ));
        }
        c.entity(row).add_child(avatar);
        c.entity(bio).add_child(ribbon);
    }
    c.entity(row).add_child(bio);
    row
}

fn detail(
    c: &mut Commands,
    body: Entity,
    state: &LobbyState,
    kit: Kit,
    index: usize,
    s: &client_core::lobby::GameSeat,
) {
    let lang = kit.lang();
    let game = &state.lobby.games()[index];
    let at = u8::try_from(s.seat).unwrap_or_default();
    let row = profile(c, kit, game, s);
    let deck = parts::glyph_line(
        c,
        kit,
        '\u{f5fd}',
        if s.deck.is_empty() {
            Phrase::RoomNoDeck.text(lang)
        } else {
            &s.deck
        },
        tokens::INK,
    );
    let setup = state
        .lobby
        .room_draft()
        .filter(|_| game.yours)
        .map_or(&game.setup, |d| &d.setup);
    let personal = setup.seats.get(usize::from(at));
    let life = personal.and_then(|p| p.life).unwrap_or(setup.starting_life);
    let stats = parts::row(c, kit, true);
    let hp = parts::badge_with(
        c,
        kit,
        '\u{f004}',
        &(if setup.two_headed_giant {
            Phrase::TeamLife
        } else {
            Phrase::RoomSeatLife
        })
        .fill(lang, &[&life.to_string()]),
        tokens::GOLD,
    );
    let team = parts::badge_with(
        c,
        kit,
        '\u{f0c0}',
        &s.team.map_or_else(
            || Phrase::RoomTeamFree.text(lang).to_owned(),
            |t| teams::label(game, lang, t),
        ),
        teams::tint(s.team.unwrap_or(0)),
    );
    c.entity(stats).add_children(&[hp, team]);
    if s.host || s.ready || s.you {
        let (icon, label) = if s.host {
            ('\u{f521}', Phrase::RoomHost)
        } else if s.ready {
            (crate::hud::glyph::CHECK, Phrase::Ready)
        } else {
            ('\u{f007}', Phrase::You)
        };
        let status = parts::badge_with(c, kit, icon, label.text(lang), tokens::ACCENT);
        c.entity(stats).add_child(status);
    }
    c.entity(body).add_children(&[row, stats, deck]);
    if let Some(p) = personal
        && !p.permanents.is_empty()
    {
        let cards = parts::line(c, kit, &starting_cards(p), kit.m.small, tokens::INK);
        c.entity(body).add_child(cards);
    }
    if game.yours {
        let caption = parts::caption(c, kit, Phrase::RoomTeamSelect.text(lang));
        c.entity(body).add_child(caption);
        teams::selector(c, body, kit, index, s, game);
    }
    if game.places.is_some() {
        let move_to = controls::button_with_icon(
            c,
            kit,
            '\u{f362}',
            Phrase::RoomMoveSeat.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            Press::Room(RoomPress::Places(places::Action::Inspect(at))),
        );
        c.entity(body).add_child(move_to);
    }
}
