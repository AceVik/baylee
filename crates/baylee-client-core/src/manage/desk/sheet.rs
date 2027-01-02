//! What a page of the administration is made of: tiles, charts, tables, lines
//! and controls, in words and numbers. Every section says what it shows in
//! these terms and nothing draws itself, so they all look alike and a chart, a
//! table or a number is drawn in one place alone.

use crate::i18n::{Lang, Phrase};
use crate::manage::say;

use super::Act;

/// How something is meant, beside what it says. Never the only sign of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// As everything else.
    #[default]
    Plain,
    /// Said in passing.
    Quiet,
    /// Good.
    Good,
    /// Look at it.
    Warn,
    /// Bad.
    Bad,
}

/// One part of a page, from top to bottom.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    /// A heading over what follows.
    Heading(String),
    /// A line.
    Note(String, Tone),
    /// Numbers side by side.
    Tiles(Vec<Tile>),
    /// A chart.
    Plot(Plot),
    /// A table.
    Table(Table),
    /// Two parts side by side where there is room, one after the other
    /// otherwise.
    Halves(Box<Block>, Box<Block>),
    /// Controls in a row.
    Controls(Vec<Control>),
    /// What is set, each with its name, one under the other.
    Settings(Vec<Control>),
    /// What is known of one thing, a name and a value a line.
    Facts(Vec<Fact>),
    /// Words somebody else wrote, shown as they are.
    Words {
        /// Whose or which.
        label: String,
        /// What they wrote. No markup in it means anything.
        text: String,
    },
    /// Nothing to show yet, or for good.
    State(State),
    /// How all of it is, in one light and one sentence.
    Status(Status),
    /// What wants somebody, the worst first.
    Wants(Vec<Want>),
    /// What happened, in the order it did.
    Timeline(Timeline),
    /// How full several things are, each a bar with its limit marked.
    Gauges(Vec<Gauge>),
    /// How busy each core of a machine is.
    Cores(Cores),
    /// Source as received, with a caption outside it.
    Code {
        /// How to recognise the tokens.
        lang: super::code::Language,
        /// Original spelling, also used for copies.
        text: String,
        /// Whose or which.
        title: String,
    },
    /// A bounded reading of Markdown, with authorship outside the text.
    Prose {
        /// The words supplied by the author.
        text: String,
    },
    /// Local pixels. A link in prose cannot supply a source.
    Picture {
        /// Where the client already has the picture.
        source: PictureSource,
        /// What it shows, also when the file is broken.
        alt: String,
    },
}

/// Never a path or a network location. Attachments and verified sleeve
/// files can share their bytes with the viewer.
#[derive(Clone, PartialEq, Eq)]
pub enum PictureSource {
    /// A file already obtained by its owner.
    Bytes(std::sync::Arc<[u8]>),
    /// A portrait already worn by this exact Central handle.
    Portrait(String),
    /// An owned sleeve from the current session's verified collection.
    Sleeve(super::super::central::Id),
}

impl std::fmt::Debug for PictureSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bytes(file) => f.debug_tuple("Bytes").field(&file.len()).finish(),
            Self::Portrait(_) => f.write_str("Portrait"),
            Self::Sleeve(_) => f.write_str("Sleeve"),
        }
    }
}

/// How all of it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// In one sentence.
    pub text: String,
    /// How that is meant; it has a shape for each beside its colour.
    pub tone: Tone,
    /// What else there is to say.
    pub note: Option<String>,
}

/// Something that wants somebody.
#[derive(Clone, Debug, PartialEq)]
pub struct Want {
    /// What it is.
    pub text: String,
    /// How grave.
    pub tone: Tone,
    /// Since when, in words.
    pub since: Option<String>,
    /// The one press that helps.
    pub press: Option<Control>,
}

/// What happened over a stretch of time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timeline {
    /// Over which.
    pub title: String,
    /// What, the oldest first.
    pub moments: Vec<Moment>,
    /// What to say where nothing did.
    pub empty: String,
}

/// One thing that happened.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    /// When, in short: `23:05`.
    pub at: String,
    /// What.
    pub text: String,
    /// How that is meant.
    pub tone: Tone,
    /// What pressing it opens.
    pub opens: Option<Act>,
}

/// How full one thing is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gauge {
    /// What.
    pub label: String,
    /// How full, in words.
    pub value: String,
    /// How full, from 0 to 1; none where nobody knows.
    pub share: Option<f32>,
    /// From where on somebody is told, from 0 to 1.
    pub limit: Option<f32>,
    /// What else there is to say of it.
    pub note: Option<String>,
    /// How it is meant.
    pub tone: Tone,
}

