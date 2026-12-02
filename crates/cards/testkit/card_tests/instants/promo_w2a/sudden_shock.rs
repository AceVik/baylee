//! `cards/2006/src/ptsp/sudden_shock.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "7b139231-dcd2-4b03-bcf2-fcb040617b69"
fn sudden_shock() -> CardIndex {
    card_index("7b139231-dcd2-4b03-bcf2-fcb040617b69")
}

/// Sudden Shock ({1}{R}, Split second): deals 2 damage to any target while
/// preventing spells (Counterspell) and non-mana abilities (Lotleth Troll's
/// regeneration) from being used in response, though mana abilities stay legal.
#[test]
fn sudden_shock_blocks_spells_and_non_mana_abilities_then_kills_troll() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::LOTLETH_TROLL, index::LLANOWAR_ELVES, index::SWAMP],
        &[sudden_shock()],
        &[index::COUNTERSPELL],
    );
    let troll = lk::obj(&engine, P1, index::LOTLETH_TROLL);
    let elves = lk::obj(&engine, P1, index::LLANOWAR_ELVES);
    let counter = in_hand(&engine, P1, index::COUNTERSPELL).expect("Counterspell in hand");

    lk::float(
        &mut engine,
        P1,
        &[(ManaColor::Blue, 2), (ManaColor::Black, 1)],
    );
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P0, sudden_shock());
    lk::aim(&mut engine, &[troll], &[]);
    engine.apply(P0, PlayerAction::PassPriority).unwrap();

    // P1 holds priority with Sudden Shock on the stack: only mana abilities allowed.
    let Pending::Priority { player, legal } = engine.pending().clone() else {
        panic!("expected P1 priority, got {:?}", engine.pending());
    };
    assert_eq!(player, P1);
    assert!(
        !legal.castable.contains(&counter),
        "split second forbids casting Counterspell"
    );
    assert!(
        !legal.abilities.iter().any(|&(id, _)| id == troll),
        "split second forbids activating Lotleth Troll's regeneration"
    );
    assert!(
        legal.abilities.iter().any(|&(id, _)| id == elves),
        "mana abilities remain legal under split second (CR 702.61b)"
    );
    assert!(
        engine
            .apply(P1, PlayerAction::CastSpell { card: counter })
            .is_err()
    );

    lk::settle(&mut engine);

    assert_eq!(
        lk::zone_of(&engine, troll),
        Zone::Graveyard,
        "2 damage killed 2/1 Lotleth Troll without regeneration"
    );
}
