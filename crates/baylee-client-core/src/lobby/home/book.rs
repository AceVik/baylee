//! The opened guest book: the player's own front page, two pages of ink.
//!
//! What stands on them and where each line lies. Everything deeper is the
//! lobby's own pages; a line here only leads to one. The numbers are per
//! cent of the book's picture, which is as large as the home's master and
//! lies in the window the same way (`art/baylee/lobby/README.md`).

use super::fit::Area;
use super::places::{Ellipse, Step};
use super::says::News;
use crate::challenges::api::Tier;
use crate::i18n::Phrase;

/// The oval drawn on the left page.
pub const OVAL: Ellipse = Ellipse::of(28.4, 27.9, 7.6, 19.4);
/// Who the book belongs to, beside the oval.
pub const WHO: Area = Area::of(35.2, 15.0, 48.6, 41.0);
/// The entries under both.
pub const LEFT: Area = Area::of(21.5, 45.0, 48.6, 86.0);
/// The right page's numbers and ways on.
pub const RIGHT: Area = Area::of(53.5, 15.0, 78.0, 56.0);
/// Where the ribbon lies on the right page: nothing of ours.
pub const RIBBON: Area = Area::of(69.0, 60.0, 81.0, 88.0);

/// A line of the book that can be pressed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Line {
    /// What waits for the player.
    Waits,
    /// Another deck for the next game.
    Choose,
    /// What there is to say about another version.
    News,
    /// The profile with its records.
    Profile,
    /// The games played, with their replays.
    Games,
    /// The player's decks.
    Decks,
    /// The profile's look.
    Customize,
    /// The way to a gateway and to signing in.
    Connect,
}

impl Line {
    /// All of them, in the order they are read.
    pub const ALL: [Self; 8] = [
        Self::Waits,
        Self::Choose,
        Self::News,
        Self::Profile,
        Self::Games,
        Self::Decks,
        Self::Customize,
        Self::Connect,
    ];

    /// Its stop's name for the keys.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Waits => "waits",
            Self::Choose => "choose",
            Self::News => "news",
            Self::Profile => "records",
            Self::Games => "games",
            Self::Decks => "your-decks",
            Self::Customize => "customize",
            Self::Connect => "connect",
        }
    }

    /// What a row of the right page says; the left page's lines say what
    /// they are about.
    #[must_use]
    pub const fn name(self) -> Option<Phrase> {
        Some(match self {
            Self::Waits | Self::Choose | Self::News => return None,
            Self::Profile => Phrase::BookRecords,
            Self::Games => Phrase::BookReplays,
            Self::Decks => Phrase::BookDecks,
            Self::Customize => Phrase::ProfileShowcase,
            Self::Connect => Phrase::HomeConnect,
        })
    }
}

/// The deck of the next game.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Deck {
    /// Its name.
    pub name: String,
    /// What it plays.
    pub format: String,
}

/// What a seal is given for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Honour {
    /// Daily challenges solved.
    Daily,
    /// Weekly challenges solved.
    Weekly,
    /// Climbs of the Tower.
    Tower,
}

impl Honour {
    /// The word beside its seal.
    #[must_use]
    pub const fn name(self) -> Phrase {
        match self {
            Self::Daily => Phrase::ChallengeDaily,
            Self::Weekly => Phrase::ChallengeWeekly,
            Self::Tower => Phrase::HomeTower,
        }
    }
}

/// A seal of wax with a number on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Seal {
    /// What for.
    pub of: Honour,
    /// How far that has come: the wax's colour.
    pub tier: Tier,
    /// How many.
    pub count: u64,
}

/// The player's games, all of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Record {
    /// Played.
    pub games: u32,
    /// Won.
    pub won: u32,
    /// The most in a row.
    pub streak: u32,
}

/// Everything the book says.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Book {
    /// Whether a gateway answers: without one there is no account to read.
    pub connected: bool,
    /// The player's name, without the number behind it.
    pub name: String,
    /// That number, as a handle spells it.
    pub tag: Option<String>,
    /// Their rank and rating, once known.
    pub rank: Option<String>,
    /// What waits for them.
    pub waits: Option<News>,
    /// The deck of the next game, if one is chosen.
    pub deck: Option<Deck>,
    /// What there is to say about another version.
    pub news: Option<String>,
    /// Their seals, at most one of each kind.
    pub seals: Vec<Seal>,
    /// Their games, once there is one.
    pub record: Option<Record>,
    /// The right page's rows.
    pub ways: Vec<Line>,
}

