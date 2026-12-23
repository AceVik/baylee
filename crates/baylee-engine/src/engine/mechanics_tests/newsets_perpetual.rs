//! `Duration::Perpetual`: what an effect did to a card goes with the card.
use super::*;
use crate::zone::Zone;
use baylee_cards_dsl::{Amount, CopyCleanup, Duration, Filter, PlayerRel, TargetReq, TargetSpec};
use baylee_cards_dsl::{activated, cost};

const SCHOOL: u32 = 8160;
const PUPIL: u32 = 8161;

const LASTING: u32 = 0;
const INDEFINITE: u32 = 1;
const BOUNCE: u32 = 2;
const DESTROY: u32 = 3;
const DOUBLE: u32 = 4;

const CREATURE: Option<TargetReq> = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)));

const fn teaches(duration: Duration) -> Effect {
    Effect::PumpTarget {
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(2),
        keywords: KeywordSet::LIFELINK,
        duration,
    }
}

static LESSONS: &[AbilityDef] = &[
    activated!(
        cost!(""),
        &[teaches(Duration::Perpetual)],
        targets = CREATURE
    ),
    activated!(
        cost!(""),
        &[teaches(Duration::Indefinitely)],
        targets = CREATURE
    ),
    activated!(
        cost!(""),
        &[Effect::ReturnToHand {
            target: TargetSpec::Object(&Filter::CREATURE),
        }],
        targets = CREATURE
    ),
    activated!(
        cost!(""),
        &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
        targets = CREATURE
    ),
    activated!(
        cost!(""),
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&Filter::CREATURE),
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: false,
            cleanup: CopyCleanup::None,
        }],
        targets = CREATURE
    ),
];

fn table() -> (Bench, ObjectId) {
    let mut engine = bench_now(
        8160,
        vec![
            card(
                SCHOOL,
                face("School", "{1}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                LESSONS,
            ),
            card(
                PUPIL,
                creature_face("Pupil", "{0}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[SCHOOL, PUPIL]).holding(&[PUPIL]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let pupil = the(&engine, ZoneLocation::Battlefield, PUPIL);
    (engine, pupil)
}

fn use_school(engine: &mut Bench, lesson: u32, target: ObjectId) {
    let school = the(engine, ZoneLocation::Battlefield, SCHOOL);
    activate(engine, me(), school, lesson);
    let answer = PlayerAction::ChooseObjects {
        objects: vec![target],
    };
    engine.apply(me(), answer).expect("a creature");
    settle(engine, me());
}

fn cast(engine: &mut Bench, card: ObjectId) {
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("free");
    settle(engine, me());
}

/// Power, toughness and whether it has lifelink.
fn sees(engine: &Bench, id: ObjectId) -> (i16, i16, bool) {
    let object = engine.state().object(id).expect("a card");
    let chars = object.characteristics();
    (
        chars.power.expect("a creature"),
        chars.toughness.expect("a creature"),
        chars.keywords.contains(KeywordSet::LIFELINK),
    )
}

const PRINTED: (i16, i16, bool) = (1, 1, false);
const TAUGHT: (i16, i16, bool) = (2, 3, true);

#[test]
fn what_is_perpetual_goes_with_the_card_into_every_zone() {
    let (mut engine, pupil) = table();
    use_school(&mut engine, LASTING, pupil);
    assert_eq!(sees(&engine, pupil), TAUGHT);
    for _ in 0..2 {
        use_school(&mut engine, BOUNCE, pupil);
        assert_eq!(engine.state().object(pupil).expect("held").zone, Zone::Hand);
        assert_eq!(sees(&engine, pupil), TAUGHT, "in the hand");
        cast(&mut engine, pupil);
        assert_eq!(sees(&engine, pupil), TAUGHT, "back again");
    }
    use_school(&mut engine, DESTROY, pupil);
    let dead = engine.state().object(pupil).expect("a card");
    assert_eq!(dead.zone, Zone::Graveyard);
    assert_eq!(sees(&engine, pupil), TAUGHT, "in the graveyard");
    let other = objects(&engine, ZoneLocation::Hand(me()), PUPIL)[0];
    assert_eq!(
        sees(&engine, other),
        PRINTED,
        "one card, not every such card"
    );
}

/// The other lasting effect names one object and ends as it moves (CR 400.7).
#[test]
fn an_effect_without_a_duration_ends_with_the_object() {
    let (mut engine, pupil) = table();
    use_school(&mut engine, INDEFINITE, pupil);
    assert_eq!(sees(&engine, pupil), TAUGHT);
    use_school(&mut engine, BOUNCE, pupil);
    assert_eq!(sees(&engine, pupil), PRINTED);
}

/// No copiable value (CR 707.2), and a token takes nothing along: the table
/// of effects is empty again once it is gone.
#[test]
fn a_copy_is_printed_and_a_token_leaves_nothing_behind() {
    let (mut engine, pupil) = table();
    use_school(&mut engine, LASTING, pupil);
    let effects = engine.state().effects.iter().count();
    use_school(&mut engine, DOUBLE, pupil);
    let token = engine
        .state()
        .battlefield_seen()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|object| object.token.is_some())
        })
        .expect("a token");
    assert_eq!(sees(&engine, token), PRINTED);
    use_school(&mut engine, LASTING, token);
    assert_eq!(sees(&engine, token), TAUGHT);
    use_school(&mut engine, DESTROY, token);
    assert!(engine.state().object(token).is_none(), "CR 704.5d");
    assert_eq!(engine.state().effects.iter().count(), effects);
}
