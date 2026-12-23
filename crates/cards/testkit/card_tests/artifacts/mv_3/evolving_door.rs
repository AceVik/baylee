//! Evolving Door: one color more than the creature that went through.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("30e4849e-c58c-4b65-9fb3-7aa40c944904")
}

/// A colorless creature finds the green Bears; a green one finds nothing, as
/// no creature card in the library has two colors.
#[test]
fn it_finds_one_color_more() {
    for (given_up, found) in [
        (index::OBSIANUS_GOLEM, true),
        (index::LLANOWAR_ELVES, false),
    ] {
        let mut e = kit::game_now(SEED, &[card(), given_up], &[], &[], &[]);
        let paid = kit::obj(&e, P0, given_up);
        let golem = kit::put_on_top(&mut e, P0, index::JUGGERNAUT);
        let bears = kit::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
        activate(&mut e, P0, card(), 0);
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            kit::choose(&mut e, &[paid]);
        }
        assert_eq!(kit::zone_of(&e, paid), Zone::Graveyard);
        kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        kit::resolve_with(&mut e, &[bears]);
        let zone = if found {
            Zone::Battlefield
        } else {
            Zone::Library
        };
        assert_eq!(kit::zone_of(&e, bears), zone, "{given_up:?}");
        assert_eq!(kit::zone_of(&e, golem), Zone::Library);
    }
}
