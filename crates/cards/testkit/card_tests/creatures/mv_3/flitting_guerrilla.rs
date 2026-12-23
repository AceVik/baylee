//! Flitting Guerrilla: leaves for good to put a comrade on top of the library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("24dbddad-998b-4755-b356-4c8aca3592b1")
}

/// "When this creature dies, each player mills two cards. Then you may exile
/// this card. When you do, put target creature or battle card from your
/// graveyard on top of your library."
#[test]
fn exiled_it_puts_a_creature_card_back_on_top() {
    let (bears, murder) = (index::GRIZZLY_BEARS, index::MURDER);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears, murder], &[]);
    let comrade = kit::into_graveyard(&mut e, P0, bears);
    let guerrilla = kit::obj(&e, P0, card());
    let library = [P0, P1].map(|seat| library_size(&e, seat));
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, murder);
    kit::aim(&mut e, &[guerrilla], &[]);
    assert_eq!(kit::until_asked(&mut e), P0);
    assert_eq!(kit::zone_of(&e, guerrilla), Zone::Graveyard);
    let milled = [P0, P1].map(|seat| library_size(&e, seat));
    assert_eq!(milled, library.map(|n| n - 2));
    kit::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!(options.as_slice(), [comrade], "no land, and itself is gone");
    kit::aim(&mut e, &[comrade], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, guerrilla), Zone::Exile);
    let top = e.state().zones.list(ZoneLocation::Library(P0)).last();
    assert_eq!(top.copied(), Some(comrade));
}
