//! A change at Central on one page: every field at once, as it is now, and one
//! press for all of them. The object and the operation are fixed when the form
//! is opened; what is typed and chosen stays beside them in [`Filled`].
use std::collections::{BTreeMap, BTreeSet};

use central_api::admin::client::{Ask, Change};
use central_api::ranked::ai::list;
use serde_json::{Value, json};
use zeroize::Zeroizing;

use super::central_orders::AtCentral as Order;
use super::office::Private;
use super::orders::{Asks, Intent, Line};
use super::own::Words;
use super::sheet::{Control, Weight};
use super::{Act, Cx, Desk, Section, Trouble, moments};
use crate::i18n::{Lang, Phrase};
use crate::manage::central::{Id, written};

/// From this many characters on a text is written over several lines.
const LONG: usize = 200;

/// Something a line can become, and what it is called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Offer {
    label: String,
    value: Value,
}

impl Offer {
    pub(super) fn new(label: impl Into<String>, value: impl Into<Value>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }

    pub(super) fn label(&self) -> &str {
        &self.label
    }

    /// Whether it stands for `value`.
    pub(super) fn is(&self, value: &Value) -> bool {
        self.value == *value
    }
}

/// What a line takes, and so what it becomes in the request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// One line for Central, however it was typed.
    Text,
    /// A text that keeps its line breaks.
    Prose,
    /// It is never drawn and never logged.
    Secret,
    /// The name that confirms the order. It is no part of the request.
    Exactly(String),
    Number(u64, u64),
    /// Dollars as they are written, cents in the request.
    Dollars,
    /// The reader's own time, so many seconds east of UTC.
    Moment(i32),
    /// A UTC day.
    Day,
    /// Hex digits.
    Tag,
    Id,
    Country,
    /// Separated by commas.
    List,
    /// The abbreviations of sets, which Central keeps in small letters.
    Sets,
    /// One in each line.
    Lines,
    /// A deck list, as it is pasted.
    Cards,
    One(Vec<Offer>),
    Many(Vec<Offer>),
    /// The colours, in their order, as one word.
    Letters(Vec<Offer>),
    /// The sum of what is chosen.
    Bits(Vec<Offer>),
}

impl Kind {
    fn offers(&self) -> Option<&[Offer]> {
        match self {
            Self::One(offers) | Self::Many(offers) | Self::Letters(offers) | Self::Bits(offers) => {
                Some(offers)
            }
            _ => None,
        }
    }

    /// What an empty line is in the request.
    fn empty(&self) -> Value {
        match self {
            Self::List | Self::Sets | Self::Lines | Self::Cards | Self::Many(_) => json!([]),
            Self::Bits(_) => json!(0),
            _ => Value::Null,
        }
    }

    fn separated(text: &str, by: char) -> Vec<String> {
        let mut seen = BTreeSet::new();
        text.split(by)
            .map(str::trim)
            .filter(|entry| !entry.is_empty() && seen.insert(entry.to_lowercase()))
            .map(str::to_owned)
            .collect()
    }

    /// What `text` is in the request; none where it is nothing this takes.
    fn read(&self, text: &str) -> Option<Value> {
        Some(match self {
            Self::Text => text
                .split('\n')
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(" ")
                .into(),
            Self::Prose | Self::Secret => Value::from(text),
            Self::Exactly(name) => (text == name).then_some(Value::Null)?,
            Self::Number(from, to) => {
                let number: u64 = text.parse().ok()?;
                (*from..=*to).contains(&number).then_some(number)?.into()
            }
            Self::Dollars => cents(text)?.into(),
            Self::Moment(offset) => {
                let at = moments::seconds(&format!("{}:00Z", text.replace(' ', "T")))?;
                (at - i64::from(*offset)).into()
            }
            Self::Day => {
                central_api::profile::parse_iso_date(text).ok()?;
                text.into()
            }
            Self::Tag => u32::from_str_radix(text.trim_start_matches('#'), 16)
                .ok()
                .filter(|tag| central_api::profile::valid_tag(*tag))?
                .into(),
            Self::Id => json!(uuid::Uuid::parse_str(text).ok()?.into_bytes()),
            Self::Country => {
                let code = text.to_ascii_uppercase();
                (code.len() == 2 && code.bytes().all(|c| c.is_ascii_uppercase()))
                    .then_some(code)?
                    .into()
            }
            Self::List => Self::separated(text, ',').into(),
            Self::Sets => Self::separated(&text.to_lowercase(), ',').into(),
            Self::Lines => Self::separated(text, '\n').into(),
            Self::Cards => json!(list::parse(text).ok()?.cards),
            Self::One(_) | Self::Many(_) | Self::Letters(_) | Self::Bits(_) => return None,
        })
    }

