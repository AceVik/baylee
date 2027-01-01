//! AI players: making one, and what its page, the leagues and the assistant's
//! proposals share.
use super::{
    Block, Cell, Cx, Page, Phrase as P, Row, State, Tile, accounts, records as r, words as w,
};
use crate::manage::central::Id;
use crate::manage::desk::code::Language;
use crate::manage::desk::form::{Form, Kind, Offer};
use central_api::admin::client::Ask;
use central_api::ranked::ai::list;
use serde_json::{Value, json};

mod drafts;
mod league;
mod player;

pub(super) use player::player;

fn unsupported(cx: &Cx<'_>) -> State {
    State::Refused(cx.text(P::ManageNotThereYet), false)
}

fn ai<'a>(cx: &Cx<'a>, request: Value) -> Result<&'a Value, State> {
    let request = serde_json::from_value(request).map_err(|_| unsupported(cx))?;
    let a = cx.read(Ask::Ai { request }, "ai")?;
    Ok(&a["reply"])
}

fn edit(title: P, target: impl Into<String>, request: Value) -> Form {
    let mut body = json!({"change":"ai"});
    body["request"] = request;
    Form::new(title, target, body)
}

/// Shows something at the foot of the page. Nothing is changed by it.
fn inspect(title: P, target: impl Into<String>, request: Value) -> Form {
    let mut body = json!({"ask":"ai"});
    body["request"] = request;
    Form::new(title, target, body).filter("ai")
}

/// A deck as it is pasted.
fn cards(list: &Value) -> String {
    serde_json::from_value::<Vec<list::DeckCard>>(list.clone())
        .map_or_default(|cards| list::write(&cards))
}

/// What the last inspection asked for, and its answer.
fn inquired<'a>(cx: &Cx<'a>) -> Option<(&'a Value, Result<&'a Value, State>)> {
    let request = &cx.desk.office.inquiry.0["request"];
    (!request.is_null()).then(|| (request, ai(cx, request.clone())))
}

pub(super) fn page(cx: &Cx<'_>) -> Page {
    match cx.part() {
        3 => drafts::page(cx),
        4 => league::page(cx),
        _ => create(cx),
    }
}

/// What can be changed of an AI player at any time.
fn settings(form: Form, path: &str) -> Form {
    let at = |field: &str| format!("{path}/{field}");
    form.field(at("display_name"), P::RowDisplayName, Kind::Text, 16)
        .hint(P::DeskNameHint)
        .field(at("label"), P::ManageAiLabel, Kind::Text, 40)
        .hint(P::DeskLabelHint)
        .number(at("max_games"), P::DeskAtOnce, 1, 16)
        .number(at("daily_games"), P::ManageAiGames, 0, 10_000)
        .hint(P::DeskNoBound)
        .optional()
}

/// The decks that are ready, as a new AI player or an old one takes them.
fn ready(cx: &Cx<'_>, choices: &Value, format: Option<&Value>) -> Vec<Offer> {
    r::items(&choices["templates"])
        .iter()
        .filter(|t| format.is_none_or(|format| t["format"] == *format))
        .map(|t| {
            Offer::new(
                format!("{} · {}", r::value(cx, &t["name"]), w::format(cx, &t["format"])),
                json!({"format":t["format"],"name":null,"source":{"from":"template","source":t["source"],"key":t["key"]}}),
            )
        })
        .collect()
}

