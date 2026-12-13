//! The friends drawer (the beta.8 social design §11.3): requests, table and
//! group invites, friends by presence (where they are: playing, waiting, at
//! a table), groups, recent players, blocked players, adding by name, the
//! status menu and the door to the chat's privacy settings.
//!
//! One overlay for the lobby and the table, sliding in from the right
//! (`Z_MENU`'s place on the global ladder); `f` is unbound at the table
//! (`Action::Friends`), `/friends` and the chat's head open it too.

use super::zoom::{z, zpx};
use crate::ui_button::{Clicks, UiButton};
use baylee_client_core::i18n::Lang;
use baylee_client_core::social::presence::Choice;
use baylee_client_core::social::{ChatPhrase, ChatTab, Intent, place_name};
use baylee_protocol::social::{Place, Shown};
use bevy::prelude::*;
use bevy::ui::{RelativeCursorPosition, ScrollPosition};

use super::window::ChatSurface;
use super::{ChatUi, Entry, Field, SocialHost, UiAsk};
use crate::ambience::Feel;
use crate::hud::{UiFonts, glyph, icon_tf, palette, tf, tf_bold, tf_italic};
use crate::shellkit::controls::{self, Live, Weight};
use crate::shellkit::surfaces::{self, SheetHeader};
use crate::shellkit::{px_fixed, tokens};

/// The drawer's width.
const WIDTH: f32 = 340.0;

/// The drawer's root.
#[derive(Component)]
pub(crate) struct Drawer;

/// The floating friends button (lobby, bottom-right beside the chat pill).
#[derive(Component)]
pub(crate) struct FriendsDoor;

/// A press in the drawer.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub(crate) enum DrawerPress {
    Toggle,
    Close,
    Find,
    Add(String),
    Accept(String),
    Decline(String),
    Cancel(String),
    Whisper(String),
    Watch(String),
    /// Sit down at the table a friend waits at (`Intent::Join`).
    Join(String),
    InviteToTable(String),
    More(String),
    Nickname(String),
    Safety(String),
    Unfriend(String),
    Block(String),
    Unblock(String),
    AddRecent(String),
    JoinGroup(String),
    DeclineGroup(String),
    OpenGroup(String),
    GroupMore(String),
    RenameGroup(String),
    InviteToGroup(String),
    LeaveGroup(String),
    DeleteGroup(String),
    AnswerInvite(String, bool),
    NewGroup,
    /// Opens the status menu ([`STATUS_MENU`]).
    Status,
    /// A choice in the status menu.
    Choose(Choice),
    /// Do not disturb in the status menu, on or off.
    Quiet(bool),
    Privacy,
    Entry,
    EntryOk,
    EntryCancel,
}

/// The key of the player's own status menu in `ChatUi::drawer_menu`, beside
/// a friend's tag (hex) and a group's `grp:{id}`.
const STATUS_MENU: &str = "status";

/// The drawer's scrollbar track, shown only when `DrawerList` overflows.
#[derive(Component)]
struct DrawerScrollbar(Entity);

/// Target key on a friend (`tag`) or group (`grp:{id}`) row in the drawer:
/// right-clicking the row or pressing its `...` button opens [`DrawerContextMenu`].
#[derive(Component, Clone, Debug)]
struct DrawerRowTarget(String);

/// The floating context menu for a friend or group in the drawer.
#[derive(Component)]
pub(crate) struct DrawerContextMenu;

/// Smooth pop-in animation progress (`0.0..=1.0`) for [`DrawerContextMenu`].
#[derive(Component)]
struct DrawerMenuAnim(f32);

/// Where [`DrawerContextMenu`] was opened, in logical window pixels.
#[derive(Resource, Default, Clone, Copy)]
struct DrawerMenuAt(Vec2);

/// Installs the drawer.
pub(crate) fn install(app: &mut App) {
    crate::ui_button::install(app);
    app.init_resource::<DrawerSlide>()
        .init_resource::<DrawerMenuAt>()
        .add_systems(
            Update,
            (
                drawer_follows_the_room,
                asks,
                drawer_row_clicks
                    .run_if(resource_exists::<Messages<bevy::picking::events::PointerClick>>),
                presses,
                sync_door,
                sync_drawer,
                sync_context_menu,
                animate_context_menu,
            )
                .chain()
                .run_if(resource_exists::<UiFonts>),
        )
        // After every rebuild of the frame and before the layout: a shell the
        // lobby stood up again this frame is squeezed before it is ever laid
        // out at full width under the drawer (measured: one frame of it on
        // every lobby press, paused-clock diff, 13.10.).
        .add_systems(
            PostUpdate,
            (slide_the_drawer, clear_the_lane)
                .chain()
                .before(bevy::ui::UiSystems::Prepare)
                .before(bevy::ui::UiSystems::Layout)
                .before(bevy::ui::UiSystems::Stack)
                .run_if(resource_exists::<UiFonts>),
        )
        .add_systems(
            PostUpdate,
            show_drawer_scrollbar
                .after(bevy::ui::UiSystems::Layout)
                .run_if(resource_exists::<UiFonts>),
        );
}

/// Shows the drawer's scrollbar track only when its list overflows vertically.
/// Uses `Visibility` rather than `Display` so toggling the scrollbar never
/// changes the list's horizontal width or triggers a layout oscillation.
#[allow(clippy::type_complexity)]
fn show_drawer_scrollbar(
    mut bars: Query<(&DrawerScrollbar, &mut Visibility), Without<crate::hud::LogPanel>>,
    mut extra: Query<
        (&crate::hud::logpanel::OnDemandScrollbar, &mut Visibility),
        (Without<DrawerScrollbar>, Without<crate::hud::LogPanel>),
    >,
    lists: Query<&ComputedNode>,
) {
    for (bar, mut vis) in &mut bars {
        let Ok(list) = lists.get(bar.0) else {
            continue;
        };
        let needed = list.content_size.y > list.size.y + 1.0;
        let want = if needed {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        vis.set_if_neq(want);
    }
    crate::hud::logpanel::sync_on_demand_scrollbars(&mut extra, &lists);
}

/// How far the drawer is in: 0 shut, 1 open (eased when drawn).
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub(crate) struct DrawerSlide(pub f32);

impl DrawerSlide {
    /// The room it takes from the right edge now, in UI pixels at `zoom`.
    pub(crate) fn room(self, zoom: f32) -> f32 {
        (self.0.clamp(0.0, 1.0) * WIDTH * zoom).round()
    }
}

/// A node of the lobby's that gave the drawer its room, and the width and
/// right margin it had before. The margin too: a screen centred by its
/// margins (`UiRect::horizontal(Val::Auto)`) that got a zero back on the
/// right stood pushed to the right edge once the drawer had been open
/// (owner, 02.12.2026: "die Mitte ... driftet nach rechts ab").
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Squeezed {
    width: Val,
    right: Val,
}

/// The friends list, open by default in the lobby, steps aside as soon as a
/// game starts (before the loading screen `Screen::Seated` / `DuelPhase::Opening`)
/// and comes back with the lobby; if the player expands it during the loading
/// screen, it stays open while loading and steps aside again when the 3D table
/// (`DuelPhase::Playing`) opens.
fn drawer_follows_the_room(
    phase: Option<Res<State<crate::DuelPhase>>>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
    mut ui: ResMut<ChatUi>,
    mut was_starting: Local<Option<bool>>,
    mut was_table: Local<Option<bool>>,
    mut reopen: Local<bool>,
) {
    let seated = lobby.is_some_and(|l| {
        matches!(
            l.lobby.screen(),
            baylee_client_core::lobby::Screen::Seated(_)
        )
    });
    let phase_now = phase.map_or(crate::DuelPhase::Closed, |p| *p.get());
    let starting_or_playing = seated || phase_now != crate::DuelPhase::Closed;
    let on_table = matches!(
        phase_now,
        crate::DuelPhase::Playing | crate::DuelPhase::Finished
    );
    if *was_starting != Some(starting_or_playing) {
        match (*was_starting, starting_or_playing) {
            (Some(false), true) => {
                *reopen = ui.drawer;
                if ui.drawer {
                    ui.drawer = false;
                }
            }
            (Some(true), false) => {
                if *reopen && !ui.drawer {
                    ui.drawer = true;
                }
                *reopen = false;
            }
            _ => {}
        }
        *was_starting = Some(starting_or_playing);
    }
    if *was_table != Some(on_table) {
        if *was_table == Some(false) && on_table && ui.drawer {
            ui.drawer = false;
        }
        *was_table = Some(on_table);
    }
}

/// Where the shell's notice lane stood before the chat moved it.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct LaneBase {
    pub(crate) right: Val,
    pub(crate) bottom: Val,
}

/// Keeps the shell's notices ("Bob sat down at your table") in the content
/// area: left of the friends list and above the chat's pill or window
/// (RC: they were clipped by the list). A phone's lane hangs from the top
/// and is left alone; without a session, or at a table, it stands where the
/// shell put it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy system: the lane, its node and where it stood
fn clear_the_lane(
    mut commands: Commands,
    host: Res<SocialHost>,
    ui: Res<ChatUi>,
    slide: Res<DrawerSlide>,
    zoom: Res<super::zoom::Zoom>,
    (windows, scale): (Query<&Window>, Option<Res<UiScale>>),
    phase: Option<Res<State<crate::DuelPhase>>>,
    mut lanes: Query<(Entity, &mut Node, Option<&LaneBase>), With<crate::lobby::ToastLane>>,
) {
    let at_table = phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed);
    let window_h = windows.iter().next().map_or(720.0, |w| {
        crate::hud::scale::desktop_space(w, scale.as_deref()).y
    });
    for (lane, mut node, base) in &mut lanes {
        let base = base.copied().unwrap_or_else(|| {
            let base = LaneBase {
                right: node.right,
                bottom: node.bottom,
            };
            commands.entity(lane).try_insert(base);
            base
        });
        let (Val::Px(right), Val::Px(bottom)) = (base.right, base.bottom) else {
            continue;
        };
        let (right, bottom) = if host.active() && !at_table {
            let chat = if ui.open && !ui.minimised {
                super::window::lobby_panel_height(window_h) + 16.0
            } else {
                64.0 * zoom.0
            };
            (right + slide.room(zoom.0), bottom.max(chat))
        } else {
            (right, bottom)
        };
        if node.right != Val::Px(right) {
            node.right = Val::Px(right);
        }
        if node.bottom != Val::Px(bottom) {
            node.bottom = Val::Px(bottom);
        }
    }
}

/// Exponential damping rate for the drawer's slide-in and slide-out motion.
const SLIDE_RATE: f32 = 22.0;

