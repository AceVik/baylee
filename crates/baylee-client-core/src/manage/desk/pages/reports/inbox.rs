use super::super::{records as r, words as w};
use super::{
    Act, Answered, AtCentral, Block, Cell, Column, Control, Cx, Detail, Id, Page, Phrase, Report,
    Row, State, Tone, Wanted, kind, model, priority, query, report_state, tone, written,
};
use crate::manage::desk::form::{Form, Kind, Offer};
use crate::manage::desk::office::Private;
use crate::manage::desk::sheet::Sign;
use Phrase as P;
use central_api::admin::client::Ask;
use serde_json::{Value, json};

pub(in crate::manage::desk::pages) fn attachment(cx: &Cx<'_>, id: Id, record: bool) -> Page {
    let Answered::File(f) = cx.at_central(AtCentral::File(id, record))? else {
        return Err(State::Loading);
    };
    Ok(f.blocks(cx.text(if record {
        P::ManageRecord
    } else {
        P::ManageDoorClient
    })))
}

fn choice(v: Value) -> Act {
    Act::Criteria("reports", Private(v))
}

fn current(cx: &Cx<'_>) -> Value {
    let mut v = cx.desk.office.reports.0.clone();
    v["q"] = json!(Some(cx.desk.sought.trim()).filter(|s| !s.is_empty()));
    if let Some(state) = cx.desk.filters.reports {
        v["statuses"] = json!([state.status()]);
    }
    v
}

