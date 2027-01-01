//! The administrator sees credential metadata. The token itself is a carry reply.
use super::{
    Act, Block, Cell, Control, Cx, Detail, Page, Phrase as P, Row, Tone, accounts, central, part,
    records as r, words as w,
};
use crate::manage::central::{Id, written};
use crate::manage::desk::form::{Form, Kind, Offer};
use central_api::admin::client::Ask;
use serde_json::{Value, json};

pub(super) fn page(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    controls.push(cx.parts(&[
        P::ManageTabGateways,
        P::CentralReportAccess,
        P::CentralRunner,
    ]));
    let runner = cx.part() == 2;
    if cx.part() == 0 {
        return central::gateways(cx);
    }
    let (ask, answer, title, op) = if runner {
        (
            Ask::AiRunnerTokens {},
            "ai_runner_tokens",
            P::CentralRunner,
            "ai_runner",
        )
    } else {
        (
            Ask::ReportTokens {},
            "report_tokens",
            P::CentralReportAccess,
            "report",
        )
    };
    let got = cx.read(ask, answer)?;
    let issue = if runner {
        let players = accounts::ai_names(cx)
            .into_iter()
            .map(|(id, name)| Offer::new(name, json!(id)))
            .collect();
        token(
            cx,
            title,
            json!({"change":"create_ai_runner_token","name":null,"accounts":null,"days":90}),
            64,
        )
        .many("/accounts", P::ManageSectionAiPlayers, players)
    } else {
        token(
            cx,
            title,
            json!({"change":"create_report_token","name":null,"scopes":["read"],"days":90}),
            100,
        )
        .many("/scopes", P::CentralScopes, w::offers(cx, &w::SCOPES))
        .hint(P::DeskRightsHint)
    }
    .number("/days", P::CentralDays, 1, 365)
    .offering(
        [
            (P::ManageForSevenDays, 7),
            (P::ManageForThirtyDays, 30),
            (P::ManageForNinetyDays, 90),
            (P::ManageForOneYear, 365),
        ]
        .map(|(name, days)| Offer::new(cx.text(name), days))
        .into(),
    )
    .named(cx.text(P::CentralIssue))
    .button(cx);
    Ok(vec![
        Block::Controls(vec![issue]),
        tokens(cx, &got["tokens"], op),
    ])
}

fn token(cx: &Cx<'_>, title: P, body: Value, most: usize) -> Form {
    Form::new(P::CentralIssue, cx.text(title), body)
        .note(P::CentralOnce)
        .go(P::CentralIssue)
        .field("/name", P::ManageSortName, Kind::Text, most)
        .hint(P::DeskTokenNameHint)
}

const GATEWAY_SCOPES: [(&str, P); 3] = [
    ("sso", P::DeskScopeSignIn),
    ("listing", P::DeskScopeList),
    ("ranked", P::ManageKindRanked),
];

/// Whether it still opens anything.
fn stands(cx: &Cx<'_>, t: &Value) -> Cell {
    let (word, tone) = if !t["revoked_at"].is_null() {
        (P::DeskRevoked, Tone::Bad)
    } else if t["suspended"] == true {
        (P::DeskPaused, Tone::Warn)
    } else if t["expires_at"]
        .as_i64()
        .is_some_and(|at| at <= cx.clock.now)
    {
        (P::DeskExpired, Tone::Quiet)
    } else {
        (P::DeskLive, Tone::Good)
    };
    Cell::text(cx.text(word)).meant(tone)
}

