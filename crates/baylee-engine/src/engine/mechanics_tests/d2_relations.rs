//! What an object shares with something else (`Filter::Shares`), what it did
//! (`Filter::Did`), what it is in combat or by itself (`Filter::Is`), and the
//! two questions beside them (`Condition::TopCardOfYourLibrary`,
//! `Condition::ControlSameNamed`), against made-up cards.
use super::*;
use baylee_cards_dsl::{
    Amount, AmountCmp, Condition, CostPart, Deed, DefenderIs, Filter, PlayerRel, Shared,
    SharedWith, Since, Trait,
};
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes::creature;
use baylee_core::ids::Defender;

const BEAR: u32 = 99_821;
const WOLF: u32 = 99_822;
const CONSTRUCT: u32 = 99_823;
const ALTAR: u32 = 99_824;
const BLUE_BEAR: u32 = 99_825;

/// "Sacrifice a creature: Tap all creatures that share a creature type with
/// it", "tap two creatures you control: untap all that share one with each of
/// them".
static COSTS: &[AbilityDef] = &[
    paid(
        Cost {
            parts: &[CostPart::Sacrifice(&Filter::YOUR_CREATURE)],
            ..Cost::FREE
        },
        &[Effect::TapAll {
            filter: &Filter::Shares(Shared::CreatureType, SharedWith::PaidForCost),
        }],
        None,
    ),
    paid(
        Cost {
            parts: &[CostPart::TapN {
                filter: &Filter::YOUR_CREATURE,
                count: 2,
            }],
            ..Cost::FREE
        },
        &[Effect::UntapAll {
            filter: &Filter::Shares(Shared::CreatureType, SharedWith::TappedForCost),
        }],
        None,
    ),
];

fn cards() -> Vec<&'static CardDef> {
    let body = |index, name, subtypes, cost| {
        card(
            index,
            FaceDef {
                subtypes,
                ..creature_face(name, cost, 2, 2)
            },
            KeywordSet::EMPTY,
            &[],
        )
    };
    vec![
        body(BEAR, "Bear", &[creature::BEAR], "{1}{G}"),
        body(WOLF, "Wolf", &[creature::WOLF], "{G}"),
        body(CONSTRUCT, "Construct", &[], "{2}"),
        body(BLUE_BEAR, "Blue Bear", &[creature::BEAR], "{U/G}{U}"),
        card(
            ALTAR,
            face("Altar", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            COSTS,
        ),
    ]
}

fn table(seed: u64, mine: &[u32], theirs: &[u32]) -> Bench {
    let mut engine = bench_now(seed, cards(), [Seat::with(mine), Seat::with(theirs)]);
    to_main(&mut engine, me());
    engine
}

/// Whether `id` is `what`, asked by the first player's Altar.
#[track_caller]
fn is(engine: &Bench, id: ObjectId, what: &'static Filter) -> bool {
    let altar = the(engine, ZoneLocation::Battlefield, ALTAR);
    let object = engine.state().object(id).expect("it is somewhere");
    crate::eval::matches(what, engine.state(), object, me(), altar)
}

fn move_card(engine: &mut Bench, id: ObjectId, to: ZoneLocation) -> ObjectId {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(
            id,
            to,
            crate::zone::ZonePosition::Top,
            crate::event::Cause::DevCommand,
        )
        .expect("it moves")
}

