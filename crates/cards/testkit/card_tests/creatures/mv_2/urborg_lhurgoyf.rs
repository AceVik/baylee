//! Urborg Lhurgoyf: three cards into the graveyard for each kicker paid.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f84d8217-51a4-49ba-9df6-d080ed38f37d")
}

/// Kicked not at all, once and twice it mills none, three and six; the Bears
/// on top are among them and make it bigger.
#[test]
fn it_mills_three_for_each_kick() {
    for kicks in 0..3_u8 {
        let hand = [card(), index::GRIZZLY_BEARS];
        let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
        kit::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
        cast_with_floating(&mut e, P0, card());
        let mut left = kicks;
        while matches!(e.pending(), Pending::YesNo { .. }) {
            kit::yes_no(&mut e, left > 0);
            left = left.saturating_sub(1);
        }
        kit::settle(&mut e);
        let own = kit::obj(&e, P0, card());
        let grave = e.state().zones.list(ZoneLocation::Graveyard(P0)).len();
        assert_eq!(grave, usize::from(kicks) * 3, "{kicks} kicks");
        let bears = i16::from(kicks > 0);
        assert_eq!(pt(&e, own), (bears, bears + 1), "{kicks} kicks");
    }
}

/// Blinked out of the graveyard it was never kicked: nothing more is milled.
#[test]
fn a_card_that_was_not_cast_was_not_kicked() {
    let hand = [card(), index::REANIMATE];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[]);
    let own = kit::obj(&e, P0, card());
    kill(&mut e, own);
    let grave =
        |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Graveyard(P0)).len();
    let before = grave(&e);
    kit::cast_at(&mut e, P0, index::REANIMATE, &[own], &[]);
    assert_eq!(kit::zone_of(&e, own), Zone::Battlefield);
    assert_eq!(grave(&e), before, "the Lhurgoyf left, Reanimate came");
}
