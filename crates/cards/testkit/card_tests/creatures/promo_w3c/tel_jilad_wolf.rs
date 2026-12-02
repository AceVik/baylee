//! Tel-Jilad Wolf — {2}{G} — Creature — Wolf (2/2)
//! "Whenever this creature becomes blocked by an artifact creature, this creature
//!  gets +3/+3 until end of turn."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn tel_jilad_wolf() -> CardIndex {
    card_index("e1fcab73-8a23-43ae-9d8b-9601ffa8663e")
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

fn ornithopter() -> CardIndex {
    card_index("a3a98bc9-caa0-49b7-951c-fe4e4f54e4ba")
}

#[test]
fn tel_jilad_wolf_gets_plus_3_3_per_blocking_artifact_creature_until_eot() {
    let mut e = lk::game(
        50,
        &[tel_jilad_wolf()],
        &[iron_myr(), ornithopter()],
        &[],
        &[],
    );
    let wolf = lk::obj(&e, lk::P0, tel_jilad_wolf());
    let myr = lk::obj(&e, lk::P1, iron_myr());
    let thopter = lk::obj(&e, lk::P1, ornithopter());

    let _ = lk::attack(&mut e, &[wolf]);
    lk::block(&mut e, &[(myr, wolf), (thopter, wolf)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, wolf), (8, 8));

    through_multiblock_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, tel_jilad_wolf()).is_some());
    assert!(in_graveyard(&e, lk::P1, iron_myr()).is_some());
    assert!(in_graveyard(&e, lk::P1, ornithopter()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, wolf), (2, 2));

    let mut e2 = lk::game(51, &[tel_jilad_wolf()], &[grizzly_bears()], &[], &[]);
    let wolf2 = lk::obj(&e2, lk::P0, tel_jilad_wolf());
    let bears = lk::obj(&e2, lk::P1, grizzly_bears());
    let _ = lk::attack(&mut e2, &[wolf2]);
    lk::block(&mut e2, &[(bears, wolf2)]);
    lk::settle(&mut e2);
    assert_eq!(pt(&e2, wolf2), (2, 2));
}
