//! What the assistant proposes for the AI players. Nothing of it is done before
//! somebody confirms it.
use super::super::{
    Act, Block, Control, Cx, Page, Phrase as P, State, Tone, records as r, words as w,
};
use super::{called, cards, unsupported};
use crate::manage::central::Id;
use crate::manage::desk::code::Language;
use crate::manage::desk::form::{Form, Kind, Offer};
use central_api::admin::ai::draft::{Draft, Request};
use central_api::admin::{AdminRequest, client::Ask};
use serde_json::{Value, json};

pub(super) fn page(cx: &Cx<'_>) -> Page {
    let offer = &cx.read(
        Ask::AiDrafts {
            request: Request::Offer,
        },
        "ai_drafts",
    )?["reply"];
    let mut blocks = vec![Block::Note(cx.text(P::DeskDraftsLead), Tone::Plain)];
    if offer["provider"].as_str().is_none_or(str::is_empty) {
        blocks.push(Block::Note(cx.text(P::DeskDraftsAway), Tone::Quiet));
        return Ok(blocks);
    }
    let goes = P::DeskDraftsGoes.fill(
        cx.lang,
        &[
            &r::value(cx, &offer["provider"]),
            &r::value(cx, &offer["left"]),
        ],
    );
    blocks.push(Block::Note(goes, Tone::Quiet));
    let about = super::accounts::ai_names(cx)
        .into_iter()
        .map(|(id, name)| Offer::new(name, json!(id)))
        .collect();
    let ask = Form::new(
        P::CrashAsk,
        "",
        json!({"ask":"ai_drafts","request":{"step":"ask","about":null,"words":null}}),
    )
    .go(P::CrashAsk)
    .field("/request/words", P::DeskWish, Kind::Prose, 8_000)
    .one("/request/about", P::ManageAbout, about)
    .optional()
    .filter("draft");
    blocks.push(Block::Controls(vec![ask.button(cx)]));
    let office = &cx.desk.office;
    if office.draft.0.is_null() {
        return Ok(blocks);
    }
    let result = match &office.outcome {
        Some(Ok(v)) => &v.0,
        Some(Err(e)) => return Err(State::Refused(cx.text(e.phrase()), false)),
        None => cx.read(
            serde_json::from_value(office.draft.0.clone()).map_err(|_| unsupported(cx))?,
            "ai_drafts",
        )?,
    };
    let mut reply = &result["reply"];
    if let Some(job) = r::id(&reply["job"]) {
        reply = &cx.read(
            Ask::AiDrafts {
                request: Request::Poll { job },
            },
            "ai_drafts",
        )?["reply"];
        if reply["kind"] == "pending" {
            blocks.push(Block::Note(cx.text(P::DeskDraftsWorking), Tone::Plain));
            blocks.push(Block::Controls(vec![
                Control::press(cx.text(P::ManageLastLook), Act::Retry),
                Form::new(
                    P::ActCancel,
                    "",
                    json!({"ask":"ai_drafts","request":{"step":"cancel","job":job}}),
                )
                .filter("draft")
                .button(cx),
            ]));
            return Ok(blocks);
        }
    }
    answered(cx, reply, &mut blocks);
    Ok(blocks)
}

/// What came back: why there is nothing, or words and proposals.
fn answered(cx: &Cx<'_>, reply: &Value, blocks: &mut Vec<Block>) {
    let why = match (
        reply["kind"].as_str(),
        reply["reason"].as_str(),
        reply["cause"].as_str(),
    ) {
        (Some("declined"), Some("exhausted"), _) => Some(P::DeskDraftsSpent),
        (Some("declined"), Some("running" | "busy"), _) => Some(P::DeskDraftsBusy),
        (Some("declined"), ..) | (Some("failed"), _, Some("unavailable")) => {
            Some(P::DeskDraftsAway)
        }
        (Some("failed"), _, Some("timeout")) => Some(P::DeskDraftsLate),
        (Some("failed" | "gone"), ..) => Some(P::DeskDraftsFailed),
        _ => None,
    };
    if let Some(why) = why {
        blocks.push(Block::Note(cx.text(why), Tone::Warn));
    }
    if let Some(said) = reply["drafts"]["said"].as_str() {
        blocks.push(Block::Words {
            label: cx.text(P::AssistName),
            text: said.into(),
        });
    }
    for d in r::items(&reply["drafts"]["drafts"]) {
        let Some((draft, body)) = proposed(d) else {
            continue;
        };
        let sentence = sentence(cx, &draft);
        blocks.push(Block::Heading(sentence.clone()));
        blocks.extend(content(cx, d));
        blocks.push(Block::Controls(vec![
            Form::new(P::SheetApply, sentence, body).button(cx),
        ]));
    }
}

