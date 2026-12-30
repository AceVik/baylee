//! The Games chapter: the story of the games on the left page, newest first,
//! with what cuts it down, and the pointed one on the right with the ways to
//! watch it again; below that what all of them come to. A visitor reads the
//! ranked games Central shows, over both pages.
//!
//! The owner's filters, order and replays are the lobby's
//! ([`ReplaysPress`]); the page presses and reads them.

use super::facts::{Facts, Line, Older, Recorded, Story, Whose};
use super::overview::{positive, signed};
use super::pen::{At, FADED, Group, HAIR, Hand, INK, Pen, RED};
use super::words::{self, Set, Word, field, lines, prose, tall};
use super::{Ask, Lead, Point};
use crate::lobby::replays::ReplaysPress;
use crate::lobby::{Field, Press};
use crate::shellkit::focus::Current;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::profilebook::story::{Figures, Order, Seats};
use baylee_client_core::lobby::profilebook::{Chapter, Side};
use baylee_client_core::ranks::format_name;
use baylee_client_core::replay::library::{EntryCheck, Outcome, SourceFilter};
use baylee_client_core::replay::words::ReplayPhrase;
use bevy::prelude::*;

/// The games as they are read: the list, then what stands beside it. Says
/// how many of the groups are the list's.
pub(super) fn groups<'a>(
    facts: &'a Facts,
    on: Option<usize>,
    pen: &Pen,
) -> (Vec<Group<'a>>, usize) {
    let story = &facts.story;
    let mut list = Group::new(Side::Left, head(story, pen));
    if facts.whose == Whose::Other {
        if story.closed {
            return (vec![list.quiet(Phrase::BookGamesClosed)], 1);
        }
        if story.games.is_empty() && story.older == Older::None {
            return (vec![list.quiet(Phrase::BookNoRanked)], 1);
        }
        list = entries(list, facts, on, pen);
        list = older(list, story, pen);
        let only = Phrase::BookOnlyRanked.text(pen.lang);
        return (vec![prose(list, pen, FAINT, only)], 1);
    }
    if !facts.aside {
        list = lines(list, pen, sources(story, pen));
        list = field(
            list,
            pen,
            (Field::ReplaySearch, super::keys::SEARCH),
            &story.search,
            ReplayPhrase::SearchHint.text(pen.lang),
            Some(Press::Replays(ReplaysPress::ClearSearch)),
        );
        let cuts = if pen.folded {
            cleared(story, pen)
        } else {
            filters(story, pen)
        };
        list = lines(list, pen, cuts);
    }
    list = if story.games.is_empty() {
        none(list, facts, pen)
    } else {
        entries(list, facts, on, pen)
    };
    let mut all = vec![older(list, story, pen)];
    if let Some(game) = on.and_then(|at| story.games.get(at)) {
        all.push(pointed(facts, game, pen));
    }
    all.extend(numbers(facts, pen));
    (all, 1)
}

/// Running text that only explains.
const FAINT: (Hand, f32, Color) = (Hand::Slant, 15.0, FADED);

fn head(story: &Story, pen: &Pen) -> String {
    let name = Phrase::BookTabGames.text(pen.lang);
    match (story.games.len(), story.total) {
        (0, 0) => name.to_owned(),
        (shown, all) if shown == all => format!("{name} \u{b7} {all}"),
        (shown, all) => format!("{name} \u{b7} {shown} / {all}"),
    }
}

fn press(press: ReplaysPress) -> Press {
    Press::Replays(press)
}

/// Where the games were played, as far as there is a choice.
fn sources(story: &Story, pen: &Pen) -> Vec<Word> {
    let mut all = vec![(SourceFilter::All, ReplayPhrase::FilterAll)];
    if story.online {
        all.push((SourceFilter::House, ReplayPhrase::FilterHouse));
        all.push((SourceFilter::Online, ReplayPhrase::FilterOnline));
    }
    all.push((SourceFilter::Archived, ReplayPhrase::Archived));
    all.into_iter()
        .map(|(source, name)| {
            Word::choice(
                name.text(pen.lang),
                story.source == source,
                press(ReplaysPress::Source(source)),
            )
        })
        .chain(pen.touch.then(|| words::fold(pen)))
        .collect()
}

