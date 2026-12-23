//! `Effect::PutInLibrary`: "put it into its owner's library third from the
//! top", for a card the event left behind, for the source and for what an
//! instruction remembered.

use super::*;
use crate::zone::Zone;
use baylee_cards_dsl::{
    ActivationZone, Amount, DelayedStep, DelayedTriggerWhen, Filter, LibraryPlace, PlayerRel,
    TargetReq, TargetSpec, Trigger, TriggerRemember, triggered,
};

const DRIVER: u32 = 99_791;
const GOD: u32 = 99_792;
const WURM: u32 = 99_793;
const BEAR: u32 = 99_794;

const PERMANENT: TargetSpec = TargetSpec::Object(&Filter::Another);

/// "When this creature dies or is put into exile from the battlefield, put
/// it into its owner's library third from the top."
static GODLY: &[AbilityDef] = &[triggered!(
    Trigger::DiesOrExiled(&Filter::This),
    &[Effect::PutInLibrary {
        card: TargetSpec::EventObject,
        departed: true,
        place: LibraryPlace::Beneath(2),
    }]
)];
/// "{0}: Put this card from your graveyard into your library second from the
/// top."
static WORMY: &[AbilityDef] = &[AbilityDef::Activated {
    cost: Cost::FREE,
    effects: &[Effect::PutInLibrary {
        card: TargetSpec::ThisObject,
        departed: false,
        place: LibraryPlace::Beneath(1),
    }],
    targets: None,
    second_targets: None,
    third_targets: None,
    timing: ActivationTiming::InstantSpeed,
    mana_ability: false,
    zone: ActivationZone::Graveyard,
    limit: ActivationLimit::Unlimited,
    x_value: baylee_cards_dsl::ActivationX::Any,
    cost_reduction: None,
}];

const DESTROY: u32 = 0;
const EXILE: u32 = 1;
const EMPTY_YARD: u32 = 2;
const LATER: u32 = 3;
const COUNTED: u32 = 4;
static DRIVE: &[AbilityDef] = &[
    free(
        &[Effect::Destroy {
            target: PERMANENT,
            no_regen: false,
        }],
        Some(TargetReq::exactly(PERMANENT, 1)),
    ),
    free(
        &[Effect::Exile { target: PERMANENT }],
        Some(TargetReq::exactly(PERMANENT, 1)),
    ),
    free(
        &[Effect::ExileGraveyard {
            player: PlayerRel::EachPlayer,
        }],
        None,
    ),
    // "At the beginning of the next end step, put that creature on the
    // bottom of its owner's library."
    free(
        &[Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::AtStep {
                step: DelayedStep::EndStep,
                whose: None,
                this_turn_only: false,
                recurring: false,
            },
            condition: None,
            targets: None,
            remember: TriggerRemember::FirstTarget,
            effects: &[Effect::PutInLibrary {
                card: TargetSpec::EventObject,
                departed: false,
                place: LibraryPlace::Bottom,
            }],
        }],
        Some(TargetReq::exactly(PERMANENT, 1)),
    ),
    // "Put target permanent on the bottom of its owner's library. When you
    // do, …": a life for each card put there.
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::PutInLibrary {
                card: PERMANENT,
                departed: false,
                place: LibraryPlace::Bottom,
            }],
            then: &[Effect::GainLife {
                amount: Amount::RememberedCount,
            }],
        }],
        Some(TargetReq::exactly(PERMANENT, 1)),
    ),
];

fn table(seed: u64) -> Bench {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let cards = vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(GOD, creature_face("God", "{0}", 4, 4), GODLY),
        plain(WURM, creature_face("Wurm", "{0}", 7, 7), WORMY),
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
    ];
    let mut engine = bench_now(
        seed,
        cards,
        [Seat::with(&[DRIVER, WURM]), Seat::with(&[GOD, BEAR])],
    );
    to_main(&mut engine, me());
    engine
}

/// Activates the driver at the one permanent of this index, and leaves the
/// ability on the stack.
fn aim(engine: &mut Bench, ability: u32, index: u32) -> ObjectId {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    let target = the(engine, ZoneLocation::Battlefield, index);
    activate(engine, me(), driver, ability);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("the target is legal");
    target
}

/// How many cards of its owner's library lie above `card`, if it is there.
fn above(engine: &Bench, owner: PlayerId, card: ObjectId) -> Option<usize> {
    let library = engine.state().zones.list(ZoneLocation::Library(owner));
    let at = library.iter().position(|id| *id == card)?;
    Some(library.len() - 1 - at)
}

/// Out of the graveyard and out of exile, into its owner's library and not
/// the controller of the effect's.
#[test]
fn a_card_goes_third_from_the_top_of_its_owners_library() {
    for (seed, how) in [(791, DESTROY), (792, EXILE)] {
        let mut engine = table(seed);
        let god = aim(&mut engine, how, GOD);
        settle(&mut engine, me());
        assert_eq!(above(&engine, them(), god), Some(2), "ability {how}");
    }
}

/// The card left the graveyard while the ability waited: it is another
/// object, and stays in exile (CR 400.7).
#[test]
fn a_card_that_moved_on_is_not_followed() {
    let mut engine = table(793);
    let god = aim(&mut engine, DESTROY, GOD);
    walk_until(&mut engine, |e| {
        e.state()
            .object(god)
            .is_some_and(|o| o.zone == Zone::Graveyard)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    assert!(!engine.state().zones.stack_is_empty(), "the ability waits");
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, EMPTY_YARD);
    settle(&mut engine, me());
    assert_eq!(engine.state().object(god).unwrap().zone, Zone::Exile);
}

#[test]
fn a_card_puts_itself_beneath_the_top() {
    let mut engine = table(794);
    let wurm = aim(&mut engine, DESTROY, WURM);
    settle(&mut engine, me());
    activate(&mut engine, me(), wurm, 0);
    settle(&mut engine, me());
    assert_eq!(above(&engine, me(), wurm), Some(1));
}

/// A delayed ability speaks of the permanent: once it has died it is not
/// taken out of the graveyard.
#[test]
fn a_delayed_ability_takes_the_permanent_only() {
    for dies in [false, true] {
        let mut engine = table(795);
        let bear = aim(&mut engine, LATER, BEAR);
        settle(&mut engine, me());
        if dies {
            aim(&mut engine, DESTROY, BEAR);
            settle(&mut engine, me());
        }
        to_main(&mut engine, them());
        if dies {
            assert_eq!(engine.state().object(bear).unwrap().zone, Zone::Graveyard);
        } else {
            let library = engine.state().zones.list(ZoneLocation::Library(them()));
            assert_eq!(library.first(), Some(&bear));
        }
    }
}

/// A card that went into a library is still one that was put there.
#[test]
fn putting_it_there_is_something_that_was_done() {
    let mut engine = table(796);
    let before = life(&engine, me());
    let bear = aim(&mut engine, COUNTED, BEAR);
    settle(&mut engine, me());
    let library = engine.state().zones.list(ZoneLocation::Library(them()));
    assert_eq!(library.first(), Some(&bear));
    assert_eq!(life(&engine, me()), before + 1);
}
