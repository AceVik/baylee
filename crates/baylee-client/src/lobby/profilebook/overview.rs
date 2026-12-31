//! The first chapter: who this is, and what stands out.

use super::facts::{Deck, Facts, Status, Whose};
use super::pen::{At, FADED, Group, HAIR, Hand, INK, Pen, RED, share};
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
    if facts.whose == Whose::Other
        && facts.person.failed
        && !facts.person.closed
        && facts.person.profile.is_none()
    {
        return vec![super::visitor::failed(
            Group::new(Side::Left, &facts.name),
            pen,
        )];
    }
    let header = Group::bare(Side::Left);
    if facts.whose == Whose::Other && facts.person.closed {
        return vec![
            header.message(Phrase::BookClosed, HEADER, |c, pen, row, w, line| {
                owner(c, pen, row, w, facts, Some(line));
            }),
        ];
    }
    let mut all = vec![header.row(HEADER, |c, pen, row, w| {
        owner(c, pen, row, w, facts, None);
    })];
    if facts.whose == Whose::Nobody {
        all.push(nobody(facts));
    }
    all.extend(season(facts, pen));
    all.extend(numbers(facts, pen));
    all.extend(records(facts, pen));
    if facts.whose == Whose::Other {
        all.push(super::visitor::highlights(facts, pen));
    }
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

