//! `Bar the Door` — `{2}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bar_the_door() -> CardIndex {
    card_index("1ecd7248-ff28-4e12-b72a-0cb279ec7561")
}

/// Oracle: "Creatures you control get +0/+4 until end of turn."
#[test]
fn bar_the_door_boosts_toughness_by_four_until_eot_saving_from_bolt() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[bar_the_door(), index::LIGHTNING_BOLT])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                mountain(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();

    for id in engine.state().zones.list(ZoneLocation::Battlefield).clone() {
        if engine
            .state()
            .object(id)
            .is_some_and(|o| o.controller == p0 && o.card.is_some_and(|c| c.index == plains()))
        {
            engine
                .apply(p0, PlayerAction::ActivateManaAbility { source: id })
                .unwrap();
        }
    }
    cast_with_floating(&mut engine, p0, bar_the_door());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (2, 6));
    assert_eq!(
        pt(&engine, vanguard),
        (2, 1),
        "opponent's creature unaffected"
    );

    // Lightning Bolt deals 3 damage to 2/6 Grizzly Bears -> survives thanks to +0/+4.
    cast_from_hand(&mut engine, p0, index::LIGHTNING_BOLT);
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(partials_w1b_kit::zone_of(&engine, bears), Zone::Battlefield);

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, bears), (2, 2));
}
