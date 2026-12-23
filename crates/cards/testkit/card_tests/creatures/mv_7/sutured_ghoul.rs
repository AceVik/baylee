//! Sutured Ghoul: as big as what it is made of.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8b4715b0-63d9-4ff8-a667-21a762518687")
}

/// White Knight (2/2) and Air Elemental (4/4) are exiled, the Forest is no
/// choice: a 6/6. Of the Elemental alone it is a 4/4.
#[test]
fn it_is_as_big_as_the_exiled_cards() {
    let (knight, air) = (index::WHITE_KNIGHT, index::AIR_ELEMENTAL);
    for (both, size) in [(true, 6), (false, 4)] {
        let hand = [card(), knight, air, index::FOREST];
        let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
        let dead = [knight, air].map(|c| kit::into_graveyard(&mut e, P0, c));
        kit::into_graveyard(&mut e, P0, index::FOREST);
        cast_with_floating(&mut e, P0, card());
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let (_, options) = kit::card_choice(&e);
        assert_eq!(options.len(), 2, "creature cards");
        let objects = dead[usize::from(!both)..].to_vec();
        e.apply(P0, PlayerAction::ChooseObjects { objects })
            .unwrap();
        let own = kit::obj(&e, P0, card());
        assert_eq!(pt(&e, own), (size, size));
        let zone = if both { Zone::Exile } else { Zone::Graveyard };
        assert_eq!(kit::zone_of(&e, dead[0]), zone);
    }
}