fn tokens(cx: &Cx<'_>, values: &Value, op: &str) -> Block {
    let moment = |v: &Value| {
        v.as_i64().map_or_else(
            || Cell::text(cx.text(P::DeskNever)),
            |at| Cell::ordered(cx.clock.moment(cx.lang, at), at as f64),
        )
    };
    let names = accounts::ai_names(cx);
    let rows = r::items(values)
        .iter()
        .filter_map(|t| {
            let id = r::id(&t["id"])?;
            let name = t["name"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map_or_else(|| cx.text(P::ManageUnnamed), String::from);
            let scope = match op {
                "ai_runner" => r::items(&t["accounts"])
                    .iter()
                    .map(|a| {
                        names
                            .iter()
                            .find(|(id, _)| r::id(a) == Some(*id) || r::id(&a["id"]) == Some(*id))
                            .map_or_else(|| r::name(a), |(_, name)| name.clone())
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
                "report" => w::all(cx, &t["scopes"], &w::SCOPES),
                _ => GATEWAY_SCOPES
                    .iter()
                    .filter(|(key, _)| t["scopes"][*key] == true)
                    .map(|(_, name)| cx.text(*name))
                    .collect::<Vec<_>>()
                    .join(", "),
            };
            let mut row = Row::new(
                written(id),
                vec![
                    Cell::text(&name),
                    stands(cx, t),
                    Cell::text(scope),
                    moment(&t["expires_at"]),
                    moment(&t["last_used_at"]),
                    moment(&t["created_at"]),
                ],
            );
            if t["revoked_at"].is_null() {
                row.presses.push(
                    Form::new(
                        P::DeskRevoke,
                        name,
                        json!({"change":format!("revoke_{op}_token"),"token":id}),
                    )
                    .warn(if op == "gateway" {
                        P::DeskRevokeGateway
                    } else {
                        P::DeskRevokeEffect
                    })
                    .button(cx),
                );
            }
            Some(row)
        })
        .collect();
    r::list(
        cx,
        "tokens",
        P::CentralToken,
        &[
            P::ManageSortName,
            P::ManageState,
            if op == "ai_runner" {
                P::ManageSectionAiPlayers
            } else {
                P::CentralScopes
            },
            P::DeskExpires,
            P::DeskUsed,
            P::DeskCreated,
        ],
        rows,
        false,
    )
}

pub(super) fn gateway(cx: &Cx<'_>, gateway: Id) -> Page {
    let a = cx.read(Ask::Gateway { gateway }, "gateway")?;
    let g = &a["gateway"];
    let name = g["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| g["origin"].as_str().unwrap_or("—"));
    let mut blocks = vec![
        Block::Heading(name.into()),
        r::facts(
            cx,
            &[
                (&cx.text(P::ManageAddress), &g["origin"]),
                (&cx.text(P::ManageBuild), &g["version"]),
                (&cx.text(P::ManageOwner), &g["owner_name"]),
                (&cx.text(P::ManageOnline), &g["online"]),
                (&cx.text(P::ManageRankedThere), &g["ranked"]),
                (&cx.text(P::ManageRankedGames), &g["matches"]),
                (&cx.text(P::CentralToken), &a["live_tokens"]),
                (&cx.text(P::SignedInWebsite), &a["website"]),
                (
                    &cx.text(P::ManageState),
                    &Value::from(w::standing(cx, &g["state"])),
                ),
                (
                    &cx.text(P::ManageSeen),
                    &Value::from(r::moment(cx, &g["last_seen"])),
                ),
                (
                    &cx.text(P::ManageFirstTime),
                    &Value::from(r::moment(cx, &g["created_at"])),
                ),
            ],
        ),
    ];
    let mut controls = vec![];
    if let Some(owner) = r::id(&a["owner"]) {
        controls.push(Control::press(
            cx.text(P::ManageOwner),
            Act::Open(Detail::Account(owner)),
        ));
    }
    if g["official"] != true && g["ranked"] != true {
        controls.push(
            Form::new(
                P::CentralVerify,
                name,
                json!({"change":"set_ranked_verification","gateway":gateway,"verified":true}),
            )
            .note(P::DeskRankedGrant)
            .button(cx),
        );
    } else if g["official"] != true {
        let target = format!(
            "{name} · {} · {}",
            P::ManageStopHostingBody.fill(cx.lang, &[&r::value(cx, &g["matches"])]),
            P::ManageStopHostingEnds.fill(cx.lang, &[&r::value(cx, &g["matches_alone"])])
        );
        controls.push(
            Form::new(
                P::ManageStopHosting,
                target,
                json!({"change":"set_ranked_verification","gateway":gateway,"verified":false}),
            )
            .require(name)
            .button(cx),
        );
    }
    if !controls.is_empty() {
        blocks.push(Block::Controls(controls));
    }
    blocks.push(tokens(cx, &a["tokens"], "gateway"));
    blocks.push(part(beats(cx, gateway)));
    Ok(blocks)
}

fn beats(cx: &Cx<'_>, gateway: Id) -> Result<Block, super::State> {
    let mut before = None;
    let mut rows = vec![];
    let mut more = false;
    for n in 0..=cx.further("beats") {
        let read = cx.read(Ask::Heartbeats { gateway, before }, "heartbeats");
        if n > 0 && read.is_err() {
            break;
        }
        let result = read?;
        for beat in r::items(&result["samples"]) {
            let Some(at) = beat["at"].as_i64() else {
                continue;
            };
            before = Some(at);
            rows.push(Row::new(
                at.to_string(),
                vec![
                    Cell::text(cx.clock.moment(cx.lang, at / 1_000_000)),
                    Cell::text(r::value(cx, &beat["players"])),
                    Cell::text(r::value(cx, &beat["games"])),
                    Cell::text(r::value(cx, &beat["version"])),
                ],
            ));
        }
        more = result["more"] == true;
        if !more {
            break;
        }
    }
    Ok(r::list(
        cx,
        "beats",
        P::CentralBeats,
        &[
            P::ManageSeen,
            P::ManageTabPlayers,
            P::ManageGames,
            P::ManageBuild,
        ],
        rows,
        more,
    ))
}
