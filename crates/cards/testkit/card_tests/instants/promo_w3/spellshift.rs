//! `cards/instants/mv_4/spellshift.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "640fc475-5708-4ee6-a1a9-8f0722e22b48"
fn spellshift() -> CardIndex {
    card_index("640fc475-5708-4ee6-a1a9-8f0722e22b48")
}

/// Spellshift (`{3}{U}`): cannot target a creature spell; counters an instant
/// or sorcery spell, reveals from its controller's library until an instant or
/// sorcery is found, lets that controller cast it without paying its mana cost,
/// and shuffles.
#[test]
fn spellshift_counters_instant_and_lets_controller_cast_revealed_instant_free() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[spellshift()],
        &[
            index::GRIZZLY_BEARS,
            index::SHOCK,
            index::LIGHTNING_BOLT,
            index::FOREST,
        ],
    );
    reach_their_main_phase(&mut engine, P1);

    // Stack P1's library AFTER P1's draw step: Forest (skipped), then Lightning Bolt (hit!).
    let bolt = hand_to_library_top(&mut engine, P1, index::LIGHTNING_BOLT);
    hand_to_library_top(&mut engine, P1, index::FOREST);

    // Creature spell (Grizzly Bears) is NOT a legal target for Spellshift.
    lk::float(&mut engine, P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, P1, index::GRIZZLY_BEARS);
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 4)]);
    assert!(
        !lk::castable(&engine, P0, spellshift()),
        "Spellshift targets only instant or sorcery spells"
    );
    lk::settle(&mut engine);

    // P1 casts Shock at P0; P0 casts Spellshift targeting Shock.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    cast_with_floating(&mut engine, P0, spellshift());
    lk::aim(&mut engine, &[shock_id], &[]);

    // Shock is countered; P1 reveals past Forest to Lightning Bolt and is offered
    // to cast it without paying its mana cost.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        prompt: ChoicePrompt::PlayFromExile,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected free-cast offer to P1, got {:?}", engine.pending());
    };
    assert_eq!(player, P1);
    assert_eq!(options, vec![bolt], "revealed Lightning Bolt past Forest");
    engine
        .apply(
            P1,
            PlayerAction::ChooseObjects {
                objects: vec![bolt],
            },
        )
        .expect("P1 casts Lightning Bolt for free");
    lk::aim(&mut engine, &[], &[P0]);
    lk::settle(&mut engine);

    assert_eq!(
        lk::zone_of(&engine, shock_id),
        Zone::Graveyard,
        "original Shock was countered"
    );
    assert_eq!(
        lk::zone_of(&engine, bolt),
        Zone::Graveyard,
        "free Lightning Bolt was cast and resolved"
    );
    assert_eq!(
        lk::life(&engine, P0),
        17,
        "Shock dealt 0 (countered); free Lightning Bolt dealt 3 damage"
    );
}
