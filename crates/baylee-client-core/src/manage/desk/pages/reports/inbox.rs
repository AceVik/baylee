use super::super::records as r;
use super::{
    Act, Answered, AtCentral, Block, Cell, Column, Control, Cx, Detail, Id, Page, Phrase, Report,
    Row, State, Tone, Wanted, kind, model, priority, query, report_state, tone, written,
};
use crate::manage::desk::office::{Form, Kind, Private};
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
        P::BrowseFilter,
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
            row.presses.push(Control::press(
                if selected {
                    "✓".into()
                } else {
                    cx.text(P::CentralSelect)
                },
                Act::Mark(report.id),
            ));
            row.presses
                .push(seen(cx, &[report.id], entry["seen"] != true));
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
            P::ManageReportAuthor,
            P::ManageNotes,
        ],
        rows,
        more,
    );
    if let Block::Table(t) = &mut table {
        t.total = Some(total);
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
        edits(cx, &mut blocks, &marked, None, v["trash"] == true);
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
        ("reporter", P::ManageReportAuthor),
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
    for (key, path, label) in [
        ("from", "/from", P::ManageFirstTime),
        ("to", "/to", P::CentralUntil),
    ] {
        let mut next = v.clone();
        next[key] = v[key].clone();
        dates.push(
            Form::new(label, cx.text(P::ManageSectionReports), next)
                .field(path, label, Kind::Date, 10)
                .filter("reports")
                .button(cx),
        );
    }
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
    for (group, key, title) in [
        ("statuses", "statuses", P::ManageState),
        ("kinds", "kinds", P::ManageKind),
        ("priorities", "priorities", P::ManagePriority),
        ("assignees", "assignee", P::CentralAssignee),
        ("labels", "label", P::ManageLabels),
        ("gateways", "gateway", P::ManageOneGateway),
        ("tokens", "token", P::CentralToken),
        ("channels", "channel", P::ManageDoor),
        ("reporters", "reporter", P::ManageReportAuthor),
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
                        Cell::text(r::value(cx, val)),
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

fn views(cx: &Cx<'_>, v: &Value) -> Page {
    let result = cx.read(Ask::ReportViews {}, "report_views")?;
    let query = query::encode(v);
    let save = Form::new(
        P::CentralSave,
        if query.is_empty() {
            cx.text(P::BrowseAll)
        } else {
            query.clone()
        },
        json!({"change":"save_report_view","name":null,"query":query}),
    )
    .field("/name", P::RowDisplayName, Kind::Text, 80)
    .button(cx);
    let rows = r::items(&result["views"])
        .iter()
        .filter_map(|view| {
            let id = r::id(&view["id"])?;
            let name = view["name"].as_str()?;
            let query = view["query"].as_str()?;
            let mut row = Row::new(written(id), vec![Cell::text(name), Cell::text(query)]);
            row.opens = query::decode(query).map(choice);
            row.presses.push(
                Form::new(
                    P::ManageRemove,
                    name,
                    json!({"change":"delete_report_view","view":id}),
                )
                .require(name)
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
            &[P::RowDisplayName, P::BrowseFilter],
            rows,
            false,
        ),
    ])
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
                            ["message", "count", "open", "location"]
                                .map(|k| Cell::text(r::value(cx, &g[k])))
                                .into(),
                        )
                        .opening(choice(next))
                    })
                    .collect();
                r::list(
                    cx,
                    "crashes",
                    P::CentralCrashes,
                    &[
                        P::ManageText,
                        P::ManageSectionReports,
                        P::ManageReportNew,
                        P::ManageReportCrash,
                    ],
                    rows,
                    false,
                )
            }),
    ));
    for (ask, answer, key, title, fields) in [
        (
            Ask::ReportStats {},
            "report_stats",
            "days",
            P::ManageSectionStatistics,
            [
                ("day", P::ManageDay),
                ("kind", P::ManageKind),
                ("count", P::ManageSectionReports),
            ],
        ),
        (
            Ask::ReportAdmins {},
            "report_admins",
            "admins",
            P::CentralAdmin,
            [
                ("display_name", P::RowDisplayName),
                ("tag", P::CentralTag),
                ("id", P::CentralAssignee),
            ],
        ),
    ] {
        blocks.push(super::super::part(
            cx.read(ask, answer)
                .map(|a| r::data(cx, key, title, &fields, &a[key])),
        ));
    }
    blocks
}

fn targets(ids: &[Id]) -> String {
    ids.iter()
        .copied()
        .map(written)
        .collect::<Vec<_>>()
        .join(" · ")
}

fn seen(cx: &Cx<'_>, ids: &[Id], mark: bool) -> Control {
    Form::new(
        if mark {
            P::CentralSeen
        } else {
            P::CentralMarkUnread
        },
        targets(ids),
        json!({"change":"set_reports_seen","reports":ids,"seen":mark}),
    )
    .button(cx)
}