    /// A value of the request as one types it.
    fn shown(&self, value: &Value) -> String {
        let joined = |with: &str| {
            let entries: Vec<&str> = value
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            entries.join(with)
        };
        match self {
            _ if value.is_null() => String::new(),
            Self::Exactly(_) | Self::Secret => String::new(),
            Self::Dollars => value
                .as_u64()
                .map_or_else(String::new, |c| format!("{}.{:02}", c / 100, c % 100)),
            Self::Moment(offset) => value
                .as_i64()
                .and_then(|at| moments::written(at + i64::from(*offset)))
                .and_then(|at| Some(at.get(..16)?.replace('T', " ")))
                .unwrap_or_default(),
            Self::Tag => value
                .as_u64()
                .and_then(|tag| tag.try_into().ok())
                .map_or_else(String::new, central_api::profile::tag_text)
                .trim_start_matches('#')
                .to_owned(),
            Self::Id => serde_json::from_value::<Id>(value.clone()).map_or_default(written),
            Self::List | Self::Sets => joined(", "),
            Self::Lines => joined("\n"),
            Self::Cards => serde_json::from_value::<Vec<list::DeckCard>>(value.clone())
                .map_or_default(|cards| list::write(&cards)),
            _ => value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned),
        }
    }

    /// Which of the offers `value` is.
    fn marked(&self, value: &Value) -> BTreeSet<usize> {
        let of = |is: &dyn Fn(&Value) -> bool| {
            self.offers()
                .unwrap_or_default()
                .iter()
                .enumerate()
                .filter(|(_, offer)| is(&offer.value))
                .map(|(at, _)| at)
                .collect()
        };
        match self {
            Self::One(_) => of(&|offer| offer == value),
            Self::Many(_) => of(&|offer| value.as_array().is_some_and(|all| all.contains(offer))),
            Self::Letters(_) => of(&|offer| {
                offer
                    .as_str()
                    .zip(value.as_str())
                    .is_some_and(|(letter, word)| word.contains(letter))
            }),
            Self::Bits(_) => of(&|offer| {
                offer
                    .as_u64()
                    .zip(value.as_u64())
                    .is_some_and(|(bit, all)| all & bit != 0)
            }),
            _ => BTreeSet::new(),
        }
    }

    /// What is chosen, in the request.
    fn chosen(&self, marks: &BTreeSet<usize>) -> Option<Value> {
        let offers = self.offers()?;
        let mut of = marks.iter().filter_map(|at| offers.get(*at));
        if marks.is_empty() {
            return None;
        }
        Some(match self {
            Self::One(_) => of.next()?.value.clone(),
            Self::Many(_) => of.map(|offer| offer.value.clone()).collect(),
            Self::Letters(_) => of
                .filter_map(|offer| offer.value.as_str())
                .collect::<String>()
                .into(),
            Self::Bits(_) => of
                .filter_map(|offer| offer.value.as_u64())
                .sum::<u64>()
                .into(),
            _ => return None,
        })
    }
}

/// `12`, `12.5` and `12,50` in cents.
fn cents(text: &str) -> Option<u64> {
    let text = text.trim_start_matches('$').trim();
    let (whole, part) = text.split_once(['.', ',']).unwrap_or((text, ""));
    let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
    if part.len() > 2 || !digits(part) || !digits(whole) {
        return None;
    }
    let part: u64 = format!("{part:0<2}").parse().ok()?;
    whole
        .parse::<u64>()
        .ok()?
        .checked_mul(100)?
        .checked_add(part)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    path: String,
    label: Phrase,
    kind: Kind,
    most: usize,
    hint: Option<Phrase>,
    optional: bool,
    /// What the line can be filled with at a press.
    offers: Vec<Offer>,
}

/// What a request must still become before it is one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Turn {
    #[default]
    No,
    /// A model that may change no card changes no deck: there are no rules.
    NoRules,
}

/// The fields of one order, and what it is carried out on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Form {
    pub(super) title: Phrase,
    target: String,
    pub(super) body: Private,
    entries: Vec<Entry>,
    notes: Vec<Phrase>,
    danger: bool,
    go: Option<Phrase>,
    name: Option<String>,
    filter: Option<&'static str>,
    /// Nothing is asked before it goes out.
    pub(super) at_once: bool,
    turn: Turn,
}

