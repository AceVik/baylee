//! `cards/instants/mv_1/beckon_apparition.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "10762505-ebaa-47de-9f3e-08d48f2ac240"
fn beckon_apparition() -> CardIndex {
    card_index("10762505-ebaa-47de-9f3e-08d48f2ac240")
}

/// Beckon Apparition (`{W/B}`): requires a card in a graveyard; exiles it and
/// creates a 1/1 white and black Spirit creature token with flying.
#[test]
fn beckon_apparition_exiles_graveyard_card_and_creates_spirit_token() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[beckon_apparition()],
        &[index::GRIZZLY_BEARS],
    );
    lk::float(&mut engine, P0, &[(ManaColor::Black, 1)]);
    assert!(
        !lk::castable(&engine, P0, beckon_apparition()),
        "uncastable when no graveyard has a card"
    );

    let dead_bears = hand_to_graveyard(&mut engine, P1, index::GRIZZLY_BEARS);
    assert!(lk::castable(&engine, P0, beckon_apparition()));

    lk::cast_at(&mut engine, P0, beckon_apparition(), &[dead_bears], &[]);

    assert_eq!(lk::zone_of(&engine, dead_bears), Zone::Exile);
    let tokens = tokens_of(&engine, P0);
    assert_eq!(tokens.len(), 1);
    let spirit = tokens[0];
    assert_eq!(pt(&engine, spirit), (1, 1));
    let ch = engine
        .state()
        .object(spirit)
        .expect("token")
        .characteristics();
    assert_eq!(
        ch.colors,
        ColorSet::from_slice(&[Color::White, Color::Black])
    );
    assert!(ch.subtypes.contains(subtypes::creature::SPIRIT));
    assert!(ch.keywords.contains(KeywordSet::FLYING));
}
