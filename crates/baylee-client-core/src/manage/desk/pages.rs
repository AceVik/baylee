//! What each section shows, in the terms of [`super::sheet`].

use super::sheet::{
    Block, Cell, Column, Control, Fact, Higher, Hue, Plot, Row, Scale, Series, Shape, State, Table,
    Tile, Tone, Weight, change,
};
use super::{Act, Cx, Detail, Section};
use crate::i18n::{Lang, Phrase};
use crate::lobby::shelf::format_label;
use crate::manage::ai_results::AiKind;
use crate::manage::answers::Cap;
use crate::manage::cards::Coverage;
use crate::manage::games::Played;
use crate::manage::sums::{Compared, Share};

mod access;
mod accounts;
mod attention;
mod audit;
mod cards;
mod central;
mod decks;
mod games;
mod ladder;
mod log;
mod machine;
mod minds;
mod now;
mod operations;
mod people;
pub(super) mod records;
mod registrations;
pub(super) mod reports;
mod seasons;
mod services;
mod settings;
mod statistics;
mod today;
mod wins;
mod words;

/// The controls over the section in front and its parts.
pub(super) fn blocks(cx: &Cx<'_>) -> (Vec<Control>, Vec<Block>) {
    // Central's own answer says whether its part of the list is there at all,
    // and a gateway's tables whether it has the newer sections.
    if cx.desk.rights.gateway {
        cx.wants(&super::Wanted::Overview);
        cx.wants(&super::Wanted::Gateway(super::Question::Tables));
        if cx.desk.rights.central != Some(false) {
            cx.wants(&super::Wanted::Central(super::AtCentral::Overview));
        }
    } else if cx.desk.rights.central == Some(true) {
        cx.wants(&super::Wanted::Central(super::AtCentral::Overview));
    }
    let section = cx.desk.section;
    let mut controls = Vec::new();
    if section.of_a_period() {
        controls.push(cx.days());
    }
    let detail = cx.desk.detail.as_ref();
    let mut page = page(cx, section, detail, &mut controls);
    if let Ok(blocks) = &mut page {
        for block in blocks {
            open_lines(block, section, detail);
        }
    }
    if detail.is_some() {
        controls = vec![Control::press(cx.text(Phrase::LibraryBack), Act::Back)];
    }
    let cap = match cx
        .desk
        .rights
        .gateway
        .then(|| cx.know(&super::Wanted::Overview))
        .flatten()
    {
        Some(super::Answered::Overview(overview)) => overview.orders,
        _ => Cap::default(),
    };
    for control in &mut controls {
        keep_within(cx, cap, control);
    }
    if let Ok(blocks) = &mut page {
        for block in blocks {
            keep_block_within(cx, cap, block);
        }
    }
    (
        controls,
        page.unwrap_or_else(|instead| vec![Block::State(instead)]),
    )
}

