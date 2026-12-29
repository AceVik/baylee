//! The front page: whether the gateway is well, what wants somebody, what
//! happened since they were last here, and the day in a few figures. A gateway
//! from before it could say so has the page of [`super::now`].

use super::super::moments::seconds;
use super::super::orders::Intent;
use super::super::{Answered, Question, Wanted};
use super::{
    Act, Block, Cell, Control, Cx, Detail, Higher, Page, Phrase, Scale, Section, State, Tile, Tone,
    change, machine, now,
};
use crate::manage::database::Backup;
use crate::manage::log;
use crate::manage::say;
use crate::manage::today::{Notice, Rule, ThenAndNow, Today};

use super::super::sheet::{Moment, Status, Timeline, Want};

/// A certificate is looked after from so long before its end, in seconds.
const CERTIFICATE_DAYS: f64 = 14.0 * 86_400.0;

/// The page.
pub(super) fn overview(cx: &Cx<'_>) -> Page {
    if cx.desk.older {
        return now::overview(cx);
    }
    let question = Question::Today {
        since: cx.desk.since,
    };
    let today = match cx.at_gateway(question) {
        Ok(Answered::Today(today)) => today,
        // A gateway from before 0.5.5.
        Err(State::Refused(_, false)) => return now::overview(cx),
        Err(state) => return Err(state),
        Ok(_) => return Err(State::Loading),
    };
    let mut page = vec![Block::Status(status(cx, today))];
    if !today.notices.is_empty() {
        let wants = today.notices.iter().map(|notice| want(cx, notice));
        page.push(Block::Wants(wants.collect()));
    }
    page.push(Block::Timeline(happened(cx, today)));
    page.push(Block::Tiles(tiles(cx, today)));
    page.push(Block::Note(cx.text(Phrase::ManageSameHour), Tone::Quiet));
    page.push(machine::a_day(cx));
    page.push(Block::Heading(cx.text(Phrase::ManageAtHand)));
    page.push(Block::Controls(vec![Control::press(
        cx.text(Phrase::ManageAnnounceNew),
        Act::Ask(Intent::Announce),
    )]));
    Ok(page)
}

fn status(cx: &Cx<'_>, today: &Today) -> Status {
    let lang = cx.lang;
    let wants = today.notices.len();
    let gateway = match cx.know(&Wanted::Overview) {
        Some(Answered::Overview(overview)) => Some(&overview.stats.gateway),
        _ => None,
    };
    Status {
        text: if wants == 0 {
            cx.text(Phrase::ManageAllWell)
        } else {
            Phrase::ManageWantYou.fill_count(lang, wants, &[&wants.to_string()])
        },
        tone: if wants == 0 {
            Tone::Good
        } else if today.notices.iter().any(|notice| notice.grave) {
            Tone::Bad
        } else {
            Tone::Warn
        },
        note: gateway.map(|gateway| {
            format!(
                "{} {} · {} {}",
                cx.text(Phrase::ManageBuild),
                gateway.build.version,
                cx.text(Phrase::ManageUptime),
                say::duration(lang, gateway.uptime_secs)
            )
        }),
    }
}

/// `section` where its page is there, and otherwise the one that says most of
/// the same.
fn or_else(section: Section, otherwise: Section) -> Section {
    if Section::ALL.contains(&section) {
        section
    } else {
        otherwise
    }
}

/// A notice, with the one press that leads to where it is seen to.
fn want(cx: &Cx<'_>, notice: &Notice) -> Want {
    let to = match notice.rule {
        Rule::Engine | Rule::Answers => Section::Tables,
        Rule::Backup => Section::Database,
        Rule::Errors | Rule::Unknown => Section::Log,
        Rule::Disk | Rule::Memory | Rule::Certificate => Section::Server,
        Rule::Part
        | Rule::Central
        | Rule::Update
        | Rule::UpdateProgram
        | Rule::UpdateAsks
        | Rule::Cards => or_else(Section::Services, Section::Server),
    };
    let act = match (&notice.object, notice.rule) {
        (Some(game), Rule::Engine | Rule::Answers) => Act::Open(Detail::Table(game.clone())),
        _ => Act::Section(to),
    };
    let since = notice.since.as_deref().and_then(seconds);
    Want {
        text: wanting(cx, notice),
        tone: if notice.grave { Tone::Bad } else { Tone::Warn },
        since: since.map(|at| {
            let at = cx.clock.moment(cx.lang, at);
            Phrase::ManageSinceMoment.fill(cx.lang, &[&at])
        }),
        press: Some(Control::press(to.name(cx.lang), act)),
    }
}

