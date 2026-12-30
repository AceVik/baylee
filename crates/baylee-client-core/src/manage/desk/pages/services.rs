//! What the gateway is made of: its version, what becomes of a newer one and
//! the way back, its parts, and the builds its engines are of.
//!
//! The gateway starts no program itself. What starts one anew is ordered of
//! whoever does ([`Hands`]), and where nobody takes such an order the page says
//! so and leaves the button out.

use super::super::moments::seconds;
use super::super::orders::{Intent, update_mode};
use super::super::own::{Own, Restarts, order_named, refusal};
use super::super::wanted::Wanted;
use super::super::{Answered, Question};
use super::machine::part_name;
use super::{
    Act, Block, Cell, Column, Control, Cx, Page, Phrase, Row, State, Table, Tile, Tone, Weight,
};
use crate::manage::say;
use crate::manage::server::{
    CardTable, Hands, Server, UpdateMode, UpdateStage, UpdateTrouble, Updates,
};

/// How long it is told that an order was refused, in seconds.
const TOLD: u64 = 86_400;

fn ask(own: Own) -> Act {
    Act::Ask(Intent::Own(own))
}

pub(super) fn services(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    // The same answer the front page is drawn from.
    let Answered::Server(server) = cx.at_gateway(Question::Server { hours: 24 })? else {
        return Err(State::Loading);
    };
    let hands = server.hands.as_ref();
    let updates = server.updates.as_ref();
    let mut page = vec![Block::Tiles(tiles(cx, server))];
    if let Some(updates) = updates {
        update_controls(cx, updates, hands, controls);
        page.extend(waits(cx, updates));
        page.extend(held(cx, updates));
        page.extend(not_taken(cx, updates));
    }
    page.extend(refused(cx, hands, false));
    let missing = |phrase: Phrase| Block::Note(cx.text(phrase), Tone::Quiet);
    if let Some(hands) = hands {
        page.extend(
            updates
                .is_none()
                .then(|| missing(Phrase::ManageNoUpdatesHere)),
        );
        page.extend(
            hands
                .restarts
                .is_empty()
                .then(|| missing(Phrase::ManageNoRestartsHere)),
        );
    }
    page.push(Block::Table(parts(cx, server)));
    page.push(Block::Table(engines(cx, server)));
    Ok(page)
}

/// The version that runs, as the gateway names it.
fn version(cx: &Cx<'_>, server: &Server) -> Option<String> {
    let installed = server.updates.as_ref().map(|of| of.installed.clone());
    installed.filter(|of| !of.is_empty()).or_else(|| {
        let Some(Answered::Overview(overview)) = cx.know(&Wanted::Overview) else {
            return None;
        };
        let version = &overview.stats.gateway.build.version;
        (!version.is_empty()).then(|| version.clone())
    })
}

fn tiles(cx: &Cx<'_>, server: &Server) -> Vec<Tile> {
    let lang = cx.lang;
    let ago = |at: i64| Phrase::ManageAgo.fill(lang, &[&say::duration(lang, cx.clock.since(at))]);
    let started = seconds(&server.started_at).map(|at| {
        let at = cx.clock.moment(lang, at);
        Phrase::ManageSinceMoment.fill(lang, &[&at])
    });
    let runs = version(cx, server).unwrap_or_else(|| "\u{2013}".to_owned());
    let mut tiles = vec![Tile {
        note: started,
        ..Tile::new(cx.text(Phrase::ManageBuild), runs)
    }];
    if let Some(updates) = &server.updates {
        tiles.push(newer(cx, updates));
        let looked = updates.looked_at.as_deref().and_then(seconds);
        tiles.push(match looked {
            Some(at) => {
                Tile::new(cx.text(Phrase::ManageLastLook), ago(at)).noted(cx.clock.moment(lang, at))
            }
            None => Tile::new(
                cx.text(Phrase::ManageLastLook),
                cx.text(Phrase::ManageNeverLooked),
            ),
        });
        // A gateway from before there was a way back does not say so.
        if server.hands.is_some() {
            let label = cx.text(Phrase::ManageVersionBefore);
            tiles.push(match &updates.back {
                Some(back) => {
                    Tile::new(label, back.clone()).noted(cx.text(Phrase::ManageCanGoBack))
                }
                None => Tile::new(label, "\u{2013}").noted(cx.text(Phrase::ManageNoWayBack)),
            });
        }
    }
    tiles.extend(server.hands.as_ref().map(|hands| {
        let count = |count: usize| cx.count(u64::try_from(count).unwrap_or(u64::MAX));
        let tile = Tile::new(cx.text(Phrase::ManageGamesThen), count(hands.running));
        if hands.restarts.is_empty() {
            return tile;
        }
        let held_up = if hands.waits {
            Phrase::ManageRestartHeldUp
        } else {
            Phrase::ManageRestartAgainst
        };
        tile.noted(held_up.fill(lang, &[&count(hands.waited_for)]))
    }));
    tiles.extend(server.card_table.map(|table| card_table(cx, table)));
    tiles
}

