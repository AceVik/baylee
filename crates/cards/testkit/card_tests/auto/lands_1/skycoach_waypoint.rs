//! Skycoach Waypoint prepares the permanent it targeted.

use super::*;
use baylee_core::generated::index;

#[test]
fn skycoach_waypoint_prepares_only_the_incarnation_it_targeted() {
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
            .house_rules(baylee_core::preset::HouseRules {
                rules_revision: baylee_core::preset::RULES_REVISION,
                ..baylee_core::preset::HouseRules::default()
            })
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
