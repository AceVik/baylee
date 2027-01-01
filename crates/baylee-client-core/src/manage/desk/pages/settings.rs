//! What is set at the gateway: its maintenance, limits and switches, the
//! language models its seat agents offer, the database's upkeep, and whether
//! what only its operator sets is set.

use super::super::moments::seconds;
use super::super::orders::Intent;
use super::super::own::{self, Own};
use super::super::{Answered, Question};
use super::{
    Act, Block, Cell, Column, Control, Cx, Page, Phrase, Row, State, Table, Tile, Tone, Weight,
    danger, halves,
};
use crate::i18n::Lang;
use crate::manage::settings::{
    Limit, Log, Maintenance, Model, Operators, Settings, Switch, Upkeep,
};

fn ask(own: Own) -> Act {
    Act::Ask(Intent::Own(own))
}

pub(super) fn settings(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let Answered::Settings(set) = cx.at_gateway(Question::Settings)? else {
        return Err(State::Loading);
    };
    let Settings {
        maintenance,
        limits,
        switches,
        upkeep,
        log,
        models,
        operators,
        ..
    } = &**set;
    controls.push(if let Some(plan) = &maintenance.planned {
        let end = if plan.plan.is_empty() {
            Own::EndMaintenance
        } else {
            Own::DropPlan(plan.plan.clone())
        };
        danger(cx, Phrase::ManageMaintenanceEnd, ask(end))
    } else {
        Control::press(
            cx.text(Phrase::ManageMaintenancePlan),
            ask(Own::Maintenance {
                ends: maintenance.ends,
                stays: maintenance.stays,
            }),
        )
        .weighing(Weight::First)
    });
    if let Some(mode) = crate::manage::ordered::mode(&set.sign_in) {
        if maintenance.planned.is_none() {
            controls.push(Control::press(
                cx.text(Phrase::ManageDated),
                ask(Own::Plan {
                    ends: maintenance.ends,
                    stays: maintenance.stays,
                    hour: cx.clock.at_the_hour(),
                }),
            ));
        }
        controls.insert(
            0,
            Control::press(cx.text(Phrase::ManagePartDoor), ask(Own::SignIn(mode))).unless(
                set.sign_in_locked
                    .then(|| cx.text(Phrase::ManageRefusedOperator)),
            ),
        );
    }
    let operated = Block::Table(operated(cx, operators));
    let last = if log.parts.is_empty() {
        operated
    } else {
        halves(Block::Table(logged(cx, log)), operated)
    };
    Ok(vec![
        Block::Tiles(tiles(cx, maintenance)),
        Block::Table(limited(cx, limits)),
        halves(
            Block::Table(switched(cx, switches)),
            Block::Table(tidied(cx, upkeep)),
        ),
        Block::Table(modelled(cx, models)),
        last,
    ])
}

/// The maintenance, and what one would do to the games of this moment.
fn tiles(cx: &Cx<'_>, of: &Maintenance) -> Vec<Tile> {
    let maintenance = match &of.planned {
        None => Tile::new(
            cx.text(Phrase::ManageWeightMaintenance),
            cx.text(Phrase::ManageNonePlanned),
        ),
        Some(planned) => {
            let [from, to] = [&planned.begins, &planned.ends].map(|at| cx.clock.said(cx.lang, at));
            let games = if planned.end_games {
                Phrase::ManageGamesEnd
            } else {
                Phrase::ManageGamesKept
            };
            let begun = seconds(&planned.begins).is_some_and(|at| at <= cx.clock.now);
            Tile::new(
                cx.text(Phrase::ManageWeightMaintenance),
                Phrase::ManageFromTo.fill(cx.lang, &[&from, &to]),
            )
            .noted(format!(
                "{}: {}",
                cx.text(Phrase::ManageGamesThen),
                cx.text(games)
            ))
            .meant(if begun { Tone::Warn } else { Tone::Plain })
        }
    };
    vec![
        maintenance,
        Tile::new(cx.text(Phrase::ManageCanEnd), cx.count(of.ends))
            .noted(cx.text(Phrase::ManageCanEndNote)),
        Tile::new(cx.text(Phrase::ManageAlwaysStay), cx.count(of.stays))
            .noted(cx.text(Phrase::ManageAlwaysStayNote)),
    ]
}

/// Who has it so, and since when.
fn hand(cx: &Cx<'_>, locked: bool, by: Option<&String>, since: Option<&String>) -> Cell {
    if locked {
        return Cell {
            hint: Some(cx.text(Phrase::ManageOperatorSetIt)),
            ..Cell::text(cx.text(Phrase::ManageTheOperator))
        };
    }
    let said: Vec<String> = by
        .cloned()
        .into_iter()
        .chain(since.map(|at| cx.clock.said(cx.lang, at)))
        .collect();
    if said.is_empty() {
        Cell::unknown(cx.lang)
    } else {
        Cell::text(said.join(" · "))
    }
}