/// What becomes of a newer version, and whether there is one.
fn newer(cx: &Cx<'_>, updates: &Updates) -> Tile {
    let lang = cx.lang;
    let tile = Tile::new(
        cx.text(Phrase::ManageUpdates),
        cx.text(update_mode(updates.mode)),
    );
    // Held back it is out as well: said together, as either alone would
    // contradict the other.
    if let Some(held) = &updates.held
        && updates.mode == UpdateMode::Install
        && updates.stage == UpdateStage::Idle
        && updates
            .available
            .as_ref()
            .is_none_or(|out| *out == held.version)
    {
        return tile.noted(Phrase::ManageUpdatesExcept.fill(lang, &[&held.version]));
    }
    // What nobody known signed is no version that is out.
    let out = updates.available.as_ref();
    if let Some(version) = out.filter(|_| updates.trouble != Some(UpdateTrouble::Unsigned)) {
        let (said, tone) = match updates.stage {
            UpdateStage::Asks => (Phrase::ManageUpdateAsks, Tone::Warn),
            UpdateStage::Ready => (Phrase::ManageUpdateReady, Tone::Plain),
            UpdateStage::Idle => (Phrase::ManageUpdateOut, Tone::Plain),
        };
        let latest = updates.installs_at.as_deref().and_then(seconds);
        let said = match latest.filter(|_| updates.stage == UpdateStage::Ready) {
            Some(at) => {
                Phrase::ManageUpdateReadyUntil.fill(lang, &[version, &cx.clock.moment(lang, at)])
            }
            None => said.fill(lang, &[version]),
        };
        return tile.noted(said).meant(tone);
    }
    if updates.mode == UpdateMode::Install && !updates.package {
        return tile.noted(cx.text(Phrase::ManageUpdatesOwnBuild));
    }
    if updates.mode == UpdateMode::Off || updates.looked_at.is_none() {
        return tile;
    }
    tile.noted(cx.text(Phrase::ManageNothingNewer))
}

/// The table decks are checked against. Without one the gateway checks no
/// deck and hosts no ranked game, which nothing else here would show.
fn card_table(cx: &Cx<'_>, table: CardTable) -> Tile {
    let lang = cx.lang;
    let trouble = table
        .retry_secs
        .map(|left| Phrase::ManageCardTableTrouble.fill(lang, &[&say::duration(lang, left)]));
    let tile = Tile::new(cx.text(Phrase::ManageCardTable), cx.count(table.cards));
    if table.cards == 0 {
        let why = trouble.unwrap_or_else(|| {
            cx.text(if table.kept {
                Phrase::ManageCardTableFills
            } else {
                Phrase::ManageCardTableByHand
            })
        });
        return tile.noted(why).meant(Tone::Bad);
    }
    if let Some(trouble) = trouble {
        return tile.noted(trouble).meant(Tone::Warn);
    }
    match table.age_secs {
        Some(age) => tile.noted(Phrase::ManageAgo.fill(lang, &[&say::duration(lang, age)])),
        None => tile,
    }
}

