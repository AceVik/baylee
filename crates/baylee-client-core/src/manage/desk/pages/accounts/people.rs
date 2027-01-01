//! Registration details stay on one person's page.
use super::super::records::{id, items, list as table, moment, name, value};
use super::super::words as w;
use super::{
    Account, Act, Answer, AtCentral, Block, Cell, Control, Cx, Detail, Fact, Page, Phrase as P,
    Row, State, Tone, written,
};
use crate::manage::desk::form::{Form, Kind, Offer};
use crate::manage::desk::moments::day_number;
use crate::manage::desk::office::Private;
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
    let mut set: Vec<Control> = CRITERIA
        .into_iter()
        .filter(|(field, _)| !filter[*field].is_null())
        .map(|(field, label)| {
            let now = criterion(cx, field, &filter[field]);
            Control::press(
                format!("{}: {now} ×", cx.text(label)),
                choice(field, Value::Null),
            )
        })
        .collect();
    if !set.is_empty() {
        set.push(Control::press(
            cx.text(P::ClearFilters),
            Act::Criteria("people", Private(Value::Null)),
        ));
    }
    group.push(narrow(cx, filter));
    vec![
        Block::Controls(vec![sort]),
        Block::Controls(group),
        Block::Controls(set),
    ]
}

const CRITERIA: [(&str, P); 5] = [
    ("country", P::ManageCountry),
    ("language", P::Language),
    ("source", P::CentralSource),
    ("registered_by", P::DeskRegisteredBy),
    ("active", P::DeskActiveIn),
];

/// A criterion as it is read.
fn criterion(cx: &Cx<'_>, field: &str, now: &Value) -> String {
    match field {
        "language" => w::language(now),
        "source" => w::source(cx, now.as_str().unwrap_or_default()),
        "registered_by" => w::door(cx, now),
        _ => value(cx, now),
    }
}

