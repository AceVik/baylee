//! `cards/creatures/promo_w4/ogre_recluse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ogre_recluse() -> CardIndex {
    card_index("17ff0155-0006-464a-a65f-b8e1b9aeba0b")
}

/// Ogre Recluse ({3}{R} 5/4 Ogre Warrior):
/// "Whenever a player casts a spell, tap this creature."
#[test]
fn ogre_recluse_taps_whenever_any_player_casts_a_spell() {
    let mut e = lk::game(
        SEED,
        &[ogre_recluse()],
        &[],
        &[ornithopter()],
        &[ornithopter()],
    );
    let ogre = lk::obj(&e, lk::P0, ogre_recluse());
    assert_eq!(pt(&e, ogre), (5, 4));
    assert!(!lk::tapped(&e, ogre));

    // Your spell taps Ogre Recluse.
    cast_with_floating(&mut e, lk::P0, ornithopter());
    lk::settle(&mut e);
    assert!(lk::tapped(&e, ogre));

    // Advance to P0's next turn (untaps), then to P1's turn where P1 casts a spell.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert!(!lk::tapped(&e, ogre));
    reach_their_main_phase(&mut e, lk::P1);
    cast_with_floating(&mut e, lk::P1, ornithopter());
    lk::settle(&mut e);
    assert!(
        lk::tapped(&e, ogre),
        "opponent casting a spell also taps Ogre Recluse"
    );
}
