//! The numbered place, portrait, honours and readiness of a player.
#[allow(clippy::wildcard_imports)]
use super::*;

fn mcp_identity(
    marker: String,
    status: Phrase,
    lang: Lang,
    profile: Option<&str>,
) -> (String, Option<(String, Color)>) {
    let ready = status == Phrase::Ready;
    let status = status.text(lang);
    let profile = profile.filter(|value| !value.is_empty());
    let (name, subtitle) = if let Some(profile) =
        profile.or_else(|| ready.then(|| Phrase::RoomLanguageModel.text(lang)))
    {
        (profile.into(), format!("{marker} · {status}"))
    } else {
        (marker, status.into())
    };
    (
        name,
        Some((subtitle, if ready { tokens::READY } else { tokens::MUTED })),
    )
}

/// Keep the distinguishing suffix when players share a long prefix.
pub(in crate::lobby::room) fn display_name(name: &str, limit: usize) -> String {
    if name.chars().count() <= limit {
        return name.to_owned();
    }
    let head: String = name.chars().take(limit - 4).collect();
    let tail: String = name.chars().skip(name.chars().count() - 3).collect();
    format!("{head}…{tail}")
}

/// One of the two lines beside a low card's picture: what is said there, cut
/// where it has no room, and `end` at its end. Answers the place for the
/// words.
fn low_line(commands: &mut Commands, who: Entity, kit: Kit, end: Entity) -> Entity {
    let line = commands
        .spawn((
            Node {
                height: kit.m.px(28.),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(4.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                min_width: px(0),
                align_items: AlignItems::Center,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(line).add_children(&[words, end]);
    commands.entity(who).add_child(line);
    words
}

#[allow(clippy::too_many_lines)]
pub(super) fn draw(
    commands: &mut Commands,
    sides: frame::Sides,
    header: Entity,
    card: Entity,
    chair: Chair,
    accent: Color,
    online_status: Option<Phrase>,
) -> (bool, String) {
    let Chair {
        state,
        kit,
        seat,
        at,
        compact,
        ..
    } = chair;
    let lang = kit.lang();
    let phone = matches!(kit.m.frame, ShellFrame::Phone | ShellFrame::Compact);
    let tag = format!("P{}", at + 1);
    let status = if seat.host {
        Some(('\u{f521}', tokens::GOLD))
    } else if seat.taken && !seat.you && seat.kind == SeatKind::Human {
        Some(if seat.ready {
            (crate::hud::glyph::CHECK, tokens::READY)
        } else {
            ('\u{f017}', tokens::MUTED)
        })
    } else {
        None
    };
    let number = if let Some((glyph, ink)) = status {
        parts::badge_with(commands, kit, glyph, &tag, ink)
    } else {
        parts::badge(commands, kit, &tag, accent)
    };
    commands.entity(sides.number).add_child(number);
    // Who sits here.
    let online_delegate = seat.delegated_by.is_some()
        && seat
            .player
            .as_deref()
            .is_some_and(|name| name.starts_with(baylee_protocol::MCP_CHAIR_PREFIX));
    let planned = state.llm.planned(seat.seat);
    let empty = seat.kind == SeatKind::Human
        && !seat.taken
        && online_status.is_none()
        && planned.is_none()
        && !seat
            .hosted
            .as_ref()
            .is_some_and(client_core::lobby::hosted::HostedChair::standing);
    let size = if chair.low {
        36.
    } else if compact {
        60.
    } else {
        82.
    };
    let identity = commands
        .spawn((
            Node {
                flex_direction: if chair.low {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(5.),
                width: percent(100),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let portrait_slot = frame::portrait(commands, chair);
    commands.entity(identity).add_child(portrait_slot);
    let who = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: if chair.low {
                    AlignItems::Stretch
                } else {
                    AlignItems::Center
                },
                justify_content: JustifyContent::FlexStart,
                width: if chair.low { Val::Auto } else { percent(100) },
                flex_grow: f32::from(chair.low),
                flex_basis: if chair.low { px(0) } else { Val::Auto },
                min_height: kit.m.px(if chair.low {
                    0.
                } else if chair.two_rows {
                    46.
                } else if compact {
                    54.
                } else {
                    65.
                }),
                flex_shrink: f32::from(chair.low),
                min_width: px(0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // What the name and what is said under it stand in.
    let (first, second) = if chair.low && kit.m.touch() {
        commands
            .entity(identity)
            .add_children(&[sides.life, sides.tools]);
        (who, who)
    } else if chair.low {
        (
            low_line(commands, who, kit, sides.life),
            low_line(commands, who, kit, sides.tools),
        )
    } else {
        (who, who)
    };
    // A person in the chair: their name opens their card (`social::card`).
    // The house and a language model have none.
    let mut person = None;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let local_api = if let Some(offline) = &state.offline {
        offline
            .mcp()
            .and_then(|t| t.pairing(at))
            .filter(|p| p.api.is_some())
            .as_ref()
            .map(mcp::status)
    } else {
        mcp::online::card(state, &state.lobby.games()[chair.index], at)
            .and_then(|(label, p)| p?.api.map(|_| label))
    };
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let local_api: Option<Phrase> = None;
    let (name, under): (String, Option<(String, Color)>) = if let Some(status) = local_api {
        let label = seat.player.as_deref();
        let profile = if state.offline.is_some() {
            let marker = Phrase::RoomMcpSeat.fill(lang, &[&(seat.seat + 1).to_string()]);
            label
                .and_then(|name| name.strip_prefix(&marker))
                .map(str::trim_start)
        } else {
            label
                .and_then(|name| name.split_once(' '))
                .map(|(_, name)| name)
        };
        mcp_identity(format!("API · P{}", seat.seat + 1), status, lang, profile)
    } else if online_delegate || online_status.is_some() {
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
        mcp_identity(marker, status, lang, profile)
    } else if seat.kind == SeatKind::Ai {
        (
            crate::lobby::ai_name(lang, seat.ai.as_deref().unwrap_or("steady")).to_string(),
            Some((Phrase::RoomHouseAi.text(lang).to_string(), tokens::MUTED)),
        )
    } else if crate::lobby::lan::alone(state) && !seat.you && seat.kind == SeatKind::Human {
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
        mcp_identity(marker, status, lang, profile)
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
    let mcp = online_delegate
        || (crate::lobby::lan::alone(state) && !seat.you && seat.kind == SeatKind::Human);
    let mut name = name;
    if name.trim().is_empty() {
        name = Phrase::SeatNumbered.fill(lang, &[&(seat.seat + 1).to_string()]);
    }
    let mut profile_glyph = None;
    if mcp && let Some((glyph, profile_name)) = crate::hud::glyph::mcp_profile(&name) {
        name = if profile_name.is_empty() {
            Phrase::RoomMcpSeat.fill(lang, &[&(seat.seat + 1).to_string()])
        } else {
            profile_name
        };
        profile_glyph = Some(glyph);
    }
    let rim = commands
        .spawn((
            Node {
                width: kit.m.px(size + 10.),
                height: kit.m.px(size + 10.),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BorderColor::all(accent.with_alpha(0.52)),
            BackgroundColor(tokens::OPAQUE.with_alpha(0.72)),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(accent.with_alpha(0.18), percent(0)),
                ColorStop::new(accent.with_alpha(0.), percent(90)),
            ])),
            Pickable::IGNORE,
            ChildOf(portrait_slot),
        ))
        .id();
    // A model's chair before anyone answers for it is one already.
    let figure = if mcp || planned.is_some() {
        AI_MODEL
    } else {
        super::figure(seat)
    };
    if person.is_none() || seat.guest || cfg!(target_arch = "wasm32") {
        let glyph = if empty {
            '\u{f234}'
        } else if person.is_some() {
            '\u{f007}'
        } else {
            figure
        };
        let ink = if empty {
            tokens::MUTED
        } else if figure == AI_MODEL {
            crate::aibadge::ink(client_core::aiplayers::AiKind::Model)
        } else {
            tokens::GOLD
        };
        let ring = commands
            .spawn((
                Node {
                    width: kit.m.px(size),
                    height: kit.m.px(size),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    ..default()
                },
                BorderColor::all(ink.with_alpha(0.32)),
                BackgroundColor(ink.with_alpha(0.07)),
                Pickable::IGNORE,
            ))
            .id();
        let mark = profile_glyph.unwrap_or(glyph);
        let symbol = commands
            .spawn((
                Text::new(mark.to_string()),
                crate::hud::icon_tf(
                    kit.fonts,
                    baylee_client_kit::fonts::mark_size(mark, kit.m.scaled(size), 0.39),
                ),
                TextColor(ink),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(ring).add_child(symbol);
        commands.entity(rim).add_child(ring);
    }
    let title = commands
        .spawn((
            Text::new(display_name(
                &name,
                if phone {
                    11
                } else if compact {
                    16
                } else {
                    19
                },
            )),
            crate::hud::tf_bold(
                kit.fonts,
                if chair.two_rows {
                    kit.m.small
                } else if compact {
                    kit.m.text
                } else {
                    kit.m.head
                },
            ),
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
    if chair.low {
        let whole = crate::buildui::ElideText::new(name.as_str());
        commands.entity(title).insert(whole);
    }
    if online_status.is_some() || places::bound(state, seat) {
        let mark = commands
            .spawn((
                Text::new(AI_MODEL.to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.small),
                TextColor(crate::aibadge::ink(client_core::aiplayers::AiKind::Model)),
                Node {
                    flex_shrink: 0.,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let line = commands
            .spawn((
                Node {
                    max_width: percent(100),
                    min_width: px(0),
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(5.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(line).add_children(&[mark, title]);
        commands.entity(first).add_child(line);
    } else {
        commands.entity(first).add_child(title);
    }
    if let Some(handle) = &person
        && !seat.guest
    {
        let portrait =
            crate::shellkit::avatar::disc(commands, kit.fonts, handle, kit.m.scaled(size));
        commands.entity(portrait).insert(Pickable::IGNORE);
        commands.entity(rim).add_child(portrait);
        if crate::lobby::ranked_profile::valid_handle(handle) {
            let honours = crate::lobby::ranked_profile::ribbon(commands, kit, handle, Some(card));
            commands.entity(honours).insert(Pickable::IGNORE);
            commands.entity(second).add_child(honours);
        }
    }
    let game = &state.lobby.games()[chair.index];
    let side = teams::side(game, lang, at, seat.team);
    let mut under = under.filter(|_| !seat.host || seat.guest || state.offline.is_some());
    if matches!(
        game.setup.game_type,
        Some(baylee_core::preset::SpecialGameType::Archenemy(_))
    ) {
        let label = match under {
            Some((description, _)) if !chair.low => format!("{side} · {description}"),
            _ => side.clone(),
        };
        under = Some((label, tokens::GOLD));
    }
    if let Some((said, ink)) = under {
        let l = parts::line(commands, kit, &said, kit.m.small, ink);
        if chair.low {
            commands.entity(l).insert(TextLayout::no_wrap());
        } else {
            commands
                .entity(l)
                .insert(TextLayout::justify(Justify::Center));
        }
        commands.entity(second).add_child(l);
    }
    commands.entity(identity).add_child(who);
    if chair.low && kit.m.touch() {
        commands
            .entity(identity)
            .add_children(&[sides.life, sides.tools]);
    }
    commands.entity(header).add_child(identity);
    commands.entity(card).add_child(header);
    let setup = state
        .lobby
        .room_draft()
        .filter(|_| game.yours)
        .map_or(&game.setup, |d| &d.setup);
    let life = teams::life(setup, at);
    let deck = if seat.deck.is_empty() {
        Phrase::RoomNoDeck.text(lang)
    } else {
        &seat.deck
    };
    let mut hint = format!(
        "{tag}    ·    {}\n{side}    ·    {}\n{deck}\n{}",
        person.as_deref().unwrap_or(&name),
        (if setup.two_headed_giant {
            Phrase::TeamLife
        } else {
            Phrase::RoomSeatLife
        })
        .fill(lang, &[&life.to_string()]),
        if game.yours && game.setup.game_type.is_none() {
            Phrase::RoomTeamMoveHint
        } else {
            Phrase::RoomPlayerDetails
        }
        .text(lang)
    );
    if setup.two_headed_giant
        && seat.team.is_some()
        && game
            .seats
            .iter()
            .find(|s| s.team == seat.team)
            .is_some_and(|s| s.seat == seat.seat)
    {
        hint.push('\n');
        hint.push_str(Phrase::GiantCaptain.text(lang));
    }
    let inspect = commands
        .spawn((
            frame::inspect_area(chair),
            Pickable::default(),
            crate::ui_button::UiButton,
            Press::Room(RoomPress::Inspect(at)),
        ))
        .id();
    commands.entity(header).add_child(inspect);
    // Under a finger a low card's number has the marks' place.
    if !(chair.low && kit.m.touch()) {
        frame::affordance(commands, portrait_slot, kit, game.yours);
    }
    if !empty {
        let mut preview = crate::lobby::ranked_profile::table::Preview::person(
            person.clone().unwrap_or_else(|| name.clone()),
            seat.guest || person.is_none(),
        );
        preview.deck.clone_from(&seat.deck);
        preview.format.clone_from(&seat.format);
        preview.social = true;
        preview.room = Some((game.id.clone(), seat.seat));
        if seat.you
            && !seat.guest
            && let Some(deck) = super::deck::local_deck(chair)
        {
            preview.selected(deck);
        }
        preview.note = Some(format!(
            "{tag} · {side} · {}",
            Phrase::RoomSeatLife.fill(lang, &[&life.to_string()])
        ));
        crate::social::card::attach(commands, inspect, preview);
    } else if !kit.m.touch() {
        commands
            .entity(inspect)
            .insert(crate::lobby::hint::HoverHint(hint));
    }
    if game.yours {
        commands.entity(inspect).insert((
            baylee_client_kit::scroll::DragHandle,
            crate::ui_button::OwnTouch,
        ));
    }
    (empty, name)
}

#[test]
fn ready_agents_always_identify_their_individual_seat() {
    let lang = Lang::En;
    for profile in [None, Some("Aster")] {
        let marker = Phrase::RoomMcpSeat.fill(lang, &["2"]);
        let (title, line) = mcp_identity(marker, Phrase::Ready, lang, profile);
        assert_eq!(line.unwrap().0, "MCP agent · seat 2 · Ready");
        if let Some(name) = profile {
            assert_eq!(title, name);
        }
    }
}
