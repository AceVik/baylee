//! The creature turned face up can be Experiment Twelve itself.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::{generated::index, preset::RULES_REVISION};

#[test]
fn counters_stay_with_the_creature_turned_face_up() {
    let experiment = card_index("67a10da3-76f2-4f4a-90d1-e77abb5842fe");
    for (board, card, power) in [
        (&[][..], experiment, 4),
        (&[experiment][..], index::SOOTFEATHER_FLOCK, 3),
    ] {
        for (revision, blink, expected) in [
            (RULES_REVISION, false, power),
            (RULES_REVISION, true, 0),
            (8, true, power),
        ] {
            let mut e = lk::game_at(revision, SEED, board, &[], &[card, index::CLOUDSHIFT], &[]);
            lk::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
            cast_with_floating(&mut e, P0, card);
            if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
                let slot = choose_cast_kind(&e, CastModeKind::Disguise);
                e.apply(P0, PlayerAction::ChooseMode(slot)).unwrap();
            }
            lk::settle(&mut e);
            let creature = lk::obj(&e, P0, card);
            assert_eq!(power_of(&e, creature), Some(2));
            lk::float(&mut e, P0, &[(ManaColor::Green, 5), (ManaColor::Black, 1)]);
            e.apply(
                P0,
                PlayerAction::ActivateAbility {
                    source: creature,
                    ability_index: baylee_engine::choice::TURN_FACE_UP,
                },
            )
            .unwrap();
            let source = lk::obj(&e, P0, experiment);
            assert!(keywords(&e, source).contains(KeywordSet::TRAMPLE));
            if blink {
                let trigger = counter_trigger::blink(&mut e, source, creature);
                counter_trigger::resolve(&mut e, trigger);
            } else {
                lk::settle(&mut e);
            }
            assert_eq!(counters_on(&e, creature, CounterKind::P1P1), expected);
        }
    }
}
