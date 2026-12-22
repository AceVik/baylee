//! Two-Headed Giant deck requirements in addition to the chosen format.
use super::{Problem, Shape, check, count, shape_of};
use crate::decks::{LoadedDeck, by_name};
use baylee_core::types::SupertypeSet;
use std::collections::BTreeSet;

/// Check one player's deck against the room variant. Supply a teammate only
/// when playing the same format (Magic Tournament Rules 8.4 and 9.5).
/// Only a yes/no overlap result crosses the wire, never the partner's cards.
/// Commander uses individual deck construction under the Wizards format rules.
#[must_use]
pub fn two_headed_giant(
    deck: &LoadedDeck,
    teammate: Option<&LoadedDeck>,
    format: &str,
    commander: bool,
) -> Vec<Problem> {
    let shape = if commander {
        Shape::Commander
    } else {
        Shape::Constructed
    };
    // The usual format report already checked the shape of named decks.
    // Freeform and a mismatched format still need the variant's minimum.
    let mut problems = if shape_of(format) == Some(shape) {
        Vec::new()
    } else {
        let main: Vec<_> = deck.main.iter().map(|copy| copy.index).collect();
        let leaders: Vec<_> = deck.commanders.iter().map(|copy| copy.index).collect();
        check(shape, &main, &leaders)
    };
    if !deck.sideboard.is_empty() {
        problems.push(Problem::SideboardTooBig {
            have: count(deck.sideboard.len()),
            limit: 0,
        });
    }
    if commander {
        return problems;
    }
    if let Some(card) = by_name("Erayo, Soratami Ascendant")
        && deck.main.iter().any(|copy| copy.index == card)
    {
        problems.push(Problem::Banned { card: card.get() });
    }
    // Only the basic supertype lets both decks hold a card. One that prints
    // its own number of copies overrides deck construction for one deck of
    // the team and no more (Magic Tournament Rules 8.4), so it overlaps like
    // any other.
    if let Some(other) = teammate {
        let their_cards: BTreeSet<_> = other.main.iter().map(|copy| copy.index).collect();
        if deck.main.iter().any(|copy| {
            their_cards.contains(&copy.index)
                && crate::by_index(copy.index)
                    .is_some_and(|def| !def.faces[0].supertypes.contains(SupertypeSet::BASIC))
        }) {
            problems.push(Problem::TeamOverlap);
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decks::from_lines;

    #[test]
    fn unified_decks_may_share_basics_and_no_other_card() {
        let first = from_lines(
            "A",
            &["59 Forest".into(), "1 Llanowar Elves".into()],
            &[],
            &[],
        )
        .unwrap();
        let second = from_lines("B", &["60 Forest".into()], &[], &[]).unwrap();
        assert!(two_headed_giant(&first, Some(&second), "freeform", false).is_empty());
        assert_eq!(
            two_headed_giant(&first, Some(&first), "standard", false),
            [Problem::TeamOverlap]
        );
        assert!(two_headed_giant(&first, Some(&first), "commander", true).is_empty());
        assert!(two_headed_giant(&first, None, "standard", false).is_empty());
    }

    #[test]
    fn constructed_has_no_sideboard_and_bans_erayo_even_in_freeform() {
        let deck = from_lines(
            "A",
            &["1 Erayo, Soratami Ascendant".into()],
            &["1 Island".into()],
            &[],
        )
        .unwrap();
        assert_eq!(
            two_headed_giant(&deck, None, "freeform", false),
            [
                Problem::TooFew { have: 1, need: 60 },
                Problem::SideboardTooBig { have: 1, limit: 0 },
                Problem::Banned {
                    card: deck.main[0].index.get()
                },
            ]
        );
    }
}
