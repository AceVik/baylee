//! Copies that last until a player's next turn
//! (`Effect::BecomeCopyUntilYourNextTurn`), alone and together with the
//! copies that end this turn or never.

use super::*;
use baylee_cards_dsl::{
    CopyMod, Filter, Modifier, TargetReq, TargetSlot, TargetSpec, Trigger, activated,
    static_ability, triggered,
};
use baylee_core::generated::subtypes;

const PRISM: u32 = 99_830;
const LORD: u32 = 99_831;
const BEAR: u32 = 99_832;
const TITAN: u32 = 99_833;

const A_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);

const BLOB: u32 = 99_834;

const LASTING: u32 = 0;
const THIS_TURN: u32 = 1;
const FOR_GOOD: u32 = 2;
const RESHAPE: u32 = 3;
const NAMED: u32 = 4;
const FIRST_OF_SECOND: u32 = 5;
const SECOND_OF_FIRST: u32 = 6;
const LORDS_OWN: u32 = 1;
/// Where the ability a copy keeps stands behind the Titan's none.
const KEPT_ABILITY: u32 = 0;

const KEPT: &[CopyMod] = &[CopyMod::KeepResolvingAbility];

const fn becomes(subject: TargetSlot, second: bool, mods: &'static [CopyMod]) -> Effect {
    Effect::BecomeCopyUntilYourNextTurn {
        subject,
        original: A_CREATURE,
        original_is_second_target: second,
        mods,
    }
}

static PRISMS: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[becomes(TargetSlot::This, false, KEPT)],
        target = Some(A_CREATURE)
    ),
    activated!(
        Cost::FREE,
        &[Effect::BecomeCopyOfTarget {
            until_eot: true,
            mods: &[],
        }],
        target = Some(A_CREATURE)
    ),
    activated!(
        Cost::FREE,
        &[Effect::BecomeCopyOfTarget {
            until_eot: false,
            mods: &[],
        }],
        target = Some(A_CREATURE)
    ),
    // "Target creature becomes a copy of this until your next turn."
    activated!(
        Cost::FREE,
        &[Effect::BecomeCopyUntilYourNextTurn {
            subject: TargetSlot::First,
            original: TargetSpec::ThisObject,
            original_is_second_target: false,
            mods: &[],
        }],
        target = Some(A_CREATURE)
    ),
    activated!(
        Cost::FREE,
        &[becomes(
            TargetSlot::This,
            false,
            &[
                CopyMod::SetName("Prism"),
                CopyMod::SetTypes(TypeSet::CREATURE),
                CopyMod::SetSubtypes(&[subtypes::creature::HUMAN]),
            ]
        )],
        target = Some(A_CREATURE)
    ),
    // "Target creature becomes a copy of [the second] target creature", and
    // the second of the first.
    activated!(
        Cost::FREE,
        &[becomes(TargetSlot::First, true, &[])],
        target = Some(A_CREATURE),
        second_targets = Some(TargetReq::one(A_CREATURE))
    ),
    activated!(
        Cost::FREE,
        &[becomes(TargetSlot::Second, false, &[])],
        target = Some(A_CREATURE),
        second_targets = Some(TargetReq::one(A_CREATURE))
    ),
];

static LORDS: &[AbilityDef] = &[
    static_ability!(
        Filter::And(&[Filter::CREATURE, Filter::Another]),
        Modifier::ModifyPT(1, 1)
    ),
    activated!(Cost::FREE, &[Effect::gain_life(5)]),
];

fn shapes() -> Vec<&'static CardDef> {
    let none = KeywordSet::EMPTY;
    vec![
        card(PRISM, creature_face("Prism", "{0}", 1, 1), none, PRISMS),
        card(LORD, creature_face("Lord", "{0}", 2, 3), none, LORDS),
        card(BEAR, creature_face("Bear", "{0}", 2, 2), none, &[]),
        card(
            TITAN,
            FaceDef {
                types: TypeSet::CREATURE.union(TypeSet::ARTIFACT),
                subtypes: &[subtypes::artifact::EQUIPMENT, subtypes::creature::GIANT],
                ..creature_face("Titan", "{7}", 7, 7)
            },
            none,
            &[],
        ),
    ]
}

