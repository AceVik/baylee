//! Bride's Gown and Groom's Finery, played: each does more while the other is worn on your side.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("63e6c80a-a7c7-4c98-b760-271c36425dd1")
}

/// "Equipped creature gets +2/+0. It gets an additional +0/+2 and has first strike as long as an
/// Equipment named Groom's Finery is attached to a creature you control."
#[test]
fn the_two_make_each_other_better_while_worn() {
    let finery = card_index("b7d2feda-1a0e-4b62-be6d-a8dec7d8ea31");
    let mut e = kit::game_now(
        SEED,
        &[card(), finery, gray_ogre(), index::GRIZZLY_BEARS],
        &[],
        &[],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let equip = |e: &mut Engine<RegistryLookup>, what: CardIndex, index: u32, who: ObjectId| {
        kit::float(e, P0, &[(ManaColor::Colorless, 2)]);
        kit::use_ability(e, P0, what, index, &[who], &[]);
    };
    equip(&mut e, card(), 3, ogre);
    assert_eq!(pt(&e, ogre), (4, 2), "alone it gives +2/+0");
    assert!(!keywords(&e, ogre).contains(KeywordSet::FIRST_STRIKE));

    equip(&mut e, finery, 3, bears);
    assert_eq!(pt(&e, ogre), (4, 4));
    assert!(keywords(&e, ogre).contains(KeywordSet::FIRST_STRIKE));
    assert_eq!(pt(&e, bears), (4, 4));
    assert!(keywords(&e, bears).contains(KeywordSet::DEATHTOUCH));

    kill(&mut e, bears);
    assert_eq!(pt(&e, ogre), (4, 2), "an unattached Finery does nothing");
    assert!(!keywords(&e, ogre).contains(KeywordSet::FIRST_STRIKE));
}
