//! `Filter::InZone(ZoneRef::Hand)`: "a card in a hand" (CR 402.1).
//!
//! The pool prints it once, inside Drannith Magistrate's "your opponents
//! can't cast spells from anywhere other than their hands" — a `Not` around
//! it, so a matcher that answered the hand wrong would lock the one zone the
//! card leaves open and open every zone it locks. Both halves are played
//! here: the filter asked directly of an object in each zone, and the lock
//! asked through the offer, where a player meets it.

use super::*;
use crate::effects::{ContinuousEffect, EffectFilter};
use crate::zone::ZonePosition;
use baylee_cards_dsl::{Duration, Filter, Layer, Modifier, ZoneRef};
use baylee_core::ids::EffectId;

const MAGISTRATE: u32 = 7200;
const SPARK: u32 = 7201;

static IN_A_HAND: Filter = Filter::InZone(ZoneRef::Hand);
static NOT_FROM_A_HAND: Filter = Filter::Not(&IN_A_HAND);

static MAGISTRATE_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::static_ability!(
    Filter::Any,
    Modifier::OpponentsCantCast(&NOT_FROM_A_HAND)
)];

static GAIN_ONE: &[Effect] = &[Effect::gain_life(1)];
static SPARK_ABILITIES: &[AbilityDef] = &[AbilityDef::Spell {
    effects: GAIN_ONE,
    targets: None,
    second_targets: None,
    third_targets: None,
    condition: None,
}];

fn cards() -> Vec<&'static CardDef> {
    vec![
        super::super::synthetic::land(MAGISTRATE, "Magistrate", MAGISTRATE_ABILITIES),
        card(
            SPARK,
            face("Spark", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            SPARK_ABILITIES,
        ),
    ]
}

