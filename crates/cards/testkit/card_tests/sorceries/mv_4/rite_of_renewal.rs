//! Rite of Renewal: cards back to your hand, and another graveyard's cards
//! into its owner's library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("6512ddb8-0868-4d32-ab32-8a5250fc571b")
}

fn offered(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a target choice was expected, got {:?}", e.pending());
    };
    options.clone()
}

/// "Return up to two target permanent cards from your graveyard to your hand.
/// Target player shuffles up to four target cards from their graveyard into
/// their library. Exile Rite of Renewal."
#[test]
fn it_reads_two_graveyards() {
    let (bears, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bears, bolt], &[bolt, bears]);
    let rite = in_hand(&e, P0, card()).unwrap();
    let mine = kit::into_graveyard(&mut e, P0, bears);
    let my_bolt = kit::into_graveyard(&mut e, P0, bolt);
    let theirs = [
        kit::into_graveyard(&mut e, P1, bolt),
        kit::into_graveyard(&mut e, P1, bears),
    ];
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[], &[P1]);
    let cards = offered(&e);
    assert!(theirs.iter().all(|c| cards.contains(c)));
    assert!(!cards.contains(&mine), "their graveyard, not yours");
    kit::aim(&mut e, &theirs, &[]);
    let cards = offered(&e);
    assert!(!cards.contains(&my_bolt), "an instant is no permanent card");
    kit::aim(&mut e, &[mine], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, mine), Zone::Hand);
    assert_eq!(kit::zone_of(&e, my_bolt), Zone::Graveyard);
    for id in theirs {
        assert_eq!(kit::zone_of(&e, id), Zone::Library);
    }
    assert_eq!(kit::zone_of(&e, rite), Zone::Exile);
}
