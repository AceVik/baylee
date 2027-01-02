//! Teamwork N, its two watchers ("cast using teamwork", "becomes tapped to pay
//! a teamwork cost"), and the count of subtypes, against made-up cards.

use super::*;
use crate::choice::{CardTotal, CastModeKind, ChoicePrompt, Measure};
use crate::object::Status;
use baylee_cards_dsl::prelude::{mana_ability, spell, static_ability, triggered};
use baylee_cards_dsl::{
    AltCondition, AlternativeCost, Amount, Condition, Filter, ModeCount, Modifier, SpellMode,
    SubtypeKind, TargetSpec, Trigger, cost,
};
use baylee_core::generated::subtypes::{creature, planeswalker};
use baylee_core::mana::ManaColor;

const EFFORT: u32 = 99_770;
const PRICED: u32 = 99_771;
const BIG: u32 = 99_772;
const SMALL: u32 = 99_773;
const WEAK: u32 = 99_774;
const DRUID: u32 = 99_775;
const SPY: u32 = 99_776;
const HELPER: u32 = 99_777;
const BOTH: u32 = 99_778;
const MIRROR: u32 = 99_779;
const PILOT: u32 = 99_780;
const ROCK: u32 = 99_781;
const ELF: u32 = 99_782;
const BLANK: u32 = 99_783;
const WALKER: u32 = 99_784;
const TALLY: u32 = 99_785;
const TROUPE: u32 = 99_786;
const DRUM: u32 = 99_787;
const ARBOR: u32 = 99_788;
const CHORUS: u32 = 99_789;

/// One life, or five "if this spell was cast using teamwork".
static ONE_OR_FIVE: &[AbilityDef] = &[spell!(&[Effect::GainLife {
    amount: Amount::IfCondition {
        condition: &Condition::OptionalCostPaid,
        then: &Amount::Fixed(5),
        otherwise: &Amount::Fixed(1),
    },
}])];
static FREELY: &[AlternativeCost] = &[AlternativeCost {
    cost: Cost::FREE,
    condition: AltCondition::Always,
}];
static MAKES_GREEN: &[AbilityDef] = &[mana_ability!(&[Effect::mana(ManaColor::Green, 1)])];
static TAPS_A_HELPER: &[AbilityDef] = &[mana_ability!(
    cost!(TapSelf, TapOther(&Filter::YOUR_CREATURE)),
    &[Effect::mana(ManaColor::Green, 1)]
)];
static WHEN_TAPPED: &[AbilityDef] = &[triggered!(
    Trigger::TappedForTeamwork(&Filter::This),
    &[Effect::GainLife {
        amount: Amount::Fixed(10),
    }]
)];
static USING_TEAMWORK: Filter = Filter::And(&[Filter::CastUsingTeamwork, Filter::ControlledByYou]);
static WHEN_CAST: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&USING_TEAMWORK),
    &[Effect::GainLife {
        amount: Amount::Fixed(100),
    }]
)];
static TWO_OR_THREE: &[SpellMode] = &[mode(2), mode(3)];
static CHOOSE_ONE: &[AbilityDef] = &[AbilityDef::ModalSpell {
    choose: ModeCount::ONE,
    modes: TWO_OR_THREE,
}];
static COPIES: &[AbilityDef] = &[spell!(
    &[Effect::CopyTargetSpell { mods: &[] }],
    targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
)];
static CREWS_WELL: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::CrewSaddlePowerBonus(2)
)];
static CREATURE_TYPES: Amount = Amount::SubtypesAmong {
    kind: SubtypeKind::Creature,
    filter: &Filter::YOUR_CREATURE,
};
static WALKER_TYPES: Amount = Amount::SubtypesAmong {
    kind: SubtypeKind::Planeswalker,
    filter: &Filter::ControlledByYou,
};

const fn mode(gain: u32) -> SpellMode {
    SpellMode {
        effects: match gain {
            2 => &[Effect::GainLife {
                amount: Amount::Fixed(2),
            }],
            _ => &[Effect::GainLife {
                amount: Amount::Fixed(3),
            }],
        },
        targets: None,
        second_targets: None,
        cost_override: None,
        additional_cost: None,
        escalate: false,
        pawprints: 0,
    }
}

