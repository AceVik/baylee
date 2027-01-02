//! The Play screen (the shell design, `docs/client-lobby/create.md`; WP2): "Your next
//! game" — the deck, Play the house at a difficulty, Create table — beside
//! the tables list, which is the screen's anchor; this session's recent
//! games under the hero; the Create-table sheet (§5) and the deck picker.
//!
//! - Wide and Vast: the hero is a third, the tables two thirds.
//! - Narrow and Compact: the hero is a strip over the list.
//! - Phone (M4-6): the hero is a 280-px rail left of the list (220 at 640);
//!   the list shows three rows at 844 × 390.
//! - While the player holds a chair, the starts are off and say where they
//!   sit; at their own running table Return to your game is the hero's gold
//!   primary (M-7, S-8). On a phone the header's Return pill is the one way
//!   back and the rail shows no second (S4-3).

mod activities;
pub(super) mod create;
mod create_assist;
pub(super) mod discovery;
mod hero;
mod tables;
pub(super) mod values;

use super::decks::DecksPress;
use super::menus::{self, ShellMenu};
use super::orders;
use super::parts;
use super::press::Cx;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::surfaces::{self, SheetWidth};
use crate::shellkit::{Frame as ShellFrame, Role, px_fixed, tokens};
use client_core::lobby::play::{
    self as model, Chip, Kind, Outcome, TableDraft, TableFilter, TableSort,
};
use client_core::lobby::shelf;
use client_core::lobby::strips::{self, Strip};
use create::create_sheet;
use hero::hero;
use tables::tables;
pub(super) use tables::{Summary, TableWindow, listed, way_in};

/// What the Play screen remembers between rebuilds that the lobby's model
/// does not. Presses write it; nothing else does.
#[allow(clippy::struct_excessive_bools)] // each says that one part is open
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlayUi {
    /// The table list's chips.
    pub(crate) filter: TableFilter,
    /// A phone opens wrapping filter chips below the search bar.
    filters_open: bool,
    /// The table list's order.
    pub(crate) sort: TableSort,
    /// Play the house's difficulty, by its place in `AIProfile::NAMED`.
    pub(crate) difficulty: usize,
    /// The Create-table sheet, when it is up; `true` beside it when it
    /// edits the room this client hosts (**Apply**) rather than opening one.
    pub(crate) sheet: Option<(TableDraft, bool)>,
    /// The stop that opened the Create-table sheet, so focus returns there
    /// when it closes.
    pub(crate) sheet_opener: Option<crate::shellkit::focus::Stop>,
    /// Whether that page shows its details in rows.
    pub(crate) details: bool,
    /// The table this device opened last (`create::last`).
    pub(crate) last_table: Option<model::LastTable>,
    /// Whether a phone shows the table's name and password as fields.
    pub(crate) naming: bool,
    /// Pictures only: every type stands on the page, whatever a host names.
    #[cfg(any(test, feature = "dev-control"))]
    pub(crate) every_kind: bool,
    /// Whether that page shows the assistant's prompt.
    pub(crate) assist: bool,
    /// The deck picker sheet (Change deck) is up.
    pub(crate) picker: bool,
    /// Stable room identity while its password prompt is open.
    pub(crate) password_for: Option<String>,
    /// That table's name where a friend's invite named it: it may stand on a page
    /// of the list that is not here.
    pub(crate) password_name: Option<String>,
    /// What Play shows in a window the home covers.
    pub(crate) page: StepPage,
    /// Whether the sheet of open tables on Play's step is unfolded to every
    /// table, with what finds, filters and sorts them.
    pub(crate) unfolded: bool,
}

/// What Play shows in a window the home covers: its step, or the page of panels
/// that hangs on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum StepPage {
    /// The table from close, with the open tables on it.
    #[default]
    Step,
    /// The next game against the house: its deck and how well it plays.
    House,
}

impl Default for PlayUi {
    fn default() -> Self {
        Self {
            filter: TableFilter::default(),
            filters_open: false,
            sort: TableSort::default(),
            // `steady`: the one-tap game's own, as before the caret.
            difficulty: 2,
            sheet: None,
            sheet_opener: None,
            details: false,
            last_table: None,
            naming: false,
            #[cfg(any(test, feature = "dev-control"))]
            every_kind: false,
            assist: false,
            picker: false,
            password_for: None,
            password_name: None,
            page: StepPage::Step,
            unfolded: false,
        }
    }
}

impl PlayUi {
    /// Puts the question for a locked table's password away.
    pub(super) fn close_password(&mut self) {
        self.password_for = None;
        self.password_name = None;
    }
}

/// The difficulty's wire name.
fn difficulty(at: usize) -> &'static str {
    baylee_core::preset::AIProfile::NAMED
        .get(at)
        .map_or("steady", |(name, _)| name)
}

