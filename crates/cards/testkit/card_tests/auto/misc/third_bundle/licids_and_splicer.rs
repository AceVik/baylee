//! The two Licids that hold a creature back, and the artifact that hands a
//! keyword on. All three had been read in part only; what is played here they
//! did before as well, except that the Licids lost their ability for good.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, licid_kit};
use baylee_core::generated::index;
use lk::{P0, P1};

fn has(e: &Engine<RegistryLookup>, id: ObjectId, keyword: KeywordSet) -> bool {
    let object = e.state().object(id).unwrap();
    object.characteristics().keywords.contains(keyword)
}

/// Calming Licid (STH #3): "{W}, {T}: This creature loses this ability and
/// becomes an Aura enchantment with enchant creature. Attach it to target
/// creature. You may pay {W} to end this effect. Enchanted creature can't
/// attack." Convulsing Licid (STH #80): the same for {R}, and "can't block".
#[test]
fn calming_and_convulsing_licid_hold_a_creature_back() {
    for (card, color, keyword) in [
        (
            index::CALMING_LICID,
            ManaColor::White,
            KeywordSet::CANT_ATTACK,
        ),
        (
            index::CONVULSING_LICID,
            ManaColor::Red,
            KeywordSet::CANT_BLOCK,
        ),
    ] {
        let cost = [(color, 1)];
        licid_kit::lifecycle(card, &cost, &cost, P1, |e, host, on| {
            assert_eq!(has(e, host, keyword), on);
        });
    }
}

/// Phyrexian Splicer (TMP #295): "{2}, {T}, Choose flying, first strike,
/// trample, or shadow: Until end of turn, target creature with the chosen
/// ability loses it and another target creature gains it." Each of the four is
/// offered where a creature has it.
#[test]
fn phyrexian_splicer_moves_a_keyword_for_a_turn() {
    let card = index::PHYREXIAN_SPLICER;
    let others = [index::STORM_CROW, gray_ogre(), index::WAR_MAMMOTH];
    let board = [card, others[0], others[1], others[2]];
    let mut e = lk::game_now(SEED, &board, &[], &[], &[]);
    let [crow, ogre, _] = others.map(|card| lk::obj(&e, P0, card));
    lk::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    let offered = (0..4).filter(|ability| lk::offered(&e, card, P0, *ability));
    assert_eq!(offered.count(), 2, "flying and trample");
    activate(&mut e, P0, card, 0);
    lk::aim(&mut e, &[crow], &[]);
    lk::aim(&mut e, &[ogre], &[]);
    lk::settle(&mut e);
    let fliers = |e: &Engine<RegistryLookup>| [crow, ogre].map(|id| has(e, id, KeywordSet::FLYING));
    assert_eq!(fliers(&e), [false, true]);
    lk::next_main(&mut e, P0);
    assert_eq!(fliers(&e), [true, false]);
}