fn filters(story: &Story, pen: &Pen) -> Vec<Word> {
    let lang = pen.lang;
    let results = [
        Outcome::Won,
        Outcome::Lost,
        Outcome::Draw,
        Outcome::Unfinished,
    ];
    let mut words: Vec<Word> = results
        .into_iter()
        .map(|result| {
            let on = story.result == Some(result);
            // Pressed again it shows every result.
            let next = (!on).then_some(result);
            Word::choice(
                ReplayPhrase::outcome(result).text(lang),
                on,
                press(ReplaysPress::Result(next)),
            )
        })
        .collect();
    let seats = match story.seats {
        Seats::Any => Phrase::ReplaysFilterAll,
        Seats::Duel => Phrase::ReplaysFilterDuel,
        Seats::Several => Phrase::ReplaysFilterMultiplayer,
    };
    words.push(Word::choice(
        seats.text(lang),
        story.seats != Seats::Any,
        press(ReplaysPress::CyclePlayers),
    ));
    let order = match story.order {
        Order::Newest => Phrase::ReplaysSortNewest,
        Order::Longest => Phrase::ReplaysSortLongest,
        Order::MostTurns => Phrase::ReplaysSortMostTurns,
    };
    words.push(Word::choice(
        Phrase::DecksSortBy.fill(lang, &[order.text(lang)]),
        story.order != Order::Newest,
        press(ReplaysPress::CycleSort),
    ));
    words.extend(cleared(story, pen));
    words
}

/// The way back to every game, while the list is cut down.
fn cleared(story: &Story, pen: &Pen) -> Vec<Word> {
    let clear = Phrase::FilterClear.text(pen.lang);
    let clear = Word::way(clear, press(ReplaysPress::ClearFilters));
    story.filtered.then_some(clear).into_iter().collect()
}

/// Why no game stands here, and what can be done.
fn none<'a>(group: Group<'a>, facts: &Facts, pen: &Pen) -> Group<'a> {
    let (story, lang) = (&facts.story, pen.lang);
    let quiet = (Hand::Slant, 17.0, FADED);
    if story.filtered {
        return prose(group, pen, quiet, ReplayPhrase::NoMatch.text(lang));
    }
    if story.older != Older::None {
        // The rows are on their way, or the line below says why they are not.
        return group;
    }
    let group = prose(group, pen, quiet, Phrase::BookStoryBegins.text(lang));
    if facts.aside {
        return group;
    }
    let play = Phrase::ReplaysPlayNow.text(lang);
    lines(
        group,
        pen,
        vec![Word::way(play, press(ReplaysPress::GoPlay))],
    )
}

/// The line under the last game that stands here.
fn older<'a>(group: Group<'a>, story: &Story, pen: &Pen) -> Group<'a> {
    let lang = pen.lang;
    let ask = |central: bool| {
        if central {
            Lead::Ask(Ask::Older)
        } else {
            Lead::Press(press(ReplaysPress::Older))
        }
    };
    match story.older {
        Older::None => group,
        Older::Reading => lines(group, pen, vec![Word::said(Phrase::VeilTalking.text(lang))]),
        Older::More { central } => {
            let name = ReplayPhrase::OlderOnline.text(lang);
            lines(group, pen, vec![Word::new(name, Set::Way, ask(central))])
        }
        Older::Failed { central } => {
            let failed = Phrase::BookGamesFailed.text(lang);
            let group = prose(group, pen, (Hand::Sans, 15.0, RED), failed);
            let again = Phrase::ShellRetry.text(lang);
            lines(group, pen, vec![Word::new(again, Set::Way, ask(central))])
        }
    }
}

