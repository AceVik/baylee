//! The first chapter: who this is, and what stands out.

use super::facts::{Deck, Facts, Whose};
use super::pen::{At, FADED, Group, Hand, INK, Pen, RED, share};
use super::{Lead, Point, medals};
use crate::lobby::play::PlayPress;
use crate::lobby::{HubPress, Press};
use baylee_client_core::awards;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::profilebook::{Chapter, Side};
use baylee_client_core::ranks::api::{Format, Standing, Track};
use baylee_client_core::ranks::{format_name, rank_name};
use baylee_client_table::rank_art::RankArt;
use bevy::prelude::*;

pub(super) fn groups<'a>(facts: &'a Facts, pen: &Pen) -> Vec<Group<'a>> {
    let mut all = vec![Group::bare(Side::Left).row(190.0, |c, pen, row, w| {
        owner(c, pen, row, w, facts);
    })];
    if facts.whose == Whose::Nobody {
        all.push(nobody(facts));
    }
    all.extend(season(facts, pen));
    all.extend(numbers(facts, pen));
    all.extend(records(facts, pen));
    all.extend(honours(facts, pen));
    if facts.whose == Whose::Other {
        all.extend(best_decks(facts, pen));
    } else {
        all.push(next_deck(facts, pen));
        all.extend(news(facts, pen));
        all.extend(last_games(facts, pen));
    }
    all
}