/// What was typed and chosen in each line of a form.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Filled {
    lines: Vec<(Zeroizing<String>, BTreeSet<usize>)>,
    wrong: Option<usize>,
    /// How often each line was filled at a press.
    set: BTreeMap<usize, u32>,
}

impl std::fmt::Debug for Filled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Filled")
    }
}

impl Filled {
    /// What stands in a line.
    pub(super) fn text(&self, line: usize) -> &str {
        self.lines.get(line).map_or("", |(text, _)| text)
    }

    pub(super) fn write(&mut self, line: usize, text: &str) {
        if let Some((into, _)) = self.lines.get_mut(line)
            && into.as_str() != text
        {
            *into = Zeroizing::new(text.to_owned());
        }
    }
}

impl Form {
    pub(super) fn new(title: Phrase, target: impl Into<String>, body: Value) -> Self {
        Self {
            title,
            target: target.into(),
            body: Private(body),
            entries: Vec::new(),
            notes: Vec::new(),
            danger: false,
            go: None,
            name: None,
            filter: None,
            at_once: false,
            turn: Turn::No,
        }
    }

    /// It asks or narrows something down instead of changing it.
    pub(super) fn filter(mut self, name: &'static str) -> Self {
        self.filter = Some(name);
        self
    }

    /// It is done only once `name` was typed as well.
    pub(super) fn require(mut self, name: impl Into<String>) -> Self {
        let name = name.into();
        self.danger = true;
        self.field("", Phrase::DeskSure, Kind::Exactly(name), 256)
    }

    /// What it costs, above the fields.
    pub(super) fn warn(mut self, warning: Phrase) -> Self {
        self.danger = true;
        self.note(warning)
    }

    pub(super) fn note(mut self, note: Phrase) -> Self {
        self.notes.push(note);
        self
    }

    /// It takes something away.
    /// It asks nothing, and the next press takes it back.
    pub(super) const fn at_once(mut self) -> Self {
        self.at_once = true;
        self
    }

    pub(super) const fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// What the button that does it says.
    pub(super) const fn go(mut self, go: Phrase) -> Self {
        self.go = Some(go);
        self
    }

    /// What the button that opens it says, where that is not the title.
    pub(super) fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub(super) const fn without_rules(mut self) -> Self {
        self.turn = Turn::NoRules;
        self
    }

    pub(super) fn field(
        mut self,
        path: impl Into<String>,
        label: Phrase,
        kind: Kind,
        most: usize,
    ) -> Self {
        self.entries.push(Entry {
            path: path.into(),
            label,
            kind,
            most,
            hint: None,
            optional: false,
            offers: Vec::new(),
        });
        self
    }

    /// One of `offers`.
    pub(super) fn one(self, path: impl Into<String>, label: Phrase, offers: Vec<Offer>) -> Self {
        self.field(path, label, Kind::One(offers), 0)
    }

    /// Any of `offers`.
    pub(super) fn many(self, path: impl Into<String>, label: Phrase, offers: Vec<Offer>) -> Self {
        self.field(path, label, Kind::Many(offers), 0)
    }

    /// Yes or no.
    pub(super) fn switch(self, path: impl Into<String>, label: Phrase, cx: &Cx<'_>) -> Self {
        let offers = [(Phrase::ActAnswerYes, true), (Phrase::ActAnswerNo, false)]
            .map(|(name, on)| Offer::new(cx.text(name), on))
            .into();
        self.one(path, label, offers)
    }

    pub(super) fn number(self, path: impl Into<String>, label: Phrase, from: u64, to: u64) -> Self {
        let most = to.to_string().len();
        self.field(path, label, Kind::Number(from, to), most)
    }

    fn last(mut self, change: impl FnOnce(&mut Entry)) -> Self {
        if let Some(entry) = self.entries.last_mut() {
            change(entry);
        }
        self
    }

    /// What the last line wants, under it.
    pub(super) fn hint(self, hint: Phrase) -> Self {
        self.last(|entry| entry.hint = Some(hint))
    }

    /// The last line may stay empty.
    pub(super) fn optional(self) -> Self {
        self.last(|entry| entry.optional = true)
    }

    /// What the last line can be filled with at a press.
    pub(super) fn offering(self, offers: Vec<Offer>) -> Self {
        self.last(|entry| entry.offers = offers)
    }

