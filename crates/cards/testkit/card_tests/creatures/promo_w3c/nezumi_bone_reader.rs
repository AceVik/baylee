//! Nezumi Bone-Reader — {1}{B} — Creature — Rat Shaman (1/1)
//! "{B}, Sacrifice a creature: Target player discards a card. Activate only as a sorcery."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn nezumi_bone_reader() -> CardIndex {
    card_index("c77f8fee-8d2d-4cec-948f-2ca3e5b64070")
}

#[test]
fn nezumi_bone_reader_sacrifices_creature_to_make_target_player_discard_at_sorcery_speed() {
    let mut e = lk::game(
        21,
        &[nezumi_bone_reader(), savannah_lions()],
        &[],
        &[lightning_bolt()],
        &[grizzly_bears(), plains()],
    );
    let reader = lk::obj(&e, lk::P0, nezumi_bone_reader());
    let lions = lk::obj(&e, lk::P0, savannah_lions());
    let p1_bears = in_hand(&e, lk::P1, grizzly_bears()).expect("P1 holds Bears");

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Red, 1)],
    );
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[], &[lk::P1]);
    assert!(!lk::offered(&e, nezumi_bone_reader(), lk::P0, 0));
    lk::settle(&mut e);

    assert!(lk::offered(&e, nezumi_bone_reader(), lk::P0, 0));
    activate(&mut e, lk::P0, nezumi_bone_reader(), 0);
    lk::aim(&mut e, &[], &[lk::P1]);
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected creature sacrifice choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert!(options.contains(&lions));
    assert!(options.contains(&reader));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![lions],
        },
    )
    .unwrap();

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { player, .. } = e.pending().clone() else {
        panic!("expected P1 discard choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P1);
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![p1_bears],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, savannah_lions()).is_some());
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    lk::pass_once(&mut e);
    assert!(!lk::offered(&e, nezumi_bone_reader(), lk::P0, 0));
}
