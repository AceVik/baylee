//! Kaho, Minamo Historian — {2}{U}{U} — Legendary Creature — Human Wizard (2/2)
//! "When Kaho enters, search your library for up to three instant cards, exile them,
//!  then shuffle. {X}, {T}: You may cast a spell with mana value X from among cards
//!  exiled with Kaho without paying its mana cost."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn kaho_minamo_historian() -> CardIndex {
    card_index("395a7bd6-7c2d-448e-842c-ca53256d7008")
}

fn disenchant() -> CardIndex {
    card_index("a7e97fa9-4b72-4548-b854-5be5f18a6f1a")
}

#[test]
fn kaho_exiles_up_to_three_instants_and_casts_exact_mana_value_free() {
    let mut e = lk::game(
        33,
        &[],
        &[sol_ring()],
        &[
            kaho_minamo_historian(),
            lightning_bolt(),
            disenchant(),
            savannah_lions(),
        ],
        &[],
    );
    let bolt = hand_to_library_top(&mut e, lk::P0, lightning_bolt());
    let dis = hand_to_library_top(&mut e, lk::P0, disenchant());
    let lions = hand_to_library_top(&mut e, lk::P0, savannah_lions());
    let ring = lk::obj(&e, lk::P1, sol_ring());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, kaho_minamo_historian());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("expected Kaho search prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&bolt));
    assert!(options.contains(&dis));
    assert!(!options.contains(&lions));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bolt, dis],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Exile);
    assert_eq!(lk::zone_of(&e, dis), Zone::Exile);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, lk::P0, kaho_minamo_historian(), 1);
    e.apply(lk::P0, PlayerAction::ChooseNumber(1)).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("expected PlayFromExile choice, got {:?}", e.pending());
    };
    assert_eq!(options, vec![bolt]);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bolt],
        },
    )
    .unwrap();
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
    assert!(in_graveyard(&e, lk::P0, lightning_bolt()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, kaho_minamo_historian(), 1);
    e.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("expected Disenchant choice, got {:?}", e.pending());
    };
    assert_eq!(options, vec![dis]);
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![dis] })
        .unwrap();
    lk::aim(&mut e, &[ring], &[]);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P1, sol_ring()).is_some());
}
