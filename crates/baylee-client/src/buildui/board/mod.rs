//! The deck laid out on the editor's glass. The pool, card reader, row
//! menu and save queue keep their ordinary owners.
mod arrival;
mod bar;
mod cards;
mod draw;
mod gestures;
mod keys;
mod tray;

pub(crate) use arrival::arrive;
pub(super) use bar::{BarKey, header, key, strip, toolbar};
pub(crate) use draw::draw;
pub(crate) use gestures::gestures;
pub(crate) use keys::key_press;
pub(super) use tray::{geometry, results};

use super::{
    BuildMenu, BuildPress, DeckTab, Env, Frame, Kit, LobbyState, Nav, Press, Zone, move_nav,
    px_fixed, stop, tokens,
};
use crate::lobby::carry::Target;
use baylee_client_core::deckbuilder::{
    BuildField,
    board::{Batch, Card, History, Layout, Order, Selection},
};
use baylee_client_core::{i18n::Phrase, lobby::Screen};
use bevy::prelude::*;

#[derive(Clone, Debug, Default, PartialEq)]
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct State {
    initialized: bool,
    pub(crate) active: bool,
    pub(crate) tray: bool,
    pub(crate) side: bool,
    multi: bool,
    order: Order,
    size: Option<f32>,
    pub(super) selection: Selection,
    main_layout: Layout,
    side_layout: Layout,
    pub(super) history: History,
    reveal: Option<Card>,
    pub(crate) arriving: Option<(usize, Zone)>,
    pub(crate) tray_columns: usize,
}

