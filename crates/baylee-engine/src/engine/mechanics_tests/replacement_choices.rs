//! A permanent's controller chooses among several replacements of its
//! destruction (CR 616.1), and what is destroyed at once is judged at once.

use super::*;
use crate::choice::YesNoPrompt;
use crate::object::Status;
use baylee_cards_dsl::{
    CounterKind, DestructionInstead, Duration, Filter, Modifier, TargetSpec, static_ability,
};
use baylee_core::generated::subtypes::enchantment;

const SURGEON: u32 = 99_756;
const EMERGENCE: u32 = 99_757;
const BEAR: u32 = 99_758;
const UMBRA: u32 = 99_759;
const TOOL: u32 = 99_730;
const GOAT: u32 = 99_735;
/// An Aura with the Goat's name.
const GOATSKIN: u32 = 99_736;

const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const PERMANENT: TargetSpec = TargetSpec::Object(&Filter::Any);
static SURGEONS: &[AbilityDef] = &[static_ability!(
    Filter::YOUR_CREATURE,
    Modifier::InsteadOfDestruction(DestructionInstead::RemoveCountersAndHeal(CounterKind::P1P1))
)];
static EMERGENCES: &[AbilityDef] = &[static_ability!(
    Filter::YOUR_CREATURE,
    Modifier::InsteadOfDestruction(DestructionInstead::SacrificeSourceForIndestructible)
)];
static UMBRAS: &[AbilityDef] = &[baylee_cards_dsl::spell!(
    &[Effect::AttachSelf { target: CREATURE }],
    targets = Some(TargetReq::one(CREATURE))
)];
const DESTROY: u32 = 0;
const DESTROY_UP_TO_THREE: u32 = 1;
const DESTROY_NAMESAKES: u32 = 2;
const CLEAR_ITS_DAMAGE: u32 = 3;
static TOOLS: &[AbilityDef] = &[
    free(
        &[Effect::Destroy {
            target: CREATURE,
            no_regen: false,
        }],
        Some(TargetReq::one(CREATURE)),
    ),
    free(
        &[Effect::Destroy {
            target: PERMANENT,
            no_regen: false,
        }],
        Some(TargetReq {
            min: 0,
            max: 3,
            ..TargetReq::one(PERMANENT)
        }),
    ),
    free(
        &[Effect::DestroyOthersNamedLike { target: CREATURE }],
        Some(TargetReq::one(CREATURE)),
    ),
    // Pyramids: "the next time it would be destroyed this turn, remove all
    // damage marked on it instead."
    free(
        &[Effect::ModifyTargets {
            modifier: Modifier::NextDestructionClearsDamage,
            duration: Duration::UntilEndOfTurn,
        }],
        Some(TargetReq::one(CREATURE)),
    ),
];

fn board(revision: u16, mine: &[u32], theirs: &[u32]) -> Bench {
    holding(revision, mine, theirs, &[UMBRA, UMBRA])
}

