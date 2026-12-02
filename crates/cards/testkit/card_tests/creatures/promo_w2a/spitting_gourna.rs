//! `cards/creatures/promo_w2a/spitting_gourna.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn spitting_gourna() -> CardIndex {
    card_index("413e8f01-4ee0-48df-8647-c614db38681e")
}

/// Spitting Gourna ({3}{G}{G} 3/4 Reach Beast):
/// "Reach"
/// "Morph {4}{G}"
#[test]
fn spitting_gourna_reach_blocks_flyers_and_morph_turns_face_up_for_4g() {
    let mut e = lk::game(SEED, &[], &[air_elemental()], &[spitting_gourna()], &[]);
    let flyer = lk::obj(&e, lk::P1, air_elemental());

    // Cast face down for {3}: as a 2/2 without reach it cannot block Air Elemental.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, lk::P0, spitting_gourna());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let gourna = lk::obj(&e, lk::P0, spitting_gourna());
    assert!(
        e.state()
            .object(gourna)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, gourna), (2, 2));

    reach_their_main_phase(&mut e, lk::P1);
    let offer_face_down = lk::attack(&mut e, &[flyer]);
    assert!(
        !lk::may_block(&offer_face_down, gourna, flyer),
        "face-down 2/2 has no reach"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // Turn face up for Morph {4}{G}: now a 3/4 with reach that can block flyers.
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 5)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: gourna,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {4}{G} turns Spitting Gourna face up");
    assert_eq!(pt(&e, gourna), (3, 4));
    assert!(keywords(&e, gourna).contains(KeywordSet::REACH));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    reach_their_main_phase(&mut e, lk::P1);
    let offer_face_up = lk::attack(&mut e, &[flyer]);
    assert!(
        lk::may_block(&offer_face_up, gourna, flyer),
        "face-up Spitting Gourna has reach and may block Air Elemental"
    );
}
