//! Gateway context and quiet, list-local feedback for table discovery.
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::shellkit::prompt::Lead;

/// The row pitch, spacer and viewport must all count the same gap.
pub(super) const GAP: f32 = 8.;

/// Fixed virtual-list pitch, including the gap between entries.
pub(in crate::lobby) fn row_stride(m: &crate::shellkit::ShellMetrics) -> f32 {
    match m.frame {
        // Two lines, with who sits there beside the name.
        ShellFrame::Phone if m.on_a_phones_glass() => 68.,
        // Three lines of a phone's text, held to its floor in points.
        ShellFrame::Phone => 100.,
        ShellFrame::Compact => 80.,
        _ => 84.,
    }
}

fn panel(commands: &mut Commands, parent: Entity, kit: Kit) -> Entity {
    let panel = commands
        .spawn((
            Role::Panel,
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(kit.m.pad)),
                row_gap: kit.m.px(16.0),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(14)),
                ..default()
            },
            crate::shellkit::glass::pane(crate::shellkit::glass::Density::Reading),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(panel);
    panel
}

/// What the lane is there for: finding a table, or opening one.
pub(super) fn next_table(commands: &mut Commands, parent: Entity, state: &LobbyState, kit: Kit) {
    let lang = state.lobby.lang();
    let card = panel(commands, parent, kit);
    let title = parts::line(
        commands,
        kit,
        Phrase::DiscoveryChoose.text(lang),
        kit.m.head,
        tokens::INK,
    );
    commands.entity(card).add_child(title);
    // Where the modes' tiles follow, the lane has to fit without a scroll bar
    // in a small window; the two buttons say it there by themselves.
    if !state.draws_activities() {
        let help = Phrase::DiscoveryHelp.text(lang);
        let help = crate::shellkit::surfaces::prose(commands, kit, help, false);
        commands.entity(card).add_child(help);
    }
    let row = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px_fixed(kit.m.gap),
                row_gap: px_fixed(kit.m.gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(card).add_child(row);
    for button in [
        create_button(commands, state, kit),
        refresh_button(commands, state, kit),
    ] {
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.flex_grow = 1.0;
                node.flex_basis = kit.m.px(130.0);
            });
        commands.entity(row).add_child(button);
    }
    if let Some(reason) = starts_off(state, lang) {
        let why = crate::shellkit::surfaces::prose(commands, kit, &reason, false);
        commands.entity(card).add_child(why);
    }
}

/// Opens a table; says why where none can be opened.
pub(super) fn create_button(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let off = starts_off(state, lang);
    let create = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::PLUS,
        Phrase::CreateTableShort.text(lang),
        Weight::Primary,
        off.as_deref().map_or(Live::Yes, Live::No),
        None,
        (Press::Play(PlayPress::CreateTable), Lead),
    );
    if off.is_none() {
        commands
            .entity(create)
            .insert(super::super::hint::HoverHint(
                Phrase::CreateTable.text(lang).to_string(),
            ));
    }
    orders::stop(commands, create, &orders::PLAY, "create");
    create
}

/// Asks for the tables again.
pub(super) fn refresh_button(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let refresh = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::REFRESH,
        Phrase::DiscoveryRefreshShort.text(lang),
        Weight::Secondary,
        if state.lobby.busy() {
            Live::No(Phrase::DiscoveryLoading.text(lang))
        } else {
            Live::Yes
        },
        None,
        if state.feed_down {
            Press::Header(super::super::header::HeaderPress::RetryNow)
        } else {
            Press::Hub(HubPress::Refresh)
        },
    );
    if !state.lobby.busy() {
        commands
            .entity(refresh)
            .insert(super::super::hint::HoverHint(
                Phrase::DiscoveryRefresh.text(lang).to_string(),
            ));
    }
    orders::stop(commands, refresh, &orders::PLAY, "refresh");
    refresh
}

/// What the desktop has in this lane and a browser leaves out.
#[cfg(target_arch = "wasm32")]
pub(super) fn not_here(commands: &mut Commands, parent: Entity, kit: Kit) {
    let card = panel(commands, parent, kit);
    let said = Phrase::WebNotHere.text(kit.lang());
    let said = crate::shellkit::surfaces::prose(commands, kit, said, true);
    commands.entity(card).add_child(said);
}

