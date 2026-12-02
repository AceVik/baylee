//! `cards/2005/src/rav/dizzy_spell.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "7de04284-dcaa-4b63-a734-fcfe2698f83c"
fn dizzy_spell() -> CardIndex {
    card_index("7de04284-dcaa-4b63-a734-fcfe2698f83c")
}

/// Dizzy Spell ({U}): gives target creature -3/-0 until end of turn, wearing
/// off on the next turn.
#[test]
fn dizzy_spell_shrinks_power_by_three_until_end_of_turn() {
    let mut engine = lk::game(SEED, &[], &[index::HILL_GIANT], &[dizzy_spell()], &[]);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut engine, P0, dizzy_spell(), &[giant], &[]);

    assert_eq!(pt(&engine, giant), (0, 3), "3/3 gets -3/-0 -> 0/3");

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, giant), (3, 3), "effect ends at cleanup");
}

/// Transmute {1}{U}{U}: discards Dizzy Spell (MV 1) and searches library only
/// for cards with mana value 1.
#[test]
fn dizzy_spell_transmutes_for_mv_1_card() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[dizzy_spell(), index::SOL_RING, index::GRIZZLY_BEARS],
        &[],
    );
    let spell = in_hand(&engine, P0, dizzy_spell()).expect("Dizzy Spell in hand");
    let mv1 = hand_to_library_top(&mut engine, P0, index::SOL_RING);
    let mv2 = hand_to_library_top(&mut engine, P0, index::GRIZZLY_BEARS);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 1)],
    );
    activate_transmute(&mut engine, P0, spell);
    assert_eq!(lk::zone_of(&engine, spell), Zone::Graveyard);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&mv1), "MV 1 card matches Dizzy Spell");
    assert!(!options.contains(&mv2), "MV 2 card excluded");
    choose_objects(&mut engine, &[mv1]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, mv1), Zone::Hand);
}
