//! "Permanents can't phase in" and "it can't phase in for as long as you control
//! this" (`Modifier::CantPhaseIn`, CR 702.26a, 101.2), against made-up cards.
use super::*;
use crate::object::Status;
use baylee_cards_dsl::{Duration, Filter, Modifier, TargetSpec, static_ability};

const BAN: u32 = 99_820;
const SLIDE: u32 = 99_821;
const BEAR: u32 = 99_822;
const CHEST: u32 = 99_823;

const ANY: TargetSpec = TargetSpec::Object(&Filter::Any);
const fn at_one(effects: &'static [Effect]) -> AbilityDef {
    free(effects, Some(TargetReq::one(ANY)))
}
const OUT: Effect = Effect::PhaseOut { target: Some(ANY) };

static BANS: &[AbilityDef] = &[static_ability!(Filter::Any, Modifier::CantPhaseIn)];
const PHASE_OUT: u32 = 0;
const KEEP_OUT: u32 = 1;
const DESTROY: u32 = 2;
static SLIDES: &[AbilityDef] = &[
    at_one(&[OUT]),
    at_one(&[
        OUT,
        Effect::ModifyTargets {
            modifier: Modifier::CantPhaseIn,
            duration: Duration::WhileYouControlSource,
        },
    ]),
    at_one(&[Effect::Destroy {
        target: ANY,
        no_regen: false,
    }]),
];
static CHESTS: &[AbilityDef] = &[at_one(&[Effect::PhaseOutUntilSourceLeaves {
    tap_on_phase_in: true,
}])];

/// My main phase, with one of each of `board` and the Bear.
fn table(board: &[u32]) -> Bench {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let enchantment = |name| face(name, "{0}", TypeSet::ENCHANTMENT);
    let mut engine = bench_now(
        820,
        vec![
            plain(BAN, enchantment("Ban"), BANS),
            plain(SLIDE, enchantment("Slide"), SLIDES),
            plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
            plain(CHEST, enchantment("Chest"), CHESTS),
        ],
        [Seat::with(&[board, &[BEAR][..]].concat()), Seat::default()],
    );
    to_main(&mut engine, me());
    engine
}

fn use_on(engine: &mut Bench, card: u32, ability: u32, target: u32) {
    let source = the(engine, ZoneLocation::Battlefield, card);
    let target = the(engine, ZoneLocation::Battlefield, target);
    activate(engine, me(), source, ability);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("a permanent is a target");
    settle(engine, me());
}

/// The status of `card` after my next untap step.
fn after_my_untap(engine: &mut Bench, card: u32) -> Status {
    walk_until(engine, |e| e.state().turn.active == them());
    to_main(engine, me());
    let id = the(engine, ZoneLocation::Battlefield, card);
    engine.state().object(id).expect("it is there").status
}

fn is_out(engine: &mut Bench, card: u32) -> bool {
    after_my_untap(engine, card).contains(Status::PHASED_OUT)
}

#[test]
fn nothing_phases_in_while_a_permanent_says_so() {
    let mut free = table(&[SLIDE]);
    use_on(&mut free, SLIDE, PHASE_OUT, BEAR);
    assert!(!is_out(&mut free, BEAR), "it is back after a turn");

    let mut kept = table(&[SLIDE, BAN]);
    use_on(&mut kept, SLIDE, PHASE_OUT, BEAR);
    assert!(is_out(&mut kept, BEAR));
    assert!(is_out(&mut kept, BEAR));
    use_on(&mut kept, SLIDE, DESTROY, BAN);
    assert!(!is_out(&mut kept, BEAR), "nothing says so any more");
}

/// The one that says so has phased out too: it says nothing, and both phase in
/// at once (CR 502.1), so neither keeps the other out.
#[test]
fn what_phases_in_together_keeps_nothing_out() {
    for order in [[BEAR, BAN], [BAN, BEAR]] {
        let mut engine = table(&[SLIDE, BAN]);
        for card in order {
            use_on(&mut engine, SLIDE, PHASE_OUT, card);
        }
        assert!(!is_out(&mut engine, BEAR), "{order:?}");
        let ban = the(&engine, ZoneLocation::Battlefield, BAN);
        let ban = engine.state().object(ban).expect("the Ban");
        assert!(!ban.status.contains(Status::PHASED_OUT), "{order:?}");
    }
}

#[test]
fn it_stays_out_for_as_long_as_its_duration() {
    let mut engine = table(&[SLIDE]);
    use_on(&mut engine, SLIDE, KEEP_OUT, BEAR);
    assert!(is_out(&mut engine, BEAR));
    assert!(is_out(&mut engine, BEAR));
    use_on(&mut engine, SLIDE, DESTROY, SLIDE);
    assert!(!is_out(&mut engine, BEAR));
}

/// "Phases out until this leaves the battlefield": this leaves while nothing can
/// phase in. The creature is not brought back, nor tapped where it is, and
/// phases in later as any other.
#[test]
fn an_until_that_came_in_vain_is_spent() {
    let mut engine = table(&[SLIDE, CHEST]);
    use_on(&mut engine, CHEST, 0, BEAR);
    use_on(&mut engine, SLIDE, DESTROY, CHEST);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let status = engine.state().object(bear).expect("the Bear").status;
    assert!(!status.contains(Status::PHASED_OUT) && status.contains(Status::TAPPED));

    let mut engine = table(&[SLIDE, CHEST, BAN]);
    use_on(&mut engine, CHEST, 0, BEAR);
    use_on(&mut engine, SLIDE, DESTROY, CHEST);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let status = engine.state().object(bear).expect("the Bear").status;
    assert!(status.contains(Status::PHASED_OUT) && !status.contains(Status::TAPPED));
    assert!(is_out(&mut engine, BEAR));
    use_on(&mut engine, SLIDE, DESTROY, BAN);
    assert!(!is_out(&mut engine, BEAR));
}