/// The portrait in its frame, the name, the rank, and since when.
fn owner(c: &mut Commands, pen: &Pen, row: Entity, w: f32, facts: &Facts) {
    let side = pen.px(176.0);
    super::paper::portrait(c, pen, row, facts, side);
    let x = side + pen.px(18.0);
    let room = w - x;
    let long = facts.name.chars().count() > 14;
    pen.name(
        c,
        row,
        (Hand::Serif, if long { 36.0 } else { 46.0 }, INK),
        &facts.name,
        (x, if long { 26.0 } else { 18.0 }, room),
    );
    let mut under = facts.tag.clone().unwrap_or_default();
    let ai = facts.person.profile.as_ref().and_then(|p| p.ai.as_ref());
    if let Some(ai) = ai {
        let label = baylee_client_core::aiplayers::label(ai, pen.lang);
        under = [under, label]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" \u{b7} ");
    }
    pen.name(c, row, (Hand::Sans, 16.0, FADED), &under, (x, 76.0, room));
    if let Some(best) = facts.standing() {
        let format = format_name(best.format, pen.lang);
        if best.placement_games < 10 {
            pen.name(
                c,
                row,
                (Hand::Serif, 19.0, INK),
                &placement(best, pen.lang),
                (x, 102.0, room),
            );
        } else {
            let rank = rank_name(best.rank, pen.lang);
            // The rank in the metal's ink, the rest beside it in one line.
            let line = c
                .spawn((
                    ChildOf(row),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(x),
                        top: px(pen.px(98.0)),
                        width: px(room),
                        align_items: AlignItems::Baseline,
                        column_gap: px(pen.px(9.0)),
                        overflow: Overflow::clip_x(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            let elo = Phrase::RankedElo.fill(pen.lang, &[&pen.lang.grouped(positive(best.elo))]);
            pen.run(c, line, (Hand::Strong, 25.0, pen.ink), &rank);
            pen.run(
                c,
                line,
                (Hand::Serif, 18.0, INK),
                &format!("{elo} \u{b7} {format}"),
            );
        }
    }
    if ai.is_some() {
        let intro = Phrase::ProfileAiIntro.text(pen.lang);
        pen.long(c, row, (Hand::Slant, 14.0, FADED), intro, (x, 130.0, room));
    } else if let Some((year, month)) = facts.since {
        let month = super::month(pen.lang, month);
        let since = Phrase::BookSince.fill(pen.lang, &[month, &year.to_string()]);
        pen.name(c, row, (Hand::Slant, 16.0, FADED), &since, (x, 134.0, room));
    }
}

/// An Elo as the grouping writes it.
pub(super) fn positive(elo: i32) -> u64 {
    u64::try_from(elo).unwrap_or(0)
}

pub(super) fn placement(standing: &Standing, lang: Lang) -> String {
    Phrase::BookPlacement.fill(lang, &[&standing.placement_games.to_string()])
}

/// What a book without an account says.
fn nobody(facts: &Facts) -> Group<'_> {
    Group::bare(Side::Left).row(120.0, |c, pen, row, w| {
        let (text, way) = if facts.connected {
            (Phrase::BookGuestLine, Phrase::BookSignIn)
        } else {
            (Phrase::BookAway, Phrase::HomeConnect)
        };
        pen.long(
            c,
            row,
            (Hand::Serif, 18.0, INK),
            text.text(pen.lang),
            (0.0, 0.0, w),
        );
        pen.way(
            c,
            row,
            (way.text(pen.lang), RED),
            (At::Left(0.0), 86.0),
            Lead::Press(Press::Hub(HubPress::SignOut)),
        );
    })
}

/// The seasons' three ladders.
fn season<'a>(facts: &'a Facts, pen: &Pen) -> Option<Group<'a>> {
    if facts.whose == Whose::Nobody {
        return None;
    }
    let lang = pen.lang;
    let head = Phrase::BookThisSeason.text(lang);
    let Some(profile) = &facts.person.profile else {
        let quiet = if facts.person.failed {
            Phrase::ProfileReadFailed
        } else {
            // Nothing is claimed while the first answer is still out.
            return None;
        };
        return Some(Group::new(Side::Left, head).quiet(quiet));
    };
    let mut group = Group::new(Side::Left, format!("{head} \u{b7} {}", profile.season.name));
    let rows: Vec<&Standing> = Format::ALL
        .iter()
        .filter_map(|format| {
            profile.formats.iter().find(|s| {
                s.format == *format
                    && s.track == Track::Player
                    && (s.games > 0 || s.placement_games > 0)
            })
        })
        .collect();
    if rows.is_empty() {
        return Some(group.quiet(Phrase::BookNoRanked));
    }
    for standing in rows {
        group = group.row(70.0, move |c, pen, row, w| {
            ladder_line(c, pen, row, w, standing);
            pen.field(
                c,
                row,
                (0.0, pen.px(4.0), w, pen.px(64.0)),
                Lead::Go(Chapter::Ranked, Some(standing.format)),
                Point::plain(&format!(
                    "{}, {}",
                    format_name(standing.format, pen.lang),
                    rank_name(standing.rank, pen.lang)
                )),
            );
        });
    }
    Some(group)
}

/// One ladder: insignia, format, rank, the games as a bar, Elo and record.
pub(super) fn ladder_line(c: &mut Commands, pen: &Pen, row: Entity, w: f32, s: &Standing) {
    let deck = s.track == Track::Deck;
    let placed = s.placement_games >= 10;
    pen.insignia(
        c,
        row,
        (pen.px(30.0), pen.px(36.0), pen.px(58.0)),
        s.rank,
        deck,
    );
    let x = pen.px(76.0);
    let bar = w * 0.42;
    pen.name(
        c,
        row,
        (Hand::Serif, 20.0, INK),
        format_name(s.format, pen.lang),
        (x, 10.0, bar - x),
    );
    let (under, ink) = if placed {
        (rank_name(s.rank, pen.lang), pen.ink)
    } else {
        (placement(s, pen.lang), FADED)
    };
    pen.name(
        c,
        row,
        (Hand::Sans, 16.0, ink),
        &under,
        (x, 37.0, bar + pen.px(60.0) - x),
    );
    let figures = pen.least(150.0, 104.0);
    let end = w - figures;
    // The bar stands where the lines leave it room, and beside an Elo: four
    // placement games are no balance yet.
    if placed && end - bar > pen.px(70.0) {
        pen.balance(
            c,
            row,
            (bar + pen.px(16.0), 22.0, end - bar - pen.px(16.0)),
            [s.wins, s.draws, s.losses],
        );
    }
    if placed {
        pen.word(
            c,
            row,
            (Hand::Serif, 22.0, INK),
            pen.lang.grouped(positive(s.elo)),
            (At::Right(0.0), 8.0),
        );
    }
    pen.word(
        c,
        row,
        (Hand::Sans, 15.0, FADED),
        pen.record([s.wins, s.draws, s.losses]),
        (At::Right(0.0), 38.0),
    );
}

