//! Central operations. A setting's path and its target come from the page.
use super::{
    Block, Cell, Control, Cx, Fact, Page, Phrase as P, Row, State, Tone, part, records as r,
};
use crate::manage::central::written;
use crate::manage::desk::office::{Form, Kind};
use central_api::admin::client::Ask;
use serde_json::{Value, json};

pub(super) fn page(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    controls.push(cx.parts(&[P::CentralService, P::AssistName, P::CentralTelegram]));
    match cx.part() {
        1 => assistant(cx),
        2 => telegram(cx),
        _ => Ok(service(cx)),
    }
}

pub(super) fn fields(cx: &Cx<'_>, key: &'static str, title: P, data: &Value) -> Block {
    let rows = data
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| {
            let text = if k.ends_with("_at") && v.is_i64() {
                r::moment(cx, v)
            } else {
                r::value(cx, v)
            };
            Row::new(
                k,
                vec![
                    Cell::text(k),
                    Cell::text(if text.is_empty() {
                        "—".to_owned()
                    } else {
                        text
                    }),
                ],
            )
        })
        .collect();
    r::list(
        cx,
        key,
        title,
        &[P::ManageSortName, P::ManageValue],
        rows,
        false,
    )
}

fn service(cx: &Cx<'_>) -> Vec<Block> {
    let got = cx.read(Ask::Service {}, "service");
    let switch = cx.read(Ask::Registration {}, "registration");
    let mut blocks = vec![part(switch.map(|a| {
        let open = a["open"] == true;
        let title = if open {
            P::CentralClose
        } else {
            P::CentralOpen
        };
        let name = format!(
            "{} · {}",
            cx.text(P::ManageRegistrations),
            r::value(cx, &a["open"])
        );
        Block::Controls(vec![
            Form::new(
                title,
                name,
                json!({"change":"set_registration","open":!open}),
            )
            .button(cx),
        ])
    }))];
    let a = match got {
        Ok(a) => &a["status"],
        Err(e) => {
            blocks.push(Block::State(e));
            return blocks;
        }
    };
    blocks.push(Block::Facts(vec![
        Fact::new(cx.text(P::ManageBuild), r::value(cx, &a["version"])),
        Fact::new(cx.text(P::ManageBegins), r::moment(cx, &a["started_at"])),
        Fact::new(
            cx.text(P::ManageLastBackup),
            r::moment(cx, &a["last_backup"]),
        ),
        Fact::new(
            cx.text(P::ManageSectionDatabase),
            r::value(cx, &a["database_bytes"]),
        ),
    ]));
    blocks.push(fields(
        cx,
        "service-settings",
        P::ManageSectionSettings,
        &a["settings"],
    ));
    for (key, title, cols) in [
        (
            "mail",
            P::ManageMessages,
            vec![
                P::ManageDay,
                P::ManageKind,
                P::ManageMessagesSent,
                P::ManageMessagesRefused,
            ],
        ),
        (
            "assistant",
            P::AssistName,
            vec![P::ManageDay, P::ManageTimes, P::ManageAccounts],
        ),
        (
            "largest",
            P::ManageStoredMany,
            vec![P::ManageTable, P::ManageSize],
        ),
    ] {
        let rows = r::items(&a[key])
            .iter()
            .enumerate()
            .map(|(i, row)| {
                Row::new(
                    i.to_string(),
                    (0..cols.len())
                        .map(|n| Cell::text(r::value(cx, &row[n])))
                        .collect(),
                )
            })
            .collect();
        blocks.push(r::list(cx, key, title, &cols, rows, false));
    }
    let mut counts = json!({});
    for key in ["push_connections", "pool_idle", "pool_size"] {
        counts[key] = a[key].clone();
    }
    counts["last_sweep"] = json!(r::moment(cx, &a["last_sweep"]));
    blocks.push(fields(cx, "connections", P::CentralService, &counts));
    for line in r::items(&a["events"]) {
        blocks.push(Block::Words {
            label: cx.text(P::ManageLogTitle),
            text: r::value(cx, line),
        });
    }
    blocks
}

fn assistant(cx: &Cx<'_>) -> Page {
    let a = cx.read(Ask::AssistantSettings {}, "assistant_settings")?;
    let settings = &a["settings"];
    if !settings.is_object() {
        return Err(State::Refused(cx.text(P::ManageNotThereYet), false));
    }
    let mut blocks = vec![
        r::facts(
            cx,
            &[
                (&cx.text(P::CentralKey), &a["key_set"]),
                (
                    &cx.text(P::ManageChangedLast),
                    &json!(r::moment(cx, &a["changed_at"])),
                ),
            ],
        ),
        fields(cx, "usage", P::ManageUsed, &a["usage"]),
    ];
    let mut rows = vec![];
    let name = cx.text(P::AssistName);
    let change =
        |op: &str| json!({"change":"set_assistant_settings","settings":settings,"key":{"key":op}});
    for (key, path, kind) in [
        ("enabled", "/settings/enabled", Kind::Flag),
        ("api", "/settings/api", Kind::Text),
        ("base_url", "/settings/base_url", Kind::Text),
        ("model", "/settings/model", Kind::Text),
        ("provider", "/settings/provider", Kind::Text),
        ("tiers", "/settings/tiers", Kind::Json),
        (
            "daily_per_account",
            "/settings/daily_per_account",
            Kind::Number,
        ),
        ("running", "/settings/running", Kind::Number),
        ("daily_all", "/settings/daily_all", Kind::Number),
    ] {
        let shown = r::value(cx, &settings[key]);
        let mut row = Row::new(key, vec![Cell::text(key), Cell::text(&shown)]);
        row.presses.push(
            Form::new(P::Edit, format!("{name} · {key} · {shown}"), change("keep"))
                .field(path, P::ManageValue, kind, 4096)
                .button(cx),
        );
        rows.push(row);
    }
    blocks.push(r::list(
        cx,
        "assistant-fields",
        P::AssistName,
        &[P::ManageSortName, P::ManageValue],
        rows,
        false,
    ));
    let provider = r::value(cx, &settings["base_url"]);
    let mut key = change("set");
    key["key"]["value"] = Value::Null;
    let mut actions = vec![
        Form::new(P::CentralKey, &provider, key)
            .field("/settings/base_url", P::ManageAddress, Kind::Text, 512)
            .field("/key/value", P::CentralKey, Kind::Secret, 2048)
            .button(cx),
    ];
    if a["key_set"] == true {
        actions.push(
            Form::new(
                P::ManageRemove,
                format!("{} · {provider}", cx.text(P::CentralKey)),
                change("remove"),
            )
            .require(provider)
            .button(cx),
        );
    }
    blocks.push(Block::Controls(actions));
    Ok(blocks)
}