fn edits(cx: &Cx<'_>, blocks: &mut Vec<Block>, ids: &[Id], revision: Option<u32>, trash: bool) {
    let target = targets(ids);
    let mut buttons = vec![];
    for (label, key, path, bulk_path, kind) in [
        (
            P::ManageState,
            "status",
            "/patch/status",
            "/bulk/change/status",
            Kind::Text,
        ),
        (
            P::ManagePriority,
            "priority",
            "/patch/priority",
            "/bulk/change/priority",
            Kind::Optional,
        ),
        (
            P::CentralAssignee,
            "assignee",
            "/patch/assignee",
            "/bulk/change/assignee",
            Kind::Id,
        ),
        (
            P::ManageLabels,
            "labels",
            "/patch/labels",
            "/bulk/change/labels",
            Kind::Labels,
        ),
        (
            P::ManageIssue,
            "issue",
            "/patch/issue",
            "/bulk/change/issue",
            Kind::Issue,
        ),
        (
            P::ManageReportDuplicate,
            "duplicate_of",
            "/patch/duplicate_of",
            "/bulk/change/duplicate_of",
            Kind::Id,
        ),
    ] {
        let form = if revision.is_some() {
            if key == "status" {
                continue;
            }
            Form::new(label,&target,json!({"change":"set_report","report":ids[0],"expected_revision":revision,"patch":{(key):null}})).field(path,label,kind,600)
        } else {
            if key == "labels" {
                for (field, selector, symbol) in [
                    ("labels_add", "/bulk/change/labels_add", "+"),
                    ("labels_remove", "/bulk/change/labels_remove", "−"),
                ] {
                    let form=Form::new(label,format!("{symbol} {} · {target}",cx.text(label)),json!({"change":"reports_bulk","reports":ids,"bulk":{"do":"change","change":{(field):[]}}})).field(selector,label,kind,600);
                    let mut button = form.button(cx);
                    if let Control::Press { text, .. } = &mut button {
                        text.insert_str(0, symbol);
                    }
                    buttons.push(button);
                }
                continue;
            }
            Form::new(label,&target,json!({"change":"reports_bulk","reports":ids,"bulk":{"do":"change","change":{(key):null}}})).field(bulk_path,label,kind,600)
        };
        buttons.push(form.button(cx));
    }
    blocks.push(Block::Controls(buttons));
    let mut actions = vec![];
    for (op, title) in [
        ("trash", P::CentralTrashIt),
        ("restore", P::CentralRestore),
        ("purge", P::CentralPurge),
    ] {
        if trash == (op == "trash") {
            continue;
        }
        let body = if revision.is_some() {
            json!({"change":format!("{op}_report"),"report":ids[0]})
        } else {
            json!({"change":"reports_bulk","reports":ids,"bulk":{"do":op}})
        };
        let mut form = Form::new(title, &target, body);
        if op != "restore" {
            form = form.require(written(ids[0]));
        }
        actions.push(form.button(cx));
    }
    blocks.push(Block::Controls(actions));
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
    blocks.push(r::facts(
        cx,
        &[
            (&cx.text(P::ManageReportAuthor), &summary["reporter"]),
            (&cx.text(P::CentralAssignee), &summary["assignee"]),
            (&cx.text(P::ManageReportDuplicate), &summary["duplicate_of"]),
            (&cx.text(P::ManageDoor), &summary["channel"]),
            (&cx.text(P::ManageOneGateway), &report["gateway_url"]),
        ],
    ));
    edits(
        cx,
        &mut blocks,
        &[id],
        Some(page.report.revision),
        !summary["deleted_at"].is_null(),
    );
    history(cx, id, report, &mut blocks);
    blocks.push(Block::Note(cx.text(P::CentralKeys), Tone::Quiet));
    Ok(blocks)
}

fn history(cx: &Cx<'_>, id: Id, report: &Value, blocks: &mut Vec<Block>) {
    for note in r::items(&report["notes"]) {
        let Some(key) = r::id(&note["id"]) else {
            continue;
        };
        let author = r::value(
            cx,
            if note["token"].is_null() {
                &note["author"]
            } else {
                &note["token"]
            },
        );
        blocks.push(Block::Heading(format!(
            "{author} · {}",
            r::moment(cx, &note["at"])
        )));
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
                format!("{} · {}", written(id), written(key)),
                json!({"change":"remove_report_note","report":id,"note":key}),
            )
            .require(written(key))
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
    blocks.push(r::data(
        cx,
        "report-audit",
        P::ManageSectionAudit,
        &[
            ("at", P::ManageReceivedAt),
            ("action", P::ManageOtherAction),
            ("actor", P::CentralAdmin),
            ("token", P::CentralToken),
            ("detail", P::ManageText),
        ],
        &report["audit"],
    ));
}
