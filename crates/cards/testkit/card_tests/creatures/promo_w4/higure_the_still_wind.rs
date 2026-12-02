//! `cards/creatures/promo_w4/higure_the_still_wind.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn higure_the_still_wind() -> CardIndex {
    card_index("01197456-62f1-4bc0-9f2f-127f97f9b05d")
}

/// Higure, the Still Wind ({3}{U}{U} 3/4 Legendary Human Ninja):
/// "Ninjutsu {2}{U}{U}"
/// "Whenever Higure deals combat damage to a player, you may search your
/// library for a Ninja card, reveal it, put it into your hand, then shuffle."
/// "{2}: Target Ninja creature can't be blocked this turn."
#[test]
fn higure_ninjutsus_in_and_tutors_a_ninja_on_combat_damage() {
    let mut e = Duel::new(SEED, index::FANG_OF_SHIGEKI)
        .battlefield(0, &[ornithopter()])
        .hand(0, &[higure_the_still_wind()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let thopter = lk::obj(&e, lk::P0, ornithopter());
    let _offer = lk::attack(&mut e, &[thopter]);
    lk::block(&mut e, &[]);

    // Activate Ninjutsu {2}{U}{U} (ability 0 from hand) returning unblocked Ornithopter.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Blue, 2)],
    );
    activate(&mut e, lk::P0, higure_the_still_wind(), 0);
    let Pending::ChooseCards {
        player,
        prompt: ChoicePrompt::CostReturn,
        options,
        ..
    } = e.pending().clone()
    else {
        panic!("expected CostReturn prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&thopter));
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![thopter],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(lk::zone_of(&e, thopter), Zone::Hand);
    let higure = lk::obj(&e, lk::P0, higure_the_still_wind());
    assert_eq!(pt(&e, higure), (3, 4));
    assert!(lk::tapped(&e, higure));

    // Combat damage trigger: accept YesNo, then search library for a Ninja card.
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    let Pending::ChooseCards {
        player,
        options,
        prompt,
        ..
    } = e.pending().clone()
    else {
        panic!("expected SearchLibrary prompt, got {:?}", e.pending());
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    let found = options[0];
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![found],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(lk::zone_of(&e, found), Zone::Hand);
}

#[test]
fn higure_makes_target_ninja_unblockable_until_end_of_turn() {
    let mut e = lk::game(
        SEED,
        &[higure_the_still_wind(), grizzly_bears()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let higure = lk::obj(&e, lk::P0, higure_the_still_wind());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, higure_the_still_wind(), 2);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Ninja target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&higure));
    assert!(
        !options.contains(&my_bear),
        "only Ninja creatures can be targeted"
    );
    lk::aim(&mut e, &[higure], &[]);
    lk::settle(&mut e);

    assert!(keywords(&e, higure).contains(KeywordSet::UNBLOCKABLE));
    let offer = lk::attack(&mut e, &[higure]);
    assert!(!lk::may_block(&offer, opp_bear, higure));
}
