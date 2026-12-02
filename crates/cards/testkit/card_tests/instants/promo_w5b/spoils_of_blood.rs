//! `Spoils of Blood` — `{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn spoils_of_blood() -> CardIndex {
    card_index("26516566-c837-428d-bc81-582c74da2c28")
}

/// Oracle: "Create an X/X black Horror creature token, where X is the number of creatures that died this turn."
#[test]
fn spoils_of_blood_creates_token_sized_by_creatures_that_died_this_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[lightning_bolt(), lightning_bolt(), spoils_of_blood()])
        .battlefield(0, &[mountain(), mountain(), swamp(), index::LLANOWAR_ELVES])
        .battlefield(1, &[index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_elves = on_battlefield(&engine, p0, index::LLANOWAR_ELVES).unwrap();
    let opp_van = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();
    let mtns: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0 && o.card.is_some_and(|c| c.index == mountain())
            })
        })
        .collect();

    // Kill two creatures across both players -> X = 2.
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: mtns[0] })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    aim_at(&mut engine, p0, own_elves);
    pass_until(&mut engine, stack_is_empty);

    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: mtns[1] })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    aim_at(&mut engine, p0, opp_van);
    pass_until(&mut engine, stack_is_empty);

    let sw = on_battlefield(&engine, p0, swamp()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: sw })
        .unwrap();
    cast_with_floating(&mut engine, p0, spoils_of_blood());
    pass_until(&mut engine, stack_is_empty);

    let horrors: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0
                    && partials_w1b_kit::has_subtype(
                        &engine,
                        id,
                        baylee_core::generated::subtypes::creature::HORROR,
                    )
            })
        })
        .collect();
    assert_eq!(horrors.len(), 1);
    assert_eq!(pt(&engine, horrors[0]), (2, 2));
    assert_eq!(
        partials_w1b_kit::colors_of(&engine, horrors[0]),
        ColorSet::from_slice(&[Color::Black])
    );
}
