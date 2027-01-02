//! The one chat window (the chat window design §1–§3, §8): at the table in
//! the log's panel (its frame, size and surface; the log one of its tabs),
//! in the lobby docked bottom-left on the kit's panel. Inside either frame
//! the tab row, the bar under it, the list and the composer are the same
//! code.
//!
//! Everything is retained and redrawn only when what it shows changed: the
//! tab row on its counts, the list on the lines it admits (and, on the Log
//! tab, only the lines that arrived), the composer on its text. At rest
//! nothing here writes.

use super::zoom::{fpx, least, z, zpx};
use crate::ui_button::{Clicks, UiButton};
use baylee_client_core::i18n::Lang;
use baylee_client_core::social::{
    ChatPhrase, ChatTab, ChatView, ComposerKey, ConvId, GroupRef, Intent, Social, TabFilter, Target,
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
use baylee_client_kit::keyed;
pub(crate) use filter::FilterDialog;
use filter::filter_dialog;
#[cfg(test)]
pub(crate) use frame::Pop;
use frame::{pop_the_lobby_chat, sync_lobby_window};
#[cfg(test)]
pub(crate) use head::COUNT_PILL;
pub(crate) use head::count_pill;
pub(crate) use head::line_button;
pub(super) use head::rail_order;
// What the chat's tests read of a line's arrival.
use held::Held;
#[cfg(test)]
pub(crate) use list::{ARRIVE_SECS, Arrive, UnreadDivider};
use list::{arrive, fill_list, note_the_marker};
pub(crate) use older::{Older, OlderPress};
use paint::fill;
use place::lobby_room;
use presses::presses;
pub(crate) use presses::save_prefs;
pub(crate) use reading::window_focused;
use reading::{covered, mark_read, panel_follows_the_window, stamp_arrivals};
#[cfg(test)]
pub(crate) use room::RoomSlot;
pub(crate) use room::{RoomChat, RoomSeat};
pub(crate) use tabs::{
    close_view, open_on_chat, select, select_next, select_tab, shut, tab_name, view_name,
};
use tabs::{doors, first_unread, keep_the_tab, panel_intent};

/// The head's height on a desktop.
const LOBBY_ROW_H: [f32; 3] = [48.0, 40.0, 32.0];
/// The bar used while reading older tables.
const SUB_H: f32 = 24.0;
/// A head button.
const HEAD_BTN: [f32; 3] = [32.0, 30.0, 26.0];
/// The lobby panel's width.
const LOBBY_W: f32 = 640.0;
/// The window's height until the player changes it.
const LOBBY_H: f32 = 440.0;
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
/// menus under the shell's popovers, its sheets with the shell's sheets, its
/// toasts and a call with the shell's toasts, and a call's own sheet over it.
pub(crate) fn lobby_z(offset: i32) -> i32 {
    use crate::shellkit::tokens::z;
    match offset {
        0 => z::PAGE + 2,
        1 => z::PAGE + 3,
        40 => z::TOAST,
        41 => z::TOAST + 1,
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
#[require(crate::ui_button::Reachable)]
pub(crate) enum ChatPress {
    /// A tab.
    Tab(ChatView),
    Start,
    FindPerson,
    NewGroup,
    Reply(baylee_client_core::social::LineKey),
    Copy(baylee_client_core::social::LineKey),
    /// The cross of a person's tab.
    CloseTab(ConvId),
    /// The head's gear: this tab's filters.
    Gear,
    /// How closely the chat is set.
    Layout(crate::settings::ChatLayout),
    Search,
    FocusSearch,
    DismissSearch,
    SearchAll,
    DismissQuote,
    Share,
    LinkKind(baylee_client_core::social::compose::Kind),
    LinkSearch,
    /// The lock opens the encryption sheet.
    Lock,
    /// The head's cross.
    Close,
    /// The lobby's minimise.
    Minimise,
    /// The lobby's pill, or its minimised row: open.
    Restore,
    /// The composer's chip: the next tab one can write in.
    Chip,
    /// The composer's box: take the keys.
    Field,
    /// The send button.
    Send,
    /// A suggestion's row.
    Suggestion(super::attach::Pick),
    Exchange(usize),
    ReadDeck(baylee_client_core::social::LineKey),
    WatchReplay(baylee_client_core::social::LineKey),
    /// The tables sat at before.
    Older(OlderPress),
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
    /// An answer under a line: to one that was not sent, or to the question
    /// whether it goes to somebody's new keys.
    Line(baylee_client_core::social::LineKey, rows::LineAct),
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

/// The native drag target stays mounted while its ink fades.
#[derive(Component)]
struct Thumb {
    list: Entity,
    ink: Color,
    last: Option<f32>,
    hold: f32,
}

/// Marks a node of the chat's own (the panel, the drawer, a sheet): a
/// press anywhere else takes the keys back from the composer.
#[derive(Component)]
pub(crate) struct ChatSurface;

/// What one frame of the window last drew, part by part.
#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // Independent snapshot flags, each guarding a separate write.
pub(crate) struct Drawn {
    /// The root it drew into.
    root: Option<Entity>,
    head: Option<Entity>,
    /// The head is put away: a system's keyboard stands under the window.
    headless: bool,
    sub: Option<Entity>,
    note: Option<Entity>,
    list: Option<Entity>,
    composer: Option<Entity>,
    rail: Option<Entity>,
    body: Option<Entity>,
    /// What the window is taken by to change its size.
    grips: Option<Entity>,
    chrome: Option<rail::Chrome>,
    rest: rail::Rest,
    format: Option<(u8, u32, (bool, crate::settings::ChatLayout), u64)>,
    sub_rows: Vec<Entity>,
    head_key: u64,
    sub_key: u64,
    sub_open: bool,
    sub_armed: bool,
    note_text: Option<(Entity, String)>,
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
    page: keyed::List<older::PageKey, older::Painted>,
    chat: keyed::List<list::Key, list::Painted>,
    /// Grow the mounted history in pages as its top comes into view.
    history: usize,
    still: bool,
    /// What we checked for the last chat draw, including lines stamped a frame
    /// after receipt. The box can change without querying the whole archive.
    chat_scan: Option<(u64, u64, usize)>,
    /// The tab the list shows and the newest arrival stamp drawn on it: a
    /// row newer than that arrives with a movement.
    shown_view: Option<ChatView>,
    /// What it shows of the older tables.
    shown_older: Option<Older>,
    newest: u64,
    /// Receipt times of the last four messages on the open page.
    recent: std::collections::VecDeque<u64>,
    /// Local day of each distinct timestamp on the current page.
    dates: std::collections::HashMap<u64, time::Date>,
    below: usize,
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
    /// The chat in the waiting room, under the seats.
    Room,
    Lobby,
}

impl Frame {
    fn inks(self) -> Inks {
        match self {
            Self::Table => TABLE_INKS,
            Self::Room | Self::Lobby => LOBBY_INKS,
        }
    }

    fn row_h(self) -> f32 {
        let _ = self;
        super::zoom::by_layout(40.0, LOBBY_ROW_H)
    }

    /// The radius of the window's upper corners: the kit's panel radius in
    /// the lobby, where it is a window among the shell's; at a table the
    /// log strip's it grows out of.
    pub(crate) const fn radius(self) -> f32 {
        match self {
            Self::Lobby | Self::Room => crate::shellkit::tokens::RADIUS_PANEL,
            Self::Table => 6.0,
        }
    }
}

/// Installs the window's systems.
pub(crate) fn install(app: &mut App) {
    super::attach::install(app);
    crate::ui_button::install(app);
    stops::install(app);
    app.add_systems(
        PostUpdate,
        (composer::reveal_caret, movement::reveal).after(bevy::ui::UiSystems::PostLayout),
    );
    app.add_systems(
        PostUpdate,
        (frame::float_in, fade::animate)
            .chain()
            .before(bevy::ui::UiSystems::Prepare)
            .run_if(resource_exists::<UiFonts>),
    );
    app.add_systems(
        PostUpdate,
        movement::settle
            .after(bevy::ui::UiSystems::Layout)
            .before(bevy::ui::UiSystems::PostLayout)
            .run_if(resource_exists::<UiFonts>),
    );
    app.add_systems(
        PostUpdate,
        restack
            .before(bevy::ui::UiSystems::Prepare)
            .before(bevy::ui::UiSystems::Stack),
    );
    app.add_systems(
        PostUpdate,
        held::show_the_hold.before(crate::cursor::follow_the_pointer),
    );
    app.init_resource::<Windows>()
        .init_resource::<Held>()
        .init_resource::<preview::ChatHover>()
        .init_resource::<preview::Pinned>()
        .add_systems(
            Update,
            (
                doors,
                keep_the_tab,
                room::stand,
                stamp_arrivals,
                note_the_marker,
                mark_read,
                (
                    presses.after(crate::shellkit::focus::FocusSystems),
                    composer::composer_cursor_drag,
                    presses::swipe,
                )
                    .chain(),
                panel_follows_the_window,
                pop_the_lobby_chat,
                arrive,
                held::hold,
                (
                    sync_lobby_window
                        .after(crate::hud::sync_log)
                        .before(crate::hud::follow_the_log),
                    (stops::wear, stops::land, stops::keep_in_view).chain(),
                    place::round_the_foot,
                    frame::count_below,
                    (movement::beat, fade::age).chain(),
                    rail::watch,
                    rail::hover,
                    rows::hover,
                    show_scrollbars_only_on_overflow,
                    fade_thumb,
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

fn display(commands: &mut Commands, id: Entity, on: bool) {
    commands
        .entity(id)
        .entry::<Node>()
        .and_modify(move |mut n| {
            let want = if on { Display::Flex } else { Display::None };
            if n.display != want {
                n.display = want;
            }
        });
}

/// A cheap fingerprint of anything hashable, for the redraw keys.
pub(crate) fn key_of<T: std::hash::Hash>(value: &T) -> u64 {
    use std::hash::Hasher as _;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// The swatch a sender wears: their team's colour, or the reader's own, when
/// they hold a chair at this table (§5). A seat without a team has none: the
/// quiet grey its bar wears is no ink for a name, so the chat gives each
/// person the colour they have everywhere else.
fn swatch_of(duel: Option<&Duel>, tag: Option<&str>) -> Option<Color> {
    let duel = duel?;
    let statics = duel.display_statics()?;
    let tag = tag?;
    let seat = statics
        .seats
        .iter()
        .find(|s| baylee_client_core::social::tag_of(&s.display_name) == Some(tag))?;
    let reader = duel.view.as_ref().map(|v| v.seat)?;
    if seat.team.is_none() && seat.player != reader {
        return None;
    }
    Some(crate::hud::seat_colour(reader, Some(statics), seat.player))
}

type NewLobbyLink = (
    Added<rows::ChatCardLink>,
    Without<crate::lobby::HoverCard>,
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

/// The track always reserves its width, even over an empty conversation.
fn show_scrollbars_only_on_overflow(
    lists: Query<&ComputedNode, With<LogList>>,
    children: Query<&Children>,
    mut tracks: Query<(&ChildOf, &mut Visibility), With<ChatScrollbar>>,
) {
    for (parent, mut vis) in &mut tracks {
        let root = parent.parent();
        let list = lists.get(root).ok().or_else(|| {
            children
                .get(root)
                .ok()?
                .iter()
                .find_map(|e| lists.get(e).ok())
        });
        vis.set_if_neq(if list.is_some_and(overflows) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn fade_thumb(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    cursors: Query<&RelativeCursorPosition>,
    scrolls: Query<(&ScrollPosition, &LogFollow)>,
    mut thumbs: Query<(&ChildOf, &mut Thumb, &mut BackgroundColor)>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (track, mut thumb, mut bg) in &mut thumbs {
        let Ok((pos, follow)) = scrolls.get(thumb.list) else {
            continue;
        };
        let over = [thumb.list, track.parent()].iter().any(|e| {
            cursors
                .get(*e)
                .is_ok_and(RelativeCursorPosition::cursor_over)
        });
        let moved = thumb.last.is_some_and(|old| (old - pos.y).abs() > 0.5) && !follow.stuck;
        if thumb.last != Some(pos.y) {
            thumb.last = Some(pos.y);
        }
        let hold = if over || moved {
            0.7
        } else {
            (thumb.hold - time.delta_secs()).max(0.)
        };
        if (hold - thumb.hold).abs() > f32::EPSILON {
            thumb.hold = hold;
            let alpha = if still {
                f32::from(hold > 0.)
            } else {
                (hold / 0.18).min(1.)
            };
            bg.set_if_neq(BackgroundColor(thumb.ink.with_alpha(0.58 * alpha)));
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
pub(in crate::social) use composer::ComposerRow;
pub(crate) mod fade;
mod filter;
pub(super) mod frame;
mod head;
mod held;
mod layouts;
pub(crate) mod list;
pub(crate) mod movement;
pub(crate) mod older;
mod paint;
mod place;
mod presses;
pub(crate) mod preview;
mod rail;
mod reading;
mod room;
pub(crate) mod stops;
mod tabs;
#[cfg(test)]
mod tests;
