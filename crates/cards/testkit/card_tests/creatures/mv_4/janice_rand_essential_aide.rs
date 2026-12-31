//! The land instruction still runs when the commander has gone (CR 609.3).

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::{generated::index, preset::RULES_REVISION};

#[test]
fn both_entry_and_attack_keep_the_land_but_lose_the_old_counter() {
    let janice = card_index("2130193c-3518-4a7d-9cb3-ea65aec845b4");
    for (revision, expected) in [(RULES_REVISION, 1), (8, 2)] {
        for attack in [false, true] {
            let mut e = Duel::new(SEED, forest())
                .commander(0, &[index::ISAMARU_HOUND_OF_KONDA])
                .battlefield(0, &[janice])
                .hand(0, &[index::CLOUDSHIFT])
                .house_rules(HouseRules {
                    rules_revision: revision,
                    ..HouseRules::default()
                })
                .start();
            keep_mulligans(&mut e);
            reach_main_phase(&mut e, P0);
            let source = lk::obj(&e, P0, janice);
            let dog = e.state().zones.list(ZoneLocation::Command(P0))[0];
            lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
            counter_trigger::enter(&mut e, dog);
            if attack {
                lk::settle(&mut e);
                lk::next_main(&mut e, P0);
                assert!(lk::attackers_offered(&mut e).contains(&dog));
                e.apply(
                    P0,
                    PlayerAction::DeclareAttackers {
                        attackers: vec![(dog, Defender::Player(P1))],
                    },
                )
                .unwrap();
            }
            let trigger = counter_trigger::blink(&mut e, source, dog);
            assert_eq!(counters_on(&e, dog, CounterKind::P1P1), 1);
            counter_trigger::resolve(&mut e, trigger);
            assert_eq!(counters_on(&e, dog, CounterKind::P1P1), expected);
            let fresh_lands = e
                .state()
                .battlefield_seen()
                .filter(|&id| {
                    is_tapped(&e, id)
                        && e.state()
                            .object(id)
                            .unwrap()
                            .characteristics()
                            .types
                            .contains(TypeSet::LAND)
                })
                .count();
            assert_eq!(fresh_lands, 2, "one tapped Forest per trigger");
        }
    }
}
