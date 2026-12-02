//! `Baloth Cage Trap` — `{3}{G}{G}` instant — Trap.

#[allow(clippy::wildcard_imports)]
use super::*;

fn baloth_cage_trap() -> CardIndex {
    card_index("1221bef9-5947-4c32-a74b-b60279bb79bf")
}

/// Oracle: "If an opponent had an artifact enter the battlefield under their control
/// this turn, you may pay {1}{G} rather than pay this spell's mana cost.
/// Create a 4/4 green Beast creature token."
#[test]
fn baloth_cage_trap_unlocks_1g_discount_only_when_opponent_controls_entered_artifact() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[baloth_cage_trap(), index::ORNITHOPTER])
        .hand(1, &[index::ORNITHOPTER])
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Having OUR OWN artifact enter under our control does NOT enable the Trap cost.
    cast_with_floating(&mut engine, p0, index::ORNITHOPTER);
    pass_until(&mut engine, stack_is_empty);
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| id == forests[0] || id == forests[1]);
    let trap = in_hand(&engine, p0, baloth_cage_trap()).unwrap();
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p0 priority");
    };
    assert!(
        !legal.castable.contains(&trap),
        "controller's own artifact entering does not unlock opponent-only Trap cost"
    );

    // On opponent P1's main phase, before P1's artifact enters, Trap cost is still locked.
    reach_their_main_phase(&mut engine, p1);
    let p1_orni = in_hand(&engine, p1, index::ORNITHOPTER).unwrap();
    engine
        .apply(p1, PlayerAction::CastSpell { card: p1_orni })
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    tap_mana_where(&mut engine, p0, |id| id == forests[2] || id == forests[3]);
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p0 priority while Ornithopter is on stack");
    };
    assert!(
        !legal.castable.contains(&trap),
        "artifact still on the stack has not entered the battlefield yet"
    );

    // Let Ornithopter resolve onto P1's battlefield, then P1 passes priority to P0.
    pass_until(&mut engine, stack_is_empty);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();

    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p0 priority with floating {{G}}{{G}}");
    };
    assert!(
        legal.castable.contains(&trap),
        "once opponent's artifact entered this turn, {{1}}{{G}} Trap cost is castable"
    );

    engine
        .apply(p0, PlayerAction::CastSpell { card: trap })
        .unwrap();
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let alt = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Alternative(0)))
            .expect("Trap alternative cost offered");
        engine.apply(p0, PlayerAction::ChooseMode(alt)).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    let beast = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0
                    && o.characteristics().types.contains(TypeSet::CREATURE)
                    && o.card.is_none()
            })
        })
        .expect("4/4 green Beast token created");
    assert_eq!(pt(&engine, beast), (4, 4));
    assert_eq!(
        partials_w1b_kit::colors_of(&engine, beast),
        ColorSet::of(Color::Green)
    );
}

/// Normal {3}{G}{G} cast works unconditionally without any artifact having entered.
#[test]
fn baloth_cage_trap_normal_cost_creates_beast_token() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[baloth_cage_trap()])
        .battlefield(0, &[forest(), forest(), forest(), forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, baloth_cage_trap());
    pass_until(&mut engine, stack_is_empty);

    let beast = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0
                    && o.characteristics().types.contains(TypeSet::CREATURE)
                    && o.card.is_none()
            })
        })
        .expect("4/4 Beast token entered battlefield");
    assert_eq!(pt(&engine, beast), (4, 4));
    assert_eq!(
        partials_w1b_kit::colors_of(&engine, beast),
        ColorSet::of(Color::Green)
    );
}
