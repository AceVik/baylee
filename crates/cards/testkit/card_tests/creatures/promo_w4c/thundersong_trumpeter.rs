//! Thundersong Trumpeter — {R}{W} — Creature — Human Soldier (2/1)
//! "{T}: Target creature can't attack or block this turn."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn thundersong_trumpeter() -> CardIndex {
    card_index("6ad87598-5b57-496c-96ec-c04fe0616b6b")
}

#[test]
fn thundersong_trumpeter_prevents_target_creature_from_attacking_or_blocking_this_turn() {
    let mut e = lk::game(
        47,
        &[thundersong_trumpeter(), savannah_lions()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let lions = lk::obj(&e, lk::P0, savannah_lions());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::use_ability(&mut e, lk::P0, thundersong_trumpeter(), 0, &[bears], &[]);
    let blocks = lk::attack(&mut e, &[lions]);
    assert!(!lk::may_block(&blocks, bears, lions));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    reach_their_main_phase(&mut e, lk::P1);
    let can_attack = lk::attackers_offered(&mut e);
    assert!(can_attack.contains(&bears));
    e.apply(lk::P1, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    lk::through_combat(&mut e);

    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P1
            && e.state().turn.step == baylee_engine::turn::Step::BeginCombat
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    lk::use_ability(&mut e, lk::P0, thundersong_trumpeter(), 0, &[bears], &[]);
    let after_pacify = lk::attackers_offered(&mut e);
    assert!(!after_pacify.contains(&bears));
    e.apply(lk::P1, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    lk::through_combat(&mut e);
}
