//! Central's accounts and the AI players of the ladder.

use super::super::central_orders::AtCentral as Order;
use super::super::orders::{Intent, settings};
use super::super::wanted::{AtCentral, Wanted};
use super::super::{Answered, Detail};
use super::ladder::{self, account as open_account};
use super::{
    Act, Block, Cell, Column, Control, Cx, Fact, Page, Phrase, Row, State, Table, Tone, Weight,
    danger, fact, format,
};
use crate::i18n::Lang;
use crate::manage::central::{
    Account, AiPlayer, AiSettings, Answer, Barred, Id, SetupRead, handle, written,
};
use crate::manage::sums::Share;

mod people;

fn answer<'a>(cx: &Cx<'a>, asked: AtCentral) -> Result<&'a Answer, State> {
    match cx.at_central(asked)? {
        Answered::Central(answer) => Ok(answer),
        _ => Err(State::Loading),
    }
}

fn name(lang: Lang, display: Option<&str>, tag: Option<u32>) -> String {
    handle(display, tag).unwrap_or_else(|| Phrase::ManageUnnamed.text(lang).to_owned())
}

/// The AI players and what they are called, as far as Central was asked.
pub(super) fn ai_names(cx: &Cx<'_>) -> Vec<(Id, String)> {
    let Ok(Answer::AiPlayers { players, .. }) = answer(cx, AtCentral::AiPlayers) else {
        return Vec::new();
    };
    players
        .iter()
        .map(|p| (p.account, name(cx.lang, p.display_name.as_deref(), p.tag)))
        .collect()
}

pub(super) fn ai_name(cx: &Cx<'_>, account: Id) -> Option<String> {
    let all = ai_names(cx);
    all.into_iter()
        .find_map(|(id, name)| (id == account).then_some(name))
}

fn state(cx: &Cx<'_>, account: &Account) -> (String, Tone) {
    match account.state.as_str() {
        "pending" => (cx.text(Phrase::ManageAccountPending), Tone::Warn),
        "enrolled" => (cx.text(Phrase::ManageAccountEnrolled), Tone::Quiet),
        "restored" => (cx.text(Phrase::ManageAccountUsed), Tone::Plain),
        other => (other.to_owned(), Tone::Plain),
    }
}

fn source(cx: &Cx<'_>, account: &Account) -> String {
    match account.source.as_str() {
        "legacy" => cx.text(Phrase::ManageAccountMoved),
        "registered" => cx.text(Phrase::ManageAccountRegistered),
        other => other.to_owned(),
    }
}

pub(super) fn accounts(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    controls.push(cx.parts(&[Phrase::ManageAccounts, Phrase::RowPicture]));
    if cx.part() == 1 {
        return people::pictures(cx);
    }
    controls.push(cx.find(Phrase::ManageFindAccount));
    people::list(cx, controls)
}

fn basic(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let mut found: Vec<&Account> = Vec::new();
    let mut before = None;
    let mut more = false;
    for page in 0..=cx.further("central-accounts") {
        let wanted = Wanted::Central(AtCentral::Accounts {
            text: cx.desk.sought.trim().to_owned(),
            before,
        });
        let answer = if page == 0 {
            cx.get(&wanted)?
        } else if let Some(answer) = cx.know(&wanted) {
            answer
        } else {
            break;
        };
        let Answered::Central(answer) = answer else {
            break;
        };
        let Answer::Accounts { accounts, more: on } = &**answer else {
            break;
        };
        found.extend(accounts);
        more = *on;
        before = accounts.last().map(|account| account.id);
        if !more {
            break;
        }
    }
    let rows = found
        .iter()
        .map(|account| {
            let (state, tone) = state(cx, account);
            let day = account.created_at.div_euclid(86_400);
            let state = match account.barred_until {
                Some(until) => Cell {
                    hint: Some(self::until(cx, until)),
                    ..Cell::text(cx.text(Phrase::ManageBarredState)).meant(Tone::Warn)
                },
                None => Cell::text(state).meant(tone),
            };
            Row::new(
                written(account.id),
                vec![
                    Cell::text(name(lang, account.display_name.as_deref(), account.tag)),
                    state,
                    Cell::ordered(cx.clock.day(lang, day), account.created_at as f64),
                    account.last_sign_in_at.map_or_else(
                        || Cell::unknown(lang),
                        |at| Cell::ordered(cx.clock.moment(lang, at), at as f64),
                    ),
                    Cell::text(source(cx, account)).meant(Tone::Quiet),
                ],
            )
            .opening(Act::Open(Detail::Account(account.id)))
        })
        .collect();
    Ok(vec![
        Block::Table(Table {
            id: "central-accounts",
            columns: vec![
                Column::text(cx.text(Phrase::ProfilePlayer), 11.0).growing(1.6),
                Column::text(cx.text(Phrase::ManageState), 8.0),
                Column::text(cx.text(Phrase::ManageAccountSince), 7.0),
                Column::text(cx.text(Phrase::ManageLastSignIn), 8.0).spare(1),
                Column::text(cx.text(Phrase::ManageOrigin), 7.0).spare(2),
            ],
            rows,
            per_page: 15,
            more,
            searched: true,
            empty: Some(cx.text(Phrase::ManageNotFound)),
            ..Table::default()
        }),
        Block::Note(cx.text(Phrase::CentralUnavailable), Tone::Quiet),
    ])
}

