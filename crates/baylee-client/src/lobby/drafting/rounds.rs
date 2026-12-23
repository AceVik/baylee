//! The deck stands and the matches run: who plays whom, and how it went.
use super::act::Action;
use super::bits::{Page, button, chair, column, label, notice, row, words};
use super::page::{head, notices};
use crate::hud::palette;
use crate::shellkit::tokens;
use crate::shellkit::{
    Role,
    controls::{Live, Weight},
    px_fixed,
};
use baylee_cards::draft::{DraftStanding, DraftTable, DraftView, MatchResult};
use baylee_client_core::i18n::Phrase;
use bevy::prelude::*;

/// The building time while the deck builder is not on the screen: back to
/// the deck, or waiting for the others once it stands.
pub(super) fn building(
    c: &mut Commands,
    panel: Entity,
    page: Page,
    _table: &DraftTable,
    view: &DraftView,
) {
    let kit = page.kit;
    let desk = &page.state.draft;
    head(c, panel, page, |c, line| {
        label(
            c,
            line,
            page,
            page.say(Phrase::DraftBuildTitle),
            kit.m.head,
            tokens::INK,
        );
    });
    notices(c, panel, page);
    super::page::away(c, panel, page);
    ran_out(c, panel, page);
    if desk.edit.editable() {
        button(
            c,
            panel,
            page,
            page.say(Phrase::DraftRejoin),
            (Weight::Primary, Live::Yes),
            Action::Build,
            "build",
        );
        return;
    }
    let waiting = view.ready.iter().filter(|ready| !**ready).count();
    notice(
        c,
        panel,
        page,
        &Phrase::DraftLocked.text_count(page.lang(), waiting),
        tokens::INK,
    );
    deck(c, panel, page, view);
}

fn ran_out(c: &mut Commands, panel: Entity, page: Page) {
    if page.state.draft.ran_out {
        notice(
            c,
            panel,
            page,
            page.say(Phrase::DraftTimeRanOut),
            palette::ACTIVE,
        );
    }
}