fn board(seed: u64) -> Bench {
    let mut engine = bench(
        seed,
        shapes(),
        [Seat::with(&[PRISM, LORD, TITAN]), Seat::with(&[BEAR])],
    );
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn body(engine: &Bench, id: ObjectId) -> (i32, i32) {
    let shown = engine
        .state()
        .object(id)
        .expect("on the battlefield")
        .characteristics();
    (
        i32::from(shown.power.unwrap_or(0)),
        i32::from(shown.toughness.unwrap_or(0)),
    )
}

/// How many abilities it has: seven say it is the Prism itself.
fn abilities(engine: &Bench, id: ObjectId) -> usize {
    let object = engine.state().object(id).expect("on the battlefield");
    object.abilities(&engine.lookup).len()
}

/// Uses `ability` of the Prism on `target` and lets it resolve.
fn shape(engine: &mut Bench, ability: u32, target: ObjectId) {
    let prism = on_board(engine, PRISM);
    activate(engine, me(), prism, ability);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("a legal target");
    settle(engine, me());
}

/// The first upkeep of `seat` in a later turn than this one.
fn next_upkeep(engine: &mut Bench, seat: PlayerId) {
    let turn = engine.state().turn.number;
    walk_until(engine, |e| {
        e.state().turn.number > turn && holds_priority_in(e, seat, crate::turn::Step::Upkeep)
    });
}

/// It stays the copy through the other player's turn and is itself again as
/// the next turn begins, with its own abilities and without the copied ones.
#[test]
fn a_copy_lasts_until_the_next_turn_of_its_player() {
    let mut engine = board(831);
    let (prism, lord, bear) = (
        on_board(&engine, PRISM),
        on_board(&engine, LORD),
        on_board(&engine, BEAR),
    );
    assert_eq!(body(&engine, prism), (2, 2), "the Lord's bonus");
    shape(&mut engine, LASTING, lord);
    assert_eq!(body(&engine, prism), (3, 4), "a second Lord");
    assert_eq!(body(&engine, lord), (3, 4));
    assert_eq!(body(&engine, bear), (4, 4), "both help everybody");
    next_upkeep(&mut engine, them());
    assert_eq!(body(&engine, prism), (3, 4), "still one in their turn");
    assert_eq!(body(&engine, bear), (4, 4));
    next_upkeep(&mut engine, me());
    assert_eq!(body(&engine, prism), (2, 2), "itself again");
    assert_eq!(body(&engine, lord), (2, 3));
    assert_eq!(body(&engine, bear), (3, 3), "one Lord");
    assert!(engine.state().lasting_copies.is_empty());
    to_main(&mut engine, me());
    let before = life(&engine, me());
    shape(&mut engine, FOR_GOOD, lord);
    activate(&mut engine, me(), prism, LORDS_OWN);
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        before + 5,
        "its own ability copied again"
    );
}

/// "Until your next turn" is the turn of the player whose ability it was,
/// not of the player who controls the permanent.
#[test]
fn somebody_elses_permanent_is_a_copy_until_my_turn() {
    let mut engine = board(832);
    let bear = on_board(&engine, BEAR);
    shape(&mut engine, RESHAPE, bear);
    assert_eq!(body(&engine, bear), (2, 2), "a 1/1 Prism beside a Lord");
    next_upkeep(&mut engine, them());
    assert_eq!(body(&engine, bear), (2, 2), "not until their turn");
    next_upkeep(&mut engine, me());
    assert_eq!(body(&engine, bear), (3, 3));
}