/// The portrait in its frame, the name, the rank, and the player's story.
fn owner(c: &mut Commands, pen: &Pen, row: Entity, w: f32, facts: &Facts, message: Option<Phrase>) {
    let side = pen.px(176.0);
    super::paper::portrait(c, pen, row, facts, side);
    let x = side + pen.px(18.0);
    let room = w - x;
    let ai = facts.person.profile.as_ref().and_then(|p| p.ai.as_ref());
    // Only the short tag stands at the end of the name's line; what an
    // artificial player is has a line of its own, so no label takes the
    // name's room.
    let under = facts.tag.clone().unwrap_or_default();
    let free = name_room(pen, room, &under);
    // A long name is written smaller before it is cut, and cut with its
    // three dots, never in the middle of a letter.
    let size = pen
        .fitting(std::iter::once(facts.name.as_str()), NAME_FILL * free, NAME)
        .max(NAME_LEAST);
    // By the pen's own measure at that size, so a name that can be whole is.
    let wide = pen.breadth_of(&facts.name, size);
    let size = if wide > NAME_FILL * free {
        (size * NAME_FILL * free / wide * 0.995).max(NAME_LEAST)
    } else {
        size
    };
    let top = 10.0 + (NAME - size) * 0.62;
    let shown = name_cut(&facts.name, NAME_FILL * free, |text| {
        pen.breadth_of(text, size)
    });
    let line = c
        .spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(pen.px(top)),
                width: px(free),
                align_items: AlignItems::Baseline,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // Its first letter in the league's ink, as a scribe would set it off.
    let mut letters = shown.chars();
    let first: String = letters.next().into_iter().collect();
    pen.run(c, line, (Hand::Name, size, pen.bright), &first);
    pen.run(c, line, (Hand::Name, size, INK), letters.as_str());
    if !under.is_empty() {
        pen.word(
            c,
            row,
            (Hand::Sans, 15.0, FADED),
            under,
            (At::Right(0.0), 36.0),
        );
    }
    if let Some(line) = message {
        pen.long(
            c,
            row,
            (Hand::Slant, 18.0, INK),
            line.text(pen.lang),
            (x, 74.0, room),
        );
        return;
    }
    if let Some(best) = facts.standing() {
        let format = format_name(best.format, pen.lang);
        if best.placement_games < 10 {
            pen.name(
                c,
                row,
                (Hand::Strong, 19.0, INK),
                &placement(best, pen.lang),
                (x, 72.0, room),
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
                        top: px(pen.px(68.0)),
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
            pen.run(c, line, (Hand::Name, 25.0, pen.bright), &rank);
            pen.run(c, line, (Hand::Strong, 18.0, INK), &elo);
            pen.run(
                c,
                line,
                (Hand::Serif, 18.0, FADED),
                &format!("\u{b7} {format}"),
            );
        }
    }
    let label = ai.map(|ai| baylee_client_core::aiplayers::label(ai, pen.lang));
    tell(c, pen, row, facts, (x, room), label.as_deref());
    pen.flourish(c, row, (pen.px(HEADER - 3.0), w));
}

/// What stands under the rank: an artificial player's introduction, the
/// story where it has room, or else only when the book began.
fn tell(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    facts: &Facts,
    (x, room): (f32, f32),
    ai: Option<&str>,
) {
    let told = (x, STORY_FROM, room);
    if let Some(label) = ai {
        // What kind of player this is, in a line of its own, then its
        // introduction.
        pen.name(c, row, (Hand::Sans, 15.0, FADED), label, told);
        let intro = Phrase::ProfileAiIntro.text(pen.lang);
        let below = (x, STORY_FROM + AI_LINE, room);
        pen.long(c, row, (Hand::Slant, 14.0, FADED), intro, below);
    } else if let Some(story) = story(facts, pen).filter(|s| fits(pen, s, room)) {
        pen.long(
            c,
            row,
            (Hand::Slant, STORY, INK.mix(&FADED, 0.55)),
            &story,
            told,
        );
    } else if let Some((year, month)) = facts.since {
        // Where the story has no room, when it began.
        let month = super::month(pen.lang, month);
        let since = Phrase::BookSince.fill(pen.lang, &[month, &year.to_string()]);
        pen.name(c, row, (Hand::Slant, 16.0, FADED), &since, told);
    }
}

/// The name's size, the least it is written in before it is cut, and how
/// much of its room it may fill: the heavy hand runs wider than is measured.
const NAME: f32 = 46.0;
const NAME_LEAST: f32 = 24.0;
const NAME_FILL: f32 = 0.9;
/// The height of an artificial player's label above its introduction.
const AI_LINE: f32 = 22.0;

/// The room the name has in its line: all of it but the tag's.
fn name_room(pen: &Pen, room: f32, tag: &str) -> f32 {
    let tag = if tag.is_empty() {
        0.0
    } else {
        pen.breadth_of(tag, 15.0) + pen.px(12.0)
    };
    (room - tag).max(0.0)
}

/// A name as it is written into `room`, by the measure `wide`: whole, or
/// as many of its letters as have room and three dots in one sign. It is
/// cut here, before it is drawn, so it is never cut in the middle of a
/// letter and does not wait a frame for its measure.
fn name_cut(name: &str, room: f32, wide: impl Fn(&str) -> f32) -> String {
    if wide(name) <= room {
        return name.to_owned();
    }
    // As many letters as, with the dots, have room: one fewer at a time.
    let mut keep = name.chars().count().saturating_sub(1);
    loop {
        let mut cut: String = name.chars().take(keep).collect();
        cut.push('\u{2026}');
        if keep <= 1 || wide(&cut) <= room {
            return cut;
        }
        keep -= 1;
    }
}

/// The height of the first row: the portrait and what stands beside it.
const HEADER: f32 = 200.0;
/// The size the story is written in, and where it begins in the first row.
const STORY: f32 = 15.5;
const STORY_FROM: f32 = 104.0;

/// Whether the story has room beside the portrait: its letters keep their
/// least size in a small book, where the row itself is lower.
fn fits(pen: &Pen, story: &str, room: f32) -> bool {
    let high = pen.px(HEADER - STORY_FROM - 10.0);
    pen.lines(story, STORY, room) * pen.size(STORY) * 1.32 <= high
}

/// The player's story in one or two sentences, from what is known: when the
/// book was begun, and the games in it. Each sentence stands by itself, so
/// one that cannot be said is left out.
pub(super) fn story(facts: &Facts, pen: &Pen) -> Option<String> {
    let lang = pen.lang;
    let began = facts.since.map(|(year, month)| {
        Phrase::BookStoryBegan.fill(lang, &[super::month(lang, month), &year.to_string()])
    });
    let games = played(facts).and_then(|played| {
        let share = share(played.wins, played.games)?;
        let n = lang.grouped(played.games.into());
        let count = usize::try_from(played.games).unwrap_or(usize::MAX);
        let phrase = if played.ranked {
            Phrase::BookStoryRanked
        } else {
            Phrase::BookStoryGames
        };
        Some(phrase.fill_count(lang, count, &["", &n, &share]))
    });
    let told: Vec<String> = began.into_iter().chain(games).collect();
    // A full stop of these scripts brings its own space.
    let between = match lang {
        Lang::Ja | Lang::ZhHans | Lang::ZhHant => "",
        _ => " ",
    };
    (!told.is_empty()).then(|| told.join(between))
}

/// The games a book counts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Counted {
    pub games: u32,
    pub wins: u32,
    /// The best run of wins, where this device saw the games.
    pub streak: Option<u32>,
    /// Only ranked games are counted.
    pub ranked: bool,
}

