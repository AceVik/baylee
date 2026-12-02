//! `cards/2001/src/pls/lashknife_barrier.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn lashknife_barrier() -> CardIndex {
    card_index("7e529372-cec7-40d7-a1ac-1dce1764f8b2")
}

/// `Lashknife Barrier` ({2}{W}, Enchantment):
/// Enters to draw a card, reduces damage dealt to creatures you control by 1
/// (`Shock` leaves a 2/2 alive; `Lightning Bolt` deals 2 and kills it), while
/// leaving damage to opponents' creatures and to you unreduced.
#[test]
fn lashknife_barrier_draws_on_etb_and_reduces_damage_to_your_creatures_by_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                mountain(),
                mountain(),
                mountain(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(
            0,
            &[lashknife_barrier(), shock(), shock(), lightning_bolt()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    let plains_ids = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| plains_ids.contains(&id));
    cast_with_floating(&mut engine, p0, lashknife_barrier());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), lib_before - 1);

    let my_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let their_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let mountains = all_on_battlefield(&engine, p0, mountain());

    // Shock (2 - 1 = 1) on my 2/2 Grizzly Bears -> survives.
    tap_mana_where(&mut engine, p0, |id| id == mountains[0]);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![my_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());

    // Shock on opponent's 2/2 Bears -> unreduced 2 damage kills it.
    tap_mana_where(&mut engine, p0, |id| id == mountains[1]);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![their_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());

    // Lightning Bolt (3 - 1 = 2) finishes my Bears (already 1 dmg + 2 = 3 >= 2).
    tap_mana_where(&mut engine, p0, |id| id == mountains[2]);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![my_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
}