/// The player leaves: it lasts until their next turn would have begun, not
/// for the rest of the game (CR 800.4m).
#[test]
fn a_copy_ends_where_the_turn_of_a_player_who_left_would_have_begun() {
    for (revision, at_last) in [(6, (2, 2)), (5, (1, 1))] {
        let mut engine = bench_at(
            revision,
            837,
            shapes(),
            [Seat::with(&[PRISM]), Seat::with(&[BEAR]), Seat::default()],
        );
        to_main(&mut engine, me());
        let bear = on_board(&engine, BEAR);
        shape(&mut engine, RESHAPE, bear);
        assert_eq!(body(&engine, bear), (1, 1));
        engine
            .apply(me(), PlayerAction::Concede)
            .expect("anybody may leave");
        next_upkeep(&mut engine, them());
        assert_eq!(body(&engine, bear), (1, 1));
        next_upkeep(&mut engine, PlayerId::new(2));
        assert_eq!(body(&engine, bear), (1, 1));
        next_upkeep(&mut engine, them());
        assert_eq!(body(&engine, bear), at_last, "revision {revision}");
    }
}

/// Which of two targets becomes the other one.
#[test]
fn one_target_becomes_the_other() {
    for (ability, bear_is, titan_is) in [
        (FIRST_OF_SECOND, (8, 8), (8, 8)),
        (SECOND_OF_FIRST, (3, 3), (3, 3)),
    ] {
        let mut engine = board(837);
        let [prism, bear, titan] = [PRISM, BEAR, TITAN].map(|index| on_board(&engine, index));
        activate(&mut engine, me(), prism, ability);
        for target in [bear, titan] {
            let objects = vec![target];
            let players = vec![];
            engine
                .apply(me(), PlayerAction::ChooseTargets { objects, players })
                .expect("a legal target");
        }
        settle(&mut engine, me());
        assert_eq!(body(&engine, bear), bear_is, "{ability}");
        assert_eq!(body(&engine, titan), titan_is, "{ability}");
        next_upkeep(&mut engine, them());
        assert_eq!(body(&engine, bear), bear_is, "{ability}");
        next_upkeep(&mut engine, me());
        assert_eq!(body(&engine, bear), (3, 3), "{ability}");
        assert_eq!(body(&engine, titan), (8, 8), "{ability}");
    }
}

/// The later of two lasting copies shows, and both end together.
#[test]
fn two_lasting_copies() {
    let mut engine = board(833);
    let (prism, lord, titan) = (
        on_board(&engine, PRISM),
        on_board(&engine, LORD),
        on_board(&engine, TITAN),
    );
    shape(&mut engine, LASTING, titan);
    assert_eq!(body(&engine, prism), (8, 8));
    // It kept the ability that made it one, and uses it on.
    shape(&mut engine, KEPT_ABILITY, lord);
    assert_eq!(body(&engine, prism), (3, 4), "the later of two");
    next_upkeep(&mut engine, them());
    assert_eq!(body(&engine, prism), (3, 4));
    next_upkeep(&mut engine, me());
    assert_eq!(body(&engine, prism), (2, 2), "both ended together");
}

/// Whichever of a copy for the turn and a lasting one came first, the turn's
/// end leaves the lasting one, and that ends in what the permanent is.
#[test]
fn a_lasting_copy_over_and_under_one_for_the_turn() {
    for lasting_first in [true, false] {
        let mut engine = board(834);
        let (prism, lord, titan) = (
            on_board(&engine, PRISM),
            on_board(&engine, LORD),
            on_board(&engine, TITAN),
        );
        // Both activated before either resolves, so both are the Prism's own.
        let (below, above) = if lasting_first {
            ((LASTING, lord), (THIS_TURN, titan))
        } else {
            ((THIS_TURN, titan), (LASTING, lord))
        };
        for (ability, target) in [above, below] {
            activate(&mut engine, me(), prism, ability);
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects: vec![target],
                        players: vec![],
                    },
                )
                .expect("a legal target");
        }
        settle(&mut engine, me());
        let now = if lasting_first { (8, 8) } else { (3, 4) };
        assert_eq!(body(&engine, prism), now, "{lasting_first}");
        next_upkeep(&mut engine, them());
        assert_eq!(body(&engine, prism), (3, 4), "{lasting_first}");
        assert_eq!(abilities(&engine, prism), 3, "the Lord's two and the kept");
        next_upkeep(&mut engine, me());
        assert_eq!(body(&engine, prism), (2, 2), "{lasting_first}");
        to_main(&mut engine, me());
        shape(&mut engine, THIS_TURN, titan);
        assert_eq!(body(&engine, prism), (8, 8), "its own abilities are back");
    }
}

