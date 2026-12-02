//! `crates/cards/sets/2007/src/lrw/hunter_of_eyeblights.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hunter_of_eyeblights() -> CardIndex {
    card_index("34d5f249-df46-49d1-a692-da2348fbc51e")
}

#[test]
fn hunter_of_eyeblights_places_counter_on_foe_and_destroys_with_counter() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(1, &[gray_ogre()])
            .hand(0, &[hunter_of_eyeblights()]),
    );
    let foe_ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, hunter_of_eyeblights());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![foe_ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, foe_ogre, CounterKind::P1P1), 1);

    cross_turn(&mut e, p0, p1);
    float_all_mana(&mut e, p0, 3);
    activate(&mut e, p0, hunter_of_eyeblights(), 1);
    choose_targets(&mut e, p0, vec![foe_ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(foe_ogre).expect("destroyed Ogre").zone,
        Zone::Graveyard
    );
}
