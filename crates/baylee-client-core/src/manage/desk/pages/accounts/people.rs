//! Registration details stay on one person's page.
use super::super::records::{data, facts, id, items, list as table, moment, name, value};
use super::{
    Account, Act, Answer, AtCentral, Block, Cell, Control, Cx, Detail, Page, Phrase as P, Row,
    State, Tone, written,
};
use crate::manage::desk::office::{Form, Kind, Private};
use central_api::about::Filter;
use central_api::admin::client::Ask;
use central_api::picture::PictureAdmin;
use serde_json::{Value, json};

fn filters(cx: &Cx<'_>, filter: &Value) -> Vec<Block> {
    let choice = |key: &str, v: Value| {
        let mut next = filter.clone();
        next[key] = v;
        Act::Criteria("people", Private(next))
    };
    let sort = cx.choice(
        None,
        [
            ("newest", P::ManageSortNewest),
            ("oldest", P::CentralOldest),
            ("name", P::ManageSortName),
            ("recent", P::ManageLastSignIn),
        ]
        .map(|(key, label)| {
            (
                cx.text(label),
                choice("sort", json!(key)),
                filter["sort"] == key,
            )
        })
        .into(),
    );
    let mut group = vec![];
    for (field, label) in [
        ("admin", P::CentralAdmin),
        ("never_returned", P::CentralReturn),
        ("barred", P::ManageBarredState),
    ] {
        let on = filter[field] == true;
        group.push(
            Control::press(cx.text(label), choice(field, json!(!on))).weighing(if on {
                super::Weight::First
            } else {
                super::Weight::Plain
            }),
        );
    }
    let mut forms = vec![];
    for (path, label, kind) in [
        ("/country", P::ManageCountry, Kind::Text),
        ("/language", P::Language, Kind::Text),
        ("/source", P::CentralSource, Kind::Text),
        ("/registered_by", P::ManageOrigin, Kind::Text),
        ("/active", P::CentralActive, Kind::Days),
    ] {
        let current = filter.pointer(path).unwrap_or(&Value::Null);
        let control = if current.is_null() {
            let hint = match path {
                "/country" => "DE · FR · JP".to_owned(),
                "/language" => "de · en · ja".to_owned(),
                "/registered_by" => "website · unknown".to_owned(),
                "/source" => central_api::about::SOURCES.join(" · "),
                _ => cx.text(P::ManageAccounts),
            };
            Form::new(label, hint, filter.clone())
                .filter("people")
                .field(path, label, kind, 32)
                .button(cx)
        } else {
            Control::press(
                format!("{} · {} ×", cx.text(label), value(cx, current)),
                choice(&path[1..], Value::Null),
            )
        };
        forms.push(control);
    }
    forms.push(Control::press(
        cx.text(P::ClearFilters),
        Act::Criteria("people", Private(Value::Null)),
    ));
    vec![
        Block::Controls(vec![sort]),
        Block::Controls(group),
        Block::Controls(forms),
    ]
}

