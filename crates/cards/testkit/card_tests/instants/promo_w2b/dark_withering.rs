//! `cards/instants/promo_w2b/dark_withering.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn dark_withering() -> CardIndex {
    card_index("ac2720d2-b010-4fa9-8c94-b13680b75aac")
}

#[test]
fn dark_withering_destroys_nonblack_creature_and_supports_madness() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), scathe_zombies()],
        &[index::CAREFUL_STUDY, dark_withering()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let zombie = lk::obj(&engine, lk::P1, scathe_zombies());
    let withering = in_hand(&engine, lk::P0, dark_withering()).unwrap();

    // Cast Careful Study, floating {B} for Madness {B}, then discard Dark Withering into exile.
    lk::float(
        &mut engine,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Black, 1)],
    );
    cast_with_floating(&mut engine, lk::P0, index::CAREFUL_STUDY);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!();
    };
    let other = options.iter().copied().find(|&id| id != withering).unwrap();
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![withering, other],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: baylee_engine::choice::YesNoPrompt::Madness { .. },
                ..
            }
        )
    });
    engine.apply(lk::P0, PlayerAction::YesNo(true)).unwrap();

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected nonblack target choice");
    };
    assert!(options.contains(&bears));
    assert!(!options.contains(&zombie), "black creature excluded");
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, lk::P1, scathe_zombies()).is_some());
    assert!(in_graveyard(&engine, lk::P0, dark_withering()).is_some());
}
