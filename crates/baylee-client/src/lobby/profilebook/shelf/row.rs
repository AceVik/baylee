//! One deck of the list: its picture and who painted it, its name, what it is
//! for, how good it is, and the signs that open it.

use super::super::Lead;
use super::{
    At, Deck, DecksPress, FADED, Hand, INK, Pen, Point, RED, STAR, Shown, back, colours,
    colours_width, press, results, spoken, tall,
};
use crate::hud::glyph::{ARTIST, EYE, PLUS};
use crate::lobby::profilebook::overview::positive;
use crate::shellkit::focus::Current;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::shelf::DeckArt;
use bevy::prelude::*;

/// The sign of the way into the editor.
const PENCIL: char = '\u{f303}';
/// The artist's name under a picture and beside a small one.
const CREDIT: f32 = 12.5;
/// What lies between that name and the words before it.
const GAP: f32 = 10.0;

/// How a deck stands in the list.
#[derive(Clone, Copy)]
#[allow(clippy::struct_excessive_bools)] // independent facts of one row
pub(super) struct Standing {
    pub high: f32,
    pub pointed: bool,
    /// It plays the next game.
    pub next: bool,
    /// It can be opened from here.
    pub works: bool,
    /// The house's decks are being read, and none can be taken.
    pub busy: bool,
}

/// A sign at the row's end, what it is called, and what it presses.
type Way = (char, Phrase, DecksPress);

/// The signs at the row's end, each a press of its own: a house deck is taken
/// and looked at, one's own is opened.
fn ways(look: Standing, house: bool, index: usize) -> Vec<Way> {
    let edit = (PENCIL, Phrase::ShellEdit, DecksPress::Edit(index));
    let read = (EYE, Phrase::HousePreview, DecksPress::Preview(index));
    let take = (PLUS, Phrase::HouseAdd, DecksPress::Add(index));
    match (look.works, house) {
        (false, _) => Vec::new(),
        (true, false) => vec![edit],
        (true, true) if look.busy => vec![read],
        (true, true) => vec![take, read],
    }
}

/// Where things stand in a row.
struct Cast {
    /// The sizes of its two lines, and how far down they begin.
    name: f32,
    under: f32,
    first: f32,
    second: f32,
    /// Where the words begin, and how wide they may be on either line.
    x: f32,
    above: f32,
    below: f32,
    /// What the signs at the end take, and one of them.
    signs: f32,
    one: f32,
    badge: f32,
    /// The Elo stands under the name, which needs the room.
    narrow: bool,
    /// The figures at the end.
    elo: Option<String>,
    results: Option<String>,
}

impl Cast {
    fn of(pen: &Pen, w: f32, shown: &Shown, house: bool, look: Standing, signs: usize) -> Self {
        let deck = &shown.deck;
        let one = pen.least(34.0, if pen.touch { 44.0 } else { 26.0 });
        #[allow(clippy::cast_precision_loss)] // two at most
        let signs = (one * signs as f32).max(pen.px(4.0));
        let large = look.high > 70.0;
        let (name, under) = if large { (20.0, 15.0) } else { (17.0, 14.0) };
        let first = (look.high - tall(pen, name) - tall(pen, under)) * 0.5;
        let badge = pen.px(if large { 32.0 } else { 24.0 });
        let narrow = pen.wide / pen.point < 420.0;
        let rating = deck.rating.filter(|_| !house);
        let elo = rating.map(|rating| pen.lang.grouped(positive(rating.elo)));
        let x = pen.px(24.0) + picture_wide(pen, look);
        let room = |end: f32| w - x - signs - pen.px(8.0) - end;
        // What was won gives way where it would cut the second line short: it
        // stands on the deck's own page as well.
        let wide = |said: &String| long(pen, said, under - 1.0);
        let first_word = shown.notices.first().unwrap_or(&deck.format);
        let sign = shown.notices.first().map_or(0.0, |_| sign_room(pen, under));
        let wants = sign + long(pen, first_word, under) + pen.px(GAP) + credit(pen, deck);
        let results = results(deck, pen)
            .filter(|_| !(house || narrow && elo.is_some()))
            .filter(|said| room(wide(said)) >= wants);
        // The figures take what they are wide, and the words the rest.
        let beside = match &elo {
            Some(_) if narrow => badge,
            Some(elo) => badge + pen.breadth_of(elo, name - 1.0) + pen.px(8.0),
            None => colours_width(&deck.identity, pen.px(15.0), pen.px(4.0)),
        };
        let elo_beneath = elo.as_ref().filter(|_| narrow);
        let beneath = results.as_ref().map_or_else(
            || elo_beneath.map_or(0.0, |elo| pen.breadth_of(elo, under)),
            wide,
        );
        Self {
            name,
            under,
            first,
            second: first + tall(pen, name),
            x,
            above: room(beside),
            below: room(beneath),
            signs,
            one,
            badge,
            narrow,
            elo,
            results,
        }
    }

