//! The Decks chapter: the owner's shelf on the left page, with everything
//! that cuts it down and brings decks to it, and the pointed deck large on
//! the right with what can be done with it. A visitor sees published covers.
//!
//! The chapter presses what the lobby already knows ([`DecksPress`]): the
//! filters, the order and the undo live there, and the page reads them.

use super::facts::{Collection, Deck, Facts, Filing, Shelf, Shown, Whose};
use super::overview::{deck_words, positive};
use super::pen::{At, FADED, Group, Hand, INK, Pen, RED};
use super::words::{self, Set, Word, field, lines, prose, tall};
use super::{Lead, Point};
use crate::lobby::decks::{DECK_FORMATS, DecksPress, DecksTab, organizer};
use crate::lobby::parts::STAR;
use crate::lobby::play::PlayPress;
use crate::lobby::{Field, Press};
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::profilebook::Side;
use baylee_client_core::lobby::shelf::Sort;
use baylee_client_core::lobby::shelf::labels::Banner;
use baylee_client_core::ranks::rank_name;
use bevy::prelude::*;
use row::{Standing, shelved};

mod row;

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
        back(c, pen, hold);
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

/// What the deck has done: its ladder's record, else the games this device
/// counted with it.
pub(super) fn results(deck: &Deck, pen: &Pen) -> Option<String> {
    let ladder = deck.rating.and_then(|r| r.record).filter(|r| r.games > 0);
    if let Some(r) = ladder {
        return Some(pen.record([r.wins, r.draws, r.losses]));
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

/// The decks as they are read: the list, then what stands beside it. Says
/// how many of the groups are the list's.
pub(super) fn groups<'a>(
    facts: &'a Facts,
    on: Option<usize>,
    pen: &Pen,
) -> (Vec<Group<'a>>, usize) {
    if facts.whose == Whose::Other {
        return (published(facts, on, pen), 1);
    }
    let shelf = &facts.shelf;
    let deck = on.and_then(|at| shelf.decks.get(at));
    let beside = match (deck, &shelf.filing) {
        (Some(shown), Some(filing)) if filing.deck == shown.id => {
            vec![large(facts, shown, pen, false), filed(filing, pen)]
        }
        (Some(shown), _) => vec![large(facts, shown, pen, true)],
        _ => Vec::new(),
    };
    let mut all = vec![list(facts, on, pen)];
    all.extend(beside);
    (all, 1)
}

/// Reserve the same rows and print area as the arriving covers.
fn placeholders<'a>(mut left: Group<'a>, pen: &Pen, height: f32) -> Vec<Group<'a>> {
    let faint = INK.with_alpha(0.10);
    for n in 1..=5u8 {
        if 112.0 * f32::from(n) > pen.tall - super::pen::HEAD {
            break;
        }
        left = left.row(112.0, move |c, p, row, w| {
            p.ink(
                c,
                row,
                (p.px(34.0), p.px(6.0), p.px(70.0), p.px(98.0)),
                faint,
            );
            let x = p.px(142.0);
            p.ink(c, row, (x, p.px(17.0), (w - x) * 0.51, p.px(7.0)), faint);
            p.ink(c, row, (x, p.px(48.0), (w - x) * 0.32, p.px(4.0)), faint);
            p.ink(c, row, (0.0, p.px(109.0), w, p.point), super::pen::HAIR);
        });
    }
    let right = Group::bare(Side::Right)
        .row(height, move |c, p, row, w| {
            let wide = (w - p.px(12.0)).min(p.px(height - 12.0) * 488.0 / 680.0);
            let tall = wide * 680.0 / 488.0;
            p.ink(
                c,
                row,
                ((w - wide) * 0.5, (p.px(height) - tall) * 0.5, wide, tall),
                faint,
            );
        })
        .row(156.0, move |c, p, row, w| {
            for (y, width) in [(16.0, 0.54), (52.0, 0.31), (87.0, 0.66)] {
                p.ink(c, row, (0.0, p.px(y), w * width, p.px(6.0)), faint);
            }
        });
    vec![left, right]
}

