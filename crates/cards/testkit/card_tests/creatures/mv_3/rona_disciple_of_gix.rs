//! Rona, Disciple of Gix: spells cast out of the exile she filled.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("409305b3-5373-4376-8096-c04a73184cef")
}

fn may_cast(e: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(e.pending(), Pending::Priority { player: P0, legal } if legal.castable.contains(&card))
}

/// "When Rona enters, you may exile target historic card from your graveyard"
/// and "You may cast spells from among cards exiled with Rona", for their
/// costs, as long as she is there.
#[test]
fn a_historic_card_is_exiled_and_cast_again() {
    let (thopter, bears) = (index::ORNITHOPTER, index::GRIZZLY_BEARS);
    let hand = [card(), index::MIND_STONE, bears];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[thopter]);
    let stone = kit::into_graveyard(&mut e, P0, index::MIND_STONE);
    kit::into_graveyard(&mut e, P0, bears);
    kit::into_graveyard(&mut e, P1, thopter);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, [stone], "historic, and from your graveyard");
    kit::aim(&mut e, &[stone], &[]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, stone), Zone::Exile);
    assert!(!may_cast(&e, stone), "it has to be paid for");
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    assert!(may_cast(&e, stone));
    e.apply(P0, PlayerAction::CastSpell { card: stone })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, stone), Zone::Battlefield);
}

/// "{4}, {T}: Exile the top card of your library": that card is exiled with
/// Rona as well. A spell can be cast, a land card can't be played, and once
/// she is gone nothing can be cast.
#[test]
fn the_top_card_she_exiles_may_be_cast_unless_it_is_a_land() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears], &[]);
    let rona = kit::obj(&e, P0, card());
    let land = kit::top_of(&e, P0, 1)[0];
    let four = [(ManaColor::Green, 4)];
    kit::float(&mut e, P0, &four);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    assert_eq!(kit::zone_of(&e, land), Zone::Exile);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected: {:?}", e.pending());
    };
    assert!(!legal.lands.contains(&land), "only spells are cast");

    kit::next_main(&mut e, P0);
    let bears = kit::put_on_top(&mut e, P0, bears);
    kit::float(&mut e, P0, &four);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    assert_eq!(kit::zone_of(&e, bears), Zone::Exile);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    assert!(may_cast(&e, bears));
    kill(&mut e, rona);
    assert!(!may_cast(&e, bears), "only while Rona is there");
}