    const fn weight(&self) -> Weight {
        if self.danger {
            Weight::Danger
        } else {
            Weight::Plain
        }
    }

    pub(super) fn button(self, cx: &Cx<'_>) -> Control {
        let weight = self.weight();
        let name = self.name.clone().unwrap_or_else(|| cx.text(self.title));
        Control::press(
            name,
            Act::Ask(Intent::AtCentral(Order::Form(Box::new(self)))),
        )
        .weighing(weight)
    }

    /// Every line as the request has it now.
    pub(super) fn filled(&self) -> Filled {
        let lines = self.entries.iter().map(|entry| {
            let now = self.body.0.pointer(&entry.path).unwrap_or(&Value::Null);
            if entry.kind.offers().is_some() {
                (Zeroizing::default(), entry.kind.marked(now))
            } else if entry.path.is_empty() {
                Default::default()
            } else {
                (Zeroizing::new(entry.kind.shown(now)), BTreeSet::new())
            }
        });
        Filled {
            lines: lines.collect(),
            ..Filled::default()
        }
    }

    /// The most characters of a line; none where nothing is typed.
    pub(super) fn most(&self, line: usize) -> usize {
        self.entries.get(line).map_or(0, |entry| entry.most)
    }

    /// Whether a line may have line breaks.
    pub(super) fn long(&self, line: usize) -> bool {
        self.entries.get(line).is_some_and(Entry::long)
    }

    pub(super) fn target(&self) -> Option<String> {
        (!self.target.is_empty()).then(|| self.target.clone())
    }

    pub(super) fn words(&self, lang: Lang) -> Words {
        let go = self.go.unwrap_or(match self.entries.last() {
            _ if self.danger => self.title,
            Some(_) if self.filter.is_some() => Phrase::SheetApply,
            Some(_) => Phrase::BuildSave,
            None => self.title,
        });
        let weight = if self.danger {
            Weight::Danger
        } else {
            Weight::First
        };
        let notes = self.notes.iter().map(|note| note.text(lang).to_owned());
        (self.title.text(lang).into(), notes.collect(), go, weight)
    }

    pub(super) fn lines(&self, filled: &Filled, lang: Lang) -> Vec<Line> {
        self.entries
            .iter()
            .zip(&filled.lines)
            .enumerate()
            .map(|(at, (entry, (_, marks)))| {
                let names = |offers: &[Offer]| -> Vec<(String, bool)> {
                    offers
                        .iter()
                        .enumerate()
                        .map(|(n, offer)| (offer.label.clone(), marks.contains(&n)))
                        .collect()
                };
                let asks = match &entry.kind {
                    Kind::One(offers) => Asks::Chosen {
                        options: names(offers),
                        many: false,
                    },
                    Kind::Many(offers) | Kind::Letters(offers) | Kind::Bits(offers) => {
                        Asks::Chosen {
                            options: names(offers),
                            many: true,
                        }
                    }
                    kind => Asks::Written {
                        most: entry.most,
                        long: entry.long(),
                        short: kind.short(),
                        secret: *kind == Kind::Secret,
                        offers: entry.offers.iter().map(|o| o.label.clone()).collect(),
                        set: filled.set.get(&at).copied().unwrap_or_default(),
                    },
                };
                Line {
                    label: match &entry.kind {
                        Kind::Exactly(name) => entry.label.fill(lang, &[name]),
                        _ => entry.label.text(lang).to_owned(),
                    },
                    hint: entry.hint(lang),
                    asks,
                    wrong: filled.wrong == Some(at),
                }
            })
            .collect()
    }

    /// Marks, unmarks or fills in what a line offers.
    pub(super) fn choose(&self, filled: &mut Filled, line: usize, option: usize) {
        let (Some(entry), Some((text, marks))) =
            (self.entries.get(line), filled.lines.get_mut(line))
        else {
            return;
        };
        match &entry.kind {
            Kind::One(offers) if option < offers.len() => {
                let had = marks.contains(&option);
                marks.clear();
                if !(had && entry.optional) {
                    marks.insert(option);
                }
            }
            Kind::Many(offers) | Kind::Letters(offers) | Kind::Bits(offers)
                if option < offers.len() =>
            {
                if !marks.remove(&option) {
                    marks.insert(option);
                }
            }
            kind => {
                let Some(offer) = entry.offers.get(option) else {
                    return;
                };
                *text = Zeroizing::new(kind.shown(&offer.value));
                *filled.set.entry(line).or_default() += 1;
            }
        }
        if filled.wrong == Some(line) {
            filled.wrong = None;
        }
    }

