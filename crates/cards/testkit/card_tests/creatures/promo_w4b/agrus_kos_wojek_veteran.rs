//! `crates/cards/sets/2005/src/rav/agrus_kos_wojek_veteran.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn agrus_kos_wojek_veteran() -> CardIndex {
    card_index("e758aecd-6ce1-42f6-9716-32871e3bfa41")
}

/// Agrus Kos, Wojek Veteran ({3}{R}{W} 3/3 Legendary Human Soldier):
/// "Whenever Agrus Kos attacks, attacking red creatures get +2/+0 and
/// attacking white creatures get +0/+2 until end of turn."
#[test]
fn agrus_kos_pumps_attacking_red_and_white_creatures_only() {
    let mut e = lk::game(
        SEED,
        &[
            agrus_kos_wojek_veteran(),
            index::HILL_GIANT,
            index::SAVANNAH_LIONS,
            index::GRIZZLY_BEARS,
            index::GRAY_OGRE,
        ],
        &[],
        &[],
        &[],
    );
    let agrus = lk::obj(&e, lk::P0, agrus_kos_wojek_veteran());
    let giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let stayed_home = lk::obj(&e, lk::P0, index::GRAY_OGRE);

    // Attack with Agrus Kos (R/W), Hill Giant (R), Savannah Lions (W), Bears (G); keep Ogre home.
    lk::attack(&mut e, &[agrus, giant, lions, bears]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(pt(&e, agrus), (5, 5), "R/W gets +2/+0 and +0/+2");
    assert_eq!(pt(&e, giant), (5, 3), "red attacker gets +2/+0");
    assert_eq!(pt(&e, lions), (2, 3), "white attacker gets +0/+2");
    assert_eq!(pt(&e, bears), (2, 2), "green attacker gets no bonus");
    assert_eq!(
        pt(&e, stayed_home),
        (2, 2),
        "non-attacking red gets no bonus"
    );
    assert_eq!(lk::life(&e, lk::P1), 6, "5 + 5 + 2 + 2 = 14 combat damage");

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, agrus), (3, 3));
    assert_eq!(pt(&e, giant), (3, 3));
    assert_eq!(pt(&e, lions), (2, 1));
}