/// The drawer slides in from the right edge under the header and the
/// lobby's content gives it the room, reflowing as it comes (owner,
/// 13.10.); out again, the content takes the room back. At the table (or
/// over the loading screen) it slides over the screen, which does not
/// reflow. `reduce_motion` cuts it.
#[allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::too_many_lines
)] // a Bevy system: the drawer and what makes room for it
fn slide_the_drawer(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    ui: Res<ChatUi>,
    host: Res<SocialHost>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
    zoom: Res<super::zoom::Zoom>,
    (windows, scale): (Query<&Window>, Option<Res<UiScale>>),
    mut slide: ResMut<DrawerSlide>,
    mut drawers: Query<(&mut Node, &mut UiTransform, &mut Visibility), With<Drawer>>,
    headers: Query<(
        Entity,
        &crate::shellkit::role::Role,
        &ComputedNode,
        &ChildOf,
    )>,
    kids: Query<&Children>,
    parents: Query<&ChildOf>,
    mut content: Query<
        (
            &mut Node,
            Option<&Squeezed>,
            Option<&crate::lobby::front::door::InfoPill>,
        ),
        Without<Drawer>,
    >,
    mut commands: Commands,
    mut wide: Local<f32>,
) {
    let seated = lobby.is_some_and(|l| {
        matches!(
            l.lobby.screen(),
            baylee_client_core::lobby::Screen::Seated(_)
        )
    });
    let in_a_duel = phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed);
    let at_table = in_a_duel || seated;
    // At a table it ends over the hand zone, whose top is the bar with the
    // HUD's own doors (chat, log, zones, menu): run to the window's foot, it
    // covered them and a press on one answered nothing (#389).
    let foot = if in_a_duel {
        Val::Px(crate::hud::HAND_ZONE_H)
    } else {
        zpx(0.0)
    };
    let open = ui.drawer && host.active();
    let target = if open { 1.0 } else { 0.0 };
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let t = if still {
        target
    } else {
        let dt = time.delta_secs().clamp(0.0, 0.05);
        let alpha = 1.0 - (-SLIDE_RATE * dt).exp();
        let next = slide.0 + (target - slide.0) * alpha;
        if (target - next).abs() < 0.002 {
            target
        } else {
            next
        }
    };
    if (slide.0 - t).abs() > f32::EPSILON {
        slide.0 = t;
    }
    let room = slide.room(zoom.0);
    let width = (WIDTH * zoom.0).round();
    let header = if at_table {
        0.0
    } else {
        // A header the lobby stood up this frame has no size yet: the
        // drawer keeps the top it had rather than jumping over it for one
        // frame (measured, paused clock).
        headers
            .iter()
            .find(|(_, role, ..)| **role == crate::shellkit::role::Role::Header)
            .map(|(_, _, node, _)| node.size().y * node.inverse_scale_factor())
            .filter(|h| *h > 0.0)
            .unwrap_or_else(|| {
                drawers
                    .iter()
                    .find_map(|(node, _, _)| match node.top {
                        Val::Px(top) => Some(top),
                        _ => None,
                    })
                    .unwrap_or(0.0)
            })
    };
    for (mut node, mut transform, mut seen) in &mut drawers {
        let want_right = zpx(0.0);
        if node.right != want_right {
            node.right = want_right;
        }
        let offset_x = (width - room).max(0.0);
        let want_translation = Val2::px(offset_x, 0.0);
        if transform.translation != want_translation {
            transform.translation = want_translation;
        }
        if node.top != Val::Px(header) {
            node.top = Val::Px(header);
        }
        if node.bottom != foot {
            node.bottom = foot;
        }
        seen.set_if_neq(if slide.0 > 0.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    if *wide <= 0.0
        && let Some(w) = windows.iter().next()
    {
        *wide = crate::hud::scale::desktop_space(w, scale.as_deref()).x;
    }
    // The lobby's content beside the header (the header keeps the whole
    // width) gives the drawer its room. A sibling written at a percentage of
    // the width gets that share of what is left, in pixels (a width let go
    // to `Auto` shrank a centred room to its content, and its Ready switch
    // lay over the deck); any other keeps its width and takes a margin.
    // Each gets its own back when the drawer is in again.
    let margin = if at_table { 0.0 } else { room };
    for (mut node, _, info_pill) in &mut content {
        if info_pill.is_some() && node.position_type == PositionType::Absolute {
            let want_right = crate::shellkit::px_fixed(16.0 + margin);
            if node.right != want_right {
                node.right = want_right;
            }
        }
    }
    for (header, role, computed, parent) in &headers {
        if *role != crate::shellkit::role::Role::Header {
            continue;
        }
        let measured = computed.size().x * computed.inverse_scale_factor();
        if measured > 0.0 {
            *wide = measured;
        }
        let mut container = parent.parent();
        let mut exclude = header;
        if let Ok(direct) = kids.get(container)
            && direct.len() <= 1
            && let Ok(grandparent) = parents.get(container)
        {
            exclude = container;
            container = grandparent.parent();
        }
        let Ok(siblings) = kids.get(container) else {
            continue;
        };
        for kid in siblings {
            if *kid == exclude {
                continue;
            }
            let Ok((mut node, squeezed, _)) = content.get_mut(*kid) else {
                continue;
            };
            if node.position_type == PositionType::Absolute {
                continue;
            }
            if margin > 0.0 {
                let base = squeezed.map_or(node.width, |s| s.width);
                if squeezed.is_none() {
                    commands.entity(*kid).try_insert(Squeezed {
                        width: node.width,
                        right: node.margin.right,
                    });
                }
                let (width, right) = match base {
                    // The margin too: a parent that centres its children
                    // would otherwise stand the narrower node in the middle,
                    // half of it under the drawer.
                    Val::Percent(share) if *wide > 0.0 => {
                        (Val::Px(*wide * share / 100.0 - margin), Val::Px(margin))
                    }
                    _ => (Val::Auto, Val::Px(margin)),
                };
                if node.width != width {
                    node.width = width;
                }
                if node.margin.right != right {
                    node.margin.right = right;
                }
            } else if let Some(Squeezed { width, right }) = squeezed {
                node.width = *width;
                node.margin.right = *right;
                commands.entity(*kid).try_remove::<Squeezed>();
            }
        }
    }
}

/// What the machine asked of the shell: open a conversation, the drawer,
/// join or watch a table.
fn asks(
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    mut duel: Option<ResMut<crate::Duel>>,
    lobby: Option<ResMut<crate::lobby::LobbyState>>,
    mut joins: Option<ResMut<crate::lobby::ChatJoins>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
) {
    if host.asks.is_empty() {
        return;
    }
    let asks = std::mem::take(&mut host.asks);
    let at_table = phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed);
    let mut lobby = lobby;
    for ask in asks {
        match ask {
            UiAsk::Open(conv) => {
                let tab = ChatTab::of(&conv);
                if let baylee_protocol::social::Conv::Group { id } = &conv {
                    ui.shown_group = Some(id.clone());
                }
                ui.open = true;
                ui.minimised = false;
                if let Some(duel) = duel.as_deref_mut().filter(|_| at_table) {
                    duel.log_open = false;
                }
                super::window::select_tab(&mut host, &mut ui, tab);
            }
            UiAsk::Drawer => ui.drawer = true,
            UiAsk::Join { game, invite } => {
                if let Some(joins) = joins.as_deref_mut()
                    && !at_table
                {
                    joins.0.push((game, invite));
                    ui.drawer = false;
                    ui.typing = false;
                }
            }
            UiAsk::Watch { game } => {
                if let Some(lobby) = lobby.as_deref_mut()
                    && !at_table
                {
                    lobby.lobby.watch_table(&game);
                    ui.drawer = false;
                    ui.typing = false;
                }
            }
        }
    }
}

/// Opens the contact/group context menu on right-click (`PointerButton::Secondary`)
/// and dismisses it when clicking outside.
#[allow(clippy::too_many_arguments)]
fn drawer_row_clicks(
    mut clicks: MessageReader<bevy::picking::events::PointerClick>,
    targets: Query<&DrawerRowTarget>,
    parents: Query<&ChildOf>,
    mut ui: ResMut<ChatUi>,
    mut at: ResMut<DrawerMenuAt>,
    menus: Query<&RelativeCursorPosition, With<DrawerContextMenu>>,
    mores: Query<(&DrawerPress, &bevy::picking::hover::Hovered)>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
) {
    if ui.drawer_menu.is_some() && keys.is_some_and(|k| k.just_pressed(KeyCode::Escape)) {
        ui.drawer_menu = None;
    }
    if ui.drawer_menu.is_some()
        && mouse.is_some_and(|m| m.just_pressed(MouseButton::Left))
        && !menus.iter().any(RelativeCursorPosition::cursor_over)
        && !mores.iter().any(|(press, hovered)| {
            hovered.get()
                && matches!(
                    press,
                    DrawerPress::More(_) | DrawerPress::GroupMore(_) | DrawerPress::Status
                )
        })
    {
        ui.drawer_menu = None;
    }
    for click in clicks.read() {
        if click.button != bevy::picking::pointer::PointerButton::Secondary {
            continue;
        }
        let mut current = Some(click.entity);
        for _ in 0..6 {
            let Some(entity) = current else { break };
            if let Ok(target) = targets.get(entity) {
                ui.row_menu = None;
                ui.drawer_menu = Some(target.0.clone());
                at.0 = click.pointer.position;
                break;
            }
            current = parents.get(entity).ok().map(ChildOf::parent);
        }
    }
}

