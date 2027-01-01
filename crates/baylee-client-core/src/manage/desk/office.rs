//! Native Central reads and the review step shared by its pages.
use super::central_orders::AtCentral as Order;
use super::orders::{Intent, Typed};
use super::sheet::{Block, Control, Weight};
use super::{
    Act, Answered, AtCentral, Clock, Cx, Desk, Effect, Lang, Phrase, State, Tone, Trouble,
};
use central_api::admin::client::{Ask, Change};
use serde_json::Value;
use zeroize::Zeroizing;

/// Private wire data must stay out of diagnostics.
#[derive(Clone, PartialEq, Eq)]
pub struct Private(pub(super) Value);

impl std::fmt::Debug for Private {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Private")
    }
}

/// The contract's Ask does not implement Clone or Eq. Keep its exact wire
/// representation as the cache key, including the filter and cursor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    request: Private,
    expected: &'static str,
}

impl Read {
    pub(super) fn draft(&self) -> bool {
        self.expected == "ai_drafts"
            && matches!(
                self.request.0["request"]["step"].as_str(),
                Some("ask" | "cancel")
            )
    }
    pub(super) fn poll(&self) -> bool {
        self.expected == "ai_drafts" && self.request.0["request"]["step"] == "poll"
    }
    pub(super) fn ask(&self) -> Option<Ask> {
        let ask: Ask = serde_json::from_value(self.request.0.clone()).ok()?;
        (!matches!(ask, Ask::Permit { .. } | Ask::Carry { .. })).then_some(ask)
    }

    pub(super) fn answer(&self, value: Value) -> Result<Answered, Trouble> {
        if value["answer"] != self.expected {
            return Err(Trouble::Missing);
        }
        Ok(Answered::Read(Private(value)))
    }

    pub(crate) fn sample(&self) -> Result<Answered, Trouble> {
        self.answer(samples::reply(self.ask().ok_or(Trouble::Unfit)?)?)
    }
}

mod samples;
#[cfg(test)]
mod tests;

