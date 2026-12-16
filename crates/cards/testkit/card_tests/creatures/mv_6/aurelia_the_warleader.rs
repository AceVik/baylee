//! `cards/creatures/mv_6/aurelia_the_warleader.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn aurelia() -> CardIndex {
    card_index("0f5a3a09-2f07-4774-9e0f-e99d9a444166")
}

/// "Whenever Aurelia attacks for the first time each turn, untap all
/// creatures you control. After this phase, there is an additional combat
/// phase." Played over two combats and into the next turn.
#[test]
fn aurelia_untaps_your_creatures_and_adds_a_combat_on_her_first_attack_each_turn() {
    let mut e = lk::game(
        SEED,
        &[aurelia(), index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::GOBLIN_PIKER],
        &[],
        &[],
    );
    let angel = lk::obj(&e, lk::P0, aurelia());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let theirs = lk::obj(&e, lk::P1, index::GOBLIN_PIKER);
    // Their creature is tapped: "creatures you control" leaves it so.
    e.dev_state_mut(lk::P0).unwrap().set_tapped(theirs, true);
    e.refresh_offer();

    lk::attack(&mut e, &[angel, bears]);
    assert!(!lk::tapped(&e, angel), "vigilance");
    assert!(!lk::tapped(&e, bears), "the attacking Bears untap");
    assert!(!lk::tapped(&e, lions), "the Lions never tapped");
    assert!(
        lk::tapped(&e, theirs),
        "an opponent's creature stays tapped"
    );
    lk::block(&mut e, &[]);

    // The additional combat phase: everything of ours may attack again.
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&angel) && able.contains(&bears) && able.contains(&lions));
    lk::declare(&mut e, &[angel, bears]);
    assert!(
        lk::tapped(&e, bears),
        "her second attack this turn untaps nothing"
    );
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(
        e.state().per_turn.combat_phases.begun,
        2,
        "one more combat, not two"
    );

    // Her next turn: the first attack of that turn triggers again.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    lk::declare(&mut e, &[angel, bears]);
    assert!(!lk::tapped(&e, bears), "a new turn, a new first attack");
}