/// The games themselves, each month under its name.
fn entries<'a>(mut group: Group<'a>, facts: &'a Facts, on: Option<usize>, pen: &Pen) -> Group<'a> {
    let visitor = facts.whose == Whose::Other;
    let high = tall(pen, 17.0) + tall(pen, 14.0) + 6.0;
    let high = high.max(if pen.touch {
        super::PHONE_ROW * pen.point / pen.s
    } else {
        0.0
    });
    for (at, game) in facts.story.games.iter().enumerate() {
        // The month stands in the row of its first game: they are never torn
        // apart by the end of a page.
        let above = if game.month.is_some() {
            tall(pen, 13.0) + 10.0
        } else {
            0.0
        };
        let works = !visitor && !facts.aside;
        group = group.item(at, above + high, move |c, pen, row, w| {
            if let Some(month) = &game.month {
                let look = (Hand::Bold, 13.0, FADED);
                pen.word(c, row, look, month.to_uppercase(), (At::Left(0.0), 6.0));
                let y = pen.px(above) - pen.point;
                pen.ink(c, row, (0.0, y, w, pen.point), HAIR);
            }
            let look = Standing {
                above,
                high,
                pointed: on == Some(at) && !visitor,
                works,
            };
            told(c, pen, row, w, (at, game), look);
        });
    }
    group
}

/// How a game stands in the list.
#[derive(Clone, Copy)]
struct Standing {
    /// What the month over it takes.
    above: f32,
    high: f32,
    pointed: bool,
    /// Its replay can be opened from here.
    works: bool,
}

/// One game of the list.
fn told(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    w: f32,
    (at, game): (usize, &Line),
    look: Standing,
) {
    let (above, high) = (pen.px(look.above), pen.px(look.high));
    if look.pointed {
        let area = (0.0, above + pen.px(1.0), w, high - pen.px(2.0));
        pen.ink(c, row, area, INK.with_alpha(0.07));
    }
    let side = pen.least(26.0, 20.0);
    let middle = (pen.px(6.0) + side * 0.5, above + high * 0.5);
    mark(c, pen, row, game.outcome, (middle.0, middle.1, side));
    let x = side + pen.px(18.0);
    let end = pen.px(6.0);
    let figures = if game.elo.is_some() {
        pen.least(116.0, 84.0)
    } else {
        0.0
    };
    let room = w - x - figures - end;
    let first = look.above + (look.high - tall(pen, 17.0) - tall(pen, 14.0)) * 0.5;
    let second = first + tall(pen, 17.0);
    let strong = (Hand::Name, 17.0, INK);
    pen.name(c, row, strong, &game.against, (x, first, room));
    let deck = game
        .recorded
        .as_ref()
        .and_then(|game| game.chairs.iter().find(|chair| chair.you))
        .and_then(|chair| chair.deck.as_deref());
    let format = game.format.map(|format| format_name(format, pen.lang));
    let under: Vec<&str> = [Some(game.day.as_str()), format, deck]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect();
    let quiet = (Hand::Sans, 14.0, FADED);
    pen.name(
        c,
        row,
        quiet,
        &under.join(" \u{b7} "),
        (x, second, w - x - end),
    );
    if let Some((elo, delta)) = game.elo {
        let ink = if delta < 0 { RED } else { INK };
        let figure = (Hand::Strong, 17.0, ink);
        let change = signed(delta);
        let room = pen.least(46.0, 34.0);
        pen.word(c, row, figure, change, (At::Right(end), first));
        let after = pen.lang.grouped(positive(elo));
        let at = (At::Right(end + room), first);
        pen.word(c, row, (Hand::Serif, 15.0, FADED), after, at);
    }
    let area = (0.0, above + pen.px(1.0), w, high - pen.px(2.0));
    let point = Point::plain(&spoken(game, pen));
    let watched = game.recorded.as_ref().filter(|game| game.watch);
    let lead = match watched {
        // What is pointed at already is watched with the next press; in one
        // column its page comes first.
        Some(game) if look.pointed && look.works && pen.columns > 1 => {
            Lead::Press(press(ReplaysPress::Watch(game.entry)))
        }
        _ => match &game.handle {
            // A visitor's list leads to the others in it.
            Some(handle) if !look.works => Lead::Ask(Ask::Player(handle.clone())),
            _ if look.works || pen.columns == 1 => Lead::Item(at),
            _ => Lead::Note,
        },
    };
    let on = pen.row(c, row, area, lead, point);
    c.entity(on).insert(Current(look.pointed));
}

