//! Not Forgotten: a card from any graveyard, to the end of the library its
//! caster chooses.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e0fa6d08-1808-4a29-b1e4-5cec9d31d798")
}

/// Casts it at the Bears in `seat`'s graveyard and takes the `end`-th choice.
fn remember(seat: PlayerId, end: usize) -> (Engine<RegistryLookup>, ObjectId) {
    let bears = [index::GRIZZLY_BEARS];
    let (mine, theirs): (&[_], &[_]) = if seat == P0 {
        (&bears, &[])
    } else {
        (&[], &bears)
    };
    let hand = [&[card()], mine].concat();
    let mut e = kit::game_now(SEED, &[], &[], &hand, theirs);
    let bears = kit::into_graveyard(&mut e, seat, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[bears], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(
        (player, options.len()),
        (P0, 2),
        "your choice, not the owner's"
    );
    e.apply(P0, PlayerAction::ChooseMode(end)).unwrap();
    kit::settle(&mut e);
    (e, bears)
}

#[test]
fn it_goes_to_the_chosen_end_of_its_owners_library() {
    for seat in [P0, P1] {
        let (e, bears) = remember(seat, 0);
        assert_eq!(kit::top_of(&e, seat, 1), [bears]);
        let (e, bears) = remember(seat, 1);
        let library = e.state().zones.list(ZoneLocation::Library(seat));
        assert_eq!(library.first(), Some(&bears), "under everything else");
        let [spirit] = tokens_of(&e, P0)[..] else {
            panic!("one Spirit of yours")
        };
        assert_eq!(pt(&e, spirit), (1, 1));
        assert!(keywords(&e, spirit).contains(KeywordSet::FLYING));
    }
}
