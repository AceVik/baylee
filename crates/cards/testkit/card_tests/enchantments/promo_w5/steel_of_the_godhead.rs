//! Tests for `Steel of the Godhead` (`90d2e092-6eb8-4d13-bdad-19e7325a8b36`).
use super::*;

fn steel_of_the_godhead() -> CardIndex {
    card_index("90d2e092-6eb8-4d13-bdad-19e7325a8b36")
}

#[test]
fn steel_of_the_godhead_checks_white_blue_and_both_colors() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(550, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                island(),
                sol_ring(),
                sol_ring(),
                sol_ring(),
                serra_zealot(),
                coral_commando(),
                azorius_guildmage(),
            ],
        )
        .hand(
            0,
            &[
                steel_of_the_godhead(),
                steel_of_the_godhead(),
                steel_of_the_godhead(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let white_only = on_battlefield(&engine, p0, serra_zealot()).unwrap();
    let blue_only = on_battlefield(&engine, p0, coral_commando()).unwrap();
    let both = on_battlefield(&engine, p0, azorius_guildmage()).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, steel_of_the_godhead());
    aim_at(&mut engine, p0, white_only);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, white_only), (2, 2));
    assert!(keywords(&engine, white_only).contains(KeywordSet::LIFELINK));

    cast_with_floating(&mut engine, p0, steel_of_the_godhead());
    aim_at(&mut engine, p0, blue_only);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, blue_only), (4, 3));
    assert!(!keywords(&engine, blue_only).contains(KeywordSet::LIFELINK));

    cast_with_floating(&mut engine, p0, steel_of_the_godhead());
    aim_at(&mut engine, p0, both);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, both), (4, 4));
    assert!(keywords(&engine, both).contains(KeywordSet::LIFELINK));
}

#[test]
fn steel_of_the_godhead_is_unblockable_and_gains_life_on_combat() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(551, plains())
        .battlefield(0, &[plains(), plains(), island(), azorius_guildmage()])
        .battlefield(1, &[serra_angel()])
        .hand(0, &[steel_of_the_godhead()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let guildmage = on_battlefield(&engine, p0, azorius_guildmage()).unwrap();
    w5_cast_aura(&mut engine, p0, steel_of_the_godhead(), guildmage);

    let blockers = attack_and_collect_blocks(&mut engine, guildmage, p1);
    assert!(blockers.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 16);
    assert_eq!(life_of(&engine, p0), 24);
}
