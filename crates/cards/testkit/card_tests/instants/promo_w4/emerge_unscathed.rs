//! `cards/instants/mv_1/emerge_unscathed.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "894015d5-ee78-45df-8d37-53df963c59a6"
fn emerge_unscathed() -> CardIndex {
    card_index("894015d5-ee78-45df-8d37-53df963c59a6")
}

/// Emerge Unscathed (`{W}`, Rebound): grants target creature you control
/// protection from a chosen color until end of turn, exiles itself as it
/// resolves from hand, and rebounds for free on your next upkeep into the
/// graveyard.
#[test]
fn emerge_unscathed_grants_protection_and_rebounds_on_next_upkeep() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[emerge_unscathed(), index::SHOCK, index::SHOCK],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let spell_id = in_hand(&engine, P0, emerge_unscathed()).expect("in hand");

    // Cast from hand targeting only your creature; choose Red protection.
    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, P0, emerge_unscathed());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target prompt, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![bears], "excludes opponent's {giant:?}");
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(
        lk::zone_of(&engine, spell_id),
        Zone::Exile,
        "Rebound exiles spell cast from hand on resolution"
    );

    // Protection from red blocks red Shock targeting Bears on Turn 1.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P0, index::SHOCK);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Shock targets, got {:?}", engine.pending());
    };
    assert!(!options.contains(&bears));
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);

    // Advance past P1's turn into P0's next upkeep -> Rebound free cast!
    reach_their_main_phase(&mut engine, P1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(
        lk::zone_of(&engine, spell_id),
        Zone::Graveyard,
        "rebounded cast from exile goes to graveyard, not exile again"
    );
    // Protection from red applies again on Turn 3.
    reach_their_main_phase(&mut engine, P0);
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P0, index::SHOCK);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Shock targets, got {:?}", engine.pending());
    };
    assert!(!options.contains(&bears));
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);
}