/// How busy the cores of a machine are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cores {
    /// Of which machine, or what they do.
    pub label: String,
    /// All of them together, in words.
    pub value: String,
    /// Each, from 0 to 1.
    pub shares: Vec<f32>,
    /// What else there is to say: the load, the temperature.
    pub note: Option<String>,
    /// How it is meant.
    pub tone: Tone,
}

/// Why a part of the page is empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// The answer is on its way.
    Loading,
    /// There is nothing.
    Empty(String),
    /// The answer did not come. Whether asking again may help.
    Refused(String, bool),
}

/// A name and what is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    /// What.
    pub name: String,
    /// How it is.
    pub value: String,
    /// How that is meant.
    pub tone: Tone,
    /// As a cell's.
    pub hint: Option<String>,
}

impl Fact {
    /// A plain one.
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            tone: Tone::Plain,
            hint: None,
        }
    }

    /// What `cell` says, under a name of its own.
    pub fn of(name: impl Into<String>, cell: &Cell) -> Self {
        Self {
            tone: cell.tone,
            hint: cell.hint.clone(),
            ..Self::new(name, cell.text.clone())
        }
    }

    /// The same, meant so.
    #[must_use]
    pub fn meant(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// One number.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tile {
    /// Of what.
    pub label: String,
    /// The number, with its unit.
    pub value: String,
    /// By how much it changed against the period before.
    pub change: Option<Change>,
    /// What else there is to say of it.
    pub note: Option<String>,
    /// How far something is used, from 0 to 1.
    pub meter: Option<f32>,
    /// How it is meant.
    pub tone: Tone,
}

impl Tile {
    /// A number with nothing beside it.
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            ..Self::default()
        }
    }

    /// With its change against the period before; none where there was nothing
    /// before.
    #[must_use]
    pub fn against(mut self, change: Option<Change>) -> Self {
        self.change = change;
        self
    }

    /// With a line under it.
    #[must_use]
    pub fn noted(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// With a bar of how far it is used.
    #[must_use]
    pub fn metered(mut self, share: Option<f64>) -> Self {
        self.meter = share.map(|share| share.clamp(0.0, 1.0) as f32);
        self
    }

    /// Meant so.
    #[must_use]
    pub fn meant(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// A change against the period before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// Its sign and size in words.
    pub text: String,
    /// Up, down, or neither.
    pub way: Way,
    /// Whether that is good, bad or neither.
    pub tone: Tone,
}

/// Which way a number went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// More than before.
    Up,
    /// Less.
    Down,
    /// The same.
    Same,
}

/// What a higher number means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Higher {
    /// More is better.
    Better,
    /// More is worse.
    Worse,
    /// Neither.
    Neither,
}

/// By how much a number changed, as a share of what it was.
#[must_use]
pub fn change(lang: Lang, share: Option<f64>, higher: Higher) -> Option<Change> {
    let share = share.filter(|share| share.is_finite())?;
    // What is said as 0 % is no change, whatever its sign.
    let same = (share * 1000.0).round() == 0.0;
    let way = if same {
        Way::Same
    } else if share > 0.0 {
        Way::Up
    } else {
        Way::Down
    };
    let tone = match (way, higher) {
        (Way::Same, _) | (_, Higher::Neither) => Tone::Quiet,
        (Way::Up, Higher::Better) | (Way::Down, Higher::Worse) => Tone::Good,
        (Way::Up, Higher::Worse) | (Way::Down, Higher::Better) => Tone::Warn,
    };
    let sign = match way {
        Way::Up => "+",
        Way::Down => "\u{2212}",
        Way::Same => "±",
    };
    let size = say::percent(lang, if same { 0.0 } else { share.abs() });
    Some(Change {
        text: format!("{sign}{size}"),
        way,
        tone,
    })
}

/// What is chosen, pressed or typed on a page.
#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    /// One of a few.
    Choice {
        /// Of what; none where the options say it themselves.
        label: Option<String>,
        /// Each with what choosing it does, and whether it is chosen.
        options: Vec<(String, Act, bool)>,
    },
    /// A button.
    Press {
        /// What it says.
        text: String,
        /// What it does.
        act: Act,
        /// How it looks.
        weight: Weight,
        /// Why it cannot be pressed.
        off: Option<String>,
        /// What stands for its words behind a row.
        sign: Option<Sign>,
    },
    /// The page's search.
    Find(String),
    /// A number with a step down and a step up.
    Step {
        /// Of what.
        label: String,
        /// What it is.
        value: String,
        /// Less; none at the bottom.
        less: Option<Act>,
        /// More; none at the top.
        more: Option<Act>,
    },
}

