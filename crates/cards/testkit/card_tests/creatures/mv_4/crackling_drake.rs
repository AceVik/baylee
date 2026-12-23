//! Crackling Drake: every spell of mine that is over adds to its power.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c8b4eba6-88ce-42d7-a235-5a4765a4a981")
}
use baylee_engine::event::Cause;
use baylee_engine::zone::ZonePosition;

/// Moves a card of `seat`'s hand into their exile, as a board is built.
fn into_exile(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) {
    let id = in_hand(e, seat, card).unwrap();
    e.dev_state_mut(seat)
        .unwrap()
        .move_object(
            id,
            ZoneLocation::Exile(seat),
            ZonePosition::Top,
            Cause::Setup,
        )
        .unwrap();
    e.refresh_offer();
}

/// "The total number of instant and sorcery cards you own in exile and in your
/// graveyard": my two spells in the one and my one in the other, and neither a
/// creature card nor a spell of the opponent's. "When this creature enters,
/// draw a card."
#[test]
fn it_counts_my_spells_in_exile_and_graveyard() {
    let (bolt, shock, sorcery, bears) = (
        index::LIGHTNING_BOLT,
        index::SHOCK,
        index::DIVINATION,
        index::GRIZZLY_BEARS,
    );
    let mine = [card(), bolt, shock, sorcery, bears, bears, bolt];
    let mut e = kit::game_now(SEED, &[], &[], &mine, &[bolt, shock]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Red, 3)]);
    kit::into_graveyard(&mut e, P0, bears);
    kit::into_graveyard(&mut e, P0, sorcery);
    kit::into_graveyard(&mut e, P1, bolt);
    into_exile(&mut e, P0, shock);
    into_exile(&mut e, P0, bears);
    into_exile(&mut e, P1, shock);
    let before = kit::cards_in_hand(&e, P0);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(kit::cards_in_hand(&e, P0), before, "one cast, one drawn");
    let drake = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, drake), (2, 4));
    assert!(keywords_of(&e, drake).contains(KeywordSet::FLYING));
    kit::cast_at(&mut e, P0, bolt, &[], &[P1]);
    assert_eq!(pt(&e, drake), (3, 4), "the Bolt lies there too");
}