fn create(cx: &Cx<'_>) -> Page {
    let choices = ai(cx, json!({"action":"choices"}))?;
    let kinds = [
        ("house", P::ManageAiHouse),
        ("model", P::ManageAiModel),
        ("net", P::ManageAiNet),
    ];
    let minds = r::items(&choices["minds"])
        .iter()
        .filter_map(|mind| mind["profile"].as_str())
        .map(|profile| Offer::new(profile, profile))
        .collect();
    let new = edit(
        P::CentralCreateAi,
        "",
        json!({"action":"create","plan":{
            "settings":{"kind":null,"profile":null,"max_games":1,"daily_games":null,"display_name":null,"label":null},
            "tag":null,"ratings":[],"decks":[],"guidance":null,"changes":null}}),
    )
    .go(P::CentralCreateAi)
    .one("/request/plan/settings/kind", P::ManageKind, w::offers(cx, &kinds))
    .hint(P::DeskKindStays)
    .field("/request/plan/settings/profile", P::ManageAiProfile, Kind::Text, 64)
    .hint(P::DeskProfileHint)
    .offering(minds);
    let new = settings(new, "/request/plan/settings")
        .field("/request/plan/tag", P::DeskTag, Kind::Tag, 8)
        .hint(P::DeskTagHint)
        .optional();
    let decks = ready(cx, choices, None);
    let new = if decks.is_empty() {
        new
    } else {
        new.many("/request/plan/decks", P::DeskReadyDecks, decks)
            .optional()
    };
    let new = new
        .field("/request/plan/guidance", P::DeskPrompt, Kind::Prose, 4_000)
        .hint(P::DeskPromptHint)
        .optional();
    let standing = inspect(
        P::DeskEloWhere,
        "",
        json!({"action":"standing","format":"standard","elo":1_750}),
    )
    .one("/request/format", P::CheckFormat, w::formats(cx))
    .number("/request/elo", P::ManageElo, 500, 2_700);
    let mut page = vec![Block::Controls(vec![new.button(cx), standing.button(cx)])];
    if let Some((request, answer)) = inquired(cx) {
        page.extend(preview(cx, request, answer));
    }
    page.extend([minds_seen(cx, choices), templates(cx, choices)]);
    Ok(page)
}

fn minds_seen(cx: &Cx<'_>, choices: &Value) -> Block {
    let rows = r::items(&choices["minds"])
        .iter()
        .map(|mind| {
            let profile = r::value(cx, &mind["profile"]);
            let at = mind["seen_at"].as_i64();
            Row::new(
                &profile,
                vec![
                    Cell::text(&profile),
                    at.map_or_else(
                        || Cell::text(cx.text(P::ManageNeverLooked)),
                        |at| Cell::ordered(cx.clock.moment(cx.lang, at), at as f64),
                    ),
                ],
            )
        })
        .collect();
    r::list(
        cx,
        "minds",
        P::DeskMinds,
        &[P::ManageAiProfile, P::DeskMindSeen],
        rows,
        false,
    )
}

fn templates(cx: &Cx<'_>, choices: &Value) -> Block {
    let rows = r::items(&choices["templates"])
        .iter()
        .map(|t| {
            let name = r::value(cx, &t["name"]);
            let from = if t["source"] == "house" {
                P::DeskHouseDecks
            } else {
                P::DeskReadyDecks
            };
            let key = ["source", "format", "key"].map(|k| r::value(cx, &t[k])).join("-");
            let mut row = Row::new(
                key,
                vec![
                    Cell::text(&name),
                    Cell::text(w::format(cx, &t["format"])),
                    Cell::text(cx.text(from)),
                ],
            );
            row.presses.push(
                inspect(
                    P::HousePreview,
                    name,
                    json!({"action":"template","format":t["format"],"source":t["source"],"key":t["key"]}),
                )
                .at_once()
                .button(cx),
            );
            row
        })
        .collect();
    r::list(
        cx,
        "templates",
        P::DeskReadyDecks,
        &[P::ManageSortName, P::CheckFormat, P::ManageOrigin],
        rows,
        false,
    )
}

/// A ready deck's cards, or where an Elo stands.
fn preview(cx: &Cx<'_>, request: &Value, answer: Result<&Value, State>) -> Vec<Block> {
    let answer = match answer {
        Ok(answer) => answer,
        Err(state) => return vec![Block::State(state)],
    };
    match answer["kind"].as_str() {
        Some("template") => {
            let t = &answer["template"];
            vec![Block::Code {
                lang: Language::Plain,
                title: format!(
                    "{} · {}",
                    r::value(cx, &t["name"]),
                    w::format(cx, &t["format"])
                ),
                text: cards(&t["cards"]),
            }]
        }
        Some("standing") => {
            let rank = serde_json::from_value(answer["rank"].clone()).map_or_else(
                |_| "—".into(),
                |rank| crate::ranks::rank_name(rank, cx.lang),
            );
            let place = P::DeskRankPlace.fill(
                cx.lang,
                &[
                    &rank,
                    &r::value(cx, &answer["place"]),
                    &r::value(cx, &answer["players"]),
                ],
            );
            let of = format!(
                "{} · {}",
                w::format(cx, &request["format"]),
                r::value(cx, &request["elo"])
            );
            vec![Block::Tiles(vec![Tile::new(of, place)])]
        }
        _ => Vec::new(),
    }
}

/// What an AI player is called, by its account.
fn called(cx: &Cx<'_>, account: Id) -> String {
    accounts::ai_name(cx, account).unwrap_or_else(|| cx.text(P::ManageUnnamed))
}
