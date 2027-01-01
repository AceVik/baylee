//! Accounts, who is here, and what the administration tells everybody.

use super::super::moments::{day_number, seconds};
use super::super::orders::Intent;
use super::super::own::Own;
use super::super::seated::named;
use super::super::wanted::{AtCentral, Wanted};
use super::super::{Answered, Question};
use super::{
    Act, Block, Cell, Column, Control, Cx, Detail, Fact, Page, Phrase, Row, State, Table, Tone,
    Weight, danger, games,
};
use crate::manage::central::{Answer, handle};
use crate::manage::notices::Weight as Heaviness;
use crate::manage::players::{Ban, Player};
use crate::manage::{Kind, PlayerSort, player_rows, say};

const A_PAGE: u32 = 50;

pub(super) fn players(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let accounts = !cx.desk.older;
    if accounts {
        controls.push(cx.parts(&[Phrase::ManageAccounts, Phrase::ManageHereNow]));
    }
    controls.push(cx.find(Phrase::ManageFindPlayer));
    if accounts && cx.part() == 0 {
        all(cx)
    } else {
        here(cx)
    }
}

fn state(cx: &Cx<'_>, player: &Player) -> (String, Tone) {
    if player.ban.is_some() {
        (cx.text(Phrase::ManageIsBanned), Tone::Bad)
    } else if player.online {
        (cx.text(Phrase::ManageOnline), Tone::Good)
    } else if player.guest {
        (cx.text(Phrase::ManageGuest), Tone::Quiet)
    } else {
        (cx.text(Phrase::ManageOffline), Tone::Quiet)
    }
}

fn last_here(cx: &Cx<'_>, player: &Player) -> Cell {
    player
        .last_here
        .as_deref()
        .and_then(day_number)
        .map_or_else(
            || Cell::unknown(cx.lang),
            |day| Cell::ordered(cx.clock.day_ago(cx.lang, day), day as f64),
        )
}

fn all(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let mut found: Vec<&Player> = Vec::new();
    let mut total = 0;
    for page in 0..=cx.further("accounts") {
        let wanted = Wanted::Gateway(Question::Players {
            text: cx.desk.sought.trim().to_owned(),
            offset: page as u32 * A_PAGE,
        });
        let answer = if page == 0 {
            cx.get(&wanted)?
        } else if let Some(answer) = cx.know(&wanted) {
            answer
        } else {
            break;
        };
        let Answered::Players(answer) = answer else {
            break;
        };
        total = answer.total;
        found.extend(&answer.players);
    }
    let rows = found
        .iter()
        .map(|player| {
            let (state, tone) = state(cx, player);
            let since = seconds(&player.since);
            Row::new(
                player.id.clone(),
                vec![
                    Cell::text(player.handle.clone()),
                    Cell::text(state).meant(tone),
                    last_here(cx, player),
                    Cell::count(lang, player.games),
                    since.map_or_else(
                        || Cell::unknown(lang),
                        |at| {
                            let day = at.div_euclid(86_400);
                            Cell::ordered(cx.clock.day(lang, day), at as f64)
                        },
                    ),
                ],
            )
            .opening(Act::Open(Detail::Player(player.id.clone())))
        })
        .collect();
    let more = (found.len() as u64) < total;
    Ok(vec![Block::Table(Table {
        id: "accounts",
        columns: vec![
            Column::text(cx.text(Phrase::ProfilePlayer), 11.0).growing(2.0),
            Column::text(cx.text(Phrase::ManageState), 6.0),
            Column::text(cx.text(Phrase::ManageLastHere), 7.0),
            Column::number(cx.text(Phrase::ManageGames), 5.0),
            Column::text(cx.text(Phrase::ManageAccountSince), 7.0).spare(1),
        ],
        rows,
        per_page: 15,
        total: Some(total),
        more,
        searched: true,
        empty: Some(cx.text(Phrase::ManageNotFound)),
        ..Table::default()
    })])
}

