//! The Awards chapter: every honour in Central's order, the locked ones
//! quiet, and the three that are closest.

use super::facts::{Facts, Whose};
use super::pen::{At, FADED, Group, Hand, INK, PAPER, Pen};
use super::{Lead, Note, Point};
use crate::insignia::{Insignia, Motif};
use baylee_client_core::awards::{self, Group as Kind, Medal};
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

/// Allow two lines, breaking at a word or a hyphen. Only condense a
/// caption when its longer half would cross into the next column.
fn caption_width(pen: &Pen, name: &str, size: f32) -> f32 {
    let width = |s: &str| pen.breadth_of(s.trim(), size);
    name.match_indices([' ', '-'])
        .map(|(i, _)| name.split_at(i + 1))
        .map(|(left, right)| width(left).max(width(right)))
        .fold(width(name), f32::min)
}

fn caption(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    name: &str,
    (letters, ink): (f32, Color),
    (from, y, to): (f32, f32, f32),
) {
    let mid = f32::midpoint(from, to);
    let room = (to - from - pen.px(6.0)).max(1.0);
    let width = caption_width(pen, name, letters).max(room);
    c.spawn((
        ChildOf(row),
        Node {
            position_type: PositionType::Absolute,
            left: px(mid - width * 0.5),
            top: px(pen.px(y)),
            width: px(width),
            ..default()
        },
        Text::new(name),
        pen.face(Hand::Bold, name, letters),
        TextColor(ink),
        UiTransform::from_scale(Vec2::new(room / width, 1.0)),
        TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary),
        Pickable::IGNORE,
    ));
}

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
    let extra = if line {
        caption(c, pen, row, name, (letters, ink), (from, side + 3.0, to));
        16.0
    } else {
        pen.under(
            c,
            row,
            (Hand::Strong, letters, ink),
            name,
            (from, side + 6.0, to),
        );
        0.0
    };
    let count = awards::progress(medal, pen.lang);
    pen.under(
        c,
        row,
        (Hand::Sans, 14.0, FADED),
        &count,
        (from, side + extra + 28.0, to),
    );
    if line && let Some(share) = awards::share(medal) {
        let w = pen.px(64.0);
        pen.progress(c, row, (mid - w * 0.5, side + extra + 48.0, w), share);
    }
    pen.field(
        c,
        row,
        (from, 0.0, to - from, pen.px(side + extra + 54.0)),
        Lead::Note,
        note(medal, pen),
    );
}

/// A rank earned on a ladder, in its cell.
pub(super) struct Rung {
    rank: baylee_client_core::ranks::api::Rank,
    deck: bool,
    placement: Option<(u8, baylee_client_core::ranks::api::Format)>,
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
            placement: (standing.placement_games < 10)
                .then_some((standing.placement_games, standing.format)),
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
            placement: None,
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
        let at = (mid, pen.px(side * 0.5 + 2.0), pen.px(side));
        let name = if let Some((count, format)) = self.placement {
            pen.placement_ring(c, row, at, count);
            format_name(format, pen.lang).to_owned()
        } else {
            pen.insignia(c, row, at, self.rank, self.deck);
            rank_name(self.rank, pen.lang)
        };
        let track = if self.deck {
            Phrase::AwardOfDeck
        } else {
            Phrase::ProfilePlayer
        }
        .text(pen.lang);
        let ink = if self.earned { INK } else { FADED };
        let letters = pen.fitting(std::iter::once(name.as_str()), to - from, 16.0);
        let label = (from, side + 6.0, to);
        if self.placement.is_some() {
            caption(c, pen, row, &name, (letters, ink), label);
        } else {
            pen.under(c, row, (Hand::Strong, letters, ink), &name, label);
        }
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
    let across = 6;
    let rungs = rungs(facts, pen);
    let earned = rungs.iter().filter(|r| r.earned).count();
    let closed = facts.whose == Whose::Other && facts.person.unawarded;
    let mut ranked = Group::new(Side::Left, Phrase::AwardGroupRanked.text(pen.lang));
    if facts.whose == Whose::Other && facts.person.awards.is_none() {
        match facts.person.public.awards {
            super::facts::Status::Failed => return vec![super::visitor::failed(ranked, pen)],
            super::facts::Status::Reading => {
                return vec![super::visitor::strokes(ranked, 126.0, 2)];
            }
            super::facts::Status::Ready => (),
        }
    }
    if facts.whose == Whose::Other
        && ((closed && earned == 0)
            || (rungs.is_empty()
                && facts.person.profile.is_some()
                && facts
                    .person
                    .awards
                    .as_ref()
                    .is_some_and(|a| a.medals.is_empty())))
    {
        let group = Group::new(Side::Left, Phrase::BookTabAwards.text(pen.lang));
        return vec![super::visitor::empty(
            group,
            pen,
            if closed {
                Phrase::BookAwardsClosed
            } else {
                Phrase::ProfileNoAwards
            },
        )];
    }
    if rungs.is_empty() {
        // Without an answer nothing is claimed.
        ranked = match (&facts.person.profile, facts.person.failed) {
            (Some(_), _) => ranked.quiet(Phrase::BookNoRanked),
            (None, true) => ranked.quiet(Phrase::ProfileReadFailed),
            (None, false) => ranked.quiet(Phrase::AdventLoading),
        };
    } else {
        ranked = ranked.aside(of(earned, rungs.len(), pen), None);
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
        for line in medals.chunks(across) {
            group = group.row(CELL, move |c, pen, row, w| {
                let pitch = w / 6.0;
                let mut from = 0.0;
                for medal in line {
                    let name = awards::name(medal.kind).text(pen.lang);
                    let letters = pen.fitting(std::iter::once(name), pitch - pen.px(4.0), 16.0);
                    cell(
                        c,
                        pen,
                        row,
                        medal,
                        (from, from + pitch, 66.0),
                        (letters, true),
                    );
                    from += pitch;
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
