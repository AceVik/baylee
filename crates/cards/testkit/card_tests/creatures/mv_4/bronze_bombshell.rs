//! Bronze Bombshell: whoever takes it from its owner sacrifices it and takes
//! seven damage.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("45754ecb-1da7-4d03-b98f-7c13dc2d4119")
}

/// "When a player other than this creature's owner controls it, that player
/// sacrifices it. If the player does, this creature deals 7 damage to the
/// player."
#[test]
fn it_blows_up_on_the_player_who_took_it() {
    let act = index::ACT_OF_TREASON;
    let mut e = kit::game_now(SEED, &[], &[card()], &[act], &[]);
    let bombshell = kit::obj(&e, P1, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, act, &[bombshell], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bombshell), Zone::Graveyard);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (13, 20));
}

#[test]
fn with_its_owner_it_is_quiet() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let bombshell = kit::obj(&e, P0, card());
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, bombshell), Zone::Battlefield);
}
