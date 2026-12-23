//! March of Reckless Joy: red cards exiled from hand for {2} each, and two of
//! the X cards may be played.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3b3ecaf2-7e95-4b62-9bc0-a61985508808")
}

/// Casts it for X = 3 with one red card exiled; answers the three cards from
/// the top down.
fn exile_three(e: &mut Engine<RegistryLookup>, top: [CardIndex; 3]) -> [ObjectId; 3] {
    let [a, b, c] = top;
    let lowest = kit::put_on_top(e, P0, c);
    let middle = kit::put_on_top(e, P0, b);
    let highest = kit::put_on_top(e, P0, a);
    let named = in_hand(e, P0, index::SHOCK).unwrap();
    kit::float(e, P0, &[(ManaColor::Red, 2)]);
    let spell = pay::cast_as(e, P0, card(), CastModeKind::Normal);
    let (_, prompt, count, options) = pay::asked(e);
    assert_eq!((prompt, count), (ChoicePrompt::CostExile, (0, 1)));
    assert_eq!(options, [named]);
    kit::choose(e, &[named]);
    pay::say(e, 3);
    pay::is_cast(e, P0, spell);
    kit::settle(e);
    for id in [highest, middle, lowest] {
        assert_eq!(kit::zone_of(e, id), Zone::Exile);
    }
    [highest, middle, lowest]
}

/// "You may play up to two of those cards": a land counts, and after the
/// second the third stays where it is.
#[test]
fn two_of_three_are_played_and_no_more() {
    let hand = [card(), index::SHOCK];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let [land, bears, elves] =
        exile_three(&mut e, [forest(), index::GRIZZLY_BEARS, llanowar_elves()]);
    e.apply(P0, PlayerAction::PlayLand { card: land })
        .expect("one of them, a land");
    kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    e.apply(P0, PlayerAction::CastSpell { card: bears })
        .expect("the second");
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Battlefield);
    assert!(
        e.apply(P0, PlayerAction::CastSpell { card: elves })
            .is_err(),
        "a third is none of up to two"
    );
    assert_eq!(kit::zone_of(&e, elves), Zone::Exile);
}

/// "Until the end of your next turn": one now, one in the next turn, and
/// none after it.
#[test]
fn the_second_may_wait_for_the_next_turn() {
    let hand = [card(), index::SHOCK];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let [bears, elves, more] = exile_three(
        &mut e,
        [index::GRIZZLY_BEARS, llanowar_elves(), llanowar_elves()],
    );
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    e.apply(P0, PlayerAction::CastSpell { card: bears })
        .expect("the first");
    kit::settle(&mut e);
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    e.apply(P0, PlayerAction::CastSpell { card: elves })
        .expect("the second");
    kit::settle(&mut e);
    assert!(e.apply(P0, PlayerAction::CastSpell { card: more }).is_err());
}

/// The permission is gone after that turn, used or not.
#[test]
fn it_ends_with_the_next_turn() {
    let hand = [card(), index::SHOCK];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let [bears, ..] = exile_three(
        &mut e,
        [index::GRIZZLY_BEARS, llanowar_elves(), llanowar_elves()],
    );
    kit::next_main(&mut e, P0);
    kit::next_main(&mut e, P1);
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    assert!(
        e.apply(P0, PlayerAction::CastSpell { card: bears })
            .is_err()
    );
}