/// Every criterion on one page. What is set stands in it.
fn narrow(cx: &Cx<'_>, filter: &Value) -> Control {
    let sources = central_api::about::SOURCES
        .iter()
        .map(|code| Offer::new(w::source(cx, code), *code))
        .collect();
    let doors = ["website", "unknown"]
        .map(|code| Offer::new(w::door(cx, &json!(code)), code))
        .into();
    Form::new(P::DeskNarrow, "", filter.clone())
        .filter("people")
        .go(P::SheetApply)
        .field("/country", P::ManageCountry, Kind::Country, 2)
        .hint(P::DeskCountryHint)
        .optional()
        .number("/active", P::DeskActiveIn, 1, 400)
        .offering(
            [7_u64, 30, 90]
                .map(|days| Offer::new(days.to_string(), days))
                .into(),
        )
        .optional()
        .one("/language", P::Language, w::languages())
        .optional()
        .one("/source", P::CentralSource, sources)
        .optional()
        .one("/registered_by", P::DeskRegisteredBy, doors)
        .optional()
        .button(cx)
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
                        Cell::text(w::language(&person["language"])),
                        Cell::text(
                            person["source"]
                                .as_str()
                                .map_or_else(|| "—".into(), |code| w::source(cx, code)),
                        ),
                        Cell::text(on(cx, &person["last_active"])),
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
            page.push(Block::Heading(cx.text(P::ManageAbout)));
            page.push(Block::Facts(about(cx, d)));
            let a = &d["visit"]["answers"];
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

/// What an account said, and what its registration and sign-ins showed.
fn about(cx: &Cx<'_>, d: &Value) -> Vec<Fact> {
    let visit = &d["visit"];
    let a = &visit["answers"];
    let client = &d["client"];
    let source = a["source"]
        .as_str()
        .map_or_else(|| "—".into(), |code| w::source(cx, code));
    let system = client["system"].as_str().map_or_else(
        || "—".into(),
        |system| {
            let parts = [
                w::system(system),
                w::machine(cx, &client["machine"]),
                value(cx, &client["version"]),
            ];
            parts.join(" · ")
        },
    );
    // Every day it was there, the last one named.
    let all = items(&d["days"]);
    let days = match all.iter().filter_map(Value::as_str).max() {
        Some(last) => format!("{} · {}", cx.count(all.len() as u64), date(cx, last)),
        None => "0".into(),
    };
    [
        (P::CentralBirth, value(cx, &a["birth"])),
        (P::CentralSource, source),
        (P::DeskRegisteredBy, w::door(cx, &d["registered_by"])),
        (P::ManageCountry, value(cx, &d["country"])),
        (P::DeskLastCountry, value(cx, &d["last_country"])),
        (P::Language, w::language(&visit["page_language"])),
        (P::DeskBrowserLanguage, w::language(&d["browser_language"])),
        (P::DeskGameLanguage, w::language(&client["language"])),
        (P::ManageDoorClient, system),
        (P::CentralReferral, value(cx, &visit["referring_host"])),
        (P::CentralCampaign, value(cx, &visit["campaign"])),
        (P::DeskFirstIn, moment(cx, &d["first_sign_in"])),
        (P::DeskSignedInBy, w::door(cx, &d["signed_in_by"])),
        (P::DeskActiveDays, days),
    ]
    .map(|(label, text)| Fact::new(cx.text(label), text))
    .into()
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
    let target = if label == username {
        label.to_owned()
    } else {
        format!("{label} · {username}")
    };
    let order = |title, body| Form::new(title, &target, body);
    let mut buttons = vec![
        order(
            P::BuildRename,
            json!({"change":"rename","account":who,"name":null}),
        )
        .field("/name", P::RowDisplayName, Kind::Text, 24)
        .button(cx),
        order(
            P::DeskTagSet,
            json!({"change":"set_tag","account":who,"tag":null}),
        )
        .note(P::DeskTagWarn)
        .field("/tag", P::DeskTag, Kind::Tag, 9)
        .hint(P::DeskTagHint)
        .button(cx),
    ];
    if !ai {
        let admin = a["admin"] == true;
        let role = if admin {
            order(
                P::CentralTake,
                json!({"change":"set_admin","account":who,"admin":false}),
            )
            .warn(P::DeskTakeEffect)
        } else {
            order(
                P::CentralGive,
                json!({"change":"set_admin","account":who,"admin":true}),
            )
            .note(P::DeskGiveEffect)
        };
        buttons.push(role.require(username).button(cx));
        buttons.push(
            order(
                P::DeskResetCode,
                json!({"change":"reset_login","account":who}),
            )
            .note(P::DeskResetWho)
            .note(P::DeskResetEnds)
            .note(P::DeskResetData)
            .button(cx),
        );
        buttons.push(if a["suspension"].is_null() {
            order(
                P::CentralSuspend,
                json!({"change":"suspend","account":who,"reason":null,"until":null}),
            )
            .warn(P::CentralSuspension)
            .field("/reason", P::ManageBanReason, Kind::Text, 240)
            .field("/until", P::DeskLockedUntil, Kind::Day, 10)
            .hint(P::DeskNoEnd)
            .optional()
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
    page.push(Block::Facts(standing(cx, who, username, a)));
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

/// How an account is reached, and whether anything stands in its way.
fn standing(cx: &Cx<'_>, who: super::Id, username: &str, a: &Value) -> Vec<Fact> {
    let yes = |on: bool| cx.text(if on { P::ActAnswerYes } else { P::ActAnswerNo });
    let recovery = a["recovery"] == true;
    let mut facts = vec![
        Fact::new(cx.text(P::DeskSignInName), username),
        Fact::new("ID", written(who)),
        Fact::new(cx.text(P::CentralAdmin), yes(a["admin"] == true)),
        Fact::new(cx.text(P::DeskRecoveryCode), yes(recovery)).meant(if recovery {
            Tone::Good
        } else {
            Tone::Quiet
        }),
    ];
    if !a["reset_until"].is_null() {
        facts.push(
            Fact::new(cx.text(P::DeskCodeUntil), moment(cx, &a["reset_until"])).meant(Tone::Warn),
        );
    }
    if !a["suspension"].is_null() {
        let until = a["suspension"]["until"]
            .as_str()
            .map_or_else(|| cx.text(P::ManageUntilLifted), str::to_owned);
        facts.push(Fact::new(cx.text(P::DeskLockedUntil), until).meant(Tone::Bad));
    }
    facts
}

fn access_history(cx: &Cx<'_>, a: &Value, page: &mut Vec<Block>) {
    let when = |v: &Value| match v.as_i64() {
        Some(at) => Cell::ordered(cx.clock.moment(cx.lang, at), at as f64),
        None => Cell::text(cx.text(P::DeskNever)),
    };
    let rows = |values: &Value, cells: &dyn Fn(&Value) -> Vec<Cell>| {
        items(values)
            .iter()
            .enumerate()
            .map(|(at, v)| Row::new(at.to_string(), cells(v)))
            .collect::<Vec<_>>()
    };
    page.push(table(
        cx,
        "sessions",
        P::ManageSignIns,
        &[P::ManageKind, P::ManageStart, P::DeskExpires, P::DeskProven],
        rows(&a["sessions"], &|v| {
            vec![
                Cell::text(w::door(cx, &v["kind"])),
                when(&v["created_at"]),
                when(&v["expires_at"]),
                when(&v["proven_at"]),
            ]
        }),
        false,
    ));
    for (key, title) in [
        ("devices", P::QuickDevices),
        ("chat_devices", P::DeskChatDevices),
    ] {
        let devices = rows(&a[key], &|v| {
            vec![
                Cell::text(value(cx, &v["label"])),
                Cell::text(v["platform"].as_str().map_or_else(|| "—".into(), w::system)),
                when(&v["created_at"]),
                when(&v["last_used_at"]),
            ]
        });
        page.push(table(
            cx,
            key,
            title,
            &[
                P::ManageSortName,
                P::ManageSystem,
                P::DeskCreated,
                P::DeskUsed,
            ],
            devices,
            false,
        ));
    }
    page.push(table(
        cx,
        "terms",
        P::CentralTerms,
        &[P::ManageAbout, P::ManageBuild, P::ManageWhen],
        rows(&a["terms"], &|v| {
            vec![
                Cell::text(match v["subject"].as_str() {
                    Some("central") => "Baylee Central".into(),
                    Some("gateway") => cx.text(P::ManageOneGateway),
                    _ => value(cx, &v["subject"]),
                }),
                Cell::text(value(cx, &v["version"])),
                when(&v["accepted_at"]),
            ]
        }),
        false,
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
                        Cell::text(w::picture_reason(cx, &report["reason"])),
                        Cell::text(w::standing(cx, &report["state"])).meant(
                            if report["state"] == "open" {
                                Tone::Warn
                            } else {
                                Tone::Quiet
                            },
                        ),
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
        let text = match record["note"].as_str() {
            Some(text) => text.to_owned(),
            None => w::picture_reason(cx, &record["reason"]),
        };
        page.push(Block::Words {
            label: format!(
                "{} {} · {} · {}",
                cx.text(P::DeskReportedBy),
                name(&record["reporter"]),
                w::picture_reason(cx, &record["reason"]),
                w::standing(cx, &record["state"])
            ),
            text,
        });
    }
    let digest = &r["picture"]["sha256"];
    let decide = |title, decision: Value| {
        Form::new(
            title,
            label,
            json!({"change":"picture","request":{"action":"decide","account":who,"sha256":digest,"decision":decision}}),
        )
    };
    if !digest.is_null() {
        actions.push(decide(P::DeskPictureKeep, json!({"decision":"keep"})).button(cx));
        let blocks = [
            (P::DeskPictureAllowed, json!({"block":"none"})),
            (P::DeskPictureWeek, json!({"block":"days","days":7})),
            (P::DeskPictureMonth, json!({"block":"days","days":30})),
            (P::DeskPictureBarred, json!({"block":"until_lifted"})),
        ]
        .map(|(name, block)| Offer::new(cx.text(name), block))
        .into();
        actions.push(
            decide(
                P::DeskPictureRemove,
                json!({"decision":"remove","reason":null,"note":null,"block":{"block":"none"}}),
            )
            .danger()
            .one(
                "/request/decision/reason",
                P::ManageReason,
                w::offers(cx, &w::PICTURE_REASONS),
            )
            .one("/request/decision/block", P::DeskPictureBlock, blocks)
            .field(
                "/request/decision/note",
                P::DeskPictureNote,
                Kind::Text,
                120,
            )
            .optional()
            .button(cx),
        );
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
    page.push(Block::Controls(actions));
}

/// A day as the reader writes it.
fn date(cx: &Cx<'_>, day: &str) -> String {
    day_number(day).map_or_else(|| day.to_owned(), |day| cx.clock.day(cx.lang, day))
}

fn on(cx: &Cx<'_>, day: &Value) -> String {
    day.as_str()
        .map_or_else(|| value(cx, day), |day| date(cx, day))
}
