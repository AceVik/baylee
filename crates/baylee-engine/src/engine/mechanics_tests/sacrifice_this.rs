//! "Sacrifice this" of an ability whose permanent left and came back
//! (CR 400.7), written as its filter.

use super::*;
use baylee_cards_dsl::{Filter, PlayerRel, TargetSpec};

const LORD: u32 = 99_754;
const BLINK: u32 = 99_755;

const fn sacrifices(who: PlayerRel) -> AbilityDef {
    free(
        match who {
            PlayerRel::You => &[Effect::SacrificeFilter {
                who: PlayerRel::You,
                filter: &Filter::This,
            }],
            _ => &[Effect::SacrificeFilter {
                who: PlayerRel::EachPlayer,
                filter: &Filter::This,
            }],
        },
        None,
    )
}
const BY_YOU: u32 = 0;
const BY_EACH: u32 = 1;
static BY_FILTER: &[AbilityDef] = &[
    sacrifices(PlayerRel::You),
    sacrifices(PlayerRel::EachPlayer),
];
static BLINKS: &[AbilityDef] = &[free(
    &[Effect::Blink {
        target: TargetSpec::Object(&Filter::CREATURE),
        owner_control: true,
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
)];

/// How many Lords are left after "sacrifice this" of `ability`, blinked above
/// it or not, and whether anything was asked.
fn left(revision: u16, ability: u32, blinked: bool) -> (usize, bool) {
    let cards = vec![
        card(
            LORD,
            creature_face("Lord", "{0}", 7, 5),
            KeywordSet::EMPTY,
            BY_FILTER,
        ),
        card(
            BLINK,
            face("Blink", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            BLINKS,
        ),
    ];
    let mut engine = bench_at(
        revision,
        754,
        cards,
        [Seat::with(&[BLINK, LORD]), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    let lord = the(&engine, ZoneLocation::Battlefield, LORD);
    activate(&mut engine, me(), lord, ability);
    if blinked {
        let blink = the(&engine, ZoneLocation::Battlefield, BLINK);
        activate(&mut engine, me(), blink, 0);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![lord],
                    players: vec![],
                },
            )
            .expect("the Lord is a target");
    }
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || e.state().zones.stack_is_empty()
    });
    let asked = matches!(engine.pending(), Pending::ChooseCards { .. });
    if asked {
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![lord],
                },
            )
            .expect("the Lord is on the list");
    }
    settle(&mut engine, me());
    let left = objects(&engine, ZoneLocation::Battlefield, LORD).len();
    (left, asked)
}

#[test]
fn an_old_ability_does_not_sacrifice_the_permanent_that_came_back() {
    let now = baylee_core::preset::RULES_REVISION;
    assert_eq!(left(now, BY_YOU, false), (0, false));
    assert_eq!(left(now, BY_YOU, true), (1, false));
    assert_eq!(left(5, BY_YOU, false), (0, true));
    assert_eq!(left(5, BY_YOU, true), (0, true));
    // Only "you" are the one who sacrifices this: anybody else still chooses
    // among what the filter finds.
    for revision in [5, now] {
        assert_eq!(left(revision, BY_EACH, false), (0, true));
    }
}

/// The ability's controller sacrifices only what they control (CR 701.21a),
/// and the permanent's new controller is not asked to.
#[test]
fn a_permanent_that_changed_hands_is_not_sacrificed() {
    let lord = card(
        LORD,
        creature_face("Lord", "{0}", 7, 5),
        KeywordSet::EMPTY,
        BY_FILTER,
    );
    let mut engine = bench_now(754, vec![lord], [Seat::with(&[LORD]), Seat::with(&[])]);
    to_main(&mut engine, me());
    let lord = the(&engine, ZoneLocation::Battlefield, LORD);
    activate(&mut engine, me(), lord, BY_YOU);
    engine
        .state
        .object_mut(lord)
        .expect("the Lord")
        .set_controller(them());
    settle(&mut engine, me());
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, LORD), [lord]);
}