fn here(cx: &Cx<'_>) -> Page {
    let lang = cx.lang;
    let Answered::Live(live) = cx.get(&Wanted::Live)? else {
        return Err(State::Loading);
    };
    let ranked = live
        .tables
        .iter()
        .filter(|table| table.kind == Kind::Ranked);
    cx.asks_who_sits(ranked.clone().map(|table| table.id.as_str()));
    // Who sits in a ranked game is here under a pseudonym alone.
    let plays = |id: &str| {
        ranked.clone().find_map(|table| {
            let at = table
                .seats
                .iter()
                .position(|seat| seat.account_id.as_deref() == Some(id))?;
            cx.seated(&table.id, at)
        })
    };
    let rows = player_rows(live, "", PlayerSort::Name)
        .into_iter()
        .map(|row| {
            let player = row.name.is_empty().then(|| plays(&row.id)).flatten();
            let name = if let Some(player) = player {
                Cell::text(named(lang, player))
            } else if row.name.is_empty() {
                Cell::text(cx.text(Phrase::ManageUnnamed)).meant(Tone::Quiet)
            } else {
                Cell::text(row.name)
            };
            let person = !cx.desk.older && uuid::Uuid::parse_str(&row.id).is_ok();
            let mut line = Row::new(
                row.id.clone(),
                vec![
                    name,
                    Cell::text(say::place(lang, &row.place)),
                    Cell::length(lang, row.here),
                    if row.guest {
                        Cell::text(cx.text(Phrase::ManageGuest)).meant(Tone::Quiet)
                    } else {
                        Cell::unknown(lang)
                    },
                ],
            );
            line.opens = match player {
                Some(player) => Some(super::ladder::account(player.account)),
                None => person.then_some(Act::Open(Detail::Player(row.id))),
            };
            line
        })
        .collect();
    let mut blocks = vec![Block::Table(Table {
        id: "here",
        columns: vec![
            Column::text(cx.text(Phrase::ProfilePlayer), 11.0),
            Column::text(cx.text(Phrase::ManageSortPlace), 12.0).growing(1.6),
            Column::number(cx.text(Phrase::ManageSince), 6.0),
            Column::text(cx.text(Phrase::ManageKind), 4.0)
                .growing(0.3)
                .spare(1),
        ],
        rows,
        per_page: 15,
        empty: Some(cx.text(Phrase::ManageNobody)),
        ..Table::default()
    })];
    if live.more_players > 0 {
        blocks.push(Block::Note(
            Phrase::ManageMorePlayers.fill_count(
                lang,
                live.more_players,
                &[&live.more_players.to_string()],
            ),
            Tone::Warn,
        ));
    }
    if ranked.clone().next().is_some() {
        blocks.extend(cx.why_nameless());
    }
    Ok(blocks)
}

/// How long a ban or a block holds, in words.
pub(super) fn until(cx: &Cx<'_>, until: Option<&str>) -> String {
    until.map_or_else(
        || cx.text(Phrase::ManageUntilLifted),
        |until| Phrase::ManageUntil.fill(cx.lang, &[&cx.clock.said(cx.lang, until)]),
    )
}

fn bans(cx: &Cx<'_>, bans: &[Ban], in_force: Option<&Ban>) -> Table {
    let lang = cx.lang;
    let rows = bans
        .iter()
        .map(|ban| {
            let holds = in_force == Some(ban);
            let end = if let Some(lifted) = &ban.lifted_at {
                let at = cx.clock.said(lang, lifted);
                match &ban.lifted_by {
                    Some(by) => Phrase::ManageLiftedBy.fill(lang, &[&at, by]),
                    None => Phrase::ManageLifted.fill(lang, &[&at]),
                }
            } else {
                until(cx, ban.until.as_deref())
            };
            Row::new(
                ban.at.clone(),
                vec![
                    Cell::ordered(
                        cx.clock.said(lang, &ban.at),
                        seconds(&ban.at).unwrap_or(0) as f64,
                    ),
                    Cell::text(ban.reason.clone()),
                    Cell::text(end).meant(if holds { Tone::Bad } else { Tone::Quiet }),
                    ban.by
                        .as_ref()
                        .map_or_else(|| Cell::unknown(lang), Cell::text),
                ],
            )
        })
        .collect();
    Table {
        id: "bans",
        title: Some(cx.text(Phrase::ManageBans)),
        columns: vec![
            Column::text(cx.text(Phrase::ManageWhen), 7.0).growing(0.4),
            Column::text(cx.text(Phrase::ManageReason), 12.0).growing(2.0),
            Column::text(cx.text(Phrase::ManageHolds), 9.0),
            Column::text(cx.text(Phrase::ManageBy), 6.0)
                .growing(0.5)
                .spare(1),
        ],
        rows,
        per_page: 6,
        searched: true,
        empty: Some(cx.text(Phrase::ManageNoBan)),
        ..Table::default()
    }
}

