//! `cards/artifacts/.../sword_of_the_animist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sword_of_the_animist() -> CardIndex {
    card_index("d79cbc61-6c15-48ea-bbba-3cffb819ccba")
}

/// Gives `+1/+1`, and whenever equipped creature attacks you may search your
/// library for a basic land card and put it onto the battlefield tapped.
#[test]
fn sword_of_the_animist_pumps_and_ramps_tapped_basic_land_on_attack() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[sword_of_the_animist(), gray_ogre(), plains(), plains()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let lands_before = lands_of(&engine, p0).len();
    let lib_before = library_size(&engine, p0);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, sword_of_the_animist(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, ogre), (3, 3));

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(ogre, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected basic land search choices");
    };
    let fetched = options[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![fetched],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert_eq!(lands_of(&engine, p0).len(), lands_before + 1);
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(
        engine.state().object(fetched).unwrap().zone,
        Zone::Battlefield
    );
    assert!(is_tapped(&engine, fetched));

    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(engine.state().players[1].life, 17);
}
