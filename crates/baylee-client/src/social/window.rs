//! The one chat window (the chat window design §1–§3, §8): at the table in
//! the log's panel (its frame, size and surface; the log one of its tabs),
//! in the lobby docked bottom-right on the kit's panel. Inside either frame
//! the tab row, the Group tab's bar, the list and the composer are the same
//! code.
//!
//! Everything is retained and redrawn only when what it shows changed: the
//! tab row on its counts, the list on the lines it admits (and, on the Log
//! tab, only the lines that arrived), the composer on its text. At rest
//! nothing here writes.

use super::zoom::{z, zpx};
use crate::ui_button::{Clicks, UiButton};
use baylee_client_core::i18n::Lang;
use baylee_client_core::social::{
    ChatPhrase, ChatTab, ComposerKey, ConvId, GroupRef, Intent, Social, TabFilter, TableContext,
    Target,
};
use baylee_protocol::social::Conv;
use bevy::prelude::*;
use bevy::ui::{RelativeCursorPosition, ScrollPosition};

use super::rows::{self, Inks, LOBBY_INKS, RowStyle, TABLE_INKS};
use super::{ChatUi, Field, SocialHost};
use crate::ambience::Feel;
use crate::hud::logpanel::{self, LogFollow, LogList, PhaseRun};
use crate::hud::{UiFonts, glyph, icon_tf, palette, tf, tf_bold, tf_italic};
use crate::{ChatDoor, Duel, DuelPhase};
pub(crate) use filter::FilterDialog;
use filter::filter_dialog;
#[cfg(test)]
pub(crate) use frame::Pop;
pub(crate) use frame::lobby_panel_height;
use frame::{pop_the_lobby_chat, sync_lobby_window};
#[cfg(test)]
pub(crate) use head::COUNT_PILL;
pub(crate) use head::count_pill;
use head::{group_bar, head_parts};
// What the chat's tests read of a line's arrival.
#[cfg(test)]
pub(crate) use list::{ARRIVE_SECS, Arrive, UnreadDivider};
use list::{arrive, fill_list, note_the_marker};
pub(crate) use older::{Older, OlderPress};
use paint::fill;
use place::{LobbyChatPlacing, lobby_panel_place, lobby_room};
use presses::presses;
pub(crate) use presses::save_prefs;
pub(crate) use reading::window_focused;
use reading::{covered, mark_read, panel_follows_the_window, stamp_arrivals};
use resize::{LobbyChatSizing, lobby_panel_size};
pub(crate) use room::RoomChat;
#[cfg(test)]
pub(crate) use room::RoomSlot;
use tabs::{doors, first_unread, keep_the_tab, panel_intent};
pub(crate) use tabs::{
    drawn_tabs, open_on_chat, select_tab, shown_group, tab_conv, tab_filter, tab_name,
};

/// The tab row's height in the chat window.
const LOBBY_ROW_H: f32 = 34.0;
/// The Group tab's bar.
const SUB_H: f32 = 24.0;
/// A head button.
const HEAD_BTN: f32 = 22.0;
/// The lobby panel's width.
const LOBBY_W: f32 = 560.0;
/// How many chat lines a tab draws (older ones stay in the machine).
const CHAT_ROWS: usize = 200;
/// How many log lines the All tab merges in.
const ALL_LOG_ROWS: usize = 150;
/// The lobby panel's place on the global ladder: over the lobby, under the
/// report form (1000).
pub(crate) const G_PANEL: i32 = 900;

/// A chat surface's place in the stacking order, as its offset over
/// [`G_PANEL`]: at the table over the table's own bands, in the lobby
/// between the page and the shell's popovers (`shellkit::tokens::z`), so the
/// account menu, a modal and a notice stand over the docked chat (#RC:
/// the account menu opened under the friends list and the chat window
/// hid "Open table").
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Stack(pub(crate) i32);

/// The chat at the foot of the table: over the hand's band and under
/// everything the game puts in front of it, the end screen first of all.
fn dock_stack() -> (GlobalZIndex, Stack) {
    stacked(-G_PANEL)
}

