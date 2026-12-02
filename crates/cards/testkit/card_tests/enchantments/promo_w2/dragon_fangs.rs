//! `cards/2003/src/scg/dragon_fangs.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dragon_fangs() -> CardIndex {
    card_index("0131d2ac-d677-45fd-9729-a5428139cb5b")
}

/// `Dragon Fangs` ({1}{G}, Enchantment — Aura):
/// Grants +1/+1 and trample, ignores MV < 6 entering, and returns from
/// graveyard attached when a creature with mana value 6 or greater enters.
#[test]
fn dragon_fangs_pumps_with_trample_and_returns_for_mv_six_plus() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                mountain(),
                mountain(),
                mountain(),
                llanowar_elves(),
            ],
        )
        .hand(
            0,
            &[
                dragon_fangs(),
                shock(),
                earth_elemental(),
                rootbreaker_wurm(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| id == forests[0] || id == forests[1]);
    cast_with_floating(&mut engine, p0, dragon_fangs());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elves],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, elves), (2, 2));
    assert!(keywords(&engine, elves).contains(KeywordSet::TRAMPLE));

    let mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| id == mountains[0]);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, dragon_fangs()).is_some());

    // MV 5 Earth Elemental does not trigger return from graveyard.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    let forests = all_on_battlefield(&engine, p0, forest());
    let mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| {
        id == forests[0]
            || id == forests[1]
            || id == forests[2]
            || id == mountains[0]
            || id == mountains[1]
    });
    cast_with_floating(&mut engine, p0, earth_elemental());
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, dragon_fangs()).is_some());

    // MV 7 Rootbreaker Wurm triggers graveyard return attached -> 7/7 with trample.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, rootbreaker_wurm());
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                ..
            } if *player == p0
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let wurm = on_battlefield(&engine, p0, rootbreaker_wurm()).unwrap();
    let fangs = on_battlefield(&engine, p0, dragon_fangs()).unwrap();
    assert_eq!(aura_kit::attached_to(&engine, fangs), Some(wurm));
    assert_eq!(pt(&engine, wurm), (7, 7));
    assert!(keywords(&engine, wurm).contains(KeywordSet::TRAMPLE));
}
