//! `crates/cards/sets/2005/src/psal/sporesower_thallid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

fn sporesower_thallid() -> CardIndex {
    card_index("dd840d84-bc4a-4420-b8ac-99093a5aa253")
}

fn next_p0_upkeep(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| e.state().turn.active == lk::P1);
    pass_until(e, |e| {
        e.state().turn.active == lk::P0 && e.state().turn.step == Step::Upkeep
    });
    pass_until(e, stack_is_empty);
}

/// Sporesower Thallid ({2}{G}{G} 4/4 Fungus):
/// "At the beginning of your upkeep, put a spore counter on each Fungus you
/// control."
/// "Remove three spore counters from this creature: Create a 1/1 green
/// Saproling creature token."
#[test]
fn sporesower_thallid_distributes_spores_to_your_fungi_and_makes_saprolings() {
    let mut e = lk::game(
        SEED,
        &[sporesower_thallid(), index::FUNGUSAUR, index::GRIZZLY_BEARS],
        &[index::FUNGUSAUR],
        &[],
        &[],
    );
    let sporesower = lk::obj(&e, lk::P0, sporesower_thallid());
    let my_fungus = lk::obj(&e, lk::P0, index::FUNGUSAUR);
    let my_bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let their_fungus = lk::obj(&e, lk::P1, index::FUNGUSAUR);
    let spore = baylee_cards_dsl::counters::SPORE;

    // Turn 1 upkeep: both of your Fungi get 1 spore counter; non-Fungus & opponent's Fungus get 0.
    assert_eq!(counters_on(&e, sporesower, spore), 1);
    assert_eq!(counters_on(&e, my_fungus, spore), 1);
    assert_eq!(counters_on(&e, my_bears, spore), 0);
    assert_eq!(counters_on(&e, their_fungus, spore), 0);

    // Two more P0 upkeeps -> Sporesower reaches 3 spore counters; ability 0 makes a Saproling.
    next_p0_upkeep(&mut e);
    next_p0_upkeep(&mut e);
    reach_main_phase(&mut e, lk::P0);
    assert_eq!(counters_on(&e, sporesower, spore), 3);
    assert_eq!(counters_on(&e, my_fungus, spore), 3);

    lk::use_ability(&mut e, lk::P0, sporesower_thallid(), 0, &[], &[]);
    assert_eq!(counters_on(&e, sporesower, spore), 0);

    let saproling = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P0
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::SAPROLING)
            })
        })
        .expect("Saproling token created");
    assert_eq!(pt(&e, saproling), (1, 1));
}