/// Seat occupancy is a small structural diagram as well as a text count.
pub(super) fn seat_marks(commands: &mut Commands, parent: Entity, kit: Kit, game: &GameSummary) {
    let marks = parts::row(commands, kit, false);
    commands
        .entity(marks)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.column_gap = kit.m.px(4.0);
            n.width = kit.m.px(116.);
        });
    for seat in game.seats.iter().take(8) {
        let ink = if seat.open() {
            tokens::MUTED.with_alpha(0.26)
        } else if seat.kind == SeatKind::Ai {
            tokens::GOLD
        } else {
            tokens::ACCENT
        };
        let mark = commands
            .spawn((
                Node {
                    flex_grow: 1.,
                    flex_basis: px_fixed(0.),
                    height: kit.m.px(5.0),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(ink),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(marks).add_child(mark);
    }
    commands.entity(parent).add_child(marks);
}

/// Reserved list-local status row; becoming busy never moves the page header.
#[derive(Component)]
pub(crate) struct ListLoading;

#[derive(Component)]
pub(crate) struct LoadingDot(f32);

pub(super) fn loading_notice(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    state: &LobbyState,
    order: &[usize],
) {
    let lang = kit.lang();
    let row = parts::row(commands, kit, false);
    commands
        .entity(row)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.width = percent(100);
            node.height = kit.m.px(26.0);
            node.flex_shrink = 0.0;
        });
    let mut caption = Phrase::DiscoveryResults.fill(lang, &[&order.len().to_string()]);
    if kit.m.frame == ShellFrame::Phone {
        if state.play.sort != TableSort::default() {
            caption.push_str(" · ");
            caption.push_str(state.play.sort.phrase().text(lang));
        }
    } else if !order.is_empty() {
        let rooms = state.lobby.games();
        let waiting = order
            .iter()
            .filter(|&&i| rooms[i].state == "waiting")
            .count();
        let open = order
            .iter()
            .map(|&i| &rooms[i])
            .filter(|g| g.joinable())
            .flat_map(|g| &g.seats)
            .filter(|s| s.open())
            .count();
        caption.push_str("   ·   ");
        caption.push_str(&Phrase::ShellTablesWaiting.fill(lang, &[&waiting.to_string()]));
        caption.push_str("   ·   ");
        caption.push_str(Phrase::ShellOpenSeats.text(lang));
        caption.push(' ');
        caption.push_str(&open.to_string());
    }
    let summary = controls::label(commands, kit, &caption, kit.m.small, tokens::MUTED);
    commands.entity(summary).insert(Node {
        min_width: px_fixed(0.),
        overflow: Overflow::clip_x(),
        ..default()
    });
    let space = parts::grow(commands);
    commands.entity(row).add_children(&[summary, space]);
    let line = commands
        .spawn((
            ListLoading,
            Node {
                height: kit.m.px(26.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    for phase in [0.0, 1.0, 2.0] {
        let dot = commands
            .spawn((
                LoadingDot(phase),
                Node {
                    width: kit.m.px(5.0),
                    height: kit.m.px(5.0),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(tokens::ACCENT),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(line).add_child(dot);
    }
    let lang = kit.lang();
    let text = parts::line(
        commands,
        kit,
        Phrase::DiscoveryLoading.text(lang),
        kit.m.small,
        tokens::MUTED,
    );
    commands.entity(line).add_child(text);
    commands.entity(row).add_child(line);
    commands.entity(parent).add_child(row);
}

/// Delayed appearance and a short minimum dwell avoid spinner flashes on fast requests.
pub(in crate::lobby) fn animate_loading(
    time: Res<Time>,
    state: Res<LobbyState>,
    feed: Option<Res<super::super::feed::Feed>>,
    prefs: Res<crate::prefs::Prefs>,
    (mut elapsed, mut dwell): (Local<f32>, Local<f32>),
    mut notices: Query<&mut Visibility, With<ListLoading>>,
    mut dots: Query<(&LoadingDot, &mut BackgroundColor)>,
) {
    let pending = state.lobby.refreshing()
        || state.feed_down
        || feed.as_ref().is_some_and(|feed| feed.loading());
    if pending {
        *elapsed += time.delta_secs();
    } else {
        *elapsed = 0.0;
    }
    if *elapsed >= 0.15 {
        *dwell = 0.3;
    } else {
        *dwell = (*dwell - time.delta_secs()).max(0.0);
    }
    let visible = *dwell > 0.0;
    for mut notice in &mut notices {
        let want = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *notice != want {
            *notice = want;
        }
    }
    if !visible {
        return;
    }
    let still = prefs.all().reduce_motion;
    for (dot, mut color) in &mut dots {
        let alpha = if still {
            0.8
        } else {
            0.5 + 0.35 * (time.elapsed_secs() * 5.0 - dot.0).sin()
        };
        let next = tokens::ACCENT.with_alpha(alpha);
        if color.0 != next {
            color.0 = next;
        }
    }
}

/// What the question for a password stands before.
pub(in crate::lobby) struct Protected<'a> {
    /// The table's name.
    pub name: &'a str,
    /// Why the last try was refused, where the page behind does not say it.
    pub refused: Option<&'a str>,
    /// Whether Join can be pressed now.
    pub live: Live<'a>,
    pub join: Press,
    pub close: Press,
    /// The focus order of the sheet: `password`, `cancel` and `open`.
    pub order: &'static crate::shellkit::focus::TabOrder,
}

/// Ask only after choosing a protected table, leaving every listing column
/// aligned. A table and a draft ask with the same sheet.
pub(in crate::lobby) fn password_sheet(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    metrics: Metrics,
    kit: Kit,
    ask: Protected,
) {
    let lang = state.lobby.lang();
    let name = parts::line(commands, kit, ask.name, kit.m.head, tokens::INK);
    let input = text_field(
        commands,
        kit.fonts,
        metrics,
        Phrase::PlayPassword.text(lang),
        &FieldLook {
            buffer: state.lobby.buffer(Field::RoomPassword),
            focused: true,
            mask: Some(Masked {
                field: Some(Field::RoomPassword),
                shown: state.lobby.showing(Field::RoomPassword),
            }),
            press: Press::Shared(SharedPress::Focus(Field::RoomPassword)),
            lead: Some(parts::LOCK),
            hint: None,
            tail: None,
        },
    );
    let cancel = controls::button(
        commands,
        kit,
        Phrase::SheetCancel.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        ask.close,
    );
    let join = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::PLAY,
        Phrase::Join.text(lang),
        Weight::Primary,
        ask.live,
        Some("Enter"),
        ask.join,
    );
    orders::field(commands, input, ask.order, "password");
    orders::stop(commands, cancel, ask.order, "cancel");
    orders::stop(commands, join, ask.order, "open");
    let mut body = vec![name, input];
    if let Some(why) = ask.refused {
        body.push(parts::line(commands, kit, why, kit.m.text, palette::DANGER));
    }
    let surface = surfaces::sheet_box(
        commands,
        kit,
        SheetWidth::Small,
        Phrase::DiscoveryProtected.text(lang),
        &body,
        &[cancel, join],
    );
    let scrim = surfaces::sheet(commands, surface);
    commands.entity(scrim).insert(ask.close);
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    commands.entity(root).add_child(scrim);
}

/// A stable hover surface for one table entry.
#[derive(Component)]
pub(crate) struct TableCard;

type HoverCards<'w, 's> = Query<
    'w,
    's,
    (&'static crate::ambience::Feel, &'static mut BorderColor),
    (With<TableCard>, Changed<crate::ambience::Feel>),
>;

/// The rim follows the existing hover easing without moving the hit rectangle.
pub(in crate::lobby) fn hover_cards(mut cards: HoverCards<'_, '_>) {
    for (feel, mut border) in &mut cards {
        let next = BorderColor::all(
            tokens::BORDER
                .with_alpha(0.45)
                .mix(&tokens::ACCENT.with_alpha(0.75), feel.warmth.max(0.0)),
        );
        if *border != next {
            *border = next;
        }
    }
}
