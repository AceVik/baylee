//! `cards/instants/mv_3/cackling_counterpart.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "9e2adca5-f39c-4a09-bcce-8238ebac2c4a"
fn cackling_counterpart() -> CardIndex {
    card_index("9e2adca5-f39c-4a09-bcce-8238ebac2c4a")
}

/// Cackling Counterpart (`{1}{U}{U}`, Flashback `{5}{U}{U}`): creates a token
/// copy of target creature you control (excluding opponent's creatures), then
/// can be cast from the graveyard via Flashback and exiled on resolution.
#[test]
fn cackling_counterpart_copies_your_creature_from_hand_and_flashback() {
    let mut engine = lk::game(
        SEED,
        &[index::SERRA_ANGEL],
        &[index::HILL_GIANT],
        &[cackling_counterpart()],
        &[],
    );
    let angel = lk::obj(&engine, P0, index::SERRA_ANGEL);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    // Cast from hand targeting Serra Angel (Hill Giant excluded).
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, P0, cackling_counterpart());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![angel], "excludes opponent's {giant:?}");
    lk::aim(&mut engine, &[angel], &[]);
    lk::settle(&mut engine);

    let tokens = tokens_of(&engine, P0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&engine, tokens[0]), (4, 4));
    assert!(keywords(&engine, tokens[0]).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, tokens[0]).contains(KeywordSet::VIGILANCE));

    // Cast again via Flashback ({5}{U}{U}) -> creates second Angel copy and exiles itself.
    let gy_card = in_graveyard(&engine, P0, cackling_counterpart()).expect("in graveyard");
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 7)]);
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
    lk::aim(&mut engine, &[angel], &[]);
    lk::settle(&mut engine);

    assert_eq!(tokens_of(&engine, P0).len(), 2);
    assert_eq!(
        lk::zone_of(&engine, gy_card),
        Zone::Exile,
        "Flashback exiles the card on resolution"
    );
}