/// A number and what it counts, one beside the other.
fn figures(c: &mut Commands, pen: &Pen, row: Entity, w: f32, all: &[(String, &str)]) {
    #[allow(clippy::cast_precision_loss)] // four at most
    for (at, (number, what)) in all.iter().enumerate() {
        let x = w * at as f32;
        let room = w - pen.px(10.0);
        pen.name(c, row, (Hand::Serif, 32.0, INK), number, (x, 2.0, room));
        pen.name(c, row, (Hand::Sans, 15.0, FADED), what, (x, 42.0, room));
    }
}

/// Games of every kind, and the line of the last ranked ones.
fn numbers<'a>(facts: &'a Facts, pen: &Pen) -> Option<Group<'a>> {
    let lang = pen.lang;
    let career = facts.person.profile.as_ref().map(|p| {
        p.formats.iter().filter(|s| s.track == Track::Player).fold(
            (0u32, 0u32),
            |(games, wins), s| {
                (
                    games.saturating_add(s.career.games),
                    wins.saturating_add(s.career.wins),
                )
            },
        )
    });
    let (games, wins, streak) = match facts.tally {
        Some(all) => (all.games, all.wins, all.streak),
        None => career
            .filter(|(games, _)| *games > 0)
            .map(|(games, wins)| (games, wins, None))?,
    };
    let mut all = vec![(
        lang.grouped(games.into()),
        Phrase::BookGamesPlayed.text(lang),
    )];
    if let Some(share) = share(wins, games) {
        all.push((share, Phrase::BookWins.text(lang)));
    }
    if let Some(streak) = streak {
        all.push((streak.to_string(), Phrase::BookBestStreak.text(lang)));
    }
    let format = facts.standing().map_or(Format::Standard, |s| s.format);
    let curve = facts.curve(format, 30);
    Some(
        Group::new(Side::Left, Phrase::BookInNumbers.text(lang)).row(
            82.0,
            move |c, pen, row, w| {
                figures(c, pen, row, w * 0.235, &all);
                let (Some(low), Some(high)) = (curve.iter().min(), curve.iter().max()) else {
                    return;
                };
                if curve.len() < 2 {
                    return;
                }
                #[allow(clippy::cast_precision_loss)] // an Elo
                pen.curve(
                    c,
                    row,
                    (w * 0.73, pen.px(8.0), w * 0.26, pen.px(38.0)),
                    &curve,
                    (*low as f32, *high as f32),
                );
                let words = Phrase::BookEloOfLast.fill(pen.lang, &[&curve.len().to_string()]);
                pen.word(
                    c,
                    row,
                    (Hand::Sans, 14.0, FADED),
                    words,
                    (At::Right(0.0), 54.0),
                );
            },
        ),
    )
}