pub(super) fn list(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Option<Page> {
    let v = current(cx);
    let legacy = Wanted::Central(AtCentral::Reports {
        state: cx.desk.filters.reports,
        text: cx.desk.sought.trim().into(),
        offset: 0,
    });
    if cx.desk.answers.of(&legacy).is_some() {
        return None;
    }
    controls.push(cx.parts(&[
        P::ManageSectionReports,
        P::DeskNarrow,
        P::CentralViews,
        P::ManageSectionStatistics,
    ]));
    controls.push(cx.find(P::ManageFindReport));
    let page = match cx.part() {
        1 => facets(cx, &v),
        2 => views(cx, &v),
        3 => Ok(statistics(cx, &v)),
        _ => matches(cx, &v),
    };
    if cx.part() == 0 && matches!(page, Err(State::Refused(_, false))) {
        controls.truncate(controls.len() - 2);
        return None;
    }
    Some(page)
}

fn switches(cx: &Cx<'_>, v: &Value) -> Block {
    let mut buttons = vec![Control::press(cx.text(P::ClearFilters), choice(json!({})))];
    for (field, title) in [("unseen", P::CentralUnread), ("trash", P::CentralTrash)] {
        let mut next = v.clone();
        let on = v[field] == true;
        next[field] = Value::Bool(!on);
        buttons.push(cx.choice(None, vec![(cx.text(title), choice(next), on)]));
    }
    Block::Controls(buttons)
}

fn matches(cx: &Cx<'_>, v: &Value) -> Page {
    let mut rows = vec![];
    let mut total = 0;
    for n in 0..=cx.further("reports") {
        let (filter, sort, descending) = query::split(v);
        let got = cx.read(
            Ask::ReportList {
                filter,
                sort,
                descending,
                offset: u32::try_from(n).unwrap_or_default() * 50,
                limit: 50,
            },
            "report_list",
        );
        if n > 0 && got.is_err() {
            break;
        }
        let result = got?;
        total = result["total"].as_u64().unwrap_or_default();
        for entry in r::items(&result["reports"]) {
            let Ok(report) = serde_json::from_value::<Report>(entry.clone()) else {
                continue;
            };
            let mut row = Row::new(
                written(report.id),
                vec![
                    model::preview(cx, &report),
                    Cell::text(report_state(cx.lang, report.status)).meant(tone(report.status)),
                    Cell::text(kind(cx, &report.kind)),
                    priority(cx, report.priority.as_deref()),
                    Cell::text(cx.clock.moment(cx.lang, report.created_at)),
                    Cell::text(r::value(cx, &entry["reporter"])),
                    Cell::count(cx.lang, u64::from(report.notes)),
                ],
            )
            .opening(Act::Open(Detail::Report(report.id)));
            let selected = cx.desk.office.selection.contains(&report.id);
            row.chosen = selected;
            row.presses.push(
                Control::press(cx.text(P::CentralSelect), Act::Mark(report.id))
                    .signed(if selected { Sign::Chosen } else { Sign::Choose }),
            );
            let read = entry["seen"] == true;
            row.presses
                .push(seen(cx, &[report.id], !read).signed(if read {
                    Sign::Read
                } else {
                    Sign::Unread
                }));
            rows.push(row);
        }
    }
    let more = u64::try_from(rows.len()).unwrap_or_default() < total;
    let mut table = r::list(
        cx,
        "reports",
        P::ManageSectionReports,
        &[
            P::ManageText,
            P::ManageState,
            P::ManageKind,
            P::ManagePriority,
            P::ManageReceivedAt,
            P::DeskSender,
            P::ManageNotes,
        ],
        rows,
        more,
    );
    if let Block::Table(t) = &mut table {
        t.total = Some(total);
        // What it says is what it is known by.
        t.columns[0].least = 16.0;
        t.columns[0].grow = 4.0;
        t.title = Some(format!(
            "{} · {}",
            cx.text(P::ManageSectionReports),
            cx.lang.grouped(total)
        ));
        t.columns[0] = Column::text(cx.text(P::ManageText), 14.).growing(3.);
    }
    let mut blocks = vec![switches(cx, v)];
    let marked = cx.desk.office.selection.iter().copied().collect::<Vec<_>>();
    if !marked.is_empty() {
        blocks.push(Block::Heading(format!(
            "{} · {}",
            cx.text(P::CentralBulk),
            marked.len()
        )));
        blocks.push(Block::Controls(vec![
            seen(cx, &marked, true),
            seen(cx, &marked, false),
        ]));
        bulk(cx, &mut blocks, &marked, v["trash"] == true);
    }
    blocks.push(table);
    blocks.push(Block::Note(cx.text(P::CentralKeys), Tone::Quiet));
    Ok(blocks)
}

fn filters(cx: &Cx<'_>, v: &Value, descending: bool) -> Vec<Block> {
    let fields = [
        ("received", P::ManageReceivedAt),
        ("changed", P::ManageChangedLast),
        ("priority", P::ManagePriority),
        ("status", P::ManageState),
        ("kind", P::ManageKind),
        ("reporter", P::DeskSender),
        ("gateway", P::ManageOneGateway),
    ];
    let mut blocks = vec![Block::Controls(vec![
        cx.choice(
            Some(P::FilterSectionSort),
            fields
                .into_iter()
                .map(|(key, label)| {
                    let mut next = v.clone();
                    let chosen = v["sort"].as_str().unwrap_or("received") == key;
                    next["sort"] = json!(key);
                    next["dir"] = json!(if chosen && descending { "asc" } else { "desc" });
                    let arrow = if !chosen {
                        ""
                    } else if descending {
                        " ↓"
                    } else {
                        " ↑"
                    };
                    (format!("{}{arrow}", cx.text(label)), choice(next), chosen)
                })
                .collect(),
        ),
    ])];
    let mut dates = vec![Control::press(cx.text(P::ClearFilters), choice(json!({})))];
    let period = match (v["from"].as_str(), v["to"].as_str()) {
        (None, None) => cx.text(P::DeskPeriod),
        (from, to) => format!(
            "{}: {} – {}",
            cx.text(P::DeskPeriod),
            from.unwrap_or("…"),
            to.unwrap_or("…")
        ),
    };
    dates.push(
        Form::new(P::DeskPeriod, "", v.clone())
            .filter("reports")
            .named(period)
            .go(P::SheetApply)
            .field("/from", P::DeskFrom, Kind::Day, 10)
            .hint(P::DeskDayHint)
            .optional()
            .field("/to", P::DeskTo, Kind::Day, 10)
            .hint(P::DeskDayHint)
            .optional()
            .button(cx),
    );
    dates.push(
        cx.choice(
            Some(P::ManageRecord),
            [(true, P::ActAnswerYes), (false, P::ActAnswerNo)]
                .into_iter()
                .map(|(on, p)| {
                    let mut next = v.clone();
                    next["has_record"] = json!(on);
                    (cx.text(p), choice(next), v["has_record"] == on)
                })
                .collect(),
        ),
    );
    blocks.push(Block::Controls(dates));
    blocks
}

fn facets(cx: &Cx<'_>, v: &Value) -> Page {
    let (filter, _, descending) = query::split(v);
    let answer = cx.read(Ask::ReportFacets { filter }, "report_facets")?;
    let mut blocks = filters(cx, v, descending);
    let admins = admins(cx);
    for (group, key, title) in [
        ("statuses", "statuses", P::ManageState),
        ("kinds", "kinds", P::ManageKind),
        ("priorities", "priorities", P::ManagePriority),
        ("assignees", "assignee", P::CentralAssignee),
        ("labels", "label", P::ManageLabels),
        ("gateways", "gateway", P::ManageOneGateway),
        ("tokens", "token", P::CentralToken),
        ("channels", "channel", P::ManageDoor),
        ("reporters", "reporter", P::DeskSender),
    ] {
        let rows = r::items(&answer["facets"][group])
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let val = &f["value"];
                let mut next = v.clone();
                if group == key {
                    let mut set = r::items(&v[key]).to_vec();
                    if set.contains(val) {
                        set.retain(|a| a != val);
                    } else {
                        set.push(val.clone());
                    }
                    next[key] = Value::Array(set);
                } else {
                    next[key] = if key == "token" {
                        val["id"].clone()
                    } else {
                        val.clone()
                    };
                    if key == "assignee" {
                        next["unassigned"] = Value::Bool(val.is_null());
                    }
                }
                Row::new(
                    i.to_string(),
                    vec![
                        Cell::text(facet(cx, key, val, &admins)),
                        Cell::text(r::value(cx, &f["count"])),
                    ],
                )
                .opening(choice(next))
            })
            .collect::<Vec<_>>();
        if !rows.is_empty() {
            blocks.push(r::list(
                cx,
                group,
                title,
                &[title, P::ManageSectionReports],
                rows,
                false,
            ));
        }
    }
    Ok(blocks)
}