/// Until when somebody is kept out of ranked matches.
fn until(cx: &Cx<'_>, until: i64) -> String {
    format!(
        "{}: {}",
        cx.text(Phrase::ManageBarredUntil),
        cx.clock.moment(cx.lang, until)
    )
}

/// What is done to an account from here. One that never signed in has no session and
/// plays nothing, an AI player's among them.
fn account_orders(cx: &Cx<'_>, account: &Account, barred: &Barred) -> Vec<Control> {
    if account.state == "pending" {
        return Vec::new();
    }
    let id = account.id;
    let name = || name(cx.lang, account.display_name.as_deref(), account.tag);
    let out = Order::SignOut {
        account: id,
        name: name(),
    };
    let ranked = if matches!(barred, Barred::Held(_)) {
        let act = Act::Ask(Intent::AtCentral(Order::LiftBar {
            account: id,
            name: name(),
        }));
        Control::press(cx.text(Phrase::ManageLiftBar), act)
    } else {
        let act = Act::Ask(Intent::AtCentral(Order::Bar {
            account: id,
            name: name(),
        }));
        danger(cx, Phrase::ManageBar, act)
    };
    let not_yet = || (*barred == Barred::Unsaid).then(|| cx.text(Phrase::ManageNotThereYet));
    vec![
        ranked.unless(not_yet()),
        danger(
            cx,
            Phrase::ManageSignOutAll,
            Act::Ask(Intent::AtCentral(out)),
        )
        .unless(not_yet()),
    ]
}

