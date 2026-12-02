//! Rag Dealer — {B} — Creature — Human Rogue (1/1)
//! "{2}{B}, {T}: Exile up to three target cards from a single graveyard."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn rag_dealer() -> CardIndex {
    card_index("493acba2-92b0-43a4-9f4b-d49a91ca77f5")
}

#[test]
fn rag_dealer_exiles_up_to_three_cards_from_a_single_graveyard_only() {
    let mut e = lk::game(
        34,
        &[rag_dealer()],
        &[],
        &[plains()],
        &[island(), swamp(), forest(), grizzly_bears()],
    );
    _ = hand_to_graveyard(&mut e, lk::P0, plains());
    let p1_isl = hand_to_graveyard(&mut e, lk::P1, island());
    let p1_swp = hand_to_graveyard(&mut e, lk::P1, swamp());
    let p1_fst = hand_to_graveyard(&mut e, lk::P1, forest());
    _ = hand_to_graveyard(&mut e, lk::P1, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, lk::P0, rag_dealer(), 0);
    e.apply(lk::P0, PlayerAction::ChoosePlayer(lk::P1)).unwrap();
    lk::aim(&mut e, &[p1_isl, p1_swp, p1_fst], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, p1_isl), Zone::Exile);
    assert_eq!(lk::zone_of(&e, p1_swp), Zone::Exile);
    assert_eq!(lk::zone_of(&e, p1_fst), Zone::Exile);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert!(in_graveyard(&e, lk::P0, plains()).is_some());

    let mut e2 = lk::game(35, &[rag_dealer()], &[], &[plains()], &[island()]);
    let e2_p0 = hand_to_graveyard(&mut e2, lk::P0, plains());
    let e2_p1 = hand_to_graveyard(&mut e2, lk::P1, island());
    lk::float(
        &mut e2,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e2, lk::P0, rag_dealer(), 0);
    e2.apply(lk::P0, PlayerAction::ChoosePlayer(lk::P1))
        .unwrap();
    let Pending::ChooseTargets { options, .. } = e2.pending().clone() else {
        panic!("expected graveyard card targets, got {:?}", e2.pending());
    };
    assert!(options.contains(&e2_p1));
    assert!(
        !options.contains(&e2_p0),
        "cannot mix cards from different graveyards"
    );
    assert!(
        e2.apply(
            lk::P0,
            PlayerAction::ChooseTargets {
                objects: vec![e2_p0, e2_p1],
                players: vec![],
            },
        )
        .is_err()
    );
}
