//! `cards/instants/promo_w1b/psychic_puppetry.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn psychic_puppetry() -> CardIndex {
    card_index("8d3c4e50-6709-42f9-97e7-3165ee501684")
}

#[test]
fn psychic_puppetry_taps_untaps_and_allows_declining() {
    let mut engine = lk::game(
        SEED,
        &[mountain()],
        &[grizzly_bears()],
        &[psychic_puppetry(), psychic_puppetry(), psychic_puppetry()],
        &[],
    );
    let mtn = lk::obj(&engine, lk::P0, mountain());
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());

    // Tap untapped Mountain.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, psychic_puppetry());
    if matches!(
        engine.pending(),
        Pending::ChooseCards {
            prompt: ChoicePrompt::Splice,
            ..
        }
    ) {
        engine
            .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
    }
    lk::aim(&mut engine, &[mtn], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, true);
    lk::settle(&mut engine);
    assert!(lk::tapped(&engine, mtn));

    // Untap tapped Mountain.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, psychic_puppetry());
    if matches!(
        engine.pending(),
        Pending::ChooseCards {
            prompt: ChoicePrompt::Splice,
            ..
        }
    ) {
        engine
            .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
    }
    lk::aim(&mut engine, &[mtn], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, true);
    lk::settle(&mut engine);
    assert!(!lk::tapped(&engine, mtn));

    // Decline ("You may") leaves target untouched.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, psychic_puppetry());
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, false);
    lk::settle(&mut engine);
    assert!(!lk::tapped(&engine, bears));
}

#[test]
fn psychic_puppetry_splices_onto_arcane_and_stays_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[index::REACH_THROUGH_MISTS, psychic_puppetry()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let puppetry = in_hand(&engine, lk::P0, psychic_puppetry()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, index::REACH_THROUGH_MISTS);
    let Pending::ChooseCards {
        prompt: ChoicePrompt::Splice,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Splice prompt");
    };
    assert!(options.contains(&puppetry));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![puppetry],
            },
        )
        .unwrap();
    if matches!(
        engine.pending(),
        Pending::ChooseCards {
            prompt: ChoicePrompt::Splice,
            ..
        }
    ) {
        engine
            .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
    }
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, true);
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P0, psychic_puppetry()).is_some());
    assert!(in_graveyard(&engine, lk::P0, index::REACH_THROUGH_MISTS).is_some());
    assert!(lk::tapped(&engine, bears));
}
