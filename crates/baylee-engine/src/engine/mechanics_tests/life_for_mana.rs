//! One mana of a color paid with 2 life (`Modifier::LifeForSpellMana`): the
//! question, the price and the spells it reaches.

use super::*;
use crate::choice::YesNoPrompt;
use baylee_cards_dsl::{Filter, Modifier, static_ability};
use baylee_core::color::{Color, ColorSet};
use baylee_core::mana::ManaColor;

const DEFILER: u32 = 99_760;
const KNIGHT: u32 = 99_761;
const FLASH: u32 = 99_762;

/// "As an additional cost to cast white permanent spells, you may pay 2 life.
/// Those spells cost {W} less to cast if you paid life this way."
static DEFILES: &[AbilityDef] = &[static_ability!(
    Filter::And(&[
        Filter::HasType(TypeSet::CREATURE.union(TypeSet::ENCHANTMENT)),
        Filter::HasColor(ColorSet::from_slice(&[Color::White])),
        Filter::ControlledByYou,
    ]),
    Modifier::LifeForSpellMana(Color::White)
)];

fn table(mine: &[u32], theirs: &[u32], white: u32, green: u32) -> Bench {
    let mut engine = bench_now(
        760,
        vec![
            card(
                DEFILER,
                face("Defiler", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                DEFILES,
            ),
            card(
                KNIGHT,
                FaceDef {
                    colors: ColorSet::of(Color::White),
                    ..creature_face("Knight", "{1}{W}{W}", 2, 2)
                },
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                FLASH,
                FaceDef {
                    colors: ColorSet::of(Color::White),
                    ..face("Flash", "{1}{W}{W}", TypeSet::INSTANT)
                },
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(mine).holding(&[KNIGHT, FLASH]),
            Seat::with(theirs),
        ],
    );
    to_main(&mut engine, me());
    let pool = &mut engine.state.players[0].mana_pool;
    pool.add(ManaColor::White, white);
    pool.add(ManaColor::Green, green);
    engine.refresh_offer();
    engine
}

fn castable(engine: &Bench, index: u32) -> bool {
    let card = the(engine, ZoneLocation::Hand(me()), index);
    offer(engine).1.castable.contains(&card)
}

/// Casts it, answers each question about life, and says how many there were.
fn cast(engine: &mut Bench, index: u32, answers: &[bool]) -> usize {
    let card = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("it was offered");
    let mut asked = 0;
    while let Pending::YesNo { prompt, .. } = engine.pending() {
        assert!(
            matches!(prompt, YesNoPrompt::PayLife { amount: 2, .. }),
            "{prompt:?}"
        );
        engine
            .apply(me(), PlayerAction::YesNo(answers[asked]))
            .expect("an answer");
        asked += 1;
    }
    assert!(
        !engine.state().zones.stack_is_empty(),
        "it is cast: {:?}",
        engine.pending()
    );
    asked
}

fn left(engine: &Bench) -> [u64; 2] {
    let pool = &engine.state().players[0].mana_pool;
    [ManaColor::White, ManaColor::Green].map(|c| pool.unspent(Some(c)))
}

#[test]
fn each_effect_offers_life_for_one_white_mana() {
    let mut engine = table(&[DEFILER, DEFILER], &[], 3, 0);
    let before = life(&engine, me());
    assert_eq!(cast(&mut engine, KNIGHT, &[true, false]), 2);
    assert_eq!(life(&engine, me()), before - 2);
    assert_eq!(left(&engine), [1, 0], "one white mana was not needed");

    let mut engine = table(&[DEFILER], &[], 3, 0);
    assert_eq!(cast(&mut engine, KNIGHT, &[false]), 1);
    assert_eq!(life(&engine, me()), before);
    assert_eq!(left(&engine), [0, 0]);
}

#[test]
fn a_spell_the_mana_alone_cannot_pay_is_offered() {
    // One white mana short: the life is the only way.
    let mut engine = table(&[DEFILER], &[], 1, 1);
    let before = life(&engine, me());
    assert!(castable(&engine, KNIGHT));
    assert!(
        !castable(&engine, FLASH),
        "an instant is no permanent spell"
    );
    assert_eq!(cast(&mut engine, KNIGHT, &[]), 0);
    assert_eq!(life(&engine, me()), before - 2);
    assert_eq!(left(&engine), [0, 0]);
}

#[test]
fn it_pays_for_white_mana_alone_and_for_its_controller() {
    // Two green mana leave two white ones to pay, and life pays one.
    assert!(!castable(&table(&[DEFILER], &[], 0, 2), KNIGHT));
    assert!(castable(&table(&[DEFILER, DEFILER], &[], 0, 1), KNIGHT));
    assert!(!castable(&table(&[], &[DEFILER], 1, 1), KNIGHT));
    let mut engine = table(&[DEFILER], &[], 3, 0);
    assert_eq!(
        cast(&mut engine, FLASH, &[]),
        0,
        "nobody asks for an instant"
    );
    assert_eq!(left(&engine), [0, 0]);
}
