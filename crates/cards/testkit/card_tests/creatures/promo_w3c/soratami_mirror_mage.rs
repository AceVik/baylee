//! Soratami Mirror-Mage — {3}{U} — Creature — Moonfolk Wizard (2/1)
//! "Flying; {3}, Return three lands you control to their owners' hands: Return target
//!  creature to its owner's hand."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn soratami_mirror_mage() -> CardIndex {
    card_index("03e1cdd5-b687-4dc0-967e-244b70f5ed15")
}

#[test]
fn soratami_mirror_mage_bounces_three_lands_to_bounce_target_creature() {
    let mut e_short = lk::game(
        46,
        &[soratami_mirror_mage(), island(), plains()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    lk::float(&mut e_short, lk::P0, &[(ManaColor::Colorless, 3)]);
    assert!(!lk::offered(&e_short, soratami_mirror_mage(), lk::P0, 0));

    let mut e = lk::game(
        47,
        &[soratami_mirror_mage(), island(), plains(), mountain()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let mage = lk::obj(&e, lk::P0, soratami_mirror_mage());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let lands = [
        lk::obj(&e, lk::P0, island()),
        lk::obj(&e, lk::P0, plains()),
        lk::obj(&e, lk::P0, mountain()),
    ];
    assert!(keywords(&e, mage).contains(KeywordSet::FLYING));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    activate(&mut e, lk::P0, soratami_mirror_mage(), 0);
    lk::aim(&mut e, &[bears], &[]);
    for land in lands {
        let Pending::ChooseCards { player, .. } = e.pending().clone() else {
            panic!("expected land return prompt, got {:?}", e.pending());
        };
        assert_eq!(player, lk::P0);
        e.apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![land],
            },
        )
        .unwrap();
    }
    lk::settle(&mut e);

    assert!(in_hand(&e, lk::P0, island()).is_some());
    assert!(in_hand(&e, lk::P0, plains()).is_some());
    assert!(in_hand(&e, lk::P0, mountain()).is_some());
    assert!(in_hand(&e, lk::P1, grizzly_bears()).is_some());
}
