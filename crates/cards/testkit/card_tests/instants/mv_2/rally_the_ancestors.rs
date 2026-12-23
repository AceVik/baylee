//! Rally the Ancestors, played: the small ones fight until your next upkeep, all of them in one farewell.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9d612686-2d7f-49a3-b9c4-1e99a30134f6")
}

#[test]
fn they_stay_until_your_next_upkeep_and_go_together() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[
            card(),
            gray_ogre(),
            grizzly_bears(),
            index::CYLIAN_ELF,
            swords_to_plowshares(),
        ],
        &[],
    );
    let [ogre, bears, elf] = [gray_ogre(), grizzly_bears(), index::CYLIAN_ELF]
        .map(|c| kit::into_graveyard(&mut e, P0, c));
    let id = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    kit::announce(&mut e, P0, card(), 0, 2, &[], &[]);
    kit::settle(&mut e);
    assert_eq!(
        kit::zone_of(&e, ogre),
        Zone::Graveyard,
        "three is more than X"
    );
    assert_eq!(
        [bears, elf].map(|id| kit::zone_of(&e, id)),
        [Zone::Battlefield; 2]
    );
    assert_eq!(kit::zone_of(&e, id), Zone::Exile);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.phase == Phase::SecondMain
    });
    assert_eq!(
        [bears, elf].map(|id| kit::zone_of(&e, id)),
        [Zone::Battlefield; 2],
        "your upkeep, not theirs"
    );
    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && !stack_is_empty(e)
    });
    assert_eq!(
        e.state().zones.list(ZoneLocation::Stack).len(),
        1,
        "one trigger for both"
    );
    kit::settle(&mut e);
    assert_eq!(
        [bears, elf].map(|id| kit::zone_of(&e, id)),
        [Zone::Exile; 2]
    );
}