/// A visitor's shelf holds just the printed covers.
fn published<'a>(facts: &'a Facts, on: Option<usize>, pen: &Pen) -> Vec<Group<'a>> {
    use super::facts::Status;
    let mut left = Group::new(Side::Left, Phrase::BookTabDecks.text(pen.lang));
    let state = facts.person.public.decks;
    let height = (pen.tall - 170.0).clamp(125.0, 460.0);
    if facts.decks.is_empty() {
        return match state {
            Status::Ready => vec![super::visitor::empty(left, pen, Phrase::BookNoCovers)],
            Status::Failed => vec![super::visitor::failed(left, pen)],
            Status::Reading => placeholders(left, pen, height),
        };
    }
    let pointed = on.filter(|at| *at < facts.decks.len()).unwrap_or(0);
    for (at, deck) in facts.decks.iter().enumerate() {
        left = left.item(at, 112.0, move |c, pen, row, w| {
            line(c, pen, row, w, deck, at == pointed);
            pen.row(
                c,
                row,
                (0.0, pen.px(2.0), w, pen.px(106.0)),
                Lead::Item(at),
                Point::plain(&spoken(deck, None, pen)),
            );
        });
    }
    let deck = &facts.decks[pointed];
    let right = Group::bare(Side::Right)
        .row(height, move |c, pen, row, w| {
            if deck.prints.is_empty() {
                let wide = (w * 0.74).min(pen.px(height * 1.2));
                picture(c, pen, row, deck, ((w - wide) * 0.5, pen.px(4.0), wide), w);
                return;
            }
            let cell = if deck.prints.len() == 2 { w * 0.5 } else { w };
            let wide = (cell - pen.px(12.0)).min(pen.px(height - 12.0) * 488.0 / 680.0);
            let tall = wide * 680.0 / 488.0;
            for (at, id) in deck.prints.iter().enumerate() {
                let x = if at == 0 { 0.0 } else { cell };
                let rect = (
                    x + (cell - wide) * 0.5,
                    (pen.px(height) - tall) * 0.5,
                    wide,
                    tall,
                );
                super::visitor::print(c, row, id, rect, true);
                let hit = super::pen::boxed(c, row, rect);
                pen.stop(
                    c,
                    hit,
                    Lead::Print(Some(id.clone())),
                    Point::plain(&deck.name),
                );
            }
        })
        .row(156.0, move |c, p, row, w| {
            p.name(c, row, (Hand::Name, 26.0, p.ink), &deck.name, (0.0, 4.0, w));
            p.name(
                c,
                row,
                (Hand::Sans, 18.0, INK),
                &deck.format,
                (0.0, 42.0, w - p.px(116.0)),
            );
            colours(c, p, row, &deck.identity, (w - p.px(110.0), 43.0), 17.0);
            if let Some(rating) = deck.rating {
                let elo = Phrase::RankedElo.fill(p.lang, &[&p.lang.grouped(positive(rating.elo))]);
                let mut line = format!("{} · {elo}", rank_name(rating.rank, p.lang));
                if let Some(record) = results(deck, p) {
                    line = format!("{line} · {record}");
                }
                p.name(c, row, (Hand::Strong, 18.0, INK), &line, (0.0, 77.0, w));
            }
            if let Some(day) = deck.last_day.and_then(|day| {
                time::OffsetDateTime::from_unix_timestamp(i64::from(day) * 86400).ok()
            }) {
                let date = p.lang.month_day(day.date());
                let label = format!(
                    "{} · {date} {}",
                    Phrase::BookLastPlayed.text(p.lang),
                    day.year()
                );
                p.name(c, row, (Hand::Slant, 16.0, FADED), &label, (0.0, 110.0, w));
            }
        });
    vec![super::visitor::status(left, state), right]
}

fn press(press: DecksPress) -> Press {
    Press::Decks(press)
}

