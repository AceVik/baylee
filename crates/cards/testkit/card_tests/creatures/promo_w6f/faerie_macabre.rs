//! `cards/creatures/promo_w6f/faerie_macabre.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn faerie_macabre() -> CardIndex {
    card_index("c7d8beb6-472c-4758-9876-e8cbf98f4f72")
}

/// Faerie Macabre ({1}{B}{B} 2/2 Faerie Rogue):
/// "Flying"
/// "Discard this card: Exile up to two target cards from graveyards."
#[test]
fn faerie_macabre_discards_from_hand_to_exile_two_graveyard_cards_or_casts_as_flyer() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[faerie_macabre(), grizzly_bears()],
        &[air_elemental()],
    );
    let macabre_card = in_hand(&e, lk::P0, faerie_macabre()).unwrap();
    let my_gy = hand_to_graveyard(&mut e, lk::P0, grizzly_bears());
    let opp_gy = hand_to_graveyard(&mut e, lk::P1, air_elemental());

    // Activate from hand, targeting one card in each graveyard.
    assert!(lk::offered(&e, faerie_macabre(), lk::P0, 0));
    activate(&mut e, lk::P0, faerie_macabre(), 0);
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending().clone()
    else {
        panic!("expected graveyard target choice, got {:?}", e.pending());
    };
    assert_eq!((min, max), (0, 2));
    assert!(options.contains(&my_gy));
    assert!(options.contains(&opp_gy));
    assert!(
        !options.contains(&macabre_card),
        "targets are chosen before discarding Faerie Macabre"
    );
    lk::aim(&mut e, &[my_gy, opp_gy], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, macabre_card), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, my_gy), Zone::Exile);
    assert_eq!(lk::zone_of(&e, opp_gy), Zone::Exile);

    // It can also be cast normally as a 2/2 flying creature.
    let mut e2 = lk::game(SEED, &[], &[], &[faerie_macabre()], &[]);
    lk::float(
        &mut e2,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Black, 2)],
    );
    cast_with_floating(&mut e2, lk::P0, faerie_macabre());
    lk::settle(&mut e2);
    let body = lk::obj(&e2, lk::P0, faerie_macabre());
    assert_eq!(pt(&e2, body), (2, 2));
    assert!(keywords(&e2, body).contains(KeywordSet::FLYING));
}