fn spoken(game: &Line, pen: &Pen) -> String {
    let lang = pen.lang;
    let format = game
        .format
        .map(|format| format_name(format, lang).to_owned());
    let mut parts = vec![
        ReplayPhrase::outcome(game.outcome).text(lang).to_owned(),
        game.against.clone(),
        game.when.clone(),
    ];
    parts.extend(format);
    parts.extend(game.elo.map(|(_, delta)| signed(delta)));
    parts.retain(|part| !part.is_empty());
    parts.join(", ")
}

/// The mark of a result; a game that was not played to its end has a dash.
fn mark(c: &mut Commands, pen: &Pen, row: Entity, outcome: Outcome, (x, y, side): (f32, f32, f32)) {
    let won = match outcome {
        Outcome::Won => Some(true),
        Outcome::Lost => Some(false),
        Outcome::Draw => None,
        Outcome::Unfinished | Outcome::Unknown => {
            let line = side * 0.42;
            pen.ink(
                c,
                row,
                (x - line * 0.5, y, line, pen.least(1.6, 1.2)),
                FADED,
            );
            return;
        }
    };
    pen.outcome(c, row, won, (x, y, side));
}

/// Everything that is known of the pointed game, and what can be done with
/// its replay.
fn pointed<'a>(facts: &'a Facts, game: &'a Line, pen: &Pen) -> Group<'a> {
    let lang = pen.lang;
    let mut group = Group::new(Side::Right, game.when.as_str());
    let result = ReplayPhrase::outcome(game.outcome).text(lang);
    let format = game.format.map(|format| format_name(format, lang));
    let head: Vec<&str> = [Some(result), format].into_iter().flatten().collect();
    let head = head.join(" \u{b7} ");
    group = group.row(tall(pen, 24.0) + 6.0, move |c, pen, row, w| {
        pen.name(c, row, (Hand::Name, 24.0, INK), &head, (0.0, 2.0, w));
    });
    group = if let Some(recorded) = &game.recorded {
        chairs(group, recorded, pen)
    } else {
        let look = (Hand::Serif, 18.0, INK);
        words::line(group, pen, None, look, game.against.as_str())
    };
    let quiet = (Hand::Sans, 15.0, FADED);
    if let Some((elo, delta)) = game.elo {
        let elo = format!("Elo {} ({})", lang.grouped(positive(elo)), signed(delta));
        group = words::line(group, pen, None, quiet, elo);
    }
    if let Some((elo, delta)) = game.deck_elo {
        let elo = Phrase::BookDeckElo.fill(lang, &[&lang.grouped(positive(elo))]);
        group = words::line(
            group,
            pen,
            None,
            quiet,
            format!("{elo} ({})", signed(delta)),
        );
    }
    let mut ways = Vec::new();
    if let Some(recorded) = &game.recorded {
        group = words::line(group, pen, None, quiet, how_long(recorded, pen));
        if !facts.aside {
            if recorded.watch {
                let watch = press(ReplaysPress::Watch(recorded.entry));
                let watch = Word::main(ReplayPhrase::Watch.text(lang), watch);
                group = lines(group, pen, vec![watch]);
            }
            ways = replay(recorded, pen);
        }
    }
    if let Some(handle) = &game.handle {
        let name = Phrase::BookProfileOf.fill(lang, &[&game.against]);
        ways.push(Word::new(
            name,
            Set::Way,
            Lead::Ask(Ask::Player(handle.clone())),
        ));
    }
    group = words::grid(group, pen, &ways);
    let sharing = game
        .recorded
        .as_ref()
        .and_then(|game| Some((game.entry, game.shared?)));
    if let Some((entry, shared)) = sharing.filter(|_| !facts.aside) {
        group = prose(group, pen, FAINT, ReplayPhrase::ShareHand.text(lang));
        let choice = |on: bool, name: ReplayPhrase| {
            let lead = if on == shared {
                Lead::Note
            } else {
                Lead::Press(press(ReplaysPress::Share(entry, on)))
            };
            Word::new(name.text(lang), Set::Choice(on == shared), lead)
        };
        let both = vec![
            choice(true, ReplayPhrase::On),
            choice(false, ReplayPhrase::Off),
        ];
        group = lines(group, pen, both);
    }
    group
}

