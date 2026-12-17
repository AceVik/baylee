//! `cards/artifacts/equipment/mv_5/hexplate_wallbreaker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn hexplate_wallbreaker() -> CardIndex {
    card_index("f7f78825-10d6-441a-ae26-51b77cc271cd")
}

/// "For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel
/// creature token, then attach this to it.)" and "Equipped creature gets
/// +2/+2."
#[test]
fn hexplate_wallbreaker_enters_wearing_a_new_rebel() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[hexplate_wallbreaker()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, hexplate_wallbreaker());
    lk::settle(&mut e);
    let wallbreaker = lk::obj(&e, lk::P0, hexplate_wallbreaker());
    let rebels = tokens_of(&e, lk::P0);
    assert_eq!(rebels.len(), 1, "one Rebel");
    let rebel = rebels[0];
    assert!(
        e.state()
            .object(rebel)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::REBEL)
    );
    assert_eq!(
        e.state().object(wallbreaker).and_then(|o| o.attached_to),
        Some(rebel),
        "attached to the Rebel"
    );
    assert_eq!(pt(&e, rebel), (4, 4), "2/2 and +2/+2");
    assert_eq!(pt(&e, bears), (2, 2));
}

/// "Whenever equipped creature attacks, if it's the first combat phase of
/// the turn, untap each attacking creature. After this phase, there is an
/// additional combat phase." "Equip {3}{R}"
#[test]
fn hexplate_wallbreaker_untaps_every_attacker_of_the_first_combat_and_adds_one() {
    let mut e = lk::game(
        SEED,
        &[
            hexplate_wallbreaker(),
            index::GRIZZLY_BEARS,
            index::SAVANNAH_LIONS,
            index::HILL_GIANT,
        ],
        &[index::GOBLIN_PIKER],
        &[],
        &[],
    );
    let wallbreaker = lk::obj(&e, lk::P0, hexplate_wallbreaker());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
    let theirs = lk::obj(&e, lk::P1, index::GOBLIN_PIKER);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 3)],
    );
    lk::use_ability(&mut e, lk::P0, hexplate_wallbreaker(), 1, &[bears], &[]);
    assert_eq!(
        e.state().object(wallbreaker).and_then(|o| o.attached_to),
        Some(bears)
    );
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "Equip {{3}}{{R}}");
    assert_eq!(pt(&e, bears), (4, 4));
    e.dev_state_mut(lk::P0).unwrap().set_tapped(giant, true);
    e.dev_state_mut(lk::P0).unwrap().set_tapped(theirs, true);
    e.refresh_offer();

    lk::attack(&mut e, &[bears, lions]);
    assert!(
        !lk::tapped(&e, bears) && !lk::tapped(&e, lions),
        "each attacking creature untaps"
    );
    assert!(lk::tapped(&e, giant), "not one that is not attacking");
    assert!(lk::tapped(&e, theirs));
    lk::block(&mut e, &[]);

    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&bears) && able.contains(&lions));
    lk::declare(&mut e, &[bears, lions]);
    assert!(
        lk::tapped(&e, bears) && lk::tapped(&e, lions),
        "the second combat is not the first"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(e.state().per_turn.combat_phases.begun, 2, "one more combat");
    assert_eq!(lk::life(&e, lk::P1), 20 - 2 * (4 + 2));

    // The next turn, the Lions attack without the Equipment's creature.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    lk::declare(&mut e, &[lions]);
    assert!(
        lk::tapped(&e, lions),
        "only the equipped creature's attack triggers"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(e.state().per_turn.combat_phases.begun, 1);
}
