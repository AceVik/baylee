//! The sheet of open tables unfolded: every table there is, with the search,
//! the chips, the order and the pages that find one among many.
//!
//! What is listed, what is said of a table and what a press on it does are the
//! list's own (`play::tables`), the same as on the panels a phone has.

use super::{BRASS, BRASS_EDGE, Line, Measures, TOUCHED, words};
use crate::ambience::Feel;
use crate::hud::glyph;
use crate::lobby::Metrics;
use crate::lobby::front::faces::field_metrics;
use crate::lobby::home::words::{Face, INK};
use crate::lobby::play::{PlayPress, Summary, listed, way_in};
use crate::lobby::{Field, FieldLook, FieldTail, HubPress, LobbyState, Press, SharedPress, orders};
use crate::shellkit::ShellMetrics;
use crate::shellkit::controls::Kit;
use crate::shellkit::focus::{OwnArrows, Stop};
use crate::shellkit::look::Hour;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::home::step::UNFOLDED;
use baylee_client_core::lobby::home::{Area, Fit};
use baylee_client_core::lobby::play::{Chip, TableFilter, TableSort};
use bevy::prelude::*;
use std::ops::Range;

/// An edge drawn in ink round something to press.
const EDGE: Color = Color::srgba(0.36, 0.22, 0.06, 0.55);

/// What the unfolded sheet adds, and what it was written from.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Tools {
    m: ShellMetrics,
    /// What is looked for, with its caret and what is marked in it.
    text: String,
    caret: usize,
    marked: Option<Range<usize>>,
    typing: bool,
    filter: TableFilter,
    sort: TableSort,
    pages: Option<Pages>,
    /// What it says while no table is left.
    pub(super) nothing: String,
}

/// Which part of a long listing is in hand.
#[derive(Clone, PartialEq, Debug)]
struct Pages {
    said: String,
    back: bool,
    more: bool,
}

/// The room the tools take on the sheet.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) struct Room {
    /// The title, the search and the order.
    find: f32,
    /// The chips.
    chips: f32,
    /// Between them.
    gap: f32,
}

impl Room {
    /// All of it.
    pub(super) fn high(&self) -> f32 {
        if self.find > 0.0 {
            self.find + self.chips + self.gap * 2.0
        } else {
            0.0
        }
    }
}

impl Tools {
    pub(super) fn of(state: &LobbyState, m: ShellMetrics) -> Self {
        let lobby = &state.lobby;
        let lang = lobby.lang();
        let buffer = lobby.buffer(Field::Search);
        let count = lobby.games().len();
        let pages = (lobby.total() > count).then(|| Pages {
            said: Phrase::PageOf.fill(
                lang,
                &[
                    &(lobby.offset() + 1).to_string(),
                    &(lobby.offset() + count).to_string(),
                    &lobby.total().to_string(),
                ],
            ),
            back: lobby.offset() > 0 && !lobby.busy(),
            more: lobby.more() && !lobby.busy(),
        });
        let looked = buffer.text().trim();
        let nothing = if lobby.unreachable() {
            let name = state
                .gateway_name()
                .unwrap_or_else(|| state.gateway.clone());
            Phrase::ShellCouldNotReach.fill(lang, &[&name])
        } else if !looked.is_empty() {
            Phrase::NoTableMatches.fill(lang, &[looked])
        } else if state.play.filter == TableFilter::default() {
            Phrase::ShellNoOneWaiting.text(lang).into()
        } else {
            Phrase::NoTableMatchesFilters.text(lang).into()
        };
        Self {
            m,
            text: buffer.text().into(),
            caret: buffer.cursor(),
            marked: buffer.selection(),
            typing: lobby.focus() == Field::Search && lobby.typing_here(),
            filter: state.play.filter,
            sort: state.play.sort,
            pages,
            nothing,
        }
    }

    /// Whether the lines under them are another list than those of `old`, and
    /// are read from the top.
    pub(super) fn turned(&self, old: &Self) -> bool {
        (self.filter, self.sort) != (old.filter, old.sort)
            || self.text != old.text
            || self.pages.as_ref().map(|p| &p.said) != old.pages.as_ref().map(|p| &p.said)
    }

