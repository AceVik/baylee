//! Wake the Dead, played: in an opponent's combat two of your dead stand up to block, until the end step.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("69bf79c3-87d1-4244-8d58-989307c91a12")
}

#[test]
fn they_block_and_are_sacrificed_at_the_end_step() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[index::CRAW_WURM],
        &[card(), gray_ogre(), grizzly_bears()],
        &[],
    );
    let wurm = kit::obj(&e, P1, index::CRAW_WURM);
    let [ogre, bears] = [gray_ogre(), grizzly_bears()].map(|c| kit::into_graveyard(&mut e, P0, c));
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    assert!(!kit::castable(&e, P0, card()), "your own turn");
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(wurm, Defender::Player(P0))],
        },
    )
    .unwrap();
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    assert!(kit::castable(&e, P0, card()));
    kit::announce(&mut e, P0, card(), 0, 2, &[ogre, bears], &[]);
    kit::settle(&mut e);
    assert_eq!(
        [ogre, bears].map(|id| kit::zone_of(&e, id)),
        [Zone::Battlefield; 2]
    );
    pass_until(&mut e, |e| {
        e.state().turn.phase == Phase::SecondMain && e.state().turn.active == P1
    });
    assert_eq!(
        [ogre, bears].map(|id| kit::zone_of(&e, id)),
        [Zone::Battlefield; 2]
    );
    pass_until(&mut e, |e| e.state().turn.active == P0);
    assert_eq!(
        [ogre, bears].map(|id| kit::zone_of(&e, id)),
        [Zone::Graveyard; 2]
    );
}
