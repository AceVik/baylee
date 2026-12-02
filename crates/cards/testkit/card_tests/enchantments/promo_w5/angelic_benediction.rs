//! Tests for `Angelic Benediction` (`6b19377c-f178-49cb-95f8-fd3451acc7cf`).
use super::*;

fn angelic_benediction() -> CardIndex {
    card_index("6b19377c-f178-49cb-95f8-fd3451acc7cf")
}

#[test]
fn angelic_benediction_pumps_and_taps_when_attacking_alone() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(501, plains())
        .battlefield(
            0,
            &[angelic_benediction(), grizzly_bears(), llanowar_elves()],
        )
        .battlefield(1, &[coral_commando()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let blocker = on_battlefield(&engine, p1, coral_commando()).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();

    aim_at(&mut engine, p0, blocker);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert_eq!(pt(&engine, bears), (3, 3));
    assert!(
        engine
            .state()
            .object(blocker)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 17);
}

#[test]
fn angelic_benediction_ignores_multi_creature_attacks() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(502, plains())
        .battlefield(
            0,
            &[angelic_benediction(), grizzly_bears(), llanowar_elves()],
        )
        .battlefield(1, &[coral_commando()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let blocker = on_battlefield(&engine, p1, coral_commando()).unwrap();

    attack_with_all(&mut engine, &[bears, elves], p1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, elves), (1, 1));
    assert!(
        !engine
            .state()
            .object(blocker)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
}
