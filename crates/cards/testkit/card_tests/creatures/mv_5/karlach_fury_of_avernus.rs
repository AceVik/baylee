//! `cards/creatures/mv_5/karlach_fury_of_avernus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn karlach() -> CardIndex {
    card_index("037355be-71e7-4866-80a6-80352c304970")
}

/// "Whenever you attack, if it's the first combat phase of the turn, untap
/// all attacking creatures. They gain first strike until end of turn. After
/// this phase, there is an additional combat phase." Karlach herself stays
/// home the first time: "you attack" is any attack of ours.
#[test]
fn karlach_untaps_and_arms_the_attackers_of_your_first_combat_and_adds_one() {
    let mut e = lk::game(
        SEED,
        &[karlach(), index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::GOBLIN_PIKER],
        &[],
        &[],
    );
    let karlach_id = lk::obj(&e, lk::P0, karlach());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let theirs = lk::obj(&e, lk::P1, index::GOBLIN_PIKER);
    // Tapped and not attacking: "attacking creatures" leaves them so.
    e.dev_state_mut(lk::P0).unwrap().set_tapped(lions, true);
    e.dev_state_mut(lk::P0).unwrap().set_tapped(theirs, true);
    e.refresh_offer();

    lk::attack(&mut e, &[bears]);
    assert!(!lk::tapped(&e, bears), "the attacker untaps");
    assert!(keywords(&e, bears).contains(KeywordSet::FIRST_STRIKE));
    assert!(
        lk::tapped(&e, lions),
        "a creature that is not attacking stays tapped"
    );
    assert!(lk::tapped(&e, theirs));
    assert!(
        !keywords(&e, karlach_id).contains(KeywordSet::FIRST_STRIKE),
        "Karlach did not attack"
    );
    lk::block(&mut e, &[]);

    // The additional combat: no untap, no first strike for a new attacker,
    // no third combat.
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&bears) && able.contains(&karlach_id));
    lk::declare(&mut e, &[bears, karlach_id]);
    assert!(lk::tapped(&e, bears) && lk::tapped(&e, karlach_id));
    assert!(!keywords(&e, karlach_id).contains(KeywordSet::FIRST_STRIKE));
    assert!(
        keywords(&e, bears).contains(KeywordSet::FIRST_STRIKE),
        "until end of turn"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(e.state().per_turn.combat_phases.begun, 2, "one more combat");
    assert_eq!(lk::life(&e, lk::P1), 20 - 2 - 2 - 5);
    assert!(keywords(&e, bears).contains(KeywordSet::FIRST_STRIKE));

    // Their turn: their attack is not ours.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == lk::P1),
    );
    lk::declare(&mut e, &[theirs]);
    assert!(lk::tapped(&e, theirs), "their attacker is not untapped");
    assert!(!keywords(&e, theirs).contains(KeywordSet::FIRST_STRIKE));
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(e.state().per_turn.combat_phases.begun, 1, "no extra combat");

    // Our next turn: the first strike is gone, and Karlach attacking
    // alone triggers her.
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert!(!keywords(&e, bears).contains(KeywordSet::FIRST_STRIKE));
    lk::declare(&mut e, &[karlach_id]);
    assert!(
        !lk::tapped(&e, karlach_id),
        "a new turn, a new first combat"
    );
    assert!(keywords(&e, karlach_id).contains(KeywordSet::FIRST_STRIKE));
}
