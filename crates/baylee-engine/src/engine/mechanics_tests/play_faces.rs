//! "You may cast a spell with mana value 3 or less from your hand": what is
//! cast has to pass, and not only the card's front face (CR 601.3e, 712.8c).

use super::*;
use crate::choice::CastModeKind;
use crate::zone::Zone;
use baylee_cards_dsl::{Filter, PlayCostMode, PlayCount, PlaySource, PlayerRel, ZoneRef};

const DRIVER: u32 = 99_774;
/// A creature of mana value 3 whose Adventure costs one.
const SQUIRE: u32 = 99_775;
/// A creature of mana value 6 whose Adventure costs one.
const GIANT: u32 = 99_776;
/// A creature of mana value 2 with one of mana value 5 on its back.
const MOTH: u32 = 99_777;

const fn offer_of(filter: &'static Filter) -> Effect {
    Effect::Play {
        source: PlaySource::Zone {
            zone: ZoneRef::Hand,
            owner: PlayerRel::You,
        },
        filter,
        controller: PlayerRel::You,
        count: PlayCount::One,
        cost: PlayCostMode::WithoutPayingManaCost,
        cast_only: true,
        copy: false,
        exile_instead_of_graveyard: false,
        optional: true,
    }
}

const CREATURE_SPELL: u32 = 0;
const CHEAP_SPELL: u32 = 1;
static DRIVE: &[AbilityDef] = &[
    free(
        &[offer_of(&Filter::And(&[
            Filter::CREATURE,
            Filter::CmcAtMost(3),
        ]))],
        None,
    ),
    free(
        &[offer_of(&Filter::And(&[
            Filter::NONLAND,
            Filter::CmcAtMost(3),
        ]))],
        None,
    ),
];

static NOTHING: &[AbilityDef] = &[AbilityDef::Spell {
    effects: &[],
    targets: None,
    second_targets: None,
    third_targets: None,
    condition: None,
}];

fn double(index: u32, front: FaceDef, back: FaceDef) -> &'static CardDef {
    Box::leak(Box::new(CardDef {
        index: CardIndex::new(index),
        oracle_id: "test",
        scryfall_id: "test",
        faces: Box::leak(Box::new([front, back])),
        coverage: Coverage::Implemented,
        ..CardDef::DEFAULT
    }))
}

fn table(revision: u16, seed: u64, hand: &[u32]) -> Bench {
    let tale = || FaceDef {
        adventure: true,
        abilities: NOTHING,
        ..face("Tale", "{1}", TypeSet::INSTANT)
    };
    let cards = vec![
        card(
            DRIVER,
            face("Driver", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            DRIVE,
        ),
        double(SQUIRE, creature_face("Squire", "{3}", 1, 1), tale()),
        double(GIANT, creature_face("Giant", "{6}", 6, 6), tale()),
        double(
            MOTH,
            creature_face("Moth", "{2}", 1, 1),
            creature_face("Night Moth", "{5}", 5, 5),
        ),
    ];
    let seats = [Seat::with(&[DRIVER]).holding(hand), Seat::default()];
    let mut engine = bench_at(revision, seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

/// The faces offered of the card once it is chosen; none where the card was
/// not offered at all. `true` stands for the front face.
fn faces(engine: &mut Bench, ability: u32, index: u32) -> Vec<bool> {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    let card = the(engine, ZoneLocation::Hand(me()), index);
    activate(engine, me(), driver, ability);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || e.state().zones.stack_is_empty()
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        return Vec::new();
    };
    assert_eq!(options, [card]);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![card],
            },
        )
        .expect("the card was offered");
    if let Pending::ChooseCastMode { options, .. } = engine.pending() {
        return options
            .iter()
            .map(|way| matches!(way.kind, CastModeKind::Normal | CastModeKind::Face(0)))
            .collect();
    }
    let spell = engine.state().object(card).expect("the spell");
    assert_eq!(spell.zone, Zone::Stack);
    vec![spell.face_index == 0]
}

const FRONT: &[bool] = &[true];
const BACK: &[bool] = &[false];
const BOTH: &[bool] = &[true, false];
const NONE: &[bool] = &[];

/// Card, ability, what is offered now, and what was before rules revision 6.
const CASES: &[(u32, u32, &[bool], &[bool])] = &[
    // An Adventure is no creature spell.
    (SQUIRE, CREATURE_SPELL, FRONT, BOTH),
    // The creature costs too much, and its Adventure does not.
    (GIANT, CHEAP_SPELL, BACK, NONE),
    (GIANT, CREATURE_SPELL, NONE, NONE),
    // The back face costs more than the offer allows.
    (MOTH, CREATURE_SPELL, FRONT, BOTH),
    (SQUIRE, CHEAP_SPELL, BOTH, BOTH),
];

#[test]
fn the_offer_is_read_against_each_face() {
    for (at, &(card, ability, now, _)) in CASES.iter().enumerate() {
        let revision = baylee_core::preset::RULES_REVISION;
        let mut engine = table(revision, 820, &[card]);
        assert_eq!(faces(&mut engine, ability, card), now, "case {at}");
    }
}

#[test]
fn older_games_ask_the_front_face_for_all() {
    for (at, &(card, ability, _, before)) in CASES.iter().enumerate() {
        let mut engine = table(5, 821, &[card]);
        assert_eq!(faces(&mut engine, ability, card), before, "case {at}");
    }
}
