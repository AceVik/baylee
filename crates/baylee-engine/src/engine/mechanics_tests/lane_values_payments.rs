//! Mana that pays only for some kinds of payments (`ManaUse::Only`, CR
//! 106.6): "to cast an Equipment spell or activate an equip ability", "to
//! turn permanents face up", "to foretell a card".

use super::*;
use crate::choice::{CastModeKind, Spend, TURN_FACE_UP, unlock_door};
use baylee_cards_dsl::{
    ActivatedAbilityKind, CostPart, CostReduction, FaceDownSpec, Filter, ManaUse, PaymentKind,
    SpendRider, StateSubject, StateTransition, activated, cost, equip, mana_ability,
};
use baylee_core::generated::subtypes::artifact::EQUIPMENT;
use baylee_core::mana::ManaColor;

const HOOK: u32 = 99_940;
const BLADE: u32 = 99_941;
const PLAIN_BLADE: u32 = 99_942;
const SWORD: u32 = 99_943;
const TRINKET: u32 = 99_944;
const BEAR: u32 = 99_945;
const ENGINE: u32 = 99_946;
const HOARD: u32 = 99_947;
const HIDDEN: u32 = 99_948;
const LANTERN: u32 = 99_949;
const SEER: u32 = 99_950;
const OMEN: u32 = 99_951;
const HOLLOW: u32 = 99_952;
const FORGE: u32 = 99_953;
const KEY: u32 = 99_954;
const ROOM: u32 = 99_955;
const RING: u32 = 99_956;

static EQUIPMENTS: Filter = Filter::HasSubtype(EQUIPMENT);

static HOOKS: &[AbilityDef] = &[mana_ability!(&[Effect::mana(ManaColor::Red, 2)
    .restricted_for(
        &EQUIPMENTS,
        SpendRider::None,
        ManaUse::Only(&[
            PaymentKind::MatchingSpell,
            PaymentKind::Ability(ActivatedAbilityKind::Equip),
        ]),
    )])];
static HOARDS: &[AbilityDef] = &[mana_ability!(&[Effect::mana(ManaColor::Red, 2)
    .restricted_for(
        &Filter::Any,
        SpendRider::None,
        ManaUse::Only(&[PaymentKind::Ability(ActivatedAbilityKind::PowerUp)]),
    )])];
static LANTERNS: &[AbilityDef] = &[mana_ability!(&[Effect::mana(ManaColor::Red, 3)
    .restricted_for(
        &Filter::Any,
        SpendRider::None,
        ManaUse::Only(&[PaymentKind::TurningFaceUp, PaymentKind::FaceDownSpell]),
    )
    .for_abilities_matching(&Filter::CREATURE)])];
static SEERS: &[AbilityDef] = &[mana_ability!(&[Effect::mana(ManaColor::Red, 2)
    .restricted_for(
        &Filter::INSTANT,
        SpendRider::None,
        ManaUse::Only(&[PaymentKind::MatchingSpell, PaymentKind::Foretelling]),
    )])];
static FORGES: &[AbilityDef] = &[mana_ability!(&[Effect::mana(ManaColor::Red, 2)
    .restricted_for(&Filter::Any, SpendRider::None, ManaUse::Abilities,)])];
static RINGS: &[AbilityDef] = &[mana_ability!(&[Effect::mana(ManaColor::Red, 1)])];
static KEYS: &[AbilityDef] = &[mana_ability!(&[Effect::mana(ManaColor::Red, 2)
    .restricted_for(
        &Filter::ENCHANTMENT,
        SpendRider::None,
        ManaUse::Only(&[PaymentKind::MatchingSpell, PaymentKind::UnlockingDoor]),
    )])];
static BLADES: &[AbilityDef] = &[equip!("{1}"), activated!(cost!("{1}"), &[Effect::draw(1)])];
static PLAIN_BLADES: &[AbilityDef] = &[equip!("{1}")];
static ENGINES: &[AbilityDef] = &[
    activated!(cost!("{1}"), &[Effect::draw(1)]),
    activated!(
        cost!("{2}"),
        &[Effect::draw(2)],
        cost_reduction = Some(CostReduction::OwnManaCostIfEnteredThisTurn)
    ),
];
static HIDES: &[AbilityDef] = &[activated!(
    cost!("{0}"),
    &[Effect::SetState {
        subject: StateSubject::Source,
        transition: StateTransition::TurnFaceDown(FaceDownSpec::DEFAULT),
        if_cant: &[],
    }]
)];
static TWO_LIFE: &[CostPart] = &[CostPart::PayLife(2)];