/// Who sat at the table, and with what.
fn chairs<'a>(mut group: Group<'a>, game: &'a Recorded, pen: &Pen) -> Group<'a> {
    for chair in &game.chairs {
        group = group.row(tall(pen, 17.0) + 4.0, move |c, pen, row, w| {
            let hand = if chair.you { Hand::Strong } else { Hand::Serif };
            let half = w * 0.46;
            pen.name(c, row, (hand, 17.0, INK), &chair.name, (0.0, 0.0, half));
            let x = half + pen.px(12.0);
            if let Some(deck) = &chair.deck {
                let look = (Hand::Slant, 16.0, FADED);
                pen.name(c, row, look, deck, (x, 1.0, w - x));
            } else if !chair.colours.is_empty() {
                super::shelf::colours(c, pen, row, &chair.colours, (x, 3.0), 16.0);
            }
        });
    }
    group
}

/// Turns, minutes, where it is kept, and whether it plays the same today.
fn how_long(game: &Recorded, pen: &Pen) -> String {
    let lang = pen.lang;
    let place = if game.here {
        ReplayPhrase::ThisComputer
    } else {
        ReplayPhrase::FilterOnline
    };
    let plays_the_same = match game.check {
        EntryCheck::Exact => Phrase::ReplaysExact.text(lang),
        EntryCheck::Checked => ReplayPhrase::Checked.text(lang),
        EntryCheck::Unverified => ReplayPhrase::Unverified.text(lang),
    };
    [
        game.turns
            .map(|turns| Phrase::EchoesTurns.fill(lang, &[&turns.to_string()])),
        game.minutes
            .map(|minutes| ReplayPhrase::Minutes.fill(lang, &[&minutes.to_string()])),
        Some(place.text(lang).to_owned()),
        Some(plays_the_same.to_owned()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" \u{b7} ")
}

/// What else can be done with a kept game.
fn replay(game: &Recorded, pen: &Pen) -> Vec<Word> {
    let lang = pen.lang;
    let mut words = Vec::new();
    if game.watch {
        for (from, name) in &game.from {
            let from = press(ReplaysPress::WatchFrom(game.entry, *from));
            words.push(Word::way(name.text(lang), from));
        }
    }
    words.push(if game.archived {
        let back = ReplayPhrase::Unarchive.text(lang);
        Word::way(back, press(ReplaysPress::Unarchive(game.entry)))
    } else {
        let away = ReplayPhrase::Archive.text(lang);
        Word::way(away, press(ReplaysPress::Archive(game.entry)))
    });
    words
}

/// What the recorded games come to.
fn numbers<'a>(facts: &'a Facts, pen: &Pen) -> Option<Group<'a>> {
    let (story, lang) = (&facts.story, pen.lang);
    let mut group = Group::new(Side::Right, Phrase::BookInNumbers.text(lang));
    if facts.own() && facts.connected && !facts.aside {
        // The seasons, their curve and what they brought.
        let more = Phrase::ProfileJourney.text(lang).to_owned();
        group = group.aside(more, Some(Lead::Ask(Ask::Sheet(Chapter::Games))));
    }
    if let Some(all) = &story.figures {
        for (name, value) in figures(all, story.online, pen) {
            // A table where the page is wide enough for one.
            let beside = pen.wide / pen.s > 430.0;
            let high = tall(pen, 16.0) + if beside { 3.0 } else { tall(pen, 14.0) + 6.0 };
            group = group.row(high, move |c, pen, row, w| {
                let of = (Hand::Sans, 14.0, FADED);
                let is = (Hand::Serif, 16.0, INK);
                if beside {
                    let first = w * 0.32;
                    let x = first + pen.px(10.0);
                    pen.name(c, row, of, name, (0.0, 2.0, first));
                    pen.name(c, row, is, &value, (x, 0.0, w - x));
                } else {
                    pen.name(c, row, of, name, (0.0, 0.0, w));
                    pen.name(c, row, is, &value, (0.0, tall(pen, 14.0), w));
                }
            });
        }
    }
    if let Some(machines) = facts.machines.as_ref().filter(|all| all.games > 0) {
        let name = Phrase::BookAgainstAis.text(lang);
        let record = format!("{name}: {} / {}", machines.wins, machines.games);
        group = words::line(group, pen, None, (Hand::Sans, 15.0, FADED), record);
    }
    if !story.matchups.is_empty() {
        let head = Phrase::ReplayCommanderMatchups.text(lang);
        group = group.space(6.0);
        group = words::line(group, pen, None, (Hand::Strong, 15.0, INK), head);
        let columns = Phrase::ReplayMatchupRecord.text(lang);
        group = words::line(group, pen, None, (Hand::Sans, 14.0, FADED), columns);
        for pair in &story.matchups {
            group = words::line(group, pen, None, (Hand::Sans, 14.0, INK), pair.as_str());
        }
    }
    if group.rows.is_empty() {
        return None;
    }
    Some(prose(
        group,
        pen,
        (Hand::Slant, 14.0, FADED),
        ReplayPhrase::FootLine.text(lang),
    ))
}