/// What this device remembers as the best.
fn records<'a>(facts: &'a Facts, pen: &Pen) -> Option<Group<'a>> {
    if !facts.own() {
        return None;
    }
    let lang = pen.lang;
    let mut all: Vec<(String, &str)> = Vec::new();
    if let Some(elo) = facts.best.elo {
        all.push((
            lang.grouped(positive(elo)),
            Phrase::BookHighestElo.text(lang),
        ));
    }
    if let Some(gain) = facts.best.gain {
        all.push((format!("+{gain}"), Phrase::BookLargestGain.text(lang)));
    }
    if let Some(machines) = &facts.machines {
        if !machines.beaten.is_empty() {
            all.push((
                machines.beaten.len().to_string(),
                Phrase::BookAisBeaten.text(lang),
            ));
        }
        if let Some(share) = share(machines.wins, machines.games) {
            all.push((share, Phrase::BookAgainstAis.text(lang)));
        }
    }
    if all.is_empty() {
        return None;
    }
    let beaten = facts
        .machines
        .as_ref()
        .map(|m| m.beaten.join(", "))
        .filter(|names| !names.is_empty());
    Some(
        Group::new(Side::Left, Phrase::BookRecordsHead.text(lang)).row(
            70.0,
            move |c, pen, row, w| {
                figures(c, pen, row, w * 0.25, &all);
                let text = beaten.as_ref().map_or_else(
                    || Phrase::BookOneDevice.text(pen.lang).to_owned(),
                    |names| {
                        format!(
                            "{} {}",
                            Phrase::BookAiConquered.fill(pen.lang, &[names]),
                            Phrase::BookOneDevice.text(pen.lang)
                        )
                    },
                );
                let title = Phrase::BookRecordsHead.text(pen.lang).to_owned();
                pen.field(
                    c,
                    row,
                    (0.0, 0.0, w, pen.px(66.0)),
                    Lead::Note,
                    Point {
                        spoken: format!("{title}, {text}"),
                        note: Some(super::Note {
                            title,
                            text,
                            step: None,
                        }),
                        brackets: false,
                    },
                );
            },
        ),
    )
}

/// Three awards: the owner's pins, else the best, and the way to all.
fn honours<'a>(facts: &'a Facts, pen: &Pen) -> Option<Group<'a>> {
    if facts.whose == Whose::Nobody {
        return None;
    }
    let lang = pen.lang;
    let count = medals::count(facts);
    let mut group = Group::new(Side::Right, Phrase::BookTabAwards.text(lang));
    if count == 0 {
        // Nothing is claimed before the first answer.
        let known = facts.person.profile.is_some();
        return known.then(|| group.quiet(Phrase::ProfileNoAwards));
    }
    let all = Phrase::BookAllOf.fill(lang, &[&count.to_string()]);
    group = group.aside(all, Some(Lead::Go(Chapter::Awards, None)));
    let best = facts
        .person
        .awards
        .as_ref()
        .map_or_else(Vec::new, |a| awards::best(&a.medals, 3));
    let honours: Vec<_> = if facts.pins.is_empty() && best.is_empty() {
        facts
            .person
            .profile
            .iter()
            .flat_map(|p| &p.awards)
            .take(3)
            .cloned()
            .collect()
    } else {
        facts.pins.iter().take(3).cloned().collect()
    };
    if honours.is_empty() && best.is_empty() {
        return Some(group.quiet(Phrase::BookNothing));
    }
    Some(group.row(166.0, move |c, pen, row, w| {
        let pitch = w / 3.0;
        #[allow(clippy::cast_precision_loss)] // three at most
        if honours.is_empty() {
            for (at, medal) in best.iter().enumerate() {
                let from = pitch * at as f32;
                medals::cell(
                    c,
                    pen,
                    row,
                    medal,
                    (from, from + pitch, 104.0),
                    (17.0, false),
                );
            }
        } else {
            for (at, award) in honours.iter().enumerate() {
                let from = pitch * at as f32;
                medals::honour(c, pen, row, (award, facts), (from, from + pitch, 96.0));
            }
        }
    }))
}

