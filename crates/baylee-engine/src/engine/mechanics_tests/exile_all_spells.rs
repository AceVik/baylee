//! "Exile all other spells" (`Effect::ExileAllSpells`), against made-up cards.
use super::*;
use baylee_cards_dsl::{Filter, spell};

const SWEEP: u32 = 99_880;
const THEIRS: u32 = 99_881;
const PLAIN: u32 = 99_882;
const FIRM: u32 = 99_883;
const BELL: u32 = 99_884;

static EVERY_OTHER: &[AbilityDef] = &[spell!(&[Effect::ExileAllSpells(&Filter::Another)])];
static OPPONENTS: &[AbilityDef] = &[spell!(&[Effect::ExileAllSpells(
    &Filter::ControlledByOpponent
)])];
static NOTHING: &[AbilityDef] = &[spell!(&[Effect::gain_life(1)])];
static RINGS: &[AbilityDef] = &[free(&[Effect::gain_life(10)], None)];

fn cards() -> Vec<&'static CardDef> {
    let instant = |index, name, keywords, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::INSTANT),
            keywords,
            abilities,
        )
    };
    vec![
        instant(SWEEP, "Sweep", KeywordSet::EMPTY, EVERY_OTHER),
        instant(THEIRS, "Theirs", KeywordSet::EMPTY, OPPONENTS),
        instant(PLAIN, "Plain", KeywordSet::EMPTY, NOTHING),
        instant(FIRM, "Firm", KeywordSet::UNCOUNTERABLE, NOTHING),
        card(
            BELL,
            face("Bell", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            RINGS,
        ),
    ]
}

fn cast(engine: &mut Bench, seat: PlayerId, index: u32) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
    );
    let card = objects(engine, ZoneLocation::Hand(seat), index)[0];
    engine
        .apply(seat, PlayerAction::CastSpell { card })
        .expect("a free instant");
}

/// My Plain, the bell's ability, their Plain and their Firm are on the stack
/// when I cast `answer`, and only that one has resolved.
fn answered(answer: u32) -> Bench {
    let mut engine = bench(
        880,
        cards(),
        [
            Seat::with(&[BELL]).holding(&[PLAIN, answer]),
            Seat::default().holding(&[PLAIN, FIRM]),
        ],
    );
    to_main(&mut engine, me());
    cast(&mut engine, me(), PLAIN);
    let bell = the(&engine, ZoneLocation::Battlefield, BELL);
    activate(&mut engine, me(), bell, 0);
    cast(&mut engine, them(), PLAIN);
    cast(&mut engine, them(), FIRM);
    cast(&mut engine, me(), answer);
    walk_until(&mut engine, |e| {
        objects(e, ZoneLocation::Stack, answer).is_empty()
    });
    engine
}

/// Whoever cast them and whether or not they can be countered: each goes to
/// its owner's exile, the ability and the spell that says so stay.
#[test]
fn every_other_spell_is_exiled_and_none_is_countered() {
    let mut engine = answered(SWEEP);
    assert_eq!(objects(&engine, ZoneLocation::Exile(me()), PLAIN).len(), 1);
    assert_eq!(
        objects(&engine, ZoneLocation::Exile(them()), PLAIN).len(),
        1
    );
    assert_eq!(objects(&engine, ZoneLocation::Exile(them()), FIRM).len(), 1);
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(me()), SWEEP).len(),
        1,
        "it resolved as every spell does"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Stack).len(),
        1,
        "only the ability is left"
    );
    assert!(
        !engine
            .state()
            .journal
            .entries()
            .iter()
            .any(|entry| matches!(entry.event, crate::event::GameEvent::SpellCountered { .. }))
    );
    let before = life(&engine, me());
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()) - before, 10, "the ability resolves");
    assert_eq!(life(&engine, them()), 20, "no exiled spell does");
}

/// The filter is asked of each spell.
#[test]
fn only_the_spells_it_names_are_exiled() {
    let mut engine = answered(THEIRS);
    assert!(objects(&engine, ZoneLocation::Exile(me()), PLAIN).is_empty());
    assert_eq!(
        objects(&engine, ZoneLocation::Exile(them()), PLAIN).len(),
        1
    );
    assert_eq!(objects(&engine, ZoneLocation::Exile(them()), FIRM).len(), 1);
    let before = life(&engine, me());
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()) - before, 11, "mine and the ability");
}