/// A control of the Play screen and its sheets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PlayPress {
    /// Play the house at the chosen difficulty.
    PlayHouse,
    /// Choose the difficulty (its place in `AIProfile::NAMED`).
    Difficulty(usize),
    /// Open the Create-table sheet.
    CreateTable,
    /// From the bell on Play's step to the game against the house.
    House,
    /// Unfolds the sheet of open tables to every table, and folds it again.
    AllTables,
    /// Unfolds it with the caret in its search field.
    FindTable,
    /// From the game against the house back to the step.
    Step,
    /// Open the deck picker.
    ChangeDeck,
    /// Choose a deck in the picker (its index in the deck list).
    PickDeck(usize),
    /// Edit the next game's deck.
    EditNext,
    /// A table filter chip.
    Chip(Chip),
    ToggleFilters,
    /// The tables' order.
    Sort(TableSort),
    /// Join a listed table (its index in the listing).
    Join(usize),
    /// Submit the password for the room held by stable id.
    JoinProtected,
    /// Watch a listed table being played (its index in the listing).
    Watch(usize),
    /// The sheet: whether spectators may watch.
    Spectators,
    /// The sheet: the table's automatic repetition rule.
    LoopPolicy(baylee_core::preset::LoopPolicy),
    /// Back to the player's own table, waiting or running.
    Return,
    /// A recent game again, one press (its place in the recent list).
    Rematch(usize),
    /// A recent game's settings in the Create-table sheet.
    EditAndRematch(usize),
    /// The sheet: chairs, by number.
    Players(usize),
    /// The sheet's stepper (a phone's Players): one more or fewer.
    StepPlayers(bool),
    /// The page: what is played.
    Kind(Kind),
    /// The page: into how many teams.
    Divide(usize),
    /// The page: with which decks, by the place in `TableDraft::decks`.
    Decks(usize),
    /// The page: a mode, on or off.
    Mode(baylee_core::preset::TableMode),
    /// The page: its details in rows, or in one line.
    Details,
    /// The page: the assistant's prompt, shown or not.
    Assistant,
    /// The table opened last, with everything it had but its name.
    Again,
    /// Opens the table's name and password on a phone, and folds them again.
    Naming,
    /// What the type alone asks: one more or the next, or one less or the
    /// last.
    Turn(model::own::Own, bool),
    /// What the type alone asks: the answer at this place.
    Answer(model::own::Own, usize),
    /// The sheet: starting life up or down.
    Life(i32),
    LifePreset(i32),
    MulliganPreset(u8),
    /// The sheet's clock stepper: the next slower clock in the gateway's
    /// list (`true`) or the next faster one.
    StepClock(bool),
    ClockPreset(usize),
    /// The sheet's primary: Open table, or Apply over a room.
    Open,
    /// Close a sheet without doing anything.
    CloseSheet,
    /// Re-read the tables after an error.
    Retry,
    /// Clear the table search and read the first page again.
    ClearSearch,
    /// Clear the table search from the search field's inline tail button.
    ClearSearchField,
    /// Clear the active table filter chips from the filtered empty state.
    ClearFilters,
    /// Take the chair kept for this player at a listed rematch room.
    PlayAgain(usize),
}

fn offline_home(state: &LobbyState) -> bool {
    state.lobby.offline() && state.lobby.games().is_empty() && strips::strip(&state.lobby).is_none()
}

/// Draws the Play screen under the header.
pub(super) fn draw(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    metrics: Metrics,
    kit: Kit,
    scrolled: &Scrolled,
) {
    if state.draft.visible(state) {
        super::drafting::draw(commands, root, state, kit, scrolled);
    } else if super::home::in_step(state) || super::home::reads_the_book(state) {
        // The step is painted and the book writes itself (`home`,
        // `profilebook`); what opens over them is the page's.
        sheets(
            commands,
            root,
            state,
            metrics,
            kit,
            scrolled,
            (HeroAnchors::default(), None),
        );
    } else if state.covered && state.play.page == StepPage::House {
        against_the_house(commands, root, state, metrics, kit, scrolled);
    } else {
        // A window the painting does not cover: a phone, or one that stands.
        home(commands, root, state, metrics, kit, scrolled);
    }
}

/// The question for the password of the locked table whose Join was pressed.
fn protected(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    metrics: Metrics,
    kit: Kit,
) {
    let Some(id) = &state.play.password_for else {
        return;
    };
    let listed = state.lobby.games().iter().find(|game| game.id == *id);
    let Some(name) = listed
        .map(|game| strips::table_name(game, state.lobby.lang()))
        .or_else(|| state.play.password_name.clone())
    else {
        return;
    };
    let ask = discovery::Protected {
        name: &name,
        refused: None,
        live: if state.lobby.busy() {
            Live::No(Phrase::VeilTalking.text(state.lobby.lang()))
        } else {
            Live::Yes
        },
        join: Press::Play(PlayPress::JoinProtected),
        close: Press::Play(PlayPress::CloseSheet),
        order: &super::orders::CREATE,
    };
    discovery::password_sheet(commands, root, state, metrics, kit, ask);
}

