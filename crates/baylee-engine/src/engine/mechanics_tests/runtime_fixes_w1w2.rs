//! Focused engine tests for the 5 Wave 1/2 runtime-quarantined engine bugs:
//! 1. `Effect::DealDamageEach` using `matches_in_resolution` (`TargetPlayerOrController`).
//! 2. CR 603.10a look-back for departed trigger-granting continuous effects
//!    (`Modifier::GrantTriggeredDefinition` with `Condition::GraveyardCountAtLeast(7)`).
//! 3. `PlanKind::ChooseColor` invalidating projections before SBAs (`Filter::OfSourceChosenColor` CDA).
//! 4. `Amount::BasicLandTypesAmong` reading `PlayerRel::Chosen` inside `resolve::amount2`.
//! 5. `Effect::reanimate(TargetSpec::EventObject)` under `Trigger::DiesAfterDamageByThis`
//!    following the exact graveyard successor and respecting CR 400.7 when the card moves away.

#![allow(clippy::too_many_lines, clippy::items_after_statements)]

use super::*;
use crate::event::Cause;
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::prelude::{spell, static_ability, triggered};
use baylee_cards_dsl::{
    Amount, Condition, EnterModifier, Filter, Modifier, PlayerRel, PtCount, TargetReq, TargetSpec,
    Trigger,
};
use baylee_core::generated::subtypes::land;
use baylee_core::mana::ManaColor;

const R0: u32 = 99_910;
const R1: u32 = 99_911;
const R2: u32 = 99_912;
const R3: u32 = 99_913;
const R4: u32 = 99_914;
const R5: u32 = 99_915;
const R6: u32 = 99_916;
const R7: u32 = 99_917;

fn on_board(engine: &Bench, seat: PlayerId, card_idx: u32) -> ObjectId {
    engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == seat && o.card.is_some_and(|c| c.index == CardIndex::new(card_idx))
            })
        })
        .expect("object on battlefield")
}

fn in_zone(engine: &Bench, zone: ZoneLocation, card_idx: u32) -> ObjectId {
    engine
        .state()
        .zones
        .list(zone)
        .iter()
        .copied()
        .find(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == CardIndex::new(card_idx)))
        })
        .expect("object in zone")
}

fn setup_bench(
    seed: u64,
    cards: Vec<&'static CardDef>,
    bf0: &[u32],
    bf1: &[u32],
    h0: &[u32],
    h1: &[u32],
) -> Bench {
    let mut e = bench(
        seed,
        cards,
        [Seat::with(bf0).holding(h0), Seat::with(bf1).holding(h1)],
    );
    walk_until(&mut e, |e| {
        holds_priority_in(e, me(), crate::turn::Step::Main)
    });
    e
}

fn seed_graveyard_cards(engine: &mut Bench, seat: PlayerId, n: usize) {
    let cards: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Library(seat))
        .iter()
        .rev()
        .take(n)
        .copied()
        .collect();
    for id in cards {
        engine
            .state
            .move_object(
                id,
                ZoneLocation::Graveyard(seat),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    engine.sync_static_effects();
    engine.state.refresh_characteristics();
}

#[test]
fn deal_damage_each_matches_target_player_or_controller_creatures() {
    static FILTER: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::ControlledBy(PlayerRel::TargetPlayerOrController),
    ]);
    static WAVE_AB: &[AbilityDef] = &[spell!(
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(4),
                target: TargetSpec::PlayerOrObject(&Filter::PLANESWALKER),
            },
            Effect::DealDamageEach {
                amount: Amount::Fixed(4),
                filter: &FILTER,
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::PlayerOrObject(
            &Filter::PLANESWALKER
        )))
    )];
    let wave = card(
        R0,
        face("Wave", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        WAVE_AB,
    );
    let bear = card(
        R1,
        creature_face("Bear", "{0}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );

    let mut e = setup_bench(7001, vec![wave, bear], &[R1], &[R1], &[R0], &[]);
    let my_bear = on_board(&e, me(), R1);
    let their_bear = on_board(&e, them(), R1);

    let wave_id = in_zone(&e, ZoneLocation::Hand(me()), R0);
    e.apply(me(), PlayerAction::CastSpell { card: wave_id })
        .unwrap();
    assert!(matches!(e.pending(), Pending::ChooseTargets { .. }));
    e.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![them()],
        },
    )
    .unwrap();
    settle(&mut e, me());

    assert_eq!(life(&e, them()), 16);
    assert_eq!(life(&e, me()), 20);
    assert_eq!(e.state().object(their_bear).unwrap().zone, Zone::Graveyard);
    assert_eq!(e.state().object(my_bear).unwrap().zone, Zone::Battlefield);
}

