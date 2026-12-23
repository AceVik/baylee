//! Ashiok's Erasure, played: a spell forgotten, its name with it, until the Erasure goes.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("13cf3ef7-d88e-4cc7-a4d8-cedc671f356a")
}

#[test]
fn the_spell_and_its_name_are_gone_until_the_erasure_leaves() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), index::DISENCHANT],
        &[index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
    );
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P1)
    });
    kit::float(&mut e, P1, &[(ManaColor::Red, 3)]);
    let bolt = in_hand(&e, P1, index::LIGHTNING_BOLT).unwrap();
    cast_with_floating(&mut e, P1, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[], &[P0]);
    kit::pass_once(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[bolt], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Exile);
    assert_eq!(kit::life(&e, P0), 20);
    assert!(
        !kit::castable(&e, P1, index::LIGHTNING_BOLT),
        "the second one shares the name"
    );

    let erasure = kit::obj(&e, P0, card());
    kit::pass_once(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, index::DISENCHANT, &[erasure], &[]);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Hand);
}