impl State {
    pub(crate) fn cursor(&self) -> Option<Card> {
        self.selection.cursor
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Action {
    View(bool),
    History(bool),
    Order(Order),
    Side,
    Tray,
    Next,
    Fit,
    Multi,
    Batch(Batch),
    Select(Card),
    Toggle(Card),
    Range(Card),
    More(Card),
    Less(Card),
    Menu(Card),
    Open(Card),
}

impl Action {
    pub(crate) fn press(self) -> Press {
        Press::Build(BuildPress::Board(self))
    }

    pub(crate) fn card(self) -> Option<Card> {
        match self {
            Self::Select(c)
            | Self::Toggle(c)
            | Self::Range(c)
            | Self::More(c)
            | Self::Less(c)
            | Self::Menu(c)
            | Self::Open(c) => Some(c),
            _ => None,
        }
    }
}

pub(crate) fn prepare(
    mut state: ResMut<LobbyState>,
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
    mut scrolled: ResMut<crate::lobby::Scrolled>,
) {
    if !matches!(state.lobby.screen(), Screen::Build) || state.lobby.builder().limited().is_some() {
        return;
    }
    if !state.build.board.initialized {
        state.build.board.initialized = true;
        if settings.as_ref().is_some_and(|s| s.deck_board) || state.build.board.active {
            switch(&mut state, true);
        }
    }
    if let Some(settings) = settings.as_mut()
        && settings.deck_board != state.build.board.active
    {
        settings.deck_board = state.build.board.active;
        settings.save();
    }
    if !state.is_changed() {
        return;
    }
    if state.build.repair && !state.lobby.builder().entries(Zone::Main).is_empty() {
        state.build.repair = false;
        if let Some(&slot) = state.lobby.builder().waiting_slots().first() {
            crate::lobby::replace_card(&mut state, &mut scrolled, slot);
        }
    }
    let state = state.bypass_change_detection();
    let deck = state.lobby.builder();
    let board = &mut state.build.board;
    board.history.observe(deck);
    board.selection.cards.retain(|c| c.entry(deck).is_some());
    if board
        .selection
        .cursor
        .is_some_and(|c| c.entry(deck).is_none())
    {
        board.selection.cursor = None;
    }
}

fn switch(state: &mut ResMut<LobbyState>, active: bool) {
    if state.build.board.active == active && !active {
        return;
    }
    let deck = state.lobby.builder();
    let nav = state.build.nav;
    let mut next = nav;
    let mut card = state.build.board.selection.cursor;
    if active
        && !state.build.board.active
        && let Nav::Deck(i) = nav
        && let Some(&row) = super::deck_order(state).get(i)
        && let Some(entry) = deck.entries(deck.zone()).get(row)
    {
        card = Some(Card {
            zone: deck.zone(),
            row,
            slot: entry.slot,
            leader: false,
        });
    }
    if active && (nav != Nav::Field || deck.focus() != BuildField::Name) {
        next = Nav::Deck(0);
    } else if !active
        && (nav == Nav::Field && deck.focus() == BuildField::DeckSearch
            || matches!(nav, Nav::Deck(_)))
    {
        next = card
            .and_then(|c| super::deck_order(state).iter().position(|&i| i == c.row))
            .map_or(Nav::Idle, Nav::Deck);
    }
    let board = &mut state.build.board;
    board.active = active;
    if let Some(c) = card
        && active
    {
        if !board.selection.cards.contains(&c) {
            board.selection.press(&[], c, false, false);
        }
        board.side |= c.zone == Zone::Side;
        board.reveal = Some(c);
    }
    move_nav(state, next);
}

fn choose_zone(state: &mut LobbyState, zone: Zone) {
    state.build.tab = match zone {
        Zone::Main => DeckTab::Main,
        Zone::Side => DeckTab::Side,
    };
    state.lobby.builder_mut().set_zone(zone);
}

/// Returns an ordinary editor action when it owns the rest of the operation.
pub(crate) fn act(state: &mut ResMut<LobbyState>, action: Action) -> Option<BuildPress> {
    if state.lobby.builder().limited().is_some() {
        return None;
    }
    if let Some(c) = action.card() {
        c.entry(state.lobby.builder())?;
        choose_zone(state, c.zone);
    }
    match action {
        Action::View(show) => switch(state, show),
        Action::History(redo) => {
            let state = &mut **state;
            if state
                .build
                .board
                .history
                .step(state.lobby.builder_mut(), redo)
            {
                state.build.board.selection = Selection::default();
            }
        }
        Action::Order(order) => state.build.board.order = order,
        Action::Side => {
            state.build.board.side = !state.build.board.side;
            if !state.build.board.side {
                choose_zone(state, Zone::Main);
                let selection = &mut state.build.board.selection;
                selection.cards.retain(|c| c.zone != Zone::Side);
                if selection.cursor.is_some_and(|c| c.zone == Zone::Side) {
                    selection.cursor = selection.cards.last().copied();
                }
            }
        }
        Action::Tray => {
            state.build.board.tray = !state.build.board.tray;
            if state.build.board.tray {
                choose_zone(state, Zone::Main);
                return Some(BuildPress::FocusBuild(BuildField::Search));
            }
            state.commander_pick = None;
            state.lobby.builder_mut().close_panel();
            move_nav(state, Nav::Deck(0));
        }
        Action::Next => {
            let deck = state.lobby.builder();
            let hits = deck.board_hits(&deck.board_columns(state.build.board.order));
            if let Some(card) = state.build.board.selection.advance(&hits) {
                state.build.board.reveal = Some(card);
                state.build.board.side |= card.zone == Zone::Side;
                choose_zone(state, card.zone);
            }
        }
        Action::Multi => state.build.board.multi = !state.build.board.multi,
        Action::Fit => state.build.board.size = None,
        Action::Batch(edit) => {
            let state = &mut **state;
            if state
                .lobby
                .builder_mut()
                .batch(&state.build.board.selection.cards, edit)
            {
                state.build.board.selection = Selection::default();
            } else {
                state.lobby.tell_refusal(Phrase::BuildBatchRefused, &[]);
            }
        }
        Action::More(c) => return Some(BuildPress::AddRow(c.row)),
        Action::Less(c) => {
            if c.leader {
                state.lobby.builder_mut().remove_commander(c.slot);
            }
            return Some(BuildPress::RemoveRow(c.row));
        }
        Action::Open(c) => return Some(BuildPress::InspectRow(c.row)),
        Action::Menu(c) => {
            state.build.board.selection.press(&[], c, false, false);
            state.build.menu = Some(BuildMenu::Deck(c.row));
        }
        Action::Select(c) | Action::Toggle(c) | Action::Range(c) => {
            let board = &mut state.build.board;
            let order: Vec<_> = board
                .main_layout
                .places
                .iter()
                .chain(&board.side_layout.places)
                .map(|p| p.card)
                .collect();
            board.selection.press(
                &order,
                c,
                board.multi || matches!(action, Action::Toggle(_)),
                matches!(action, Action::Range(_)),
            );
            move_nav(
                state,
                Nav::Deck(order.iter().position(|p| *p == c).unwrap_or_default()),
            );
        }
    }
    None
}

#[derive(Component)]
pub(crate) struct Surface(Zone, crate::shellkit::metrics::ShellMetrics);
#[derive(Component)]
pub(crate) struct Tray;
#[derive(Component)]
pub(crate) struct Strip;

pub(super) fn mount(
    commands: &mut Commands,
    env: &Env,
    body: Entity,
    holders: &mut super::retained::Holders,
) {
    let phone = env.kit.m.frame == Frame::Phone;
    commands
        .entity(body)
        .entry::<Node>()
        .and_modify(move |mut n| {
            if phone {
                n.flex_direction = FlexDirection::Column;
            }
            n.padding = UiRect::all(px_fixed(if phone { 3. } else { 10. }));
            n.column_gap = px_fixed(8.);
        });
    let panel = super::panel(commands, env.kit, 2., None);
    commands.entity(body).add_child(panel);
    commands
        .entity(panel)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.padding = UiRect::all(px_fixed(if phone { 3. } else { 8. }));
            n.row_gap = px_fixed(3.);
            n.min_width = px_fixed(0.);
        });
    holders.board = Some(super::holder(
        commands,
        panel,
        Node {
            width: Val::Percent(100.),
            flex_shrink: 0.,
            flex_direction: FlexDirection::Column,
            ..default()
        },
    ));
    surface(commands, env.kit, panel, Zone::Main);
    let strip = super::holder(
        commands,
        panel,
        Node {
            width: Val::Percent(100.),
            flex_shrink: 0.,
            ..default()
        },
    );
    commands.entity(strip).insert(Target::Tab(DeckTab::Side));
    holders.strip = Some(strip);
    surface(commands, env.kit, panel, Zone::Side);
    let tray = super::pool::panel(commands, env, holders);
    commands.entity(body).add_child(tray);
    commands
        .entity(tray)
        .insert(Tray)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.flex_grow = 0.;
            n.flex_shrink = 0.;
            n.flex_basis = Val::Percent(if phone { 48. } else { 34. });
            n.min_width = px_fixed(0.);
            n.padding = UiRect::all(px_fixed(4.));
            n.row_gap = px_fixed(2.);
        });
    if let Some(toolbar) = holders.toolbar {
        commands
            .entity(toolbar)
            .entry::<Node>()
            .and_modify(|mut n| n.min_height = px_fixed(0.));
    }
}

fn surface(commands: &mut Commands, kit: Kit, panel: Entity, zone: Zone) {
    let main = zone == Zone::Main;
    let id = commands
        .spawn((
            Surface(zone, kit.m),
            baylee_client_kit::scroll::WheelScrolls,
            baylee_client_kit::scroll::ScrollsItself,
            ScrollPosition::default(),
            Node {
                width: Val::Percent(100.),
                min_height: px_fixed(0.),
                flex_grow: if main { 1. } else { 0. },
                flex_basis: if main {
                    px_fixed(0.)
                } else {
                    Val::Percent(24.)
                },
                overflow: Overflow::scroll_y(),
                ..default()
            },
            Target::Tab(if main { DeckTab::Main } else { DeckTab::Side }),
        ))
        .id();
    if main {
        // The card under the cursor carries the focus, not the whole glass.
        // (A stop gets its ring as it is added, so this comes after it.)
        commands
            .entity(id)
            .insert(stop("board-cards"))
            .insert(Outline::new(px_fixed(0.), px_fixed(0.), Color::NONE));
    } else {
        commands.entity(id).insert(Strip);
    }
    commands.entity(panel).add_child(id);
}