/// The global index and its [`Stack`] for a surface `offset` over
/// [`G_PANEL`] at the table.
pub(crate) fn stacked(offset: i32) -> (GlobalZIndex, Stack) {
    (GlobalZIndex(G_PANEL + offset), Stack(offset))
}

/// The elevation of the lobby window and the table's panel: the kit's own
/// for a window that floats over the page without a scrim.
fn elevation() -> BoxShadow {
    crate::shellkit::surfaces::elevation_floating()
}

/// Where a surface `offset` over [`G_PANEL`] at the table stands in the
/// lobby: the window and the drawer just over the page, the chat's own
/// menus under the shell's popovers, its sheets with the shell's sheets and
/// its toasts with the shell's toasts.
pub(crate) fn lobby_z(offset: i32) -> i32 {
    use crate::shellkit::tokens::z;
    match offset {
        0 => z::PAGE + 2,
        1 => z::PAGE + 3,
        40 => z::TOAST,
        50 | 51 => z::SHEET + 1,
        70 => z::SHEET + 2,
        menu => (z::PAGE + 5 + menu / 15).min(z::POPOVER - 1),
    }
}

/// Moves every chat surface to its band for where the player is, before
/// the stacking is worked out.
pub(crate) fn restack(
    phase: Option<Res<State<DuelPhase>>>,
    mut surfaces: Query<(&Stack, &mut GlobalZIndex)>,
) {
    let at_table = phase.is_some_and(|p| *p.get() != DuelPhase::Closed);
    for (stack, mut z) in &mut surfaces {
        let want = if at_table {
            G_PANEL + stack.0
        } else {
            lobby_z(stack.0)
        };
        if z.0 != want {
            z.0 = want;
        }
    }
}

/// A press on one of the window's controls.
#[derive(Component, Clone, Debug, PartialEq)]
pub(crate) enum ChatPress {
    /// A tab.
    Tab(ChatTab),
    /// The head's gear: this tab's filters.
    Gear,
    Compact,
    Search,
    FocusSearch,
    SearchAll,
    DismissQuote,
    Share,
    ShareNext(bool),
    ShareConfirm,
    /// The encryption line under the tabs: the encryption sheet.
    Lock,
    /// The head's cross.
    Close,
    /// Folds the chat at the foot of the table away.
    Fold,
    /// Opens it as the large window.
    Larger,
    /// The lobby's minimise.
    Minimise,
    /// The lobby's pill, or its minimised row: open.
    Restore,
    /// The composer's chip: the next target.
    Chip,
    /// The composer's box: take the keys.
    Field,
    /// The send button.
    Send,
    /// A suggestion's row.
    Suggestion(usize),
    /// The tables sat at before.
    Older(OlderPress),
    /// The Group tab's name: its dropdown.
    GroupMenu,
    /// A group in the dropdown.
    ShowGroup(String),
    /// The dropdown's "New group…".
    NewGroup,
    /// A filter box.
    Filter(FilterKind),
    /// Restore the tab's own message type while preserving custom filters.
    RevealChannel(ChatTab),
    /// The filter dialog's Reset.
    FilterReset,
    /// The filter dialog's Done.
    FilterDone,
    /// The head's friends button: the drawer.
    Friends,
}

/// One box of the filter dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FilterKind {
    Log,
    Global,
    Table,
    Team,
    Whispers,
    Groups,
    Notices,
    Presence,
    Timestamps,
}

/// A part of a drawn window, by role.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Head,
    Sub,
    Note,
    List,
    Composer,
}

/// The lobby's panel root.
#[derive(Component)]
pub(crate) struct LobbyChat;

/// The list's track, hidden until the list actually overflows.
#[derive(Component)]
pub(crate) struct ChatScrollbar;

/// Top or bottom scroll overflow edge indicator on the chat message list.
#[derive(Component, Clone, Copy)]
pub(crate) struct ChatScrollEdge {
    pub(crate) top: bool,
}

