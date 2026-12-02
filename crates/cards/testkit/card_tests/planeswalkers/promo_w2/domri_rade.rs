//! `cards/sets/2013/src/gtc/domri_rade.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn domri_rade() -> CardIndex {
    card_index("0c4a2c42-0874-40b4-8d12-47eeadc3e976")
}

#[test]
fn domri_rade_peeks_creature_to_hand_fights_and_grants_emblem_keywords() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_050, forest())
        .battlefield(0, &[domri_rade(), gray_ogre()])
        .battlefield(1, &[llanowar_elves(), gray_ogre()])
        .hand(0, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let domri = on_battlefield(&engine, p0, domri_rade()).expect("Domri deployed");
    let my_ogre = on_battlefield(&engine, p0, gray_ogre()).expect("my ogre");
    let opp_elves = on_battlefield(&engine, p1, llanowar_elves()).expect("opp elves");
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("opp ogre");

    // +1 with creature on top puts it into hand.
    let top_elf = hand_to_library_top(&mut engine, p0, llanowar_elves());
    activate(&mut engine, p0, domri_rade(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || stack_is_empty(e)
    });
    if matches!(engine.pending(), Pending::ChooseCards { .. }) {
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![top_elf],
                },
            )
            .unwrap();
    }
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, llanowar_elves()).is_some());

    // +1 with noncreature (Forest filler) on top leaves it on top.
    cross_into_the_next_own_main(&mut engine, p0);
    let hand_len = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, domri_rade(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || stack_is_empty(e)
    });
    if matches!(engine.pending(), Pending::ChooseCards { .. }) {
        engine
            .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
    }
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_len
    );

    // -2: target creature you control fights another target creature.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, domri_rade(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![my_ogre],
                players: vec![],
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_some());

    // -7: emblem grants double strike, trample, hexproof, haste to your creatures only.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, domri, 4);
    activate(&mut engine, p0, domri_rade(), 2);
    pass_until(&mut engine, stack_is_empty);

    let kw = keywords(&engine, my_ogre);
    assert!(kw.contains(KeywordSet::DOUBLE_STRIKE));
    assert!(kw.contains(KeywordSet::TRAMPLE));
    assert!(kw.contains(KeywordSet::HEXPROOF));
    assert!(kw.contains(KeywordSet::HASTE));
    assert!(!keywords(&engine, opp_ogre).contains(KeywordSet::HASTE));
}
