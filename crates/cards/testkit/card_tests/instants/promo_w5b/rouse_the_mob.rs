//! `Rouse the Mob` — `{R}` instant with strive `{2}{R}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rouse_the_mob() -> CardIndex {
    card_index("bc8b2b89-7118-4662-beda-9108cd08491b")
}

/// Oracle: "Strive — This spell costs {2}{R} more to cast for each target beyond the first.
/// Any number of target creatures each get +2/+0 and gain trample until end of turn."
#[test]
fn rouse_the_mob_strives_pumps_and_tramples_combat_damage_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[rouse_the_mob()])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let opp_van = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, rouse_the_mob());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, vanguard],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (4, 2));
    assert!(keywords(&engine, bears).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&engine, vanguard), (4, 1));
    assert!(keywords(&engine, vanguard).contains(KeywordSet::TRAMPLE));

    partials_w1b_kit::declare_attack(&mut engine, &[bears, vanguard], p1);
    partials_w1b_kit::drive(
        &mut engine,
        |e| e.state().turn.phase == Phase::SecondMain,
        |_, pending| match pending {
            Pending::ChooseBlockers { .. } => Some(PlayerAction::DeclareBlockers {
                blockers: vec![(opp_van, bears)],
            }),
            _ => None,
        },
    );

    assert!(in_graveyard(&engine, p1, index::ELITE_VANGUARD).is_some());
    assert_eq!(life_of(&engine, p1), 13, "3 trample + 4 unblocked = 7 dmg");

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::TRAMPLE));
}
