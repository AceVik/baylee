//! Tests for `Utopia Vow` (`917652c7-ac12-4cd7-ab2d-f2260a620d02`).
use super::*;

fn utopia_vow() -> CardIndex {
    card_index("917652c7-ac12-4cd7-ab2d-f2260a620d02")
}

#[test]
fn utopia_vow_grants_any_color_mana_and_forbids_attack_and_block() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(555, forest())
        .battlefield(0, &[forest(), forest(), grizzly_bears()])
        .battlefield(1, &[coral_commando()])
        .hand(0, &[utopia_vow(), unsummon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let commando = on_battlefield(&engine, p1, coral_commando()).unwrap();
    w5_cast_aura(&mut engine, p0, utopia_vow(), bears);

    // Enchanted Bears taps for Blue to bounce Coral Commando.
    w5_activate_granted(&mut engine, p0, bears);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    cast_with_floating(&mut engine, p0, unsummon());
    aim_at(&mut engine, p0, commando);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p1, coral_commando()).is_some());

    // Advance to P0's next turn: untapped enchanted Bears still cannot attack.
    w5_advance_to_turn_main(&mut engine, 3, p0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let Pending::ChooseAttackers { attackers, .. } = engine.pending() else {
        panic!("expected attackers prompt")
    };
    assert!(!attackers.contains(&bears));
}

#[test]
fn utopia_vow_also_prevents_blocking() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(556, forest())
        .battlefield(0, &[forest(), forest(), coral_commando()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[utopia_vow()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let commando = on_battlefield(&engine, p0, coral_commando()).unwrap();
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    w5_cast_aura(&mut engine, p0, utopia_vow(), opp_bears);

    let blockers = attack_and_collect_blocks(&mut engine, commando, p1);
    assert!(!blockers.iter().any(|b| b.blocker == opp_bears));
}
