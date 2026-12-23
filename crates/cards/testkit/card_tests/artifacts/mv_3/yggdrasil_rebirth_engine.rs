//! Yggdrasil, Rebirth Engine: creatures it exiled from the graveyard or the
//! library come back in haste.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7617a6f7-c83b-4ee5-a681-c7e164456526")
}

/// "Exile all creature cards from your graveyard" and nothing else, and "put a
/// creature card exiled with Yggdrasil onto the battlefield … it gains haste".
#[test]
fn a_creature_exiled_from_the_graveyard_comes_back_and_attacks() {
    let (ogre, bolt) = (index::GRAY_OGRE, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), ogre, bolt], &[ogre]);
    let mine = kit::into_graveyard(&mut e, P0, ogre);
    let spell = kit::into_graveyard(&mut e, P0, bolt);
    let theirs = kit::into_graveyard(&mut e, P1, ogre);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 7)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let zones = [mine, spell, theirs].map(|id| kit::zone_of(&e, id));
    assert_eq!(zones, [Zone::Exile, Zone::Graveyard, Zone::Graveyard]);
    activate(&mut e, P0, card(), 2);
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!((player, options), (P0, vec![mine]));
    kit::choose(&mut e, &[mine]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
    kit::attack(&mut e, &[mine]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 18);
}

/// "{T}: Exile the top three cards of your library." They are exiled with
/// Yggdrasil as well: its last ability finds the creature among them.
#[test]
fn a_creature_exiled_from_the_library_is_found_too() {
    let ogre = index::GRAY_OGRE;
    let mut e = kit::game_now(SEED, &[card()], &[], &[ogre], &[]);
    let creature = kit::put_on_top(&mut e, P0, ogre);
    let top = kit::top_of(&e, P0, 4);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    let zones: Vec<_> = top.iter().map(|&id| kit::zone_of(&e, id)).collect();
    assert_eq!(
        zones,
        [Zone::Exile, Zone::Exile, Zone::Exile, Zone::Library]
    );
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    activate(&mut e, P0, card(), 2);
    let (_, options) = kit::card_choice(&mut e);
    assert_eq!(options, [creature], "only the creature");
    kit::choose(&mut e, &[creature]);
    kit::settle(&mut e);
    assert!(keywords(&e, creature).contains(KeywordSet::HASTE));
    kit::next_main(&mut e, P0);
    assert!(!keywords(&e, creature).contains(KeywordSet::HASTE));
}
