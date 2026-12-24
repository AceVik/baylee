//! The Ranked chapter: one format's season in full.

use super::facts::Facts;
use super::overview::{placement, positive, signed};
use super::pen::{At, FADED, Group, HAIR, Hand, INK, Pen, RED};
use super::{Ask, Lead, Point, medals};
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::profilebook::Side;
use baylee_client_core::ranks::api::{Award, Format, Season, Standing, Track};
use baylee_client_core::ranks::{self, Profile, format_name, rank_name};
use bevy::prelude::*;

/// The profile of the season this chapter shows; none while an earlier one
/// is on its way.
fn shown(facts: &Facts) -> Option<&Profile> {
    match &facts.season {
        Some((_, older)) => older.as_ref(),
        None => facts.person.profile.as_ref(),
    }
}

fn row_of(profile: &Profile, format: Format, track: Track) -> Option<&Standing> {
    profile
        .formats
        .iter()
        .find(|s| s.format == format && s.track == track && (s.games > 0 || s.placement_games > 0))
}

pub(super) fn groups<'a>(facts: &'a Facts, pen: &Pen) -> Vec<Group<'a>> {
    let lang = pen.lang;
    let format = facts.format();
    let mut all = vec![Group::bare(Side::Left).row(46.0, move |c, pen, row, _| {
        tabs(c, pen, row, format);
    })];
    let Some(profile) = shown(facts) else {
        let line = if facts.person.failed {
            Phrase::ProfileReadFailed
        } else if facts.season.is_some() || facts.person.reading {
            Phrase::AdventLoading
        } else {
            Phrase::BookNoRanked
        };
        all.push(Group::bare(Side::Left).quiet(line));
        return all;
    };
    let head = |track| {
        format!(
            "{} \u{b7} {}",
            profile.season.name,
            if track == Track::Deck {
                Phrase::ProfileDeck
            } else {
                Phrase::ProfilePlayer
            }
            .text(lang)
        )
    };
    match row_of(profile, format, Track::Player) {
        Some(standing) => all.push(Group::new(Side::Left, head(Track::Player)).row(
            252.0,
            move |c, pen, row, w| {
                large(c, pen, row, w, (standing, facts));
            },
        )),
        None => all.push(Group::new(Side::Left, head(Track::Player)).quiet(Phrase::BookNoRanked)),
    }
    if let Some(deck) = row_of(profile, format, Track::Deck) {
        // A visitor's right page has no chart: the deck stands there.
        let side = if facts.own() { Side::Left } else { Side::Right };
        all.push(
            Group::new(side, head(Track::Deck)).row(76.0, move |c, pen, row, w| {
                super::overview::ladder_line(c, pen, row, w, deck);
            }),
        );
    }
    if let Some(standing) = row_of(profile, format, Track::Player)
        && standing.career.games > standing.games
    {
        all.push(Group::bare(Side::Left).row(30.0, move |c, pen, row, w| {
            let k = standing.career;
            let record = pen.record([k.wins, k.draws, k.losses]);
            let text = Phrase::BookCareer.fill(pen.lang, &[&record]);
            pen.name(c, row, (Hand::Slant, 16.0, FADED), &text, (0.0, 4.0, w));
        }));
    }
    all.extend(chart(facts, profile, format, pen));
    all.extend(seasons(facts, format, pen));
    all.extend(honours(facts, profile, format, pen));
    all
}

