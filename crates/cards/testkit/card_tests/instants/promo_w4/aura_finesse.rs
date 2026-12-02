//! `cards/instants/mv_1/aura_finesse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);

// oracle_id = "445c46d1-b571-4fe9-92cc-2873242d748f"
fn aura_finesse() -> CardIndex {
    card_index("445c46d1-b571-4fe9-92cc-2873242d748f")
}

/// Aura Finesse (`{U}`): moves target Aura you control onto another target
/// creature and draws a card.
#[test]
fn aura_finesse_moves_aura_you_control_to_another_creature_and_draws() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[index::HOLY_STRENGTH, aura_finesse()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);

    // Enchant Grizzly Bears with Holy Strength (+1/+2 -> 3/4).
    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut engine, P0, index::HOLY_STRENGTH, &[bears], &[]);
    let aura = lk::obj(&engine, P0, index::HOLY_STRENGTH);
    assert_eq!(pt(&engine, bears), (3, 4));
    assert_eq!(pt(&engine, lions), (2, 1));
    let lib_before = library_size(&engine, P0);

    // Cast Aura Finesse moving Holy Strength onto Savannah Lions (+1/+2 -> 3/3).
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut engine, P0, aura_finesse());
    lk::aim(&mut engine, &[aura], &[]);
    lk::aim(&mut engine, &[lions], &[]);
    lk::settle(&mut engine);

    assert_eq!(
        engine.state().object(aura).expect("aura").attached_to,
        Some(lions)
    );
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, lions), (3, 3));
    assert_eq!(library_size(&engine, P0), lib_before - 1, "drew 1 card");
}
