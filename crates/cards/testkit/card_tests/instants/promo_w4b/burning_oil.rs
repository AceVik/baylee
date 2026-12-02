//! `Burning Oil` — `{1}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn burning_oil() -> CardIndex {
    card_index("c8e9bec0-43e5-4e84-9e0e-5f3db362f1e4")
}

/// Oracle: "Burning Oil deals 3 damage to target attacking or blocking creature.
/// Flashback {3}{W}"
#[test]
fn burning_oil_hits_attacking_or_blocking_creature_and_exiles_after_flashback() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[burning_oil()])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(
            1,
            &[
                index::HILL_GIANT,
                index::GRIZZLY_BEARS,
                index::SAVANNAH_LIONS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // On P1's combat, P1 attacks with Hill Giant (3/3) and Grizzly Bears (2/2),
    // leaving Savannah Lions back.
    pass_until(&mut engine, |e| {
        e.state().turn.active == p1 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant, Defender::Player(p0)), (bears, Defender::Player(p0))],
            },
        )
        .unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );

    // Cast Burning Oil from hand ({1}{R}) targeting attacking Hill Giant.
    for id in engine.state().zones.list(ZoneLocation::Battlefield).clone() {
        if engine
            .state()
            .object(id)
            .is_some_and(|o| o.controller == p0 && o.card.is_some_and(|c| c.index == mountain()))
        {
            engine
                .apply(p0, PlayerAction::ActivateManaAbility { source: id })
                .unwrap();
        }
    }
    let oil = in_hand(&engine, p0, burning_oil()).unwrap();
    cast_with_floating(&mut engine, p0, burning_oil());
    let options = aim_at(&mut engine, p0, giant);
    assert!(options.contains(&giant));
    assert!(options.contains(&bears));
    assert!(
        !options.contains(&lions),
        "non-attacking, non-blocking creature excluded"
    );
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Graveyard);
    assert_eq!(partials_w1b_kit::zone_of(&engine, oil), Zone::Graveyard);

    // Flashback Burning Oil from graveyard for {3}{W} targeting attacking Grizzly Bears.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    tap_all_mana(&mut engine, p0);
    engine
        .apply(p0, PlayerAction::CastSpell { card: oil })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, bears), Zone::Graveyard);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, oil),
        Zone::Exile,
        "flashback spell is exiled after resolving"
    );
}