#[expect(clippy::too_many_lines, reason = "one page, from top to bottom")]
pub(super) fn account(cx: &Cx<'_>, id: Id) -> Page {
    let lang = cx.lang;
    let Answer::Account {
        account,
        gateways,
        barred,
    } = answer(cx, AtCentral::Account(id))?
    else {
        return Err(State::Loading);
    };
    let (state, tone) = state(cx, account);
    let day = account.created_at.div_euclid(86_400);
    let mut facts = vec![
        Fact::new(cx.text(Phrase::ManageState), state).meant(tone),
        Fact::new(cx.text(Phrase::ManageOrigin), source(cx, account)),
        Fact::new(cx.text(Phrase::ManageAccountSince), cx.clock.day(lang, day)),
    ];
    facts.extend(fact(
        cx,
        Phrase::ManageLastSignIn,
        account.last_sign_in_at.map(|at| cx.clock.moment(lang, at)),
    ));
    let held = match barred {
        Barred::Held(bar) => Some(bar),
        Barred::No | Barred::Unsaid => None,
    };
    facts.extend(held.map(|bar| {
        let until = cx.clock.moment(lang, bar.until);
        Fact::new(cx.text(Phrase::ManageBarredUntil), until).meant(Tone::Warn)
    }));
    let mut page = vec![Block::Heading(name(
        lang,
        account.display_name.as_deref(),
        account.tag,
    ))];
    page.push(Block::Controls(vec![
        cx.choice(
            None,
            (0u8..)
                .zip([
                    Phrase::ChairAccess,
                    Phrase::RowPicture,
                    Phrase::ManageGroupHistory,
                ])
                .map(|(i, p)| (cx.text(p), Act::AccountPanel(i), cx.desk.office.panel == i))
                .collect(),
        ),
    ]));
    let orders = account_orders(cx, account, barred);
    if !orders.is_empty() {
        page.push(Block::Controls(orders));
    }
    page.push(Block::Facts(facts));
    if cx.desk.office.panel == 0 {
        people::details(cx, account, &mut page);
    }
    if cx.desk.office.panel == 1 {
        people::picture(cx, account, &mut page);
    }
    if let Some(tag) = account.tag
        && let Some(name) = handle(account.display_name.as_deref(), Some(tag))
    {
        page.push(Block::Picture {
            source: super::super::sheet::PictureSource::Portrait(name),
            alt: cx.text(Phrase::RowPicture),
        });
    }
    page.extend(held.map(|bar| {
        let why = Phrase::ManageBarredWhy.fill(lang, &[&bar.reason]);
        Block::Note(why, Tone::Quiet)
    }));
    if !gateways.is_empty() {
        let rows = gateways
            .iter()
            .map(|gateway| {
                Row::new(
                    written(gateway.id),
                    vec![
                        Cell::address(&gateway.origin),
                        if gateway.approved {
                            Cell::text(cx.text(Phrase::ManageIsApproved)).meant(Tone::Good)
                        } else {
                            Cell::text(cx.text(Phrase::ManageIsPending)).meant(Tone::Warn)
                        },
                    ],
                )
            })
            .collect();
        page.push(Block::Table(Table {
            id: "own-gateways",
            title: Some(cx.text(Phrase::ManageTabGateways)),
            columns: vec![
                Column::text(cx.text(Phrase::ManageAddress), 12.0).growing(2.0),
                Column::text(cx.text(Phrase::ManageState), 7.0),
            ],
            rows,
            per_page: 6,
            searched: true,
            ..Table::default()
        }));
    }
    if cx.desk.office.panel != 2 {
        return Ok(page);
    }
    page.push(
        match ladder::pages(cx, "account-games", |before| AtCentral::AccountGames {
            account: id,
            before,
        }) {
            Ok((found, more)) => Block::Table(Table {
                title: Some(cx.text(Phrase::ManageRankedGames)),
                more,
                searched: true,
                per_page: 10,
                empty: Some(cx.text(Phrase::ManageNothingYet)),
                ..ladder::games(cx, "account-games", &found)
            }),
            Err(instead) => Block::State(instead),
        },
    );
    page.extend(
        super::central::history(cx, Some(id)).unwrap_or_else(|state| vec![Block::State(state)]),
    );
    Ok(page)
}

fn kind(cx: &Cx<'_>, kind: &str) -> String {
    match kind {
        "house" => cx.text(Phrase::ManageAiHouse),
        "model" => cx.text(Phrase::ManageAiModel),
        "net" => cx.text(Phrase::ManageAiNet),
        other => other.to_owned(),
    }
}

const THREE_DAYS: u64 = 3 * 86_400;

/// What is known of the program behind an AI player.
fn runner(cx: &Cx<'_>, player: &AiPlayer) -> Cell {
    let runner = &player.runner;
    let stopped = runner.setup != SetupRead::Never
        && player.live_matches == 0
        && player.games_today == 0
        && runner.offers.is_empty()
        && runner
            .read_at
            .is_some_and(|at| cx.clock.since(at) >= THREE_DAYS);
    if let Some(problem) = &runner.problem {
        let words = match problem.as_str() {
            "wrong_mind" => Phrase::ManageProblemMind,
            "mind_not_ready" => Phrase::ManageProblemNotReady,
            "no_facts" => Phrase::ManageProblemFacts,
            "no_deck" => Phrase::ManageProblemDeck,
            "stopping" => Phrase::ManageProblemStopping,
            _ => Phrase::ManageProblemOther,
        };
        return Cell {
            hint: Some(problem.clone()),
            ..Cell::text(cx.text(words)).meant(if stopped || problem == "stopping" {
                Tone::Warn
            } else {
                Tone::Quiet
            })
        };
    }
    if stopped && let Some(at) = runner.read_at {
        return Cell::text(format!(
            "{} · {}",
            cx.text(Phrase::ManageLastLook),
            cx.clock.moment(cx.lang, at)
        ))
        .meant(Tone::Warn);
    }
    let (words, tone) = match runner.setup {
        SetupRead::Current => (cx.text(Phrase::ManageRunnerCurrent), Tone::Good),
        SetupRead::Behind => (cx.text(Phrase::ManageRunnerBehind), Tone::Quiet),
        SetupRead::Never => (cx.text(Phrase::ManageRunnerNever), Tone::Quiet),
    };
    Cell::text(words).meant(tone)
}