fn holding(revision: u16, mine: &[u32], theirs: &[u32], hand: &[u32]) -> Bench {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        artifact(SURGEON, "Surgeon", SURGEONS),
        artifact(EMERGENCE, "Emergence", EMERGENCES),
        artifact(TOOL, "Tool", TOOLS),
        card(
            BEAR,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            GOAT,
            creature_face("Goat", "{0}", 1, 1),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            GOATSKIN,
            FaceDef {
                subtypes: &[enchantment::AURA],
                ..face("Goat", "{0}", TypeSet::ENCHANTMENT)
            },
            KeywordSet::UMBRA_ARMOR,
            UMBRAS,
        ),
        card(
            UMBRA,
            FaceDef {
                subtypes: &[enchantment::AURA],
                ..face("Umbra", "{0}", TypeSet::ENCHANTMENT)
            },
            KeywordSet::UMBRA_ARMOR,
            UMBRAS,
        ),
    ];
    let mut engine = bench_at(
        revision,
        756,
        cards,
        [Seat::with(mine).holding(hand), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn left(engine: &Bench, index: u32) -> usize {
    objects(engine, ZoneLocation::Battlefield, index).len()
}

fn at(engine: &mut Bench, bear: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .expect("the Bear is a target");
}

fn cast(engine: &mut Bench, index: u32) {
    let card = objects(engine, ZoneLocation::Hand(me()), index)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("a spell for nothing");
}

fn enchant(engine: &mut Bench, bear: ObjectId) {
    cast(engine, UMBRA);
    at(engine, bear);
    settle(engine, me());
}

/// Destroys the Bear, answering each question with the next of `answers`,
/// and says which cards were named.
fn destroy(engine: &mut Bench, answers: &[bool]) -> Vec<Option<u32>> {
    let bear = on_board(engine, BEAR);
    let tool = on_board(engine, TOOL);
    activate(engine, me(), tool, DESTROY);
    at(engine, bear);
    answer_all(engine, answers)
}

fn answer_all(engine: &mut Bench, answers: &[bool]) -> Vec<Option<u32>> {
    let mut named = Vec::new();
    for answer in answers {
        walk_until(engine, |e| matches!(e.pending(), Pending::YesNo { .. }));
        let Pending::YesNo { prompt, source, .. } = engine.pending().clone() else {
            unreachable!("walked there")
        };
        assert!(matches!(
            prompt,
            YesNoPrompt::UseDamageClearingReplacement { .. }
        ));
        named.push(source.map(|source| source.card.get()));
        engine
            .apply(me(), PlayerAction::YesNo(*answer))
            .expect("an answer");
    }
    settle(engine, me());
    named
}

#[test]
fn a_player_chooses_what_happens_instead_of_a_destruction() {
    let now = baylee_core::preset::RULES_REVISION;
    let ready = || {
        let mut engine = board(now, &[SURGEON, EMERGENCE, TOOL, BEAR], &[]);
        let bear = on_board(&engine, BEAR);
        let object = engine.state.object_mut(bear).unwrap();
        object.counters.add(CounterKind::P1P1, 1);
        object.regeneration_shields = 1;
        engine.state.invalidate_projections();
        engine
    };
    let after = |engine: &Bench| {
        let bear = engine.state().object(on_board(engine, BEAR)).unwrap();
        (
            bear.counters.get(CounterKind::P1P1),
            left(engine, EMERGENCE),
            bear.regeneration_shields,
            bear.status.contains(Status::TAPPED),
        )
    };
    let mut engine = ready();
    assert_eq!(destroy(&mut engine, &[true]), [Some(SURGEON)]);
    assert_eq!(after(&engine), (0, 1, 1, false));
    let mut engine = ready();
    assert_eq!(
        destroy(&mut engine, &[false, true]),
        [Some(SURGEON), Some(EMERGENCE)]
    );
    assert_eq!(after(&engine), (1, 0, 1, false));
    let mut engine = ready();
    destroy(&mut engine, &[false, false]);
    assert_eq!(after(&engine), (1, 1, 0, true));
    // Lethal damage asks the same.
    let mut engine = ready();
    let bear = on_board(&engine, BEAR);
    engine.state.object_mut(bear).unwrap().damage = 3;
    engine
        .apply(me(), PlayerAction::PassPriority)
        .expect("priority is mine");
    assert_eq!(answer_all(&mut engine, &[true]), [Some(SURGEON)]);
    assert_eq!(after(&engine), (0, 1, 1, false));
}

/// Targets of one spell are destroyed at once (CR 608.2f): the creature is
/// saved by its Aura, in whichever order the two were chosen.
#[test]
fn targets_destroyed_at_once_still_save_each_other() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        for aura_first in [true, false] {
            let mut engine = board(revision, &[TOOL, BEAR], &[]);
            let (tool, bear) = (on_board(&engine, TOOL), on_board(&engine, BEAR));
            enchant(&mut engine, bear);
            let mut objects = vec![on_board(&engine, UMBRA), bear];
            if !aura_first {
                objects.reverse();
            }
            activate(&mut engine, me(), tool, DESTROY_UP_TO_THREE);
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects,
                        players: vec![],
                    },
                )
                .expect("two of up to three");
            settle(&mut engine, me());
            assert_eq!(
                (left(&engine, UMBRA), left(&engine, BEAR)),
                (0, usize::from(revision >= 6 || !aura_first)),
                "revision {revision}, Aura first: {aura_first}"
            );
        }
    }
}

/// "All other permanents with the same name" go at once as well: the Goat's
/// Aura is named like it and stands before it.
#[test]
fn others_with_the_same_name_are_destroyed_at_once() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut engine = holding(revision, &[TOOL, GOAT], &[], &[GOATSKIN, GOAT]);
        let tool = on_board(&engine, TOOL);
        let named = on_board(&engine, GOAT);
        cast(&mut engine, GOATSKIN);
        at(&mut engine, named);
        settle(&mut engine, me());
        cast(&mut engine, GOAT);
        settle(&mut engine, me());
        let other = *objects(&engine, ZoneLocation::Battlefield, GOAT)
            .iter()
            .find(|goat| **goat != named)
            .expect("two Goats");
        let skin = on_board(&engine, GOATSKIN);
        engine.state.object_mut(skin).unwrap().attached_to = Some(other);
        engine.state.invalidate_projections();
        activate(&mut engine, me(), tool, DESTROY_NAMESAKES);
        at(&mut engine, named);
        settle(&mut engine, me());
        assert_eq!(
            (left(&engine, GOATSKIN), left(&engine, GOAT)),
            (0, 1 + usize::from(revision >= 6)),
            "revision {revision}"
        );
    }
}

