//! `crates/cards/sets/2007/src/lrw/faerie_harbinger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn faerie_harbinger() -> CardIndex {
    card_index("a171a01c-43f7-488a-870d-b1a9bcc501d1")
}

fn nightshade_stinger() -> CardIndex {
    card_index("c57edca9-b71e-4ec1-84d5-4b178969ccb7")
}

#[test]
fn faerie_harbinger_flashes_in_and_tutors_faerie_to_top() {
    let (mut e, p0, p1) =
        cr_start(Duel::new(SEED, island()).hand(0, &[faerie_harbinger(), nightshade_stinger()]));
    let faerie = hand_to_library_top(&mut e, p0, nightshade_stinger());
    reach_their_main_phase(&mut e, p1);
    e.apply(p1, PlayerAction::PassPriority).unwrap();

    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, faerie_harbinger());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![faerie]);
    pass_until(&mut e, stack_is_empty);

    let harbinger = on_battlefield(&e, p0, faerie_harbinger()).expect("Harbinger");
    assert!(keywords(&e, harbinger).contains(KeywordSet::FLYING));
    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(p0))
            .last()
            .copied(),
        Some(faerie)
    );
}
