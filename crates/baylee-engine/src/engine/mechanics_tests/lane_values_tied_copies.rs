//! Copies that last as long as something else does (`Effect::BecomeCopyWhile`,
//! CR 611.2b): until the source leaves, while it remains attached, while the
//! creature copied remains tapped.

use super::*;
use baylee_cards_dsl::{
    CopyTie, Filter, Modifier, TargetReq, TargetSlot, TargetSpec, activated, static_ability,
};
use baylee_core::generated::subtypes;

const HARNESS: u32 = 99_970;
const TOOLS: u32 = 99_971;
const LORD: u32 = 99_972;
const TITAN: u32 = 99_973;
const BEAR: u32 = 99_974;
const MIMIC: u32 = 99_975;

const A_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const ANYTHING: TargetSpec = TargetSpec::Object(&Filter::Any);

const fn becomes(subject: TargetSlot, tie: CopyTie) -> Effect {
    Effect::BecomeCopyWhile {
        subject,
        original: A_CREATURE,
        original_is_second_target: false,
        tie,
        mods: &[],
    }
}

const UNTIL_IT_LEAVES: u32 = 0;
const WHILE_ATTACHED: u32 = 1;
static HARNESSES: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[becomes(TargetSlot::Attached, CopyTie::UntilSourceLeaves)],
        target = Some(A_CREATURE)
    ),
    activated!(
        Cost::FREE,
        &[becomes(TargetSlot::Attached, CopyTie::WhileSourceAttached)],
        target = Some(A_CREATURE)
    ),
];
static MIMICS: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[becomes(TargetSlot::This, CopyTie::WhileOriginalTapped)],
    target = Some(A_CREATURE)
)];
static LORDS: &[AbilityDef] = &[static_ability!(
    Filter::And(&[Filter::CREATURE, Filter::Another]),
    Modifier::ModifyPT(1, 1)
)];

const DESTROY: u32 = 0;
const TAP: u32 = 1;
const UNTAP: u32 = 2;
const UNTAP_AND_TAP: u32 = 3;
const TITAN_THIS_TURN: u32 = 4;
static TOOL: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[Effect::destroy(ANYTHING)],
        target = Some(ANYTHING)
    ),
    activated!(Cost::FREE, &[Effect::TapTarget], target = Some(A_CREATURE)),
    activated!(
        Cost::FREE,
        &[Effect::UntapTarget],
        target = Some(A_CREATURE)
    ),
    activated!(
        Cost::FREE,
        &[Effect::UntapTarget, Effect::TapTarget,],
        target = Some(A_CREATURE)
    ),
    // "Target creature becomes a copy of [the second] until end of turn."
    activated!(
        Cost::FREE,
        &[Effect::BecomeCopy {
            subject: TargetSlot::First,
            subject_filter: None,
            original: A_CREATURE,
            original_is_second_target: true,
            until_eot: true,
            mods: &[],
        }],
        target = Some(A_CREATURE),
        second_targets = Some(TargetReq::one(A_CREATURE))
    ),
];

