//! Fade from History — {2}{G}{G} — Sorcery
//! A Bear for each player who has something to lose.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::token_helpers::named;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("533767ca-7208-4c88-b160-375479b68285")
}

/// "Each player who controls an artifact or enchantment creates a 2/2 green
/// Bear creature token. Then destroy all artifacts and enchantments." One Bear
/// a player, however many they lose, and none for a player with neither.
#[test]
fn a_player_with_an_artifact_or_enchantment_gets_one_bear() {
    let (ring, anthem) = (index::SOL_RING, index::GLORIOUS_ANTHEM);
    for (theirs, bears) in [
        (vec![index::HILL_GIANT], vec![P0]),
        (vec![anthem], vec![P0, P1]),
    ] {
        let mut e = kit::game_now(SEED, &[ring, ring], &theirs, &[card()], &[]);
        let mana = [(ManaColor::Green, 2), (ManaColor::Colorless, 2)];
        kit::float(&mut e, P0, &mana);
        kit::cast_at(&mut e, P0, card(), &[], &[]);
        let mut owners: Vec<_> = named(&e, "Bear")
            .into_iter()
            .map(|id| e.state().object(id).unwrap().controller)
            .collect();
        owners.sort_unstable_by_key(|seat| seat.get());
        assert_eq!(owners, bears);
        assert_eq!(on_battlefield(&e, P0, ring), None);
        assert_eq!(on_battlefield(&e, P1, anthem), None);
    }
}
