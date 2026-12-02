//! Tests for `Protective Bubble` (`1fba543c-bd22-4f7b-9ff4-0631af8ee814`).
use super::*;

fn protective_bubble() -> CardIndex {
    card_index("1fba543c-bd22-4f7b-9ff4-0631af8ee814")
}

#[test]
fn protective_bubble_grants_shroud_and_unblockability() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(543, island())
        .battlefield(
            0,
            &[island(), island(), island(), island(), grizzly_bears()],
        )
        .battlefield(1, &[serra_angel()])
        .hand(0, &[protective_bubble()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w5_cast_aura(&mut engine, p0, protective_bubble(), bears);

    assert!(keywords(&engine, bears).contains(KeywordSet::SHROUD));
    let blockers = attack_and_collect_blocks(&mut engine, bears, p1);
    assert!(blockers.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 18);
}
