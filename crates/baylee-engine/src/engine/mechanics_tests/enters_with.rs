//! `Effect::EntersWith`: counters for what an instruction puts onto the
//! battlefield; and the exile permissions that end with the control of a
//! permanent or as an end step begins.

use super::*;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, CounterKind, ExilePermission, Filter, Modifier, PlayWindow,
    PlayerRel, static_ability,
};

const DRIVER: u32 = 99_760;
const BEAR: u32 = 99_761;
const FOUNDRY: u32 = 99_762;

const BEAR_FROM_HAND: Effect = Effect::ChooseCard {
    chooser: PlayerRel::You,
    zone: ChooseZone::Hand(PlayerRel::You),
    filter: &Filter::CREATURE,
    min: 1,
    max: Amount::Fixed(1),
    movement: ChooseMove::Battlefield { tapped: false },
    then: &[],
};
const ARTIFACTS: u32 = 0;
const ANY: u32 = 1;
const WHILE_CONTROLLED: u32 = 2;
const UNTIL_END_STEP: u32 = 3;
const SPOKEN_OF: u32 = 4;
static DRIVE: &[AbilityDef] = &[
    // "If an artifact enters this way, it enters with two additional +1/+1
    // counters on it."
    free(
        &[Effect::EntersWith {
            filter: &Filter::ARTIFACT,
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(2),
            effects: &[BEAR_FROM_HAND],
        }],
        None,
    ),
    // One with a finality counter, and then one without.
    free(
        &[
            Effect::EntersWith {
                filter: &Filter::Any,
                kind: CounterKind::Finality,
                amount: Amount::Fixed(1),
                effects: &[BEAR_FROM_HAND],
            },
            BEAR_FROM_HAND,
        ],
        None,
    ),
    free(
        &[Effect::ExileTopWithPermission {
            who: PlayerRel::You,
            count: Amount::Fixed(1),
            permission: ExilePermission::play(PlayWindow::WhileYouControlSource),
        }],
        None,
    ),
    free(
        &[Effect::ExileTopWithPermission {
            who: PlayerRel::You,
            count: Amount::Fixed(1),
            permission: ExilePermission::play(PlayWindow::UntilYourNextEndStep),
        }],
        None,
    ),
    // One with a counter that the next steps speak of, and one without.
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::EntersWith {
                filter: &Filter::Any,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1),
                effects: &[BEAR_FROM_HAND],
            }],
            then: &[
                BEAR_FROM_HAND,
                Effect::GainLife {
                    amount: Amount::RememberedCount,
                },
            ],
        }],
        None,
    ),
];
static FORGES: &[AbilityDef] = &[static_ability!(
    Filter::YOUR_CREATURE,
    Modifier::AddType(TypeSet::ARTIFACT)
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(BEAR, creature_face("Bear", "{2}", 2, 2), &[]),
        plain(
            FOUNDRY,
            face("Foundry", "{2}", TypeSet::ENCHANTMENT),
            FORGES,
        ),
    ]
}