pub(super) fn person(cx: &Cx<'_>, id: &str) -> Page {
    let lang = cx.lang;
    let Answered::Person(person) = cx.at_gateway(Question::Player { id: id.to_owned() })? else {
        return Err(State::Loading);
    };
    let player = &person.player;
    let (state, tone) = state(cx, player);
    let mut facts = vec![
        Fact::new(cx.text(Phrase::ManageState), state).meant(tone),
        Fact::new(cx.text(Phrase::ManageLastHere), last_here(cx, player).text),
        Fact::new(
            cx.text(Phrase::ManageAccountSince),
            seconds(&player.since).map_or_default(|at| cx.clock.day(lang, at.div_euclid(86_400))),
        ),
        Fact::new(cx.text(Phrase::ManageGames), cx.count(player.games)),
        Fact::new(cx.text(Phrase::RoomDecks), cx.count(person.decks)),
    ];
    if let Some(ban) = &player.ban {
        facts.push(
            Fact::new(
                cx.text(Phrase::ManageIsBanned),
                until(cx, ban.until.as_deref()),
            )
            .meant(Tone::Bad),
        );
    }
    let name = player.handle.clone();
    let order = if player.ban.is_some() {
        Control::press(
            cx.text(Phrase::ManageLiftBan),
            Act::Ask(Intent::LiftBan {
                account: player.id.clone(),
                name: name.clone(),
            }),
        )
    } else {
        danger(
            cx,
            Phrase::ManageBan,
            Act::Ask(Intent::Ban {
                account: player.id.clone(),
                name: name.clone(),
            }),
        )
        .unless(person.yourself.then(|| cx.text(Phrase::ManageYourself)))
    };
    let ask = |own| Act::Ask(Intent::Own(own));
    let myself = || person.yourself.then(|| cx.text(Phrase::ManageYourself));
    let account = &player.id;
    let mut blocks = vec![
        Block::Heading(name.clone()),
        Block::Controls(vec![
            Control::press(
                cx.text(Phrase::ManageTellPlayer),
                ask(Own::Tell {
                    account: account.clone(),
                    name: name.clone(),
                }),
            ),
            order,
            danger(
                cx,
                Phrase::ManageSignOutHere,
                ask(Own::SignOut {
                    account: account.clone(),
                    name: name.clone(),
                }),
            )
            .unless(myself()),
            danger(
                cx,
                Phrase::ManageDeleteHere,
                ask(Own::Delete {
                    account: account.clone(),
                    name,
                }),
            )
            .unless(myself()),
        ]),
        Block::Facts(facts),
        Block::Table(Table {
            title: Some(cx.text(Phrase::ManageLatestGames)),
            note: Some(cx.text(Phrase::ManageWithoutRanked)),
            searched: true,
            per_page: 10,
            empty: Some(cx.text(Phrase::ManageNothingYet)),
            ..games::table(cx, "person-games", &person.games)
        }),
    ];
    blocks.extend(ranked_of(cx, &player.handle));
    match decks(cx, &player.id) {
        // A gateway from before 0.6.0 tells how many there are and no more.
        Err(State::Refused(_, false)) => {}
        decks => blocks.push(super::part(decks)),
    }
    blocks.push(Block::Table(bans(cx, &person.bans, player.ban.as_ref())));
    blocks.push(Block::Note(cx.text(Phrase::ManageNoChat), Tone::Quiet));
    Ok(blocks)
}

/// The ranked games of whoever is called `name`, which Central has: the account
/// there has the same name and tag.
fn ranked_of(cx: &Cx<'_>, name: &str) -> Option<Block> {
    if cx.desk.rights.central != Some(true) {
        return None;
    }
    let (_, tag) = name.rsplit_once('#')?;
    let asked = AtCentral::Accounts {
        text: format!("#{tag}"),
        before: None,
    };
    let central = |asked| match cx.know(&Wanted::Central(asked))? {
        Answered::Central(answer) => Some(&**answer),
        _ => None,
    };
    let Answer::Accounts { accounts, .. } = central(asked)? else {
        return None;
    };
    let account = accounts.iter().find(|account| {
        handle(account.display_name.as_deref(), account.tag)
            .is_some_and(|theirs| theirs.eq_ignore_ascii_case(name))
    })?;
    let asked = AtCentral::AccountGames {
        account: account.id,
        before: None,
    };
    let Answer::Games { games, .. } = central(asked)? else {
        return None;
    };
    Some(Block::Table(Table {
        title: Some(cx.text(Phrase::ManageRankedGames)),
        searched: true,
        per_page: 10,
        empty: Some(cx.text(Phrase::ManageNothingYet)),
        ..super::ladder::games(cx, "person-ranked", games)
    }))
}

