//! Sosuke, Son of Seshiro — {2}{G}{G} — Legendary Creature — Snake Warrior (3/4)
//! "Other Snake creatures you control get +1/+0.
//!  Whenever a Warrior you control deals combat damage to a creature, destroy that
//!  creature at end of combat."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sosuke_son_of_seshiro() -> CardIndex {
    card_index("54856e0f-3264-4f56-a7e0-0160a7b07e3d")
}

fn python() -> CardIndex {
    card_index("d8a0c3ff-7042-4b52-a216-15e170c8094f")
}

fn dancing_scimitar() -> CardIndex {
    card_index("82b13601-d460-45c5-94a1-07e146d463a9")
}

#[test]
fn sosuke_buffs_other_snakes_and_destroys_warrior_combat_victims_at_end_of_combat() {
    let mut e = lk::game(
        49,
        &[sosuke_son_of_seshiro(), python()],
        &[python(), dancing_scimitar()],
        &[],
        &[],
    );
    let sosuke = lk::obj(&e, lk::P0, sosuke_son_of_seshiro());
    let my_snake = lk::obj(&e, lk::P0, python());
    let opp_snake = lk::obj(&e, lk::P1, python());
    let scimitar = lk::obj(&e, lk::P1, dancing_scimitar());

    assert_eq!(pt(&e, sosuke), (3, 4));
    assert_eq!(pt(&e, my_snake), (4, 2));
    assert_eq!(pt(&e, opp_snake), (3, 2));

    let _ = lk::attack(&mut e, &[sosuke]);
    lk::block(&mut e, &[(scimitar, sosuke)]);
    pass_until(&mut e, |e| {
        e.state().turn.step == baylee_engine::turn::Step::CombatDamage
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(on_battlefield(&e, lk::P1, dancing_scimitar()).is_some());
    assert_eq!(lk::damage_on(&e, scimitar), 3);

    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P1, dancing_scimitar()).is_some());
    assert!(on_battlefield(&e, lk::P0, sosuke_son_of_seshiro()).is_some());
}
