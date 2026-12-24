//! Which of the formats a table admits a deck is held to. The gateway and an
//! offline room read it here, so that both say the same of a deck.

use super::{EUROPEAN_HIGHLANDER, HIGHLANDER, Shape, limits_of, shape_of};
use crate::decks::LoadedDeck;

fn key_of(format: &str) -> &str {
    if format == EUROPEAN_HIGHLANDER {
        HIGHLANDER
    } else {
        format
    }
}

/// Whether two keys name one format: European Highlander has two.
#[must_use]
pub fn same_format(one: &str, other: &str) -> bool {
    key_of(one) == key_of(other)
}

/// How large a deck is: all of it everybody at a table may know.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeckSize {
    /// Cards in the main deck, its commanders apart.
    pub main: usize,
    /// Cards in the sideboard.
    pub side: usize,
    /// Its commanders.
    pub leaders: usize,
}

impl DeckSize {
    /// The sizes of a loaded deck.
    #[must_use]
    pub fn of(deck: &LoadedDeck) -> Self {
        Self {
            main: deck.main.len(),
            side: deck.sideboard.len(),
            leaders: deck.commanders.len(),
        }
    }

    /// How many of `format`'s sizes the deck has not.
    fn misfits(self, format: &str) -> usize {
        let (Some(limits), Some(shape)) = (limits_of(format), shape_of(format)) else {
            return 0;
        };
        let whole = self.main + self.leaders;
        let short = if limits.exact {
            whole != limits.main
        } else {
            whole < limits.main
        };
        let led = (shape == Shape::Commander) == (self.leaders > 0);
        usize::from(short) + usize::from(self.side > limits.side) + usize::from(!led)
    }
}

/// The place in `formats` of the one a deck is held to: the one its player
/// gave it where that is admitted, else the first that has the most of its
/// sizes. `None` only where nothing is admitted by name.
///
/// Its cards decide nothing: a deck that moved to another format as a host
/// edits a list would tell the host what is in it.
#[must_use]
pub fn admitted<'a>(
    formats: impl IntoIterator<Item = &'a str>,
    declared: &str,
    size: DeckSize,
) -> Option<usize> {
    let mut best: Option<(usize, usize)> = None;
    for (at, format) in formats.into_iter().enumerate() {
        if same_format(format, declared) {
            return Some(at);
        }
        let misfits = size.misfits(format);
        if best.is_none_or(|(_, least)| misfits < least) {
            best = Some((at, misfits));
        }
    }
    best.map(|(at, _)| at)
}
