//! Processes that repeat while the cards moved are alike (CR 608.2c), played
//! by cards nobody printed.
//!
//! - Two milled cards that share a color start the process again; two that do
//!   not, end it. A colorless card shares none (CR 105.2c).
//! - Each pass asks about its own cards only.
//! - "Two nonland cards" needs both to be nonland.
//! - Cards of one name are found among more, and an empty library ends what
//!   would go on for ever.
//! - "If it's a land card, put it into your graveyard and repeat this
//!   process": the first card that is no land stays on top.

use super::*;
use crate::event::Cause;
use crate::zone::ZonePosition;
use baylee_cards_dsl::{
    Amount, Condition, Filter, Likeness, PeekPickDest, PeekRestDest, PlayerRel, ThisWay,
};

const STONE: u32 = 7593;
const BLUE: u32 = 7594;
const WAVE: u32 = 7595;
const RED: u32 = 7596;
const ISLE: u32 = 7597;

static ANY_MILLED: ThisWay = ThisWay::Milled(&Filter::Any);
static NONLAND_MILLED: ThisWay = ThisWay::Milled(&Filter::NONLAND);
static EXILED: ThisWay = ThisWay::Exiled(&Filter::Any);

const fn two_alike(of: &'static ThisWay, by: Likeness) -> Condition {
    Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Alike { of, by }), 2)
}

const fn again(effects: &'static [Effect], post_condition: Option<Condition>) -> Effect {
    Effect::RepeatProcess {
        effects,
        max_times: None,
        pre_condition: None,
        post_condition,
        optional: false,
        optional_before_first: false,
        per_pass_this_way: true,
    }
}

const TWO: Effect = Effect::Mill {
    target: PlayerRel::You,
    amount: Amount::Fixed(2),
};
static STONE_ABILITIES: &[AbilityDef] = &[
    free(
        &[again(&[TWO], Some(two_alike(&ANY_MILLED, Likeness::Color)))],
        None,
    ),
    free(
        &[again(
            &[TWO],
            Some(two_alike(&NONLAND_MILLED, Likeness::Color)),
        )],
        None,
    ),
    free(
        &[again(
            &[Effect::ExileTop {
                who: PlayerRel::You,
                count: Amount::Fixed(4),
            }],
            Some(two_alike(&EXILED, Likeness::Name)),
        )],
        None,
    ),
    free(
        &[again(
            &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(1),
                reveal_all: true,
                reveal_chosen: false,
                filter: &Filter::LAND,
                min_pick: u8::MAX,
                max_pick: u8::MAX,
                picked: PeekPickDest::Graveyard,
                rest: PeekRestDest::StayInOrder,
                if_picked: &[],
            }],
            Some(Condition::AmountAtLeast(
                Amount::ThisWay(ThisWay::Revealed(&Filter::LAND)),
                1,
            )),
        )],
        None,
    ),
];

/// A table whose library has these cards on top, the first one uppermost,
/// above sixty Forests.
fn library(top: &[u32]) -> Bench {
    let plain =
        |index, name, cost, kind| card(index, face(name, cost, kind), KeywordSet::EMPTY, &[]);
    let mut engine = bench_now(
        7_593,
        vec![
            card(
                STONE,
                face("Stone", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                STONE_ABILITIES,
            ),
            plain(BLUE, "Blue", "{U}", TypeSet::SORCERY),
            plain(WAVE, "Wave", "{U}", TypeSet::SORCERY),
            plain(RED, "Red", "{R}", TypeSet::SORCERY),
            plain(ISLE, "Isle", "{U}", TypeSet::LAND),
        ],
        [
            Seat::with(&[STONE]).holding(top).at(20),
            Seat::with(&[]).at(20),
        ],
    );
    to_main(&mut engine, me());
    for &index in top.iter().rev() {
        let card = objects(&engine, ZoneLocation::Hand(me()), index)[0];
        engine
            .state
            .move_object(
                card,
                ZoneLocation::Library(me()),
                ZonePosition::Top,
                Cause::DevCommand,
            )
            .expect("onto the library");
    }
    engine
}

fn count(engine: &Bench, zone: ZoneLocation) -> usize {
    engine.state().zones.list(zone).len()
}

fn after(top: &[u32], ability: u32, zone: ZoneLocation) -> usize {
    let mut engine = library(top);
    let stone = the(&engine, ZoneLocation::Battlefield, STONE);
    activate(&mut engine, me(), stone, ability);
    settle(&mut engine, me());
    count(&engine, zone)
}

#[test]
fn milling_goes_on_while_two_cards_share_a_color() {
    let graveyard = ZoneLocation::Graveyard(me());
    // Blue and blue, then red and blue: two passes. Blue was milled in both,
    // and only the cards of one pass are compared.
    assert_eq!(after(&[BLUE, WAVE, RED, BLUE], 0, graveyard), 4);
    assert_eq!(after(&[RED, BLUE, WAVE, BLUE], 0, graveyard), 2);
    // Forests are colorless, and two of them share nothing.
    assert_eq!(after(&[], 0, graveyard), 2);
}

#[test]
fn revealed_lands_go_until_another_card_is_on_top() {
    let graveyard = ZoneLocation::Graveyard(me());
    assert_eq!(after(&[ISLE, ISLE, RED, ISLE], 3, graveyard), 2);
    assert_eq!(after(&[RED, ISLE], 3, graveyard), 0);
    let library = ZoneLocation::Library(me());
    let before = after(&[RED, ISLE], 3, library);
    assert_eq!(after(&[ISLE, RED], 3, library), before - 1);
}

#[test]
fn two_nonland_cards_are_both_nonland() {
    let graveyard = ZoneLocation::Graveyard(me());
    assert_eq!(after(&[ISLE, BLUE], 0, graveyard), 4);
    assert_eq!(after(&[ISLE, BLUE], 1, graveyard), 2);
    assert_eq!(after(&[WAVE, BLUE], 1, graveyard), 4);
}

#[test]
fn cards_of_one_name_repeat_until_the_library_is_empty() {
    let exile = ZoneLocation::Exile(me());
    assert_eq!(after(&[RED, BLUE, WAVE, ISLE], 2, exile), 4);
    let mut engine = library(&[]);
    let whole = count(&engine, ZoneLocation::Library(me()));
    let stone = the(&engine, ZoneLocation::Battlefield, STONE);
    activate(&mut engine, me(), stone, 2);
    settle(&mut engine, me());
    assert_eq!(count(&engine, exile), whole);
    assert_eq!(count(&engine, ZoneLocation::Library(me())), 0);
}