fn page(
    cx: &Cx<'_>,
    section: Section,
    detail: Option<&Detail>,
    controls: &mut Vec<Control>,
) -> Page {
    match (detail, section) {
        (
            Some(Detail::Line {
                under, table, key, ..
            }),
            _,
        ) => {
            let page = page(cx, section, under.as_deref(), controls)?;
            Ok(line(cx, &page, table, key))
        }
        (Some(Detail::Table(id)), _) => now::table(cx, id),
        (Some(Detail::Game(game)), _) => Ok(games::game(cx, game)),
        (Some(Detail::Player(id)), _) => people::person(cx, id),
        (Some(Detail::Deck { player, deck }), _) => decks::deck(cx, player, deck),
        (Some(Detail::Set(code)), _) => cards::set(cx, code),
        (Some(Detail::Account(id)), _) => accounts::account(cx, *id),
        (Some(Detail::Ai(id)), _) => accounts::ai_player(cx, *id),
        (Some(Detail::Report(id)), _) => reports::report(cx, *id),
        (Some(Detail::Attachment(id, record)), _) => reports::attachment(cx, *id, *record),
        (Some(Detail::Gateway(id)), _) => access::gateway(cx, *id),
        (None, Section::Overview) => today::overview(cx),
        (None, Section::Tables) => now::tables(cx, controls),
        (None, Section::Games) => games::finished(cx, controls),
        (None, Section::Players) => people::players(cx, controls),
        (None, Section::Cards) => cards::cards(cx, controls),
        (None, Section::CardUse) => cards::card_use(cx, controls),
        (None, Section::WantedCards) => cards::wanted(cx, controls),
        (None, Section::Statistics) => statistics::statistics(cx),
        (None, Section::Balance) => wins::balance(cx, controls),
        (None, Section::Hours) => statistics::hours(cx),
        (None, Section::Connections) => statistics::connections(cx),
        (None, Section::Ai) => wins::ai(cx),
        (None, Section::Notices) => people::notices(cx, controls),
        (None, Section::Server) => machine::server(cx, controls),
        (None, Section::Services) => services::services(cx, controls),
        (None, Section::Database) => machine::database(cx, controls),
        (None, Section::Log) => log::log(cx, controls),
        (None, Section::Central) => central::central(cx),
        (None, Section::Ladder) => ladder::ladder(cx, controls),
        (None, Section::Matches) => ladder::matches(cx, controls),
        (None, Section::Accounts) => accounts::accounts(cx, controls),
        (None, Section::AiPlayers) => accounts::ai_players(cx, controls),
        (None, Section::Reports) => reports::reports(cx, controls),
        (None, Section::Challenges) => central::challenges(cx),
        (None, Section::Chat) => central::chat(cx),
        (None, Section::Gateways) => access::page(cx, controls),
        (None, Section::Audit) => central::audit(cx),
        (None, Section::Settings) => settings::settings(cx, controls),
        (None, Section::Orders) => audit::orders(cx, controls),
        (None, Section::Seasons) => seasons::seasons(cx),
        (None, Section::Registrations) => registrations::page(cx, controls),
        (None, Section::Service) => operations::page(cx, controls),
        (None, Section::Broadcasts) => operations::announcements(cx),
        (None, Section::Transfers) => operations::legacy(cx),
        (None, Section::CentralToday) => Ok(attention::today(cx)),
    }
}

/// What the gateway's operator does not let be ordered from here is not to be
/// pressed, and says why: on every page and over it, whoever wrote it.
fn keep_within(cx: &Cx<'_>, cap: Cap, control: &mut Control) {
    if let Control::Press {
        act: Act::Ask(intent),
        off,
        ..
    } = control
        && !intent.within(cap)
    {
        *off = Some(cx.text(Phrase::ManageOrdersCapped));
    }
}

fn keep_block_within(cx: &Cx<'_>, cap: Cap, block: &mut Block) {
    let keep = |control: &mut Control| keep_within(cx, cap, control);
    match block {
        Block::Halves(a, b) => {
            keep_block_within(cx, cap, a);
            keep_block_within(cx, cap, b);
        }
        Block::Controls(controls) | Block::Settings(controls) => {
            controls.iter_mut().for_each(keep);
        }
        Block::Table(table) => table
            .rows
            .iter_mut()
            .flat_map(|row| row.presses.iter_mut().chain(&mut row.leads))
            .for_each(keep),
        Block::Wants(wants) => wants
            .iter_mut()
            .filter_map(|want| want.press.as_mut())
            .for_each(keep),
        _ => {}
    }
}

/// How many columns a table has before its rows open: fewer are never left
/// out.
const MANY: usize = 5;
/// From how many letters on words stand by themselves and not among facts.
const LONG: usize = 60;

/// Whether a row of `table` may not say everything in its line: a column is
/// left out of it, or a sentence shortened.
fn leaves_out(table: &Table) -> bool {
    let mut cells = table.rows.iter().flat_map(|row| &row.cells);
    table.columns.len() >= MANY || cells.any(|cell| cell.text.chars().count() >= LONG)
}

