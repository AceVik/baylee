//! `cards/sets/2008/src/ala/master_of_etherium.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn master_of_etherium() -> CardIndex {
    card_index("181e6b3e-c33e-49e7-acb8-67473289a856")
}

#[test]
fn master_of_etherium_scales_with_your_artifacts_and_buffs_other_artifact_creatures() {
    let mut e = lk::game(
        SEED,
        &[master_of_etherium(), index::ORNITHOPTER, sol_ring()],
        &[index::ORNITHOPTER],
        &[naturalize()],
        &[],
    );
    let master = lk::obj(&e, lk::P0, master_of_etherium());
    let my_thopter = lk::obj(&e, lk::P0, index::ORNITHOPTER);
    let ring = lk::obj(&e, lk::P0, sol_ring());
    let their_thopter = lk::obj(&e, lk::P1, index::ORNITHOPTER);

    assert_eq!(pt(&e, master), (3, 3), "3 artifacts you control");
    assert_eq!(
        pt(&e, my_thopter),
        (1, 3),
        "other artifact creature gets +1/+1"
    );
    assert_eq!(
        pt(&e, their_thopter),
        (0, 2),
        "opponent's artifact creature unbuffed"
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut e, lk::P0, naturalize(), &[ring], &[]);
    assert_eq!(
        pt(&e, master),
        (2, 2),
        "shrinks dynamically when artifact leaves"
    );
    assert_eq!(pt(&e, my_thopter), (1, 3));
}