/// Marks a node of the chat's own (the panel, the drawer, a sheet): a
/// press anywhere else takes the keys back from the composer.
#[derive(Component)]
pub(crate) struct ChatSurface;

/// What one frame of the window last drew, part by part.
#[derive(Default, Debug)]
pub(crate) struct Drawn {
    /// The root it drew into.
    root: Option<Entity>,
    head: Option<Entity>,
    sub: Option<Entity>,
    note: Option<Entity>,
    list: Option<Entity>,
    composer: Option<Entity>,
    head_key: u64,
    sub_key: u64,
    note_key: u64,
    list_key: u64,
    editor: composer::Mounted,
    /// The composer is put away: an older table is shown.
    unwritable: bool,
    /// On the Log tab: how many of the book's lines are drawn, and where
    /// they left the phase headings.
    log_lines: usize,
    run: PhaseRun,
    /// The Log tab's bounded window of mounted rows.
    rows: logpanel::virtual_list::VirtualLog,
    /// A chat tab's drawn lines, in the order asked, and everything else
    /// the list was drawn from: a line more on the same list is appended.
    chat_lines: Vec<list::Signature>,
    chat_rows: Vec<Entity>,
    chat_base: u64,
    /// What we checked for the last chat draw, including lines stamped a frame
    /// after receipt. The box can change without querying the whole archive.
    chat_scan: Option<(u64, u64, usize)>,
    /// The tab the list shows and the newest arrival stamp drawn on it: a
    /// row newer than that arrives with a movement.
    shown_tab: Option<ChatTab>,
    /// What it shows of the older tables.
    shown_older: Option<Older>,
    newest: u64,
}

/// The drawn chat window.
#[derive(Resource, Default)]
pub(crate) struct Windows {
    lobby: Drawn,
}

/// Which frame a window stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Frame {
    Table,
    /// The chat at the foot of the table.
    Dock,
    /// The chat in the waiting room, under the seats.
    Room,
    Lobby,
}

impl Frame {
    fn inks(self) -> Inks {
        match self {
            Self::Table | Self::Dock => TABLE_INKS,
            Self::Room | Self::Lobby => LOBBY_INKS,
        }
    }

    fn row_h(self) -> f32 {
        match self {
            Self::Dock => dock::HEAD_H,
            Self::Table | Self::Room | Self::Lobby => LOBBY_ROW_H,
        }
    }

    /// The radius of the window's upper corners: the kit's panel radius in
    /// the lobby, where it is a window among the shell's; at a table the
    /// log strip's it grows out of.
    pub(crate) const fn radius(self) -> f32 {
        match self {
            Self::Lobby | Self::Room => crate::shellkit::tokens::RADIUS_PANEL,
            Self::Table | Self::Dock => 6.0,
        }
    }
}

