//! Nezumi Ronin — {2}{B} — Creature — Rat Samurai (3/1)
//! "Bushido 1"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn nezumi_ronin() -> CardIndex {
    card_index("0f9672ac-f4fc-46e8-9fe5-93b3e66810a4")
}

fn ornithopter() -> CardIndex {
    card_index("a3a98bc9-caa0-49b7-951c-fe4e4f54e4ba")
}

#[test]
fn nezumi_ronin_bushido_1_triggers_once_for_multiple_blockers_and_when_blocking() {
    let mut e = lk::game(
        23,
        &[nezumi_ronin()],
        &[ornithopter(), ornithopter(), llanowar_elves()],
        &[],
        &[],
    );
    let ronin = lk::obj(&e, lk::P0, nezumi_ronin());
    let thopters: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == ornithopter()))
        })
        .collect();
    let lions = lk::obj(&e, lk::P1, llanowar_elves());

    let _ = lk::attack(&mut e, &[ronin]);
    lk::block(&mut e, &[(thopters[0], ronin), (thopters[1], ronin)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, ronin), (4, 2));

    through_multiblock_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, nezumi_ronin()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, ronin), (3, 1));
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[lions]);
    lk::block(&mut e, &[(ronin, lions)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, ronin), (4, 2));
    lk::through_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, nezumi_ronin()).is_some());
    assert!(in_graveyard(&e, lk::P1, llanowar_elves()).is_some());
}