    /// A listing nobody searches, for the tests that lay the sheet out.
    #[cfg(test)]
    pub(super) fn plain(m: ShellMetrics) -> Self {
        Self {
            m,
            text: String::new(),
            caret: 0,
            marked: None,
            typing: false,
            filter: TableFilter::default(),
            sort: TableSort::default(),
            pages: None,
            nothing: String::new(),
        }
    }

    fn room(&self, m: &Measures) -> Room {
        let chips = (28.0 * m.text / 15.0).max(26.0);
        Room {
            find: self.m.control,
            chips: if self.m.touch() {
                chips.max(self.m.hit)
            } else {
                chips
            },
            gap: m.margin * 0.5,
        }
    }
}

/// Every table the search and the chips leave, a line each.
pub(super) fn lines(state: &LobbyState) -> Vec<Line> {
    let lang = state.lobby.lang();
    listed(state)
        .into_iter()
        .map(|at| {
            let game = &state.lobby.games()[at];
            let said = Summary::new(game, state, false);
            let way = way_in(game, at);
            Line {
                press: way.map(|(_, press)| Press::Play(press)),
                name: said.name,
                facts: format!("{} \u{b7} {}", said.occupancy, said.subtitle),
                locked: game.locked,
                marks: Some(baylee_client_core::lobby::play::Marks::of(game)),
                says: way
                    .map_or(Phrase::DiscoveryFull, |(word, _)| word)
                    .text(lang),
                hint: Some(said.hint),
            }
        })
        .collect()
}

impl Measures {
    /// The same sheet unfolded for this many lines: wider, its upper edge
    /// where the folded one has it, or up to the three signs if its lines need
    /// that. Its title stands beside the search, and what lies below beside
    /// the way back, so that more tables are seen at once.
    pub(super) fn unfolded(mut self, fit: &Fit, tools: &Tools, lines: usize) -> Self {
        let most = fit.area(UNFOLDED);
        self.tools = tools.room(&self);
        self.head = 0.0;
        let free = most.height() - (self.high(0) - self.text * super::NOBODY);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a few lines
        let seen = (free / self.pitch).floor().max(1.0) as usize;
        self.seen = seen;
        let top = self.area.y0.min(most.y1 - self.high(lines));
        self.area = Area::of(most.x0, top.max(most.y0), most.x1, most.y1);
        self
    }
}