/// Installs the window's systems.
pub(crate) fn install(app: &mut App) {
    crate::ui_button::install(app);
    stops::install(app);
    app.add_systems(
        PostUpdate,
        restack
            .before(bevy::ui::UiSystems::Prepare)
            .before(bevy::ui::UiSystems::Stack),
    );
    app.add_systems(
        PostUpdate,
        (resize::cursor, place::cursor)
            .chain()
            .after(crate::cursor::follow_the_pointer),
    );
    app.init_resource::<Windows>()
        .init_resource::<LobbyChatSizing>()
        .init_resource::<LobbyChatPlacing>()
        .init_resource::<preview::ChatHover>()
        .init_resource::<preview::Pinned>()
        .add_systems(
            Update,
            (
                doors,
                keep_the_tab,
                dock::stand,
                room::stand,
                stamp_arrivals,
                note_the_marker,
                mark_read,
                (
                    presses.after(crate::shellkit::focus::FocusSystems),
                    composer::composer_cursor_drag,
                )
                    .chain(),
                panel_follows_the_window,
                pop_the_lobby_chat,
                arrive,
                resize::resize,
                place::drag,
                (
                    sync_lobby_window
                        .after(crate::hud::sync_log)
                        .before(crate::hud::follow_the_log),
                    (stops::wear, stops::land, stops::keep_in_view).chain(),
                    place::round_the_foot,
                    age_encryption_note,
                    show_scrollbars_only_on_overflow,
                )
                    .chain(),
                follow_in_the_lobby
                    .run_if(not(in_state(DuelPhase::Playing)))
                    .run_if(not(in_state(DuelPhase::Finished))),
                wheel_in_the_lobby
                    .run_if(not(in_state(DuelPhase::Playing)))
                    .run_if(not(in_state(DuelPhase::Finished)))
                    .run_if(resource_exists::<Messages<bevy::picking::events::PointerScroll>>),
                (
                    preview::adventure_links,
                    preview::hover,
                    preview::sync,
                    preview::scryfall_links
                        .run_if(resource_exists::<Messages<bevy::picking::events::PointerClick>>),
                )
                    .chain(),
                lobby_card_links
                    .run_if(not(in_state(DuelPhase::Playing)))
                    .run_if(not(in_state(DuelPhase::Finished))),
                filter_dialog,
            )
                .chain()
                .run_if(resource_exists::<UiFonts>),
        );
}

