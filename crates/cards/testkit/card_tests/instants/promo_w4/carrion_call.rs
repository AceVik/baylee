//! `cards/instants/mv_4/carrion_call.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

const P0: PlayerId = PlayerId::new(0);

// oracle_id = "8f1e8f25-ee23-40a6-a3f2-369bb960267f"
fn carrion_call() -> CardIndex {
    card_index("8f1e8f25-ee23-40a6-a3f2-369bb960267f")
}

/// Carrion Call (`{3}{G}`): creates two 1/1 green Phyrexian Insect creature
/// tokens with infect.
#[test]
fn carrion_call_creates_two_1_1_green_phyrexian_insect_infect_tokens() {
    let mut engine = lk::game(SEED, &[], &[], &[carrion_call()], &[]);

    lk::float(&mut engine, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut engine, P0, carrion_call());
    lk::settle(&mut engine);

    let tokens = tokens_of(&engine, P0);
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        assert_eq!(pt(&engine, token), (1, 1));
        let ch = engine
            .state()
            .object(token)
            .expect("token")
            .characteristics();
        assert_eq!(ch.colors, ColorSet::from_slice(&[Color::Green]));
        assert!(ch.types.contains(TypeSet::CREATURE));
        assert!(ch.subtypes.contains(subtypes::creature::PHYREXIAN));
        assert!(ch.subtypes.contains(subtypes::creature::INSECT));
        assert!(ch.keywords.contains(KeywordSet::INFECT));
    }
}