fn wanting(cx: &Cx<'_>, notice: &Notice) -> String {
    let lang = cx.lang;
    let value = notice.value;
    let object = notice.object.as_deref().unwrap_or_default();
    let share = || say::or_unknown(lang, value, say::percent);
    let span = |secs: f64| say::duration(lang, secs.max(0.0) as u64);
    let with = |phrase: Phrase, text: &str| phrase.fill(lang, &[text]);
    match notice.rule {
        Rule::Part => with(
            Phrase::ManageWantPart,
            &machine::part_name(cx, object).unwrap_or_else(|| object.to_owned()),
        ),
        Rule::Disk => {
            let place = machine::place_name(cx, object);
            Phrase::ManageWantDisk.fill(lang, &[&share(), &place])
        }
        Rule::Memory => with(Phrase::ManageWantMemory, &share()),
        Rule::Backup => value.map_or_else(
            || cx.text(Phrase::ManageWantNoBackup),
            |secs| with(Phrase::ManageWantBackup, &span(secs)),
        ),
        Rule::Certificate if notice.grave => cx.text(Phrase::ManageWantCertificateBad),
        Rule::Certificate => value.filter(|secs| *secs < CERTIFICATE_DAYS).map_or_else(
            || cx.text(Phrase::ManageWantAddress),
            |secs| with(Phrase::ManageWantCertificate, &span(secs)),
        ),
        Rule::Central => cx.text(Phrase::ManageWantCentral),
        Rule::Update => cx.text(Phrase::ManageWantUpdate),
        Rule::UpdateProgram => with(Phrase::ManageWantUpdateProgram, object),
        Rule::UpdateAsks => cx.text(Phrase::ManageWantUpdateAsks),
        Rule::Errors => with(Phrase::ManageWantErrors, &whole(cx, value)),
        Rule::Answers => with(
            Phrase::ManageWantAnswers,
            &say::or_unknown(lang, value, say::millis),
        ),
        Rule::Engine => with(
            Phrase::ManageWantEngine,
            &say::or_unknown(lang, value, |lang, bytes| Scale::Bytes.say(lang, bytes)),
        ),
        Rule::Cards => with(Phrase::ManageWantCards, &span(value.unwrap_or(0.0))),
        Rule::Unknown => cx.text(Phrase::ManageWantOther),
    }
}

/// A count that came as a number.
fn whole(cx: &Cx<'_>, value: Option<f64>) -> String {
    say::or_unknown(cx.lang, value, |lang, value| {
        lang.grouped(value.max(0.0).round() as u64)
    })
}

/// What happened since they were last here, the oldest first.
fn happened(cx: &Cx<'_>, today: &Today) -> Timeline {
    let lang = cx.lang;
    let mut all: Vec<(i64, Moment)> = Vec::new();
    let mut tell = |at: &str, text: String, tone: Tone, opens: Option<Act>| {
        if let Some(secs) = seconds(at) {
            let at = cx.clock.moment(lang, secs);
            all.push((
                secs,
                Moment {
                    at,
                    text,
                    tone,
                    opens,
                },
            ));
        }
    };
    for start in &today.starts {
        let phrase = if start.update {
            Phrase::ManageUpdatedTo
        } else {
            Phrase::ManageStarted
        };
        tell(
            &start.at,
            phrase.fill(lang, &[&start.version]),
            Tone::Plain,
            None,
        );
    }
    if let Some(orders) = &today.orders {
        let count = usize::try_from(orders.orders).unwrap_or(usize::MAX);
        tell(
            &orders.last_at,
            Phrase::ManageOthersOrdered.fill_count(lang, count, &[&cx.count(orders.orders)]),
            Tone::Plain,
            Section::ALL
                .contains(&Section::Orders)
                .then_some(Act::Section(Section::Orders)),
        );
    }
    for error in &today.new_errors {
        let said = log::said(&error.place, error.status, &error.text);
        tell(
            &error.at,
            Phrase::ManageNewError.fill(lang, &[&said]),
            Tone::Warn,
            Some(Act::Section(Section::Log)),
        );
    }
    if let Some(peak) = &today.peak {
        tell(
            &peak.at,
            Phrase::ManageMostPeople.fill(lang, &[&whole(cx, Some(peak.people))]),
            Tone::Quiet,
            None,
        );
    }
    all.sort_by_key(|(at, _)| *at);
    let since = seconds(&today.since).map_or_default(|at| cx.clock.moment(lang, at));
    let title = if cx.desk.since.is_some() {
        Phrase::ManageSinceHere
    } else {
        Phrase::ManageSinceDay
    };
    Timeline {
        title: title.fill(lang, &[&since]),
        moments: all.into_iter().map(|(_, moment)| moment).collect(),
        empty: cx.text(Phrase::ManageNothingNew),
    }
}