/// The shelf: what it is cut to, and what that leaves.
fn list<'a>(facts: &'a Facts, on: Option<usize>, pen: &Pen) -> Group<'a> {
    let (shelf, lang) = (&facts.shelf, pen.lang);
    let count = if shelf.decks.len() == shelf.total {
        shelf.total.to_string()
    } else {
        format!("{} / {}", shelf.decks.len(), shelf.total)
    };
    let head = [
        Some(Phrase::BookTabDecks.text(lang)),
        shelf.inside.as_deref().filter(|_| !shelf.house),
        Some(count.as_str()),
    ];
    let head: Vec<&str> = head.into_iter().flatten().collect();
    let mut group = Group::new(Side::Left, head.join(" \u{b7} "));
    if facts.aside {
        // Over a room or a game the shelf is looked at and not worked on.
        return rows(group, facts, on, pen);
    }
    group = group.aside(
        Phrase::NewDeck.text(lang).to_owned(),
        Some(Lead::Press(press(DecksPress::NewDeck))),
    );
    group = lines(group, pen, halves(shelf, pen));
    if let Some(all) = &shelf.collections {
        return collections(group, all, pen);
    }
    group = field(
        group,
        pen,
        (Field::DeckSearch, super::keys::SEARCH),
        &shelf.search,
        Phrase::DecksSearchHint.text(lang),
        Some(press(DecksPress::ClearSearch)),
    );
    let cuts = if pen.folded {
        cleared(shelf, pen)
    } else {
        filters(shelf, pen)
    };
    group = lines(group, pen, cuts);
    if let Some(moving) = shelf.moving.as_ref().filter(|_| !shelf.house) {
        for said in moving.says.iter().chain(&moving.origin) {
            group = prose(group, pen, (Hand::Sans, 15.0, FADED), said.as_str());
        }
        let ways = moving
            .ways
            .iter()
            .map(|(name, press)| Word::way(name.text(lang), *press));
        group = lines(group, pen, ways.collect());
    }
    if shelf.web && !shelf.house {
        let kept = Phrase::WebDecks.text(lang);
        group = prose(group, pen, (Hand::Slant, 15.0, FADED), kept);
    }
    if let Some(failed) = &shelf.failed {
        group = prose(group, pen, (Hand::Sans, 15.0, RED), failed.as_str());
        let again = Phrase::ShellRetry.text(lang);
        group = lines(group, pen, vec![Word::way(again, press(DecksPress::Retry))]);
    }
    rows(group.space(5.0), facts, on, pen)
}

/// Whose decks, and the other ways to more of them.
fn halves(shelf: &Shelf, pen: &Pen) -> Vec<Word> {
    let lang = pen.lang;
    let mut words = vec![
        Word::choice(
            Phrase::ShellMyDecks.text(lang),
            !shelf.house,
            press(DecksPress::Tab(DecksTab::Mine)),
        ),
        Word::choice(
            Phrase::ShellHouseDecks.text(lang),
            shelf.house,
            press(DecksPress::Tab(DecksTab::House)),
        ),
        Word::way(Phrase::ImportDeck.text(lang), press(DecksPress::Import)),
    ];
    if pen.touch {
        words.push(words::fold(pen));
    }
    if !shelf.house && !pen.folded {
        words.push(Word::way(
            Phrase::ShelfCollections.text(lang),
            organizer::Action::Open.press(),
        ));
    }
    words
}

fn filters(shelf: &Shelf, pen: &Pen) -> Vec<Word> {
    let lang = pen.lang;
    let mut words = Vec::new();
    if shelf.formats.len() > 1 || shelf.format.is_some() {
        for at in &shelf.formats {
            if let Some((_, name)) = DECK_FORMATS.get(usize::from(*at)) {
                words.push(Word::choice(
                    name.text(lang),
                    shelf.format == Some(*at),
                    press(DecksPress::Format(*at)),
                ));
            }
        }
    }
    let colours = [
        ('W', Phrase::ColorWhite),
        ('U', Phrase::ColorBlue),
        ('B', Phrase::ColorBlack),
        ('R', Phrase::ColorRed),
        ('G', Phrase::ColorGreen),
        ('C', Phrase::ColorColourless),
    ];
    for (at, (letter, name)) in (0u8..).zip(colours) {
        // `COLOR_W` and its kin, in this order.
        let bit = 1 << at;
        let on = shelf.colours & bit != 0;
        words.push(Word::new(
            name.text(lang),
            Set::Colour(letter, on),
            Lead::Press(press(DecksPress::ToggleColor(bit))),
        ));
    }
    if !shelf.house {
        words.push(Word::choice(
            Phrase::DecksFavouritesFilter.text(lang),
            shelf.starred,
            press(DecksPress::ToggleFavouritesOnly),
        ));
    }
    words.push(Word::choice(
        Phrase::DecksPlayableFilter.text(lang),
        shelf.playable,
        press(DecksPress::TogglePlayableOnly),
    ));
    if !shelf.house {
        let next = Sort::ALL
            .into_iter()
            .cycle()
            .skip_while(|sort| *sort != shelf.sort)
            .nth(1)
            .unwrap_or_default();
        words.push(Word::choice(
            Phrase::DecksSortBy.fill(lang, &[shelf.sort.phrase().text(lang)]),
            false,
            press(DecksPress::Sort(next)),
        ));
    }
    words.extend(cleared(shelf, pen));
    words
}