#[test]
fn departed_granted_dies_trigger_fires_with_condition_and_not_without() {
    static GRANTED_DIES: AbilityDef = triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::LoseLife {
            amount: Amount::Fixed(5),
            target: PlayerRel::You,
        }]
    );
    static THRESHOLD_AB: &[AbilityDef] = &[static_ability!(
        Filter::This,
        Modifier::GrantTriggeredDefinition(&GRANTED_DIES),
        condition = Some(Condition::GraveyardCountAtLeast(7))
    )];
    static KILL_AB: &[AbilityDef] = &[spell!(
        &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    let thresh = card(
        R2,
        creature_face("Thresh", "{0}", 2, 2),
        KeywordSet::EMPTY,
        THRESHOLD_AB,
    );
    let kill = card(
        R3,
        face("Kill", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        KILL_AB,
    );

    // Positive: 7 cards already in graveyard before death -> granted dies trigger fires.
    let mut pos = setup_bench(7002, vec![thresh, kill], &[R2], &[], &[R3], &[]);
    let c_pos = on_board(&pos, me(), R2);
    seed_graveyard_cards(&mut pos, me(), 7);
    let k_pos = in_zone(&pos, ZoneLocation::Hand(me()), R3);
    pos.apply(me(), PlayerAction::CastSpell { card: k_pos })
        .unwrap();
    pos.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![c_pos],
            players: vec![],
        },
    )
    .unwrap();
    settle(&mut pos, me());
    assert_eq!(pos.state().object(c_pos).unwrap().zone, Zone::Graveyard);
    assert_eq!(
        life(&pos, me()),
        15,
        "CR 603.10a: active granted dies trigger must fire"
    );

    // Negative: only 6 cards in graveyard before death (P1 destroys so P0 stays at 6 until death).
    let mut neg = setup_bench(7003, vec![thresh, kill], &[R2], &[], &[], &[R3]);
    let c_neg = on_board(&neg, me(), R2);
    seed_graveyard_cards(&mut neg, me(), 6);
    neg.apply(me(), PlayerAction::PassPriority).unwrap();
    let k_neg = in_zone(&neg, ZoneLocation::Hand(them()), R3);
    neg.apply(them(), PlayerAction::CastSpell { card: k_neg })
        .unwrap();
    neg.apply(
        them(),
        PlayerAction::ChooseTargets {
            objects: vec![c_neg],
            players: vec![],
        },
    )
    .unwrap();
    settle(&mut neg, me());
    assert_eq!(neg.state().object(c_neg).unwrap().zone, Zone::Graveyard);
    assert_eq!(
        neg.state().zones.list(ZoneLocation::Graveyard(me())).len(),
        7
    );
    assert_eq!(
        life(&neg, me()),
        20,
        "CR 603.10a: dying as the 7th card must not retroactively grant the dies trigger"
    );
}

