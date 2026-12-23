//! Flash Foliage: a Saproling already blocking an attacker nobody blocked.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::turn::Step;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ee79b00d-9b2a-454d-a20c-edb073ef69cf")
}

/// "Cast this spell only during combat after blockers are declared. Create a
/// 1/1 green Saproling creature token that's blocking target creature attacking
/// you. Draw a card."
#[test]
fn a_saproling_steps_in_front_of_an_unblocked_attacker() {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[giant], &[], &[], &[card()]);
    let giant = kit::obj(&e, P0, giant);
    let able = kit::attackers_offered(&mut e);
    assert_eq!(able, [giant]);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(giant, Defender::Player(P1))],
        },
    )
    .unwrap();
    kit::float(&mut e, P1, &[(ManaColor::Green, 3)]);
    kit::to_step(&mut e, P1, Step::DeclareAttackers);
    assert!(
        !kit::castable(&e, P1, card()),
        "blockers aren't declared yet"
    );
    kit::to_step(&mut e, P1, Step::DeclareBlockers);
    kit::float(&mut e, P1, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, P1, card());
    assert_eq!(pass_until_targets(&mut e, P1), [giant]);
    kit::aim(&mut e, &[giant], &[]);
    let held = kit::cards_in_hand(&e, P1);
    kit::settle(&mut e);
    let [sapling] = tokens_of(&e, P1)[..] else {
        panic!("one Saproling")
    };
    assert_eq!(e.state().combat.blockers_of(giant), [sapling]);
    assert_eq!(kit::cards_in_hand(&e, P1), held + 1);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20, "it became blocked");
    assert_eq!(kit::damage_on(&e, giant), 1);
    assert!(tokens_of(&e, P1).is_empty());
}