/// A cheap fingerprint of anything hashable, for the redraw keys.
pub(crate) fn key_of<T: std::hash::Hash>(value: &T) -> u64 {
    use std::hash::Hasher as _;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// The swatch a sender wears: their seat's colour, when they hold a chair
/// at this table (§5).
fn swatch_of(duel: Option<&Duel>, tag: Option<&str>) -> Option<Color> {
    let duel = duel?;
    let statics = duel.display_statics()?;
    let tag = tag?;
    let seat = statics
        .seats
        .iter()
        .find(|s| baylee_client_core::social::tag_of(&s.display_name) == Some(tag))?;
    let reader = duel.view.as_ref().map(|v| v.seat)?;
    Some(crate::hud::seat_colour(reader, Some(statics), seat.player))
}

type NewLobbyLink = (
    Added<rows::ChatCardLink>,
    Without<crate::adventure_marks::AdventureCardLink>,
);

/// In the lobby a chat card link previews as a pool row does (§12.3): the
/// lobby's preview reads the [`crate::lobby::HoverCard`] it carries, the
/// pool's printing when the pool has the card, else its text face.
fn lobby_card_links(
    mut commands: Commands,
    links: Query<(Entity, &rows::ChatCardLink), NewLobbyLink>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
) {
    for (entity, link) in &links {
        let pool = lobby.as_ref().map(|l| l.lobby.builder().pool());
        let card = pool
            .and_then(|pool| pool.iter().find(|c| c.index == link.card))
            .map_or_else(
                || crate::lobby::hover_of_index(link.card),
                crate::lobby::hover_of_card,
            );
        commands.entity(entity).try_insert(card);
    }
}

/// Whether a computed list needs a vertical scrollbar.
fn overflows(node: &ComputedNode) -> bool {
    node.content_size().y > node.size().y + 0.5
}

/// Automatically dismisses the E2E encryption banner (`Part::Note`) after a
/// few seconds so it frees up vertical space for the chat history.
fn age_encryption_note(
    time: Option<Res<Time>>,
    mut notes: Query<(&Part, &mut Node)>,
    mut elapsed: Local<f32>,
) {
    let dt = time.map_or(0.0, |t| t.delta_secs()).clamp(0.0, 0.1);
    for (part, mut node) in &mut notes {
        if *part != Part::Note {
            continue;
        }
        if node.is_changed() && node.display == Display::Flex {
            *elapsed = 0.0;
            continue;
        }
        if node.display == Display::Flex {
            *elapsed += dt;
            if *elapsed >= 5.0 {
                node.display = Display::None;
            }
        }
    }
}

/// Gives the track its space only when there is somewhere to scroll to, and
/// shows the top/bottom scroll overflow indicators when more messages lie
/// above or below the viewport.
#[allow(clippy::type_complexity)]
fn show_scrollbars_only_on_overflow(
    lists: Query<(&ComputedNode, Option<&ScrollPosition>), With<LogList>>,
    children_q: Query<&Children>,
    parents: Query<&ChildOf>,
    mut tracks: Query<(Entity, &mut Visibility), (With<ChatScrollbar>, Without<ChatScrollEdge>)>,
    mut edges: Query<(Entity, &ChatScrollEdge, &mut Node), Without<ChatScrollbar>>,
) {
    let body_list = |entity: Entity| -> Option<(&ComputedNode, Option<&ScrollPosition>)> {
        let parent = parents.get(entity).ok()?.parent();
        if let Ok(found) = lists.get(parent) {
            return Some(found);
        }
        let kids = children_q.get(parent).ok()?;
        kids.iter().find_map(|c| lists.get(c).ok())
    };
    for (entity, mut vis) in &mut tracks {
        let overflow = body_list(entity).is_some_and(|(node, _)| overflows(node));
        vis.set_if_neq(if overflow {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (entity, edge, mut node) in &mut edges {
        let show = body_list(entity).is_some_and(|(list_node, scroll)| {
            let scroll_y = scroll.map_or(0.0, |s| s.y);
            let scale = list_node.inverse_scale_factor();
            let max_scroll = (list_node.content_size().y - list_node.size().y).max(0.0) * scale;
            if max_scroll <= 1.5 {
                false
            } else if edge.top {
                scroll_y > 1.5
            } else {
                scroll_y < max_scroll - 1.5
            }
        });
        let display = if show { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}

/// The lobby's list follows its end as the table's does: the log's own
/// follower, under a name of its own (one system may stand in a schedule
/// once, and the table's is ordered against).
#[allow(clippy::type_complexity)] // the log follower's own queries
fn follow_in_the_lobby(
    lists: Query<
        (
            &mut ScrollPosition,
            &ComputedNode,
            &mut LogFollow,
            Has<logpanel::Virtualized>,
        ),
        With<LogList>,
    >,
    pills: Query<&mut Node, With<logpanel::LogNewBelow>>,
    words: Query<(&mut Node, &logpanel::LogPillWords), Without<logpanel::LogNewBelow>>,
) {
    crate::hud::follow_the_log(lists, pills, words);
}

/// The wheel over the chat's lists in the lobby (the table's `hud::scrolls`
/// takes it there): the list under the pointer scrolls, by lines.
fn wheel_in_the_lobby(
    mut wheels: MessageReader<bevy::picking::events::PointerScroll>,
    parents: Query<&ChildOf>,
    mut lists: Query<(&mut ScrollPosition, &ComputedNode), With<crate::hud::Scrolls>>,
) {
    for wheel in wheels.read() {
        let travel = match wheel.unit {
            bevy::input::mouse::MouseScrollUnit::Line => wheel.y * 24.0,
            bevy::input::mouse::MouseScrollUnit::Pixel => wheel.y,
        };
        let mut current = Some(wheel.entity);
        for _ in 0..10 {
            let Some(entity) = current else { break };
            if let Ok((mut at, node)) = lists.get_mut(entity) {
                let scale = node.inverse_scale_factor();
                let end = (node.content_size().y - node.size().y).max(0.0) * scale;
                let y = (at.y - travel).clamp(0.0, end);
                if (at.y - y).abs() > f32::EPSILON {
                    at.y = y;
                }
                break;
            }
            current = parents.get(entity).ok().map(ChildOf::parent);
        }
    }
}

mod composer;
mod dock;
mod filter;
pub(super) mod frame;
mod head;
pub(crate) mod list;
pub(crate) mod older;
mod paint;
mod place;
mod presses;
pub(crate) mod preview;
mod reading;
mod resize;
mod room;
pub(crate) mod stops;
mod tabs;
#[cfg(test)]
mod tests;