/// Why the operator's own setting is not to be changed.
fn kept(cx: &Cx<'_>, locked: bool) -> Option<String> {
    locked.then(|| cx.text(Phrase::ManageOperatorSetIt))
}

fn limited(cx: &Cx<'_>, limits: &[Limit]) -> Table {
    let lang = cx.lang;
    let said = |key: &str, value: Option<u64>| {
        #[expect(clippy::cast_precision_loss, reason = "a count, to be sorted by")]
        let by = value.map_or(f64::INFINITY, |value| value as f64);
        Cell::number(own::limited(lang, key, value), by)
    };
    let rows = limits
        .iter()
        .map(|limit| {
            let now = limit.now.map_or_else(
                || Cell::unknown(lang),
                |now| {
                    let cell = Cell::count(lang, now);
                    #[expect(clippy::cast_precision_loss, reason = "a share of a limit")]
                    match limit.value {
                        Some(most) if most > 0 => cell.barred(now as f64 / most as f64),
                        _ => cell,
                    }
                },
            );
            let mut row = Row::new(
                limit.key.clone(),
                vec![
                    Cell::text(own::limit(lang, &limit.key)),
                    said(&limit.key, limit.value),
                    now,
                    said(&limit.key, Some(limit.usual.into())),
                    hand(cx, limit.locked, limit.by.as_ref(), limit.since.as_ref()),
                ],
            );
            row.presses.push(
                Control::press(
                    cx.text(Phrase::ManageSet),
                    ask(Own::Limit {
                        key: limit.key.clone(),
                        value: limit.value,
                        range: [limit.least, limit.most, limit.usual],
                    }),
                )
                .unless(kept(cx, limit.locked)),
            );
            row
        })
        .collect();
    Table {
        id: "limits",
        title: Some(cx.text(Phrase::ManageLimits)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageSetting), 12.0).growing(2.0),
            Column::number(cx.text(Phrase::ManageValue), 6.0),
            Column::number(cx.text(Phrase::ManageRunningNow), 5.0).spare(1),
            Column::number(cx.text(Phrase::ManageUsual), 6.0).spare(3),
            Column::text(cx.text(Phrase::ManageBy), 8.0).spare(2),
        ],
        rows,
        per_page: 12,
        ..Table::default()
    }
}

/// On or off, in words and a tone.
fn stands(cx: &Cx<'_>, on: bool) -> Cell {
    if on {
        Cell::text(cx.text(Phrase::ManageIsOn)).meant(Tone::Good)
    } else {
        Cell::text(cx.text(Phrase::ManageIsOff)).meant(Tone::Quiet)
    }
}

/// The button that switches what is `on` off, and the other way about.
fn other_way(cx: &Cx<'_>, on: bool, own: Own) -> Control {
    if on {
        danger(cx, Phrase::ManageSwitchOff, ask(own))
    } else {
        Control::press(cx.text(Phrase::ManageSwitchOn), ask(own))
    }
}

fn switched(cx: &Cx<'_>, switches: &[Switch]) -> Table {
    let rows = switches
        .iter()
        .map(|switch| {
            let mut row = Row::new(
                switch.key.clone(),
                vec![
                    Cell::text(own::switch(cx.lang, &switch.key)),
                    stands(cx, switch.on),
                    // When is on the audit's page; here is no room for it.
                    hand(cx, switch.locked, switch.by.as_ref(), None),
                ],
            );
            let turn = Own::Switch {
                key: switch.key.clone(),
                on: !switch.on,
            };
            row.presses
                .push(other_way(cx, switch.on, turn).unless(kept(cx, switch.locked)));
            row
        })
        .collect();
    Table {
        id: "switches",
        title: Some(cx.text(Phrase::ManageSwitches)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageSetting), 13.0).growing(2.0),
            Column::text(cx.text(Phrase::ManageState), 4.0).growing(0.3),
            Column::text(cx.text(Phrase::ManageBy), 6.5).spare(1),
        ],
        rows,
        per_page: 8,
        ..Table::default()
    }
}

fn tidied(cx: &Cx<'_>, upkeep: &Upkeep) -> Table {
    let lang = cx.lang;
    let rows = upkeep
        .tasks
        .iter()
        .map(|task| {
            let running = upkeep
                .running
                .as_ref()
                .is_some_and(|now| now.task == task.key);
            let (how, tone) = match task.done {
                _ if running => (Phrase::ManageRunningNow, Tone::Good),
                None => (Phrase::ManageNotYetRun, Tone::Quiet),
                Some(true) => (Phrase::ManageRunDone, Tone::Plain),
                Some(false) => (Phrase::ManageRunFailed, Tone::Bad),
            };
            let last = task.last.as_ref().map_or_else(
                || Cell::unknown(lang),
                |at| {
                    #[expect(clippy::cast_precision_loss, reason = "a moment, to be sorted by")]
                    let by = seconds(at).unwrap_or(0) as f64;
                    Cell::ordered(cx.clock.said(lang, at), by)
                },
            );
            let mut row = Row::new(
                task.key.clone(),
                vec![
                    Cell::text(own::task(lang, &task.key)),
                    Cell::text(cx.text(how)).meant(tone),
                    last,
                ],
            );
            let why = if upkeep.running.is_some() {
                Some(Phrase::ManageOneAtATime)
            } else if task.possible {
                None
            } else {
                Some(Phrase::ManageRecordsGone)
            };
            row.presses.push(
                Control::press(
                    cx.text(Phrase::ManageStart),
                    ask(Own::Upkeep {
                        task: task.key.clone(),
                        took_ms: task.took_ms,
                    }),
                )
                .unless(why.map(|why| cx.text(why))),
            );
            row
        })
        .collect();
    Table {
        id: "upkeep",
        title: Some(cx.text(Phrase::ManageUpkeep)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageTask), 10.0).growing(2.0),
            Column::text(cx.text(Phrase::ManageState), 5.0).growing(0.3),
            Column::text(cx.text(Phrase::ManageLastRun), 6.0).spare(1),
        ],
        rows,
        per_page: 8,
        ..Table::default()
    }
}