/// Games played and won, for the story and the figures alike. This device
/// counts every game it saw, the ranked record every ranked game anywhere:
/// the larger of the two is told, so a new computer does not say "one game"
/// beside a full record, and it is said when only ranked games are counted.
pub(super) fn played(facts: &Facts) -> Option<Counted> {
    let career = facts.person.profile.as_ref().map(|profile| {
        profile
            .formats
            .iter()
            .filter(|s| s.track == Track::Player)
            .fold((0u32, 0u32), |(games, wins), s| {
                (
                    games.saturating_add(s.career.games),
                    wins.saturating_add(s.career.wins),
                )
            })
    });
    let seen = facts.tally;
    let ranked =
        career.filter(|(games, _)| *games > 0 && seen.is_none_or(|all| *games > all.games));
    match (ranked, seen) {
        (Some((games, wins)), _) => Some(Counted {
            games,
            wins,
            streak: seen.and_then(|all| all.streak),
            ranked: true,
        }),
        (None, Some(all)) => Some(Counted {
            games: all.games,
            wins: all.wins,
            streak: all.streak,
            ranked: false,
        }),
        (None, None) => None,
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
        if facts.whose == Whose::Other {
            return Some(super::visitor::strokes(
                Group::new(Side::Left, head),
                70.0,
                3,
            ));
        }
        let quiet = if facts.person.failed {
            Phrase::ProfileReadFailed
        } else {
            // Nothing is claimed while the first answer is still out.
            return None;
        };
        return Some(Group::new(Side::Left, head).quiet(quiet));
    };
    let mut group = Group::new(Side::Left, format!("{head} \u{b7} {}", profile.season.name));
    if facts.whose == Whose::Other && facts.person.failed {
        group = super::visitor::status(group, super::facts::Status::Failed);
    }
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
    let placed = s.placement_games >= 10;
    pen.standing(c, row, (pen.px(30.0), pen.px(36.0), pen.px(58.0)), s);
    let x = pen.px(76.0);
    let bar = w * 0.42;
    pen.name(
        c,
        row,
        (Hand::Strong, 20.0, INK),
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
            (Hand::Name, 22.0, INK),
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
        pen.name(c, row, (Hand::Name, 32.0, INK), number, (x, 2.0, room));
        pen.name(c, row, (Hand::Sans, 15.0, FADED), what, (x, 42.0, room));
    }
}

/// Games of every kind, and the line of the last ranked ones.
fn numbers<'a>(facts: &'a Facts, pen: &Pen) -> Option<Group<'a>> {
    let lang = pen.lang;
    let Counted {
        games,
        wins,
        streak,
        ..
    } = played(facts)?;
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