/// The registered deck, to read.
fn deck(c: &mut Commands, panel: Entity, page: Page, view: &DraftView) {
    let list = c
        .spawn((
            Role::Scroll,
            Node {
                flex_grow: 1.,
                min_height: px_fixed(0.),
                width: percent(100),
                flex_direction: FlexDirection::Column,
                flex_wrap: FlexWrap::NoWrap,
                row_gap: px_fixed(2.),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            crate::lobby::Scrollable(crate::lobby::List::Draft),
            ScrollPosition(Vec2::new(0., page.scroll.get(crate::lobby::List::Draft))),
        ))
        .id();
    c.entity(panel).add_child(list);
    let mut cards = view.main.clone();
    cards.sort_unstable();
    for copies in cards.chunk_by(|a, b| a == b) {
        let name = super::pack::title(page.state, copies[0]);
        let line = words(
            c,
            list,
            page,
            &format!("{}× {name}", copies.len()),
            page.kit.m.text,
            tokens::MUTED,
        );
        c.entity(line)
            .remove::<Pickable>()
            .insert(crate::lobby::preview::hover_of_index(copies[0].get()));
    }
}

pub(super) fn draw(
    c: &mut Commands,
    panel: Entity,
    page: Page,
    table: &DraftTable,
    view: &DraftView,
) {
    let kit = page.kit;
    let lang = page.lang();
    let title = if table.done {
        page.say(Phrase::DraftDone).to_owned()
    } else {
        Phrase::DraftRoundOf.fill(lang, &[&table.round.to_string(), &table.rounds.to_string()])
    };
    head(c, panel, page, |c, line| {
        label(c, line, page, &title, kit.m.head, tokens::INK);
    });
    notices(c, panel, page);
    ran_out(c, panel, page);
    next(c, panel, page, table);
    let board = &page.state.draft.board;
    if !board.rows.rows.is_empty() {
        standings(c, panel, page, table, view, &board.rows.rows);
    } else if !board.missing && !page.state.draft.line_down() {
        let waiting = crate::shellkit::states::skeleton(c, kit, 3);
        c.entity(panel).add_child(waiting);
    }
}

/// What this player does next: one sentence, and one button at most.
fn next(c: &mut Commands, panel: Entity, page: Page, table: &DraftTable) {
    let desk = &page.state.draft;
    let line = row(c, panel, page, true);
    c.entity(line)
        .entry::<Node>()
        .and_modify(|mut n| n.justify_content = JustifyContent::Center);
    if table.done {
        let saved = desk.saved;
        button(
            c,
            line,
            page,
            page.say(Phrase::DraftSaveDeck),
            (
                Weight::Secondary,
                if saved {
                    Live::No(page.say(Phrase::DeckSaved))
                } else {
                    Live::Yes
                },
            ),
            Action::Save,
            "save",
        );
        return;
    }
    let (said, press) = if table.game_id.is_some() {
        (
            page.say(Phrase::DraftMatchRunning).to_owned(),
            Some(Phrase::DraftRejoin),
        )
    } else if let Some(other) = table.opponent.filter(|_| !table.waiting) {
        let name = chair(&table.room, other);
        (
            Phrase::DraftYourMatch.fill(page.lang(), &[&name]),
            Some(Phrase::DraftPlay),
        )
    } else {
        (
            Phrase::DraftWaitMatches.text_count(page.lang(), running(page, table)),
            None,
        )
    };
    label(c, line, page, &said, page.kit.m.text, tokens::INK);
    if let Some(press) = press {
        let live = if desk.line_down() {
            Live::No(page.say(Phrase::DraftNoConnection))
        } else {
            Live::Yes
        };
        button(
            c,
            line,
            page,
            page.say(press),
            (Weight::Primary, live),
            Action::Play(table.round),
            "play",
        );
    }
}

/// Matches of this round that are not over.
fn running(page: Page, table: &DraftTable) -> usize {
    let round = table.round.saturating_sub(1);
    let open = page
        .state
        .draft
        .board
        .rows
        .rows
        .iter()
        .filter(|row| {
            row.matches
                .get(round)
                .is_some_and(|m| matches!(m.result, MatchResult::Open | MatchResult::Running))
        })
        .count();
    (open / 2).max(1)
}

const RANK: f32 = 64.;
const NAME: f32 = 220.;
const RECORD: f32 = 84.;
const ROUND: f32 = 132.;

fn standings(
    c: &mut Commands,
    panel: Entity,
    page: Page,
    table: &DraftTable,
    view: &DraftView,
    rows: &[DraftStanding],
) {
    let rounds = table.rounds;
    #[allow(clippy::cast_precision_loss)] // seven rounds at most
    let wide = RANK + NAME + RECORD + ROUND * rounds as f32 + 24.;
    let frame = c
        .spawn((
            Role::Scroll,
            Node {
                width: percent(100),
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_height: px_fixed(0.),
                overflow: Overflow::scroll(),
                ..default()
            },
            super::prints::Sideways { step: 1., count: 0 },
            crate::lobby::Scrollable(crate::lobby::List::Draft),
            ScrollPosition(Vec2::new(
                page.state.draft.along,
                page.scroll.get(crate::lobby::List::Draft),
            )),
        ))
        .id();
    c.entity(panel).add_child(frame);
    let grid = column(c, frame, 2.);
    c.entity(grid).entry::<Node>().and_modify(move |mut n| {
        // As wide as its columns and no wider, in the middle: short names
        // stand near what they won.
        n.width = px_fixed(wide);
        n.min_width = px_fixed(wide);
        n.flex_shrink = 0.;
        n.margin = UiRect::horizontal(auto());
    });
    let heads: Vec<String> = (1..=rounds)
        .map(|round| Phrase::DraftRoundShort.fill(page.lang(), &[&round.to_string()]))
        .collect();
    line(
        c,
        grid,
        page,
        &Cells {
            rank: page.say(Phrase::DraftRank).to_owned(),
            name: page.say(Phrase::DraftPlayer).to_owned(),
            record: page.say(Phrase::DraftRecord).to_owned(),
            rounds: heads
                .into_iter()
                .map(|head| (head, tokens::MUTED))
                .collect(),
            head: true,
            own: false,
            first: false,
        },
    );
    for standing in rows {
        let results = standing
            .matches
            .iter()
            .map(|played| {
                let name = chair(&table.room, played.opponent);
                let (phrase, ink) = match played.result {
                    MatchResult::Won => (Phrase::DraftWon, tokens::INK),
                    MatchResult::Lost if played.away => (Phrase::DraftLostAway, tokens::MUTED),
                    MatchResult::Lost => (Phrase::DraftLost, tokens::MUTED),
                    MatchResult::Drawn => (Phrase::DraftDrawn, tokens::INK),
                    MatchResult::Running => (Phrase::DraftPlaying, tokens::ACCENT),
                    _ => (Phrase::DraftVersus, tokens::MUTED),
                };
                (phrase.fill(page.lang(), &[&name]), ink)
            })
            .collect();
        let record = if standing.draws > 0 {
            format!("{}–{}–{}", standing.wins, standing.losses, standing.draws)
        } else {
            format!("{}–{}", standing.wins, standing.losses)
        };
        line(
            c,
            grid,
            page,
            &Cells {
                rank: standing.place.to_string(),
                name: chair(&table.room, standing.seat),
                record,
                rounds: results,
                head: false,
                own: standing.seat == view.seat,
                first: table.done && standing.place == 1,
            },
        );
    }
}

struct Cells {
    rank: String,
    name: String,
    record: String,
    rounds: Vec<(String, Color)>,
    head: bool,
    own: bool,
    first: bool,
}

fn line(c: &mut Commands, grid: Entity, page: Page, cells: &Cells) {
    let kit = page.kit;
    let ink = if cells.head {
        tokens::MUTED
    } else {
        tokens::INK
    };
    let size = if cells.head { kit.m.small } else { kit.m.text };
    let line = c
        .spawn((
            Role::Row,
            Node {
                width: percent(100),
                height: px_fixed(if page.phone() { 44. } else { 36. }),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(px_fixed(12.)),
                border_radius: BorderRadius::all(px_fixed(6.)),
                ..default()
            },
            BackgroundColor(if cells.own {
                tokens::SELECTION
            } else {
                Color::NONE
            }),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(grid).add_child(line);
    let cell = |c: &mut Commands, text: &str, width: Option<f32>, right: bool, ink: Color| {
        let held = c
            .spawn((
                Node {
                    width: width.map_or(auto(), px_fixed),
                    flex_grow: if width.is_none() { 1. } else { 0. },
                    flex_basis: width.map_or(px_fixed(0.), px_fixed),
                    flex_shrink: 0.,
                    min_width: px_fixed(0.),
                    justify_content: if right {
                        JustifyContent::FlexEnd
                    } else {
                        JustifyContent::FlexStart
                    },
                    padding: UiRect::right(px_fixed(16.)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        c.entity(line).add_child(held);
        label(c, held, page, text, size, ink);
    };
    let gold = if cells.first { palette::ACTIVE } else { ink };
    cell(c, &cells.rank, Some(RANK), true, gold);
    cell(c, &cells.name, None, false, ink);
    cell(c, &cells.record, Some(RECORD), true, ink);
    for (text, ink) in &cells.rounds {
        cell(c, text, Some(ROUND), false, *ink);
    }
}
