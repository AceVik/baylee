//! The Decks chapter: the owner's shelf on the left page and the pointed
//! deck large on the right; for a visitor the best deck of each format.

use super::facts::{Deck, Facts, Whose};
use super::overview::{deck_words, positive};
use super::pen::{At, FADED, Group, Hand, INK, Pen};
use super::{Lead, Point};
use crate::lobby::Press;
use crate::lobby::decks::DecksPress;
use crate::lobby::play::PlayPress;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::profilebook::Side;
use baylee_client_core::ranks::rank_name;
use bevy::prelude::*;

/// A deck's picture and its artist, or the plain back of a deck nobody can
/// picture. Nothing of ours lies on the picture (`docs/legal.md`).
pub(super) fn picture(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    deck: &Deck,
    (x, y, wide): (f32, f32, f32),
    room: f32,
) {
    let tall = wide * 457.0 / 626.0;
    let hold = c
        .spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(y),
                width: px(wide),
                height: px(tall),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BoxShadow::new(
                Color::srgba(0.12, 0.07, 0.03, 0.45),
                px(0),
                px(pen.px(2.0)),
                px(0),
                px(pen.px(7.0)),
            ),
            Pickable::IGNORE,
        ))
        .id();
    let Some(art) = &deck.art else {
        c.entity(hold).insert((
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                Color::srgb(0.42, 0.23, 0.15).into(),
                Color::srgb(0.27, 0.14, 0.09).into(),
            ])),
            Outline::new(
                px(1.0),
                px(-pen.px(5.0)),
                Color::srgba(0.92, 0.85, 0.71, 0.35),
            ),
        ));
        if let Some(rating) = deck.rating.filter(|_| !pictured(deck)) {
            // Somebody else's: nobody says how it looks, only how good it is.
            let badge = tall * 0.72;
            pen.insignia(c, hold, (wide * 0.5, tall * 0.5, badge), rating.rank, true);
            return;
        }
        let side = 26.0_f32.min(wide * 0.16 / pen.s);
        let whole = colours_width(&deck.identity, pen.px(side), pen.px(4.0));
        colours(
            c,
            pen,
            hold,
            &deck.identity,
            ((wide - whole) * 0.5, (tall / pen.s - side) * 0.5),
            side,
        );
        return;
    };
    let band = crate::lobby::thumbnails::art_band(c, &art.url, px(wide), px(tall));
    c.entity(hold).add_child(band);
    pen.sign(
        c,
        row,
        crate::hud::glyph::ARTIST,
        (
            x + pen.px(1.0),
            y + tall + pen.px(5.0),
            pen.size(12.5) * 0.86,
        ),
        FADED,
    );
    let gap = pen.size(12.5) * 1.25 + pen.px(2.0);
    pen.name(
        c,
        row,
        (Hand::Slant, 12.5, FADED),
        art.artist.trim(),
        (x + gap, (y + tall) / pen.s + 2.0, room - gap),
    );
}

/// Whether anything is known of how this deck looks.
pub(super) fn pictured(deck: &Deck) -> bool {
    deck.art.is_some() || !deck.identity.is_empty()
}

/// How wide the signs of these colours are together.
#[allow(clippy::cast_precision_loss)] // six at most
fn colours_width(identity: &str, side: f32, gap: f32) -> f32 {
    let n = "WUBRGC".chars().filter(|c| identity.contains(*c)).count() as f32;
    (n * side + (n - 1.0).max(0.0) * gap).max(0.0)
}

/// The colours as the mana signs.
pub(super) fn colours(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    identity: &str,
    (x, y): (f32, f32),
    side: f32,
) {
    let pips = crate::manaui::spawn_identity(c, pen.fonts, identity, pen.px(side), px(pen.px(4.0)));
    let hold = c
        .spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(pen.px(y)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(hold).add_child(pips);
}

pub(super) fn groups<'a>(facts: &'a Facts, pointed: Option<usize>, pen: &Pen) -> Vec<Group<'a>> {
    let mut left = Group::new(
        Side::Left,
        if facts.whose == Whose::Other {
            Phrase::BookBestDecks
        } else {
            Phrase::BookTabDecks
        }
        .text(pen.lang),
    );
    if facts.decks.is_empty() {
        return vec![left.quiet(Phrase::BookNoDeck)];
    }
    let pointed = pointed
        .filter(|at| *at < facts.decks.len())
        .or(facts.next)
        .unwrap_or(0);
    for (at, deck) in facts.decks.iter().enumerate() {
        let chosen = facts.next == Some(at);
        left = left.row(112.0, move |c, pen, row, w| {
            line(c, pen, row, w, deck, (chosen, at == pointed));
            pen.field(
                c,
                row,
                (0.0, pen.px(2.0), w, pen.px(106.0)),
                Lead::Deck(at),
                Point::plain(&spoken(deck, chosen, pen)),
            );
        });
    }
    vec![left, large(&facts.decks[pointed], facts, pointed)]
}