/// The way back to the whole shelf, while it is cut down.
fn cleared(shelf: &Shelf, pen: &Pen) -> Vec<Word> {
    let clear = Phrase::FilterClear.text(pen.lang);
    let clear = Word::way(clear, press(DecksPress::ClearFilters));
    shelf.filtered.then_some(clear).into_iter().collect()
}

/// The folders, the tags and the collections that fill themselves.
fn collections<'a>(mut group: Group<'a>, all: &'a [Collection], pen: &Pen) -> Group<'a> {
    let high = tall(pen, 17.0).max(super::words::high(pen));
    for (at, (name, n, inside)) in all.iter().enumerate() {
        group = group.row(high, move |c, pen, row, w| {
            if *inside {
                pen.ink(c, row, (0.0, 0.0, w, pen.px(high)), INK.with_alpha(0.07));
            }
            let y = (high - tall(pen, 17.0)) * 0.5;
            let hand = if *inside { Hand::Bold } else { Hand::Serif };
            let end = pen.px(8.0);
            pen.name(c, row, (hand, 17.0, INK), name, (end, y, w * 0.8 - end));
            pen.word(
                c,
                row,
                (Hand::Sans, 15.0, FADED),
                n.to_string(),
                (At::Right(end), y),
            );
            let target = pen.row(
                c,
                row,
                (0.0, 0.0, w, pen.px(high)),
                Lead::Press(organizer::Action::Group(at).press()),
                Point::plain(&format!("{name}, {n}")),
            );
            c.entity(target)
                .insert(crate::lobby::carry::Target::Folder(at));
        });
    }
    group
}

/// The decks themselves, or why there are none.
fn rows<'a>(mut group: Group<'a>, facts: &'a Facts, on: Option<usize>, pen: &Pen) -> Group<'a> {
    let shelf = &facts.shelf;
    if shelf.decks.is_empty() {
        return none(group, facts, pen);
    }
    // A shelf that fits on its page shows the pictures; a long one is read
    // by its names, and more of them stand on one leaf.
    let high = if shelf.decks.len() > 5 || pen.touch {
        tall(pen, 17.0) + tall(pen, 14.0) + 8.0
    } else {
        (tall(pen, 20.0) + tall(pen, 15.0) + 14.0).max(76.0)
    };
    let high = high.max(if pen.touch {
        super::PHONE_ROW * pen.point / pen.s
    } else {
        0.0
    });
    let next = facts
        .next
        .and_then(|at| facts.decks.get(at))
        .and_then(|deck| deck.index);
    for (at, shown) in shelf.decks.iter().enumerate() {
        let look = Standing {
            high,
            pointed: on == Some(at),
            next: !shelf.house && shown.deck.index == next && next.is_some(),
            works: !facts.aside,
            busy: shelf.reading,
        };
        group = group.item(at, high, move |c, pen, row, w| {
            shelved(c, pen, row, w, (at, shown), shelf.house, look);
        });
    }
    group
}

/// Why no deck stands here, and what can be done.
fn none<'a>(mut group: Group<'a>, facts: &'a Facts, pen: &Pen) -> Group<'a> {
    let (shelf, lang) = (&facts.shelf, pen.lang);
    let quiet = (Hand::Slant, 17.0, FADED);
    if shelf.reading && shelf.total == 0 {
        return prose(group, pen, quiet, Phrase::LibraryLoading.text(lang));
    }
    if shelf.filtered && shelf.total > 0 {
        let query = shelf.search.text.text().trim();
        let said = if !query.is_empty() {
            Phrase::DecksNoMatch.fill(lang, &[query])
        } else if shelf.house {
            Phrase::DecksNoTemplatesMatchFilters.text(lang).to_owned()
        } else {
            Phrase::DecksNoneMatchFilters.text(lang).to_owned()
        };
        return prose(group, pen, quiet, said);
    }
    if shelf.house {
        return if shelf.failed.is_none() {
            prose(group, pen, quiet, Phrase::LibraryEmpty.text(lang))
        } else {
            group
        };
    }
    if facts.aside {
        return group.quiet(Phrase::BookNoDeck);
    }
    group = prose(group, pen, quiet, Phrase::DecksEmptyTitle.text(lang));
    let ways = vec![
        Word::way(Phrase::NewDeck.text(lang), press(DecksPress::NewDeck)),
        Word::way(Phrase::ImportDeck.text(lang), press(DecksPress::Import)),
        Word::way(
            Phrase::ShellHouseDecks.text(lang),
            press(DecksPress::Tab(DecksTab::House)),
        ),
    ];
    lines(group, pen, ways)
}

