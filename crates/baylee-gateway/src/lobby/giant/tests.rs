//! The short way to compare two partners' decks says what the rule says.

use super::*;
use baylee_cards::decks::from_lines;

#[test]
fn two_decks_overlap_exactly_where_the_team_rule_says_so() {
    let decks: Vec<_> = [
        &["60 Forest"][..],
        &["59 Forest", "1 Llanowar Elves"],
        &["58 Island", "2 Llanowar Elves"],
        &["58 Island", "1 Sol Ring", "1 Mind Stone"],
        &["57 Swamp", "1 Mind Stone", "2 Erayo, Soratami Ascendant"],
        &["10 Forest", "10 Island"],
    ]
    .into_iter()
    .map(|rows| {
        let rows: Vec<String> = rows.iter().map(|&row| row.into()).collect();
        from_lines("deck", &rows, &[], &[]).unwrap()
    })
    .collect();
    let mut overlaps = 0;
    for deck in &decks {
        for mate in &decks {
            let short = Unified::of(deck).overlaps(&Unified::of(mate));
            let mut whole = two_headed_giant(deck, None, "standard", false);
            if short {
                overlaps += 1;
                whole.push(Problem::TeamOverlap);
            }
            assert_eq!(
                whole,
                two_headed_giant(deck, Some(mate), "standard", false),
                "{:?} beside {:?}",
                deck.main.last(),
                mate.main.last()
            );
        }
    }
    // Each of the four with a card of its own beside itself, and two pairs.
    assert_eq!(overlaps, 4 + 4);
}
