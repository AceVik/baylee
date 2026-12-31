//! The window's frame: where it stands and how big, how it opens and
//! closes, the lobby's pill and the empty parts it is filled into.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;

/// Where the lobby's chat pill stands so it clears the memorial's caption,
/// which lies along the same bottom-left corner where the window is short
/// enough: beside it, ten pixels on. `None` where the caption is not there,
/// not laid out yet, or ends well above the pill.
///
/// The pill stood at 12 pixels whatever lay there, and covered half of
/// "Baylee · Forever loved" (seen 29.10.2026 at 1280 × 800).
pub(crate) fn pill_left(
    captions: &Query<
        (&ComputedNode, &UiGlobalTransform),
        With<crate::lobby::memorial::MemorialCaption>,
    >,
    window_h: f32,
) -> Option<Val> {
    /// How far above the window's bottom the caption may end and still
    /// share the pill's band.
    const BAND: f32 = 60.0;
    let (node, at) = captions.iter().next()?;
    let scale = node.inverse_scale_factor();
    let size = node.size() * scale;
    if size.x <= 0.0 {
        return None;
    }
    let centre = at.translation * scale;
    let bottom = centre.y + size.y * 0.5;
    (bottom > window_h - BAND).then_some(Val::Px(centre.x + size.x * 0.5 + 10.0))
}