/// A value the reports have, as it is read.
fn facet(cx: &Cx<'_>, key: &str, val: &Value, admins: &[Offer]) -> String {
    let code = val.as_str();
    match (key, code) {
        ("assignee", _) => who(cx, val, admins),
        ("statuses", Some(_)) => serde_json::from_value(val.clone()).map_or_else(
            |_| r::value(cx, val),
            |state| report_state(cx.lang, state).to_owned(),
        ),
        ("kinds", Some(code)) => kind(cx, code),
        ("priorities", code) => priority(cx, code).text,
        ("token", _) => r::value(cx, &val["name"]),
        ("channel", Some(_)) => channel(cx, val),
        _ => r::value(cx, val),
    }
}

/// The way a report came.
fn channel(cx: &Cx<'_>, code: &Value) -> String {
    let words = [
        ("gateway", P::ManageOneGateway),
        ("direct", P::DeskDirect),
        ("token", P::CentralToken),
    ];
    w::word(cx, code, &words)
}

/// The administrators, as far as Central was asked.
fn admins(cx: &Cx<'_>) -> Vec<Offer> {
    let Ok(answer) = cx.read(Ask::ReportAdmins {}, "report_admins") else {
        return Vec::new();
    };
    r::items(&answer["admins"])
        .iter()
        .map(|admin| Offer::new(r::name(admin), admin["id"].clone()))
        .collect()
}

