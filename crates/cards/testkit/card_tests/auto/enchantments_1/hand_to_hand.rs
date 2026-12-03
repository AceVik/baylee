use super::*;
use baylee_card_testkit::card_tests::{instants::pass_until_priority, legends_kit as lk};
use baylee_core::generated::index;
use baylee_engine::turn::Step;

#[test]
fn hand_to_hand_disallows_nonmana_activations_from_every_zone_during_combat() {
    let hand_to_hand = card_index("bf45f579-539c-4ffe-89df-4896a394158f");
    let hand = [
        index::GIANT_GROWTH,
        index::SLIPPERY_KARST,
        index::REASSEMBLING_SKELETON,
    ];
    let mut engine = lk::game(
        SEED,
        &[
            hand_to_hand,
            forest(),
            index::SOL_RING,
            index::SHIVAN_DRAGON,
            index::GRIZZLY_BEARS,
        ],
        &[
            forest(),
            index::SOL_RING,
            index::SHIVAN_DRAGON,
            index::GRIZZLY_BEARS,
        ],
        &hand,
        &hand,
    );
    for player in [lk::P0, lk::P1] {
        hand_to_graveyard(&mut engine, player, index::REASSEMBLING_SKELETON);
    }

    check_priority(&mut engine, true);

    lk::to_step(&mut engine, lk::P0, Step::CombatBegin);
    check_priority(&mut engine, false);
    let attacker = lk::obj(&engine, lk::P0, index::GRIZZLY_BEARS);
    lk::attack(&mut engine, &[attacker]);
    lk::block(&mut engine, &[]);

    lk::to_step(&mut engine, lk::P0, Step::CombatEnd);
    check_priority(&mut engine, false);

    lk::through_combat(&mut engine);
    check_priority(&mut engine, true);
}

fn check_priority(engine: &mut Engine<RegistryLookup>, allowed: bool) {
    for seat in [lk::P0, lk::P1] {
        pass_until_priority(engine, seat);
        lk::float(
            engine,
            seat,
            &[
                (ManaColor::Green, 1),
                (ManaColor::Black, 1),
                (ManaColor::Red, 1),
            ],
        );
        let instant = in_hand(engine, seat, index::GIANT_GROWTH).unwrap();
        let battlefield = lk::obj(engine, seat, index::SHIVAN_DRAGON);
        let hand = in_hand(engine, seat, index::SLIPPERY_KARST).unwrap();
        let graveyard = in_graveyard(engine, seat, index::REASSEMBLING_SKELETON).unwrap();
        let land = lk::obj(engine, seat, forest());
        let ring = lk::obj(engine, seat, index::SOL_RING);

        let Pending::Priority { legal, .. } = engine.pending() else {
            panic!("expected a priority offer");
        };
        assert_eq!(legal.castable.contains(&instant), allowed);
        assert!(!legal.payable.contains(&instant));
        for (zone, source) in [
            ("battlefield", battlefield),
            ("hand", hand),
            ("graveyard", graveyard),
        ] {
            assert_eq!(
                legal.abilities.iter().any(|(id, _)| *id == source),
                allowed,
                "the {zone} activation for {seat:?} at {:?}",
                engine.state().turn.step,
            );
            assert!(
                !legal
                    .unpaid_abilities
                    .iter()
                    .any(|(id, _, _)| *id == source)
            );
        }

        if engine.state().turn.step == Step::CombatBegin {
            assert!(legal.mana_abilities.contains(&land));
            assert!(legal.abilities.contains(&(ring, 0)));
            let mana_before = lk::pool_total(engine, seat);
            engine
                .apply(seat, PlayerAction::ActivateManaAbility { source: land })
                .unwrap();
            engine
                .apply(
                    seat,
                    PlayerAction::ActivateAbility {
                        source: ring,
                        ability_index: 0,
                    },
                )
                .unwrap();
            assert_eq!(lk::pool_total(engine, seat), mana_before + 3);
            assert!(stack_is_empty(engine));
        }
    }
}
