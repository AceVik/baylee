//! `crates/cards/sets/2005/src/psal/thallid_germinator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

fn thallid_germinator() -> CardIndex {
    card_index("262bc269-3e70-46ae-b0a3-5f8030a6971a")
}

fn next_p0_upkeep(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| e.state().turn.active == lk::P1);
    pass_until(e, |e| {
        e.state().turn.active == lk::P0 && e.state().turn.step == Step::Upkeep
    });
    pass_until(e, stack_is_empty);
}

/// Thallid Germinator ({2}{G} 2/2 Fungus):
/// "At the beginning of your upkeep, put a spore counter on this creature."
/// "Remove three spore counters from this creature: Create a 1/1 green
/// Saproling creature token."
/// "Sacrifice a Saproling: Target creature gets +1/+1 until end of turn."
#[test]
fn thallid_germinator_grows_spores_makes_saproling_and_sacrifices_to_pump() {
    let mut e = lk::game(
        SEED,
        &[thallid_germinator(), index::GRIZZLY_BEARS],
        &[],
        &[],
        &[],
    );
    let germinator = lk::obj(&e, lk::P0, thallid_germinator());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let spore = baylee_cards_dsl::counters::SPORE;

    assert_eq!(counters_on(&e, germinator, spore), 1);
    next_p0_upkeep(&mut e);
    next_p0_upkeep(&mut e);
    reach_main_phase(&mut e, lk::P0);
    assert_eq!(counters_on(&e, germinator, spore), 3);

    // Ability 1: remove 3 spore counters -> create 1/1 green Saproling token.
    lk::use_ability(&mut e, lk::P0, thallid_germinator(), 1, &[], &[]);
    assert_eq!(counters_on(&e, germinator, spore), 0);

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

    // Ability 2: Sacrifice a Saproling -> target creature gets +1/+1 until EOT.
    activate(&mut e, lk::P0, thallid_germinator(), 2);
    lk::aim(&mut e, &[bears], &[]);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![saproling]);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![saproling],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(pt(&e, bears), (3, 3));
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, bears), (2, 2), "pump expires at end of turn");
}