/// Three awards: the owner's pins, else the best medals, else the ranks, and
/// the way to all.
fn honours<'a>(facts: &'a Facts, pen: &Pen) -> Option<Group<'a>> {
    if facts.whose == Whose::Nobody {
        return None;
    }
    let lang = pen.lang;
    let count = medals::count(facts);
    let mut group = Group::new(Side::Right, Phrase::BookTabAwards.text(lang));
    if facts.whose == Whose::Other && facts.person.awards.is_none() {
        match facts.person.public.awards {
            Status::Reading => return Some(super::visitor::strokes(group, 166.0, 1)),
            Status::Failed => return Some(super::visitor::status(group, Status::Failed)),
            Status::Ready => (),
        }
    }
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
    // Somebody with a rank and nothing else yet shows that.
    let ranks: Vec<medals::Rung> = match (&facts.pins[..], best.is_empty()) {
        ([], false) => Vec::new(),
        ([], true) => medals::ranks(facts, pen).take(3).collect(),
        (pins, _) => pins
            .iter()
            .take(3)
            .map(|pin| medals::Rung::won(pin, facts, pen))
            .collect(),
    };
    Some(group.row(166.0, move |c, pen, row, w| {
        let pitch = w / 3.0;
        #[allow(clippy::cast_precision_loss)] // three at most
        if ranks.is_empty() {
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
            for (at, rung) in ranks.iter().enumerate() {
                let from = pitch * at as f32;
                rung.draw(c, pen, row, (from, from + pitch, 96.0));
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
    pen.name(c, row, (Hand::Name, 26.0, INK), &deck.name, (x, 0.0, name));
    let mut under = deck.format.clone();
    if deck.size.cards > 0 {
        let cards = deck.size.words(pen.lang).unwrap_or_else(|| {
            let n = deck.size.cards;
            Phrase::DraftCards.fill_count(pen.lang, n as usize, &[&n.to_string()])
        });
        under = format!("{under} \u{b7} {cards}");
    }
    pen.name(c, row, (Hand::Sans, 16.0, FADED), &under, (x, 36.0, name));
    super::shelf::colours(c, pen, row, &deck.identity, (x, 62.0), 18.0);
    if let Some(rating) = deck.rating {
        let elo = pen.lang.grouped(positive(rating.elo));
        let text = Phrase::BookDeckElo.fill(pen.lang, &[&elo]);
        pen.name(
            c,
            row,
            (Hand::Strong, 19.0, pen.ink),
            &text,
            (x, 88.0, room),
        );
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
                (Hand::Strong, 20.0, RED),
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

/// The last ranked games this device saw, as a ledger: one ruled line each.
fn last_games<'a>(facts: &'a Facts, pen: &Pen) -> Option<Group<'a>> {
    if facts.games.is_empty() {
        return None;
    }
    let mut group = Group::new(Side::Right, Phrase::BookLastGames.text(pen.lang)).aside(
        Phrase::BookAll.text(pen.lang).to_owned(),
        Some(Lead::Go(Chapter::Games, None)),
    );
    // Five where the page has the room: two lines of news take one of them.
    let many = if facts.waits.is_some() && facts.news.is_some() {
        4
    } else {
        5
    };
    for (at, game) in facts.games.iter().rev().take(many).enumerate() {
        group = group.row(31.0, move |c, pen, row, w| {
            let lost = game.won == Some(false);
            if at > 0 {
                pen.ink(c, row, (0.0, 0.0, w, pen.point), HAIR.with_alpha(0.3));
            }
            let mark = pen.least(21.0, 20.0);
            pen.outcome(
                c,
                row,
                game.won,
                (mark * 0.5 + pen.px(2.0), pen.px(16.0), mark),
            );
            pen.word(
                c,
                row,
                (Hand::Strong, 17.0, INK),
                format_name(game.format, pen.lang),
                (At::Left(mark + pen.px(14.0)), 5.0),
            );
            let elo = pen.lang.grouped(positive(game.elo));
            pen.word(
                c,
                row,
                (Hand::Sans, 15.0, FADED),
                elo,
                (At::Right(w * 0.2), 6.0),
            );
            // A loss is red and lighter, a win in the heavy hand: the sign
            // and the weight say it without the colour.
            let (hand, ink) = if lost {
                (Hand::Serif, RED)
            } else {
                (Hand::Name, INK)
            };
            pen.word(
                c,
                row,
                (hand, 17.0, ink),
                signed(game.delta),
                (At::Right(pen.px(2.0)), 5.0),
            );
        });
    }
    Some(group)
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
    let public = &facts.person.public;
    let decks: Vec<_> = Format::ALL
        .iter()
        .filter_map(|format| {
            public
                .covers
                .iter()
                .filter_map(|cover| Some((cover, cover.standing(&public.seasons)?)))
                .filter(|(_, s)| s.format == *format && s.games > 0)
                .max_by_key(|(_, s)| (s.rank.league, s.elo))
        })
        .collect();
    let heading = Group::new(Side::Right, Phrase::BookBestDecks.text(pen.lang));
    if decks.is_empty() {
        return (public.decks == Status::Reading || public.ranks == Status::Reading)
            .then(|| super::visitor::strokes(heading, 80.0, 2));
    }
    let mut group = heading.aside(
        Phrase::BookAll.text(pen.lang).to_owned(),
        Some(Lead::Go(Chapter::Decks, None)),
    );
    for (cover, standing) in decks {
        group = group.row(80.0, move |c, pen, row, w| {
            let x = if let Some(id) = cover.prints.first() {
                super::visitor::print(
                    c,
                    row,
                    id,
                    (pen.px(3.0), pen.px(7.0), pen.px(46.0), pen.px(64.0)),
                    false,
                );
                pen.px(66.0)
            } else {
                0.0
            };
            let room = w - x - pen.px(76.0);
            pen.name(
                c,
                row,
                (Hand::Strong, 22.0, INK),
                &cover.name,
                (x, 8.0, room),
            );
            let rank = if standing.placement_games < 10 {
                placement(standing, pen.lang)
            } else {
                rank_name(standing.rank, pen.lang)
            };
            let label = format!(
                "{} · {rank} · {}",
                format_name(standing.format, pen.lang),
                pen.lang.grouped(positive(standing.elo))
            );
            pen.name(c, row, (Hand::Sans, 17.0, FADED), &label, (x, 40.0, room));
            pen.standing(
                c,
                row,
                (w - pen.px(34.0), pen.px(40.0), pen.px(66.0)),
                standing,
            );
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
            // The marks the pen writes into its discs (`Pen::outcome`).
            let marks = [
                Phrase::BookMarkWon,
                Phrase::BookMarkLost,
                Phrase::BookMarkDrawn,
            ]
            .map(|mark| mark.text(lang));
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

    fn pen_of(fonts: &crate::hud::UiFonts, lang: Lang) -> Pen<'_> {
        Pen::plain(fonts, lang, 1.0)
    }

    /// The story is whole sentences in every language: every slot filled,
    /// the year and the grouped number of games in it, and two sentences
    /// where both are known.
    #[test]
    fn the_story_is_told_in_every_language() {
        let fonts = crate::hud::UiFonts::default();
        let facts = super::super::samples::own();
        let games = played(&facts).expect("the sample has played").games;
        for lang in Lang::ALL {
            let pen = pen_of(&fonts, lang);
            let told = story(&facts, &pen).expect("a story");
            assert!(!told.contains(['{', '}', '$']), "{lang:?}: {told}");
            assert!(told.contains("2025"), "{lang:?}: {told}");
            assert!(
                told.contains(&lang.grouped(games.into())),
                "{lang:?}: {told}"
            );
            assert!(told.contains('%'), "{lang:?}: {told}");
            let began = Phrase::BookStoryBegan.fill(lang, &["", "2025"]);
            assert!(told.len() > began.len() + 8, "{lang:?}: a second sentence");
            // It begins with a word, not with a number.
            assert!(!told.starts_with(|c: char| c.is_ascii_digit()), "{lang:?}");
        }
    }

    /// Each sentence stands by itself: without the day the book was begun
    /// only the games are told, without a game only the beginning, and
    /// nothing is made up where nothing is known.
    #[test]
    fn the_story_says_only_what_is_known() {
        let fonts = crate::hud::UiFonts::default();
        let pen = pen_of(&fonts, Lang::En);
        let mut facts = super::super::samples::own();
        facts.since = None;
        let games = story(&facts, &pen).expect("the games alone");
        assert!(games.contains("games have been played") && !games.contains("begun"));
        let mut facts = super::super::samples::own();
        facts.tally = Some(super::super::facts::Tally {
            games: 1,
            wins: 1,
            streak: None,
        });
        // A new computer has seen one game, the ranked record holds many:
        // the record is told, and it is said that it is the ranked one.
        let record = story(&facts, &pen).expect("the ranked record");
        assert!(record.contains("ranked games have been played"), "{record}");
        assert!(!record.contains(" 1 game"), "{record}");
        assert_eq!(played(&facts).map(|p| p.ranked), Some(true));
        // Without a ranked record the device's own count stands.
        facts.person.profile = None;
        let one = story(&facts, &pen).expect("one game");
        assert!(one.ends_with("1 game has been played so far."), "{one}");
        assert_eq!(
            played(&facts).map(|p| (p.games, p.ranked)),
            Some((1, false))
        );
        // The two sentences join without a space after a full stop that
        // brings its own.
        let own = super::super::samples::own();
        let told = story(&own, &pen_of(&fonts, Lang::Ja)).expect("a story");
        assert!(!told.contains("\u{3002} "), "{told}");
        let nobody = super::super::samples::nobody(true);
        assert_eq!(story(&nobody, &pen), None);
    }

    /// Beside the portrait the story has room in every language at the
    /// sizes the open book is shown in, so the bare "with us since" line is
    /// only what a small page falls back to.
    #[test]
    fn the_story_has_room_beside_the_portrait() {
        let fonts = crate::hud::UiFonts::default();
        let facts = super::super::samples::own();
        for lang in Lang::ALL {
            let pen = pen_of(&fonts, lang);
            let told = story(&facts, &pen).expect("a story");
            // A page of the open book is 510 wide at full size.
            let room = pen.px(510.0 - 194.0);
            assert!(fits(&pen, &told, room), "{lang:?}: {told}");
        }
    }
}