fn telegram(cx: &Cx<'_>) -> Page {
    let state = &cx.read(Ask::Telegram {}, "telegram")?["state"];
    if state.is_null() {
        return Ok(vec![Block::Note(
            cx.text(P::CentralUnavailable),
            Tone::Quiet,
        )]);
    }
    let mut blocks = vec![Block::Heading(r::value(cx, &state["bot"]))];
    for channel in [false, true] {
        let label = cx.text(if channel {
            P::CentralChannel
        } else {
            P::ManageSectionChat
        });
        let target = r::items(&state["targets"])
            .iter()
            .find(|t| t["channel"] == channel);
        let mut actions=vec![Form::new(P::CentralLink,&label,json!({"change":"telegram","settings":{"operation":"issue","channel":channel,"german":false}}))
            .field("/settings/german",P::Language,Kind::Flag,1).button(cx)];
        blocks.push(Block::Heading(label.clone()));
        if let Some(t) = target {
            let chat = r::value(cx, &t["chat"]);
            blocks.push(fields(
                cx,
                if channel { "channel" } else { "telegram" },
                P::CentralTelegram,
                t,
            ));
            actions.push(Form::new(P::Edit,&chat,json!({"change":"telegram","settings":{"operation":"save","channel":channel,"switches":t["switches"],"german":t["german"]}}))
                .field("/settings/switches",P::ManageSectionSettings,Kind::Number,10).field("/settings/german",P::Language,Kind::Flag,1).button(cx));
            actions.push(Form::new(P::ManageRemove,&chat,json!({"change":"telegram","settings":{"operation":"unlink","channel":channel}})).require(&chat).button(cx));
        }
        blocks.push(Block::Controls(actions));
    }
    Ok(blocks)
}

pub(super) fn legacy(cx: &Cx<'_>) -> Page {
    let got = cx.read(Ask::LegacyAccounts {}, "legacy_accounts")?;
    Ok(vec![
        Block::Facts(vec![Fact::new(
            cx.text(P::ManageEndsAt),
            r::moment(cx, &got["deadline"]),
        )]),
        r::data(
            cx,
            "transfers",
            P::CentralLegacy,
            &[
                ("username", P::ManageSortName),
                ("progress", P::ManageState),
                ("display_name", P::RowDisplayName),
                ("tag", P::CentralTag),
                ("legacy_id", P::CentralLegacy),
                ("imported_at", P::ManageFirstTime),
                ("failures", P::ManageFailedRequests),
                ("locked_until", P::CentralUntil),
                ("must_change_password", P::PlayPassword),
                ("banned", P::CentralSuspend),
                ("snapshot_bytes", P::ManageSize),
            ],
            &got["accounts"],
        ),
    ])
}

pub(super) fn announcements(cx: &Cx<'_>) -> Page {
    let got = cx.read(Ask::Announcements {}, "announcements")?;
    let new=Form::new(P::ManageAnnounceNew,cx.text(P::CentralBroadcasts),json!({"change":"announce","begins_at":null,"ends_at":null,"languages":null,"important":false,"text":null}))
        .field("/begins_at",P::ManageBegins,Kind::Moment,16).field("/ends_at",P::ManageEndsAt,Kind::Moment,16)
        .field("/languages",P::Language,Kind::Labels,100).field("/important",P::CentralImportant,Kind::Flag,1).field("/text",P::ManageAnnounceText,Kind::Text,500).button(cx);
    let rows = r::items(&got["items"])
        .iter()
        .filter_map(|a| {
            let id = r::id(&a["id"])?;
            let text = r::value(cx, &a["text"]);
            let mut row = Row::new(
                written(id),
                vec![
                    Cell::text(&text),
                    Cell::text(r::moment(cx, &a["begins_at"])),
                    Cell::text(r::moment(cx, &a["ends_at"])),
                    Cell::text(r::value(cx, &a["languages"])),
                    Cell::text(r::value(cx, &a["important"])),
                ],
            );
            row.presses.push(
                Form::new(
                    P::CentralWithdraw,
                    text,
                    json!({"change":"recall","announcement":id}),
                )
                .require(written(id))
                .button(cx),
            );
            Some(row)
        })
        .collect();
    Ok(vec![
        Block::Controls(vec![new]),
        r::list(
            cx,
            "broadcasts",
            P::CentralBroadcasts,
            &[
                P::ManageText,
                P::ManageBegins,
                P::ManageEndsAt,
                P::Language,
                P::CentralImportant,
            ],
            rows,
            false,
        ),
    ])
}
