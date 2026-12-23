//! Lucius the Eternal, played: who kills him carries him, until the bearer goes too.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fa726aac-f4ae-4e34-ac08-36c1f50215f3")
}

#[test]
fn he_comes_back_when_the_chosen_creature_leaves() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[gray_ogre(), grizzly_bears()],
        &[lightning_bolt(), lightning_bolt(), lightning_bolt()],
        &[],
    );
    let lucius = kit::obj(&e, P0, card());
    let [ogre, bears] = [gray_ogre(), grizzly_bears()].map(|c| kit::obj(&e, P1, c));
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, lightning_bolt());
    kit::aim(&mut e, &[lucius], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, lucius), Zone::Exile);
    kit::cast_at(&mut e, P0, lightning_bolt(), &[bears], &[]);
    assert_eq!(kit::zone_of(&e, lucius), Zone::Exile, "another creature");
    kit::cast_at(&mut e, P0, lightning_bolt(), &[ogre], &[]);
    assert_eq!(kit::zone_of(&e, lucius), Zone::Battlefield);
    assert_eq!(e.state().object(lucius).unwrap().controller, P0);
}

#[test]
fn with_nobody_to_choose_he_stays_in_the_graveyard() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[lightning_bolt()], &[]);
    let lucius = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, lightning_bolt(), &[lucius], &[]);
    assert_eq!(kit::zone_of(&e, lucius), Zone::Graveyard);
}