/// A copy for good ends the lasting one (CR 613.7).
#[test]
fn a_copy_for_good_outlasts_the_lasting_one() {
    let mut engine = board(835);
    let (prism, lord, titan) = (
        on_board(&engine, PRISM),
        on_board(&engine, LORD),
        on_board(&engine, TITAN),
    );
    for (ability, target) in [(FOR_GOOD, titan), (LASTING, lord)] {
        activate(&mut engine, me(), prism, ability);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![target],
                    players: vec![],
                },
            )
            .expect("a legal target");
    }
    settle(&mut engine, me());
    assert_eq!(body(&engine, prism), (8, 8));
    next_upkeep(&mut engine, them());
    next_upkeep(&mut engine, me());
    assert_eq!(body(&engine, prism), (8, 8), "a Titan from now on");
    assert_eq!(abilities(&engine, prism), 0, "and has a Titan's text");
}

/// "Except his name is Prism and he's a Human creature": no artifact, no
/// Equipment, no Giant.
#[test]
fn a_copy_with_its_own_types_only() {
    let mut engine = board(836);
    let (prism, titan) = (on_board(&engine, PRISM), on_board(&engine, TITAN));
    shape(&mut engine, NAMED, titan);
    let shown = engine
        .state()
        .object(prism)
        .expect("on the battlefield")
        .characteristics();
    assert_eq!(shown.types, TypeSet::CREATURE);
    assert!(shown.subtypes.contains(subtypes::creature::HUMAN));
    assert!(!shown.subtypes.contains(subtypes::creature::GIANT));
    assert!(!shown.subtypes.contains(subtypes::artifact::EQUIPMENT));
    assert_eq!(body(&engine, prism), (8, 8));
}

/// "Whenever this creature deals combat damage to a creature, that creature
/// becomes a copy of this creature." The creature it hurt is one for good;
/// this one stays what it is, and a creature that died of it is nothing.
#[test]
fn what_it_hurt_becomes_a_copy_of_the_one_that_did() {
    static BLOBS: &[AbilityDef] = &[triggered!(
        Trigger::DealsCombatDamageToCreature(&Filter::This),
        &[Effect::BecomeCopy {
            subject: TargetSlot::EventObject,
            subject_filter: None,
            original: TargetSpec::ThisObject,
            original_is_second_target: false,
            until_eot: false,
            mods: &[],
        }]
    )];
    let none = KeywordSet::EMPTY;
    let cards = vec![
        card(BLOB, creature_face("Blob", "{0}", 1, 3), none, BLOBS),
        card(BEAR, creature_face("Bear", "{0}", 2, 2), none, &[]),
    ];
    let mut engine = bench(839, cards, [Seat::with(&[BLOB]), Seat::with(&[BEAR])]);
    to_main(&mut engine, me());
    let (blob, bear) = (on_board(&engine, BLOB), on_board(&engine, BEAR));
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(blob, baylee_core::ids::Defender::Player(them()))],
            },
        )
        .expect("a legal attack");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            them(),
            PlayerAction::DeclareBlockers {
                blockers: vec![(bear, blob)],
            },
        )
        .expect("a legal block");
    walk_until(&mut engine, |e| {
        holds_priority_in(e, me(), crate::turn::Step::End)
    });
    assert_eq!(body(&engine, blob), (1, 3));
    assert_eq!(body(&engine, bear), (1, 3), "a Blob now");
    next_upkeep(&mut engine, them());
    assert_eq!(body(&engine, bear), (1, 3), "and for good");
}
