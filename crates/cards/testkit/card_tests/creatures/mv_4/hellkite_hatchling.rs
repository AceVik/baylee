//! Hellkite Hatchling: it flies and tramples only if it devoured a creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("17b1094f-be67-465c-a91e-4010113bb352")
}

/// "Devour 1. This creature has flying and trample if it devoured a creature."
#[test]
fn it_flies_only_after_a_meal() {
    let bears = index::GRIZZLY_BEARS;
    for fed in [true, false] {
        let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
        let meal = kit::obj(&e, P0, bears);
        kit::float(&mut e, P0, &[(ManaColor::Red, 2), (ManaColor::Green, 2)]);
        cast_with_floating(&mut e, P0, card());
        assert_eq!(kit::card_choice(&mut e), (P0, vec![meal]));
        let eaten = if fed { vec![meal] } else { vec![] };
        kit::choose(&mut e, &eaten);
        kit::settle(&mut e);
        let hatchling = kit::obj(&e, P0, card());
        assert_eq!(pt(&e, hatchling), if fed { (3, 3) } else { (2, 2) });
        let has = keywords(&e, hatchling);
        assert_eq!(has.contains(KeywordSet::FLYING), fed);
        assert_eq!(has.contains(KeywordSet::TRAMPLE), fed);
    }
}
