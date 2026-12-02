//! `cards/2001/src/pcy/infernal_genesis.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn infernal_genesis() -> CardIndex {
    card_index("c3ce3473-e3bc-4b7c-ae57-957e6c40dc7a")
}

/// `Infernal Genesis` ({4}{B}{B}, Enchantment):
/// At each player's upkeep, that player mills a card and creates X 1/1 black
/// Minion creature tokens where X is that card's mana value (tested with MV 5).
#[test]
fn infernal_genesis_mills_one_and_creates_mv_minion_tokens_for_each_player() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, earth_elemental())
        .battlefield(0, &[infernal_genesis()])
        .start();
    keep_mulligans(&mut engine);

    let p0_lib_start = library_size(&engine, p0);
    reach_main_phase(&mut engine, p0);
    assert!(in_graveyard(&engine, p0, earth_elemental()).is_some());
    assert_eq!(library_size(&engine, p0), p0_lib_start - 1);
    let p0_tokens = tokens_of(&engine, p0);
    assert_eq!(p0_tokens.len(), 5);
    assert_eq!(pt(&engine, p0_tokens[0]), (1, 1));

    let p1_lib_start = library_size(&engine, p1);
    reach_their_main_phase(&mut engine, p1);
    assert!(in_graveyard(&engine, p1, earth_elemental()).is_some());
    assert_eq!(library_size(&engine, p1), p1_lib_start - 2);
    let p1_tokens = tokens_of(&engine, p1);
    assert_eq!(p1_tokens.len(), 5);
    assert_eq!(pt(&engine, p1_tokens[0]), (1, 1));
}

/// Milling a mana value 0 card (e.g. basic `Swamp`) creates zero Minion tokens.
#[test]
fn infernal_genesis_creates_zero_tokens_when_land_is_milled() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[infernal_genesis()])
        .start();
    keep_mulligans(&mut engine);

    reach_main_phase(&mut engine, p0);
    assert!(in_graveyard(&engine, p0, swamp()).is_some());
    assert!(tokens_of(&engine, p0).is_empty());
}
