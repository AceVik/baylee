//! Vengeful Pharaoh, played: from the graveyard it kills one attacker and lies on top of the library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7e465cfe-d2ee-4420-87f4-945728f58f87")
}

#[test]
fn two_attackers_at_once_wake_it_once() {
    let mut e = kit::game_now(SEED, &[], &[gray_ogre(), grizzly_bears()], &[card()], &[]);
    let pharaoh = kit::into_graveyard(&mut e, P0, card());
    let [ogre, bears] = [gray_ogre(), grizzly_bears()].map(|c| kit::obj(&e, P1, c));
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ogre, Defender::Player(P0)), (bears, Defender::Player(P0))],
        },
    )
    .unwrap();
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == P0),
    );
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 16);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(
        kit::zone_of(&e, bears),
        Zone::Battlefield,
        "once for all the damage dealt to you at one time"
    );
    assert_eq!(kit::zone_of(&e, pharaoh), Zone::Library);
    assert_eq!(kit::top_of(&e, P0, 1), [pharaoh], "on top of the library");
}
