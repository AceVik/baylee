//! Vulcan Mind-Meld (TRC), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// "Target opponent looks at the top card of your library, then exiles it face
/// down. You look at the top two cards of their library, then exile them face
/// down. For each card exiled this way, the player who exiled it may play it for
/// as long as it remains exiled. Mana of any type can be spent to cast spells
/// this way."
#[test]
fn each_of_the_two_may_play_what_they_exiled() {
    let p2 = PlayerId::new(2);
    let mut e = kit::table_now(
        SEED,
        &[
            (&[], &[index::VULCAN_MIND_MELD, index::STORM_CROW]),
            (&[], &[]),
            (&[], &[index::SHOCK]),
        ],
    );
    let crow = lk::put_on_top(&mut e, lk::P0, index::STORM_CROW);
    let shock = lk::put_on_top(&mut e, p2, index::SHOCK);
    let theirs = lk::top_of(&e, p2, 3);
    let spared = lk::top_of(&e, lk::P1, 1)[0];
    let below = lk::top_of(&e, lk::P0, 2)[1];
    kit::only_mana(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, lk::P0, index::VULCAN_MIND_MELD);
    lk::aim_player(&mut e, p2);
    kit::onward(&mut e, stack_is_empty);

    let exiled = [crow, theirs[0], theirs[1]];
    assert!(exiled.iter().all(|id| kit::hidden(&e, *id)));
    // Each knows what they exiled themselves, and nobody else does.
    for (seat, known) in [
        (lk::P0, [false, true, true]),
        (lk::P1, [false; 3]),
        (p2, [true, false, false]),
    ] {
        let object = |id| e.state().object(id).expect("object exists");
        assert_eq!(exiled.map(|id| object(id).may_look_at_exile(seat)), known);
    }
    for left in [below, theirs[2], spared] {
        assert_eq!(lk::zone_of(&e, left), Zone::Library);
    }
    let offers = |e: &mut Engine<RegistryLookup>, seat| {
        kit::only_mana(e, seat, &[(ManaColor::Green, 2)]);
        exiled.map(|id| kit::playable(e, seat, id))
    };
    assert_eq!(offers(&mut e, lk::P0), [false, true, true], "any mana");
    lk::next_main(&mut e, lk::P1);
    assert_eq!(offers(&mut e, lk::P1), [false; 3]);
    lk::next_main(&mut e, p2);
    assert_eq!(offers(&mut e, p2), [true, false, false]);
    e.apply(p2, PlayerAction::CastSpell { card: crow })
        .expect("green mana for a blue creature");
    lk::settle(&mut e);
    let crow = e.state().object(crow).expect("object exists");
    assert_eq!((crow.zone, crow.controller), (Zone::Battlefield, p2));
    lk::next_main(&mut e, lk::P0);
    assert_eq!(offers(&mut e, lk::P0), [false, true, true], "still");
    assert_eq!(shock, theirs[0]);
}
