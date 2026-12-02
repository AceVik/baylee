//! `cards/instants/mv_1/vampire_s_bite.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "9e88796b-f37f-4f9f-9a6f-695db2801f0e"
fn vampire_s_bite() -> CardIndex {
    card_index("9e88796b-f37f-4f9f-9a6f-695db2801f0e")
}

/// Vampire's Bite (`{B}`, Kicker `{2}{B}`): unkicked gives +3/+0 without
/// lifelink; kicked gives +3/+0 and lifelink until end of turn.
#[test]
fn vampire_s_bite_unkicked_pumps_only_and_kicked_adds_lifelink() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[vampire_s_bite(), vampire_s_bite()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);

    // Unkicked ({B}): +3/+0 on Savannah Lions without lifelink.
    lk::float(&mut engine, P0, &[(ManaColor::Black, 1)]);
    lk::cast_at(&mut engine, P0, vampire_s_bite(), &[lions], &[]);
    assert_eq!(pt(&engine, lions), (5, 1));
    assert!(!keywords(&engine, lions).contains(KeywordSet::LIFELINK));

    // Kicked ({3}{B}): +3/+0 AND lifelink on Grizzly Bears (5/2 lifelink).
    lk::float(&mut engine, P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut engine, P0, vampire_s_bite());
    match engine.pending().clone() {
        Pending::YesNo {
            prompt: YesNoPrompt::Kicker,
            ..
        } => lk::yes_no(&mut engine, true),
        Pending::ChooseCastMode { options, .. } => {
            let kicked = options
                .iter()
                .find(|o| o.kind == CastModeKind::Kicked)
                .expect("Kicked mode offered");
            engine
                .apply(
                    P0,
                    PlayerAction::ChooseMode(usize::try_from(kicked.index).unwrap()),
                )
                .unwrap();
        }
        other => panic!("expected kicker choice, got {other:?}"),
    }
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (5, 2));
    assert!(keywords(&engine, bears).contains(KeywordSet::LIFELINK));

    // Attack unblocked with 5/2 lifelink Bears -> P1 loses 5, P0 gains 5.
    let _ = lk::attack(&mut engine, &[bears]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, P1), 15);
    assert_eq!(lk::life(&engine, P0), 25);

    // Both effects wear off next turn.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::LIFELINK));
}
