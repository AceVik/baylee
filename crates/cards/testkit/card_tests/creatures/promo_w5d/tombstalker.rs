#[allow(clippy::wildcard_imports)]
use super::*;

fn tombstalker() -> CardIndex {
    card_index("944735ad-3f17-421a-b8fa-40f3bb8456f2")
}

#[test]
fn tombstalker_casts_off_two_swamps_by_delving_six_graveyard_cards() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp()])
        .hand(
            0,
            &[
                tombstalker(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    for _ in 0..6 {
        hand_to_graveyard(&mut engine, p0, plains());
    }
    let tomb_card = in_hand(&engine, p0, tombstalker()).expect("Tombstalker in hand");
    tap_all_mana(&mut engine, p0);
    assert!(priority_offer(&engine).castable.contains(&tomb_card));

    engine
        .apply(p0, PlayerAction::CastSpell { card: tomb_card })
        .unwrap();
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected Delve ChooseCards prompt");
    };
    assert_eq!(min, 0);
    assert_eq!(max, 6);
    assert_eq!(options.len(), 6);

    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: options })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let tomb = on_battlefield(&engine, p0, tombstalker()).expect("Tombstalker entered");
    assert_eq!(pt(&engine, tomb), (5, 5));
    assert!(keywords(&engine, tomb).contains(KeywordSet::FLYING));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        0
    );
}
