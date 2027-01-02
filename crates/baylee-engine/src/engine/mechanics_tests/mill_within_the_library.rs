//! "You may mill …" with fewer cards than that in the library: a player can't
//! choose to mill more than it holds (CR 701.17b).

use super::*;
use baylee_cards_dsl::{Amount, PlayerRel};

const MILL: u32 = 99_730;

const MILL_THREE: Effect = Effect::Mill {
    amount: Amount::Fixed(3),
    target: PlayerRel::You,
};
const GAIN: Effect = Effect::GainLife {
    amount: Amount::Fixed(1),
};
static MILLS: &[AbilityDef] = &[
    // "You may mill three cards. If you do, you gain 1 life."
    free(
        &[Effect::MayDo {
            effects: &[MILL_THREE, GAIN],
        }],
        None,
    ),
    // The same with what follows reading the milled cards.
    free(
        &[Effect::MayDo {
            effects: &[Effect::CaptureAffected {
                first: &[MILL_THREE],
                then: &[GAIN],
            }],
        }],
        None,
    ),
    // "You may mill three cards. If you don't, you gain 1 life."
    free(
        &[Effect::MayDoElse {
            then: &[MILL_THREE],
            otherwise: &[GAIN],
        }],
        None,
    ),
    // "Mill three cards." is done as far as it goes.
    free(&[MILL_THREE], None),
];

/// A game at `revision` with `cards` cards left in my library.
fn table(revision: u16, cards: usize) -> Bench {
    let mill = card(
        MILL,
        face("Mill", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        MILLS,
    );
    let mut engine = bench_at(
        revision,
        730,
        vec![mill],
        [Seat::with(&[MILL]), Seat::default()],
    );
    to_main(&mut engine, me());
    let library = engine
        .state()
        .zones
        .list(ZoneLocation::Library(me()))
        .clone();
    for card in library.iter().skip(cards) {
        move_to_graveyard(&mut engine, me(), *card);
    }
    engine
}

/// Activates the ability; `true` if its controller was asked. A yes is given.
fn asked(engine: &mut Bench, index: u32) -> bool {
    let mill = the(engine, ZoneLocation::Battlefield, MILL);
    activate(engine, me(), mill, index);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || e.state().zones.stack_is_empty()
    });
    let asked = matches!(engine.pending(), Pending::YesNo { .. });
    if asked {
        engine.apply(me(), PlayerAction::YesNo(true)).expect("yes");
        settle(engine, me());
    }
    asked
}

fn library(engine: &Bench) -> usize {
    engine.state().zones.list(ZoneLocation::Library(me())).len()
}

#[test]
fn milling_more_than_there_is_cannot_be_chosen() {
    let now = baylee_core::preset::RULES_REVISION;
    for index in 0..3 {
        let mut engine = table(now, 3);
        assert!(asked(&mut engine, index), "three cards are enough");
        assert_eq!(library(&engine), 0);
        assert_eq!(life(&engine, me()), 20 + i32::from(index < 2));

        let mut engine = table(now, 2);
        assert!(!asked(&mut engine, index), "two cards are not");
        assert_eq!(library(&engine), 2);
        assert_eq!(life(&engine, me()), 20 + i32::from(index == 2));

        // COMPAT(rules_revision 10): an older game asked and milled the two.
        let mut engine = table(9, 2);
        assert!(asked(&mut engine, index));
        assert_eq!(library(&engine), 0);
    }
}

#[test]
fn an_instruction_to_mill_goes_as_far_as_it_can() {
    let mut engine = table(baylee_core::preset::RULES_REVISION, 2);
    assert!(!asked(&mut engine, 3));
    assert_eq!(library(&engine), 0);
}