#[allow(clippy::too_many_lines)] // One entry per made-up card.
fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let instant = |name, mana| face(name, mana, TypeSet::INSTANT);
    let of_types = |face: FaceDef, subtypes| FaceDef { subtypes, ..face };
    vec![
        plain(
            EFFORT,
            FaceDef {
                rare: rare(FaceRare {
                    optional_cost: Some(cost!(Teamwork(3))),
                    ..FaceRare::NONE
                }),
                ..instant("Effort", "{0}")
            },
            ONE_OR_FIVE,
        ),
        plain(
            PRICED,
            FaceDef {
                rare: rare(FaceRare {
                    optional_cost: Some(cost!(Teamwork(3))),
                    ..FaceRare::NONE
                }),
                ..instant("Priced", "{G}")
            },
            ONE_OR_FIVE,
        ),
        plain(BIG, creature_face("Big", "{3}", 3, 3), &[]),
        plain(SMALL, creature_face("Small", "{2}", 2, 2), &[]),
        plain(WEAK, creature_face("Weak", "{1}", -1, 1), &[]),
        plain(DRUID, creature_face("Druid", "{1}", 2, 2), MAKES_GREEN),
        plain(SPY, creature_face("Spy", "{1}", 2, 1), WHEN_TAPPED),
        plain(
            HELPER,
            face("Helper", "{1}", TypeSet::ENCHANTMENT),
            WHEN_CAST,
        ),
        plain(
            BOTH,
            FaceDef {
                rare: rare(FaceRare {
                    entwine: Some(cost!(Teamwork(3))),
                    ..FaceRare::NONE
                }),
                ..instant("Both", "{0}")
            },
            CHOOSE_ONE,
        ),
        plain(MIRROR, instant("Mirror", "{0}"), COPIES),
        plain(PILOT, creature_face("Pilot", "{1}", 1, 1), CREWS_WELL),
        plain(ROCK, face("Rock", "{0}", TypeSet::ARTIFACT), MAKES_GREEN),
        plain(
            ELF,
            of_types(
                creature_face("Elf", "{1}", 1, 1),
                &[creature::ELF, creature::DRUID],
            ),
            &[],
        ),
        card(
            BLANK,
            creature_face("Blank", "{1}", 1, 1),
            KeywordSet::CHANGELING,
            &[],
        ),
        plain(
            WALKER,
            of_types(
                FaceDef {
                    loyalty: Some(3),
                    ..face("Walker", "{3}", TypeSet::PLANESWALKER)
                },
                &[planeswalker::JACE],
            ),
            &[],
        ),
        plain(
            TALLY,
            of_types(
                creature_face("Tally", "{1}", 1, 1),
                &[creature::ELF, creature::SHAMAN],
            ),
            &[],
        ),
        plain(DRUM, face("Drum", "{1}", TypeSet::ARTIFACT), TAPS_A_HELPER),
        plain(
            ARBOR,
            FaceDef {
                types: TypeSet::LAND.union(TypeSet::CREATURE),
                subtypes: &[baylee_core::generated::subtypes::land::FOREST],
                ..creature_face("Arbor", "{0}", 3, 3)
            },
            &[],
        ),
        plain(
            CHORUS,
            FaceDef {
                convoke: true,
                rare: rare(FaceRare {
                    optional_cost: Some(cost!(Teamwork(3))),
                    ..FaceRare::NONE
                }),
                ..instant("Chorus", "{1}")
            },
            ONE_OR_FIVE,
        ),
        plain(
            TROUPE,
            FaceDef {
                alternative_costs: FREELY,
                rare: rare(FaceRare {
                    optional_cost: Some(cost!(Teamwork(3))),
                    ..FaceRare::NONE
                }),
                ..instant("Troupe", "{0}")
            },
            ONE_OR_FIVE,
        ),
    ]
}

fn board(seed: u64, mine: Seat, theirs: Seat) -> Bench {
    let mut engine = bench(seed, cards(), [mine, theirs]);
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, card: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, card)
}

fn is_tapped(engine: &Bench, id: ObjectId) -> bool {
    engine
        .state()
        .object(id)
        .is_some_and(|object| object.status.contains(Status::TAPPED))
}

fn begin(engine: &mut Bench, card: u32) -> ObjectId {
    let spell = the(engine, ZoneLocation::Hand(me()), card);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("the spell can be cast");
    spell
}

/// The ways offered for the cast that is being announced.
fn ways(engine: &Bench) -> Vec<CastModeKind> {
    match engine.pending() {
        Pending::ChooseCastMode { options, .. } => options.iter().map(|o| o.kind).collect(),
        _ => Vec::new(),
    }
}

fn take_way(engine: &mut Bench, wanted: impl Fn(CastModeKind) -> bool) {
    let at = ways(engine)
        .into_iter()
        .position(wanted)
        .unwrap_or_else(|| panic!("the way is not among {:?}", engine.pending()));
    engine
        .apply(me(), PlayerAction::ChooseMode(at))
        .expect("a way that is offered");
}