/// Against the board, your graveyard, the top of your library and the zone
/// the object is in. Two creatures without a type share none.
#[test]
fn a_quality_is_shared_with_what_lies_there() {
    let mut engine = table(
        821,
        &[ALTAR, BEAR, WOLF, CONSTRUCT],
        &[BLUE_BEAR, CONSTRUCT],
    );
    let at = ZoneLocation::Battlefield;
    let (bear, wolf) = (the(&engine, at, BEAR), the(&engine, at, WOLF));
    let construct = objects(&engine, at, CONSTRUCT)[0];
    static ANOTHERS_TYPE: Filter = Filter::Shares(
        Shared::CreatureType,
        SharedWith::AnotherPermanent(&Filter::CREATURE),
    );
    static MINE_TOO: Filter = Filter::Shares(
        Shared::CreatureType,
        SharedWith::AnotherPermanent(&Filter::YOUR_CREATURE),
    );
    static ANOTHERS_NAME: Filter = Filter::Shares(
        Shared::Name,
        SharedWith::AnotherPermanent(&Filter::CREATURE),
    );
    assert!(is(&engine, bear, &ANOTHERS_TYPE));
    assert!(!is(&engine, bear, &MINE_TOO), "the other Bear is not mine");
    assert!(!is(&engine, wolf, &ANOTHERS_TYPE));
    assert!(!is(&engine, construct, &ANOTHERS_TYPE), "no type to share");
    assert!(is(&engine, construct, &ANOTHERS_NAME));
    assert!(!is(&engine, bear, &ANOTHERS_NAME));

    static OF_THE_TOP: Filter = Filter::Shares(Shared::Color, SharedWith::TopOfYourLibrary);
    static IN_THE_YARD: Filter = Filter::Shares(
        Shared::CreatureType,
        SharedWith::CardInYourGraveyard(&Filter::CREATURE),
    );
    const GREEN_ON_TOP: Condition =
        Condition::TopCardOfYourLibrary(&Filter::HasColor(ColorSet::of(Color::Green)));
    let holds = |engine: &Bench, what| {
        let altar = the(engine, ZoneLocation::Battlefield, ALTAR);
        crate::eval::condition_holds(engine.state(), me(), altar, what)
    };
    assert!(!is(&engine, bear, &OF_THE_TOP), "a Forest has no color");
    assert!(!holds(&engine, GREEN_ON_TOP));
    move_card(&mut engine, wolf, ZoneLocation::Library(me()));
    assert!(is(&engine, bear, &OF_THE_TOP));
    assert!(!is(&engine, construct, &OF_THE_TOP));
    assert!(holds(&engine, GREEN_ON_TOP));
    assert!(!is(&engine, bear, &IN_THE_YARD));
    let blue = the(&engine, at, BLUE_BEAR);
    move_card(&mut engine, blue, ZoneLocation::Graveyard(them()));
    assert!(!is(&engine, bear, &IN_THE_YARD), "their graveyard");
    move_card(&mut engine, bear, ZoneLocation::Graveyard(me()));
    assert!(
        !is(
            &engine,
            the(&engine, ZoneLocation::Library(me()), WOLF),
            &IN_THE_YARD
        ),
        "a Wolf is no Bear"
    );
}

/// The number of permanents with one name is counted by name.
#[test]
fn permanents_with_one_name_are_counted_together() {
    let engine = table(
        822,
        &[ALTAR, BEAR, BEAR, WOLF, CONSTRUCT],
        &[BEAR, CONSTRUCT],
    );
    let altar = the(&engine, ZoneLocation::Battlefield, ALTAR);
    for (n, holds) in [(2, true), (3, false)] {
        let what = Condition::ControlSameNamed(&Filter::CREATURE, n);
        assert_eq!(
            crate::eval::condition_holds(engine.state(), me(), altar, what),
            holds,
            "{n} of a name"
        );
    }
}

/// What paid the cost is asked as it last was; what was tapped for it has to
/// share the type with both, and an unpaid cost of that kind names nothing.
#[test]
fn what_paid_the_cost_is_remembered_until_the_ability_resolves() {
    let at = ZoneLocation::Battlefield;
    let mut engine = table(823, &[ALTAR, BEAR, WOLF], &[BLUE_BEAR, WOLF]);
    let altar = the(&engine, at, ALTAR);
    let (bear, blue) = (the(&engine, at, BEAR), the(&engine, at, BLUE_BEAR));
    activate(&mut engine, me(), altar, 0);
    give(&mut engine, &[bear]);
    settle(&mut engine, me());
    let tapped = |engine: &Bench, id| {
        engine
            .state()
            .object(id)
            .is_some_and(|o| o.status.contains(crate::object::Status::TAPPED))
    };
    assert!(tapped(&engine, blue), "a Bear like the one sacrificed");
    for wolf in objects(&engine, at, WOLF) {
        assert!(!tapped(&engine, wolf), "no Bear");
    }

    for (second, untaps) in [(BLUE_BEAR, true), (WOLF, false)] {
        let mut engine = table(824, &[ALTAR, BEAR, second], &[]);
        let altar = the(&engine, at, ALTAR);
        let pair = [the(&engine, at, BEAR), the(&engine, at, second)];
        activate(&mut engine, me(), altar, 1);
        give(&mut engine, &pair);
        assert!(pair.iter().all(|&id| tapped(&engine, id)), "the cost");
        settle(&mut engine, me());
        assert_eq!(!tapped(&engine, pair[0]), untaps, "beside {second}");
    }
}

