//! Ulamog's Despoiler: two exiled cards of the others, or none.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e0457123-7ba1-44fa-8e0d-6f1f17534b29")
}

/// With two of their cards in exile both go and it is a 9/9; declined, or with
/// one alone, it is a 5/5 and nothing moves. Your own exiled card is no choice.
#[test]
fn it_takes_two_or_none() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    for (exiled, yes, size) in [(2, true, 9), (2, false, 5), (1, true, 5)] {
        let mine = [card(), bears];
        let theirs = [bears, giant];
        let mut e = kit::game_now(SEED, &[], &[], &mine, &theirs);
        let away = |e: &mut Engine<RegistryLookup>, seat, card| {
            let id = in_hand(e, seat, card).expect("in hand");
            let state = e.dev_state_mut(seat).expect("the harness may set up");
            state
                .move_object(
                    id,
                    ZoneLocation::Exile(seat),
                    baylee_engine::zone::ZonePosition::Top,
                    baylee_engine::event::Cause::Setup,
                )
                .expect("a hand card may be moved");
            id
        };
        away(&mut e, P0, bears);
        let theirs: Vec<_> = theirs[..exiled]
            .iter()
            .map(|c| away(&mut e, P1, *c))
            .collect();
        e.refresh_offer();
        cast_with_floating(&mut e, P0, card());
        kit::resolve_with(&mut e, if yes { &theirs } else { &[] });
        let own = kit::obj(&e, P0, card());
        assert_eq!(pt(&e, own), (size, size), "{exiled} there, {yes}");
        let zone = if size == 9 {
            Zone::Graveyard
        } else {
            Zone::Exile
        };
        for id in theirs {
            assert_eq!(kit::zone_of(&e, id), zone);
        }
    }
}
