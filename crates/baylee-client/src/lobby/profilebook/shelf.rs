//! The Decks chapter: the owner's shelf on the left page, with everything
//! that cuts it down and brings decks to it, and the pointed deck large on
//! the right with what can be done with it; for a visitor the best deck of
//! each format.
//!
//! The chapter presses what the lobby already knows ([`DecksPress`]): the
//! filters, the order and the undo live there, and the page reads them.

use super::facts::{Collection, Deck, Facts, Filing, Shelf, Shown, Whose};
use super::overview::{deck_words, positive};
use super::pen::{At, FADED, Group, Hand, INK, Pen, RED};
use super::words::{self, Set, Word, field, lines, prose, tall};
use super::{Lead, Point};
use crate::lobby::decks::{DECK_FORMATS, DecksPress, DecksTab, organizer};
use crate::lobby::play::PlayPress;
use crate::lobby::{Field, Press};
use crate::shellkit::focus::Current;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::profilebook::Side;
use baylee_client_core::lobby::shelf::Sort;
use baylee_client_core::lobby::shelf::labels::Banner;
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
        return (published(facts, on, pen), 0);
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

/// A visitor's: the best deck of each format.
fn published<'a>(facts: &'a Facts, on: Option<usize>, pen: &Pen) -> Vec<Group<'a>> {
    let mut left = Group::new(Side::Left, Phrase::BookBestDecks.text(pen.lang));
    if facts.decks.is_empty() {
        return vec![left.quiet(Phrase::BookNoDeck)];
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
        .row(286.0, move |c, pen, row, w| {
            let wide = (w * 0.74).min(pen.px(360.0));
            picture(c, pen, row, deck, (0.0, pen.px(4.0), wide), w);
        })
        .row(136.0, move |c, pen, row, w| {
            deck_words(c, pen, row, deck, (0.0, w));
        });
    vec![left, right]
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
    group = lines(group, pen, filters(shelf, pen));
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
    rows(group, facts, on, pen)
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
    if !shelf.house {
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
    for (bit, (letter, name)) in (0u8..).zip(colours) {
        let on = shelf.colours & (1 << bit) != 0;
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
    if shelf.filtered {
        words.push(Word::way(
            Phrase::FilterClear.text(lang),
            press(DecksPress::ClearFilters),
        ));
    }
    words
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
            pen.row(
                c,
                row,
                (0.0, 0.0, w, pen.px(high)),
                Lead::Press(organizer::Action::Group(at).press()),
                Point::plain(&format!("{name}, {n}")),
            );
        });
    }
    group
}