/// Answers a cost that asks which objects it takes.
fn give(engine: &mut Bench, ids: &[ObjectId]) {
    while let Pending::ChooseCards { player, .. } = engine.pending().clone() {
        engine
            .apply(
                player,
                PlayerAction::ChooseObjects {
                    objects: ids.to_vec(),
                },
            )
            .expect("what the cost takes");
    }
}

/// An attack is remembered with whom it was made on, combat damage with whom
/// it was dealt to, for the turn it happened in; the same card come back is
/// another object (CR 400.7).
#[test]
fn a_deed_belongs_to_the_object_and_to_its_stretch_of_time() {
    static ATTACKED_AN_OPPONENT: Filter = Filter::Did(
        Deed::Attacked(DefenderIs::Player(PlayerRel::EachOpponent)),
        Since::ThisTurn,
    );
    static ATTACKED_YOU: Filter = Filter::Did(
        Deed::Attacked(DefenderIs::Player(PlayerRel::You)),
        Since::ThisTurn,
    );
    static HIT_AN_OPPONENT: Filter = Filter::Did(
        Deed::DealtCombatDamageTo(PlayerRel::EachOpponent),
        Since::ThisTurn,
    );
    static FOUGHT: Filter = Filter::Did(Deed::AttackedOrBlocked, Since::ThisTurn);
    static ATTACKED_SINCE_UPKEEP: Filter = Filter::Did(
        Deed::Attacked(DefenderIs::Player(PlayerRel::EachOpponent)),
        Since::YourLastUpkeep,
    );
    static ARRIVED: Filter = Filter::Did(Deed::Arrived(None), Since::ThisTurn);
    let at = ZoneLocation::Battlefield;
    let mut engine = table(825, &[ALTAR, BEAR, WOLF], &[]);
    let (bear, wolf) = (the(&engine, at, BEAR), the(&engine, at, WOLF));
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(bear, Defender::Player(them()))],
            },
        )
        .expect("a legal attack");
    assert!(is(&engine, bear, &ATTACKED_AN_OPPONENT));
    assert!(is(
        &engine,
        bear,
        &Filter::Is(Trait::AttackingOrBlockingAlone)
    ));
    assert!(!is(&engine, bear, &ATTACKED_YOU));
    assert!(!is(&engine, bear, &HIT_AN_OPPONENT), "not yet");
    walk_until(&mut engine, |e| {
        matches!(e.state().turn.phase, crate::turn::Phase::SecondMain)
    });
    assert!(is(&engine, bear, &HIT_AN_OPPONENT));
    assert!(is(&engine, bear, &FOUGHT) && !is(&engine, wolf, &FOUGHT));
    assert!(!is(
        &engine,
        bear,
        &Filter::Is(Trait::AttackingOrBlockingAlone)
    ));
    assert!(!is(&engine, bear, &ARRIVED));

    to_main(&mut engine, them());
    assert!(!is(&engine, bear, &ATTACKED_AN_OPPONENT), "last turn");
    assert!(is(&engine, bear, &ATTACKED_SINCE_UPKEEP));
    let held = move_card(&mut engine, bear, ZoneLocation::Hand(me()));
    let back = move_card(&mut engine, held, at);
    assert!(!is(&engine, back, &ATTACKED_SINCE_UPKEEP), "a new object");
    assert!(is(&engine, back, &ARRIVED));
}

/// What a card is by itself, printed on it.
#[test]
fn a_trait_is_read_off_the_object() {
    let engine = table(826, &[ALTAR, BEAR, WOLF, BLUE_BEAR, CONSTRUCT], &[]);
    let at = ZoneLocation::Battlefield;
    static TWO_SYMBOLS: Filter = Filter::Is(Trait::ColoredSymbols(2));
    static ODD: Filter = Filter::Is(Trait::PowerParity { odd: true });
    static EVEN: Filter = Filter::Is(Trait::PowerParity { odd: false });
    static CHEAP: Filter = Filter::Is(Trait::ManaValueForController(
        AmountCmp::AtMost,
        &Amount::Fixed(1),
    ));
    for (index, symbols, cheap) in [
        (BEAR, false, false),
        (WOLF, false, true),
        (BLUE_BEAR, true, false),
        (CONSTRUCT, false, false),
    ] {
        let id = the(&engine, at, index);
        assert_eq!(is(&engine, id, &TWO_SYMBOLS), symbols, "{index}");
        assert_eq!(is(&engine, id, &CHEAP), cheap, "{index}");
        assert!(is(&engine, id, &EVEN) && !is(&engine, id, &ODD));
    }
    let altar = the(&engine, at, ALTAR);
    assert!(!is(&engine, altar, &EVEN), "no power at all");
}
