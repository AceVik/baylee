//! Costs that ask nothing: mill, unattach an Equipment, let the others gain
//! life.

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{
    AltCondition, AlternativeCost, Amount, CostDeed, CostPart, Filter, Modifier, PlayerRel,
};

const MILLER: u32 = 99_790;
const BOLA: u32 = 99_791;
const BEAR: u32 = 99_792;
const GROWTH: u32 = 99_793;
const SILENCE: u32 = 99_794;

static GAIN_TWO: &[Effect] = &[Effect::GainLife {
    amount: Amount::Fixed(2),
}];

const fn costs(parts: &'static [CostPart]) -> AbilityDef {
    paid(
        Cost {
            mana: ManaCost::ZERO,
            parts,
        },
        GAIN_TWO,
        None,
    )
}

/// "Mill four cards: You gain 2 life."
static MILLERS: &[AbilityDef] = &[costs(&[CostPart::Do(CostDeed::Mill(4))])];

/// "Equipped creature has '{T}, Unattach this Equipment: You gain 2 life.'"
/// and "Unattach this Equipment: You gain 2 life."
static THROW: AbilityDef = costs(&[CostPart::TapSelf, CostPart::Do(CostDeed::UnattachGrantor)]);
static BOLAS: &[AbilityDef] = &[
    baylee_cards_dsl::static_ability!(
        Filter::AttachedToBySource,
        Modifier::GrantActivatedDefinition(&THROW)
    ),
    costs(&[CostPart::Do(CostDeed::UnattachSelf)]),
];

/// "You may have each other player gain 5 life rather than pay this spell's
/// mana cost."
static MENDING: &[AlternativeCost] = &[AlternativeCost {
    cost: Cost {
        mana: ManaCost::ZERO,
        parts: &[CostPart::Do(CostDeed::OthersGainLife(5))],
    },
    condition: AltCondition::Always,
}];
static SPELL: &[AbilityDef] = &[baylee_cards_dsl::spell!(GAIN_TWO)];
static NO_LIFE: &[AbilityDef] = &[baylee_cards_dsl::static_ability!(
    Filter::Any,
    Modifier::PlayersCantGainLife(PlayerRel::EachOpponent)
)];

fn table(mine: &[u32], theirs: &[u32], library: usize) -> Bench {
    let mut engine = bench_at(
        baylee_core::preset::RULES_REVISION,
        810,
        vec![
            card(
                MILLER,
                face("Miller", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                MILLERS,
            ),
            card(
                BOLA,
                FaceDef {
                    subtypes: &[baylee_core::generated::subtypes::artifact::EQUIPMENT],
                    ..face("Bola", "{0}", TypeSet::ARTIFACT)
                },
                KeywordSet::EMPTY,
                BOLAS,
            ),
            card(
                BEAR,
                creature_face("Bear", "{2}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                GROWTH,
                FaceDef {
                    alternative_costs: MENDING,
                    ..face("Growth", "{9}", TypeSet::SORCERY)
                },
                KeywordSet::EMPTY,
                SPELL,
            ),
            card(
                SILENCE,
                face("Silence", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                NO_LIFE,
            ),
        ],
        [
            Seat::with(mine).holding(&[GROWTH]),
            Seat::with(theirs).holding(&[]),
        ],
    );
    to_main(&mut engine, me());
    let spare = engine
        .state()
        .zones
        .list(ZoneLocation::Library(me()))
        .iter()
        .copied()
        .skip(library)
        .collect::<Vec<_>>();
    for card in spare {
        engine
            .state
            .move_object(
                card,
                ZoneLocation::Exile(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("the card moves");
    }
    engine.refresh_offer();
    engine
}

fn offers(engine: &Bench, source: ObjectId, ability: u32) -> bool {
    offer(engine).1.abilities.contains(&(source, ability))
}

/// The four top cards go to the graveyard as the cost is paid, and three
/// cards do not pay it (CR 701.17b).
#[test]
fn milling_pays_only_with_enough_cards() {
    let mut engine = table(&[MILLER], &[], 5);
    let miller = the(&engine, ZoneLocation::Battlefield, MILLER);
    let library = engine
        .state()
        .zones
        .list(ZoneLocation::Library(me()))
        .clone();
    activate(&mut engine, me(), miller, 0);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(me())),
        &library[..1]
    );
    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(me()))
            .len(),
        4
    );
    assert_eq!(life(&engine, me()), 20, "the cost is paid first");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 22);
    assert!(!offers(&engine, miller, 0));
}

fn wearing(engine: &mut Bench) -> (ObjectId, ObjectId) {
    let bola = the(engine, ZoneLocation::Battlefield, BOLA);
    let bear = the(engine, ZoneLocation::Battlefield, BEAR);
    let object = engine.state.object_mut(bola).expect("the Bola");
    object.attached_to = Some(bear);
    engine.state.invalidate_projections();
    engine.refresh_offer();
    (bola, bear)
}

/// Unattaching pays once, whoever's ability it is: the Bola stays on the
/// battlefield, and what is attached to nothing cannot be unattached.
#[test]
fn an_equipment_is_unattached_to_pay() {
    for granted in [true, false] {
        let mut engine = table(&[BOLA, BEAR], &[], 5);
        let bola = the(&engine, ZoneLocation::Battlefield, BOLA);
        assert!(!offers(&engine, bola, 1), "it is attached to nothing");
        let (bola, bear) = wearing(&mut engine);
        let (source, ability) = if granted {
            offer(&engine)
                .1
                .abilities
                .iter()
                .copied()
                .find(|(source, _)| *source == bear)
                .expect("the Bear has the ability")
        } else {
            (bola, 1)
        };
        activate(&mut engine, me(), source, ability);
        let object = engine.state().object(bola).expect("the Bola");
        assert_eq!(object.zone, crate::zone::Zone::Battlefield);
        assert!(!object.is_attached());
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 22);
        assert!(!offers(&engine, bola, 1));
        assert!(
            offer(&engine)
                .1
                .abilities
                .iter()
                .all(|(source, _)| *source != bear)
        );
    }
}

/// Each other player gains the life; one who can't gain life makes the cost
/// one that can't be paid (CR 119.7).
#[test]
fn the_others_gain_life_to_pay() {
    let mut engine = table(&[], &[], 5);
    let growth = the(&engine, ZoneLocation::Hand(me()), GROWTH);
    engine
        .apply(me(), PlayerAction::CastSpell { card: growth })
        .expect("nine mana are not there, the other way is");
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let way = options
            .iter()
            .position(|option| matches!(option.kind, CastModeKind::Alternative(_)))
            .expect("the other way");
        engine
            .apply(me(), PlayerAction::ChooseMode(way))
            .expect("a way that was offered");
    }
    assert_eq!(life(&engine, them()), 25, "paid as it is cast");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 22);

    let mut stopped = table(&[SILENCE], &[], 5);
    let growth = the(&stopped, ZoneLocation::Hand(me()), GROWTH);
    assert!(
        stopped
            .apply(me(), PlayerAction::CastSpell { card: growth })
            .is_err()
    );
}