fn table(seed: u64, battlefield: &[u32], bears: usize) -> Bench {
    let mut engine = bench(
        seed,
        cards(),
        [
            Seat::with(battlefield).holding(&vec![BEAR; bears][..]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Uses the driver and puts a Bear from the hand onto the battlefield each
/// time the instruction asks for one.
fn put_in(engine: &mut Bench, ability: u32) -> Vec<ObjectId> {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, me(), driver, ability);
    let mut entered = Vec::new();
    loop {
        match engine.pending().clone() {
            Pending::ChooseCards { options, .. } => {
                entered.push(options[0]);
                engine
                    .apply(
                        me(),
                        PlayerAction::ChooseObjects {
                            objects: vec![options[0]],
                        },
                    )
                    .expect("a Bear");
            }
            Pending::Priority { .. }
                if engine.state().zones.list(ZoneLocation::Stack).is_empty() =>
            {
                break;
            }
            Pending::Priority { player, .. } => {
                engine
                    .apply(player, PlayerAction::PassPriority)
                    .expect("a pass");
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    entered
}

fn counters(engine: &Bench, id: ObjectId, kind: CounterKind) -> u16 {
    let object = engine.state().object(id).expect("the Bear");
    assert_eq!(object.zone, crate::zone::Zone::Battlefield);
    object.counters.get(kind)
}

/// CR 614.12: the permanent as it would be on the battlefield decides, so a
/// Bear is an artifact where every creature is one.
#[test]
fn what_enters_is_read_as_it_will_be_on_the_battlefield() {
    for (battlefield, expected) in [(&[DRIVER][..], 0), (&[DRIVER, FOUNDRY][..], 2)] {
        let mut engine = table(760, battlefield, 1);
        let [bear] = put_in(&mut engine, ARTIFACTS)[..] else {
            panic!("one Bear")
        };
        assert_eq!(counters(&engine, bear, CounterKind::P1P1), expected);
    }
}

/// The counters belong to the one instruction: what enters after it, in the
/// same resolution or a later one, has none.
#[test]
fn only_what_the_instruction_puts_in_has_the_counters() {
    let mut engine = table(761, &[DRIVER], 3);
    let [first, second] = put_in(&mut engine, ANY)[..] else {
        panic!("two Bears")
    };
    assert_eq!(counters(&engine, first, CounterKind::Finality), 1);
    assert_eq!(counters(&engine, second, CounterKind::Finality), 0);
    let [third] = put_in(&mut engine, ARTIFACTS)[..] else {
        panic!("one Bear")
    };
    assert_eq!(counters(&engine, third, CounterKind::Finality), 0);
}

/// The one exiled card, and whether this seat may play it.
fn exiled(engine: &Bench) -> (ObjectId, bool) {
    let [card] = engine.state().zones.list(ZoneLocation::Exile(me()))[..] else {
        panic!("one card in exile")
    };
    let version = engine.state().object(card).expect("it").version;
    let may = engine
        .state()
        .play_permissions
        .iter()
        .any(|p| p.grants_to(engine.state(), me(), card, version));
    (card, may)
}

/// "For as long as you control [this]" is over once you do not, and does not
/// begin again when you do (CR 611.2b).
#[test]
fn a_permission_ends_with_the_control_of_its_source() {
    let mut engine = table(762, &[DRIVER], 0);
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, WHILE_CONTROLLED);
    settle(&mut engine, me());
    assert!(exiled(&engine).1);
    for (controller, may) in [(them(), false), (me(), false)] {
        let state = engine.dev_state_mut(me()).expect("dev commands");
        state
            .object_mut(driver)
            .expect("the driver")
            .set_controller(controller);
        state.refresh_characteristics();
        assert_eq!(exiled(&engine).1, may, "controlled by {controller:?}");
    }
}

/// "Until your next end step": gone as the end step begins, and still there
/// in the main phase before it.
#[test]
fn a_permission_ends_as_the_end_step_begins() {
    let mut engine = table(763, &[DRIVER], 0);
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, UNTIL_END_STEP);
    settle(&mut engine, me());
    assert!(exiled(&engine).1);
    walk_until(&mut engine, |e| {
        e.state().turn.phase == crate::turn::Phase::SecondMain
    });
    assert!(exiled(&engine).1, "the end step has not begun");
    walk_until(&mut engine, |e| {
        e.state().turn.step == crate::turn::Step::End
    });
    assert!(!exiled(&engine).1);
}

/// The step that has the counters is the one the capture looks at: the card
/// is remembered, and what the following steps put in has none.
#[test]
fn what_entered_with_counters_is_remembered() {
    let mut engine = table(806, &[DRIVER], 2);
    let before = life(&engine, me());
    let entered = put_in(&mut engine, SPOKEN_OF);
    assert_eq!(entered.len(), 2);
    assert_eq!(counters(&engine, entered[0], CounterKind::P1P1), 1);
    assert_eq!(counters(&engine, entered[1], CounterKind::P1P1), 0);
    assert_eq!(life(&engine, me()), before + 1);
}