/// Whoever it is assigned to.
fn who(cx: &Cx<'_>, id: &Value, admins: &[Offer]) -> String {
    if id.is_null() {
        return cx.text(P::ManageAlone);
    }
    admins.iter().find(|admin| admin.is(id)).map_or_else(
        || cx.text(P::ManageUnnamed),
        |admin| admin.label().to_owned(),
    )
}

fn views(cx: &Cx<'_>, v: &Value) -> Page {
    let result = cx.read(Ask::ReportViews {}, "report_views")?;
    let query = query::encode(v);
    let admins = admins(cx);
    let save = Form::new(
        P::CentralSave,
        "",
        json!({"change":"save_report_view","name":null,"query":query}),
    )
    .go(P::BuildSave)
    .field("/name", P::ManageSortName, Kind::Text, 80)
    .button(cx);
    let rows = r::items(&result["views"])
        .iter()
        .filter_map(|view| {
            let id = r::id(&view["id"])?;
            let name = view["name"].as_str()?;
            let query = view["query"].as_str()?;
            let sought = query::decode(query);
            let mut row = Row::new(
                written(id),
                vec![
                    Cell::text(name),
                    Cell::text(
                        sought
                            .as_ref()
                            .map_or_else(|| "—".into(), |sought| criteria(cx, sought, &admins)),
                    ),
                ],
            );
            row.opens = sought.map(choice);
            row.presses.push(
                Form::new(
                    P::ManageRemove,
                    name,
                    json!({"change":"delete_report_view","view":id}),
                )
                .warn(P::DeskSearchGone)
                .button(cx),
            );
            Some(row)
        })
        .collect();
    Ok(vec![
        Block::Controls(vec![save]),
        r::list(
            cx,
            "views",
            P::CentralViews,
            &[P::ManageSortName, P::DeskNarrow],
            rows,
            false,
        ),
    ])
}

/// What a saved search looks for, in words.
fn criteria(cx: &Cx<'_>, v: &Value, admins: &[Offer]) -> String {
    let mut all = vec![];
    for key in ["statuses", "kinds", "priorities"] {
        all.extend(
            r::items(&v[key])
                .iter()
                .map(|val| facet(cx, key, val, admins)),
        );
    }
    for key in [
        "assignee", "label", "gateway", "channel", "reporter", "q", "from", "to",
    ] {
        if !v[key].is_null() {
            all.push(facet(cx, key, &v[key], admins));
        }
    }
    for (key, name) in [("unseen", P::CentralUnread), ("trash", P::CentralTrash)] {
        if v[key] == true {
            all.push(cx.text(name));
        }
    }
    if all.is_empty() {
        cx.text(P::BrowseAll)
    } else {
        all.join(" · ")
    }
}

fn statistics(cx: &Cx<'_>, v: &Value) -> Vec<Block> {
    let mut blocks = vec![];
    let (filter, _, _) = query::split(v);
    blocks.push(super::super::part(
        cx.read(Ask::CrashGroups { filter }, "crash_groups")
            .map(|a| {
                let rows = r::items(&a["groups"])
                    .iter()
                    .map(|g| {
                        let mut next = v.clone();
                        next["signature"] = g["signature"].clone();
                        Row::new(
                            r::value(cx, &g["signature"]),
                            vec![
                                Cell::text(r::value(cx, &g["message"])),
                                Cell::text(r::value(cx, &g["location"])),
                                Cell::text(r::value(cx, &g["count"])),
                                Cell::text(r::value(cx, &g["open"])),
                                Cell::text(r::moment(cx, &g["last"])),
                            ],
                        )
                        .opening(choice(next))
                    })
                    .collect();
                r::list(
                    cx,
                    "crashes",
                    P::CentralCrashes,
                    &[
                        P::ManageReportCrash,
                        P::ManageSortPlace,
                        P::ManageSectionReports,
                        P::ManageReportNew,
                        P::ManageLastTime,
                    ],
                    rows,
                    false,
                )
            }),
    ));
    blocks.push(super::super::part(
        cx.read(Ask::ReportStats {}, "report_stats").map(|a| {
            let rows = r::items(&a["days"])
                .iter()
                .enumerate()
                .map(|(at, day)| {
                    let count = day["count"].as_u64().unwrap_or_default();
                    Row::new(
                        at.to_string(),
                        vec![
                            Cell::text(r::value(cx, &day["day"])),
                            Cell::text(kind(cx, day["kind"].as_str().unwrap_or("—"))),
                            Cell::ordered(cx.count(count), count as f64),
                        ],
                    )
                })
                .collect();
            r::list(
                cx,
                "days",
                P::ManageSectionStatistics,
                &[P::ManageDay, P::ManageKind, P::ManageSectionReports],
                rows,
                false,
            )
        }),
    ));
    blocks
}

