//! `crates/cards/sets/2007/src/lrw/incandescent_soulstoke.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn incandescent_soulstoke() -> CardIndex {
    card_index("934bd9f9-937b-4c6b-a849-012ae6bd3321")
}

#[test]
fn incandescent_soulstoke_lords_and_sneaks_elemental_until_end_step() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[incandescent_soulstoke(), air_elemental()])
            .hand(0, &[earth_elemental()]),
    );
    let air = on_battlefield(&e, p0, air_elemental()).expect("Air Elemental");
    let hand_elem = in_hand(&e, p0, earth_elemental()).expect("Earth Elemental");
    assert_eq!(pt(&e, air), (5, 5));

    float_all_mana(&mut e, p0, 2);
    activate(&mut e, p0, incandescent_soulstoke(), 1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![hand_elem]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(hand_elem).expect("sneaked").zone,
        Zone::Battlefield
    );
    assert_eq!(pt(&e, hand_elem), (5, 6));
    assert!(keywords(&e, hand_elem).contains(KeywordSet::HASTE));

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(hand_elem, Defender::Player(p1))],
        },
    )
    .unwrap();
    finish_combat(&mut e);
    assert_eq!(e.state().players[1].life, 15);

    reach_their_main_phase(&mut e, p1);
    assert_eq!(
        e.state().object(hand_elem).expect("sacrificed").zone,
        Zone::Graveyard
    );
}