/// The rows that may not say everything and lead nowhere else open themselves.
fn open_lines(block: &mut Block, section: Section, under: Option<&Detail>) {
    match block {
        Block::Halves(a, b) => {
            open_lines(a, section, under);
            open_lines(b, section, under);
        }
        Block::Table(table)
            if (leaves_out(table) || section.side() == super::Side::Central)
                && !table.of_chart
                && table.rows.iter().all(|row| row.opens.is_none())
                && !matches!(under, Some(Detail::Line { .. })) =>
        {
            for row in &mut table.rows {
                row.opens = Some(Act::Open(Detail::Line {
                    section,
                    under: under.cloned().map(Box::new),
                    table: table.id,
                    key: row.key.clone(),
                }));
            }
        }
        _ => {}
    }
}

fn find<'a>(blocks: &'a [Block], id: &str) -> Option<&'a Table> {
    blocks.iter().find_map(|block| match block {
        Block::Table(table) if table.id == id => Some(table),
        Block::Halves(a, b) => {
            find(std::slice::from_ref(a), id).or_else(|| find(std::slice::from_ref(b), id))
        }
        _ => None,
    })
}

/// One row of a table with all it says.
fn line(cx: &Cx<'_>, page: &[Block], table: &str, key: &str) -> Vec<Block> {
    let Some((table, row)) = find(page, table)
        .and_then(|table| Some((table, table.rows.iter().find(|row| row.key == key)?)))
    else {
        return vec![nothing(cx, Phrase::ManageNotFound)];
    };
    let mut blocks = Vec::new();
    let named = row
        .cells
        .get(table.about)
        .filter(|_| row.replaces != Some(table.about));
    let named = named.filter(|cell| cell.text.chars().count() < LONG);
    if let Some(cell) = named {
        blocks.push(Block::Heading(cell.text.clone()));
    }
    let presses: Vec<Control> = row.presses.iter().chain(&row.leads).cloned().collect();
    if !presses.is_empty() {
        blocks.push(Block::Controls(presses));
    }
    let mut facts = Vec::new();
    blocks.extend_from_slice(&row.detail);
    for (at, (column, cell)) in table.columns.iter().zip(&row.cells).enumerate() {
        if row.replaces == Some(at) || (at == table.about && named.is_some()) {
            continue;
        }
        if cell.text.chars().count() < LONG {
            facts.push(Fact::of(column.name.clone(), cell));
        } else {
            blocks.push(Block::Words {
                label: column.name.clone(),
                text: cell.text.clone(),
            });
        }
    }
    blocks.push(Block::Facts(facts));
    blocks
}

/// Why what is not to be pressed cannot be, a line each.
fn reasons(controls: &[Control]) -> Option<Block> {
    let lines: Vec<String> = controls
        .iter()
        .filter_map(|control| match control {
            Control::Press {
                text,
                off: Some(why),
                ..
            } if !why.is_empty() => Some(format!("{text}: {why}")),
            _ => None,
        })
        .collect();
    (!lines.is_empty()).then(|| Block::Note(lines.join("\n"), Tone::Quiet))
}

type Page = Result<Vec<Block>, State>;

/// A part of a page that has its own answer: what to show in its place is
/// shown there and leaves the rest standing.
fn part(part: Result<Block, State>) -> Block {
    part.unwrap_or_else(Block::State)
}

fn halves(a: Block, b: Block) -> Block {
    Block::Halves(Box::new(a), Box::new(b))
}

fn kind(lang: Lang, kind: Played) -> &'static str {
    match kind {
        Played::Room => Phrase::ManageKindRoom,
        Played::Ranked => Phrase::ManageKindRanked,
        Played::Draft => Phrase::StepDraft,
        Played::Adventure => Phrase::ManageKindAdventure,
        Played::Challenge => Phrase::ManageKindChallenge,
        Played::Tower => Phrase::ManageKindTower,
        Played::Lab => Phrase::ManageKindLab,
        Played::Unknown => Phrase::ManageNotRecorded,
    }
    .text(lang)
}

