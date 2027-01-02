//! The friends drawer (the beta.8 social design §11.3): requests, table and
//! group invites, friends by presence (where they are: playing, waiting, at
//! a table), groups, recent players, blocked players, adding by name, the
//! status menu and the door to the chat's privacy settings.
//!
//! One overlay for the lobby and the table, sliding in from the right
//! (`Z_MENU`'s place on the global ladder); `f` is unbound at the table
//! (`Action::Friends`), `/friends` and the chat's head open it too.

use super::friend_table::Visit;
use super::zoom::{a_sheet, z, zpx};
use crate::ui_button::{Clicks, UiButton};
use baylee_client_core::i18n::Lang;
use baylee_client_core::social::presence::Choice;
use baylee_client_core::social::{ChatPhrase, ChatView, Intent, Invited, place_name};
use baylee_protocol::social::{Place, Shown};
use bevy::prelude::*;
use bevy::ui::{RelativeCursorPosition, ScrollPosition};

use super::window::ChatSurface;
use super::{ChatUi, Entry, Field, SocialHost, UiAsk};
use crate::ambience::Feel;
use crate::hud::{UiFonts, glyph, icon_tf, palette, tf, tf_bold};
use crate::shellkit::controls::{self, Live, Weight};
use crate::shellkit::{surfaces, tokens};

mod frame;
mod line;
#[cfg(feature = "dev-control")]
pub(crate) use line::Tools as ContactRow;
mod order;
mod sync;
pub(crate) use order::Navigation;
use sync::sync_drawer;

fn touch() -> bool {
    a_sheet() || super::zoom::finger(0.) > 0.
}

fn drawer_width(zoom: super::zoom::Zoom, phone: bool) -> f32 {
    ((if phone || zoom.1.sheet { 320. } else { WIDTH }) * zoom.0).round()
}

mod context;
use context::{animate_context_menu, sync_context_menu};

/// The drawer's width.
const WIDTH: f32 = 360.0;

/// The drawer's root.
#[derive(Component)]
pub(crate) struct Drawer;

/// The floating friends button (lobby, bottom-right beside the chat pill).
#[derive(Component)]
pub(crate) struct FriendsDoor;

