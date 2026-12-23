//! Elspeth Conquers Death, played through its three chapters.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("40c88392-2aa7-4e12-86a4-8d680219e670")
}

#[test]
fn exile_a_tax_and_a_return() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[gray_ogre(), ornithopter()],
        &[card(), serra_angel()],
        &[index::LIGHTNING_BOLT],
    );
    let ogre = kit::obj(&e, P1, gray_ogre());
    let thopter = kit::obj(&e, P1, ornithopter());
    let angel = kit::into_graveyard(&mut e, P0, serra_angel());
    kit::float(&mut e, P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(
        options.contains(&ogre) && !options.contains(&thopter),
        "three or greater"
    );
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);

    kit::next_main(&mut e, P0);
    kit::settle(&mut e);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P1)
    });
    kit::float(&mut e, P1, &[(ManaColor::Red, 2)]);
    assert!(
        !kit::castable(&e, P1, index::LIGHTNING_BOLT),
        "one and two more"
    );
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    assert!(kit::castable(&e, P1, index::LIGHTNING_BOLT));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[angel], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCounterKind { .. })
    });
    e.apply(
        P0,
        PlayerAction::ChooseCounterKind(baylee_cards_dsl::CounterKind::P1P1),
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(pt(&e, kit::obj(&e, P0, serra_angel())), (5, 5));
}