/// The drawer's presses.
#[allow(clippy::too_many_lines)] // one arm per control
fn presses(
    mut clicks: Clicks<DrawerPress>,
    taps: Option<MessageReader<bevy::picking::events::PointerClick>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    mut more: Local<Option<String>>,
    mut menu_at: Option<ResMut<DrawerMenuAt>>,
    (windows, scale, zoom): (
        Query<&Window>,
        Option<Res<UiScale>>,
        Option<Res<super::zoom::Zoom>>,
    ),
) {
    let clicked: Vec<DrawerPress> = clicks.read();
    let ui = &mut *ui;
    if *more != ui.drawer_menu {
        more.clone_from(&ui.drawer_menu);
    }
    // A phone has no mouse cursor. Place a tapped menu beside the finger,
    // keeping the window cursor as the fallback for desktop presses.
    let pointer_pos = taps
        .and_then(|mut taps| {
            taps.read()
                .find(|tap| tap.pointer.id.is_touch())
                .map(|tap| tap.pointer.position)
        })
        .or_else(|| windows.iter().next().and_then(Window::cursor_position));
    let zoom_factor = zoom.map_or(1.0, |z| z.0);
    let logical_w = windows.iter().next().map_or(1280.0, |w| {
        crate::hud::scale::desktop_space(w, scale.as_deref()).x
    });
    // On narrow viewports where Drawer (340px) + Chat (320px min) cannot fit
    // side-by-side, opening a conversation steps the drawer aside cleanly.
    let narrow_for_both = logical_w < (WIDTH + 344.0) * zoom_factor;
    for press in clicked {
        match press {
            DrawerPress::Toggle => ui.drawer = !ui.drawer,
            DrawerPress::Close => {
                ui.drawer = false;
                *more = None;
                ui.drawer_menu = None;
                if ui.field == Field::Find {
                    ui.typing = false;
                }
            }
            DrawerPress::Find => {
                ui.typing = true;
                ui.field = Field::Find;
            }
            DrawerPress::Add(handle) => {
                host.act(Intent::AddFriend { handle });
                ui.find.clear();
                ui.typing = false;
            }
            DrawerPress::Accept(tag) => host.act(Intent::Accept { tag }),
            DrawerPress::Decline(tag) => host.act(Intent::Decline { tag }),
            DrawerPress::Cancel(tag) => host.act(Intent::Cancel { tag }),
            DrawerPress::Whisper(tag) => {
                host.act(Intent::Whisper { tag });
                ui.typing = true;
                ui.field = Field::Composer;
                if narrow_for_both {
                    ui.drawer = false;
                }
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::Watch(tag) => {
                host.act(Intent::Watch { tag });
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::Join(tag) => {
                host.act(Intent::Join { tag });
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::InviteToTable(tag) => {
                host.act(Intent::InviteToTable { tag });
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::More(tag) => {
                ui.row_menu = None;
                *more = if more.as_deref() == Some(tag.as_str()) {
                    None
                } else {
                    Some(tag)
                };
                ui.drawer_menu.clone_from(&more);
                if let (Some(at), Some(pos)) = (menu_at.as_deref_mut(), pointer_pos) {
                    at.0 = pos;
                }
            }
            DrawerPress::Nickname(tag) => {
                let current = host
                    .machine()
                    .and_then(|m| m.nickname(&tag).map(str::to_string))
                    .unwrap_or_default();
                ui.entry = Some((
                    Entry::Nickname(tag),
                    baylee_client_core::textbuf::TextBuffer::new(&current),
                ));
                ui.field = Field::Entry;
                ui.typing = true;
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::Safety(tag) => {
                ui.sheet = Some(super::sheet::Sheet::Safety(tag));
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::Unfriend(tag) => {
                ui.sheet = Some(super::sheet::Sheet::Confirm(super::sheet::Ask::Unfriend(
                    tag,
                )));
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::Block(tag) => {
                ui.sheet = Some(super::sheet::Sheet::Confirm(super::sheet::Ask::Block(tag)));
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::Unblock(tag) => host.act(Intent::Unblock { tag }),
            DrawerPress::AddRecent(handle) => host.act(Intent::AddFriend { handle }),
            DrawerPress::JoinGroup(id) => host.act(Intent::JoinGroup { id }),
            DrawerPress::DeclineGroup(id) => host.act(Intent::DeclineGroup { id }),
            DrawerPress::OpenGroup(id) => {
                ui.shown_group = Some(id.clone());
                ui.typing = true;
                ui.field = Field::Composer;
                if narrow_for_both {
                    ui.drawer = false;
                }
                *more = None;
                ui.drawer_menu = None;
                host.asks
                    .push(UiAsk::Open(baylee_protocol::social::Conv::Group { id }));
            }
            DrawerPress::GroupMore(id) => {
                let key = format!("grp:{id}");
                *more = if more.as_deref() == Some(key.as_str()) {
                    None
                } else {
                    Some(key)
                };
                ui.drawer_menu.clone_from(&more);
                if let (Some(at), Some(pos)) = (menu_at.as_deref_mut(), pointer_pos) {
                    at.0 = pos;
                }
            }
            DrawerPress::RenameGroup(id) => {
                ui.entry = Some((
                    Entry::Rename(id),
                    baylee_client_core::textbuf::TextBuffer::default(),
                ));
                ui.field = Field::Entry;
                ui.typing = true;
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::InviteToGroup(id) => {
                ui.entry = Some((
                    Entry::InviteToGroup(id),
                    baylee_client_core::textbuf::TextBuffer::default(),
                ));
                ui.field = Field::Entry;
                ui.typing = true;
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::LeaveGroup(id) => {
                ui.sheet = Some(super::sheet::Sheet::Confirm(super::sheet::Ask::LeaveGroup(
                    id,
                )));
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::DeleteGroup(id) => {
                ui.sheet = Some(super::sheet::Sheet::Confirm(
                    super::sheet::Ask::DeleteGroup(id),
                ));
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::AnswerInvite(id, accept) => host.act(Intent::AnswerInvite { id, accept }),
            DrawerPress::NewGroup => {
                ui.entry = Some((
                    Entry::NewGroup,
                    baylee_client_core::textbuf::TextBuffer::default(),
                ));
                ui.field = Field::Entry;
                ui.typing = true;
            }
            DrawerPress::Status => {
                ui.row_menu = None;
                *more = if more.as_deref() == Some(STATUS_MENU) {
                    None
                } else {
                    Some(STATUS_MENU.to_owned())
                };
                ui.drawer_menu.clone_from(&more);
                if let (Some(at), Some(pos)) = (menu_at.as_deref_mut(), pointer_pos) {
                    at.0 = pos;
                }
            }
            DrawerPress::Choose(choice) => {
                host.act(Intent::Choose(choice));
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::Quiet(quiet) => {
                host.act(Intent::Quiet(quiet));
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::Privacy => ui.sheet = Some(super::sheet::Sheet::Privacy),
            DrawerPress::Entry => {
                ui.typing = true;
                ui.field = Field::Entry;
            }
            DrawerPress::EntryOk => {
                ui.field = Field::Entry;
                super::keys::answer_box(&mut host, ui);
            }
            DrawerPress::EntryCancel => {
                ui.entry = None;
                ui.typing = false;
                ui.field = Field::Composer;
            }
        }
    }
}

/// The friends button in the bottom-right corner on screens without a top
/// header: online friends and a dot for anything waiting (requests, invites).
/// Hidden while the arrival cover stands (`Journey::active()`,
/// `DuelPhase::Opening`, `Screen::Seated`) so it never floats over the loading
/// portal.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // a Bevy system: what it reads
fn sync_door(
    mut commands: Commands,
    host: Res<SocialHost>,
    ui: Res<ChatUi>,
    fonts: Res<UiFonts>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
    journey: Option<Res<crate::arrival::Journey>>,
    doors: Query<(Entity, &mut Visibility), With<FriendsDoor>>,
    mut drawn: Local<Option<(usize, bool, bool, u8)>>,
    zoom: Res<super::zoom::Zoom>,
) {
    let _zoom = super::zoom::Scope::new(zoom.0);
    let on_table = phase.as_ref().is_some_and(|p| {
        matches!(
            *p.get(),
            crate::DuelPhase::Playing | crate::DuelPhase::Finished
        )
    });
    let arriving = journey.as_ref().is_some_and(|j| j.active())
        || phase
            .as_ref()
            .is_some_and(|p| *p.get() == crate::DuelPhase::Opening)
        || (!on_table
            && lobby.as_ref().is_some_and(|l| {
                matches!(
                    l.lobby.screen(),
                    baylee_client_core::lobby::Screen::Seated(_)
                )
            }));
    // Every lobby screen, waiting room, and deck builder wears the header's
    // Contacts button, and the arrival cover hides floating social pills; only
    // a headerless standalone shell outside loading shows this door.
    let shell = !arriving && lobby.is_none();
    // The panel's head has the friends button while the panel stands.
    let panel = ui.open && !ui.minimised;
    let machine = host
        .machine()
        .filter(|m| shell && !on_table && !panel && !m.me().guest);
    let mut doors = doors;
    let Some(machine) = machine else {
        for (_, mut seen) in &mut doors {
            seen.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let online = machine.contacts().online_count();
    let waiting = machine.contacts().waiting();
    let now = (online, waiting, ui.drawer, lang as u8);
    let door = if let Some((door, mut seen)) = doors.iter_mut().next() {
        seen.set_if_neq(Visibility::Visible);
        door
    } else {
        *drawn = None;
        let ground = super::rows::PILL_GLASS;
        commands
            .spawn((
                FriendsDoor,
                ChatSurface,
                RelativeCursorPosition::default(),
                UiButton,
                DrawerPress::Toggle,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: zpx(12.0),
                    right: zpx(12.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: zpx(8.0),
                    padding: UiRect::axes(zpx(14.0), zpx(8.0)),
                    border: UiRect::all(zpx(1.0)),
                    border_radius: BorderRadius::all(zpx(18.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(ground),
                BorderColor::all(super::rows::GLASS_EDGE),
                crate::shellkit::surfaces::elevation_control(),
                Feel::new(ground),
                super::window::stacked(1),
            ))
            .id()
    };
    if *drawn == Some(now) {
        return;
    }
    *drawn = Some(now);
    commands.entity(door).despawn_children();
    commands.entity(door).insert((
        BorderColor::all(if waiting {
            super::rows::WHISPER_INK
        } else {
            super::rows::GLASS_EDGE
        }),
        super::hint_bundle(ChatPhrase::FriendsTitle.text(lang)),
    ));
    let icon = commands
        .spawn((
            Text::new(glyph::FRIENDS.to_string()),
            icon_tf(&fonts, z(13.0)),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    let count = commands
        .spawn((
            Text::new(online.to_string()),
            tf_bold(&fonts, z(13.0)),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    let rim = commands
        .spawn(super::glass::layer(super::glass::Glass::Panel, zpx(18.0)))
        .id();
    commands.entity(door).add_children(&[icon, count, rim]);
    if waiting {
        let dot = commands
            .spawn((
                Node {
                    width: zpx(8.0),
                    height: zpx(8.0),
                    border_radius: BorderRadius::all(zpx(4.0)),
                    ..default()
                },
                BackgroundColor(super::rows::WHISPER_INK),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(door).add_child(dot);
    }
}

/// A contact's avatar (`28×28`): the disc every place draws for this person
/// (`shellkit::avatar`: their picture, or their monogram on their tint),
/// held back while they are offline, with their presence as a dot at its
/// foot.
fn person_avatar(
    commands: &mut Commands,
    fonts: &UiFonts,
    name: &str,
    shown: Shown,
    guest: bool,
) -> Entity {
    let dot_fill = super::card::presence_ink(shown);
    let disc =
        crate::shellkit::avatar::disc_as(commands, fonts, name, z(28.0), shown == Shown::Offline);
    #[cfg(not(target_arch = "wasm32"))]
    if guest {
        commands
            .entity(disc)
            .insert(crate::lobby::ranked_profile::Guest);
    }
    // The dot hangs past the disc's rim, so it is the disc's sibling in a
    // holder and not its child: the disc clips what it holds to its circle.
    let holder = commands
        .spawn((
            Node {
                width: zpx(28.0),
                height: zpx(28.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
            children![(
                Node {
                    position_type: PositionType::Absolute,
                    right: zpx(-2.0),
                    bottom: zpx(-2.0),
                    width: zpx(9.0),
                    height: zpx(9.0),
                    border: UiRect::all(zpx(1.5)),
                    border_radius: BorderRadius::all(zpx(5.0)),
                    ..default()
                },
                BackgroundColor(dot_fill),
                BorderColor::all(super::rows::LOBBY_GROUND),
                ZIndex(1),
                Pickable::IGNORE,
            )],
        ))
        .add_child(disc)
        .id();
    #[cfg(not(target_arch = "wasm32"))]
    if !guest {
        commands.entity(holder).insert((
            UiButton,
            Pickable::default(),
            crate::lobby::ranked_profile::OpenProfile(name.to_owned()),
        ));
    }
    #[cfg(target_arch = "wasm32")]
    let _ = guest;
    holder
}

/// The words of the player's own choice.
const fn choice_phrase(choice: Choice) -> ChatPhrase {
    match choice {
        Choice::Online => ChatPhrase::StatusOnline,
        Choice::Afk => ChatPhrase::StatusAfk,
        Choice::Offline => ChatPhrase::StatusOffline,
    }
}

/// Where a friend is, in words.
pub(crate) fn place_words(shown: Shown, place: Option<&Place>, lang: Lang) -> String {
    if shown == Shown::Offline {
        return ChatPhrase::PlaceOffline.text(lang).to_string();
    }
    let status = match shown {
        Shown::Away => Some(ChatPhrase::StatusAway.text(lang)),
        Shown::Dnd => Some(ChatPhrase::StatusDnd.text(lang)),
        _ => None,
    };
    let place = match place {
        Some(Place::Lobby) | None => ChatPhrase::PlaceLobby.text(lang).to_string(),
        // Baylee Central says that a friend plays or sits at a table, never
        // where: such a place has no name to print.
        Some(place @ Place::Room { name, .. }) => match place_name(place) {
            Some(_) => ChatPhrase::PlaceRoom.fill(lang, &[name]),
            None => ChatPhrase::PlaceAtTable.text(lang).to_string(),
        },
        Some(place @ Place::Playing { name, .. }) => match place_name(place) {
            Some(_) => ChatPhrase::PlacePlaying.fill(lang, &[name]),
            None => ChatPhrase::PlaceInGame.text(lang).to_string(),
        },
        Some(Place::Watching { name, .. }) => ChatPhrase::PlaceWatching.fill(lang, &[name]),
        Some(Place::Building) => ChatPhrase::PlaceBuilding.text(lang).to_string(),
        Some(Place::House) => ChatPhrase::PlaceHouse.text(lang).to_string(),
    };
    match status {
        Some(status) => format!("{status} · {place}"),
        None => place,
    }
}

fn small_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: &str,
    press: DrawerPress,
) -> Entity {
    kit_button_icon(
        commands,
        fonts,
        None,
        label,
        Weight::Secondary,
        Some(press),
        None,
    )
}

/// A drawer action on the shell kit's compact button, the face every strip
/// and toolbar of the client wears, pressed as the chat's controls are
/// (`UiButton` and its [`DrawerPress`]). Without a `press` it is drawn off
/// and says `why` under the pointer.
///
/// Under a pointer the kit's hit wrapper is let down to its face: a
/// request's row keeps its height, and the drawer has no finger to serve
/// until the chat is drawn on a phone, where the wrapper stays.
fn kit_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: &str,
    weight: Weight,
    press: Option<DrawerPress>,
    why: Option<&str>,
) -> Entity {
    kit_button_icon(commands, fonts, None, label, weight, press, why)
}

fn kit_button_icon(
    commands: &mut Commands,
    fonts: &UiFonts,
    icon: Option<char>,
    label: &str,
    weight: Weight,
    press: Option<DrawerPress>,
    why: Option<&str>,
) -> Entity {
    let kit = super::zoom::kit(fonts);
    let button = match press {
        Some(press) => controls::button_compact_squared(
            commands,
            kit,
            icon,
            label,
            weight,
            Live::Yes,
            (UiButton, press),
        ),
        None => controls::button_compact_squared(
            commands,
            kit,
            icon,
            label,
            weight,
            Live::No(why.unwrap_or(label)),
            (),
        ),
    };
    if !kit.m.touch() {
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.min_width = Val::Auto;
                node.min_height = Val::Auto;
            });
    }
    button
}

/// Whether the drawer offers friend invites: in the lobby (their sheet is
/// the lobby's), signed in at Baylee Central, whose invites they are.
#[cfg(not(target_arch = "wasm32"))]
fn invites_here(lobby: Option<&crate::LobbyState>, at_table: bool) -> bool {
    !at_table && lobby.is_some_and(|lobby| lobby.central_handle().is_some())
}

#[cfg(target_arch = "wasm32")]
fn invites_here(_: Option<&crate::LobbyState>, _: bool) -> bool {
    false
}

/// "Invite a friend…": opens the invite sheet (`lobby::invites`), drawn
/// as the drawer's other actions are.
#[cfg(not(target_arch = "wasm32"))]
fn invite_button(commands: &mut Commands, fonts: &UiFonts, lang: Lang) -> Entity {
    let kit = super::zoom::kit(fonts);
    let button = controls::button_compact_squared(
        commands,
        kit,
        Some(crate::hud::glyph::USER_PLUS),
        ChatPhrase::InviteFriendButton.text(lang),
        Weight::Secondary,
        Live::Yes,
        crate::lobby::invites::OpenInvites,
    );
    if !kit.m.touch() {
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.min_width = Val::Auto;
                node.min_height = Val::Auto;
            });
    }
    button
}

#[cfg(target_arch = "wasm32")]
fn invite_button(commands: &mut Commands, _: &UiFonts, _: Lang) -> Entity {
    commands.spawn_empty().id()
}

fn entry_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: &str,
    weight: Weight,
    press: DrawerPress,
    disabled_hint: Option<String>,
) -> Entity {
    match disabled_hint {
        Some(reason) => kit_button(commands, fonts, label, weight, None, Some(&reason)),
        None => kit_button(commands, fonts, label, weight, Some(press), None),
    }
}

fn icon_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    glyph: char,
    press: DrawerPress,
) -> Entity {
    commands
        .spawn((
            UiButton,
            press,
            Node {
                width: zpx(24.0),
                height: zpx(24.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, tokens::HOVER),
            children![(
                Text::new(glyph.to_string()),
                icon_tf(fonts, z(11.0)),
                TextColor(tokens::MUTED),
                Pickable::IGNORE,
            )],
        ))
        .id()
}

/// A person's or a group's row at rest: a wash of the drawer's ground, so a
/// list reads as a list and not as a stack of boxes (owner, 12.11.2026:
/// "verschönere die Optik vom Chat und Kontakte"). Under the pointer it is
/// the card it was, with the accent's rim.
const ROW_REST: Color = Color::srgba(0.06, 0.11, 0.15, 0.40);
const ROW_HOT: Color = Color::srgba(0.11, 0.20, 0.28, 0.96);
/// How strongly a row's rim is drawn at rest.
const ROW_RIM: f32 = 0.20;

/// A section's heading: its words, and a hairline running out to the
/// drawer's edge. Exactly as high as the words alone, which the windowed
/// friends list counts on.
fn heading(commands: &mut Commands, fonts: &UiFonts, text: String) -> Entity {
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: zpx(8.0),
                margin: UiRect::new(zpx(0.0), zpx(0.0), zpx(10.0), zpx(4.0)),
                ..default()
            },
            Pickable::IGNORE,
            children![
                (
                    Text::new(text.to_uppercase()),
                    tf_bold(fonts, z(10.5)),
                    TextColor(tokens::MUTED),
                    Pickable::IGNORE,
                ),
                (
                    Node {
                        flex_grow: 1.0,
                        height: zpx(1.0),
                        ..default()
                    },
                    BackgroundColor(tokens::BORDER.with_alpha(0.30)),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id()
}

/// The recent players the drawer offers: at most eight, the latest first,
/// and nobody who is you, a friend, blocked, or on either side of a request.
fn suggested(
    machine: &baylee_client_core::social::Social,
) -> Vec<&baylee_client_core::social::RecentPlayer> {
    let contacts = machine.contacts();
    let me = &machine.me().tag;
    let pending = |tag: &str| {
        contacts
            .incoming
            .iter()
            .chain(&contacts.outgoing)
            .any(|p| p.tag == tag)
    };
    machine
        .recent_players()
        .iter()
        .filter(|r| {
            &r.tag != me
                && !contacts.is_friend(&r.tag)
                && !contacts.is_blocked(&r.tag)
                && !pending(&r.tag)
        })
        .take(8)
        .collect()
}

/// One line of the list. It never wraps: its words give way to its buttons,
/// which stay beside them (owner, 02.12.2026: "so dass line wrap nicht
/// entsteht und nicht zu ugly ui führt").
fn row(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: zpx(6.0),
                padding: UiRect::vertical(zpx(3.0)),
                flex_wrap: FlexWrap::NoWrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A person's name on one line, ended with "…" where the row is too narrow
/// for it, and under it what stands between the two of you (a request, a
/// game played) in the muted small words.
fn person_text(
    commands: &mut Commands,
    fonts: &UiFonts,
    name: &str,
    ink: Color,
    under: Option<String>,
) -> Entity {
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: zpx(0.0),
                row_gap: zpx(1.0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(name),
            crate::buildui::ElideText::new(name),
            tf(fonts, z(12.0)),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(column).add_child(words);
    if let Some(under) = under {
        let small = commands
            .spawn((
                Text::new(under.as_str()),
                crate::buildui::ElideText::new(under),
                tf(fonts, z(10.5)),
                TextColor(tokens::MUTED),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(column).add_child(small);
    }
    column
}

fn label(
    commands: &mut Commands,
    fonts: &UiFonts,
    text: String,
    colour: Color,
    grow: bool,
) -> Entity {
    commands
        .spawn((
            Text::new(text),
            tf(fonts, z(12.0)),
            TextColor(colour),
            Node {
                flex_grow: if grow { 1.0 } else { 0.0 },
                min_width: zpx(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A one-line box: its text with a caret when it has the keys.
pub(crate) fn text_box(
    commands: &mut Commands,
    fonts: &UiFonts,
    buffer: &baylee_client_core::textbuf::TextBuffer,
    focused: bool,
    placeholder: &str,
    press: DrawerPress,
) -> Entity {
    let text = buffer.text();
    let (before, after) = text.split_at(buffer.cursor().min(text.len()));
    let field = commands
        .spawn((
            UiButton,
            press,
            Text::default(),
            tf(fonts, z(12.0)),
            TextColor(tokens::INK),
            Node {
                flex_grow: 1.0,
                padding: UiRect::axes(zpx(8.0), zpx(5.0)),
                border: UiRect::all(zpx(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.25)),
            BorderColor::all(if focused {
                tokens::ACCENT
            } else {
                tokens::BORDER
            }),
        ))
        .id();
    let spans: Vec<(String, Color, bool)> = if text.is_empty() && !focused {
        vec![(placeholder.to_string(), tokens::MUTED, true)]
    } else if focused {
        vec![
            (before.to_string(), tokens::INK, false),
            ("|".to_string(), tokens::ACCENT, false),
            (after.to_string(), tokens::INK, false),
        ]
    } else {
        vec![(text.to_string(), tokens::INK, false)]
    };
    for (part, colour, italic) in spans {
        if part.is_empty() {
            continue;
        }
        let font = if italic {
            tf_italic(fonts, z(12.0))
        } else {
            tf(fonts, z(12.0))
        };
        let span = commands
            .spawn((TextSpan::new(part), font, TextColor(colour)))
            .id();
        commands.entity(field).add_child(span);
    }
    field
}

/// The drawer itself: rebuilt when the machine or what the drawer shows
/// changed.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one section after another
fn sync_drawer(
    mut commands: Commands,
    host: Res<SocialHost>,
    ui: Res<ChatUi>,
    fonts: Res<UiFonts>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    roots: Query<(Entity, &mut Visibility), With<Drawer>>,
    scrolls: Query<&ScrollPosition, With<DrawerList>>,
    mut drawn: Local<Option<DrawerKey>>,
    (zoom, shell): (Res<super::zoom::Zoom>, Option<Res<super::zoom::Shell>>),
    lobby: Option<Res<crate::LobbyState>>,
) {
    // A world without the chat's plugin has no kit sizes of its own: a
    // table's, as before the first window is measured.
    let shell = shell.map_or_else(super::zoom::Shell::at_table, |shell| *shell);
    let _zoom = super::zoom::Scope::new(zoom.0);
    let mut roots = roots;
    // Drawn while the chat is up, open or not: it slides in and out
    // (`slide_the_drawer`) with its rows standing.
    let Some(machine) = host.machine() else {
        for (_, mut seen) in &mut roots {
            seen.set_if_neq(Visibility::Hidden);
        }
        *drawn = None;
        return;
    };
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let at_table = phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed);
    let entry_text = ui
        .entry
        .as_ref()
        .map_or_default(|(e, b)| format!("{e:?}{}{}", b.text(), b.cursor()));
    let pitch = ROW_PITCH * zoom.0;
    let chunk = window_chunk(scrolls.iter().next().map_or(0.0, |s| s.y), pitch);
    let group_unreads: Vec<u32> = machine
        .contacts()
        .groups
        .iter()
        .map(|g| {
            let conv = baylee_protocol::social::Conv::Group { id: g.id.clone() };
            machine.conversation(&conv).map_or(0, |c| c.unread)
        })
        .collect();
    let drawer_revision = super::window::key_of(&(
        format!("{:?}", machine.me()),
        machine.choice() as u8,
        machine
            .table()
            .map(|t| (t.game.clone(), t.playing, t.watching)),
        format!("{:?}", machine.contacts()),
        format!("{:?}", machine.friends()),
        format!("{:?}", machine.recent_players()),
        group_unreads,
        at_table,
        lang as u8,
        invites_here(lobby.as_deref(), at_table),
    ));
    let key = (
        drawer_revision,
        format!("{}{}", ui.find.text(), ui.find.cursor()),
        entry_text,
        ui.typing && matches!(ui.field, Field::Find | Field::Entry),
        format!("{:?}", ui.field),
        chunk,
    );
    let root = if let Some((root, _)) = roots.iter_mut().next() {
        root
    } else {
        *drawn = None;
        commands
            .spawn((
                Drawer,
                ChatSurface,
                RelativeCursorPosition::default(),
                Node {
                    position_type: PositionType::Absolute,
                    top: zpx(0.0),
                    bottom: zpx(0.0),
                    right: zpx(0.0),
                    width: zpx(WIDTH),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::left(zpx(1.0)),
                    ..default()
                },
                UiTransform::from_translation(Val2::px(WIDTH * zoom.0, 0.0)),
                BackgroundColor(Color::NONE),
                crate::shellkit::glass::ground(crate::shellkit::glass::Density::Reading),
                crate::shellkit::glass::rim(),
                BoxShadow(vec![
                    ShadowStyle {
                        color: Color::srgba(0.0, 0.0, 0.0, 0.44),
                        x_offset: zpx(-3.0),
                        y_offset: zpx(0.0),
                        spread_radius: zpx(0.0),
                        blur_radius: zpx(8.0),
                    },
                    ShadowStyle {
                        color: Color::srgba(0.0, 0.0, 0.0, 0.68),
                        x_offset: zpx(-14.0),
                        y_offset: zpx(0.0),
                        spread_radius: zpx(-1.0),
                        blur_radius: zpx(36.0),
                    },
                    ShadowStyle {
                        color: Color::srgba(0.0, 0.0, 0.0, 0.34),
                        x_offset: zpx(-6.0),
                        y_offset: zpx(0.0),
                        spread_radius: zpx(1.0),
                        blur_radius: zpx(20.0),
                    },
                ]),
                super::window::stacked(10),
                Visibility::Hidden,
            ))
            .id()
    };
    if drawn.as_ref() == Some(&key) {
        return;
    }
    let keep = scrolls.iter().next().cloned().unwrap_or_default();
    *drawn = Some(key);
    commands.entity(root).despawn_children();
    let me = machine.me();
    let _kit = shell.scope(lang);
    let kit = super::zoom::kit(&fonts);
    // The gutter the head, the list and the foot share: the kit's panel
    // padding, as in a sheet.
    let gutter = px_fixed(kit.m.pad);
    // The head: a sheet's own (`surfaces::dialog_header`), with the account
    // the list belongs to as its second line and the kit's close button.
    let head = surfaces::dialog_header(
        &mut commands,
        kit,
        SheetHeader::new(ChatPhrase::FriendsTitle.text(lang))
            .icon(glyph::FRIENDS)
            .subtitle(&me.handle),
    );
    let close = surfaces::sheet_close_button(&mut commands, kit, (UiButton, DrawerPress::Close));
    commands.entity(close).insert(super::hint_bundle(
        baylee_client_core::i18n::Phrase::TransferClose.text(lang),
    ));
    commands.entity(head).insert(ZIndex(1)).add_child(close);
    // The list.
    let list = commands
        .spawn((
            DrawerList,
            crate::hud::Scrolls,
            keep,
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                min_height: zpx(0.0),
                padding: UiRect::axes(gutter, zpx(8.0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
        ))
        .id();
    let mut kids: Vec<Entity> = Vec::new();
    // The entry box, when one is asked for.
    if let Some((entry, buffer)) = ui.entry.as_ref() {
        let words = match entry {
            Entry::NewGroup => ChatPhrase::GroupNameLabel.text(lang).to_string(),
            Entry::Rename(_) => ChatPhrase::RenameGroup.text(lang).to_string(),
            Entry::Nickname(tag) => {
                ChatPhrase::NicknameLabel.fill(lang, &[&machine.person(tag).handle])
            }
            Entry::InviteToGroup(_) => ChatPhrase::InviteLabel.text(lang).to_string(),
        };
        let ok_disabled = !matches!(entry, Entry::Nickname(_)) && buffer.text().trim().is_empty();
        let caption = label(&mut commands, &fonts, words.clone(), tokens::MUTED, false);
        let field = text_box(
            &mut commands,
            &fonts,
            buffer,
            ui.typing && ui.field == Field::Entry,
            "",
            DrawerPress::Entry,
        );
        let field_line = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    padding: UiRect::vertical(zpx(3.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_child(field)
            .id();
        let ok = entry_button(
            &mut commands,
            &fonts,
            ChatPhrase::OkButton.text(lang),
            Weight::Primary,
            DrawerPress::EntryOk,
            ok_disabled.then_some(words),
        );
        let cancel = entry_button(
            &mut commands,
            &fonts,
            ChatPhrase::CancelButton.text(lang),
            Weight::Secondary,
            DrawerPress::EntryCancel,
            None,
        );
        // The two answers share the width, as a sheet's actions do.
        let btn_line = surfaces::dialog_button_row(&mut commands, kit, &[ok, cancel]);
        commands
            .entity(btn_line)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.padding = UiRect::new(zpx(0.0), zpx(0.0), zpx(2.0), zpx(4.0));
            });
        kids.extend([caption, field_line, btn_line]);
    }
    // Find or add: search left, Add button to the right when a full handle is typed.
    if !me.guest {
        let field = text_box(
            &mut commands,
            &fonts,
            &ui.find,
            ui.typing && ui.field == Field::Find,
            ChatPhrase::FindOrAdd.text(lang),
            DrawerPress::Find,
        );
        commands
            .entity(field)
            .entry::<Node>()
            .and_modify(|mut n| n.min_width = zpx(96.0));
        let line = row(&mut commands);
        commands.entity(line).add_child(field);
        let typed = ui.find.text().trim().to_string();
        if typed.contains('#') && typed.len() > 2 {
            let add = kit_button_icon(
                &mut commands,
                &fonts,
                Some(glyph::PLUS),
                &ChatPhrase::AddHandle.fill(lang, &[&typed]),
                Weight::Primary,
                Some(DrawerPress::Add(typed)),
                None,
            );
            commands.entity(line).add_child(add);
        }
        kids.push(line);
    }
    // What the list holds below the boxes: nothing there is an empty state.
    let boxes = kids.len();
    let view = machine.friends();
    let filter = ui.find.text().trim().to_lowercase();
    let shown = |handle: &str| {
        filter.is_empty() || filter.contains('#') || handle.to_lowercase().contains(&filter)
    };
    // Requests.
    if !view.incoming.is_empty() || !view.outgoing.is_empty() {
        kids.push(heading(
            &mut commands,
            &fonts,
            format!(
                "{} · {}",
                ChatPhrase::SectionRequests.text(lang),
                view.incoming.len() + view.outgoing.len()
            ),
        ));
        for person in view.incoming {
            let line = row(&mut commands);
            commands.entity(line).insert((
                Pickable::default(),
                crate::shellkit::avatar::PersonLink::row(person.handle.clone(), person.guest),
            ));
            let avatar = person_avatar(
                &mut commands,
                &fonts,
                &person.handle,
                Shown::Online,
                person.guest,
            );
            let name = person_text(
                &mut commands,
                &fonts,
                &person.handle,
                tokens::INK,
                Some(ChatPhrase::CardAskedYou.text(lang).to_owned()),
            );
            let yes = small_button(
                &mut commands,
                &fonts,
                ChatPhrase::Accept.text(lang),
                DrawerPress::Accept(person.tag.clone()),
            );
            let no = small_button(
                &mut commands,
                &fonts,
                ChatPhrase::Decline.text(lang),
                DrawerPress::Decline(person.tag.clone()),
            );
            commands.entity(line).add_children(&[avatar, name, yes, no]);
            kids.push(line);
        }
        for person in view.outgoing {
            let line = row(&mut commands);
            commands.entity(line).insert((
                Pickable::default(),
                crate::shellkit::avatar::PersonLink::row(person.handle.clone(), person.guest),
            ));
            let avatar = person_avatar(
                &mut commands,
                &fonts,
                &person.handle,
                Shown::Offline,
                person.guest,
            );
            let name = person_text(
                &mut commands,
                &fonts,
                &person.handle,
                tokens::INK,
                Some(ChatPhrase::CardAsked.text(lang).to_owned()),
            );
            let undo = small_button(
                &mut commands,
                &fonts,
                ChatPhrase::Withdraw.text(lang),
                DrawerPress::Cancel(person.tag.clone()),
            );
            commands.entity(line).add_children(&[avatar, name, undo]);
            kids.push(line);
        }
    }
    // Table invites.
    for held in view.invites {
        let invite = &held.invite;
        let phrase = match invite.kind {
            baylee_protocol::social::InviteKind::Join => ChatPhrase::ToastJoinInvite,
            baylee_protocol::social::InviteKind::Watch => ChatPhrase::ToastWatchInvite,
        };
        let line = row(&mut commands);
        let text = label(
            &mut commands,
            &fonts,
            phrase.fill(lang, &[&invite.from.handle, &invite.table.name]),
            tokens::INK,
            true,
        );
        let go = match invite.kind {
            baylee_protocol::social::InviteKind::Join => ChatPhrase::JoinButton,
            baylee_protocol::social::InviteKind::Watch => ChatPhrase::WatchButton,
        };
        let yes = small_button(
            &mut commands,
            &fonts,
            go.text(lang),
            DrawerPress::AnswerInvite(invite.id.clone(), true),
        );
        let no = small_button(
            &mut commands,
            &fonts,
            ChatPhrase::NotNow.text(lang),
            DrawerPress::AnswerInvite(invite.id.clone(), false),
        );
        commands.entity(line).add_children(&[text, yes, no]);
        kids.push(line);
    }
    // Group invites.
    for invite in view.group_invites {
        let line = row(&mut commands);
        let text = label(
            &mut commands,
            &fonts,
            ChatPhrase::GroupInviteFrom.fill(lang, &[&invite.name, &invite.inviter.handle]),
            super::rows::GROUP_INK,
            true,
        );
        let yes = small_button(
            &mut commands,
            &fonts,
            ChatPhrase::Accept.text(lang),
            DrawerPress::JoinGroup(invite.group.clone()),
        );
        let no = small_button(
            &mut commands,
            &fonts,
            ChatPhrase::Decline.text(lang),
            DrawerPress::DeclineGroup(invite.group.clone()),
        );
        commands.entity(line).add_children(&[text, yes, no]);
        kids.push(line);
    }
    // Friends: online, then offline. A long list draws only the rows near what
    // is in view, in one walk over both.
    let listed = view
        .online
        .iter()
        .chain(view.offline.iter())
        .filter(|f| shown(&f.person.handle))
        .count();
    let mut window = RowWindow::new(row_window(listed, chunk, kids.len()), pitch);
    let friend_rows = |commands: &mut Commands,
                       kids: &mut Vec<Entity>,
                       window: &mut RowWindow,
                       friends: &[&baylee_protocol::social::Friend],
                       title: ChatPhrase| {
        let friends: Vec<&&baylee_protocol::social::Friend> =
            friends.iter().filter(|f| shown(&f.person.handle)).collect();
        if friends.is_empty() {
            return;
        }
        kids.push(heading(
            commands,
            &fonts,
            format!("{} · {}", title.text(lang), friends.len()),
        ));
        for friend in friends {
            if !window.takes_row(commands, kids) {
                continue;
            }
            let tag = friend.person.tag.clone();
            let line = row(commands);
            let card_bg = ROW_REST;
            let card_hot = ROW_HOT;
            // The row lights under the pointer; right-clicking anywhere on it
            // or pressing its `...` button opens the context menu.
            commands.entity(line).insert((
                Pickable::default(),
                bevy::picking::hover::PickingInteraction::None,
                DrawerRowTarget(tag.clone()),
                crate::shellkit::avatar::PersonLink::row(friend.person.handle.clone(), false),
                Feel::tinting_to(card_bg, card_hot),
                crate::ambience::FeelBorder {
                    rest: tokens::BORDER.with_alpha(ROW_RIM),
                    hot: tokens::ACCENT.with_alpha(0.75),
                    press: tokens::ACCENT.with_alpha(0.90),
                },
                BackgroundColor(card_bg),
                BorderColor::all(tokens::BORDER.with_alpha(ROW_RIM)),
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: zpx(8.0),
                    padding: UiRect::axes(zpx(8.0), zpx(6.0)),
                    margin: UiRect::vertical(zpx(2.0)),
                    border: UiRect::all(zpx(1.0)),
                    border_radius: BorderRadius::all(zpx(8.0)),
                    flex_wrap: FlexWrap::NoWrap,
                    ..default()
                },
            ));
            let name = machine.shown_name(&friend.person);
            let shown_name = if name == friend.person.handle {
                name
            } else {
                format!("{name} ({})", friend.person.handle)
            };
            // By the handle, whatever the row calls them: a nickname is this
            // player's own word and the disc is the person's.
            let presence = person_avatar(
                commands,
                &fonts,
                &friend.person.handle,
                friend.presence.status,
                false,
            );
            let words = commands
                .spawn((
                    UiButton,
                    DrawerPress::Whisper(tag.clone()),
                    Pickable {
                        should_block_lower: false,
                        is_hoverable: true,
                    },
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: zpx(8.0),
                        flex_grow: 1.0,
                        min_width: zpx(0.0),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .id();
            let text_col = commands
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        min_width: zpx(0.0),
                        row_gap: zpx(1.5),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            let top = commands
                .spawn((
                    Text::new(shown_name),
                    tf_bold(&fonts, z(12.0)),
                    TextColor(tokens::INK),
                    Pickable::IGNORE,
                ))
                .id();
            let place = commands
                .spawn((
                    Text::new(place_words(
                        friend.presence.status,
                        friend.presence.place.as_ref(),
                        lang,
                    )),
                    tf(&fonts, z(10.5)),
                    TextColor(tokens::MUTED),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(text_col).add_children(&[top, place]);
            commands.entity(words).add_children(&[presence, text_col]);
            let more = icon_button(
                commands,
                &fonts,
                glyph::MORE,
                DrawerPress::More(tag.clone()),
            );
            commands.entity(more).insert(Pickable {
                should_block_lower: false,
                is_hoverable: true,
            });
            commands.entity(line).add_children(&[words, more]);
            kids.push(line);
        }
        window.close(commands, kids);
    };
    // Online, by where they are (owner, 13.10.): playing, at a table,
    // in the lobby (and anywhere else).
    let place_of = |f: &&baylee_protocol::social::Friend| match f.presence.place {
        Some(Place::Playing { .. } | Place::Watching { .. }) => 0,
        Some(Place::Room { .. }) => 1,
        _ => 2,
    };
    for (n, title) in [
        (0, ChatPhrase::SectionPlaying),
        (1, ChatPhrase::SectionAtTable),
        (2, ChatPhrase::SectionInLobby),
    ] {
        let part: Vec<&baylee_protocol::social::Friend> = view
            .online
            .iter()
            .copied()
            .filter(|f| place_of(f) == n)
            .collect();
        friend_rows(&mut commands, &mut kids, &mut window, &part, title);
    }
    // Groups.
    if !me.guest && !view.groups.is_empty() {
        kids.push(heading(
            &mut commands,
            &fonts,
            format!(
                "{} · {}",
                ChatPhrase::SectionGroups.text(lang),
                view.groups.len()
            ),
        ));
        for group in view.groups {
            let conv = baylee_protocol::social::Conv::Group {
                id: group.id.clone(),
            };
            let unread = machine.conversation(&conv).map_or(0, |c| c.unread);
            let line = row(&mut commands);
            let card_bg = ROW_REST;
            let card_hot = ROW_HOT;
            commands.entity(line).insert((
                Pickable::default(),
                bevy::picking::hover::PickingInteraction::None,
                DrawerRowTarget(format!("grp:{}", group.id)),
                Feel::tinting_to(card_bg, card_hot),
                crate::ambience::FeelBorder {
                    rest: tokens::BORDER.with_alpha(ROW_RIM),
                    hot: tokens::ACCENT.with_alpha(0.75),
                    press: tokens::ACCENT.with_alpha(0.90),
                },
                BackgroundColor(card_bg),
                BorderColor::all(tokens::BORDER.with_alpha(ROW_RIM)),
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: zpx(8.0),
                    padding: UiRect::axes(zpx(8.0), zpx(6.0)),
                    margin: UiRect::vertical(zpx(2.0)),
                    border: UiRect::all(zpx(1.0)),
                    border_radius: BorderRadius::all(zpx(8.0)),
                    flex_wrap: FlexWrap::NoWrap,
                    ..default()
                },
            ));
            let badge = commands
                .spawn((
                    Node {
                        width: zpx(28.0),
                        height: zpx(28.0),
                        border: UiRect::all(zpx(1.5)),
                        border_radius: BorderRadius::all(zpx(14.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.11, 0.19, 0.25, 0.95)),
                    BorderColor::all(super::rows::GROUP_INK.with_alpha(0.75)),
                    Pickable::IGNORE,
                    children![(
                        Text::new("#".to_string()),
                        tf_bold(&fonts, z(12.5)),
                        TextColor(super::rows::GROUP_INK),
                        Pickable::IGNORE,
                    )],
                ))
                .id();
            let open = commands
                .spawn((
                    UiButton,
                    DrawerPress::OpenGroup(group.id.clone()),
                    Pickable {
                        should_block_lower: false,
                        is_hoverable: true,
                    },
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: zpx(8.0),
                        flex_grow: 1.0,
                        min_width: zpx(0.0),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .id();
            let member_count = group.members.len();
            let members_text = match (lang, member_count) {
                (Lang::De, 1) => "1 Mitglied".to_owned(),
                (Lang::De, n) => format!("{n} Mitglieder"),
                (_, 1) => "1 member".to_owned(),
                (_, n) => format!("{n} members"),
            };
            let text_col = commands
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        min_width: zpx(0.0),
                        row_gap: zpx(1.5),
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![
                        (
                            Text::new(group.name.clone()),
                            tf_bold(&fonts, z(12.0)),
                            TextColor(super::rows::GROUP_INK),
                            Pickable::IGNORE,
                        ),
                        (
                            Text::new(members_text),
                            tf(&fonts, z(10.5)),
                            TextColor(tokens::MUTED),
                            Pickable::IGNORE,
                        ),
                    ],
                ))
                .id();
            commands.entity(open).add_children(&[badge, text_col]);
            commands.entity(line).add_child(open);
            if unread > 0 {
                let pill = super::window::count_pill(
                    &mut commands,
                    &fonts,
                    unread,
                    false,
                    &super::rows::LOBBY_INKS,
                );
                commands.entity(line).add_child(pill);
            }
            let more = icon_button(
                &mut commands,
                &fonts,
                glyph::MORE,
                DrawerPress::GroupMore(group.id.clone()),
            );
            commands.entity(more).insert(Pickable {
                should_block_lower: false,
                is_hoverable: true,
            });
            commands.entity(line).add_child(more);
            kids.push(line);
        }
    }
    friend_rows(
        &mut commands,
        &mut kids,
        &mut window,
        &view.offline,
        ChatPhrase::SectionOffline,
    );
    // Recent players: the people a game was played with, the latest first,
    // offered only while nothing stands between you yet (owner, 02.12.2026:
    // a request sent is not offered again until it is withdrawn).
    let recent = suggested(machine);
    if !me.guest && !recent.is_empty() {
        kids.push(heading(
            &mut commands,
            &fonts,
            ChatPhrase::RecentPlayers.text(lang).to_string(),
        ));
        let now = super::now_ms();
        for player in recent {
            let line = row(&mut commands);
            // The row answers the pointer only so that their card can open.
            commands.entity(line).insert((
                Pickable::default(),
                crate::shellkit::avatar::PersonLink::row(player.handle.clone(), player.guest),
            ));
            let avatar = person_avatar(
                &mut commands,
                &fonts,
                &player.handle,
                Shown::Offline,
                player.guest,
            );
            let under = if player.guest {
                ChatPhrase::CardGuest.text(lang).to_owned()
            } else {
                baylee_client_core::social::card::played_since(lang, player.at, now)
            };
            let name = person_text(
                &mut commands,
                &fonts,
                &player.handle,
                tokens::INK,
                Some(under),
            );
            commands.entity(line).add_children(&[avatar, name]);
            if !player.guest {
                let add = kit_button_icon(
                    &mut commands,
                    &fonts,
                    Some(glyph::USER_PLUS),
                    ChatPhrase::AddFriendButton.text(lang),
                    Weight::Secondary,
                    Some(DrawerPress::AddRecent(player.handle.clone())),
                    None,
                );
                commands.entity(line).add_child(add);
            }
            kids.push(line);
        }
    }
    // Blocked.
    if !view.blocked.is_empty() {
        kids.push(heading(
            &mut commands,
            &fonts,
            ChatPhrase::SectionBlocked.text(lang).to_string(),
        ));
        for person in view.blocked {
            let line = row(&mut commands);
            commands.entity(line).insert((
                Pickable::default(),
                crate::shellkit::avatar::PersonLink::row(person.handle.clone(), person.guest),
            ));
            let name = person_text(&mut commands, &fonts, &person.handle, tokens::MUTED, None);
            let undo = small_button(
                &mut commands,
                &fonts,
                ChatPhrase::UnblockButton.text(lang),
                DrawerPress::Unblock(person.tag.clone()),
            );
            commands.entity(line).add_children(&[name, undo]);
            kids.push(line);
        }
    }
    if kids.len() == boxes {
        let invites = invites_here(lobby.as_deref(), at_table);
        let nothing = nothing_listed(&mut commands, &fonts, kit, lang, me.guest, &filter, invites);
        kids.push(nothing);
    }
    commands.entity(list).add_children(&kids);
    // A scrollbar beside the list, visible only when content overflows.
    let track = crate::hud::logpanel::scrollbar(
        &mut commands,
        list,
        (
            tokens::BORDER.with_alpha(0.35),
            tokens::ACCENT.with_alpha(0.8),
        ),
        crate::hud::logpanel::at_rest,
    );
    commands
        .entity(track)
        .insert((DrawerScrollbar(list), Visibility::Hidden))
        .entry::<Node>()
        .and_modify(|mut n| {
            n.position_type = PositionType::Absolute;
            n.right = zpx(3.0);
            n.top = zpx(8.0);
            n.bottom = zpx(8.0);
            n.width = zpx(5.0);
        });
    let middle = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                flex_grow: 1.0,
                min_height: zpx(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[list, track])
        .id();
    // The foot: symmetrical 2-row action bar (Status + Privacy 50/50 on top,
    // full-width New Group button below).
    let status = choice_phrase(machine.choice());
    let foot = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: zpx(8.0),
                padding: UiRect::axes(gutter, zpx(12.0)),
                border: UiRect::top(zpx(1.0)),
                flex_shrink: 0.0,
                ..default()
            },
            // A sheet's foot: its wash and its rule.
            BackgroundColor(surfaces::FOOT_WASH),
            BorderColor::all(super::rows::GLASS_RULE),
            ZIndex(1),
        ))
        .id();
    let status_btn = small_button(
        &mut commands,
        &fonts,
        &ChatPhrase::StatusLabel.fill(lang, &[status.text(lang)]),
        DrawerPress::Status,
    );
    let privacy_btn = small_button(
        &mut commands,
        &fonts,
        ChatPhrase::PrivacyButton.text(lang),
        DrawerPress::Privacy,
    );
    // Each row's buttons share its width, as a sheet's actions do.
    let top_row = surfaces::dialog_button_row(&mut commands, kit, &[status_btn, privacy_btn]);
    commands.entity(foot).add_child(top_row);
    if !me.guest {
        let new = kit_button_icon(
            &mut commands,
            &fonts,
            Some(glyph::PLUS),
            ChatPhrase::NewGroupButton.text(lang),
            Weight::Primary,
            Some(DrawerPress::NewGroup),
            None,
        );
        // Friend invites are Baylee Central's, and their sheet the lobby's:
        // beside New group, sharing its row.
        let row = if invites_here(lobby.as_deref(), at_table) {
            let invite = invite_button(&mut commands, &fonts, lang);
            surfaces::dialog_button_row(&mut commands, kit, &[new, invite])
        } else {
            surfaces::dialog_button_row(&mut commands, kit, &[new])
        };
        commands.entity(foot).add_child(row);
    }
    let rim = commands
        .spawn(super::glass::layer(super::glass::Glass::Panel, zpx(0.0)))
        .id();
    commands
        .entity(root)
        .add_children(&[head, middle, foot, rim]);
}

/// Renders the floating context menu (`DrawerContextMenu`) when a contact or
/// group in the drawer is right-clicked or its `...` button is pressed.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn sync_context_menu(
    mut commands: Commands,
    host: Res<SocialHost>,
    ui: Res<ChatUi>,
    at: Res<DrawerMenuAt>,
    fonts: Res<UiFonts>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    (windows, scale): (Query<&Window>, Option<Res<UiScale>>),
    roots: Query<Entity, With<DrawerContextMenu>>,
    mut drawn: Local<Option<(String, u64)>>,
    zoom: Res<super::zoom::Zoom>,
) {
    enum MenuEntry {
        Action {
            icon: char,
            label: String,
            press: DrawerPress,
            danger: bool,
        },
        Divider,
    }
    let _zoom = super::zoom::Scope::new(zoom.0);
    let Some(target) = ui.drawer_menu.as_ref().filter(|_| ui.drawer) else {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        *drawn = None;
        return;
    };
    let Some(machine) = host.machine() else {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        *drawn = None;
        return;
    };
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let at_table = phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed);
    let my_table = machine.table().is_some_and(|t| !t.watching);
    let menu_key = (
        target.clone(),
        super::window::key_of(&(
            at.0.x.to_bits(),
            at.0.y.to_bits(),
            at_table,
            my_table,
            machine.table().map(|table| table.game.as_str()),
            lang as u8,
            machine.choice() as u8,
            machine.quiet(),
            format!("{:?}", machine.contacts()),
        )),
    );
    if drawn.as_ref() == Some(&menu_key) && !roots.is_empty() {
        return;
    }
    *drawn = Some(menu_key);
    for root in &roots {
        commands.entity(root).try_despawn();
    }
    let header_title: String;
    let header_sub: String;
    let header_col: Color;
    let mut entries: Vec<MenuEntry> = Vec::new();
    if target == STATUS_MENU {
        // The player's own status: how friends are shown them (kept at
        // Baylee Central, for every device), and this device's own quiet.
        let chosen = machine.choice();
        header_title = ChatPhrase::StatusLabel.fill(lang, &[choice_phrase(chosen).text(lang)]);
        header_col = tokens::INK;
        header_sub = if chosen == Choice::Offline {
            ChatPhrase::OfflineHint.text(lang).to_string()
        } else if machine.quiet() {
            ChatPhrase::QuietHint.text(lang).to_string()
        } else {
            String::new()
        };
        for (choice, icon) in [
            (Choice::Online, glyph::SUN),
            (Choice::Afk, glyph::AWAY),
            (Choice::Offline, glyph::EYE_SLASH),
        ] {
            entries.push(MenuEntry::Action {
                icon: if choice == chosen { glyph::CHECK } else { icon },
                label: choice_phrase(choice).text(lang).to_string(),
                press: DrawerPress::Choose(choice),
                danger: false,
            });
        }
        entries.push(MenuEntry::Divider);
        entries.push(MenuEntry::Action {
            icon: if machine.quiet() {
                glyph::CHECK
            } else {
                glyph::MOON
            },
            label: ChatPhrase::StatusDnd.text(lang).to_string(),
            press: DrawerPress::Quiet(!machine.quiet()),
            danger: false,
        });
    } else if let Some(group_id) = target.strip_prefix("grp:") {
        let Some(group) = machine.contacts().group(group_id) else {
            return;
        };
        header_title = format!("# {}", group.name);
        header_col = super::rows::GROUP_INK;
        let names: Vec<String> = group
            .members
            .iter()
            .map(|m| {
                let mut name = machine.shown_name(&m.person);
                if m.owner {
                    name.push_str(" · ");
                    name.push_str(ChatPhrase::OwnerMark.text(lang));
                }
                name
            })
            .chain(
                group
                    .invited
                    .iter()
                    .map(|p| format!("{} {}", p.handle, ChatPhrase::InvitedMark.text(lang))),
            )
            .collect();
        header_sub = names.join(", ");
        let owner = group
            .members
            .iter()
            .any(|m| m.owner && m.person.tag == machine.me().tag);
        entries.push(MenuEntry::Action {
            icon: glyph::CHAT,
            label: ChatPhrase::TabGroup.text(lang).to_string(),
            press: DrawerPress::OpenGroup(group.id.clone()),
            danger: false,
        });
        if owner {
            entries.push(MenuEntry::Action {
                icon: glyph::GEAR,
                label: ChatPhrase::RenameGroup.text(lang).to_string(),
                press: DrawerPress::RenameGroup(group.id.clone()),
                danger: false,
            });
        }
        entries.push(MenuEntry::Action {
            icon: glyph::PLUS,
            label: ChatPhrase::InviteToGroup.text(lang).to_string(),
            press: DrawerPress::InviteToGroup(group.id.clone()),
            danger: false,
        });
        entries.push(MenuEntry::Divider);
        entries.push(MenuEntry::Action {
            icon: glyph::MINUS,
            label: ChatPhrase::LeaveGroup.text(lang).to_string(),
            press: DrawerPress::LeaveGroup(group.id.clone()),
            danger: true,
        });
        if owner {
            entries.push(MenuEntry::Action {
                icon: glyph::EXILE,
                label: ChatPhrase::DeleteGroup.text(lang).to_string(),
                press: DrawerPress::DeleteGroup(group.id.clone()),
                danger: true,
            });
        }
    } else {
        let Some(friend) = machine.contacts().friend(target) else {
            return;
        };
        let tag = friend.person.tag.clone();
        header_title = machine.shown_name(&friend.person);
        header_col = super::rows::sender_colour(&tag, false, None, &super::rows::LOBBY_INKS);
        header_sub = place_words(friend.presence.status, friend.presence.place.as_ref(), lang);
        entries.push(MenuEntry::Action {
            icon: glyph::CHAT,
            label: ChatPhrase::WhisperButton.text(lang).to_string(),
            press: DrawerPress::Whisper(tag.clone()),
            danger: false,
        });
        if let Some(Place::Playing { game: Some(_), .. }) = &friend.presence.place
            && !at_table
        {
            entries.push(MenuEntry::Action {
                icon: glyph::EYE,
                label: ChatPhrase::WatchButton.text(lang).to_string(),
                press: DrawerPress::Watch(tag.clone()),
                danger: false,
            });
        }
        // A friend's waiting table at this client's own gateway with a chair
        // free (only such a place carries its game), not the one this player
        // already sits at: the lobby's own join.
        if let Some(Place::Room {
            game: Some(game),
            seats,
            taken,
            ..
        }) = &friend.presence.place
            && taken < seats
            && !at_table
            && machine.table().is_none_or(|table| table.game != *game)
        {
            entries.push(MenuEntry::Action {
                icon: glyph::ARROW_RIGHT,
                label: ChatPhrase::JoinButton.text(lang).to_string(),
                press: DrawerPress::Join(tag.clone()),
                danger: false,
            });
        }
        if friend.presence.status != Shown::Offline && my_table {
            entries.push(MenuEntry::Action {
                icon: glyph::PLUS,
                label: ChatPhrase::InviteToTable.text(lang).to_string(),
                press: DrawerPress::InviteToTable(tag.clone()),
                danger: false,
            });
        }
        entries.push(MenuEntry::Action {
            icon: glyph::GEAR,
            label: ChatPhrase::NicknameButton.text(lang).to_string(),
            press: DrawerPress::Nickname(tag.clone()),
            danger: false,
        });
        entries.push(MenuEntry::Action {
            icon: glyph::SHIELD,
            label: ChatPhrase::SafetyButton.text(lang).to_string(),
            press: DrawerPress::Safety(tag.clone()),
            danger: false,
        });
        entries.push(MenuEntry::Divider);
        entries.push(MenuEntry::Action {
            icon: glyph::MINUS,
            label: ChatPhrase::RemoveFriend.text(lang).to_string(),
            press: DrawerPress::Unfriend(tag.clone()),
            danger: true,
        });
        entries.push(MenuEntry::Action {
            icon: glyph::EXILE,
            label: ChatPhrase::BlockButton.text(lang).to_string(),
            press: DrawerPress::Block(tag),
            danger: true,
        });
    }
    let ui_scale = scale.as_deref().map_or(1.0, |s| s.0);
    let win_space = windows.iter().next().map_or(Vec2::new(1280.0, 720.0), |w| {
        crate::hud::scale::desktop_space(w, scale.as_deref())
    });
    let menu_w = 220.0 * zoom.0;
    let est_h = (68.0 + entries.len() as f32 * 32.0) * zoom.0;
    let raw_pos = if at.0.length_squared() > 1.0 {
        at.0 / ui_scale
    } else {
        Vec2::new((win_space.x - menu_w - 28.0).max(12.0), 180.0)
    };
    let left = raw_pos
        .x
        .min((win_space.x - menu_w - 10.0).max(8.0))
        .max(8.0);
    let top = raw_pos
        .y
        .min((win_space.y - est_h - 10.0).max(8.0))
        .max(8.0);
    let root = commands
        .spawn((
            DrawerContextMenu,
            DrawerMenuAnim(0.0),
            ChatSurface,
            RelativeCursorPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(left),
                top: Val::Px(top),
                width: zpx(220.0),
                flex_direction: FlexDirection::Column,
                row_gap: zpx(2.0),
                // A menu of the kit's (`surfaces::menu`): its padding,
                // radius, ground and rim.
                padding: UiRect::all(zpx(8.0)),
                border: UiRect::all(zpx(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_PANEL)),
                overflow: Overflow::clip(),
                ..default()
            },
            UiTransform {
                scale: Vec2::splat(0.90),
                translation: Val2::px(0.0, -4.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::shellkit::glass::ground(crate::shellkit::glass::Density::Solid),
            crate::shellkit::glass::rim(),
            crate::shellkit::surfaces::elevation_popover(),
            crate::shellkit::sheen::Sheen,
            super::window::stacked(60),
        ))
        .id();
    let header = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: zpx(2.0),
                padding: UiRect::new(zpx(8.0), zpx(8.0), zpx(4.0), zpx(6.0)),
                margin: UiRect::bottom(zpx(2.0)),
                border: UiRect::bottom(zpx(1.0)),
                ..default()
            },
            BorderColor::all(tokens::BORDER.with_alpha(0.55)),
            Pickable::IGNORE,
            children![
                (
                    Text::new(header_title),
                    tf_bold(&fonts, z(12.0)),
                    TextColor(header_col),
                    Pickable::IGNORE,
                ),
                (
                    Text::new(header_sub),
                    tf(&fonts, z(10.0)),
                    TextColor(tokens::MUTED),
                    TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id();
    commands.entity(root).add_child(header);
    for entry in entries {
        match entry {
            MenuEntry::Divider => {
                let div = commands
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: zpx(1.0),
                            margin: UiRect::vertical(zpx(3.0)),
                            ..default()
                        },
                        BackgroundColor(tokens::BORDER.with_alpha(0.45)),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(root).add_child(div);
            }
            MenuEntry::Action {
                icon,
                label,
                press,
                danger,
            } => {
                let ink = if danger {
                    palette::DANGER
                } else {
                    tokens::ACCENT
                };
                let text_col = if danger { palette::DANGER } else { tokens::INK };
                let item = commands
                    .spawn((
                        UiButton,
                        press,
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: zpx(9.0),
                            padding: UiRect::axes(zpx(8.0), zpx(5.0)),
                            border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        Feel::tinting_to(
                            Color::NONE,
                            if danger {
                                palette::DANGER.with_alpha(0.14)
                            } else {
                                tokens::SELECTED
                            },
                        ),
                        children![
                            (
                                Node {
                                    width: zpx(22.0),
                                    height: zpx(22.0),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border_radius: BorderRadius::all(zpx(5.0)),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                BackgroundColor(ink.with_alpha(0.16)),
                                Pickable::IGNORE,
                                children![(
                                    Text::new(icon.to_string()),
                                    icon_tf(&fonts, z(10.5)),
                                    TextColor(ink),
                                    Pickable::IGNORE,
                                )],
                            ),
                            (
                                Text::new(label),
                                tf_bold(&fonts, z(12.0)),
                                TextColor(text_col),
                                Pickable::IGNORE,
                            ),
                        ],
                    ))
                    .id();
                commands.entity(root).add_child(item);
            }
        }
    }
}

/// Smoothly animates the floating [`DrawerContextMenu`] on open.
fn animate_context_menu(
    time: Option<Res<Time>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut menus: Query<(&mut DrawerMenuAnim, &mut UiTransform), With<DrawerContextMenu>>,
) {
    let dt = time.map_or(0.016, |t| t.delta_secs()).clamp(0.0, 0.05);
    let reduce = prefs.is_some_and(|p| p.all().reduce_motion);
    for (mut anim, mut transform) in &mut menus {
        if anim.0 >= 1.0 {
            continue;
        }
        anim.0 = if reduce {
            1.0
        } else {
            (anim.0 + dt * 11.0).min(1.0)
        };
        let eased = 1.0 - (1.0 - anim.0).powi(3);
        let s = 0.90 + 0.10 * eased;
        let y = -4.0 * (1.0 - eased);
        transform.scale = Vec2::splat(s);
        transform.translation = Val2::px(0.0, y);
    }
}

/// What the drawer was last drawn from: the machine's revision, the search
/// box, the entry box, the keys, the field.
type DrawerKey = (u64, String, String, bool, String, usize);

/// The height of a friend's row with its margins, before the zoom. A row that
/// wraps its buttons is taller; the spacers around the window are what the
/// list measures, so this never adds up over the rows skipped.
const ROW_PITCH: f32 = 56.0;
/// A list up to this long draws every row.
const DRAWN_WHOLE: usize = 80;
/// The rows a longer list draws, and how far they reach above where it is
/// scrolled to: enough for the tallest screen at the largest zoom.
const WINDOW_ROWS: usize = 72;
const WINDOW_ABOVE: usize = 16;
/// Rows the list may scroll before the window moves: a rebuild of the rows in
/// it, so not every row, and well inside [`WINDOW_ABOVE`].
const WINDOW_STEP: usize = 8;
const _: () = assert!(WINDOW_STEP < WINDOW_ABOVE);

/// Which step of the window a list scrolled to `top` stands on.
fn window_chunk(top: f32, pitch: f32) -> usize {
    if pitch <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let rows = (top.max(0.0) / pitch) as usize;
    rows / WINDOW_STEP
}

/// The friend rows to draw of `total`, at step `chunk`, under `above` other
/// rows. A heading or a request above them is about a row high, which
/// [`WINDOW_ABOVE`] has room for.
fn row_window(total: usize, chunk: usize, above: usize) -> std::ops::Range<usize> {
    if total <= DRAWN_WHOLE {
        return 0..total;
    }
    let first = (chunk * WINDOW_STEP)
        .saturating_sub(above)
        .saturating_sub(WINDOW_ABOVE)
        .min(total.saturating_sub(WINDOW_ROWS));
    first..(first + WINDOW_ROWS).min(total)
}

/// One walk over the friends: which rows it draws, and the empty height that
/// stands for the ones it does not, so the list keeps its length.
struct RowWindow {
    rows: std::ops::Range<usize>,
    pitch: f32,
    next: usize,
    skipped: usize,
}

impl RowWindow {
    fn new(rows: std::ops::Range<usize>, pitch: f32) -> Self {
        Self {
            rows,
            pitch,
            next: 0,
            skipped: 0,
        }
    }

    /// Counts the next row; whether it is to be drawn.
    fn takes_row(&mut self, commands: &mut Commands, kids: &mut Vec<Entity>) -> bool {
        let at = self.next;
        self.next += 1;
        if self.rows.contains(&at) {
            self.close(commands, kids);
            true
        } else {
            self.skipped += 1;
            false
        }
    }

    /// Stands the rows skipped so far in as one empty height.
    fn close(&mut self, commands: &mut Commands, kids: &mut Vec<Entity>) {
        if self.skipped == 0 {
            return;
        }
        #[allow(clippy::cast_precision_loss)]
        let height = self.skipped as f32 * self.pitch;
        self.skipped = 0;
        kids.push(
            commands
                .spawn((
                    Node {
                        height: Val::Px(height),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id(),
        );
    }
}

/// The drawer's scrolling list, whose scroll survives its rebuilds.
#[derive(Component)]
pub(crate) struct DrawerList;

#[cfg(test)]
mod tests;

/// The list with nothing in it (owner, 25.11.2026: empty states for lists):
/// how a contact comes in, or that the search found no one, never a bare
/// hole under the search box. Where friend invites reach (`invites`), the
/// hint names the link the foot makes; the foot carries the button, so the
/// empty state does not repeat it.
fn nothing_listed(
    commands: &mut Commands,
    fonts: &UiFonts,
    kit: crate::shellkit::controls::Kit,
    lang: Lang,
    guest: bool,
    filter: &str,
    invites: bool,
) -> Entity {
    let (mark, said, hint) = if guest {
        (
            glyph::FRIENDS,
            ChatPhrase::ContactsEmpty.text(lang).to_owned(),
            Some(ChatPhrase::ContactsEmptyGuest),
        )
    } else if filter.is_empty() || filter.contains('#') {
        (
            glyph::FRIENDS,
            ChatPhrase::ContactsEmpty.text(lang).to_owned(),
            Some(if invites {
                ChatPhrase::ContactsEmptyHintInvite
            } else {
                ChatPhrase::ContactsEmptyHint
            }),
        )
    } else {
        (
            glyph::MAGNIFIER,
            ChatPhrase::ContactsNoMatch.fill(lang, &[filter]),
            None,
        )
    };
    let empty = crate::shellkit::states::empty(commands, kit, mark, &said, None);
    if let Some(hint) = hint {
        let words = label(
            commands,
            fonts,
            hint.text(lang).to_owned(),
            tokens::MUTED,
            false,
        );
        commands.entity(words).insert((
            TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary),
            // The empty state's whole width: a centred column measures a
            // sentence of its own at no width at all.
            Node {
                width: Val::Percent(100.0),
                ..default()
            },
        ));
        commands.entity(empty).add_child(words);
    }
    empty
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    use baylee_client_core::social::{ChatPrefs, Me, Social};
    use baylee_client_core::textbuf::TextBuffer;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn friends_search_places_add_handle_button_right_of_find_field() {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let (machine, _) = Social::start(
            Me {
                tag: "AB12".into(),
                handle: "Alice#AB12".into(),
                guest: false,
                gateway: "https://example.test".into(),
            },
            None,
            None,
            ChatPrefs::default(),
            1_000,
            &mut crate::social::OsEntropy,
        );
        app.insert_resource(fonts)
            .init_resource::<crate::social::zoom::Zoom>()
            .init_resource::<ChatUi>()
            .insert_resource(SocialHost {
                machine: Some(machine),
                ..default()
            });
        {
            let mut ui = app.world_mut().resource_mut::<ChatUi>();
            ui.drawer = true;
            ui.find = TextBuffer::new("Bob#4321");
        }
        app.world_mut().run_system_once(sync_drawer).unwrap();
        for _ in 0..4 {
            app.update();
        }

        let world = app.world_mut();
        let find_ent = world
            .query::<(Entity, &DrawerPress)>()
            .iter(world)
            .find_map(|(e, p)| (*p == DrawerPress::Find).then_some(e))
            .expect("find field");
        let add_ent = world
            .query::<(Entity, &DrawerPress)>()
            .iter(world)
            .find_map(|(e, p)| matches!(p, DrawerPress::Add(h) if h == "Bob#4321").then_some(e))
            .expect("add handle button");

        let find_parent = world.get::<ChildOf>(find_ent).unwrap().parent();
        let add_parent = world.get::<ChildOf>(add_ent).unwrap().parent();
        assert_eq!(
            find_parent, add_parent,
            "Find field and Add handle button share one row"
        );
        let row_kids = world.get::<Children>(find_parent).unwrap();
        let find_idx = row_kids.iter().position(|c| c == find_ent).unwrap();
        let add_idx = row_kids.iter().position(|c| c == add_ent).unwrap();
        assert!(find_idx < add_idx, "Find precedes Add on the row");

        let find_x = world
            .get::<bevy::ui::UiGlobalTransform>(find_ent)
            .unwrap()
            .translation
            .x;
        let add_x = world
            .get::<bevy::ui::UiGlobalTransform>(add_ent)
            .unwrap()
            .translation
            .x;
        assert!(
            find_x < add_x,
            "Find ({find_x}) must sit left of Add ({add_x})"
        );
    }
}
