//! "Target land gains … until this card is cast from exile. You may cast this
//! card for as long as it remains exiled.": the ability works from the hand
//! and exiles its own card as a price.

use super::*;
use crate::event::Cause;
use baylee_cards_dsl::{Duration, Filter, Modifier, TargetReq, TargetSpec, ZonePlayGrant, cost};

const GHOST: u32 = 99_800;
const BEAR: u32 = 99_801;

static HAUNT: &[AbilityDef] = &[AbilityDef::Activated {
    cost: cost!(ExileSelf),
    effects: &[
        Effect::ModifyTargets {
            modifier: Modifier::ModifyPT(1, 1),
            duration: Duration::UntilCastFromExile,
        },
        Effect::AddTempModifier {
            target: TargetSpec::ThisObject,
            modifier: Modifier::ZonePlayGrant(ZonePlayGrant::exiled()),
            duration: Duration::Indefinitely,
        },
    ],
    targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    second_targets: None,
    third_targets: None,
    timing: ActivationTiming::InstantSpeed,
    mana_ability: false,
    zone: baylee_cards_dsl::ActivationZone::Hand,
    limit: ActivationLimit::Unlimited,
    x_value: baylee_cards_dsl::ActivationX::Any,
    cost_reduction: None,
}];

fn table(seed: u64) -> (Bench, ObjectId, ObjectId) {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut engine = bench_now(
        seed,
        vec![
            plain(GHOST, face("Ghost", "{0}", TypeSet::ARTIFACT), HAUNT),
            plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        ],
        [Seat::with(&[BEAR]).holding(&[GHOST]), Seat::default()],
    );
    to_main(&mut engine, me());
    let ghost = the(&engine, ZoneLocation::Hand(me()), GHOST);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    (engine, ghost, bear)
}

fn haunt(engine: &mut Bench, ghost: ObjectId, bear: ObjectId) {
    activate(engine, me(), ghost, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .expect("a creature");
    settle(engine, me());
}

fn power(engine: &Bench, bear: ObjectId) -> Option<i16> {
    engine.state().object(bear)?.characteristics().power
}

fn back_to_hand(engine: &mut Bench, ghost: ObjectId) {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(
            ghost,
            ZoneLocation::Hand(me()),
            ZonePosition::Top,
            Cause::DevCommand,
        )
        .expect("the move");
    engine.refresh_offer();
}

/// It lasts over the turn and ends with the cast, not with the resolution.
#[test]
fn it_ends_when_the_card_is_cast_from_exile() {
    let (mut engine, ghost, bear) = table(861);
    haunt(&mut engine, ghost, bear);
    assert_eq!(power(&engine, bear), Some(3));
    let turn = engine.state().turn.number;
    walk_until(&mut engine, |e| e.state().turn.number > turn + 1);
    to_main(&mut engine, me());
    assert_eq!(power(&engine, bear), Some(3));
    engine
        .apply(me(), PlayerAction::CastSpell { card: ghost })
        .expect("the card may be cast from exile");
    assert!(!engine.state().zones.stack_is_empty());
    assert_eq!(power(&engine, bear), Some(2));
}

/// A card that left exile another way is another card from then on (CR
/// 400.7): nothing ends what it gave, not even its next cast from exile.
#[test]
fn it_stays_when_the_card_leaves_exile_uncast() {
    let (mut engine, ghost, bear) = table(862);
    haunt(&mut engine, ghost, bear);
    back_to_hand(&mut engine, ghost);
    haunt(&mut engine, ghost, bear);
    assert_eq!(power(&engine, bear), Some(4));
    engine
        .apply(me(), PlayerAction::CastSpell { card: ghost })
        .expect("the card may be cast from exile");
    settle(&mut engine, me());
    assert_eq!(power(&engine, bear), Some(3));
}

/// Cast from the hand, it ends nothing.
#[test]
fn a_cast_from_the_hand_ends_nothing() {
    let (mut engine, ghost, bear) = table(863);
    haunt(&mut engine, ghost, bear);
    back_to_hand(&mut engine, ghost);
    engine
        .apply(me(), PlayerAction::CastSpell { card: ghost })
        .expect("the card is castable");
    settle(&mut engine, me());
    assert_eq!(power(&engine, bear), Some(3));
}