#[test]
fn enter_choose_color_invalidates_projections_before_sbas() {
    static COUNTED: Filter =
        Filter::And(&[Filter::ControlledByOpponent, Filter::OfSourceChosenColor]);
    static SPIRIT_AB: &[AbilityDef] = &[static_ability!(
        Filter::This,
        Modifier::CharacteristicPT {
            count: PtCount::OnBattlefield(&COUNTED),
            toughness_plus: 0,
        }
    )];
    let mut spirit_face = creature_face("ColorSpirit", "{0}", 0, 0);
    spirit_face.enter_modifiers = &[EnterModifier::ChooseColor];
    let spirit = card(R4, spirit_face, KeywordSet::EMPTY, SPIRIT_AB);
    let green_bear = card(
        R5,
        creature_face("GreenBear", "{G}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );

    let mut e = setup_bench(7004, vec![spirit, green_bear], &[], &[R5, R5], &[R4], &[]);
    let card_id = in_zone(&e, ZoneLocation::Hand(me()), R4);
    e.apply(me(), PlayerAction::CastSpell { card: card_id })
        .unwrap();
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(me(), PlayerAction::ChooseColor(ManaColor::Green))
        .unwrap();
    settle(&mut e, me());

    let on_bf = on_board(&e, me(), R4);
    let chars = e.state().object(on_bf).unwrap().characteristics();
    assert_eq!((chars.power, chars.toughness), (Some(2), Some(2)));
}

#[test]
fn basic_land_types_among_in_resolution_reads_chosen_player() {
    static LAND_OF_CHOSEN: Filter =
        Filter::And(&[Filter::LAND, Filter::ControlledBy(PlayerRel::Chosen)]);
    static DOMAIN_AB: &[AbilityDef] = &[spell!(
        &[Effect::DrawCardsFor {
            amount: Amount::BasicLandTypesAmong(&LAND_OF_CHOSEN),
            who: PlayerRel::Chosen,
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )];
    let mut dual = land_face("Dual");
    dual.subtypes = &[land::ISLAND, land::SWAMP];
    let mut plains_f = land_face("PlainsMock");
    plains_f.subtypes = &[land::PLAINS];
    let domain = card(
        R0,
        face("DomainDraw", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        DOMAIN_AB,
    );
    let dual_c = card(R1, dual, KeywordSet::EMPTY, &[]);
    let plains_c = card(R2, plains_f, KeywordSet::EMPTY, &[]);

    let mut e = setup_bench(
        7005,
        vec![domain, dual_c, plains_c],
        &[R1, R2],
        &[R2],
        &[R0],
        &[],
    );
    let p1_lib = e.state().zones.list(ZoneLocation::Library(them())).len();
    let p0_lib = e.state().zones.list(ZoneLocation::Library(me())).len();

    let spell_id = in_zone(&e, ZoneLocation::Hand(me()), R0);
    e.apply(me(), PlayerAction::CastSpell { card: spell_id })
        .unwrap();
    assert!(matches!(e.pending(), Pending::ChoosePlayer { .. }));
    e.apply(me(), PlayerAction::ChoosePlayer(them())).unwrap();
    settle(&mut e, me());

    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(them())).len(),
        p1_lib - 1
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(me())).len(),
        p0_lib
    );
}

#[test]
fn dies_after_damage_reanimate_follows_graveyard_successor_and_respects_cr_400_7() {
    static STEAL_AB: &[AbilityDef] = &[
        triggered!(
            Trigger::DiesAfterDamageByThis(&Filter::CREATURE),
            &[Effect::reanimate(TargetSpec::EventObject)]
        ),
        free(
            &[Effect::DealDamage {
                amount: Amount::Fixed(2),
                target: TargetSpec::Object(&Filter::CREATURE),
            }],
            Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        ),
    ];
    static EXILE_GY_AB: &[AbilityDef] = &[spell!(
        &[Effect::exile(TargetSpec::CardInGraveyard(
            &Filter::Any,
            PlayerRel::EachPlayer,
        ))],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::Any,
            PlayerRel::EachPlayer,
        )))
    )];
    let collector = card(
        R6,
        creature_face("Collector", "{0}", 3, 4),
        KeywordSet::EMPTY,
        STEAL_AB,
    );
    let victim = card(
        R7,
        creature_face("Victim", "{0}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let exile_gy = card(
        R5,
        face("ExileGy", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        EXILE_GY_AB,
    );

    // Positive: Collector pings Victim to death -> trigger reanimates Victim under P0 control.
    let mut pos = setup_bench(7006, vec![collector, victim], &[R6], &[R7], &[], &[]);
    let col = on_board(&pos, me(), R6);
    let vic = on_board(&pos, them(), R7);
    activate(&mut pos, me(), col, 1);
    pos.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![vic],
            players: vec![],
        },
    )
    .unwrap();
    settle(&mut pos, me());
    assert_eq!(pos.state().object(vic).unwrap().zone, Zone::Battlefield);
    assert_eq!(pos.state().object(vic).unwrap().controller, me());

    // Negative (CR 400.7): Victim is exiled from graveyard in response -> trigger does not return it.
    let mut neg = setup_bench(
        7007,
        vec![collector, victim, exile_gy],
        &[R6],
        &[R7],
        &[R5],
        &[],
    );
    let col = on_board(&neg, me(), R6);
    let vic = on_board(&neg, them(), R7);
    activate(&mut neg, me(), col, 1);
    neg.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![vic],
            players: vec![],
        },
    )
    .unwrap();
    // Resolve ping -> Victim dies -> Collector trigger goes on stack -> P0 gets priority.
    walk_until(&mut neg, |e| {
        e.state().object(vic).unwrap().zone == Zone::Graveyard
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    let ex_id = in_zone(&neg, ZoneLocation::Hand(me()), R5);
    neg.apply(me(), PlayerAction::CastSpell { card: ex_id })
        .unwrap();
    neg.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![vic],
            players: vec![],
        },
    )
    .unwrap();
    settle(&mut neg, me());
    assert_eq!(neg.state().object(vic).unwrap().zone, Zone::Exile);
}