/// The decks themselves, or why there are none.
fn rows<'a>(mut group: Group<'a>, facts: &'a Facts, on: Option<usize>, pen: &Pen) -> Group<'a> {
    let (shelf, lang) = (&facts.shelf, pen.lang);
    if shelf.decks.is_empty() {
        return none(group, facts, pen);
    }
    // A shelf that fits on its page shows the pictures; a long one is read
    // by its names, and more of them stand on one leaf.
    let high = if shelf.decks.len() > 5 {
        tall(pen, 17.0) + tall(pen, 14.0) + 8.0
    } else {
        (tall(pen, 20.0) + tall(pen, 15.0) + 14.0).max(76.0)
    };
    let high = high.max(if pen.touch {
        46.0 * pen.point / pen.s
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
        };
        group = group.item(at, high, move |c, pen, row, w| {
            shelved(c, pen, row, w, (at, shown), shelf.house, look);
        });
    }
    let _ = lang;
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

/// How a deck stands in the list.
#[derive(Clone, Copy)]
struct Standing {
    high: f32,
    pointed: bool,
    /// It plays the next game.
    next: bool,
    /// It can be opened from here.
    works: bool,
}

/// One deck of the list: its picture, its name, what it is for, how good it
/// is, and the pencil that opens it.
fn shelved(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    w: f32,
    (at, shown): (usize, &Shown),
    house: bool,
    look: Standing,
) {
    let deck = &shown.deck;
    let (high, lang) = (pen.px(look.high), pen.lang);
    if look.pointed {
        pen.ink(
            c,
            row,
            (0.0, pen.px(1.0), w, high - pen.px(2.0)),
            INK.with_alpha(0.07),
        );
    }
    if look.next {
        let mark = pen.least(5.0, 3.0);
        pen.ink(
            c,
            row,
            (0.0, pen.px(1.0), mark, high - pen.px(2.0)),
            pen.metal,
        );
    }
    let x = pen.px(12.0);
    let tall_ = high - pen.px(8.0);
    let wide = tall_ * 626.0 / 457.0;
    small_picture(c, pen, row, deck, (x, pen.px(4.0), wide, tall_));
    let x = x + wide + pen.px(12.0);
    let pencil = if look.works {
        pen.least(34.0, if pen.touch { 44.0 } else { 26.0 })
    } else {
        pen.px(4.0)
    };
    let figures = if house { 0.0 } else { pen.least(112.0, 80.0) };
    let room = w - x - figures - pencil;
    let large = look.high > 70.0;
    let (name, under) = if large { (20.0, 15.0) } else { (17.0, 14.0) };
    let first = (look.high - tall(pen, name) - tall(pen, under)) * 0.5;
    let mut from = x;
    if shown.starred {
        let size = pen.size(under) * 0.82;
        pen.sign(
            c,
            row,
            STAR,
            (x, pen.px(first) + pen.size(name) * 0.26, size),
            pen.ink,
        );
        from += size * 1.5;
    }
    pen.name(
        c,
        row,
        (Hand::Name, name, INK),
        &deck.name,
        (from, first, x + room - from),
    );
    let second = first + tall(pen, name);
    // What is wrong with it says so in words and with a sign, not by red ink
    // alone.
    if let Some(notice) = shown.notices.first() {
        let size = pen.size(under) * 0.82;
        pen.sign(
            c,
            row,
            WARNING,
            (x, pen.px(second) + size * 0.24, size),
            RED,
        );
        let from = x + size * 1.6;
        let look = (Hand::Sans, under, RED);
        pen.name(c, row, look, notice, (from, second, x + room - from));
    } else {
        let next = look.next.then(|| Phrase::BookPlaysNext.text(lang));
        let said: Vec<&str> = [Some(deck.format.as_str()), next, shown.led_by.as_deref()]
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect();
        let look = (Hand::Sans, under, FADED);
        pen.name(c, row, look, &said.join(" \u{b7} "), (x, second, room));
    }
    let end = pencil + pen.px(2.0);
    if house {
        // Nobody has played it yet, and its colours stand for it.
        let side = 15.0;
        let whole = colours_width(&deck.identity, pen.px(side), pen.px(4.0));
        colours(
            c,
            pen,
            row,
            &deck.identity,
            (w - end - whole, first + 2.0),
            side,
        );
    } else if let Some(rating) = deck.rating {
        let badge = pen.px(if large { 34.0 } else { 26.0 });
        let middle = pen.px(first) + pen.size(name) * 0.62;
        pen.insignia(
            c,
            row,
            (w - end - badge * 0.5, middle, badge),
            rating.rank,
            true,
        );
        pen.word(
            c,
            row,
            (Hand::Serif, name - 1.0, INK),
            lang.grouped(positive(rating.elo)),
            (At::Right(end + badge + pen.px(6.0)), first),
        );
    } else {
        let whole = colours_width(&deck.identity, pen.px(15.0), pen.px(4.0));
        colours(
            c,
            pen,
            row,
            &deck.identity,
            (w - end - whole, first + 2.0),
            15.0,
        );
    }
    if let Some(results) = results(deck, pen).filter(|_| !house) {
        let look = (Hand::Sans, under - 1.0, FADED);
        pen.word(c, row, look, results, (At::Right(end), second));
    }
    let opens = |index| {
        if house {
            DecksPress::Preview(index)
        } else {
            DecksPress::Edit(index)
        }
    };
    let index = deck.index.unwrap_or_default();
    // What is pointed at already opens with the next press; in one column its
    // page comes first, as nothing of it can be seen beside the list.
    let lead = if look.pointed && look.works && pen.columns > 1 {
        Lead::Press(press(opens(index)))
    } else {
        Lead::Item(at)
    };
    let box_ = (0.0, pen.px(1.0), w - pencil, high - pen.px(2.0));
    let point = Point::plain(&spoken(deck, Some(shown), pen));
    let on = pen.row(c, row, box_, lead, point);
    c.entity(on).insert(Current(look.pointed));
    if !house && look.works {
        c.entity(on).insert(crate::lobby::focusing::TileOf(index));
    }
    if look.works {
        let (sign, says) = if house {
            (crate::hud::glyph::EYE, Phrase::HousePreview)
        } else {
            (PENCIL, Phrase::ShellEdit)
        };
        let at = (w - pencil, pen.px(1.0), pencil, high - pen.px(2.0));
        let open = pen.beside(
            c,
            row,
            at,
            Lead::Press(press(opens(index))),
            says.text(lang),
        );
        let size = pen.size(15.0) * 0.9;
        pen.sign(
            c,
            open,
            sign,
            ((pencil - size) * 0.5, (high - size * 1.2) * 0.5, size),
            pen.ink,
        );
    }
}

/// The signs of a favourite, of what is wrong with a deck, and of the way into
/// the editor.
const STAR: char = '\u{f005}';
const WARNING: char = '\u{f071}';
const PENCIL: char = '\u{f303}';

/// A deck's picture in a row, too small for its artist's name, which stands
/// under the large one.
fn small_picture(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    deck: &Deck,
    (x, y, wide, tall): (f32, f32, f32, f32),
) {
    let hold = c
        .spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(y),
                width: px(wide),
                height: px(tall),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(art) = &deck.art {
        let band = crate::lobby::thumbnails::art_band(c, &art.url, px(wide), px(tall));
        c.entity(hold).add_child(band);
    } else {
        back(c, pen, hold);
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
    let says = |group: Group<'a>| {
        let quiet = (Hand::Sans, 15.0, FADED);
        let mut group = group;
        for notice in &shown.notices {
            let sign = Some(WARNING);
            group = words::line(group, pen, sign, (Hand::Sans, 15.0, RED), notice.as_str());
        }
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
            group = lines(group, pen, what_to_do(facts, shown, pen));
        }
        group
    };
    // The picture takes the room the words leave it.
    let name = match (deck.rating, deck.played) {
        (Some(_), _) => 136.0,
        (None, Some(_)) => 112.0,
        (None, None) => 86.0,
    };
    let filing = if ways { 0.0 } else { 190.0 };
    let rest: f32 = says(Group::bare(Side::Right))
        .rows
        .iter()
        .map(|row| row.h)
        .sum();
    let picture_high = (pen.tall - rest - name - filing - 34.0).clamp(110.0, 262.0);
    let group = Group::bare(Side::Right)
        .row(picture_high + 34.0, move |c, pen, row, w| {
            let wide = (pen.px(picture_high) * 626.0 / 457.0).min(w);
            picture(c, pen, row, deck, (0.0, pen.px(4.0), wide), w);
            if let Some(banner) = shown.banner {
                let x = wide + pen.px(18.0);
                behind(c, row, banner, (x, pen.px(4.0), w - x));
            }
        })
        .row(name, move |c, pen, row, w| {
            deck_words(c, pen, row, deck, (0.0, w));
        });
    says(group)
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
#[cfg(not(target_arch = "wasm32"))]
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

/// A browser has no session at Central, and so no sleeve to show.
#[cfg(target_arch = "wasm32")]
fn behind(_: &mut Commands, _: Entity, _: Banner, _: (f32, f32, f32)) {}

/// What the pointed deck can be used for.
fn what_to_do(facts: &Facts, shown: &Shown, pen: &Pen) -> Vec<Word> {
    let lang = pen.lang;
    let Some(index) = shown.deck.index else {
        return Vec::new();
    };
    let way = |name: Phrase, what: DecksPress| Word::way(name.text(lang), press(what));
    if facts.shelf.house {
        let mut words = vec![way(Phrase::HousePreview, DecksPress::Preview(index))];
        if !facts.shelf.reading {
            words.push(way(Phrase::HouseAdd, DecksPress::Add(index)));
            words.push(way(Phrase::ShellAddAndUse, DecksPress::AddAndUse(index)));
        }
        return words;
    }
    let next = facts.next.and_then(|at| facts.decks.get(at));
    let mut words = vec![if next.is_some_and(|next| next.index == Some(index)) {
        Word::said(Phrase::BookPlaysNext.text(lang))
    } else {
        Word::way(
            Phrase::BookPlayNext.text(lang),
            Press::Play(PlayPress::PickDeck(index)),
        )
    }];
    words.push(way(Phrase::ShellEdit, DecksPress::Edit(index)));
    words.push(way(Phrase::BuildRename, DecksPress::Rename(index)));
    words.push(way(Phrase::DecksDuplicate, DecksPress::Duplicate(index)));
    if facts.shelf.history {
        words.push(way(Phrase::DecksHistory, DecksPress::History(index)));
    }
    let star = if shown.starred {
        Phrase::DecksUnfavourite
    } else {
        Phrase::DecksFavourite
    };
    words.push(way(star, DecksPress::Favourite(index)));
    words.push(Word::way(
        Phrase::ShelfManage.text(lang),
        organizer::Action::File(index).press(),
    ));
    if let Some(deck) = shown.wears {
        let name = Phrase::DeckAppearance.text(lang);
        words.push(Word::new(name, Set::Way, Lead::Wear(deck)));
    }
    words.push(Word::new(
        Phrase::Delete.text(lang),
        Set::Away,
        Lead::Press(press(DecksPress::Delete(index))),
    ));
    words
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
