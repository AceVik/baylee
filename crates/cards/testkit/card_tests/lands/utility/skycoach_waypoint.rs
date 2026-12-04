//! `cards/lands/utility/skycoach_waypoint.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

#[test]
fn skycoach_waypoint_taps_for_colorless_mana() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(120, forest())
        .battlefield(0, &[skycoach_waypoint()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = on_battlefield(&engine, p0, skycoach_waypoint()).expect("Waypoint deployed");
    activate(&mut engine, p0, skycoach_waypoint(), 0);

    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(pool.total(), 1);
    assert_eq!(pool.available(ManaColor::Colorless), 1);
    assert!(is_tapped(&engine, land));
}

#[test]
fn waypoint_prepares_a_target_with_a_prepare_spell_but_never_an_ordinary_creature() {
    use baylee_core::generated::index;
    let p0 = PlayerId::new(0);
    for card in [index::EMERITUS_OF_WOE, index::GRIZZLY_BEARS] {
        let mut e = Duel::new(SEED, forest())
            .battlefield(0, &[index::SKYCOACH_WAYPOINT, card])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, p0);
        let target = on_battlefield(&e, p0, card).unwrap();
        let source = on_battlefield(&e, p0, index::SKYCOACH_WAYPOINT).unwrap();
        let state = e.dev_state_mut(p0).unwrap();
        state
            .object_mut(target)
            .unwrap()
            .riders
            .retain(|r| *r != baylee_engine::object::Rider::Prepared);
        state.players[0].mana_pool.add(ManaColor::Black, 5);
        e.refresh_offer();
        activate(&mut e, p0, index::SKYCOACH_WAYPOINT, 1);
        aim_at(&mut e, p0, target);
        assert!(
            !e.state()
                .object(target)
                .unwrap()
                .riders
                .contains(&baylee_engine::object::Rider::Prepared)
        );
        pass_until(&mut e, stack_is_empty);
        let prepared = card == index::EMERITUS_OF_WOE;
        assert_eq!(
            e.state()
                .object(target)
                .unwrap()
                .riders
                .contains(&baylee_engine::object::Rider::Prepared),
            prepared
        );
        assert!(
            !e.state()
                .object(source)
                .unwrap()
                .riders
                .contains(&baylee_engine::object::Rider::Prepared)
        );
        let Pending::Priority { legal, .. } = e.pending() else {
            panic!("priority")
        };
        assert_eq!(
            legal
                .abilities
                .contains(&(target, baylee_engine::choice::PREPARED_CAST)),
            prepared
        );
    }
}

#[test]
fn skycoach_waypoint_prepares_only_the_incarnation_it_targeted() {
    use baylee_core::generated::index;

    let caster = PlayerId::new(0);
    let cloudshift = card_index("6879f5ce-7a1b-4606-bad1-885779b0d456");
    let enthusiast = index::SPIRITCALL_ENTHUSIAST;
    for blink in [false, true] {
        let mut engine = Duel::new(SEED, plains())
            .battlefield(
                0,
                &[
                    skycoach_waypoint(),
                    enthusiast,
                    plains(),
                    plains(),
                    plains(),
                    plains(),
                ],
            )
            .hand(0, &[cloudshift])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, caster);
        let target = on_battlefield(&engine, caster, enthusiast).unwrap();
        let original = engine.state().source_identity(target).unwrap();
        let waypoint = on_battlefield(&engine, caster, skycoach_waypoint()).unwrap();
        assert!(engine.state().prepared_copy(target).is_none());
        tap_mana_where(&mut engine, caster, |id| id != waypoint);
        activate(&mut engine, caster, skycoach_waypoint(), 1);
        assert!(aim_at(&mut engine, caster, target).contains(&target));

        if blink {
            cast_with_floating(&mut engine, caster, cloudshift);
            assert!(aim_at(&mut engine, caster, target).contains(&target));
            assert_eq!(engine.state().zones.list(ZoneLocation::Stack).len(), 2);
            pass_until(&mut engine, |e| {
                e.state().zones.list(ZoneLocation::Stack).len() == 1
            });
            assert_eq!(on_battlefield(&engine, caster, enthusiast), Some(target));
            assert_ne!(engine.state().source_identity(target).unwrap(), original);
        }

        pass_until(&mut engine, |e| at_rest(e, caster));
        assert_eq!(engine.state().prepared_copy(target).is_some(), !blink);
    }
}
