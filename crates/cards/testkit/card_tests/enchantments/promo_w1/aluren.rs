//! `cards/1997/src/tmp/aluren.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn aluren() -> CardIndex {
    card_index("44e02e70-07ab-4795-8037-55185bd11d54")
}

fn oath_of_lieges() -> CardIndex {
    card_index("87038354-6762-4069-be34-7d40ae308a8d")
}

/// `Aluren` ({2}{G}{G}, Enchantment):
/// Any player may cast creature spells with mana value 3 or less without paying
/// their mana costs and as though they had flash.
#[test]
fn aluren_lets_any_player_cast_low_mv_creatures_for_free_at_instant_speed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[aluren()])
        .hand(0, &[llanowar_elves()])
        .hand(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let aluren_id = on_battlefield(&engine, p0, aluren()).unwrap();

    // P0 passes in P0's main phase -> P1 casts MV 2 Grizzly Bears for {0} at instant speed!
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    let Pending::Priority { player, legal, .. } = engine.pending().clone() else {
        let pending = engine.pending();
        panic!("expected P1 priority in P0 main phase, got {pending:?}")
    };
    assert_eq!(player, p1);
    let their_bears = in_hand(&engine, p1, grizzly_bears()).unwrap();
    assert!(legal.castable.contains(&their_bears));

    cast_with_floating(&mut engine, p1, grizzly_bears());
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Permission(Some(aluren_id)));
        engine.apply(p1, PlayerAction::ChooseMode(slot)).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());

    // During P1's main phase, P0 casts MV 1 Llanowar Elves for {0} with flash.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::Priority { player, legal, .. } = engine.pending().clone() else {
        let pending = engine.pending();
        panic!("expected P0 priority in P1 main phase, got {pending:?}")
    };
    assert_eq!(player, p0);
    let my_elves = in_hand(&engine, p0, llanowar_elves()).unwrap();
    assert!(legal.castable.contains(&my_elves));

    cast_with_floating(&mut engine, p0, llanowar_elves());
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Permission(Some(aluren_id)));
        engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
}

/// Creatures with mana value 4+ and noncreature spells MV <= 3 do not gain
/// free casting or flash from `Aluren`.
#[test]
fn aluren_ignores_high_mv_creatures_and_noncreature_spells() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[aluren(), plains(), plains(), plains(), plains(), plains()],
        )
        .hand(0, &[serra_angel(), oath_of_lieges()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Without tapping lands, P0 cannot cast MV 5 Serra Angel; noncreature MV 2 Oath requires {1}{W}.
    let angel = in_hand(&engine, p0, serra_angel()).unwrap();
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected P0 main priority")
    };
    // With 5 plains available via mana payment, Serra Angel IS castable on P0's own main phase,
    // so check opponent's turn with 5 untapped plains: neither gains flash!
    assert!(legal.payable.contains(&angel));

    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::Priority { player, legal, .. } = engine.pending().clone() else {
        panic!("expected P0 priority in P1 main phase")
    };
    assert_eq!(player, p0);
    let angel = in_hand(&engine, p0, serra_angel()).unwrap();
    let oath = in_hand(&engine, p0, oath_of_lieges()).unwrap();
    assert!(
        !legal.castable_once_paid(angel),
        "MV 5 creature has no flash"
    );
    assert!(
        !legal.castable_once_paid(oath),
        "noncreature MV 2 enchantment has no flash"
    );
}
