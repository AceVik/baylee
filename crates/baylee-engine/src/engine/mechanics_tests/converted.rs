//! "More Than Meets the Eye": a card cast with its back face up for a cost of
//! its own (CR 702.162a, 712.8a), and living metal (CR 702.161a).

use super::*;
use baylee_cards_dsl::{
    Condition, Filter, Modifier, PlayCostMode, PlayCount, PlaySource, PlayerRel, ZoneRef,
    static_ability,
};
use baylee_core::mana::ManaColor;

const ROBOT: u32 = 99_810;
const TOOL: u32 = 99_811;

/// "During your turn, this permanent is an artifact creature."
static LIVING_METAL: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::AddType(TypeSet::ARTIFACT.union(TypeSet::CREATURE)),
    condition = Some(Condition::YourTurn)
)];
/// "You may cast a spell from your hand without paying its mana cost."
static FREE_CAST: &[AbilityDef] = &[free(
    &[Effect::Play {
        source: PlaySource::Zone {
            zone: ZoneRef::Hand,
            owner: PlayerRel::You,
        },
        filter: &Filter::Any,
        controller: PlayerRel::You,
        count: PlayCount::UpTo(1),
        cost: PlayCostMode::WithoutPayingManaCost,
        cast_only: true,
        copy: false,
        exile_instead_of_graveyard: false,
        optional: true,
    }],
    None,
)];

/// A robot for {9} whose card may be cast as a vehicle for {2}, and so much
/// mana.
fn board(mana: u32) -> Bench {
    let robot: &'static CardDef = Box::leak(Box::new(CardDef {
        faces: Box::leak(Box::new([
            creature_face("Robot", "{9}", 1, 1),
            FaceDef {
                castable_from_hand: false,
                converted: true,
                abilities: LIVING_METAL,
                types: TypeSet::ARTIFACT,
                ..creature_face("Vehicle", "{2}", 4, 3)
            },
        ])),
        ..*card(
            ROBOT,
            creature_face("Robot", "{9}", 1, 1),
            KeywordSet::EMPTY,
            &[],
        )
    }));
    let tool = card(
        TOOL,
        face("Tool", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        FREE_CAST,
    );
    let mut engine = bench_now(
        810,
        vec![robot, tool],
        [Seat::with(&[TOOL]).holding(&[ROBOT]), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    engine.state.players[0]
        .mana_pool
        .add(ManaColor::Colorless, mana);
    engine.refresh_offer();
    engine
}

fn castable(engine: &Bench) -> bool {
    let card = the(engine, ZoneLocation::Hand(me()), ROBOT);
    matches!(engine.pending(), Pending::Priority { legal, .. } if legal.castable.contains(&card))
}

/// The face, the mana value and whether it is a creature.
fn on_board(engine: &Bench) -> (usize, u32, bool) {
    let robot = the(engine, ZoneLocation::Battlefield, ROBOT);
    let object = engine.state().object(robot).unwrap();
    let is = object.characteristics();
    (
        usize::from(object.face_index),
        is.mana_value(),
        is.types.contains(TypeSet::CREATURE),
    )
}

#[test]
fn a_card_is_cast_converted_for_its_own_cost() {
    assert!(!castable(&board(1)));
    let mut engine = board(2);
    assert!(castable(&engine), "two mana pay for the vehicle");
    let card = the(&engine, ZoneLocation::Hand(me()), ROBOT);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("cast converted");
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        assert_eq!(options.len(), 1, "{options:?}");
        engine.apply(me(), PlayerAction::ChooseMode(0)).unwrap();
    }
    settle(&mut engine, me());
    // The back face, with the front's mana value, a creature on my turn.
    assert_eq!(on_board(&engine), (1, 9, true));
    walk_until(&mut engine, |e| holds_priority_in(e, them(), Step::Main));
    assert_eq!(on_board(&engine), (1, 9, false));
}

/// Either side for its own cost, where both can be paid.
#[test]
fn both_sides_are_offered() {
    let mut engine = board(9);
    let card = the(&engine, ZoneLocation::Hand(me()), ROBOT);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("cast");
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("which side, not {:?}", engine.pending());
    };
    let prices: Vec<_> = options.iter().map(|option| option.cost.cmc()).collect();
    assert_eq!(prices, [9, 2]);
}

/// Nothing is paid for a free spell, so no other cost either (CR 118.9a).
#[test]
fn a_free_spell_is_not_cast_converted() {
    let mut engine = board(0);
    let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
    let card = the(&engine, ZoneLocation::Hand(me()), ROBOT);
    activate(&mut engine, me(), tool, 0);
    walk_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![card],
            },
        )
        .expect("cast it for free");
    assert!(
        !matches!(engine.pending(), Pending::ChooseCastMode { .. }),
        "asked {:?}",
        engine.pending()
    );
    settle(&mut engine, me());
    assert_eq!(on_board(&engine), (0, 9, true));
}
