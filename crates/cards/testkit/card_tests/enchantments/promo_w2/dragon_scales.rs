//! `cards/2003/src/scg/dragon_scales.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dragon_scales() -> CardIndex {
    card_index("04628d92-bd5e-4aff-830d-7b302bd6459e")
}

/// `Dragon Scales` ({1}{W}, Enchantment — Aura):
/// Grants +1/+2 and vigilance, ignores MV < 6 entering, and returns from
/// graveyard attached when an MV 6+ creature enters.
#[test]
fn dragon_scales_grants_plus_one_two_and_vigilance_and_returns_for_mv_six_plus() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                forest(),
                forest(),
                forest(),
                mountain(),
                mountain(),
                llanowar_elves(),
            ],
        )
        .hand(
            0,
            &[
                dragon_scales(),
                lightning_bolt(),
                earth_elemental(),
                rootbreaker_wurm(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let plains_ids = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| plains_ids.contains(&id));
    cast_with_floating(&mut engine, p0, dragon_scales());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elves],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (2, 3));
    assert!(keywords(&engine, elves).contains(KeywordSet::VIGILANCE));

    let mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| id == mountains[0]);
    cast_with_floating(&mut engine, p0, lightning_bolt());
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
    assert!(in_graveyard(&engine, p0, dragon_scales()).is_some());

    // MV 5 Earth Elemental leaves Dragon Scales in graveyard.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    let forests = all_on_battlefield(&engine, p0, forest());
    let mountains = all_on_battlefield(&engine, p0, mountain());
    let plains_ids = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| {
        id == mountains[0]
            || id == mountains[1]
            || id == forests[0]
            || id == forests[1]
            || id == plains_ids[0]
    });
    cast_with_floating(&mut engine, p0, earth_elemental());
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, dragon_scales()).is_some());

    // MV 7 Rootbreaker Wurm returns Dragon Scales attached -> 7/8 with vigilance.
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
    let scales = on_battlefield(&engine, p0, dragon_scales()).unwrap();
    assert_eq!(aura_kit::attached_to(&engine, scales), Some(wurm));
    assert_eq!(pt(&engine, wurm), (7, 8));
    assert!(keywords(&engine, wurm).contains(KeywordSet::VIGILANCE));
}