/// Why a newer version is not taken, and whether that asks anything of the
/// reader.
fn not_taken(cx: &Cx<'_>, updates: &Updates) -> Option<Block> {
    let (said, tone) = match updates.trouble? {
        UpdateTrouble::Program => (Phrase::ManageUpdateNeedsProgram, Tone::Warn),
        UpdateTrouble::Unsigned => (Phrase::ManageUpdateUnsigned, Tone::Quiet),
        UpdateTrouble::Other => return None,
    };
    let version = updates.available.as_ref()?;
    Some(Block::Note(said.fill(cx.lang, &[version]), tone))
}

/// The order that waits for running games.
fn waits(cx: &Cx<'_>, updates: &Updates) -> Option<Block> {
    let lang = cx.lang;
    let waiting = updates.waiting.as_ref()?;
    let said = match waiting.order.as_str() {
        "go_back" => {
            let until = waiting.until.as_ref();
            let until = until.map_or_else(
                || cx.text(Phrase::ManageUnknown),
                |at| cx.clock.said(lang, at),
            );
            Phrase::ManageBackWaits.fill(lang, &[&waiting.what, &until])
        }
        "restart_part" => {
            let part = part_name(cx, &waiting.what).unwrap_or_else(|| waiting.what.clone());
            Phrase::ManageRestartWaits.fill(lang, &[&part])
        }
        _ => return None,
    };
    Some(Block::Note(said, Tone::Warn))
}

/// The version an administrator holds back.
fn held(cx: &Cx<'_>, updates: &Updates) -> Option<Block> {
    let held = updates.held.as_ref()?;
    let mut said = Phrase::ManageWantUpdateHeld.fill(cx.lang, &[&held.version]);
    if let Some(since) = &held.since {
        let since = cx.clock.said(cx.lang, since);
        said.push_str(" \u{b7} ");
        said.push_str(&Phrase::ManageSinceMoment.fill(cx.lang, &[&since]));
    }
    Some(Block::Note(said, Tone::Warn))
}

/// Why the last order was not carried out: of a backup where `backup` says so,
/// else of any other.
pub(super) fn refused(cx: &Cx<'_>, hands: Option<&Hands>, backup: bool) -> Option<Block> {
    let refused = hands?.refused.as_ref()?;
    let at = seconds(&refused.at).filter(|at| cx.clock.since(*at) < TOLD)?;
    if (refused.order == "start_backup") != backup {
        return None;
    }
    let order = order_named(cx.lang, &refused.order);
    let what = Phrase::ManageHandsRefused.fill(cx.lang, &[&order, &cx.clock.moment(cx.lang, at)]);
    let why = refusal(cx.lang, &refused.why);
    Some(Block::Note(format!("{what} {why}"), Tone::Warn))
}

