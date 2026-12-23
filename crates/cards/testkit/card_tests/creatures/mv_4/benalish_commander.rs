//! Benalish Commander, played: a Soldier marches ahead for every counter, and the Commander is one more.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("3a1e85fe-7064-4df7-bc3b-24131cd15d06")
}

#[test]
fn soldiers_arrive_before_their_commander() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let commander = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: commander,
            ability_index: 1,
        },
    )
    .unwrap();
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    pass_until(&mut e, |e| {
        kit::zone_of(e, commander) == Zone::Battlefield && stack_is_empty(e)
    });
    assert_eq!(tokens_of(&e, P0).len(), 2);
    assert_eq!(pt(&e, commander), (3, 3), "it counts itself");
}