/// The last one left is no choice: something must apply.
#[test]
fn the_only_replacement_left_applies_unasked() {
    let now = baylee_core::preset::RULES_REVISION;
    let mut engine = board(now, &[SURGEON, EMERGENCE, TOOL, BEAR], &[]);
    assert_eq!(destroy(&mut engine, &[false]), [Some(SURGEON)]);
    assert_eq!((left(&engine, EMERGENCE), left(&engine, BEAR)), (0, 1));
    let mut engine = board(now, &[SURGEON, TOOL, BEAR], &[]);
    assert_eq!(destroy(&mut engine, &[]), []);
    assert_eq!(left(&engine, BEAR), 1);
}

/// Umbra armor and regeneration; and of two Auras, which one is destroyed.
#[test]
fn umbra_armor_is_chosen_too() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let asked = revision >= 6;
        let mut engine = board(revision, &[TOOL, BEAR], &[]);
        let bear = on_board(&engine, BEAR);
        enchant(&mut engine, bear);
        engine.state.object_mut(bear).unwrap().regeneration_shields = 1;
        let named = destroy(&mut engine, if asked { &[true] } else { &[] });
        assert_eq!(named, if asked { vec![Some(UMBRA)] } else { vec![] });
        let shields = engine.state().object(bear).unwrap().regeneration_shields;
        assert_eq!(
            (left(&engine, UMBRA), shields),
            if asked { (0, 1) } else { (1, 0) }
        );

        let mut engine = board(revision, &[TOOL, BEAR], &[]);
        let bear = on_board(&engine, BEAR);
        enchant(&mut engine, bear);
        let first = on_board(&engine, UMBRA);
        enchant(&mut engine, bear);
        destroy(&mut engine, if asked { &[false] } else { &[] });
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, UMBRA) == [first],
            asked
        );
        assert_eq!(left(&engine, BEAR), 1);
    }
}

/// Umbra armor and the next destruction that only clears the damage: the
/// player is asked though nothing else at the table changes what happens to
/// a permanent.
#[test]
fn clearing_the_damage_is_the_other_choice() {
    for armor in [true, false] {
        let mut engine = board(baylee_core::preset::RULES_REVISION, &[TOOL, BEAR], &[]);
        let bear = on_board(&engine, BEAR);
        enchant(&mut engine, bear);
        let tool = on_board(&engine, TOOL);
        activate(&mut engine, me(), tool, CLEAR_ITS_DAMAGE);
        at(&mut engine, bear);
        settle(&mut engine, me());
        assert_eq!(destroy(&mut engine, &[armor]), [Some(UMBRA)]);
        assert_eq!(left(&engine, UMBRA), usize::from(!armor));
        // The other one is still there for the next time.
        destroy(&mut engine, &[]);
        assert_eq!((left(&engine, UMBRA), left(&engine, BEAR)), (0, 1));
    }
}

/// Umbra armor, a shield counter and regeneration: what is declined is not
/// offered again, and the last of the three applies.
#[test]
fn a_declined_replacement_is_not_offered_again() {
    let asked = |revision, answers: usize| {
        let mut engine = board(revision, &[TOOL, BEAR], &[]);
        let bear = on_board(&engine, BEAR);
        enchant(&mut engine, bear);
        let object = engine.state.object_mut(bear).unwrap();
        object.regeneration_shields = 1;
        object.counters.add(CounterKind::Shield, 1);
        let tool = on_board(&engine, TOOL);
        activate(&mut engine, me(), tool, DESTROY);
        at(&mut engine, bear);
        for _ in 0..answers {
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::YesNo { .. })
            });
            engine.apply(me(), PlayerAction::YesNo(false)).unwrap();
        }
        settle(&mut engine, me());
        let object = engine.state().object(bear).unwrap();
        (
            left(&engine, UMBRA),
            object.counters.get(CounterKind::Shield),
            object.regeneration_shields,
        )
    };
    assert_eq!(asked(baylee_core::preset::RULES_REVISION, 2), (1, 1, 0));
}
