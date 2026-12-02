//! `crates/cards/sets/2019/src/pwar/ob_nixilis_the_hate_twisted.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ob_nixilis_the_hate_twisted() -> CardIndex {
    card_index("88cd12e5-ca89-4176-96fd-320fe2ccd087")
}

#[test]
fn ob_nixilis_the_hate_twisted_destroys_forces_draws_and_punishes() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[ob_nixilis_the_hate_twisted()])
            .battlefield(1, &[gray_ogre()]),
    );
    let nixilis = on_battlefield(&e, p0, ob_nixilis_the_hate_twisted()).expect("Ob Nixilis");
    let foe_ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    let opp_hand = e.state().zones.list(ZoneLocation::Hand(p1)).len();

    activate(&mut e, p0, ob_nixilis_the_hate_twisted(), 1);
    choose_targets(&mut e, p0, vec![foe_ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, nixilis, CounterKind::Loyalty), 3);
    assert_eq!(
        e.state().object(foe_ogre).expect("dead Ogre").zone,
        Zone::Graveyard
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p1)).len(),
        opp_hand + 2
    );
    assert_eq!(e.state().players[1].life, 18);

    reach_their_main_phase(&mut e, p1);
    assert_eq!(e.state().players[1].life, 17);
}