pub(super) fn list_people(cx: &Cx<'_>, filter: &Filter) -> Page {
    let mut page = filters(cx, &json!(filter));
    let mut rows = vec![];
    let mut more = false;
    for n in 0..=cx.further("central-accounts") {
        let mut filter = filter.clone();
        let query = cx.desk.sought.trim();
        filter.query = (!query.is_empty()).then(|| query.to_owned());
        filter.offset = u32::try_from(rows.len()).unwrap_or_default();
        let result = cx.read(
            Ask::People {
                filter: Box::new(filter),
            },
            "people",
        );
        let answer = match result {
            Ok(answer) => answer,
            Err(State::Refused(_, false)) if n == 0 => return super::basic(cx),
            Err(state) if n == 0 => return Err(state),
            Err(_) => break,
        };
        more = answer["more"] == true;
        for person in items(&answer["people"]) {
            let a = &person["account"];
            let Some(account) = id(&a["id"]) else {
                continue;
            };
            let role = if person["barred"] == true {
                P::ManageBarredState
            } else if a["admin"] == true {
                P::CentralAdmin
            } else if a["state"] == "pending" {
                P::ManageAccountPending
            } else {
                P::ManageAccountEnrolled
            };
            rows.push(
                Row::new(
                    written(account),
                    vec![
                        Cell::text(name(a)),
                        Cell::text(cx.text(role)),
                        Cell::text(moment(cx, &a["created_at"])),
                        Cell::text(moment(cx, &a["last_sign_in_at"])),
                        Cell::text(value(cx, &person["country"])),
                        Cell::text(value(cx, &person["language"])),
                        Cell::text(value(cx, &person["source"])),
                        Cell::text(value(cx, &person["last_active"])),
                    ],
                )
                .opening(Act::Open(Detail::Account(account))),
            );
        }
        if !more || items(&answer["people"]).is_empty() {
            break;
        }
    }
    page.insert(
        0,
        table(
            cx,
            "central-accounts",
            P::ManageAccounts,
            &[
                P::ProfilePlayer,
                P::ManageState,
                P::ManageAccountSince,
                P::ManageLastSignIn,
                P::ManageCountry,
                P::Language,
                P::CentralSource,
                P::ManageLastTime,
            ],
            rows,
            more,
        ),
    );
    Ok(page)
}

pub(super) fn list(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let filter = serde_json::from_value(cx.desk.office.people.0.clone()).unwrap_or_default();
    controls.push(Control::press(
        cx.text(if cx.part() == 2 {
            P::HideFilters
        } else {
            P::ShowFilters
        }),
        Act::Part(if cx.part() == 2 { 0 } else { 2 }),
    ));
    let mut page = list_people(cx, &filter)?;
    if cx.part() == 2 {
        page.rotate_left(1);
    } else {
        page.truncate(1);
    }
    Ok(page)
}

pub(super) fn details(cx: &Cx<'_>, account: &Account, page: &mut Vec<Block>) {
    let who = account.id;
    let ai = matches!(super::answer(cx,AtCentral::AiPlayers),Ok(Answer::AiPlayers{players,..}) if players.iter().any(|a|a.account==who));
    let label = super::name(cx.lang, account.display_name.as_deref(), account.tag);
    if ai {
        page.push(Block::Controls(vec![Control::press(
            cx.text(P::ManageSectionAiPlayers),
            Act::Open(Detail::Ai(who)),
        )]));
    }
    match cx.read(Ask::AccountAccess { account: who }, "account_access") {
        Ok(result) => access(cx, who, &label, ai, &result["access"], page),
        Err(state) => page.push(Block::State(state)),
    }
    match cx.read(Ask::About { account: who }, "about") {
        Ok(result) => {
            let d = &result["details"];
            let visit = &d["visit"];
            let a = &visit["answers"];
            page.push(Block::Heading(cx.text(P::ManageAbout)));
            page.push(facts(
                cx,
                &[
                    (P::CentralBirth.text(cx.lang), &a["birth"]),
                    (P::CentralSource.text(cx.lang), &a["source"]),
                    (P::ManageCountry.text(cx.lang), &d["country"]),
                    (P::ManageOrigin.text(cx.lang), &d["registered_by"]),
                    (P::Language.text(cx.lang), &visit["page_language"]),
                    ("HTTP", &d["browser_language"]),
                    ("Referer", &visit["referring_host"]),
                    ("utm_campaign", &visit["campaign"]),
                    (
                        P::ManageFirstTime.text(cx.lang),
                        &json!(moment(cx, &d["first_sign_in"])),
                    ),
                    (P::ManageLastSignIn.text(cx.lang), &d["signed_in_by"]),
                    (P::ManageLastTime.text(cx.lang), &d["last_country"]),
                    (P::ManageDoorClient.text(cx.lang), &d["client"]),
                    ("UTC", &d["days"]),
                ],
            ));
            if let Some(text) = a["words"].as_str() {
                page.push(Block::Words {
                    label: cx.text(P::CentralOwn),
                    text: text.into(),
                });
            }
        }
        Err(State::Refused(_, false)) => {
            page.push(Block::Note(cx.text(P::CentralUnavailable), Tone::Quiet));
        }
        Err(state) => page.push(Block::State(state)),
    }
}

