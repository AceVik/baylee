//! How large a deck may be that somebody else sent.
//!
//! A deck a player keeps for themselves has no limit beyond the row grammar's
//! own ([`crate::deckrow::MAX_COUNT`]). A deck that arrives from another
//! person is read by a machine that is not theirs, so whoever takes one in
//! measures it here **before** anything is expanded: one row may name a
//! million copies, and each would become a card in memory. The gateway and a
//! LAN party's host hold to the same numbers.
//!
//! These are sizes, not legality. A deck that breaks its format's rules fits
//! here and is told so elsewhere.

use crate::deckrow::{self, RowError};

/// The most cards one list may come to, copies counted. Comfortably above
/// every format's deck (100 for Commander), far below what could strain a
/// table's start.
pub const MAX_CARDS: u32 = 250;

/// The most rows one list may have: one card a row.
pub const MAX_ROWS: usize = 250;

/// The longest deck name, in bytes.
pub const MAX_NAME_BYTES: usize = 64;

/// The longest format a deck may name, in bytes: a word from a short list,
/// and a free field only so that a format a build does not know is kept.
pub const MAX_FORMAT_BYTES: usize = 64;

/// The longest row, in bytes: a long name, every group, and a note of 500
/// characters in any script.
pub const MAX_ROW_BYTES: usize = 4096;

/// The most text both lists come to, in bytes: far past 500 rows with a
/// printing each.
pub const MAX_TEXT_BYTES: usize = 128 * 1024;

/// The most commanders a deck has.
pub const MAX_COMMANDERS: usize = 2;

/// Why a deck is too large, or no deck at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Oversize {
    /// No name, one too long, or one with a character that is not drawn.
    #[error("invalid deck name")]
    Name,
    /// The format's name is too long.
    #[error("invalid format")]
    Format,
    /// No main deck, or too many rows in it.
    #[error("invalid card list")]
    Cards,
    /// Too many rows in the sideboard.
    #[error("invalid sideboard")]
    Sideboard,
    /// A row, or all of them together, is too long.
    #[error("deck too long")]
    Text,
    /// Three or more commanders, or a name too long to be one.
    #[error("a deck has at most two commanders")]
    Commanders,
    /// A row that is none.
    #[error("row {0}: {1}")]
    Row(u16, RowError),
    /// A list comes to more than [`MAX_CARDS`].
    #[error("deck too large")]
    Copies,
}

