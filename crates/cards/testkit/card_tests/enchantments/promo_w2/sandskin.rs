//! `cards/2002/src/ons/sandskin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sandskin() -> CardIndex {
    card_index("13628636-7fc1-426e-abac-07fc35caf81b")
}

/// `Sandskin` ({2}{W}, Enchantment — Aura):
/// Prevents all combat damage dealt to and dealt by enchanted creature, while
/// leaving noncombat spell damage unprevented.
#[test]
fn sandskin_prevents_combat_damage_both_ways_but_not_spell_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), earth_elemental()])
        .battlefield(1, &[grizzly_bears(), mountain(), mountain()])
        .hand(0, &[sandskin()])
        .hand(1, &[lightning_bolt(), shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elemental = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    cast_from_hand(&mut engine, p0, sandskin());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elemental],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Attack with 4/5 Earth Elemental, blocked by 2/2 Bears -> neither takes combat damage.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elemental, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bears, elemental)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, p0, earth_elemental()).is_some());

    // On P1's main phase, Lightning Bolt (3) + Shock (2) kill Earth Elemental: noncombat is unprevented.
    reach_their_main_phase(&mut engine, p1);
    let mountains = all_on_battlefield(&engine, p1, mountain());
    tap_mana_where(&mut engine, p1, |id| id == mountains[0]);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![elemental],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, earth_elemental()).is_some());

    tap_mana_where(&mut engine, p1, |id| id == mountains[1]);
    cast_with_floating(&mut engine, p1, shock());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![elemental],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, earth_elemental()).is_some());
}
