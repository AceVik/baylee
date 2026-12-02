//! `crates/cards/sets/2007/src/lrw/briarhorn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn briarhorn() -> CardIndex {
    card_index("fcc7dd32-2198-446c-9144-e50d56ef53ed")
}

#[test]
fn briarhorn_evoke_pumps_target_at_flash_speed_and_sacrifices() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[llanowar_elves()])
            .hand(0, &[briarhorn()]),
    );
    let elf = on_battlefield(&e, p0, llanowar_elves()).expect("Elf");
    reach_their_main_phase(&mut e, p1);
    e.apply(p1, PlayerAction::PassPriority).unwrap();

    float_all_mana(&mut e, p0, 2);
    cast_with_floating(&mut e, p0, briarhorn());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![elf], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(pt(&e, elf), (4, 4));
    assert!(on_battlefield(&e, p0, briarhorn()).is_none());
}