/// The figures of the recorded games, each under what it counts.
fn figures(all: &Figures, online: bool, pen: &Pen) -> Vec<(&'static str, String)> {
    let lang = pen.lang;
    let number = |n: usize| n.to_string();
    let mut kept = number(all.local + all.online);
    if online {
        let split = [number(all.local), number(all.online)];
        let split = Phrase::ReplaysKpiRecordedSub.fill(lang, &[&split[0], &split[1]]);
        kept = format!("{kept} \u{b7} {split}");
    }
    let mut rows = vec![(Phrase::ReplaysKpiRecorded.text(lang), kept)];
    let [won, lost, drawn] = all.results;
    let ended = won + lost + drawn;
    if let Some(share) = (won * 100).checked_div(ended) {
        let share = number(share);
        let record =
            Phrase::ReplaysKpiRecordValue.fill(lang, &[&number(won), &number(lost), &share]);
        let streaks = Phrase::ReplaysKpiStreaks
            .fill(lang, &[&number(all.streaks[0]), &number(all.streaks[1])]);
        rows.push((
            Phrase::ReplaysKpiRecord.text(lang),
            format!("{record} \u{b7} {streaks}"),
        ));
    }
    if all.longest != (0, 0) {
        let pace = [all.average.0.to_string(), all.average.1.to_string()];
        let pace = Phrase::ReplaysKpiPaceValue.fill(lang, &[&pace[0], &pace[1]]);
        let most = [all.longest.1.to_string(), all.longest.0.to_string()];
        let most = Phrase::ReplaysKpiRecordTurns.fill(lang, &[&most[0], &most[1]]);
        rows.push((
            Phrase::ReplaysKpiPace.text(lang),
            format!("{pace} \u{b7} {most}"),
        ));
    }
    let known = [number(all.verified), number(all.local + all.online)];
    let known = Phrase::ReplaysKpiVerified.fill(lang, &[&known[0], &known[1]]);
    let hands = Phrase::ReplaysKpiAllHands.fill(lang, &[&number(all.open)]);
    rows.push((
        Phrase::ReplaysKpiVerification.text(lang),
        format!("{known} \u{b7} {hands}"),
    ));
    rows
}
