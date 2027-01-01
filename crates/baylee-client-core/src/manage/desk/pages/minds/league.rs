//! The language models of the upper leagues: how many, which, and how they are
//! paid for.
use super::super::{Block, Cell, Cx, Fact, Page, Phrase as P, Row, Tone, records as r, words as w};
use super::{ai, edit};
use crate::manage::desk::form::{Form, Kind, Offer};
use serde_json::{Value, json};

/// Cents as dollars are written.
fn dollars(cents: &Value) -> String {
    cents
        .as_u64()
        .map_or_else(|| "—".into(), |c| format!("$ {}.{:02}", c / 100, c % 100))
}

fn state(cx: &Cx<'_>, state: &Value) -> (String, Tone) {
    let tone = match state.as_str() {
        Some("working") => Tone::Good,
        Some("missing") => Tone::Quiet,
        Some("quota_used" | "spend_limit") => Tone::Warn,
        _ => Tone::Bad,
    };
    let word = w::word(
        cx,
        state,
        &[
            ("working", P::DeskWayWorking),
            ("missing", P::DeskWayMissing),
            ("quota_used", P::DeskWayQuota),
            ("sign_in_refused", P::DeskWayRefused),
            ("spend_limit", P::DeskWaySpent),
            ("not_reachable", P::DeskWayUnreachable),
            ("other", P::DeskWayOther),
        ],
    );
    (word, tone)
}

/// One way to a provider, and how it stands.
pub(super) fn path(cx: &Cx<'_>, line: &Value) -> Fact {
    let (mut word, tone) = state(cx, &line["state"]);
    if let Some(until) = line["until"].as_i64() {
        let until = P::ManageUntil.fill(cx.lang, &[&cx.clock.moment(cx.lang, until)]);
        word = format!("{word} {until}");
    }
    if let Some(games) = line["games_today"].as_u64() {
        word = format!(
            "{word} · {} {}",
            cx.text(P::ManageGamesToday),
            cx.count(games)
        );
    }
    if !line["month_cents"].is_null() {
        word = format!(
            "{word} · {} {}",
            cx.text(P::DeskMonthDollars),
            dollars(&line["month_cents"])
        );
    }
    Fact::new(w::word(cx, &line["path"], &w::PATHS), word).meant(tone)
}

pub(super) fn page(cx: &Cx<'_>) -> Page {
    let board = &ai(cx, json!({"action":"league","ask":"board"}))?["board"];
    let fill = edit(P::CentralFill, "", json!({"action":"league","ask":"fill"}))
        .note(P::DeskFillNote)
        .button(cx);
    let new = json!({"key":null,"provider":null,"model":null,"label":null,"from":"platinum","paths":["subscription"],"plays":true,"substitute":null});
    let new = model(cx, P::DeskModelNew, "", &new, true).button(cx);
    Ok(vec![
        Block::Heading(cx.text(P::ManageLeagues)),
        Block::Note(cx.text(P::DeskLeaguesLead), Tone::Quiet),
        Block::Controls(vec![fill]),
        leagues(cx, board),
        Block::Heading(cx.text(P::CentralModels)),
        Block::Note(cx.text(P::DeskModelsLead), Tone::Quiet),
        Block::Controls(vec![new]),
        models(cx, board),
        Block::Heading(cx.text(P::DeskProvider)),
        Block::Note(cx.text(P::DeskWaysLead), Tone::Quiet),
        providers(cx, board),
    ])
}

fn leagues(cx: &Cx<'_>, board: &Value) -> Block {
    let rows = r::items(&board["leagues"])
        .iter()
        .map(|line| {
            let plan = &line["plan"];
            let name = w::league(cx, &plan["league"]);
            let (wanted, there) = (
                plan["players"].as_u64().unwrap_or_default(),
                line["present"].as_u64().unwrap_or_default(),
            );
            let decks: Vec<String> = r::items(&line["decks"])
                .iter()
                .map(|d| format!("{} {}", w::format(cx, &d[0]), r::value(cx, &d[1])))
                .collect();
            let mut row = Row::new(
                &name,
                vec![
                    Cell::text(&name),
                    Cell::ordered(
                        P::ManageOfTotal.fill(cx.lang, &[&cx.count(there), &cx.count(wanted)]),
                        there as f64,
                    )
                    .meant(if there < wanted {
                        Tone::Warn
                    } else {
                        Tone::Plain
                    }),
                    Cell::text(w::word(cx, &plan["effort"], &w::EFFORTS)),
                    Cell::text(decks.join(" · ")),
                ],
            );
            row.presses.push(
                edit(
                    P::Edit,
                    &name,
                    json!({"action":"league","ask":"set_league","plan":plan}),
                )
                .number("/request/plan/players", P::DeskLeaguePlayers, 0, 8)
                .one(
                    "/request/plan/effort",
                    P::DeskEffort,
                    w::offers(cx, &w::EFFORTS),
                )
                .button(cx),
            );
            row
        })
        .collect();
    r::list(
        cx,
        "leagues",
        P::ManageLeagues,
        &[
            P::ManageLeague,
            P::DeskLeaguePlayers,
            P::DeskEffort,
            P::DeskDecks,
        ],
        rows,
        false,
    )
}