/// What a row's button shows where its words would take the room of the row's
/// own: they are its tooltip then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// The row is among those chosen.
    Chosen,
    /// It can be chosen.
    Choose,
    /// It was not read yet: a press says that it was.
    Unread,
    /// It was read: a press says that it was not.
    Read,
}

/// How a button looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weight {
    /// As most.
    #[default]
    Plain,
    /// The thing to do here.
    First,
    /// It ends or takes something away.
    Danger,
}

impl Control {
    /// A plain button.
    pub fn press(text: impl Into<String>, act: Act) -> Self {
        Self::Press {
            text: text.into(),
            act,
            weight: Weight::Plain,
            off: None,
            sign: None,
        }
    }

    /// The same, standing as a sign behind a row.
    #[must_use]
    pub fn signed(mut self, stands: Sign) -> Self {
        if let Self::Press { sign, .. } = &mut self {
            *sign = Some(stands);
        }
        self
    }

    /// The same, looking so.
    #[must_use]
    pub fn weighing(mut self, as_much: Weight) -> Self {
        if let Self::Press { weight, .. } = &mut self {
            *weight = as_much;
        }
        self
    }

    /// The same, not to be pressed where there is a reason why.
    #[must_use]
    pub fn unless(mut self, why: Option<String>) -> Self {
        if let Self::Press { off, .. } = &mut self {
            *off = why;
        }
        self
    }
}

/// What the values of a chart are, for its axis and its words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scale {
    /// Whole things.
    #[default]
    Count,
    /// Shares of one.
    Share,
    /// Milliseconds.
    Millis,
    /// Bytes.
    Bytes,
    /// So many a second.
    Rate,
    /// Points of a rating.
    Points,
}

impl Scale {
    /// A value in words.
    #[must_use]
    pub fn say(self, lang: Lang, value: f64) -> String {
        match self {
            Self::Count => {
                if value < 0.0 {
                    format!("\u{2212}{}", say::number(lang, -value))
                } else {
                    say::number(lang, value)
                }
            }
            // A rating is written in one: 1712.
            Self::Points => {
                let sign = if value < -0.5 { "\u{2212}" } else { "" };
                format!("{sign}{:.0}", value.abs())
            }
            Self::Bytes if value < 1.0 => "0".to_owned(),
            Self::Share => say::percent(lang, value),
            Self::Millis => say::millis(lang, value),
            Self::Bytes => say::bytes(lang, value.max(0.0) as u64),
            Self::Rate => say::per_second(lang, value),
        }
    }
}

/// How a chart is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    /// A bar for each place, the series on top of one another.
    #[default]
    Bars,
    /// A bar for each series at each place, side by side.
    Beside,
    /// A line for each series; a value that is missing is a gap.
    Lines,
    /// A field for each place of each series, darker for more.
    Field,
}

/// The colour of a series, by what it is and never by its place in the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hue {
    /// The page's first colour.
    #[default]
    One,
    /// The second.
    Two,
    /// The third.
    Three,
    /// The fourth.
    Four,
    /// The fifth.
    Five,
    /// The sixth.
    Six,
    /// The seventh.
    Seven,
    /// What is left, or was not recorded.
    Rest,
}

/// One series of a chart.
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    /// Its name.
    pub name: String,
    /// Its colour.
    pub hue: Hue,
    /// Its value at each place; none where nobody measured.
    pub values: Vec<Option<f64>>,
}

impl Series {
    /// A series of counts.
    #[expect(clippy::cast_precision_loss, reason = "a count, to be drawn")]
    pub fn counts(name: impl Into<String>, hue: Hue, values: &[u64]) -> Self {
        Self {
            name: name.into(),
            hue,
            values: values.iter().map(|value| Some(*value as f64)).collect(),
        }
    }
}

/// A chart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plot {
    /// Which, among those of the page.
    pub id: &'static str,
    /// What it shows.
    pub title: String,
    /// What else is to be known of it.
    pub note: Option<String>,
    /// How it is drawn.
    pub shape: Shape,
    /// What its values are.
    pub scale: Scale,
    /// What each place is called: in full under the pointer, and short on the
    /// axis.
    pub places: Vec<(String, String)>,
    /// The time of day of each place in seconds, where the places are moments
    /// of a day or two: the axis then names round hours.
    pub clock: Vec<i64>,
    /// What the places are, for the head of its table.
    pub along: String,
    /// The series.
    pub series: Vec<Series>,
    /// The same over the period before, under names that say so and in the
    /// colours of those they go with: drawn as thin lines behind them.
    pub before: Vec<Series>,
    /// From which value on somebody is told: a line across.
    pub limit: Option<f64>,
    /// What pressing each place opens; empty where nothing.
    pub opens: Vec<Act>,
}