/// Whether `c` changes the order the text around it is drawn in (Unicode's
/// embeddings, overrides and isolates) without being drawn itself.
#[must_use]
pub fn reorders(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// The deck's name can be shown on one line of somebody else's screen.
///
/// # Errors
/// [`Oversize::Name`].
pub fn name(name: &str) -> Result<(), Oversize> {
    let fits = !name.is_empty()
        && name.len() <= MAX_NAME_BYTES
        && !name.chars().any(|c| c.is_control() || reorders(c));
    fits.then_some(()).ok_or(Oversize::Name)
}

/// The format's name is no longer than a name.
///
/// # Errors
/// [`Oversize::Format`].
pub fn format(format: &str) -> Result<(), Oversize> {
    let fits = format.len() <= MAX_FORMAT_BYTES;
    fits.then_some(()).ok_or(Oversize::Format)
}

/// Both lists, by rows and by text. Reads no row.
///
/// # Errors
/// The first of [`Oversize::Cards`], [`Oversize::Sideboard`] and
/// [`Oversize::Text`] that applies.
pub fn lists(cards: &[String], sideboard: &[String]) -> Result<(), Oversize> {
    if cards.is_empty() || cards.len() > MAX_ROWS {
        return Err(Oversize::Cards);
    }
    if sideboard.len() > MAX_ROWS {
        return Err(Oversize::Sideboard);
    }
    let rows = || cards.iter().chain(sideboard);
    if rows().any(|row| row.len() > MAX_ROW_BYTES)
        || rows().map(String::len).sum::<usize>() > MAX_TEXT_BYTES
    {
        return Err(Oversize::Text);
    }
    Ok(())
}

/// Adds `count` copies to a list of `so_far`.
///
/// # Errors
/// [`Oversize::Copies`] past [`MAX_CARDS`].
pub fn copies(so_far: u32, count: u32) -> Result<u32, Oversize> {
    so_far
        .checked_add(count)
        .filter(|total| *total <= MAX_CARDS)
        .ok_or(Oversize::Copies)
}

/// A whole deck as somebody sent it, measured without knowing a card.
///
/// Rows are read for their count only; whether a name is a card is for the
/// reader that has the pool, which may expand the deck once this has passed.
///
/// # Errors
/// The first [`Oversize`] in the order name, format, lists, commanders, rows.
/// A row is numbered from zero through the main deck and on through the
/// sideboard.
pub fn whole(
    deck: &str,
    named_format: &str,
    cards: &[String],
    sideboard: &[String],
    commanders: &[String],
) -> Result<(), Oversize> {
    name(deck)?;
    format(named_format)?;
    lists(cards, sideboard)?;
    if commanders.len() > MAX_COMMANDERS || commanders.iter().any(|c| c.len() > MAX_ROW_BYTES) {
        return Err(Oversize::Commanders);
    }
    let mut at = 0;
    for list in [cards, sideboard] {
        let mut total = 0;
        for row in list {
            let row = deckrow::parse(row).map_err(|why| Oversize::Row(at, why))?;
            if row.count == 0 {
                return Err(Oversize::Row(at, RowError::Count));
            }
            total = copies(total, row.count)?;
            at += 1;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(rows: &[&str]) -> Vec<String> {
        rows.iter().map(|&row| row.to_owned()).collect()
    }

    fn measure(cards: &[String], sideboard: &[String]) -> Result<(), Oversize> {
        whole("Elves", "commander", cards, sideboard, &[])
    }

    #[test]
    fn a_row_of_a_million_copies_is_refused_before_anything_is_expanded() {
        let deck = rows(&["1000000 Forest"]);
        assert_eq!(measure(&deck, &[]), Err(Oversize::Copies));
        // Many rows that only come to too much together, and a sum that
        // would run over.
        let deck = vec!["1000000 Forest".to_owned(); MAX_ROWS];
        assert_eq!(measure(&deck, &[]), Err(Oversize::Copies));
        assert_eq!(copies(u32::MAX, 1), Err(Oversize::Copies));
    }

    #[test]
    fn the_largest_deck_fits_and_one_more_of_anything_does_not() {
        let full = vec!["1 Forest".to_owned(); MAX_ROWS];
        assert_eq!(measure(&full, &full), Ok(()));
        assert_eq!(measure(&rows(&["250 Forest"]), &[]), Ok(()));
        assert_eq!(measure(&rows(&["251 Forest"]), &[]), Err(Oversize::Copies));
        assert_eq!(
            measure(&rows(&["1 Forest"]), &rows(&["251 Forest"])),
            Err(Oversize::Copies)
        );
        let over = vec!["1 Forest".to_owned(); MAX_ROWS + 1];
        assert_eq!(measure(&over, &[]), Err(Oversize::Cards));
        assert_eq!(measure(&full, &over), Err(Oversize::Sideboard));
        assert_eq!(measure(&[], &full), Err(Oversize::Cards));
        let long = vec!["x".repeat(MAX_ROW_BYTES + 1)];
        assert_eq!(measure(&long, &[]), Err(Oversize::Text));
        let much = vec!["x".repeat(MAX_ROW_BYTES); 33];
        assert_eq!(measure(&much, &[]), Err(Oversize::Text));
        let three = rows(&["Forest", "Island", "Swamp"]);
        let one = rows(&["1 Forest"]);
        assert_eq!(
            whole("Elves", "", &one, &[], &three),
            Err(Oversize::Commanders)
        );
    }

    #[test]
    fn a_broken_row_is_named_by_its_place_in_both_lists() {
        assert_eq!(
            measure(&rows(&["1 Forest", "Forest"]), &[]),
            Err(Oversize::Row(1, RowError::Shape))
        );
        assert_eq!(
            measure(&rows(&["1 Forest"]), &rows(&["0 Forest"])),
            Err(Oversize::Row(1, RowError::Count))
        );
    }

    #[test]
    fn a_name_is_one_visible_line() {
        for bad in ["", "a\nb", "a\u{202E}b", "a\u{2066}b"] {
            assert_eq!(name(bad), Err(Oversize::Name), "{bad:?}");
        }
        assert_eq!(name(&"é".repeat(32)), Ok(()));
        assert_eq!(name(&"é".repeat(33)), Err(Oversize::Name));
        assert_eq!(format(&"x".repeat(65)), Err(Oversize::Format));
    }
}