fn with_teamwork(engine: &mut Bench) {
    take_way(engine, |way| way == CastModeKind::OptionalCost);
}

/// The creatures the teamwork question names, with the power each counts for.
fn asked(engine: &Bench) -> Vec<(ObjectId, i32)> {
    let Pending::ChooseCards {
        options,
        prompt: ChoicePrompt::CostTap,
        min,
        max,
        total:
            Some(CardTotal {
                of: Measure::Power,
                weights,
                at_least: Some(3),
                at_most: None,
            }),
        ..
    } = engine.pending()
    else {
        panic!("expected the teamwork question, got {:?}", engine.pending());
    };
    assert_eq!((*min, usize::from(*max)), (1, options.len()));
    options
        .iter()
        .copied()
        .zip(weights.iter().copied())
        .collect()
}

fn tap(engine: &mut Bench, creatures: &[ObjectId]) -> Result<(), EngineError> {
    engine.apply(
        me(),
        PlayerAction::ChooseObjects {
            objects: creatures.to_vec(),
        },
    )
}

/// The whole cost: every untapped creature you control is offered with its
/// power, one that came this turn too (CR 302.6: there is no {T} symbol), any
/// number of them may pay as long as they reach N together, and the spell
/// then knows that it was cast that way.
#[test]
fn teamwork_taps_creatures_with_enough_power_between_them() {
    let mut engine = board(
        770,
        Seat::with(&[BIG, SMALL, WEAK, SPY]).holding(&[EFFORT]),
        Seat::with(&[BIG]),
    );
    let [small, weak, spy] = [SMALL, WEAK, SPY].map(|card| on_board(&engine, card));
    let big = objects(&engine, ZoneLocation::Battlefield, BIG)
        .into_iter()
        .find(|&id| engine.state().object(id).unwrap().controller == me())
        .expect("mine");
    {
        let state = engine.dev_state_mut(me()).expect("dev commands");
        state.set_tapped(big, true);
        state.restart_summoning_sickness(small);
    }
    begin(&mut engine, EFFORT);
    assert_eq!(
        ways(&engine),
        [CastModeKind::Normal, CastModeKind::OptionalCost]
    );
    with_teamwork(&mut engine);
    let mut offered = asked(&engine);
    offered.sort_unstable();
    let mut wanted = vec![(small, 2), (weak, -1), (spy, 2)];
    wanted.sort_unstable();
    assert_eq!(offered, wanted, "no tapped creature and none of theirs");
    tap(&mut engine, &[small]).expect_err("power 2 is not 3");
    tap(&mut engine, &[small, weak, spy]).expect("2 - 1 + 2 is 3");
    assert!([small, weak, spy].iter().all(|&id| is_tapped(&engine, id)));
    let before = life(&engine, me());
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        before + 10 + 5,
        "the spy's own trigger, and the spell's better half"
    );
}

/// "You may": without it nothing is tapped and the condition is false.
#[test]
fn a_spell_cast_without_teamwork_taps_nothing() {
    let mut engine = board(
        771,
        Seat::with(&[BIG, HELPER]).holding(&[EFFORT]),
        Seat::default(),
    );
    let before = life(&engine, me());
    begin(&mut engine, EFFORT);
    take_way(&mut engine, |way| way == CastModeKind::Normal);
    settle(&mut engine, me());
    assert!(!is_tapped(&engine, on_board(&engine, BIG)));
    assert_eq!(life(&engine, me()), before + 1);
}

/// A cost nobody can pay is not offered (CR 601.2b): too little power, all of
/// it negative or tapped, or the power of a creature that only crews well.
#[test]
fn teamwork_is_not_offered_when_the_creatures_do_not_reach_it() {
    for (seed, mine) in [
        (772, vec![SMALL, WEAK]),
        (773, vec![PILOT, PILOT, ROCK]),
        (774, vec![]),
    ] {
        let mut engine = board(
            seed,
            Seat::with(&mine).holding(&[EFFORT]),
            Seat::with(&[BIG]),
        );
        let before = life(&engine, me());
        begin(&mut engine, EFFORT);
        assert_eq!(ways(&engine), [], "with {mine:?}");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + 1, "with {mine:?}");
    }
    // One more point of power is enough.
    let mut engine = board(
        775,
        Seat::with(&[SMALL, PILOT]).holding(&[EFFORT]),
        Seat::default(),
    );
    begin(&mut engine, EFFORT);
    assert!(ways(&engine).contains(&CastModeKind::OptionalCost));
}

