//! The administrator sees credential metadata. The token itself is a carry reply.
use super::{
    Act, Block, Cell, Control, Cx, Detail, Page, Phrase as P, Row, central, part, records as r,
};
use crate::manage::central::{Id, written};
use crate::manage::desk::office::{Form, Kind};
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
    let (body, path, field, kind, hint) = if runner {
        (
            json!({"change":"create_ai_runner_token","name":null,"accounts":null,"days":null}),
            "/accounts",
            P::ManageAccounts,
            Kind::Ids,
            "UUID, UUID",
        )
    } else {
        (
            json!({"change":"create_report_token","name":null,"scopes":null,"days":null}),
            "/scopes",
            P::CentralScopes,
            Kind::Labels,
            "file, read, triage, purge",
        )
    };
    let issue = Form::new(
        P::CentralIssue,
        format!("{} · {hint}", cx.text(title)),
        body,
    )
    .field("/name", P::RowDisplayName, Kind::Text, 100)
    .field(path, field, kind, 750)
    .field("/days", P::CentralDays, Kind::Number, 4)
    .button(cx);
    Ok(vec![
        Block::Controls(vec![issue]),
        tokens(cx, &got["tokens"], op),
    ])
}

fn tokens(cx: &Cx<'_>, values: &Value, op: &str) -> Block {
    let runner = op == "ai_runner";
    let rows = r::items(values)
        .iter()
        .filter_map(|t| {
            let id = r::id(&t["id"])?;
            let name = t["name"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map_or_else(|| written(id), String::from);
            let scope = if runner {
                r::items(&t["accounts"])
                    .iter()
                    .map(r::name)
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                r::value(cx, &t["scopes"])
            };
            let mut row = Row::new(
                written(id),
                vec![
                    Cell::text(&name),
                    Cell::text(r::moment(cx, &t["expires_at"])),
                    Cell::text(scope),
                    Cell::text(r::moment(cx, &t["created_at"])),
                    Cell::text(r::moment(cx, &t["last_used_at"])),
                    Cell::text(r::moment(cx, &t["revoked_at"])),
                    Cell::text(written(id)),
                ],
            );
            if t["revoked_at"].is_null() {
                row.presses.push(
                    Form::new(
                        P::CentralRevoke,
                        format!("{name} · {}", written(id)),
                        json!({"change":format!("revoke_{op}_token"),"token":id}),
                    )
                    .require(name)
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
            P::RowDisplayName,
            P::ManageEndsAt,
            if runner {
                P::ManageAccounts
            } else {
                P::CentralScopes
            },
            P::ManageFirstTime,
            P::ManageUsed,
            P::CentralRevoke,
            P::CentralToken,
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
                (&cx.text(P::ManageOneGateway), &a["website"]),
                (&cx.text(P::ManageState), &g["state"]),
                (
                    &cx.text(P::ManageSeen),
                    &Value::from(r::moment(cx, &g["last_seen"])),
                ),
                (
                    &cx.text(P::ManageFirstTime),
                    &Value::from(r::moment(cx, &g["created_at"])),
                ),
                (&cx.text(P::ManageSourceToken), &a["credential_pair"]),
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
                format!("{name} · {}", written(gateway)),
                json!({"change":"set_ranked_verification","gateway":gateway,"verified":true}),
            )
            .button(cx),
        );
    } else if g["official"] != true {
        let target = format!(
            "{name} · {} · {} · {}",
            written(gateway),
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
