//! `Beast Within` — `{2}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn beast_within() -> CardIndex {
    card_index("7735eeba-693b-47e2-bd51-414379cf1016")
}

/// Oracle: "Destroy target permanent. Its controller creates a 3/3 green Beast
/// creature token."
#[test]
fn beast_within_destroys_any_permanent_and_gives_its_controller_a_three_three_beast() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[beast_within(), beast_within()])
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), forest(), forest()],
        )
        .battlefield(1, &[island(), index::DARKSTEEL_CITADEL])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_island = on_battlefield(&engine, p1, island()).unwrap();
    let citadel = on_battlefield(&engine, p1, index::DARKSTEEL_CITADEL).unwrap();

    // Target P1's land: Island destroyed, P1 creates a 3/3 green Beast token.
    cast_from_hand(&mut engine, p0, beast_within());
    aim_at(&mut engine, p0, p1_island);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, p1_island),
        Zone::Graveyard
    );

    // Target P1's indestructible Darksteel Citadel: stays, P1 STILL gets a second Beast token.
    cast_from_hand(&mut engine, p0, beast_within());
    aim_at(&mut engine, p0, citadel);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, citadel),
        Zone::Battlefield
    );

    let p1_beasts: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == p1 && o.card.is_none())
        })
        .collect();
    assert_eq!(p1_beasts.len(), 2);
    for beast in p1_beasts {
        assert_eq!(pt(&engine, beast), (3, 3));
        assert_eq!(
            partials_w1b_kit::colors_of(&engine, beast),
            ColorSet::of(Color::Green)
        );
    }
}
