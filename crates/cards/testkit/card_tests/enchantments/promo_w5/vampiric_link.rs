//! Tests for `Vampiric Link` (`3f4521b4-1efd-4592-a50d-5ee9918df177`).
use super::*;

fn vampiric_link() -> CardIndex {
    card_index("3f4521b4-1efd-4592-a50d-5ee9918df177")
}

#[test]
fn vampiric_link_gains_life_on_combat_and_noncombat_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(557, swamp())
        .battlefield(
            0,
            &[swamp(), swamp(), prodigal_sorcerer(), coral_commando()],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[vampiric_link(), vampiric_link()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tim = on_battlefield(&engine, p0, prodigal_sorcerer()).unwrap();
    let commando = on_battlefield(&engine, p0, coral_commando()).unwrap();
    let blocker = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, vampiric_link());
    aim_at(&mut engine, p0, tim);
    pass_until(&mut engine, stack_is_empty);

    cast_with_floating(&mut engine, p0, vampiric_link());
    aim_at(&mut engine, p0, commando);
    pass_until(&mut engine, stack_is_empty);

    activate(&mut engine, p0, prodigal_sorcerer(), 0);
    w5_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 21);
    assert_eq!(life_of(&engine, p1), 19);

    attack_with_all(&mut engine, &[commando], p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(blocker, commando)],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 24);
}