/// The title, the search and the order, and under them the chips.
pub(super) fn tools(
    commands: &mut Commands,
    kit: Kit,
    paper: Entity,
    m: &Measures,
    state: &LobbyState,
) {
    let lang = kit.lang();
    let room = m.tools;
    let find = row(commands, paper, m, room.find);
    let title = Phrase::StepAll.text(lang);
    commands.spawn((
        ChildOf(find),
        words(kit.fonts, Face::Name, title, m.text * 1.12, INK),
    ));
    let hunt = commands
        .spawn((
            ChildOf(find),
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let lobby = &state.lobby;
    let field = crate::lobby::field::text_field_hinted(
        commands,
        kit.fonts,
        Metrics {
            hour: Hour::Paper,
            ..field_metrics(kit)
        },
        "",
        &FieldLook {
            buffer: lobby.buffer(Field::Search),
            focused: lobby.focus() == Field::Search && lobby.typing_here(),
            mask: None,
            press: Press::Shared(SharedPress::Focus(Field::Search)),
            lead: Some(glyph::MAGNIFIER),
            hint: Some(Phrase::SearchTables.text(lang)),
            tail: (!lobby.field(Field::Search).is_empty()).then_some(FieldTail {
                glyph: glyph::CLOSE,
                press: Press::Play(PlayPress::ClearSearchField),
                lit: false,
            }),
        },
        None,
        Some(Phrase::ClearTableSearch.text(lang)),
    );
    orders::field(commands, field, &orders::STEP, "find");
    commands.entity(hunt).add_child(field);
    let sort = state.play.sort;
    let next = TableSort::ALL
        .into_iter()
        .cycle()
        .skip_while(|other| *other != sort)
        .nth(1)
        .unwrap_or_default();
    word(
        commands,
        kit,
        find,
        m,
        &Phrase::PlaySortBy.fill(lang, &[sort.phrase().text(lang)]),
        Press::Play(PlayPress::Sort(next)),
        Stop::new(orders::STEP.name, "sort"),
        (room.chips.max(m.foot), false),
    );
    let chips = row(commands, paper, m, room.chips);
    let offered = Chip::offered(state.lobby.games(), state.play.filter);
    for (i, chip) in offered.into_iter().enumerate() {
        word(
            commands,
            kit,
            chips,
            m,
            chip.phrase().text(lang),
            Press::Play(PlayPress::Chip(chip)),
            Stop::item(orders::STEP.name, "chips", u8::try_from(i).unwrap_or(0)),
            (room.chips, state.play.filter.on(chip)),
        );
    }
}

/// The last line: the way back to the folded sheet, how many tables lie below
/// what is seen, and which part of a long listing this is.
pub(super) fn foot(
    commands: &mut Commands,
    kit: Kit,
    paper: Entity,
    m: &Measures,
    tools: &Tools,
    lines: usize,
) {
    let line = row(commands, paper, m, m.foot);
    commands
        .entity(line)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.margin.left = px(0);
            node.margin.bottom = px(0);
        });
    super::fold(commands, kit.fonts, line, m, Phrase::StepFold, kit.lang());
    commands.spawn((
        ChildOf(line),
        Node {
            flex_grow: 1.0,
            ..default()
        },
        Pickable::IGNORE,
    ));
    if lines > m.seen {
        super::more(commands, kit.fonts, line, m, lines, kit.lang());
    }
    let Some(pages) = &tools.pages else {
        return;
    };
    commands.spawn((
        ChildOf(line),
        words(kit.fonts, Face::Slant, &pages.said, m.text * 0.92, INK),
    ));
    for (i, (phrase, live)) in [
        (Phrase::PageBack, pages.back),
        (Phrase::PageMore, pages.more),
    ]
    .into_iter()
    .enumerate()
    {
        if live {
            word(
                commands,
                kit,
                line,
                m,
                phrase.text(kit.lang()),
                Press::Hub(HubPress::Page(i == 1)),
                Stop::item(orders::STEP.name, "pages", u8::from(i == 1)),
                (m.foot, false),
            );
        }
    }
}

fn row(commands: &mut Commands, paper: Entity, m: &Measures, high: f32) -> Entity {
    commands
        .spawn((
            ChildOf(paper),
            Node {
                min_height: px(high),
                flex_shrink: 0.0,
                flex_wrap: FlexWrap::Wrap,
                margin: UiRect::new(px(m.margin), px(m.margin), px(0), px(m.tools.gap)),
                column_gap: px(m.margin * 0.5),
                row_gap: px(m.margin * 0.25),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A word to press, in a frame of ink; a plate of brass while it is chosen.
#[allow(clippy::too_many_arguments)] // one small control, described once
fn word(
    commands: &mut Commands,
    kit: Kit,
    parent: Entity,
    m: &Measures,
    text: &str,
    press: Press,
    stop: Stop,
    (high, on): (f32, bool),
) {
    let edge = BorderColor::all(if on { BRASS_EDGE } else { EDGE });
    let word = commands
        .spawn((
            ChildOf(parent),
            press,
            stop,
            OwnArrows,
            super::Inked(edge),
            Node {
                height: px(high),
                flex_shrink: 0.0,
                padding: UiRect::horizontal(px(m.text * 0.6)),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(3.0)),
                align_items: AlignItems::Center,
                ..default()
            },
            edge,
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, TOUCHED),
            Pickable::default(),
        ))
        .id();
    if on {
        commands
            .entity(word)
            .insert(BackgroundGradient::from(LinearGradient::to_bottom(
                BRASS.map(ColorStop::auto).to_vec(),
            )));
    }
    let face = if on { Face::Name } else { Face::Slant };
    commands.spawn((
        ChildOf(word),
        words(kit.fonts, face, text, m.text * 0.92, INK),
    ));
}
