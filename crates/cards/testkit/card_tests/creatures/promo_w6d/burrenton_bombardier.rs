//! Behavioral tests for Burrenton Bombardier.

#[allow(clippy::wildcard_imports)]
use super::*;

fn burrenton_bombardier() -> CardIndex {
    card_index("13ec2390-e08a-4645-99e9-bac7e41917bb")
}

#[test]
fn burrenton_bombardier_flies_and_reinforces_two_counters() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[burrenton_bombardier(), plains(), forest(), forest()])
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[burrenton_bombardier()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bombardier = on_battlefield(&engine, p0, burrenton_bombardier()).expect("bombardier");
    assert_eq!(pt(&engine, bombardier), (2, 2));
    assert!(keywords(&engine, bombardier).contains(KeywordSet::FLYING));

    // Reinforce 2—{2}{W} from hand puts two +1/+1 counters on the battlefield Bombardier.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, burrenton_bombardier(), 0);
    aim_at(&mut engine, p0, bombardier);
    assert!(in_graveyard(&engine, p0, burrenton_bombardier()).is_some());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, bombardier, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, bombardier), (4, 4));

    // Ground Elf cannot block the flying Bombardier.
    let blockers = attack_and_collect_blocks(&mut engine, bombardier, p1);
    assert!(blockers.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 16);
}
