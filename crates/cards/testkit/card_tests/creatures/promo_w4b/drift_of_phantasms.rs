//! `crates/cards/sets/2005/src/rav/drift_of_phantasms.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn drift_of_phantasms() -> CardIndex {
    card_index("6ee51134-c4ad-4101-8ce2-23dde9359cd4")
}

/// Drift of Phantasms ({2}{U} 0/5 Spirit):
/// "Defender, flying."
/// "Transmute {1}{U}{U}."
#[test]
fn drift_of_phantasms_defends_flies_and_transmutes_for_mv_3() {
    let mut e = lk::game(
        SEED,
        &[drift_of_phantasms()],
        &[index::WIND_DRAKE],
        &[
            drift_of_phantasms(),
            index::SCATHE_ZOMBIES,
            index::GRIZZLY_BEARS,
        ],
        &[],
    );
    let drift = lk::obj(&e, lk::P0, drift_of_phantasms());
    let drake = lk::obj(&e, lk::P1, index::WIND_DRAKE);
    let zombies = in_hand(&e, lk::P0, index::SCATHE_ZOMBIES).unwrap();
    let bears = in_hand(&e, lk::P0, index::GRIZZLY_BEARS).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        for card in [zombies, bears] {
            state
                .move_object(
                    card,
                    ZoneLocation::Library(lk::P0),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
        }
    }

    // Defender prevents attacking.
    assert!(keywords(&e, drift).contains(KeywordSet::DEFENDER));
    assert!(keywords(&e, drift).contains(KeywordSet::FLYING));
    assert!(!lk::attackers_offered(&mut e).contains(&drift));

    // On P1's turn, Drift of Phantasms blocks flying 2/2 Wind Drake cleanly.
    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[drake]);
    assert!(lk::may_block(&offer, drift, drake));
    lk::block(&mut e, &[(drift, drake)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 20);

    // On P0's main phase, Transmute {1}{U}{U} finds MV 3 Scathe Zombies, not MV 2 Bears.
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, drift_of_phantasms(), 0);
    assert!(in_graveyard(&e, lk::P0, drift_of_phantasms()).is_some());

    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![zombies], "only MV 3 Scathe Zombies matches");
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![zombies],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, zombies), Zone::Hand);
}