/// Moves `card` into its owner's graveyard, behind the engine's back.
fn bury(engine: &mut Bench, card: ObjectId) {
    let owner = engine.state().object(card).expect("the card").owner;
    engine
        .dev_state_mut(owner)
        .expect("the harness may set boards up")
        .move_object(
            card,
            ZoneLocation::Graveyard(owner),
            ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("the harness moves a card");
}

/// Gives `card` flashback until end of turn, the shape `Effect::GrantFlashback`
/// registers, so a graveyard is a second zone the card can be cast from.
fn flash_back(engine: &mut Bench, card: ObjectId) {
    let owner = engine.state().object(card).expect("the card").owner;
    let state = engine
        .dev_state_mut(owner)
        .expect("the harness may set boards up");
    let timestamp = state.next_timestamp();
    let filter = EffectFilter::object(state, card);
    state.effects.register(ContinuousEffect {
        id: EffectId::new(0),
        source: None,
        controller: owner,
        origin: crate::effects::EffectOrigin::Resolution,
        layer: Layer::Text,
        timestamp,
        duration: Duration::UntilEndOfTurn,
        filter,
        modifier: Modifier::GrantsFlashback,
    });
}

/// The filter asked of one object in each zone a card can be in, the hand
/// the only one it may answer yes for.
#[test]
fn a_hand_filter_matches_a_card_in_a_hand_and_nowhere_else() {
    let mut engine = bench(
        7200,
        cards(),
        [
            Seat::with(&[MAGISTRATE]).holding(&[SPARK, SPARK]),
            Seat::default(),
        ],
    );
    let [held, buried] = objects(&engine, ZoneLocation::Hand(me()), SPARK)[..] else {
        panic!("two Sparks in hand")
    };
    bury(&mut engine, buried);
    let exiled = engine.state().zones.list(ZoneLocation::Library(me()))[0];
    engine
        .dev_state_mut(me())
        .expect("the harness may set boards up")
        .move_object(
            exiled,
            ZoneLocation::Exile(me()),
            ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("the harness moves a card");
    let in_library = *engine
        .state()
        .zones
        .list(ZoneLocation::Library(me()))
        .last()
        .expect("a library");
    let on_battlefield = the(&engine, ZoneLocation::Battlefield, MAGISTRATE);

    let state = engine.state();
    let asks = |id: ObjectId| {
        let obj = state.object(id).expect("the object");
        crate::eval::matches(&IN_A_HAND, state, obj, me(), id)
    };
    assert!(asks(held), "a card in its owner's hand is in a hand");
    for (id, zone) in [
        (buried, "graveyard"),
        (in_library, "library"),
        (exiled, "exile"),
        (on_battlefield, "battlefield"),
    ] {
        assert!(!asks(id), "a card in the {zone} is not in a hand");
    }
}

/// Drannith Magistrate's lock: the opponent may cast the card in their hand
/// and not the same card from their graveyard, though it has flashback.
///
/// The control board without the lock is what makes the refusal mean
/// something: there the graveyard copy *is* offered, so its absence under
/// the lock is the filter's answer and not a grant that never applied.
#[test]
fn a_lock_on_every_zone_but_the_hand_leaves_the_hand_open() {
    for locked in [true, false] {
        let board: &[u32] = if locked { &[MAGISTRATE] } else { &[] };
        let mut engine = bench(
            7201,
            cards(),
            [Seat::with(board), Seat::default().holding(&[SPARK, SPARK])],
        );
        let [held, buried] = objects(&engine, ZoneLocation::Hand(them()), SPARK)[..] else {
            panic!("two Sparks in hand")
        };
        bury(&mut engine, buried);
        flash_back(&mut engine, buried);
        to_main(&mut engine, me());
        engine.apply(me(), PlayerAction::PassPriority).unwrap();

        let (player, legal) = offer(&engine);
        assert_eq!(player, them(), "the opponent holds priority on my turn");
        assert!(
            legal.castable.contains(&held),
            "the hand is open, locked or not: {:?}",
            legal.castable
        );
        assert_eq!(
            legal.castable.contains(&buried),
            !locked,
            "the graveyard is locked exactly while the Magistrate is out \
             (locked: {locked}): {:?}",
            legal.castable
        );
    }
}

/// A characteristic-changing return is tied to the exact graveyard object,
/// and a return that cannot happen leaves nothing behind.
mod modified_returns {
    use super::*;
    use baylee_cards_dsl::{TargetSpec, Trigger};

    const RETURNER: u32 = 7202;
    const RETURNED: u32 = 7203;
    const LOCK: u32 = 7204;

    static NOT_THIS: Filter = Filter::Not(&Filter::This);
    static MODIFIERS: &[Modifier] = &[Modifier::AddKeyword(KeywordSet::FLYING)];
    static RETURN_EFFECTS: &[Effect] = &[Effect::GraveyardToBattlefieldModified {
        target: TargetSpec::EventObject,
        owner_control: false,
        tapped: true,
        counters: None,
        modifiers: MODIFIERS,
    }];
    static RETURN_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::triggered!(
        Trigger::Dies(&NOT_THIS),
        RETURN_EFFECTS
    )];
    static LOCK_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::static_ability!(
        Filter::This,
        Modifier::CantEnterBattlefield(&Filter::CREATURE)
    )];

    fn fixture(locked: bool) -> (Bench, ObjectId) {
        let battlefield = if locked {
            vec![RETURNER, LOCK]
        } else {
            vec![RETURNER]
        };
        let mut engine = bench(
            7202,
            vec![
                card(
                    RETURNER,
                    face("Returner", "{0}", TypeSet::ARTIFACT),
                    KeywordSet::EMPTY,
                    RETURN_ABILITIES,
                ),
                card(
                    RETURNED,
                    creature_face("Returned", "{0}", 1, 1),
                    KeywordSet::EMPTY,
                    &[],
                ),
                card(
                    LOCK,
                    face("Lock", "{0}", TypeSet::ARTIFACT),
                    KeywordSet::EMPTY,
                    LOCK_ABILITIES,
                ),
            ],
            [Seat::with(&battlefield), Seat::with(&[RETURNED])],
        );
        to_main(&mut engine, me());
        let returned = the(&engine, ZoneLocation::Battlefield, RETURNED);
        crate::sba::destroy(
            engine
                .dev_state_mut(me())
                .expect("the harness may set a death up"),
            returned,
        );
        walk_until(&mut engine, |e| !e.state().zones.stack_is_empty());
        (engine, returned)
    }

    #[test]
    fn a_modified_return_enters_tapped_and_applies_only_to_its_new_version() {
        let (mut engine, returned) = fixture(false);
        let graveyard_version = engine.state().object(returned).unwrap().version;
        settle(&mut engine, me());

        let object = engine.state().object(returned).unwrap();
        assert_eq!(object.zone, crate::zone::Zone::Battlefield);
        assert_eq!((object.owner, object.controller), (them(), me()));
        assert!(object.status.contains(crate::object::Status::TAPPED));
        assert!(object.version > graveyard_version);
        assert!(
            object
                .characteristics()
                .keywords
                .contains(KeywordSet::FLYING)
        );
        let modifiers: Vec<_> = engine
            .state()
            .effects
            .iter()
            .filter(
                |effect| matches!(effect.filter, EffectFilter::ObjectIs(id, _) if id == returned),
            )
            .collect();
        assert_eq!(modifiers.len(), 1);
        assert!(matches!(
            modifiers[0].filter,
            EffectFilter::ObjectIs(id, version) if id == returned && version == object.version
        ));
    }

    #[test]
    fn a_modified_return_prevented_from_entering_cleans_up_everything() {
        let (mut engine, returned) = fixture(true);
        let graveyard_version = engine.state().object(returned).unwrap().version;
        settle(&mut engine, me());

        let object = engine.state().object(returned).unwrap();
        assert_eq!(object.zone, crate::zone::Zone::Graveyard);
        assert_eq!(object.version, graveyard_version);
        assert_eq!(
            (object.controller, object.base_controller),
            (them(), them())
        );
        assert_eq!(object.kind, ObjectKind::Card);
        assert!(!object.status.contains(crate::object::Status::TAPPED));
        assert!(
            !object
                .characteristics()
                .keywords
                .contains(KeywordSet::FLYING)
        );
        assert!(!engine.state().effects.iter().any(|effect| {
            matches!(effect.filter, EffectFilter::ObjectIs(id, _) if id == returned)
        }));
    }

    #[test]
    fn a_modified_return_does_not_retarget_a_later_graveyard_incarnation() {
        let (mut engine, returned) = fixture(false);
        let dead_version = engine.state().object(returned).unwrap().version;
        let state = engine
            .dev_state_mut(me())
            .expect("the harness moves the card");
        state
            .move_object(
                returned,
                ZoneLocation::Exile(them()),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        state
            .move_object(
                returned,
                ZoneLocation::Graveyard(them()),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        settle(&mut engine, me());

        let object = engine.state().object(returned).unwrap();
        assert_eq!(object.zone, crate::zone::Zone::Graveyard);
        assert!(object.version > dead_version);
        assert!(!object.status.contains(crate::object::Status::TAPPED));
        assert!(!engine.state().effects.iter().any(|effect| {
            matches!(effect.filter, EffectFilter::ObjectIs(id, _) if id == returned)
        }));
    }
}

mod assimilate_from_exile {
    use super::*;
    use crate::choice::PlayerAction;
    use baylee_cards_dsl::{
        Amount, AmountCmp, ChooseMove, ChooseZone, Condition, CounterKind, TargetReq, TargetSpec,
        Trigger,
    };
    use baylee_core::generated::subtypes;

    const VESSEL: u32 = 7205;
    const RECRUIT: u32 = 7206;
    const BYSTANDER: u32 = 7207;

    static ASSIMILATE_CHOSEN: &[Effect] = &[Effect::Assimilate {
        target: TargetSpec::EventObject,
    }];
    static CHOOSE_LINKED_EXILE: &[Effect] = &[Effect::ChooseCardEx {
        chooser: baylee_cards_dsl::PlayerRel::You,
        zone: ChooseZone::LinkedExile,
        filter: &Filter::CREATURE,
        min: 1,
        max: Amount::Fixed(1),
        reveal_chosen: false,
        movement: ChooseMove::None,
        not_chosen_movement: ChooseMove::None,
        then: ASSIMILATE_CHOSEN,
        for_unchosen: &[],
    }];
    static EXILE_TARGET: &[Effect] = &[Effect::ExileLinked {
        target: TargetSpec::Object(&Filter::CREATURE),
        until: None,
    }];
    static EXILE_IF_NONE_ASSIMILATED: &[Effect] = &[Effect::IfCondition {
        condition: Condition::AmountCompare {
            left: &Amount::RememberedCount,
            op: AmountCmp::Equal,
            right: &Amount::Fixed(0),
        },
        then: EXILE_TARGET,
        otherwise: &[],
    }];
    static VESSEL_EFFECTS: &[Effect] = &[Effect::CaptureAffected {
        first: CHOOSE_LINKED_EXILE,
        then: EXILE_IF_NONE_ASSIMILATED,
    }];
    static VESSEL_ABILITIES: &[AbilityDef] = &[
        baylee_cards_dsl::triggered!(
            Trigger::ETB,
            VESSEL_EFFECTS,
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        baylee_cards_dsl::triggered!(
            Trigger::Attacks(&Filter::This),
            VESSEL_EFFECTS,
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE)))
        ),
    ];

    fn assimilation_cards() -> Vec<&'static baylee_cards_dsl::CardDef> {
        let mut recruit_face = creature_face("Human Recruit", "{0}", 2, 2);
        recruit_face.subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER];
        let mut vessel_face = creature_face("Assimilation Vessel", "{0}", 4, 4);
        vessel_face.types = TypeSet::ARTIFACT.union(TypeSet::CREATURE);
        vec![
            card(VESSEL, vessel_face, KeywordSet::HASTE, VESSEL_ABILITIES),
            card(RECRUIT, recruit_face, KeywordSet::EMPTY, &[]),
            card(
                BYSTANDER,
                creature_face("Bystander", "{0}", 1, 3),
                KeywordSet::EMPTY,
                &[],
            ),
        ]
    }

    #[test]
    fn assimilate_returns_linked_exile_creature_as_borg_artifact_creature_with_counter() {
        let mut engine = bench(
            7205,
            assimilation_cards(),
            [
                Seat::with(&[]).holding(&[VESSEL]),
                Seat::with(&[RECRUIT, BYSTANDER]),
            ],
        );
        to_main(&mut engine, me());
        let recruit = the(&engine, ZoneLocation::Battlefield, RECRUIT);
        let bystander = the(&engine, ZoneLocation::Battlefield, BYSTANDER);
        let hand_vessel = the(&engine, ZoneLocation::Hand(me()), VESSEL);

        // Cast Vessel: ETB trigger finds no linked exile card, so it exiles Recruit linked to Vessel.
        engine
            .apply(me(), PlayerAction::CastSpell { card: hand_vessel })
            .unwrap();
        // Choose Recruit as the ETB trigger's target before settling.
        walk_until(&mut engine, |e| {
            matches!(e.pending(), crate::choice::Pending::ChooseTargets { .. })
        });
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![recruit],
                    players: vec![],
                },
            )
            .unwrap();
        settle(&mut engine, me());
        assert_eq!(
            engine.state().object(recruit).unwrap().zone,
            crate::zone::Zone::Exile
        );
        assert_eq!(
            engine.state().object(bystander).unwrap().zone,
            crate::zone::Zone::Battlefield
        );

        // Attack with Vessel: attack trigger assimilates Recruit from linked exile and leaves Bystander on board.
        let vessel = the(&engine, ZoneLocation::Battlefield, VESSEL);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), crate::choice::Pending::ChooseAttackers { .. })
        });
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![(vessel, baylee_core::ids::Defender::Player(them()))],
                },
            )
            .unwrap();
        // Target Bystander on the stack; because Recruit IS assimilated, "If you can't" must not exile Bystander.
        walk_until(&mut engine, |e| {
            matches!(
                e.pending(),
                crate::choice::Pending::ChooseTargets { .. }
                    | crate::choice::Pending::ChooseCards { .. }
                    | crate::choice::Pending::ChooseBlockers { .. }
            )
        });
        while !matches!(
            engine.pending(),
            crate::choice::Pending::ChooseBlockers { .. }
        ) {
            let (who, act) = match engine.pending().clone() {
                crate::choice::Pending::ChooseTargets { player, .. } => (
                    player,
                    PlayerAction::ChooseTargets {
                        objects: vec![bystander],
                        players: vec![],
                    },
                ),
                crate::choice::Pending::ChooseCards {
                    player, options, ..
                } => (
                    player,
                    PlayerAction::ChooseObjects {
                        objects: vec![options[0]],
                    },
                ),
                crate::choice::Pending::Priority { player, .. } => {
                    engine.apply(player, PlayerAction::PassPriority).unwrap();
                    continue;
                }
                other => panic!("unexpected pending during attack trigger: {other:?}"),
            };
            engine.apply(who, act).unwrap();
        }

        let obj = engine.state().object(recruit).unwrap();
        assert_eq!(obj.zone, crate::zone::Zone::Battlefield);
        assert_eq!(obj.controller, me());
        assert_eq!(obj.counters.get(CounterKind::P1P1), 1);
        let ch = obj.characteristics();
        assert_eq!((ch.power, ch.toughness), (Some(3), Some(3)));
        assert!(ch.types.contains(TypeSet::ARTIFACT));
        assert!(ch.types.contains(TypeSet::CREATURE));
        assert!(ch.subtypes.contains(subtypes::creature::BORG));
        assert!(!ch.subtypes.contains(subtypes::creature::HUMAN));
        assert!(!ch.subtypes.contains(subtypes::creature::SOLDIER));
        assert_eq!(
            engine.state().object(bystander).unwrap().zone,
            crate::zone::Zone::Battlefield,
            "successful assimilation prevents the 'If you can't' exile fallback"
        );
    }
}