/// The sign of what is wrong with a deck: cards that are still to come have
/// the hourglass they have everywhere.
fn warning(shown: &Shown, notice: usize) -> char {
    if shown.waits > 0 && notice == 0 {
        crate::hud::glyph::HOURGLASS
    } else {
        '\u{f071}'
    }
}

/// The plain back of a deck nobody can picture.
fn back(c: &mut Commands, pen: &Pen, hold: Entity) {
    c.entity(hold).insert((
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            Color::srgb(0.42, 0.23, 0.15).into(),
            Color::srgb(0.27, 0.14, 0.09).into(),
        ])),
        Outline::new(
            px(1.0),
            px(-pen.px(3.0)),
            Color::srgba(0.92, 0.85, 0.71, 0.35),
        ),
    ));
}

/// The pointed deck, large, with everything that is known of it and, below,
/// what can be done with it.
fn large<'a>(facts: &'a Facts, shown: &'a Shown, pen: &Pen, ways: bool) -> Group<'a> {
    let deck = &shown.deck;
    let warned = |group: Group<'a>| {
        let notices = shown.notices.iter().enumerate();
        let group = notices.fold(group, |group, (at, notice)| {
            let sign = Some(warning(shown, at));
            words::line(group, pen, sign, (Hand::Sans, 15.0, RED), notice.as_str())
        });
        if shown.soon { soon(group, pen) } else { group }
    };
    let says = |group: Group<'a>, ways: bool| {
        let quiet = (Hand::Sans, 15.0, FADED);
        let mut group = group;
        if let Some(led_by) = &shown.led_by {
            let look = (Hand::Slant, 17.0, INK);
            group = words::line(group, pen, None, look, led_by.as_str());
        }
        let size = [Some(shown.size.as_str()), shown.style];
        let size: Vec<&str> = size.into_iter().flatten().collect();
        group = words::line(group, pen, None, quiet, size.join(" \u{b7} "));
        if !shown.filed.is_empty() {
            group = words::line(group, pen, None, quiet, shown.filed.join(" \u{b7} "));
        }
        if shown.unplayed {
            let none = Phrase::DecksNoGamesYet.text(pen.lang);
            group = words::line(group, pen, None, quiet, none);
        }
        if let Some((step, takes)) = &shown.step {
            group = step_line(group, pen, step, takes);
        }
        if !shown.about.is_empty() {
            group = prose(group, pen, (Hand::Slant, 16.0, INK), shown.about.as_str());
        }
        if ways && !facts.aside {
            group = what_to_do(group, facts, shown, pen);
        }
        group
    };
    // On a low page what can be done with the deck comes first, under what
    // keeps it from being played.
    let low = pen.tall * pen.s / pen.point < 380.0;
    // The picture takes the room the words leave it.
    let name = match (deck.rating, deck.played) {
        (Some(_), _) => 136.0,
        (None, Some(_)) => 112.0,
        (None, None) => 86.0,
    };
    let filing = if ways { 0.0 } else { 190.0 };
    let rest: f32 = says(warned(Group::bare(Side::Right)), ways)
        .rows
        .iter()
        .map(|row| row.h)
        .sum();
    let most = if shown.banner.is_some() { 262.0 } else { 330.0 };
    let most = (pen.wide / pen.s * 457.0 / 626.0).min(most).max(110.0);
    let picture_high = (pen.tall - rest - name - filing - 34.0).clamp(110.0, most);
    let seen = |group: Group<'a>| {
        group.row(picture_high + 34.0, move |c, pen, row, w| {
            let wide = (pen.px(picture_high) * 626.0 / 457.0).min(w);
            picture(c, pen, row, deck, (0.0, pen.px(4.0), wide), w);
            if let Some(banner) = shown.banner {
                let x = wide + pen.px(18.0);
                behind(c, row, banner, (x, pen.px(4.0), w - x));
            }
        })
    };
    let named = |group: Group<'a>| {
        group.row(name, move |c, pen, row, w| {
            deck_words(c, pen, row, deck, (0.0, w));
        })
    };
    let group = Group::bare(Side::Right);
    if low {
        let group = warned(named(group));
        let group = if ways && !facts.aside {
            what_to_do(group, facts, shown, pen)
        } else {
            group
        };
        return seen(says(group, false));
    }
    says(warned(named(seen(group))), ways)
}

