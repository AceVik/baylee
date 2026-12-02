//! `cards/sets/2008/src/ala/mycoloth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

fn mycoloth() -> CardIndex {
    card_index("d7fd16ce-282d-49cd-b2b4-0d25935e7a72")
}

#[test]
fn mycoloth_devours_two_per_creature_and_makes_saprolings_each_upkeep() {
    let mut e = lk::game(
        SEED,
        &[llanowar_elves(), grizzly_bears()],
        &[],
        &[mycoloth()],
        &[],
    );
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, lk::P0, mycoloth());
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Devour { factor: 2 },
                ..
            }
        )
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![elf, bear],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let mycoloth_id = lk::obj(&e, lk::P0, mycoloth());
    assert_eq!(counters_on(&e, mycoloth_id, CounterKind::P1P1), 4);
    assert_eq!(pt(&e, mycoloth_id), (8, 8));
    assert!(in_graveyard(&e, lk::P0, llanowar_elves()).is_some());
    assert!(in_graveyard(&e, lk::P0, grizzly_bears()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let saprolings = e
        .state()
        .battlefield_view()
        .iter()
        .filter(|id| {
            e.state().object(**id).is_some_and(|o| {
                o.controller == lk::P0
                    && o.token.is_some()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::SAPROLING)
            })
        })
        .count();
    assert_eq!(saprolings, 4);
}