/// The one unified chat window: in the lobby docked bottom-left (minimised
/// to its tab row, or hidden to the chat pill), and at the table docked on
/// the right above the bottom-right strip with a top-left resize handle.
#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::type_complexity
)]
// a Bevy system: each is what it draws from
pub(super) fn sync_lobby_window(
    mut commands: Commands,
    host: Res<SocialHost>,
    mut ui: ResMut<ChatUi>,
    fonts: Res<UiFonts>,
    (settings, phase, lobby, journey, destination): (
        Option<Res<crate::settings::ClientSettings>>,
        Option<Res<State<DuelPhase>>>,
        Option<Res<crate::lobby::LobbyState>>,
        Option<Res<crate::arrival::Journey>>,
        Option<Res<State<crate::lobby::destination::Destination>>>,
    ),
    (duel, texts, folds): (
        Option<Res<Duel>>,
        Option<Res<crate::cardtext::CardTexts>>,
        Option<Res<logpanel::LogFolds>>,
    ),
    (windows_q, scale, mut grounds): (
        Query<&Window>,
        Option<Res<UiScale>>,
        Query<&mut BackgroundGradient, With<LobbyChat>>,
    ),
    mut windows: ResMut<Windows>,
    mut roots: Query<
        (
            Entity,
            &mut Node,
            &mut Visibility,
            &mut Pop,
            &mut UiTransform,
        ),
        (With<LobbyChat>, Without<logpanel::virtual_list::LogSpacer>),
    >,
    mut lists: Query<(&mut LogFollow, &mut ScrollPosition), With<LogList>>,
    (nodes, captions, obstacles): (
        Query<&ComputedNode>,
        Query<(&ComputedNode, &UiGlobalTransform), With<crate::lobby::memorial::MemorialCaption>>,
        Query<
            (
                &ComputedNode,
                &UiGlobalTransform,
                Has<crate::hud::StackPanel>,
            ),
            Or<(With<crate::hud::StackPanel>, With<crate::hud::DrawerRoot>)>,
        >,
    ),
    mut spacers: Query<&mut Node, With<logpanel::virtual_list::LogSpacer>>,
    mut shape: Local<Option<LobbyShape>>,
    (zoom, sizing, placing, slide, prefs): (
        Res<super::super::zoom::Zoom>,
        Res<LobbyChatSizing>,
        Res<LobbyChatPlacing>,
        Option<Res<super::super::drawer::DrawerSlide>>,
        Option<Res<crate::prefs::Prefs>>,
    ),
    (kit, keys): (
        Option<Res<super::super::zoom::Shell>>,
        Option<Res<crate::softkeys::SoftKeyboard>>,
    ),
) {
    use crate::hud::motion;
    let _zoom = super::super::zoom::Scope::new(*zoom);
    let at_table = phase
        .as_ref()
        .is_some_and(|p| matches!(*p.get(), DuelPhase::Playing | DuelPhase::Finished));
    let arriving = journey.as_ref().is_some_and(|j| j.active())
        || phase
            .as_ref()
            .is_some_and(|p| *p.get() == DuelPhase::Opening)
        || (!at_table
            && lobby.as_ref().is_some_and(|l| {
                matches!(
                    l.lobby.screen(),
                    baylee_client_core::lobby::Screen::Seated(_)
                )
            }));
    let shell = !crate::lobby::destination::away(destination)
        && lobby.as_ref().is_some_and(|l| {
            (l.central_ready() && l.can_use_contacts())
                || !matches!(
                    l.lobby.screen(),
                    baylee_client_core::lobby::Screen::SignIn { .. }
                )
        });
    let ending = at_table && duel.as_ref().is_some_and(|d| d.ending().is_some());
    let Some(machine) = host
        .machine()
        .filter(|_| (at_table || shell) && !ending && !arriving)
    else {
        for (_, _, mut seen, _, _) in &mut roots {
            seen.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let room = ui.room.filter(|_| !at_table);
    let shown = ui.open;
    let frame = if at_table {
        Frame::Table
    } else if room.is_some() {
        Frame::Room
    } else {
        Frame::Lobby
    };
    let minimised = ui.minimised && !at_table;
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let window = windows_q
        .iter()
        .next()
        .map_or(Vec2::new(1280.0, 720.0), |w| {
            crate::hud::scale::desktop_space(w, scale.as_deref())
        });
    let drawer_room = slide.as_ref().map_or(0.0, |s| s.room(zoom.0));
    let avail_window = lobby_room(window, shown, drawer_room, zoom.0);
    // On a phone the open window is a sheet on the foot, from the header
    // down and as wide as the glass.
    let sheet = zoom.1.sheet && frame == Frame::Lobby && !minimised;
    let header = kit.map_or(0.0, |kit| kit.0.header);
    let across = zoom.1.sheet && at_table;
    let table = at_table.then(|| {
        let obstacles = obstacles.iter().filter_map(|(node, at, stack)| {
            let scale = node.inverse_scale_factor();
            (node.size().min_element() > 0.).then(|| {
                (
                    Rect::from_center_size(at.translation * scale, node.size() * scale),
                    stack,
                )
            })
        });
        place::table_room(window, drawer_room, across, duel.as_deref(), obstacles)
    });
    let size = if let Some(area) = table {
        let wanted = lobby_panel_size(
            sizing
                .resized
                .or(settings.as_deref().and_then(|s| s.chat_window)),
            avail_window,
            zoom.0,
        );
        crate::settings::ChatWindowSize {
            width: if across {
                area.width() / zoom.0
            } else {
                wanted.width.min(area.width() / zoom.0)
            },
            height: if across {
                area.height() / zoom.0
            } else {
                wanted.height.min(area.height() / zoom.0)
            },
        }
    } else if sheet {
        crate::settings::ChatWindowSize {
            width: window.x / zoom.0,
            height: (avail_window.y - header - 4.0) / zoom.0,
        }
    } else if let Some(room) = room {
        crate::settings::ChatWindowSize {
            width: room.width() / zoom.0,
            height: room.height() / zoom.0,
        }
    } else {
        lobby_panel_size(
            sizing
                .resized
                .or(settings.as_deref().and_then(|s| s.chat_window)),
            avail_window,
            zoom.0,
        )
    };
    let (unread, urgent) = machine.unread_where(&TabFilter::standard(ChatTab::All));
    // Only the pill shows the count: an open panel is not drawn again for
    // a line arriving (its list is), nor for the drawer moving it aside.
    // A panel that shuts keeps the place it stood in until it is gone.
    let place_tag = if room.is_some() {
        2
    } else {
        u32::from(at_table)
    };
    let now = if shown {
        (true, minimised, false, 0, place_tag)
    } else {
        (false, false, urgent, unread, place_tag)
    };
    let full = shown && !minimised;
    let want_h = if full || room.is_some() {
        zpx(size.height)
    } else {
        Val::Auto
    };
    let want_w = if shown { zpx(size.width) } else { Val::Auto };

    let (left, right, bottom, radius, border) = if let Some(room) = room {
        (
            Val::Px(room.min.x),
            Val::Auto,
            Val::Px(window.y - room.max.y),
            BorderRadius::all(Val::Px(frame.radius())),
            UiRect::all(zpx(1.0)),
        )
    } else if let Some(area) = table {
        (
            if across { px(area.min.x) } else { Val::Auto },
            if across {
                Val::Auto
            } else {
                px(window.x - area.max.x)
            },
            px(window.y - area.max.y),
            BorderRadius::all(Val::Px(frame.radius())),
            UiRect::all(zpx(1.0)),
        )
    } else {
        // Where the player put it, held inside the screen every frame; a
        // minimised window's head docks on the foot where it stood.
        let place = lobby_panel_place(
            placing
                .placed
                .or(settings.as_deref().and_then(|s| s.chat_window_at))
                .filter(|_| !zoom.1.sheet),
            size,
            avail_window,
            zoom.0,
        );
        let floats = shown && !sheet;
        let left = if sheet {
            zpx(0.)
        } else if shown {
            zpx(place.left)
        } else {
            pill_left(&captions, window.y).unwrap_or(zpx(196.0))
        };
        (
            left,
            Val::Auto,
            zpx(if floats { place.bottom } else { 0.0 }),
            // A phone sheet alone reaches the foot.
            if floats {
                BorderRadius::all(Val::Px(Frame::Lobby.radius()))
            } else {
                BorderRadius::top(Val::Px(Frame::Lobby.radius()))
            },
            if shown {
                UiRect::all(zpx(1.0))
            } else {
                UiRect::ZERO
            },
        )
    };
    // While the system's keyboard writes for the chat the window stands on it,
    // no taller than what is left under the header; its head makes room for the
    // lines above what is written, and for the hits of a search the box to write
    // in does as well.
    #[allow(clippy::cast_precision_loss)] // a screen's height
    let covered = windows_q.iter().next().zip(keys).map_or(0.0, |(w, keys)| {
        let pixels = w.scale_factor() * scale.as_deref().map_or(1.0, |s| s.0);
        keys.covers_the_chat() as f32 / pixels.max(f32::EPSILON)
    });
    let raised = covered > 0.0 && full;
    let (bottom, want_h) = if raised {
        let foot = match bottom {
            Val::Px(foot) => foot.max(covered),
            _ => covered,
        };
        let room = window.y - foot - if sheet { header + 4.0 } else { 8.0 };
        let height = match want_h {
            Val::Px(height) => height.min(room),
            _ => room,
        };
        (Val::Px(foot), Val::Px(height.max(1.0)))
    } else {
        (bottom, want_h)
    };
    let searches = raised && ui.field == Field::History;
    let untabbed = searches || raised && ui.field == Field::Composer;
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let opening_transform = {
        let s = if still { 1.0 } else { motion::opening(0.0) };
        UiTransform {
            scale: Vec2::splat(s),
            translation: if at_table && !across {
                motion::from_bottom_right(s)
            } else {
                motion::from_bottom_left(s)
            },
            ..default()
        }
    };
    // Screens with a top header (`Screen::Table`, `Screen::Build`, Central hub)
    // already carry `HeaderPress::Chat` in the navbar, and `Screen::Seated` /
    // `DuelPhase::Opening` stand under the arrival cover (`arriving` above), so
    // no floating closed pill is shown over the viewport.
    let root = if let Some((root, ..)) = roots.iter().next() {
        root
    } else {
        let initial_vis = if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let spawned = commands
            .spawn((
                LobbyChat,
                ChatSurface,
                RelativeCursorPosition::default(),
                Node {
                    position_type: PositionType::Absolute,
                    bottom,
                    left,
                    right,
                    width: want_w,
                    height: want_h,
                    flex_direction: FlexDirection::Column,
                    border,
                    border_radius: radius,
                    overflow: Overflow::clip(),
                    ..default()
                },
                opening_transform,
                BackgroundColor(Color::NONE),
                crate::shellkit::glass::ground_of(
                    frame.inks().hour.look(),
                    crate::shellkit::glass::Density::Solid,
                ),
                crate::shellkit::glass::rim_of(frame.inks().hour.look()),
                elevation(),
                stacked(0),
                initial_vis,
                Pop::default(),
            ))
            .id();
        if at_table && !shown {
            *shape = Some(now);
            windows.lobby = Drawn::default();
            return;
        }
        spawned
    };
    if let Ok((_, mut node, mut seen, mut pop, mut transform)) = roots.get_mut(root) {
        // A panel that was closed shrinks away as it was drawn, and only
        // then becomes the pill (in the lobby) or hides (at the table).
        let was_open = shape.is_some_and(|s| s.0);
        let same_place = shape.is_some_and(|s| s.4 == place_tag);
        if was_open && !shown && same_place {
            if !pop.closing {
                *pop = Pop::CLOSING;
            }
            if pop.t < 1.0 {
                seen.set_if_neq(Visibility::Visible);
                return;
            }
        }
        if at_table && !shown {
            if *shape != Some(now) {
                *shape = Some(now);
                commands.entity(root).despawn_children();
                windows.lobby = Drawn::default();
            }
            seen.set_if_neq(Visibility::Hidden);
            return;
        }
        seen.set_if_neq(if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        let grew = !at_table && shape.is_some_and(|s| !s.0 && unread > s.3);
        if *shape != Some(now) && (was_open != shown || !same_place || grew || shape.is_none()) {
            // In the waiting room it is part of the page and is simply there.
            (*pop, *transform) = if room.is_some() {
                (Pop::STANDING, UiTransform::default())
            } else {
                (Pop::OPENING, opening_transform)
            };
        } else if pop.closing && shown {
            // Opened again while it shrank: it grows back from there.
            *pop = Pop::OPENING;
        }
        if node.height != want_h {
            node.height = want_h;
        }
        if node.width != want_w {
            node.width = want_w;
        }
        if node.left != left {
            node.left = left;
        }
        if node.right != right {
            node.right = right;
        }
        if node.bottom != bottom {
            node.bottom = bottom;
        }
        if node.border_radius != radius {
            node.border_radius = radius;
        }
        if node.border != border {
            node.border = border;
        }
    }
    let ground = crate::shellkit::glass::ground_of(
        frame.inks().hour.look(),
        crate::shellkit::glass::Density::Solid,
    );
    if let Ok(mut worn) = grounds.get_mut(root)
        && *worn != ground
    {
        *worn = ground;
    }
    let format = (
        lang as u8,
        zoom.0.to_bits(),
        zoom.1.sheet,
        key_of(&(&machine.me().gateway, &machine.me().tag)),
    );
    let drawn = &mut windows.bypass_change_detection().lobby;
    let fold = shape.is_none_or(|old| old.1 != minimised);
    let mount = drawn.root != Some(root)
        || drawn.format != Some(format)
        || shape.is_none_or(|old| old.0 != shown || old.4 != place_tag || !shown && old != now);
    *shape = Some(now);
    if mount {
        commands.entity(root).despawn_children();
        *drawn = Drawn {
            root: Some(root),
            format: Some(format),
            ..default()
        };
        if !shown {
            let pill = chat_pill(&mut commands, &fonts, lang, unread, urgent);
            commands.entity(root).add_child(pill);
            return;
        }
        let ids = skeleton(&mut commands, &fonts, frame, lang);
        let rail = commands
            .spawn(Node {
                width: if across {
                    percent(100)
                } else {
                    zpx(if sheet { 52. } else { 56. })
                },
                height: if across { zpx(48.) } else { Val::Auto },
                flex_shrink: 0.,
                flex_direction: if across {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                ..default()
            })
            .id();
        let column = commands
            .spawn(Node {
                flex_grow: 1.,
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                min_height: px(0),
                border: if across {
                    UiRect::top(zpx(1.))
                } else {
                    UiRect::left(zpx(1.))
                },
                ..default()
            })
            .insert(BorderColor::all(frame.inks().line))
            .add_children(&[ids.head, ids.sub, ids.body, ids.composer])
            .id();
        commands.entity(ids.body).add_child(ids.note);
        let row = commands
            .spawn(Node {
                width: percent(100),
                flex_direction: if across {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                flex_grow: 1.,
                min_height: px(0),
                ..default()
            })
            .add_children(&[rail, column])
            .id();
        commands.entity(root).add_child(row);
        if room.is_none() && !sheet && !across {
            let handle = resize::handle_for(&mut commands, frame);
            commands.entity(root).add_child(handle);
        }
        drawn.head = Some(ids.head);
        drawn.rail = Some(rail);
        drawn.body = Some(ids.body);
        drawn.sub = Some(ids.sub);
        drawn.note = Some(ids.note);
        drawn.list = Some(ids.list);
        drawn.composer = Some(ids.composer);
    }
    if !shown {
        return;
    }
    if mount || fold {
        for e in [drawn.rail, drawn.body].into_iter().flatten() {
            display(&mut commands, e, !minimised);
        }
    }
    if drawn.headless != untabbed
        && let Some(head) = drawn.head
    {
        drawn.headless = untabbed;
        commands
            .entity(head)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.display = if untabbed {
                    Display::None
                } else {
                    Display::Flex
                };
            });
    }
    // A tab press or submit asks to see the end once. Leaving this set
    // would pull someone reading older messages down on every arrival.
    if ui.follow
        && let Some(list) = drawn.list
        && let Ok((mut follow, _)) = lists.get_mut(list)
    {
        follow.stuck = true;
        ui.follow = false;
    }
    drawn.still = still;
    drawn.editor.searches = searches;
    fill(
        &mut commands,
        &fonts,
        lang,
        machine,
        host.vault.sync_status(),
        host.trouble(ui.tab()),
        &ui,
        duel.as_deref(),
        texts.as_deref(),
        frame,
        size.width,
        drawn,
        &mut lists,
        &nodes,
        &mut spacers,
        folds.as_deref(),
    );
}

/// What the panel's frame was drawn as: open, minimised, a whisper
/// waiting, the unread count, and where: 0 in the lobby, 1 over the table,
/// 2 in the waiting room.
pub(super) type LobbyShape = (bool, bool, bool, u32, u32);

/// The chat window's opening and closing, on [`crate::hud::motion`]'s
/// curve: it grows from the bottom-left corner in the lobby (or bottom-right
/// at the table), and shrinks back into it.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Pop {
    /// How far it is, 0 → 1.
    pub(crate) t: f32,
    /// Shrinking away rather than growing.
    pub(crate) closing: bool,
}

impl Pop {
    pub(super) const OPENING: Self = Self {
        t: 0.0,
        closing: false,
    };
    pub(super) const STANDING: Self = Self {
        t: 1.0,
        closing: false,
    };
    pub(super) const CLOSING: Self = Self {
        t: 0.0,
        closing: true,
    };
}

impl Default for Pop {
    fn default() -> Self {
        Self::OPENING
    }
}

/// Moves each [`Pop`] a frame on (`reduce_motion`: to its end at once).
pub(crate) fn pop_the_lobby_chat(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    phase: Option<Res<State<DuelPhase>>>,
    zoom: Res<super::super::zoom::Zoom>,
    mut roots: Query<(&mut Pop, &mut UiTransform)>,
) {
    use crate::hud::motion;
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let at_table =
        phase.is_some_and(|p| matches!(*p.get(), DuelPhase::Playing | DuelPhase::Finished));
    for (mut pop, mut transform) in &mut roots {
        if pop.t >= 1.0 && !pop.closing && transform.scale == Vec2::ONE {
            continue;
        }
        let span = if pop.closing {
            motion::ZOOM_OUT
        } else {
            motion::ZOOM_IN
        };
        let t = motion::step(pop.t, span, time.delta_secs(), still);
        if (t - pop.t).abs() > f32::EPSILON {
            pop.t = t;
        }
        let scale = if pop.closing {
            motion::shutting(pop.t)
        } else {
            motion::opening(pop.t)
        };
        let scale = if pop.t >= 1.0 && !pop.closing {
            1.0
        } else {
            scale
        };
        transform.scale = Vec2::splat(scale);
        transform.translation = if at_table && !zoom.1.sheet {
            motion::from_bottom_right(scale)
        } else {
            motion::from_bottom_left(scale)
        };
    }
}

/// The saved size and the space available are applied by `lobby_panel_size`.
pub(crate) fn lobby_panel_height(_: f32) -> f32 {
    440.0
}

/// The lobby's chat pill: in the bottom-left corner, with a numbered badge
/// dot (`1`..`99`, `99+`) when unread messages are waiting.
pub(super) fn chat_pill(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    unread: u32,
    urgent: bool,
) -> Entity {
    let label = ChatPhrase::ChatTitle.text(lang).to_string();
    let tip = if unread > 0 {
        ChatPhrase::ChatDoor.fill(lang, &[&unread.to_string()])
    } else {
        label.clone()
    };
    let border = if urgent {
        rows::WHISPER_INK
    } else {
        rows::GLASS_EDGE
    };
    let ground = rows::PILL_GLASS;
    let pill = commands
        .spawn((
            UiButton,
            ChatPress::Restore,
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: zpx(8.0),
                padding: UiRect::axes(zpx(14.0), zpx(8.0)),
                margin: UiRect::bottom(zpx(12.0)),
                border: UiRect::all(zpx(1.0)),
                border_radius: BorderRadius::all(zpx(18.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(border),
            crate::shellkit::surfaces::elevation_control(),
            Feel::new(ground),
            super::super::hint_bundle(tip),
            children![
                (
                    Text::new(glyph::CHAT.to_string()),
                    icon_tf(fonts, z(13.0)),
                    TextColor(LOBBY_INKS.ink),
                    Pickable::IGNORE,
                ),
                (
                    Text::new(label),
                    tf_bold(fonts, z(13.0)),
                    TextColor(LOBBY_INKS.ink),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id();
    if unread > 0 {
        let dot = count_pill(commands, fonts, unread, urgent, &LOBBY_INKS);
        commands.entity(pill).add_child(dot);
    }
    let rim = commands
        .spawn(super::super::glass::layer(
            LOBBY_INKS.hour,
            super::super::glass::Glass::Panel,
            zpx(18.0),
        ))
        .id();
    commands.entity(pill).add_child(rim);
    pill
}

#[derive(Component, Default)]
pub(super) struct Floating {
    shown: bool,
    unseen: bool,
    t: f32,
}

pub(super) fn float_in(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    lists: Query<&LogFollow, With<LogList>>,
    mut pills: Query<(
        Entity,
        &Node,
        &mut Floating,
        &mut UiTransform,
        Has<fade::Fade>,
    )>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let unseen = lists.iter().any(|f| f.unseen);
    for (e, node, mut pill, mut at, fading) in &mut pills {
        let visible = node.display != Display::None;
        // The small return arrow can already be up before the first
        // new line below the fold gives it a label.
        let first = unseen && !pill.unseen;
        if unseen != pill.unseen {
            pill.unseen = unseen;
        }
        if visible != pill.shown || (visible && first) {
            pill.shown = visible;
            pill.t = if still { 1. } else { 0. };
            if visible && !still && !fading {
                commands.entity(e).insert(fade::Fade::enter(0.18));
            }
        } else if visible && pill.t < 1. {
            pill.t = crate::hud::motion::step(pill.t, 0.18, time.delta_secs(), still);
        } else {
            continue;
        }
        at.translation = Val2::px(0., 8. * baylee_client_kit::glide::remaining(pill.t));
    }
}

#[derive(Component)]
pub(super) struct Below;

pub(super) fn count_below(
    mut labels: Query<(&mut Text, &mut Node), With<Below>>,
    lists: Query<&LogFollow, With<LogList>>,
    mut windows: ResMut<Windows>,
) {
    let count = &mut windows.bypass_change_detection().lobby.below;
    if lists.iter().all(|l| l.stuck) {
        *count = 0;
    }
    for (mut text, mut style) in &mut labels {
        if *count == 0 && text.0.is_empty() {
            continue;
        }
        let label = match *count {
            0 => String::new(),
            1..=99 => count.to_string(),
            _ => String::from("99+"),
        };
        if text.0 != label {
            style.display = if label.is_empty() {
                Display::None
            } else {
                Display::Flex
            };
            text.0 = label;
        }
    }
}

/// The four parts of a window, spawned empty.
pub(super) struct Skeleton {
    pub(super) head: Entity,
    sub: Entity,
    note: Entity,
    list: Entity,
    pub(super) composer: Entity,
    body: Entity,
}

#[allow(clippy::too_many_lines)] // one window's parts, top to bottom
pub(super) fn skeleton(
    commands: &mut Commands,
    fonts: &UiFonts,
    frame: Frame,
    lang: Lang,
) -> Skeleton {
    let inks = frame.inks();
    let head = commands
        .spawn((
            Part::Head,
            ZIndex(1),
            Node {
                height: zpx(frame.row_h()),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                padding: UiRect::horizontal(zpx(if super::super::zoom::a_sheet() {
                    4.
                } else {
                    8.
                })),
                border: UiRect::bottom(zpx(1.0)),
                // The window's clip is a rectangle: the head rounds its own
                // top to the window's inner corner (its radius less the
                // border).
                border_radius: BorderRadius::top(Val::Px(frame.radius() - 1.0)),
                ..default()
            },
            // The glass lets a little of the scene through. Back the controls
            // with its top tint so a change behind them cannot flash.
            BackgroundColor(inks.hour.look().glass[0].with_alpha(1.)),
            BorderColor::all(inks.line),
        ))
        .id();
    if frame == Frame::Lobby && !super::super::zoom::a_sheet() {
        // The lobby's window moves by its head (`place`): its free band
        // takes the pointer, its tabs and tools stay presses.
        commands
            .entity(head)
            .insert((place::MoveHandle, Pickable::default()));
    }
    let sub = commands
        .spawn((
            Part::Sub,
            ZIndex(1),
            Node {
                display: Display::None,
                height: fpx(SUB_H),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::horizontal(zpx(logpanel::LOG_PAD)),
                border: UiRect::bottom(zpx(1.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(inks.line),
        ))
        .id();
    let note = commands
        .spawn((
            Part::Note,
            ZIndex(5),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                top: px(0),
                left: px(0),
                right: px(0),
                padding: UiRect::axes(zpx(12.), zpx(3.)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(inks.ground.with_alpha(0.98)),
        ))
        .id();
    let body = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                flex_grow: 1.0,
                min_height: zpx(0.0),
                padding: UiRect::axes(zpx(8.), zpx(4.)),
                ..default()
            },
            BackgroundColor(inks.ground.with_alpha(1.)),
        ))
        .id();
    let list = commands
        .spawn((
            Part::List,
            LogList,
            RelativeCursorPosition::default(),
            logpanel::Borrowed,
            LogFollow::default(),
            crate::hud::Scrolls,
            ScrollPosition::default(),
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                min_width: zpx(0.0),
                padding: UiRect {
                    top: px(0.),
                    ..UiRect::axes(zpx(4.), zpx(8.))
                },
                overflow: Overflow::scroll_y(),
                ..default()
            },
        ))
        .id();
    // Ease clipped letters into the ground while the first complete line
    // stays clear. The scrollbar has its own right margin.
    let shade = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                left: zpx(8.),
                right: zpx(16.),
                height: zpx(10.),
                ..default()
            },
            Pickable::IGNORE,
            ZIndex(1),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                inks.ground.with_alpha(1.).into(),
                inks.ground.with_alpha(1.).into(),
                inks.ground.with_alpha(0.97).into(),
                inks.ground.with_alpha(0.).into(),
            ])),
        ))
        .id();
    commands.entity(body).add_child(shade);
    let (track, thumb) = logpanel::scrollbar_parts(
        commands,
        list,
        (Color::NONE, Color::NONE),
        logpanel::at_rest,
    );
    commands
        .entity(track)
        .insert((
            ChatScrollbar,
            Visibility::Hidden,
            RelativeCursorPosition::default(),
        ))
        .entry::<Node>()
        .and_modify({
            let width = zpx(4.);
            move |mut node| node.width = width
        });
    commands.entity(thumb).insert(Thumb {
        list,
        ink: inks.soft,
        last: None,
        hold: 0.,
    });
    let pill = commands
        .spawn((
            logpanel::LogNewBelow,
            Floating::default(),
            UiButton,
            ZIndex(6),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                right: zpx(16.),
                bottom: zpx(12.),
                min_width: fpx(36.),
                height: fpx(36.),
                padding: UiRect::horizontal(zpx(10.)),
                column_gap: zpx(5.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                border: UiRect::all(zpx(1.)),
                ..default()
            },
            BackgroundColor(inks.ground.with_alpha(1.)),
            BorderColor::all(inks.accent),
            super::super::hint_bundle(baylee_client_core::i18n::Phrase::GameLogLatest.text(lang)),
            children![
                (
                    logpanel::LogPillWords { unseen: true },
                    Text::new(ChatPhrase::NewMessagesBelow.text(lang)),
                    tf_bold(fonts, z(11.)),
                    TextColor(inks.ink),
                    Pickable::IGNORE,
                ),
                (
                    Text::new(glyph::CHEVRON_DOWN.to_string()),
                    icon_tf(fonts, z(13.)),
                    TextColor(inks.accent),
                    Pickable::IGNORE
                ),
                (
                    Below,
                    Text::default(),
                    tf_bold(fonts, z(11.)),
                    TextColor(crate::shellkit::tokens::INK_ON_LIGHT),
                    Pickable::IGNORE,
                    Node {
                        display: Display::None,
                        position_type: PositionType::Absolute,
                        top: zpx(-6.),
                        right: zpx(-6.),
                        padding: UiRect::horizontal(zpx(5.)),
                        min_width: zpx(head::COUNT_PILL),
                        height: zpx(head::COUNT_PILL),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(crate::shellkit::tokens::GOLD)
                ),
            ],
        ))
        .observe(
            |mut click: On<bevy::picking::events::PointerClick>,
             mut lists: Query<&mut LogFollow, With<LogList>>| {
                click.propagate(false);
                for mut follow in &mut lists {
                    follow.stuck = true;
                }
            },
        )
        .id();
    commands.entity(body).add_children(&[list, track, pill]);
    let composer = commands
        .spawn((
            Part::Composer,
            ZIndex(1),
            Node {
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                border: UiRect::top(zpx(1.0)),
                ..default()
            },
            // The foot of a sheet: its wash and its rule.
            BackgroundColor(crate::shellkit::surfaces::FOOT_WASH),
            BorderColor::all(inks.line),
        ))
        .id();
    Skeleton {
        head,
        sub,
        note,
        list,
        composer,
        body,
    }
}
