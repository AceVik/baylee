//! The waiting room page.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::buildui::ElideText;
use crate::hud::glyph;
use crate::lobby::parts;
use crate::shellkit::prompt::Lead;

mod overview;
#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;

/// What is played here, in the sentence it was made with, and a picture for
/// each mode.
fn table_said(commands: &mut Commands, kit: Kit, game: &GameSummary) -> Entity {
    let said = client_core::lobby::play::table_sentence(kit.lang(), game);
    let words = commands
        .spawn((
            Text::new(said.clone()),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            TextLayout::no_wrap(),
            ElideText::new(&said),
            Node {
                flex_shrink: 1.0,
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let marks = client_core::lobby::play::Marks::of(game);
    let marks = crate::lobby::play::create::marks::modes(commands, kit, &marks, 20.0, true);
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(words)
        .add_children(&marks)
        .id()
}

/// The table's name: as wide as it is long, at most `most`, and shortened to
/// what it is given.
fn table_name(commands: &mut Commands, kit: Kit, name: &str, size: f32, most: Val) -> Entity {
    let text = |commands: &mut Commands, height: Val, more: (Visibility, Option<ElideText>)| {
        let (seen, elide) = more;
        let text = commands
            .spawn((
                Text::new(name),
                crate::hud::tf_bold(kit.fonts, size),
                TextColor(tokens::INK),
                TextLayout::no_wrap(),
                Node {
                    height,
                    flex_shrink: 0.0,
                    ..default()
                },
                seen,
                Pickable::IGNORE,
            ))
            .id();
        if let Some(elide) = elide {
            commands.entity(text).insert(elide);
        }
        text
    };
    // The whole name, unseen and of no height, keeps the place as wide as
    // that: a place measured by its own `…` would not find back.
    let whole = text(commands, px_fixed(0.0), (Visibility::Hidden, None));
    let shown = Some(ElideText::new(name));
    let shown = text(commands, Val::Auto, (Visibility::Inherited, shown));
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 1.0,
                min_width: px(0),
                max_width: most,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[whole, shown])
        .id()
}

/// The gesture legend lives in the flexible title gap. It never consumes a
/// third grid row when teams are created, renamed or removed.
fn touch_legend(commands: &mut Commands, parent: Entity, kit: Kit, game: &GameSummary) {
    let lang = kit.lang();
    let gesture = if game.yours && game.setup.game_type.is_none() {
        Phrase::RoomTeamMoveHint
    } else {
        Phrase::RoomPlayerDetails
    };
    let portrait = parts::glyph_line(commands, kit, '\u{f05a}', gesture.text(lang), tokens::INK);
    commands.entity(parent).add_child(portrait);
    if game.places.is_some() && kit.m.frame == ShellFrame::Vast {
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

/// Makes `list` scroll, from where it was left.
fn scrolls(commands: &mut Commands, entity: Entity, list: List, scroll: &Scrolled) {
    commands
        .entity(entity)
        .insert((
            Scrollable(list),
            ScrollPosition(Vec2::new(0.0, scroll.get(list))),
        ))
        .entry::<Node>()
        .and_modify(|mut n| n.overflow = Overflow::scroll_y());
}

/// A list of its own for one half of the page.
fn scroller(commands: &mut Commands, list: List, scroll: &Scrolled) -> Entity {
    let entity = commands
        .spawn(Node {
            align_items: AlignItems::Start,
            ..default()
        })
        .id();
    scrolls(commands, entity, list, scroll);
    entity
}

/// A half of the page beside the other: `width` wide at most, or all that is
/// left where it names none.
fn half(commands: &mut Commands, columns: Entity, (width, most): (Val, Val)) -> Entity {
    let rest = width == Val::Auto;
    let half = commands
        .spawn((
            Node {
                width,
                max_width: most,
                flex_grow: f32::from(rest),
                flex_shrink: f32::from(rest),
                flex_basis: if rest { px(0) } else { Val::Auto },
                min_width: px(0),
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(columns).add_child(half);
    half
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
    let wide = matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast);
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
    // Two rows of seats, or four seats on a phone, need its height.
    let edge = kit.m.px(
        if seat::two_touch_rows(kit, game) || kit.m.on_a_phones_glass() {
            2.
        } else {
            8.
        },
    );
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
    let back = if wide {
        controls::button_with_icon(
            commands,
            kit,
            glyph::ARROW_LEFT,
            Phrase::ShellPlay.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Room(RoomPress::StepAway),
        )
    } else {
        let b = parts::icon_button(
            commands,
            kit,
            glyph::ARROW_LEFT,
            Press::Room(RoomPress::StepAway),
        );
        controls::attach_tooltip(commands, b, kit, Phrase::ShellPlay.text(lang));
        b
    };
    let name = if game.name.is_empty() {
        Phrase::RoomTitle.text(lang)
    } else {
        &game.name
    };
    let size = if phone {
        20.0_f32.max(kit.m.text)
    } else {
        kit.m.head
    };
    // On a touch screen the gesture instructions share the heading row.
    // Keep the text column independent of its own changing ellipsis.
    let most = if wide && kit.m.touch() {
        percent(25)
    } else if wide {
        percent(44)
    } else {
        Val::Auto
    };
    let named = table_name(commands, kit, name, size, Val::Auto);
    let heading = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 1.0,
                min_width: px(0),
                max_width: most,
                width: if wide && kit.m.touch() {
                    most
                } else {
                    Val::Auto
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(named)
        .id();
    let said = table_said(commands, kit, game);
    commands.entity(heading).add_child(said);
    if !kit.m.touch() && !game.name.is_empty() {
        commands.entity(named).insert((
            bevy::picking::hover::PickingInteraction::default(),
            Pickable::default(),
        ));
        controls::attach_tooltip(commands, named, kit, name);
    }
    crate::lobby::orders::stop(commands, back, &crate::lobby::orders::ROOM, "back");
    commands.entity(title).add_children(&[back, heading]);
    if !phone && game.locked {
        let b = crate::lobby::parts::badge_with(
            commands,
            kit,
            crate::lobby::parts::LOCK,
            Phrase::RoomPasswordSet.text(lang),
            tokens::GOLD,
        );
        commands.entity(title).add_child(b);
    }
    let reason = start_reason(state, game, lang);
    let gap = parts::grow(commands);
    if kit.m.touch() {
        touch_legend(commands, gap, kit, game);
    } else if wide {
        overview::status(commands, gap, kit, game, reason.as_deref());
    }
    commands.entity(title).add_child(gap);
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
        controls::button_with_icon(
            commands,
            kit,
            '\u{f2f5}',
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
        let (icon, label) = if state.invite_copied {
            (glyph::CHECK, Phrase::RoomInviteCopied.text(lang))
        } else {
            ('\u{f0c1}', Phrase::RoomCopyInvite.text(lang))
        };
        let action = Press::Room(RoomPress::CopyInvite(index));
        let invite = if wide {
            controls::button_with_icon(
                commands,
                kit,
                icon,
                label,
                Weight::Secondary,
                Live::Yes,
                None,
                action,
            )
        } else {
            let b = parts::icon_button(commands, kit, icon, action);
            controls::attach_tooltip(commands, b, kit, label);
            b
        };
        crate::lobby::orders::stop(commands, invite, &crate::lobby::orders::ROOM, "copy-invite");
        commands.entity(title).add_child(invite);
    }
    if crate::lobby::lan::at_a_party(state) {
        let party = parts::icon_button(
            commands,
            kit,
            glyph::LINK,
            Press::Lan(crate::lobby::lan::Act::Show),
        );
        controls::attach_tooltip(commands, party, kit, Phrase::LanTitle.text(lang));
        crate::lobby::orders::stop(commands, party, &crate::lobby::orders::ROOM, "copy-invite");
        commands.entity(title).add_child(party);
    }
    if game.yours {
        let label = Phrase::Start.text(lang);
        let live = reason.as_deref().map_or(Live::Yes, Live::No);
        let action = (Press::Room(RoomPress::StartRoom(index)), Lead);
        let start = if phone {
            controls::button(commands, kit, label, Weight::Primary, live, None, action)
        } else {
            let keys = if crate::shellkit::keys::mac() {
                "Cmd+Enter"
            } else {
                "Ctrl+Enter"
            };
            controls::button_with_icon(
                commands,
                kit,
                glyph::PLAY,
                label,
                Weight::Primary,
                live,
                Some(keys),
                action,
            )
        };
        crate::lobby::orders::stop(commands, start, &crate::lobby::orders::ROOM, "start");
        commands.entity(title).add_child(start);
    }

    // ---- the rail and the seats
    // The table's chat stands under the seats (`social::window::RoomChat`).
    // Beside the rail each half then scrolls by itself, so many seats and
    // deck warnings push neither the chat nor the rules away.
    let chat = state.room_chat.as_ref().filter(|chat| chat.game == game.id);
    let halves = side && chat.is_some();
    let columns = commands
        .spawn((Node {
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
            align_items: if halves {
                AlignItems::Stretch
            } else {
                AlignItems::Start
            },
            padding: UiRect::axes(if phone { px(4) } else { px_fixed(kit.m.body) }, px(0)),
            ..default()
        },))
        .id();
    let rail_width = if kit.m.frame == ShellFrame::Narrow {
        kit.m.px(254.)
    } else if side {
        percent(26)
    } else {
        percent(100)
    };
    let rail_most = if side && !phone {
        kit.m.px(380.0)
    } else {
        Val::Auto
    };
    let (rail_half, seat_half) = if halves {
        commands
            .entity(columns)
            .entry::<Node>()
            .and_modify(|mut n| n.flex_basis = px(0));
        commands.entity(columns).insert(Pickable::IGNORE);
        commands.entity(body).add_child(columns);
        (
            half(commands, columns, (rail_width, rail_most)),
            half(commands, columns, (Val::Auto, Val::Auto)),
        )
    } else {
        // Keep the seat targets in place even during the first layout pass of
        // a rebuild, before the scrollbar knows whether it needs to be drawn.
        scrolls(commands, columns, List::Table, scroll);
        crate::lobby::scrollbars::attach_slim_stable(commands, body, columns, m);
        (columns, columns)
    };
    let rail = commands
        .spawn((
            Role::Panel,
            Node {
                width: if halves { percent(100) } else { rail_width },
                max_width: if halves { Val::Auto } else { rail_most },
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
    if halves {
        let list = scroller(commands, List::RoomRules, scroll);
        commands.entity(list).add_child(rail);
        crate::lobby::scrollbars::attach_slim_stable_fitting(commands, rail_half, list, m);
    } else {
        commands.entity(rail_half).add_child(rail);
    }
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
    overview::counters(commands, rail, kit, game);
    let caption = crate::lobby::parts::caption(commands, kit, Phrase::RoomRules.text(lang));
    commands.entity(caption).insert(TextColor(tokens::GOLD));
    commands.entity(rail).add_child(caption);
    // The sentence under the table's name says what is played, by how many
    // and with how much life; of more than two formats it names the first two.
    let mut lines = Vec::new();
    let terms = game.rules.all();
    if terms.formats.len() > 2
        && !setup.two_headed_giant
        && let Some(admitted) = client_core::lobby::tablerules::formats_words(lang, &terms)
    {
        lines.push(('\u{f02d}', admitted));
    }
    let own = client_core::lobby::play::own::own_words(lang, game, true);
    lines.extend(own.into_iter().map(|said| ('\u{f1de}', said)));
    lines.push((
        '\u{f2f1}',
        Phrase::RulesMulligans.fill_count(lang, usize::from(setup.free_mulligans), &[]),
    ));
    if let Some(clock) = game.clock {
        lines.push((
            '\u{f017}',
            client_core::lobby::play::table_clock_label(lang, &lobby.clocks(), clock),
        ));
    }
    for (icon, line) in lines {
        overview::rule(commands, rail, kit, icon, &line);
    }
    rules::draw(commands, rail, state, kit, index, game);
    if game.setup.modes.same_deck {
        let label = if game.shared_deck.is_some() {
            Phrase::RoomSharedList
        } else {
            Phrase::RoomSharedWait
        };
        let note = parts::line(commands, kit, label.text(lang), kit.m.text, tokens::GOLD);
        commands.entity(rail).add_child(note);
    }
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
        if game.setup.game_type.is_none() {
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

    // Keep the host controls above the list. The rules rail scrolls on its
    // own and the same list is reachable under options on a phone.
    if let Some(deck) = &game.shared_deck {
        for (zone, rows) in [
            (Phrase::CommanderSection, &deck.commanders),
            (Phrase::ZoneDeck, &deck.cards),
            (Phrase::ZoneSideboard, &deck.sideboard),
        ] {
            if !rows.is_empty() {
                let heading =
                    parts::line(commands, kit, zone.text(lang), kit.m.small, tokens::GOLD);
                commands.entity(rail).add_child(heading);
                let list = parts::line(commands, kit, &rows.join("\n"), kit.m.small, tokens::INK);
                commands.entity(rail).add_child(list);
            }
        }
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
    if halves {
        let list = scroller(commands, List::Table, scroll);
        commands.entity(list).add_child(seats);
        crate::lobby::scrollbars::attach_slim_stable_fitting(commands, seat_half, list, m);
    } else {
        commands.entity(seat_half).add_child(seats);
    }
    if let Some(chat) = chat {
        let (parent, margin) = if halves {
            (seat_half, UiRect::top(px_fixed(kit.m.gap)))
        } else {
            let edge = if phone { px(4) } else { px_fixed(kit.m.body) };
            (body, UiRect::new(edge, edge, px_fixed(kit.m.gap), px(0)))
        };
        chat.keep_its_place(commands, parent, halves, margin);
    }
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
    if game.yours && state.teams_edit && game.setup.game_type.is_none() {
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
    // Over the chair's sheet, which opens it too.
    seat::picker::draw(commands, root, state, kit, scroll, index);
    rules::sheet(commands, root, state, kit);
    crate::lobby::play::sheet_over(commands, root, state, m, kit, scroll);
}
