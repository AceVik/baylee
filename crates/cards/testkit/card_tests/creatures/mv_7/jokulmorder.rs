//! Jokulmorder, played: five lands feed it, and it wakes only when you play an Island.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("fbf074b2-d650-43b2-b8b8-d7a778dfd27e")
}

#[test]
fn it_wakes_for_an_island_played_and_for_no_other_land() {
    let mut e = kit::game_now(
        SEED,
        &[forest(), forest(), forest(), forest(), forest(), forest()],
        &[],
        &[card(), island(), forest()],
        &[],
    );
    kit::float(&mut e, P0, &[(ManaColor::Blue, 7)]);
    cast_with_floating(&mut e, P0, card());
    let (who, lands) = kit::card_choice(&mut e);
    assert_eq!((who, lands.len()), (P0, 6));
    kit::choose(&mut e, &lands[..5]);
    kit::settle(&mut e);
    let beast = kit::obj(&e, P0, card());
    assert!(kit::tapped(&e, beast), "it enters tapped");
    assert_eq!(lands_of(&e, P0).len(), 1);
    play_land(&mut e, P0, forest());
    assert!(kit::tapped(&e, beast), "a Forest");
    kit::next_main(&mut e, P0);
    assert!(kit::tapped(&e, beast), "it does not untap by itself");
    play_land(&mut e, P0, island());
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert!(!kit::tapped(&e, beast));
}

#[test]
fn with_four_lands_it_is_sacrificed() {
    let mut e = kit::game_now(
        SEED,
        &[forest(), forest(), forest(), forest()],
        &[],
        &[card()],
        &[],
    );
    kit::float(&mut e, P0, &[(ManaColor::Blue, 7)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert!(on_battlefield(&e, P0, card()).is_none());
    assert_eq!(lands_of(&e, P0).len(), 4);
}
