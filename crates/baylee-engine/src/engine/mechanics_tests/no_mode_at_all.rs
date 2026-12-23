//! "Choose up to two. Return those cards from your graveyard to your hand."
//! (CR 700.2, 700.2d), played by a card nobody printed.
//!
//! - It may be cast with none of its modes, and then does nothing.
//! - What it says once is done to the targets of both modes at once.

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{Filter, ModeCount, PlayerRel, SpellMode, TargetSpec};

const DAMAGES: u32 = 7606;
const RELIC: u32 = 7607;
const OX: u32 = 7608;

/// "Return target [x] card from your graveyard to your hand."
macro_rules! back {
    ($filter:expr) => {
        SpellMode {
            targets: Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &$filter,
                PlayerRel::You,
            ))),
            ..SpellMode::new(&[Effect::WithAllTargets(&[Effect::bounce(
                TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::You),
            )])])
        }
    };
}

static MODES: &[SpellMode] = &[back!(Filter::ARTIFACT), back!(Filter::CREATURE)];
static DAMAGES_ABILITIES: &[AbilityDef] = &[AbilityDef::ModalSpell {
    modes: MODES,
    choose: ModeCount { min: 0, max: 2 },
}];

fn board(buried: &[u32]) -> Bench {
    let mut engine = bench_now(
        7_606,
        vec![
            card(
                DAMAGES,
                face("Damages", "{0}", TypeSet::SORCERY),
                KeywordSet::EMPTY,
                DAMAGES_ABILITIES,
            ),
            card(
                RELIC,
                face("Relic", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                &[],
            ),
            card(OX, creature_face("Ox", "{0}", 2, 4), KeywordSet::EMPTY, &[]),
        ],
        [
            Seat::with(buried).holding(&[DAMAGES]).at(20),
            Seat::with(&[]).at(20),
        ],
    );
    to_main(&mut engine, me());
    for &index in buried {
        let id = the(&engine, ZoneLocation::Battlefield, index);
        engine
            .state
            .move_object(
                id,
                ZoneLocation::Graveyard(me()),
                ZonePosition::Top,
                Cause::Effect,
            )
            .expect("into the graveyard");
    }
    engine
}

/// Casts it in the way `kind` names, aiming each mode at the only card there.
fn cast(engine: &mut Bench, kind: CastModeKind) {
    let card = the(engine, ZoneLocation::Hand(me()), DAMAGES);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable, with no target anywhere too");
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let at = options
            .iter()
            .position(|option| option.kind == kind)
            .expect("offered");
        engine
            .apply(me(), PlayerAction::ChooseMode(at))
            .expect("an offered set");
    }
    while let Pending::ChooseTargets { options, .. } = engine.pending().clone() {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: options[..1].to_vec(),
                    players: vec![],
                },
            )
            .expect("the only card of its kind");
    }
    settle(engine, me());
}

fn in_hand(engine: &Bench, index: u32) -> usize {
    objects(engine, ZoneLocation::Hand(me()), index).len()
}

#[test]
fn a_spell_that_chooses_up_to_two_is_cast_with_no_mode() {
    for buried in [&[][..], &[RELIC, OX]] {
        let mut engine = board(buried);
        cast(&mut engine, CastModeKind::Modes(0));
        assert_eq!((in_hand(&engine, RELIC), in_hand(&engine, OX)), (0, 0));
        assert_eq!(
            objects(&engine, ZoneLocation::Graveyard(me()), DAMAGES).len(),
            1,
            "it was cast, and resolved"
        );
    }
}

#[test]
fn both_modes_return_their_cards() {
    let mut engine = board(&[RELIC, OX]);
    cast(&mut engine, CastModeKind::Modes(0b11));
    assert_eq!((in_hand(&engine, RELIC), in_hand(&engine, OX)), (1, 1));
    let mut engine = board(&[RELIC, OX]);
    cast(&mut engine, CastModeKind::Modes(0b10));
    assert_eq!((in_hand(&engine, RELIC), in_hand(&engine, OX)), (0, 1));
}
