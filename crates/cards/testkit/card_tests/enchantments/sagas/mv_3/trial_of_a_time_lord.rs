//! Trial of a Time Lord: three creatures held until the Saga leaves, and a
//! vote that decides whether they ever come back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a5425d4f-cd6c-4240-89a4-dd13e0e1a95f")
}

/// Casts the Saga, exiles two creatures of seat 1 with its first chapters,
/// sets it to its last chapter and lets both seats vote.
#[track_caller]
fn trial(mine: usize, theirs: usize) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[bears], &[bears, giant], &[card()], &[]);
    let (own, first, second) = (
        kit::obj(&e, P0, bears),
        kit::obj(&e, P1, bears),
        kit::obj(&e, P1, giant),
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, card());
    for held in [first, second] {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            unreachable!()
        };
        assert!(!options.contains(&own), "a creature an opponent controls");
        kit::aim(&mut e, &[held], &[]);
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, held), Zone::Exile);
    }
    let saga = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, saga, CounterKind::Lore, 3);
    for _ in 0..2 {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        let Pending::ChooseCastMode { player, .. } = e.pending() else {
            unreachable!()
        };
        let player = *player;
        let ballot = if player == P0 { mine } else { theirs };
        e.apply(player, PlayerAction::ChooseMode(ballot)).unwrap();
    }
    (e, first, second)
}

/// "If guilty gets more votes, the owner of each card exiled with this Saga
/// puts that card on the bottom of their library."
#[test]
fn the_guilty_go_under_their_owner_s_library_in_the_owner_s_order() {
    let (mut e, first, second) = trial(1, 1);
    let owner = kit::arrange(&mut e, &[second, first]);
    assert_eq!(owner, P1, "their owner puts them there");
    kit::settle(&mut e);
    let library = e.state().zones.list(ZoneLocation::Library(P1));
    let mut under = library[..2].to_vec();
    under.sort_unstable();
    let mut both = vec![first, second];
    both.sort_unstable();
    assert_eq!(under, both, "the two lowest cards");
    assert!(
        on_battlefield(&e, P0, card()).is_none(),
        "the Saga was sacrificed after its last chapter"
    );
}

/// A tie is no majority: the Saga leaves, and what it held comes back.
#[test]
fn after_a_tie_both_come_back_with_the_saga_gone() {
    let (mut e, first, second) = trial(0, 1);
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P0, card()).is_none());
    for back in [first, second] {
        assert_eq!(kit::zone_of(&e, back), Zone::Battlefield);
        assert_eq!(e.state().object(back).unwrap().controller, P1);
    }
}
