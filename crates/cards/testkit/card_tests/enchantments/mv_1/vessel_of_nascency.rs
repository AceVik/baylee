#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::preset::RULES_REVISION;
use legends_kit::{self as lk, P0};

#[test]
fn all_four_cards_can_go_to_the_graveyard() {
    let card = card_index("e33dec01-c114-436a-befc-dab4e806c10b");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        activate(&mut e, P0, card, 0);
        let (_, cards) = lk::card_choice(&mut e);
        assert_eq!(cards.len(), 4);
        let Pending::ChooseCards { min, max, .. } = e.pending() else {
            unreachable!()
        };
        assert_eq!((*min, *max), (u8::from(revision < 9), 1));
        lk::choose(&mut e, &cards[..usize::from(revision < 9)]);
        lk::settle(&mut e);
        assert_eq!(
            cards
                .iter()
                .filter(|&&id| lk::zone_of(&e, id) == Zone::Graveyard)
                .count(),
            if revision >= 9 { 4 } else { 3 }
        );
    }
}
