//! "Choose one that hasn't been chosen [this turn]" of an activated ability,
//! played by a card nobody printed: a mode chosen once is not offered again,
//! an ability with no mode left is not offered at all, and a new turn gives
//! back only what was limited to a turn.

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{ActivationLimit, SpellMode, modal_activated};

const KIT: u32 = 7619;

static MODES: &[SpellMode] = &[
    SpellMode::new(&[Effect::gain_life(3)]),
    SpellMode::new(&[Effect::gain_life(5)]),
];
static KIT_ABILITIES: &[AbilityDef] = &[
    modal_activated!(
        Cost::FREE,
        MODES,
        limit = ActivationLimit::EachModeOncePerTurn
    ),
    modal_activated!(
        Cost::FREE,
        MODES,
        limit = ActivationLimit::EachModeOncePerPermanent
    ),
];

/// The modes offered, by the place they are printed in, and the first one
/// taken.
fn take_one(engine: &mut Bench, kit: ObjectId, index: u32) -> Vec<usize> {
    activate(engine, me(), kit, index);
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("a mode is asked for");
    };
    engine
        .apply(me(), PlayerAction::ChooseMode(0))
        .expect("the first of them");
    settle(engine, me());
    options
        .iter()
        .map(|option| match option.kind {
            CastModeKind::Mode(place) => place,
            other => panic!("{other:?} is no mode"),
        })
        .collect()
}

#[test]
fn a_mode_is_chosen_once_a_turn_or_once_at_all() {
    let mut engine = bench_now(
        7_619,
        vec![card(
            KIT,
            face("Kit", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            KIT_ABILITIES,
        )],
        [Seat::with(&[KIT, KIT]).at(20), Seat::with(&[]).at(20)],
    );
    to_main(&mut engine, me());
    let kits = objects(&engine, ZoneLocation::Battlefield, KIT);
    let offered = |engine: &Bench, kit, index| offer(engine).1.abilities.contains(&(kit, index));
    for index in 0..2 {
        assert_eq!(take_one(&mut engine, kits[0], index), [0, 1]);
        assert_eq!(take_one(&mut engine, kits[0], index), [1]);
        assert!(!offered(&engine, kits[0], index), "no mode is left");
        assert!(offered(&engine, kits[1], index), "another kit has its own");
    }
    assert_eq!(life(&engine, me()), 36);
    walk_until(&mut engine, |e| {
        holds_priority_in(e, them(), crate::turn::Step::Main)
    });
    to_main(&mut engine, me());
    assert!(offered(&engine, kits[0], 0), "a new turn");
    assert!(!offered(&engine, kits[0], 1), "the same kit");
}