impl<'a> Cx<'a> {
    pub(super) fn read(&self, ask: Ask, expected: &'static str) -> Result<&'a Value, State> {
        let question = AtCentral::Read(Read {
            request: Private(serde_json::to_value(ask).unwrap_or_default()),
            expected,
        });
        match self.at_central(question)? {
            Answered::Read(value) => Ok(&value.0),
            _ => Err(State::Refused(self.text(Phrase::ManageNotThereYet), false)),
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Office {
    pub(super) inquiry: Private,
    pub(super) draft: Private,
    pub(super) outcome: Option<Result<Private, Trouble>>,
    pub(super) reports: Private,
    pub(super) selection: std::collections::BTreeSet<crate::manage::central::Id>,
    pub(super) panel: u8,
    pub(super) people: Private,
    receipt: Option<(Zeroizing<String>, String)>,
}

impl Default for Private {
    fn default() -> Self {
        Self(Value::Null)
    }
}

impl std::fmt::Debug for Office {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Office")
    }
}

impl Office {
    pub(super) fn clear_receipt(&mut self) {
        self.receipt = None;
    }

    pub(super) fn copy(&self) -> Vec<Effect> {
        self.receipt
            .iter()
            .map(|(value, _)| Effect::Copy(value.to_string()))
            .collect()
    }

    pub(super) fn show(&self, blocks: &mut Vec<Block>, lang: Lang) {
        if let Some((value, until)) = &self.receipt {
            *blocks = vec![
                Block::Words {
                    label: Phrase::CentralOnce.text(lang).into(),
                    text: value.to_string(),
                },
                Block::Note(
                    format!("{} · {until}", Phrase::ManageEndsAt.text(lang)),
                    Tone::Quiet,
                ),
                Block::Controls(vec![
                    Control::press(Phrase::PlaceCopy.text(lang), Act::CopyReceipt),
                    Control::press(Phrase::ManageRunDone.text(lang), Act::DismissReceipt),
                ]),
            ];
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Text,
    Secret,
    Json,
    Moment,
    Flag,
    Tag,
    Number,
    Issue,
    Labels,
    Id,
    Ids,
    Days,
    Optional,
    Date,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    path: &'static str,
    label: Phrase,
    kind: Kind,
    max: usize,
}

/// Fields are filled one at a time. Only the review can yield a change.
/// The object and operation are fixed when the row is opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Form {
    title: Phrase,
    target: String,
    body: Private,
    fields: Vec<Entry>,
    at: usize,
    review: Vec<String>,
    require: Option<String>,
    warning: Option<Phrase>,
    filter: Option<&'static str>,
}

impl Form {
    pub(super) fn multiline(&self) -> bool {
        self.fields.get(self.at).is_some_and(|e| {
            e.kind == Kind::Json || (matches!(e.kind, Kind::Text | Kind::Optional) && e.max >= 1000)
        })
    }

    pub(super) fn secret(&self) -> bool {
        self.fields
            .get(self.at)
            .is_some_and(|e| e.kind == Kind::Secret)
    }

    pub(super) fn new(title: Phrase, target: impl Into<String>, body: Value) -> Self {
        Self {
            title,
            target: target.into(),
            body: Private(body),
            fields: vec![],
            at: 0,
            review: vec![],
            require: None,
            warning: None,
            filter: None,
        }
    }

    pub(super) fn filter(mut self, name: &'static str) -> Self {
        self.filter = Some(name);
        self
    }

    pub(super) fn require(mut self, name: impl Into<String>) -> Self {
        self.require = Some(name.into());
        self
    }

    pub(super) fn warn(mut self, warning: Phrase) -> Self {
        self.warning = Some(warning);
        self
    }

    pub(super) fn field(
        mut self,
        path: &'static str,
        label: Phrase,
        kind: Kind,
        max: usize,
    ) -> Self {
        self.fields.push(Entry {
            path,
            label,
            kind,
            max,
        });
        self
    }

    pub(super) fn button(self, cx: &Cx<'_>) -> Control {
        let weight = if self.require.is_some() || self.warning.is_some() {
            Weight::Danger
        } else {
            Weight::Plain
        };
        Control::press(
            cx.text(self.title),
            Act::Ask(Intent::AtCentral(Order::Form(Box::new(self)))),
        )
        .weighing(weight)
    }

    pub(super) const fn most(&self) -> usize {
        if self.at < self.fields.len() {
            self.fields.as_slice()[self.at].max
        } else if self.require.is_some() {
            256
        } else {
            0
        }
    }

    pub(super) fn typed(&self, lang: Lang) -> Option<Typed> {
        let label = if let Some(entry) = self.fields.get(self.at) {
            entry.label.text(lang).to_owned()
        } else {
            self.require.as_ref()?;
            Phrase::CentralType.text(lang).to_owned()
        };
        Some(Typed {
            label,
            most: self.most(),
        })
    }

    pub(super) fn words(&self, lang: Lang) -> super::own::Words {
        let mut lines = vec![self.target.clone()];
        lines.extend(self.warning.map(|p| p.text(lang).to_owned()));
        lines.extend(self.review.iter().cloned());
        if let Some(entry) = self.fields.get(self.at) {
            let current = self.body.0.pointer(entry.path);
            if let Some(now) = current.filter(|v| !v.is_null()) {
                lines.push(format!(
                    "{} · {}",
                    entry.label.text(lang),
                    now.as_str().map_or_else(|| now.to_string(), str::to_owned)
                ));
            }
            if matches!(
                entry.kind,
                Kind::Optional | Kind::Date | Kind::Id | Kind::Issue
            ) {
                lines.push(Phrase::CentralSkip.text(lang).into());
            }
            if entry.kind == Kind::Moment {
                lines.push("YYYY-MM-DD HH:MM UTC".into());
            }
            if entry.kind == Kind::Flag {
                lines.push(format!(
                    "1 · {}   0 · {}",
                    Phrase::ActAnswerYes.text(lang),
                    Phrase::ActAnswerNo.text(lang)
                ));
            }
            if entry.kind == Kind::Json {
                lines.push("JSON".into());
            }
            return (
                self.title.text(lang).into(),
                lines,
                Phrase::Continue,
                Weight::First,
            );
        }
        if let Some(name) = &self.require {
            lines.push(name.clone());
        }
        let weight = if self.require.is_some() || self.warning.is_some() {
            Weight::Danger
        } else {
            Weight::First
        };
        (self.title.text(lang).into(), lines, self.title, weight)
    }

    fn fill(&mut self, text: &str, lang: Lang) -> Option<()> {
        let entry = self.fields.get(self.at)?;
        let text = text.trim();
        if text.is_empty() || text.chars().count() > entry.max {
            return None;
        }
        let value = match entry.kind {
            Kind::Optional | Kind::Date | Kind::Id | Kind::Issue if text == "-" => Value::Null,
            Kind::Text | Kind::Secret | Kind::Optional => Value::from(text),
            Kind::Json => serde_json::from_str(text).ok()?,
            Kind::Flag => Value::Bool(match text {
                "1" => true,
                "0" => false,
                _ => return None,
            }),
            Kind::Moment => Value::from(super::moments::seconds(&format!(
                "{}:00Z",
                text.replace(' ', "T")
            ))?),
            Kind::Tag => Value::from(u32::from_str_radix(text.trim_start_matches('#'), 16).ok()?),
            Kind::Number => Value::from(text.parse::<u64>().ok()?),
            Kind::Issue => Value::from(text.parse::<u32>().ok()?),
            Kind::Labels => Value::Array(
                text.split(',')
                    .map(str::trim)
                    .filter(|s| *s != "-")
                    .map(Value::from)
                    .collect(),
            ),
            Kind::Id => serde_json::json!(uuid::Uuid::parse_str(text).ok()?.into_bytes()),
            Kind::Ids => Value::Array(
                text.split(',')
                    .map(|s| {
                        Some(serde_json::json!(
                            uuid::Uuid::parse_str(s.trim()).ok()?.into_bytes()
                        ))
                    })
                    .collect::<Option<_>>()?,
            ),
            Kind::Days => {
                let days = text.parse::<u16>().ok()?;
                if !(1..=400).contains(&days) {
                    return None;
                }
                Value::from(days)
            }
            Kind::Date => {
                central_api::profile::parse_iso_date(text).ok()?;
                Value::from(text)
            }
        };
        let mut body = self.body.0.clone();
        *body.pointer_mut(entry.path)? = value;
        if self.filter == Some("people") {
            let valid = match entry.path {
                "/country" => text.len() == 2 && text.bytes().all(|c| c.is_ascii_uppercase()),
                "/language" => central_api::about::language(text),
                "/source" => central_api::about::SOURCES.contains(&text),
                "/registered_by" => matches!(text, "website" | "unknown"),
                _ => true,
            };
            if !valid {
                return None;
            }
        }
        if self.at + 1 == self.fields.len() {
            match self.filter {
                None => {
                    let change: Change = serde_json::from_value(body.clone()).ok()?;
                    if !change.valid() {
                        return None;
                    }
                }
                Some("ai" | "draft") => {
                    let ask: Ask = serde_json::from_value(body.clone()).ok()?;
                    if !ask.valid() {
                        return None;
                    }
                }
                _ => {}
            }
        }
        self.body = Private(body);
        self.review.push(if entry.kind == Kind::Secret {
            Phrase::CentralSecret.text(lang).into()
        } else {
            format!("{} · {text}", entry.label.text(lang))
        });
        self.at += 1;
        Some(())
    }

    pub(super) fn change(&self, text: &str) -> Option<Change> {
        if self.at != self.fields.len()
            || self.filter.is_some()
            || self
                .require
                .as_deref()
                .is_some_and(|required| text != required)
        {
            return None;
        }
        let change: Change = serde_json::from_value(self.body.0.clone()).ok()?;
        change.valid().then_some(change)
    }
}

impl Desk {
    pub(super) fn advance(&mut self, text: &str, lang: Lang) -> bool {
        let Some(asked) = self.asked.as_mut().filter(|a| !a.sent) else {
            return false;
        };
        let Intent::AtCentral(Order::Form(form)) = &mut asked.intent else {
            return false;
        };
        if form.at < form.fields.len() {
            asked.trouble = form.fill(text, lang).is_none().then_some(Trouble::Invalid);
            return true;
        }
        if form.filter == Some("draft") {
            self.office.draft = form.body.clone();
            self.office.outcome = None;
            self.asked = None;
            return true;
        }
        if form.filter == Some("ai") {
            self.office.inquiry = form.body.clone();
            self.asked = None;
            return true;
        }
        if form.filter == Some("people") {
            self.office.people = form.body.clone();
            self.parts.insert(super::Section::Accounts, 0);
            self.first_page("central-accounts");
            self.asked = None;
            return true;
        }
        if form.filter == Some("reports") {
            self.office.reports = form.body.clone();
            self.parts.insert(super::Section::Reports, 0);
            self.first_page("reports");
            self.asked = None;
            return true;
        }
        if form.change(text).is_none() {
            asked.trouble = Some(Trouble::Invalid);
            return true;
        }
        false
    }

    /// The carry reply never passes through the cache of page reads.
    pub fn received(&mut self, mut reply: Value, lang: Lang, clock: Clock, now: f64) {
        let Some(order) = self.ordered.first() else {
            return;
        };
        let visible = self.asked.as_ref() == Some(order);
        let mut message = None;
        let mut receipt = None;
        match reply["answer"].as_str() {
            Some("reset_code") => {
                if let Value::String(code) = reply["code"].take() {
                    receipt = Some(Zeroizing::new(code));
                }
            }
            Some("token_created") => {
                if let Intent::AtCentral(Order::Form(form)) = &order.intent
                    && let Ok(token) =
                        serde_json::from_value::<central_api::Token>(reply["token"].take())
                {
                    receipt = match form.body.0["change"].as_str() {
                        Some("create_report_token") => {
                            Some(central_api::report_tokens::token_text(&token))
                        }
                        Some("create_ai_runner_token") => {
                            Some(central_api::ai_runner::token_text(&token))
                        }
                        _ => None,
                    };
                }
            }
            Some("changed") => message = reply["changed"].as_u64().map(|n| lang.grouped(n)),
            Some("created") => {
                message = serde_json::from_value(reply["id"].take())
                    .ok()
                    .map(crate::manage::central::written);
            }
            Some("ai_player_created") => {
                message = serde_json::from_value(reply["tag"].take())
                    .ok()
                    .map(central_api::profile::tag_text);
            }
            Some("telegram") => {
                if let Some(Value::String(code)) =
                    reply.pointer_mut("/state/issued/0").map(Value::take)
                {
                    receipt = Some(Zeroizing::new(code));
                } else {
                    message = Some(Phrase::ManageRunDone.text(lang).into());
                }
            }
            Some("ai") => {
                message = Some(super::pages::records::value(
                    &super::Cx::new(self, lang, clock),
                    &reply["reply"],
                ));
            }
            _ => {}
        }
        let known = receipt.is_some() || message.is_some();
        self.carried(if known { Ok(()) } else { Err(Trouble::NotNow) }, lang, now);
        if visible {
            if let Some(secret) = receipt {
                self.office.receipt = Some((
                    secret,
                    reply["expires_at"]
                        .as_i64()
                        .map_or_else(|| "—".into(), |at| clock.moment(lang, at)),
                ));
            }
            if let Some(result) = message {
                self.say(
                    format!("{} · {result}", Phrase::ManageRunDone.text(lang)),
                    Tone::Good,
                    now,
                );
            }
        }
    }
}