const fn hue(kind: Played) -> Hue {
    match kind {
        Played::Ranked => Hue::One,
        Played::Room => Hue::Two,
        Played::Draft => Hue::Three,
        Played::Tower => Hue::Four,
        Played::Adventure => Hue::Five,
        Played::Challenge => Hue::Six,
        Played::Lab => Hue::Seven,
        Played::Unknown => Hue::Rest,
    }
}

/// A format's name; none is one nobody wrote down.
fn format(lang: Lang, format: Option<&str>) -> String {
    format.map_or_else(
        || Phrase::ManageNotRecorded.text(lang).to_owned(),
        |format| format_label(lang, format),
    )
}

/// A ranked format's colour, by which one it is.
fn format_hue(format: &str) -> Hue {
    match format {
        "standard" => Hue::One,
        "highlander" => Hue::Two,
        "commander" => Hue::Three,
        _ => Hue::Rest,
    }
}

/// A colour identity in words.
fn colours(lang: Lang, letters: &str) -> String {
    let names: Vec<&str> = letters
        .chars()
        .filter_map(|letter| {
            Some(match letter {
                'W' => Phrase::ColorWhite,
                'U' => Phrase::ColorBlue,
                'B' => Phrase::ColorBlack,
                'R' => Phrase::ColorRed,
                'G' => Phrase::ColorGreen,
                _ => return None,
            })
        })
        .map(|phrase| phrase.text(lang))
        .collect();
    if names.is_empty() {
        Phrase::ColorColourless.text(lang).to_owned()
    } else {
        names.join(" · ")
    }
}

fn coverage(lang: Lang, coverage: Coverage) -> &'static str {
    match coverage {
        Coverage::Implemented => Phrase::ManageCoverageImplemented,
        Coverage::Generated => Phrase::ManageCoverageGenerated,
        Coverage::Partial => Phrase::ManageCoveragePartial,
        Coverage::Unimplemented => Phrase::ManageCoverageUnimplemented,
        Coverage::Absent => Phrase::ManageCoverageAbsent,
    }
    .text(lang)
}

const fn coverage_tone(coverage: Coverage) -> Tone {
    match coverage {
        Coverage::Implemented | Coverage::Generated => Tone::Plain,
        Coverage::Partial => Tone::Warn,
        Coverage::Unimplemented | Coverage::Absent => Tone::Quiet,
    }
}

const COVERAGES: [Coverage; 5] = [
    Coverage::Implemented,
    Coverage::Generated,
    Coverage::Partial,
    Coverage::Unimplemented,
    Coverage::Absent,
];

fn ai_kind(lang: Lang, kind: AiKind) -> &'static str {
    match kind {
        AiKind::House => Phrase::ManageAiHouse,
        AiKind::Model => Phrase::ManageAiModel,
        AiKind::Net => Phrase::ManageAiNet,
        AiKind::Unknown => Phrase::ManageNotRecorded,
    }
    .text(lang)
}