/// "Whenever you cast a spell using teamwork" sees the spell that was cast
/// so. A copy of it was not cast, but it has the decisions made for the
/// original (CR 707.10), so its own condition is true.
#[test]
fn a_copy_was_not_cast_but_its_cost_was_paid() {
    let mut engine = board(
        776,
        Seat::with(&[BIG, HELPER]).holding(&[EFFORT, MIRROR]),
        Seat::default(),
    );
    let big = on_board(&engine, BIG);
    let before = life(&engine, me());
    let spell = begin(&mut engine, EFFORT);
    with_teamwork(&mut engine);
    tap(&mut engine, &[big]).expect("power 3 is enough");
    // The watcher's trigger is above the spell; the copy is made over both.
    begin(&mut engine, MIRROR);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![spell],
                players: vec![],
            },
        )
        .expect("a spell on the stack");
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        before + 100 + 5 + 5,
        "one cast, and both the spell and its copy with the cost paid"
    );
}

/// The creatures are named before the mana is made (CR 601.2b, 601.2g), so one
/// of them is not offered as a mana source while the spell is paid.
#[test]
fn a_creature_named_for_teamwork_makes_no_mana_for_the_spell() {
    let mut engine = board(
        777,
        Seat::with(&[DRUID, SMALL, ROCK]).holding(&[PRICED]),
        Seat::default(),
    );
    let [druid, small, rock] = [DRUID, SMALL, ROCK].map(|card| on_board(&engine, card));
    let sources = |engine: &Bench| -> Vec<ObjectId> {
        let (_, legal) = offer(engine);
        legal.abilities.iter().map(|&(source, _)| source).collect()
    };
    assert!(sources(&engine).contains(&druid), "it makes mana elsewhere");
    let before = life(&engine, me());
    begin(&mut engine, PRICED);
    with_teamwork(&mut engine);
    tap(&mut engine, &[druid, small]).expect("2 + 2 is 4");
    assert_eq!(sources(&engine), [rock], "the druid is spoken for");
    activate(&mut engine, me(), rock, 0);
    if matches!(engine.pending(), Pending::Priority { .. }) && !is_tapped(&engine, druid) {
        engine
            .apply(me(), PlayerAction::PassPriority)
            .expect("the window closes with the price made");
    }
    assert!(is_tapped(&engine, druid) && is_tapped(&engine, small));
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 5);
}

/// The creatures and the mana are decided together: where every choice of
/// creatures takes a mana source the spell needs, teamwork is not offered. It
/// would be chosen, not be paid, and the cast be reversed.
#[test]
fn teamwork_is_offered_only_beside_the_mana() {
    for (seed, mine, offered) in [
        // Both druids reach 3, and then nothing makes {G}.
        (783, vec![DRUID, DRUID], false),
        (784, vec![DRUID, DRUID, ROCK], true),
        (785, vec![DRUID, DRUID, SMALL], true),
        // The drum needs a creature that is not named.
        (786, vec![DRUM, BIG], false),
        (787, vec![DRUM, BIG, SMALL], true),
        (788, vec![ARBOR], false),
        (789, vec![ARBOR, ARBOR], true),
    ] {
        let mut engine = board(seed, Seat::with(&mine).holding(&[PRICED]), Seat::default());
        begin(&mut engine, PRICED);
        assert_eq!(
            ways(&engine).contains(&CastModeKind::OptionalCost),
            offered,
            "with {mine:?}: {:?}",
            engine.pending()
        );
    }
    // Mana that is there already needs no creature.
    let mut engine = board(
        790,
        Seat::with(&[DRUID, DRUID, ROCK]).holding(&[PRICED]),
        Seat::default(),
    );
    let rock = on_board(&engine, ROCK);
    activate(&mut engine, me(), rock, 0);
    begin(&mut engine, PRICED);
    assert!(ways(&engine).contains(&CastModeKind::OptionalCost));
}