fn deck(cx: &Cx<'_>, account: Id, deck: Id) -> String {
    super::ai(cx, json!({"action":"setups"}))
        .ok()
        .and_then(|data| {
            r::items(&data["setups"])
                .iter()
                .find(|a| r::id(&a["account"]) == Some(account))
                .and_then(|a| {
                    r::items(&a["decks"])
                        .iter()
                        .find(|d| r::id(&d["id"]) == Some(deck))
                })
                .and_then(|d| d["name"].as_str())
        })
        .map_or_else(|| "—".into(), str::to_owned)
}

/// What a draft would do, in a sentence.
fn sentence(cx: &Cx<'_>, draft: &Draft) -> String {
    let lang = cx.lang;
    let who = draft
        .account()
        .map_or_else(String::new, |id| called(cx, id));
    match draft {
        Draft::Create { plan } => P::DeskDraftNew.fill(lang, &[&plan.settings.display_name]),
        Draft::Settings { .. } => P::DeskDraftSettings.fill(lang, &[&who]),
        Draft::Switch { enabled, .. } => if *enabled {
            P::DeskDraftOn
        } else {
            P::DeskDraftOff
        }
        .fill(lang, &[&who]),
        Draft::Rating { format, elo, .. } => P::DeskDraftElo.fill(
            lang,
            &[
                &who,
                crate::ranks::format_name(*format, lang),
                &elo.to_string(),
            ],
        ),
        Draft::AddDeck { deck, .. } => {
            P::DeskDraftDeck.fill(lang, &[deck.name.as_deref().unwrap_or("—"), &who])
        }
        Draft::InDraw {
            account,
            deck: id,
            in_draw,
        } => if *in_draw {
            P::DeskDraftDeckIn
        } else {
            P::DeskDraftDeckOut
        }
        .fill(lang, &[&deck(cx, *account, *id), &who]),
        Draft::Guidance { text, .. } => if text.is_some() {
            P::DeskDraftPrompt
        } else {
            P::DeskDraftPromptOff
        }
        .fill(lang, &[&who]),
        Draft::Changes { rules, .. } => if rules.is_some() {
            P::DeskDraftRules
        } else {
            P::DeskDraftRulesOff
        }
        .fill(lang, &[&who]),
    }
}

/// The text, the cards or the values a draft carries.
fn content(cx: &Cx<'_>, d: &Value) -> Option<Block> {
    use super::super::Fact;
    let fact = |label: P, v: &Value| Fact::new(cx.text(label), r::value(cx, v));
    Some(match d["draft"].as_str()? {
        "guidance" => Block::Prose {
            text: d["text"].as_str()?.to_owned(),
        },
        "add_deck" => Block::Code {
            lang: Language::Plain,
            title: w::format(cx, &d["deck"]["format"]),
            text: Some(cards(&d["deck"]["source"]["cards"])).filter(|text| !text.is_empty())?,
        },
        "changes" => {
            let rules = &d["rules"];
            if rules.is_null() {
                return None;
            }
            Block::Facts(vec![
                fact(P::DeskAfterLoss, &rules["after_loss"]),
                fact(P::DeskAfterDrop, &rules["after_drop"]),
                fact(P::DeskColours, &rules["colours"]),
                fact(P::DeskSets, &rules["sets"]),
                fact(P::DeskForbidden, &rules["forbidden"]),
            ])
        }
        kind @ ("settings" | "create") => {
            let s = if kind == "create" {
                &d["plan"]["settings"]
            } else {
                &d["settings"]
            };
            Block::Facts(vec![
                fact(P::RowDisplayName, &s["display_name"]),
                fact(P::ManageAiLabel, &s["label"]),
                fact(P::ManageAiProfile, &s["profile"]),
                fact(P::DeskAtOnce, &s["max_games"]),
                fact(P::ManageAiGames, &s["daily_games"]),
            ])
        }
        _ => return None,
    })
}

/// A model may propose only the operations in Central's draft type.
fn proposed(d: &Value) -> Option<(Draft, Value)> {
    let draft: Draft = serde_json::from_value(d.clone()).ok()?;
    if !draft.valid() {
        return None;
    }
    let body = match draft.clone().request() {
        AdminRequest::SetAiPlayer { account, settings } => {
            json!({"change":"set_ai_player","account":account,"settings":settings})
        }
        AdminRequest::SetAiEnabled { account, enabled } => {
            json!({"change":"set_ai_enabled","account":account,"enabled":enabled})
        }
        AdminRequest::Ai { request } => json!({"change":"ai","request":request}),
        _ => return None,
    };
    Some((draft, body))
}
