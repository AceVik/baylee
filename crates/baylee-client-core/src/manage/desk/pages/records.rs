//! A common measure for the new Central lists and their narrow views.
use super::{Block, Cell, Column, Cx, Fact, Phrase, Row, Table};
use crate::manage::central::{Id, handle, written};
use serde_json::Value;

pub(super) fn id(value: &Value) -> Option<Id> {
    serde_json::from_value(value.clone()).ok()
}

pub(super) fn name(value: &Value) -> String {
    handle(
        value["display_name"].as_str(),
        value["tag"].as_u64().and_then(|n| n.try_into().ok()),
    )
    .or_else(|| id(&value["id"]).map(written))
    .unwrap_or_else(|| "—".into())
}

pub(super) fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

pub(in crate::manage::desk) fn value(cx: &Cx<'_>, v: &Value) -> String {
    match v {
        Value::Null => "—".into(),
        Value::Bool(on) => cx.text(if *on {
            Phrase::ManageIsOn
        } else {
            Phrase::ManageIsOff
        }),
        Value::String(s) if s.trim().is_empty() => "—".into(),
        Value::Array(values) if values.is_empty() => "—".into(),
        Value::String(s) => s.clone(),
        Value::Array(values) => id(v).map_or_else(
            || {
                values
                    .iter()
                    .map(|x| value(cx, x))
                    .collect::<Vec<_>>()
                    .join(", ")
            },
            written,
        ),
        Value::Object(map) => map
            .iter()
            .map(|(key, v)| format!("{key} · {}", value(cx, v)))
            .collect::<Vec<_>>()
            .join("   "),
        Value::Number(n) => n.to_string(),
    }
}

pub(super) fn moment(cx: &Cx<'_>, v: &Value) -> String {
    v.as_i64()
        .map_or_else(|| "—".into(), |at| cx.clock.moment(cx.lang, at))
}

pub(super) fn facts(cx: &Cx<'_>, data: &[(&str, &Value)]) -> Block {
    Block::Facts(
        data.iter()
            .filter(|(_, v)| !v.is_null())
            .map(|(label, v)| Fact::new(*label, value(cx, v)))
            .collect(),
    )
}

pub(super) fn list(
    cx: &Cx<'_>,
    key: &'static str,
    title: Phrase,
    columns: &[Phrase],
    rows: Vec<Row>,
    more: bool,
) -> Block {
    let count = rows.len();
    let name = cx.text(title);
    let suffix = if more { "+" } else { "" };
    Block::Table(Table {
        id: key,
        title: Some(format!("{name} · {count}{suffix}")),
        columns: columns
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let col = Column::text(cx.text(*p), if i == 0 { 10.0 } else { 7.0 });
                if i >= 2 {
                    col.spare(u8::try_from(i).unwrap_or(u8::MAX))
                } else {
                    col
                }
            })
            .collect(),
        rows,
        searched: true,
        per_page: 8,
        more,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    })
}

pub(super) fn data(
    cx: &Cx<'_>,
    key: &'static str,
    title: Phrase,
    fields: &[(&str, Phrase)],
    values: &Value,
) -> Block {
    list(
        cx,
        key,
        title,
        &fields.iter().map(|(_, label)| *label).collect::<Vec<_>>(),
        items(values)
            .iter()
            .enumerate()
            .map(|(i, v)| {
                Row::new(
                    id(&v["id"]).map_or_else(|| i.to_string(), written),
                    fields
                        .iter()
                        .map(|(key, _)| {
                            let item = &v[*key];
                            Cell::text(if (key.ends_with("_at") || *key == "at") && item.is_i64() {
                                moment(cx, item)
                            } else {
                                value(cx, item)
                            })
                        })
                        .collect(),
                )
            })
            .collect(),
        false,
    )
}