fn seen(cx: &Cx<'_>, ids: &[Id], mark: bool) -> Control {
    Form::new(
        if mark {
            P::CentralSeen
        } else {
            P::CentralMarkUnread
        },
        marked(cx, ids),
        json!({"change":"set_reports_seen","reports":ids,"seen":mark}),
    )
    .at_once()
    .button(cx)
}

/// Which reports an order is for.
fn marked(cx: &Cx<'_>, ids: &[Id]) -> String {
    format!("{} · {}", cx.text(P::ManageSectionReports), ids.len())
}

fn states(cx: &Cx<'_>) -> Vec<Offer> {
    use crate::manage::central::ReportState::{
        Duplicate, InProgress, New, Resolved, Triaged, WontFix,
    };
    [New, Triaged, InProgress, Resolved, WontFix, Duplicate]
        .map(|state| Offer::new(report_state(cx.lang, state), json!(state.status())))
        .into()
}

fn priorities(cx: &Cx<'_>) -> Vec<Offer> {
    ["critical", "high", "normal", "low"]
        .map(|code| Offer::new(priority(cx, Some(code)).text, code))
        .into()
}

/// The reports that are marked change together.
fn bulk(cx: &Cx<'_>, blocks: &mut Vec<Block>, ids: &[Id], trash: bool) {
    let change = |title, key: &str| {
        Form::new(
            title,
            marked(cx, ids),
            json!({"change":"reports_bulk","reports":ids,"bulk":{"do":"change","change":{key:null}}}),
        )
    };
    let at = |key: &str| format!("/bulk/change/{key}");
    let labels = |title, key: &str| {
        change(title, key)
            .field(at(key), P::ManageLabels, Kind::List, 540)
            .hint(P::DeskLabelsHint)
            .button(cx)
    };
    blocks.push(Block::Controls(vec![
        change(P::ManageState, "status")
            .one(at("status"), P::ManageState, states(cx))
            .button(cx),
        change(P::ManagePriority, "priority")
            .one(at("priority"), P::ManagePriority, priorities(cx))
            .optional()
            .button(cx),
        change(P::CentralAssignee, "assignee")
            .one(at("assignee"), P::CentralAssignee, admins(cx))
            .optional()
            .button(cx),
        labels(P::DeskLabelsAdd, "labels_add"),
        labels(P::DeskLabelsRemove, "labels_remove"),
        change(P::ManageIssue, "issue")
            .number(at("issue"), P::ManageIssue, 1, u64::from(u32::MAX))
            .hint(P::DeskIssueHint)
            .optional()
            .button(cx),
        change(P::ManageReportDuplicate, "duplicate_of")
            .field(at("duplicate_of"), P::ManageReportDuplicate, Kind::Id, 36)
            .hint(P::DeskTwinHint)
            .optional()
            .button(cx),
    ]));
    let removal = |title, op: &str| {
        Form::new(
            title,
            marked(cx, ids),
            json!({"change":"reports_bulk","reports":ids,"bulk":{"do":op}}),
        )
    };
    blocks.push(removals(cx, trash, &marked(cx, ids), &removal));
}

