//! The waiting room page.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::parts;

/// The gesture legend lives in the flexible title gap. It never consumes a
/// third grid row when teams are created, renamed or removed.
fn touch_legend(commands: &mut Commands, parent: Entity, kit: Kit, game: &GameSummary) {
    let lang = kit.lang();
    let gesture = if game.yours {
        Phrase::RoomTeamMoveHint
    } else {
        Phrase::RoomPlayerDetails
    };
    let portrait = parts::glyph_line(commands, kit, '\u{f05a}', gesture.text(lang), tokens::INK);
    commands.entity(parent).add_child(portrait);
    if game.places.is_some() && matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast) {
        let move_seat = parts::glyph_line(
            commands,
            kit,
            '\u{f362}',
            Phrase::RoomMoveSeat.text(lang),
            tokens::ACCENT,
        );
        commands.entity(parent).add_child(move_seat);
    }
    commands
        .entity(parent)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.justify_content = JustifyContent::Center;
            n.align_items = AlignItems::Center;
            n.column_gap = px_fixed(kit.m.gap);
            n.flex_basis = px(0);
            n.min_width = px(0);
            n.max_height = px_fixed(kit.m.hit);
            n.overflow = Overflow::clip();
        });
}

/// The room (the shell design, §5; WP2): the title row with Copy invite,
/// Leave and Start; the rules rail with Edit rules and Set teams; one card
/// per seat. `Esc` never leaves it (§9.6); the header's nav steps away and
/// keeps the seat (M-7).
#[allow(clippy::too_many_lines)] // the page is read in visual order
pub(in crate::lobby) fn draw(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    m: Metrics,
    kit: Kit,
    scroll: &Scrolled,
    index: usize,
) {
    let (kit, m) = crate::lobby::form::table_targets(kit, m);
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let game = &lobby.games()[index];
    let phone = matches!(kit.m.frame, ShellFrame::Phone | ShellFrame::Compact);
    let side = !phone;
    let draft = lobby.room_draft();
    let setup = if game.yours {
        draft.map_or(&game.setup, |d| &d.setup)
    } else {
        &game.setup
    };

    // On a Vast window the room stands in a centred column no wider than a
    // form-like body (`body_max` and its gutters): on a 4K window the seat rows no longer
    // run the full width with every control at their left end.
    let body = {
        let column = commands
            .spawn((
                Node {
                    width: percent(100),
                    max_width: if kit.m.frame == ShellFrame::Vast {
                        px_fixed(kit.m.body_max + 2.0 * kit.m.body)
                    } else {
                        Val::Auto
                    },
                    align_self: AlignSelf::Center,
                    flex_grow: 1.0,
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(column);
        column
    };

    // ---- the title row, on a plate of its own
    let edge = kit.m.px(if seat::two_touch_rows(kit, game) {
        3.
    } else {
        8.
    });
    let title = commands
        .spawn((
            Role::Panel,
            Node {
                align_items: AlignItems::Center,
                column_gap: px_fixed(kit.m.gap),
                row_gap: kit.m.px(6.0),
                flex_wrap: if phone {
                    FlexWrap::NoWrap
                } else {
                    FlexWrap::Wrap
                },
                flex_shrink: 0.0,
                padding: UiRect::axes(px_fixed(kit.m.pad), edge),
                margin: UiRect::axes(px_fixed(kit.m.body), edge),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            crate::shellkit::glass::pane(crate::shellkit::glass::Density::Reading),
        ))
        .id();
    commands.entity(body).add_child(title);
    let back = if phone {
        let b = parts::icon_button(commands, kit, '\u{f060}', Press::Room(RoomPress::StepAway));
        controls::attach_tooltip(commands, b, kit, Phrase::ShellPlay.text(lang));
        b
    } else {
        controls::button(
            commands,
            kit,
            &format!("\u{2039} {}", Phrase::ShellPlay.text(lang)),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Room(RoomPress::StepAway),
        )
    };
    let name = if game.name.is_empty() {
        Phrase::RoomTitle.text(lang)
    } else {
        &game.name
    };
    let heading = commands
        .spawn((
            Text::new(name),
            crate::hud::tf(
                kit.fonts,
                if phone {
                    20.0_f32.max(kit.m.text)
                } else {
                    kit.m.h1
                },
            ),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 1.0,
                min_width: px(0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    crate::lobby::orders::stop(commands, back, &crate::lobby::orders::ROOM, "back");
    commands.entity(title).add_children(&[back, heading]);
    if !phone {
        if let Some(format) = client_core::lobby::play::table_format(game) {
            let b = crate::lobby::parts::badge(
                commands,
                kit,
                &client_core::lobby::shelf::format_label(lang, format),
                tokens::ACCENT,
            );
            commands.entity(title).add_child(b);
        }
        if game.locked {
            let b = crate::lobby::parts::badge_with(
                commands,
                kit,
                crate::lobby::parts::LOCK,
                Phrase::RoomPasswordSet.text(lang),
                tokens::GOLD,
            );
            commands.entity(title).add_child(b);
        }
    }
    let gap = crate::lobby::parts::grow(commands);
    if kit.m.touch() {
        touch_legend(commands, gap, kit, game);
    }
    commands.entity(title).add_child(gap);
    let reason = start_reason(state, game, lang);
    if !phone
        && !game.yours
        && let Some(reason) = &reason
    {
        let why = commands
            .spawn((
                Text::new(reason.clone()),
                crate::hud::tf_italic(kit.fonts, kit.m.small),
                TextColor(tokens::MUTED),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(title).add_child(why);
    }
    if phone {
        let options = parts::icon_button(
            commands,
            kit,
            if state.room_options {
                '\u{f00d}'
            } else {
                '\u{f1de}'
            },
            Press::Room(RoomPress::Options),
        );
        controls::attach_tooltip(commands, options, kit, Phrase::RoomRules.text(lang));
        commands.entity(title).add_child(options);
    }
    let leave = if phone {
        let b = parts::icon_button(
            commands,
            kit,
            '\u{f2f5}',
            Press::Room(RoomPress::LeaveTable(index)),
        );
        controls::attach_tooltip(commands, b, kit, Phrase::Leave.text(lang));
        if lobby.busy() {
            commands.entity(b).insert(controls::Disabled);
        }
        b
    } else {
        controls::button(
            commands,
            kit,
            Phrase::Leave.text(lang),
            if game.yours {
                Weight::Danger
            } else {
                Weight::Secondary
            },
            if lobby.busy() {
                Live::No(Phrase::VeilTalking.text(lang))
            } else {
                Live::Yes
            },
            None,
            Press::Room(RoomPress::LeaveTable(index)),
        )
    };
    crate::lobby::orders::stop(commands, leave, &crate::lobby::orders::ROOM, "leave");
    commands.entity(title).add_child(leave);
    if state.can_play_online() && !phone {
        let invite = controls::button(
            commands,
            kit,
            if state.invite_copied {
                Phrase::RoomInviteCopied
            } else {
                Phrase::RoomCopyInvite
            }
            .text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            Press::Room(RoomPress::CopyInvite(index)),
        );
        crate::lobby::orders::stop(commands, invite, &crate::lobby::orders::ROOM, "copy-invite");
        commands.entity(title).add_child(invite);
    }
    if game.yours {
        let start = controls::button(
            commands,
            kit,
            Phrase::Start.text(lang),
            Weight::Primary,
            match &reason {
                Some(why) => Live::No(why),
                None => Live::Yes,
            },
            (!phone).then_some(if crate::shellkit::keys::mac() {
                "Cmd+Enter"
            } else {
                "Ctrl+Enter"
            }),
            Press::Room(RoomPress::StartRoom(index)),
        );
        crate::lobby::orders::stop(commands, start, &crate::lobby::orders::ROOM, "start");
        commands.entity(title).add_child(start);
    }

    // ---- the rail and the seats
    let columns = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.0,
                min_height: px(0),
                flex_direction: if side {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                column_gap: px_fixed(kit.m.body),
                row_gap: px_fixed(kit.m.gap),
                align_items: AlignItems::Start,
                padding: UiRect::axes(if phone { px(4) } else { px_fixed(kit.m.body) }, px(0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            Scrollable(List::Table),
            ScrollPosition(Vec2::new(0.0, scroll.get(List::Table))),
        ))
        .id();
    // Keep the seat targets in place even during the first layout pass of
    // a rebuild, before the scrollbar knows whether it needs to be drawn.
    crate::lobby::scrollbars::attach_slim_stable(commands, body, columns, m);
    let rail = commands
        .spawn((
            Role::Panel,
            Node {
                width: if kit.m.frame == ShellFrame::Narrow {
                    kit.m.px(254.)
                } else if side {
                    percent(26)
                } else {
                    percent(100)
                },
                max_width: if side && !phone {
                    kit.m.px(380.0)
                } else {
                    Val::Auto
                },
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(8.0),
                padding: UiRect::all(px_fixed(kit.m.pad)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            crate::shellkit::glass::pane(crate::shellkit::glass::Density::Reading),
        ))
        .id();
    if phone && !state.room_options {
        commands
            .entity(rail)
            .entry::<Node>()
            .and_modify(|mut n| n.display = Display::None);
    }
    commands.entity(columns).add_child(rail);
    if state.can_play_online() && phone {
        let invite = controls::button_with_icon(
            commands,
            kit,
            '\u{f0c1}',
            if state.invite_copied {
                Phrase::RoomInviteCopied
            } else {
                Phrase::RoomCopyInvite
            }
            .text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Room(RoomPress::CopyInvite(index)),
        );
        commands.entity(rail).add_child(invite);
    }
    let counters = parts::row(commands, kit, false);
    let n = game.seats.len();
    let occupied = game
        .seats
        .iter()
        .filter(|s| s.taken || s.kind == SeatKind::Ai)
        .count();
    let decks = game.seats.iter().filter(|s| !s.deck.is_empty()).count();
    let ready = game.seats.iter().filter(|s| s.ready).count();
    for (glyph, value, label) in [
        ('\u{f0c0}', occupied, Phrase::RoomOccupied),
        ('\u{f5fd}', decks, Phrase::RoomDecks),
        (crate::hud::glyph::CHECK, ready, Phrase::Ready),
    ] {
        parts::stat(
            commands,
            counters,
            kit,
            glyph,
            &format!("{value}/{n}"),
            label.text(lang),
        );
    }
    commands.entity(rail).add_child(counters);
    let caption = crate::lobby::parts::caption(commands, kit, Phrase::RoomRules.text(lang));
    commands.entity(rail).add_child(caption);
    let chairs = draft.map_or(game.seats.len(), |d| d.chairs);
    let format = client_core::lobby::play::table_format(game).map_or_else(
        || Phrase::FormatFreeform.text(lang).to_string(),
        |f| client_core::lobby::shelf::format_label(lang, f),
    );
    let mut lines = vec![
        (
            '\u{f0c0}',
            Phrase::RoomRulesPlayers.fill(lang, &[&format, &chairs.to_string()]),
        ),
        (
            '\u{f004}',
            Phrase::RulesLife.fill(lang, &[&setup.starting_life.to_string()]),
        ),
        (
            '\u{f2f1}',
            Phrase::RulesMulligans.fill_count(lang, usize::from(setup.free_mulligans), &[]),
        ),
    ];
    if let Some(clock) = game.clock {
        lines.push((
            '\u{f017}',
            client_core::lobby::play::table_clock_label(lang, &lobby.clocks(), clock),
        ));
    }
    for (glyph, line) in lines {
        let l = parts::glyph_line(commands, kit, glyph, &line, tokens::INK);
        commands.entity(rail).add_child(l);
    }
    rules::draw(commands, rail, state, kit, index, game);
    if game.yours {
        let edit = controls::button_with_icon(
            commands,
            kit,
            '\u{f1de}',
            Phrase::SheetEditRules.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            Press::Room(RoomPress::EditRules),
        );
        crate::lobby::orders::stop(commands, edit, &crate::lobby::orders::ROOM, "edit-rules");
        commands.entity(rail).add_child(edit);
    }
    let rule = commands
        .spawn((
            Node {
                height: px(1),
                width: percent(100),
                ..default()
            },
            BackgroundColor(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(rail).add_child(rule);
    if game.yours {
        let opened = presets::here(state);
        let mut action =
            |glyph: char, phrase: Phrase, weight: Weight, press: RoomPress, stop: &'static str| {
                let e = controls::button_with_icon(
                    commands,
                    kit,
                    glyph,
                    phrase.text(lang),
                    weight,
                    Live::Yes,
                    None,
                    Press::Room(press),
                );
                orders::stop(commands, e, &orders::ROOM, stop);
                commands.entity(rail).add_child(e);
            };
        action(
            crate::hud::glyph::ASSIST,
            Phrase::HostAssistant,
            if opened && state.starts.host_mode() {
                Weight::Primary
            } else {
                Weight::Secondary
            },
            RoomPress::Preset(if opened && state.starts.host_mode() {
                presets::Action::Close
            } else {
                presets::Action::Host
            }),
            "host-assistant",
        );
        let opened = opened && !state.starts.host_mode();
        action(
            '\u{f5fd}',
            if opened {
                Phrase::StartClose
            } else {
                Phrase::StartOpen
            },
            if opened {
                Weight::Primary
            } else {
                Weight::Secondary
            },
            RoomPress::Preset(if opened {
                presets::Action::Close
            } else {
                presets::Action::Open(None)
            }),
            "starts",
        );
        if lobby.room_dirty() {
            action(
                crate::hud::glyph::CHECK,
                Phrase::RoomSaveAll,
                Weight::Primary,
                RoomPress::SaveRoom(false),
                "save-start",
            );
        }
        action(
            '\u{f0c0}',
            if state.teams_edit {
                Phrase::RoomTeamsDone
            } else {
                Phrase::RoomSetTeams
            },
            if state.teams_edit {
                Weight::Primary
            } else {
                Weight::Secondary
            },
            RoomPress::SetTeams,
            "set-teams",
        );
    }
    places::rail(commands, rail, state, kit, game);
    if state.teams_edit || state.place_picker.is_some() {
        teams::roster(commands, rail, kit, game);
    }
    if let Some(reason) = &reason {
        let why = parts::line(commands, kit, reason, kit.m.small, tokens::GOLD);
        commands.entity(rail).add_child(why);
    }
    if !phone && !lobby.offline() {
        let note = parts::line(
            commands,
            kit,
            Phrase::RoomSuccession.text(lang),
            kit.m.small,
            tokens::MUTED,
        );
        commands
            .entity(note)
            .entry::<Node>()
            .and_modify(|mut n| n.margin = UiRect::horizontal(px(6)));
        commands.entity(rail).add_child(note);
    }

    let seats = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: if side { px(0) } else { Val::Auto },
                flex_shrink: 0.,
                min_width: px(0),
                width: if side { Val::Auto } else { percent(100) },
                row_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(columns).add_child(seats);
    let details = panes::column(commands, kit);
    places::editor(
        commands,
        if state.place_picker.is_some() {
            details
        } else {
            seats
        },
        state,
        kit,
        game,
    );
    if game.yours && state.teams_edit {
        teams::panel(commands, seats, state, kit, game);
    }
    if game.yours && presets::here(state) {
        presets::editor(commands, details, state, kit, m, game);
    }
    let anchors = seat::grid::draw(commands, seats, details, state, kit, m, index);
    panes::draw(commands, root, details, state, kit, m, scroll, index);
    // The open seat menu, hung from its `⋯` or caret.
    for (seat, anchor, ai) in anchors {
        if ai && state.menu == Some(ShellMenu::SeatAi(seat)) {
            let items: Vec<_> = baylee_core::preset::AIProfile::NAMED
                .iter()
                .map(|(name, _)| {
                    crate::lobby::menus::item(
                        crate::lobby::ai_name(lang, name),
                        Press::Room(RoomPress::SeatAiOpen(index, u32::from(seat), name)),
                    )
                })
                .collect();
            crate::lobby::menus::draw(commands, root, kit, anchor, items);
        }
        if !ai && state.menu == Some(ShellMenu::Seat(seat)) {
            let items = seat_menu(state, index, seat);
            crate::lobby::menus::draw(commands, root, kit, anchor, items);
        }
    }
    if let Some(chair) = state.chair_sheet.filter(|_| state.hosted_sheet) {
        hosted_sheet(commands, root, state, kit, index, chair);
    } else if state.chair_sheet.is_some() {
        chair::sheet(commands, root, state, m, kit, scroll, index);
    }
    if state.lists_sheet {
        rules::chooser(commands, root, state, kit, index);
    }
    rules::sheet(commands, root, state, kit);
    crate::lobby::play::sheet_over(commands, root, state, m, kit, scroll);
}