fn today(cx: &Cx<'_>, player: &AiPlayer) -> Cell {
    let games = u64::from(player.games_today);
    match player.daily_games {
        Some(most) => Cell::ordered(
            Phrase::ManageOfTotal.fill(cx.lang, &[&cx.count(games), &cx.count(u64::from(most))]),
            games as f64,
        ),
        None => Cell::count(cx.lang, games),
    }
}

pub(super) fn ai_players(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    controls.push(cx.parts(&[
        Phrase::ManageSectionAiPlayers,
        Phrase::ManageAiSettingsPart,
        Phrase::CentralCreateAi,
        Phrase::CentralDrafts,
        Phrase::ManageLeague,
    ]));
    if cx.part() >= 2 {
        return super::minds::page(cx);
    }
    if cx.part() == 1 {
        return ai_settings(cx, controls);
    }
    controls.push(danger(
        cx,
        Phrase::ManageStopAi,
        Act::Ask(Intent::StopAllAi),
    ));
    player_list(cx)
}

fn player_list(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let Answer::AiPlayers { players, .. } = answer(cx, AtCentral::AiPlayers)? else {
        return Err(State::Loading);
    };
    let results = match cx.know(&Wanted::Central(AtCentral::AiResults(cx.desk.days))) {
        Some(Answered::Central(answer)) => match &**answer {
            Answer::AiResults { players } => players.as_slice(),
            _ => &[],
        },
        _ => &[],
    };
    let rows = players
        .iter()
        .map(|player| {
            let best = player.ratings.iter().max_by_key(|rating| rating.elo);
            let result = results.iter().find(|line| line.account == player.account);
            // A sign-in is not a game. Warn on the count only when Central
            // counted no games against either kind of opponent for the period.
            let mut games = today(cx, player);
            if player.enabled
                && player.live_matches == 0
                && player.games_today == 0
                && result.is_some_and(|line| line.now.people.games == 0 && line.now.ais.games == 0)
                && player
                    .runner
                    .last_sign_in
                    .is_some_and(|at| cx.clock.since(at) >= THREE_DAYS)
            {
                games.tone = Tone::Warn;
            }
            Row::new(
                written(player.account),
                vec![
                    Cell::text(name(lang, player.display_name.as_deref(), player.tag)),
                    Cell::text(kind(cx, &player.kind)).meant(Tone::Quiet),
                    if player.enabled {
                        Cell::text(cx.text(Phrase::ManageIsOn)).meant(Tone::Good)
                    } else {
                        Cell::text(cx.text(Phrase::ManageIsOff)).meant(Tone::Quiet)
                    },
                    best.map_or_else(
                        || Cell::unknown(lang),
                        |best| {
                            Cell::ordered(
                                format!("{} · {}", best.elo, format(lang, Some(&best.format))),
                                f64::from(best.elo),
                            )
                        },
                    ),
                    Cell::count(lang, u64::from(player.live_matches)),
                    games,
                    Cell::share(
                        lang,
                        result.and_then(|line| line.now.people.decided().share()),
                    ),
                    runner(cx, player),
                    player.runner.last_sign_in.map_or_else(
                        || Cell::unknown(lang),
                        |at| Cell::ordered(cx.clock.moment(lang, at), at as f64),
                    ),
                ],
            )
            .opening(Act::Open(Detail::Ai(player.account)))
        })
        .collect();
    Ok(vec![Block::Table(Table {
        id: "ai-players",
        columns: vec![
            Column::text(cx.text(Phrase::ManageSortName), 9.0).growing(0.8),
            Column::text(cx.text(Phrase::ManageKind), 8.0)
                .growing(0.3)
                .spare(5),
            Column::text(cx.text(Phrase::ManageState), 4.5).growing(0.2),
            Column::text(cx.text(Phrase::ManageBestElo), 11.5)
                .growing(0.5)
                .spare(1),
            Column::number(cx.text(Phrase::ManageRunningNow), 5.0).spare(4),
            Column::number(cx.text(Phrase::ManageGamesToday), 6.0).spare(2),
            Column::number(cx.text(Phrase::ManageWinsPeople), 8.0).spare(3),
            Column::text(cx.text(Phrase::ManageRunner), 13.0).growing(2.0),
            Column::text(cx.text(Phrase::ManageLastSignIn), 7.0).growing(0.6),
        ],
        rows,
        per_page: 15,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..Table::default()
    })])
}