/// The page behind the bell on Play's step: the deck, the house's strength
/// and the start, in the middle of the table.
fn against_the_house(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    metrics: Metrics,
    kit: Kit,
    scrolled: &Scrolled,
) {
    walk_as_drawn(commands, false);
    let body = commands
        .spawn((
            PageBody::Tables,
            Node {
                width: percent(100),
                flex_grow: 1.0,
                min_height: px(0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(px_fixed(kit.m.body)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(body);
    let lane = commands
        .spawn((
            ChildOf(body),
            Node {
                width: kit.m.px(560.0),
                max_width: percent(100),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let more = hero(commands, lane, state, metrics, kit);
    sheets(commands, root, state, metrics, kit, scrolled, (more, None));
}

fn home(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    metrics: Metrics,
    kit: Kit,
    scrolled: &Scrolled,
) {
    let frame = kit.m.frame;
    let side = matches!(
        frame,
        ShellFrame::Phone | ShellFrame::Wide | ShellFrame::Vast
    );
    let activities = state.draws_activities();
    let solo = !activities && offline_home(state);
    let body = commands
        .spawn((
            if state.hub == Hub::Tables {
                PageBody::Tables
            } else {
                PageBody::Play
            },
            Node {
                width: percent(100),
                flex_grow: 1.0,
                min_height: px(0),
                flex_direction: if side {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                justify_content: if solo {
                    JustifyContent::Start
                } else {
                    JustifyContent::Center
                },
                align_items: if side {
                    AlignItems::Start
                } else {
                    AlignItems::Stretch
                },
                column_gap: px_fixed(kit.m.body),
                row_gap: px_fixed(kit.m.body),
                padding: UiRect::all(px_fixed(kit.m.body)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(body);
    // Under each other the tables come first, with the row that finds and
    // opens one as their head; beside the lane that row opens the lane.
    let tables_first = tables_first(state, kit);
    walk_as_drawn(commands, tables_first);
    let mut tables_more = None;
    if tables_first {
        tables_more = tables(commands, body, state, metrics, kit, scrolled);
    }
    let lane = activity_lane(commands, body, metrics, kit, scrolled, solo);
    // The same for a guest and for an account: a table first, then Ranked,
    // the Adventure, and the two small entries.
    let mut hero_more = HeroAnchors::default();
    if state.lobby.offline() && !activities {
        hero_more = hero(commands, lane, state, metrics, kit);
        activities::leaderboards(commands, lane, kit);
    } else if !tables_first {
        discovery::next_table(commands, lane, state, kit);
    }
    if activities {
        activities::draw(commands, lane, state, kit);
    } else if !state.lobby.offline() {
        activities::guest_mode(commands, lane, kit);
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    activities::adventure(commands, lane, state, kit);
    activities::small(commands, lane, state, kit);
    #[cfg(target_arch = "wasm32")]
    if !state.lobby.offline() && !super::central::here() {
        discovery::not_here(commands, lane, kit);
    }
    if !activities {
        recent(commands, lane, state, kit);
    }
    if !tables_first && !solo {
        tables_more = tables(commands, body, state, metrics, kit, scrolled);
    }
    sheets(
        commands,
        root,
        state,
        metrics,
        kit,
        scrolled,
        (hero_more, tables_more),
    );
}

/// What opens over the page: its menu, and the sheets for a deck, a password
/// and a new table.
fn sheets(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    metrics: Metrics,
    kit: Kit,
    scrolled: &Scrolled,
    (hero_more, tables_more): (HeroAnchors, Option<Entity>),
) {
    menu(commands, root, state, kit, hero_more, tables_more);
    if state.play.picker {
        picker(commands, root, state, kit, scrolled);
    }
    protected(commands, root, state, metrics, kit);
    sheet_over(commands, root, state, metrics, kit, scrolled);
    if super::home::reads_the_book(state) {
        super::decks::sheets(commands, root, state, kit, scrolled);
    }
}

/// Whether the tables stand over the lane: a window too narrow for one
/// beside the other, and a gateway to find tables at.
fn tables_first(state: &LobbyState, kit: Kit) -> bool {
    matches!(kit.m.frame, ShellFrame::Compact | ShellFrame::Narrow) && state.can_play_online()
}

/// Tab goes through the page in the order it is read as it is drawn now.
fn walk_as_drawn(commands: &mut Commands, tables_first: bool) {
    let order = if tables_first {
        &orders::PLAY_TABLES_FIRST
    } else {
        &orders::PLAY
    };
    commands.queue(move |world: &mut World| {
        if let Some(mut tables) = world.get_resource_mut::<crate::shellkit::focus::TabTables>() {
            tables.walk(order);
        }
    });
}

fn activity_lane(
    commands: &mut Commands,
    body: Entity,
    metrics: Metrics,
    kit: Kit,
    scrolled: &Scrolled,
    solo: bool,
) -> Entity {
    let phone = kit.m.frame == ShellFrame::Phone;
    let wide = matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast);
    let side = phone || wide;
    let lane = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                height: if side { percent(100) } else { Val::Auto },
                row_gap: px_fixed(kit.m.body),
                overflow: Overflow::scroll_y(),
                min_height: px(0),
                ..default()
            },
            Scrollable(List::Discovery),
            ScrollPosition(Vec2::new(0.0, scrolled.get(List::Discovery))),
            Pickable::default(),
        ))
        .id();
    if wide {
        commands
            .entity(lane)
            .insert(crate::vista::Framed(crate::vista::Vista::Interior));
    }
    let band = super::scrollbars::band_stable(commands, lane, phone);
    // Let the hidden stable scrollbar gutter sit inside the column gap between
    // the Play tiles and the Tables panel instead of doubling that gap.
    let fold_gap = if side {
        super::scrollbars::band_gutter(phone).min(kit.m.body)
    } else {
        0.0
    };
    commands
        .entity(band)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.width = if solo && side {
                percent(if phone { 68 } else { 46 })
            } else if phone {
                px(if metrics.frame == Frame::Compact {
                    220
                } else {
                    280
                })
            } else if wide {
                percent(32)
            } else {
                percent(100)
            };
            n.max_width = if solo && side {
                kit.m.px(560.)
            } else if wide {
                kit.m.px(500.0)
            } else {
                Val::Auto
            };
            if side {
                n.height = percent(100);
                n.align_self = AlignSelf::Stretch;
            }
            n.max_height = if side || solo {
                percent(100)
            } else {
                Val::Vh(42.0)
            };
            if fold_gap > 0.0 {
                n.margin.right = px_fixed(-fold_gap);
            }
            // Under the tables it gives way to them, and scrolls.
            n.flex_shrink = if side || solo { 0.0 } else { 1.0 };
            if !side {
                n.min_height = px(0);
            }
        });
    commands.entity(body).add_child(band);
    lane
}

/// Anchors the hero hands back: the difficulty caret and the `⋯`.
#[derive(Clone, Copy, Default)]
pub(super) struct HeroAnchors {
    caret: Option<Entity>,
    more: Option<Entity>,
}

/// Why the starts are off, if they are: a held chair, a running game, no
/// game host, no deck.
fn starts_off(state: &LobbyState, lang: Lang) -> Option<String> {
    let lobby = &state.lobby;
    match strips::strip(lobby) {
        Some(Strip::Seated { table, .. }) => {
            return Some(Phrase::ShellSeatedAt.fill(lang, &[&table]));
        }
        Some(Strip::Playing { table, .. }) => {
            return Some(Phrase::PlayPlayingAt.fill(lang, &[&table]));
        }
        None => {}
    }
    if !lobby.games_can_start() {
        return Some(Phrase::PlayNoHost.text(lang).to_string());
    }
    None
}

/// Three house decks as mini tiles: art 78 × 57 with its credit, name,
/// format; one press copies and uses (S-3, through Decks' **Add and use**).
/// Decks holding a card blocked on the gateway are passed over.
pub(super) fn mini_tiles(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    order: &'static crate::shellkit::focus::TabOrder,
    id: &'static str,
) -> Entity {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let row = commands
        .spawn((
            Node {
                flex_direction: if kit.m.frame == ShellFrame::Phone {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                flex_wrap: FlexWrap::Wrap,
                column_gap: px_fixed(kit.m.gap),
                row_gap: px_fixed(kit.m.gap),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let house = &lobby.library().house;
    if house.is_empty() {
        let waiting = if lobby.library().loading {
            crate::shellkit::states::skeleton(commands, kit, 2)
        } else {
            parts::line(
                commands,
                kit,
                Phrase::LibraryEmpty.text(lang),
                kit.m.small,
                tokens::MUTED,
            )
        };
        commands.entity(row).add_child(waiting);
        return row;
    }
    // A house deck the gateway would refuse (a blocked card, a missing one) is
    // not offered here: one press would copy it and the game would be refused (its own
    // tile on the House shelf says why). The index stays the shelf's.
    for (index, deck) in house
        .iter()
        .enumerate()
        .filter(|(_, deck)| deck.ready())
        .take(3)
    {
        let tile = commands
            .spawn((
                Role::Tile,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: kit.m.px(4.0),
                    padding: UiRect::all(kit.m.px(8.0)),
                    width: kit.m.px(150.0),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL),
                BorderColor::all(tokens::BORDER),
                surfaces::elevation_control(),
                parts::identity_gradient(&deck.identity),
                Press::Decks(DecksPress::AddAndUse(index)),
                crate::ambience::Feel::new(tokens::CONTROL),
                crate::ambience::FeelShadow,
            ))
            .id();
        if let Some(art) = deck.art() {
            let picture = parts::art_with_credit(commands, kit, lang, &art, 78.0);
            commands.entity(tile).add_child(picture);
        }
        let name = commands
            .spawn((
                Text::new(deck.name.clone()),
                crate::hud::tf_bold(kit.fonts, kit.m.small),
                TextColor(tokens::INK),
                Pickable::IGNORE,
            ))
            .id();
        let format = parts::line(
            commands,
            kit,
            &shelf::format_label(lang, &deck.format),
            kit.m.small,
            tokens::MUTED,
        );
        let action = parts::line(
            commands,
            kit,
            Phrase::ShellAddAndUse.text(lang),
            kit.m.small,
            tokens::ACCENT,
        );
        commands.entity(tile).add_children(&[name, format, action]);
        orders::item(commands, tile, order, id, index);
        commands.entity(row).add_child(tile);
    }
    row
}

/// Recent games (this session; absent when empty).
fn recent(commands: &mut Commands, parent: Entity, state: &LobbyState, kit: Kit) {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    if lobby.recent().is_empty() {
        return;
    }
    let panel = surfaces::panel(commands, kit, percent(100));
    let caption = parts::caption(commands, kit, Phrase::PlayRecentGames.text(lang));
    commands.entity(panel).add_child(caption);
    for (at, game) in lobby.recent().iter().enumerate() {
        let against = if game.opponents.is_empty() {
            Phrase::PlayVsHouse.text(lang).to_string()
        } else {
            Phrase::PlayVs.fill(lang, &[&game.opponents.join(", ")])
        };
        let (said, ink) = match game.outcome {
            Outcome::Won => (Phrase::PlayWon, tokens::READY),
            Outcome::Lost => (Phrase::PlayLost, tokens::DANGER),
            Outcome::Drawn => (Phrase::PlayDrawn, tokens::MUTED),
        };
        let line = parts::row(commands, kit, true);
        let what = parts::line(
            commands,
            kit,
            &format!("{} · {against} · ", game.at),
            kit.m.small,
            tokens::MUTED,
        );
        let how = parts::line(commands, kit, said.text(lang), kit.m.small, ink);
        let deck = parts::line(
            commands,
            kit,
            &format!(" · {}", game.deck),
            kit.m.small,
            tokens::MUTED,
        );
        let words = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(words).add_children(&[what, how, deck]);
        let off_why = starts_off(state, lang).or_else(|| {
            lobby
                .busy()
                .then(|| Phrase::VeilTalking.text(lang).to_string())
        });
        let recent_live = off_why.as_deref().map_or(Live::Yes, Live::No);
        let again = controls::button(
            commands,
            kit,
            Phrase::PlayRematch.text(lang),
            Weight::Secondary,
            recent_live,
            None,
            Press::Play(PlayPress::Rematch(at)),
        );
        let edit = controls::button(
            commands,
            kit,
            Phrase::PlayEditAndRematch.text(lang),
            Weight::Ghost,
            recent_live,
            None,
            Press::Play(PlayPress::EditAndRematch(at)),
        );
        orders::item(commands, again, &orders::PLAY, "recent", 2 * at);
        orders::item(commands, edit, &orders::PLAY, "recent", 2 * at + 1);
        commands.entity(line).add_children(&[words, again, edit]);
        commands.entity(panel).add_child(line);
    }
    commands.entity(parent).add_child(panel);
}

/// The open menu of this screen, hung from its button.
fn menu(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    hero: HeroAnchors,
    sort: Option<Entity>,
) {
    let lang = state.lobby.lang();
    match state.menu {
        Some(ShellMenu::Difficulty) => {
            let Some(anchor) = hero.caret else { return };
            let items: Vec<_> = baylee_core::preset::AIProfile::NAMED
                .iter()
                .enumerate()
                .map(|(at, (name, _))| {
                    menus::item(
                        super::ai_name(lang, name),
                        Press::Play(PlayPress::Difficulty(at)),
                    )
                })
                .collect();
            menus::draw(commands, root, kit, anchor, items);
        }
        Some(ShellMenu::Hero) => {
            let Some(anchor) = hero.more else { return };
            let items = vec![
                menus::item(
                    Phrase::PlayChangeDeck.text(lang),
                    Press::Play(PlayPress::ChangeDeck),
                ),
                menus::item(
                    Phrase::ShellEdit.text(lang),
                    Press::Play(PlayPress::EditNext),
                ),
            ];
            menus::draw(commands, root, kit, anchor, items);
        }
        Some(ShellMenu::TableSort) => {
            let Some(anchor) = sort else { return };
            let items: Vec<_> = TableSort::ALL
                .into_iter()
                .map(|s| menus::item(s.phrase().text(lang), Press::Play(PlayPress::Sort(s))))
                .collect();
            menus::draw(commands, root, kit, anchor, items);
            menus::selected(commands, Press::Play(PlayPress::Sort(state.play.sort)));
        }
        _ => {}
    }
}

mod picker;
use picker::picker;

/// The Create-table sheet where it is up: over Play, and over the room for
/// Edit rules.
pub(super) fn sheet_over(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    metrics: Metrics,
    kit: Kit,
    scrolled: &Scrolled,
) {
    if let Some((draft, editing)) = &state.play.sheet {
        create_sheet(
            commands, root, state, metrics, kit, draft, *editing, scrolled,
        );
    }
    super::room::table_rules::sheet(commands, root, state, kit, scrolled);
}

/// Opens the Create-table sheet: the name prefilled "<handle>'s table",
/// the password box empty, the caret in the name.
pub(super) fn open_sheet(
    state: &mut LobbyState,
    scrolled: &mut Scrolled,
    mut draft: TableDraft,
    editing: bool,
    opener: crate::shellkit::focus::Stop,
) {
    scrolled.set(List::TableRules, 0.0);
    state.follow_hosts();
    draft.only(&state.lobby.hosts());
    state.play.details = false;
    state.play.naming = false;
    state.play.assist = false;
    if !editing {
        let lang = state.lobby.lang();
        let who = state
            .lobby
            .me()
            .map(|me| me.handle.split('#').next().unwrap_or_default().to_string())
            .filter(|h| !h.is_empty());
        let name = who.map_or_else(
            || Phrase::RoomTitle.text(lang).to_string(),
            |who| Phrase::SheetDefaultName.fill(lang, &[&who]),
        );
        state.lobby.set_field(Field::RoomName, &name);
        state.lobby.set_field(Field::RoomPassword, "");
    }
    state.lobby.focus_on(Field::RoomName);
    state.play.sheet_opener = Some(opener);
    state.play.sheet = Some((draft, editing));
    values::write_all(state);
}

fn minimum(state: &LobbyState) -> usize {
    if matches!(state.play.sheet, Some((_, true))) {
        state.lobby.room_minimum()
    } else {
        client_core::lobby::MIN_CHAIRS
    }
}

/// Both Enter and the primary button must validate the current text.
pub(super) fn submit_sheet(state: &mut LobbyState, mailbox: &Mailbox) {
    if state.lobby.busy() || !values::read(state) {
        return;
    }
    let Some((draft, editing)) = state.play.sheet.take() else {
        return;
    };
    let request = if editing {
        state.lobby.apply_table(&draft)
    } else {
        state.room_setup_seat = None;
        state.room_card_edit = None;
        state.room_deck_seat = None;
        let request = state.lobby.open_table(&draft);
        if request.is_some() {
            let last = model::LastTable::of(&draft, &state.lobby.clocks());
            state.play.last_table = Some(last);
        }
        request
    };
    if request.is_none() {
        state.play.sheet = Some((draft, editing));
    } else {
        state.lobby.park_caret();
    }
    dispatch(state, mailbox, request);
}

impl PlayPress {
    /// What a press on this control does.
    #[allow(clippy::too_many_lines)] // one flat match, read top to bottom
    pub(super) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        let Cx {
            state,
            prefs,
            scrolled,
            mailbox,
            settings,
        } = cx;
        match self {
            PlayPress::PlayHouse
            | PlayPress::CreateTable
            | PlayPress::Join(_)
            | PlayPress::JoinProtected
                if super::confirm::not_ready(state) => {}
            PlayPress::PlayHouse => {
                let level = difficulty(state.play.difficulty);
                let request = state.lobby.play_house(level);
                dispatch(state, mailbox, request);
            }
            PlayPress::Difficulty(at) => state.play.difficulty = at,
            PlayPress::CreateTable => {
                if starts_off(state, state.lobby.lang()).is_none() {
                    if super::home::in_front(state) {
                        state.hub = Hub::Tables;
                    }
                    let opener = if super::home::in_step(state) {
                        crate::shellkit::focus::Stop::new(orders::STEP.name, "table")
                    } else {
                        crate::shellkit::focus::Stop::new(orders::PLAY.name, "create")
                    };
                    let draft = state.lobby.new_table();
                    open_sheet(state, scrolled, draft, false, opener);
                }
            }
            PlayPress::House => state.play.page = StepPage::House,
            PlayPress::AllTables | PlayPress::FindTable => {
                state.hub = Hub::Tables;
                state.play.page = StepPage::Step;
                state.play.unfolded = self == PlayPress::FindTable || !state.play.unfolded;
                if self == PlayPress::FindTable {
                    state.lobby.focus_on(Field::Search);
                }
            }
            PlayPress::Step => state.play.page = StepPage::Step,
            PlayPress::ChangeDeck => {
                super::deck_picker::begin(state, scrolled, super::deck_picker::State::default());
                state.play.picker = true;
            }
            PlayPress::PickDeck(index) => {
                state.lobby.select_deck(index);
                super::deck_picker::finish(state);
                state.play.picker = false;
            }
            PlayPress::EditNext => {
                if let Some(index) = state.lobby.selected() {
                    state.commander_pick = None;
                    state.build = crate::buildui::BuildUi::opened();
                    let request = state.lobby.edit_deck(index);
                    dispatch(state, mailbox, request);
                }
            }
            PlayPress::Chip(chip) => {
                state.play.filter.toggle(chip);
                scrolled.set(List::Games, 0.0);
            }
            PlayPress::ToggleFilters => state.play.filters_open = !state.play.filters_open,
            PlayPress::Sort(sort) => {
                state.play.sort = sort;
                scrolled.set(List::Games, 0.);
            }
            PlayPress::Join(index) => {
                let game = state
                    .lobby
                    .games()
                    .get(index)
                    .map(|g| (g.id.clone(), g.locked));
                if let Some((game, locked)) = game {
                    if locked {
                        state.play.password_for = Some(game);
                        state.play.password_name = None;
                        state.lobby.set_field(Field::RoomPassword, "");
                        state.lobby.focus_on(Field::RoomPassword);
                    } else {
                        let request = state.lobby.join(&game);
                        dispatch(state, mailbox, request);
                    }
                }
            }
            PlayPress::JoinProtected => {
                if let Some(game) = state.play.password_for.clone() {
                    let request = state.lobby.join(&game);
                    dispatch(state, mailbox, request);
                }
            }
            PlayPress::Watch(index) => {
                let game = state.lobby.games().get(index).map(|g| g.id.clone());
                if let Some(game) = game {
                    state.lobby.watch_table(&game);
                }
            }
            PlayPress::Spectators => {
                if state.lobby.field(Field::RoomPassword).is_empty()
                    && let Some((draft, _)) = state.play.sheet.as_mut()
                {
                    draft.spectators = Some(!draft.watchable(""));
                }
            }
            PlayPress::LoopPolicy(policy) => {
                if let Some((draft, _)) = state.play.sheet.as_mut() {
                    draft.loop_policy = policy;
                }
            }
            PlayPress::Return => {
                super::header::HeaderPress::Return.handle(Cx {
                    state,
                    prefs,
                    scrolled,
                    mailbox,
                    settings,
                });
            }
            PlayPress::Rematch(at) => {
                let Some(game) = state.lobby.recent().get(at).cloned() else {
                    return;
                };
                let request = if state.lobby.offline() || game.game_id.is_empty() {
                    if let Some(draft) = game.giant {
                        // A one-click house game always opens a duel. Give
                        // the host the paired room to confirm its roster.
                        state.lobby.set_field(Field::RoomName, &game.name);
                        state.lobby.set_field(Field::RoomPassword, "");
                        state.lobby.open_table(&draft)
                    } else {
                        // Offline there is no gateway to keep a chair: the
                        // house again, with the same deck.
                        let level = difficulty(state.play.difficulty);
                        state.lobby.play_house(level)
                    }
                } else {
                    state.lobby.rematch(&game.game_id)
                };
                dispatch(state, mailbox, request);
            }
            PlayPress::EditAndRematch(at) => {
                let Some(game) = state.lobby.recent().get(at) else {
                    return;
                };
                let draft = game.giant.clone().unwrap_or_else(|| {
                    let mut draft = state.lobby.new_table();
                    draft.seat(game.chairs);
                    draft
                });
                open_sheet(
                    state,
                    scrolled,
                    draft,
                    false,
                    crate::shellkit::focus::Stop::item(
                        orders::PLAY.name,
                        "recent",
                        u8::try_from(2 * at + 1).unwrap_or(u8::MAX),
                    ),
                );
            }
            PlayPress::Players(n) => {
                if n >= minimum(state)
                    && let Some((draft, _)) = state.play.sheet.as_mut()
                    && draft.kind.game(n).is_some()
                {
                    draft.seat(n);
                }
            }
            PlayPress::StepPlayers(more) => {
                let least = minimum(state);
                if let Some((draft, _)) = state.play.sheet.as_mut() {
                    if more && draft.players < least {
                        if let Some(first) = draft.kind.seats().find(|n| *n >= least) {
                            draft.seat(first);
                        }
                    } else if more || draft.kind.seats().any(|n| n >= least && n < draft.players) {
                        draft.step_players(more);
                    }
                }
            }
            PlayPress::Kind(kind) if kind.row().packs.is_some() => {
                // They have a page of their own; the password goes along.
                let password = state.lobby.field(Field::RoomPassword).to_owned();
                close_sheet(state);
                let product = kind.row().packs.and_then(model::kinds::Packs::product);
                for action in [
                    super::drafting::Action::Open,
                    super::drafting::Action::Product(product),
                ] {
                    action.handle(Cx {
                        state,
                        prefs,
                        scrolled,
                        mailbox,
                        settings,
                    });
                }
                state.lobby.set_field(Field::RoomPassword, &password);
            }
            PlayPress::Kind(kind) => {
                let least = minimum(state);
                if let Some(first) = kind.seats().find(|n| *n >= least)
                    && let Some((draft, _)) = state.play.sheet.as_mut()
                {
                    draft.play(kind);
                    if draft.players < first {
                        draft.seat(first);
                    }
                }
                values::write(state, Field::TableLife);
            }
            PlayPress::Divide(teams) => {
                if let Some((draft, _)) = state.play.sheet.as_mut() {
                    draft.divide(teams);
                }
            }
            PlayPress::Decks(at) => {
                let known = state.lobby.admittable_formats();
                if let Some((draft, _)) = state.play.sheet.as_mut()
                    && let Some((decks, _)) = draft.decks(&known).get(at)
                {
                    draft.bring(decks);
                }
                values::write(state, Field::TableLife);
            }
            PlayPress::Mode(mode) => {
                let offered = state.lobby.hosts().adds(mode);
                if let Some((draft, _)) = state.play.sheet.as_mut()
                    && draft.takes(mode)
                {
                    let on = !draft.modes.has(mode);
                    draft.modes.switch(mode, on && offered);
                }
            }
            PlayPress::Details => {
                state.play.details = !state.play.details;
                if state.play.details {
                    // They unfold at the end of what scrolls.
                    scrolled.set(List::TableRules, 10_000.);
                }
            }
            PlayPress::Again => {
                if let Some(last) = &state.play.last_table {
                    let draft = state.lobby.like_last(last);
                    if let Some((now, false)) = state.play.sheet.as_mut() {
                        *now = draft;
                    }
                }
                values::write_all(state);
            }
            PlayPress::Naming => {
                state.play.naming = !state.play.naming;
                scrolled.set(List::TableRules, 0.);
                if state.play.naming {
                    state.lobby.focus_on(Field::RoomName);
                } else {
                    state.lobby.park_caret();
                }
            }
            PlayPress::Turn(own, on) => {
                if let Some((draft, _)) = state.play.sheet.as_mut() {
                    draft.turn(own, on);
                }
            }
            PlayPress::Answer(own, at) => {
                if let Some((draft, _)) = state.play.sheet.as_mut() {
                    draft.answer(own, at);
                }
            }
            PlayPress::Assistant => {
                state.play.assist = !state.play.assist;
                scrolled.set(List::TableRules, 0.);
                if state.play.assist {
                    state.lobby.focus_on(Field::TableAssist);
                } else {
                    state.lobby.set_field(Field::TableAssist, "");
                    state.lobby.park_caret();
                }
            }
            PlayPress::MulliganPreset(value) => {
                if let Some((draft, _)) = state.play.sheet.as_mut() {
                    draft.mulligans = value.min(7);
                }
            }
            PlayPress::Life(delta) => {
                if let Some((draft, _)) = state.play.sheet.as_mut()
                    && !draft.kind.shares_life()
                {
                    draft.life = (draft.life + delta).clamp(1, 999);
                }
                values::write(state, Field::TableLife);
            }
            PlayPress::LifePreset(value) => {
                if let Some((draft, _)) = state.play.sheet.as_mut()
                    && draft.starts_at(value)
                {
                    draft.life = value;
                }
                values::write(state, Field::TableLife);
            }
            PlayPress::ClockPreset(index) => {
                if state.can_play_online()
                    && index < state.lobby.clocks().len()
                    && let Some((draft, false)) = state.play.sheet.as_mut()
                {
                    draft.clock = model::ClockChoice::Preset(index);
                }
                values::write(state, Field::TableTime);
            }
            PlayPress::StepClock(later) => {
                let clocks = state.lobby.clocks();
                if let Some((draft, _)) = state.play.sheet.as_mut() {
                    draft.clock = draft.clock.step(&clocks, later);
                }
                values::write(state, Field::TableTime);
            }
            PlayPress::Open => submit_sheet(state, mailbox),
            PlayPress::CloseSheet => close_sheet(state),
            PlayPress::ClearSearch => {
                state.play.filter = TableFilter::default();
                state.lobby.set_field(Field::Search, "");
                let request = state.lobby.search_again();
                dispatch(state, mailbox, request);
            }
            PlayPress::ClearSearchField => {
                state.lobby.set_field(Field::Search, "");
                let request = state.lobby.search_again();
                dispatch(state, mailbox, request);
            }
            PlayPress::ClearFilters => {
                state.play.filter = TableFilter::default();
                scrolled.set(List::Games, 0.0);
            }
            PlayPress::PlayAgain(index) => {
                let game = state.lobby.games().get(index).map(|g| g.id.clone());
                if let Some(game) = game {
                    let request = state.lobby.rematch(&game);
                    dispatch(state, mailbox, request);
                }
            }
            PlayPress::Retry => {
                if !state.lobby.field(Field::Search).is_empty() {
                    state.lobby.set_field(Field::Search, "");
                }
                let request = state.lobby.search_again();
                dispatch(state, mailbox, request);
            }
        }
    }
}

/// Asks for the house decks once a signed-in player turns out to have none
/// of their own (Play's first run, Decks' empty shelf), or opens the house
/// tab without them: the list is the mini-tiles' and the tab's data.
pub(super) fn ask_for_house(
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    mut asked: Local<bool>,
) {
    if !state.is_changed() {
        return;
    }
    let lobby = &state.lobby;
    let signed_in = lobby.token().is_some() || lobby.offline();
    if !signed_in {
        *asked = false;
        return;
    }
    let want = matches!(lobby.screen(), Screen::Table)
        && lobby.awaiting().is_none()
        && !lobby.busy()
        && lobby.library().page.is_none()
        && lobby.library().house.is_empty()
        && (lobby.decks().is_empty()
            || state.decks.tab == super::decks::DecksTab::House
            || state.play.picker);
    if want && !*asked {
        *asked = true;
        let request = state.lobby.browse_house();
        dispatch(&mut state, &mailbox, request);
    }
    if state.lobby.library().page.is_none() && state.decks.tab == super::decks::DecksTab::House {
        // Coming back to the house tab later asks again.
        *asked = false;
    }
}

/// Puts the page's sheet away: Create table, the password's question, the
/// deck picker. The caret goes with it.
pub(super) fn close_sheet(state: &mut LobbyState) {
    state.play.sheet = None;
    if state.play.picker {
        super::deck_picker::finish(state);
    }
    state.play.picker = false;
    state.play.close_password();
    if matches!(
        state.lobby.focus(),
        Field::RoomName
            | Field::RoomPassword
            | Field::TableLife
            | Field::TableTime
            | Field::TableAssist
    ) {
        state.lobby.park_caret();
    }
}

/// Forgets having stepped away from a room once there is no room (M-7): the
/// next chair is shown its room.
pub(super) fn follow_the_room(mut state: ResMut<LobbyState>) {
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    super::room::api::poll(&mut state);
    // Pairing itself changes the chair. Keep the dialog across those updates,
    // but never carry it to another room or the running game.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if let Some(sheet) = &state.room_mcp_sheet
        && (state.room_away
            || !matches!(state.lobby.screen(), Screen::Table)
            || super::room::mcp::online::current_game(&state).is_none_or(|game| {
                game.id != sheet.game
                    || !game
                        .seats
                        .iter()
                        .any(|seat| seat.seat == u32::from(sheet.seat))
            }))
    {
        state.room_mcp_sheet = None;
    }
    if state.play.password_for.as_ref().is_some_and(|id| {
        state.lobby.awaiting().is_some()
            || (state.play.password_name.is_none()
                && !state.lobby.games().iter().any(|game| &game.id == id))
    }) {
        state.play.close_password();
        state.lobby.park_caret();
    }
    if state.starts.open() && !super::room::presets::here(&state) {
        super::room::presets::close(&mut state);
    }
    if state
        .room_target
        .as_ref()
        .is_some_and(|editor| !editor.current(&state))
    {
        state.room_target = None;
        state.lobby.park_caret();
    }
    if let Some(ticket) = state.lobby.awaiting() {
        if state.room_detail.as_ref().is_some_and(|(id, seat)| {
            *id != ticket.game_id
                || state
                    .lobby
                    .games()
                    .iter()
                    .find(|g| g.id == *id)
                    .and_then(|g| g.seats.get(seat.seat as usize))
                    != Some(seat)
        }) {
            state.room_detail = None;
        }
        return;
    }
    if state.team_batch.is_some() {
        state.team_batch = None;
    }
    if state.room_away {
        state.room_away = false;
    }
    if state.invite_copied
        || state.room_target.is_some()
        || state.room_options
        || state.room_detail.is_some()
        || state.teams_edit
        || state.place_picker.is_some()
        || state.chair_sheet.is_some()
    {
        state.place_picker = None;
        state.room_detail = None;
        state.room_target = None;
        state.room_options = false;
        state.invite_copied = false;
        state.teams_edit = false;
        state.close_chair();
    }
}

/// Remembers a finished game for Recent games (this session), as the
/// lobby comes back from it.
pub(super) fn remember(
    state: &mut LobbyState,
    duel: Option<&crate::Duel>,
    result: baylee_engine::win::GameResult,
    seat: baylee_core::ids::PlayerId,
    team: Option<u8>,
) {
    let Screen::Seated(handover) = state.lobby.screen().clone() else {
        return;
    };
    let outcome = match client_core::interaction::outcome(&result, seat, team).won() {
        Some(true) => Outcome::Won,
        Some(false) => Outcome::Lost,
        None => Outcome::Drawn,
    };
    let names: Vec<String> = duel
        .and_then(|d| d.statics.as_ref())
        .map_or_default(|statics| {
            statics
                .seats
                .iter()
                .filter(|s| s.player != seat && (team.is_none() || s.team != team))
                .map(|s| s.display_name.clone())
                .collect()
        });
    let listed = state
        .lobby
        .games()
        .iter()
        .find(|g| g.id == handover.game_id)
        .cloned();
    let deck = state.lobby.played_deck().map_or_default(|d| d.name.clone());
    let house = handover.local
        || listed.as_ref().is_some_and(|g| {
            g.seats
                .iter()
                .filter(|s| !s.you)
                .all(|s| s.kind == SeatKind::Ai)
        });
    state.lobby.remember_game(model::RecentGame {
        game_id: if handover.local {
            String::new()
        } else {
            handover.game_id.clone()
        },
        at: parts::local_hh_mm(),
        opponents: names,
        outcome,
        deck,
        chairs: listed.as_ref().map_or(2, |g| g.seats.len()),
        giant: listed
            .as_ref()
            .filter(|g| g.setup.two_headed_giant)
            .map(|g| TableDraft {
                life: g.setup.starting_life,
                mulligans: g.setup.free_mulligans,
                loop_policy: g
                    .setup
                    .loop_policy
                    .unwrap_or(baylee_core::preset::LoopPolicy::Off),
                ..TableDraft::of(Kind::Giant)
            }),
        name: listed.map_or_default(|g| g.name),
        house,
    });
}

#[cfg(test)]
mod tests;