/// The deck of the next game.
fn next_deck<'a>(facts: &'a Facts, pen: &Pen) -> Group<'a> {
    let group = Group::new(Side::Right, Phrase::BookNextDeck.text(pen.lang));
    let deck = facts.next.and_then(|at| facts.decks.get(at));
    let choose = |text: Phrase| {
        move |c: &mut Commands, pen: &Pen, row: Entity, at: (At, f32)| {
            pen.way(
                c,
                row,
                (text.text(pen.lang), pen.ink),
                at,
                Lead::Press(Press::Play(PlayPress::ChangeDeck)),
            );
        }
    };
    let Some(deck) = deck else {
        return group.row(56.0, move |c, pen, row, w| {
            let none = if facts.decks.is_empty() {
                Phrase::BookNoDeck
            } else {
                Phrase::ChooseDeckToBegin
            };
            if facts.decks.is_empty() {
                pen.name(
                    c,
                    row,
                    (Hand::Slant, 16.0, FADED),
                    none.text(pen.lang),
                    (0.0, 6.0, w),
                );
            }
            choose(Phrase::ChooseDeck)(
                c,
                pen,
                row,
                (
                    At::Left(0.0),
                    if facts.decks.is_empty() { 32.0 } else { 8.0 },
                ),
            );
        });
    };
    group.row(172.0, move |c, pen, row, w| {
        let wide = (w * 0.42).min(pen.px(206.0));
        super::shelf::picture(c, pen, row, deck, (0.0, pen.px(4.0), wide), wide);
        let x = wide + pen.px(20.0);
        deck_words(c, pen, row, deck, (x, w - x));
        choose(Phrase::BookChooseOther)(c, pen, row, (At::Right(0.0), 138.0));
    })
}

/// A deck's name, format, colours, rating and record, with its rank's
/// insignia at the end of the lines: nothing of ours lies on the picture.
pub(super) fn deck_words(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    deck: &Deck,
    (x, room): (f32, f32),
) {
    let placed = deck
        .rating
        .filter(|r| r.placement_games >= 10)
        .filter(|r| super::badge(r.rank, true).is_some_and(RankArt::is_placed))
        .filter(|_| super::shelf::pictured(deck));
    let badge = pen.px(64.0);
    let name = if placed.is_some() {
        room - badge - pen.px(6.0)
    } else {
        room
    };
    if let Some(rating) = placed {
        pen.insignia(
            c,
            row,
            (x + room - badge * 0.5, pen.px(4.0) + badge * 0.5, badge),
            rating.rank,
            true,
        );
    }
    pen.name(c, row, (Hand::Serif, 26.0, INK), &deck.name, (x, 0.0, name));
    let mut under = deck.format.clone();
    if deck.copies > 0 {
        let n = deck.copies as usize;
        let cards = Phrase::DraftCards.fill_count(pen.lang, n, &[&deck.copies.to_string()]);
        under = format!("{under} \u{b7} {cards}");
    }
    pen.name(c, row, (Hand::Sans, 16.0, FADED), &under, (x, 36.0, name));
    super::shelf::colours(c, pen, row, &deck.identity, (x, 62.0), 18.0);
    if let Some(rating) = deck.rating {
        let elo = pen.lang.grouped(positive(rating.elo));
        let text = Phrase::BookDeckElo.fill(pen.lang, &[&elo]);
        pen.name(c, row, (Hand::Serif, 19.0, pen.ink), &text, (x, 88.0, room));
    }
    if let Some(results) = super::shelf::results(deck, pen) {
        let y = if deck.rating.is_some() { 114.0 } else { 90.0 };
        pen.name(c, row, (Hand::Sans, 15.0, FADED), &results, (x, y, room));
    }
}

/// What waits, and what there is to say about another version.
fn news<'a>(facts: &'a Facts, pen: &Pen) -> Option<Group<'a>> {
    if facts.waits.is_none() && facts.news.is_none() {
        return None;
    }
    let mut group = Group::new(Side::Right, Phrase::BookNew.text(pen.lang));
    if let Some(waits) = &facts.waits {
        group = group.row(36.0, move |c, pen, row, w| {
            pen.dot(c, row, Vec2::new(pen.px(7.0), pen.px(19.0)), 5.0, RED);
            let x = pen.px(24.0);
            let way = pen.least(96.0, 64.0);
            pen.name(
                c,
                row,
                (Hand::Serif, 20.0, RED),
                waits,
                (x, 5.0, w - x - way),
            );
            pen.way(
                c,
                row,
                (Phrase::BookGoOn.text(pen.lang), RED),
                (At::Right(0.0), 9.0),
                Lead::Press(Press::Header(crate::lobby::header::HeaderPress::Return)),
            );
        });
    }
    if let Some(version) = &facts.news {
        group = group.row(32.0, move |c, pen, row, _| {
            pen.way(
                c,
                row,
                (version, pen.ink),
                (At::Left(0.0), 6.0),
                Lead::Press(Press::Hub(HubPress::Book(
                    crate::lobby::home::BookPress::News,
                ))),
            );
        });
    }
    Some(group)
}

