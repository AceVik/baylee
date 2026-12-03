use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{CLOUDSHIFT, DRYAD_ARBOR, GRIZZLY_BEARS, UNSUMMON};

#[test]
fn goblin_grenadiers_only_offers_its_sacrifice_when_unblocked() {
    let grenadiers = card_index("be83a518-cfab-46b1-9fe9-7e3d54311c37");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut blocked = lk::game(SEED, &[grenadiers], &[GRIZZLY_BEARS, mountain()], &[], &[]);
    let attacker = lk::obj(&blocked, p0, grenadiers);
    let blocker = lk::obj(&blocked, p1, GRIZZLY_BEARS);
    lk::attack(&mut blocked, &[attacker]);
    lk::block(&mut blocked, &[(blocker, attacker)]);
    lk::through_combat(&mut blocked);
    assert!(on_battlefield(&blocked, p1, mountain()).is_some());

    for (pay, return_creature, blink_source) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (false, false, true),
    ] {
        let mut engine = lk::game(
            SEED,
            &[grenadiers],
            &[GRIZZLY_BEARS, mountain()],
            &[CLOUDSHIFT],
            &[UNSUMMON],
        );
        let source = lk::obj(&engine, p0, grenadiers);
        let creature = lk::obj(&engine, p1, GRIZZLY_BEARS);
        let land = lk::obj(&engine, p1, mountain());
        lk::attack(&mut engine, &[source]);
        lk::block(&mut engine, &[]);
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        aim_at(&mut engine, p0, creature);
        aim_at(&mut engine, p0, land);

        if blink_source {
            pass_until(
                &mut engine,
                |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
            );
            let version = engine.state().object(source).unwrap().version;
            lk::float(&mut engine, p0, &[(ManaColor::White, 1)]);
            lk::cast_at(&mut engine, p0, CLOUDSHIFT, &[source], &[]);
            assert_ne!(engine.state().object(source).unwrap().version, version);
            assert_eq!(lk::zone_of(&engine, source), Zone::Battlefield);
            assert_eq!(lk::zone_of(&engine, creature), Zone::Battlefield);
            assert_eq!(lk::zone_of(&engine, land), Zone::Battlefield);
            continue;
        }
        if return_creature {
            pass_until(
                &mut engine,
                |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p1),
            );
            lk::float(&mut engine, p1, &[(ManaColor::Blue, 1)]);
            cast_with_floating(&mut engine, p1, UNSUMMON);
            aim_at(&mut engine, p1, creature);
        }
        pass_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::ChooseCards {
                    prompt: ChoicePrompt::CostSacrifice,
                    ..
                }
            )
        });
        let Pending::ChooseCards {
            player,
            options,
            min: 0,
            max: 1,
            ..
        } = engine.pending()
        else {
            panic!("expected an optional sacrifice of the source");
        };
        assert_eq!((*player, options.as_slice()), (p0, &[source][..]));
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: if pay { vec![source] } else { vec![] },
                },
            )
            .unwrap();
        lk::through_combat(&mut engine);
        assert_eq!(
            lk::zone_of(&engine, land),
            if pay {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            lk::zone_of(&engine, source),
            if pay {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        let expected = if return_creature {
            Zone::Hand
        } else if pay {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(lk::zone_of(&engine, creature), expected);
    }
}

#[test]
fn goblin_grenadiers_can_choose_a_single_creature_land_for_both_targets() {
    let grenadiers = card_index("be83a518-cfab-46b1-9fe9-7e3d54311c37");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(SEED, &[grenadiers], &[DRYAD_ARBOR], &[], &[]);
    let source = lk::obj(&engine, p0, grenadiers);
    let land = lk::obj(&engine, p1, DRYAD_ARBOR);
    lk::attack(&mut engine, &[source]);
    lk::block(&mut engine, &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    aim_at(&mut engine, p0, land);
    aim_at(&mut engine, p0, land);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::CostSacrifice,
                ..
            }
        )
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![source],
            },
        )
        .unwrap();
    lk::through_combat(&mut engine);
    assert_eq!(lk::zone_of(&engine, land), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, source), Zone::Graveyard);
}
