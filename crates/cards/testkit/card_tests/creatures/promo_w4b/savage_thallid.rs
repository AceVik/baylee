//! `crates/cards/sets/2005/src/psal/savage_thallid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

fn savage_thallid() -> CardIndex {
    card_index("309a57cb-cc08-4892-bc63-c424ca9c5b43")
}

fn next_p0_upkeep(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| e.state().turn.active == lk::P1);
    pass_until(e, |e| {
        e.state().turn.active == lk::P0 && e.state().turn.step == Step::Upkeep
    });
    pass_until(e, stack_is_empty);
}

/// Savage Thallid ({3}{G}{G} 5/2 Fungus):
/// "At the beginning of your upkeep, put a spore counter on this creature."
/// "Remove three spore counters from this creature: Create a 1/1 green
/// Saproling creature token."
/// "Sacrifice a Saproling: Regenerate target Fungus."
#[test]
fn savage_thallid_grows_spores_makes_saproling_and_regenerates_fungus() {
    let mut e = lk::game(
        SEED,
        &[savage_thallid(), index::GRIZZLY_BEARS],
        &[],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let thallid = lk::obj(&e, lk::P0, savage_thallid());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let spore = baylee_cards_dsl::counters::SPORE;

    // Already got 1 spore counter on turn 1 upkeep.
    assert_eq!(counters_on(&e, thallid, spore), 1);
    assert!(!lk::offered(&e, savage_thallid(), lk::P0, 1));

    // Opponent's upkeep adds none; two more P0 upkeeps reach 3 spore counters.
    next_p0_upkeep(&mut e);
    assert_eq!(counters_on(&e, thallid, spore), 2);
    reach_main_phase(&mut e, lk::P0);
    assert!(!lk::offered(&e, savage_thallid(), lk::P0, 1));

    next_p0_upkeep(&mut e);
    reach_main_phase(&mut e, lk::P0);
    assert_eq!(counters_on(&e, thallid, spore), 3);

    // Ability 1: remove 3 spore counters -> create 1/1 green Saproling token.
    lk::use_ability(&mut e, lk::P0, savage_thallid(), 1, &[], &[]);
    assert_eq!(counters_on(&e, thallid, spore), 0);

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

    // Ability 2: Sacrifice Saproling -> Regenerate target Fungus (excludes non-Fungus Bears).
    activate(&mut e, lk::P0, savage_thallid(), 2);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&thallid));
    assert!(!options.contains(&bears), "non-Fungus excluded");
    lk::aim(&mut e, &[thallid], &[]);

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

    // Lethal Lightning Bolt is replaced by regeneration shield.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[thallid], &[]);
    assert_eq!(lk::zone_of(&e, thallid), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, thallid), 0);
}
