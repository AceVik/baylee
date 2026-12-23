//! Tears of Rage, played: every attacker strikes for the whole band and none of them comes home.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("564ffd21-bffb-488d-a496-cca29f344cdc")
}

#[test]
fn the_attackers_grow_and_are_sacrificed_and_who_stayed_home_is_safe() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre(), grizzly_bears(), index::CENTAUR_COURSER],
        &[],
        &[card()],
        &[],
    );
    let [ogre, bears, courser] =
        [gray_ogre(), grizzly_bears(), index::CENTAUR_COURSER].map(|c| kit::obj(&e, P0, c));
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    assert!(!kit::castable(&e, P0, card()), "not in a main phase");
    kit::attack(&mut e, &[ogre, bears]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(
        [ogre, bears, courser].map(|id| pt(&e, id)),
        [(4, 2), (4, 2), (3, 3)]
    );
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(kit::life(&e, P1), 12);
    assert_eq!(
        [ogre, bears].map(|id| kit::zone_of(&e, id)),
        [Zone::Battlefield; 2]
    );
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(
        [ogre, bears].map(|id| kit::zone_of(&e, id)),
        [Zone::Graveyard; 2]
    );
    assert_eq!(kit::zone_of(&e, courser), Zone::Battlefield);
}