    /// The first line that still wants something, or another name than the one
    /// that stands in it.
    pub(super) fn missing(&self, filled: &Filled) -> Option<usize> {
        self.entries
            .iter()
            .zip(&filled.lines)
            .position(|(entry, (text, marks))| match &entry.kind {
                Kind::Exactly(name) => text.as_str() != name,
                _ if entry.optional => false,
                kind if kind.offers().is_some() => marks.is_empty(),
                _ => text.trim().is_empty(),
            })
    }

    /// The request with what was filled in; otherwise the line that is none
    /// of what it takes, or none where only the whole is not.
    fn made(&self, filled: &Filled) -> Result<Value, Option<usize>> {
        let mut body = self.body.0.clone();
        for (at, (entry, (text, marks))) in self.entries.iter().zip(&filled.lines).enumerate() {
            let value = entry.value(text, marks).ok_or(Some(at))?;
            if !entry.path.is_empty() {
                *body.pointer_mut(&entry.path).ok_or(Some(at))? = value;
            }
        }
        if self.turn == Turn::NoRules
            && let Some(rules) = body.pointer_mut("/request/rules")
            && rules["after_loss"] == 0
            && rules["after_drop"] == 0
        {
            *rules = Value::Null;
        }
        let whole = match self.filter {
            None => serde_json::from_value::<Change>(body.clone()).is_ok_and(|c| c.valid()),
            Some("ai" | "draft") => {
                serde_json::from_value::<Ask>(body.clone()).is_ok_and(|ask| ask.valid())
            }
            Some(_) => true,
        };
        whole.then_some(body).ok_or(None)
    }

    pub(super) fn change(&self, filled: &Filled) -> Option<Change> {
        if self.filter.is_some() {
            return None;
        }
        serde_json::from_value(self.made(filled).ok()?).ok()
    }
}

impl Entry {
    fn long(&self) -> bool {
        matches!(self.kind, Kind::Lines | Kind::Cards | Kind::Prose)
            || (self.kind == Kind::Text && self.most >= LONG)
    }

    fn hint(&self, lang: Lang) -> Option<String> {
        let words = self.hint.map(|hint| hint.text(lang).to_owned());
        let Kind::Number(from, to) = self.kind else {
            return words;
        };
        let range = format!("{}–{}", lang.grouped(from), lang.grouped(to));
        Some(words.map_or_else(|| range.clone(), |words| format!("{range}. {words}")))
    }

    fn value(&self, text: &str, marks: &BTreeSet<usize>) -> Option<Value> {
        if self.kind.offers().is_some() {
            return self
                .kind
                .chosen(marks)
                .or_else(|| self.optional.then(|| self.kind.empty()));
        }
        // The name that confirms is compared as it was typed.
        let text = match self.kind {
            Kind::Exactly(_) => text,
            _ => text.trim(),
        };
        if text.is_empty() {
            return self.optional.then(|| self.kind.empty());
        }
        if text.chars().count() > self.most || (text.contains('\n') && !self.long()) {
            return None;
        }
        self.kind.read(text)
    }
}

impl Kind {
    /// Whether two of them fit beside each other.
    const fn short(&self) -> bool {
        matches!(
            self,
            Self::Number(..)
                | Self::Dollars
                | Self::Moment(_)
                | Self::Day
                | Self::Tag
                | Self::Country
        )
    }
}

impl Desk {
    /// What is typed into a line of the form that stands.
    pub fn write(&mut self, line: usize, text: &str) {
        if let Some(asked) = self.asked.as_mut().filter(|asked| !asked.sent) {
            asked.filled.write(line, text);
        }
    }

