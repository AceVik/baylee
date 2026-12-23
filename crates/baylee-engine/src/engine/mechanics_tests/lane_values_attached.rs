//! "Whenever … becomes attached to …" (`Trigger::BecomesAttached`,
//! CR 701.3).

use super::*;
use crate::event::GameEvent;
use crate::object::Status;
use baylee_cards_dsl::{
    Amount, Filter, TargetReq, TargetSpec, Trigger, activated, spell, triggered,
};
use baylee_core::generated::subtypes::{artifact::EQUIPMENT, enchantment::AURA};

const BLADE: u32 = 99_950;
const MESH: u32 = 99_951;
const BROOD: u32 = 99_952;
const BEAR: u32 = 99_953;
const BLINKER: u32 = 99_954;

const A_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const AN_AURA: TargetSpec = TargetSpec::Object(&Filter::HasSubtype(AURA));

/// "Whenever this becomes attached to a creature, tap that creature. Equip."
static BLADES: &[AbilityDef] = &[
    triggered!(
        Trigger::BecomesAttached {
            what: &Filter::This,
            to: &Filter::CREATURE,
        },
        &[Effect::TapEventObject]
    ),
    activated!(
        Cost::FREE,
        &[Effect::AttachSelf { target: A_CREATURE }],
        target = Some(A_CREATURE)
    ),
];
static MESHES: &[AbilityDef] = &[spell!(
    &[Effect::AttachSelf { target: A_CREATURE }],
    targets = Some(TargetReq::one(A_CREATURE))
)];
/// "Whenever an Aura becomes attached to this, you gain 3 life."
static BROODS: &[AbilityDef] = &[triggered!(
    Trigger::BecomesAttached {
        what: &Filter::HasSubtype(AURA),
        to: &Filter::This,
    },
    &[Effect::GainLife {
        amount: Amount::Fixed(3),
    }]
)];
static BLINKS: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[Effect::blink_to_owner(AN_AURA)],
    target = Some(AN_AURA)
)];

fn board(seed: u64) -> Bench {
    let none = KeywordSet::EMPTY;
    let blade = FaceDef {
        subtypes: &[EQUIPMENT],
        ..face("Blade", "{0}", TypeSet::ARTIFACT)
    };
    let mesh = FaceDef {
        subtypes: &[AURA],
        ..face("Mesh", "{0}", TypeSet::ENCHANTMENT)
    };
    let mut engine = bench_now(
        seed,
        vec![
            card(BLADE, blade, none, BLADES),
            card(MESH, mesh, none, MESHES),
            card(BROOD, creature_face("Brood", "{0}", 4, 4), none, BROODS),
            card(BEAR, creature_face("Bear", "{0}", 2, 2), none, &[]),
            card(
                BLINKER,
                face("Blinker", "{0}", TypeSet::ARTIFACT),
                none,
                BLINKS,
            ),
        ],
        [
            Seat::with(&[BLADE, BROOD, BEAR, BLINKER]).holding(&[MESH]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn aim(engine: &mut Bench, at: ObjectId) {
    let choice = PlayerAction::ChooseTargets {
        objects: vec![at],
        players: vec![],
    };
    engine.apply(me(), choice).expect("a legal target");
}

/// Equips `to` with the Blade, and whether that tapped it; it is untapped
/// again afterwards.
fn equipping_taps(engine: &mut Bench, to: u32) -> bool {
    let blade = the(engine, ZoneLocation::Battlefield, BLADE);
    let to = the(engine, ZoneLocation::Battlefield, to);
    activate(engine, me(), blade, 1);
    aim(engine, to);
    settle(engine, me());
    let tapped = |e: &Bench| {
        e.state()
            .object(to)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    };
    let was = tapped(engine);
    engine.state.set_tapped(to, false);
    was
}

/// It triggers on the permanent it moves to, and not where it already is
/// (CR 701.3b).
#[test]
fn an_equipment_watches_itself_move() {
    let mut engine = board(1);
    assert!(equipping_taps(&mut engine, BEAR));
    assert!(!equipping_taps(&mut engine, BEAR), "it has not moved");
    assert!(equipping_taps(&mut engine, BROOD));
    assert!(equipping_taps(&mut engine, BEAR), "and back");
    assert_eq!(life(&engine, me()), 20, "an Equipment is no Aura");
}

/// An Aura that enters attached has become attached, whichever way it
/// enters, and only what it is attached to sees it.
#[test]
fn an_aura_that_enters_attached_becomes_attached() {
    for (to, gained) in [(BROOD, 3), (BEAR, 0)] {
        let mut engine = board(2);
        let mesh = the(&engine, ZoneLocation::Hand(me()), MESH);
        let to = the(&engine, ZoneLocation::Battlefield, to);
        engine
            .apply(me(), PlayerAction::CastSpell { card: mesh })
            .expect("it is free");
        aim(&mut engine, to);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20 + gained);

        // Exiled and returned, its controller chooses what it enchants.
        let blinker = the(&engine, ZoneLocation::Battlefield, BLINKER);
        activate(&mut engine, me(), blinker, 0);
        aim(&mut engine, mesh);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let brood = the(&engine, ZoneLocation::Battlefield, BROOD);
        let choice = PlayerAction::ChooseObjects {
            objects: vec![brood],
        };
        engine.apply(me(), choice).expect("it can enchant that");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 23 + gained);
    }
}

/// The journal says so only while somebody asks. An entry more would move the
/// number of every later one, and an old game replays with its own.
#[test]
fn nobody_watching_leaves_the_journal_as_it_was() {
    for watched in [false, true] {
        let none = KeywordSet::EMPTY;
        let straps = FaceDef {
            subtypes: &[EQUIPMENT],
            ..face("Straps", "{0}", TypeSet::ARTIFACT)
        };
        let mut engine = bench_now(
            3,
            vec![
                card(BLADE, straps, none, &BLADES[1..]),
                card(BROOD, creature_face("Brood", "{0}", 4, 4), none, BROODS),
                card(BEAR, creature_face("Bear", "{0}", 2, 2), none, &[]),
            ],
            [
                Seat::with(if watched {
                    &[BLADE, BEAR, BROOD]
                } else {
                    &[BLADE, BEAR]
                }),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        let straps = the(&engine, ZoneLocation::Battlefield, BLADE);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        activate(&mut engine, me(), straps, 0);
        aim(&mut engine, bear);
        settle(&mut engine, me());
        let state = engine.state();
        assert_eq!(state.object(straps).unwrap().attached_to, Some(bear));
        let said = state
            .journal
            .entries()
            .iter()
            .any(|entry| matches!(entry.event, GameEvent::BecameAttached { .. }));
        assert_eq!(said, watched);
    }
}
