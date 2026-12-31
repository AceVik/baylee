//! A new pair of entry counters makes a stale doubling trigger observable.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::{generated::index, preset::RULES_REVISION};

#[test]
fn an_attack_cannot_double_the_next_incarnations_counters() {
    let mouser = card_index("94751968-e006-45d0-970b-0ed45d28e6cc");
    for (revision, blink, expected) in [
        (RULES_REVISION, false, 4),
        (RULES_REVISION, true, 2),
        (8, true, 4),
    ] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[mouser, index::CLOUDSHIFT, index::MURDER],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
        lk::cast_at(&mut e, P0, mouser, &[], &[]);
        let robot = lk::obj(&e, P0, mouser);
        assert_eq!(counters_on(&e, robot, CounterKind::P1P1), 2);
        lk::next_main(&mut e, P0);
        assert!(lk::attackers_offered(&mut e).contains(&robot));
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(robot, Defender::Player(P1))],
            },
        )
        .unwrap();
        if blink {
            let trigger = counter_trigger::blink(&mut e, robot, robot);
            assert_eq!(counters_on(&e, robot, CounterKind::P1P1), 2);
            counter_trigger::resolve(&mut e, trigger);
        } else {
            lk::settle(&mut e);
        }
        assert_eq!(counters_on(&e, robot, CounterKind::P1P1), expected);
        lk::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        lk::cast_at(&mut e, P0, index::MURDER, &[robot], &[]);
        assert_eq!(tokens_of(&e, P0).len(), usize::from(expected));
    }
}
