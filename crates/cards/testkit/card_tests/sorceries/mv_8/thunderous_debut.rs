//! `cards/sorceries/mv_8/thunderous_debut.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Unbargained, the revealed creatures go to hand; bargained, they enter.
#[test]
fn the_bargain_decides_where_the_revealed_creatures_go() {
    for bargained in [false, true] {
        let debut = index::THUNDEROUS_DEBUT;
        let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
        let mut e = kit::game_now(
            SEED,
            &[index::BONESPLITTER],
            &[],
            &[debut, bears, giant],
            &[],
        );
        let equipment = kit::obj(&e, P0, index::BONESPLITTER);
        let found = [
            kit::put_on_top(&mut e, P0, bears),
            kit::put_on_top(&mut e, P0, giant),
        ];
        kit::float(&mut e, P0, &[(ManaColor::Green, 8)]);
        cast_with_floating(&mut e, P0, debut);
        let Pending::YesNo { .. } = e.pending() else {
            panic!("the bargain, got {:?}", e.pending());
        };
        kit::yes_no(&mut e, bargained);
        kit::resolve_with(&mut e, &[equipment, found[0], found[1]]);
        let to = if bargained {
            Zone::Battlefield
        } else {
            Zone::Hand
        };
        for card in found {
            assert_eq!(kit::zone_of(&e, card), to);
        }
        assert_eq!(
            kit::zone_of(&e, equipment) == Zone::Graveyard,
            bargained,
            "the price"
        );
    }
}