/// A press in the drawer.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
pub(crate) enum DrawerPress {
    Toggle,
    Close,
    Find,
    Fold(order::Section, bool),
    Add(String),
    Accept(String),
    Decline(String),
    Cancel(String),
    Whisper(String),
    Visit(Visit),
    InviteToTable(String),
    /// Call a friend, with a picture or without.
    Ring {
        tag: String,
        film: bool,
    },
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
pub(crate) struct DrawerRowTarget(pub(crate) String);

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
    crate::shellkit::entry::install::<ChatUi>(app);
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
                line::reveal,
                line::advance,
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

/// How tall the lane may grow: three cards.
const LANE_H: f32 = 260.0;
/// Between it and the chat's window.
const LANE_GAP: f32 = 16.0;

/// How high the lane has to stand to be clear of the chat's `window`, where
/// the two would meet: the player puts that window anywhere, and at its own
/// place, bottom left, it is nowhere near. `lane` is the lane's left and
/// right edge and its foot.
fn clear_of(window: &Node, lane: (f32, f32, f32), zoom: f32) -> Option<f32> {
    let px = |v: Val| if let Val::Px(v) = v { Some(v) } else { None };
    let (left, width, bottom) = (px(window.left)?, px(window.width)?, px(window.bottom)?);
    // Folded to its head it is as tall as that.
    let top = bottom + px(window.height).unwrap_or(48.0 * zoom);
    let (from, to, foot) = lane;
    let meets = left < to && left + width > from && bottom < foot + LANE_H && top + LANE_GAP > foot;
    meets.then_some(top + LANE_GAP)
}

/// Keeps the lane of notices in the content area: left of the friends list
/// (RC: it was clipped by it) and clear of the chat's window. A phone's lane
/// hangs from the top, centred beside the drawer.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy system: the lane, its node and where it stood
fn clear_the_lane(
    mut commands: Commands,
    host: Res<SocialHost>,
    ui: Res<ChatUi>,
    slide: Res<DrawerSlide>,
    zoom: Res<super::zoom::Zoom>,
    (windows, scale): (Query<&Window>, Option<Res<UiScale>>),
    phase: Option<Res<State<crate::DuelPhase>>>,
    mut lanes: Query<
        (Entity, &mut Node, Option<&LaneBase>, &mut UiTransform),
        With<crate::notices::place::ToastLane>,
    >,
    chats: Query<
        &Node,
        (
            With<super::window::LobbyChat>,
            Without<crate::notices::place::ToastLane>,
        ),
    >,
) {
    let at_table = phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed);
    let window_w = windows.iter().next().map_or(1280.0, |w| {
        crate::hud::scale::desktop_space(w, scale.as_deref()).x
    });
    for (lane, mut node, base, mut transform) in &mut lanes {
        if matches!(node.right, Val::Percent(_)) {
            let unit = scale.as_deref().map_or(1., |s| s.0);
            let x = px(-slide.0 * 160. / unit);
            if transform.translation.x != x {
                transform.translation.x = x;
            }
            continue;
        }
        let base = base.copied().unwrap_or_else(|| {
            let base = LaneBase {
                right: node.right,
                bottom: node.bottom,
            };
            commands.entity(lane).try_insert(base);
            base
        });
        if let (Val::Px(edge), Val::Auto, Val::Px(_)) = (base.right, base.bottom, node.width) {
            let width = drawer_width(*zoom, true);
            let room = if ui.drawer { width } else { 0. };
            let right = px(edge + room);
            transform.translation.x = px(room - (slide.0 * width).round());
            if node.right != right {
                node.right = right;
            }
            continue;
        }
        let (Val::Px(right), Val::Px(bottom)) = (base.right, base.bottom) else {
            continue;
        };
        // Commit the final inset once. Only the transform follows the drawer.
        let room = if ui.drawer && host.active() {
            DrawerSlide(1.).room(zoom.0)
        } else {
            0.
        };
        let offset = if host.active() {
            room - slide.room(zoom.0)
        } else {
            0.
        };
        if transform.translation.x != px(offset) {
            transform.translation.x = px(offset);
        }
        let (right, bottom) = if host.active() && !at_table {
            let right = right + room;
            let to = window_w - right;
            let width = if let Val::Px(w) = node.width {
                w
            } else {
                290.0
            };
            let clear = chats
                .iter()
                .next()
                .filter(|_| ui.open)
                .and_then(|chat| clear_of(chat, (to - width, to, bottom), zoom.0));
            (right, clear.unwrap_or(bottom))
        } else {
            (right + room, bottom)
        };
        if node.right != Val::Px(right) {
            node.right = Val::Px(right);
        }
        if node.bottom != Val::Px(bottom) {
            node.bottom = Val::Px(bottom);
        }
    }
}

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
    (mut slide, mut progress): (ResMut<DrawerSlide>, Local<f32>),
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
    let step = (time.delta_secs() / 0.22).max(0.);
    *progress = if still {
        target
    } else if open {
        (*progress + step).min(1.)
    } else {
        (*progress - step).max(0.)
    };
    let t = *progress * *progress * (3. - 2. * *progress);
    if (slide.0 - t).abs() > f32::EPSILON {
        slide.0 = t;
    }
    let width = drawers
        .iter()
        .next()
        .and_then(|(n, _, _)| {
            if let Val::Px(w) = n.width {
                Some(w)
            } else {
                None
            }
        })
        .unwrap_or(WIDTH * zoom.0);
    let room = (slide.0 * width).round();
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
    let margin = if open && !at_table { width } else { 0. };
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
pub(super) fn asks(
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
                ui.open = true;
                ui.minimised = false;
                if let Some(duel) = duel.as_deref_mut().filter(|_| at_table) {
                    duel.log_open = false;
                }
                super::window::select(&mut host, &mut ui, ChatView::of(&conv));
            }
            UiAsk::Drawer => ui.drawer = true,
            UiAsk::Join { game, door } => {
                if let Some(joins) = joins.as_deref_mut()
                    && !at_table
                {
                    joins.0.push(crate::lobby::ChatJoin::Table(game, door));
                    ui.drawer = false;
                    ui.typing = false;
                }
            }
            UiAsk::JoinDraft { draft, door } => {
                if let Some(joins) = joins.as_deref_mut()
                    && !at_table
                {
                    joins.0.push(crate::lobby::ChatJoin::Draft(draft, door));
                    ui.drawer = false;
                    ui.typing = false;
                }
            }
            UiAsk::Gateways { origin } => {
                if let Some(joins) = joins.as_deref_mut()
                    && !at_table
                {
                    joins.0.push(crate::lobby::ChatJoin::Elsewhere(origin));
                    ui.drawer = false;
                    ui.typing = false;
                }
            }
            UiAsk::Follow { tag } => {
                if let (Some(state), Some(machine)) = (lobby.as_deref_mut(), host.machine()) {
                    super::friend_table::follow(state, machine, &mut ui, &tag, at_table);
                }
            }
            UiAsk::Watch { game } => {
                if let Some(lobby) = lobby.as_deref_mut()
                    && !at_table
                    && lobby.lobby.watch_table(&game)
                {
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
    people: Query<&crate::shellkit::avatar::PersonLink>,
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
            if people
                .get(entity)
                .is_ok_and(|p| !p.guest && crate::shellkit::avatar::valid_handle(&p.handle))
            {
                break;
            }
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
#[allow(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::type_complexity
)] // one arm per control
fn presses(
    mut clicks: Clicks<DrawerPress>,
    (time, mut last, mut page): (
        Option<Res<Time>>,
        Local<Option<(String, f64)>>,
        Option<ResMut<crate::lobby::ranked_profile::Page>>,
    ),
    taps: Option<MessageReader<bevy::picking::events::PointerClick>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
    (mut more, mut menu_at, mut rings): (
        Local<Option<String>>,
        Option<ResMut<DrawerMenuAt>>,
        Option<super::call::ask::Asks>,
    ),
    (windows, scale, zoom): (
        Query<&Window>,
        Option<Res<UiScale>>,
        Option<Res<super::zoom::Zoom>>,
    ),
) {
    let mut clicked: Vec<DrawerPress> = clicks.read();
    if ui.contacts.open {
        ui.contacts.open = false;
        if let Some((_, action)) = &ui.contacts.cursor {
            clicked.push(action.clone());
        }
    }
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
    let zoom = zoom.map_or_default(|zoom| *zoom);
    let logical_w = windows.iter().next().map_or(1280.0, |w| {
        crate::hud::scale::desktop_space(w, scale.as_deref()).x
    });
    // On narrow viewports where drawer and chat cannot fit
    // side-by-side, opening a conversation steps the drawer aside cleanly. A
    // phone's chat is as wide as the screen, however wide that is.
    let narrow_for_both = logical_w < (WIDTH + 344.0) * zoom.0 || zoom.1.sheet;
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
            DrawerPress::Fold(section, fold) => {
                ui.contacts.folds.insert(section, fold);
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
                if let Some(t) = time.as_ref().map(|t| t.elapsed_secs_f64()) {
                    if last
                        .as_ref()
                        .is_some_and(|(who, when)| *who == tag && t - when < 0.38)
                        && let Some(page) = page.as_deref_mut()
                        && let Some(m) = host.machine()
                        && let p = m.person(&tag)
                        && !p.guest
                    {
                        page.open(&p.handle);
                        *last = None;
                        continue;
                    }
                    *last = Some((tag.clone(), t));
                }
                host.act(Intent::Whisper { tag });
                ui.typing = true;
                ui.field = Field::Composer;
                if narrow_for_both {
                    ui.drawer = false;
                }
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::Visit(visit) => {
                visit.press(&mut host, lobby.as_deref(), ui.at_table);
                *more = None;
                ui.drawer_menu = None;
            }
            DrawerPress::Ring { tag, film } => {
                if let Some(rings) = &mut rings {
                    rings.ask(super::call::state::Press::Ring { tag, film });
                }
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
    let _zoom = super::zoom::Scope::new(*zoom);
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
        .spawn(super::glass::layer(
            crate::shellkit::look::Hour::Tavern,
            super::glass::Glass::Panel,
            zpx(18.0),
        ))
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
        Some(Place::Playing { name, .. })
            if let Some(format) = baylee_protocol::social::ranked_format(name) =>
        {
            let ranked = baylee_client_core::Phrase::HomeRanked.text(lang);
            let format = baylee_client_core::lobby::shelf::format_label(lang, format);
            format!("{ranked} · {format}")
        }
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

#[cfg(test)]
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
/// request's row keeps its height, and the wrapper stays for a finger.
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
fn invites_here(lobby: Option<&crate::LobbyState>, at_table: bool) -> bool {
    !at_table && lobby.is_some_and(|lobby| lobby.central_handle().is_some())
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

/// The fixed height of a contact row before zoom.
const ROW_PITCH: f32 = 56.0;
/// A list up to this long draws every row.
const DRAWN_WHOLE: usize = 80;
/// The rows a longer list draws, and how far they reach above where it is
/// scrolled to: enough for the tallest screen at the largest zoom.
const WINDOW_ROWS: usize = 72;
const WINDOW_ABOVE: usize = 16;
/// Rows the list may scroll before the mounted window moves.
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

/// Space outside the mounted window is measured from the real heights,
/// including headings.
fn spacers(heights: &[f32], range: std::ops::Range<usize>) -> [f32; 2] {
    [
        heights[..range.start].iter().sum(),
        heights[range.end..].iter().sum(),
    ]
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

    /// The drawer of somebody who searches for `find`, laid out at `zoom`.
    fn laid_out((name, tag): (&str, &str), find: &str, zoom: crate::social::zoom::Zoom) -> App {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let (machine, _) = Social::start(
            Me {
                tag: tag.into(),
                handle: format!("{name}#{tag}"),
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
            .insert_resource(zoom)
            .init_resource::<ChatUi>()
            .insert_resource(SocialHost {
                machine: Some(machine),
                ..default()
            });
        {
            let mut ui = app.world_mut().resource_mut::<ChatUi>();
            ui.drawer = true;
            ui.find = TextBuffer::new(find);
        }
        app.world_mut().run_system_once(sync_drawer).unwrap();
        for _ in 0..4 {
            app.update();
        }
        app
    }

    /// Between the face and a finger's three buttons there is room for a short
    /// name and its tag; a longer name has the line to itself.
    #[test]
    fn the_name_in_the_head_is_never_under_its_tag() {
        use crate::social::zoom::{Hand, Zoom};
        let hand = Hand {
            least: 44.,
            sheet: true,
            layout: default(),
        };
        for (name, below) in [("Al", false), ("DevAdmin", true)] {
            let mut app = laid_out((name, "22f4"), "", Zoom(1., hand));
            let world = app.world_mut();
            let mut all = world.query::<(
                &Text,
                &bevy::text::TextLayoutInfo,
                &ComputedNode,
                &bevy::ui::UiGlobalTransform,
            )>();
            // Where the words stand, which may be wider than their node.
            let [name, tag] = [name, "#22f4"].map(|words| {
                let (_, drawn, node, at) = (all.iter(world))
                    .find(|(text, ..)| text.0 == words)
                    .expect(words);
                let from = at.translation - node.size() / 2.;
                Rect::from_corners(from, from + drawn.size)
            });
            assert!(name.intersect(tag).is_empty(), "{name:?} under {tag:?}");
            assert_eq!(tag.min.y >= name.max.y, below, "{name:?}, {tag:?}");
        }
    }

    #[test]
    fn friends_search_places_a_request_in_a_row_below_the_field() {
        let mut app = laid_out(("Alice", "AB12"), "Bob#4321", default());
        let world = app.world_mut();
        let find_ent = world
            .query::<(Entity, &DrawerPress)>()
            .iter(world)
            .find_map(|(e, p)| (*p == DrawerPress::Find).then_some(e))
            .expect("find field");
        let row = world
            .query::<(Entity, &line::Tools)>()
            .iter(world)
            .find_map(|(e, t)| (t.key == "add:4321").then_some(e))
            .expect("request row");
        let add_ent = world
            .query::<(Entity, &DrawerPress, &ChildOf)>()
            .iter(world)
            .find_map(|(e, p, parent)| {
                (matches!(p, DrawerPress::Add(h) if h == "Bob#4321") && parent.parent() != row)
                    .then_some(e)
            })
            .expect("request action in its square");

        let centre = |e| {
            world
                .get::<bevy::ui::UiGlobalTransform>(e)
                .unwrap()
                .translation
        };
        let size = |e| world.get::<ComputedNode>(e).unwrap().size();
        assert_eq!(size(find_ent).y, 40.);
        assert!(centre(add_ent).y >= centre(find_ent).y + 20. + 28.);
        assert!(centre(add_ent).x < centre(find_ent).x + size(find_ent).x / 2.);
        assert_eq!(size(row).y, 56.);
        assert_eq!(size(add_ent), Vec2::splat(32.));
        assert_eq!(centre(add_ent).y, centre(row).y);
    }
}
