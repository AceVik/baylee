//! The Awards chapter: every honour in Central's order, the locked ones
//! quiet, and the three that are closest.

use super::facts::{Facts, Whose};
use super::pen::{At, FADED, Group, Hand, INK, PAPER, Pen, breadth};
use super::{Lead, Note, Point};
use crate::insignia::{Insignia, Motif};
use baylee_client_core::awards::{self, Group as Kind, Medal, MedalKind};
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::profilebook::Side;
use baylee_client_core::ranks::api::{Award, AwardKind, League, Standing, Track};
use baylee_client_core::ranks::{format_name, rank_name};
use bevy::prelude::*;

/// The bug hunter's beetle, the website's own drawing.
const BEETLE: &str = "awards/bug-hunter.webp";

/// What a medal says at the page's foot, and aloud.
fn note(medal: &Medal, pen: &Pen) -> Point {
    let name = awards::name(medal.kind).text(pen.lang);
    let metal = medal.tier.map(|tier| awards::metal(tier).text(pen.lang));
    let title = metal.map_or_else(|| name.to_owned(), |metal| format!("{name} \u{b7} {metal}"));
    let how = awards::how(medal, pen.lang);
    let text = if medal.earned() {
        how.clone()
    } else {
        format!("{} {how}", Phrase::AwardNotYet.text(pen.lang))
    };
    let step = awards::step(medal, pen.lang);
    let progress = awards::progress(medal, pen.lang).replace(" / ", "/");
    let spoken = [
        Some(name.to_owned()),
        metal.map(str::to_owned),
        Some(progress),
        Some(text.clone()),
        step.clone(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ");
    Point {
        spoken,
        note: Some(Note { title, text, step }),
        brackets: true,
    }
}

/// The drawing of a medal, its middle at `x`, `y`.
fn drawing(c: &mut Commands, pen: &Pen, row: Entity, medal: &Medal, at: (f32, f32, f32)) {
    let (x, y, side) = at;
    if let Some(kind) = Motif::of(medal.kind) {
        let tier = medal.tier;
        pen.art(c, row, at, Insignia { kind, tier });
        if !medal.earned() {
            // One that is still out lies pale under the paper.
            pen.round(c, row, (x, y, side * DISC), PAPER.with_alpha(0.2));
        }
        return;
    }
    let art = pen.art(c, row, (x, y, side * 0.92), ());
    super::art::into(c, art, BEETLE, Color::WHITE, None);
}

/// How wide a medal's disc is, as a share of its drawing.
const DISC: f32 = 0.55;

/// How high a medal with its name, its count and its line is.
pub(super) const CELL: f32 = 146.0;

/// One medal in its cell: the drawing, its name, its count and, where asked,
/// the line to the next step.
pub(super) fn cell(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    medal: &Medal,
    (from, to, side): (f32, f32, f32),
    (letters, line): (f32, bool),
) {
    let mid = f32::midpoint(from, to);
    let quiet = !medal.earned();
    let ink = if quiet { FADED } else { INK };
    let top = pen.px(side * 0.5 + 2.0);
    drawing(c, pen, row, medal, (mid, top, pen.px(side)));
    let name = awards::name(medal.kind).text(pen.lang);
    pen.under(
        c,
        row,
        (Hand::Strong, letters, ink),
        name,
        (from, side + 6.0, to),
    );
    let count = awards::progress(medal, pen.lang);
    pen.under(
        c,
        row,
        (Hand::Sans, 14.0, FADED),
        &count,
        (from, side + 28.0, to),
    );
    if line && let Some(share) = awards::share(medal) {
        let w = pen.px(64.0);
        pen.progress(c, row, (mid - w * 0.5, side + 48.0, w), share);
    }
    pen.field(
        c,
        row,
        (from, 0.0, to - from, pen.px(side + 54.0)),
        Lead::Note,
        note(medal, pen),
    );
}

/// A rank earned on a ladder, in its cell.
pub(super) struct Rung {
    rank: baylee_client_core::ranks::api::Rank,
    deck: bool,
    /// Where it was earned, in a sentence.
    how: String,
    earned: bool,
}

impl Rung {
    fn held(standing: &Standing, pen: &Pen) -> Self {
        let deck = standing.track == Track::Deck;
        let how = if deck {
            Phrase::AwardHowDeck
        } else {
            Phrase::AwardHowStanding
        };
        Self {
            rank: standing.rank,
            deck,
            how: how.fill(pen.lang, &[format_name(standing.format, pen.lang)]),
            earned: standing.rank.league != League::Unranked,
        }
    }

    pub(super) fn won(award: &Award, facts: &Facts, pen: &Pen) -> Self {
        let how = match award.kind {
            AwardKind::Peak => Phrase::AwardHowPeak,
            AwardKind::SeasonFinish => Phrase::AwardHowFinish,
        };
        let season = facts
            .person
            .profile
            .iter()
            .map(|p| &p.season)
            .chain(&facts.seasons)
            .find(|s| s.id == award.season)
            .map_or_else(
                || Phrase::AwardEarlierSeason.text(pen.lang),
                |s| s.name.as_str(),
            );
        Self {
            rank: award.rank,
            deck: award.track == Track::Deck,
            how: how.fill(pen.lang, &[season, format_name(award.format, pen.lang)]),
            earned: true,
        }
    }

    pub(super) fn draw(
        &self,
        c: &mut Commands,
        pen: &Pen,
        row: Entity,
        (from, to, side): (f32, f32, f32),
    ) {
        let mid = f32::midpoint(from, to);
        pen.insignia(
            c,
            row,
            (mid, pen.px(side * 0.5 + 2.0), pen.px(side)),
            self.rank,
            self.deck,
        );
        let name = rank_name(self.rank, pen.lang);
        let track = if self.deck {
            Phrase::AwardOfDeck
        } else {
            Phrase::ProfilePlayer
        }
        .text(pen.lang);
        let ink = if self.earned { INK } else { FADED };
        let letters = pen.fitting(std::iter::once(name.as_str()), to - from, 16.0);
        pen.under(
            c,
            row,
            (Hand::Strong, letters, ink),
            &name,
            (from, side + 6.0, to),
        );
        pen.under(
            c,
            row,
            (Hand::Sans, 14.0, FADED),
            track,
            (from, side + 27.0, to),
        );
        let text = if self.earned {
            self.how.clone()
        } else {
            format!("{} {}", Phrase::AwardNotYet.text(pen.lang), self.how)
        };
        pen.field(
            c,
            row,
            (from, 0.0, to - from, pen.px(side + 48.0)),
            Lead::Note,
            Point {
                spoken: format!("{name}, {track}, {text}"),
                note: Some(Note {
                    title: format!("{name} \u{b7} {track}"),
                    text,
                    step: None,
                }),
                brackets: true,
            },
        );
    }
}

/// An honour of the ladder where three stand on the front page.
pub(super) fn honour(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    (award, facts): (&Award, &Facts),
    at: (f32, f32, f32),
) {
    Rung::won(award, facts, pen).draw(c, pen, row, at);
}

/// What Central says of this player's ladders: where they stand now, and what
/// they reached before.
fn ladders(facts: &Facts) -> (&[Standing], &[Award]) {
    let person = &facts.person;
    match (&person.awards, &person.profile) {
        (Some(awards), _) => (&awards.standings, &awards.distinctions),
        (None, Some(profile)) => (&profile.formats, &profile.awards),
        (None, None) => (&[], &[]),
    }
}

/// The ranks that were earned, the best first as Central sends them, and
/// after them those still out.
fn rungs(facts: &Facts, pen: &Pen) -> Vec<Rung> {
    let (standings, distinctions) = ladders(facts);
    let mut all: Vec<Rung> = standings.iter().map(|s| Rung::held(s, pen)).collect();
    all.extend(distinctions.iter().map(|a| Rung::won(a, facts, pen)));
    // The quiet ones last; among the others nothing changes places.
    all.sort_by_key(|rung| !rung.earned);
    all
}

/// The ranks for whoever has no medal to show: what they reached before, and
/// where they stand now.
pub(super) fn ranks(facts: &Facts, pen: &Pen) -> impl Iterator<Item = Rung> {
    let (standings, distinctions) = ladders(facts);
    distinctions
        .iter()
        .map(|award| Rung::won(award, facts, pen))
        .chain(standings.iter().map(|now| Rung::held(now, pen)))
        .filter(|rung| rung.earned)
}

/// Every honour this player holds, for "all 14 ›".
pub(super) fn count(facts: &Facts) -> usize {
    let person = &facts.person;
    let placed = |standings: &[Standing]| {
        standings
            .iter()
            .filter(|s| s.rank.league != League::Unranked)
            .count()
    };
    match (&person.awards, &person.profile) {
        (Some(awards), _) => {
            placed(&awards.standings)
                + awards.distinctions.len()
                + awards.medals.iter().filter(|m| m.earned()).count()
        }
        (None, Some(profile)) => placed(&profile.formats) + profile.awards.len(),
        (None, None) => 0,
    }
}

fn of(earned: usize, total: usize, pen: &Pen) -> String {
    Phrase::AwardOutOf.fill(pen.lang, &[&earned.to_string(), &total.to_string()])
}

/// The chapter.
pub(super) fn groups<'a>(facts: &'a Facts, pen: &Pen) -> Vec<Group<'a>> {
    let mut all = Vec::new();
    let rungs = rungs(facts, pen);
    let earned = rungs.iter().filter(|r| r.earned).count();
    let closed = facts.whose == Whose::Other && facts.person.unawarded;
    if closed && earned == 0 {
        return vec![Group::bare(Side::Left).quiet(Phrase::BookAwardsClosed)];
    }
    let mut ranked = Group::new(Side::Left, Phrase::AwardGroupRanked.text(pen.lang));
    if rungs.is_empty() {
        // Without an answer nothing is claimed.
        ranked = match (&facts.person.profile, facts.person.failed) {
            (Some(_), _) => ranked.quiet(Phrase::BookNoRanked),
            (None, true) => ranked.quiet(Phrase::ProfileReadFailed),
            (None, false) => ranked.quiet(Phrase::AdventLoading),
        };
    } else {
        ranked = ranked.aside(of(earned, rungs.len(), pen), None);
        // Letters that do not shrink need wider cells.
        let across = if pen.touch { 4 } else { 6 };
        let mut rungs = rungs.into_iter().peekable();
        while rungs.peek().is_some() {
            let line: Vec<Rung> = rungs.by_ref().take(across).collect();
            ranked = ranked.row(126.0, move |c, pen, row, w| {
                #[allow(clippy::cast_precision_loss)] // six at most
                for (at, rung) in line.iter().enumerate() {
                    let pitch = w / across as f32;
                    let from = pitch * at as f32;
                    rung.draw(c, pen, row, (from, from + pitch, 74.0));
                }
            });
        }
    }
    all.push(super::visitor::status(ranked, facts.person.public.awards));
    if closed {
        all.push(Group::bare(Side::Right).quiet(Phrase::BookAwardsClosed));
        return all;
    }
    let Some(awards) = &facts.person.awards else {
        return all;
    };
    for (kind, medals) in awards.groups() {
        let side = if kind == Kind::Challenges {
            Side::Left
        } else {
            Side::Right
        };
        let earned = medals.iter().filter(|m| m.earned()).count();
        let mut group = Group::new(side, awards::group_name(kind).text(pen.lang))
            .aside(of(earned, medals.len(), pen), None);
        if let [medal] = medals
            && medal.kind == MedalKind::Advent
        {
            group = group.row(118.0, move |c, pen, row, w| alone(c, pen, row, w, medal));
            all.push(group);
            continue;
        }
        let across = if kind == Kind::Challenges && !pen.touch {
            5
        } else {
            3
        };
        for line in medals.chunks(across) {
            let names = medals.iter().map(|m| awards::name(m.kind).text(pen.lang));
            let most = names
                .max_by(|a, b| breadth(a).total_cmp(&breadth(b)))
                .unwrap_or("");
            group = group.row(CELL, move |c, pen, row, w| {
                // On a narrow page the cells keep
                // their width, and fewer stand in a line.
                #[allow(clippy::cast_precision_loss)] // five at most
                let pitch = (w / across as f32)
                    .max(pen.px(if across == 5 { 90.0 } else { 150.0 }))
                    .min(w / line.len() as f32);
                let letters = pen.fitting(std::iter::once(most), pitch - pen.px(4.0), 17.0);
                // Where the letters are as small as they get, a longer name
                // gets the wider cell.
                let tight = pen.breadth_of(most, letters) > pitch;
                let wide = |medal: &Medal| breadth(awards::name(medal.kind).text(pen.lang)) + 0.6;
                let all: f32 = line.iter().map(wide).sum();
                #[allow(clippy::cast_precision_loss)]
                let room = pitch * line.len() as f32;
                let mut from = 0.0;
                for medal in line {
                    let to = from
                        + if tight {
                            room * wide(medal) / all
                        } else {
                            pitch
                        };
                    cell(c, pen, row, medal, (from, to, 84.0), (letters, true));
                    from = to;
                }
            });
        }
        let left = kind == Kind::Challenges;
        all.push(group);
        if left && let Some(next) = next_up(&awards.medals, pen) {
            all.push(next);
        }
    }
    all
}