/// The three formats as words, the open one underlined in the metal.
fn tabs(c: &mut Commands, pen: &Pen, row: Entity, open: Format) {
    let line = c
        .spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                column_gap: px(pen.px(26.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for format in Format::ALL {
        let on = format == open;
        let name = format_name(format, pen.lang);
        let tab = c
            .spawn((
                ChildOf(line),
                Node {
                    padding: UiRect::vertical(px(pen.px(5.0))),
                    border: UiRect::bottom(px(if on { 2.0 } else { 1.0 })),
                    ..default()
                },
                BorderColor::all(if on { pen.ink } else { HAIR }),
            ))
            .id();
        let ink = if on { INK } else { FADED };
        pen.run(
            c,
            tab,
            (if on { Hand::Name } else { Hand::Serif }, 19.0, ink),
            name,
        );
        pen.stop(c, tab, Lead::Ask(Ask::Format(format)), Point::plain(name));
    }
}

/// The rank of one format, with the way to the next.
fn large(c: &mut Commands, pen: &Pen, row: Entity, w: f32, (s, facts): (&Standing, &Facts)) {
    let side = pen.px(176.0);
    pen.insignia(
        c,
        row,
        (side * 0.5, side * 0.5 + pen.px(6.0), side),
        s.rank,
        false,
    );
    let x = side + pen.px(22.0);
    let room = w - x;
    if s.placement_games < 10 {
        pen.name(
            c,
            row,
            (Hand::Strong, 28.0, INK),
            &placement(s, pen.lang),
            (x, 34.0, room),
        );
        #[allow(clippy::cast_precision_loss)] // ten at most
        for n in 0..10u8 {
            let at = Vec2::new(x + pen.px(9.0 + 21.0 * f32::from(n)), pen.px(92.0));
            let ink = if n < s.placement_games {
                INK
            } else {
                INK.with_alpha(0.2)
            };
            pen.dot(c, row, at, 6.0, ink);
        }
    } else {
        let name = rank_name(s.rank, pen.lang);
        pen.name(
            c,
            row,
            (Hand::Name, 36.0, pen.bright),
            &name,
            (x, 10.0, room),
        );
        let elo = Phrase::RankedElo.fill(pen.lang, &[&pen.lang.grouped(positive(s.elo))]);
        pen.name(c, row, (Hand::Strong, 26.0, INK), &elo, (x, 60.0, room));
        if let Some(next) = ranks::next(s.rank) {
            let words = Phrase::ProfileNext.fill(pen.lang, &[&rank_name(next, pen.lang)]);
            pen.name(c, row, (Hand::Sans, 16.0, FADED), &words, (x, 104.0, room));
        }
        if let Some(place) = facts.position {
            let words = Phrase::BookPosition.fill(pen.lang, &[&place.to_string()]);
            pen.name(c, row, (Hand::Sans, 16.0, INK), &words, (x, 130.0, room));
        }
    }
    let record = [s.wins, s.draws, s.losses];
    pen.balance(c, row, (0.0, 202.0, w), record);
    pen.word(
        c,
        row,
        (Hand::Sans, 16.0, INK),
        pen.record(record),
        (At::Left(0.0), 218.0),
    );
    if let Some(share) = super::pen::share(s.wins, s.games) {
        let words = format!("{share} {}", Phrase::BookWins.text(pen.lang));
        pen.word(
            c,
            row,
            (Hand::Sans, 16.0, FADED),
            words,
            (At::Right(0.0), 218.0),
        );
    }
}

/// The season's Elo as this device saw it, its highest point named.
fn chart<'a>(facts: &'a Facts, profile: &Profile, format: Format, pen: &Pen) -> Option<Group<'a>> {
    if !facts.own() || facts.season.is_some() {
        return None;
    }
    let season: usize = profile
        .formats
        .iter()
        .find(|s| s.format == format && s.track == Track::Player)
        .map_or(0, |s| s.games as usize);
    let line = facts.curve(format, season.min(200));
    if line.len() < 2 {
        return None;
    }
    Some(
        Group::new(Side::Right, Phrase::BookEloCurve.text(pen.lang)).row(
            250.0,
            move |c, pen, row, w| {
                let (low, high) = (
                    line.iter().copied().min().unwrap_or(0),
                    line.iter().copied().max().unwrap_or(0),
                );
                let (x, y) = (pen.px(58.0), pen.px(26.0));
                let (cw, ch) = (w - x - pen.px(8.0), pen.px(176.0));
                #[allow(clippy::cast_precision_loss)] // an Elo
                let (l, h) = (low as f32, high as f32);
                for (value, at) in [(high, 0.0), (low, 1.0)] {
                    pen.ink(c, row, (x, y + ch * at, cw, pen.point), HAIR);
                    pen.word(
                        c,
                        row,
                        (Hand::Sans, 14.0, FADED),
                        pen.lang.grouped(positive(value)),
                        (At::Left(0.0), (y + ch * at) / pen.s - 9.0),
                    );
                }
                pen.curve(c, row, (x, y, cw, ch), &line, (l, h));
                // The highest point keeps its dot.
                if let Some(peak) = line.iter().position(|v| *v == high) {
                    #[allow(clippy::cast_precision_loss)]
                    let along = peak as f32 / (line.len() - 1) as f32;
                    pen.dot(c, row, Vec2::new(x + cw * along, y), 4.0, pen.ink);
                }
                let last = line[line.len() - 1] - line[0];
                let words = format!(
                    "{} \u{b7} {}",
                    Phrase::BookEloOfLast.fill(pen.lang, &[&line.len().to_string()]),
                    signed(last)
                );
                let ink = if last < 0 { RED } else { FADED };
                pen.word(
                    c,
                    row,
                    (Hand::Sans, 14.0, ink),
                    words,
                    (At::Right(0.0), 216.0),
                );
            },
        ),
    )
}

