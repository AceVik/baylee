//! "Each creature you control becomes prepared" (`Effect::PrepareAll`) and
//! "whenever you cast a prepared spell" (`Filter::PreparedSpell`).

use super::*;
use crate::object::Rider;

const SCHOLAR: u32 = 99_810;
const LESSON: u32 = 99_811;
const PLAIN: u32 = 99_812;

static SCHOLAR_ABILITIES: &[AbilityDef] = &[AbilityDef::Prepared {
    card: CardIndex::new(LESSON),
    face: 0,
}];
/// "Target player gains 1 life."
static LESSON_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::GainLifeFor {
        amount: Amount::Fixed(1),
        who: PlayerRel::Chosen,
    }],
    targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
)];
static MY_PREPARED: Filter = Filter::And(&[Filter::PreparedSpell, Filter::ControlledByYou]);
/// "Whenever you cast a prepared spell, copy it. You may choose new targets
/// for the copy." and "Each creature you control becomes prepared."
static BOOK: &[AbilityDef] = &[
    triggered!(
        Trigger::SpellCast(&MY_PREPARED),
        &[Effect::CopyEventSpellOrAbility]
    ),
    free(&[Effect::PrepareAll(&Filter::YOUR_CREATURE)], None),
];

/// I have the book, two scholars and a plain body, and the lesson as a card;
/// they have a scholar of their own.
fn table() -> (Bench, ObjectId, Vec<ObjectId>) {
    let body = |index, name, abilities| {
        card(
            index,
            creature_face(name, "{0}", 2, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        7650,
        vec![
            permanent("{0}", BOOK),
            body(SCHOLAR, "Scholar", SCHOLAR_ABILITIES),
            body(PLAIN, "Plain Body", &[]),
            card(
                LESSON,
                face("Lesson", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                LESSON_ABILITIES,
            ),
        ],
        [
            Seat::with(&[SPELL, SCHOLAR, SCHOLAR, PLAIN]).holding(&[LESSON]),
            Seat::with(&[SPELL, SCHOLAR]),
        ],
    );
    to_main(&mut engine, me());
    let of = |engine: &Bench, index, seat| {
        objects(engine, ZoneLocation::Battlefield, index)
            .into_iter()
            .filter(|id| engine.state().object(*id).expect("in play").controller == seat)
            .collect::<Vec<_>>()
    };
    let book = of(&engine, SPELL, me())[0];
    let mut scholars = of(&engine, SCHOLAR, me());
    scholars.extend(of(&engine, SCHOLAR, them()));
    (engine, book, scholars)
}

fn prepared(engine: &Bench, id: ObjectId) -> bool {
    let object = engine.state().object(id).expect("it is there");
    object.riders.contains(&Rider::Prepared)
}

/// Answers "target player" and every offer of new targets with `player`.
fn cast_at(engine: &mut Bench, card: ObjectId, player: PlayerId) {
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("a free instant");
    aim(engine, player);
}

fn aim(engine: &mut Bench, player: PlayerId) {
    engine
        .apply(me(), PlayerAction::ChoosePlayer(player))
        .expect("a player is a target");
}

/// Those of mine that have a prepare spell; not a creature without one and
/// not another player's.
#[test]
fn my_creatures_with_a_prepare_spell_become_prepared() {
    let (mut engine, book, scholars) = table();
    let copies = |engine: &Bench| objects(engine, ZoneLocation::Exile(me()), LESSON).len();
    for _ in 0..2 {
        activate(&mut engine, me(), book, 1);
        settle(&mut engine, me());
        let now: Vec<bool> = scholars.iter().map(|id| prepared(&engine, *id)).collect();
        assert_eq!(now, [true, true, false], "theirs is not");
        assert_eq!(copies(&engine), 2, "and nothing is prepared twice");
    }
    let plain = the(&engine, ZoneLocation::Battlefield, PLAIN);
    assert!(!prepared(&engine, plain), "it has no prepare spell");
}

/// The spell cast because its creature is prepared is copied, with a new
/// target for the copy; the same card cast from the hand is not, and the copy
/// was not cast and is not copied again.
#[test]
fn a_prepared_spell_is_copied_and_the_card_from_the_hand_is_not() {
    let (mut engine, book, scholars) = table();
    let card = the(&engine, ZoneLocation::Hand(me()), LESSON);
    cast_at(&mut engine, card, me());
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 21, "an ordinary spell");
    activate(&mut engine, me(), book, 1);
    settle(&mut engine, me());
    let copy = engine
        .state()
        .prepared_copy(scholars[0])
        .expect("it is prepared");
    cast_at(&mut engine, copy, me());
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        )
        .expect("a new target for the copy");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 22, "the spell itself");
    assert_eq!(life(&engine, them()), 21, "one copy, for them");
    assert!(!prepared(&engine, scholars[0]), "casting it unprepares");
    assert!(prepared(&engine, scholars[1]));
}

/// "Whenever *you* cast": their prepared spell is theirs.
#[test]
fn another_players_prepared_spell_is_not_copied() {
    let (mut engine, _, scholars) = table();
    to_main(&mut engine, them());
    let book = objects(&engine, ZoneLocation::Battlefield, SPELL)
        .into_iter()
        .find(|id| engine.state().object(*id).expect("in play").controller == them())
        .expect("their book");
    activate(&mut engine, them(), book, 1);
    settle(&mut engine, them());
    let copy = engine
        .state()
        .prepared_copy(scholars[2])
        .expect("theirs is prepared");
    engine
        .apply(them(), PlayerAction::CastSpell { card: copy })
        .expect("a free instant");
    engine
        .apply(them(), PlayerAction::ChoosePlayer(me()))
        .expect("a player is a target");
    let mine = objects(&engine, ZoneLocation::Battlefield, SPELL)
        .into_iter()
        .find(|id| *id != book)
        .expect("my book");
    assert_eq!(triggered(&engine, mine), 0);
    assert_eq!(triggered(&engine, book), 1, "theirs copies it");
}
