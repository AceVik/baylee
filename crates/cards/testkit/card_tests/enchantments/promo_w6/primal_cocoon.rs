//! Tests for `Primal Cocoon` (`79f575b3-ebd7-4d6a-acb9-27c16bcc7a39`).
use super::*;

fn primal_cocoon() -> CardIndex {
    card_index("79f575b3-ebd7-4d6a-acb9-27c16bcc7a39")
}

#[test]
fn primal_cocoon_grows_on_upkeep_and_sacrifices_on_attack() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(635, forest())
        .battlefield(0, &[forest(), grizzly_bears()])
        .hand(0, &[primal_cocoon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w6_cast_aura(&mut engine, p0, primal_cocoon(), bears);

    w6_advance_to_turn_main(&mut engine, 3, p0);
    assert_eq!(counters_on(&engine, bears, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, bears), (3, 3));

    attack_with_all(&mut engine, &[bears], p1);
    assert!(in_graveyard(&engine, p0, primal_cocoon()).is_some());
    assert_eq!(pt(&engine, bears), (3, 3));
}

#[test]
fn primal_cocoon_sacrifices_on_block() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(636, forest())
        .battlefield(0, &[forest(), moss_kami()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[primal_cocoon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let kami = on_battlefield(&engine, p0, moss_kami()).unwrap();
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    w6_cast_aura(&mut engine, p0, primal_cocoon(), kami);

    attack_with_all(&mut engine, &[opp_bears], p0);
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(kami, opp_bears)],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, primal_cocoon()).is_some());
}
