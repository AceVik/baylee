//! Darksteel Reactor: a counter each upkeep, and the game at the twentieth.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("bc483bab-14fb-498d-9310-9c070766c7ae")
}

/// "At the beginning of your upkeep, you may put a charge counter on this artifact. When this
/// artifact has twenty or more charge counters on it, you win the game."
#[test]
fn the_twentieth_counter_wins_in_the_upkeep_it_comes() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let reactor = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, reactor, CounterKind::Charge, 18);

    assert_eq!(
        kit::until_asked(&mut e),
        P0,
        "the owner may, in their own upkeep"
    );
    kit::yes_no(&mut e, false);
    kit::to_step(&mut e, P0, Step::Main);
    assert_eq!(charges(&e, reactor), 18, "declined");

    kit::until_asked(&mut e);
    kit::yes_no(&mut e, true);
    kit::to_step(&mut e, P0, Step::Main);
    assert_eq!(charges(&e, reactor), 19, "nineteen do nothing");

    kit::until_asked(&mut e);
    kit::yes_no(&mut e, true);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::GameOver(_)));
    let Pending::GameOver(result) = e.pending() else {
        unreachable!()
    };
    assert_eq!(result.winner, Some(baylee_engine::win::Victor::Player(P0)));
}

fn charges(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    e.state()
        .object(id)
        .unwrap()
        .counters
        .get(CounterKind::Charge)
}
