//! `cards/instants/promo_w2b/strangling_soot.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn strangling_soot() -> CardIndex {
    card_index("6c9d3ad0-1ede-41de-a1b4-15de9c728216")
}

#[test]
fn strangling_soot_destroys_toughness_three_or_less_and_flashbacks_to_exile() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), gray_ogre(), index::HORNED_TURTLE],
        &[strangling_soot()],
        &[],
    );
    let soot_id = in_hand(&engine, lk::P0, strangling_soot()).unwrap();
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let ogre = lk::obj(&engine, lk::P1, gray_ogre());
    let turtle = lk::obj(&engine, lk::P1, index::HORNED_TURTLE);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut engine, lk::P0, strangling_soot());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected creature toughness <= 3 target choice");
    };
    assert!(options.contains(&bears) && options.contains(&ogre));
    assert!(!options.contains(&turtle), "1/4 Horned Turtle excluded");
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
    assert_eq!(kit::zone_of(&engine, soot_id), Zone::Graveyard);

    // Flashback {5}{R} kills Gray Ogre and exiles Strangling Soot.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 6)]);
    engine
        .apply(lk::P0, PlayerAction::CastSpell { card: soot_id })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine
            .apply(lk::P0, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    lk::aim(&mut engine, &[ogre], &[]);
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, lk::P1, gray_ogre()).is_some());
    assert_eq!(kit::zone_of(&engine, soot_id), Zone::Exile);
}
