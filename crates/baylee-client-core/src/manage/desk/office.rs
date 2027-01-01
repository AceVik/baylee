//! What the pages of Central read, and the answer to a change that is shown
//! once.
use super::central_orders::AtCentral as Order;
use super::orders::Intent;
use super::sheet::{Block, Control};
use super::{
    Act, Answered, AtCentral, Clock, Cx, Desk, Effect, Lang, Phrase, State, Tone, Trouble,
};
use central_api::admin::client::Ask;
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

/// What a change to the AI players brought about, where there is more to say
/// than that it is done.
fn made(reply: &Value, lang: Lang) -> String {
    let count = |key: &str| lang.grouped(reply[key].as_u64().unwrap_or_default());
    match reply["kind"].as_str() {
        Some("created") => reply["tag"]
            .as_u64()
            .and_then(|tag| u32::try_from(tag).ok())
            .map_or_else(String::new, central_api::profile::tag_text),
        Some("filled") => format!(
            "{} {} · {} {}",
            Phrase::ManageSectionAiPlayers.text(lang),
            count("created"),
            Phrase::DeskDecks.text(lang),
            count("decks")
        ),
        Some("gone") => Phrase::ManageNotThereYet.text(lang).into(),
        _ => String::new(),
    }
}

impl Desk {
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
            Some("created") => message = Some(String::new()),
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
            Some("ai") => message = Some(made(&reply["reply"], lang)),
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
                let mut said = Phrase::ManageRunDone.text(lang).to_owned();
                if !result.is_empty() && result != said {
                    said = format!("{said} · {result}");
                }
                self.say(said, Tone::Good, now);
            }
        }
    }
}