pub(super) fn picture(cx: &Cx<'_>, account: &Account, page: &mut Vec<Block>) {
    let who = account.id;
    let label = super::name(cx.lang, account.display_name.as_deref(), account.tag);
    match cx.read(
        Ask::Picture {
            request: PictureAdmin::Case { account: who },
        },
        "picture_case",
    ) {
        Ok(result) => case(cx, who, &label, result, page),
        Err(state) => page.push(Block::State(state)),
    }
}

fn access(cx: &Cx<'_>, who: super::Id, label: &str, ai: bool, a: &Value, page: &mut Vec<Block>) {
    let Some(username) = a["username"].as_str().filter(|s| !s.is_empty()) else {
        return;
    };
    let target = format!("{label} · {username} · {}", written(who));
    let order = |title, body| Form::new(title, &target, body);
    let mut buttons = vec![
        order(
            P::BuildRename,
            json!({"change":"rename","account":who,"name":null}),
        )
        .field("/name", P::RowDisplayName, Kind::Text, 24)
        .button(cx),
        order(
            P::CentralTag,
            json!({"change":"set_tag","account":who,"tag":null}),
        )
        .field("/tag", P::CentralTag, Kind::Tag, 9)
        .button(cx),
    ];
    if !ai {
        let admin = a["admin"] == true;
        buttons.push(
            order(
                if admin {
                    P::CentralTake
                } else {
                    P::CentralGive
                },
                json!({"change":"set_admin","account":who,"admin":!admin}),
            )
            .require(username)
            .button(cx),
        );
        buttons.push(
            order(
                P::CentralReset,
                json!({"change":"reset_login","account":who}),
            )
            .button(cx),
        );
        buttons.push(if a["suspension"].is_null() {
            order(
                P::CentralSuspend,
                json!({"change":"suspend","account":who,"reason":null,"until":null}),
            )
            .warn(P::CentralSuspension)
            .field("/reason", P::ManageBanReason, Kind::Text, 240)
            .field("/until", P::CentralUntil, Kind::Date, 10)
            .button(cx)
        } else {
            order(P::CentralLift, json!({"change":"reinstate","account":who})).button(cx)
        });
        buttons.push(
            order(
                P::DeleteAccount,
                json!({"change":"erase","account":who,"confirmation":username}),
            )
            .require(username)
            .button(cx),
        );
    }
    page.push(Block::Heading(cx.text(P::ChairAccess)));
    page.push(facts(
        cx,
        &[
            (P::Username.text(cx.lang), &a["username"]),
            ("ID", &json!(written(who))),
            (P::CentralAdmin.text(cx.lang), &a["admin"]),
            (P::CentralRecovery.text(cx.lang), &a["recovery"]),
            (
                P::CentralReset.text(cx.lang),
                &json!(moment(cx, &a["reset_until"])),
            ),
            (P::CentralUntil.text(cx.lang), &a["suspension"]["until"]),
        ],
    ));
    if let Some(reason) = a["suspension"]["reason"].as_str() {
        page.push(Block::Words {
            label: cx.text(P::ManageReason),
            text: reason.into(),
        });
    }
    buttons.sort_by_key(|c| {
        matches!(
            c,
            Control::Press {
                weight: super::Weight::Danger,
                ..
            }
        )
    });
    page.push(Block::Controls(buttons));
    access_history(cx, a, page);
}

