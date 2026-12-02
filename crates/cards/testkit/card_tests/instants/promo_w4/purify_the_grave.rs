//! `cards/instants/mv_1/purify_the_grave.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "1dafc03b-6c45-4f28-8a1f-b4f1044adc97"
fn purify_the_grave() -> CardIndex {
    card_index("1dafc03b-6c45-4f28-8a1f-b4f1044adc97")
}

/// Purify the Grave (`{W}`, Flashback `{W}`): uncastable with empty graveyards;
/// exiles a card from a graveyard when cast from hand and a second card via
/// Flashback before exiling itself.
#[test]
fn purify_the_grave_exiles_from_graveyard_from_hand_and_via_flashback() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[purify_the_grave()],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
    );
    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    assert!(
        !lk::castable(&engine, P0, purify_the_grave()),
        "requires a card in a graveyard"
    );

    let dead_bears = hand_to_graveyard(&mut engine, P1, index::GRIZZLY_BEARS);
    let dead_giant = hand_to_graveyard(&mut engine, P1, index::HILL_GIANT);

    // Cast from hand exiling Grizzly Bears.
    lk::cast_at(&mut engine, P0, purify_the_grave(), &[dead_bears], &[]);
    assert_eq!(lk::zone_of(&engine, dead_bears), Zone::Exile);

    // Cast via Flashback ({W}) exiling Hill Giant -> exiles Purify the Grave.
    let gy_card = in_graveyard(&engine, P0, purify_the_grave()).expect("in graveyard");
    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    engine
        .apply(P0, PlayerAction::CastSpell { card: gy_card })
        .expect("cast via Flashback");
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let fb = options
            .iter()
            .find(|o| o.kind == CastModeKind::Flashback)
            .expect("Flashback offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(fb.index).unwrap()),
            )
            .unwrap();
    }
    lk::aim(&mut engine, &[dead_giant], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, dead_giant), Zone::Exile);
    assert_eq!(lk::zone_of(&engine, gy_card), Zone::Exile);
}
