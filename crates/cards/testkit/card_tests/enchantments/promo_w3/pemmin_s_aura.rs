//! `cards/2003/src/scg/pemmin_s_aura.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pemmin_s_aura() -> CardIndex {
    card_index("ada2f380-bca7-4d64-9587-bab11c776ba8")
}

/// `Pemmin's Aura` ({1}{U}{U}, Enchantment — Aura):
/// Grants `{U}: Untap`, `{U}: Flying until EOT`, `{U}: Shroud until EOT`, and
/// `{1}: +1/-1 or -1/+1 until EOT` (`Pending::ChooseCastMode`).
#[test]
fn pemmin_s_aura_untaps_grants_evasion_shroud_and_modal_pt_shift() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                llanowar_elves(),
            ],
        )
        .battlefield(1, &[mountain()])
        .hand(0, &[pemmin_s_aura()])
        .hand(1, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let islands = all_on_battlefield(&engine, p0, island());

    // Cast Pemmin's Aura onto Llanowar Elves.
    tap_mana_where(&mut engine, p0, |id| islands[..3].contains(&id));
    cast_with_floating(&mut engine, p0, pemmin_s_aura());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elves],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Tap Elves for {G}, then untap it with ability 1 ({U}).
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: elves,
                ability_index: 0,
            },
        )
        .unwrap();
    assert!(is_tapped(&engine, elves));
    tap_mana_where(&mut engine, p0, |id| id == islands[3]);
    activate(&mut engine, p0, pemmin_s_aura(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert!(!is_tapped(&engine, elves));

    // Ability 2 grants flying; ability 4 chooses mode 0 (+1/-1) then mode 1 (-1/+1)? Use +1/-1? Wait: 1/1 -> 2/0 dies! Use mode 1 (-1/+1 -> 0/2)!
    tap_mana_where(&mut engine, p0, |id| id == islands[4]);
    activate(&mut engine, p0, pemmin_s_aura(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, elves).contains(KeywordSet::FLYING));

    tap_mana_where(&mut engine, p0, |id| id == islands[5]);
    activate(&mut engine, p0, pemmin_s_aura(), 4);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    engine.apply(p0, PlayerAction::ChooseMode(1)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (0, 2));

    // Ability 3 grants shroud -> P1's Shock cannot target Elves!
    tap_mana_where(&mut engine, p0, |id| id == islands[6]);
    activate(&mut engine, p0, pemmin_s_aura(), 3);
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, elves).contains(KeywordSet::SHROUD));

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, shock());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(!options.contains(&elves));
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 18);
}
