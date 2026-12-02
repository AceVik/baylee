//! Mephitic Ooze — {4}{B} — Creature — Ooze (0/5)
//! "This creature gets +1/+0 for each artifact you control.
//!  Whenever this creature deals combat damage to a creature, destroy that creature.
//!  The creature can't be regenerated."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn mephitic_ooze() -> CardIndex {
    card_index("230e0bf3-3f17-4968-8723-3fb6a0909816")
}

fn welding_jar() -> CardIndex {
    card_index("e4a6c421-bef1-4360-a2dc-ae9c61d86b2f")
}

fn dancing_scimitar() -> CardIndex {
    card_index("82b13601-d460-45c5-94a1-07e146d463a9")
}

#[test]
fn mephitic_ooze_with_zero_artifacts_deals_no_damage_and_does_not_destroy() {
    let mut e = lk::game(
        16,
        &[mephitic_ooze()],
        &[grizzly_bears(), welding_jar()],
        &[],
        &[],
    );
    let ooze = lk::obj(&e, lk::P0, mephitic_ooze());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, ooze), (0, 5));

    let _ = lk::attack(&mut e, &[ooze]);
    lk::block(&mut e, &[(bears, ooze)]);
    lk::through_combat(&mut e);

    assert!(on_battlefield(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::damage_on(&e, bears), 0);
}

#[test]
fn mephitic_ooze_counts_only_your_artifacts_and_destroys_without_regeneration() {
    let mut e = lk::game(
        17,
        &[mephitic_ooze(), sol_ring(), welding_jar()],
        &[dancing_scimitar(), welding_jar()],
        &[],
        &[],
    );
    let ooze = lk::obj(&e, lk::P0, mephitic_ooze());
    let scimitar = lk::obj(&e, lk::P1, dancing_scimitar());
    assert_eq!(pt(&e, ooze), (2, 5));

    let _ = lk::attack(&mut e, &[ooze]);
    lk::block(&mut e, &[(scimitar, ooze)]);

    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1),
    );
    lk::use_ability(&mut e, lk::P1, welding_jar(), 0, &[scimitar], &[]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, dancing_scimitar()).is_some());
    assert!(on_battlefield(&e, lk::P0, mephitic_ooze()).is_some());
}
