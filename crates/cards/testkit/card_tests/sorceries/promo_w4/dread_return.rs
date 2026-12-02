//! `cards/sorceries/promo_w4/dread_return.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "352b64d2-2ae5-44ee-a64f-94932ef545d3"
fn dread_return() -> CardIndex {
    card_index("352b64d2-2ae5-44ee-a64f-94932ef545d3")
}

/// `Dread Return` (`{2}{B}{B}`, Flashback—Sacrifice three creatures): reanimates
/// a creature card from your graveyard, then flashes back by sacrificing three
/// creatures (for zero mana) to reanimate another and exile itself.
#[test]
fn dread_return_reanimates_from_hand_and_flashes_back_by_sacrificing_three() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                index::LLANOWAR_ELVES,
                index::GRIZZLY_BEARS,
                index::SAVANNAH_LIONS,
            ],
        )
        .hand(0, &[dread_return(), fangren_hunter(), index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let swamps = all_on_battlefield(&engine, p0, swamp());
    let elf = on_battlefield(&engine, p0, index::LLANOWAR_ELVES).unwrap();
    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let lions = on_battlefield(&engine, p0, index::SAVANNAH_LIONS).unwrap();
    let hunter = hand_to_graveyard(&mut engine, p0, fangren_hunter());
    let giant = hand_to_graveyard(&mut engine, p0, index::HILL_GIANT);

    // 1. Cast from hand for {2}{B}{B} to reanimate Fangren Hunter.
    tap_mana_where(&mut engine, p0, |id| swamps.contains(&id));
    cast_with_floating(&mut engine, p0, dread_return());
    aim_at(&mut engine, p0, hunter);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(hunter).unwrap().zone,
        Zone::Battlefield
    );
    let buried_return = in_graveyard(&engine, p0, dread_return()).unwrap();
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);

    // 2. Flashback from graveyard for 0 mana by sacrificing 3 creatures.
    assert!(priority_offer(&engine).castable.contains(&buried_return));
    engine
        .apply(
            p0,
            PlayerAction::CastSpell {
                card: buried_return,
            },
        )
        .unwrap();

    let mut to_sacrifice = [elf, bears, lions].into_iter();
    for _ in 0..8 {
        match engine.pending().clone() {
            Pending::ChooseCastMode { .. } => {
                let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
                engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
            }
            Pending::ChooseTargets { .. } => {
                aim_at(&mut engine, p0, giant);
            }
            Pending::ChooseCards { .. } => {
                let victim = to_sacrifice.next().expect("exactly 3 creature sacrifices");
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseObjects {
                            objects: vec![victim],
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }
    assert!(
        to_sacrifice.next().is_none(),
        "all three creature sacrifices were paid for Flashback"
    );
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(giant).unwrap().zone,
        Zone::Battlefield,
        "Hill Giant reanimated via Flashback"
    );
    assert_eq!(engine.state().object(elf).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().object(bears).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().object(lions).unwrap().zone, Zone::Graveyard);
    assert_eq!(
        engine.state().object(buried_return).unwrap().zone,
        Zone::Exile,
        "flashed-back Dread Return is exiled"
    );
}
