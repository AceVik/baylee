//! Paradigm (`Effect::Paradigm`, CR 702.192a) and gravestorm (CR 702.69a).

use super::*;
use baylee_cards_dsl::prelude::{spell, triggered};
use baylee_cards_dsl::{Amount, Filter, PlayerRel, TargetSpec, Trigger, ZoneRef};

const LESSON: u32 = 9951;
const GRAVE: u32 = 9952;
const MARTYR: u32 = 9953;

static LESSON_AB: &[AbilityDef] = &[spell!(&[
    Effect::gain_life(3),
    Effect::Paradigm,
    Effect::ExileSource,
])];
static GRAVE_AB: &[AbilityDef] = &[
    spell!(&[Effect::gain_life(1)]),
    triggered!(
        Trigger::SpellCast(&Filter::This),
        &[Effect::CopySpellOrAbility {
            target: TargetSpec::EventObject,
            controller: PlayerRel::You,
            amount: Amount::EnteredThisTurn {
                filter: &Filter::Any,
                from: Some(ZoneRef::Battlefield),
                to: ZoneRef::Graveyard,
                owner_or_ctrl: PlayerRel::EachPlayer,
                exclude_source: false,
            },
            mods: &[],
            may_choose_new_targets: true,
        }]
    ),
];

fn cards() -> Vec<&'static CardDef> {
    vec![
        card(
            LESSON,
            face("Lesson", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            LESSON_AB,
        ),
        card(
            GRAVE,
            face("Grave", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            GRAVE_AB,
        ),
        card(
            MARTYR,
            creature_face("Martyr", "{0}", 1, 1),
            KeywordSet::EMPTY,
            &[],
        ),
    ]
}

fn cast(engine: &mut Bench, index: u32) {
    let id = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: id })
        .expect("free");
    settle(engine, me());
}

/// Walks to the main phase of seat 0's next turn, answering the offer of the copy
/// with `take`, and says how often it was made on the way.
fn next_main(engine: &mut Bench, take: bool) -> usize {
    let turn = engine.state().turn.number;
    let mut asked = 0;
    for _ in 0..200 {
        let pending = engine.pending().clone();
        if let Pending::ChooseCards {
            player,
            options,
            min: 0,
            ..
        } = &pending
        {
            assert_eq!((*player, options.len()), (me(), 1));
            asked += 1;
            let objects = if take { options.clone() } else { Vec::new() };
            engine
                .apply(*player, PlayerAction::ChooseObjects { objects })
                .expect("the engine offered it");
            continue;
        }
        if engine.state().turn.number > turn + 1
            && holds_priority_in(engine, me(), crate::turn::Step::Main)
        {
            return asked;
        }
        assert!(walk_past(engine, &pending), "unexpected: {pending:?}");
    }
    panic!("no first main phase");
}

/// The card goes to exile, and at each of its caster's first main phases, not at
/// the opponent's, a copy may be cast. A copy that resolves starts no second
/// ability, and one that is not cast is gone.
#[test]
fn a_copy_may_be_cast_each_turn() {
    let mut engine = bench(
        9_951,
        cards(),
        [Seat::with(&[]).holding(&[LESSON]), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    let start = life(&engine, me());
    cast(&mut engine, LESSON);
    assert_eq!(life(&engine, me()), start + 3);
    assert_eq!(objects(&engine, ZoneLocation::Exile(me()), LESSON).len(), 1);
    assert_eq!(next_main(&mut engine, true), 1);
    assert_eq!(life(&engine, me()), start + 6);
    assert_eq!(next_main(&mut engine, false), 1);
    assert_eq!(life(&engine, me()), start + 6);
    assert_eq!(objects(&engine, ZoneLocation::Exile(me()), LESSON).len(), 1);
    assert_eq!(next_main(&mut engine, true), 1);
    assert_eq!(life(&engine, me()), start + 9);
}

/// A second spell of the same name brings no second ability, and the first does
/// not need the card in exile.
#[test]
fn only_the_first_of_a_name_counts() {
    let mut engine = bench(
        9_952,
        cards(),
        [Seat::with(&[]).holding(&[LESSON, LESSON]), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    for _ in 0..2 {
        let id = objects(&engine, ZoneLocation::Hand(me()), LESSON)[0];
        engine
            .apply(me(), PlayerAction::CastSpell { card: id })
            .expect("free");
        settle(&mut engine, me());
    }
    for id in objects(&engine, ZoneLocation::Exile(me()), LESSON) {
        move_to_graveyard(&mut engine, me(), id);
    }
    assert_eq!(next_main(&mut engine, true), 1);
}

/// One copy for each permanent that went to a graveyard this turn, whoever's it
/// was, and none for a card that came from elsewhere.
#[test]
fn gravestorm_counts_the_permanents_of_the_turn() {
    let mut engine = bench(
        9_953,
        cards(),
        [
            Seat::with(&[MARTYR]).holding(&[GRAVE, MARTYR]),
            Seat::with(&[MARTYR]),
        ],
    );
    to_main(&mut engine, me());
    let start = life(&engine, me());
    let hand = the(&engine, ZoneLocation::Hand(me()), MARTYR);
    move_to_graveyard(&mut engine, me(), hand);
    for seat in [me(), them()] {
        let martyr = objects(&engine, ZoneLocation::Battlefield, MARTYR)
            .into_iter()
            .find(|&id| engine.state().object(id).unwrap().owner == seat)
            .expect("one each");
        move_to_graveyard(&mut engine, seat, martyr);
    }
    engine.refresh_offer();
    cast(&mut engine, GRAVE);
    assert_eq!(life(&engine, me()), start + 3);
}