#[expect(clippy::too_many_lines, reason = "one page, from top to bottom")]
pub(super) fn ai_player(cx: &Cx<'_>, id: Id) -> Page {
    let lang = cx.lang;
    let Answer::AiPlayers {
        players,
        most_daily_games,
    } = answer(cx, AtCentral::AiPlayers)?
    else {
        return Err(State::Loading);
    };
    let Some(player) = players.iter().find(|player| player.account == id) else {
        return Ok(vec![super::nothing(cx, Phrase::ManageNotFound)]);
    };
    let called = name(lang, player.display_name.as_deref(), player.tag);
    let switch = Act::Ask(Intent::AiEnabled {
        account: id,
        name: called.clone(),
        enabled: !player.enabled,
    });
    let games = Control::press(cx.text(Phrase::ManageRankedGames), open_account(id));
    let switch = if player.enabled {
        danger(cx, Phrase::ManageSwitchOff, switch)
    } else {
        Control::press(cx.text(Phrase::ManageSwitchOn), switch)
    };
    let daily = Act::Ask(Intent::AtCentral(Order::AiGames {
        account: id,
        name: called.clone(),
        games: player.daily_games,
        most: most_daily_games.unwrap_or_default(),
    }));
    let daily = Control::press(cx.text(Phrase::ManageAiGames), daily).unless(
        most_daily_games
            .is_none()
            .then(|| cx.text(Phrase::ManageNotThereYet)),
    );
    let mut facts = vec![
        Fact::new(
            cx.text(Phrase::ManageState),
            cx.text(if player.enabled {
                Phrase::ManageIsOn
            } else {
                Phrase::ManageIsOff
            }),
        )
        .meant(if player.enabled {
            Tone::Good
        } else {
            Tone::Quiet
        }),
        Fact::new(cx.text(Phrase::ManageKind), kind(cx, &player.kind)),
        Fact::new(cx.text(Phrase::ManageAiLabel), player.label.clone()),
        Fact::new(cx.text(Phrase::ManageAiProfile), player.profile.clone()),
        Fact::new(cx.text(Phrase::ManageGamesToday), today(cx, player).text),
        Fact::new(
            cx.text(Phrase::ManageRunningNow),
            Phrase::ManageOfTotal.fill(
                lang,
                &[
                    &player.live_matches.to_string(),
                    &player.max_games.to_string(),
                ],
            ),
        ),
        Fact::of(cx.text(Phrase::ManageRunner), &runner(cx, player)),
    ];
    facts.extend(fact(
        cx,
        Phrase::ManageLastSignIn,
        player
            .runner
            .last_sign_in
            .map(|at| cx.clock.moment(lang, at)),
    ));
    let rows = player
        .ratings
        .iter()
        .map(|rating| {
            let share = Share {
                games: u64::from(rating.wins + rating.losses),
                won: u64::from(rating.wins),
            };
            let count = |count: u32| Cell::count(lang, u64::from(count));
            Row::new(
                rating.format.clone(),
                vec![
                    Cell::text(format(lang, Some(&rating.format))),
                    Cell::ordered(rating.elo.to_string(), f64::from(rating.elo)),
                    count(rating.games),
                    count(rating.wins),
                    count(rating.losses),
                    count(rating.draws),
                    Cell::share(lang, share.share()),
                ],
            )
        })
        .collect();
    let mut blocks = vec![
        Block::Heading(called.clone()),
        Block::Controls(vec![games, daily, switch]),
        Block::Facts(facts),
        Block::Table(Table {
            id: "ratings",
            title: Some(cx.text(Phrase::ManageRatings)),
            columns: vec![
                Column::text(cx.text(Phrase::CheckFormat), 8.0),
                Column::number(cx.text(Phrase::ManageElo), 5.0),
                Column::number(cx.text(Phrase::ManageGames), 5.0),
                Column::number(cx.text(Phrase::BookWins), 5.0),
                Column::number(cx.text(Phrase::ManageLosses), 5.0),
                Column::number(cx.text(Phrase::RankedDrawn), 5.0).spare(1),
                Column::number(cx.text(Phrase::ManageShare), 7.0),
            ],
            rows,
            per_page: 6,
            searched: true,
            empty: Some(cx.text(Phrase::ManageNothingYet)),
            ..Table::default()
        }),
    ];
    if let Some(text) = &player.prompt {
        blocks.insert(
            3,
            Block::Code {
                lang: super::super::code::Language::Plain,
                title: cx.text(Phrase::ManageCodePrompt),
                text: text.clone(),
            },
        );
    }
    super::minds::player(cx, player, &called, &mut blocks);
    Ok(blocks)
}

