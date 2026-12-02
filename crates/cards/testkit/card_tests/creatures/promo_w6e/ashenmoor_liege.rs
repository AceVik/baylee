//! `crates/cards/sets/2008/src/shm/ashenmoor_liege.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ashenmoor_liege() -> CardIndex {
    card_index("f779754a-3de9-4621-b190-cf32949da0e8")
}

fn ashenmoor_gouger() -> CardIndex {
    card_index("eaedc09f-43b8-42db-a645-0ac3baf1de12")
}

#[test]
fn ashenmoor_liege_buffs_black_and_red_allies_and_punishes_targeting() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(
                0,
                &[ashenmoor_liege(), ashenmoor_gouger(), festering_goblin()],
            )
            .hand(1, &[lightning_bolt()]),
    );
    let liege = on_battlefield(&e, p0, ashenmoor_liege()).expect("Liege");
    let gouger = on_battlefield(&e, p0, ashenmoor_gouger()).expect("Gouger");
    let goblin = on_battlefield(&e, p0, festering_goblin()).expect("Goblin");
    assert_eq!(pt(&e, liege), (4, 1));
    assert_eq!(pt(&e, gouger), (6, 6));
    assert_eq!(pt(&e, goblin), (2, 2));

    reach_their_main_phase(&mut e, p1);
    float_all_mana(&mut e, p1, 1);
    cast_with_floating(&mut e, p1, lightning_bolt());
    choose_targets(&mut e, p1, vec![liege], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(e.state().players[1].life, 16);
    assert_eq!(
        e.state().object(liege).expect("killed").zone,
        Zone::Graveyard
    );
}