fn access_history(cx: &Cx<'_>, a: &Value, page: &mut Vec<Block>) {
    page.push(data(
        cx,
        "sessions",
        P::ManageSignIns,
        &[
            ("kind", P::ManageKind),
            ("created_at", P::ManageStart),
            ("expires_at", P::ManageEndsAt),
            ("proven_at", P::ManageLastTime),
        ],
        &a["sessions"],
    ));
    for (key, title) in [
        ("devices", P::QuickDevices),
        ("chat_devices", P::ManageSwitchChat),
    ] {
        page.push(data(
            cx,
            key,
            title,
            &[
                ("platform", P::ManageSystem),
                ("label", P::ManageSortName),
                ("created_at", P::ManageStart),
                ("last_used_at", P::ManageLastTime),
                ("id", P::ShellDetails),
            ],
            &a[key],
        ));
    }
    page.push(data(
        cx,
        "terms",
        P::CentralTerms,
        &[
            ("subject", P::ManageAbout),
            ("version", P::ManageValue),
            ("accepted_at", P::ManageWhen),
        ],
        &a["terms"],
    ));
}

pub(super) fn pictures(cx: &Cx<'_>) -> Page {
    let mut rows = vec![];
    let mut before = None;
    let mut more = false;
    for _ in 0..=cx.further("picture-reports") {
        let r = cx.read(
            Ask::Picture {
                request: PictureAdmin::Reports {
                    state: None,
                    before,
                },
            },
            "picture_reports",
        )?;
        more = r["more"] == true;
        for report in items(&r["reports"]) {
            let Some(who) = id(&report["account"]["id"]) else {
                continue;
            };
            before = id(&report["id"]);
            rows.push(
                Row::new(
                    value(cx, &report["id"]),
                    vec![
                        Cell::text(name(&report["account"])),
                        Cell::text(value(cx, &report["reason"])),
                        Cell::text(value(cx, &report["state"])),
                        Cell::text(moment(cx, &report["created_at"])),
                    ],
                )
                .opening(Act::Open(Detail::Account(who))),
            );
        }
        if !more || before.is_none() {
            break;
        }
    }
    Ok(vec![super::super::records::list(
        cx,
        "picture-reports",
        P::RowPicture,
        &[
            P::ProfilePlayer,
            P::ManageReason,
            P::ManageState,
            P::ManageWhen,
        ],
        rows,
        more,
    )])
}

fn case(cx: &Cx<'_>, who: super::Id, label: &str, r: &Value, page: &mut Vec<Block>) {
    if r["picture"].is_null() && r["block"].is_null() && items(&r["reports"]).is_empty() {
        return;
    }
    page.push(Block::Heading(cx.text(P::RowPicture)));
    let mut actions = vec![];
    for record in items(&r["reports"]) {
        page.push(Block::Words {
            label: format!(
                "{} · {} · {} · {}",
                cx.text(P::CentralOwn),
                name(&record["reporter"]),
                value(cx, &record["reason"]),
                value(cx, &record["state"])
            ),
            text: value(cx, &record["note"]),
        });
    }
    if !r["block"].is_null() {
        actions.push(
            Form::new(
                P::CentralLift,
                label,
                json!({"change":"picture","request":{"action":"lift_block","account":who}}),
            )
            .button(cx),
        );
    }
    let digest = &r["picture"]["sha256"];
    if !digest.is_null() {
        for keep in [true, false] {
            let decision = if keep {
                json!({"decision":"keep"})
            } else {
                json!({"decision":"remove","reason":"other","note":null,"block":{"block":"none"}})
            };
            let form = Form::new(
                if keep {
                    P::SeatKeyKeep
                } else {
                    P::PictureRemove
                },
                label,
                json!({"change":"picture","request":{"action":"decide","account":who,"sha256":digest,"decision":decision}}),
            );
            actions.push(
                if keep {
                    form
                } else {
                    form.field(
                        "/request/decision/note",
                        P::ManageBanReason,
                        Kind::Text,
                        120,
                    )
                    .require(label)
                }
                .button(cx),
            );
        }
    }
    page.push(Block::Controls(actions));
}