    /// Where the figures end.
    fn end(&self, pen: &Pen) -> f32 {
        self.signs + pen.px(2.0)
    }
}

/// How high and how wide the picture of a row is.
fn picture_high(pen: &Pen, look: Standing) -> f32 {
    pen.px(look.high) - pen.px(8.0)
}

fn picture_wide(pen: &Pen, look: Standing) -> f32 {
    picture_high(pen, look) * 626.0 / 457.0
}

/// One deck of the list.
pub(super) fn shelved(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    w: f32,
    (at, shown): (usize, &Shown),
    house: bool,
    look: Standing,
) {
    let deck = &shown.deck;
    let index = deck.index.unwrap_or_default();
    let ways = ways(look, house, index);
    let cast = Cast::of(pen, w, shown, house, look, ways.len());
    ground(c, pen, row, w, look);
    named(c, pen, row, shown, &cast);
    let credited = matter(c, pen, row, shown, &cast, look);
    // Where there is no room for who painted a picture it is not shown.
    small_picture(c, pen, row, deck.art.as_ref().filter(|_| credited), look);
    worth(c, pen, row, w, deck, &cast);
    // What is pointed at already opens with the next press; in one column its
    // page comes first, as nothing of it can be seen beside the list.
    let opens = if house {
        DecksPress::Preview(index)
    } else {
        DecksPress::Edit(index)
    };
    let lead = if look.pointed && look.works && pen.columns > 1 {
        Lead::Press(press(opens))
    } else {
        Lead::Item(at)
    };
    let high = pen.px(look.high) - pen.px(2.0);
    let area = (0.0, pen.px(1.0), w - cast.signs, high);
    let point = Point::plain(&spoken(deck, Some(shown), pen));
    let on = pen.row(c, row, area, lead, point);
    c.entity(on).insert(Current(look.pointed));
    if !house && look.works {
        c.entity(on).insert(crate::lobby::focusing::TileOf(index));
    }
    for (n, (sign, says, does)) in ways.into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // two at most
        let x = w - cast.signs + cast.one * n as f32;
        let at = (x, pen.px(1.0), cast.one, high);
        let open = pen.beside(c, row, at, Lead::Press(press(does)), says.text(pen.lang));
        let size = pen.size(15.0) * 0.9;
        let at = ((cast.one - size) * 0.5, (high - size * 1.2) * 0.5, size);
        pen.sign(c, open, sign, at, pen.ink);
    }
}

/// What lies under a row: a shade under the pointed one, and a mark at the
/// edge of the one that plays the next game.
fn ground(c: &mut Commands, pen: &Pen, row: Entity, w: f32, look: Standing) {
    let (y, high) = (pen.px(1.0), pen.px(look.high) - pen.px(2.0));
    if look.pointed {
        pen.ink(c, row, (0.0, y, w, high), INK.with_alpha(0.07));
    }
    if look.next {
        let mark = pen.least(5.0, 3.0);
        pen.ink(c, row, (0.0, y, mark, high), pen.metal);
    }
}

/// The first line: a favourite's star, and the name.
fn named(c: &mut Commands, pen: &Pen, row: Entity, shown: &Shown, cast: &Cast) {
    let mut from = cast.x;
    if shown.starred {
        let size = pen.size(cast.under) * 0.82;
        let y = pen.px(cast.first) + pen.size(cast.name) * 0.26;
        pen.sign(c, row, STAR, (cast.x, y, size), pen.ink);
        from += size * 1.5;
    }
    let room = cast.x + cast.above - from;
    let look = (Hand::Name, cast.name, INK);
    pen.name(c, row, look, &shown.deck.name, (from, cast.first, room));
}