/// What can be done about the versions, as things are: only what is possible
/// now has a button.
fn update_controls(
    cx: &Cx<'_>,
    updates: &Updates,
    hands: Option<&Hands>,
    controls: &mut Vec<Control>,
) {
    let lang = cx.lang;
    let of = |phrase: Phrase, version: &String| phrase.fill(lang, &[version]);
    let asks = updates.stage == UpdateStage::Asks;
    if let Some(version) = updates.available.as_ref().filter(|_| asks) {
        let yes = Act::Ask(Intent::UpdateYes {
            version: version.clone(),
        });
        controls.push(
            Control::press(of(Phrase::ManageUpdateAsks, version), yes).weighing(Weight::First),
        );
    }
    let locked = || updates.locked.then(|| cx.text(Phrase::ManageUpdatesLocked));
    if let Some(hands) = hands.filter(|hands| hands.updates) {
        let games = hands.waited_for;
        if let Some(waiting) = &updates.waiting {
            if waiting.order == "go_back" {
                let stay = Own::Stay {
                    version: updates.installed.clone(),
                    back: waiting.what.clone(),
                };
                let text = of(Phrase::ManageStayWith, &updates.installed);
                controls.push(Control::press(text, ask(stay)).weighing(Weight::First));
            }
        } else {
            // One that is not Baylee's or needs another program cannot go in.
            let newer = updates.available.as_ref();
            let newer = newer.filter(|_| updates.package && updates.trouble.is_none());
            let held = updates.held.is_some();
            let by_itself = updates.mode == UpdateMode::Install && !held;
            if let Some(version) = newer.filter(|_| updates.mode != UpdateMode::Off) {
                if !asks && !by_itself && updates.stage == UpdateStage::Idle {
                    let install = Own::Install {
                        version: version.clone(),
                        games,
                    };
                    let text = of(Phrase::ManageInstallVersion, version);
                    controls.push(
                        Control::press(text, ask(install))
                            .weighing(Weight::First)
                            .unless(locked()),
                    );
                }
                if !held && (by_itself || updates.stage != UpdateStage::Idle) {
                    let hold = Own::Hold {
                        version: version.clone(),
                    };
                    let text = of(Phrase::ManageHoldVersion, version);
                    controls.push(Control::press(text, ask(hold)).unless(locked()));
                }
            }
        }
        let off = updates.mode == UpdateMode::Off;
        controls.push(
            Control::press(cx.text(Phrase::ManageUpdateLook), ask(Own::Look))
                .unless(off.then(|| cx.text(Phrase::ManageUpdatesAreOff))),
        );
    }
    controls.push(
        Control::press(
            cx.text(Phrase::ManageUpdatesSet),
            Act::Ask(Intent::Updates { mode: updates.mode }),
        )
        .unless(locked()),
    );
    // Apart from the others, behind them.
    let takes = hands.filter(|hands| hands.updates && updates.waiting.is_none());
    if let (Some(hands), Some(back)) = (takes, &updates.back) {
        let go = Own::Back {
            version: back.clone(),
            from: updates.installed.clone(),
            games: hands.waited_for,
        };
        controls.push(
            Control::press(of(Phrase::ManageGoBackTo, back), ask(go))
                .weighing(Weight::Danger)
                .unless(locked()),
        );
    }
}

/// The gateway and its parts, each with where it comes from and what to do
/// about it. Those two are the gateway's own sentences, as its log has them; a
/// part or a state this client has no word for is shown by the gateway's.
fn parts(cx: &Cx<'_>, server: &Server) -> Table {
    let itself = Row::new(
        "gateway",
        vec![
            Cell::text(cx.text(Phrase::ManageThisGateway)),
            Cell::text(cx.text(Phrase::ManagePartRunning)).meant(Tone::Good),
            version(cx, server).map_or_else(|| Cell::unknown(cx.lang), Cell::text),
        ],
    );
    let others = server.parts.iter().map(|part| {
        let name = part_name(cx, &part.part).unwrap_or_else(|| part.part.clone());
        let (state, tone) = match part.state.as_str() {
            "starting" => (cx.text(Phrase::ManagePartStarting), Tone::Warn),
            "running" => (cx.text(Phrase::ManagePartRunning), Tone::Good),
            "missing" => (cx.text(Phrase::ManagePartMissing), Tone::Bad),
            "off" => (cx.text(Phrase::ManagePartOff), Tone::Quiet),
            "yours" => (cx.text(Phrase::ManagePartYours), Tone::Plain),
            other => (other.to_owned(), Tone::Plain),
        };
        let set = part.set.as_ref().filter(|set| !set.is_empty());
        // Ranked games name settings for one reason alone, their door: that is
        // said in the reader's language, all else in the gateway's own words.
        let door = set.filter(|_| part.part == "ranked").map(|set| {
            cx.text(if set.contains("BAYLEE_AUTH_MODE=") {
                Phrase::ManageDoorShut
            } else {
                Phrase::ManageDoorNotAll
            })
        });
        let more = [Some(&part.source), door.as_ref().or(part.say.as_ref())]
            .into_iter()
            .flatten()
            .filter(|text| !text.is_empty())
            .map(String::as_str)
            .chain(set.into_iter().flat_map(|set| set.lines()))
            .collect::<Vec<_>>()
            .join(" · ");
        let more = begun(&more);
        let mut row = Row::new(
            part.part.clone(),
            vec![
                Cell::text(name),
                Cell::text(state).meant(tone),
                Cell::text(more),
            ],
        );
        row.presses.extend(set.map(|set| {
            Control::press(cx.text(Phrase::ManageCopySetting), Act::Words(set.clone()))
        }));
        row
    });
    let rows = std::iter::once(itself)
        .chain(others)
        .map(|mut row| {
            row.presses.extend(restart(cx, server, &row.key));
            row
        })
        .collect();
    Table {
        id: "parts",
        title: Some(cx.text(Phrase::ManageParts)),
        columns: vec![
            Column::text(cx.text(Phrase::ManagePart), 8.0),
            Column::text(cx.text(Phrase::ManageState), 5.0),
            Column::text(cx.text(Phrase::ManagePartFrom), 16.0).growing(3.0),
        ],
        rows,
        per_page: 12,
        ..Table::default()
    }
}