impl Cx<'_> {
    fn count(&self, count: u64) -> String {
        self.lang.grouped(count)
    }

    /// A count beside the one of the period before.
    fn compared(&self, label: Phrase, counts: Compared, higher: Higher) -> Tile {
        Tile::new(self.text(label), self.count(counts.now)).against(change(
            self.lang,
            counts.change(),
            higher,
        ))
    }

    /// A length of time beside the one of the period before.
    fn length(&self, label: Phrase, now: Option<u64>, before: Option<u64>) -> Tile {
        let by = now
            .zip(before)
            .and_then(|(now, before)| crate::manage::sums::change(now, before));
        Tile::new(
            self.text(label),
            now.map_or_else(
                || "–".to_owned(),
                |now| crate::manage::say::duration(self.lang, now),
            ),
        )
        .against(change(self.lang, by, Higher::Neither))
    }

    /// A share with the number of games it is of, and by how many points it
    /// moved.
    fn share_cells(&self, share: Share) -> [Cell; 2] {
        [
            Cell::share(self.lang, share.share()),
            Cell::count(self.lang, share.games),
        ]
    }

    /// The names under a chart of days counted from 1970.
    fn days_named(&self, days: impl Iterator<Item = i64>) -> Vec<(String, String)> {
        days.map(|day| {
            let name = self.clock.day(self.lang, day);
            (name.clone(), name)
        })
        .collect()
    }

    /// A list of names with how many each has, as a table with bars.
    fn ranking(
        &self,
        id: &'static str,
        title: Phrase,
        name: Phrase,
        count: Phrase,
        rows: impl Iterator<Item = (String, u64)>,
    ) -> Table {
        let rows: Vec<(String, u64)> = rows.collect();
        let all: u64 = rows.iter().map(|(_, count)| count).sum();
        let rows = rows
            .into_iter()
            .map(|(name, count)| {
                let share = Share {
                    games: all,
                    won: count,
                };
                Row::new(
                    name.clone(),
                    vec![
                        Cell::text(name),
                        Cell::count(self.lang, count),
                        Cell::share(self.lang, share.share()),
                    ],
                )
            })
            .collect();
        Table {
            id,
            title: Some(self.text(title)),
            columns: vec![
                Column::text(self.text(name), 9.0),
                Column::number(self.text(count), 5.0),
                Column::number(self.text(Phrase::ManageShare), 6.0),
            ],
            rows,
            per_page: 8,
            empty: Some(self.text(Phrase::ManageNothingYet)),
            ..Table::default()
        }
    }

    /// A choice between a few things of one kind.
    fn choice(&self, label: Option<Phrase>, options: Vec<(String, Act, bool)>) -> Control {
        Control::Choice {
            label: label.map(|label| self.text(label)),
            options,
        }
    }

    /// The parts of the section in front.
    fn parts(&self, names: &[Phrase]) -> Control {
        let chosen = self.part();
        self.choice(
            None,
            (0_u8..)
                .zip(names)
                .map(|(part, name)| (self.text(*name), Act::Part(part), part == chosen))
                .collect(),
        )
    }

    fn find(&self, hint: Phrase) -> Control {
        Control::Find(self.text(hint))
    }

    /// Since when something is counted, where that is not since ever.
    fn since(&self, what: Phrase, since: Option<&str>) -> Option<Block> {
        let since = since?;
        let day = super::moments::seconds(since)
            .map(|at| at.div_euclid(86_400))
            .or_else(|| super::moments::day_number(since))?;
        // "19. Dez." ends in a dot of its own.
        let text = what.fill(self.lang, &[&self.clock.day(self.lang, day)]);
        let text = text
            .strip_suffix("..")
            .map_or(text.clone(), |text| format!("{text}."));
        Some(Block::Note(text, Tone::Quiet))
    }

    /// That some kept games are not in the sums yet.
    fn waiting(&self, waiting: u64) -> Option<Block> {
        (waiting > 0).then(|| {
            Block::Note(
                Phrase::ManageWaitingGames.fill_count(
                    self.lang,
                    usize::try_from(waiting).unwrap_or(usize::MAX),
                    &[&self.count(waiting)],
                ),
                Tone::Warn,
            )
        })
    }
}

/// Nothing to show in a list.
fn nothing(cx: &Cx<'_>, phrase: Phrase) -> Block {
    Block::State(State::Empty(cx.text(phrase)))
}

/// A button that ends or takes something away.
fn danger(cx: &Cx<'_>, phrase: Phrase, act: Act) -> Control {
    Control::press(cx.text(phrase), act).weighing(Weight::Danger)
}

/// A chart of counts by day.
fn by_day(cx: &Cx<'_>, id: &'static str, title: Phrase, days: Vec<(String, String)>) -> Plot {
    Plot {
        id,
        title: cx.text(title),
        note: None,
        shape: Shape::Bars,
        scale: Scale::Count,
        places: days,
        along: cx.text(Phrase::ManageDay),
        ..Plot::default()
    }
}

/// A fact, unless nothing is known of it.
fn fact(cx: &Cx<'_>, name: Phrase, value: Option<impl Into<String>>) -> Option<Fact> {
    Some(Fact::new(cx.text(name), value?.into()))
}
