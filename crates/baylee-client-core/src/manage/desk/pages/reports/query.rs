//! Personal views use the same query string in both administrations.
use central_api::reports::{ReportFilter, ReportSort};
use serde_json::{Value, json};
use url::form_urlencoded::{Serializer, parse};

pub(super) fn split(v: &Value) -> (Box<ReportFilter>, ReportSort, bool) {
    let mut fields = v.clone();
    let sort = serde_json::from_value(fields["sort"].take()).unwrap_or(ReportSort::Received);
    let descending = fields["dir"] != "asc";
    if let Some(obj) = fields.as_object_mut() {
        obj.remove("sort");
        obj.remove("dir");
    }
    (
        Box::new(serde_json::from_value(fields).unwrap_or_default()),
        sort,
        descending,
    )
}

const LIST: [(&str, &str); 3] = [
    ("status", "statuses"),
    ("kind", "kinds"),
    ("priority", "priorities"),
];
const IDS: [&str; 3] = ["assignee", "duplicate_of", "token"];
const WORDS: [&str; 10] = [
    "q",
    "from",
    "to",
    "channel",
    "gateway",
    "label",
    "reporter",
    "signature",
    "sort",
    "dir",
];

pub(super) fn encode(v: &Value) -> String {
    let mut out = Serializer::new(String::new());
    for (field, key) in LIST {
        if let Some(values) = v[key].as_array().filter(|a| !a.is_empty()) {
            out.append_pair(
                field,
                &values
                    .iter()
                    .map(|x| x.as_str().unwrap_or("none"))
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
    }
    for key in WORDS {
        if let Some(s) = v[key].as_str().filter(|s| !s.is_empty()) {
            out.append_pair(key, s);
        }
    }
    for key in IDS {
        if let Some(id) = super::super::records::id(&v[key]) {
            out.append_pair(key, &uuid::Uuid::from_bytes(id).simple().to_string());
        }
    }
    if v["unassigned"] == true {
        out.append_pair("assignee", "none");
    }
    if let Some(yes) = v["has_record"].as_bool() {
        out.append_pair("record", if yes { "yes" } else { "no" });
    }
    for key in ["unseen", "trash"] {
        if v[key] == true {
            out.append_pair(key, "1");
        }
    }
    out.finish()
}

pub(super) fn decode(query: &str) -> Option<Value> {
    let mut v = json!({});
    for (key, s) in parse(query.trim_start_matches('?').as_bytes()) {
        let key = key.as_ref();
        if let Some((_, field)) = LIST.iter().find(|(k, _)| *k == key) {
            v[*field] = Value::Array(
                s.split(',')
                    .map(|x| {
                        if x == "none" {
                            Value::Null
                        } else {
                            Value::from(x)
                        }
                    })
                    .collect(),
            );
        } else if key == "assignee" && s == "none" {
            v["unassigned"] = Value::Bool(true);
        } else if IDS.contains(&key) {
            v[key] = json!(uuid::Uuid::parse_str(&s).ok()?.into_bytes());
        } else if WORDS.contains(&key) {
            v[key] = Value::String(s.into_owned());
        } else if key == "record" {
            v["has_record"] = Value::Bool(s == "yes");
        } else if matches!(key, "unseen" | "trash") {
            v[key] = Value::Bool(s == "1");
        }
    }
    let mut fields = v.clone();
    fields.as_object_mut()?.remove("sort");
    fields.as_object_mut()?.remove("dir");
    serde_json::from_value::<ReportFilter>(fields)
        .ok()?
        .validate()
        .ok()?;
    Some(v)
}

#[test]
fn saved_views_round_trip_unicode_lists_null_and_direction() {
    let v = json!({"statuses":["new","resolved"],"priorities":[null,"high"],"sort":"priority","dir":"asc","assignee":[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16],"unseen":true,"q":"Luz & 花","has_record":false});
    assert_eq!(decode(&encode(&v)), Some(v));
}