impl Plot {
    /// The same values as a table: a row for each place.
    #[must_use]
    pub fn table(&self, lang: Lang) -> Table {
        let mut columns = vec![Column::text(self.along.clone(), 5.0)];
        let all = || self.series.iter().chain(&self.before);
        columns.extend(all().map(|series| Column::number(series.name.clone(), 5.0)));
        let rows = self
            .places
            .iter()
            .enumerate()
            .map(|(at, (name, _))| {
                let mut cells = vec![Cell::ordered(name.clone(), at as f64)];
                cells.extend(all().map(|series| {
                    series.values.get(at).copied().flatten().map_or_else(
                        || Cell::unknown(lang),
                        |value| Cell::number(self.scale.say(lang, value), value),
                    )
                }));
                Row::new(at.to_string(), cells)
            })
            .collect();
        Table {
            id: self.id,
            title: Some(self.title.clone()),
            note: self.note.clone(),
            columns,
            rows,
            per_page: 12,
            of_chart: true,
            ..Table::default()
        }
    }

    /// Whether there is anything to draw. What was before does not count: a
    /// chart of it alone would be taken for one of now.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.series
            .iter()
            .all(|series| series.values.iter().all(Option::is_none))
    }
}

/// A table.
#[derive(Clone, Debug, Default, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each says something of its own, and all go together"
)]
pub struct Table {
    /// Which, among those of the page.
    pub id: &'static str,
    /// What it lists.
    pub title: Option<String>,
    /// What else is to be known of it.
    pub note: Option<String>,
    /// The column that names a row on its own page.
    pub about: usize,
    /// Its columns.
    pub columns: Vec<Column>,
    /// Its rows, in the order they come in until a column is chosen.
    pub rows: Vec<Row>,
    /// How many rows a page of it has.
    pub per_page: usize,
    /// How many there are where the server gave only some.
    pub total: Option<u64>,
    /// Whether the server has more of them.
    pub more: bool,
    /// The search is the server's and not to be made here again.
    pub searched: bool,
    /// What to say where it has no row.
    pub empty: Option<String>,
    /// The column it is sorted by, and whether the least comes first.
    pub sorted: Option<(usize, bool)>,
    /// The page of it shown, from 0.
    pub page: usize,
    /// How many pages it has.
    pub pages: usize,
    /// How many rows were found.
    pub found: usize,
    /// A chart's values, which it goes back to.
    pub of_chart: bool,
    /// It has rows, and the search left none of them.
    pub hidden: bool,
}

/// A column.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Column {
    /// Its head.
    pub name: String,
    /// Numbers stand to the right.
    pub number: bool,
    /// The least it takes, in letters of the page's size.
    pub least: f32,
    /// How much of the room left over it takes.
    pub grow: f32,
    /// Which columns go first where there is no room: the highest. 0 stays.
    pub spare: u8,
}

impl Column {
    /// A column of words.
    pub fn text(name: impl Into<String>, least: f32) -> Self {
        Self {
            name: name.into(),
            least,
            grow: 1.0,
            ..Self::default()
        }
    }

    /// A column of numbers.
    pub fn number(name: impl Into<String>, least: f32) -> Self {
        Self {
            name: name.into(),
            number: true,
            least,
            ..Self::default()
        }
    }

    /// Goes where there is no room for it, the highest first.
    #[must_use]
    pub fn spare(mut self, spare: u8) -> Self {
        self.spare = spare;
        self
    }

    /// In the copy of the table and on a row's own page, never in the table:
    /// what a program reads and a person does not.
    #[must_use]
    pub fn only_copied(mut self) -> Self {
        self.least = f32::INFINITY;
        self.spare = u8::MAX;
        self
    }

    /// Takes so much of the room left over.
    #[must_use]
    pub fn growing(mut self, grow: f32) -> Self {
        self.grow = grow;
        self
    }
}

