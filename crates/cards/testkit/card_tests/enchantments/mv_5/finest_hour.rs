//! `cards/enchantments/mv_5/finest_hour.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn finest_hour() -> CardIndex {
    card_index("05678253-a40f-4c11-8ac4-335b3a02532e")
}

/// "Exalted" and "Whenever a creature you control attacks alone, if it's
/// the first combat phase of the turn, untap that creature. After this
/// phase, there is an additional combat phase." Played over two combats and
/// into a turn where two creatures attack.
#[test]
fn finest_hour_untaps_a_lone_attacker_and_adds_one_combat_from_the_first() {
    let mut e = lk::game(
        SEED,
        &[finest_hour(), index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::GOBLIN_PIKER],
        &[],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let theirs = lk::obj(&e, lk::P1, index::GOBLIN_PIKER);
    // Tapped before combat: "that creature" untaps the attacker alone.
    e.dev_state_mut(lk::P0).unwrap().set_tapped(lions, true);
    e.dev_state_mut(lk::P0).unwrap().set_tapped(theirs, true);
    e.refresh_offer();

    lk::attack(&mut e, &[bears]);
    assert!(!lk::tapped(&e, bears), "the lone attacker is untapped");
    assert!(lk::tapped(&e, lions), "our other creature is not");
    assert!(lk::tapped(&e, theirs), "nor theirs");
    assert_eq!(pt(&e, bears), (3, 3), "exalted");
    lk::block(&mut e, &[]);

    // The additional combat: alone again, exalted again, but no untap and
    // no third combat.
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&bears), "the untapped Bears attack again");
    lk::declare(&mut e, &[bears]);
    assert_eq!(pt(&e, bears), (4, 4), "exalted triggers in every combat");
    assert!(
        lk::tapped(&e, bears),
        "the second combat is not the first: no untap"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(e.state().per_turn.combat_phases.begun, 2, "one more combat");
    assert_eq!(lk::life(&e, lk::P1), 20 - 3 - 4);

    // The next turn, two attackers: nobody attacks alone.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    lk::declare(&mut e, &[bears, lions]);
    assert!(lk::tapped(&e, bears) && lk::tapped(&e, lions), "no untap");
    assert_eq!(pt(&e, bears), (2, 2), "no exalted");
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(e.state().per_turn.combat_phases.begun, 1, "no extra combat");
}
