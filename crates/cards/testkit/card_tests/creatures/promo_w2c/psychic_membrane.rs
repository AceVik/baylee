//! `cards/creatures/mrd/psychic_membrane.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn psychic_membrane() -> CardIndex {
    card_index("5a2deb96-01f4-48d5-bec8-44e4f141f551")
}

/// Psychic Membrane ({2}{U} 0/3 Wall):
/// "Defender"
/// "Whenever this creature blocks, you may draw a card."
#[test]
fn psychic_membrane_has_defender_and_may_draw_when_blocking() {
    let mut e = lk::game(
        SEED,
        &[psychic_membrane()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let membrane = lk::obj(&e, lk::P0, psychic_membrane());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, membrane), (0, 3));
    assert!(keywords(&e, membrane).contains(KeywordSet::DEFENDER));
    assert!(!lk::attackers_offered(&mut e).contains(&membrane));
    e.apply(lk::P0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    lk::through_combat(&mut e);

    reach_their_main_phase(&mut e, lk::P1);
    let hand_before = e.state().zones.list(ZoneLocation::Hand(lk::P0)).len();
    let _ = lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[(membrane, bears)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        hand_before + 1
    );
    assert_eq!(lk::zone_of(&e, membrane), Zone::Battlefield);

    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    let hand_before_decline = e.state().zones.list(ZoneLocation::Hand(lk::P0)).len();
    let _ = lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[(membrane, bears)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::through_combat(&mut e);

    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        hand_before_decline
    );
}
