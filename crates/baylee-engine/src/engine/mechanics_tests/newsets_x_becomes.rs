//! "The value of X becomes 5" (`Effect::EventXBecomes`, CR 107.3).
use super::*;
use baylee_cards_dsl::prelude::{Trigger, activated, spell, triggered};
use baylee_cards_dsl::{Amount, CounterKind, EnterModifier, Filter, PlayerRel};
use baylee_core::mana;
use baylee_core::mana::ManaColor;

const SPELLS: u32 = 8150;
const ABILITIES: u32 = 8151;
const GAIN: u32 = 8152;
const RAVENER: u32 = 8153;
const WELL: u32 = 8154;

const FIVE: &[Effect] = &[Effect::MayDoOnceEachTurn {
    effects: &[Effect::EventXBecomes {
        value: Amount::Fixed(5),
    }],
}];
static ON_SPELLS: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::ControlledByYou),
    FIVE
)];
static ON_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::AbilityActivated {
        filter: &Filter::Any,
        who: PlayerRel::You,
        tap_cost: None,
        mana_ability: Some(false),
    },
    FIVE
)];
static GAINS: &[AbilityDef] = &[spell!(&[Effect::GainLife { amount: Amount::X }])];
static RAVENOUS: &[EnterModifier] = &[EnterModifier::ravenous()];
static RAVENOUS_DRAW: &[AbilityDef] = &[AbilityDef::ravenous_draw()];
static DRINK: &[AbilityDef] = &[activated!(
    Cost {
        mana: mana!("{X}"),
        ..Cost::FREE
    },
    &[Effect::GainLife { amount: Amount::X }]
)];

fn table(watcher: u32) -> Bench {
    let mut engine = bench_now(
        watcher.into(),
        vec![
            card(
                SPELLS,
                creature_face("Spell Watcher", "{1}", 1, 1),
                KeywordSet::EMPTY,
                ON_SPELLS,
            ),
            card(
                ABILITIES,
                creature_face("Ability Watcher", "{1}", 1, 1),
                KeywordSet::EMPTY,
                ON_ABILITIES,
            ),
            card(
                GAIN,
                face("Gain X", "{X}", TypeSet::SORCERY),
                KeywordSet::EMPTY,
                GAINS,
            ),
            card(
                RAVENER,
                FaceDef {
                    enter_modifiers: RAVENOUS,
                    ..creature_face("Ravener", "{X}", 1, 1)
                },
                KeywordSet::RAVENOUS,
                RAVENOUS_DRAW,
            ),
            card(
                WELL,
                face("Well", "{1}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                DRINK,
            ),
        ],
        [
            Seat::with(&[watcher, WELL]).holding(&[GAIN, GAIN, RAVENER]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    engine.state.players[0].mana_pool.add(ManaColor::Green, 9);
    engine.pending = Pending::Priority {
        player: me(),
        legal: Box::new(engine.compute_legal(me())),
    };
    engine
}

/// Announce X and answer the watcher's offer, or see that none comes.
fn announce(engine: &mut Bench, x: u32, offer: Option<bool>) {
    engine
        .apply(me(), PlayerAction::ChooseNumber(x))
        .expect("X is affordable");
    if let Some(yes) = offer {
        walk_until(engine, |e| matches!(e.pending(), Pending::YesNo { .. }));
        engine.apply(me(), PlayerAction::YesNo(yes)).expect("may");
    }
    settle(engine, me());
}

fn cast_x(engine: &mut Bench, index: u32, x: u32, offer: Option<bool>) {
    let spell = objects(engine, ZoneLocation::Hand(me()), index)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("mana floats");
    announce(engine, x, offer);
}

fn mana(engine: &Bench) -> u64 {
    engine.state().players[0].mana_pool.total()
}

/// Two mana buy five; a no leaves the limit of the turn open, a yes uses it.
#[test]
fn a_spell_reads_the_new_value_and_costs_the_old_one() {
    let mut engine = table(SPELLS);
    let before = life(&engine, me());
    cast_x(&mut engine, GAIN, 2, Some(false));
    assert_eq!((life(&engine, me()) - before, mana(&engine)), (2, 7));
    cast_x(&mut engine, GAIN, 1, Some(true));
    assert_eq!((life(&engine, me()) - before, mana(&engine)), (7, 6));
    cast_x(&mut engine, RAVENER, 3, None);
    let ravener = the(&engine, ZoneLocation::Battlefield, RAVENER);
    let counters = &engine.state().object(ravener).expect("entered").counters;
    assert_eq!(counters.get(CounterKind::P1P1), 3, "once each turn");
}

/// The permanent enters with five counters, and its enters ability sees an X
/// of five too (CR 107.3m).
#[test]
fn the_permanent_the_spell_becomes_enters_with_the_new_value() {
    for (yes, counters, drawn) in [(true, 5, 1), (false, 2, 0)] {
        let mut engine = table(SPELLS);
        let library = engine.state().zones.list(ZoneLocation::Library(me())).len();
        cast_x(&mut engine, RAVENER, 2, Some(yes));
        let ravener = the(&engine, ZoneLocation::Battlefield, RAVENER);
        let object = engine.state().object(ravener).expect("entered");
        assert_eq!(object.counters.get(CounterKind::P1P1), counters);
        let left = engine.state().zones.list(ZoneLocation::Library(me())).len();
        assert_eq!(library - left, drawn);
    }
}

#[test]
fn an_activated_ability_reads_the_new_value() {
    for (yes, gained) in [(true, 5), (false, 1)] {
        let mut engine = table(ABILITIES);
        let before = life(&engine, me());
        let well = the(&engine, ZoneLocation::Battlefield, WELL);
        activate(&mut engine, me(), well, 0);
        announce(&mut engine, 1, Some(yes));
        assert_eq!((life(&engine, me()) - before, mana(&engine)), (gained, 8));
    }
}