fn model(cx: &Cx<'_>, title: P, target: &str, now: &Value, new: bool) -> Form {
    let form = edit(
        title,
        target,
        json!({"action":"league","ask":"set_model","model":now}),
    )
    .field("/request/model/label", P::ManageAiLabel, Kind::Text, 40);
    // Its key is how an AI player names it, so it stays.
    let form = if new {
        form.field("/request/model/key", P::DeskModelKey, Kind::Text, 40)
            .hint(P::DeskModelKeyHint)
    } else {
        form
    };
    form.one("/request/model/provider", P::DeskProvider, w::providers())
        .field("/request/model/model", P::DeskModelId, Kind::Text, 64)
        .hint(P::DeskModelIdHint)
        .one("/request/model/from", P::DeskModelLowest, w::leagues(cx))
        .many(
            "/request/model/paths",
            P::DeskModelPaths,
            w::offers(cx, &w::PATHS),
        )
        .hint(P::DeskModelPathsHint)
        .switch("/request/model/plays", P::DeskModelPlays, cx)
        .number("/request/model/substitute", P::DeskModelTurn, 1, 32)
        .hint(P::DeskModelTurnHint)
        .optional()
}

fn models(cx: &Cx<'_>, board: &Value) -> Block {
    let rows = r::items(&board["models"])
        .iter()
        .map(|m| {
            let (key, label) = (r::value(cx, &m["key"]), r::value(cx, &m["label"]));
            let mut stands: Vec<String> = vec![];
            if m["plays"] == true {
                stands.push(P::DeskModelFrom.fill(cx.lang, &[&w::league(cx, &m["from"])]));
            } else {
                stands.push(cx.text(P::DeskStandsInOnly));
            }
            if let Some(turn) = m["substitute"].as_u64() {
                stands.push(P::DeskStandsIn.fill(cx.lang, &[&turn.to_string()]));
            }
            let mut row = Row::new(
                &key,
                vec![
                    Cell::text(&label),
                    Cell::text(w::provider(&m["provider"])),
                    Cell::text(stands.join(" · ")),
                    Cell::text(w::all(cx, &m["paths"], &w::PATHS)),
                    Cell::text(r::value(cx, &m["model"])),
                ],
            );
            row.presses
                .push(model(cx, P::Edit, &label, m, false).button(cx));
            row.leads.push(
                edit(
                    P::ManageRemove,
                    &label,
                    json!({"action":"league","ask":"remove_model","key":m["key"]}),
                )
                .warn(P::DeskModelGone)
                .require(&label)
                .button(cx),
            );
            row
        })
        .collect();
    r::list(
        cx,
        "models",
        P::CentralModels,
        &[
            P::ManageAiLabel,
            P::DeskProvider,
            P::ManageLeague,
            P::DeskModelPaths,
            P::DeskModelId,
        ],
        rows,
        false,
    )
}

/// What a provider may be asked for and may cost.
fn limited(name: &str, limits: &Value) -> Form {
    edit(
        P::Edit,
        name,
        json!({"action":"league","ask":"set_limits","limits":limits}),
    )
    .number(
        "/request/limits/subscription_daily",
        P::DeskPlanDaily,
        1,
        500,
    )
    .hint(P::DeskNoLimit)
    .optional()
    .number(
        "/request/limits/subscription_at_once",
        P::DeskPlanAtOnce,
        1,
        16,
    )
    .field(
        "/request/limits/month_cents",
        P::DeskMonthDollars,
        Kind::Dollars,
        9,
    )
    .hint(P::DeskNoLimit)
    .optional()
    .offering(
        [2_000_u64, 5_000, 10_000]
            .map(|c| Offer::new(dollars(&json!(c)), c))
            .into(),
    )
    .field(
        "/request/limits/day_cents",
        P::DeskDayDollars,
        Kind::Dollars,
        8,
    )
    .hint(P::DeskNoLimit)
    .optional()
}

fn providers(cx: &Cx<'_>, board: &Value) -> Block {
    let bound = |v: &Value| {
        v.as_u64()
            .map_or_else(|| cx.text(P::ManageNoBound), |n| cx.count(n))
    };
    let money = |v: &Value| {
        if v.is_null() {
            cx.text(P::ManageNoBound)
        } else {
            dollars(v)
        }
    };
    let rows = r::items(&board["providers"])
        .iter()
        .map(|line| {
            let limits = &line["limits"];
            let name = w::provider(&limits["provider"]);
            let ways: Vec<Fact> = r::items(&line["paths"])
                .iter()
                .map(|p| path(cx, p))
                .collect();
            // What the table shows is the worst of its ways.
            let (word, tone) = r::items(&line["paths"])
                .iter()
                .map(|p| state(cx, &p["state"]))
                .max_by_key(|(_, tone)| match tone {
                    Tone::Bad => 3,
                    Tone::Warn => 2,
                    Tone::Good => 1,
                    _ => 0,
                })
                .unwrap_or_else(|| (cx.text(P::ManageNotRecorded), Tone::Quiet));
            let mut row = Row::new(
                &name,
                vec![
                    Cell::text(&name),
                    Cell::text(word).meant(tone),
                    Cell::text(bound(&limits["subscription_daily"])),
                    Cell::text(bound(&limits["subscription_at_once"])),
                    Cell::text(money(&limits["month_cents"])),
                    Cell::text(money(&limits["day_cents"])),
                ],
            );
            if !ways.is_empty() {
                row.detail = vec![Block::Facts(ways)];
            }
            row.presses.push(limited(&name, limits).button(cx));
            row
        })
        .collect();
    r::list(
        cx,
        "providers",
        P::DeskProvider,
        &[
            P::DeskProvider,
            P::ManageState,
            P::DeskPlanDaily,
            P::DeskPlanAtOnce,
            P::DeskMonthDollars,
            P::DeskDayDollars,
        ],
        rows,
        false,
    )
}