/// The second line: what the deck is for, or what is wrong with it, and who
/// painted its picture. Says whether that name found room.
fn matter(
    c: &mut Commands,
    pen: &Pen,
    row: Entity,
    shown: &Shown,
    cast: &Cast,
    look: Standing,
) -> bool {
    let (deck, notice) = (&shown.deck, shown.notices.first());
    let size = pen.size(cast.under) * 0.82;
    // What is wrong with it says so in words and with a sign, not by red ink
    // alone.
    let before = notice.map_or(0.0, |_| sign_room(pen, cast.under));
    let artist = deck.art.as_ref().map_or("", |art| art.artist.trim());
    let (brush, needs, gap) = (brush(pen), credit(pen, deck), pen.px(GAP));
    let free = cast.below - gap;
    // What keeps a deck from being played goes before the artist's whole name.
    let part = if notice.is_some() { 0.64 } else { 0.5 };
    let room = (free - needs).max(free * part);
    let notice = notice.map(|whole| {
        if shown.waits == 0 || before + long(pen, whole, cast.under) <= room {
            return whole.clone();
        }
        // A narrow row says it in fewer words rather than in half a sentence.
        let few = Phrase::CardNotYet.text(pen.lang);
        format!("{} \u{b7} {few}", shown.waits)
    });
    let wrong = notice.is_some();
    let said = notice.unwrap_or_else(|| {
        let next = look.next.then(|| Phrase::BookPlaysNext.text(pen.lang));
        let parts = [Some(deck.format.as_str()), shown.led_by.as_deref(), next];
        let parts = parts.into_iter().flatten().filter(|part| !part.is_empty());
        as_much(parts, room, |said| long(pen, said, cast.under))
    });
    let words = before + long(pen, &said, cast.under);
    let share = shared(
        (words, needs),
        cast.below,
        gap,
        (part, brush + pen.size(CREDIT) * 2.5),
    );
    let (words, credit) = share.unwrap_or((cast.below, 0.0));
    let (x, y) = (cast.x, cast.second);
    if wrong {
        pen.sign(
            c,
            row,
            super::warning(shown, 0),
            (x, pen.px(y) + size * 0.24, size),
            RED,
        );
    }
    let ink = if wrong { RED } else { FADED };
    let look = (Hand::Sans, cast.under, ink);
    pen.name(c, row, look, &said, (x + before, y, words - before));
    if credit > 0.0 {
        let x = x + if said.is_empty() { 0.0 } else { words + gap };
        let size = pen.size(CREDIT);
        pen.sign(
            c,
            row,
            ARTIST,
            (x, pen.px(y) + size * 0.14, size * 0.86),
            FADED,
        );
        let look = (Hand::Slant, CREDIT, FADED);
        pen.name(c, row, look, artist, (x + brush, y, credit - brush));
    }
    share.is_some()
}

/// How far the sign of what is wrong with a deck reaches, and the artist's
/// brush.
fn sign_room(pen: &Pen, under: f32) -> f32 {
    pen.size(under) * 0.82 * 1.6
}

fn brush(pen: &Pen) -> f32 {
    pen.size(CREDIT) * 1.25 + pen.px(2.0)
}

/// How wide the artist's name is with its brush; nothing for one nobody
/// knows yet.
fn credit(pen: &Pen, deck: &Deck) -> f32 {
    let artist = deck.art.as_ref().map_or("", |art| art.artist.trim());
    if artist.is_empty() {
        0.0
    } else {
        brush(pen) + long(pen, artist, CREDIT)
    }
}

/// How wide a second line's hands set this at most: they are narrower than the
/// one [`Pen::breadth_of`] goes by, save for the wide signs of the East.
fn long(pen: &Pen, text: &str, size: f32) -> f32 {
    let wide = text.chars().any(|sign| sign >= '\u{1100}');
    pen.breadth_of(text, size) * if wide { 1.05 } else { 1.0 }
}

/// These one after the other, as many as fit. One that has to be cut is still
/// said where most of it can be read; the first always is.
fn as_much<'a>(
    parts: impl Iterator<Item = &'a str>,
    room: f32,
    long: impl Fn(&str) -> f32,
) -> String {
    let mut said = String::new();
    for part in parts {
        if said.is_empty() {
            part.clone_into(&mut said);
            continue;
        }
        let more = format!("{said} \u{b7} {part}");
        if long(&more) - room > long(part) * 0.4 {
            break;
        }
        said = more;
    }
    said
}

/// How wide the words and the artist's name stand on one line: whole where
/// both fit, and else each has half and what the other leaves. None where a
/// cut name would come to less than `least`.
fn shared(
    (words, credit): (f32, f32),
    room: f32,
    gap: f32,
    (part, least): (f32, f32),
) -> Option<(f32, f32)> {
    if credit <= 0.0 {
        return Some((room, 0.0));
    }
    let gap = if words > 0.0 { gap } else { 0.0 };
    let room = (room - gap).max(0.0);
    let words = words.min((room - credit).max(room * part));
    let whole = credit;
    let credit = whole.min(room - words);
    (credit >= least.min(whole)).then_some((words, credit))
}

