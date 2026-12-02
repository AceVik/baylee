//! `cards/2006/src/gpt/thunderheads.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

// oracle_id = "9c5bc3a7-42fe-4f8f-b799-ece7dd98ea4d"
fn thunderheads() -> CardIndex {
    card_index("9c5bc3a7-42fe-4f8f-b799-ece7dd98ea4d")
}

fn weird_tokens(engine: &Engine<RegistryLookup>, seat: PlayerId) -> Vec<ObjectId> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            let obj = engine.state().object(*id).unwrap();
            obj.controller == seat
                && obj.token.is_some()
                && obj
                    .characteristics()
                    .subtypes
                    .contains(subtypes::creature::WEIRD)
        })
        .collect()
}

/// Thunderheads ({2}{U}, Replicate {2}{U}): replicates to create two 3/3 blue
/// Weird tokens with defender and flying, then exiles both at the beginning of
/// the next end step.
#[test]
fn thunderheads_replicates_weird_tokens_and_exiles_at_end_step() {
    let mut engine = lk::game(SEED, &[], &[], &[thunderheads()], &[]);

    // Base {2}{U} + one replicate of {2}{U} = {4}{U}{U}.
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 4)],
    );
    cast_replicated(&mut engine, P0, thunderheads(), 1);
    lk::settle(&mut engine);

    let tokens = weird_tokens(&engine, P0);
    assert_eq!(tokens.len(), 2, "original + 1 replicate created 2 Weirds");
    for token in &tokens {
        let ch = engine.state().object(*token).unwrap().characteristics();
        assert_eq!(pt(&engine, *token), (3, 3));
        assert_eq!(ch.colors, ColorSet::from_slice(&[Color::Blue]));
        assert!(keywords(&engine, *token).contains(KeywordSet::DEFENDER));
        assert!(keywords(&engine, *token).contains(KeywordSet::FLYING));
    }

    // Advance past end step (handling simultaneous end-step exile triggers) to P1's main phase.
    for _ in 0..100 {
        if engine.state().turn.active == P1
            && engine.state().turn.phase == Phase::FirstMain
            && matches!(engine.pending(), Pending::Priority { player, .. } if *player == P1)
        {
            break;
        }
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            Pending::Arrange { player, cards, .. } => {
                engine
                    .apply(player, PlayerAction::Arrange { piles: vec![cards] })
                    .unwrap();
            }
            other => panic!("unexpected pending advancing past end step: {other:?}"),
        }
    }

    assert!(
        weird_tokens(&engine, P0).is_empty(),
        "both Weird tokens were exiled at the beginning of the next end step"
    );
}
