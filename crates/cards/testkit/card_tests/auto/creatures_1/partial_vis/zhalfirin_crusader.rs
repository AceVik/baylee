use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;
use baylee_engine::event::{DamageTarget, GameEvent};

#[test]
fn zhalfirin_crusader_redirects_one_point_to_a_planeswalker_if_the_target_is_legal() {
    let crusader_card = card_index("9e60c102-412e-4956-a7bb-a2cd737d6692");
    for remove_target in [false, true] {
        let mut engine = lk::game(
            SEED,
            &[crusader_card, plains(), plains()],
            &[index::JACE_BELEREN, grizzly_bears(), island(), mountain()],
            &[],
            &[unsummon(), lightning_bolt()],
        );
        let crusader = lk::obj(&engine, lk::P0, crusader_card);
        let jace = lk::obj(&engine, lk::P1, index::JACE_BELEREN);
        let bears = lk::obj(&engine, lk::P1, grizzly_bears());
        let loyalty = counters_on(&engine, jace, CounterKind::Loyalty);
        tap_all_mana(&mut engine, lk::P0);
        kit::activate_object(&mut engine, lk::P0, crusader, 0);
        let target = if remove_target { bears } else { jace };
        let offered = aim_at(&mut engine, lk::P0, target);
        assert!(offered.contains(&bears) && offered.contains(&jace));

        if remove_target {
            engine.apply(lk::P0, PlayerAction::PassPriority).unwrap();
            tap_all_mana_but(&mut engine, lk::P1, Some(mountain()));
            cast_with_floating(&mut engine, lk::P1, unsummon());
            aim_at(&mut engine, lk::P1, bears);
        }
        kit::resolve_the_stack(&mut engine, |_, _| None);
        engine.apply(lk::P0, PlayerAction::PassPriority).unwrap();
        let before = engine.state().journal.entries().len();
        cast_from_hand(&mut engine, lk::P1, lightning_bolt());
        aim_at(&mut engine, lk::P1, crusader);
        kit::resolve_the_stack(&mut engine, |_, pending| match pending {
            Pending::ChooseDamageEffect {
                choice, options, ..
            } => Some(PlayerAction::ChooseDamageEffect {
                choice: *choice,
                effect: options[0].id,
            }),
            Pending::AllocatePrevention {
                choice,
                damage,
                total: 1,
                ..
            } => {
                assert_eq!(damage.len(), 1);
                Some(PlayerAction::AllocatePrevention {
                    choice: *choice,
                    allocation: vec![(damage[0].id, 1)],
                })
            }
            _ => None,
        });

        let expected = if remove_target { 3 } else { 2 };
        assert!(engine.state().journal.entries()[before..].iter().any(
            |entry| matches!(entry.event, GameEvent::DamageDealt {
                    target: DamageTarget::Object(object),
                    amount,
                    ..
                } if object == crusader && amount == expected)
        ));
        let redirected = if remove_target { 0 } else { 1 };
        assert_eq!(
            counters_on(&engine, jace, CounterKind::Loyalty),
            loyalty - redirected
        );
        assert_eq!(lk::life(&engine, lk::P1), 20);
    }
}