/// The last three ranked games this device saw.
fn last_games<'a>(facts: &'a Facts, pen: &Pen) -> Option<Group<'a>> {
    if facts.games.is_empty() {
        return None;
    }
    let mut group = Group::new(Side::Right, Phrase::BookLastGames.text(pen.lang)).aside(
        Phrase::BookAll.text(pen.lang).to_owned(),
        Some(Lead::Go(Chapter::Games, None)),
    );
    group.even = true;
    for game in facts.games.iter().rev().take(3) {
        group = group.row(29.0, move |c, pen, row, w| {
            let lost = game.won == Some(false);
            let ink = if lost { RED } else { INK };
            pen.word(
                c,
                row,
                (Hand::Serif, 17.0, ink),
                result(game.won, pen.lang),
                (At::Left(pen.px(4.0)), 4.0),
            );
            pen.word(
                c,
                row,
                (Hand::Serif, 17.0, INK),
                format_name(game.format, pen.lang),
                (At::Left(pen.px(34.0)), 4.0),
            );
            let elo = pen.lang.grouped(positive(game.elo));
            pen.word(
                c,
                row,
                (Hand::Sans, 15.0, FADED),
                elo,
                (At::Right(w * 0.24), 5.0),
            );
            pen.word(
                c,
                row,
                (Hand::Serif, 17.0, ink),
                signed(game.delta),
                (At::Right(0.0), 4.0),
            );
        });
    }
    Some(group)
}

/// The one mark for a result.
fn result(won: Option<bool>, lang: Lang) -> &'static str {
    match won {
        Some(true) => Phrase::BookMarkWon,
        Some(false) => Phrase::BookMarkLost,
        None => Phrase::BookMarkDrawn,
    }
    .text(lang)
}

pub(super) fn signed(delta: i32) -> String {
    if delta < 0 {
        format!("\u{2212}{}", delta.unsigned_abs())
    } else {
        format!("+{delta}")
    }
}

/// What a visitor sees of the decks: the best of each format.
fn best_decks<'a>(facts: &'a Facts, pen: &Pen) -> Option<Group<'a>> {
    let profile = facts.person.profile.as_ref()?;
    let decks: Vec<&Standing> = profile
        .formats
        .iter()
        .filter(|s| s.track == Track::Deck && s.games > 0)
        .collect();
    if decks.is_empty() {
        return None;
    }
    let mut group = Group::new(Side::Right, Phrase::BookBestDecks.text(pen.lang)).aside(
        Phrase::BookAll.text(pen.lang).to_owned(),
        Some(Lead::Go(Chapter::Decks, None)),
    );
    for standing in decks {
        group = group.row(70.0, move |c, pen, row, w| {
            ladder_line(c, pen, row, w, standing);
        });
    }
    Some(group)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_result_is_one_mark_in_every_language() {
        for lang in Lang::ALL {
            let marks = [Some(true), Some(false), None].map(|won| result(won, lang));
            for mark in &marks {
                assert_eq!(mark.chars().count(), 1, "{lang:?}: {marks:?}");
            }
            assert!(marks[0] != marks[1] && marks[1] != marks[2], "{lang:?}");
        }
        assert_eq!(
            (signed(14), signed(-12)),
            ("+14".into(), "\u{2212}12".into())
        );
    }
}
