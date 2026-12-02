//! Tests for `Armored Ascension` (`916db499-7f0a-45f7-8abe-94818a53e494`).
use super::*;

fn armored_ascension() -> CardIndex {
    card_index("916db499-7f0a-45f7-8abe-94818a53e494")
}

#[test]
fn armored_ascension_counts_your_plains_and_grants_flying() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(505, plains())
        .battlefield(
            0,
            &[plains(), plains(), plains(), plains(), grizzly_bears()],
        )
        .battlefield(1, &[plains(), plains(), grizzly_bears()])
        .hand(0, &[armored_ascension(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w5_cast_aura(&mut engine, p0, armored_ascension(), bears);

    assert_eq!(pt(&engine, bears), (6, 6));
    assert!(keywords(&engine, bears).contains(KeywordSet::FLYING));

    let extra_plains = in_hand(&engine, p0, plains()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: extra_plains })
        .unwrap();
    assert_eq!(pt(&engine, bears), (7, 7));

    let blockers = attack_and_collect_blocks(&mut engine, bears, p1);
    assert!(blockers.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 13);
}
