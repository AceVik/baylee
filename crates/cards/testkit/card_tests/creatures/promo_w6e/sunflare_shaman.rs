//! `crates/cards/sets/2008/src/mor/sunflare_shaman.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sunflare_shaman() -> CardIndex {
    card_index("0391691f-6708-481a-93a5-6677e6fa2ff3")
}

#[test]
fn sunflare_shaman_deals_graveyard_elemental_count_damage_to_target_and_self() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[sunflare_shaman()])
            .hand(0, &[earth_elemental(), earth_elemental()]),
    );
    let shaman = on_battlefield(&e, p0, sunflare_shaman()).expect("Shaman");
    let _ = hand_to_graveyard(&mut e, p0, earth_elemental());
    let _ = hand_to_graveyard(&mut e, p0, earth_elemental());

    float_all_mana(&mut e, p0, 2);
    activate(&mut e, p0, sunflare_shaman(), 0);
    choose_targets(&mut e, p0, vec![], vec![p1]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(e.state().players[1].life, 18);
    assert_eq!(
        e.state().object(shaman).expect("died").zone,
        Zone::Graveyard
    );
}
