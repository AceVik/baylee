//! `cards/creatures/promo_w3/blind_creeper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn blind_creeper() -> CardIndex {
    card_index("02d4c3a8-c733-45c1-bca5-51eed47c9230")
}

/// Blind Creeper ({1}{B} 3/3 Zombie Beast):
/// "Whenever a player casts a spell, this creature gets -1/-1 until end of
/// turn."
#[test]
fn blind_creeper_shrinks_on_any_players_spell_and_resets_at_eot() {
    let mut e = lk::game(
        SEED,
        &[blind_creeper()],
        &[],
        &[ornithopter()],
        &[ornithopter(), ornithopter(), ornithopter()],
    );
    let creeper = lk::obj(&e, lk::P0, blind_creeper());
    assert_eq!(pt(&e, creeper), (3, 3));

    // Your spell gives Blind Creeper -1/-1 until end of turn.
    cast_with_floating(&mut e, lk::P0, ornithopter());
    lk::settle(&mut e);
    assert_eq!(pt(&e, creeper), (2, 2));

    // Wears off at end of turn, then three opponent spells shrink it to 0/0.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, creeper), (3, 3));

    cast_with_floating(&mut e, lk::P1, ornithopter());
    lk::settle(&mut e);
    assert_eq!(pt(&e, creeper), (2, 2));

    cast_with_floating(&mut e, lk::P1, ornithopter());
    lk::settle(&mut e);
    assert_eq!(pt(&e, creeper), (1, 1));

    cast_with_floating(&mut e, lk::P1, ornithopter());
    lk::settle(&mut e);
    assert_eq!(
        lk::zone_of(&e, creeper),
        Zone::Graveyard,
        "third spell reduced Blind Creeper to 0/0"
    );
}
