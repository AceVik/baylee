//! "For as long as it remains tapped" about the target
//! (`Duration::WhileAffectedTapped`).

use super::*;
use baylee_cards_dsl::{Amount, Duration, Filter, Modifier, TargetReq, TargetSpec};

const WARDEN: u32 = 9894;
const WORKER: u32 = 9895;

const LOCK: Effect = Effect::ModifyTargets {
    modifier: Modifier::CantActivate,
    duration: Duration::WhileAffectedTapped,
};

const fn on_a_creature(effects: &'static [Effect]) -> AbilityDef {
    free(
        effects,
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    )
}

/// What is untapped as the effect would begin never gets it, not even once it
/// taps (CR 611.2b), and an untapping ends it for good, though the permanent is
/// tapped again before anyone could look.
#[test]
fn it_needs_a_target_tapped_from_the_first_moment_on() {
    static WARDS: &[AbilityDef] = &[
        on_a_creature(&[LOCK, Effect::TapTarget]),
        on_a_creature(&[Effect::TapTarget, LOCK]),
    ];
    static WORK: &[AbilityDef] = &[free(
        &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }],
        None,
    )];
    for (ability, locked) in [(0, false), (1, true)] {
        let cards = vec![
            super::super::synthetic::land(WARDEN, "Warden", WARDS),
            card(
                WORKER,
                creature_face("Worker", "{0}", 1, 1),
                KeywordSet::EMPTY,
                WORK,
            ),
        ];
        let mut engine = bench_now(
            9894,
            cards,
            [Seat::with(&[WARDEN, WORKER]), Seat::default()],
        );
        to_main(&mut engine, me());
        let warden = the(&engine, ZoneLocation::Battlefield, WARDEN);
        let worker = the(&engine, ZoneLocation::Battlefield, WORKER);
        assert!(offer(&engine).1.abilities.contains(&(worker, 0)));
        activate(&mut engine, me(), warden, ability);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![worker],
                    players: vec![],
                },
            )
            .expect("a creature");
        settle(&mut engine, me());
        let status = engine.state().object(worker).unwrap().status;
        assert!(status.contains(crate::object::Status::TAPPED));
        assert_eq!(
            offer(&engine).1.abilities.contains(&(worker, 0)),
            !locked,
            "ability {ability}"
        );
        engine.state.set_tapped(worker, false);
        engine.state.set_tapped(worker, true);
        engine.refresh_offer();
        assert!(offer(&engine).1.abilities.contains(&(worker, 0)));
    }
}