/// `text` with a capital: the gateway's sentences begin as in its log, small.
/// An address or a setting stays as it is.
fn begun(text: &str) -> String {
    let word = text.split_whitespace().next().unwrap_or_default();
    let mut letters = text.chars();
    match letters.next() {
        Some(first) if word.chars().all(char::is_alphabetic) => {
            first.to_uppercase().chain(letters).collect()
        }
        _ => text.to_owned(),
    }
}

/// The button that starts `part` anew, where somebody would.
fn restart(cx: &Cx<'_>, server: &Server, part: &str) -> Option<Control> {
    let hands = server.hands.as_ref()?;
    let part = Restarts::of(part).filter(|_| hands.restarts.iter().any(|of| of == part))?;
    let waiting = server
        .updates
        .as_ref()
        .is_some_and(|of| of.waiting.is_some());
    let games = u64::try_from(hands.waited_for).unwrap_or(u64::MAX);
    let off = if waiting {
        Some(cx.text(Phrase::ManageRefusedBusy))
    } else if !hands.waits && games > 0 {
        Some(Phrase::ManageRestartEnds.fill(cx.lang, &[&cx.count(games)]))
    } else {
        None
    };
    let order = Own::Restart {
        part,
        games: hands.waited_for,
    };
    Some(Control::press(cx.text(Phrase::ManageRestart), ask(order)).unless(off))
}

/// The engines by their build, where the gateway does not name them one by one.
fn engines(cx: &Cx<'_>, server: &Server) -> Table {
    let lang = cx.lang;
    let rows = server
        .engines
        .iter()
        .map(|engine| {
            Row::new(
                engine.build.clone().unwrap_or_default(),
                vec![
                    engine.build.as_ref().map_or_else(
                        || Cell::text(cx.text(Phrase::ManageNotRecorded)),
                        Cell::text,
                    ),
                    Cell::count(lang, u64::from(engine.engines)),
                    if engine.current {
                        Cell::text(cx.text(Phrase::ManageCurrentBuild)).meant(Tone::Good)
                    } else {
                        Cell::text(cx.text(Phrase::ManageOlderBuild)).meant(Tone::Quiet)
                    },
                ],
            )
        })
        .collect();
    Table {
        id: "engines",
        title: Some(cx.text(Phrase::ManageEngines)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageBuild), 7.0),
            Column::number(cx.text(Phrase::ManageRunningGames), 6.0),
            Column::text(cx.text(Phrase::ManageState), 7.0),
        ],
        rows,
        per_page: 6,
        searched: true,
        empty: Some(cx.text(Phrase::ManageNoEngine)),
        ..Table::default()
    }
}