/// That the cards in decks are written first, so those it waits for are.
fn soon<'a>(group: Group<'a>, pen: &Pen) -> Group<'a> {
    let text = Phrase::CardsSoon.text(pen.lang);
    let high = tall(pen, 15.0) * pen.lines(text, 15.0, pen.wide) + 6.0;
    group.row(high, move |c, pen, row, w| {
        pen.long(c, row, (Hand::Sans, 15.0, FADED), text, (0.0, 2.0, w));
        c.entity(row).insert(crate::shellkit::waiting::Soon);
    })
}

/// How far the deck has come. What that takes stands at the page's foot
/// while it is pointed at.
fn step_line<'a>(group: Group<'a>, pen: &Pen, step: &'a str, takes: &'a str) -> Group<'a> {
    let high = tall(pen, 15.0) + 3.0;
    group.row(high, move |c, pen, row, w| {
        pen.name(c, row, (Hand::Sans, 15.0, FADED), step, (0.0, 0.0, w));
        let point = Point {
            spoken: step.to_owned(),
            note: Some(super::Note {
                title: step.to_owned(),
                text: takes.to_owned(),
                step: None,
            }),
            brackets: false,
        };
        let wide = pen.breadth_of(step, 15.0).min(w);
        pen.field(c, row, (0.0, 0.0, wide, pen.px(high)), Lead::Note, point);
    })
}

/// The sleeve or playmat its owner laid behind the deck.
fn behind(c: &mut Commands, row: Entity, banner: Banner, (x, y, wide): (f32, f32, f32)) {
    let hold = c
        .spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(y),
                width: px(wide.max(0.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    crate::lobby::deck_appearance::banner::attach(c, hold, (percent(100), px(6)), banner);
}

/// What can be done with the pointed deck: what matters most first, the rest in
/// columns under it, and at the end what takes it away.
fn what_to_do<'a>(group: Group<'a>, facts: &Facts, shown: &Shown, pen: &Pen) -> Group<'a> {
    let lang = pen.lang;
    let Some(index) = shown.deck.index else {
        return group;
    };
    let way = |name: Phrase, what: DecksPress| Word::way(name.text(lang), press(what));
    let main = |name: Phrase, what: Press| Word::main(name.text(lang), what);
    if facts.shelf.house {
        let look = way(Phrase::HousePreview, DecksPress::Preview(index));
        if facts.shelf.reading {
            return lines(group, pen, vec![look]);
        }
        let take = press(DecksPress::AddAndUse(index));
        let group = lines(group, pen, vec![main(Phrase::ShellAddAndUse, take)]);
        let add = way(Phrase::HouseAdd, DecksPress::Add(index));
        return words::grid(group, pen, &[add, look]);
    }
    let next = facts.next.and_then(|at| facts.decks.get(at));
    let next = next.is_some_and(|next| next.index == Some(index));
    let mut first = vec![main(Phrase::ShellEdit, press(DecksPress::Edit(index)))];
    if shown.waits > 0 {
        let repair = press(DecksPress::Repair(index));
        first.push(main(Phrase::DeckRepair, repair));
    }
    let mut group = if next {
        let chosen = Phrase::BookPlaysNext.text(lang);
        words::line(group, pen, None, (Hand::Slant, 16.0, INK), chosen)
    } else {
        let play = Press::Play(PlayPress::PickDeck(index));
        first.insert(0, main(Phrase::BookPlayNext, play));
        group
    };
    group = lines(group, pen, first);
    let star = if shown.starred {
        Phrase::DecksUnfavourite
    } else {
        Phrase::DecksFavourite
    };
    let mut others = vec![
        way(Phrase::BuildRename, DecksPress::Rename(index)),
        way(Phrase::DecksDuplicate, DecksPress::Duplicate(index)),
    ];
    if facts.shelf.history {
        others.push(way(Phrase::DecksHistory, DecksPress::History(index)));
    }
    others.push(way(star, DecksPress::Favourite(index)));
    let file = organizer::Action::File(index).press();
    others.push(Word::way(Phrase::ShelfManage.text(lang), file));
    if let Some(deck) = shown.wears {
        let name = Phrase::DeckAppearance.text(lang);
        others.push(Word::new(name, Set::Way, Lead::Wear(deck)));
    }
    group = words::grid(group, pen, &others);
    if facts.own() && !facts.person.key.is_empty() {
        let show = facts.switches.get(&shown.id).copied().unwrap_or(true);
        let state = if show {
            Phrase::ManageIsOn
        } else {
            Phrase::ManageIsOff
        };
        let toggle = Word::new(
            format!(
                "{} · {}",
                Phrase::BookShowCover.text(lang),
                state.text(lang)
            ),
            Set::Choice(show),
            Lead::Ask(super::Ask::Show(shown.id.clone(), !show)),
        );
        let preview = Word::new(
            Phrase::BookPreview.text(lang),
            Set::Way,
            Lead::Ask(super::Ask::Preview),
        );
        group = lines(group, pen, vec![toggle, preview]);
        group = prose(
            group,
            pen,
            (Hand::Slant, 15.0, FADED),
            Phrase::BookCoverScope.text(lang),
        );
    }
    if facts.shelf.undoing {
        return group;
    }
    let away = Lead::Press(press(DecksPress::Delete(index)));
    let away = Word::new(Phrase::Delete.text(lang), Set::Away, away);
    lines(group, pen, vec![away])
}