/// The decks an account keeps here.
fn decks(cx: &Cx<'_>, player: &str) -> Result<Block, State> {
    let question = Question::PlayerDecks {
        id: player.to_owned(),
    };
    let Answered::PlayerDecks(kept) = cx.at_gateway(question)? else {
        return Err(State::Loading);
    };
    let lang = cx.lang;
    let none = if kept.switched_off {
        Phrase::AdminSwitchedOff
    } else if kept.seated {
        Phrase::ManageDecksSeated
    } else {
        Phrase::ManageNothingYet
    };
    let rows = kept
        .decks
        .iter()
        .map(|deck| {
            let cards = super::decks::count(&deck.lines.cards)
                + super::decks::count(&deck.lines.commanders);
            let at = seconds(&deck.updated_at).unwrap_or(0);
            Row::new(
                deck.id.clone(),
                vec![
                    Cell::text(deck.name.clone()),
                    Cell::text(super::format(lang, Some(&deck.format))),
                    Cell::count(lang, cards),
                    Cell::ordered(cx.clock.moment(lang, at), at as f64),
                ],
            )
            .opening(Act::Open(Detail::Deck {
                player: player.to_owned(),
                deck: deck.id.clone(),
            }))
        })
        .collect();
    Ok(Block::Table(Table {
        id: "person-decks",
        title: Some(cx.text(Phrase::RoomDecks)),
        columns: vec![
            Column::text(cx.text(Phrase::ChairDeck), 12.0).growing(2.0),
            Column::text(cx.text(Phrase::CheckFormat), 7.0)
                .growing(0.5)
                .spare(2),
            Column::number(cx.text(Phrase::ManageCardsAll), 4.5).spare(3),
            Column::text(cx.text(Phrase::VersionSavedAt), 7.0)
                .growing(0.3)
                .spare(1),
        ],
        rows,
        per_page: 10,
        searched: true,
        empty: Some(cx.text(none)),
        ..Table::default()
    }))
}

fn weight(cx: &Cx<'_>, weight: Heaviness) -> Cell {
    let (phrase, tone) = match weight {
        Heaviness::Note => (Phrase::ManageWeightNote, Tone::Plain),
        Heaviness::Warning => (Phrase::ManageWeightWarning, Tone::Warn),
        Heaviness::Maintenance => (Phrase::ManageWeightMaintenance, Tone::Warn),
    };
    Cell::text(cx.text(phrase)).meant(tone)
}

pub(super) fn notices(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let lang = cx.lang;
    controls.push(
        Control::press(
            cx.text(Phrase::ManageAnnounceNew),
            Act::Ask(Intent::Announce),
        )
        .weighing(Weight::First),
    );
    let Answered::Announcements(all) = cx.at_gateway(Question::Announcements)? else {
        return Err(State::Loading);
    };
    let rows = all
        .announcements
        .iter()
        .map(|told| {
            let said = &told.said;
            let end = if let Some(ended) = &told.ended_at {
                let at = cx.clock.said(lang, ended);
                match &told.ended_by {
                    Some(by) => Phrase::ManageTakenBackBy.fill(lang, &[&at, by]),
                    None => Phrase::ManageTakenBack.fill(lang, &[&at]),
                }
            } else {
                until(cx, Some(&said.until))
            };
            let mut row = Row::new(
                said.id.clone(),
                vec![
                    if told.shown {
                        Cell::text(cx.text(Phrase::ManageShownNow)).meant(Tone::Good)
                    } else {
                        Cell::text(cx.text(Phrase::ManageOver)).meant(Tone::Quiet)
                    },
                    weight(cx, said.weight),
                    Cell::text(said.said(lang)),
                    said.starts_at.as_ref().map_or_else(
                        || Cell::unknown(lang),
                        |at| {
                            Cell::ordered(cx.clock.said(lang, at), seconds(at).unwrap_or(0) as f64)
                        },
                    ),
                    Cell::text(end),
                    told.by
                        .as_ref()
                        .map_or_else(|| Cell::unknown(lang), Cell::text),
                ],
            );
            if matches!(&cx.desk.detail, Some(Detail::Line { table: "notices", key, .. }) if *key == said.id) {
                row.replaces = Some(2);
                row.detail.push(Block::Heading(cx.text(Phrase::ManageSectionNotices)));
                row.detail.push(Block::Prose { text: said.said(lang).to_owned() });
            }
            if told.shown {
                row.presses.push(danger(
                    cx,
                    Phrase::ManageEndNotice,
                    Act::Ask(Intent::EndAnnouncement {
                        id: said.id.clone(),
                        text: said.said(lang).to_owned(),
                    }),
                ));
            }
            row
        })
        .collect();
    Ok(vec![Block::Table(Table {
        id: "notices",
        about: 2,
        columns: vec![
            Column::text(cx.text(Phrase::ManageState), 5.5).growing(0.3),
            Column::text(cx.text(Phrase::ManageWeight), 6.0).growing(0.3),
            Column::text(cx.text(Phrase::ManageText), 14.0).growing(3.0),
            Column::text(cx.text(Phrase::ManageBegins), 6.5)
                .growing(0.3)
                .spare(2),
            Column::text(cx.text(Phrase::ManageHolds), 9.0).spare(1),
            Column::text(cx.text(Phrase::ManageBy), 6.0)
                .growing(0.4)
                .spare(3),
        ],
        rows,
        per_page: 12,
        empty: Some(cx.text(Phrase::ManageNoNotice)),
        ..Table::default()
    })])
}
