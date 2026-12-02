//! `cards/creatures/promo_w3/ebon_drake.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ebon_drake() -> CardIndex {
    card_index("db4242ab-fdf3-487a-bc77-42bd2ef973c3")
}

/// Ebon Drake ({2}{B} 3/3 Flying Drake):
/// "Flying"
/// "Whenever a player casts a spell, you lose 1 life."
#[test]
fn ebon_drake_has_flying_and_loses_1_life_when_any_player_casts_a_spell() {
    let mut e = lk::game(
        SEED,
        &[ebon_drake()],
        &[],
        &[ornithopter()],
        &[ornithopter()],
    );
    let drake = lk::obj(&e, lk::P0, ebon_drake());
    assert!(keywords(&e, drake).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, drake), (3, 3));

    cast_with_floating(&mut e, lk::P0, ornithopter());
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 19, "your spell cost you 1 life");

    reach_their_main_phase(&mut e, lk::P1);
    cast_with_floating(&mut e, lk::P1, ornithopter());
    lk::settle(&mut e);
    assert_eq!(
        lk::life(&e, lk::P0),
        18,
        "opponent's spell also cost you 1 life"
    );
    assert_eq!(lk::life(&e, lk::P1), 20);
}
