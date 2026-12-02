//! `cards/instants/promo_w2b/sprout_swarm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sprout_swarm() -> CardIndex {
    card_index("8b33d890-7d67-44a8-a253-e2b171d7ca9d")
}

#[test]
fn sprout_swarm_convokes_with_buyback_creates_saproling_and_returns_to_hand() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears(); 5],
        &[],
        &[sprout_swarm()],
        &[],
    );
    let bears = all_on_battlefield(&engine, lk::P0, grizzly_bears());
    assert_eq!(bears.len(), 5);

    // Zero floating mana: 5 green creatures pay {1}{G} + Buyback {3} via Convoke!
    cast_with_floating(&mut engine, lk::P0, sprout_swarm());
    for _ in 0..6 {
        match engine.pending().clone() {
            Pending::YesNo {
                prompt: YesNoPrompt::Buyback { .. },
                ..
            } => lk::yes_no(&mut engine, true),
            Pending::ChooseTargets {
                reason: baylee_engine::choice::TargetPrompt::Convoke,
                options,
                ..
            } => {
                assert_eq!(options.len(), 5);
                lk::aim(&mut engine, &options, &[]);
            }
            _ => break,
        }
    }
    lk::settle(&mut engine);

    for bear in bears {
        assert!(lk::tapped(&engine, bear));
    }
    let tokens = tokens_of(&engine, lk::P0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&engine, tokens[0]), (1, 1));
    assert!(in_hand(&engine, lk::P0, sprout_swarm()).is_some());
}