fn logged(cx: &Cx<'_>, log: &Log) -> Table {
    let rows = log
        .parts
        .iter()
        .map(|part| {
            let raised = log.raised.as_ref().filter(|raised| raised.part == *part);
            let stands = raised.map_or_else(
                || Cell::text(cx.text(Phrase::ManageLogUsual)).meant(Tone::Quiet),
                |raised| {
                    let until = cx.clock.said(cx.lang, &raised.until);
                    Cell::text(Phrase::ManageLogUntil.fill(cx.lang, &[&until])).meant(Tone::Warn)
                },
            );
            let mut row = Row::new(
                part.clone(),
                vec![Cell::text(own::log(cx.lang, part)), stands],
            );
            row.presses.push(Control::press(
                cx.text(Phrase::ManageLogRaise),
                ask(Own::Log { part: part.clone() }),
            ));
            row
        })
        .collect();
    Table {
        id: "log",
        title: Some(cx.text(Phrase::ManageLogDetail)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageLogPart), 13.0).growing(2.0),
            Column::text(cx.text(Phrase::ManageState), 7.0).growing(0.3),
        ],
        rows,
        per_page: 8,
        ..Table::default()
    }
}

/// How a model stands, from the seat agent's own word.
fn model_state(lang: Lang, state: &str) -> Cell {
    let (phrase, tone) = match state {
        "available" => (Phrase::ManageModelReady, Tone::Good),
        "busy" => (Phrase::ManageModelBusy, Tone::Good),
        "probing" => (Phrase::ManageModelProbing, Tone::Plain),
        "exhausted" => (Phrase::ManageModelExhausted, Tone::Warn),
        "needs_login" => (Phrase::ManageModelLogin, Tone::Warn),
        "failing" => (Phrase::ManageModelFailing, Tone::Bad),
        "disabled" => (Phrase::ManageIsOff, Tone::Quiet),
        other => return Cell::text(other),
    };
    Cell::text(phrase.text(lang)).meant(tone)
}

fn modelled(cx: &Cx<'_>, models: &[Model]) -> Table {
    let rows = models
        .iter()
        .map(|model| {
            let mut row = Row::new(
                format!("{}/{}", model.host, model.profile),
                vec![
                    Cell::text(model.name.clone()),
                    Cell::text(model.host.clone()),
                    model_state(cx.lang, &model.state),
                    Cell::count(cx.lang, model.games.into()),
                ],
            );
            let turn = Own::Model {
                host: model.host.clone(),
                profile: model.profile.clone(),
                name: model.name.clone(),
                enabled: !model.enabled,
            };
            row.presses.push(other_way(cx, model.enabled, turn));
            row
        })
        .collect();
    Table {
        id: "models",
        title: Some(cx.text(Phrase::ManageModels)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageAiModel), 8.0).growing(1.5),
            Column::text(cx.text(Phrase::ManageSeatAgent), 5.0)
                .growing(0.6)
                .spare(2),
            Column::text(cx.text(Phrase::ManageState), 5.0).growing(0.6),
            Column::number(cx.text(Phrase::ManageGames), 4.0).spare(1),
        ],
        rows,
        per_page: 8,
        empty: Some(cx.text(Phrase::ManageNoModels)),
        ..Table::default()
    }
}

fn operated(cx: &Cx<'_>, operators: &[Operators]) -> Table {
    let rows = operators
        .iter()
        .map(|of| {
            let state = if of.set {
                Cell::text(cx.text(Phrase::ManageIsSet))
            } else {
                Cell::text(cx.text(Phrase::ManageNotSet)).meant(Tone::Quiet)
            };
            Row::new(of.name.clone(), vec![Cell::text(of.name.clone()), state])
        })
        .collect();
    Table {
        id: "operators",
        title: Some(cx.text(Phrase::ManageOperators)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageSetting), 12.0).growing(2.0),
            Column::text(cx.text(Phrase::ManageState), 5.0).growing(0.3),
        ],
        rows,
        per_page: 8,
        ..Table::default()
    }
}