fn board(revision: u16, seed: u64, mine: &[u32], hand: &[u32]) -> Bench {
    let none = KeywordSet::EMPTY;
    let artifact = |name| face(name, "{1}", TypeSet::ARTIFACT);
    let equipment = |name| FaceDef {
        subtypes: &[EQUIPMENT],
        ..artifact(name)
    };
    let half = |name| FaceDef {
        subtypes: &[baylee_core::generated::subtypes::enchantment::ROOM],
        ..face(name, "{1}", TypeSet::ENCHANTMENT)
    };
    let room: &'static CardDef = Box::leak(Box::new(CardDef {
        faces: Box::leak(Box::new([half("Attic"), half("Cellar")])),
        ..*card(ROOM, half("Attic"), none, &[])
    }));
    let cards = vec![
        room,
        card(KEY, artifact("Key"), none, KEYS),
        card(HOOK, artifact("Hook"), none, HOOKS),
        card(HOARD, artifact("Hoard"), none, HOARDS),
        card(LANTERN, artifact("Lantern"), none, LANTERNS),
        card(SEER, artifact("Seer"), none, SEERS),
        card(FORGE, artifact("Forge"), none, FORGES),
        card(RING, artifact("Ring"), none, RINGS),
        card(BLADE, equipment("Blade"), none, BLADES),
        card(PLAIN_BLADE, equipment("Plain Blade"), none, PLAIN_BLADES),
        card(SWORD, equipment("Sword"), none, &[]),
        card(TRINKET, artifact("Trinket"), none, &[]),
        card(BEAR, creature_face("Bear", "{1}", 2, 2), none, &[]),
        card(ENGINE, creature_face("Engine", "{3}", 2, 2), none, ENGINES),
        card(
            HIDDEN,
            FaceDef {
                rare: rare(FaceRare {
                    morph: Some(ManaCost::parse("{1}")),
                    ..FaceRare::NONE
                }),
                ..creature_face("Hidden", "{4}", 3, 3)
            },
            none,
            HIDES,
        ),
        card(
            HOLLOW,
            FaceDef {
                morph_parts: TWO_LIFE,
                rare: rare(FaceRare {
                    morph: Some(ManaCost::parse("{1}")),
                    ..FaceRare::NONE
                }),
                ..creature_face("Hollow", "{4}", 3, 3)
            },
            none,
            HIDES,
        ),
        card(
            OMEN,
            FaceDef {
                rare: rare(FaceRare {
                    foretell: Some(ManaCost::parse("{1}")),
                    ..FaceRare::NONE
                }),
                ..face("Omen", "{4}", TypeSet::SORCERY)
            },
            none,
            &[],
        ),
    ];
    let mut engine = bench_at(
        revision,
        seed,
        cards,
        [Seat::with(mine).holding(hand), Seat::default()],
    );
    to_main(&mut engine, me());
    engine
}

fn now(seed: u64, mine: &[u32], hand: &[u32]) -> Bench {
    board(baylee_core::preset::RULES_REVISION, seed, mine, hand)
}

fn mine(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn held(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Hand(me()), index)
}

fn floating(engine: &Bench) -> u32 {
    engine.state().players[0]
        .mana_pool
        .restricted()
        .iter()
        .map(|mana| u32::from(mana.amount))
        .sum()
}

#[test]
fn only_for_equipment_and_equipping() {
    let mut engine = now(940, &[HOOK, BLADE, PLAIN_BLADE, BEAR], &[SWORD, TRINKET]);
    let (blade, plain) = (mine(&engine, BLADE), mine(&engine, PLAIN_BLADE));
    let (sword, trinket) = (held(&engine, SWORD), held(&engine, TRINKET));

    // Before the tap: what the seat is told this mana will pay for. The blade
    // has another ability too, and a seat hears of a source, not of one of
    // its abilities.
    let (_, legal) = offer(&engine);
    let [taps] = legal.restricted_taps.as_slice() else {
        panic!("one restricted source: {:?}", legal.restricted_taps);
    };
    assert!(
        taps.spends
            .contains(&Spend::Cast(sword, CastModeKind::Normal))
    );
    assert!(
        !taps
            .spends
            .contains(&Spend::Cast(trinket, CastModeKind::Normal))
    );
    assert!(taps.spends.contains(&Spend::Activate(plain)));
    assert!(!taps.spends.contains(&Spend::Activate(blade)));

    let hook = mine(&engine, HOOK);
    activate(&mut engine, me(), hook, 0);
    assert_eq!(floating(&engine), 2);
    let (_, legal) = offer(&engine);
    assert!(legal.castable.contains(&sword));
    assert!(!legal.castable.contains(&trinket));
    assert!(legal.abilities.contains(&(blade, 0)));
    assert!(!legal.abilities.contains(&(blade, 1)), "it draws a card");

    activate(&mut engine, me(), blade, 0);
    let bear = mine(&engine, BEAR);
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![bear],
                },
            )
            .expect("the bear is equipped");
    }
    settle(&mut engine, me());
    assert_eq!(floating(&engine), 1, "the equip cost took one");
    assert_eq!(
        engine
            .state()
            .object(blade)
            .and_then(|blade| blade.attached_to),
        Some(bear)
    );
}

