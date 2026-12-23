//! Floating Shield: protection from the color chosen as it entered, for the
//! enchanted creature and, after its sacrifice, for another one this turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("332716fb-cc1c-4a6f-b7d4-bd7f13cfa438")
}

#[test]
fn the_chosen_color_outlives_the_aura() {
    let own = [index::GRIZZLY_BEARS, index::GRAY_OGRE];
    let theirs = [index::HILL_GIANT, index::BOG_WRAITH];
    let mut e = kit::game_now(SEED, &own, &theirs, &[card()], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let ogre = kit::obj(&e, P0, index::GRAY_OGRE);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let wraith = kit::obj(&e, P1, index::BOG_WRAITH);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[bears], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    kit::settle(&mut e);
    kit::use_ability(&mut e, P0, card(), 2, &[ogre], &[]);
    assert!(on_battlefield(&e, P0, card()).is_none());
    let offer = kit::attack(&mut e, &[bears, ogre]);
    assert!(!kit::may_block(&offer, giant, ogre), "red is kept out");
    assert!(kit::may_block(&offer, wraith, ogre));
    assert!(
        kit::may_block(&offer, giant, bears),
        "the Aura is gone from the Bears"
    );
}
