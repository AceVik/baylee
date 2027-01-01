//! Observed website registrations. A suppressed group has no share.
use super::{
    Block, Cell, Control, Cx, Hue, Page, Phrase as P, Plot, Row, Series, Shape, State, Tile, Tone,
    by_day, central, records, words as w,
};
use central_api::admin::client::Ask;
use serde_json::Value;

pub(super) fn page(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    controls.push(cx.parts(&[P::ManageRegistrations, P::ManageCountries]));
    if cx.part() == 1 {
        return central::countries(cx);
    }
    let answer = match cx.read(Ask::Registrations { days: cx.desk.days }, "registrations") {
        Err(State::Refused(_, false)) => {
            return Ok(vec![Block::Note(
                cx.text(P::CentralUnavailable),
                Tone::Quiet,
            )]);
        }
        answer => answer?,
    };
    let groups = records::items(&answer["groups"]);
    if groups.is_empty() {
        return Ok(vec![Block::State(State::Empty(
            cx.text(P::ManageNothingYet),
        ))]);
    }
    let mut page = vec![Block::Tiles(
        [
            ("registered", P::ManageRegistrations),
            ("signed_in", P::ManageSignIns),
            ("played", P::ManageKindRanked),
            ("fifth", P::CentralFifth),
        ]
        .map(|(key, label)| {
            let number = groups
                .iter()
                .find(|g| g["dimension"] == key)
                .map_or_else(|| cx.text(P::ManageNotRecorded), |g| count(cx, g));
            Tile::new(cx.text(label), number)
        })
        .into(),
    )];
    retention(cx, groups, &mut page);
    shares(cx, groups, &mut page);
    Ok(page)
}

fn retention(cx: &Cx<'_>, groups: &[Value], page: &mut Vec<Block>) {
    let mut weeks: Vec<_> = groups
        .iter()
        .filter(|g| g["dimension"] == "week")
        .filter_map(|g| g["value"].as_str())
        .collect();
    weeks.sort_unstable();
    if !weeks.is_empty() {
        let series = [
            ("week", cx.text(P::ManageRegistrations), Hue::One),
            ("day1", "D+1".into(), Hue::Two),
            ("day7", "D+7".into(), Hue::Three),
            ("day30", "D+30".into(), Hue::Four),
        ]
        .map(|(key, name, hue)| Series {
            name,
            hue,
            values: weeks
                .iter()
                .map(|week| {
                    groups
                        .iter()
                        .find(|g| g["dimension"] == key && g["value"] == *week)?
                        .get("count")?
                        .as_f64()
                })
                .collect(),
        });
        page.push(Block::Plot(Plot {
            series: series.into(),
            shape: Shape::Lines,
            ..by_day(
                cx,
                "returns",
                P::ManageRetention,
                weeks
                    .iter()
                    .map(|w| (w.to_string(), w.to_string()))
                    .collect(),
            )
        }));
    }
}

fn shares(cx: &Cx<'_>, groups: &[Value], page: &mut Vec<Block>) {
    let total = groups
        .iter()
        .find(|g| g["dimension"] == "registered")
        .and_then(|g| g["count"].as_f64())
        .filter(|n| *n > 0.);
    for (key, label) in [
        ("country", P::ManageCountry),
        ("language", P::Language),
        ("age", P::CentralAge),
        ("source", P::CentralSource),
        ("campaign", P::CentralCampaign),
        ("host", P::CentralReferral),
        ("system", P::ManageSystem),
    ] {
        let rows: Vec<_> = groups
            .iter()
            .filter(|g| g["dimension"] == key)
            .map(|g| {
                let name = g["value"].as_str().map_or_else(
                    || cx.text(P::ManageNotRecorded),
                    |code| called(cx, key, code),
                );
                let share = g["count"].as_f64().zip(total).map(|(n, all)| n / all);
                Row::new(
                    &name,
                    vec![
                        Cell::text(&name),
                        Cell::text(count(cx, g)),
                        Cell::share(cx.lang, share),
                    ],
                )
            })
            .collect();
        if !rows.is_empty() {
            page.push(records::list(
                cx,
                key,
                label,
                &[label, P::ManageAccounts, P::ManageShare],
                rows,
                false,
            ));
        }
    }
}

/// A group's code as it is read.
fn called(cx: &Cx<'_>, dimension: &str, code: &str) -> String {
    match dimension {
        "language" => w::language(&Value::from(code)),
        "source" => w::source(cx, code),
        "system" => w::system(code),
        _ => code.to_owned(),
    }
}

fn count(cx: &Cx<'_>, g: &Value) -> String {
    g["count"]
        .as_u64()
        .map_or_else(|| cx.text(P::ManageFewerThanFive), |n| cx.count(n))
}