    /// Takes a form at its word. True where that was all: a line is wrong, or
    /// it only asked or narrowed something down.
    pub(super) fn hand_in(&mut self) -> bool {
        let Some(asked) = self.asked.as_mut().filter(|a| !a.sent) else {
            return false;
        };
        let Intent::AtCentral(Order::Form(form)) = &asked.intent else {
            return false;
        };
        let body = match form.made(&asked.filled) {
            Ok(body) => Private(body),
            Err(wrong) => {
                asked.filled.wrong = wrong;
                asked.trouble = Some(Trouble::Invalid);
                return true;
            }
        };
        asked.filled.wrong = None;
        match form.filter {
            Some("draft") => {
                self.office.draft = body;
                self.office.outcome = None;
            }
            Some("ai") => self.office.inquiry = body,
            Some("people") => {
                self.office.people = body;
                self.parts.insert(Section::Accounts, 0);
                self.first_page("central-accounts");
            }
            Some("reports") => {
                self.office.reports = body;
                self.parts.insert(Section::Reports, 0);
                self.first_page("reports");
            }
            _ => return false,
        }
        self.asked = None;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offers() -> Vec<Offer> {
        ["W", "U", "B"].map(|c| Offer::new(c, c)).into()
    }

    #[test]
    fn a_value_is_shown_as_it_is_read() {
        for (kind, value, text) in [
            (Kind::Number(1, 128), json!(12), "12"),
            (Kind::Dollars, json!(1250), "12.50"),
            (
                Kind::Moment(3_600),
                json!(1_798_120_800),
                "2026-12-24 15:00",
            ),
            (Kind::Day, json!("2027-01-31"), "2027-01-31"),
            (Kind::Tag, json!(0x1a2b), "1a2b"),
            (Kind::Country, json!("DE"), "DE"),
            (Kind::List, json!(["mobile", "ui"]), "mobile, ui"),
            (
                Kind::Lines,
                json!(["Sol Ring", "Island"]),
                "Sol Ring\nIsland",
            ),
            (
                Kind::Prose,
                json!("Wait.\nThen strike."),
                "Wait.\nThen strike.",
            ),
        ] {
            assert_eq!(kind.shown(&value), text, "{kind:?}");
            assert_eq!(kind.read(text), Some(value), "{kind:?}");
        }
        assert_eq!(Kind::Dollars.read("7,5"), Some(json!(750)));
        assert_eq!(Kind::Text.read("Two \n lines"), Some(json!("Two lines")));
        for (kind, wrong) in [
            (Kind::Number(1, 128), "129"),
            (Kind::Dollars, "1.234"),
            (Kind::Day, "2027-02-31"),
            (Kind::Moment(0), "tomorrow"),
            (Kind::Country, "D1"),
            (Kind::Id, "Dov"),
            (Kind::Exactly("Dov".into()), "dov"),
        ] {
            assert_eq!(kind.read(wrong), None, "{kind:?}");
        }
        assert_eq!(
            Kind::Sets.read("M11, dmu, m11"),
            Some(json!(["m11", "dmu"]))
        );
    }

    #[test]
    fn choices_become_one_value_several_a_word_or_a_sum() {
        let bits = [1, 2, 4].map(|b| Offer::new(b.to_string(), b)).into();
        for (kind, value, marks) in [
            (Kind::One(offers()), json!("U"), vec![1]),
            (Kind::Many(offers()), json!(["W", "B"]), vec![0, 2]),
            (Kind::Letters(offers()), json!("WB"), vec![0, 2]),
            (Kind::Bits(bits), json!(5), vec![0, 2]),
        ] {
            let marks: BTreeSet<usize> = marks.into_iter().collect();
            assert_eq!(kind.marked(&value), marks);
            assert_eq!(kind.chosen(&marks), Some(value));
        }
    }

    #[test]
    fn a_form_says_which_line_is_wrong_and_keeps_secrets_out_of_diagnostics() {
        let form = Form::new(
            Phrase::CentralBegin,
            "",
            json!({"change":"bar_ranked","account":[1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],"days":7,"reason":null}),
        )
        .number("/days", Phrase::CentralDays, 1, 365)
        .field("/reason", Phrase::ManageBanReason, Kind::Text, 100);
        let mut filled = form.filled();
        assert_eq!(filled.text(0), "7");
        assert!(form.missing(&filled).is_some());
        filled.write(1, "Left four matches.");
        assert!(form.missing(&filled).is_none() && form.change(&filled).is_some());
        filled.write(0, "400");
        assert_eq!(form.made(&filled), Err(Some(0)));
        assert_eq!(format!("{filled:?}"), "Filled");
    }

    #[test]
    fn only_an_optional_choice_can_be_taken_back() {
        let form = |optional: bool| {
            let form =
                Form::new(Phrase::Edit, "", json!({"a":"W"})).one("/a", Phrase::Language, offers());
            if optional { form.optional() } else { form }
        };
        for optional in [true, false] {
            let form = form(optional);
            let mut filled = form.filled();
            form.choose(&mut filled, 0, 0);
            assert_eq!(filled.lines[0].1.is_empty(), optional);
            form.choose(&mut filled, 0, 2);
            assert_eq!(filled.lines[0].1, BTreeSet::from([2]));
        }
    }
}
