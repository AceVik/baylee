//! Neurok Prodigy — {2}{U} — Creature — Human Wizard (2/1)
//! "Flying; Discard an artifact card: Return this creature to its owner's hand."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn neurok_prodigy() -> CardIndex {
    card_index("910860ce-d617-48c1-b44d-b1d95cdd006f")
}

fn welding_jar() -> CardIndex {
    card_index("e4a6c421-bef1-4360-a2dc-ae9c61d86b2f")
}

#[test]
fn neurok_prodigy_requires_artifact_discard_to_bounce_itself_at_instant_speed() {
    let mut e1 = lk::game(19, &[neurok_prodigy()], &[], &[plains()], &[]);
    assert!(!lk::offered(&e1, neurok_prodigy(), lk::P0, 0));

    let mut e = lk::game(
        20,
        &[neurok_prodigy()],
        &[],
        &[plains(), welding_jar()],
        &[lightning_bolt()],
    );
    let prodigy = lk::obj(&e, lk::P0, neurok_prodigy());
    let jar = in_hand(&e, lk::P0, welding_jar()).expect("artifact in hand");
    let bolt_targets = &[prodigy];
    assert!(keywords(&e, prodigy).contains(KeywordSet::FLYING));
    assert!(lk::offered(&e, neurok_prodigy(), lk::P0, 0));

    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    lk::aim(&mut e, bolt_targets, &[]);
    lk::pass_once(&mut e);

    activate(&mut e, lk::P0, neurok_prodigy(), 0);
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected discard artifact prompt, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options, vec![jar]);
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![jar] })
        .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, welding_jar()).is_some());
    assert!(in_hand(&e, lk::P0, neurok_prodigy()).is_some());
    assert!(in_graveyard(&e, lk::P1, lightning_bolt()).is_some());
}