/// Into the bin, or out of it again, or gone for good.
fn removals(
    cx: &Cx<'_>,
    trash: bool,
    name: &str,
    order: &dyn Fn(P, &'static str) -> Form,
) -> Block {
    Block::Controls(if trash {
        vec![
            order(P::CentralRestore, "restore").button(cx),
            order(P::CentralPurge, "purge").require(name).button(cx),
        ]
    } else {
        vec![
            order(P::CentralTrashIt, "trash")
                .warn(P::DeskTrashKept)
                .button(cx),
        ]
    })
}

/// What an administrator sets on one report.
fn edits(cx: &Cx<'_>, blocks: &mut Vec<Block>, report: &Value, title: &str) {
    let id = &report["id"];
    let now = |key: &str| report[key].clone();
    let patch = json!({
        "priority":now("priority"),"assignee":now("assignee"),"labels":now("labels"),
        "issue":now("issue"),"duplicate_of":now("duplicate_of"),
    });
    let change = Form::new(
        P::Edit,
        title,
        json!({"change":"set_report","report":id,"expected_revision":report["revision"],"patch":patch}),
    )
    .one("/patch/priority", P::ManagePriority, priorities(cx))
    .optional()
    .one("/patch/assignee", P::CentralAssignee, admins(cx))
    .optional()
    .field("/patch/labels", P::ManageLabels, Kind::List, 540)
    .hint(P::DeskLabelsHint)
    .optional()
    .number("/patch/issue", P::ManageIssue, 1, u64::from(u32::MAX))
    .hint(P::DeskIssueHint)
    .optional()
    .field("/patch/duplicate_of", P::ManageReportDuplicate, Kind::Id, 36)
    .hint(P::DeskTwinHint)
    .optional()
    .button(cx);
    blocks.push(Block::Controls(vec![change]));
    let removal = |name, op: &str| {
        Form::new(
            name,
            title,
            json!({"change":format!("{op}_report"),"report":id}),
        )
    };
    let trash = !report["deleted_at"].is_null();
    blocks.push(removals(cx, trash, title, &removal));
}

/// What a report is called where it is asked about.
fn called(cx: &Cx<'_>, report: &Report) -> String {
    format!(
        "{} · {}",
        kind(cx, &report.kind),
        cx.clock.moment(cx.lang, report.created_at)
    )
}

pub(super) fn detail(cx: &Cx<'_>, id: Id) -> Option<Page> {
    if cx
        .desk
        .answers
        .of(&Wanted::Central(AtCentral::Report(id)))
        .is_some()
    {
        return None;
    }
    let result = cx.read(Ask::ReportDetails { report: id }, "report_details");
    match result {
        Ok(a) => Some(render(cx, id, &a["report"])),
        Err(State::Refused(_, false)) => None,
        Err(e) => Some(Err(e)),
    }
}

fn render(cx: &Cx<'_>, id: Id, report: &Value) -> Page {
    let summary = &report["summary"];
    let mut page = serde_json::from_value::<crate::manage::central::ReportPage>(report.clone())
        .unwrap_or_default();
    page.report = serde_json::from_value(summary.clone())
        .map_err(|_| State::Refused(cx.text(P::ManageNotThereYet), false))?;
    if page.report.id != id {
        return Err(State::Refused(cx.text(P::ManageNotThereYet), false));
    }
    page.game = report["game_id"].as_str().map(str::to_owned);
    page.notes.clear();
    let (filter, sort, descending) = query::split(&current(cx));
    let mut nav = vec![];
    let mut blocks = vec![];
    if let Ok(a) = cx.read(
        Ask::ReportNeighbours {
            report: id,
            filter,
            sort,
            descending,
        },
        "neighbours",
    ) {
        let n = &a["neighbours"];
        for (key, label) in [
            ("previous", P::ChallengePrevious),
            ("next", P::ChallengeNext),
        ] {
            if let Some(to) = r::id(&n[key]) {
                nav.push(Control::press(
                    cx.text(label),
                    Act::Neighbour(to, key == "next"),
                ));
            }
        }
    }
    nav.push(seen(cx, &[id], summary["seen"] != true));
    for (key, title) in [("client", P::ManageDoorClient), ("record", P::ManageRecord)] {
        if report[key]["received"] == true {
            nav.push(Control::press(
                cx.text(title),
                Act::Open(Detail::Attachment(id, key == "record")),
            ));
        }
    }
    blocks.push(Block::Controls(nav));
    blocks.extend(super::body(cx, id, &page));
    let admins = admins(cx);
    blocks.push(r::facts(
        cx,
        &[
            (&cx.text(P::DeskSender), &summary["reporter"]),
            (
                &cx.text(P::CentralAssignee),
                &Value::from(who(cx, &summary["assignee"], &admins)),
            ),
            (&cx.text(P::ManageReportDuplicate), &summary["duplicate_of"]),
            (
                &cx.text(P::ManageDoor),
                &Value::from(channel(cx, &summary["channel"])),
            ),
            (&cx.text(P::ManageOneGateway), &report["gateway_url"]),
        ],
    ));
    edits(cx, &mut blocks, summary, &called(cx, &page.report));
    history(cx, id, report, &mut blocks);
    blocks.push(Block::Note(cx.text(P::CentralKeys), Tone::Quiet));
    Ok(blocks)
}

fn history(cx: &Cx<'_>, id: Id, report: &Value, blocks: &mut Vec<Block>) {
    let admins = admins(cx);
    for note in r::items(&report["notes"]) {
        let Some(key) = r::id(&note["id"]) else {
            continue;
        };
        let author = if note["token"].is_null() {
            who(cx, &note["author"], &admins)
        } else {
            r::value(cx, &note["token"])
        };
        let title = format!("{author} · {}", r::moment(cx, &note["at"]));
        blocks.push(Block::Heading(title.clone()));
        if note["token"].is_null() {
            blocks.push(Block::Prose {
                text: r::value(cx, &note["text"]),
            });
        } else {
            blocks.push(Block::Words {
                label: cx.text(P::ManageNoteByProgram),
                text: r::value(cx, &note["text"]),
            });
        }
        blocks.push(Block::Controls(vec![
            Form::new(
                P::ManageRemove,
                format!("{} · {title}", cx.text(P::ManageNotes)),
                json!({"change":"remove_report_note","report":id,"note":key}),
            )
            .warn(P::DeskNoteGone)
            .button(cx),
        ]));
    }
    if !r::items(&report["sightings"]).is_empty() {
        blocks.push(r::data(
            cx,
            "sightings",
            P::ManageAiModel,
            &[
                ("at", P::ManageReceivedAt),
                ("player", P::RowDisplayName),
                ("model", P::ManageAiModel),
                ("match_id", P::ManageGame),
                ("turn", P::ManageTurns),
                ("version", P::ManageBuild),
                ("text", P::CentralOwn),
            ],
            &report["sightings"],
        ));
    }
    let rows = r::items(&report["audit"])
        .iter()
        .enumerate()
        .map(|(n, line)| {
            let by = if line["token"].is_null() {
                who(cx, &line["actor"], &admins)
            } else {
                r::value(cx, &line["token"])
            };
            Row::new(
                n.to_string(),
                vec![
                    Cell::text(r::moment(cx, &line["at"])),
                    Cell::text(by),
                    Cell::text(r::value(cx, &line["action"])),
                    Cell::text(r::value(cx, &line["detail"])),
                ],
            )
        })
        .collect();
    blocks.push(r::list(
        cx,
        "report-audit",
        P::ManageSectionAudit,
        &[P::ManageWhen, P::DeskWho, P::DeskWhat, P::ManageText],
        rows,
        false,
    ));
}