/// The earlier seasons, each with what it ended on; pressing one shows it.
fn seasons<'a>(facts: &'a Facts, format: Format, pen: &Pen) -> Option<Group<'a>> {
    if facts.seasons.is_empty() {
        return None;
    }
    let current = facts.person.profile.as_ref()?;
    let honours: &[Award] = &current.awards;
    let all: Vec<(&Season, bool)> = std::iter::once((&current.season, facts.season.is_none()))
        .chain(facts.seasons.iter().map(|s| {
            let open = facts.season.as_ref().is_some_and(|(id, _)| *id == s.id);
            (s, open)
        }))
        .take(12)
        .collect();
    let mut group = Group::new(Side::Right, Phrase::BookYourSeasons.text(pen.lang));
    for line in all.chunks(4) {
        let line = line.to_vec();
        group = group.row(96.0, move |c, pen, row, w| {
            let pitch = w / 4.0;
            #[allow(clippy::cast_precision_loss)] // four at most
            for (at, (season, open)) in line.iter().enumerate() {
                let from = pitch * at as f32;
                let mid = from + pitch * 0.5;
                let now = season.id == current.season.id;
                let rank = if now {
                    row_of(current, format, Track::Player)
                        .filter(|s| s.placement_games >= 10)
                        .map(|s| s.rank)
                } else {
                    finish(honours, season, format)
                };
                if *open {
                    pen.ink(
                        c,
                        row,
                        (from, 0.0, pitch, pen.px(90.0)),
                        INK.with_alpha(0.07),
                    );
                }
                // A season without a finish keeps an empty ring.
                let none = baylee_client_core::ranks::api::Rank {
                    league: baylee_client_core::ranks::api::League::Unranked,
                    division: None,
                    champion_place: None,
                };
                let at = (mid, pen.px(34.0), pen.px(56.0));
                pen.insignia(c, row, at, rank.unwrap_or(none), false);
                pen.under(
                    c,
                    row,
                    (Hand::Sans, 14.0, if *open { INK } else { FADED }),
                    &season.name,
                    (from + pen.px(3.0), 64.0, from + pitch - pen.px(3.0)),
                );
                pen.field(
                    c,
                    row,
                    (from, 0.0, pitch, pen.px(90.0)),
                    Lead::Ask(Ask::Season((!now).then_some(season.id))),
                    Point::plain(&season.name),
                );
            }
        });
    }
    Some(group)
}

/// What a season ended on in this format.
fn finish(
    honours: &[Award],
    season: &Season,
    format: Format,
) -> Option<baylee_client_core::ranks::api::Rank> {
    use baylee_client_core::ranks::api::AwardKind;
    honours
        .iter()
        .find(|a| {
            a.kind == AwardKind::SeasonFinish
                && a.season == season.id
                && a.format == format
                && a.track == Track::Player
        })
        .map(|a| a.rank)
}

/// The honours of the season on this spread.
fn honours<'a>(
    facts: &'a Facts,
    profile: &'a Profile,
    format: Format,
    pen: &Pen,
) -> Option<Group<'a>> {
    let honours: Vec<&Award> = profile
        .awards
        .iter()
        .filter(|a| a.season == profile.season.id && a.format == format)
        .take(4)
        .collect();
    if honours.is_empty() {
        return None;
    }
    Some(
        Group::new(Side::Right, Phrase::BookHonoursHead.text(pen.lang)).row(
            126.0,
            move |c, pen, row, w| {
                let pitch = pen.px(120.0).min(w / 2.0);
                #[allow(clippy::cast_precision_loss)] // four at most
                for (at, award) in honours.iter().enumerate() {
                    let from = pitch * at as f32;
                    if from + pitch <= w + 1.0 {
                        medals::honour(c, pen, row, (award, facts), (from, from + pitch, 74.0));
                    }
                }
            },
        ),
    )
}