/// A creature named for teamwork helps no other permanent to make mana for
/// the spell, and a creature land that is named is no mana source either.
#[test]
fn a_creature_named_for_teamwork_pays_for_no_other_source() {
    let mut engine = board(
        791,
        Seat::with(&[DRUM, BIG, SMALL]).holding(&[PRICED]),
        Seat::default(),
    );
    let [drum, big, small] = [DRUM, BIG, SMALL].map(|card| on_board(&engine, card));
    let before = life(&engine, me());
    begin(&mut engine, PRICED);
    with_teamwork(&mut engine);
    tap(&mut engine, &[big]).expect("power 3 is enough");
    activate(&mut engine, me(), drum, 0);
    let Pending::ChooseCards { options, .. } = engine.pending() else {
        panic!("which creature helps, got {:?}", engine.pending());
    };
    assert_eq!(*options, [small], "the big one is spoken for");
    tap(&mut engine, &[small]).expect("it helps");
    if matches!(engine.pending(), Pending::Priority { .. }) && !is_tapped(&engine, big) {
        engine
            .apply(me(), PlayerAction::PassPriority)
            .expect("the window closes with the price made");
    }
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 5);
    assert!(is_tapped(&engine, big) && is_tapped(&engine, small));

    let mut engine = board(
        792,
        Seat::with(&[ARBOR, ROCK]).holding(&[PRICED]),
        Seat::default(),
    );
    let arbor = on_board(&engine, ARBOR);
    assert!(offer(&engine).1.mana_abilities.contains(&arbor));
    begin(&mut engine, PRICED);
    with_teamwork(&mut engine);
    tap(&mut engine, &[arbor]).expect("power 3 is enough");
    let (_, legal) = offer(&engine);
    assert_eq!(legal.mana_abilities, []);
    assert_eq!(legal.abilities, [(on_board(&engine, ROCK), 0)]);
}

/// Convoke is asked first, and takes no creature the teamwork cost cannot do
/// without: the answer is refused and the question stands.
#[test]
fn convoke_leaves_the_creatures_teamwork_needs() {
    let mut engine = board(
        793,
        Seat::with(&[BIG, SMALL]).holding(&[CHORUS]),
        Seat::default(),
    );
    let [big, small] = [BIG, SMALL].map(|card| on_board(&engine, card));
    let before = life(&engine, me());
    begin(&mut engine, CHORUS);
    with_teamwork(&mut engine);
    let convoke = |engine: &mut Bench, id| {
        engine.apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![id],
                players: vec![],
            },
        )
    };
    convoke(&mut engine, big).expect_err("2 is left, and 3 is asked");
    convoke(&mut engine, small).expect("3 is left");
    assert_eq!(asked(&engine), [(big, 3)]);
    tap(&mut engine, &[big]).expect("power 3 is enough");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 5);
}

/// "Choose one. If this spell was cast using teamwork, choose both instead."
#[test]
fn teamwork_can_be_the_price_of_both_modes() {
    let mut engine = board(
        778,
        Seat::with(&[BIG, HELPER]).holding(&[BOTH]),
        Seat::default(),
    );
    let big = on_board(&engine, BIG);
    let before = life(&engine, me());
    begin(&mut engine, BOTH);
    take_way(&mut engine, |way| matches!(way, CastModeKind::Modes(_)));
    assert_eq!(asked(&engine), [(big, 3)]);
    tap(&mut engine, &[big]).expect("power 3 is enough");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 100 + 2 + 3);
    assert!(is_tapped(&engine, big));
}

/// An additional cost is paid beside an alternative one (CR 118.9d).
#[test]
fn a_spell_cast_for_an_alternative_cost_may_use_teamwork() {
    let mut engine = board(779, Seat::with(&[BIG]).holding(&[TROUPE]), Seat::default());
    let big = on_board(&engine, BIG);
    let before = life(&engine, me());
    begin(&mut engine, TROUPE);
    take_way(&mut engine, |way| way == CastModeKind::Alternative(0));
    with_teamwork(&mut engine);
    assert_eq!(asked(&engine), [(big, 3)]);
    tap(&mut engine, &[big]).expect("power 3 is enough");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 5);
}

/// CR 205.3: every different creature type counts once, a changeling has them
/// all, and the types of another card type are not creature types.
#[test]
fn subtypes_among_permanents_count_each_type_of_the_kind_once() {
    let count = |engine: &Bench, amount: &Amount| {
        let source = objects(engine, ZoneLocation::Battlefield, ROCK)[0];
        crate::eval::amount(amount, engine.state(), me(), source, None)
    };
    let engine = board(
        780,
        Seat::with(&[ROCK, ELF, ELF, TALLY, WALKER, BIG]),
        Seat::with(&[BLANK]),
    );
    assert_eq!(count(&engine, &CREATURE_TYPES), 3, "Elf, Druid and Shaman");
    assert_eq!(count(&engine, &WALKER_TYPES), 1, "Jace");
    let changed = board(781, Seat::with(&[ROCK, ELF, BLANK]), Seat::default());
    let all = crate::every_type::creature(changed.state().rules_revision)
        .iter()
        .count();
    assert_eq!(count(&changed, &CREATURE_TYPES) as usize, all);
    assert_eq!(count(&changed, &WALKER_TYPES), 0);
    let nobody = board(782, Seat::with(&[ROCK, WALKER]), Seat::with(&[ELF]));
    assert_eq!(count(&nobody, &CREATURE_TYPES), 0);
}
