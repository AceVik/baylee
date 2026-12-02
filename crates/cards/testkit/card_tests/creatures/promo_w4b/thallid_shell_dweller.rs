//! `crates/cards/sets/2005/src/psal/thallid_shell_dweller.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

fn thallid_shell_dweller() -> CardIndex {
    card_index("481e3a30-fbe9-4ed3-a982-8a73f0dca33b")
}

fn next_p0_upkeep(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| e.state().turn.active == lk::P1);
    pass_until(e, |e| {
        e.state().turn.active == lk::P0 && e.state().turn.step == Step::Upkeep
    });
    pass_until(e, stack_is_empty);
}

/// Thallid Shell-Dweller ({1}{G} 0/5 Fungus):
/// "Defender."
/// "At the beginning of your upkeep, put a spore counter on this creature."
/// "Remove three spore counters from this creature: Create a 1/1 green
/// Saproling creature token."
#[test]
fn thallid_shell_dweller_defends_and_spends_three_spores_for_a_saproling() {
    let mut e = lk::game(SEED, &[thallid_shell_dweller()], &[], &[], &[]);
    let dweller = lk::obj(&e, lk::P0, thallid_shell_dweller());
    let spore = baylee_cards_dsl::counters::SPORE;

    // Defender prevents attacking.
    assert!(keywords(&e, dweller).contains(KeywordSet::DEFENDER));
    assert!(!lk::attackers_offered(&mut e).contains(&dweller));

    // Grows spore counters on your upkeep, not opponent's.
    assert_eq!(counters_on(&e, dweller, spore), 1);
    next_p0_upkeep(&mut e);
    assert_eq!(counters_on(&e, dweller, spore), 2);
    reach_main_phase(&mut e, lk::P0);
    assert!(!lk::offered(&e, thallid_shell_dweller(), lk::P0, 1));

    next_p0_upkeep(&mut e);
    reach_main_phase(&mut e, lk::P0);
    assert_eq!(counters_on(&e, dweller, spore), 3);

    lk::use_ability(&mut e, lk::P0, thallid_shell_dweller(), 1, &[], &[]);
    assert_eq!(counters_on(&e, dweller, spore), 0);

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
