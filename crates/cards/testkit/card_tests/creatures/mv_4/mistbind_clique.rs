//! Mistbind Clique, played: a Faerie championed is a turn of lands, none championed is nothing at all.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d1946f91-0653-4647-b3de-95d78b9597c4")
}

#[test]
fn championing_a_faerie_taps_the_lands_of_the_player_you_name() {
    let mut e = kit::game_now(
        SEED,
        &[scryb_sprites(), forest()],
        &[forest(), island()],
        &[card(), lightning_bolt(), lightning_bolt()],
        &[],
    );
    let sprites = kit::obj(&e, P0, scryb_sprites());
    let theirs = [forest(), island()].map(|c| kit::obj(&e, P1, c));
    let mine = kit::obj(&e, P0, forest());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card());
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[sprites]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim_player(&mut e, P1);
    kit::settle(&mut e);
    assert!(theirs.iter().all(|land| kit::tapped(&e, *land)));
    assert!(!kit::tapped(&e, mine));
    assert_eq!(kit::zone_of(&e, sprites), Zone::Exile);
}

#[test]
fn without_a_faerie_it_goes_and_no_land_is_tapped() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[forest()], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert!(on_battlefield(&e, P0, card()).is_none(), "sacrificed");
    assert!(!kit::tapped(&e, kit::obj(&e, P1, forest())));
}
