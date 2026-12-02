//! `crates/cards/sets/2007/src/lrw/galepowder_mage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn galepowder_mage() -> CardIndex {
    card_index("b2457982-6c28-47e9-9b32-9db359eb0ac5")
}

#[test]
fn galepowder_mage_blinks_another_creature_until_end_step() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[galepowder_mage()])
            .battlefield(1, &[gray_ogre()]),
    );
    let mage = on_battlefield(&e, p0, galepowder_mage()).expect("Mage");
    let foe_ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(mage, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![foe_ogre], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(foe_ogre).expect("exiled").zone,
        Zone::Exile
    );
    reach_their_main_phase(&mut e, p1);
    let returned = e.state().object(foe_ogre).expect("returned Ogre");
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.controller, p1);
}
