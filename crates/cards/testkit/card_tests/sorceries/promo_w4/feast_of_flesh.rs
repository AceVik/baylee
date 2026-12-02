//! `cards/sorceries/promo_w4/feast_of_flesh.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "6f214306-1664-41ec-b999-1b7471bbcbd6"
fn feast_of_flesh() -> CardIndex {
    card_index("6f214306-1664-41ec-b999-1b7471bbcbd6")
}

/// `Feast of Flesh` (`{B}`): deals X damage to target creature and gains X life,
/// where X is 1 plus the number of cards named `Feast of Flesh` across all
/// graveyards.
#[test]
fn feast_of_flesh_scales_with_copies_across_all_graveyards() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp()])
        .battlefield(1, &[index::GRIZZLY_BEARS, fangren_hunter()])
        .hand(0, &[feast_of_flesh(), feast_of_flesh()])
        .hand(1, &[feast_of_flesh()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Seed 1 copy in opponent's graveyard -> first cast deals 1 + 1 = 2 and gains 2.
    hand_to_graveyard(&mut engine, p1, feast_of_flesh());

    let swamps = all_on_battlefield(&engine, p0, swamp());
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let hunter = on_battlefield(&engine, p1, fangren_hunter()).unwrap();

    tap_mana_where(&mut engine, p0, |id| id == swamps[0]);
    cast_with_floating(&mut engine, p0, feast_of_flesh());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some(),
        "1 + 1 opponent graveyard copy = 2 damage kills 2/2 Bears"
    );
    assert_eq!(engine.state().players[0].life, 22);

    // Now 2 copies exist across both graveyards -> second cast deals 1 + 2 = 3 and gains 3.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, feast_of_flesh());
    aim_at(&mut engine, p0, hunter);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(hunter).unwrap().damage,
        3,
        "1 + 2 graveyard copies = 3 damage marked on 4/4 Fangren Hunter"
    );
    assert_eq!(engine.state().players[0].life, 25);
}
