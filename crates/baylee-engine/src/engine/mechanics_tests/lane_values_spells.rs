//! "Another black spell this turn" (`Amount::OtherSpellsCastThisTurn`): said
//! by the spell itself and by the permanent it became.

use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, Trigger, spell, triggered};
use baylee_core::color::{Color, ColorSet};

const REAP: u32 = 99_850;
const THIEF: u32 = 99_851;
const RED: u32 = 99_852;

static BLACK: Filter = Filter::HasColor(ColorSet::of(Color::Black));
const OTHERS: Amount = Amount::OtherSpellsCastThisTurn {
    filter: &BLACK,
    caster: PlayerRel::You,
};
const GAIN: &[Effect] = &[Effect::GainLife { amount: OTHERS }];

static REAPS: &[AbilityDef] = &[spell!(GAIN)];
static THIEVES: &[AbilityDef] = &[triggered!(Trigger::ETB, GAIN)];

fn table(hand: &[u32]) -> Bench {
    let cards = vec![
        card(
            REAP,
            face("Reap", "{B}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            REAPS,
        ),
        card(
            THIEF,
            creature_face("Thief", "{B}", 1, 1),
            KeywordSet::EMPTY,
            THIEVES,
        ),
        card(
            RED,
            creature_face("Red", "{R}", 1, 1),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench(850, cards, [Seat::with(&[]).holding(hand), Seat::with(&[])]);
    to_main(&mut engine, me());
    engine
}

/// Casts one of these from hand and says how much life it gained.
fn cast(engine: &mut Bench, index: u32) -> i32 {
    let pool = &mut engine.state.players[0].mana_pool;
    pool.add(baylee_core::mana::ManaColor::Black, 1);
    pool.add(baylee_core::mana::ManaColor::Red, 1);
    if let Pending::Priority { player, .. } = *engine.pending() {
        engine.pending = Pending::Priority {
            player,
            legal: Box::new(engine.compute_legal(player)),
        };
    }
    let before = life(engine, me());
    let spell = objects(engine, ZoneLocation::Hand(me()), index)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("castable");
    settle(engine, me());
    life(engine, me()) - before
}

#[test]
fn another_black_spell_this_turn() {
    let mut engine = table(&[REAP, RED, THIEF, REAP]);
    assert_eq!(cast(&mut engine, REAP), 0, "itself is no other");
    assert_eq!(cast(&mut engine, RED), 0);
    assert_eq!(
        cast(&mut engine, THIEF),
        1,
        "the permanent is the spell it was"
    );
    assert_eq!(cast(&mut engine, REAP), 2, "a red one does not count");

    // A card cast twice was two spells (CR 400.7).
    let mut engine = table(&[THIEF]);
    assert_eq!(cast(&mut engine, THIEF), 0);
    let thief = on_the_board(&engine);
    engine
        .state
        .move_object(
            thief,
            ZoneLocation::Hand(me()),
            ZonePosition::Top,
            Cause::Effect,
        )
        .expect("back to hand");
    engine.state.refresh_characteristics();
    assert_eq!(cast(&mut engine, THIEF), 1);
}

fn on_the_board(engine: &Bench) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, THIEF)
}
