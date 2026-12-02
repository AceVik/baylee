//! `cards/2003/src/scg/dragon_wings.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dragon_wings() -> CardIndex {
    card_index("85271333-af96-447a-8a16-9fadf0eaedb2")
}

/// `Dragon Wings` ({1}{U}, Enchantment — Aura):
/// Cycling `{1}{U}` draws a card into the graveyard; ignores MV < 6, and
/// returns from graveyard attached to MV 6+ creature granting flying.
#[test]
fn dragon_wings_cycles_ignores_mv_five_and_attaches_flying_to_mv_six_plus() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                forest(),
                forest(),
                forest(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[dragon_wings(), earth_elemental(), rootbreaker_wurm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Activate Cycling {1}{U} (abilities[1]) -> draws a card and discards Dragon Wings.
    let lib_before = library_size(&engine, p0);
    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| islands.contains(&id));
    activate(&mut engine, p0, dragon_wings(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert!(in_graveyard(&engine, p0, dragon_wings()).is_some());

    // MV 5 Earth Elemental does not return Dragon Wings from graveyard.
    let mountains = all_on_battlefield(&engine, p0, mountain());
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| {
        mountains.contains(&id) || forests.contains(&id)
    });
    cast_with_floating(&mut engine, p0, earth_elemental());
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, dragon_wings()).is_some());

    // Untap -> MV 7 Rootbreaker Wurm triggers graveyard return attached with flying!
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
    let wings = on_battlefield(&engine, p0, dragon_wings()).unwrap();
    assert_eq!(aura_kit::attached_to(&engine, wings), Some(wurm));
    assert!(keywords(&engine, wurm).contains(KeywordSet::FLYING));
}
