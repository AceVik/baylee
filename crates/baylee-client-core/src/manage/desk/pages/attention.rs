//! Central's first page. Keep each destination in place as the answers arrive.
use super::{Act, Block, Control, Cx, Phrase as P, Section, State, Tone, seasons};
use crate::manage::central::Answer;
use crate::manage::desk::{Answered, AtCentral, office::Private, sheet::Want};
use central_api::{
    admin::client::Ask,
    reports::{ReportFilter, ReportSort},
};
use serde_json::json;

fn unread(cx: &Cx<'_>) -> Result<u64, State> {
    let a = cx.read(
        Ask::ReportList {
            filter: Box::new(ReportFilter {
                unseen: true,
                ..Default::default()
            }),
            sort: ReportSort::Received,
            descending: true,
            limit: 1,
            offset: 0,
        },
        "report_list",
    )?;
    a["total"].as_u64().ok_or_else(|| unknown(cx))
}

fn failures(cx: &Cx<'_>) -> Result<u64, State> {
    let a = cx.read(Ask::Service {}, "service")?;
    a["status"]["mail"]
        .as_array()
        .and_then(|rows| {
            rows.iter()
                .try_fold(0_u64, |n, row| n.checked_add(row[3].as_u64()?))
        })
        .ok_or_else(|| unknown(cx))
}

fn unknown(cx: &Cx<'_>) -> State {
    State::Refused(cx.text(P::ManageNotThereYet), false)
}

pub(super) fn today(cx: &Cx<'_>) -> Vec<Block> {
    let mut wants = Vec::new();
    let mut loading = true;
    let mut retry = None;
    let mut answered = false;
    let mut line = |label: P, section: Section, value: Result<(String, Tone), State>| {
        loading &= matches!(value, Err(State::Loading));
        let (text, tone) = match value {
            Ok(pair) => {
                answered = true;
                pair
            }
            Err(State::Loading) => (cx.text(P::ManageReading), Tone::Quiet),
            Err(State::Refused(text, true)) => {
                retry = Some(State::Refused(text.clone(), true));
                (text, Tone::Quiet)
            }
            Err(State::Refused(text, false) | State::Empty(text)) => (text, Tone::Quiet),
        };
        let act = if section == Section::Reports {
            Act::Criteria("reports", Private(json!({"unseen":true})))
        } else {
            Act::Section(section)
        };
        wants.push(Want {
            text: format!("{} · {text}", cx.text(label)),
            tone,
            since: None,
            press: Some(Control::press(section.name(cx.lang), act)),
        });
    };
    let count = |n| (cx.count(n), if n == 0 { Tone::Good } else { Tone::Warn });
    line(P::CentralUnread, Section::Reports, unread(cx).map(count));
    let overview = cx.at_central(AtCentral::Overview).and_then(|answer| {
        if let Answered::Central(a) = answer
            && let Answer::Overview { overview } = &**a
        {
            return Ok(overview);
        }
        Err(unknown(cx))
    });
    line(
        P::ManagePending,
        Section::Gateways,
        overview.clone().map(|o| count(o.gateways_pending)),
    );
    line(
        P::CentralSilent,
        Section::Gateways,
        overview.map(|o| count(o.gateways_approved.saturating_sub(o.gateways_online))),
    );
    let calendar = seasons::calendar(cx);
    for (kind, label) in [("daily", P::ChallengeDaily), ("weekly", P::ChallengeWeekly)] {
        let left = calendar.clone().and_then(|c| {
            let item = c
                .stock
                .iter()
                .find(|s| s.kind == kind)
                .ok_or_else(|| unknown(cx))?;
            let tile = seasons::stock(cx, item);
            Ok((
                if item.until.is_some() {
                    tile.value
                } else {
                    cx.text(P::ManageNoneReady)
                },
                tile.tone,
            ))
        });
        line(label, Section::Seasons, left);
    }
    line(P::CentralMail, Section::Service, failures(cx).map(count));
    if loading {
        vec![Block::State(State::Loading)]
    } else if let Some(state) = retry {
        let mut blocks = Vec::new();
        if answered {
            blocks.push(Block::Wants(wants));
        }
        blocks.push(Block::State(state));
        blocks
    } else {
        vec![Block::Wants(wants)]
    }
}