#[test]
fn only_for_power_up_abilities() {
    let mut engine = now(941, &[HOARD, ENGINE], &[TRINKET]);
    let (hoard, worker) = (mine(&engine, HOARD), mine(&engine, ENGINE));
    activate(&mut engine, me(), hoard, 0);
    let (_, legal) = offer(&engine);
    assert!(legal.abilities.contains(&(worker, 1)));
    assert!(!legal.abilities.contains(&(worker, 0)));
    assert!(legal.castable.is_empty());
    activate(&mut engine, me(), worker, 1);
    settle(&mut engine, me());
    assert_eq!(floating(&engine), 0);
}

#[test]
fn only_for_turning_creatures_face_up_and_for_spells_cast_face_down() {
    let mut engine = now(942, &[LANTERN, HIDDEN, BLADE], &[HIDDEN, TRINKET]);
    let (lantern, hidden) = (mine(&engine, LANTERN), mine(&engine, HIDDEN));
    let (up, trinket) = (held(&engine, HIDDEN), held(&engine, TRINKET));
    activate(&mut engine, me(), hidden, 0);
    settle(&mut engine, me());
    activate(&mut engine, me(), lantern, 0);

    let (_, legal) = offer(&engine);
    assert!(!legal.castable.contains(&trinket));
    assert!(!legal.abilities.contains(&(mine(&engine, BLADE), 0)));
    assert!(
        legal
            .cast_ways
            .iter()
            .any(|(card, way)| *card == up && way.kind == CastModeKind::Disguise),
        "face down for {{3}}: {:?}",
        legal.cast_ways
    );
    activate(&mut engine, me(), hidden, TURN_FACE_UP);
    assert_eq!(floating(&engine), 2);
    assert!(
        !engine
            .state()
            .object(hidden)
            .expect("on the battlefield")
            .status
            .contains(crate::object::Status::FACE_DOWN)
    );
    let (_, legal) = offer(&engine);
    assert!(
        legal.cast_ways.iter().all(|(card, _)| *card != up),
        "two are left"
    );
}

#[test]
fn only_for_foretelling_and_instants() {
    let mut engine = now(943, &[SEER, BLADE], &[OMEN, TRINKET]);
    let (seer, omen) = (mine(&engine, SEER), held(&engine, OMEN));
    activate(&mut engine, me(), seer, 0);
    let (_, legal) = offer(&engine);
    assert!(legal.castable.is_empty());
    assert!(legal.foretellable.contains(&omen));
    engine
        .apply(me(), PlayerAction::Foretell { card: omen })
        .expect("the mana foretells it");
    assert_eq!(floating(&engine), 0);
}

#[test]
fn only_for_unlocking_doors_and_enchantments() {
    let mut engine = now(945, &[KEY, ROOM, BLADE], &[TRINKET]);
    let (key, room) = (mine(&engine, KEY), mine(&engine, ROOM));
    let (_, legal) = offer(&engine);
    assert!(
        legal
            .restricted_taps
            .iter()
            .any(|taps| taps.spends.contains(&Spend::Activate(room)))
    );
    activate(&mut engine, me(), key, 0);
    let (_, legal) = offer(&engine);
    assert!(legal.castable.is_empty());
    assert!(!legal.abilities.contains(&(mine(&engine, BLADE), 0)));
    activate(&mut engine, me(), room, unlock_door(0));
    assert_eq!(floating(&engine), 1);
}

/// Turning a permanent face up is no activated ability (CR 116.2b), also
/// where its morph cost asks for more than mana.
#[test]
fn ability_mana_does_not_turn_a_permanent_face_up() {
    // How much of the mana for abilities it leaves beside one of any use.
    let left = |revision: u16| {
        let mut engine = board(revision, 944, &[FORGE, RING, HOLLOW], &[]);
        let (forge, hollow) = (mine(&engine, FORGE), mine(&engine, HOLLOW));
        activate(&mut engine, me(), hollow, 0);
        settle(&mut engine, me());
        activate(&mut engine, me(), forge, 0);
        let (_, legal) = offer(&engine);
        assert!(!legal.abilities.contains(&(hollow, TURN_FACE_UP)));
        let ring = mine(&engine, RING);
        activate(&mut engine, me(), ring, 0);
        activate(&mut engine, me(), hollow, TURN_FACE_UP);
        floating(&engine)
    };
    assert_eq!(left(baylee_core::preset::RULES_REVISION), 2);
    assert_eq!(left(5), 1, "as it was played before");
}
