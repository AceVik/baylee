//! `cards/instants/promo_w2b/snapback.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn snapback() -> CardIndex {
    card_index("e88de17c-086d-4e2a-b5b2-2f9f57ca7c0f")
}

#[test]
fn snapback_exiles_another_blue_card_from_hand_to_bounce_creature_without_mana() {
    // Only a green card in hand and zero mana -> Snapback is not castable (cannot exile itself).
    let mut unpayable = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[snapback(), forest()],
        &[],
    );
    let sb = in_hand(&unpayable, lk::P0, snapback()).unwrap();
    assert!(!lk::castable(&unpayable, lk::P0, sb));

    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[snapback(), opt()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let opt_id = in_hand(&engine, lk::P0, opt()).unwrap();

    cast_with_floating(&mut engine, lk::P0, snapback());
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let alt = choose_cast_kind(&engine, CastModeKind::Alternative(0));
        engine.apply(lk::P0, PlayerAction::ChooseMode(alt)).unwrap();
    }
    for _ in 0..4 {
        match engine.pending().clone() {
            Pending::ChooseTargets { .. } => lk::aim(&mut engine, &[bears], &[]),
            Pending::ChooseCards { .. } => {
                engine
                    .apply(
                        lk::P0,
                        PlayerAction::ChooseObjects {
                            objects: vec![opt_id],
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }
    lk::settle(&mut engine);

    assert_eq!(kit::zone_of(&engine, opt_id), Zone::Exile);
    assert!(in_hand(&engine, lk::P1, grizzly_bears()).is_some());
}
