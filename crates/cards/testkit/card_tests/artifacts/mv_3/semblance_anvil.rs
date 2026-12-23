//! Semblance Anvil: a creature on the anvil makes creature spells {2}
//! cheaper.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("bbd0c406-c995-46e0-898d-375fdbede203")
}

/// "Spells you cast that share a card type with the exiled card cost {2} less
/// to cast": the Giant's {3}{R} for {1}{R}, an instant at its full price.
#[test]
fn a_creature_exiled_makes_creatures_cheaper() {
    let red = [(ManaColor::Red, 2)];
    let white = [(ManaColor::White, 1)];
    for (spell, mana, castable) in [
        (index::HILL_GIANT, red, true),
        (index::HILL_GIANT, [(ManaColor::Red, 1)], false),
        (index::DISENCHANT, white, false),
    ] {
        let hand = [card(), index::GRIZZLY_BEARS, spell];
        let mut e = kit::game_now(SEED, &[index::SOL_RING], &[], &hand, &[]);
        let given = in_hand(&e, P0, index::GRIZZLY_BEARS).expect("in hand");
        cast_with_floating(&mut e, P0, card());
        kit::resolve_with(&mut e, &[given]);
        assert_eq!(kit::zone_of(&e, given), Zone::Exile);
        assert_eq!(kit::pool_total(&e, P0), 0, "nothing else floats");
        kit::float(&mut e, P0, &mana);
        assert_eq!(
            kit::castable(&e, P0, spell),
            castable,
            "{spell:?} off {mana:?}"
        );
    }
}
