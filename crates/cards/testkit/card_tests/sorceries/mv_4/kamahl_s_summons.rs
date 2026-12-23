//! Kamahl's Summons: Bears for each player by what that player reveals.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8b6ef0a2-cd90-44c8-8f11-e1983f2b1dfd")
}

/// "Each player may reveal any number of creature cards from their hand. Then each player creates
/// a 2/2 green Bear creature token for each card they revealed this way."
#[test]
fn each_player_gets_a_bear_for_each_card_they_revealed() {
    let (ogre, bolt) = (index::GRAY_OGRE, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), ogre, ogre, bolt], &[ogre, ogre]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, P0, card());

    let (asked, mine) = kit::card_choice(&mut e);
    assert_eq!((asked, mine.len()), (P0, 2), "creature cards only");
    assert!(tokens(&e, P0).is_empty());
    kit::choose(&mut e, &mine);
    let (asked, theirs) = kit::card_choice(&mut e);
    assert_eq!((asked, theirs.len()), (P1, 2));
    assert!(
        tokens(&e, P0).is_empty(),
        "no Bear before everybody has revealed"
    );
    kit::choose(&mut e, &theirs[..1]);
    kit::settle(&mut e);

    let bears = tokens(&e, P0);
    assert_eq!(
        (bears.len(), tokens(&e, P1).len()),
        (2, 1),
        "each by their own cards"
    );
    assert_eq!(pt(&e, bears[0]), (2, 2));
    assert_eq!(kit::zone_of(&e, mine[0]), Zone::Hand, "revealed, not moved");
}

/// The tokens this player controls.
fn tokens(e: &Engine<RegistryLookup>, seat: PlayerId) -> Vec<ObjectId> {
    let all = e.state().zones.list(ZoneLocation::Battlefield);
    all.iter()
        .copied()
        .filter(|id| {
            let object = e.state().object(*id);
            object.is_some_and(|o| !o.is_card() && o.controller == seat)
        })
        .collect()
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
