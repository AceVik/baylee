//! `cards/2005/src/sok/evermind.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "14e23074-95b8-4477-b981-6231c19bacdc"
fn evermind() -> CardIndex {
    card_index("14e23074-95b8-4477-b981-6231c19bacdc")
}

/// Evermind (no mana cost, Splice onto Arcane {1}{U}): cannot be cast normally
/// from hand (CR 202.1b), does not offer splice on non-Arcane spells, and
/// splices onto an Arcane spell to draw a card while staying in hand.
#[test]
fn evermind_uncastable_directly_but_splices_onto_arcane_to_draw() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[evermind(), index::ETHEREAL_HAZE, index::SHOCK],
        &[],
    );
    let ev = in_hand(&engine, P0, evermind()).expect("Evermind in hand");

    // Even with plenty of mana, nonexistent mana cost cannot be paid.
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Blue, 2),
            (ManaColor::White, 1),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority, got {:?}", engine.pending());
    };
    assert!(
        !legal.castable.contains(&ev),
        "Evermind has no mana cost and cannot be cast directly"
    );
    assert!(
        engine
            .apply(P0, PlayerAction::CastSpell { card: ev })
            .is_err(),
        "direct cast of Evermind must fail"
    );

    // Negative control: casting non-Arcane Shock does NOT offer splice.
    cast_with_floating(&mut engine, P0, index::SHOCK);
    assert!(
        matches!(engine.pending(), Pending::ChooseTargets { .. }),
        "non-Arcane spell skips splice prompt, got {:?}",
        engine.pending()
    );
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);
    assert_eq!(lk::life(&engine, P1), 18);

    // Splicing Evermind onto Ethereal Haze ({W} + {1}{U}) draws a card and keeps Evermind.
    let hand_before = hand_count(&engine, P0);
    splice_onto_arcane(&mut engine, P0, index::ETHEREAL_HAZE, ev);
    lk::settle(&mut engine);

    assert_eq!(
        lk::zone_of(&engine, ev),
        Zone::Hand,
        "spliced Evermind stays in hand"
    );
    assert_eq!(
        hand_count(&engine, P0),
        hand_before,
        "cast Ethereal Haze (-1) and drew from spliced Evermind (+1)"
    );
}