/// A row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// What it is about, to tell it from the others.
    pub key: String,
    /// A cell for each column.
    pub cells: Vec<Cell>,
    /// What pressing it opens.
    pub opens: Option<Act>,
    /// Buttons behind it.
    pub presses: Vec<Control>,
    /// Where it leads on, on its own page.
    pub leads: Vec<Control>,
    /// Full text for the open row.
    pub detail: Vec<Block>,
    /// The cell already shown in full in the detail, if any.
    pub replaces: Option<usize>,
    /// The page shows this one's alone; pressed again, all of them.
    pub chosen: bool,
}

impl Row {
    /// A row to be read.
    pub fn new(key: impl Into<String>, cells: Vec<Cell>) -> Self {
        Self {
            key: key.into(),
            cells,
            ..Self::default()
        }
    }

    /// One that opens something.
    #[must_use]
    pub fn opening(mut self, act: Act) -> Self {
        self.opens = Some(act);
        self
    }
}

/// By what a cell is sorted.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Key {
    /// Nothing is known: behind all others, whichever way it is sorted.
    #[default]
    Nothing,
    /// By its text.
    Text,
    /// By a number.
    Number(f64),
}

/// A cell.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell {
    /// What it says.
    pub text: String,
    /// A short label in smaller type below the value.
    pub caption: Option<String>,
    /// By what it is sorted.
    pub key: Key,
    /// How it is meant.
    pub tone: Tone,
    /// A bar behind it, from 0 to 1.
    pub bar: Option<f32>,
    /// What it says in a copy, where that is something else.
    pub copied: Option<String>,
    /// What stands beside it once one points at it: the server's own word.
    pub hint: Option<String>,
    /// The card it names, by `CardIndex`: its picture stands before the words
    /// and the whole card beside them once one points at the row.
    pub card: Option<u32>,
}

impl Cell {
    /// Words.
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            key: Key::Text,
            ..Self::default()
        }
    }

    /// A server's address: without the scheme all of them share, which a copy
    /// keeps. One that is not encrypted keeps it to be seen by.
    #[must_use]
    pub fn address(origin: &str) -> Self {
        let short = origin.strip_prefix("https://").unwrap_or(origin);
        Self {
            copied: (short != origin).then(|| origin.to_owned()),
            ..Self::text(short)
        }
    }

    /// Words sorted by a number behind them.
    pub fn ordered(text: impl Into<String>, by: f64) -> Self {
        Self {
            text: text.into(),
            key: Key::Number(by),
            ..Self::default()
        }
    }

    /// A number with its unit.
    pub fn number(text: impl Into<String>, value: f64) -> Self {
        Self::ordered(text, value)
    }

    /// A count: a copy of it has no separators, so a spreadsheet adds it up.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "a count, to be sorted by")]
    pub fn count(lang: Lang, count: u64) -> Self {
        Self {
            text: lang.grouped(count),
            key: Key::Number(count as f64),
            copied: Some(count.to_string()),
            ..Self::default()
        }
    }

    /// Nothing is known.
    #[must_use]
    pub fn unknown(_: Lang) -> Self {
        Self {
            text: "–".into(),
            tone: Tone::Quiet,
            copied: Some(String::new()),
            ..Self::default()
        }
    }

    /// A share with a bar behind it.
    #[must_use]
    pub fn share(lang: Lang, share: Option<f64>) -> Self {
        share.map_or_else(
            || Self::unknown(lang),
            |share| Self {
                bar: Some(share.clamp(0.0, 1.0) as f32),
                ..Self::number(say::percent(lang, share), share)
            },
        )
    }

    /// The change of a number against the period before.
    #[must_use]
    pub fn change(lang: Lang, share: Option<f64>, higher: Higher) -> Self {
        match (share, change(lang, share, higher)) {
            (Some(by), Some(change)) => Self {
                tone: change.tone,
                ..Self::number(change.text, by)
            },
            _ => Self::unknown(lang),
        }
    }

    /// A length of time.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "seconds, to be sorted by")]
    pub fn length(lang: Lang, secs: Option<u64>) -> Self {
        secs.map_or_else(
            || Self::unknown(lang),
            |secs| Self::number(say::duration(lang, secs), secs as f64),
        )
    }

    /// Yes or no, in words.
    #[must_use]
    pub fn yes(lang: Lang, yes: bool) -> Self {
        Self::text(
            if yes {
                Phrase::ActAnswerYes
            } else {
                Phrase::ActAnswerNo
            }
            .text(lang),
        )
    }

    /// Meant so.
    #[must_use]
    pub fn meant(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// With a bar behind it.
    #[must_use]
    pub fn barred(mut self, share: f64) -> Self {
        self.bar = Some(share.clamp(0.0, 1.0) as f32);
        self
    }
}