/// The folder and the tags of the pointed deck, to be written.
fn filed<'a>(filing: &'a Filing, pen: &Pen) -> Group<'a> {
    let lang = pen.lang;
    let mut group = Group::new(Side::Right, Phrase::ShelfManage.text(lang));
    for (at, stop, written, hint) in [
        (
            Field::DeckFolder,
            super::keys::FOLDER,
            &filing.folder,
            Phrase::ShelfFolder,
        ),
        (
            Field::DeckTags,
            super::keys::TAGS,
            &filing.tags,
            Phrase::ShelfTags,
        ),
    ] {
        group = field(group, pen, (at, stop), written, hint.text(lang), None);
    }
    if !filing.fits {
        let limits = Phrase::ShelfLimits.text(lang);
        group = prose(group, pen, (Hand::Sans, 14.0, RED), limits);
    }
    let mut ways = Vec::new();
    if filing.fits {
        let save = Phrase::BuildSave.text(lang);
        ways.push(Word::way(save, organizer::Action::Save.press()));
    }
    let close = Phrase::SheetCancel.text(lang);
    ways.push(Word::way(close, organizer::Action::Close.press()));
    lines(group, pen, ways)
}

fn spoken(deck: &Deck, shown: Option<&Shown>, pen: &Pen) -> String {
    let rank = deck.rating.map(|r| rank_name(r.rank, pen.lang));
    let mut parts = vec![deck.name.clone(), deck.format.clone()];
    parts.extend(rank);
    if let Some(shown) = shown {
        if shown.starred {
            parts.push(Phrase::DecksFavourite.text(pen.lang).to_owned());
        }
        parts.extend(shown.notices.iter().cloned());
    }
    parts.retain(|part| !part.is_empty());
    parts.join(", ")
}

/// The best deck of a format, for a visitor.
fn line(c: &mut Commands, pen: &Pen, row: Entity, w: f32, deck: &Deck, pointed: bool) {
    if pointed {
        pen.ink(
            c,
            row,
            (0.0, pen.px(2.0), w, pen.px(106.0)),
            INK.with_alpha(0.07),
        );
    }
    let x = pen.px(14.0);
    let wide = pen.px(112.0);
    if let Some(id) = deck.prints.first() {
        super::visitor::print(
            c,
            row,
            id,
            (x + pen.px(20.0), pen.px(6.0), pen.px(70.0), pen.px(98.0)),
            false,
        );
    } else {
        picture(c, pen, row, deck, (x, pen.px(8.0), wide), w - x);
    }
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
