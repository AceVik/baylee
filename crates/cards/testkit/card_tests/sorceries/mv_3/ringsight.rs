//! Ringsight: finds a card of a color your legendary creature has.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("66e42be3-5125-41b4-9efe-8a6a66899bb6")
}

/// "The Ring tempts you. Search your library for a card that shares a color
/// with a legendary creature you control, reveal it, put it into your hand,
/// then shuffle." The black creature you control is not legendary.
#[test]
fn it_finds_only_a_color_of_a_legendary_creature() {
    let (isamaru, corpse) = (index::ISAMARU_HOUND_OF_KONDA, index::WALKING_CORPSE);
    let (lions, murder) = (index::SAVANNAH_LIONS, index::MURDER);
    let hand = [card(), lions, murder];
    let mut e = kit::game_now(SEED, &[isamaru, corpse], &[], &hand, &[]);
    let found = kit::put_on_top(&mut e, P0, lions);
    kit::put_on_top(&mut e, P0, murder);
    let bearer = kit::obj(&e, P0, isamaru);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card());
    let (_, mut offer) = kit::card_choice(&mut e);
    if offer.contains(&bearer) {
        kit::choose(&mut e, &[bearer]);
        offer = kit::card_choice(&mut e).1;
    }
    assert_eq!(offer, [found]);
    kit::choose(&mut e, &[found]);
    kit::settle(&mut e);
    assert_eq!(in_hand(&e, P0, lions), Some(found));
    assert_eq!(e.state().players[0].ring_temptations, 1);
}