fn spoken(deck: &Deck, chosen: bool, pen: &Pen) -> String {
    let rank = deck.rating.map(|r| rank_name(r.rank, pen.lang));
    [
        Some(deck.name.clone()),
        Some(deck.format.clone()),
        rank,
        chosen.then(|| Phrase::BookPlaysNext.text(pen.lang).to_owned()),
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(", ")
}

/// A deck on the shelf.
fn line(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    w: f32,
    deck: &Deck,
    (chosen, pointed): (bool, bool),
) {
    let mark = pen.least(5.0, 3.0);
    if pointed {
        pen.ink(
            c,
            row,
            (0.0, pen.px(2.0), w, pen.px(106.0)),
            INK.with_alpha(0.07),
        );
    }
    if chosen {
        // The ribbon lies on the deck that plays next.
        pen.ink(c, row, (0.0, pen.px(2.0), mark, pen.px(106.0)), pen.metal);
    }
    let x = pen.px(14.0);
    let wide = pen.px(112.0);
    picture(c, pen, row, deck, (x, pen.px(8.0), wide), w - x);
    let x = x + wide + pen.px(16.0);
    let figures = pen.least(120.0, 84.0);
    let room = w - x - figures;
    pen.name(c, row, (Hand::Serif, 21.0, INK), &deck.name, (x, 8.0, room));
    pen.name(
        c,
        row,
        (Hand::Sans, 16.0, FADED),
        &deck.format,
        (x, 38.0, room),
    );
    colours(c, pen, row, &deck.identity, (x, 66.0), 17.0);
    if let Some(rating) = deck.rating {
        // Somebody else's shows it in the picture's place.
        let badge = if pictured(deck) { pen.px(52.0) } else { 0.0 };
        if badge > 0.0 {
            pen.insignia(
                c,
                row,
                (w - badge * 0.5 - pen.px(4.0), pen.px(38.0), badge),
                rating.rank,
                true,
            );
        }
        pen.word(
            c,
            row,
            (Hand::Serif, 18.0, INK),
            pen.lang.grouped(positive(rating.elo)),
            (
                At::Right(if badge > 0.0 {
                    badge + pen.px(14.0)
                } else {
                    pen.px(4.0)
                }),
                16.0,
            ),
        );
    }
    if let Some(results) = results(deck, pen) {
        let y = if deck.rating.is_some() { 72.0 } else { 40.0 };
        pen.word(
            c,
            row,
            (Hand::Sans, 14.0, FADED),
            &results,
            (At::Right(pen.px(4.0)), y),
        );
    }
}

/// What the deck has done: its ladder's record, else the games this device
/// counted with it.
pub(super) fn results(deck: &Deck, pen: &Pen) -> Option<String> {
    let ladder = deck.rating.and_then(|r| r.record).filter(|r| r.games > 0);
    if let Some(r) = ladder {
        return Some(pen.record([r.wins, r.draws, r.losses]).to_string());
    }
    let played = deck.played?;
    let share = super::pen::per_cent(played.wins, played.games)?;
    Some(Phrase::BuildStatRecordLine.fill(
        pen.lang,
        &[
            &played.wins.to_string(),
            &played.games.to_string(),
            &share.to_string(),
        ],
    ))
}

/// The pointed deck, large.
fn large<'a>(deck: &'a Deck, facts: &'a Facts, at: usize) -> Group<'a> {
    let chosen = facts.next == Some(at);
    let mut group = Group::bare(Side::Right)
        .row(286.0, move |c, pen, row, w| {
            let wide = (w * 0.74).min(pen.px(360.0));
            picture(c, pen, row, deck, (0.0, pen.px(4.0), wide), w);
        })
        .row(136.0, move |c, pen, row, w| {
            deck_words(c, pen, row, deck, (0.0, w));
        });
    if facts.whose == Whose::Other {
        return group;
    }
    group = group.row(44.0, move |c, pen, row, _| {
        let Some(index) = deck.index else { return };
        let first = if chosen {
            Phrase::BookPlaysNext
        } else {
            Phrase::BookPlayNext
        }
        .text(pen.lang);
        if chosen {
            pen.word(
                c,
                row,
                (Hand::Slant, 17.0, FADED),
                first,
                (At::Left(0.0), 8.0),
            );
        } else {
            pen.way(
                c,
                row,
                (first, pen.ink),
                (At::Left(0.0), 8.0),
                Lead::Press(Press::Play(PlayPress::PickDeck(index))),
            );
        }
        let x = pen.breadth_of(first, 17.0) + pen.px(34.0);
        pen.way(
            c,
            row,
            (Phrase::BookOpenDeck.text(pen.lang), pen.ink),
            (At::Left(x), 8.0),
            Lead::Press(Press::Decks(DecksPress::Edit(index))),
        );
    });
    group
}
