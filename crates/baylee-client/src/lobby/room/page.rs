//! The waiting room page.
#[allow(clippy::wildcard_imports)]
use super::*;

/// The room (the shell design, §5; WP2): the title row with Copy invite,
/// Leave and Start; the rules rail with Edit rules and Set teams; one card
/// per seat. `Esc` never leaves it (§9.6); the header's nav steps away and
/// keeps the seat (M-7).
#[allow(clippy::too_many_lines, clippy::too_many_arguments)] // the page is read in visual order
pub(in crate::lobby) fn draw(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    fonts: &UiFonts,
    m: Metrics,
    kit: Kit,
    scroll: &Scrolled,
    index: usize,
) {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let game = &lobby.games()[index];
    let phone = kit.m.frame == ShellFrame::Phone;
    let side = phone || matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast);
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
                padding: UiRect::axes(px_fixed(kit.m.pad), kit.m.px(8.0)),
                margin: UiRect::axes(px_fixed(kit.m.body), kit.m.px(8.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            crate::shellkit::glass::pane(crate::shellkit::glass::Density::Reading),
        ))
        .id();
    commands.entity(body).add_child(title);
    let back = controls::button(
        commands,
        kit,
        &format!("\u{2039} {}", Phrase::ShellPlay.text(lang)),
        Weight::Ghost,
        Live::Yes,
        None,
        Press::Room(RoomPress::StepAway),
    );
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
    let leave = controls::button(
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
    );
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
            Some(if crate::shellkit::keys::mac() {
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
                padding: UiRect::axes(px_fixed(kit.m.body), px(0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            Scrollable(List::Table),
            ScrollPosition(Vec2::new(0.0, scroll.get(List::Table))),
        ))
        .id();
    // The room scrolls under its header, and says so with a bar beside it
    // while it runs over (the bar went with WP3's rebuild, b0dd3c480; the
    // seats' deck lists are where it was missed, report 30.10.2026).
    let bar = crate::lobby::scrollbars::attach(commands, body, columns, m);
    commands
        .entity(bar)
        .insert(crate::lobby::scrollbars::OnlyWhenNeeded)
        .entry::<Node>()
        .and_modify(|mut node| node.display = Display::None);
    let rail = commands
        .spawn((
            Role::Panel,
            Node {
                width: if phone {
                    px(220)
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
    commands.entity(columns).add_child(rail);
    let caption = crate::lobby::parts::caption(commands, kit, Phrase::RoomRules.text(lang));
    commands.entity(rail).add_child(caption);
    let chairs = draft.map_or(game.seats.len(), |d| d.chairs);
    let format = client_core::lobby::play::table_format(game).map_or_else(
        || Phrase::FormatFreeform.text(lang).to_string(),
        |f| client_core::lobby::shelf::format_label(lang, f),
    );
    let lines = [
        Phrase::RoomRulesPlayers.fill(lang, &[&format, &chairs.to_string()]),
        format!(
            "{} · {}",
            Phrase::RulesLife.fill(lang, &[&setup.starting_life.to_string()]),
            Phrase::RulesMulligans.fill_count(lang, usize::from(setup.free_mulligans), &[]),
        ),
        {
            let clock = game.clock.map_or_else(
                || Phrase::ClockCasual.text(lang).to_string(),
                |c| client_core::lobby::play::table_clock_label(lang, &lobby.clocks(), c),
            );
            if game.locked {
                format!("{clock} · {}", Phrase::RoomPasswordSet.text(lang))
            } else {
                clock
            }
        },
    ];
    for line in lines {
        let l = crate::lobby::parts::line(commands, kit, &line, kit.m.text, tokens::INK);
        commands.entity(rail).add_child(l);
    }
    rules::draw(commands, rail, state, kit, index, game);
    if game.yours {
        let edit = controls::button(
            commands,
            kit,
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
    let teams_on = game.seats.iter().any(|s| s.team.is_some());
    let teams = crate::lobby::parts::row(commands, kit, true);
    let said = crate::lobby::parts::line(
        commands,
        kit,
        if teams_on {
            Phrase::RoomTeamsOn.text(lang)
        } else {
            Phrase::RoomTeamsOff.text(lang)
        },
        kit.m.small,
        tokens::MUTED,
    );
    commands.entity(teams).add_child(said);
    if game.yours {
        let set = controls::button(
            commands,
            kit,
            Phrase::RoomSetTeams.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Room(RoomPress::SetTeams),
        );
        crate::lobby::orders::stop(commands, set, &crate::lobby::orders::ROOM, "set-teams");
        commands.entity(teams).add_child(set);
    }
    commands.entity(rail).add_child(teams);
    if !phone {
        for note in [
            Some(Phrase::RoomPlanechase),
            (!lobby.offline()).then_some(Phrase::RoomSuccession),
        ]
        .into_iter()
        .flatten()
        {
            let l = crate::lobby::parts::line(
                commands,
                kit,
                note.text(lang),
                kit.m.small,
                tokens::MUTED,
            );
            commands.entity(rail).add_child(l);
        }
    }
    if phone && let Some(reason) = &reason {
        let why = crate::lobby::parts::line(commands, kit, reason, kit.m.small, tokens::GOLD);
        commands.entity(rail).add_child(why);
    }

    let seats = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                width: if side { Val::Auto } else { percent(100) },
                row_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(columns).add_child(seats);
    let mut anchors = Vec::new();
    let mut walked = 0;
    for seat in &game.seats {
        if let Some(anchor) = seat::seat_card(
            commands,
            seats,
            state,
            fonts,
            m,
            kit,
            index,
            seat,
            &mut walked,
        ) {
            anchors.push(anchor);
        }
    }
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
