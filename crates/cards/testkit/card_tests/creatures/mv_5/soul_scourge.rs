//! Soul Scourge, played: it takes three from a player and gives them back as it goes.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d66e89a3-d582-4867-899c-f560b8a5b973")
}

#[test]
fn that_player_gets_the_life_back() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), lightning_bolt()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 5), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim_player(&mut e, P1);
    kit::settle(&mut e);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 17));
    let scourge = kit::obj(&e, P0, card());
    kit::cast_at(&mut e, P0, lightning_bolt(), &[scourge], &[]);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 20));
}