/// The day in six figures.
fn tiles(cx: &Cx<'_>, today: &Today) -> Vec<Tile> {
    let lang = cx.lang;
    let stats = match cx.know(&Wanted::Overview) {
        Some(Answered::Overview(overview)) => Some(&overview.stats),
        _ => None,
    };
    let tile = |phrase: Phrase, value: String, of: ThenAndNow, higher: Higher| {
        Tile::new(cx.text(phrase), value).against(change(lang, of.change(), higher))
    };
    let counted = |tile: Tile, note: Option<String>| match note {
        Some(note) => tile.noted(note),
        None => tile,
    };
    let with = |phrase: Phrase, count: u64| phrase.fill(lang, &[&cx.count(count)]);
    vec![
        counted(
            tile(
                Phrase::ManageHereNow,
                whole(cx, today.people.now),
                today.people,
                Higher::Better,
            ),
            stats.map(|stats| {
                format!(
                    "{} · {}",
                    with(Phrase::ManageInLobby, stats.online.in_lobby),
                    with(Phrase::ManageAtTables, stats.online.seated)
                )
            }),
        ),
        counted(
            tile(
                Phrase::ManageRunningGames,
                whole(cx, today.games.now),
                today.games,
                Higher::Better,
            ),
            stats.map(|stats| with(Phrase::ManageOpenTables, stats.games.waiting)),
        ),
        tile(
            Phrase::ManageAnswer,
            say::or_unknown(lang, today.answer_ms.now, say::millis),
            today.answer_ms,
            Higher::Worse,
        ),
        tile(
            Phrase::ManageFailedRequests,
            whole(cx, today.errors.now),
            today.errors,
            Higher::Worse,
        )
        .noted(cx.text(Phrase::ManageLastHour)),
        room_left(cx, today),
        backup(cx, today),
    ]
}

/// How much is left of what runs out first.
fn room_left(cx: &Cx<'_>, today: &Today) -> Tile {
    let label = cx.text(Phrase::ManageRoomLeft);
    let of = [
        (Phrase::ManageCpu, today.cpu),
        (Phrase::ManageMemory, today.memory),
        (Phrase::ManageDisk, today.disk),
    ];
    let scarcest = of
        .into_iter()
        .filter_map(|(name, of)| Some((name, of, of.now?)))
        .max_by(|(_, _, a), (_, _, b)| a.total_cmp(b));
    let Some((name, of, used)) = scarcest else {
        return Tile::new(label, Cell::unknown(cx.lang).text);
    };
    let left = |used: f64| (1.0 - used).max(0.0);
    let changed = ThenAndNow {
        now: Some(left(used)),
        before: of.before.map(left),
    };
    Tile::new(label, say::percent(cx.lang, left(used)))
        .against(change(cx.lang, changed.change(), Higher::Neither))
        .metered(Some(used))
        .meant(now::full(Some(used)))
        .noted(cx.text(name))
}

fn backup(cx: &Cx<'_>, today: &Today) -> Tile {
    let lang = cx.lang;
    let label = cx.text(Phrase::ManageLastBackup);
    if !today.backups {
        return Tile::new(label, Cell::unknown(lang).text)
            .noted(cx.text(Phrase::ManageToldOfNone))
            .meant(Tone::Warn);
    }
    let good = today.backup.as_ref().and_then(Backup::good);
    let Some(at) = good.and_then(seconds) else {
        return Tile::new(label, Cell::unknown(lang).text)
            .noted(cx.text(Phrase::ManageWantNoBackup))
            .meant(Tone::Bad);
    };
    let ago = cx.clock.since(at);
    let ago_text = Phrase::ManageAgo.fill(lang, &[&say::duration(lang, ago)]);
    Tile::new(label, ago_text)
        .noted(cx.clock.moment(lang, at))
        .meant(if ago > Backup::LATE {
            Tone::Bad
        } else {
            Tone::Plain
        })
}
