//! `Hour of Need` — `{2}{U}` instant with strive `{1}{U}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hour_of_need() -> CardIndex {
    card_index("2002dd67-2347-4869-98de-299074206684")
}

/// Oracle: "Strive — This spell costs {1}{U} more to cast for each target beyond the first.
/// Exile any number of target creatures. For each creature exiled this way, its controller creates a 4/4 blue Sphinx creature token with flying."
#[test]
fn hour_of_need_exiles_both_players_creatures_and_gives_each_controller_a_sphinx() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[hour_of_need()])
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_van = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, hour_of_need());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![own_van, opp_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, own_van), Zone::Exile);
    assert_eq!(partials_w1b_kit::zone_of(&engine, opp_bears), Zone::Exile);

    let sphinxes_of = |seat: PlayerId| -> Vec<ObjectId> {
        engine
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|&id| {
                engine.state().object(id).is_some_and(|o| {
                    o.controller == seat
                        && partials_w1b_kit::has_subtype(
                            &engine,
                            id,
                            baylee_core::generated::subtypes::creature::SPHINX,
                        )
                })
            })
            .collect()
    };

    let p0_sphinxes = sphinxes_of(p0);
    let p1_sphinxes = sphinxes_of(p1);
    assert_eq!(p0_sphinxes.len(), 1);
    assert_eq!(p1_sphinxes.len(), 1);
    assert_eq!(pt(&engine, p0_sphinxes[0]), (4, 4));
    assert!(keywords(&engine, p0_sphinxes[0]).contains(KeywordSet::FLYING));
    assert_eq!(
        partials_w1b_kit::colors_of(&engine, p0_sphinxes[0]),
        ColorSet::from_slice(&[Color::Blue])
    );
    assert_eq!(pt(&engine, p1_sphinxes[0]), (4, 4));
}
