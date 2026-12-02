//! `cards/1999/src/mmq/vernal_equinox.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn vernal_equinox() -> CardIndex {
    card_index("2241ef7d-3e9d-44ee-88ac-e8ad6fb2444e")
}

fn oath_of_lieges() -> CardIndex {
    card_index("87038354-6762-4069-be34-7d40ae308a8d")
}

/// `Vernal Equinox` ({3}{G}, Enchantment):
/// Any player may cast creature and enchantment spells with flash, while
/// sorceries remain restricted to their controller's main phase.
#[test]
fn vernal_equinox_grants_flash_to_creatures_and_enchantments_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                vernal_equinox(),
                plains(),
                plains(),
                forest(),
                forest(),
                island(),
                island(),
                island(),
            ],
        )
        .battlefield(1, &[mountain(), mountain(), mountain()])
        .hand(
            0,
            &[grizzly_bears(), oath_of_lieges(), counsel_of_the_soratami()],
        )
        .hand(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // P0 passes in P0's main phase -> P1 casts creature Gray Ogre at instant speed!
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    let Pending::Priority { player, legal, .. } = engine.pending().clone() else {
        panic!("expected P1 priority in P0 main phase")
    };
    assert_eq!(player, p1);
    let ogre = in_hand(&engine, p1, gray_ogre()).unwrap();
    assert!(legal.castable_once_paid(ogre));
    cast_from_hand(&mut engine, p1, gray_ogre());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_some());

    // During P1's main phase, P0 can flash creature and enchantment, NOT sorcery.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::Priority { player, legal, .. } = engine.pending().clone() else {
        panic!("expected P0 priority in P1 main phase")
    };
    assert_eq!(player, p0);
    let bears = in_hand(&engine, p0, grizzly_bears()).unwrap();
    let oath = in_hand(&engine, p0, oath_of_lieges()).unwrap();
    let sorcery = in_hand(&engine, p0, counsel_of_the_soratami()).unwrap();
    assert!(legal.castable_once_paid(bears), "creature gains flash");
    assert!(legal.castable_once_paid(oath), "enchantment gains flash");
    assert!(
        !legal.castable_once_paid(sorcery),
        "sorcery does not gain flash"
    );

    let plains_ids = all_on_battlefield(&engine, p0, plains());
    let forest_ids = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| {
        id == forest_ids[0] || id == forest_ids[1]
    });
    cast_with_floating(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());

    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    tap_mana_where(&mut engine, p0, |id| {
        id == plains_ids[0] || id == plains_ids[1]
    });
    cast_with_floating(&mut engine, p0, oath_of_lieges());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, oath_of_lieges()).is_some());
}
