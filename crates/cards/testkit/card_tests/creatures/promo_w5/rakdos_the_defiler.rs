//! `dis/rakdos_the_defiler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn rakdos_the_defiler() -> CardIndex {
    card_index("789bf406-38f0-4888-b2ff-c4a95ac79283")
}

/// Attacking sacrifices half your non-Demon permanents rounded up; dealing combat
/// damage makes that player sacrifice half their non-Demon permanents rounded up.
#[test]
fn rakdos_the_defiler_sacrifices_half_non_demons_on_attack_and_damage() {
    let mut e = lk::game(
        SEED,
        &[rakdos_the_defiler(), forest(), plains(), island()],
        &[index::RAKSHASA_DEATHDEALER, forest(), plains(), mountain()],
        &[],
        &[],
    );
    let rakdos = lk::obj(&e, lk::P0, rakdos_the_defiler());
    let rakshasa = lk::obj(&e, lk::P1, index::RAKSHASA_DEATHDEALER);

    // Declare Rakdos attacking; attack trigger forces P0 to sacrifice 2 of 3 non-Demons (keep 1).
    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(rakdos, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == lk::P0),
    );
    let Pending::ChooseCards { options, min, .. } = e.pending().clone() else {
        panic!("expected P0 keep choice");
    };
    assert_eq!(min, 1, "ceil(3/2) = 2 sacrificed, so 1 non-Demon kept");
    assert!(!options.contains(&rakdos), "Demons are excluded");
    let kept_p0 = options[0];
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![kept_p0],
        },
    )
    .unwrap();

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert_eq!(lk::zone_of(&e, rakdos), Zone::Battlefield);
    assert_eq!(lk::zone_of(&e, kept_p0), Zone::Battlefield);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        2
    );

    // Unblocked 7 combat damage forces P1 to sacrifice 2 of 3 non-Demons (keep 1).
    lk::block(&mut e, &[]);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == lk::P1),
    );
    let Pending::ChooseCards { options, min, .. } = e.pending().clone() else {
        panic!("expected P1 keep choice");
    };
    assert_eq!(min, 1);
    assert!(!options.contains(&rakshasa), "opponent's Demon is excluded");
    let kept_p1 = options[0];
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![kept_p1],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 13);
    assert_eq!(lk::zone_of(&e, rakshasa), Zone::Battlefield);
    assert_eq!(lk::zone_of(&e, kept_p1), Zone::Battlefield);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P1)).len(),
        2
    );
}
