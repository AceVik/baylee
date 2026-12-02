//! `cards/sorceries/promo_w3/lava_spike.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::{index, subtypes};

// oracle_id = "2837888c-bfa8-4955-9334-0605ad409f7e"
fn lava_spike() -> CardIndex {
    card_index("2837888c-bfa8-4955-9334-0605ad409f7e")
}

/// `Lava Spike` (`{R}`, Sorcery — Arcane): deals 3 damage to target player or
/// planeswalker, and cannot target creatures.
#[test]
fn lava_spike_damages_player_or_planeswalker_and_excludes_creatures() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain()])
        .battlefield(1, &[karn_the_great_creator(), index::GRIZZLY_BEARS])
        .hand(0, &[lava_spike(), lava_spike()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, lava_spike()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Lava Spike has the Arcane subtype"
    );

    let mtns = all_on_battlefield(&engine, p0, mountain());
    let karn = on_battlefield(&engine, p1, karn_the_great_creator()).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    assert_eq!(
        engine
            .state()
            .object(karn)
            .unwrap()
            .counters
            .get(CounterKind::Loyalty),
        5
    );

    // 1. Target opponent for 3 damage; verify creatures are excluded from targets.
    tap_mana_where(&mut engine, p0, |id| id == mtns[0]);
    cast_with_floating(&mut engine, p0, lava_spike());
    let Pending::ChooseTargets {
        options,
        player_options: players,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected target choice for Lava Spike, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&karn), "planeswalker is a legal target");
    assert!(
        !options.contains(&bears),
        "creatures cannot be targeted by Lava Spike"
    );
    assert!(players.contains(&p0) && players.contains(&p1));

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 17);

    // 2. Target planeswalker for 3 damage (5 -> 2 loyalty).
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, lava_spike());
    aim_at(&mut engine, p0, karn);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine
            .state()
            .object(karn)
            .unwrap()
            .counters
            .get(CounterKind::Loyalty),
        2
    );
}
