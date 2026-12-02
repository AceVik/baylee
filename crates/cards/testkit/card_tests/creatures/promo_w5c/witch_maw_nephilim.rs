//! `cards/sets/2006/src/gpt/witch_maw_nephilim.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn witch_maw_nephilim() -> CardIndex {
    card_index("26edbbb8-331e-42a6-a550-acc7e9efb32c")
}

#[test]
fn witch_maw_nephilim_grows_on_spells_and_gains_trample_at_ten_power() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), serra_angel()],
        &[
            witch_maw_nephilim(),
            index::ORNITHOPTER,
            index::MEMNITE,
            giant_growth(),
            giant_growth(),
            index::ORNITHOPTER,
            index::MEMNITE,
        ],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Green, 3),
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
        ],
    );
    cast_with_floating(&mut e, lk::P0, witch_maw_nephilim());
    lk::settle(&mut e);
    let neph = lk::obj(&e, lk::P0, witch_maw_nephilim());
    assert_eq!(pt(&e, neph), (1, 1));

    // Declining the optional trigger on the first spell keeps power at 1.
    cast_with_floating(&mut e, lk::P0, index::ORNITHOPTER);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, neph, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, neph), (1, 1));

    // Accepting two triggers puts four +1/+1 counters on Witch-Maw (5/5).
    cast_with_floating(&mut e, lk::P0, index::MEMNITE);
    lk::settle(&mut e);
    lk::cast_at(&mut e, lk::P0, giant_growth(), &[neph], &[]);
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(pt(&e, neph), (5, 5));

    // With power 5 (< 10), attacking does not grant trample.
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    let _ = lk::attack(&mut e, &[neph]);
    assert!(!keywords(&e, neph).contains(KeywordSet::TRAMPLE));
    lk::block(&mut e, &[(bear, neph)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 20);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());

    // Cast three more spells to reach 11/11 (+10 counters), then attack with trample.
    cast_with_floating(&mut e, lk::P0, index::ORNITHOPTER);
    lk::settle(&mut e);
    cast_with_floating(&mut e, lk::P0, index::MEMNITE);
    lk::settle(&mut e);
    lk::cast_at(&mut e, lk::P0, giant_growth(), &[neph], &[]);
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(pt(&e, neph), (11, 11));

    let angel = lk::obj(&e, lk::P1, serra_angel());
    let _ = lk::attack(&mut e, &[neph]);
    assert!(keywords(&e, neph).contains(KeywordSet::TRAMPLE));
    lk::block(&mut e, &[(angel, neph)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 13, "7 trample damage over 4/4 Angel");

    reach_their_main_phase(&mut e, lk::P1);
    assert!(
        !keywords(&e, neph).contains(KeywordSet::TRAMPLE),
        "trample wore off at end of turn"
    );
}