impl Book {
    /// The lines on the left page that can be pressed, from above.
    #[must_use]
    pub fn left(&self) -> Vec<Line> {
        [
            (self.waits.is_some(), Line::Waits),
            (true, Line::Choose),
            (self.news.is_some(), Line::News),
        ]
        .into_iter()
        .filter_map(|(there, line)| there.then_some(line))
        .collect()
    }

    /// Where the keys stand as the book opens: on what waits, and otherwise
    /// on the first way on.
    #[must_use]
    pub fn first(&self) -> Line {
        if self.waits.is_some() {
            Line::Waits
        } else {
            self.ways.first().copied().unwrap_or(Line::Choose)
        }
    }

    /// Where an arrow leads from a line: up and down its page, and over to
    /// the other one. `None` above the first line, where the top line is, and
    /// where nothing lies.
    #[must_use]
    pub fn leads(&self, from: Line, step: Step) -> Option<Line> {
        let left = self.left();
        let (page, other) = if left.contains(&from) {
            (left.as_slice(), self.ways.as_slice())
        } else {
            (self.ways.as_slice(), left.as_slice())
        };
        let at = page.iter().position(|line| *line == from)?;
        match step {
            Step::Up => at.checked_sub(1).map(|i| page[i]),
            Step::Down => page.get(at + 1).copied(),
            Step::Left if !left.contains(&from) => other.first().copied(),
            Step::Right if left.contains(&from) => other.first().copied(),
            Step::Left | Step::Right => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> Book {
        Book {
            connected: true,
            waits: Some(News::Game),
            news: Some("0.5.0".into()),
            ways: vec![Line::Profile, Line::Games, Line::Decks, Line::Customize],
            ..Book::default()
        }
    }

    /// Our boxes keep off each other, off the oval and off the ribbon.
    #[test]
    fn nothing_lies_on_the_ribbon_or_the_oval() {
        let oval = Area::of(
            OVAL.x - OVAL.w * 0.5,
            OVAL.y - OVAL.h * 0.5,
            OVAL.x + OVAL.w * 0.5,
            OVAL.y + OVAL.h * 0.5,
        );
        let boxes = [oval, WHO, LEFT, RIGHT, RIBBON];
        for (i, a) in boxes.iter().enumerate() {
            for b in &boxes[i + 1..] {
                let apart = a.x1 <= b.x0 || b.x1 <= a.x0 || a.y1 <= b.y0 || b.y1 <= a.y0;
                assert!(apart, "{a:?} and {b:?}");
            }
        }
        // Each page's boxes lie on that page.
        for a in [oval, WHO, LEFT] {
            assert!(a.x0 >= 19.5 && a.x1 <= 49.5 && a.y0 >= 11.0 && a.y1 <= 88.0);
        }
        const { assert!(RIGHT.x0 >= 50.5 && RIGHT.x1 <= 81.0) };
    }

    #[test]
    fn the_keys_open_on_what_waits() {
        assert_eq!(book().first(), Line::Waits);
        let quiet = Book {
            waits: None,
            ..book()
        };
        assert_eq!(quiet.first(), Line::Profile);
        assert_eq!(Book::default().first(), Line::Choose);
    }

    #[test]
    fn the_arrows_go_down_a_page_and_over_to_the_other() {
        let book = book();
        let path = |from, step| book.leads(from, step);
        assert_eq!(path(Line::Waits, Step::Up), None);
        assert_eq!(path(Line::Waits, Step::Down), Some(Line::Choose));
        assert_eq!(path(Line::Choose, Step::Down), Some(Line::News));
        assert_eq!(path(Line::News, Step::Down), None);
        assert_eq!(path(Line::News, Step::Right), Some(Line::Profile));
        assert_eq!(path(Line::News, Step::Left), None);
        assert_eq!(path(Line::Profile, Step::Down), Some(Line::Games));
        assert_eq!(path(Line::Customize, Step::Left), Some(Line::Waits));
        assert_eq!(path(Line::Customize, Step::Right), None);
        assert_eq!(path(Line::Customize, Step::Down), None);
        // A line the book does not have leads nowhere.
        assert_eq!(path(Line::Connect, Step::Up), None);
    }

    /// Every line has a name of its own for the keys.
    #[test]
    fn no_two_lines_share_a_stop() {
        for (i, a) in Line::ALL.iter().enumerate() {
            for b in &Line::ALL[i + 1..] {
                assert_ne!(a.id(), b.id());
            }
        }
    }
}
