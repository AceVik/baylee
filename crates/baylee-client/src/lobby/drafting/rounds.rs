//! The deck stands and the matches run: who plays whom, and how it went.
use super::act::Action;
use super::bits::{Page, button, chair, clipped, column, label, notice, row, words};
use super::pack::PLAYER;
use super::page::{head, notices};
use crate::hud::palette;
use crate::lobby::{decks::shortened, orders};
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
    for (at, copies) in cards.chunk_by(|a, b| a == b).enumerate() {
        let row = (copies[0], copies.len());
        super::pool::card_row(c, list, page, row, (&orders::DRAFT, at));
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
    // The next match and the results stand over each other in one column, as
    // wide as the table: the button is where its rows begin.
    let wide = wide(page, table);
    let middle = column(c, panel, kit.m.gap);
    c.entity(middle).entry::<Node>().and_modify(move |mut n| {
        n.width = percent(100);
        n.max_width = px_fixed(wide);
        n.align_self = AlignSelf::Center;
        n.flex_grow = 1.;
        n.flex_basis = px_fixed(0.);
        n.min_height = px_fixed(0.);
    });
    next(c, middle, page, table);
    let board = &page.state.draft.board;
    if !board.rows.rows.is_empty() {
        standings(c, middle, page, table, view, &board.rows.rows);
        words(
            c,
            middle,
            page,
            page.say(Phrase::DraftLegend),
            kit.m.small,
            tokens::MUTED,
        );
    } else if !board.missing && !page.state.draft.line_down() {
        let waiting = crate::shellkit::states::skeleton(c, kit, 3);
        c.entity(middle).add_child(waiting);
    }
}

/// What this player does next: one sentence, and one button at most.
fn next(c: &mut Commands, panel: Entity, page: Page, table: &DraftTable) {
    let desk = &page.state.draft;
    let line = row(c, panel, page, true);
    // The words begin where the table's do.
    c.entity(line)
        .entry::<Node>()
        .and_modify(|mut n| n.padding = UiRect::left(px_fixed(EDGE)));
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
        let name = shortened(&chair(&table.room, other), PLAYER);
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
            page.free()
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
const NAME: f32 = 200.;
const RECORD: f32 = 84.;
const ROUND: f32 = 136.;
/// The air at both ends of a line.
const EDGE: f32 = 12.;

/// As wide as its columns and no wider: short names stand near what they
/// won.
fn wide(page: Page, table: &DraftTable) -> f32 {
    #[allow(clippy::cast_precision_loss)] // seven rounds at most
    let columns = RANK + NAME + RECORD + ROUND * table.rounds as f32;
    page.kit.m.scaled(columns) + 2. * EDGE
}

fn standings(
    c: &mut Commands,
    panel: Entity,
    page: Page,
    table: &DraftTable,
    view: &DraftView,
    rows: &[DraftStanding],
) {
    let rounds = table.rounds;
    let wide = wide(page, table);
    let frame = c
        .spawn((
            Role::Scroll,
            Node {
                width: percent(100),
                // As high as its rows, so that what they mean stands under
                // them, and less where the page is lower.
                flex_shrink: 1.,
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
        n.width = px_fixed(wide);
        n.min_width = px_fixed(wide);
        n.flex_shrink = 0.;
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
                let ink = ink_of(played.result);
                if played.opponent == table.room.seats && played.result == MatchResult::Skipped {
                    return ("–".into(), ink);
                }
                let name = chair(&table.room, played.opponent);
                let phrase = match played.result {
                    // Two house players do not play each other, and nobody
                    // plays a round that is over: no match that is still to
                    // come.
                    MatchResult::Skipped => return (format!("– {name}"), ink),
                    MatchResult::Won => Phrase::DraftWon,
                    MatchResult::Lost if played.away => Phrase::DraftLostAway,
                    MatchResult::Lost => Phrase::DraftLost,
                    MatchResult::Drawn => Phrase::DraftDrawn,
                    MatchResult::Running => Phrase::DraftPlaying,
                    _ => Phrase::DraftVersus,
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

/// What a result is written in.
const fn ink_of(result: MatchResult) -> Color {
    match result {
        MatchResult::Running => tokens::ACCENT,
        MatchResult::Won | MatchResult::Drawn => tokens::INK,
        _ => tokens::MUTED,
    }
}

/// The ground of the player's own row.
const OWN: Color = tokens::SELECTED;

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
                height: px_fixed(kit.m.scaled(36.)),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(px_fixed(EDGE)),
                border_radius: BorderRadius::all(px_fixed(6.)),
                ..default()
            },
            BackgroundColor(if cells.own { OWN } else { Color::NONE }),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(grid).add_child(line);
    let cell = |c: &mut Commands, text: &str, width: f32, right: bool, ink: Color| {
        let width = kit.m.scaled(width);
        let held = c
            .spawn((
                Node {
                    width: px_fixed(width),
                    flex_basis: px_fixed(width),
                    flex_shrink: 0.,
                    min_width: px_fixed(0.),
                    justify_content: if right {
                        JustifyContent::FlexEnd
                    } else {
                        JustifyContent::FlexStart
                    },
                    padding: UiRect::right(px_fixed(16.)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        c.entity(line).add_child(held);
        // Numbers stand at the right edge of their column and are never cut.
        if right {
            label(c, held, page, text, size, ink);
        } else {
            clipped(c, held, page, text, size, ink);
        }
    };
    let gold = if cells.first { palette::ACTIVE } else { ink };
    cell(c, &cells.rank, RANK, true, gold);
    cell(c, &cells.name, NAME, false, ink);
    cell(c, &cells.record, RECORD, true, ink);
    for (text, ink) in &cells.rounds {
        cell(c, text, ROUND, false, *ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG's contrast ratio of `ink` on `ground` over the panel's own, which
    /// the interface blends in linear light: a quarter of a bright gold is
    /// much more than a quarter of the way there.
    fn contrast(ink: Color, ground: Color) -> f32 {
        let ground = ground.to_linear();
        let under = tokens::OPAQUE.to_linear();
        let ground = under.mix(&ground.with_alpha(1.0), ground.alpha);
        let y = |c: LinearRgba| 0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue;
        let (ink, ground) = (y(ink.to_linear()), y(ground));
        (ink.max(ground) + 0.05) / (ink.min(ground) + 0.05)
    }

    /// The own row lay on a text field's selection, where the quiet results
    /// stood at half of what body text needs.
    #[test]
    fn every_result_reads_on_the_panel_and_on_the_players_own_row() {
        for result in [
            MatchResult::Open,
            MatchResult::Running,
            MatchResult::Won,
            MatchResult::Lost,
            MatchResult::Drawn,
            MatchResult::Skipped,
        ] {
            for ground in [Color::NONE, OWN] {
                let ratio = contrast(ink_of(result), ground);
                assert!(ratio >= 4.5, "{result:?} on {ground:?}: {ratio:.1}");
            }
        }
    }
}
