//! Aura host choices precede simultaneous graveyard returns (CR 303.4f–g).

use super::*;
use crate::choice::ChoicePrompt;
use crate::event::{Cause, GameEvent};
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{Filter, Modifier, TargetSpec, spell, static_ability};
use baylee_core::generated::subtypes::enchantment::AURA;

const RETURNER: u32 = 98_350;
const AURA_CARD: u32 = 98_351;
const COENTRANT: u32 = 98_352;
const EXISTING: u32 = 98_353;
const PROTECTED: u32 = 98_354;

static RETURN_ALL: &[AbilityDef] = &[free(
    &[Effect::YourGraveyardToBattlefield {
        filter: &Filter::ENCHANTMENT,
        tapped: false,
    }],
    None,
)];
static RETURN_IN_ORDER: &[AbilityDef] = &[free(
    &[
        Effect::YourGraveyardToBattlefield {
            filter: &Filter::And(&[Filter::ENCHANTMENT, Filter::CREATURE]),
            tapped: false,
        },
        Effect::YourGraveyardToBattlefield {
            filter: &Filter::HasSubtype(AURA),
            tapped: false,
        },
    ],
    None,
)];
static ATTACH: &[AbilityDef] = &[spell!(
    &[Effect::AttachSelf {
        target: TargetSpec::Object(&Filter::CREATURE),
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];
static STOP_NEW_ENCHANTMENTS: &[AbilityDef] = &[static_ability!(
    Filter::CREATURE,
    Modifier::CantBecomeEnchanted
)];
static PROTECTION: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::ProtectionFrom(&Filter::ENCHANTMENT)
)];

fn setup(
    return_abilities: &'static [AbilityDef],
    coentrant_abilities: &'static [AbilityDef],
    hosts: &[u32],
) -> (Bench, ObjectId, ObjectId) {
    let cards = vec![
        card(
            RETURNER,
            face("Recall Engine", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            return_abilities,
        ),
        card(
            AURA_CARD,
            FaceDef {
                subtypes: &[AURA],
                ..face("Silken Vestment", "{W}", TypeSet::ENCHANTMENT)
            },
            KeywordSet::EMPTY,
            ATTACH,
        ),
        card(
            COENTRANT,
            FaceDef {
                types: TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
                ..creature_face("Returning Weaver", "{2}", 2, 2)
            },
            KeywordSet::EMPTY,
            coentrant_abilities,
        ),
        card(
            EXISTING,
            creature_face("Elusive Stalker", "{2}", 2, 2),
            KeywordSet::HEXPROOF,
            &[],
        ),
        card(
            PROTECTED,
            creature_face("Ward Keeper", "{2}", 2, 2),
            KeywordSet::EMPTY,
            PROTECTION,
        ),
    ];
    let mut engine = bench_now(
        18_350,
        cards,
        [
            Seat::with(&[RETURNER]).holding(&[COENTRANT, AURA_CARD]),
            Seat::with(hosts),
        ],
    );
    to_main(&mut engine, me());
    // Put the creature first in the zone's iteration order.
    let aura = the(&engine, ZoneLocation::Hand(me()), AURA_CARD);
    let coentrant = the(&engine, ZoneLocation::Hand(me()), COENTRANT);
    for id in [coentrant, aura] {
        engine
            .state
            .move_object(
                id,
                ZoneLocation::Graveyard(me()),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    (engine, aura, coentrant)
}

fn resolve_return(engine: &mut Bench) {
    let source = the(engine, ZoneLocation::Battlefield, RETURNER);
    activate(engine, me(), source, 0);
    engine.apply(me(), PlayerAction::PassPriority).unwrap();
    engine.apply(them(), PlayerAction::PassPriority).unwrap();
}

fn choose_only_host(engine: &mut Bench, aura: ObjectId, host: ObjectId) {
    let Pending::ChooseCards {
        player,
        options,
        min: 1,
        max: 1,
        prompt: ChoicePrompt::NewHost { aura: entering },
        ..
    } = engine.pending()
    else {
        panic!("expected an Aura host decision, got {:?}", engine.pending());
    };
    assert_eq!((*player, *entering), (me(), aura));
    assert_eq!(options, &[host]);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![host],
            },
        )
        .unwrap();
    settle(engine, me());
}

#[test]
fn aura_cannot_enchant_a_creature_returning_in_the_same_instruction() {
    let (mut engine, aura, coentrant) = setup(RETURN_ALL, &[], &[]);
    let version = engine.state().object(aura).unwrap().version;
    let since = engine.journal().last_seq();

    resolve_return(&mut engine);
    settle(&mut engine, me());

    assert_eq!(
        engine.state().object(coentrant).unwrap().zone,
        Zone::Battlefield
    );
    let object = engine.state().object(aura).unwrap();
    assert_eq!(
        (object.zone, object.version, object.attached_to),
        (Zone::Graveyard, version, None)
    );
    assert!(!engine.journal().entries().iter().any(|entry| {
        entry.seq > since && matches!(entry.event, GameEvent::ZoneChanged { object, to: Zone::Battlefield, .. } if object == aura)
    }));
}

#[test]
fn aura_chooses_from_the_battlefield_before_the_cohort_enters() {
    let (mut engine, aura, coentrant) =
        setup(RETURN_ALL, STOP_NEW_ENCHANTMENTS, &[EXISTING, PROTECTED]);
    let existing = the(&engine, ZoneLocation::Battlefield, EXISTING);

    resolve_return(&mut engine);
    for id in [aura, coentrant] {
        assert_eq!(engine.state().object(id).unwrap().zone, Zone::Graveyard);
    }
    choose_only_host(&mut engine, aura, existing);

    let aura = engine.state().object(aura).unwrap();
    assert_eq!(
        (aura.zone, aura.attached_to),
        (Zone::Battlefield, Some(existing))
    );
    assert_eq!(
        engine.state().object(coentrant).unwrap().zone,
        Zone::Battlefield
    );
}

#[test]
fn aura_can_enchant_a_creature_returned_by_an_earlier_instruction() {
    let (mut engine, aura, earlier) = setup(RETURN_IN_ORDER, &[], &[]);

    resolve_return(&mut engine);
    assert_eq!(
        engine.state().object(earlier).unwrap().zone,
        Zone::Battlefield
    );
    choose_only_host(&mut engine, aura, earlier);

    assert_eq!(
        engine.state().object(aura).unwrap().attached_to,
        Some(earlier)
    );
}

/// `COMPAT(rules_revision 1)`: below it the cards of one instruction entered
/// one by one, and the Aura could take the creature that entered before it,
/// as every record from before the revision was played.
#[test]
fn below_revision_1_an_aura_may_enchant_a_creature_returning_with_it() {
    let (mut engine, aura, coentrant) = setup(RETURN_ALL, &[], &[]);
    engine.state.rules_revision = 0;

    resolve_return(&mut engine);
    assert_eq!(
        engine.state().object(coentrant).unwrap().zone,
        Zone::Battlefield
    );
    choose_only_host(&mut engine, aura, coentrant);
    let aura = engine.state().object(aura).unwrap();
    assert_eq!(
        (aura.zone, aura.attached_to),
        (Zone::Battlefield, Some(coentrant))
    );
}