/// The group with one medal: larger, with its sentence.
fn alone(c: &mut Commands, pen: &Pen, row: Entity, w: f32, medal: &Medal) {
    let side = 108.0;
    let ink = if medal.earned() { INK } else { FADED };
    drawing(
        c,
        pen,
        row,
        medal,
        (pen.px(68.0), pen.px(58.0), pen.px(side)),
    );
    let x = pen.px(152.0);
    let room = w - x;
    let name = awards::name(medal.kind).text(pen.lang);
    pen.name(c, row, (Hand::Name, 26.0, ink), name, (x, 4.0, room));
    let mut under = awards::progress(medal, pen.lang);
    if let Some(tier) = medal.tier {
        under = format!("{} \u{b7} {under}", awards::metal(tier).text(pen.lang));
    }
    pen.name(c, row, (Hand::Sans, 16.0, FADED), &under, (x, 38.0, room));
    pen.long(
        c,
        row,
        (Hand::Serif, 15.0, ink),
        &awards::how(medal, pen.lang),
        (x, 62.0, room),
    );
    pen.field(
        c,
        row,
        (0.0, 0.0, w, pen.px(114.0)),
        Lead::Note,
        note(medal, pen),
    );
}

/// "Next": the three closest to their next step.
fn next_up<'a>(medals: &[Medal], pen: &Pen) -> Option<Group<'a>> {
    let near = awards::nearest(medals, 3);
    if near.is_empty() {
        return None;
    }
    let mut group = Group::new(Side::Left, Phrase::BookNextUp.text(pen.lang));
    for medal in near {
        group = group.row(36.0, move |c, pen, row, w| {
            let name = awards::name(medal.kind).text(pen.lang);
            pen.name(
                c,
                row,
                (Hand::Strong, 18.0, INK),
                name,
                (0.0, 6.0, w * 0.31),
            );
            pen.progress(
                c,
                row,
                (w * 0.33, 17.0, w * 0.33),
                awards::share(&medal).unwrap_or(0.0),
            );
            pen.word(
                c,
                row,
                (Hand::Sans, 15.0, FADED),
                awards::progress(&medal, pen.lang),
                (At::Left(w * 0.685), 8.0),
            );
            if let Some(tier) = awards::after(medal.tier) {
                let to = Phrase::BookToTier.fill(pen.lang, &[awards::metal(tier).text(pen.lang)]);
                pen.word(
                    c,
                    row,
                    (Hand::Bold, 15.0, pen.ink),
                    to,
                    (At::Right(0.0), 8.0),
                );
            }
            pen.field(
                c,
                row,
                (0.0, pen.px(2.0), w, pen.px(32.0)),
                Lead::Note,
                note(&medal, pen),
            );
        });
    }
    Some(group)
}
