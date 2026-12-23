//! Dark Supplicant (LGN #64), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "{T}, Sacrifice three Clerics: Search your graveyard, hand, and/or library
/// for a card named Scion of Darkness and put it onto the battlefield. If you
/// search your library this way, shuffle." Once from the library, once from
/// the graveyard and once from the hand.
#[test]
fn dark_supplicant_fetches_the_scion_from_wherever_it_is() {
    for from in [Zone::Library, Zone::Graveyard, Zone::Hand] {
        let mut e = lk::game_now(
            SEED,
            &[
                index::DARK_SUPPLICANT,
                index::BATTLEFIELD_MEDIC,
                index::BATTLEFIELD_MEDIC,
                index::BATTLEFIELD_MEDIC,
                gray_ogre(),
            ],
            &[],
            &[index::SCION_OF_DARKNESS],
            &[],
        );
        let scion = match from {
            Zone::Library => lk::put_on_top(&mut e, lk::P0, index::SCION_OF_DARKNESS),
            Zone::Graveyard => lk::into_graveyard(&mut e, lk::P0, index::SCION_OF_DARKNESS),
            _ => in_hand(&e, lk::P0, index::SCION_OF_DARKNESS).unwrap(),
        };
        let supplicant = lk::obj(&e, lk::P0, index::DARK_SUPPLICANT);
        let ogre = lk::obj(&e, lk::P0, gray_ogre());
        let medics = all_on_battlefield(&e, lk::P0, index::BATTLEFIELD_MEDIC);
        activate(&mut e, lk::P0, index::DARK_SUPPLICANT, 0);
        for _ in 0..12 {
            let Pending::ChooseCards { options, .. } = e.pending().clone() else {
                break;
            };
            assert!(!options.contains(&ogre), "Clerics only");
            let next = medics.iter().find(|id| options.contains(id));
            let Some(&medic) = next else { break };
            lk::choose(&mut e, &[medic]);
        }
        lk::resolve_with(&mut e, &[scion]);
        assert_eq!(lk::zone_of(&e, scion), Zone::Battlefield, "from {from:?}");
        assert!(lk::tapped(&e, supplicant));
        for medic in medics {
            assert_eq!(lk::zone_of(&e, medic), Zone::Graveyard);
        }
    }
}

/// Below rules revision 6 the card was a stub.
#[test]
fn dark_supplicant_had_no_ability_below_revision_6() {
    assert!(lk::offers_no_ability_at(5, index::DARK_SUPPLICANT));
}