/// The figures at the end: the badge and the Elo, or the colours of a deck
/// nobody has rated, and below them what was won.
fn worth(c: &mut Commands, pen: &Pen, row: Entity, w: f32, deck: &Deck, cast: &Cast) {
    let end = cast.end(pen);
    if let Some((elo, rating)) = cast.elo.clone().zip(deck.rating) {
        let middle = pen.px(cast.first) + pen.size(cast.name) * 0.62;
        let at = (w - end - cast.badge * 0.5, middle, cast.badge);
        pen.insignia(c, row, at, rating.rank, true);
        if cast.narrow {
            let look = (Hand::Serif, cast.under, INK);
            pen.word(c, row, look, elo, (At::Right(end), cast.second));
        } else {
            let look = (Hand::Serif, cast.name - 1.0, INK);
            let at = At::Right(end + cast.badge + pen.px(6.0));
            pen.word(c, row, look, elo, (at, cast.first));
        }
    } else {
        let side = 15.0;
        let whole = colours_width(&deck.identity, pen.px(side), pen.px(4.0));
        let at = (w - end - whole, cast.first + 2.0);
        colours(c, pen, row, &deck.identity, at, side);
    }
    if let Some(results) = cast.results.clone() {
        let look = (Hand::Sans, cast.under - 1.0, FADED);
        pen.word(c, row, look, results, (At::Right(end), cast.second));
    }
}

/// A deck's picture in a row, or its plain back.
fn small_picture(c: &mut Commands, pen: &Pen, row: Entity, art: Option<&DeckArt>, look: Standing) {
    let (wide, high) = (picture_wide(pen, look), picture_high(pen, look));
    let hold = c
        .spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(pen.px(12.0)),
                top: px(pen.px(4.0)),
                width: px(wide),
                height: px(high),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(art) = art {
        let band = crate::lobby::thumbnails::art_band(c, &art.url, px(wide), px(high));
        c.entity(hold).add_child(band);
    } else {
        back(c, pen, hold);
    }
}

#[cfg(test)]
mod tests {
    use super::{as_much, shared};

    #[test]
    fn a_line_says_no_more_than_it_has_room_for() {
        let parts = || ["Standard", "Marwyn, the Nurturer", "plays next"].into_iter();
        #[allow(clippy::cast_precision_loss)] // a few letters
        let long = |said: &str| said.chars().count() as f32;
        assert_eq!(as_much(parts(), 5.0, long), "Standard");
        assert_eq!(as_much(parts(), 20.0, long), "Standard");
        let two = "Standard \u{b7} Marwyn, the Nurturer";
        assert_eq!(as_much(parts(), 27.0, long), two);
        assert_eq!(
            as_much(parts(), 60.0, long),
            format!("{two} \u{b7} plays next")
        );
    }

    #[test]
    fn the_words_and_the_artist_share_the_line() {
        // Both whole, side by side.
        assert_eq!(
            shared((60.0, 80.0), 200.0, 10.0, (0.5, 30.0)),
            Some((60.0, 80.0))
        );
        // Long words leave the name what it needs, up to half of the line.
        assert_eq!(
            shared((190.0, 60.0), 210.0, 10.0, (0.5, 30.0)),
            Some((140.0, 60.0))
        );
        // Both long: half each.
        assert_eq!(
            shared((190.0, 190.0), 210.0, 10.0, (0.5, 30.0)),
            Some((100.0, 100.0))
        );
        // A name nobody knows yet takes nothing away.
        // What is wrong with a deck gets more of it.
        assert_eq!(
            shared((190.0, 190.0), 210.0, 10.0, (0.64, 30.0)),
            Some((128.0, 72.0))
        );
        assert_eq!(
            shared((60.0, 0.0), 200.0, 10.0, (0.5, 30.0)),
            Some((200.0, 0.0))
        );
        // No room for a name: no picture either.
        assert_eq!(shared((190.0, 190.0), 60.0, 10.0, (0.5, 30.0)), None);
        // A short name needs no more than itself.
        assert_eq!(
            shared((0.0, 20.0), 60.0, 10.0, (0.5, 30.0)),
            Some((0.0, 20.0))
        );
    }
}
