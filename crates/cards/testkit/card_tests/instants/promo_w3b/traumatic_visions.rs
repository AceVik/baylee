//! `Traumatic Visions` — `{3}{U}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn traumatic_visions() -> CardIndex {
    card_index("a30724f0-d174-408e-8baf-4bba3cbc45b5")
}

/// Oracle: "Counter target spell.
/// Basic landcycling {1}{U}"
#[test]
fn traumatic_visions_counters_target_spell_from_stack() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[traumatic_visions()])
        .hand(1, &[index::GRIZZLY_BEARS])
        .battlefield(0, &[island(), island(), island(), island(), island()])
        .battlefield(1, &[forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    cast_from_hand(&mut engine, p1, index::GRIZZLY_BEARS);
    let bears_spell = on_stack(&engine, index::GRIZZLY_BEARS).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );

    cast_from_hand(&mut engine, p0, traumatic_visions());
    aim_at(&mut engine, p0, bears_spell);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, bears_spell),
        Zone::Graveyard
    );
    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_none());
}

#[test]
fn traumatic_visions_basic_landcycling_searches_basic_land_into_hand() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[traumatic_visions(), badlands(), plains(), island()])
        .battlefield(0, &[island(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib = partials_w1b_kit::replace_library(&mut engine, p0, &[badlands(), plains(), island()]);
    let bad = lib[0];
    let basic_p = lib[1];

    tap_all_mana(&mut engine, p0);
    let tv_hand = in_hand(&engine, p0, traumatic_visions()).unwrap();
    let ab = partials_w1b_kit::offered(&engine, tv_hand)[0];
    partials_w1b_kit::activate_object(&mut engine, p0, tv_hand, ab);
    assert_eq!(partials_w1b_kit::zone_of(&engine, tv_hand), Zone::Graveyard);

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
        panic!("expected SearchLibrary prompt");
    };
    assert!(!options.contains(&bad), "nonbasic Badlands excluded");
    assert!(options.contains(&basic_p), "basic Plains offered");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![basic_p],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, basic_p), Zone::Hand);
}
