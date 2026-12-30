//! `cards/lands/fetch/axgard_armory.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

/// Axgard Armory prints `This land enters tapped`, `{{T}}: Add {{W}}`, and
/// `{{1}}{{R}}{{R}}{{W}}, {{T}}, Sacrifice this land: Search your library for an Aura card and/or an Equipment card, reveal them, put them into your hand, then shuffle.`
/// The card is marked `Coverage::Implemented`.
/// When played, it enters tapped, untaps on the subsequent turn, and sacrifices with floating mana to search the library for an Equipment card into hand.
#[test]
fn axgard_armory_enters_tapped_and_sacrifices_to_search_equipment() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, lightning_greaves())
        .battlefield(0, &[mountain(), mountain(), plains(), forest()])
        .hand(0, &[axgard_armory()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let armory = play_land(&mut engine, p0, axgard_armory());
    assert!(entered_tapped(&engine, armory));

    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    assert!(!is_tapped(&engine, armory));

    tap_mana_except(&mut engine, p0, armory);
    activate(&mut engine, p0, axgard_armory(), 1);
    assert!(in_graveyard(&engine, p0, axgard_armory()).is_some());

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });

    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected library search prompt");
    };
    assert!(!options.is_empty());
    let chosen = options[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![chosen],
            },
        )
        .unwrap();

    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(chosen).unwrap().zone, Zone::Hand);
}

#[test]
fn axgard_armory_never_finds_two_equipment() {
    use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
    for revision in [8, baylee_core::preset::RULES_REVISION] {
        let mut e = Duel::new(SEED, lightning_greaves())
            .battlefield(0, &[axgard_armory()])
            .house_rules(baylee_core::preset::HouseRules {
                rules_revision: revision,
                ..baylee_core::preset::HouseRules::default()
            })
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        lk::float(&mut e, P0, &[(ManaColor::Red, 3), (ManaColor::White, 1)]);
        activate(&mut e, P0, axgard_armory(), 1);
        lk::go_on(&mut e);
        let Pending::ChooseCards { options, .. } = e.pending() else {
            panic!("expected an Equipment search, got {:?}", e.pending());
        };
        let two = options[..2].to_vec();
        let first = two[0];
        let attempt = e.apply(P0, PlayerAction::ChooseObjects { objects: two });
        assert_eq!(attempt.is_err(), revision >= 9, "{attempt:?}");
        if revision >= 9 {
            lk::choose(&mut e, &[first]);
        }
        pass_until(&mut e, stack_is_empty);
        assert_eq!(lk::zone_of(&e, first), Zone::Hand);
    }
}

#[test]
fn axgard_armory_can_find_one_aura_and_one_equipment() {
    use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
    use baylee_core::generated::index::PACIFISM;
    let mut e = lk::game_now(
        SEED,
        &[axgard_armory()],
        &[],
        &[PACIFISM, lightning_greaves()],
        &[],
    );
    let aura = lk::put_on_top(&mut e, P0, PACIFISM);
    let equipment = lk::put_on_top(&mut e, P0, lightning_greaves());
    lk::float(&mut e, P0, &[(ManaColor::Red, 3), (ManaColor::White, 1)]);
    activate(&mut e, P0, axgard_armory(), 1);
    lk::go_on(&mut e);
    lk::choose(&mut e, &[aura]);
    assert_eq!(lk::zone_of(&e, aura), Zone::Library);
    lk::choose(&mut e, &[equipment]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(lk::zone_of(&e, aura), Zone::Hand);
    assert_eq!(lk::zone_of(&e, equipment), Zone::Hand);
}