/// One step of a setting within its bounds.
fn step<T: Copy + Ord + std::ops::Add<Output = T> + std::ops::Sub<Output = T>>(
    of: T,
    by: T,
    least: T,
    most: T,
) -> (Option<T>, Option<T>) {
    let less = (of > least).then(|| if of < least + by { least } else { of - by });
    let more = (of < most).then(|| if of > most - by { most } else { of + by });
    (less, more)
}

fn ai_settings(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    use central_api::ranked::ai::{MAX_CAROUSEL_GAMES, MAX_GLOBAL_SEATS};
    let Answer::AiSettings {
        settings: stand,
        changed_at,
    } = answer(cx, AtCentral::AiSettings)?
    else {
        return Err(State::Loading);
    };
    let draft = cx.desk.draft.unwrap_or(*stand);
    let set = |change: AiSettings| Act::Settings(change);
    let words = settings(cx.lang, &draft);
    let fill_in = |fill_in: bool| {
        (
            Cell::yes(cx.lang, fill_in).text,
            set(AiSettings { fill_in, ..draft }),
            draft.fill_in == fill_in,
        )
    };
    let mut lines = vec![Control::Choice {
        label: Some(words[0].0.clone()),
        options: vec![fill_in(false), fill_in(true)],
    }];
    let mut line = |at: usize, (less, more): (Option<Act>, Option<Act>)| {
        let (label, value) = words[at].clone();
        lines.push(Control::Step {
            label,
            value,
            less,
            more,
        });
    };
    let both =
        |(less, more): (Option<AiSettings>, Option<AiSettings>)| (less.map(set), more.map(set));
    macro_rules! stepped {
        ($at:expr, $field:ident, $by:expr, $least:expr, $most:expr) => {{
            let (less, more) = step(draft.$field, $by, $least, $most);
            line(
                $at,
                both((
                    less.map(|$field| AiSettings { $field, ..draft }),
                    more.map(|$field| AiSettings { $field, ..draft }),
                )),
            );
        }};
    }
    stepped!(1, fill_in_after, 15, 0, 600);
    stepped!(2, drain_minutes, 15, 30, 600);
    stepped!(3, global_seats, 1, 0, MAX_GLOBAL_SEATS);
    stepped!(4, host_reserve, 1, 0, 64);
    stepped!(5, carousel_games, 1, 0, MAX_CAROUSEL_GAMES);
    stepped!(6, carousel_daily, 50, 0, 10_000);
    let changed = draft != *stand;
    controls.push(
        Control::press(
            cx.text(Phrase::BuildSave),
            Act::Ask(Intent::AiSettings {
                from: *stand,
                to: draft,
            }),
        )
        .weighing(Weight::First)
        .unless((!changed).then(|| cx.text(Phrase::ManageNothingChanged))),
    );
    if changed {
        controls.push(Control::press(
            cx.text(Phrase::ManageDiscard),
            Act::Unsettled,
        ));
    }
    let mut page = vec![Block::Settings(lines)];
    if let Some(at) = changed_at {
        page.push(Block::Note(
            Phrase::ManageChangedAt.fill(cx.lang, &[&cx.clock.moment(cx.lang, *at)]),
            Tone::Quiet,
        ));
    }
    Ok(page)
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn a_step_ends_at_the_bounds() {
        assert_eq!(step(60_u16, 15, 0, 600), (Some(45), Some(75)));
        assert_eq!(step(10_u16, 15, 0, 600), (Some(0), Some(25)));
        assert_eq!(step(0_u16, 15, 0, 600), (None, Some(15)));
        assert_eq!(step(595_u16, 15, 0, 600), (Some(580), Some(600)));
        assert_eq!(step(600_u16, 15, 30, 600), (Some(585), None));
        assert_eq!(step(40_u16, 15, 30, 600), (Some(30), Some(55)));
    }
}
