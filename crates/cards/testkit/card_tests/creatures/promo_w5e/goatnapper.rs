//! `crates/cards/sets/2007/src/lrw/goatnapper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn goatnapper() -> CardIndex {
    card_index("6875839a-9815-4ed2-adcf-b4d097c9bafd")
}

#[test]
fn goatnapper_untaps_steals_and_grants_haste_to_target_goat() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(1, &[wild_colos()])
            .hand(0, &[goatnapper()]),
    );
    let goat = on_battlefield(&e, p1, wild_colos()).expect("opp Goat");
    e.dev_state_mut(p1).unwrap().set_tapped(goat, true);
    e.refresh_offer();
    assert!(is_tapped(&e, goat));

    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, goatnapper());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![goat], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert!(!is_tapped(&e, goat));
    assert_eq!(e.state().object(goat).expect("stolen Goat").controller, p0);
    assert!(keywords(&e, goat).contains(KeywordSet::HASTE));

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(goat, Defender::Player(p1))],
        },
    )
    .unwrap();
    finish_combat(&mut e);
    assert_eq!(e.state().players[1].life, 18);

    cross_turn(&mut e, p0, p1);
    assert_eq!(
        e.state().object(goat).expect("returned Goat").controller,
        p1
    );
}
