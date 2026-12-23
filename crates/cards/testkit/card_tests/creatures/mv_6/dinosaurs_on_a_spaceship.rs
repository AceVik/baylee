//! Dinosaurs on a Spaceship, played: four Dinosaurs fly ahead, and the rest arrive to lead them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("e3b4314b-e7a2-449a-af5a-817c8260adf1")
}

#[test]
fn a_dinosaur_for_each_counter_and_a_captain_at_the_end() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let ship = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Red, 4), (ManaColor::White, 1)]);
    e.apply(P0, PlayerAction::Suspend { card: ship }).unwrap();
    for left in (0..4).rev() {
        pass_until(&mut e, |e| {
            counters_on(e, ship, baylee_cards_dsl::CounterKind::Time) == left && stack_is_empty(e)
                || kit::zone_of(e, ship) == Zone::Battlefield
        });
        if left > 0 {
            assert_eq!(tokens_of(&e, P0).len(), usize::try_from(4 - left).unwrap());
            assert_eq!(pt(&e, tokens_of(&e, P0)[0]), (2, 2));
        }
    }
    pass_until(&mut e, |e| {
        kit::zone_of(e, ship) == Zone::Battlefield && stack_is_empty(e)
    });
    let dinosaurs = tokens_of(&e, P0);
    assert_eq!(dinosaurs.len(), 4, "the last counter too");
    assert_eq!(pt(&e, ship), (7, 7), "others only");
    for dinosaur in dinosaurs {
        assert_eq!(pt(&e, dinosaur), (3, 3));
        assert!(
            keywords(&e, dinosaur).contains(
                baylee_cards_dsl::KeywordSet::FLYING
                    .union(baylee_cards_dsl::KeywordSet::HASTE)
                    .union(baylee_cards_dsl::KeywordSet::VIGILANCE)
                    .union(baylee_cards_dsl::KeywordSet::TRAMPLE)
            )
        );
    }
}
