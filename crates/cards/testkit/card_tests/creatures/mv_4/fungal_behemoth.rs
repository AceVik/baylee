//! Fungal Behemoth, played: it feeds your creatures first and measures itself by them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("844f1fb4-81d2-4a2a-9de7-20e6bf37d77b")
}

#[test]
fn its_counters_go_to_a_creature_and_make_it_big() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[], &[card()], &[]);
    let fungus = in_hand(&e, P0, card()).unwrap();
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: fungus,
            ability_index: 1,
        },
    )
    .unwrap();
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    for _ in 0..2 {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        kit::aim(&mut e, &[ogre], &[]);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        kit::yes_no(&mut e, true);
    }
    pass_until(&mut e, |e| {
        kit::zone_of(e, fungus) == Zone::Battlefield && stack_is_empty(e)
    });
    assert_eq!(pt(&e, ogre), (4, 4));
    assert_eq!(pt(&e, fungus), (2, 2));
}
