//! `cards/2004/src/chk/honden_of_life_s_web.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn honden_of_life_s_web() -> CardIndex {
    card_index("a1fdfcc6-4b3c-40f8-a9e4-dff9ace74a59")
}

fn honden_of_cleansing_fire() -> CardIndex {
    card_index("15ee7e1d-b13e-4fd0-bc41-345b6ed34f53")
}

/// `Honden of Life's Web` ({4}{G}, Legendary Shrine):
/// Creates one 1/1 colorless Spirit token per Shrine you control on your
/// upkeep (opponent's Shrines ignored).
#[test]
fn honden_of_life_s_web_creates_colorless_spirit_per_controlled_shrine() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[honden_of_life_s_web(), honden_of_cleansing_fire()])
        .battlefield(1, &[honden_of_life_s_web()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 2);
    assert_eq!(pt(&engine, tokens[0]), (1, 1));
    assert!(
        engine
            .state()
            .object(tokens[0])
            .unwrap()
            .characteristics()
            .colors
            .is_empty()
    );
    assert!(tokens_of(&engine, p1).is_empty());
}
