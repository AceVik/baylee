//! Diluvian Primordial: an instant or sorcery card of an opponent's graveyard
//! is cast for nothing and exiled afterwards.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f21ce158-2925-4658-ab7b-b73718d31965")
}

/// "When this creature enters, for each opponent, you may cast up to one
/// target instant or sorcery card from that player's graveyard without paying
/// its mana cost. If a spell cast this way would be put into a graveyard,
/// exile it instead."
#[test]
fn it_casts_an_opponents_bolt_and_exiles_it() {
    let (bolt, bears) = (index::LIGHTNING_BOLT, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bolt], &[bolt, bears]);
    let theirs = kit::into_graveyard(&mut e, P1, bolt);
    kit::into_graveyard(&mut e, P1, bears);
    kit::into_graveyard(&mut e, P0, bolt);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 7)]);
    cast_with_floating(&mut e, P0, card());
    let options = pass_until_targets(&mut e, P0);
    assert_eq!(options, [theirs], "an instant or sorcery card of theirs");
    kit::aim(&mut e, &[theirs], &[]);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options), (P0, vec![theirs]));
    kit::choose(&mut e, &[theirs]);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Exile);
}
