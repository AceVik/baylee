//! `cards/artifacts/.../key_to_the_city.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn key_to_the_city() -> CardIndex {
    card_index("a242c9bf-dab6-4996-bb3a-b4356f9ed0c9")
}

/// `{T}`, Discard makes up to one target creature unblockable this turn, and
/// untapping Key to the City offers `{2}` to draw a card.
#[test]
fn key_to_the_city_grants_unblockable_and_offers_pay_two_to_draw_on_untap() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[key_to_the_city(), gray_ogre(), plains(), plains()])
        .battlefield(1, &[hill_giant()])
        .hand(0, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let key = on_battlefield(&engine, p0, key_to_the_city()).expect("Key on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let discard_card = in_hand(&engine, p0, plains()).expect("Plains in hand");

    activate(&mut engine, p0, key_to_the_city(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    let Pending::ChooseCards { prompt, .. } = engine.pending().clone() else {
        panic!("expected discard prompt");
    };
    assert_eq!(prompt, ChoicePrompt::Discard);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discard_card],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, key));
    assert!(keywords(&engine, ogre).contains(KeywordSet::UNBLOCKABLE));

    let blocks = attack_and_collect_blocks(&mut engine, ogre, p1);
    assert!(blocks.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);

    // On p0's next untap, Key untaps and offers {2} to draw a card.
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
    });
    let lib_before = library_size(&engine, p0);
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    if matches!(engine.pending(), Pending::Priority { .. }) {
        tap_all_mana(&mut engine, p0);
    }
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 1);
}
