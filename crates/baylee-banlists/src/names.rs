//! Card names as pages write them, resolved against every card there is.
//!
//! What is kept of a page is the card a name means and never the page's own
//! spelling, so nothing a page says reaches a player's screen.

use baylee_cards_index::{ROWS, Row};
use std::collections::HashMap;
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization as _;

/// Letters and digits alone, without case or accents: a curly apostrophe, a
/// long dash and a missing comma name the same card.
#[must_use]
pub fn key(name: &str) -> String {
    name.nfkd()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The card a page's name means: the whole name, or the front of a card with
/// two. `None` where no card is called so, or two are.
#[must_use]
pub fn card(name: &str) -> Option<&'static Row> {
    static CARDS: OnceLock<HashMap<String, Option<&'static Row>>> = OnceLock::new();
    let cards = CARDS.get_or_init(|| {
        let mut cards: HashMap<String, Option<&'static Row>> = HashMap::with_capacity(ROWS.len());
        let mut take = |name: &str, row: &'static Row| {
            cards
                .entry(key(name))
                .and_modify(|held| {
                    if held.is_some_and(|held| held.oracle_id != row.oracle_id) {
                        *held = None;
                    }
                })
                .or_insert(Some(row));
        };
        for row in &ROWS {
            take(row.name, row);
        }
        // A whole name stands over a front that reads the same.
        let mut fronts: HashMap<String, Option<&'static Row>> = HashMap::new();
        for row in &ROWS {
            if let Some((front, _)) = row.name.split_once(" // ") {
                fronts
                    .entry(key(front))
                    .and_modify(|held| *held = None)
                    .or_insert(Some(row));
            }
        }
        for (front, row) in fronts {
            cards.entry(front).or_insert(row);
        }
        cards
    });
    let key = key(name);
    if key.is_empty() {
        return None;
    }
    cards.get(&key).copied().flatten()
}

/// The card whose name differs from `name` in one or two letters, where
/// exactly one does: an official page misspells a name now and then. For a
/// report to a person, never to put a card on a list.
#[must_use]
pub fn nearly<'a>(name: &str, among: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let wanted: Vec<char> = key(name).chars().collect();
    let mut found = None;
    for other in among {
        if distance(&wanted, &key(other).chars().collect::<Vec<_>>(), 2).is_some() {
            if found.is_some() {
                return None;
            }
            found = Some(other);
        }
    }
    found.filter(|_| wanted.len() > 5)
}

/// How many letters to change, add or drop to make `b` of `a`, up to `most`.
fn distance(a: &[char], b: &[char], most: usize) -> Option<usize> {
    if a.len().abs_diff(b.len()) > most {
        return None;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let changed = corner + usize::from(x != y);
            corner = row[j + 1];
            row[j + 1] = changed.min(corner + 1).min(row[j] + 1);
        }
    }
    row.last().copied().filter(|far| *far <= most)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_found_however_a_page_writes_it() {
        for name in [
            "Sensei's Divining Top",
            "Sensei\u{2019}s Divining Top",
            "SENSEI\u{b4}S  DIVINING TOP",
        ] {
            assert_eq!(card(name).unwrap().name, "Sensei's Divining Top", "{name}");
        }
        assert_eq!(
            card("Stone\u{2011}Throwing Devils").unwrap().name,
            "Stone-Throwing Devils"
        );
        assert_eq!(card("Seance").unwrap().name, "S\u{e9}ance");
        assert_eq!(
            card("Fable of the Mirror-Breaker").unwrap().name,
            "Fable of the Mirror-Breaker // Reflection of Kiki-Jiki"
        );
    }

    #[test]
    fn a_name_that_is_no_card_is_none() {
        for name in [
            "",
            "'",
            "Giant\u{2019}s Tea",
            "<b>Sol Ring</b>",
            "Sol",
            "Sol Ring Sol Ring",
        ] {
            assert!(card(name).is_none(), "{name}");
        }
    }

    #[test]
    fn a_misspelled_name_is_matched_only_where_one_card_is_near() {
        let list = ["Proft's Eidetic Memory", "Vivi Ornitier", "Opt", "Ooze"];
        assert_eq!(
            nearly("Proft's Eiditic Memory", list),
            Some("Proft's Eidetic Memory")
        );
        assert_eq!(nearly("Vivi Ornitier", list), Some("Vivi Ornitier"));
        assert_eq!(nearly("Oot", list), None, "too short to guess");
        assert_eq!(nearly("Something Else", list), None);
        assert_eq!(nearly("Gray Ogres", ["Gray Ogre", "Grey Ogres"]), None);
    }
}
