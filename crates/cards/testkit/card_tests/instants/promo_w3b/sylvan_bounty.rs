//! `Sylvan Bounty` — `{5}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sylvan_bounty() -> CardIndex {
    card_index("c20635d2-20e9-48f7-88f0-6de0f953bb08")
}

/// Oracle: "Target player gains 8 life.
/// Basic landcycling {1}{G} ({1}{G}, Discard this card: Search your library for a
/// basic land card, reveal it, put it into your hand, then shuffle.)"
#[test]
fn sylvan_bounty_gains_eight_life_for_target_player() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[sylvan_bounty()])
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), forest(), forest()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, sylvan_bounty());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 28);
    assert_eq!(life_of(&engine, p1), 20);
}

#[test]
fn sylvan_bounty_basic_landcycling_finds_basic_land_into_hand() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[sylvan_bounty()])
        .battlefield(0, &[forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib = partials_w1b_kit::replace_library(&mut engine, p0, &[badlands(), swamp(), forest()]);
    let bad = lib[0];
    let basic_s = lib[1];

    tap_all_mana(&mut engine, p0);
    let card_in_hand = in_hand(&engine, p0, sylvan_bounty()).unwrap();
    let ab = partials_w1b_kit::offered(&engine, card_in_hand)[0];
    partials_w1b_kit::activate_object(&mut engine, p0, card_in_hand, ab);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, card_in_hand),
        Zone::Graveyard
    );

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
    assert!(!options.contains(&bad), "nonbasic Badlands excluded");
    assert!(options.contains(&basic_s), "basic Swamp offered");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![basic_s],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, basic_s), Zone::Hand);
}
