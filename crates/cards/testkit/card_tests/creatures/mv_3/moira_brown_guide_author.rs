//! Moira Brown, Guide Author, played: every quest counter you control makes the reader stronger.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("db02644b-820f-4102-b1f6-ed8fac40baf8")
}

#[test]
fn the_guide_counts_quest_counters_on_every_permanent_you_control() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[grizzly_bears()], &[card()], &[]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    let theirs = kit::obj(&e, P1, grizzly_bears());
    kit::float(&mut e, P0, &[(ManaColor::Red, 2), (ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let guide = tokens_of(&e, P0)[0];
    let equip = PlayerAction::ActivateAbility {
        source: guide,
        ability_index: 1,
    };
    e.apply(P0, equip).unwrap();
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, ogre), (2, 2));
    kit::attack(&mut e, &[ogre]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[guide], &[]);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, guide, baylee_cards_dsl::counters::QUEST), 1);
    assert_eq!(pt(&e, ogre), (3, 3));
    kit::set_counters(&mut e, theirs, baylee_cards_dsl::counters::QUEST, 5);
    e.dev_state_mut(P0).unwrap();
    e.refresh_offer();
    assert_eq!(pt(&e, ogre), (3, 3), "only permanents you control");
}