/// The Harness is on the Bear.
fn board(seed: u64) -> Bench {
    let none = KeywordSet::EMPTY;
    let harness = FaceDef {
        subtypes: &[subtypes::artifact::EQUIPMENT],
        ..face("Harness", "{0}", TypeSet::ARTIFACT)
    };
    let mut engine = bench_now(
        seed,
        vec![
            card(HARNESS, harness, none, HARNESSES),
            card(TOOLS, face("Tools", "{0}", TypeSet::ARTIFACT), none, TOOL),
            card(LORD, creature_face("Lord", "{0}", 2, 3), none, LORDS),
            card(TITAN, creature_face("Titan", "{0}", 7, 7), none, &[]),
            card(BEAR, creature_face("Bear", "{0}", 2, 2), none, &[]),
            card(MIMIC, creature_face("Mimic", "{0}", 1, 1), none, MIMICS),
        ],
        [
            Seat::with(&[HARNESS, TOOLS, LORD, BEAR, MIMIC]),
            Seat::with(&[TITAN]),
        ],
    );
    to_main(&mut engine, me());
    let (harness, bear) = (on_board(&engine, HARNESS), on_board(&engine, BEAR));
    engine.state.attach(harness, bear);
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn body(engine: &Bench, index: u32) -> (i32, i32) {
    let shown = engine
        .state()
        .object(on_board(engine, index))
        .expect("on the battlefield")
        .characteristics();
    (
        i32::from(shown.power.unwrap_or(0)),
        i32::from(shown.toughness.unwrap_or(0)),
    )
}

/// Activates and aims without letting it resolve.
fn announce(engine: &mut Bench, tool: u32, ability: u32, targets: &[u32]) {
    let source = on_board(engine, tool);
    activate(engine, me(), source, ability);
    for &target in targets {
        let objects = vec![on_board(engine, target)];
        let players = vec![];
        engine
            .apply(me(), PlayerAction::ChooseTargets { objects, players })
            .expect("a legal target");
    }
}

fn use_on(engine: &mut Bench, tool: u32, ability: u32, targets: &[u32]) {
    announce(engine, tool, ability, targets);
    settle(engine, me());
}

fn next_upkeep(engine: &mut Bench, seat: PlayerId) {
    let turn = engine.state().turn.number;
    walk_until(engine, |e| {
        e.state().turn.number > turn && holds_priority_in(e, seat, crate::turn::Step::Upkeep)
    });
}

/// It lasts over turns and wherever the Harness goes, and ends at once when
/// that leaves: the copied static with it.
#[test]
fn a_copy_until_the_source_leaves() {
    let mut engine = board(990);
    use_on(&mut engine, HARNESS, UNTIL_IT_LEAVES, &[LORD]);
    assert_eq!(body(&engine, BEAR), (3, 4), "a second Lord");
    assert_eq!(body(&engine, TITAN), (9, 9), "both help everybody");
    next_upkeep(&mut engine, them());
    next_upkeep(&mut engine, me());
    assert_eq!(body(&engine, BEAR), (3, 4));
    to_main(&mut engine, me());
    let (harness, mimic) = (on_board(&engine, HARNESS), on_board(&engine, MIMIC));
    engine.state.attach(harness, mimic);
    use_on(&mut engine, TOOLS, TAP, &[MIMIC]);
    assert_eq!(body(&engine, BEAR), (3, 4), "the Harness is still there");
    use_on(&mut engine, TOOLS, DESTROY, &[HARNESS]);
    assert_eq!(body(&engine, BEAR), (3, 3));
    assert_eq!(body(&engine, TITAN), (8, 8), "one Lord");
    assert!(engine.state().lasting_copies.is_empty());
}

/// The one that goes back has its own static ability again in the same
/// moment: nothing that lived by it dies.
#[test]
fn what_it_goes_back_to_works_at_once() {
    let mut engine = board(991);
    let (harness, lord) = (on_board(&engine, HARNESS), on_board(&engine, LORD));
    engine.state.attach(harness, lord);
    use_on(&mut engine, HARNESS, UNTIL_IT_LEAVES, &[BEAR]);
    assert_eq!(body(&engine, LORD), (2, 2), "a Bear");
    assert_eq!(body(&engine, BEAR), (2, 2), "nobody helps");
    use_on(&mut engine, TOOLS, DESTROY, &[HARNESS]);
    assert_eq!(body(&engine, LORD), (2, 3));
    assert_eq!(body(&engine, BEAR), (3, 3));
}

/// A duration that is over before it begins (CR 611.2b).
#[test]
fn a_tie_broken_in_response_makes_no_copy() {
    for ability in [UNTIL_IT_LEAVES, WHILE_ATTACHED] {
        let mut engine = board(992);
        announce(&mut engine, HARNESS, ability, &[LORD]);
        use_on(&mut engine, TOOLS, DESTROY, &[HARNESS]);
        assert_eq!(body(&engine, BEAR), (3, 3), "{ability}");
        assert!(engine.state().lasting_copies.is_empty());
    }
    let mut engine = board(992);
    use_on(&mut engine, MIMIC, 0, &[TITAN]);
    assert_eq!(body(&engine, MIMIC), (2, 2), "the Titan is not tapped");
}

/// "For as long as this remains attached to it": moved away it is over, and
/// coming back does not begin it again.
#[test]
fn a_copy_while_the_source_remains_attached() {
    let mut engine = board(993);
    let (harness, bear, mimic) = (
        on_board(&engine, HARNESS),
        on_board(&engine, BEAR),
        on_board(&engine, MIMIC),
    );
    use_on(&mut engine, HARNESS, WHILE_ATTACHED, &[TITAN]);
    assert_eq!(body(&engine, BEAR), (8, 8));
    engine.state.attach(harness, mimic);
    use_on(&mut engine, TOOLS, TAP, &[MIMIC]);
    assert_eq!(body(&engine, BEAR), (3, 3));
    engine.state.attach(harness, bear);
    use_on(&mut engine, TOOLS, UNTAP, &[MIMIC]);
    assert_eq!(body(&engine, BEAR), (3, 3));
}

/// "For as long as that creature remains tapped."
#[test]
fn a_copy_while_the_original_remains_tapped() {
    for ends in [UNTAP, UNTAP_AND_TAP, DESTROY] {
        let mut engine = board(994);
        use_on(&mut engine, TOOLS, TAP, &[TITAN]);
        use_on(&mut engine, MIMIC, 0, &[TITAN]);
        assert_eq!(body(&engine, MIMIC), (8, 8));
        use_on(&mut engine, TOOLS, ends, &[TITAN]);
        assert_eq!(body(&engine, MIMIC), (2, 2), "{ends}");
        use_on(&mut engine, TOOLS, TAP, &[BEAR]);
        use_on(&mut engine, MIMIC, 0, &[BEAR]);
        assert_eq!(body(&engine, MIMIC), (3, 3), "its own ability is back");
    }
}

/// A copy of this turn over the one that ends, and under it: this turn's
/// goes on, and at the end of it the creature is what it was.
#[test]
fn a_tied_copy_over_and_under_one_for_the_turn() {
    for tied_first in [true, false] {
        let mut engine = board(995);
        if tied_first {
            use_on(&mut engine, HARNESS, UNTIL_IT_LEAVES, &[LORD]);
            use_on(&mut engine, TOOLS, TITAN_THIS_TURN, &[BEAR, TITAN]);
            assert_eq!(body(&engine, BEAR), (8, 8), "the later one");
        } else {
            use_on(&mut engine, TOOLS, TITAN_THIS_TURN, &[BEAR, TITAN]);
            use_on(&mut engine, HARNESS, UNTIL_IT_LEAVES, &[LORD]);
            assert_eq!(body(&engine, BEAR), (3, 4), "the later one");
        }
        use_on(&mut engine, TOOLS, DESTROY, &[HARNESS]);
        assert_eq!(body(&engine, BEAR), (8, 8), "{tied_first}");
        assert_eq!(body(&engine, LORD), (2, 3), "{tied_first}");
        next_upkeep(&mut engine, them());
        assert_eq!(body(&engine, BEAR), (3, 3), "{tied_first}");
        assert_eq!(body(&engine, TITAN), (8, 8), "{tied_first}");
        assert!(engine.state().temporary_copy_origins.is_empty());
    }
}
