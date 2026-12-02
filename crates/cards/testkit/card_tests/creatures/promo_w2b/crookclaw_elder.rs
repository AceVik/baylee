//! `crates/cards/sets/2003/src/lgn/crookclaw_elder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn crookclaw_elder() -> CardIndex {
    card_index("9b851461-d258-41c4-bd0a-d24d5f1be6b2")
}

/// Crookclaw Elder ({5}{U} 3/2 Bird Wizard, Flying):
/// "Tap two untapped Birds you control: Draw a card."
/// "Tap two untapped Wizards you control: Target creature gains flying until end of turn."
#[test]
fn crookclaw_elder_taps_two_birds_to_draw_and_two_wizards_to_grant_flying() {
    // Only 1 Bird/Wizard (Elder alone): neither ability is offered.
    let e_alone = lk::game(SEED, &[crookclaw_elder()], &[], &[], &[]);
    assert!(!lk::offered(&e_alone, crookclaw_elder(), lk::P0, 0));
    assert!(!lk::offered(&e_alone, crookclaw_elder(), lk::P0, 1));

    // Bird ability (0): tap Elder + Suntail Hawk -> draws 1 card.
    let mut e_bird = lk::game(
        SEED,
        &[crookclaw_elder(), index::SUNTAIL_HAWK],
        &[],
        &[],
        &[],
    );
    let elder_b = lk::obj(&e_bird, lk::P0, crookclaw_elder());
    let hawk = lk::obj(&e_bird, lk::P0, index::SUNTAIL_HAWK);
    assert!(keywords(&e_bird, elder_b).contains(KeywordSet::FLYING));

    activate(&mut e_bird, lk::P0, crookclaw_elder(), 0);
    let Pending::ChooseCards {
        options, min, max, ..
    } = e_bird.pending().clone()
    else {
        panic!("expected Bird tap choice, got {:?}", e_bird.pending());
    };
    assert_eq!((min, max), (2, 2));
    assert!(options.contains(&elder_b) && options.contains(&hawk));
    e_bird
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![elder_b, hawk],
            },
        )
        .unwrap();
    lk::settle(&mut e_bird);
    assert!(lk::tapped(&e_bird, elder_b) && lk::tapped(&e_bird, hawk));
    assert_eq!(hand_size(&e_bird, lk::P0), 1);

    // Wizard ability (1): tap Elder + Fugitive Wizard -> Grizzly Bears gains flying until EOT.
    let mut e_wiz = lk::game(
        SEED,
        &[
            crookclaw_elder(),
            index::FUGITIVE_WIZARD,
            index::GRIZZLY_BEARS,
        ],
        &[],
        &[],
        &[],
    );
    let elder_w = lk::obj(&e_wiz, lk::P0, crookclaw_elder());
    let wiz = lk::obj(&e_wiz, lk::P0, index::FUGITIVE_WIZARD);
    let bears = lk::obj(&e_wiz, lk::P0, index::GRIZZLY_BEARS);
    assert!(!keywords(&e_wiz, bears).contains(KeywordSet::FLYING));

    activate(&mut e_wiz, lk::P0, crookclaw_elder(), 1);
    lk::aim(&mut e_wiz, &[bears], &[]);
    e_wiz
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![elder_w, wiz],
            },
        )
        .unwrap();
    lk::settle(&mut e_wiz);

    assert!(lk::tapped(&e_wiz, elder_w) && lk::tapped(&e_wiz, wiz));
    assert!(keywords(&e_wiz, bears).contains(KeywordSet::FLYING));

    reach_their_main_phase(&mut e_wiz, lk::P1);
    assert!(!keywords(&e_wiz, bears).contains(KeywordSet::FLYING));
}
